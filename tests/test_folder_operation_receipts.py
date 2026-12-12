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
    public Context(File root){this.root=root;}
    public Context getApplicationContext(){return this;}
    public File getCacheDir(){return root;}
    public File getNoBackupFilesDir(){return root;}
}""",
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
final class FolderReceiptHost {
    static void run(Context context,String fault)throws Exception{
        if(fault.equals("probe")){FolderOperationProbe.run(context);return;}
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


@pytest.mark.parametrize("fault", ["probe", "queued", "working", "completed", "after-commit"])
def test_android_folder_journal_boundaries(folder_worker, tmp_path, fault):
    subprocess.run([*folder_worker, str(tmp_path), fault], check=True, timeout=20)
