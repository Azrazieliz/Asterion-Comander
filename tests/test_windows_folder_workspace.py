"""The native Windows folder workspace reuses the actual paired folder API."""
import hashlib
from pathlib import Path
from fastapi.testclient import TestClient
from asterion_remote import app as desktop
from asterion_remote import folder_operations as operations
from asterion_remote import windows_reverse_rpc


def test_native_windows_folder_prepare_and_restore_api(tmp_path,monkeypatch):
    root=tmp_path/"authorized";root.mkdir()
    source=root/"project";source.mkdir()
    (source/"empty").mkdir();(source/"deep").mkdir()
    (source/"deep"/"é !.txt").write_bytes(b"native folder contents")
    staging=root/"stage";staging.mkdir()
    destination=root/"restore";destination.mkdir()
    class Immediate:
        def submit(self,fn,*args):fn(*args)
    monkeypatch.setattr(operations,"_worker",Immediate())
    monkeypatch.setattr(operations,"_active",{})
    monkeypatch.setattr(desktop,"ROOT",root)
    monkeypatch.setattr(desktop,"EXTRA_ROOTS",[])
    monkeypatch.setenv("ASTERION_DIAGNOSTIC_ROOT",str(tmp_path/"journal"))
    token="folder-native-fixture-"+("x"*40)
    monkeypatch.setenv("ASTERION_API_TOKEN",token)
    headers={"Authorization":"Bearer "+token}
    client=TestClient(desktop.app)
    api="/api/v1/phone/folder-operations"
    request={"request_id":"a"*32,"action":"prepare","source_path":"project","destination_folder":"stage"}
    assert client.post(api,json=request).status_code==401
    prepared=client.post(api,json=request,headers=headers)
    assert prepared.status_code==200
    row=prepared.json();result=row["result"]
    assert row["id"]==request["request_id"] and row["state"]=="completed"
    assert row["worker_active"] is False and row["replay_allowed"] is False
    assert result["verified"] is True and result["files"]==1 and result["directories"]==3
    archive=Path(result["bundle_path"])
    assert archive.parent==staging and archive.name.endswith(".control-folder.zip")
    assert hashlib.sha256(archive.read_bytes()).hexdigest()==result["bundle_sha256"]
    assert client.get(api+"/"+row["id"],headers=headers).json()["result"]==result
    assert client.post(api,json=request,headers=headers).json()["result"]==result
    assert len(list(staging.iterdir()))==1
    restored=client.post(api,json={"request_id":"b"*32,"action":"restore",
        "source_path":str(archive),"destination_folder":"restore"},headers=headers).json()
    assert restored["state"]=="completed" and restored["result"]["verified"] is True
    assert (destination/"project"/"deep"/"é !.txt").read_bytes()==b"native folder contents"
    assert (destination/"project"/"empty").is_dir()
    assert windows_reverse_rpc.allowed("POST",api)
    assert windows_reverse_rpc.allowed("GET",api+"/"+row["id"])
    assert windows_reverse_rpc.allowed("POST",api+"/"+row["id"]+"/cancel")


def test_native_windows_folder_ui_only_offers_verified_exact_bundle(tmp_path):
    import shutil
    import subprocess
    java=shutil.which("java")
    if java is None:
        import pytest
        pytest.skip("JVM unavailable")
    source=(Path(__file__).resolve().parents[1]/"android/app/src/main/java/com/asterion/control/WindowsFolderWorkspace.java").read_text()
    # Execute the actual production receipt validator as a pure component,
    # substituting only the JSONObject storage boundary, not the validator.
    phase=source[source.index('  private static final Set<String> PHASES='):source.index('  interface Rpc')]
    validator=source[source.index('  private static long count('):source.index('  private void accept(')]
    harness=tmp_path/"FolderReceiptHarness.java"
    harness.write_text("""import java.util.*;
public class FolderReceiptHarness {
 static final class JSONObject {
   final Map<String,Object> v=new HashMap<>();
   JSONObject put(String k,Object x){v.put(k,x);return this;}
   Object get(String k){if(!v.containsKey(k))throw new IllegalStateException(k);return v.get(k);}
   String getString(String k){return (String)get(k);}
   JSONObject getJSONObject(String k){return (JSONObject)get(k);}
 }
"""+phase+validator+"""
 static void check(boolean b){if(!b)throw new AssertionError();}
 static void refused(JSONObject row,String id,String action)throws Exception{
   try{verifiedBundle(row,id,action);throw new AssertionError("invalid receipt accepted");}
   catch(IllegalStateException expected){}
 }
 public static void main(String[] args)throws Exception{
   String id="a".repeat(32),path="C:/stage/Control-"+id+".control-folder.zip";
   JSONObject proof=new JSONObject().put("verified",true).put("root","project").put("files",1)
      .put("directories",2).put("bytes",3).put("bundle_path",path).put("bundle_bytes",500)
      .put("bundle_sha256","b".repeat(64));
   JSONObject row=new JSONObject().put("id",id).put("action","prepare").put("replay_allowed",false)
      .put("state","completed").put("phase_bytes",3).put("worker_active",false).put("result",proof);
   check(path.equals(verifiedBundle(row,id,"prepare")));
   refused(row,"c".repeat(32),"prepare");
   row.put("worker_active",true);check(verifiedBundle(row,id,"prepare")==null);
   row.put("worker_active",false).put("state","verifying");check(verifiedBundle(row,id,"prepare")==null);
   row.put("state","completed");proof.put("bundle_sha256","wrong");refused(row,id,"prepare");
   proof.put("bundle_sha256","b".repeat(64)).put("bytes",4);refused(row,id,"prepare");
   proof.put("bytes",3);row.put("replay_allowed",true);refused(row,id,"prepare");
 }
}
""")
    subprocess.run([java,str(harness)],check=True,timeout=20)
