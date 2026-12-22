"""Owner-selected General text picker. No real providers, files, grants or cognition."""
import os
from pathlib import Path
import shutil
import subprocess

import pytest


@pytest.fixture(scope="module")
def picker(tmp_path_factory):
    home = os.environ.get("ASTERION_JAVA_HOME", os.environ.get("JAVA_HOME", ""))
    java = str(Path(home) / "bin/java") if home else shutil.which("java")
    javac = str(Path(home) / "bin/javac") if home else shutil.which("javac")
    jar = os.environ.get("ASTERION_JSON_JAR", "")
    if not java or not javac or not all(Path(x).is_file() for x in (java, javac, jar)):
        pytest.skip("Set ASTERION_JAVA_HOME and ASTERION_JSON_JAR for source picker tests")
    src = (Path(__file__).resolve().parents[2] /
           "android/app/src/main/java/com/asterion/control/ControlCognitionActivity.java").read_text()
    def block(start, end):
        return src[src.index(start):src.index(end, src.index(start))]

    methods = (block("    private static final int IMPORT_SOURCE=", "    private final Handler ui=")
               + block("    @Override public void onCreate(Bundle saved)", "        DesignSystem.configure(") + "}\n"
               + block("    @Override protected void onSaveInstanceState(", "    private int dp(")
               + block("    private void importSource(){", "    private void showResult("))
    temp = tmp_path_factory.mktemp("source-return")
    file = temp / "ControlCognitionActivity.java"
    file.write_text(BORDERS + methods + CASES, encoding="utf-8")
    subprocess.run([javac, "-cp", jar, str(file)], check=True, timeout=30)
    return [java, "-cp", str(temp) + os.pathsep + jar, "ControlCognitionActivity"]


@pytest.mark.parametrize("event", [
    "valid", "cancel", "late_cancel", "duplicate", "stale_during_new", "rotate", "rotate_then_new",
    "null_result", "null_uri", "bad_parcel", "not_content", "no_authority", "not_document", "permission",
    "grant_failure", "grant_expired", "revoked_while_reading", "provider_open", "provider_read",
    "provider_close", "provider_empty", "oversize", "bad_encoding", "missing_stream",
    "runtime_failure", "runtime_error", "wrong_hash", "wrong_receipt", "launch_failure",
    "busy", "rejected", "dead", "unrelated", "export_dispatch", "library_dispatch", "destroyed_during_read", "zero_read",
])
def test_general_picker(picker, event):
    result = subprocess.run([*picker, event], text=True, capture_output=True, timeout=10)
    assert result.returncode == 0, result.stdout + result.stderr


BORDERS = r'''
import java.io.*;
import java.util.*;
import java.nio.*;
import java.nio.charset.*;
import org.json.*;

class Bundle {
    final HashMap<String,Object> fields=new HashMap<>();
    void putString(String k,String v){fields.put(k,v);} String getString(String k,String d){return (String)fields.getOrDefault(k,d);}
    void putInt(String k,int v){fields.put(k,v);} int getInt(String k,int d){return (int)fields.getOrDefault(k,d);}
}
class Activity {
    static int RESULT_OK=-1;
    public void onCreate(Bundle s){} protected void onSaveInstanceState(Bundle s){}
    protected void onDestroy(){}
    protected void onActivityResult(int request,int result,Intent data){}
}
class Uri {
    String getScheme(){return ControlCognitionActivity.mode.equals("not_content")?"file":"content";}
    String getAuthority(){return ControlCognitionActivity.mode.equals("no_authority")?null:"synthetic";}
    String getLastPathSegment(){return "sample.txt";}
    public String toString(){return "content://synthetic/document/sample.txt";}
}
class Intent {
    static int ACTION_OPEN_DOCUMENT=1,CATEGORY_OPENABLE=2,FLAG_GRANT_READ_URI_PERMISSION=4;
    int flags;Intent(int action){}Intent setType(String s){return this;}Intent addCategory(int c){return this;}
    Intent addFlags(int f){flags|=f;return this;}
    Uri getData(){
        if(ControlCognitionActivity.mode.equals("bad_parcel"))throw new IllegalArgumentException("PRIVATE_PARCEL");
        return ControlCognitionActivity.mode.equals("null_uri")?null:new Uri();
    }
}
public class ControlCognitionActivity extends Activity {
    static String mode;boolean alive=true,started=true,granted=true;
    String tab,memoryProject,notice="",preview="";Object pendingExport;
    int code,launches,opened,imports,dialogs,exports;
    void receiveExport(int result,Intent data){
        require(mode.equals("export_dispatch")&&result==RESULT_OK&&data!=null,"Unexpected export dispatch");exports++;
    }
    record MemoryInput(String submitted,String draft){MemoryInput{if(draft==null)draft=submitted;}}
    MemoryInput memoryInput=new MemoryInput("",null);void rememberMemoryDraft(){}
    static class ElysiumCharacterPicker {
        static final int REQUEST=7133,LIBRARY_REQUEST=7134;int libraryReturns;
        void receive(int r,Intent d){throw new AssertionError();}
        void receiveLibrary(int r,Intent d){
            require(mode.equals("library_dispatch")&&r==RESULT_OK&&d!=null,"Unexpected library dispatch");libraryReturns++;
        }
        void destroy(){}
    }
    final ElysiumCharacterPicker characters=new ElysiumCharacterPicker();
    final Object configuration=new Object();
    Object presenceLayout;
    ControlCognitionActivity getResources(){return this;}
    Object getConfiguration(){return configuration;}
    static class ElysiumOverlayService {
        static String PREFERENCES="synthetic";
        static Object layoutFor(Object configuration){return configuration;}
    }
    final ControlCognitionActivity observation=this;
    int MODE_PRIVATE;boolean observing;Object observer,presencePreference;
    ControlCognitionActivity getSharedPreferences(String name,int mode){return this;}
    void unregisterOnSharedPreferenceChangeListener(Object v){}void stop(){}void removeObserver(Object o){}void detach(){}
    static class android {
        static class provider {static class DocumentsContract {
            static boolean isDocumentUri(Object c,Uri uri){return !mode.equals("not_document");}
        }}
        static class os {static class Process {static int myPid(){return 17;}static int myUid(){return 19;}}}
        static class content {static class pm {static class PackageManager {static int PERMISSION_GRANTED=0;}}}
    }
    int checkUriPermission(Uri uri,int pid,int uid,int flags){
        require(pid==17&&uid==19&&flags==4,"Wrong read-only caller identity");
        if(mode.equals("grant_failure"))throw new SecurityException("PRIVATE_GRANT");
        return granted&&!mode.equals("permission")?0:-1;
    }
    interface Click {void run(Object d,int w);}
    static class AlertDialog {static class Builder {
        Click choose;Builder(Object owner){}Builder setTitle(String s){return this;}Builder setMessage(String s){return this;}
        Builder setNegativeButton(String s,Click c){return this;}Builder setPositiveButton(String s,Click c){choose=c;return this;}
        void show(){choose.run(null,1);}
    }}
    void startActivityForResult(Intent i,int request){
        require(i.flags==4,"Changed picker authorization");launches++;code=request;
        if(mode.equals("launch_failure"))throw new IllegalStateException("PRIVATE_LAUNCH");
    }
    class Queue {
        Runnable pending;
        void execute(Runnable r){
            if(mode.equals("rejected"))throw new java.util.concurrent.RejectedExecutionException("PRIVATE_EXECUTOR");
            require(pending==null,"Duplicate work");pending=r;
        }
        void post(Runnable r){r.run();}
        void shutdownNow(){} void removeCallbacksAndMessages(Object ignored){}
        void drain(){Runnable r=pending;pending=null;if(r!=null)r.run();}
    }
    final Queue reads=new Queue(),ui=new Queue();
    private interface RequestWork {JSONObject run() throws Exception;}
    private interface Response {void accept(JSONObject result);}
    ControlCognitionActivity getContentResolver(){return this;}
    OutputStream openOutputStream(Uri uri,String mode){throw new AssertionError("Unexpected export");}
    InputStream openInputStream(Uri uri)throws Exception{
        opened++;
        if(mode.equals("provider_open"))throw new IOException("PRIVATE_OPEN");
        if(mode.equals("missing_stream"))return null;
        byte[] raw=mode.equals("provider_empty")?new byte[0]:mode.equals("oversize")?new byte[8388609]:
            mode.equals("bad_encoding")?new byte[]{(byte)0xff}:"Échantillon".getBytes(StandardCharsets.UTF_8);
        return new ByteArrayInputStream(raw){
            boolean first=true;
            public int read(byte[] b,int off,int len){
                if(mode.equals("provider_read"))throw new SecurityException("PRIVATE_READ");
                if(mode.equals("revoked_while_reading"))granted=false;
                if(mode.equals("destroyed_during_read")&&first){first=false;onDestroy();}
                if(mode.equals("zero_read")&&first){first=false;return 0;}
                return super.read(b,off,len);
            }
            public void close()throws IOException{if(mode.equals("provider_close"))throw new IOException("PRIVATE_CLOSE");}
        };
    }
    ControlCognitionActivity runtime=this;
    JSONObject execute(JSONObject req)throws Exception{
        imports++;
        if(mode.equals("runtime_failure"))throw new IllegalStateException("PRIVATE_RUNTIME");
        if(mode.equals("runtime_error"))return new JSONObject().put("ok",false).put("error","PRIVATE_REASON");
        require(req.getString("operation").equals("source.acquire")&&req.getString("retention").equals("project")
            &&!req.has("project")&&req.getString("content").equals("Échantillon"),"Wrong content or retention");
        return new JSONObject().put("source_id","acquired:fixture").put("retention","project")
            .put("sha256",mode.equals("wrong_hash")?"0".repeat(64):req.getString("sha256"))
            .put("receipt",new JSONObject().put("kind","source.put").put("ok",true).put("committed",true)
                .put("affected",new JSONArray().put(mode.equals("wrong_receipt")?"other":"acquired:fixture")));
    }
    void showNotice(String message){notice=message;}void toast(String message){notice=message;}
    void showResult(String title,Object value,Object work,String description){dialogs++;preview=description;}
    void refresh(){}String unused;
    static String summary(Object report,int max){throw new AssertionError();}
    static void require(boolean valid,String message){if(!valid)throw new AssertionError(message);}
'''


CASES = r'''
    void exercise(){
        importSource();int old=code;Intent result=new Intent(1);
        require(launches==1&&old!=7132&&old!=ElysiumCharacterPicker.REQUEST&&old!=ElysiumCharacterPicker.LIBRARY_REQUEST,"Wrong picker launch");
        if(mode.equals("library_dispatch")){
            onActivityResult(ElysiumCharacterPicker.LIBRARY_REQUEST,RESULT_OK,result);
            require(characters.libraryReturns==1&&opened==0&&imports==0&&reads.pending==null,"Library return consumed a general selection");
            onActivityResult(old,RESULT_OK,result);reads.drain();success();return;
        }
        if(mode.equals("export_dispatch")){
            onActivityResult(7132,RESULT_OK,result);
            require(exports==1&&opened==0&&imports==0&&reads.pending==null,"Export consumed a source selection");
            onActivityResult(old,RESULT_OK,result);reads.drain();success();return;
        }
        if(mode.startsWith("rotate")){
            Bundle saved=new Bundle();onSaveInstanceState(saved);
            ControlCognitionActivity next=new ControlCognitionActivity();next.onCreate(saved);
            require(next.presenceLayout==next.configuration,"Stale activity configuration");
            if(mode.equals("rotate_then_new"))next.importSource();
            next.onActivityResult(old,RESULT_OK,result);next.reads.drain();
            require(next.opened==0&&next.dialogs==0,"A replaced picker was imported");
            if(mode.equals("rotate_then_new")){
                next.onActivityResult(next.code,RESULT_OK,result);next.reads.drain();next.success();
            }else require(!next.notice.isBlank(),"Missing return-to-picker guidance after recreation");
            return;
        }
        if(mode.equals("cancel")||mode.equals("late_cancel")||mode.equals("stale_during_new")){
            onActivityResult(old,0,null);
            if(mode.equals("cancel")){require(opened==0&&dialogs==0,"Canceled picker used");return;}
            if(mode.equals("stale_during_new"))importSource();
        }
        if(mode.equals("dead"))alive=false;
        if(mode.equals("unrelated")){onActivityResult(71,RESULT_OK,result);require(reads.pending==null,"Unrelated picker used");return;}
        onActivityResult(old,RESULT_OK,mode.equals("null_result")?null:result);
        if(mode.equals("grant_expired"))granted=false;
        if(mode.equals("busy")){importSource();require(launches==1,"A second picker displaced a pending read");}
        reads.drain();
        if(mode.equals("stale_during_new")){
            require(opened==0&&dialogs==0,"Old result consumed new selection");
            onActivityResult(code,RESULT_OK,result);reads.drain();success();return;
        }
        if(mode.equals("duplicate")){onActivityResult(old,RESULT_OK,result);reads.drain();}
        if(mode.equals("valid")||mode.equals("duplicate")||mode.equals("busy")){success();return;}
        require(!preview.startsWith("Text saved")&&!notice.contains("PRIVATE")&&!preview.contains("PRIVATE"),
            "False success or private diagnostics: "+notice+" / "+preview);
        if(mode.equals("dead")||mode.equals("late_cancel")||mode.equals("launch_failure")||mode.equals("not_content")
                ||mode.equals("not_document")||mode.equals("no_authority")||mode.contains("grant")||mode.equals("permission"))
            require(opened==0,"Unexpected source access");
        if(!mode.startsWith("runtime")&&!mode.startsWith("wrong"))require(imports==0,"Unexpected persistence");
        if(alive&&!mode.equals("late_cancel"))require(!notice.isBlank()||!preview.isBlank(),"Missing recovery message");
    }
    void success(){require(opened==1&&imports==1&&dialogs==1&&preview.startsWith("Text saved in the General project"),
        "Expected exactly one confirmed General import");}
    public static void main(String[] args){mode=args[0];new ControlCognitionActivity().exercise();}
}
'''
