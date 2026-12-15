"""Execute the Control Work action and Files picker lifecycle with inert Android boundaries.

The SDK's actual Java is also compiled with the native candidate. This fixture
does not represent a system picker, installed app, JNI or provider grant.
"""
from pathlib import Path
import os
import shutil
import subprocess
import xml.etree.ElementTree as ET

import pytest

ROOT = Path(__file__).resolve().parents[2]
APP = ROOT / "android/app"
SRC = "java/com/asterion/control"
WORK = APP / "src/main" / SRC / "ControlCognitionActivity.java"
FILES = APP / "src/nativeFiles" / SRC / "ControlFilesActivity.java"
ACTIVITY = "com.asterion.control.ControlFilesActivity"


def test_files_private_native_manifest():
    android = "{http://schemas.android.com/apk/res/android}"
    manifest = APP / "src/nativeFiles/AndroidManifest.xml"
    assert manifest.is_file(), "No Control route to the staged document workspace"
    root = ET.parse(manifest).getroot()
    assert [child.tag for child in root] == ["application"]
    entries = list(root.find("application"))
    assert len(entries) == 1 and entries[0].tag == "activity"
    assert entries[0].get(android + "name") == ACTIVITY
    assert entries[0].get(android + "exported") == "false" and not list(entries[0])
    assert ACTIVITY not in (APP / "src/main/AndroidManifest.xml").read_text()
    gradle = (APP / "build.gradle").read_text()
    assert "java.srcDir('src/nativeFiles/java')" in gradle
    assert "sourceSets.debug.manifest.srcFile 'src/nativeFiles/AndroidManifest.xml'" in gradle
    assert "sourceSets.release.manifest.srcFile 'src/nativeFiles/AndroidManifest.xml'" in gradle


def run(tmp_path, sources, name):
    home = os.environ.get("ASTERION_JAVA_HOME", os.environ.get("JAVA_HOME", ""))
    def binary(cmd):
        return str(Path(home) / "bin" / cmd) if home else shutil.which(cmd)
    java, javac = binary("java"), binary("javac")
    if not all(b and Path(b).is_file() for b in (java, javac)):
        pytest.skip("Set ASTERION_JAVA_HOME to run the Files host lifecycle")
    for package, text in sources.items():
        path = tmp_path / (package.replace(".", "/") + ".java")
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text, encoding="utf-8")
    subprocess.run([javac, "-encoding", "UTF-8", "-d", str(tmp_path),
                    *map(str, tmp_path.rglob("*.java"))], check=True, timeout=30)
    subprocess.run([java, "-cp", str(tmp_path), name], check=True, timeout=15)


def test_files_from_work_when_task_list_not_ready(tmp_path):
    # Execute the real Work view down to the first read of the task ledger.
    # This route must work even when status is loading; no artificial fake task.
    code = WORK.read_text()
    start = code.index("    private void renderWork(){")
    early = code[code.index("    private void openAsterionFiles(){") if
                 "    private void openAsterionFiles(){" in code else start:
                 code.index("        WorkRows rows=workRows;", start)] + "}\n"
    run(tmp_path, {"com.asterion.control.ControlCognitionActivity":
                  WORK_HOST + early + WORK_CHECKS}, "com.asterion.control.ControlCognitionActivity")


WORK_HOST = r"""
package com.asterion.control;
import java.util.*;
public class ControlCognitionActivity {
    static class DesignSystem {
        static final int TEXT=1;
        static LinearLayout horizontal(Object context){return new LinearLayout();}
    }
    static class LinearLayout {
        static class LayoutParams {LayoutParams(int w,int h,int weight){}}
        void setPadding(int l,int t,int r,int b){}
        void addView(Object child,Object...args){}
    }
    static class NativeControlKernel {static boolean loaded=true;static boolean available(){return loaded;}}
    static class AssistantActivity {}
    static class Intent {
        Class<?> target; Intent(Object self,Class<?> target){this.target=target;}
    }
    final Map<String,Runnable> buttons=new HashMap<>();
    final LinearLayout body=new LinearLayout();
    Object button(String name,Runnable action){buttons.put(name,action);return name;}
    int dp(int d){return d;} void gap(Object x,int y){} Object lp(int w,int h){return null;}
    Object text(String s,int size,int color,boolean bold){return null;}
    void newWork(){throw new AssertionError();}
    boolean alive=true,started=true,fail;
    String tab="Work",notice="";
    int launched;
    ClassLoader getClassLoader(){return getClass().getClassLoader();}
    void startActivity(Intent intent){
        if(fail)throw new IllegalStateException("private-details");
        if(intent.target!=ControlFilesActivity.class)throw new AssertionError("Wrong launch target");
        launched++;
    }
    void showNotice(String message){notice=message;}
"""
WORK_CHECKS = r"""
    static void require(boolean value,String label){if(!value)throw new AssertionError(label);}
    public static void main(String[] args) {
        var a=new ControlCognitionActivity();a.renderWork();
        Runnable files=a.buttons.get("Asterion Files");
        require(files!=null,"Work has no Asterion Files action; the staged editor is unreachable");
        a.alive=false;files.run();a.alive=true;a.started=false;files.run();a.started=true;
        a.tab="Memory";files.run();a.tab="Work";require(a.launched==0,"Retired action");
        NativeControlKernel.loaded=false;files.run();
        require(a.launched==0&&!a.notice.isBlank(),"Missing runtime silently opened Files");
        NativeControlKernel.loaded=true;a.notice="";a.fail=true;files.run();
        require(a.launched==0&&!a.notice.isBlank()&&!a.notice.contains("private-details"),"Launch failure");
        a.fail=false;files.run();require(a.launched==1,"Expected a single private workspace");
    }
}
class ControlFilesActivity {}
"""


def test_files_picker_authority_and_recreation(tmp_path):
    run(tmp_path, {**DOUBLES, ACTIVITY: FILES.read_text(),
                   "com.asterion.control.PickerTest": PICKER_CHECKS}, "com.asterion.control.PickerTest")


DOUBLES = {
    "android.content.pm.PackageManager": """package android.content.pm;
        public class PackageManager {public static final int PERMISSION_GRANTED=0;}""",
    "android.os.Process": """package android.os;
        public class Process {public static int myPid(){return 42;}public static int myUid(){return 123;}}""",
    "android.os.Bundle": """package android.os;
        public class Bundle {
            java.util.Map<String,Integer> values=new java.util.HashMap<>();
            public java.util.Set<String> keySet(){return values.keySet();}
            public void putInt(String k,int v){values.put(k,v);}
            public int getInt(String k,int d){return values.getOrDefault(k,d);}
        }""",
    "android.net.Uri": """package android.net;
        public record Uri(String scheme,String host,String id,int access) {
            public String getScheme(){return scheme;}
            public String getAuthority(){return host;}
        }""",
    "android.provider.DocumentsContract": """package android.provider;
        import android.net.Uri;
        public class DocumentsContract {
            public static boolean isDocumentUri(Object c,Uri u){return u.id()!=null;}
            public static String getDocumentId(Uri uri){return uri.id();}
        }""",
    "android.content.ClipData": """package android.content;
        import android.net.Uri;
        public class ClipData {
            public record Item(Uri uri){public Uri getUri(){return uri;}}
            final java.util.List<Item> items=new java.util.ArrayList<>();
            public static ClipData newRawUri(String title,Uri uri){ClipData c=new ClipData();c.addItem(new Item(uri));return c;}
            public void addItem(Item item){items.add(item);}
            public int getItemCount(){return items.size();}
            public Item getItemAt(int i){return items.get(i);}
        }""",
    "android.content.Intent": """package android.content;
        import android.net.Uri;
        public class Intent {
            public static final String ACTION_OPEN_DOCUMENT="open",ACTION_CREATE_DOCUMENT="create",
                EXTRA_ALLOW_MULTIPLE="many",CATEGORY_OPENABLE="file";
            public static final int FLAG_GRANT_READ_URI_PERMISSION=1, FLAG_GRANT_WRITE_URI_PERMISSION=2;
            public int flags;public boolean many,openable;public String action;
            private Uri data;private ClipData clip;
            public Intent(){}
            public Intent(Object o, Class<?> c){}
            public Intent(String action){this.action=action;}
            public Intent setType(String mime){return this;}
            public Intent setFlags(int v){flags=v;return this;}
            public Intent addCategory(String value){openable=CATEGORY_OPENABLE.equals(value);return this;}
            public String getAction(){return action;}
            public boolean getBooleanExtra(String key,boolean fallback){return EXTRA_ALLOW_MULTIPLE.equals(key)?many:fallback;}
            public Uri getData(){return data;}
            public Intent setData(Uri uri){data=uri;return this;}
            public ClipData getClipData(){return clip;}
            public Intent setClipData(ClipData value){clip=value;return this;}
        }""",
    "android.widget.Toast": """package android.widget;
        public class Toast {
            public static final int LENGTH_LONG=1;
            public static Toast makeText(Object self,String text,int length){
                if(text.contains("private-details"))throw new AssertionError("Private exception surfaced");return new Toast();}
            public void show(){}
        }""",
    "com.asterion.control.NativeControlKernel": """package com.asterion.control;
        class NativeControlKernel {static boolean loaded=true; static boolean available(){return loaded;}}""",
    "com.asterion.control.ControlFilesRunDialog": """package com.asterion.control;
        final class ControlFilesRunDialog {
            static int opened, cancelled;
            static class Handoff {}
            Handoff takeForm(){return null;}
            boolean restore(Handoff ignored){throw new AssertionError("Unexpected restore");}
            private final ControlFilesActivity owner;
            private boolean openedFile;
            ControlFilesRunDialog(ControlFilesActivity a,android.net.Uri file){
                owner=a;
                if(file!=null&&!a.canReadOperator(file))throw new AssertionError("Missing permission");}
            void choose(){owner.chooseOperatorFile(this);}
            void open(){opened++;openedFile=true;}
            void cancel(){if(openedFile)cancelled++;}
        }""",
    "org.asterion.runtime.DocumentWorkspaceActivity": """package org.asterion.runtime;
        import android.os.Bundle;
        import android.content.Intent;
        import android.net.Uri;
        public class DocumentWorkspaceActivity {
            public static final int RESULT_OK=-1,RESULT_CANCELED=0;
            public Intent incoming,last,accepted;
            public boolean finishing,destroyed,providerThrew,launchFailure;
            public int launches,request,dispatches,admitted,returned;
            public void setIntent(Intent intent){incoming=intent;}
            public void onCreate(Bundle b){
                if(incoming.getData()!=null)throw new AssertionError("Incoming URI forwarded to SDK");home();
            }
            public final java.util.Map<String,Runnable> actions=new java.util.HashMap<>();
            protected void action(String name,Runnable action){actions.put(name,action);}
            public void stopForTest(){onStop();} protected void onStop(){}
            public boolean changing;
            public Object previous;
            public boolean isChangingConfigurations(){return changing;}
            public Object getLastNonConfigurationInstance(){return previous;}
            public Object onRetainNonConfigurationInstance(){return null;}
            protected void home(){} protected void label(String s){} public void setTitle(String s){}
            public void finish(){finishing=true;}public boolean isFinishing(){return finishing;}
            public boolean isDestroyed(){return destroyed;}
            protected void onSaveInstanceState(Bundle out){}
            public void startActivityForResult(Intent choice,int code){
                if(launchFailure)throw new IllegalStateException("private-details");
                last=choice;request=code;launches++;
            }
            protected void onActivityResult(int request,int result,Intent data){
                returned=request;dispatches++;accepted=data;
                if(result==RESULT_OK)admitted++;
                else if(data!=null)throw new AssertionError("Cancellation leaked picker data");
            }
            public int checkUriPermission(Uri uri,int pid,int uid,int flags){
                if(providerThrew)throw new IllegalArgumentException("private-details");
                return pid==42&&uid==123&&(uri.access()&flags)==flags?0:-1;
            }
        }""",
}

PICKER_CHECKS = r"""
package com.asterion.control;
import android.content.*;
import android.net.Uri;
import android.os.Bundle;
public final class PickerTest {
    static void require(boolean value,String what){if(!value)throw new AssertionError(what);}
    static Uri uri(String name,int access){return new Uri("content","provider",name,access);}
    static int choose(ControlFilesActivity a,boolean output,boolean many){
        Intent i=new Intent(output?"create":"open").setFlags(255);i.many=many;
        a.startActivityForResult(i,output?2:many?3:1);
        require(a.last.flags==(output?3:1)&&a.last.openable,"Picker requested extra grants");
        return a.request;
    }
    static void denied(ControlFilesActivity a,int picker,Intent data){
        int count=a.admitted,callbacks=a.dispatches;
        a.onActivityResult(picker,-1,data);
        require(a.admitted==count&&a.dispatches==callbacks+1&&a.accepted==null,"Invalid document admitted");
    }
    static Intent pair(Uri one,Uri two){
        ClipData clips=ClipData.newRawUri("Original",one);clips.addItem(new ClipData.Item(two));
        return new Intent().setClipData(clips);
    }
    public static void main(String[] args) {
        var a=new ControlFilesActivity();Uri source=uri("report",1),copy=uri("new",3);
        Intent read=new Intent().setData(source).setFlags(127);
        a.incoming=read;a.onCreate(null);
        int first=choose(a,false,false);
        a.onActivityResult(1,-1,read);require(a.dispatches==0,"Raw SDK request code was accepted");
        a.onActivityResult(first,-1,read);
        require(a.admitted==1&&a.returned==1&&a.accepted!=read&&a.accepted.flags==0
            &&a.accepted.getData().equals(source),"Reader did not get exactly its selection");
        a.onActivityResult(first,-1,read);require(a.dispatches==1,"Duplicate result");
        int output=choose(a,true,false);
        a.onActivityResult(first,-1,read);require(a.dispatches==1,"Retired result interfered with a new selection");
        denied(a,output,new Intent().setData(uri("report",3))); // same document, wider grant
        for(Uri bad:new Uri[]{null,uri("readOnly",1),uri("writeOnly",2),uri("",3),uri(null,3),
            new Uri("file","provider","copy",3),new Uri("content","","copy",3)}){
            denied(a,choose(a,true,false),new Intent().setData(bad));
        }
        denied(a,choose(a,false,false),new Intent().setData(uri("private",2)));
        denied(a,choose(a,false,false),null);
        denied(a,choose(a,false,false),new Intent(){@Override public Uri getData(){throw new IllegalStateException("private-details");}});
        a.providerThrew=true;denied(a,choose(a,false,false),read);a.providerThrew=false;
        denied(a,choose(a,true,false),pair(copy,source));
        denied(a,choose(a,false,false),pair(source,copy));
        denied(a,choose(a,false,true),pair(source,uri("denied",0)));
        denied(a,choose(a,false,true),pair(source,source));
        denied(a,choose(a,false,true),pair(source,copy).setData(copy));
        a.onActivityResult(choose(a,true,false),-1,new Intent().setData(copy));
        require(a.returned==2&&a.admitted==2&&a.accepted.getData().equals(copy),"Independent destination blocked");
        a.onActivityResult(choose(a,false,true),-1,pair(source,copy));
        require(a.returned==3&&a.admitted==3&&a.accepted.getClipData().getItemCount()==2,"Valid original set rejected");
        denied(a,choose(a,true,false),new Intent().setData(copy));
        a.onActivityResult(choose(a,false,false),0,read);
        require(a.admitted==3&&a.accepted==null,"Cancellation reopened selection");
        a.launchFailure=true;a.startActivityForResult(new Intent("open"),1);a.launchFailure=false;
        require(a.accepted==null,"Missing picker did not clear the SDK callback");
        int retired=choose(a,false,false);
        Bundle state=new Bundle();a.onSaveInstanceState(state);
        a.destroyed=true;a.onActivityResult(retired,-1,read);require(a.admitted==3,"Dead owner accepted result");
        var b=new ControlFilesActivity();b.onCreate(state);int active=choose(b,false,false);
        require(active>retired,"Picker code reused on recreation");
        b.onActivityResult(retired,-1,read);require(b.dispatches==0,"Stale result reached restored session");
        b.onActivityResult(active,-1,read);require(b.admitted==1,"Current result lost");
        Runnable run=b.actions.get("Run a calculation");
        require(run!=null,"No typed Asterion Files path outside raw JSON inspection");
        int dispatched=b.dispatches;
        run.run();int attempt=b.request;
        require(b.last.flags==1&&!b.last.many&&b.last.openable,"Unexpected operator authority");
        b.onActivityResult(attempt,-1,new Intent().setData(uri("private",2)));
        require(ControlFilesRunDialog.opened==0&&b.dispatches==dispatched,"Unreadable file routed to operator or editor");
        run.run();int confirmed=b.request;
        b.onActivityResult(attempt,-1,read);b.onActivityResult(confirmed,-1,read);b.onActivityResult(confirmed,-1,read);
        require(ControlFilesRunDialog.opened==1&&b.dispatches==dispatched,"Not one read-only operator session");
        b.providerThrew=true;require(!b.canReadOperator(source),"Revoked access retained");b.providerThrew=false;
        b.stopForTest();require(ControlFilesRunDialog.cancelled==1,"Operator survived file owner stop");
        denied(b,choose(b,true,false),new Intent().setData(uri("report",3)));
        NativeControlKernel.loaded=false;var c=new ControlFilesActivity();c.onCreate(null);
        c.startActivityForResult(new Intent("open"),1);
        require(c.finishing&&c.launches==0,"Unavailable native runtime admitted selection");
    }
}
"""
