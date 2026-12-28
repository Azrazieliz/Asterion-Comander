"""Read-only view over one actual original persistent revision snapshot."""
import argparse, hashlib, json, math, subprocess, sys
from pathlib import Path
from interfaces import shape
from state_store import read_state

BASE=Path(__file__).resolve().parent
def strict(text):
    def pairs(rows):
        result={}
        for key,value in rows:
            if key in result: raise ValueError("Duplicate original JSON field")
            result[key]=value
        return result
    def real(raw):
        n=float(raw)
        if not math.isfinite(n): raise ValueError("Nonfinite original JSON number")
        return n
    return json.loads(text,object_pairs_hook=pairs,parse_float=real,parse_constant=lambda _:(_ for _ in ()).throw(ValueError("Nonfinite original JSON number")))
def wire(x):return json.dumps(x,ensure_ascii=False,allow_nan=False,separators=(",",":"))
CONTRACT=strict((BASE/"relational_view_contract.json").read_text(encoding="utf-8"))
INITIAL=strict((BASE/"initial_empty_state.json").read_text(encoding="utf-8"))
VIEWS={row["id"]:row for row in CONTRACT["views"]}
for row in CONTRACT["actualViewModuleSourceManifest"]:
    path=(BASE/row["path"]).resolve()
    if BASE not in path.parents or hashlib.sha256(path.read_bytes()).hexdigest()!=row["sha256"]:
        raise ValueError("Exact original view source bytes changed")
def execute(name,arguments,state,timeout=60,extent=16*1024*1024):
    if name not in VIEWS:raise ValueError("Unknown original relational view identity")
    view=VIEWS[name]
    if not shape(view["actualTypedArguments"],arguments):raise ValueError("Original view formal argument mismatch")
    if not shape(CONTRACT["actualOriginalTypedPersistentDataInterface"],state["data"]):raise ValueError("Original persistent view snapshot shape mismatch")
    request={"view":name,"data":state["data"],"arguments":arguments}
    if CONTRACT["actualViewHostMode"]=="python":
        from relational_view_program import solve
        result=solve(request)
    else:
        directory=(BASE/"relational_views").resolve()
        raw=wire(request).encode("utf-8")
        if len(raw)>extent:raise ValueError("Original local view request extent")
        # Fixed source package entry; no shell, user-supplied command or network.
        completed=subprocess.run([sys.executable,str(directory/"cli.py")],input=raw,stdout=subprocess.PIPE,stderr=subprocess.PIPE,cwd=directory,timeout=timeout,check=False)
        if completed.returncode!=0:raise ValueError("Original local view component execution failed: "+completed.stderr.decode("utf-8","replace")[:2000])
        if len(completed.stdout)>extent:raise ValueError("Original local view response extent")
        result=strict(completed.stdout.decode("utf-8"))
    if not shape(view["actualOutputShape"],result):raise ValueError("Actual original view result does not satisfy inferred output interface")
    return {"view":name,"revision":state["revision"],"result":result,"readOnly":True}
def main():
    parser=argparse.ArgumentParser(description="Read-only original relational application view")
    parser.add_argument("--state",required=True);parser.add_argument("--view",required=True);parser.add_argument("--expected-revision",type=int)
    args=parser.parse_args()
    state=read_state(args.state,INITIAL)
    if args.expected_revision is not None and state["revision"]!=args.expected_revision:raise ValueError("Original state revision has changed")
    result=execute(args.view,strict(sys.stdin.read()),state)
    sys.stdout.write(wire(result)+"\n")
if __name__=="__main__":main()
