"""Owner-granted local Files host: real picker admission, SDK boundary doubled."""
import json
import shutil
import subprocess
from pathlib import Path
import xml.etree.ElementTree as ET

import pytest

ROOT=Path(__file__).resolve().parents[1]
FILES=ROOT/"android/app/src/nativeFiles"
STUBS={
"android/net/Uri.java":'''
package android.net;
public record Uri(String scheme,String authority,String id,String alias){
 public String getScheme(){return scheme;}
 public String getAuthority(){return authority;}
}
''',
"android/provider/DocumentsContract.java":'''
package android.provider;
import android.net.Uri;
public class DocumentsContract{
 public static boolean isDocumentUri(Object ctx,Uri u){return u.id()!=null;}
 public static String getDocumentId(Uri u){return u.id();}
}
''',
"android/content/pm/PackageManager.java":'''
package android.content.pm;
public class PackageManager{public static final int PERMISSION_GRANTED=0;}
''',
"android/os/Process.java":'''
package android.os;
public class Process{public static int myPid(){return 1;} public static int myUid(){return 2;}}
''',
"android/os/Bundle.java":'''
package android.os;
public class Bundle{
 private final java.util.Map<String,Integer> m=new java.util.HashMap<>();
 public void putInt(String k,int x){m.put(k,x);}
 public int getInt(String k,int def){return m.getOrDefault(k,def);}
}
''',
"android/content/ClipData.java":'''
package android.content;
import android.net.Uri;
import java.util.ArrayList;
public class ClipData{
 public record Item(Uri uri){public Uri getUri(){return uri;}}
 private final ArrayList<Item> items=new ArrayList<>();
 public static ClipData newRawUri(String label,Uri uri){ClipData c=new ClipData();c.addItem(new Item(uri));return c;}
 public void addItem(Item item){items.add(item);}
 public int getItemCount(){return items.size();}
 public Item getItemAt(int i){return items.get(i);}
}
''',
"android/content/Intent.java":'''
package android.content;
import android.net.Uri;
public class Intent{
 public static final String ACTION_CREATE_DOCUMENT="create",ACTION_OPEN_DOCUMENT="open", CATEGORY_OPENABLE="openable",EXTRA_ALLOW_MULTIPLE="multiple";
 public static final int FLAG_GRANT_READ_URI_PERMISSION=1, FLAG_GRANT_WRITE_URI_PERMISSION=2;
 private String action;
 private Uri data;
 private ClipData clips;
 private boolean multiple;
 private int flags;
 public Intent(){}
 public Intent(String a){action=a;}
 public Intent(Object o,Class<?> k){}
 public Intent addCategory(String s){return this;}
 public Intent setFlags(int f){flags=f;return this;}
 public int getFlags(){return flags;}
 public String getAction(){return action;}
 public boolean getBooleanExtra(String key,boolean otherwise){return multiple||otherwise;}
 public Intent putExtra(String key,boolean value){multiple=value;return this;}
 public Intent setData(Uri u){data=u;return this;}
 public Uri getData(){return data;}
 public Intent setClipData(ClipData c){clips=c;return this;}
 public ClipData getClipData(){return clips;}
}
''',
"android/widget/Toast.java":'''
package android.widget;
public class Toast{
 public static final int LENGTH_LONG=1;
 public static Toast makeText(Object context,String s,int duration){return new Toast();}
 public void show(){}
}
''',
"org/asterion/runtime/DocumentWorkspaceActivity.java":'''
package org.asterion.runtime;
import android.content.Intent;
import android.os.Bundle;
import android.net.Uri;
import java.util.*;
public class DocumentWorkspaceActivity {
 public static final int RESULT_OK=-1,RESULT_CANCELED=0;
 public int launched=-1,returned=-1,returnStatus=0,returns=0;
 public Intent incoming,selection,result;
 public boolean finished,destroyed;
 public final Map<Uri,Integer> grants=new HashMap<>();
 public void setIntent(Intent i){incoming=i;}
 public void onCreate(Bundle b){if(incoming.getData()!=null)throw new AssertionError("Incoming Uri reached SDK");}
 protected void home(){}
 protected void label(String s){}
 public void setTitle(String s){}
 public void finish(){finished=true;}
 public boolean isFinishing(){return finished;}
 public boolean isDestroyed(){return destroyed;}
 public void startActivityForResult(Intent choice,int request){selection=choice;launched=request;}
 protected void onActivityResult(int request,int status,Intent data){returned=request;returnStatus=status;result=data;returns++;}
 protected void onSaveInstanceState(Bundle b){}
 public int checkUriPermission(Uri u,int pid,int uid,int flags){return (grants.getOrDefault(u,0)&flags)==flags?0:-1;}
}
''',
"com/asterion/control/NativeControlKernel.java":'''
package com.asterion.control;
public class NativeControlKernel{public static boolean available(){return true;}}
''',
"com/asterion/control/FilesHostProof.java":'''
package com.asterion.control;
import android.content.Intent;
import android.content.ClipData;
import android.net.Uri;
import android.os.Bundle;
public class FilesHostProof{
 static void check(boolean value,String what){if(!value)throw new AssertionError(what);}
 static Uri file(String id,String alias){return new Uri("content","owner.documents",id,alias);}
 static Intent open(){return new Intent(Intent.ACTION_OPEN_DOCUMENT).setFlags(3);}
 static Intent save(){return new Intent(Intent.ACTION_CREATE_DOCUMENT);}
 public static void main(String[] args){
  var h=new ControlFilesActivity();var original=file("123","first");var alias=file("123","second");var fresh=file("456","new");
  h.grants.put(original,1);h.grants.put(alias,3);h.grants.put(fresh,3);
  h.setIntent(new Intent().setData(original));h.onCreate(null);
  h.startActivityForResult(open(),1);int first=h.launched;
  check(h.selection.getFlags()==1,"read picker requested additional access");
  h.onActivityResult(first-1,-1,new Intent().setData(original));
  check(h.returns==0,"stale request reached SDK");
  h.onActivityResult(first,-1,new Intent().setData(original).setFlags(3));
  check(h.returned==1&&h.returnStatus==-1&&h.result.getData()==original&&h.result.getFlags()==0,"clean input not returned");
  h.startActivityForResult(save(),2);h.onActivityResult(h.launched,-1,new Intent().setData(alias));
  check(h.returned==2&&h.returnStatus==0&&h.result==null,"same original provider identity accepted for write");
  h.grants.put(fresh,1);
  h.startActivityForResult(save(),2);h.onActivityResult(h.launched,-1,new Intent().setData(fresh));
  check(h.returnStatus==0,"read-only destination accepted");
  h.grants.put(fresh,3);
  h.startActivityForResult(save(),2);h.onActivityResult(h.launched,-1,new Intent().setData(fresh));
  check(h.returnStatus==-1&&h.result.getData()==fresh,"fresh authorized destination lost");
  h.startActivityForResult(open().putExtra(Intent.EXTRA_ALLOW_MULTIPLE,true),3);
  var clips=ClipData.newRawUri("file",original);clips.addItem(new ClipData.Item(alias));
  h.onActivityResult(h.launched,-1,new Intent().setClipData(clips));
  check(h.returnStatus==0,"same provider document admitted twice");
  h.startActivityForResult(open(),1);int abandoned=h.launched;
  Bundle saved=new Bundle();h.onSaveInstanceState(saved);
  var resumed=new ControlFilesActivity();resumed.onCreate(saved);resumed.grants.put(original,1);
  resumed.startActivityForResult(open(),1);
  check(resumed.launched>abandoned,"picker codes replayed across recreation");
  resumed.onActivityResult(abandoned,-1,new Intent().setData(original));
  check(resumed.returns==0,"previous activity callback accepted");
  resumed.onActivityResult(resumed.launched,-1,new Intent().setData(original));
  check(resumed.returns==1&&resumed.returnStatus==-1,"actual new picker rejected");
 }
}
'''
}

def test_private_files_host_pickers_preserve_selection_authority(tmp_path):
    javac,java=shutil.which("javac"),shutil.which("java")
    if not javac or not java:pytest.skip("JDK required")
    files=[]
    for name,source in STUBS.items():
        p=tmp_path/name;p.parent.mkdir(parents=True,exist_ok=True);p.write_text(source)
        files.append(p)
    actual=FILES/"java/com/asterion/control/ControlFilesActivity.java"
    subprocess.run([javac,"--release","17","-d",str(tmp_path),str(actual),*[str(f) for f in files]],check=True)
    subprocess.run([java,"-cp",str(tmp_path),"com.asterion.control.FilesHostProof"],check=True)

def test_files_host_is_only_packaged_with_the_existing_native_delivery():
    manifest=ET.parse(FILES/"AndroidManifest.xml")
    activities=manifest.findall("./application/activity")
    android="{http://schemas.android.com/apk/res/android}"
    assert len(activities)==1 and activities[0].get(android+"name")=="com.asterion.control.ControlFilesActivity"
    assert activities[0].get(android+"exported")=="false"
    app=(ROOT/"android/app/build.gradle").read_text()
    assert "java.srcDir(new File(nativeDelivery, 'java'))" in app
    assert "java.srcDir('src/nativeFiles/java')" in app
    assert "if (nativeDelivery != null) {\n    sourceSets.debug.manifest.srcFile 'src/nativeFiles/AndroidManifest.xml'" in app
    assert "sourceSets.release.manifest.srcFile 'src/nativeFiles/AndroidManifest.xml'" in app
    work=(ROOT/"android/app/src/main/java/com/asterion/control/ControlCognitionActivity.java").read_text()
    assert 'button("Open Asterion Files",this::openFilesWorkspace)' in work
    assert "files.resolveActivity(getPackageManager())==null" in work
