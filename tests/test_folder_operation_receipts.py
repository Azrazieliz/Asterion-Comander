"""Host-only journal failure checks for the real Android process-owned folder worker."""
import os
from pathlib import Path
import shutil
import subprocess

import pytest

ROOT = Path(__file__).resolve().parents[1] / "android/app/src"
PKG = Path("java/com/asterion/control")

# Only the storage boundary and Android context/clock are doubled. Each process
# has a new private directory and can run the existing on-device probe offline.
HOST = {
    "android.content.Context": """import java.io.File;
public class Context {
    final File root;
    public boolean readAllowed=true;
    public Context(File root){this.root=root;}
    public int checkUriPermission(android.net.Uri uri,int pid,int uid,int flags){return readAllowed?0:-1;}
    public Context getApplicationContext(){return this;}
    public File getCacheDir(){return root;}
    public File getNoBackupFilesDir(){return root;}
}""",
    "android.net.Uri": """public class Uri {
    final String value;
    private Uri(String v){value=v;}
    public static Uri parse(String v){return new Uri(v);}
    public String toString(){return value;}
}""",
    "android.os.Process": """public class Process {
    public static int myPid(){return 1;}
    public static int myUid(){return 2;}
}""",
    "android.content.Intent": """public class Intent { public static final int FLAG_GRANT_READ_URI_PERMISSION=1; }""",
    "android.content.pm.PackageManager": """public class PackageManager { public static final int PERMISSION_GRANTED=0; }""",
    "android.content.ContextWrapper": """public class ContextWrapper extends Context {
    public ContextWrapper(Context c){super(c.getCacheDir());}
}""",
    "android.os.SystemClock": """public class SystemClock {
    public static long elapsedRealtime(){return System.nanoTime()/1000000;}
}""",
    "android.util.AtomicFile": """import java.io.*;
import java.nio.file.*;
public class AtomicFile {
    public static String fault;
    public static int writes;
    final File base,stage;
    boolean unreadable;
    public AtomicFile(File file){base=file;stage=new File(file+".new");}
    public File getBaseFile(){return base;}
    public FileInputStream openRead()throws IOException{
        if(unreadable)throw new IOException("Completion readback unavailable");
        return new FileInputStream(base);
    }
    public FileOutputStream startWrite()throws IOException{return new FileOutputStream(stage);}
    public void failWrite(FileOutputStream s)throws IOException{s.close();}
    public void finishWrite(FileOutputStream s)throws IOException{
        s.close();writes++;
        // Model a silent replacement failure: the last durable bytes survive.
        if((writes==1&&"queued".equals(fault))||(writes==2&&"working".equals(fault))||
           (writes==3&&"completed".equals(fault)))return;
        Files.move(stage.toPath(),base.toPath(),StandardCopyOption.REPLACE_EXISTING);
        unreadable=writes==3&&"after-commit".equals(fault);
    }
}""",
    "com.asterion.control.FolderReceiptHost": """import android.content.Context;
import android.util.AtomicFile;
import java.io.*;
import java.nio.file.*;
import org.json.JSONObject;
final class PhoneExportStore {
    static final int MAX_EXPORTS=64;
    static final class PreparationScope {
        void require(Context app)throws InterruptedException{throw new AssertionError();}
        boolean current(Context app){return false;}
        String pin(){return "";}
    }
    static JSONObject prepareFile(Context c,android.net.Uri uri,String id,PreparationScope scope,FolderBundle.Progress p){throw new AssertionError();}
    static JSONObject preparationRecord(Context c,String id,String pin){throw new AssertionError();}
}
final class FolderReceiptHost {
    static void run(Context context,String fault)throws Exception{
        if(fault.equals("probe")){FolderOperationProbe.run(context);return;}
        if(fault.equals("live-review")){
            var parent=android.net.Uri.parse("content://fixture/tree/owner-granted-parent");
            var summary=new FolderBundle.Summary("project",1,0,3,
                new FolderBundle.RestoredIdentity("private-restored-child","b".repeat(64),java.util.Map.of()));
            String id=FolderLocalOperation.start(context,"restore",(app,progress)->{
                FolderLocalOperation.retainLiveRestoredRoot(parent,summary);
                return new JSONObject().put("verified",true).put("root","project").put("files",1).put("directories",0).put("bytes",3);
            });
            long deadline=System.nanoTime()+5_000_000_000L;
            while(FolderLocalOperation.active()&&System.nanoTime()<deadline)Thread.sleep(5);
            var source=FolderLocalOperation.liveRestoredRoot(context,id);
            if(source==null||!source.summary().restored.rootId().equals("private-restored-child")||
                FolderLocalOperation.liveRestoredRoot(context,"c".repeat(32))!=null)
                throw new AssertionError("Exact completed live restore was not scoped to its original receipt");
            String journal=Files.readString(context.getNoBackupFilesDir().toPath().resolve("folder-operation-v1.json"));
            if(journal.contains(parent.toString())||journal.contains("private-restored-child")||journal.contains("b".repeat(64)))
                throw new AssertionError("A live URI grant or original manifest was persisted: "+journal);
            context.readAllowed=false;
            if(FolderLocalOperation.liveRestoredRoot(context,id)!=null)throw new AssertionError("Revoked read permission was renewed from a completed receipt");
            context.readAllowed=true;
            FolderLocalOperation.start(context,"prepare",(app,progress)->new JSONObject().put("verified",true));
            deadline=System.nanoTime()+5_000_000_000L;
            while(FolderLocalOperation.active()&&System.nanoTime()<deadline)Thread.sleep(5);
            if(FolderLocalOperation.liveRestoredRoot(context,id)!=null)throw new AssertionError("A retired operation's live root was reused");
            return;
        }
        Path root=context.getNoBackupFilesDir().toPath();
        Path journal=root.resolve("folder-operation-v1.json"),output=root.resolve("output.txt");
        String prior=new JSONObject().put("schema",1).put("action","restore").put("id","a".repeat(32))
            .put("state","completed").put("result",new JSONObject().put("verified",true)).toString();
        Files.writeString(journal,prior);
        AtomicFile.fault=fault;
        String id=null;
        try{
            id=FolderLocalOperation.start(context,"restore",(app,progress)->{
                Files.writeString(output,"checked",StandardOpenOption.CREATE_NEW);
                return new JSONObject().put("verified","checked".equals(Files.readString(output)));
            });
        }catch(IOException refused){if(!fault.equals("queued"))throw refused;}
        long end=System.nanoTime()+5_000_000_000L;
        while(FolderLocalOperation.active()&&System.nanoTime()<end)Thread.sleep(5);
        if(FolderLocalOperation.active())throw new AssertionError("Worker did not stop");
        if(fault.equals("queued")){
            if(id!=null||AtomicFile.writes!=1||Files.exists(output)||!prior.equals(Files.readString(journal)))
                throw new AssertionError("Missing intent accepted; output="+Files.exists(output));
            return;
        }
        JSONObject row=FolderLocalOperation.status(context);
        String expected=switch(fault){
            case "working" -> "failed";
            case "completed" -> "outcome_unknown";
            case "after-commit" -> "completed";
            default -> throw new AssertionError(fault);
        };
        boolean produced=!fault.equals("working"),confirmed=expected.equals("completed");
        if(!id.equals(row.getString("id"))||row.getBoolean("worker_active")||row.getBoolean("replay_allowed")||
            !expected.equals(row.getString("state"))||row.has("result")!=confirmed||
            (confirmed&&!row.getJSONObject("result").getBoolean("verified"))||
            Files.exists(output)!=produced||(produced&&!"checked".equals(Files.readString(output))))
            throw new AssertionError(fault+": "+row+"; output="+Files.exists(output));
    }
    public static void main(String[] args){
        try{run(new Context(new File(args[0])),args[1]);}
        catch(Throwable failure){failure.printStackTrace();System.exit(1);}
        System.exit(0); // The application normally owns the worker for process lifetime.
    }
}""",
}


@pytest.fixture(scope="module")
def folder_worker(tmp_path_factory):
    java = os.environ.get("JAVA") or shutil.which("java")
    jar = os.environ.get("CONTROL_JSON_JAR")
    if not java or not jar or not Path(jar).is_file():
        pytest.skip("JDK and CONTROL_JSON_JAR required")
    out = tmp_path_factory.mktemp("folder_worker")
    sources = [ROOT / "main" / PKG / name for name in ("FolderBundle.java", "FolderLocalOperation.java")]
    sources.append(ROOT / "androidTest" / PKG / "FolderOperationProbe.java")
    for name, body in HOST.items():
        package, _, cls = name.rpartition(".")
        unit = out / (cls + ".java")
        unit.write_text(f"package {package};\n{body}\n", encoding="utf-8")
        sources.append(unit)
    subprocess.run([java, "-m", "jdk.compiler/com.sun.tools.javac.Main", "-source", "17", "-target", "17",
                    "-encoding", "UTF-8", "-proc:none", "-cp", jar, "-d", str(out), *map(str, sources)],
                   check=True, timeout=30)
    return [java, "-cp", str(out) + os.pathsep + jar, "com.asterion.control.FolderReceiptHost"]


@pytest.mark.parametrize("fault", ["probe", "queued", "working", "completed", "after-commit", "live-review"])
def test_android_folder_journal_boundaries(folder_worker, tmp_path, fault):
    subprocess.run([*folder_worker, str(tmp_path), fault], check=True, timeout=20)
