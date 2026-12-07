package com.asterion.control;

import android.content.Context;
import android.content.ContextWrapper;
import android.content.SharedPreferences;
import android.graphics.Bitmap;
import android.os.SystemClock;
import android.view.accessibility.AccessibilityEvent;
import org.json.JSONObject;
import java.io.ByteArrayOutputStream;
import java.io.File;
import java.io.FileOutputStream;
import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;
import java.util.UUID;

/** Actual observation session, bounded queue and retained evidence tests.
 * No MediaProjection grant, actual third-party app or user files are used. */
final class ObservationIsolationProbe {
  private static void require(boolean value,String label){
    if(!value)throw new AssertionError(label);
  }
  private static void event(Context context,String pkg){
    AccessibilityEvent e=AccessibilityEvent.obtain(AccessibilityEvent.TYPE_WINDOW_STATE_CHANGED);
    try{e.setPackageName(pkg);AppObservation.event(context,e);}finally{e.recycle();}
  }
  private static void waitForEvent(Context context)throws Exception{
    long deadline=SystemClock.elapsedRealtime()+5000L;
    while(SystemClock.elapsedRealtime()<deadline){
      if(AppObservation.status(context).getLong("events_sampled_this_session")==1)return;
      Thread.sleep(25L);
    }
    throw new AssertionError("Current observation event did not reach disk");
  }
  private static String sha(byte[] bytes)throws Exception{
    StringBuilder digest=new StringBuilder();
    for(byte b:MessageDigest.getInstance("SHA-256").digest(bytes))
      digest.append(String.format(java.util.Locale.ROOT,"%02x",b&255));
    return digest.toString();
  }
  private static void write(File file,byte[] bytes)throws Exception{
    try(FileOutputStream out=new FileOutputStream(file)){out.write(bytes);out.getFD().sync();}
  }
  private static void remove(File file){
    File[] children=file.listFiles();
    if(children!=null)for(File child:children)remove(child);
    file.delete();
  }
  static void run(Context context)throws Exception{
    String suffix=UUID.randomUUID().toString().replace("-","");
    File root=new File(context.getCacheDir(),"observation-probe-"+suffix);
    require(root.mkdir(),"isolated observation fixture");
    Context isolated=new ContextWrapper(context){
      @Override public Context getApplicationContext(){return this;}
      @Override public File getFilesDir(){return root;}
      @Override public File getExternalFilesDir(String type){return root;}
      @Override public SharedPreferences getSharedPreferences(String name,int mode){
        return context.getSharedPreferences(name+"-"+suffix,mode);
      }
    };
    String a="test.observation.first",b="test.observation.second";
    try{
      // The writer cannot publish while this monitor is held. Reconfiguration
      // invalidates both queued and already-dequeued-but-blocked records.
      synchronized(AppObservation.class){
        AppObservation.configure(isolated,true,a);
        event(isolated,a);
        AppObservation.configure(isolated,true,b);
        event(isolated,b);
      }
      waitForEvent(isolated);
      require(AppObservation.recentEvents(isolated,80).getJSONArray("events").length()==1,
        "old session did not write into new session");
      require(b.equals(AppObservation.recentEvents(isolated,80).getJSONArray("events").getJSONObject(0).getString("package")),
        "actual new package attribution");
      require(!new File(root,"observations/"+a.replace('.','_')+"/events.jsonl").exists(),
        "obsolete consent work discarded");
      synchronized(AppObservation.class){
        AppObservation.configure(isolated,true,b);
        event(isolated,b);
        AppObservation.configure(isolated,false,"");
      }
      Thread.sleep(100);
      require(!AppObservation.status(isolated).getBoolean("enabled"),"observation stopped");
      require(AppObservation.recentEvents(isolated,80).getJSONArray("events").length()==1,
        "no queued write after Stop");
      // Same package on a new session cannot inherit an old pending record.
      synchronized(AppObservation.class){
        AppObservation.configure(isolated,true,b);
        event(isolated,b);
        AppObservation.configure(isolated,true,b);
        event(isolated,b);
      }
      waitForEvent(isolated);
      require(AppObservation.recentEvents(isolated,80).getJSONArray("events").length()==2,
        "same-package generation checked");

      Bitmap bitmap=Bitmap.createBitmap(128,128,Bitmap.Config.ARGB_8888);
      int[] pixels=new int[128*128];
      java.util.Random random=new java.util.Random(23);
      for(int i=0;i<pixels.length;i++)pixels[i]=0xff000000|(random.nextInt()&0xffffff);
      bitmap.setPixels(pixels,0,128,0,0,128,128);
      ByteArrayOutputStream buffer=new ByteArrayOutputStream();
      require(bitmap.compress(Bitmap.CompressFormat.JPEG,90,buffer),"fixture JPEG encoding");
      bitmap.recycle();
      byte[] jpeg=buffer.toByteArray();require(jpeg.length>=2048,"bounded real JPEG fixture");
      File dir=new File(root,"observations/"+b.replace('.','_'));
      String name="frame-1700000000000.jpg";
      File image=new File(dir,name),manifest=new File(dir,"frames.jsonl");
      write(image,jpeg);
      require(AppObservation.recordedFrame(isolated,name)==null,"unindexed bytes refused");
      JSONObject entry=new JSONObject().put("frame",name).put("package",a)
        .put("time_ms",1700000000000L).put("bytes",jpeg.length).put("sha256",sha(jpeg));
      write(manifest,(entry.toString()+"\n").getBytes(StandardCharsets.UTF_8));
      require(AppObservation.recordedFrame(isolated,name)==null,"different package refused");
      entry.put("package",b);
      write(manifest,(entry.toString()+"\n").getBytes(StandardCharsets.UTF_8));
      require(java.util.Arrays.equals(jpeg,AppObservation.recordedFrame(isolated,name)),"exact retained bytes");
      byte[] changed=jpeg.clone();changed[changed.length/2]^=1;write(image,changed);
      require(AppObservation.recordedFrame(isolated,name)==null,"same-size corruption refused");
    }finally{
      AppObservation.configure(isolated,false,"");
      isolated.getSharedPreferences("asterion_observation",Context.MODE_PRIVATE).edit().clear().commit();
      remove(root);
    }
  }
}
