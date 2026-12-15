"""WP09 v2 compatibility path through a built Control host library, no Android claims.

Set ASTERION_CONTROL_FILES_HOST_LIB to the trusted Linux Control library being
tested. This uses the SDK's real host operations, not a standalone document codec.
"""
import contextlib
import ctypes as c
import hashlib
import json
import os
from pathlib import Path

import pytest


class Buffer(c.Structure):
    _fields_ = [("data", c.c_void_p), ("length", c.c_size_t), ("status", c.c_int32)]


@pytest.fixture(scope="module")
def runtime():
    location = os.environ.get("ASTERION_CONTROL_FILES_HOST_LIB")
    if not location:
        pytest.skip("Set ASTERION_CONTROL_FILES_HOST_LIB to a controlled host build")
    lib = c.CDLL(str(Path(location).resolve(strict=True)))
    lib.ast_abi_version.argtypes, lib.ast_abi_version.restype = [], c.c_uint32
    assert lib.ast_abi_version() == 1
    lib.ast_open.argtypes, lib.ast_open.restype = [c.c_char_p, c.c_size_t], Buffer
    lib.ast_request.argtypes, lib.ast_request.restype = [c.c_uint64, c.c_char_p, c.c_size_t], Buffer
    lib.ast_close.argtypes, lib.ast_close.restype = [c.c_uint64], None
    lib.ast_free.argtypes, lib.ast_free.restype = [c.c_void_p, c.c_size_t], None

    def invoke(*handle, refuse=False, **request):
        wire = json.dumps(request, ensure_ascii=False).encode("utf-8")
        reply = (lib.ast_request if handle else lib.ast_open)(*handle, wire, len(wire))
        try:
            assert reply.data and 0 < reply.length < (1 << 20)
            data = c.string_at(reply.data, reply.length)
            if refuse:
                assert reply.status != 0, "Native runtime accepted an unauthorized or stale operation"
                return
            assert reply.status == 0, data
            return json.loads(data)
        finally:
            lib.ast_free(reply.data, reply.length)

    @contextlib.contextmanager
    def opened(path, **grants):
        handle = invoke(path=str(path), **grants)["handle"]
        try:
            yield lambda method, **kwargs: invoke(handle, method=method, **kwargs)
        finally:
            lib.ast_close(handle)

    return opened


@pytest.mark.parametrize("ext,profile", [("asterion", "intelligence"), ("astk", "knowledge"),
                                          ("asta", "asset"), ("astmodel", "model")])
def test_original_to_local_edit_verified_export(runtime, tmp_path, ext, profile):
    # A data field only, not a learned model, Character, or signed native package.
    original, local, output = (tmp_path / f"{stem}.{ext}" for stem in ("Original", "Copie", "Export"))
    start = "Asterion été 📕\r\n測定\t3"
    revised = "Asterion hiver 🎭\n測定\t4"
    with runtime(original, edit=True, create={"id": "Journal", "profile": profile}) as doc:
        blank = doc("inspect")["revision"]
        before = doc("author", expected=blank, objects=[
            {"type": "core:data", "id": "entry", "refs": [], "authority": "editable", "value": start}
        ])["revision"]
    identity = hashlib.sha256(original.read_bytes()).digest()

    with runtime(original) as doc:
        assert doc("presentation", mode="read")["reading"]
        assert doc("viewState")["selected"] == "entry"
        assert not doc("capabilities")["grants"]["edit"]
        assert not doc("capabilities")["grants"]["compute.wasm"]
        assert doc("inspect")["manifest"]["version"] == 2
        doc("edit", expected=before, id="entry", value=revised, refuse=True)
        doc("saveAs", expected=blank, path=str(local), refuse=True)
        assert not local.exists()
        assert doc("saveAs", expected=before, path=str(local))["revision"] == before
    with runtime(local, edit=True) as doc:
        assert doc("inspect")["revision"] == before
        assert doc("object", id="entry")["value"] == start
        after = doc("author", expected=before, edits=[{"id": "entry", "value": revised}])["revision"]
        assert before != after
        doc("edit", expected=before, id="entry", value="stale", refuse=True)
        assert doc("saveAs", expected=after, path=str(output))["revision"] == after
        # The checked Save As must not clobber an existing destination.
        doc("saveAs", expected=after, path=str(original), refuse=True)
    for path, revision, text in [(original, before, start), (local, after, revised), (output, after, revised)]:
        with runtime(path) as doc:
            assert doc("inspect")["revision"] == revision
            assert doc("object", id="entry")["value"] == text
            assert doc("verify")["verified"]
    assert hashlib.sha256(original.read_bytes()).digest() == identity
