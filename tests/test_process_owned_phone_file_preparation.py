"""Actual PhoneExportStore and process-owned local worker with inert SAF/storage boundaries."""
from pathlib import Path
import os
import shutil
import subprocess

ROOT=Path(__file__).resolve().parents[1]
SRC=ROOT/"android/app/src/main/java/com/asterion/control"


def test_file_preparation_survives_view_recreation_and_reconciles_exact_export_ids(tmp_path):
    jdk=os.environ.get("CONTROL_JDK")
    java=str(Path(jdk)/"bin/java") if jdk else shutil.which("java")
    javac=str(Path(jdk)/"bin/javac") if jdk else shutil.which("javac")
    if not java or not javac:
        import pytest
        pytest.skip("JDK required")
    files={
      "org/json/JSONObject.java":r'''
package org.json;
import java.util.*;
public class JSONObject extends LinkedHashMap<String,Object>{
 private static final java.util.concurrent.ConcurrentHashMap<String,JSONObject> saved=new java.util.concurrent.ConcurrentHashMap<>();
 public static final Object NULL=new Object(){public String toString(){return "null";}};
 public JSONObject(){}
 public JSONObject(String raw){JSONObject original=saved.get(raw);if(original==null)throw new IllegalArgumentException(raw);putAll(original.copy());}
 public JSONObject copy(){JSONObject c=new JSONObject();for(var e:entrySet())c.put(e.getKey(),cloneValue(e.getValue()));return c;}
 static Object cloneValue(Object v){return v instanceof JSONObject j?j.copy():v instanceof JSONArray a?a.copy():v;}
 public JSONObject put(String k,Object v){super.put(k,v);return this;}
 public Object opt(String k){return get(k);}
 public boolean has(String k){return containsKey(k);}
 public int length(){return size();}
 public String optString(String k){return optString(k,"");}
 public String optString(String k,String d){Object v=get(k);return v==null||v==NULL?d:String.valueOf(v);}
 public String getString(String k){return (String)get(k);}
 public int optInt(String k){return optInt(k,0);}
 public int optInt(String k,int d){Object v=get(k);return v instanceof Number n?n.intValue():d;}
 public int getInt(String k){return ((Number)get(k)).intValue();}
 public long optLong(String k,long d){Object v=get(k);return v instanceof Number n?n.longValue():d;}
 public long optLong(String k){return optLong(k,0);}
 public long getLong(String k){return ((Number)get(k)).longValue();}
 public boolean optBoolean(String k,boolean d){Object v=get(k);return v instanceof Boolean b?b:d;}
 public boolean optBoolean(String k){return optBoolean(k,false);}
 public JSONObject optJSONObject(String k){Object v=get(k);return v instanceof JSONObject j?j:null;}
 public JSONArray getJSONArray(String k){return (JSONArray)get(k);}
 public JSONObject getJSONObject(String k){return (JSONObject)get(k);}
 public String toString(){String raw=super.toString();saved.put(raw,copy());return raw;}
}''',
      "org/json/JSONArray.java":r'''
package org.json;
public class JSONArray extends java.util.ArrayList<Object>{
 public JSONArray put(Object value){add(value);return this;}
 public int length(){return size();}
 public JSONObject getJSONObject(int i){return (JSONObject)get(i);}
 public JSONArray copy(){JSONArray out=new JSONArray();for(Object value:this)out.put(JSONObject.cloneValue(value));return out;}
}''',
      "android/content/SharedPreferences.java":r'''
package android.content;
public class SharedPreferences{
 final java.util.concurrent.ConcurrentHashMap<String,Object> items=new java.util.concurrent.ConcurrentHashMap<>();
 public interface OnSharedPreferenceChangeListener{void onSharedPreferenceChanged(SharedPreferences prefs,String key);}
 final java.util.Set<OnSharedPreferenceChangeListener> listeners=new java.util.concurrent.CopyOnWriteArraySet<>();
 public void registerOnSharedPreferenceChangeListener(OnSharedPreferenceChangeListener listener){listeners.add(listener);}
 public void unregisterOnSharedPreferenceChangeListener(OnSharedPreferenceChangeListener listener){listeners.remove(listener);}
 public int listenerCount(){return listeners.size();}
 public String getString(String k,String d){return (String)items.getOrDefault(k,d);}
 public boolean getBoolean(String k,boolean d){return (boolean)items.getOrDefault(k,d);}
 private SharedPreferences put(String k,Object v){if(!java.util.Objects.equals(items.put(k,v),v))for(var listener:listeners)listener.onSharedPreferenceChanged(this,k);return this;}
 public SharedPreferences putString(String k,String v){return put(k,v);}
 public SharedPreferences putBoolean(String k,boolean v){return put(k,v);}
}''',
      "android/net/Uri.java":r'''
package android.net;
public record Uri(String value){
 public static Uri parse(String value){return new Uri(value);}
 public String getScheme(){return "content";}
 public String toString(){return value;}
}''',
      "android/database/Cursor.java":r'''
package android.database;
public class Cursor implements AutoCloseable{
 public static final int FIELD_TYPE_INTEGER=1;
 final String name;final int size;
 public Cursor(String name,int size){this.name=name;this.size=size;}
 public boolean moveToFirst(){return true;}
 public boolean isNull(int index){return false;}
 public String getString(int index){return name;}
 public int getType(int index){return FIELD_TYPE_INTEGER;}
 public long getLong(int index){return size;}
 public void close(){}
}''',
      "android/provider/OpenableColumns.java":"package android.provider;public class OpenableColumns{public static final String DISPLAY_NAME=\"name\",SIZE=\"size\";}",
      "android/content/Context.java":r'''
package android.content;
import java.io.*;import java.util.*;import java.util.concurrent.*;
import android.net.Uri;import android.database.Cursor;
public class Context{
 public static final int MODE_PRIVATE=0;
 public final File root;public final Context app;
 public final Map<String,SharedPreferences> prefs=new ConcurrentHashMap<>();
 public final Map<Uri,byte[]> docs=new ConcurrentHashMap<>();
 public final List<Uri> opened=Collections.synchronizedList(new ArrayList<>());
 public volatile Uri blocked;public volatile boolean policy=true;
 public volatile CountDownLatch entering=new CountDownLatch(1),release=new CountDownLatch(1);
 public Context(File root){this.root=root;app=this;}
 public Context(Context app){this.root=app.root;this.app=app;}
 public Context getApplicationContext(){return app;}
 public SharedPreferences getSharedPreferences(String name,int mode){return app.prefs.computeIfAbsent(name,k->new SharedPreferences());}
 public File getNoBackupFilesDir(){return root;}
 public Context getContentResolver(){return app;}
 public int checkUriPermission(Uri uri,int pid,int uid,int flags){return 0;}
 public Cursor query(Uri uri,String[] fields,String filter,String[] args,String order){return new Cursor("fixture-file",docs.get(uri).length);}
 public InputStream openInputStream(Uri uri){
    opened.add(uri);
    return new ByteArrayInputStream(docs.get(uri)){
      boolean first=true;
      @Override public int read(byte[] b,int off,int len){
        if(first&&uri.equals(blocked)){first=false;entering.countDown();
          try{release.await(5,TimeUnit.SECONDS);}catch(InterruptedException stopped){Thread.currentThread().interrupt();}}
        return super.read(b,off,len);
      }
    };
 }
}''',
      "android/content/Intent.java":"package android.content;public class Intent{public static final int FLAG_GRANT_READ_URI_PERMISSION=1;}",
      "android/content/pm/PackageManager.java":"package android.content.pm;public class PackageManager{public static final int PERMISSION_GRANTED=0;}",
      "android/os/Process.java":"package android.os;public class Process{public static int myPid(){return 1;}public static int myUid(){return 2;}}",
      "android/os/SystemClock.java":"package android.os;public class SystemClock{public static long elapsedRealtime(){return System.nanoTime()/1000000;}}",
      "android/util/AtomicFile.java":r'''
package android.util;
import java.io.*;import java.nio.file.*;
public class AtomicFile{
 final File file,stage;
 public static volatile boolean failMemberCommit;
 public AtomicFile(File file){this.file=file;stage=new File(file+".new");}
 public File getBaseFile(){return file;}
 public FileInputStream openRead()throws IOException{return new FileInputStream(file);}
 public byte[] readFully()throws IOException{return Files.readAllBytes(file.toPath());}
 public FileOutputStream startWrite()throws IOException{return new FileOutputStream(stage);}
 public void failWrite(FileOutputStream s)throws IOException{s.close();stage.delete();}
 public void finishWrite(FileOutputStream s)throws IOException{
  s.close();
  if(failMemberCommit&&file.getName().equals("folder-operation-v1.json")&&Files.readString(stage.toPath()).contains("sha256=")){
    failMemberCommit=false;return; // preserve the exact prior durable member intent
  }
  Files.move(stage.toPath(),file.toPath(),StandardCopyOption.REPLACE_EXISTING);
 }
 public void delete(){file.delete();stage.delete();}
}''',
      "com/asterion/control/PreparationHost.java":r'''
package com.asterion.control;
import android.content.Context;import android.net.Uri;import java.nio.file.*;import java.io.*;import java.util.*;
import java.util.concurrent.*;import org.json.*;
class AgentService{
 static final String PREF_REMOTE_ENABLED="remote_enabled";
 static String token(Context c){return c.getSharedPreferences("agent",0).getString("token","");}
}
class ControlSecurityPolicy{static boolean canRemote(Context c,String m,String p){return c.app.policy;}}
class TransferCapacityPolicy{static final long MAX_FILE_BYTES=(1L<<53)-1;}
class FolderBundle{
 static final String SUFFIX=".control-folder.zip";
 interface Progress{void update(String phase,long bytes)throws Exception;}
 static class Summary{String root;int files,directories;long bytes;Object restored;}
 static void pack(Object tree,String root,File file,Progress p){throw new AssertionError();}
 static void checkpoint()throws InterruptedException{if(Thread.currentThread().isInterrupted())throw new InterruptedException();}
}
class FolderDocuments{String rootId;FolderDocuments(Context c,Uri uri){throw new AssertionError();}}
public class PreparationHost {
 static final String WIN="w".repeat(40),PHONE="p".repeat(48);
 static final Uri FIRST=Uri.parse("content://private-folder/one"),SECOND=Uri.parse("content://private-folder/two"),THIRD=Uri.parse("content://private-folder/three");
 static void require(boolean valid){if(!valid)throw new AssertionError();}
 static Context app(Path root,String name)throws Exception{
    Context app=new Context(Files.createDirectory(root.resolve(name)).toFile());
    app.getSharedPreferences("control",0).putString("url","https://owner-pc:8911").putString("token",WIN);
    app.getSharedPreferences("agent",0).putString("token",PHONE).putBoolean("remote_enabled",true);
    app.docs.put(FIRST,new byte[600000]);app.docs.put(SECOND,new byte[3000]);app.docs.put(THIRD,new byte[17]);
    return app;
 }
 static JSONObject wait(Context context,String id)throws Exception{
    long end=System.nanoTime()+TimeUnit.SECONDS.toNanos(8);
    while(FolderLocalOperation.active()&&System.nanoTime()<end)Thread.sleep(5);
    require(!FolderLocalOperation.active());
    JSONObject row=FolderLocalOperation.status(context);
    require(id.equals(row.optString("id"))&&!row.optBoolean("worker_active")&&!row.optBoolean("replay_allowed"));
    return row;
 }
 public static void main(String[] args)throws Exception{
  Path root=Path.of(args[0]);
  Context app=app(root,"recreated");app.blocked=FIRST;
  String id=FolderLocalOperation.startFiles(new Context(app),List.of(FIRST,SECOND,THIRD),PhoneExportStore.capturePreparationScope(app));
  require(app.entering.await(3,TimeUnit.SECONDS));
  Context recreated=new Context(app);
  JSONObject live=FolderLocalOperation.status(recreated);
  require(live.optBoolean("worker_active")&&live.optInt("selected_count")==3&&id.equals(live.optString("id")));
  app.release.countDown();JSONObject complete=wait(recreated,id);
  require("completed".equals(complete.optString("state"))&&complete.optInt("prepared_count")==3&&complete.optInt("available_count")==3);
  String ledger=Files.readString(app.root.toPath().resolve("folder-operation-v1.json"));
  require(!ledger.contains("content://")&&!ledger.contains(WIN)&&!ledger.contains(PHONE));
  require(PhoneExportStore.list(app).getJSONArray("exports").length()==3&&app.opened.size()==3);
  Context changed=app(root,"pairing");changed.blocked=SECOND;
  id=FolderLocalOperation.startFiles(changed,List.of(FIRST,SECOND,THIRD),PhoneExportStore.capturePreparationScope(changed));
  require(changed.entering.await(3,TimeUnit.SECONDS));
  changed.getSharedPreferences("control",0).putString("token","z".repeat(40));changed.release.countDown();
  JSONObject revoked=wait(changed,id);
  require(revoked.optInt("prepared_count")==1&&revoked.optInt("available_count")==0&&changed.opened.size()==2);
  require(PhoneExportStore.list(changed).getJSONArray("exports").length()==0&&
      PhoneExportStore.list(changed).optInt("unavailable_count")==1);
  // A changed Windows pairing cannot read the previously approved copy,
  // but it has not been deleted or reconstructed under a new grant.
  try(var paths=Files.list(changed.root.toPath().resolve("native-phone-export-v1"))){
    require(paths.filter(path->path.getFileName().toString().endsWith(".bin")).count()==1);
  }
  changed.getSharedPreferences("control",0).putString("token",WIN);
  require(PhoneExportStore.list(changed).getJSONArray("exports").length()==1);
  Context restored=app(root,"away-back");restored.blocked=SECOND;
  id=FolderLocalOperation.startFiles(restored,List.of(FIRST,SECOND,THIRD),PhoneExportStore.capturePreparationScope(restored));
  require(restored.entering.await(3,TimeUnit.SECONDS));
  restored.getSharedPreferences("control",0).putString("token","z".repeat(40)).putString("token",WIN);
  restored.release.countDown();JSONObject awayBack=wait(restored,id);
  require(awayBack.optInt("prepared_count")==1&&awayBack.optInt("available_count")==1&&restored.opened.size()==2);
  require(restored.getSharedPreferences("control",0).listenerCount()==0&&
          restored.getSharedPreferences("agent",0).listenerCount()==0&&restored.getSharedPreferences("owner_security_policy_v1",0).listenerCount()==0);
  Context policy=app(root,"policy");policy.blocked=SECOND;
  id=FolderLocalOperation.startFiles(policy,List.of(FIRST,SECOND,THIRD),PhoneExportStore.capturePreparationScope(policy));
  require(policy.entering.await(3,TimeUnit.SECONDS));
  policy.getSharedPreferences("owner_security_policy_v1",0).putString("mode","lockdown").putString("mode","normal");
  policy.release.countDown();JSONObject restoredPolicy=wait(policy,id);
  require(restoredPolicy.optInt("prepared_count")==1&&restoredPolicy.optInt("available_count")==1&&policy.opened.size()==2);
  Context cancelled=app(root,"cancelled");cancelled.blocked=FIRST;
  id=FolderLocalOperation.startFiles(cancelled,List.of(FIRST,SECOND),PhoneExportStore.capturePreparationScope(cancelled));
  require(cancelled.entering.await(3,TimeUnit.SECONDS)&&FolderLocalOperation.cancel(id));cancelled.release.countDown();
  JSONObject stopped=wait(cancelled,id);
  require("cancelled".equals(stopped.optString("state"))&&stopped.optInt("prepared_count")==0&&cancelled.opened.size()==1);
  Context crashed=app(root,"checkpoint");
  android.util.AtomicFile.failMemberCommit=true;
  id=FolderLocalOperation.startFiles(crashed,List.of(FIRST,SECOND),PhoneExportStore.capturePreparationScope(crashed));
  JSONObject recovered=wait(crashed,id);
  require("outcome_unknown".equals(recovered.optString("state"))&&recovered.optInt("prepared_count")==1&&
     recovered.optInt("available_count")==1&&crashed.opened.size()==1);
  require(PhoneExportStore.list(crashed).getJSONArray("exports").length()==1);
  System.out.println("Actual file snapshots, view recreation, exact pairing withdrawal, cancellation and committed export recovery passed");
  System.exit(0);
 }
}
'''}
    paths=[]
    for name,value in files.items():
        path=tmp_path/name;path.parent.mkdir(parents=True,exist_ok=True);path.write_text(value);paths.append(str(path))
    subprocess.run([javac,"-d",str(tmp_path),str(SRC/"PhoneExportStore.java"),str(SRC/"FolderLocalOperation.java"),*paths],check=True,timeout=30)
    subprocess.run([java,"-cp",str(tmp_path),"com.asterion.control.PreparationHost",str(tmp_path)],check=True,timeout=35)
