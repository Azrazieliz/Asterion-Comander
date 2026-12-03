"""Retrieve original reviewed Git pages with Control's pinned neural retriever."""
from __future__ import annotations

import ast
import base64
from collections import deque
from contextlib import closing
import hashlib
import json
import math
from pathlib import Path, PurePosixPath
import struct
import urllib.parse
import urllib.request

from . import overnight_supervisor
from .local_model_provider import _NoRedirect


MODEL = "Qwen/Qwen3-Embedding-0.6B@97b0c614be4d77ee51c0cef4e5f07c00f9eb65b3"
GGUF_SHA256 = "06507c7b42688469c4e7298b0a1e16deff06caf291cf0a5b278c308249c3e439"
MODEL_ALIAS = "asterion-repository-qwen3-embedding"
CENTER_SHA256 = "b0679c2cb4c3a36c016c628f9887414d198b796c6082be4a1ca9281d2b28d973"
DIMENSION = 1024
_VECTOR = struct.Struct(f"<{DIMENSION}f")
_VECTOR_ID = hashlib.sha256((GGUF_SHA256 + CENTER_SHA256).encode("ascii")).hexdigest()
_QUERY = ("Instruct: Retrieve the exact source code function implementing the described software behavior.\n"
          "Query: ")


def _unit(values):
    if (len(values) != DIMENSION or
            any(type(value) not in (int, float) or not math.isfinite(value) for value in values)):
        raise ValueError("invalid_repository_embedding")
    norm = math.hypot(*values)
    if not norm or not math.isfinite(norm):
        raise ValueError("invalid_repository_embedding_norm")
    return tuple(value / norm for value in values)


class RepositoryEmbedding:
    """Query an owner-configured local native service using the reviewed weights."""

    def __init__(self, endpoint):
        address = urllib.parse.urlsplit(endpoint)
        if (address.scheme != "http" or address.hostname not in {"127.0.0.1", "::1"} or
                address.path != "/v1/embeddings" or not address.port or
                address.username is not None or address.password is not None or
                address.query or address.fragment):
            raise ValueError("repository_embedding_endpoint_must_be_loopback")
        self.endpoint = endpoint
        self.opener = urllib.request.build_opener(urllib.request.ProxyHandler({}), _NoRedirect())
        calibration = json.loads(Path(__file__).with_name("repository_embedding_calibration.json")
                                 .read_text(encoding="utf-8"))
        center = base64.b64decode(calibration["center_f32le_base64"], validate=True)
        if hashlib.sha256(center).hexdigest() != CENTER_SHA256:
            raise ValueError("repository_embedding_calibration_changed")
        self.center = _VECTOR.unpack(center)

    def __call__(self, content):
        request = urllib.request.Request(
            self.endpoint, data=json.dumps({"model": MODEL_ALIAS, "input": content},
                                           ensure_ascii=False).encode("utf-8"),
            headers={"Content-Type": "application/json"}, method="POST")
        with self.opener.open(request, timeout=45) as response:
            raw = response.read(128_001)
        if len(raw) > 128_000:
            raise ValueError("repository_embedding_response_too_large")
        value = json.loads(raw)
        if (not isinstance(value, dict) or value.get("model") != MODEL_ALIAS or
                not isinstance(value.get("data"), list) or len(value["data"]) != 1):
            raise ValueError("repository_embedding_model_mismatch")
        row = value["data"][0]
        if not isinstance(row, dict) or row.get("index") != 0 or not isinstance(row.get("embedding"), list):
            raise ValueError("invalid_repository_embedding_response")
        raw_vector = _unit(row["embedding"])
        return _unit(tuple(value - mean for value, mean in zip(raw_vector, self.center)))


def _modules(path, text):
    """Resolve Python import names without running any reviewed or candidate code."""
    try:
        tree = ast.parse(text, filename=path)
    except SyntaxError:
        return set()
    package = PurePosixPath(path).parts[:-1]
    modules = set()
    for node in ast.walk(tree):
        if isinstance(node, ast.Import):
            modules.update(tuple(alias.name.split(".")) for alias in node.names)
        elif isinstance(node, ast.ImportFrom):
            if node.level > len(package) + 1:
                continue
            prefix = package[:len(package) - node.level + 1] if node.level else ()
            name = prefix + tuple(node.module.split(".") if node.module else ())
            modules.add(name)
            modules.update(name + (alias.name,) for alias in node.names if alias.name != "*")
    return modules - {()}


def _dependencies(path, text, paths):
    if not path.endswith(".py"):
        return []
    result = set()
    for module in _modules(path, text):
        stem = "/".join(module)
        matches = {stem + ".py", stem + "/__init__.py"} & paths
        if len(matches) == 1:
            result.update(matches)
    return sorted(result - {path})


def _score(query, vector):
    return math.fsum(left * right for left, right in zip(query, vector))


def _page_vector(db, page, embed):
    # Reuse immutable page embeddings across candidate commits and process restarts.
    # Cache identity includes the actual GGUF used with the unmodified source text.
    key = (_VECTOR_ID, page["sha256"])
    row = db.execute("SELECT vector FROM repository_embeddings WHERE model_sha=? AND page_sha=?", key).fetchone()
    if row is None:
        vector = _VECTOR.pack(*_unit(embed(page["content"])))
        db.execute("INSERT OR IGNORE INTO repository_embeddings VALUES (?, ?, ?)",
                   (*key, vector))
    else:
        vector = row["vector"]
    return _unit(_VECTOR.unpack(vector))


def retrieve(context, query, embed, *, required=(), source_paths=(), limit=4, reranker=None):
    """Return mandatory exact pages and supplementary semantic and import evidence."""
    if not isinstance(query, str) or not query.strip() or type(limit) is not int or not 1 <= limit <= 12:
        raise ValueError("invalid_repository_retrieval_request")
    originals = [context.read(**ref) for ref in required]
    original_spans = {(page["path"], page["first_line"], page["last_line"]) for page in originals}
    catalog = context.catalog()["files"]
    paths = {name for name, entry in catalog.items() if entry["category"] != "other"} | set(source_paths)
    if not set(source_paths) <= catalog.keys():
        raise ValueError("development_targets_outside_reviewed_retrieval_scope")
    query_vector = _unit(embed(_QUERY + query))
    by_path = {}
    links = {}
    with closing(overnight_supervisor._db()) as db:
        db.execute("""CREATE TABLE IF NOT EXISTS repository_embeddings (
                      model_sha TEXT NOT NULL, page_sha TEXT NOT NULL, vector BLOB NOT NULL,
                      PRIMARY KEY (model_sha, page_sha))""")

        for path in sorted(paths):
            pages = list(context.pages(path))
            links[path] = _dependencies(path, "".join(page["content"] for page in pages), paths)
            if path in source_paths:
                continue
            by_path[path] = sorted(
                ((round(_score(query_vector, _page_vector(db, page, embed)), 8), page)
                 for page in pages if (path, page["first_line"], page["last_line"]) not in original_spans),
                key=lambda row: (-row[0], row[1]["first_line"]))
    ranked = sorted(
        (rows[0] for rows in by_path.values() if rows),
        key=lambda row: (-row[0], row[1]["path"], row[1]["first_line"]))
    if reranker is None:
        semantic = [{"basis": "neural", "score": score, "page": page} for score, page in ranked[:limit]]
        ranking_provenance={}
    else:
        from .repository_reranker import fuse
        semantic=fuse(query,ranked,reranker)[:limit]
        ranking_provenance={"reranker":reranker.provenance()}
    additional_semantic_pages = []
    if semantic and semantic[0]["page"]["path"] == ranked[0][1]["path"]:
        # Preserve the distinct-file ranking and retain a second exact page
        # when it outranks the best competing file.
        leading_pages = by_path[semantic[0]["page"]["path"]]
        if len(leading_pages) > 1:
            score, page = leading_pages[1]
            if len(ranked) == 1 or score > ranked[1][0]:
                additional_semantic_pages.append({"basis": "neural", "score": score, "page": page})
    anchors = list(dict.fromkeys([*source_paths, *(row["page"]["path"] for row in semantic)]))
    explored = set(anchors)
    frontier = deque((path, 0) for path in anchors)
    edges = []
    dependencies = []
    while frontier:
        source, depth = frontier.popleft()
        if depth == 2:
            continue
        for destination in links[source]:
            edges.append({"from": source, "to": destination, "depth": depth + 1})
            if destination in explored:
                continue
            explored.add(destination)
            frontier.append((destination, depth + 1))
            if by_path.get(destination):
                score, page = by_path[destination][0]
                dependencies.append({"basis": "python_import", "score": score,
                                     "from": source, "depth": depth + 1, "page": page})
    return {"project": context.project, "commit": context.commit, "model": MODEL,
            "gguf_sha256": GGUF_SHA256, "calibration_sha256": CENTER_SHA256,
            "required": originals, "semantic": semantic,
            "additional_semantic_pages": additional_semantic_pages,
            "dependencies": dependencies, "dependency_edges": edges, **ranking_provenance}
