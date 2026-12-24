"""Actual stripped benign compiled library: original source absent at intake."""
import hashlib
import json
from pathlib import Path
import subprocess
import tempfile
from asterion_remote.artifact_inspection import inspect, control_flow
def verify(temp):
    src=temp/"inventory.c";binary=temp/"inventory.so"
    src.write_text("""
__attribute__((visibility("default"),noinline)) int classify(int v) { if(v < 0) return 0; if(v > 12) return 12; return v; }
__attribute__((visibility("default"),noinline)) int total(const int *values,int n) {
 int sum=0; for(int i=0;i<n;i++) { if(values[i]!=0) sum+=classify(values[i]); } return sum;
}
""")
    subprocess.run(["cc","-O0","-fno-stack-protector","-shared","-fPIC","-Wl,-Bsymbolic","-o",str(binary),str(src)],check=True)
    subprocess.run(["strip","--strip-all",str(binary)],check=True)
    src.unlink()
    original=binary.read_bytes();sha=hashlib.sha256(original).hexdigest();metadata=inspect(binary,sha)
    public={row["name"]:row for row in metadata["interfaces"]["exports"] if row["name"] in ("total","classify")}
    assert set(public)=={"total","classify"},public
    first=min(x["value"] for x in public.values());last=max(x["value"]+x["size"] for x in public.values())
    section=next(s for s in metadata["structures"] if (s["flags"]&4 and s["virtual_address"]<=first and s["virtual_address"]+s["file_bytes"]>=last))
    result=control_flow(binary,sha,section["index"],first-section["virtual_address"],last-first,[public["total"]["value"]])
    assert result["sha256"]==sha and result["reachableBlockCount"]>=6 and result["possibleLoopComponents"],result
    block_addresses={row["address"] for row in result["blocks"] if row["reachableUnderEntryAssumptions"]}
    assert public["classify"]["value"] in block_addresses and any(e["target"]==public["classify"]["value"] for e in result["callEdges"]),result
    assert any(e["kind"]=="taken" for b in result["blocks"] for e in b["successors"]) and any(e["kind"]=="not-taken" for b in result["blocks"] for e in b["successors"]),result
    assert not result["targetExecuted"] and not result["originalSourceRecovered"] and not result["completeProgramGraph"]
    for bad_digest,entries in [("0"*64,[public["total"]["value"]]),(sha,[public["total"]["value"]+2])]:
        try:control_flow(binary,bad_digest,section["index"],first-section["virtual_address"],last-first,entries)
        except ValueError:pass
        else:raise AssertionError("altered identity or invalid instruction start accepted")
    assert binary.read_bytes()==original and not src.exists()
    # Existing route's owner root and exact identity gate, not a generic
    # arbitrary worker command. The only doubled mechanism is fixture root.
    from fastapi import FastAPI,HTTPException
    from fastapi.testclient import TestClient
    from unittest.mock import patch
    from asterion_remote import control_v2_routes,github_bridge
    def owner_path(value):
        if value!=str(binary):raise HTTPException(403,"outside fixture owner scope")
        return binary
    app=FastAPI();app.include_router(control_v2_routes.router);request={"path":str(binary),"expected_sha256":sha,"section":section["index"],"offset":first-section["virtual_address"],"length":last-first,"entry_addresses":[public["total"]["value"]]}
    endpoint="/api/v1/v2/laboratory/artifacts/control-flow";auth={"Authorization":"Bearer "+"A"*40}
    with patch.dict("os.environ",{"ASTERION_API_TOKEN":"A"*40}),patch.object(control_v2_routes,"_authorized_path",owner_path),TestClient(app) as client:
        assert client.post(endpoint,json=request).status_code==401
        assert client.post(endpoint,headers=auth,json={**request,"path":"outside"}).status_code==403
        actual_response=client.post(endpoint,headers=auth,json=request);assert actual_response.status_code==200,actual_response.text;assert actual_response.json()==result
        def relay(route,key,method="GET",body=None,binary=False):return client.request(method,route,headers=auth,json=body).json()
        with patch.object(github_bridge,"pc",relay):
            assert github_bridge.run({"op":"pc_artifact_control_flow","params":request},"A"*40)==result
    return {"actualCompiledStrippedELF":True,"actualSourceAbsentDuringAnalysis":True,"actualDeclaredExports":public,"actualGraph":result,"exactBinaryUnchanged":True,"wrongDigestAndInteriorInstructionRejected":True,"actualAuthenticatedWorkerRouteAndPairedBridge":True,"unauthenticatedAndOutsideOwnerRootRejected":True}
def test_actual_stripped_library(tmp_path):
    verify(tmp_path)
if __name__=="__main__":
    import sys
    with tempfile.TemporaryDirectory() as d:
        result=verify(Path(d));print(json.dumps(result,indent=2))
        if len(sys.argv)>1:Path(sys.argv[1]).write_text(json.dumps(result,indent=2))
