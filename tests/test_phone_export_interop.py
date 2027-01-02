"""Confined JVM Android export store -> in-memory peer -> Windows receive worker."""
import base64
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess

import pytest
from fastapi import HTTPException

from asterion_remote import native_transfer as transfer, native_transfer_batch as batches
from test_native_transfer_batch import BATCH, DATA, env

SOURCE = Path(__file__).resolve().parents[1] / "android/app/src/main/java/com/asterion/control"

# In-memory documents. No Android picker, provider, service or network.
HOST = {
    "android.net.Uri": 'public class Uri {public String getScheme(){return "content";}}',
    "android.provider.OpenableColumns": """public class OpenableColumns {
    public static final String DISPLAY_NAME="display_name",SIZE="size";
}""",
    "android.database.Cursor": """public class Cursor implements AutoCloseable {
    public static final int FIELD_TYPE_INTEGER=1;
    final String name;final long size;
    public Cursor(String name,long size){this.name=name;this.size=size;}
    public boolean moveToFirst(){return true;}
    public boolean isNull(int col){return false;}
    public String getString(int col){return name;}
    public int getType(int col){return FIELD_TYPE_INTEGER;}
    public long getLong(int col){return size;}
    public void close(){}
}""",
    "android.content.Context": """import android.database.Cursor;
import android.net.Uri;
import java.io.*;
public class Context {
    final File root;final String name;final byte[] data;
    public Context(File root,String name,byte[] data){this.root=root;this.name=name;this.data=data;}
    public static final int MODE_PRIVATE=0;
    public Context getApplicationContext(){return this;}
    public SharedPreferences getSharedPreferences(String name,int mode){return new SharedPreferences();}
    public File getNoBackupFilesDir(){return root;}
    public Context getContentResolver(){return this;}
    public Cursor query(Uri uri,String[] fields,String filter,String[] args,String order){return new Cursor(name,data.length);}
    public InputStream openInputStream(Uri uri){return new ByteArrayInputStream(data);}
}""",
    "android.content.SharedPreferences": """public class SharedPreferences{
    public interface OnSharedPreferenceChangeListener{void onSharedPreferenceChanged(SharedPreferences prefs,String key);}
    public void registerOnSharedPreferenceChangeListener(OnSharedPreferenceChangeListener listener){}
    public void unregisterOnSharedPreferenceChangeListener(OnSharedPreferenceChangeListener listener){}
    public String getString(String k,String d){return d;}
    public boolean getBoolean(String k,boolean d){return d;}
}""",
    "android.util.AtomicFile": """import java.io.*;
import java.nio.file.*;
public class AtomicFile {
    final File file,stage;
    public static String unavailable;
    public AtomicFile(File file){this.file=file;stage=new File(file+".new");}
    public File getBaseFile(){return file;}
    public FileInputStream openRead()throws IOException{
        if(file.getName().equals(unavailable))throw new IOException("Temporary local read failure");
        return new FileInputStream(file);
    }
    public byte[] readFully()throws IOException{return Files.readAllBytes(file.toPath());}
    public FileOutputStream startWrite()throws IOException{return new FileOutputStream(stage);}
    public void failWrite(FileOutputStream s)throws IOException{s.close();}
    public void finishWrite(FileOutputStream s)throws IOException{s.close();Files.move(stage.toPath(),file.toPath());}
    public void delete(){throw new AssertionError("Unexpected cleanup");}
}""",
    "com.asterion.control.ExportHost": """import android.content.Context;
import android.net.Uri;
import java.io.*;
import java.util.List;
import java.nio.charset.StandardCharsets;
import org.json.JSONObject;
final class AgentService {static final String PREF_REMOTE_ENABLED="remote_enabled";static String token(Context c){return "offline-fixture";}}
final class ControlSecurityPolicy {static boolean canRemote(Context c,String m,String p){return false;}}
final class FolderDocuments implements FolderBundle.Tree {
    String rootId;
    FolderDocuments(Context c,Uri uri){throw new AssertionError("No folder operations");}
    public FolderBundle.Node stat(String id){throw new AssertionError();}
    public List<FolderBundle.Node> children(String id){throw new AssertionError();}
    public InputStream read(String id){throw new AssertionError();}
}
final class ExportHost {
    public static void main(String[] args)throws Exception{
        byte[] source=System.in.readAllBytes();
        Context c=new Context(new File(args[0]),args[1],source);
        JSONObject selected=PhoneExportStore.prepare(c,new Uri());
        JSONObject listed=PhoneExportStore.list(c).getJSONArray("exports").getJSONObject(0);
        String id=selected.getString("id");
        JSONObject chunk=PhoneExportStore.chunk(c,new JSONObject().put("export_id",id)
            .put("offset",0).put("length",source.length));
        JSONObject result=new JSONObject().put("listed",listed).put("chunk",chunk).put("id",id)
            .put("same_name",selected.getString("name").equals(listed.getString("name")));
        if(args.length==3){
            Context second=new Context(new File(args[0]),args[2],source);
            String hidden=PhoneExportStore.prepare(second,new Uri()).getString("id");
            android.util.AtomicFile.unavailable=hidden+".json";
            try{result.put("partial",PhoneExportStore.list(c));}
            finally{android.util.AtomicFile.unavailable=null;}
            result.put("restored",PhoneExportStore.list(c)).put("hidden",hidden);
        }
        System.out.write(result.toString().getBytes(StandardCharsets.UTF_8));
    }
}""",
}


@pytest.fixture(scope="module")
def export_host(tmp_path_factory):
    java = os.environ.get("JAVA") or shutil.which("java")
    jar = os.environ.get("CONTROL_JSON_JAR")
    if not java or not jar or not Path(jar).is_file():
        pytest.skip("JDK and CONTROL_JSON_JAR required")
    out = tmp_path_factory.mktemp("phone_export")
    sources = [SOURCE / n for n in ("PhoneExportStore.java", "FolderBundle.java", "TransferCapacityPolicy.java")]
    for name, body in HOST.items():
        package, _, cls = name.rpartition(".")
        unit = out / (cls + ".java")
        unit.write_text(f"package {package};\n{body}\n", encoding="utf-8")
        sources.append(unit)
    subprocess.run([java, "-m", "jdk.compiler/com.sun.tools.javac.Main", "-source", "17", "-target", "17",
                    "-encoding", "UTF-8", "-proc:none", "-cp", jar, "-d", str(out), *map(str, sources)],
                   check=True, timeout=30)
    return [java, "-cp", str(out) + os.pathsep + jar, "com.asterion.control.ExportHost"]


@pytest.mark.parametrize("prefix, tail", [(174, "🎵.ogg"), (178, "🎵"), (179, "")],
                         ids=["exact-limit", "whole-pair-at-limit", "pair-across-limit"])
def test_android_export_name_survives_storage_and_windows_receive(export_host, tmp_path, env, prefix, tail):
    peer, safe, _, destination, _, reverse = env
    original = DATA["one.bin"]
    name = "x" * prefix + "🎵.ogg"
    run = subprocess.run([*export_host, str(tmp_path / "android"), name], input=original,
                         stdout=subprocess.PIPE, check=True, timeout=20)
    reply = json.loads(run.stdout)
    listed, chunk, ident = reply["listed"], reply["chunk"], reply["id"]
    assert listed["id"] == chunk["id"] == ident and listed["name"] == chunk["name"]
    assert listed["range_integrity_bound"] and listed["sha256"] == hashlib.sha256(original).hexdigest()
    data = base64.b64decode(chunk["data"], validate=True)
    assert data == original and chunk["chunk_sha256"] == listed["sha256"]
    assert reply["same_name"] and listed["name"] == "x" * prefix + tail, (prefix, listed["name"][-2:])
    peer.exports[ident] = listed
    peer.export_bytes[ident] = data
    batches.start(reverse(ident), safe)
    transfer._jobs.clear()
    saved = batches.status(BATCH)
    assert saved["state"] == "completed" and saved["files_verified"] == 1
    assert saved["children"][0]["export_id"] == ident and peer.reads == [(ident, 0)]
    assert (destination / listed["name"]).read_bytes() == original


@pytest.fixture(scope="module")
def partial_inventory(export_host, tmp_path_factory):
    # Both files are valid and were prepared normally. One record has a
    # temporary local read failure just for the middle inventory snapshot.
    root = tmp_path_factory.mktemp("phone_inventory")
    run = subprocess.run([*export_host, str(root), "ready.bin", "waiting.bin"], input=DATA["one.bin"],
                         stdout=subprocess.PIPE, check=True, timeout=20)
    reply = json.loads(run.stdout)
    partial, restored = reply["partial"], reply["restored"]
    assert partial["unavailable_count"] == 1 and partial["exports"] == [reply["listed"]]
    assert restored["unavailable_count"] == 0
    assert {row["id"] for row in restored["exports"]} == {reply["hidden"], reply["id"]}
    assert len(restored["exports"]) == 2 and reply["hidden"] != reply["id"]
    payload = base64.b64decode(reply["chunk"]["data"], validate=True)
    assert payload == DATA["one.bin"]
    return partial, reply["hidden"], payload


@pytest.mark.parametrize("operation", ["list", "single", "batch", "ready"])
def test_partial_android_inventory_does_not_imply_expiry_or_hide_ready_files(env, partial_inventory, operation):
    peer, safe, _, destination, _, reverse = env
    partial, hidden, payload = partial_inventory
    ready, = partial["exports"]
    peer.exports = {ready["id"]: ready}
    peer.export_bytes = {ready["id"]: payload}
    peer.unavailable_count = partial["unavailable_count"]
    if operation == "list":
        inventory = transfer.list_phone_exports()
        assert inventory["exports"] == [ready] and inventory.get("unavailable_count") == 1
        assert hidden not in json.dumps(inventory)
    elif operation == "single":
        request = transfer.ExportReceiveRequest(export_id=hidden, pc_path=str(destination / "waiting.bin"))
        accepted = transfer.start_export_receive(request, safe)
        row = transfer.transfer_status(accepted["id"])
        assert row["state"] == "outcome_unknown" and row["bytes_sent"] == 0
        assert "unavailable" in row["error"] and "expired" not in row["error"] and "revoked" not in row["error"]
    elif operation == "batch":
        with pytest.raises(HTTPException) as exc:
            batches.start(reverse(ready["id"], hidden), safe)
        assert exc.value.status_code == 409 and batches.status(BATCH) is None
        detail = exc.value.detail
        assert "unavailable" in detail and "expired" not in detail and "revoked" not in detail
    else:
        batches.start(reverse(ready["id"]), safe)
        saved = batches.status(BATCH)
        assert saved["state"] == "completed" and saved["files_verified"] == 1
        assert (destination / "ready.bin").read_bytes() == payload
        assert peer.reads == [(ready["id"], 0)]
        return
    assert peer.list_calls == 1 and peer.reads == [] and list(destination.iterdir()) == []
