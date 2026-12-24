"""Generate isolated Python service-run receipts for the Java bridge regression."""
import copy
import hashlib
import json
import sqlite3
import sys
import tempfile
from pathlib import Path
sys.path.insert(0, str(Path(__file__).resolve().parents[2]))
from asterion_remote import service_skills as skills, intelligence_services as services, skill_studio
LIMIT = "a" * 64
class EchoArgs(services.Args):
    value: str
class FixtureService:
    ident = "fixture.echo"
    access = "local-read"
    args = EchoArgs
    def __init__(self):
        self.calls = []
        self.fail_at = 0
    def descriptor(self):
        return {"revision": LIMIT}
    def run(self, args):
        self.calls.append(args.value)
        if len(self.calls) == self.fail_at:
            raise ValueError("fixture failure")
        return {"text": args.value, "parts": [None, True, 1.25, {"src": "fixture"}]}
def main(out):
    service = FixtureService()
    services.BY_ID[service.ident] = service
    steps = [
        {"id": "first", "capability": service.ident, "revision": LIMIT, "bindings": {"value": {"input": "word"}}},
        {"id": "second", "capability": service.ident, "revision": LIMIT,
         "bindings": {"value": {"result": {"step": "first", "path": "/payload/text"}}}},
    ]
    workflow = {"schema": skills.SCHEMA, "externalEffectsAuthorized": False,
                "inputSchema": {"type": "object", "properties": {"word": {"type": "string"}}, "required": ["word"]},
                "steps": steps}
    doc = {"kind": "service-workflow", "workflow": workflow}
    revision = hashlib.sha256(skill_studio._canonical(doc).encode("utf-8")).hexdigest()
    entry = {"state": "approved", "version": 1, "sha256": revision, "approved_ms": 123, "definition": doc}
    skill_studio.details = lambda _: entry
    out.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="skill-bridge-") as tmp:
        dbpath = str(Path(tmp) / "skills.sqlite")
        def db():
            con = sqlite3.connect(dbpath, isolation_level=None)
            con.row_factory = sqlite3.Row
            return con
        skill_studio._db = db
        con = db()
        con.execute("CREATE TABLE skills (id TEXT, version INTEGER, sha256 TEXT, executions INTEGER)")
        con.execute("INSERT INTO skills VALUES (?, ?, ?, 0)", ("fixture", 1, revision))
        con.commit()
        con.close()
        def emit(name, run, valid):
            vector = {"run": run, "steps": steps, "skillId": "fixture", "revision": revision,
                      "version": 1, "requestId": run["requestId"], "valid": valid}
            (out / (name + ".json")).write_text(json.dumps(vector, ensure_ascii=False), encoding="utf-8")
        word = "\u03a9\u00e9\u4e2d\u6587"
        inputs = {"word": word}
        good = skills.run("fixture", revision, 1, 123, "fixture-run-01", inputs)
        assert good["state"] == "observed" and len(good["observations"]) == 2
        assert service.calls == [word, word]
        assert skills.run("fixture", revision, 1, 123, "fixture-run-01", inputs) == good
        assert service.calls == [word, word]
        emit("observed", good, True)
        broken = copy.deepcopy(good)
        broken["observations"][0]["observation"]["payload"]["text"] = "mismatch"
        emit("changed-payload", broken, False)
        broken = copy.deepcopy(good)
        broken["observations"].reverse()
        emit("reordered", broken, False)
        broken = copy.deepcopy(good)
        broken["observations"].pop()
        emit("incomplete-observed", broken, False)
        service.calls.clear()
        service.fail_at = 2
        stopped = skills.run("fixture", revision, 1, 123, "fixture-run-02", inputs)
        assert stopped["state"] == "stopped" and len(stopped["observations"]) == 1
        emit("stopped-prefix", stopped, True)
        print("generated Python service receipts")
if __name__ == "__main__":
    main(Path(sys.argv[1]))