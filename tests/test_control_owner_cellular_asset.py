"""Private release cannot silently omit or replace the original Android endpoint."""

import base64
import hashlib
import io
import json
from pathlib import Path
import ssl
import sys
import zipfile

import pytest

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "scripts"))
import build_control_native as builder
import control_native_delivery as delivery
from control_cellular_asset import CELLULAR_ASSET, read_cellular_asset


@pytest.fixture
def endpoint(tmp_path):
    certs = ssl.create_default_context().get_ca_certs(binary_form=True)
    if not certs:
        pytest.skip("No system public certificate available for DER parsing fixture")
    path = tmp_path / Path(CELLULAR_ASSET).name
    data = {"version": 2, "port": 8996, "hostname": "owner.example",
            "certificate_der_b64": base64.b64encode(certs[0]).decode("ascii")}
    path.write_text(json.dumps(data), encoding="utf-8")
    return path, data


def test_private_endpoint_is_copied_exactly_without_exposing_identity(endpoint):
    path, _ = endpoint
    assert read_cellular_asset(path) == path.read_bytes()


@pytest.mark.parametrize("changes", [
    {"windows_ipv4_bind": "192.168.10.11"},
    {"server_key": "any"},
    {"certificate_der_b64": "YWJjZA=="},
    {"hostname": 123},
    {"port": 9000},
    {"allow_ipv4": 1},
    {"hostname": "127.0.0.1"},
    {"version": True},
])
def test_private_stage_rejects_malformed_or_non_apk_fields(endpoint, changes):
    path, data = endpoint
    path.write_text(json.dumps({**data, **changes}), encoding="utf-8")
    with pytest.raises(ValueError, match="^Invalid original owner cellular endpoint asset$"):
        read_cellular_asset(path)


def test_owner_stage_requires_cellular_asset_before_compiled_artifact_acceptance(tmp_path, monkeypatch):
    stage = tmp_path / delivery.MANIFEST
    monkeypatch.setattr(delivery, "verify_foundation", lambda: {})
    monkeypatch.setattr(delivery, "source_inventory", lambda: [])
    stage.write_text(json.dumps({
        "schema": "asterion.control.native-delivery/1",
        "sourceBuilt": True, "foundation": {}, "sources": [], "files": [],
        "generalIntelligenceQualified": False, "deviceQualified": False,
    }), encoding="utf-8")
    with pytest.raises(ValueError, match="lacks the original private cellular endpoint"):
        delivery.verify_stage(tmp_path, owner=True)
    with pytest.raises(ValueError, match="Native Java host SDK source closure differs"):
        delivery.verify_stage(tmp_path)


@pytest.mark.parametrize("type_", ["exact", "missing", "changed"])
def test_signed_candidate_must_carry_exact_recorded_asset(endpoint, type_):
    path, _ = endpoint
    expected = read_cellular_asset(path)
    blob = io.BytesIO()
    with zipfile.ZipFile(blob, "w") as archive:
        if type_ != "missing":
            archive.writestr(CELLULAR_ASSET, expected if type_ == "exact" else b"!" + expected[1:])
    with zipfile.ZipFile(blob) as archive:
        manifest = [{"path": CELLULAR_ASSET, "sha256": hashlib.sha256(expected).hexdigest()}]
        if type_ == "exact":
            delivery.verify_native_members(archive, manifest)
        else:
            with pytest.raises(ValueError, match="missing from APK|differs from verified native delivery"):
                delivery.verify_native_members(archive, manifest)

def test_existing_endpoint_is_an_explicit_optional_development_cli_argument(endpoint, monkeypatch, capsys):
    path, _ = endpoint
    calls = []
    def build(output, abis, **kwargs):
        calls.append((output, abis, kwargs))
        return {"ok": True}
    monkeypatch.setattr(builder, "build", build)
    builder.main(["release-output", "--cellular-endpoint", str(path)])
    assert calls == [(Path("release-output"), ["arm64-v8a"], {"offline": False, "cellular_endpoint": path})]
    assert json.loads(capsys.readouterr().out) == {"ok": True}
