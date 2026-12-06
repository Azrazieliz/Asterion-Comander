package com.asterion.control;

import android.app.Notification;
import android.app.NotificationChannel;
import android.app.NotificationManager;
import android.app.Service;
import android.content.Context;
import android.content.Intent;
import android.content.pm.ServiceInfo;
import android.graphics.Bitmap;
import android.graphics.PixelFormat;
import android.hardware.display.DisplayManager;
import android.hardware.display.VirtualDisplay;
import android.media.Image;
import android.media.ImageReader;
import android.media.projection.MediaProjection;
import android.media.projection.MediaProjectionManager;
import android.os.Build;
import android.os.Handler;
import android.os.HandlerThread;
import android.os.IBinder;
import android.util.DisplayMetrics;
import android.view.WindowManager;
import java.io.ByteArrayOutputStream;
import java.nio.ByteBuffer;

/** One explicit MediaProjection grant yields a continuously updated compressed frame. */
public final class CaptureService extends Service {
  public static volatile byte[] latest;
  public static volatile long latestAtMs = 0L;
  public static volatile int width = 0, height = 0;
  public static volatile boolean active = false;
  public static volatile long framesEncoded=0L, framesSkipped=0L, lastEncodeDurationMs=0L;
  /** One immutable publication: bytes, time and dimensions describe the same frame. */
  static final class Frame {
    final byte[] jpeg;
    final long capturedAtMs, capturedElapsedMs;
    final int width, height;
    Frame(byte[] jpeg,long capturedAtMs,long capturedElapsedMs,int width,int height){
      this.jpeg=jpeg;this.capturedAtMs=capturedAtMs;this.capturedElapsedMs=capturedElapsedMs;
      this.width=width;this.height=height;
    }
    long ageMs(long elapsed){
      return elapsed<capturedElapsedMs?-1L:elapsed-capturedElapsedMs;
    }
    boolean fresh(long elapsed,long limit){
      long age=ageMs(elapsed);
      return jpeg!=null&&jpeg.length>0&&age>=0&&age<limit;
    }
  }
  private static final Object FRAME_LOCK=new Object();
  private static volatile Frame published;
  private static CaptureService captureOwner;
  /** A stale frame must not be reported as a successful current screen read. */
  static Frame currentFrame(long maxAgeMs){
    synchronized(FRAME_LOCK){
      Frame frame=published;
      return active&&frame!=null&&frame.fresh(android.os.SystemClock.elapsedRealtime(),maxAgeMs)?frame:null;
    }
  }
  static Frame lastFrameMetadata(){
    synchronized(FRAME_LOCK){return active?published:null;}
  }
  private volatile ImageReader reader;
  private VirtualDisplay display;
  private volatile MediaProjection projection;
  private HandlerThread thread;
  private long lastFrame;
  private Notification notification(){
    NotificationManager mgr=getSystemService(NotificationManager.class);
    mgr.createNotificationChannel(new NotificationChannel("asterion_capture","Asterion screen sharing",NotificationManager.IMPORTANCE_LOW));
    return new Notification.Builder(this,"asterion_capture").setSmallIcon(android.R.drawable.ic_menu_camera)
      .setContentTitle("Asterion Control").setContentText("Screen sharing active — stop in Asterion Control").setOngoing(true).build();
  }
  @Override public int onStartCommand(Intent intent,int flags,int startId){
    if(intent==null){stopSelf();return START_NOT_STICKY;}
    if("STOP".equals(intent.getAction())){stopSelf();return START_NOT_STICKY;}
    startForeground(2102,notification(),ServiceInfo.FOREGROUND_SERVICE_TYPE_MEDIA_PROJECTION);
    try {
      if(active) stopCapture();
      Intent result;
      if(Build.VERSION.SDK_INT>=33) result=intent.getParcelableExtra("data",Intent.class);
      else result=(Intent)intent.getParcelableExtra("data");
      if(result==null)throw new IllegalStateException("Missing screen-sharing authorization");
      MediaProjectionManager manager=(MediaProjectionManager)getSystemService(Context.MEDIA_PROJECTION_SERVICE);
      projection=manager.getMediaProjection(intent.getIntExtra("result",0),result);
      if(projection==null)throw new IllegalStateException("Permission denied");
      final MediaProjection session=projection;
      projection.registerCallback(new MediaProjection.Callback(){@Override public void onStop(){
        // A callback queued by a previous session must never stop its successor.
        if(projection!=session)return;
        if(active)ConnectionDiagnostics.failure(CaptureService.this,"capture_revoked",
          "Android ended screen sharing; new MediaProjection approval is required");
        stopCapture();stopSelf();}},new Handler(getMainLooper()));
      DisplayMetrics metrics=new DisplayMetrics();((WindowManager)getSystemService(WINDOW_SERVICE)).getDefaultDisplay().getRealMetrics(metrics);
      int nativeW=metrics.widthPixels,nativeH=metrics.heightPixels;
      final int frameW=Math.max(1,Math.min(900,nativeW));
      final int frameH=(int)Math.max(1,Math.round((double)nativeH*frameW/nativeW));
      reader=ImageReader.newInstance(frameW,frameH,PixelFormat.RGBA_8888,2);
      thread=new HandlerThread("asterion-capture");thread.start();
      lastFrame=0;
      reader.setOnImageAvailableListener(r->{Image im=null;Bitmap raw=null,cropped=null;try {
        im=r.acquireLatestImage();if(im==null)return;
        if(r!=reader||projection!=session)return;
        long elapsed=android.os.SystemClock.elapsedRealtime();
        if(lastFrame>0&&elapsed-lastFrame<PerformanceManager.captureIntervalMs()){
          framesSkipped++;return;
        }
        lastFrame=elapsed;
        long wall=System.currentTimeMillis();
        Image.Plane plane=im.getPlanes()[0];ByteBuffer buf=plane.getBuffer();
        int stride=plane.getPixelStride(),rowStride=plane.getRowStride();
        if(stride!=4||rowStride<frameW*stride||rowStride%stride!=0)
          throw new IllegalStateException("Unsupported capture row layout");
        int padded=rowStride/stride;
        // ImageReader may omit padding after its final row. Copy only available
        // RGBA pixels in that case, rather than losing all captures to underflow.
        long expected=(long)rowStride*frameH;
        long required=(long)rowStride*(frameH-1)+(long)frameW*stride;
        if(buf.remaining()<required||expected>Integer.MAX_VALUE)
          throw new IllegalStateException("Truncated capture pixels");
        if(buf.remaining()<expected){
          ByteBuffer aligned=ByteBuffer.allocateDirect((int)expected);
          aligned.put(buf);aligned.position(0);buf=aligned;
        }
        raw=Bitmap.createBitmap(padded,frameH,Bitmap.Config.ARGB_8888);
        raw.copyPixelsFromBuffer(buf);
        cropped=Bitmap.createBitmap(raw,0,0,frameW,frameH);
        ByteArrayOutputStream bytes=new ByteArrayOutputStream(frameW*frameH/4);
        if(!cropped.compress(Bitmap.CompressFormat.JPEG,PerformanceManager.jpegQuality(),bytes))
          throw new IllegalStateException("Capture JPEG encode failed");
        Frame frame=new Frame(bytes.toByteArray(),wall,elapsed,frameW,frameH);
        synchronized(FRAME_LOCK){
          // An old image callback can finish compression after consent ends or
          // after a new capture starts. Never republish its private pixels.
          if(!active||captureOwner!=this||reader!=r||projection!=session)return;
          published=frame;latest=frame.jpeg;latestAtMs=frame.capturedAtMs;
          framesEncoded++;
          lastEncodeDurationMs=android.os.SystemClock.elapsedRealtime()-elapsed;
        }
      }catch(Exception failure){
        android.util.Log.w("AsterionCapture","Frame encoding failed: "+failure.getClass().getSimpleName());
      }finally {
        if(cropped!=null&&cropped!=raw)cropped.recycle();
        if(raw!=null)raw.recycle();
        if(im!=null)im.close();
      }},new Handler(thread.getLooper()));
      display=projection.createVirtualDisplay("AsterionScreen",frameW,frameH,metrics.densityDpi,
        DisplayManager.VIRTUAL_DISPLAY_FLAG_AUTO_MIRROR,reader.getSurface(),null,new Handler(thread.getLooper()));
      synchronized(FRAME_LOCK){
        captureOwner=this;published=null;latest=null;latestAtMs=0L;
        width=frameW;height=frameH;active=true;
      }
    }catch(Exception e){
      ConnectionDiagnostics.failure(this,"capture_failed","Screen capture failed: "+e.getClass().getSimpleName());
      android.util.Log.e("AsterionCapture","Capture failed",e);stopCapture();stopSelf();}
    return START_NOT_STICKY;
  }
  private void stopCapture(){
    MediaProjection old;
    ImageReader oldReader;
    synchronized(FRAME_LOCK){
      old=projection;projection=null;
      oldReader=reader;reader=null;
      if(captureOwner==this){
        captureOwner=null;active=false;published=null;latest=null;latestAtMs=0L;
        width=0;height=0;
      }
    }
    try{if(display!=null)display.release();}catch(Exception ignored){}display=null;
    try{if(oldReader!=null)oldReader.close();}catch(Exception ignored){}
    try{if(thread!=null)thread.quitSafely();}catch(Exception ignored){}thread=null;
    try{if(old!=null)old.stop();}catch(Exception ignored){}
  }
  @Override public void onDestroy(){stopCapture();super.onDestroy();}
  @Override public IBinder onBind(Intent i){return null;}
}
