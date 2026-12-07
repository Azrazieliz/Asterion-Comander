package com.asterion.control;

import android.content.Context;
import android.content.SharedPreferences;
import android.view.accessibility.AccessibilityEvent;
import org.json.JSONObject;
import java.io.File;
import java.io.FileOutputStream;
import java.io.RandomAccessFile;
import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;
import java.util.Arrays;
import java.util.Comparator;
import android.os.SystemClock;
import java.util.concurrent.ThreadPoolExecutor;
import java.util.concurrent.ArrayBlockingQueue;
import java.util.concurrent.TimeUnit;
import java.util.concurrent.RejectedExecutionException;

/**
 * Phone-native evidence recorder for user-selected Asterion applications.
 * Records Android events and bounded MediaProjection samples; no AI inference,
 * no third-party upload and no access to non-target app content.
 */
final class AppObservation {
  private static final ThreadPoolExecutor IO=new ThreadPoolExecutor(1,1,0L,TimeUnit.MILLISECONDS,
    new ArrayBlockingQueue<>(8),r->new Thread(r,"asterion-observation"),new ThreadPoolExecutor.AbortPolicy());
  private static final long MIN_FRAME_MS=5000L, MAX_FRAMES_BYTES=256L*1024*1024;
  private static final long FOREGROUND_SETTLE_MS=350L;
  private static final long MAX_LOG_BYTES=8L*1024*1024;
  private static volatile String foreground="";
  private static volatile long lastEventMs=0L, lastFrameMs=0L;
  private static volatile String latestFrame="";
  private static volatile long eventCount=0, frameCount=0;
  // All admission, session changes and publication use the same monitor.
  private static long generation=0,startedElapsed=0,foregroundSince=0,dropped=0;
  private static boolean current(Context c,long epoch,String pkg){
    return generation==epoch&&enabled(c)&&pkg.equals(target(c));
  }
  private static void enqueue(Runnable action){
    try{IO.execute(action);}catch(RejectedExecutionException full){dropped++;}
  }
  private AppObservation(){}
  private static SharedPreferences prefs(Context c){
    return c.getSharedPreferences("asterion_observation",Context.MODE_PRIVATE);
  }
  static boolean enabled(Context c){return prefs(c).getBoolean("enabled",false);}
  static String target(Context c){return prefs(c).getString("target","");}
  static synchronized JSONObject configure(Context c,boolean enabled,String packageName) throws Exception {
    // Asterion Pilot operates third-party Android games (not com.asterion.*).
    // Record only the owner-selected foreground package, never system UI or ChatGPT.
    if(enabled && (packageName==null ||
        !packageName.matches("[A-Za-z][A-Za-z0-9_]*(\\.[A-Za-z][A-Za-z0-9_]*){1,12}") ||
        packageName.equals("com.openai.chatgpt") ||
        packageName.equals("com.asterion.control") ||
        packageName.startsWith("com.android.") ||
        packageName.startsWith("com.google.android.") ||
        packageName.startsWith("com.samsung.android.") ||
        packageName.startsWith("com.sec.android.")))
      throw new IllegalArgumentException("Choose an explicitly authorized game package");
    if(!enabled)packageName=target(c);
    if(!prefs(c).edit().putBoolean("enabled",enabled).putString("target",packageName)
      .putLong("started_ms",System.currentTimeMillis()).commit())
      throw new IllegalStateException("Observation consent could not be persisted");
    generation++;
    IO.getQueue().clear(); // discarded tasks belong to the previous consent
    startedElapsed=SystemClock.elapsedRealtime();
    latestFrame="";lastFrameMs=0;lastEventMs=0;eventCount=0;frameCount=0;dropped=0;
    return status(c);
  }
  private static File folder(Context c,String pkg,boolean create){
    if(pkg==null||!pkg.matches("[A-Za-z][A-Za-z0-9_]*(\\.[A-Za-z][A-Za-z0-9_]*){1,12}"))
      return null;
    File location=c.getExternalFilesDir(null);
    if(location==null)location=c.getFilesDir();
    File base=new File(location,"observations");
    File dir=new File(base,pkg.replace('.','_'));
    if(create&&!dir.isDirectory()&&!dir.mkdirs())
      throw new IllegalStateException("Observation storage unavailable");
    return dir;
  }
  static synchronized JSONObject status(Context c)throws Exception {
    return new JSONObject().put("enabled",enabled(c)).put("target",target(c))
      .put("capture",CaptureService.active)
      .put("foreground",foreground)
      .put("frames_sampled_this_session",frameCount)
      .put("events_sampled_this_session",eventCount)
      .put("dropped_records_this_session",dropped)
      .put("queued_records",IO.getQueue().size())
      .put("latest_frame",latestFrame)
      .put("started_ms",prefs(c).getLong("started_ms",0));
  }
  private static void append(File file,JSONObject item)throws Exception {
    // Refuse further growth if rotation cannot make room.
    byte[] line=(item.toString()+"\n").getBytes(StandardCharsets.UTF_8);
    if(file.length()+line.length>MAX_LOG_BYTES){
      rotateLog(file);
      if(file.length()+line.length>MAX_LOG_BYTES)throw new IllegalStateException("Observation log quota");
    }
    try (FileOutputStream stream=new FileOutputStream(file,true)) {
      stream.write(line);
      stream.flush();
    }
  }
  private static void rotateLog(File file){
    File staged=new File(file.getParentFile(),file.getName()+".rotating");
    try(RandomAccessFile input=new RandomAccessFile(file,"r")){
      long skip=Math.max(0L,input.length()-MAX_LOG_BYTES/2L);
      input.seek(skip);
      if(skip>0L)input.readLine(); // skip the partial JSONL record
      try(FileOutputStream output=new FileOutputStream(staged,false)){
        byte[] buffer=new byte[8192];int count;
        while((count=input.read(buffer))!=-1)output.write(buffer,0,count);
        output.getFD().sync();
      }
      if(!staged.renameTo(file)){
        staged.delete();
        throw new IllegalStateException("Cannot rotate observation record");
      }
    }catch(Exception error){
      staged.delete();
    }
  }
  static synchronized void event(Context c,AccessibilityEvent e) {
    if(e==null)return;
    String pkg=e.getPackageName()==null?"":e.getPackageName().toString();
    long now=SystemClock.elapsedRealtime();
    if(!pkg.equals(foreground)){foreground=pkg;foregroundSince=now;}
    if(!enabled(c)||!pkg.equals(target(c)))return;
    if(lastEventMs>0&&now-lastEventMs<800)return;
    lastEventMs=now;
    int type=e.getEventType();
    long epoch=generation,wall=System.currentTimeMillis();
    Context app=c.getApplicationContext();
    enqueue(()->{
      synchronized(AppObservation.class){
        if(!current(app,epoch,pkg))return;
        try{
          append(new File(folder(app,pkg,true),"events.jsonl"),new JSONObject()
            .put("time_ms",wall).put("package",pkg).put("event_type",type));
          eventCount++;
        }catch(Exception unavailable){dropped++;}
      }
    });
  }
  static void sample(Context c) {
    final String pkg;
    final long epoch;
    long now=SystemClock.elapsedRealtime();
    synchronized(AppObservation.class){
      if(!enabled(c)||!CaptureService.active)return;
      if(lastFrameMs>0&&now-lastFrameMs<Math.max(MIN_FRAME_MS,PerformanceManager.observationIntervalMs()))return;
      pkg=target(c);epoch=generation;
      if(!pkg.equals(foreground))return;
    }
    // currentPackage posts to Accessibility's main thread. Never await
    // that callback while holding the observation lock (Accessibility
    // events and the owner's Stop action also acquire it).
    ControlAccessibilityService access=ControlAccessibilityService.active;
    if(access==null||!pkg.equals(access.currentPackage()))return;
    CaptureService.Frame snapshot=CaptureService.currentFrame(1200L);
    if(snapshot==null)return;
    byte[] bytes=snapshot.jpeg;
    if(bytes==null||bytes.length<2048||bytes.length>1500000)return;
    if(!pkg.equals(access.currentPackage()))return;
    long wall=snapshot.capturedAtMs;
    Context app=c.getApplicationContext();
    synchronized(AppObservation.class){
      if(!current(app,epoch,pkg)||access!=ControlAccessibilityService.active||
         !CaptureService.currentCaptureGeneration(snapshot)||!pkg.equals(foreground)||
         !snapshot.fresh(SystemClock.elapsedRealtime(),1200L)||
         snapshot.capturedElapsedMs<Math.max(startedElapsed,foregroundSince)+FOREGROUND_SETTLE_MS)return;
      lastFrameMs=now;
      enqueue(()->{
      synchronized(AppObservation.class){
        if(!current(app,epoch,pkg)||!CaptureService.currentCaptureGeneration(snapshot))return;
        File file=null;boolean created=false;
        try {
          File dir=folder(app,pkg,true);
          file=new File(dir,"frame-"+wall+".jpg");
          if(!file.createNewFile()){dropped++;return;}
          created=true;
          try(FileOutputStream out=new FileOutputStream(file)){out.write(bytes);out.getFD().sync();}
          byte[] digest=MessageDigest.getInstance("SHA-256").digest(bytes);
          StringBuilder sha=new StringBuilder();
          for(byte value:digest)sha.append(String.format(java.util.Locale.ROOT,"%02x",value&255));
          append(new File(dir,"frames.jsonl"),new JSONObject()
            .put("time_ms",wall).put("package",pkg)
            .put("frame",file.getName()).put("bytes",bytes.length).put("sha256",sha.toString()));
          latestFrame=file.getName();frameCount++;
          trim(dir);
        }catch(Exception unavailable){
          if(created&&file!=null)file.delete();
          dropped++;
        }
      }
      });
    }
  }
  static synchronized JSONObject recentEvents(Context c,int limit)throws Exception {
    limit=Math.max(1,Math.min(limit,80));
    String pkg=target(c);
    File dir=folder(c,pkg,false);
    org.json.JSONArray items=new org.json.JSONArray();
    if(dir==null)return new JSONObject().put("target",pkg).put("events",items);
    File log=new File(dir,"events.jsonl");
    if(!log.isFile())return new JSONObject().put("target",pkg).put("events",items);
    java.util.ArrayDeque<String> ring=new java.util.ArrayDeque<>();
    try(java.io.BufferedReader reader=new java.io.BufferedReader(new java.io.InputStreamReader(
        new java.io.FileInputStream(log),StandardCharsets.UTF_8))){
      String line;
      while((line=reader.readLine())!=null){
        if(ring.size()==limit)ring.removeFirst();
        ring.addLast(line);
      }
    }
    for(String line:ring)try{
      JSONObject entry=new JSONObject(line);
      if(pkg.equals(entry.optString("package")))items.put(entry);
    }catch(Exception ignored){}
    return new JSONObject().put("events",items).put("target",pkg);
  }
  /** Recently recorded frames that have not been pruned by the storage quota.
   * No guessing based on application time; metadata is persisted by the device.
   */
  static synchronized JSONObject timeline(Context c,int limit)throws Exception {
    limit=Math.max(1,Math.min(limit,100));
    String pkg=target(c);
    File dir=folder(c,pkg,false);
    org.json.JSONArray entries=new org.json.JSONArray();
    if(dir==null)return new JSONObject().put("target",pkg)
      .put("frames",entries).put("retention_bytes",MAX_FRAMES_BYTES);
    File log=new File(dir,"frames.jsonl");
    if(!log.isFile())return new JSONObject().put("target",target(c))
      .put("frames",entries).put("retention_bytes",MAX_FRAMES_BYTES);
    java.util.ArrayDeque<JSONObject> ring=new java.util.ArrayDeque<>();
    try(java.io.BufferedReader reader=new java.io.BufferedReader(new java.io.InputStreamReader(
      new java.io.FileInputStream(log),StandardCharsets.UTF_8))){
      String line;
      while((line=reader.readLine())!=null){
        try{
          JSONObject item=new JSONObject(line);
          if(!pkg.equals(item.optString("package")))continue;
          String name=item.optString("frame","");
          if(!name.matches("frame-[0-9]{10,15}\\.jpg"))continue;
          File image=new File(dir,name);
          if(!image.isFile()||image.length()<2048||image.length()>1500000)continue;
          if(ring.size()>=limit)ring.removeFirst();
          ring.addLast(item);
        }catch(Exception ignored){}
      }
    }
    for(JSONObject entry:ring)entries.put(entry);
    return new JSONObject().put("target",target(c)).put("frames",entries)
      .put("retention_bytes",MAX_FRAMES_BYTES);
  }
  static synchronized byte[] recordedFrame(Context c,String name)throws Exception {
    if(name==null||!name.matches("frame-[0-9]{10,15}\\.jpg"))return null;
    File dir=folder(c,target(c),false);
    if(dir==null)return null;
    File file=new File(dir,name);
    if(!file.isFile()||file.length()<2048||file.length()>1500000)return null;
    byte[] pixels;
    try(java.io.FileInputStream stream=new java.io.FileInputStream(file)){
      pixels=stream.readNBytes(1500001);
    }
    if(pixels.length<2048||pixels.length>1500000)return null;
    // A filename alone is not evidence that these bytes belong to the
    // selected application. Verify the retained manifest and exact digest.
    String pkg=target(c);
    StringBuilder digest=new StringBuilder();
    for(byte b:MessageDigest.getInstance("SHA-256").digest(pixels))
      digest.append(String.format(java.util.Locale.ROOT,"%02x",b&255));
    File manifest=new File(dir,"frames.jsonl");
    if(!manifest.isFile()||manifest.length()>MAX_LOG_BYTES)return null;
    boolean matched=false;
    try(java.io.BufferedReader reader=new java.io.BufferedReader(new java.io.InputStreamReader(
      new java.io.FileInputStream(manifest),StandardCharsets.UTF_8))){
      String line;
      while((line=reader.readLine())!=null){
        JSONObject entry;
        try{entry=new JSONObject(line);}catch(Exception invalid){continue;}
        if(!name.equals(entry.optString("frame")))continue;
        if(!pkg.equals(entry.optString("package"))||entry.optLong("bytes",-1)!=pixels.length||
           !digest.toString().equals(entry.optString("sha256")))return null;
        matched=true;
      }
    }
    return matched?pixels:null;
  }
  static synchronized byte[] latestRecordedFrame(Context c)throws Exception {
    return recordedFrame(c,latestFrame);
  }
  private static void trim(File dir) {
    File[] frames=dir.listFiles((d,name)->name.startsWith("frame-")&&name.endsWith(".jpg"));
    if(frames==null)return;
    Arrays.sort(frames,Comparator.comparing(File::getName));
    long total=0;for(File frame:frames)total+=frame.length();
    for(File frame:frames){
      if(total<=MAX_FRAMES_BYTES)break;
      long bytes=frame.length();
      if(frame.delete())total-=bytes;
    }
  }
}
