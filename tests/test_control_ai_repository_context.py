import subprocess

import pytest

from asterion_remote.repository_context import RepositoryContext


def test_repository_scope_and_source_survive_later_worktree_edits(tmp_path):
    def git(*args):
        return subprocess.check_output(["git", "-C", str(tmp_path), *args], text=True).strip()

    git("init", "-q")
    git("config", "core.autocrlf", "false")
    (tmp_path / "src").mkdir()
    (tmp_path / "docs").mkdir()
    code = tmp_path / "src/service.py"
    code.write_bytes(b'def workflow():\r\n    return "value"\r\n')
    (tmp_path / "docs/reference.md").write_text("## Owner decision\nKeep the source.\n")
    (tmp_path / "other").write_text("outside scope")
    git("add", ".")
    git("-c", "user.name=Test", "-c", "user.email=test@localhost", "commit", "-qm", "Reviewed evidence")
    baseline = git("rev-parse", "HEAD")
    recorded = RepositoryContext(tmp_path, "Test", baseline, ("src", "docs"))
    first = recorded.read("src/service.py", 1, 2)
    assert first["content"].encode() == code.read_bytes()
    assert recorded.symbols("src/service.py") == [{"name": "workflow", "line": 1}]
    assert recorded.catalog()["files"]["docs/reference.md"]["category"] == "documentation"
    code.write_text("uncommitted")
    reopened = RepositoryContext(tmp_path, "Test", baseline, ("src", "docs"))
    assert reopened.read("src/service.py", 1, 2) == first
    with pytest.raises(ValueError, match="outside_reviewed"):
        reopened.read("other", 1, 1)
    with pytest.raises(ValueError, match="invalid_repository_reference"):
        reopened.read("src/../other", 1, 1)
