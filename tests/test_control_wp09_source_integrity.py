"""Bind newly integrated shared code to the same immutable build contract."""
import hashlib
import json
from pathlib import Path
import sys
from types import SimpleNamespace
from unittest.mock import patch

import pytest

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "scripts"))
import verify_control_wp09 as verifier


def fixture(tmp_path):
    shared = tmp_path / "shared"
    shared.mkdir()
    original = b"immutable original\n"
    (shared / "original.rs").write_bytes(original)
    original_id = hashlib.sha1(b"blob " + str(len(original)).encode() + b"\0" + original).hexdigest()
    added = shared / "continuation.rs"
    added.write_bytes(b"new shared implementation\n")
    manifest = {
        "upstreamRevision": "immutable-revision", "upstreamTree": "immutable-tree",
        "integrationPath": "shared", "sourceCorrections": [],
        "sourceAdditions": [{"path": added.name, "mode": "100644",
                             "integratedSha256": hashlib.sha256(added.read_bytes()).hexdigest()}],
    }
    tracked = ["original.rs", added.name]
    path = tmp_path / "manifest.json"

    def git(*args):
        if args == ("rev-parse", "immutable-revision^{tree}"):
            return b"immutable-tree\n"
        if args == ("ls-tree", "-rz", "--full-tree", "immutable-revision"):
            return f"100644 blob {original_id}\toriginal.rs\0".encode()
        if args == ("ls-files", "--stage", "-z", "--", "shared/"):
            return b"".join(("100644 "+original_id+" 0\tshared/" + name + "\0").encode() for name in tracked)
        raise AssertionError(args)

    def run(windows=None):
        path.write_text(json.dumps(manifest))
        with patch.object(verifier, "ROOT", tmp_path), patch.object(verifier, "MANIFEST", path), \
             patch.object(verifier, "git", git), patch.object(verifier.subprocess, "run", return_value=SimpleNamespace(returncode=1, stdout="")):
            return verifier.verify(windows=windows)

    return manifest, tracked, added, run


def test_unchanged_addition_is_verified_and_changed_bytes_are_rejected(tmp_path):
    _, _, added, run = fixture(tmp_path)
    result = run()
    assert result["checkedFiles"] == 1 and result["explicitAdditions"] == 1
    added.write_bytes(b"different implementation\n")
    with pytest.raises(ValueError, match="addition differs"):
        run()


def test_unrecorded_tracked_shared_source_is_rejected(tmp_path):
    _, tracked, _, run = fixture(tmp_path)
    tracked.append("undeclared.rs")
    with pytest.raises(ValueError, match="Unrecorded or missing tracked shared sources"):
        run()


def test_reference_files_cannot_be_reclassified_as_additions(tmp_path):
    manifest, _, _, run = fixture(tmp_path)
    manifest["sourceAdditions"][0]["path"] = "original.rs"
    with pytest.raises(ValueError, match="upstream source addition"):
        run()


def test_addition_path_and_executable_identity_are_preserved(tmp_path):
    manifest, _, added, run = fixture(tmp_path)
    manifest["sourceAdditions"][0]["path"] = "../outside.rs"
    with pytest.raises(ValueError, match="Invalid shared source addition path"):
        run()
    manifest["sourceAdditions"][0]["path"] = added.name
    added.chmod(0o755)
    with pytest.raises(ValueError, match="executable mode"):
        run()


def test_historical_tree_without_additions_remains_compatible(tmp_path):
    manifest, tracked, _, run = fixture(tmp_path)
    manifest.pop("sourceAdditions")
    tracked.remove("continuation.rs")
    assert run()["explicitAdditions"] == 0

def test_windows_binds_git_index_mode_without_fabricating_posix_bits(tmp_path):
    manifest,_,added,run=fixture(tmp_path)
    added.chmod(0o755)
    assert run(windows=True)["explicitAdditions"]==1
    manifest["sourceAdditions"][0]["mode"]="100755"
    with pytest.raises(ValueError,match="Git index mode"):
        run(windows=True)
