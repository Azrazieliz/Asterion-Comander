from pathlib import Path
import json
import zipfile

import pytest

from scripts import control_owner_maintenance as pack

REV = "a" * 40


def archive(path, **changes):
    rows = {pack.TEXT: b"incumbent profile", pack.ENDPOINT: b"fixture endpoint",
            pack.LLM: b"fixture JNI", "lib/arm64-v8a/libtor.so": b"fixture dependency",
            "assets/models/example.gguf": b"fixture model", "assets/models/review.json": b"fixture metadata"}
    rows.update(changes)
    with zipfile.ZipFile(path, "w") as out:
        for name, data in rows.items():
            out.writestr(name, data)


@pytest.fixture
def prepared(tmp_path, monkeypatch):
    donor = tmp_path / "donor.apk"
    archive(donor)
    evidence = pack.blob(donor)
    receipt = tmp_path / "receipt.json"
    receipt.write_text(json.dumps({"source": pack.DONOR_REV, "version": "0.9.42", "version_code": 942,
                                   "signer": pack._OWNER_CERT, "sha256": evidence["sha256"],
                                   "size": evidence["bytes"]}))
    called = []
    monkeypatch.setattr(pack, "source", lambda root, rev: called.append(("source", rev)))
    monkeypatch.setattr(pack, "_verify_owner_apk_identity",
                        lambda apk, signer, aapt, code, name: called.append((apk, code, name)))
    base = (tmp_path, REV, donor, receipt, Path("apksigner"), Path("aapt"), tmp_path / "stage")
    return base, called


def test_private_candidate_verifies_all_assets_and_native_dependency_bytes(prepared):
    base, called = prepared
    assert pack.stage(*base)["production"] is False
    assert (base[-1] / pack.ENDPOINT).read_bytes() == b"fixture endpoint"
    assert (base[-1] / "jniLibs/arm64-v8a/libasterion_llm.so").read_bytes() == b"fixture JNI"
    assert not (base[-1] / "jniLibs/arm64-v8a/libtor.so").exists()
    apk = base[0] / "candidate.apk"
    archive(apk)
    result = pack.verify_apk(*base, apk)
    assert result["source"] == REV and result["version_code"] == 943
    assert result["owner_only"] and not result["production"] and not result["installed"]
    assert called[-1] == (apk, 943, "0.9.43")
    assert (base[2], 942, "0.9.42") in called
    for name in (pack.TEXT, pack.ENDPOINT, pack.LLM, "lib/arm64-v8a/libtor.so", "assets/models/example.gguf"):
        archive(apk, **{name: b"mismatch"})
        with pytest.raises(ValueError, match="payload_changed"):
            pack.verify_apk(*base, apk)


def test_wrong_donor_or_stage_tampering_is_rejected(prepared):
    base, called = prepared
    proof = json.loads(base[3].read_text())
    base[3].write_text(json.dumps({**proof, "source": "b" * 40}))
    with pytest.raises(ValueError, match="receipt_identity_mismatch"):
        pack.stage(*base)
    base[3].write_text(json.dumps({**proof, "sha256": "0" * 64}))
    with pytest.raises(ValueError, match="apk_changed_or_wrong"):
        pack.stage(*base)
    base[3].write_text(json.dumps(proof))
    pack.stage(*base)
    (base[-1] / pack.ENDPOINT).write_bytes(b"added or changed")
    with pytest.raises(ValueError, match="stage_files_changed"):
        pack.verify_stage(*base)


def test_unsafe_apk_members_fail_closed(tmp_path):
    apk = tmp_path / "fixture.apk"
    for extra in ("assets/models/../escape.json", "assets/models/EXAMPLE.GGUF", "assets/hidden.gguf",
                  "assets/models/LPT1.bin"):
        archive(apk, **{extra: b"fixture"})
        with pytest.raises(ValueError):
            pack.inventory(apk)


def test_production_and_owner_maintenance_gradle_gates_remain_separate():
    gradle = (pack.ROOT / "android/app/build.gradle").read_text()
    production = gradle.split("def verifyOwnerAiDelivery", 1)[1].split(
        "def verifyMaintenanceStage", 1)[0]
    assert "ownerNativeAbiTool.absolutePath, 'verify-stage', nativeDelivery.absolutePath" in production
    assert "ownerNativeStagePin" in production and "'verify-apk'" in production
    assert "'--purpose', 'production'" not in production
    assert "maintenanceTool.absolutePath, 'verify-stage'" in gradle
    assert "'assembleRelease'" in gradle and "'assembleOwnerMaintenance'" in gradle
    assert "output.versionCode.set(943)" in gradle and "output.versionName.set('0.9.43')" in gradle
    assert "dependsOn verifyMaintenanceApk" in gradle
    assert "Private maintenance and production stage must be built separately" in gradle
