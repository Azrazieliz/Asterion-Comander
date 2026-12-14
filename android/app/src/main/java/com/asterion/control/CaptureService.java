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
  private static long totalEncodeMillis=0L;
  static final class Metrics {
    final boolean active;
    final long generation,frames,skipped,encodeMillis,lastEncodeMs,elapsed;
    Metrics(boolean active,long generation,long frames,long skipped,long encodeMillis,long lastEncodeMs,long elapsed){
      this.active=active;this.generation=generation;this.frames=frames;this.skipped=skipped;
      this.encodeMillis=encodeMillis;this.lastEncodeMs=lastEncodeMs;this.elapsed=elapsed;
    }
  }
  static Metrics metrics(){
    synchronized(FRAME_LOCK){
      return new Metrics(active,captureGeneration,framesEncoded,framesSkipped,totalEncodeMillis,
        lastEncodeDurationMs,android.os.SystemClock.elapsedRealtime());
    }
  }
  /** One immutable publication: bytes, time and dimensions describe the same frame. */
  static final class Frame {
    final byte[] jpeg;
    final long capturedAtMs, capturedElapsedMs,generation;
    final int width, height,nativeWidth,nativeHeight;
    Frame(byte[] jpeg,long capturedAtMs,long capturedElapsedMs,int width,int height){
      this(jpeg,capturedAtMs,capturedElapsedMs,width,height,width,height);
    }
    Frame(byte[] jpeg,long capturedAtMs,long capturedElapsedMs,int width,int height,int nativeWidth,int nativeHeight){
      this(jpeg,capturedAtMs,capturedElapsedMs,width,height,nativeWidth,nativeHeight,-1);
    }
    Frame(byte[] jpeg,long capturedAtMs,long capturedElapsedMs,int width,int height,int nativeWidth,int nativeHeight,long generation){
      this.jpeg=jpeg;this.capturedAtMs=capturedAtMs;this.capturedElapsedMs=capturedElapsedMs;this.generation=generation;
      this.width=width;this.height=height;this.nativeWidth=nativeWidth;this.nativeHeight=nativeHeight;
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
  // Retain precisely one native-resolution raster. Only the small preview is
  // JPEG-compressed. Detail reads crop the original pixels, not that preview.
  private static Bitmap nativePixels;
  // Two native buffers and one preview buffer, reused across frames. No
  // whole-screen Bitmap allocation or full-resolution crop on every tick.
  // The capture callback borrows only buffers that are not published.
  private static Bitmap sparePixels,sparePreview;
  private static ByteBuffer spareAlignment;
  private static CaptureService captureOwner;
  private static long captureGeneration;
  private static long captureSession;
  private static final String STOP_SESSION="capture_stop_session";
  private static final int CAPTURE_NOTIFICATION=2102;
  private static final String TRACK="track_screen_changes",UNTRACK="stop_tracking_screen_changes";
  private static final String TRACK_ACTION="capture_change_action";
  // Main thread only: every notification gets a fresh, one-shot action. A
  // stale click cannot re-enable observation for a different grant or geometry.
  private long trackingAction;
  private boolean contentVisible=true;
  private static long visibleAfter=-1;
  private static ControlScreenContext.Session observation;
  static ControlScreenContext.Session observationSession(Frame frame){
    synchronized(FRAME_LOCK){
      return active&&frame!=null&&frame.generation==captureGeneration&&frame.capturedElapsedMs>visibleAfter&&
          frame.fresh(android.os.SystemClock.elapsedRealtime(),ControlScreenContext.FRESH_MS)?observation:null;
    }
  }
  /** A host-only lease for precisely one already authorized observation. The
   * lease retains metadata, not a Frame, JPEG or raster. Serialized measurements
   * cannot create one, refresh its original clock, or cross sharing sessions. */
  static final class ObservationLease {
    private final CaptureService owner;
    private final ControlScreenContext.Session observed;
    private final long session,generation,captured;
    private ObservationLease(Frame frame){
      owner=captureOwner;observed=observation;session=captureSession;
      generation=captureGeneration;captured=frame.capturedElapsedMs;
    }
    boolean current(){
      synchronized(FRAME_LOCK){
        long now=android.os.SystemClock.elapsedRealtime();
        return authorized()&&now>=captured&&now-captured<ControlScreenContext.FRESH_MS;
      }
    }
    /** Only for an already delivered, explicitly timestamped read-only view.
     * This never admits computation or refreshes the captured observation. */
    boolean authorized(){
      synchronized(FRAME_LOCK){
        return active&&owner==captureOwner&&session==captureSession&&generation==captureGeneration&&
          observed!=null&&observed==observation&&captured>visibleAfter&&
          android.os.SystemClock.elapsedRealtime()>=captured;
      }
    }
  }
  static ObservationLease observationLease(Frame frame){
    synchronized(FRAME_LOCK){
      return observationSession(frame)==null?null:new ObservationLease(frame);
    }
  }
  static long activeSession(){
    synchronized(FRAME_LOCK){return active?captureSession:0L;}
  }
  static Intent stopIntent(android.content.Context context,long session){
    if(session<=0)throw new IllegalArgumentException("Invalid sharing session");
    return new Intent(context,CaptureService.class).setAction("STOP")
      .setData(android.net.Uri.parse("asterion-control://capture/stop/"+session)).putExtra(STOP_SESSION,session);
  }
  static boolean sameStopSession(long requested,long active){return requested>0&&requested==active;}

  private static void clearFrameLocked(){
    if(observation!=null){observation.setTracking(false,0);observation=null;}
    visibleAfter=-1;
    published=null;latest=null;latestAtMs=0L;width=0;height=0;
    if(nativePixels!=null){nativePixels.recycle();nativePixels=null;}
    if(sparePixels!=null){sparePixels.recycle();sparePixels=null;}
    if(sparePreview!=null){sparePreview.recycle();sparePreview=null;}
    spareAlignment=null;
    captureGeneration++;
  }
  static boolean detailBounds(int left,int top,int w,int h,int fullW,int fullH){
    return left>=0&&top>=0&&w>0&&h>0&&(long)w*h<=131072L&&
      (long)left+w<=fullW&&(long)top+h<=fullH;
  }
  /** Copy only the exact, still-authorized publication into a one-shot
   * observation's caller-owned buffer. The buffer excludes row padding.
   * Neither the capture service nor the cognition session retains it. */
  static int[] copyObservationRaster(Frame expected,long byteGrant){
    synchronized(FRAME_LOCK){
      if(expected==null||expected!=published||nativePixels==null||observationSession(expected)==null)return null;
      long count=(long)expected.nativeWidth*expected.nativeHeight;
      if(count<=0||count>Integer.MAX_VALUE||count>byteGrant/Integer.BYTES||
          nativePixels.getWidth()<expected.nativeWidth||nativePixels.getHeight()!=expected.nativeHeight)return null;
      int[] pixels=new int[(int)count];
      try{
        nativePixels.getPixels(pixels,0,expected.nativeWidth,0,0,expected.nativeWidth,expected.nativeHeight);
        if(observationSession(expected)==null){java.util.Arrays.fill(pixels,0);return null;}
        return pixels;
      }catch(RuntimeException failure){java.util.Arrays.fill(pixels,0);throw failure;}
    }
  }

  /** Low-memory fallback: one exact native tile, never a later frame.
   * Subsequent tiles may be unavailable when the publication changes. */
  static int[] copyObservationTile(Frame expected,int left,int top,int w,int h){
    synchronized(FRAME_LOCK){
      if(expected==null||expected!=published||nativePixels==null||observationSession(expected)==null)
        throw new IllegalStateException("E_NATIVE_FRAME_REPLACED");
      if(!detailBounds(left,top,w,h,expected.nativeWidth,expected.nativeHeight)||
          (long)w*h>NativeObservationTransport.MAX_PIXELS)
        throw new IllegalArgumentException("Invalid observation tile");
      int[] pixels=new int[w*h];
      try{
        nativePixels.getPixels(pixels,0,w,left,top,w,h);
        if(observationSession(expected)==null)throw new SecurityException("E_OBSERVATION_REVOKED");
        return pixels;
      }catch(RuntimeException failure){java.util.Arrays.fill(pixels,0);throw failure;}
    }
  }
  /** Pixel-exact lossless region from the current consented raster.
   * 128Ki pixels cap bounds CPU, memory and the existing inline transport. */
  static byte[] detailPng(int left,int top,int w,int h)throws Exception{
    Bitmap crop=null;
    final long maxAgeMs=5000L;
    long generation,sourceElapsedMs;
    CaptureService owner;
    synchronized(FRAME_LOCK){
      Frame frame=currentFrame(maxAgeMs);
      if(frame==null||nativePixels==null)throw new IllegalStateException("No fresh authorized native raster");
      if(!detailBounds(left,top,w,h,frame.nativeWidth,frame.nativeHeight))
        throw new IllegalArgumentException("Invalid native-pixel region (maximum 131072 pixels)");
      owner=captureOwner;generation=captureGeneration;
      sourceElapsedMs=frame.capturedElapsedMs;
      // Copy the exact selected pixels while the publication is locked.
      // No shared Bitmap storage can be reused by the next frame while
      // the PNG encoder is running outside the lock.
      int[] pixels=new int[w*h];
      nativePixels.getPixels(pixels,0,w,left,top,w,h);
      crop=Bitmap.createBitmap(pixels,w,h,Bitmap.Config.ARGB_8888);
    }
    try{
      ByteArrayOutputStream out=new ByteArrayOutputStream(w*h*4);
      if(!crop.compress(Bitmap.CompressFormat.PNG,100,out))
        throw new IllegalStateException("Lossless screen encode failed");
      byte[] png=out.toByteArray();
      if(png.length>640*1024)throw new IllegalStateException("Detail exceeds inline budget; select a smaller region");
      synchronized(FRAME_LOCK){
        if(!active||owner!=captureOwner||generation!=captureGeneration)
          throw new IllegalStateException("Screen sharing ended or geometry changed");
        // The copy can expire while PNG encoding runs outside the lock.
        // A newer publication must not renew this crop's freshness budget.
        long now=android.os.SystemClock.elapsedRealtime();
        if(now<sourceElapsedMs||now-sourceElapsedMs>=maxAgeMs)
          throw new IllegalStateException("Screen detail expired during encoding");
      }
      return png;
    }finally{crop.recycle();}
  }
  /** A stale frame must not be reported as a successful current screen read. */
  static Frame currentFrame(long maxAgeMs){
    synchronized(FRAME_LOCK){
      Frame frame=published;
      return active&&frame!=null&&frame.fresh(android.os.SystemClock.elapsedRealtime(),maxAgeMs)?frame:null;
    }
  }
  static boolean currentCaptureGeneration(Frame frame){
    synchronized(FRAME_LOCK){
      return active&&frame!=null&&frame.generation==captureGeneration;
    }
  }
  static Frame lastFrameMetadata(){
    synchronized(FRAME_LOCK){return active?published:null;}
  }
  private volatile ImageReader reader;
  private VirtualDisplay display;
  private volatile MediaProjection projection;
  private HandlerThread thread;
  private volatile long lastFrame;
  private int densityDpi;
  private int rasterW,rasterH;
  private Notification notification(long session,boolean tracking){
    NotificationManager mgr=getSystemService(NotificationManager.class);
    mgr.createNotificationChannel(new NotificationChannel("asterion_capture","Asterion screen sharing",NotificationManager.IMPORTANCE_LOW));
    android.app.PendingIntent stop=android.app.PendingIntent.getService(this,0,stopIntent(this,session),
        android.app.PendingIntent.FLAG_IMMUTABLE|android.app.PendingIntent.FLAG_ONE_SHOT);
    String status=!contentVisible?"Screen sharing • shared content not visible":
        tracking?"Screen sharing • tracking pixel changes in memory":"Screen sharing active";
    Notification.Builder builder=new Notification.Builder(this,"asterion_capture").setSmallIcon(android.R.drawable.ic_menu_camera)
      .setContentTitle("Asterion Control").setOnlyAlertOnce(true).setOngoing(true).setContentText(status)
      .addAction(new Notification.Action.Builder(android.graphics.drawable.Icon.createWithResource(this,android.R.drawable.ic_menu_close_clear_cancel),"Stop sharing",stop).build());
    trackingAction=0;
    if(contentVisible){
      trackingAction=java.util.concurrent.ThreadLocalRandom.current().nextLong(1,Long.MAX_VALUE);
      Intent request=new Intent(this,CaptureService.class).setAction(tracking?UNTRACK:TRACK)
          .setData(android.net.Uri.parse("asterion-control://capture/changes/"+session+"/"+trackingAction))
          .putExtra(STOP_SESSION,session).putExtra(TRACK_ACTION,trackingAction);
      android.app.PendingIntent change=android.app.PendingIntent.getService(this,0,request,
          android.app.PendingIntent.FLAG_IMMUTABLE|android.app.PendingIntent.FLAG_ONE_SHOT);
      Notification.Action.Builder control=new Notification.Action.Builder(
          android.graphics.drawable.Icon.createWithResource(this,android.R.drawable.ic_menu_view),
          tracking?"Stop tracking":"Track pixel changes",change);
      if(!tracking&&Build.VERSION.SDK_INT>=31)control.setAuthenticationRequired(true);
      builder.addAction(control.build());
      if(tracking)builder.setDeleteIntent(change);
    }
    Notification notice=builder.build();
    notice.extras.putLong(TRACK_ACTION,trackingAction);
    return notice;
  }
  private boolean trackingNoticeVisible(long action){
    try{
      NotificationManager manager=getSystemService(NotificationManager.class);
      NotificationChannel channel=manager.getNotificationChannel("asterion_capture");
      if(!manager.areNotificationsEnabled()||channel==null||channel.getImportance()==NotificationManager.IMPORTANCE_NONE||
          getSystemService(android.app.KeyguardManager.class).isDeviceLocked())return false;
      for(android.service.notification.StatusBarNotification entry:manager.getActiveNotifications()){
        if(entry.getId()!=CAPTURE_NOTIFICATION)continue;
        Notification n=entry.getNotification();
        if(n.extras.getLong(TRACK_ACTION,0)==action&&n.actions!=null&&n.actions.length>=2&&
            n.actions[0].actionIntent!=null&&n.deleteIntent!=null&&n.deleteIntent.equals(n.actions[1].actionIntent))return true;
      }
    }catch(RuntimeException unavailable){/* no visibility proof */}
    return false;
  }
  // Start only once Android reports our updated, stoppable notification. If
  // the user dismisses it, hides the channel or locks the phone, fail closed.
  private void confirmTracking(long session,long action,ControlScreenContext.Session expected,Handler main,long deadline){
    if(session!=activeSession()||action!=trackingAction||observation!=expected)return;
    if(!trackingNoticeVisible(action)||android.os.SystemClock.elapsedRealtime()>=deadline){
      showTracking(session,false);return;
    }
    long now=android.os.SystemClock.elapsedRealtime();
    expected.setTracking(true,now);
    main.postDelayed(()->confirmTracking(session,action,expected,main,now+ControlScreenContext.NOTICE_LEASE_MS),1000L);
  }
  private void showTracking(long session,boolean requested){
    ControlScreenContext.Session expected=observation;
    if(session<=0||session!=activeSession()||captureOwner!=this)return;
    if(expected!=null)expected.setTracking(false,0);
    else requested=false;
    try{
      getSystemService(NotificationManager.class).notify(CAPTURE_NOTIFICATION,notification(session,requested));
      if(requested){
        long action=trackingAction;
        Handler main=new Handler(getMainLooper());
        long deadline=android.os.SystemClock.elapsedRealtime()+ControlScreenContext.NOTICE_LEASE_MS;
        main.postDelayed(()->confirmTracking(session,action,expected,main,deadline),250L);
      }
    }catch(RuntimeException unavailable){
      // Sharing and its original Stop action must not depend on opt-in tracking.
      trackingAction=0;
      android.util.Log.w("AsterionCapture","Local change tracking unavailable");
    }
  }
  @Override public int onStartCommand(Intent intent,int flags,int startId){
    if(intent==null){stopSelf();return START_NOT_STICKY;}
    if("STOP".equals(intent.getAction())){
      long current=activeSession();
      if(sameStopSession(intent.getLongExtra(STOP_SESSION,0L),current)){stopCapture();stopSelf();}
      else if(current==0)stopSelf();
      return START_NOT_STICKY;
    }
    if(TRACK.equals(intent.getAction())||UNTRACK.equals(intent.getAction())){
      long current=activeSession();
      if(current==0)stopSelf();
      else if(captureOwner==this&&projection!=null&&display!=null&&
          sameStopSession(intent.getLongExtra(STOP_SESSION,0L),current)&&trackingAction>0&&
          intent.getLongExtra(TRACK_ACTION,0L)==trackingAction)
        showTracking(current,TRACK.equals(intent.getAction()));
      return START_NOT_STICKY;
    }
    long requestedSession=java.util.concurrent.ThreadLocalRandom.current().nextLong(1,Long.MAX_VALUE);
    contentVisible=true;
    startForeground(CAPTURE_NOTIFICATION,notification(requestedSession,false),ServiceInfo.FOREGROUND_SERVICE_TYPE_MEDIA_PROJECTION);
    try {
      if(projection!=null||reader!=null||display!=null)stopCapture();
      Intent result;
      if(Build.VERSION.SDK_INT>=33) result=intent.getParcelableExtra("data",Intent.class);
      else result=(Intent)intent.getParcelableExtra("data");
      if(result==null)throw new IllegalStateException("Missing screen-sharing authorization");
      MediaProjectionManager manager=(MediaProjectionManager)getSystemService(Context.MEDIA_PROJECTION_SERVICE);
      projection=manager.getMediaProjection(intent.getIntExtra("result",0),result);
      if(projection==null)throw new IllegalStateException("Permission denied");
      final MediaProjection session=projection;
      projection.registerCallback(new MediaProjection.Callback(){
      @Override public void onCapturedContentVisibilityChanged(boolean visible){
        // A single-app projection can continue while another app is foreground.
        // Never attach that other window's text to an unseen projected surface.
        synchronized(FRAME_LOCK){
          if(projection!=session||captureOwner!=CaptureService.this||!active||contentVisible==visible)return;
          contentVisible=visible;
          if(observation!=null)observation.setTracking(false,0);
          observation=visible?new ControlScreenContext.Session(captureGeneration):null;
          visibleAfter=android.os.SystemClock.elapsedRealtime();
        }
        showTracking(activeSession(),false);
      }
      @Override public void onCapturedContentResize(int newWidth,int newHeight){
        if(projection!=session||display==null)return;
        try{resizeCapture(session,newWidth,newHeight);}
        catch(Exception failure){
          stopFailedCapture("capture_resize_failed",
            "Android changed capture geometry: "+failure.getClass().getSimpleName());
        }
      }
      @Override public void onStop(){
        // A callback queued by a previous session must never stop its successor.
        if(projection!=session)return;
        if(!active){stopCapture();stopSelf();return;}
        stopFailedCapture("capture_revoked",
          "Android ended screen sharing; new MediaProjection approval is required");
      }},new Handler(getMainLooper()));
      DisplayMetrics metrics=new DisplayMetrics();((WindowManager)getSystemService(WINDOW_SERVICE)).getDefaultDisplay().getRealMetrics(metrics);
      densityDpi=metrics.densityDpi;
      thread=new HandlerThread("asterion-capture");thread.start();
      ImageReader initial=createReader(session,metrics.widthPixels,metrics.heightPixels);
      reader=initial;rasterW=metrics.widthPixels;rasterH=metrics.heightPixels;
      // Set the owner before the first image can arrive. Readiness still
      // requires a real fresh publication, not just an active permission.
      synchronized(FRAME_LOCK){
        clearFrameLocked();captureOwner=this;captureSession=requestedSession;active=true;lastFrame=0;
        observation=new ControlScreenContext.Session(captureGeneration);
      }
      display=projection.createVirtualDisplay("AsterionScreen",rasterW,rasterH,densityDpi,
        DisplayManager.VIRTUAL_DISPLAY_FLAG_AUTO_MIRROR,initial.getSurface(),null,new Handler(thread.getLooper()));
    }catch(Exception e){
      stopFailedCapture("capture_failed","Screen capture failed: "+e.getClass().getSimpleName());
      android.util.Log.e("AsterionCapture","Capture failed",e);
    }
    return START_NOT_STICKY;
  }
  private void stopFailedCapture(String code,String detail){
    // Retire authorization and frame access before any fallible preference
    // work. A lost diagnostic must never keep the failed session alive.
    try{stopCapture();}finally{stopSelf();}
    try{ConnectionDiagnostics.failure(this,code,detail);}
    catch(RuntimeException unavailable){
      android.util.Log.w("AsterionCapture","Capture failure diagnostic unavailable");
    }
  }
  private static void validateRaster(int w,int h){
    if(w<1||h<1||w>8192||h>8192||(long)w*h>16000000L)
      throw new IllegalArgumentException("Unsupported native capture geometry");
  }
  private static Bitmap ensureBuffer(Bitmap bitmap,int w,int h){
    if(bitmap!=null){
      if(!bitmap.isRecycled()&&bitmap.getWidth()==w&&bitmap.getHeight()==h)return bitmap;
      if(!bitmap.isRecycled())bitmap.recycle();
    }
    return Bitmap.createBitmap(w,h,Bitmap.Config.ARGB_8888);
  }
  private boolean currentReader(MediaProjection session,ImageReader source){
    // Called with FRAME_LOCK held.
    return active&&captureOwner==this&&reader==source&&projection==session;
  }
  private ImageReader createReader(MediaProjection session,int frameW,int frameH){
    validateRaster(frameW,frameH);
    // Keep the VirtualDisplay at actual captured content size. Scaling
    // occurs only when generating the low-bandwidth live JPEG preview.
    final int[] previewSize=PhoneDisplayPolicy.previewSize(frameW,frameH);
    final int previewW=previewSize[0],previewH=previewSize[1];
    ImageReader next=ImageReader.newInstance(frameW,frameH,PixelFormat.RGBA_8888,2);
    next.setOnImageAvailableListener(r->{
      Image im=null;Bitmap raw=null,preview=null;
      ByteBuffer aligned=null;
      try{
        im=r.acquireLatestImage();if(im==null)return;
        long elapsed=android.os.SystemClock.elapsedRealtime();
        synchronized(FRAME_LOCK){
          if(!currentReader(session,r))return;
          if(lastFrame>0&&elapsed-lastFrame<PerformanceManager.captureIntervalMs()){
            framesSkipped++;return;
          }
          lastFrame=elapsed;
          raw=sparePixels;sparePixels=null;
          preview=sparePreview;sparePreview=null;
          aligned=spareAlignment;spareAlignment=null;
        }
        long wall=System.currentTimeMillis();
        Image.Plane plane=im.getPlanes()[0];ByteBuffer buf=plane.getBuffer();
        int stride=plane.getPixelStride(),rowStride=plane.getRowStride();
        if(stride!=4||rowStride<frameW*stride||rowStride%stride!=0)
          throw new IllegalStateException("Unsupported capture row layout");
        int padded=rowStride/stride;
        long expected=(long)rowStride*frameH;
        long required=(long)rowStride*(frameH-1)+(long)frameW*stride;
        if(buf.remaining()<required||expected>Integer.MAX_VALUE)
          throw new IllegalStateException("Truncated capture pixels");
        if(buf.remaining()<expected){
          if(aligned==null||aligned.capacity()!=(int)expected)
            aligned=ByteBuffer.allocateDirect((int)expected);
          aligned.clear();aligned.put(buf);aligned.position(0);buf=aligned;
        }
        // Keep row padding in the reusable native raster. The published
        // geometry and detail extraction expose only the real pixel width.
        raw=ensureBuffer(raw,padded,frameH);
        raw.copyPixelsFromBuffer(buf);
        preview=ensureBuffer(preview,previewW,previewH);
        android.graphics.Canvas canvas=new android.graphics.Canvas(preview);
        android.graphics.Paint paint=new android.graphics.Paint(android.graphics.Paint.FILTER_BITMAP_FLAG);
        paint.setXfermode(new android.graphics.PorterDuffXfermode(android.graphics.PorterDuff.Mode.SRC));
        canvas.drawBitmap(raw,new android.graphics.Rect(0,0,frameW,frameH),
          new android.graphics.Rect(0,0,previewW,previewH),paint);
        ByteArrayOutputStream bytes=new ByteArrayOutputStream(previewW*previewH/4);
        if(!preview.compress(Bitmap.CompressFormat.JPEG,PerformanceManager.jpegQuality(),bytes))
          throw new IllegalStateException("Capture JPEG encode failed");
        byte[] jpeg=bytes.toByteArray();
        Frame frame;ControlScreenContext.Session context;
        synchronized(FRAME_LOCK){
          if(!currentReader(session,r))return;
          frame=new Frame(jpeg,wall,elapsed,previewW,previewH,frameW,frameH,captureGeneration);
          context=observation;
          // Swap the previous immutable publication into the scratch slot.
          // All detail copies finish under this same lock before reuse.
          Bitmap previous=nativePixels;
          nativePixels=raw;raw=previous;
          published=frame;latest=frame.jpeg;latestAtMs=frame.capturedAtMs;
          width=previewW;height=previewH;framesEncoded++;
          lastEncodeDurationMs=android.os.SystemClock.elapsedRealtime()-elapsed;
          totalEncodeMillis+=lastEncodeDurationMs;
        }
        // Preview is still borrowed on this callback; never retain it, re-decode
        // a JPEG, block FRAME_LOCK, or start a second capture for observation.
        if(context!=null&&context.tracking()){
          try{context.preview(preview,frame,PerformanceManager.captureIntervalMs());}
          catch(RuntimeException ignored){android.util.Log.w("AsterionCapture","Skipped local change sample");}
        }
      }catch(Exception failure){
        android.util.Log.w("AsterionCapture","Frame encoding failed: "+failure.getClass().getSimpleName());
      }finally{
        synchronized(FRAME_LOCK){
          if(currentReader(session,r)){
            if(raw!=null&&sparePixels==null){sparePixels=raw;raw=null;}
            if(preview!=null&&sparePreview==null){sparePreview=preview;preview=null;}
            if(aligned!=null&&spareAlignment==null)spareAlignment=aligned;
          }
        }
        if(raw!=null&&!raw.isRecycled())raw.recycle();
        if(preview!=null&&!preview.isRecycled())preview.recycle();
        if(im!=null)im.close();
      }
    },new Handler(thread.getLooper()));
    return next;
  }
  private void resizeCapture(MediaProjection session,int w,int h){
    if(projection!=session||display==null||(w==rasterW&&h==rasterH))return;
    ImageReader next=createReader(session,w,h),old=reader;
    try{
      // One virtual display per MediaProjection consent on Android 14+.
      // Replace its surface; do not make a new display or reuse the grant.
      synchronized(FRAME_LOCK){
        clearFrameLocked();reader=next;lastFrame=0;
        if(contentVisible)observation=new ControlScreenContext.Session(captureGeneration);
      }
      display.setSurface(null);
      display.resize(w,h,densityDpi);
      display.setSurface(next.getSurface());
      rasterW=w;rasterH=h;
      showTracking(activeSession(),false);
    }catch(RuntimeException failure){
      if(reader!=next)next.close();
      throw failure;
    }finally{retireReader(old,thread);}
  }
  // Release ImageReader only after its executing image callback returns.
  // Closing a reader on the main thread while its plane buffer is being
  // copied can invalidate native storage underneath that callback.
  private static void retireReader(ImageReader old,HandlerThread owner){
    if(old==null)return;
    try{
      if(owner!=null&&owner.isAlive()&&new Handler(owner.getLooper()).post(()->{
        try{old.close();}catch(Exception ignored){}
      }))return;
    }catch(Exception ignored){}
    try{old.close();}catch(Exception ignored){}
  }
  @Override public void onConfigurationChanged(android.content.res.Configuration config){
    super.onConfigurationChanged(config);
    if(Build.VERSION.SDK_INT>=34||projection==null)return;
    try{
      DisplayMetrics metrics=new DisplayMetrics();
      ((WindowManager)getSystemService(WINDOW_SERVICE)).getDefaultDisplay().getRealMetrics(metrics);
      densityDpi=metrics.densityDpi;
      resizeCapture(projection,metrics.widthPixels,metrics.heightPixels);
    }catch(Exception failure){stopCapture();stopSelf();}
  }
  private void stopCapture(){
    MediaProjection old;
    ImageReader oldReader;
    boolean stoppedCurrent=false;
    synchronized(FRAME_LOCK){
      old=projection;projection=null;
      oldReader=reader;reader=null;
      if(captureOwner==this){
        captureOwner=null;captureSession=0L;active=false;clearFrameLocked();stoppedCurrent=true;
      }
    }
    if(stoppedCurrent)AgentService.retirePhoneDisplayCapture();
    try{if(display!=null)display.release();}catch(Exception ignored){}display=null;
    HandlerThread oldThread=thread;thread=null;
    retireReader(oldReader,oldThread);
    try{if(oldThread!=null)oldThread.quitSafely();}catch(Exception ignored){}
    try{if(old!=null)old.stop();}catch(Exception ignored){}
  }
  @Override public void onDestroy(){stopCapture();super.onDestroy();}
  @Override public IBinder onBind(Intent i){return null;}
}
