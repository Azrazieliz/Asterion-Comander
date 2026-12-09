"""Source-linked context built from approved committed parts of an Asterion repository."""
from __future__ import annotations

import ast
import hashlib
import io
import os
from pathlib import Path, PurePosixPath
import re
import subprocess

from .independent_dev_executor import verified_commit


_DOCUMENT_SUFFIXES = {".md", ".rst", ".txt"}
_SOURCE_SUFFIXES = {".py", ".java", ".kt", ".cpp", ".h", ".rs", ".js", ".ts", ".sql"}
_BUILD_SUFFIXES = {".yml", ".yaml", ".gradle", ".kts", ".ps1", ".sh", ".toml"}
_SYMBOL = re.compile(r"^\s*(?:(?:public|private|internal|final|abstract|static|open)\s+)*"
                     r"(?:class|interface|enum(?:\s+class)?|object|def|fun|struct|trait)\s+([\w]+)", re.M)


def _reference(value):
    if not isinstance(value, str) or not value or "\\" in value or "\0" in value:
        raise ValueError("invalid_repository_reference")
    path = PurePosixPath(value)
    if path.is_absolute() or ".." in path.parts or path.as_posix() != value or value == ".":
        raise ValueError("invalid_repository_reference")
    return path


class RepositoryContext:
    """Keep scope and revision immutable. A refresh creates a separate revision."""

    def __init__(self, root, project, revision, scopes):
        self.root = Path(root).resolve(strict=True)
        self.project = project
        self.commit = verified_commit(self.root, revision)
        approved = tuple(_reference(scope) for scope in scopes)
        if not approved:
            raise ValueError("reviewed_repository_scopes_required")
        tree = self._git("ls-tree", "-r", "-z", self.commit, "--",
                         *(f":(literal){path.as_posix()}" for path in approved))
        files = {}
        for item in tree.split(b"\0"):
            if not item:
                continue
            metadata, raw_path = item.split(b"\t", 1)
            mode, kind, blob = metadata.decode("ascii").split()
            path = _reference(raw_path.decode("utf-8"))
            if kind != "blob" or mode not in {"100644", "100755"}:
                continue
            if not any(path == scope or scope in path.parents for scope in approved):
                raise ValueError("repository_catalog_outside_scope")
            suffix = path.suffix.lower()
            category = ("source" if suffix in _SOURCE_SUFFIXES else
                        "documentation" if suffix in _DOCUMENT_SUFFIXES else
                        "build" if suffix in _BUILD_SUFFIXES else
                        "other")
            files[path.as_posix()] = {"category": category, "blob": blob}
        self._files = files

    def _git(self, *args):
        return subprocess.run(["git", "-C", str(self.root), *args],
                              stdout=subprocess.PIPE, stderr=subprocess.PIPE,
                              check=True, timeout=40,env={**os.environ,"GIT_TERMINAL_PROMPT":"0","GIT_OPTIONAL_LOCKS":"0"}).stdout

    def verify_branch(self,branch):
        if not isinstance(branch,str) or not re.fullmatch(r"[A-Za-z0-9][A-Za-z0-9_.\-/]{0,159}",branch):
            raise ValueError("invalid_exact_branch")
        ref="refs/heads/"+branch
        try:
            self._git("check-ref-format",ref)
            actual=self._git("rev-parse","--verify",ref).decode("ascii").strip()
        except subprocess.CalledProcessError as exc:
            raise ValueError("branch_unavailable") from exc
        if actual!=self.commit:raise ValueError("branch_revision_changed")
        return ref

    def catalog_page(self,after="",limit=100,category=None):
        if type(limit) is not int or not 1<=limit<=200:raise ValueError("invalid_catalog_page_limit")
        if after:_reference(after)
        if category not in (None,"source","documentation","build","other"):
            raise ValueError("invalid_catalog_category")
        matching=[path for path,entry in sorted(self._files.items())
                  if path>after and (category is None or entry["category"]==category)]
        paths=matching[:limit]
        return {"project":self.project,"commit":self.commit,
                "items":[{"path":path,**self._files[path]} for path in paths],
                "next_cursor":paths[-1] if len(matching)>limit else None,
                "scope_file_count":len(self._files)}

    def _entry(self, path):
        path = _reference(path).as_posix()
        if path not in self._files:
            raise ValueError("source_outside_reviewed_repository_scope")
        return self._files[path]

    def _content(self, path):
        entry = self._entry(path)
        if int(self._git("cat-file", "-s", entry["blob"])) > 2_000_000:
            raise ValueError("source_requires_external_page_access")
        return self._git("cat-file", "blob", entry["blob"]).decode("utf-8")

    def read(self, path, first_line, last_line):
        entry = self._entry(path)
        if (type(first_line) is not int or type(last_line) is not int or
                not 1 <= first_line <= last_line or last_line - first_line >= 150):
            raise ValueError("request_a_reviewed_source_page")
        lines = io.StringIO(self._content(path)).readlines()
        if last_line > len(lines):
            raise ValueError("source_page_out_of_bounds")
        exact = "".join(lines[first_line - 1:last_line])
        return self._page(path, entry["blob"], first_line, last_line, exact)

    def _page(self, path, blob, first_line, last_line, exact):
        if len(exact.encode("utf-8")) > 16000:
            raise ValueError("request_a_smaller_source_page")
        return {"project": self.project, "commit": self.commit, "path": path, "blob": blob,
                "first_line": first_line, "last_line": last_line, "content": exact,
                "sha256": hashlib.sha256(exact.encode("utf-8")).hexdigest()}

    def pages(self, path):
        """Page through the exact original with bounded native embedding inputs."""
        entry = self._entry(path)
        first = 1
        batch = []
        size = 0
        for line_number, line in enumerate(io.StringIO(self._content(path)), 1):
            length = len(line.encode("utf-8"))
            if batch and (len(batch) == 32 or size + length > 2400):
                yield self._page(path, entry["blob"], first, line_number - 1, "".join(batch))
                first, batch, size = line_number, [], 0
            batch.append(line)
            size += length
        if batch:
            yield self._page(path, entry["blob"], first, first + len(batch) - 1, "".join(batch))

    def catalog(self):
        return {"project": self.project, "commit": self.commit,
                "files": {path: dict(entry) for path, entry in self._files.items()}}

    def symbols(self, path):
        """Find declaration anchors. Inspect the original file for the full implementation."""
        text = self._content(path)
        if PurePosixPath(path).suffix.lower() == ".py":
            try:
                tree = ast.parse(text, filename=path)
            except SyntaxError as error:
                # An invalid committed file cannot establish exact declaration
                # evidence. Expose that limitation instead of matching strings.
                raise ValueError(f"repository_symbol_source_syntax_error:{path}:{error.lineno}") from error
            declarations = (node for node in ast.walk(tree)
                            if isinstance(node, (ast.ClassDef, ast.FunctionDef, ast.AsyncFunctionDef)))
            return [{"name": node.name, "line": node.lineno}
                    for node in sorted(declarations, key=lambda node: (node.lineno, node.col_offset))]
        return [{"name": item.group(1), "line": text.count("\n", 0, item.start(1)) + 1}
                for item in _SYMBOL.finditer(text)]

    def find_symbol(self, name, limit=20):
        """Find exact declaration anchors throughout the reviewed source scope."""
        if not isinstance(name, str) or not name.isidentifier():
            raise ValueError("invalid_repository_symbol_name")
        if type(limit) is not int or not 1 <= limit <= 100:
            raise ValueError("invalid_repository_symbol_limit")
        matches = []
        for path, entry in sorted(self._files.items()):
            if entry["category"] != "source":
                continue
            for symbol in self.symbols(path):
                if symbol["name"] == name:
                    matches.append({**symbol, "path": path, "blob": entry["blob"], "commit": self.commit})
                    if len(matches) == limit:
                        return matches
        return matches
