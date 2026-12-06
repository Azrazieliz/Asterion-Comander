"""Delivery-integrity regression tests only; synthetic bytes are not qualified weights."""
import hashlib
import json
from pathlib import Path
import struct
import zipfile

import pytest

from scripts import control_ai_release_pack as pack


def artifact(root,name,tag):
    path=root/name
    # Header-shaped fixtures exercise exact-byte delivery, not model inference.
    raw=b"GGUF"+struct.pack("<IQQ",3,1,1)+tag
    path.write_bytes(raw+b"\x00"*(1024*1024-len(raw)))
    return {"file":name,"bytes":path.stat().st_size,"sha256":hashlib.sha256(path.read_bytes()).hexdigest()}


@pytest.fixture
def prepared(tmp_path):
    models=tmp_path/"models"
    models.mkdir()
    source=tmp_path/"original"
    (source/"assets/models").mkdir(parents=True)
    (source/"assets/models/control-model.json").write_text('{"legacy":true}')
    (source/"assets/models/Qwen3-0.6B-Q4_K_M.gguf").write_bytes(b"old")
    (source/"assets/models/control-requirements.json").write_text('{"real_source_asset":true}')
    (source/"assets/control-cellular-endpoint.json").write_text('{"fixture":true}')
    base=artifact(models,"candidate.gguf",b"text")
    adapter=artifact(models,"adapter.gguf",b"adapter")
    visual=artifact(models,"vision.gguf",b"visual")
    projector=artifact(models,"projector.gguf",b"projector")
    text={"schema_version":1,"distribution":"owner_import",**base,
          "adapter":{**adapter,"base_sha256":base["sha256"]}}
    vision={"schema_version":1,"distribution":"bundled","base":visual,
            "projector":{**projector,"base_sha256":visual["sha256"]}}
    text_path=tmp_path/"text.json"
    vision_path=tmp_path/"vision.json"
    text_path.write_text(json.dumps(text))
    vision_path.write_text(json.dumps(vision))
    native=tmp_path/"libasterion_llm.so"
    header=bytearray(64)
    header[:6]=b"\x7fELF\x02\x01"
    header[18:20]=struct.pack("<H",183)
    native.write_bytes(header+b"native-runtime-fixture")
    dest=tmp_path/"prepared"
    def prepare(**kw):
        return pack.stage(dest,models,text_path,vision_path,native,source_root=source,**kw)
    return models,text_path,vision_path,native,dest,prepare


def synthetic_apk(root,apk,extra=None):
    report=pack.verify_stage(root)
    with zipfile.ZipFile(apk,"w",compression=zipfile.ZIP_STORED) as out:
        for path in report["files"]:
            if path.startswith("assets/"):
                out.write(root/path,path)
            elif path.startswith("jniLibs/"):
                out.write(root/path,"lib/"+path[len("jniLibs/"):])
        if extra:
            out.writestr(*extra)


def test_stage_copies_actual_selected_weights_and_removes_donor(prepared,tmp_path):
    models,_,_,_,dest,prepare=prepared
    manifest=prepare()
    assert manifest["purpose"]=="diagnostic"
    assert not manifest["installed"]
    assert not (dest/"assets/models/Qwen3-0.6B-Q4_K_M.gguf").exists()
    assert (dest/"assets/models/control-requirements.json").is_file()
    assert (dest/"assets/control-cellular-endpoint.json").is_file()
    assert (dest/"delivery/models/candidate.gguf").read_bytes()==(models/"candidate.gguf").read_bytes()
    assert (dest/"delivery/models/adapter.gguf").read_bytes()==(models/"adapter.gguf").read_bytes()
    assert (dest/"assets/models/vision.gguf").read_bytes()==(models/"vision.gguf").read_bytes()
    assert pack.verify_stage(dest)==manifest
    apk=tmp_path/"fixture.apk"
    synthetic_apk(dest,apk)
    receipt=pack.verify_apk(apk,dest)
    assert receipt["bundled"]==["projector.gguf","vision.gguf"]
    assert receipt["required_owner_import"]==["adapter.gguf","candidate.gguf"]
    assert not receipt["signature_verified"] and not receipt["installed"]


@pytest.mark.parametrize("missing",["candidate.gguf","adapter.gguf","vision.gguf","projector.gguf"])
def test_missing_model_component_never_creates_delivery(prepared,missing):
    models,_,_,_,dest,prepare=prepared
    (models/missing).unlink()
    with pytest.raises((ValueError,FileNotFoundError)):
        prepare()
    assert not dest.exists()


def test_stage_rejects_relabelled_legacy_and_wrong_adapter(prepared):
    _,text,_,_,dest,prepare=prepared
    profile=json.loads(text.read_text())
    original=profile.copy()
    profile["sha256"]=pack._LEGACY_SHA
    profile["adapter"]={**profile["adapter"],"base_sha256":profile["sha256"]}
    text.write_text(json.dumps(profile))
    with pytest.raises(ValueError,match="rejected_legacy_model"):
        prepare()
    original["adapter"]["base_sha256"]="f"*64
    text.write_text(json.dumps(original))
    with pytest.raises(ValueError,match="adapter_base_binding"):
        prepare()
    assert not dest.exists()


def test_same_size_corruption_and_stale_apk_never_pass(prepared,tmp_path):
    _,_,_,_,dest,prepare=prepared
    prepare()
    apk=tmp_path/"stale.apk"
    synthetic_apk(dest,apk,("assets/models/old.gguf",b"old"))
    with pytest.raises(ValueError,match="unexpected_apk_model_inventory"):
        pack.verify_apk(apk,dest)
    sidecar=dest/"delivery/models/adapter.gguf"
    with sidecar.open("r+b") as f:
        f.seek(30)
        f.write(b"x")
    with pytest.raises(ValueError,match="delivery_file_changed"):
        pack.verify_stage(dest)


def test_diagnostic_manifest_cannot_be_used_as_production(prepared):
    _,_,_,_,dest,prepare=prepared
    with pytest.raises(ValueError,match="qualified_evidence_missing"):
        prepare(purpose="production")
    assert not dest.exists()
    prepare()
    with pytest.raises(ValueError,match="delivery_purpose_mismatch"):
        pack.verify_stage(dest,purpose="production")


def test_native_runtime_must_be_arm64(prepared):
    _,_,_,native,dest,prepare=prepared
    native.write_bytes(b"old invalid native library")
    with pytest.raises(ValueError,match="native_runtime_not_arm64"):
        prepare()
    assert not dest.exists()


def test_original_signer_and_package_version_are_independent_gates(monkeypatch,tmp_path):
    signer=tmp_path/"apksigner"
    aapt=tmp_path/"aapt"
    apk=tmp_path/"candidate.apk"
    def correct(tool,*args):
        if tool==signer:
            return "Signer #1 certificate SHA-256 digest: "+pack._OWNER_CERT+"\n"
        return "package: name='com.asterion.control' versionCode='942' versionName='0.9.42'\n"
    monkeypatch.setattr(pack,"_tool_output",correct)
    assert pack._verify_owner_apk_identity(apk,signer,aapt,942,"0.9.42")==pack._OWNER_CERT
    with pytest.raises(ValueError,match="package_version"):
        pack._verify_owner_apk_identity(apk,signer,aapt,943,"0.9.43")
    monkeypatch.setattr(pack,"_tool_output",lambda *args:"Signer #1 certificate SHA-256 digest: "+"a"*64+"\n")
    with pytest.raises(ValueError,match="original_signer"):
        pack._verify_owner_apk_identity(apk,signer,aapt,942,"0.9.42")
