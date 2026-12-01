"""Independent acceptance for a reviewed cross-file source navigation task."""
import json
from pathlib import Path
import subprocess
import sys

import pytest

from asterion_remote.repository_context import RepositoryContext


def test_cross_file_symbol_navigation(tmp_path):
    def git(*args):
        return subprocess.check_output(["git", "-C", str(tmp_path), *args], text=True).strip()

    git("init", "-q")
    for relative in ("src/a.py", "src/b.py", "hidden/unapproved.py", "src/readme.md"):
        p = tmp_path / relative
        p.parent.mkdir(exist_ok=True)
        p.write_text("\ndef render():\n    return 1\n\ndef éclair():\n    return 2\n", encoding="utf-8")
    git("add", ".")
    git("-c", "user.name=Test", "-c", "user.email=test@localhost", "commit", "-qm", "Source for navigation")
    sha = git("rev-parse", "HEAD")
    context = RepositoryContext(tmp_path, "Fixture", sha, ["src"])
    matches = context.find_symbol("render")
    expected = [{"name": "render", "path": relative, "line": 2, "commit": sha,
                 "blob": git("rev-parse", f"HEAD:{relative}")} for relative in ("src/a.py", "src/b.py")]
    assert matches == expected
    assert context.find_symbol("render", limit=1) == expected[:1]
    assert [record["line"] for record in context.find_symbol("éclair")] == [5, 5]
    for invalid in ("", "render*", "a/b", "1render"):
        with pytest.raises(ValueError):
            context.find_symbol(invalid)
    for invalid in (0, 101, True):
        with pytest.raises(ValueError):
            context.find_symbol("render", limit=invalid)
    result = subprocess.check_output([sys.executable, "-m", "scripts.control_ai_repository_catalog",
                                      "--root", str(tmp_path), "--project", "Fixture", "--commit", sha,
                                      "--scope", "src", "--find-symbol", "render"],
                                     cwd=Path(__file__).resolve().parents[1], text=True)
    assert json.loads(result) == {"project": "Fixture", "commit": sha, "matches": expected}


def test_python_anchors_ignore_docstrings_and_include_async_nested_definitions(tmp_path):
    def git(*args):
        return subprocess.check_output(["git", "-C", str(tmp_path), *args], text=True).strip()

    git("init", "-q")
    source = ('"""\ndef phantom(): pass\n"""\n'
              'class Service:\n'
              '    @staticmethod\n'
              '    async def resolve():\n'
              '        def inner():\n'
              '            return 1\n'
              '        return inner()\n')
    (tmp_path / "module.py").write_text(source, encoding="utf-8")
    git("add", ".")
    git("-c", "user.name=Test", "-c", "user.email=test@localhost", "commit", "-qm", "Structural source")
    context = RepositoryContext(tmp_path, "Fixture", git("rev-parse", "HEAD"), ["module.py"])
    assert context.symbols("module.py") == [
        {"name": "Service", "line": 4}, {"name": "resolve", "line": 6}, {"name": "inner", "line": 7}]
    assert context.find_symbol("phantom") == []
    anchor = context.find_symbol("resolve")[0]
    assert "async def resolve" in context.read(anchor["path"], anchor["line"], anchor["line"])["content"]


def test_invalid_python_reports_unqualified_source(tmp_path):
    def git(*args):
        return subprocess.check_output(["git", "-C", str(tmp_path), *args], text=True).strip()

    git("init", "-q")
    (tmp_path / "broken.py").write_text("def broken(:\n", encoding="utf-8")
    git("add", ".")
    git("-c", "user.name=Test", "-c", "user.email=test@localhost", "commit", "-qm", "Broken source")
    context = RepositoryContext(tmp_path, "Fixture", git("rev-parse", "HEAD"), ["broken.py"])
    with pytest.raises(ValueError, match="repository_symbol_source_syntax_error:broken.py:1"):
        context.find_symbol("broken")
