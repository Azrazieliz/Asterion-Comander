package com.asterion.control;

import android.app.Notification;
import android.app.NotificationChannel;
import android.app.NotificationManager;
import android.app.PendingIntent;
import android.app.Service;
import android.content.BroadcastReceiver;
import android.content.Context;
import android.content.Intent;
import android.content.IntentFilter;
import android.content.SharedPreferences;
import android.content.res.Configuration;
import android.graphics.PixelFormat;
import android.graphics.Point;
import android.graphics.Rect;
import android.os.Build;
import android.os.Handler;
import android.os.IBinder;
import android.os.Looper;
import android.provider.Settings;
import android.view.Gravity;
import android.view.MotionEvent;
import android.view.ScaleGestureDetector;
import android.view.View;
import android.view.ViewConfiguration;
import android.view.WindowInsets;
import android.view.WindowManager;
import android.view.accessibility.AccessibilityNodeInfo;
import android.widget.Toast;
import org.json.JSONArray;
import org.json.JSONObject;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;
import java.util.concurrent.atomic.AtomicBoolean;

/** Explicitly granted, user-visible native presence. This service owns no capture or microphone access. */
public final class ElysiumOverlayService extends Service {
    public static final String PREFERENCES="control_native_presence";
    public static final String HIDE="com.asterion.control.elysium.HIDE",QUIET="com.asterion.control.elysium.QUIET",OBSERVE="com.asterion.control.elysium.OBSERVE";
    private static final String CHANNEL="elysium_presence";private static final int NOTICE=2137;
    private final Handler ui=new Handler(Looper.getMainLooper());
    private final ExecutorService reads=Executors.newSingleThreadExecutor();
    private final AtomicBoolean pending=new AtomicBoolean();
    private final java.util.concurrent.atomic.AtomicLong refreshEpoch=new java.util.concurrent.atomic.AtomicLong();
    private ControlCognitionRuntime runtime;
    private WindowManager windows;
    private WindowManager.LayoutParams layout;
    private ElysiumPresenceView presence;
    private ElysiumPlacement placement;
    private SharedPreferences settings;
    private final Rect usable=new Rect();
    private float startRawX,startRawY;private int startX,startY;
    private boolean moved,alive,screenOn=true,registered,hadScale;
    private String lastInteraction="";
    private ScaleGestureDetector scale;
    private final Runnable observer=this::refresh;
    private final SharedPreferences.OnSharedPreferenceChangeListener preferenceChanged=(prefs,key)->ui.post(()->{
        if(!alive)return;
        if("visible".equals(key)&&!prefs.getBoolean("visible",false)){stopSelf();return;}
        if("scale".equals(key)){placement=placement.resized(prefs.getFloat("scale",1));reposition();}
        if("quiet".equals(key))refresh();
    });
    private final BroadcastReceiver screen=new BroadcastReceiver(){
        @Override public void onReceive(Context context,Intent intent){
            if(Intent.ACTION_SCREEN_OFF.equals(intent.getAction()))screenOn=false;
            if(Intent.ACTION_USER_PRESENT.equals(intent.getAction()))screenOn=true;
            if(presence!=null)presence.setVisibility(screenOn?View.VISIBLE:View.GONE);
        }
    };
    @Override public void onCreate(){
        super.onCreate();alive=true;settings=getSharedPreferences(PREFERENCES,MODE_PRIVATE);windows=getSystemService(WindowManager.class);
        NotificationManager notices=getSystemService(NotificationManager.class);
        notices.createNotificationChannel(new NotificationChannel(CHANNEL,"Elysium presence",NotificationManager.IMPORTANCE_LOW));
        if(Build.VERSION.SDK_INT>=34)startForeground(NOTICE,notification(),android.content.pm.ServiceInfo.FOREGROUND_SERVICE_TYPE_SPECIAL_USE);else startForeground(NOTICE,notification());
        if(!Settings.canDrawOverlays(this)||windows==null){stopSelf();return;}
        try{runtime=ControlCognitionRuntime.get(this);}catch(RuntimeException unavailable){Toast.makeText(this,"Control's cognitive state is unavailable.",Toast.LENGTH_LONG).show();stopSelf();return;}
        DesignSystem.configure(this);placement=new ElysiumPlacement(settings.getFloat("horizontal",.88f),settings.getFloat("vertical",.36f),settings.getFloat("scale",1));
        presence=new ElysiumPresenceView(this);presence.setOnClickListener(v->openWorkspace());
        presence.setOnLongClickListener(v->{setQuiet(!settings.getBoolean("quiet",false));return true;});
        presence.setAccessibilityDelegate(new View.AccessibilityDelegate(){
            @Override public void onInitializeAccessibilityNodeInfo(View host,AccessibilityNodeInfo info){
                super.onInitializeAccessibilityNodeInfo(host,info);info.setClassName("android.widget.Button");info.setClickable(true);
                info.addAction(new AccessibilityNodeInfo.AccessibilityAction(AccessibilityNodeInfo.ACTION_DISMISS,"Dismiss Elysium"));
                info.addAction(new AccessibilityNodeInfo.AccessibilityAction(0x01000001,"Move Elysium left"));
                info.addAction(new AccessibilityNodeInfo.AccessibilityAction(0x01000002,"Move Elysium right"));
                info.addAction(new AccessibilityNodeInfo.AccessibilityAction(0x01000003,"Move Elysium up"));
                info.addAction(new AccessibilityNodeInfo.AccessibilityAction(0x01000004,"Move Elysium down"));
                info.addAction(new AccessibilityNodeInfo.AccessibilityAction(0x01000005,"Toggle Elysium quiet mode"));
            }
            @Override public boolean performAccessibilityAction(View host,int action,android.os.Bundle args){
                if(action==AccessibilityNodeInfo.ACTION_DISMISS){hide();return true;}
                if(action==0x01000005){setQuiet(!settings.getBoolean("quiet",false));return true;}
                if(action>=0x01000001&&action<=0x01000004){
                    int dx=action==0x01000001?-48:action==0x01000002?48:0,dy=action==0x01000003?-48:action==0x01000004?48:0;
                    moveTo(layout.x+DesignSystem.dp(ElysiumOverlayService.this,dx),layout.y+DesignSystem.dp(ElysiumOverlayService.this,dy));remember("drag");return true;
                }return super.performAccessibilityAction(host,action,args);
            }
        });
        scale=new ScaleGestureDetector(this,new ScaleGestureDetector.SimpleOnScaleGestureListener(){
            @Override public boolean onScaleBegin(ScaleGestureDetector detector){hadScale=true;return true;}
            @Override public boolean onScale(ScaleGestureDetector detector){placement=placement.resized(placement.scale*detector.getScaleFactor());reposition();return true;}
            @Override public void onScaleEnd(ScaleGestureDetector detector){remember("scale");}
        });
        presence.setOnTouchListener((v,event)->{
            scale.onTouchEvent(event);
            if(event.getActionMasked()==MotionEvent.ACTION_DOWN){startRawX=event.getRawX();startRawY=event.getRawY();startX=layout.x;startY=layout.y;moved=false;hadScale=false;return false;}
            if(event.getActionMasked()==MotionEvent.ACTION_MOVE&&!scale.isInProgress()&&!hadScale){
                float dx=event.getRawX()-startRawX,dy=event.getRawY()-startRawY;int slop=ViewConfiguration.get(this).getScaledTouchSlop();
                if(moved||Math.hypot(dx,dy)>slop){moved=true;v.cancelLongPress();v.setPressed(false);moveTo(startX+Math.round(dx),startY+Math.round(dy));return true;}
            }
            if(event.getActionMasked()==MotionEvent.ACTION_UP&&(moved||hadScale)){remember(hadScale?"scale":"drag");return true;}
            if(event.getActionMasked()==MotionEvent.ACTION_CANCEL){remember(hadScale?"scale":"drag");return true;}
            return hadScale||scale.isInProgress();
        });
        layout=new WindowManager.LayoutParams(DesignSystem.dp(this,96),DesignSystem.dp(this,146),WindowManager.LayoutParams.TYPE_APPLICATION_OVERLAY,
            WindowManager.LayoutParams.FLAG_NOT_FOCUSABLE|WindowManager.LayoutParams.FLAG_NOT_TOUCH_MODAL|WindowManager.LayoutParams.FLAG_LAYOUT_IN_SCREEN,PixelFormat.TRANSLUCENT);
        layout.gravity=Gravity.TOP|Gravity.LEFT;layout.setTitle("Elysium — Asterion Control");layout.alpha=.95f;calculateBounds();applyPlacement();
        try{windows.addView(presence,layout);}catch(RuntimeException rejected){settings.edit().putBoolean("visible",false).apply();stopSelf();return;}
        settings.registerOnSharedPreferenceChangeListener(preferenceChanged);
        IntentFilter filter=new IntentFilter();filter.addAction(Intent.ACTION_SCREEN_OFF);filter.addAction(Intent.ACTION_USER_PRESENT);
        if(Build.VERSION.SDK_INT>=33)registerReceiver(screen,filter,RECEIVER_NOT_EXPORTED);else registerReceiver(screen,filter);
        registered=true;runtime.attach();runtime.addObserver(observer);settings.edit().putBoolean("visible",true).apply();reportInteraction("show");refresh();
    }
    private Notification notification(){
        int flags=PendingIntent.FLAG_UPDATE_CURRENT|PendingIntent.FLAG_IMMUTABLE;
        PendingIntent open=PendingIntent.getActivity(this,2137,new Intent(this,ControlCognitionActivity.class),flags);
        PendingIntent hide=PendingIntent.getService(this,2138,new Intent(this,ElysiumOverlayService.class).setAction(HIDE),flags);
        PendingIntent quiet=PendingIntent.getService(this,2139,new Intent(this,ElysiumOverlayService.class).setAction(QUIET),flags);
        PendingIntent observe=PendingIntent.getService(this,2140,new Intent(this,ElysiumOverlayService.class).setAction(OBSERVE),flags);
        return new Notification.Builder(this,CHANNEL).setSmallIcon(android.R.drawable.ic_dialog_info).setContentTitle("Elysium is visible")
            .setContentText("Native presence · drag to move · tap to open Control").setContentIntent(open).setOngoing(true).setOnlyAlertOnce(true)
            .addAction(new Notification.Action.Builder(null,"Observe",observe).build()).addAction(new Notification.Action.Builder(null,"Quiet",quiet).build())
            .addAction(new Notification.Action.Builder(null,"Hide",hide).build()).build();
    }
    @Override public int onStartCommand(Intent intent,int flags,int startId){
        if(intent!=null&&HIDE.equals(intent.getAction()))hide();else if(intent!=null&&QUIET.equals(intent.getAction()))setQuiet(!settings.getBoolean("quiet",false));
        else if(intent!=null&&OBSERVE.equals(intent.getAction()))observeScreen();else if(!Settings.canDrawOverlays(this))stopSelf();return START_NOT_STICKY;
    }
    private void setQuiet(boolean quiet){settings.edit().putBoolean("quiet",quiet).apply();reportInteraction("quiet");refresh();}
    private void hide(){settings.edit().putBoolean("visible",false).apply();reportInteraction("hide");stopSelf();}
    private void observeScreen(){
        if(runtime==null||!alive)return;
        try{reads.execute(()->{
            String message;
            try{JSONObject receipt=runtime.execute(new JSONObject().put("operation","perception.screen.sample"));message=receipt.has("ok")&&!receipt.optBoolean("ok")?receipt.optString("error","Screen observation unavailable"):"Current screen observation recorded in Control";}
            catch(Exception unavailable){message="Screen observation unavailable. Review existing sharing and accessibility grants in Control.";}
            final String result=message;ui.post(()->{if(alive)Toast.makeText(this,result,Toast.LENGTH_LONG).show();});
        });}catch(java.util.concurrent.RejectedExecutionException destroyed){}
    }
    private void openWorkspace(){
        try{startActivity(new Intent(this,ControlCognitionActivity.class).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK|Intent.FLAG_ACTIVITY_SINGLE_TOP));}
        catch(RuntimeException unavailable){Toast.makeText(this,"Open Asterion Control to continue.",Toast.LENGTH_SHORT).show();}
    }
    private void calculateBounds(){
        if(Build.VERSION.SDK_INT>=30){
            android.view.WindowMetrics metrics=windows.getCurrentWindowMetrics();Rect full=metrics.getBounds();
            android.graphics.Insets insets=metrics.getWindowInsets().getInsetsIgnoringVisibility(WindowInsets.Type.systemBars()|WindowInsets.Type.displayCutout());
            // LAYOUT_IN_SCREEN uses display coordinates. Android retains authority over protected surfaces.
            usable.set(insets.left,insets.top,Math.max(insets.left+1,full.width()-insets.right),Math.max(insets.top+1,full.height()-insets.bottom));
        }else{Point size=new Point();windows.getDefaultDisplay().getSize(size);usable.set(0,0,size.x,size.y);}
        int margin=DesignSystem.dp(this,6);if(usable.width()>margin*2&&usable.height()>margin*2)usable.inset(margin,margin);
    }
    private void applyPlacement(){
        layout.width=placement.width(usable.width(),DesignSystem.dp(this,96));layout.height=placement.height(usable.height(),DesignSystem.dp(this,146));
        layout.x=usable.left+placement.x(usable.width(),layout.width);layout.y=usable.top+placement.y(usable.height(),layout.height);
    }
    private void reposition(){
        if(presence==null||layout==null)return;calculateBounds();applyPlacement();
        try{if(presence.isAttachedToWindow())windows.updateViewLayout(presence,layout);}catch(RuntimeException revoked){hide();}
    }
    private void moveTo(int x,int y){placement=placement.move(x-usable.left,y-usable.top,usable.width(),usable.height(),layout.width,layout.height);applyPlacement();try{windows.updateViewLayout(presence,layout);}catch(RuntimeException revoked){hide();}}
    private void remember(){remember(null);}
    private void remember(String gesture){
        if(settings==null||placement==null)return;settings.edit().putFloat("horizontal",(float)placement.horizontal).putFloat("vertical",(float)placement.vertical).putFloat("scale",(float)placement.scale).apply();if(gesture!=null)reportInteraction(gesture);
    }
    private void reportInteraction(String gesture){
        if(runtime==null||placement==null)return;
        try{
            JSONObject event=new JSONObject().put("operation","presence.interaction").put("gesture",gesture).put("horizontal",placement.horizontal).put("vertical",placement.vertical).put("scale",placement.scale)
                .put("quiet",settings.getBoolean("quiet",false)).put("visible",settings.getBoolean("visible",false));
            String signature=event.toString();if(signature.equals(lastInteraction))return;lastInteraction=signature;
            reads.execute(()->{try{runtime.execute(event);}catch(Exception unavailable){ui.post(()->{if(alive)Toast.makeText(this,"Elysium moved; the cognitive checkpoint could not be saved.",Toast.LENGTH_LONG).show();});}});
        }catch(org.json.JSONException|java.util.concurrent.RejectedExecutionException destroyed){}
    }
    private void refresh(){
        long epoch=refreshEpoch.incrementAndGet();if(!alive||runtime==null||presence==null||!pending.compareAndSet(false,true))return;
        try{reads.execute(()->{
            JSONObject state;try{state=runtime.snapshot();}catch(RuntimeException unavailable){state=new JSONObject();}JSONObject captured=state;
            ui.post(()->{
                pending.set(false);if(!alive||presence==null)return;if(!Settings.canDrawOverlays(this)){hide();return;}
                JSONArray tasks=captured.optJSONArray("tasks");boolean active=false;
                if(tasks!=null)for(int i=0;i<tasks.length();i++){JSONObject task=tasks.optJSONObject(i);if(task!=null&&"running".equals(task.optString("status"))){active=true;break;}}
                presence.bind(captured.optJSONObject("affect"),active,settings.getBoolean("quiet",false));if(epoch!=refreshEpoch.get())refresh();
            });
        });}catch(java.util.concurrent.RejectedExecutionException destroyed){pending.set(false);}
    }
    @Override public void onConfigurationChanged(Configuration configuration){super.onConfigurationChanged(configuration);reposition();}
    @Override public void onDestroy(){
        alive=false;ui.removeCallbacksAndMessages(null);if(runtime!=null){runtime.removeObserver(observer);if(registered)runtime.detach();}
        if(settings!=null){settings.unregisterOnSharedPreferenceChangeListener(preferenceChanged);settings.edit().putBoolean("visible",false).apply();if(registered)reportInteraction("hide");}reads.shutdown();
        if(registered)unregisterReceiver(screen);if(presence!=null){remember();try{windows.removeView(presence);}catch(RuntimeException alreadyDetached){}}
        presence=null;stopForeground(STOP_FOREGROUND_REMOVE);super.onDestroy();
    }
    @Override public IBinder onBind(Intent intent){return null;}
}
