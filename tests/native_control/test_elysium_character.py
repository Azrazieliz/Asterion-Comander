"""Exercise the actual foreground K01 picker and state machine; Android calls are doubles only.

The Rust JNI integration test pipes a real signed fixture to this runner.
"""
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parents[2]
SRC = ROOT / "android/app/src/main/java/com/asterion/control"
HERE = Path(__file__).parent
DOUBLES = {
    "android/app/Activity.java": """package android.app;
import android.content.Intent;
import android.content.ContentResolver;
import android.net.Uri;
public class Activity {
    public static final int RESULT_OK=-1;
    public volatile boolean allowed=true;
    public final ContentResolver resolver=new ContentResolver();
    public final java.util.concurrent.LinkedBlockingQueue<Runnable> ui=new java.util.concurrent.LinkedBlockingQueue<>();
    public Intent last; public int launches;
    public int checkUriPermission(Uri uri,int pid,int uid,int flags){return flags==1&&allowed?0:-1;}
    public ContentResolver getContentResolver(){return resolver;}
    public void startActivityForResult(Intent in,int code){last=in;launches++;}
    public void runOnUiThread(Runnable task){ui.add(task);}
}""",
    "android/content/Intent.java": """package android.content;
import android.net.Uri;
public class Intent {
    public static final int FLAG_GRANT_READ_URI_PERMISSION=1;
    public static final String ACTION_OPEN_DOCUMENT="open", CATEGORY_OPENABLE="openable", EXTRA_LOCAL_ONLY="local";
    public final String action; public boolean localOnly,openable; private int flags; private Uri data;
    public Intent(String action){this.action=action;}
    public Intent setType(String type){return this;}
    public Intent addCategory(String cat){openable=CATEGORY_OPENABLE.equals(cat);return this;}
    public Intent putExtra(String name,boolean value){localOnly=EXTRA_LOCAL_ONLY.equals(name)&&value;return this;}
    public Intent addFlags(int mask){flags|=mask;return this;}
    public int getFlags(){return flags;}
    public Uri getData(){return data;}
    public Intent setData(Uri uri){data=uri;return this;}
    public static class Clip {public int getItemCount(){return 2;}public Clip getItemAt(int i){return this;}public Uri getUri(){return null;}}
    private Clip clip;
    public Intent multiple(){clip=new Clip();return this;}
    public Clip getClipData(){return clip;}
}""",
    "android/content/pm/PackageManager.java": """package android.content.pm; public class PackageManager {public static final int PERMISSION_GRANTED=0;}""",
    "android/provider/DocumentsContract.java": """package android.provider;
public class DocumentsContract {public static boolean isDocumentUri(android.app.Activity activity,android.net.Uri uri){return true;}}""",
    "android/content/ContentResolver.java": """package android.content;
public class ContentResolver {
    public static final String SCHEME_CONTENT="content";
    public volatile int opens,closed;public volatile String mode;public volatile boolean throwOnOpen;
    public android.os.ParcelFileDescriptor openFileDescriptor(android.net.Uri uri,String mode,android.os.CancellationSignal signal){
        this.mode=mode;opens++;
        if(throwOnOpen)throw new IllegalStateException("PRIVATE provider diagnostic");
        return new android.os.ParcelFileDescriptor(()->closed++);
    }
}""",
    "android/net/Uri.java": """package android.net; public record Uri(String getScheme,String getAuthority){}""",
    "android/os/CancellationSignal.java": """package android.os;
public class CancellationSignal {
    private volatile boolean cancelled;
    private Runnable callback;
    public void setOnCancelListener(Runnable listener){callback=listener;}
    public boolean isCanceled(){return cancelled;}
    public void cancel(){cancelled=true;callback.run();}
}""",
    "android/os/ParcelFileDescriptor.java": """package android.os;
public class ParcelFileDescriptor implements AutoCloseable {
    private Runnable after;public ParcelFileDescriptor(Runnable after){this.after=after;}
    public long getStatSize(){return 1024;}
    public int getFd(){return 0;}
    public void close(){after.run();}
}""",
    "android/os/Process.java": """package android.os; public class Process {public static int myPid(){return 1;} public static int myUid(){return 1;}}""",
    "android/graphics/Bitmap.java": """package android.graphics;
public class Bitmap {
    public enum Config { ARGB_8888 }
    public int[] argb;
    public static Bitmap createBitmap(int[] pixels,int w,int h,Config config){
        if(pixels.length!=w*h||config!=Config.ARGB_8888)throw new AssertionError();
        Bitmap b=new Bitmap();b.argb=pixels;return b;
    }
}""",
    "com/asterion/control/NativeControlKernel.java": """package com.asterion.control; final class NativeControlKernel {static boolean available(){return true;}}""",
}


def run_host(out, library=None):
    files = []
    for name, contents in DOUBLES.items():
        path = out / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(contents, encoding="utf-8")
        files.append(path)
    subprocess.run(["javac", "--release", "17", "-d", str(out), *files,
                    SRC / "ElysiumCharacter.java", SRC / "ElysiumCharacterPicker.java",
                    HERE / "ElysiumCharacterHost.java", HERE / "ElysiumCharacterPickerHost.java"],
                   check=True, stdin=subprocess.DEVNULL)
    for cls in ["ElysiumCharacterHost", "ElysiumCharacterPickerHost"]:
        command = ["java", "-cp", str(out), "com.asterion.control." + cls]
        if library:
            command.append(library)
        subprocess.run(command, check=True, timeout=60)


def test_k01_selection_and_picker(tmp_path):
    if not shutil.which("javac") or not shutil.which("java"):
        import pytest
        pytest.skip("JDK 17+ required")
    run_host(tmp_path)


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as work:
        run_host(Path(work), *sys.argv[1:])
