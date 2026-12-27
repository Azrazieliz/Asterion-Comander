"""Exact local continuation transport; one source control node per explicit step."""
import argparse, hashlib, json, sqlite3, sys
from pathlib import Path
from contextlib import closing
from system import run
from interfaces import shape
raw=Path(__file__).with_name("checkpoint_contract.json").read_bytes()
if hashlib.sha256(raw).hexdigest()!=EXPECTED_CHECKPOINT_SHA:raise ValueError("checkpoint source contract changed")
contract=json.loads(raw)
def encode(v):return json.dumps(v,ensure_ascii=False,allow_nan=False,sort_keys=True,separators=(",",":"))
def connect(path):
    db=sqlite3.connect(path,timeout=30,isolation_level=None)
    db.execute("PRAGMA synchronous=FULL")
    db.execute("CREATE TABLE IF NOT EXISTS checkpoint_jobs (id TEXT PRIMARY KEY,contract TEXT NOT NULL,revision INTEGER NOT NULL,public TEXT NOT NULL,continuation TEXT NOT NULL)")
    return db
def validate(value):
    if not shape(contract["continuation"],value) or (value["pc"]==0)!=value["complete"]:
        raise ValueError("invalid exact original control continuation")
def load(db,job):
    row=db.execute("SELECT contract,revision,public,continuation FROM checkpoint_jobs WHERE id=?",(job,)).fetchone()
    if row is None:raise ValueError("unknown checkpoint job")
    if row[0]!=EXPECTED_CHECKPOINT_SHA:raise ValueError("checkpoint belongs to another original control contract")
    public=json.loads(row[2]);state=json.loads(row[3]);validate(state)
    if not shape(contract["publicInput"],public):raise ValueError("persisted original public input changed shape")
    return row,public,state
def initialize(path,job,public):
    if not shape(contract["publicInput"],public):raise ValueError("original typed public input required")
    initial={k:public[k] for k in contract["initialStateFields"]} if "initialStateFields" in contract else public[contract["initialStateField"]]
    state={"pc":contract["entry"],"state":initial,"complete":False};validate(state)
    with closing(connect(path)) as db:
        db.execute("BEGIN IMMEDIATE")
        try:
            row=db.execute("SELECT contract,public FROM checkpoint_jobs WHERE id=?",(job,)).fetchone()
            if row:
                if row!=(EXPECTED_CHECKPOINT_SHA,encode(public)):raise ValueError("job original immutable input conflicts")
            else:db.execute("INSERT INTO checkpoint_jobs VALUES(?,?,0,?,?)",(job,EXPECTED_CHECKPOINT_SHA,encode(public),encode(state)))
            db.execute("COMMIT")
        except Exception:db.execute("ROLLBACK");raise
    return snapshot(path,job)
def snapshot(path,job):
    with closing(connect(path)) as db:row,_,state=load(db,job)
    return {"job":job,"revision":row[1],"continuation":state}
def advance(path,job):
    with closing(connect(path)) as db:prior,public,state=load(db,job)
    if state["complete"]:return {"job":job,"revision":prior[1],"continuation":state,"status":"complete"}
    try:next_state=run({"public":public,"continuation":state})
    except (ValueError,TypeError,ArithmeticError,KeyError,IndexError) as e:
        return {"job":job,"revision":prior[1],"continuation":state,"status":"source-step-rejected","error":type(e).__name__}
    validate(next_state)
    node=next(r["node"] for r in contract["actualSourceControlNodeGraph"] if r["pc"]==state["pc"])
    allowed=[node["successor"]] if "successor" in node else [node["trueSuccessor"],node["falseSuccessor"]]
    if next_state["pc"] not in allowed:raise ValueError("actual source step escaped original control graph")
    with closing(connect(path)) as db:
        db.execute("BEGIN IMMEDIATE")
        try:
            current,_,_=load(db,job)
            if current!=prior:
                db.execute("ROLLBACK");return {"job":job,"status":"stale-no-commit","requiresExplicitRetry":True}
            updated=db.execute("UPDATE checkpoint_jobs SET revision=revision+1,continuation=? WHERE id=? AND revision=?",(encode(next_state),job,prior[1]))
            if updated.rowcount!=1:raise RuntimeError("checkpoint revision conflict")
            db.execute("COMMIT")
        except Exception:db.execute("ROLLBACK");raise
    return {"job":job,"revision":prior[1]+1,"continuation":next_state,"status":"complete" if next_state["complete"] else "advanced"}
def main():
    parser=argparse.ArgumentParser();parser.add_argument("--db",required=True);parser.add_argument("action",choices=("initialize","step","snapshot"));parser.add_argument("job");a=parser.parse_args()
    if not a.job:parser.error("explicit checkpoint job identity required")
    result=initialize(a.db,a.job,json.load(sys.stdin)) if a.action=="initialize" else advance(a.db,a.job) if a.action=="step" else snapshot(a.db,a.job)
    print(encode(result))
if __name__=="__main__":main()
