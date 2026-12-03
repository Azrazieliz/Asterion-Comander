import hashlib
import json
import subprocess

import pytest

from asterion_remote import dev_backlog, overnight_supervisor
from asterion_remote.repository_context import RepositoryContext
from asterion_remote.repository_retrieval import DIMENSION, RepositoryEmbedding, retrieve
from scripts.control_ai_independent_dev import (
    MAX_PROMPT_CHARS, _attach_repository_evidence, _repository_evidence, _requested_pages,
)


def fixture(tmp_path):
    root = tmp_path / "repo"
    root.mkdir()
    files = {
        "src/task.py": "from .manager import decide\n",
        "src/manager.py": "from .protocol import complete\n\ndef decide(receipt):\n    return complete(receipt)\n",
        "src/protocol.py": "def complete(receipt):\n    return receipt['verified']\n",
        "src/search.py": "def verify_source():\n    return 'result'\n",
        "notes/requirements.md": "Required: preserve verified evidence.\r\nRetain résumé references.\n",
        "unreviewed.py": "def verify_source():\n    return 'unreviewed result'\n",
    }
    for path, value in files.items():
        file = root / path
        file.parent.mkdir(exist_ok=True)
        file.write_bytes(value.encode("utf-8"))

    def git(*args):
        return subprocess.check_output(["git", "-C", str(root), *args], text=True).strip()

    git("init", "-q")
    # The fixture deliberately commits mixed CRLF/LF bytes. Disable host
    # newline conversion for this temporary repository only.
    git("config", "core.autocrlf", "false")
    git("add", ".")
    git("-c", "user.name=Test", "-c", "user.email=test@localhost", "commit", "-qm", "Reviewed repository")
    return root, git("rev-parse", "HEAD"), files


def test_required_originals_and_two_import_hops_survive_retrieval_and_reopen(tmp_path, monkeypatch):
    monkeypatch.setenv("ASTERION_OVERNIGHT_ROOT", str(tmp_path / "state"))
    root, sha, originals = fixture(tmp_path)
    calls = []

    def embed(text):
        calls.append(text)
        relevant = text.startswith("Instruct:") or "verify_source" in text
        return [int(relevant), int(not relevant)] + [0] * (DIMENSION - 2)

    bounds = [{"path": "notes/requirements.md", "first_line": 1, "last_line": 2}]
    options = dict(required=bounds, source_paths=["src/task.py"], limit=1)
    context = RepositoryContext(root, "Control", sha, ["src", "notes"])
    evidence = retrieve(context, "Verify a source change", embed, **options)
    assert evidence["required"][0]["content"] == originals["notes/requirements.md"]
    assert evidence["semantic"][0]["page"]["path"] == "src/search.py"
    assert [(row["page"]["path"], row["depth"]) for row in evidence["dependencies"]] == [
        ("src/manager.py", 1), ("src/protocol.py", 2)]
    assert all("unreviewed" not in call for call in calls)
    assert all(row["page"]["commit"] == sha for row in evidence["dependencies"])
    prompt, receipt = _attach_repository_evidence("Development objective", evidence)
    assert receipt["prompt_sha256"] == hashlib.sha256(prompt.encode()).hexdigest()
    assert json.loads(prompt.split("Repository evidence: ", 1)[1])["required"] == evidence["required"]
    with pytest.raises(ValueError, match="required_repository_context"):
        _attach_repository_evidence("x" * MAX_PROMPT_CHARS, evidence)
    (root / "notes/requirements.md").write_text("Uncommitted replacement", encoding="utf-8")
    calls.clear()
    reopened = RepositoryContext(root, "Control", sha, ["src", "notes"])
    assert retrieve(reopened, "Verify a source change", embed, **options) == evidence
    assert len(calls) == 1 and calls[0].startswith("Instruct:")
    response = json.dumps({"read_sources": [{"path": "src/protocol.py", "first_line": 2, "last_line": 2}]})
    assert _requested_pages(response, reopened)[0]["content"] == "    return receipt['verified']\n"
    with pytest.raises(ValueError, match="outside_reviewed"):
        _requested_pages(response.replace("src/protocol.py", "unreviewed.py"), reopened)
    with pytest.raises(ValueError, match="loopback"):
        RepositoryEmbedding("https://example.org:443/v1/embeddings")
    changed_requirement = {"work-item": {"scopes": ["src", "notes"],
                            "required": [{**bounds[0], "sha256": "0" * 64}]}}
    with pytest.raises(ValueError, match="mandatory_repository_source_changed_since_review"):
        _repository_evidence(root, {"task_id": "work-item", "goal": "Verify a source change",
                             "verified_parent_commit": sha, "target_path": "src/task.py"},
                             changed_requirement, embed)


def test_leading_file_keeps_strong_second_page_and_remaining_budget(tmp_path, monkeypatch):
    monkeypatch.setenv("ASTERION_OVERNIGHT_ROOT", str(tmp_path / "state"))
    root, _, _ = fixture(tmp_path)
    (root / "src/search.py").write_bytes(
        ("def primary():\n    return 'leading'\n" + "\n" * 30 +
         "def second():\n    return 'follow-up'\n").encode("utf-8"))
    subprocess.run(["git", "-C", str(root), "-c", "user.name=Test", "-c", "user.email=test@localhost",
                    "commit", "-qam", "Extend reviewed source"], check=True)
    context = RepositoryContext(root, "Control", None, ["src/search.py", "src/protocol.py"])

    def embed(text):
        if text.startswith("Instruct:") or "leading" in text:
            scores = [1, 0]
        elif "follow-up" in text:
            scores = [0.8, 0.6]
        else:
            scores = [0.2, 0.98]
        return scores + [0] * (DIMENSION - 2)

    evidence = retrieve(context, "Find the source", embed, limit=2)
    assert [row["page"]["path"] for row in evidence["semantic"]] == ["src/search.py", "src/protocol.py"]
    [additional] = evidence["additional_semantic_pages"]
    assert additional["page"] == context.read("src/search.py", 33, 34)

    baseline = {key: value for key, value in evidence.items() if key != "additional_semantic_pages"}
    baseline_prompt, baseline_receipt = _attach_repository_evidence("Objective", baseline)
    _, receipt = _attach_repository_evidence("Objective", evidence)
    assert receipt["included"] == [*baseline_receipt["included"], additional]
    full_objective = "Objective" + "x" * (MAX_PROMPT_CHARS - len(baseline_prompt))
    _, tight_receipt = _attach_repository_evidence(full_objective, evidence)
    assert tight_receipt["included"] == baseline_receipt["included"]
    assert [row["sha256"] for row in tight_receipt["outside_active_context"]] == [additional["page"]["sha256"]]


def test_preview_preserves_atomic_cycle_reservation(tmp_path, monkeypatch):
    monkeypatch.setenv("ASTERION_OVERNIGHT_ROOT", str(tmp_path / "state"))
    overnight_supervisor.create("cycle-probe", "Control", "requirements", "Implement and verify the objective",
                                provider="pc_local")
    dev_backlog.seed("cycle-probe", [{"id": "work-item", "priority": 0, "component": "Source",
        "goal": "Preserve exact path and revision", "target_path": "scripts/a.py"}])
    preview = dev_backlog.preview_pending("cycle-probe")
    assert preview["state"] == "pending" and preview["attempt"] == 0
    actual = dev_backlog.claim("cycle-probe")
    assert actual["task_id"] == preview["task_id"] and actual["attempt"] == 1
    assert dev_backlog.preview_pending("cycle-probe") is None


def test_pretrained_rank_fusion_preserves_exact_source_and_required_evidence(tmp_path, monkeypatch):
    from asterion_remote.repository_reranker import fuse, TOP_K
    monkeypatch.setenv("ASTERION_OVERNIGHT_ROOT",str(tmp_path/"state"))
    root,sha,originals=fixture(tmp_path)
    def embed(text):
        # Ties exercise stable input order rather than simulated model quality.
        return [1]+[0]*(DIMENSION-1)
    class FixtureReranker:
        def provenance(self):return {"fixture_only":True}
        def __call__(self,query,passages):
            return [{"score":100.0 if "verify_source" in p else -1.0,
                     "pair_tokens_before_truncation":18,"ranking_input_truncated":False} for p in passages]
    context=RepositoryContext(root,"Control",sha,["src","notes"])
    bounds=[{"path":"notes/requirements.md","first_line":1,"last_line":2}]
    evidence=retrieve(context,"Verify source change",embed,required=bounds,source_paths=["src/task.py"],
                      reranker=FixtureReranker(),limit=3)
    assert evidence["reranker"]=={"fixture_only":True}
    assert evidence["required"][0]["content"]==originals["notes/requirements.md"]
    assert all(row["basis"]=="neural_reranked" for row in evidence["semantic"])
    assert all(row["page"]["content"]==context.read(row["page"]["path"],row["page"]["first_line"],row["page"]["last_line"])["content"]
               for row in evidence["semantic"])
    assert all("unreviewed" not in row["page"]["path"] for row in evidence["semantic"])
    assert any(row["page"]["path"]=="src/search.py" for row in evidence["semantic"])
    prompt,receipt=_attach_repository_evidence("Development objective",evidence)
    assert receipt["reranker"]=={"fixture_only":True}
    assert hashlib.sha256(prompt.encode()).hexdigest()==receipt["prompt_sha256"]
    ranked=[(1-i*.01,{"content":"source"+str(i)}) for i in range(20)]
    calls=[]
    def ranker(query,passages):
        calls.extend(passages)
        return [{"score":float(i),"pair_tokens_before_truncation":513,"ranking_input_truncated":True}
                for i in range(len(passages))]
    result=fuse("query",ranked,ranker)
    assert len(result)==TOP_K and calls==["source"+str(i) for i in range(TOP_K)]
    assert {row["page"]["content"] for row in result}==set(calls)
    assert all(row["cross_encoder"]["ranking_input_truncated"] for row in result)
    with pytest.raises(RuntimeError,match="count_mismatch"):
        fuse("query",ranked,lambda *args:[])
    with pytest.raises(ValueError,match="invalid_reranker_observation"):
        fuse("query",ranked,lambda *args:[{"score":float("nan"),"pair_tokens_before_truncation":1,
                                           "ranking_input_truncated":False}]*TOP_K)


def test_source_expansion_preserves_new_reviewed_spans_and_bounds_recovery():
    from scripts.control_ai_independent_dev import _source_expansion_plan
    old = {"path": "src/a.py", "first_line": 1, "last_line": 4, "content": "old"}
    new = {"path": "src/b.py", "first_line": 2, "last_line": 7, "content": "new"}
    overlap = {"path": "src/a.py", "first_line": 3, "last_line": 8, "content": "overlap"}
    seen = {("src/a.py", 1, 4)}
    assert _source_expansion_plan([old, new, new, overlap], seen, 0) == ([new, overlap], None)
    assert seen == {("src/a.py", 1, 4)}  # planning is side-effect-free
    assert _source_expansion_plan([old, old], seen, 1) == ([], "source_already_provided")
    assert _source_expansion_plan([new], seen, 2) == ([], "source_read_budget_exhausted")
