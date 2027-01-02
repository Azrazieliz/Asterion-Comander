package com.asterion.control;

import android.app.AppOpsManager;
import android.app.KeyguardManager;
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
import android.hardware.input.InputManager;
import android.os.Build;
import android.os.Handler;
import android.os.IBinder;
import android.os.Looper;
import android.os.PowerManager;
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
import android.widget.LinearLayout;
import android.widget.TextView;
import org.json.JSONObject;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;
import java.util.concurrent.atomic.AtomicBoolean;

/** Explicitly granted, user-visible native presence. This service owns no capture or microphone access. */
public final class ElysiumOverlayService extends Service {
    public static final String PREFERENCES="control_native_presence";
    public static final String SHOW="com.asterion.control.elysium.SHOW",HIDE="com.asterion.control.elysium.HIDE",QUIET="com.asterion.control.elysium.QUIET",OBSERVE="com.asterion.control.elysium.OBSERVE",INTERACTIVE="com.asterion.control.elysium.INTERACTIVE",TALK="com.asterion.control.elysium.TALK";
    private static final String CHANNEL="elysium_presence";private static final int NOTICE=2137;
    private final Handler ui=new Handler(Looper.getMainLooper());
    private final ExecutorService reads=Executors.newSingleThreadExecutor();
    private final java.util.concurrent.ThreadPoolExecutor screenTranslationWork=new java.util.concurrent.ThreadPoolExecutor(1,1,0,
        java.util.concurrent.TimeUnit.MILLISECONDS,new java.util.concurrent.LinkedBlockingQueue<>(1));
    private java.util.concurrent.Future<?> screenTranslationFuture;
    // Pending notification controls are specific to this service lifetime.
    private final String notificationGeneration=java.util.UUID.randomUUID().toString();
    private final FrameGate frames=new FrameGate();
    private ElysiumInitiative.Proposal visibleInitiative,readerInitiative;
    private ElysiumContextReflection.Proposal visibleReflection,readerReflection;
    private ElysiumContextReflection.Scope visibleReflectionScope,readerReflectionScope;
    private volatile long nextReflectionScan;
    private final Runnable reflectionCueGrantCheck=new Runnable(){public void run(){
        if(visibleReflection==null)return;
        if(!reflectionOwnerCurrent(visibleReflectionScope)){setInitiativeCue(null);refresh();return;}
        ui.postDelayed(this,250);
    }};
    private ElysiumReflectionHandoff.Pending pendingReflectionHandoff;
    private volatile long nextInitiativeScan;
    private boolean initiativeReviewPending;
    private long initiativeReviewEpoch;
    private android.app.AlertDialog initiativeDialog;
    private final Observation observation=new Observation();
    private final java.util.concurrent.atomic.AtomicLong screenTranslationEpoch=new java.util.concurrent.atomic.AtomicLong();
    private final java.util.concurrent.atomic.AtomicLong screenVisualTurnEpoch=new java.util.concurrent.atomic.AtomicLong();
    private long screenVisualAttachmentTurn=-1;
    private android.app.AlertDialog screenTranslationDialog;
    private ControlScreenTranslation.Pin screenTranslationPin;
    private ElysiumScreenUnderstanding.Lease screenVisualLease;
    private ElysiumVisualVoiceSession screenVisualVoice;
    private ElysiumDialogueVisual.Surface screenDialogueVisual;
    private void retireDialogueVisualSurface(){ElysiumDialogueVisual.Surface old=screenDialogueVisual;screenDialogueVisual=null;if(old!=null)try{old.close();}catch(RuntimeException|LinkageError unavailable){}}
    private ElysiumFloatingCharacter.ReviewedPresentation screenCharacterPresentation;
    private volatile long screenCharacterSelectionEpoch;
    private ControlScreenTranslation.Dialogue screenDialogue;
    private ControlCognitionRuntime.ScreenLanguageScope screenLanguageScope;
    private View screenPointer;
    private ElysiumScreenPointer.Target screenPointerTarget;
    private ControlScreenTranslation.Pin screenPointerPin;
    private long screenPointerTicket,screenPointerTurn,screenPointerExpires,screenPointerVerified;
    private boolean screenPointerPending;
    private volatile long screenPointerRequestEpoch;
    private record ScreenTranslationResult(long ticket,String text,JSONObject nativePresence,JSONObject nativeFrontier,JSONObject nativeTextContinuation,JSONObject contextualReview,ElysiumDialogueVisual.Presentation visual){
        ScreenTranslationResult(long ticket,String text){this(ticket,text,null,null,null,null,null);}
        ScreenTranslationResult(long ticket,String text,JSONObject nativePresence){this(ticket,text,nativePresence,null,null,null,null);}
        ScreenTranslationResult(long ticket,String text,JSONObject nativePresence,JSONObject nativeFrontier,JSONObject nativeTextContinuation){this(ticket,text,nativePresence,nativeFrontier,nativeTextContinuation,null,null);}
    }
    private final java.util.concurrent.atomic.AtomicReference<ScreenTranslationResult> screenTranslationReturn=new java.util.concurrent.atomic.AtomicReference<>();
    private final Runnable translationGrantCheck=new Runnable(){public void run(){
        if(screenTranslationDialog==null)return;
        if(passive||!translationVisible()||(screenVisualLease!=null?!screenVisualLease.current():screenTranslationPin==null||!screenTranslationPin.current())||
            screenLanguageScope!=null&&!screenLanguageScope.reuseAllowed().getAsBoolean()){retireScreenTranslation();return;}
        if(screenVisualLease!=null){screenVisualLease.revalidateCharacterKnowledge();reconcileCharacterPresentation(screenVisualLease);}
        if(screenDialogueVisual!=null)screenDialogueVisual.refresh();
        ui.postDelayed(this,250);
    }};
    private ControlCognitionRuntime runtime;
    private WindowManager windows;
    private Context overlayContext;
    private static java.lang.ref.WeakReference<ElysiumOverlayService> current=new java.lang.ref.WeakReference<>(null);
    private ElysiumFloatingCharacter floating;
    private WorkerPresence workerPresence;
    private static boolean workerEligible(ElysiumOverlayService service){
        return canReceiveCharacter()&&service!=null&&!service.passive&&!service.settings.getBoolean("quiet",false);
    }
    static boolean moveWorkerCharacter(ElysiumCharacterPicker picker,ElysiumCharacter.Selected selected,ElysiumWorkerManifestation.Pin pin){
        ElysiumOverlayService service=current.get();if(!workerEligible(service)||pin==null)return false;
        ElysiumCharacterPicker.FloatingFrame frame=picker.moveToFloating(selected);if(frame==null)return false;
        service.retireWorkerPresence();WorkerPresence worker=service.new WorkerPresence(pin);
        service.workerPresence=worker;
        if(!worker.open(frame)){service.retireWorkerPresence();return false;}
        return true;
    }
    static void dismissWorkerCharacter(){ElysiumOverlayService service=current.get();if(service!=null&&Looper.myLooper()==Looper.getMainLooper())service.retireWorkerPresence();}
    static boolean hasWorkerCharacter(){ElysiumOverlayService service=current.get();return service!=null&&service.workerPresence!=null;}
    /** A second actual reviewed Work manifestation, using its own selected
     * signed Character read lease. It neither owns nor impersonates execution. */
    private final class WorkerPresence {
        final ElysiumWorkerManifestation.Pin pin;
        final android.widget.LinearLayout view;
        final android.widget.ImageView picture;
        final android.widget.TextView caption;
        final ElysiumFloatingCharacter character;
        final WindowManager.LayoutParams params;
        long checked;boolean attached,retired;String handoff;ElysiumCharacterPicker.FloatingFrame pendingFrame;
        final Runnable poll=()->{if(this==workerPresence&&!retired){
            if(!workerEligible(ElysiumOverlayService.this)||!scopeCurrent()||android.os.SystemClock.elapsedRealtime()-checked>5000){retireWorkerPresence();return;}
            refresh();schedule();
        }};
        WorkerPresence(ElysiumWorkerManifestation.Pin pin){
            this.pin=pin;checked=android.os.SystemClock.elapsedRealtime();
            view=new android.widget.LinearLayout(overlayContext);view.setOrientation(android.widget.LinearLayout.VERTICAL);
            view.setBackground(DesignSystem.shape(overlayContext,0xED20243B,0xFF91C4DC,12));
            picture=new android.widget.ImageView(overlayContext);picture.setScaleType(android.widget.ImageView.ScaleType.FIT_CENTER);picture.setSaveEnabled(false);
            view.addView(picture,new android.widget.LinearLayout.LayoutParams(-1,0,1));
            caption=new android.widget.TextView(overlayContext);caption.setText("Active Work");caption.setTextColor(0xFFF2F4FE);caption.setGravity(Gravity.CENTER);caption.setTextSize(11);
            view.addView(caption,new android.widget.LinearLayout.LayoutParams(-1,-2));view.setContentDescription("Review the selected active Control Work lane");
            view.setOnClickListener(v->review());view.setOnLongClickListener(v->{retireWorkerPresence();return true;});
            view.setVisibility(View.GONE);
            params=new WindowManager.LayoutParams(DesignSystem.dp(overlayContext,88),DesignSystem.dp(overlayContext,120),WindowManager.LayoutParams.TYPE_APPLICATION_OVERLAY,
                WindowManager.LayoutParams.FLAG_NOT_FOCUSABLE|WindowManager.LayoutParams.FLAG_NOT_TOUCH_MODAL|WindowManager.LayoutParams.FLAG_LAYOUT_IN_SCREEN,PixelFormat.TRANSLUCENT);
            params.gravity=Gravity.TOP|Gravity.LEFT;params.alpha=ElysiumOverlayInput.ACTIVE_ALPHA;params.setTitle("Elysium — reviewed Work manifestation");
            character=new ElysiumFloatingCharacter(ui,reads,()->this==workerPresence&&!retired&&workerEligible(ElysiumOverlayService.this)&&scopeCurrent()&&android.os.SystemClock.elapsedRealtime()-checked<=5000,(pixels,label)->{
                if(retired)return;
                if(pixels==null){view.setVisibility(View.GONE);picture.setImageDrawable(null);if("Unavailable".equals(label))retireWorkerPresence();return;}
                if(!scopeCurrent()||this!=workerPresence){retireWorkerPresence();return;}
                picture.setImageBitmap(pixels);view.setVisibility(View.VISIBLE);
            });
        }
        boolean scopeCurrent(){AssistantConversation owner=AssistantSession.INSTANCE.conversation;return owner!=null&&pin.project().equals(owner.project)&&(pin.conversation().isEmpty()||pin.conversation().equals(owner.id));}
        boolean open(ElysiumCharacterPicker.FloatingFrame frame){
            pendingFrame=frame;if(!scopeCurrent()||!position())return false;
            try{windows.addView(view,params);attached=true;}catch(RuntimeException denied){return false;}
            // Do not display until the shared scheduler has confirmed this
            // exact worker from a fresh read and the signed source verifies.
            try{reads.execute(()->{
                boolean active=false;try{active=pin.index(runtime.snapshot(),true)>=0;}catch(Exception unavailable){}
                boolean exact=active;ui.post(()->{if(this!=workerPresence||retired)return;
                    if(!exact||!workerEligible(ElysiumOverlayService.this)||!scopeCurrent()){retireWorkerPresence();return;}
                    checked=android.os.SystemClock.elapsedRealtime();pendingFrame=null;try{character.show(frame);schedule();}catch(RuntimeException unavailable){frame.authority().close();retireWorkerPresence();}
                });
            });}catch(RuntimeException stopped){return false;}
            schedule();return true;
        }
        void schedule(){ui.removeCallbacks(poll);ui.postDelayed(poll,1000);}
        boolean position(){
            if(layout==null||usable.width()<params.width||usable.height()<params.height)return false;
            Rect primary=new Rect(layout.x,layout.y,layout.x+layout.width,layout.y+layout.height);
            int[][] corners={{usable.right-params.width,usable.bottom-params.height},{usable.left,usable.bottom-params.height},{usable.right-params.width,usable.top},{usable.left,usable.top}};
            for(int[] corner:corners){Rect candidate=new Rect(corner[0],corner[1],corner[0]+params.width,corner[1]+params.height);
                if(Rect.intersects(primary,candidate))continue;
                int x=params.x,y=params.y;params.x=corner[0];params.y=corner[1];
                if(attached&&(x!=params.x||y!=params.y)){try{windows.updateViewLayout(view,params);}catch(RuntimeException revoked){return false;}}
                return true;
            }return false;
        }
        void review(){
            if(retired||this!=workerPresence||!workerEligible(ElysiumOverlayService.this)||!scopeCurrent()||character.reviewPresentation()==null)return;
            try{reads.execute(()->{
                boolean active=false;try{active=pin.index(runtime.snapshot(),true)>=0;}catch(Exception unavailable){}
                boolean exact=active;ui.post(()->{
                    if(this!=workerPresence||retired||!exact||!workerEligible(ElysiumOverlayService.this)||!scopeCurrent()||character.reviewPresentation()==null)return;
                    handoff=ElysiumWorkerManifestation.offer(pin);
                    try{startActivity(new Intent(ElysiumOverlayService.this,ControlCognitionActivity.class).putExtra(ElysiumWorkerManifestation.EXTRA,handoff).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK|Intent.FLAG_ACTIVITY_SINGLE_TOP));}
                    catch(RuntimeException denied){ElysiumWorkerManifestation.revoke(handoff);handoff=null;}
                });
            });}catch(RuntimeException unavailable){}
        }
        void close(){
            if(retired)return;retired=true;ui.removeCallbacks(poll);if(handoff!=null)ElysiumWorkerManifestation.revoke(handoff);
            if(pendingFrame!=null){pendingFrame.authority().close();pendingFrame=null;}character.clear();picture.setImageDrawable(null);view.setVisibility(View.GONE);
            if(attached){try{windows.removeView(view);}catch(RuntimeException detached){}attached=false;}
        }
    }
    private void retireWorkerPresence(){WorkerPresence old=workerPresence;workerPresence=null;if(old!=null)old.close();}

    static boolean isRunning(){
        ElysiumOverlayService service=current.get();
        return service!=null&&service.alive&&service.registered&&!service.retiring;
    }
    static boolean setPassive(boolean passive){
        if(Looper.myLooper()!=Looper.getMainLooper()||!isRunning())return false;
        return current.get().applyPassive(passive);
    }
    static boolean canReceiveCharacter(){
        if(Looper.myLooper()!=Looper.getMainLooper())return false;
        ElysiumOverlayService service=current.get();
        return service!=null&&isRunning()&&service.screenOn&&service.floating!=null
            &&service.settings.getBoolean("visible",false)&&service.displayReady()&&Settings.canDrawOverlays(service);
    }
    static boolean moveCharacter(ElysiumCharacterPicker picker,ElysiumCharacter.Selected selected,boolean play){
        return moveCharacter(picker,selected,play,null);
    }
    static boolean moveCharacter(ElysiumCharacterPicker picker,ElysiumCharacter.Selected selected,boolean play,ElysiumFloatingCharacter.Cue cue){
        if(!canReceiveCharacter())return false;
        ElysiumOverlayService service=current.get();
        if((play||cue!=null)&&service.settings.getBoolean("quiet",false))return false;
        if(cue!=null&&(service.passive||selected==null||selected.mode()!=ElysiumCharacter.MODEL||selected.timeline().selected()==null))return false;
        ElysiumCharacterPicker.FloatingFrame frame=picker.moveToFloating(selected);
        if(frame==null)return false;
        service.floating.show(frame,play,cue);
        if(cue!=null)service.refresh();
        return true;
    }
    static String contextualMotionLabel(){
        if(!canReceiveCharacter())return null;
        ElysiumOverlayService service=current.get();
        return service.passive||service.settings.getBoolean("quiet",false)?null:service.floating.contextCueLabel();
    }
    static void stopContextualMotion(){
        if(Looper.myLooper()!=Looper.getMainLooper()||!isRunning())return;
        current.get().floating.disarmContext();
    }
    /** Exact displayed primary Character source, not a worker manifestation
     * or a new grant. The owner may explicitly reuse its remembered voice in
     * canonical foreground speech; identity and display lifetime travel with it. */
    static ElysiumFloatingCharacter.ReviewedPresentation reviewedReadbackCharacter(){
        if(!canReceiveCharacter())return null;
        ElysiumOverlayService service=current.get();if(service.passive||service.settings.getBoolean("quiet",false))return null;
        ElysiumFloatingCharacter.ReviewedPresentation shown=service.floating.reviewPresentation();
        if(shown==null)return null;
        return new ElysiumFloatingCharacter.ReviewedPresentation(shown.namespace(),shown.identity(),shown.revision(),shown.representation(),shown.form(),shown.displayName(),
            ()->current.get()==service&&shown.current().getAsBoolean()&&!service.settings.getBoolean("quiet",false)&&!service.settings.getBoolean("passive",false)&&service.settings.getBoolean("visible",false));
    }
    static Object selectedReadbackClip(){
        try{
            if(!canReceiveCharacter())return null;
            ElysiumOverlayService service=current.get();
            return service.settings.getBoolean("quiet",false)?null:service.floating.clipToken();
        }catch(RuntimeException unavailable){return null;}
    }
    static Runnable linkSpeechArticulation(NativeVoiceRuntime voice,long turn){
        if(!isRunning()||Looper.myLooper()!=Looper.getMainLooper())return null;
        ElysiumOverlayService service=current.get();
        if(service==null||service.presence==null||service.settings.getBoolean("quiet",false))return null;
        return service.presence.bindSpeechPresentation(()->voice.presentation(turn));
    }
    static Runnable linkReadback(Object selection,NativeVoiceRuntime voice,long turn){
        if(selection==null||selection!=selectedReadbackClip())return null;
        ElysiumOverlayService service=current.get();
        return service.floating.linkClip(selection,(frame,draw,fail)->new ElysiumFloatingMotion(service.ui,frame,draw,fail,()->{
            var status=voice.status();
            if(status.epoch()!=turn||(status.state()!=NativeVoiceRuntime.State.PROCESSING&&status.state()!=NativeVoiceRuntime.State.SPEAKING))return null;
            var head=voice.presentation(turn);
            return head.active()?new ElysiumFloatingMotion.AudioPosition(head.playedFrames(),head.sampleRate()):
                new ElysiumFloatingMotion.AudioPosition(0,0);
        }));
    }
    private WindowManager.LayoutParams layout;
    private ElysiumPresenceView presence;
    private ElysiumPlacement placement;
    private ElysiumPlacement.Layout placementLayout;
    static ElysiumPlacement.Layout layoutFor(Configuration configuration){
        return configuration.orientation==Configuration.ORIENTATION_LANDSCAPE?
            ElysiumPlacement.Layout.LANDSCAPE:ElysiumPlacement.Layout.PORTRAIT;
    }
    private SharedPreferences settings;
    private final Rect usable=new Rect();
    private Gesture gesture;
    private boolean alive,screenOn,registered,retiring,passive;
    private Interaction lastInteraction;
    private ScaleGestureDetector scale;
    private final Runnable observer=this::refresh;
    private final Runnable viewportChanged=()->{if(alive&&registered)reposition();};
    private final SharedPreferences.OnSharedPreferenceChangeListener preferenceChanged=(prefs,key)->ui.post(()->{
        if(!alive)return;
        if("visible".equals(key)&&!prefs.getBoolean("visible",false)){hide();return;}
        if(placementLayout!=null&&placementLayout.scale.equals(key)){
            float next=placementLayout.size(prefs::getFloat);
            if(next!=(float)placement.scale){cancelGesture(false);placement=placement.resized(next);reposition();}
        }
        if("quiet".equals(key)&&presence!=null){boolean quiet=prefs.getBoolean("quiet",false);presence.setQuiet(quiet);if(quiet&&floating!=null)floating.pauseMotion();if(quiet){clearInitiative();retireWorkerPresence();}else refresh();}
        if("initiative_reviewed".equals(key)){nextInitiativeScan=0;refresh();}
        if("reflection_reviewed".equals(key)){nextReflectionScan=0;refresh();}
    });
    private AppOpsManager overlayOps;
    private final AppOpsManager.OnOpChangedListener overlayGrantChanged=(op,packageName)->{
        if(!AppOpsManager.OPSTR_SYSTEM_ALERT_WINDOW.equals(op)||(packageName!=null&&!getPackageName().equals(packageName)))return;
        ui.post(this::checkOverlayGrant);
    };
    private final BroadcastReceiver screen=new BroadcastReceiver(){
        @Override public void onReceive(Context context,Intent intent){
            String action=intent.getAction();
            if(Intent.ACTION_SCREEN_OFF.equals(action)){setScreenAvailable(false);return;}
            if(retiring)return;
            if(NotificationManager.ACTION_INTERRUPTION_FILTER_CHANGED.equals(action)){if(!initiativeEligible())clearInitiative();else refresh();return;}
            if((Intent.ACTION_SCREEN_ON.equals(action)||Intent.ACTION_USER_PRESENT.equals(action))&&
               setScreenAvailable(displayReady())){
                reposition();refresh();
            }
        }
    };
    private boolean displayReady(){
        try{
            PowerManager power=getSystemService(PowerManager.class);
            KeyguardManager keyguard=getSystemService(KeyguardManager.class);
            return power!=null&&power.isInteractive()&&keyguard!=null&&
                !keyguard.isKeyguardLocked()&&!keyguard.isDeviceLocked();
        }catch(RuntimeException unavailable){return false;}
    }
    /** Cache display eligibility for the UI, never as authority to sample. */
    private boolean setScreenAvailable(boolean allowed){
        boolean changed=screenOn!=allowed;
        screenOn=allowed;
        if(!allowed){
            retireWorkerPresence();observation.stop();retireScreenTranslation();clearInitiative();
            if(floating!=null)floating.clear();

            if(changed){
                cancelGesture(true);frames.invalidate();
                if(presence!=null)presence.bindSnapshot(null,settings.getBoolean("quiet",false));
            }
        }else if(changed){
            observation.start();

        }
        if(presence!=null)presence.setVisibility(allowed?View.VISIBLE:View.GONE);
        if(runtime!=null&&registered)runtime.setOverlayResourceForeground(this,allowed&&!passive&&!retiring);
        return changed&&allowed;
    }
    @Override public void onCreate(){
        super.onCreate();alive=true;settings=getSharedPreferences(PREFERENCES,MODE_PRIVATE);
    }
    private void checkOverlayGrant(){
        if(!alive||retiring||!registered)return;
        try{if(Settings.canDrawOverlays(this))return;}catch(RuntimeException unavailable){}
        hide();
    }
    private void watchOverlayGrant(){
        overlayOps=getSystemService(AppOpsManager.class);
        if(overlayOps==null)throw new IllegalStateException("Overlay permission watcher unavailable");
        overlayOps.startWatchingMode(AppOpsManager.OPSTR_SYSTEM_ALERT_WINDOW,getPackageName(),overlayGrantChanged);
    }
    private void stopWatchingOverlayGrant(){
        AppOpsManager watched=overlayOps;overlayOps=null;
        if(watched!=null)try{watched.stopWatchingMode(overlayGrantChanged);}catch(RuntimeException ignored){}
    }
    private void showAuthorizedPresence(){
        if(!alive||registered||retiring)return;
        NotificationManager notices=getSystemService(NotificationManager.class);
        notices.createNotificationChannel(new NotificationChannel(CHANNEL,"Elysium presence",NotificationManager.IMPORTANCE_LOW));
        if(Build.VERSION.SDK_INT>=34)startForeground(NOTICE,notification(),android.content.pm.ServiceInfo.FOREGROUND_SERVICE_TYPE_SPECIAL_USE);else startForeground(NOTICE,notification());
        if(!Settings.canDrawOverlays(this)){stopSelf();return;}
        try{
            overlayContext=ElysiumWindowContext.create(this);
            windows=overlayContext.getSystemService(WindowManager.class);
            if(windows==null)throw new IllegalStateException("No overlay window manager");
            watchOverlayGrant();
            if(!Settings.canDrawOverlays(this))throw new SecurityException("Overlay grant ended");
        }catch(RuntimeException unavailable){stopSelf();return;}
        try{runtime=ControlCognitionRuntime.get(this);}catch(RuntimeException unavailable){Toast.makeText(this,"Control's cognitive state is unavailable.",Toast.LENGTH_LONG).show();stopSelf();return;}
        DesignSystem.configure(overlayContext);
        placementLayout=layoutFor(getResources().getConfiguration());
        placement=placementLayout.load(settings::getFloat);
        ElysiumFloatingView floatingView=new ElysiumFloatingView(overlayContext);
        presence=floatingView;floating=new ElysiumFloatingCharacter(ui,reads,ElysiumOverlayService::canReceiveCharacter,floatingView::present);
        floating.enableClips((frame,draw,fail)->new ElysiumFloatingMotion(ui,frame,draw,fail));
        presence.setQuiet(settings.getBoolean("quiet",false));
        presence.setOnClickListener(v->openCanonicalConversation());
        presence.setOnLongClickListener(v->{setQuiet(!settings.getBoolean("quiet",false));return true;});
        presence.setAccessibilityDelegate(new View.AccessibilityDelegate(){
            @Override public void onInitializeAccessibilityNodeInfo(View host,AccessibilityNodeInfo info){
                super.onInitializeAccessibilityNodeInfo(host,info);info.setClassName("android.widget.Button");info.setClickable(true);
                info.addAction(new AccessibilityNodeInfo.AccessibilityAction(AccessibilityNodeInfo.ACTION_DISMISS,"Dismiss Elysium"));
                for(Gesture.Nudge direction:Gesture.Nudge.values())
                    info.addAction(new AccessibilityNodeInfo.AccessibilityAction(direction.action,direction.label));
                info.addAction(new AccessibilityNodeInfo.AccessibilityAction(0x01000005,"Toggle Elysium quiet mode"));
                info.addAction(new AccessibilityNodeInfo.AccessibilityAction(0x01000006,"Open Work workspace"));
                info.addAction(new AccessibilityNodeInfo.AccessibilityAction(0x01000007,"Talk with Elysium"));
                if(visibleInitiative!=null||visibleReflection!=null)info.addAction(new AccessibilityNodeInfo.AccessibilityAction(0x01000008,"Review Elysium's suggestion"));
            }
            @Override public boolean performAccessibilityAction(View host,int action,android.os.Bundle args){
                if(action==AccessibilityNodeInfo.ACTION_DISMISS){hide();return true;}
                if(action==0x01000005){setQuiet(!settings.getBoolean("quiet",false));return true;}
                if(action==0x01000006){openWorkspace();return true;}
                if(action==0x01000007){openForegroundConversation();return true;}
                if(action==0x01000008){reviewInitiative();return true;}
                for(Gesture.Nudge direction:Gesture.Nudge.values())if(action==direction.action){
                    cancelGesture(true);
                    // Round the positive distance once. Rounding signed dp values
                    // independently made every opposite pair drift by one pixel.
                    int step=DesignSystem.dp(overlayContext,48);
                    if(!moveTo(layout.x+step*direction.dx,layout.y+step*direction.dy))return false;
                    remember("drag");return true;
                }
                return super.performAccessibilityAction(host,action,args);
            }
        });
        scale=new ScaleGestureDetector(overlayContext,new ScaleGestureDetector.SimpleOnScaleGestureListener(){
            @Override public boolean onScaleBegin(ScaleGestureDetector detector){
                if(gesture==null)return false;
                gesture.multi=true;return true;
            }
            @Override public boolean onScale(ScaleGestureDetector detector){
                float factor=detector.getScaleFactor();
                if(gesture==null||!Float.isFinite(factor)||factor<=0)return false;
                placement=placement.resized(placement.scale*factor);reposition();return true;
            }
        });
        presence.setOnTouchListener(this::touch);
        // Insets can change without a Configuration change. The view's own
        // insets are local to the overlay, so re-read the full window metrics.
        presence.setOnApplyWindowInsetsListener((view,insets)->{
            ui.removeCallbacks(viewportChanged);ui.post(viewportChanged);
            return view.onApplyWindowInsets(insets);
        });
        layout=new WindowManager.LayoutParams(DesignSystem.dp(overlayContext,96),DesignSystem.dp(overlayContext,146),WindowManager.LayoutParams.TYPE_APPLICATION_OVERLAY,
            WindowManager.LayoutParams.FLAG_NOT_FOCUSABLE|WindowManager.LayoutParams.FLAG_NOT_TOUCH_MODAL|WindowManager.LayoutParams.FLAG_LAYOUT_IN_SCREEN,PixelFormat.TRANSLUCENT);
        layout.gravity=Gravity.TOP|Gravity.LEFT;layout.setTitle("Elysium — Asterion Control");layout.alpha=ElysiumOverlayInput.ACTIVE_ALPHA;calculateBounds();applyPlacement();
        // Construct the overlay hidden, then enable it only after registration and a live eligibility check.
        presence.setVisibility(View.GONE);
        try{windows.addView(presence,layout);}catch(RuntimeException rejected){settings.edit().putBoolean("visible",false).apply();stopSelf();return;}
        settings.registerOnSharedPreferenceChangeListener(preferenceChanged);
        IntentFilter filter=new IntentFilter();filter.addAction(Intent.ACTION_SCREEN_OFF);
        filter.addAction(Intent.ACTION_SCREEN_ON);filter.addAction(Intent.ACTION_USER_PRESENT);filter.addAction(NotificationManager.ACTION_INTERRUPTION_FILTER_CHANGED);
        if(Build.VERSION.SDK_INT>=33)registerReceiver(screen,filter,RECEIVER_NOT_EXPORTED);else registerReceiver(screen,filter);
        registered=true;current=new java.lang.ref.WeakReference<>(this);runtime.attachOverlayResourceOwner(this);runtime.addObserver(observer);settings.edit().putBoolean("visible",true).putBoolean("passive",false).apply();
        checkOverlayGrant();if(retiring)return;
        setScreenAvailable(displayReady());
        reportInteraction("show");refresh();
    }
    /** One stream owns a single placement transaction. In particular, once a
     * second finger enters, pointer zero must never become a different drag. */
    static final class Gesture {
        enum Nudge {
            LEFT(0x01000001,"Move Elysium left",-1,0),RIGHT(0x01000002,"Move Elysium right",1,0),
            UP(0x01000003,"Move Elysium up",0,-1),DOWN(0x01000004,"Move Elysium down",0,1);
            final int action,dx,dy;
            final String label;
            Nudge(int action,String label,int dx,int dy){this.action=action;this.label=label;this.dx=dx;this.dy=dy;}
        }
        final ElysiumPlacement original;
        final int startX,startY,slop;
        final float downX,downY;
        int dx,dy;
        boolean dragging,multi;

        Gesture(ElysiumPlacement original,int startX,int startY,float downX,float downY,int slop) {
            this.original=original;this.startX=startX;this.startY=startY;
            this.downX=downX;this.downY=downY;this.slop=slop;
        }

        boolean capture(int action,int pointers,boolean scaling,float x,float y) {
            if(pointers>1||scaling||action==MotionEvent.ACTION_POINTER_DOWN||action==MotionEvent.ACTION_POINTER_UP)
                multi=true;
            // UP can carry the last displacement (or the only one after
            // coalescing). Classify it before deciding this was a native tap.
            if((action==MotionEvent.ACTION_MOVE||action==MotionEvent.ACTION_UP)
                    &&!multi&&Float.isFinite(x)&&Float.isFinite(y)) {
                if(dragging||Math.hypot(x-downX,y-downY)>slop) {
                    dragging=true;dx=Math.round(x-downX);dy=Math.round(y-downY);
                }
            }
            return dragging||multi;
        }

        record End(ElysiumPlacement placement,String change) {}

        End finish(int action,float savedScale,int x,int y,ElysiumPlacement end) {
            if(action==MotionEvent.ACTION_UP) {
                // A workspace edit can reach preferences before the queued
                // listener cancels this pinch. Respect that edit on release.
                if(multi){
                    ElysiumPlacement latest=original.resized(savedScale);
                    if((float)latest.scale!=(float)original.scale)return new End(latest,null);
                }
                if(multi&&end.scale!=original.scale)return new End(end,"scale");
                if(dragging&&(x!=startX||y!=startY))return new End(end,"drag");
            }
            return new End(original,null); // Cancelled or no visible displacement.
        }
    }

    private boolean touch(View view,MotionEvent event) {
        int action=event.getActionMasked();
        if(action==MotionEvent.ACTION_DOWN) {
            cancelGesture(true);
            gesture=new Gesture(placement,layout.x,layout.y,event.getRawX(),event.getRawY(),
                ViewConfiguration.get(overlayContext).getScaledTouchSlop());
        }
        // The detector needs the whole stream, including CANCEL, but its
        // onScaleEnd also runs on cancellation and must never commit a pinch.
        scale.onTouchEvent(event);
        if(action==MotionEvent.ACTION_CANCEL) {
            cancelGesture(true);
            return false; // Let View.onTouchEvent finish its native press cleanup.
        }
        Gesture current=gesture;
        if(current==null)return true; // Interrupted by rotation, hide or screen off.
        boolean captured=current.capture(action,event.getPointerCount(),scale.isInProgress(),event.getRawX(),event.getRawY());
        if(captured) {
            view.cancelLongPress();view.setPressed(false);
            if(!current.multi&&(action==MotionEvent.ACTION_MOVE||action==MotionEvent.ACTION_UP))
                moveTo(current.startX+current.dx,current.startY+current.dy);
            if(gesture==current){
                if(current.multi||action==MotionEvent.ACTION_UP)presence.dragResponse(0,0,0,0);
                else if(action==MotionEvent.ACTION_MOVE)
                    presence.dragResponse(current.dx,current.dy,layout.x-current.startX,layout.y-current.startY);
            }
        }
        if(action==MotionEvent.ACTION_UP){
            finishGesture(action,false);
            if(!captured&&view instanceof ElysiumFloatingView avatar&&avatar.initiativeHit(event.getX(),event.getY())){
                view.cancelLongPress();view.setPressed(false);reviewInitiative();return true;
            }
        }
        return captured; // Single-finger tap and long press remain native actions.
    }

    private void cancelGesture(boolean restoreWindow){finishGesture(MotionEvent.ACTION_CANCEL,restoreWindow);}

    private void finishGesture(int action,boolean restoreWindow) {
        Gesture current=gesture;
        if(current==null)return;
        gesture=null;
        if(action==MotionEvent.ACTION_CANCEL&&presence!=null) {
            presence.cancelLongPress();presence.setPressed(false);presence.dragResponse(0,0,0,0);
        }
        if(!current.dragging&&!current.multi)return;
        float savedScale=action==MotionEvent.ACTION_UP&&current.multi?
            placementLayout.size(settings::getFloat):(float)current.original.scale;
        Gesture.End result=current.finish(action,savedScale,layout.x,layout.y,placement);
        placement=result.placement();
        if(result.change()!=null)remember(result.change());
        else if(restoreWindow||action==MotionEvent.ACTION_UP)reposition();
    }

    private PendingIntent actionNotice(String action,int request,int flags){
        Intent intent=new Intent(this,ElysiumOverlayService.class).setAction(action)
            .setData(android.net.Uri.fromParts("asterion-presence",notificationGeneration,null));
        return PendingIntent.getService(this,request,intent,flags);
    }
    private Notification notification(){
        int flags=PendingIntent.FLAG_UPDATE_CURRENT|PendingIntent.FLAG_IMMUTABLE;
        PendingIntent open=PendingIntent.getActivity(this,2137,new Intent(this,ControlCognitionActivity.class),flags);
        PendingIntent hide=actionNotice(HIDE,2138,flags),observe=actionNotice(OBSERVE,2140,flags);
        PendingIntent controls=passive?actionNotice(INTERACTIVE,2141,flags):actionNotice(TALK,2142,flags);
        return new Notification.Builder(this,CHANNEL).setSmallIcon(android.R.drawable.ic_dialog_info).setContentTitle("Elysium is visible")
            .setContentText(passive?"Viewing only · notification opens Work":"Tap Elysium to chat · notification opens Work").setContentIntent(open).setOngoing(true).setOnlyAlertOnce(true)
            .addAction(new Notification.Action.Builder(null,"Observe",observe).build()).addAction(new Notification.Action.Builder(null,passive?"Enable touch":"Talk",controls).build())
            .addAction(new Notification.Action.Builder(null,"Hide",hide).build()).build();
    }
    @Override public int onStartCommand(Intent intent,int flags,int startId){
        String action=intent==null?null:intent.getAction();
        if(SHOW.equals(action)){showAuthorizedPresence();return START_NOT_STICKY;}
        // Cold HIDE/QUIET/OBSERVE, null intents, and stale notification tokens
        // never create a window, activate cognition, or observe the screen.
        if(!registered||retiring){stopSelf(startId);return START_NOT_STICKY;}
        if(!Settings.canDrawOverlays(this)){hide();return START_NOT_STICKY;}
        if(intent==null||intent.getData()==null||!"asterion-presence".equals(intent.getData().getScheme())
            ||!notificationGeneration.equals(intent.getData().getSchemeSpecificPart())
            ||!settings.getBoolean("visible",false))return START_NOT_STICKY;
        if(HIDE.equals(action))hide();else if(QUIET.equals(action))setQuiet(!settings.getBoolean("quiet",false));
        else if(OBSERVE.equals(action))observeScreen();else if(TALK.equals(action))openForegroundConversation();else if(INTERACTIVE.equals(action)&&passive)applyPassive(false);
        return START_NOT_STICKY;
    }
    private boolean applyPassive(boolean requested){
        if(retiring||!registered||presence==null||!presence.isAttachedToWindow())return false;
        if(passive==requested)return true;
        NotificationManager notices;
        float alpha=ElysiumOverlayInput.ACTIVE_ALPHA;
        try{
            if(!Settings.canDrawOverlays(this)){hide();return false;}
            notices=getSystemService(NotificationManager.class);
            if(requested){
                NotificationChannel channel=notices==null?null:notices.getNotificationChannel(CHANNEL);
                if(channel==null||!notices.areNotificationsEnabled()||channel.getImportance()==NotificationManager.IMPORTANCE_NONE)return false;
                float limit=1;
                if(Build.VERSION.SDK_INT>=31){
                    InputManager manager=getSystemService(InputManager.class);
                    limit=manager==null?Float.NaN:manager.getMaximumObscuringOpacityForTouch();
                }
                alpha=ElysiumOverlayInput.passiveAlpha(limit);
                if(alpha<=0)return false; // no visible pass-through when the OS permits none
            }
        }catch(RuntimeException unavailable){return false;}
        if(requested){retireWorkerPresence();retireScreenTranslation();clearInitiative();if(floating!=null)floating.disarmContext();}
        cancelGesture(true);if(retiring)return false;
        layout.flags=requested?layout.flags|WindowManager.LayoutParams.FLAG_NOT_TOUCHABLE:
            layout.flags&~WindowManager.LayoutParams.FLAG_NOT_TOUCHABLE;
        layout.alpha=alpha;
        try{
            windows.updateViewLayout(presence,layout);
            presence.setImportantForAccessibility(requested?View.IMPORTANT_FOR_ACCESSIBILITY_NO_HIDE_DESCENDANTS:View.IMPORTANT_FOR_ACCESSIBILITY_AUTO);
            passive=requested;
            if(runtime!=null)runtime.setOverlayResourceForeground(this,screenOn&&!passive&&!retiring&&displayReady());
            // Keep a tangible way to reach the controls when the window itself no longer receives input.
            if(notices!=null)notices.notify(NOTICE,notification());
            settings.edit().putBoolean("passive",requested).apply();
            return true;
        }catch(RuntimeException unavailable){
            hide();return false;
        }
    }
    private void setQuiet(boolean quiet){
        settings.edit().putBoolean("quiet",quiet).apply();
        if(quiet&&floating!=null)floating.pauseMotion();
        if(presence!=null)presence.setQuiet(quiet);
        if(quiet){clearInitiative();retireWorkerPresence();}else refresh();reportInteraction("quiet");
    }
    private void hide(){
        if(retiring)return;retiring=true;screenOn=false;
        if(runtime!=null&&registered)runtime.setOverlayResourceForeground(this,false);
        retireWorkerPresence();
        if(presence!=null)presence.setVisibility(View.GONE);
        if(floating!=null)floating.clear();
        observation.stop();retireScreenTranslation();clearInitiative();frames.invalidate();cancelGesture(false);
        settings.edit().putBoolean("visible",false).putBoolean("passive",false).apply();
        reportInteraction("hide");stopSelf();
    }
    /**
     * A request belongs to one visible UI lifetime, not to the underlying
     * screen-sharing grant. Start, stop and request run on the main thread.
     * Workers never mint permission: the runtime still checks each sample.
     */
    static final class Observation {
        interface Source { JSONObject sample() throws Exception; }
        interface Poster { boolean post(Runnable render); }
        private record Pending(Object ticket,JSONObject receipt) {}
        private final java.util.concurrent.atomic.AtomicReference<Pending> pending=
            new java.util.concurrent.atomic.AtomicReference<>();
        private boolean active;

        void start(){active=true;}
        void stop(){active=false;pending.set(null);}

        static boolean sampled(JSONObject receipt) {
            JSONObject pixels=receipt==null?null:receipt.optJSONObject("pixels");
            return receipt!=null&&receipt.optBoolean("ok",false)&&pixels!=null&&pixels.optBoolean("available",false);
        }

        void request(java.util.concurrent.Executor reads,Poster ui,
                     Source source,java.util.function.Consumer<JSONObject> show) {
            if(!active)return;
            Object ticket=new Object();
            Pending queued=new Pending(ticket,null);
            pending.set(queued); // Only the latest request for the current screen is relevant.
            try{reads.execute(()->{
                if(pending.get()!=queued)return;
                JSONObject result;
                try{result=source.sample();}
                catch(InterruptedException stopped){
                    pending.compareAndSet(queued,null);
                    Thread.currentThread().interrupt();
                    return;
                }catch(Exception unavailable){result=null;}
                Pending reply=new Pending(ticket,sampled(result)?result:null);
                if(!pending.compareAndSet(queued,reply))return;
                // The posted callback holds the token only. Stop or replacement
                // immediately drops any transient receipt awaiting presentation.
                boolean accepted;
                try{accepted=ui.post(()->{
                    Pending ready=pending.get();
                    if(ready!=null&&ready.ticket()==ticket&&pending.compareAndSet(ready,null))
                        show.accept(ready.receipt());
                });}catch(java.util.concurrent.RejectedExecutionException destroyed){accepted=false;}
                if(!accepted)pending.compareAndSet(reply,null);
            });}catch(java.util.concurrent.RejectedExecutionException destroyed){pending.compareAndSet(queued,null);}
        }
    }

    static String observationMessage(JSONObject receipt) {
        if(Observation.sampled(receipt))return "Screen sampled without saving its contents.";
        return "Screen observation unavailable. Check screen sharing in Control.";
    }
    private boolean translationVisible(){
        try{return alive&&!retiring&&registered&&screenOn&&displayReady()&&settings.getBoolean("visible",false)&&Settings.canDrawOverlays(this);}
        catch(RuntimeException unavailable){return false;}
    }
    private ElysiumCameraHandoff.Pending pendingCameraPhoto;
    private android.net.Uri cameraSourceUri;
    private void requestCameraPhoto(long ticket,ElysiumScreenUnderstanding.Lease lease,String draft){
        java.util.function.BooleanSupplier valid=()->ticket==screenTranslationEpoch.get()&&screenVisualLease==lease&&!passive&&translationVisible()&&lease.current();
        if(!valid.getAsBoolean()||!lease.anchoredForeground()||lease.hasVisualObservation()||pendingCameraPhoto!=null||screenVisualAttachmentTurn!=-1)return;
        ElysiumVisualVoiceSession voice=screenVisualVoice;screenVisualVoice=null;if(voice!=null)voice.handoffToText(false);
        retireDialogueVisualSurface();
        android.app.AlertDialog prior=screenTranslationDialog;screenTranslationDialog=null;if(prior!=null)prior.dismiss();ui.removeCallbacks(translationGrantCheck);
        ElysiumCameraHandoff.Pending pending=ElysiumCameraHandoff.open(draft,valid,photo->{
            pendingCameraPhoto=null;
            if(!valid.getAsBoolean())return false;
            if(photo==null){ui.post(()->{if(valid.getAsBoolean())questionVisualScreen(ticket,lease,draft);});return true;}
            cameraSourceUri=photo.uri();long turn=screenVisualTurnEpoch.incrementAndGet();screenVisualAttachmentTurn=turn;
            java.util.function.BooleanSupplier stopped=()->!valid.getAsBoolean()||turn!=screenVisualTurnEpoch.get();
            try{
                screenTranslationFuture=screenTranslationWork.submit(()->{
                    boolean attached=false;try{attached=lease.attachCameraPhoto(photo,stopped);}catch(Exception|LinkageError|OutOfMemoryError unavailable){}finally{ControlCameraCaptureProvider.discard(this,photo.uri());}
                    boolean ready=attached;ui.post(()->{
                        if(photo.uri().equals(cameraSourceUri))cameraSourceUri=null;if(screenVisualAttachmentTurn==turn)screenVisualAttachmentTurn=-1;
                        if(stopped.getAsBoolean())return;screenTranslationFuture=null;
                        if(ready)reasonVisualScreen(ticket,lease,photo.question());else{Toast.makeText(this,"The reviewed photo could not be attached. Your question is retained.",Toast.LENGTH_LONG).show();questionVisualScreen(ticket,lease,photo.question());}
                    });
                });return true;
            }catch(java.util.concurrent.RejectedExecutionException unavailable){cameraSourceUri=null;screenVisualAttachmentTurn=-1;ui.post(()->{if(valid.getAsBoolean())questionVisualScreen(ticket,lease,photo.question());});return false;}
        });
        if(pending==null){if(valid.getAsBoolean())questionVisualScreen(ticket,lease,draft);return;}
        pendingCameraPhoto=pending;
        try{startActivity(new Intent(this,AssistantActivity.class).putExtra(AssistantActivity.FROM_ELYSIUM_CAMERA,true).putExtra(ElysiumCameraHandoff.EXTRA,pending.id).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK));}
        catch(RuntimeException unavailable){pending.cancel();}
    }
    private void retireScreenTranslation(){
        if(presence!=null&&screenVisualLease!=null)presence.bindNativePresence(screenVisualLease,null);
        screenTranslationEpoch.incrementAndGet();screenVisualTurnEpoch.incrementAndGet();screenVisualAttachmentTurn=-1;ElysiumCameraHandoff.Pending cameraRequest=pendingCameraPhoto;pendingCameraPhoto=null;if(cameraRequest!=null)cameraRequest.cancel();android.net.Uri cameraUri=cameraSourceUri;cameraSourceUri=null;if(cameraUri!=null)ControlCameraCaptureProvider.discard(this,cameraUri);retireScreenPointer();screenTranslationReturn.set(null);screenTranslationPin=null;ui.removeCallbacks(translationGrantCheck);
        screenCharacterSelectionEpoch++;screenCharacterPresentation=null;
        ElysiumVisualVoiceSession voice=screenVisualVoice;screenVisualVoice=null;if(voice!=null)voice.close();
        retireDialogueVisualSurface();
        ElysiumScreenUnderstanding.Lease visual=screenVisualLease;screenVisualLease=null;if(visual!=null)visual.close();
        ControlScreenTranslation.Dialogue dialogue=screenDialogue;screenDialogue=null;screenLanguageScope=null;if(dialogue!=null)dialogue.retire();
        java.util.concurrent.Future<?> pending=screenTranslationFuture;screenTranslationFuture=null;
        if(pending!=null)pending.cancel(true);screenTranslationWork.purge();
        android.app.AlertDialog previous=screenTranslationDialog;screenTranslationDialog=null;
        if(previous!=null)try{previous.dismiss();}catch(RuntimeException ignored){}
    }
    private boolean showTranslationDialog(android.app.AlertDialog dialog,long ticket,ControlScreenTranslation.Pin pin){
        if(passive||ticket!=screenTranslationEpoch.get()||pin==null||!pin.current()||!translationVisible())return false;
        android.app.AlertDialog previous=screenTranslationDialog;
        retireDialogueVisualSurface();clearInitiative();screenTranslationDialog=dialog;screenTranslationPin=pin;
        dialog.setOnDismissListener(ignored->{if(screenTranslationDialog==dialog)retireScreenTranslation();});
        try{
            if(previous!=null)previous.dismiss();
            android.view.Window window=dialog.getWindow();
            if(window==null)throw new IllegalStateException("Screen selection window unavailable");
            window.setType(WindowManager.LayoutParams.TYPE_APPLICATION_OVERLAY);
            window.addFlags(WindowManager.LayoutParams.FLAG_SECURE);
            dialog.show();ui.removeCallbacks(translationGrantCheck);ui.post(translationGrantCheck);return true;
        }catch(RuntimeException unavailable){retireScreenTranslation();return false;}
    }
    private android.app.AlertDialog.Builder translationDialog(){
        return new android.app.AlertDialog.Builder(new android.view.ContextThemeWrapper(overlayContext,android.R.style.Theme_Material_Dialog_Alert));
    }
    /** Visual observation is an alternate route through the same local
     * cognition engine. Lease and display lifetime are checked before every
     * transition, so the overlay cannot silently retain or inspect a later frame. */
    private boolean showVisualDialog(android.app.AlertDialog dialog,long ticket,ElysiumScreenUnderstanding.Lease lease){
        if(passive||ticket!=screenTranslationEpoch.get()||lease==null||lease!=screenVisualLease||!lease.current()||!translationVisible())return false;
        android.app.AlertDialog previous=screenTranslationDialog;
        retireDialogueVisualSurface();clearInitiative();screenTranslationDialog=dialog;screenTranslationPin=null;
        dialog.setOnDismissListener(ignored->{if(screenTranslationDialog==dialog)retireScreenTranslation();});
        try{
            if(previous!=null)previous.dismiss();
            android.view.Window window=dialog.getWindow();if(window==null)throw new IllegalStateException("Screen visual dialog unavailable");
            window.setType(WindowManager.LayoutParams.TYPE_APPLICATION_OVERLAY);window.addFlags(WindowManager.LayoutParams.FLAG_SECURE);
            dialog.show();ui.removeCallbacks(translationGrantCheck);ui.post(translationGrantCheck);return true;
        }catch(RuntimeException unavailable){retireScreenTranslation();return false;}
    }
    private void selectScreenUnderstanding(java.util.List<ControlScreenTranslation.Region> regions,long ticket,ControlScreenTranslation.Pin pin,ElysiumScreenUnderstanding.Lease lease,JSONObject receipt){
        screenVisualLease=lease;
        AssistantConversation originalConversation=AssistantSession.INSTANCE.conversation;
        screenLanguageScope=exactScreenLanguageScope(originalConversation);
        ElysiumFloatingCharacter.ReviewedPresentation displayed=floating==null?null:floating.reviewPresentation();
        screenCharacterSelectionEpoch++;screenCharacterPresentation=displayed;
        if(ElysiumCharacterKnowledgeReference.exists(this,displayed)){
            java.util.function.BooleanSupplier leaseValid=()->ticket==screenTranslationEpoch.get()&&screenVisualLease==lease&&lease.current()&&translationVisible();
            java.util.function.BooleanSupplier valid=()->leaseValid.getAsBoolean()&&(displayed==null||displayed.current().getAsBoolean());
            android.app.AlertDialog progress=translationDialog().setTitle("Elysium character Knowledge").setMessage("Reopening the exact previously reviewed character source…").setNegativeButton("Cancel",(d,k)->retireScreenTranslation()).create();
            if(!showVisualDialog(progress,ticket,lease))return;
            try{screenTranslationFuture=screenTranslationWork.submit(()->{
                ElysiumCharacterKnowledgeReference.Restored restored=null;try{restored=ElysiumCharacterKnowledgeReference.reopen(this,displayed,valid);}catch(Exception|OutOfMemoryError unavailable){}
                final ElysiumCharacterKnowledgeReference.Restored exact=restored;
                if(!leaseValid.getAsBoolean()){if(exact!=null)exact.lease().close();return;}
                if(!ui.post(()->{if(!leaseValid.getAsBoolean()||screenTranslationDialog!=progress){if(exact!=null)exact.lease().close();return;}screenTranslationFuture=null;
                    if(exact!=null&&valid.getAsBoolean()){try{lease.selectCharacterKnowledge(exact.original(),displayed);lease.bindPersistentCharacterReference(exact.lease());}catch(Exception unavailable){exact.lease().close();Toast.makeText(this,"Saved character source is no longer available for this dialogue.",Toast.LENGTH_SHORT).show();}}else if(exact!=null)exact.lease().close();
                    showScreenUnderstandingChoices(regions,ticket,pin,lease,receipt);
                })&&exact!=null)exact.lease().close();
            });}catch(java.util.concurrent.RejectedExecutionException unavailable){showScreenUnderstandingChoices(regions,ticket,pin,lease,receipt);}
            return;
        }
        showScreenUnderstandingChoices(regions,ticket,pin,lease,receipt);
    }
    /** A previously owner-approved reference follows a newly selected exact
     * Character presentation in the ordinary active lease. No asset read
     * permission is requested, and independent/manual Knowledge is not replaced. */
    private void reconcileCharacterPresentation(ElysiumScreenUnderstanding.Lease lease){
        if(lease!=screenVisualLease||!lease.current()||!translationVisible()||floating==null)return;
        ElysiumFloatingCharacter.ReviewedPresentation displayed=floating.reviewPresentation();
        // Checking/hidden/expired artwork does not select a default Character.
        if(displayed==null)return;
        ElysiumFloatingCharacter.ReviewedPresentation previous=screenCharacterPresentation;
        if(previous!=null&&previous.current().getAsBoolean())return;
        screenCharacterPresentation=displayed;long change=++screenCharacterSelectionEpoch,ticket=screenTranslationEpoch.get();
        ElysiumVisualVoiceSession voice=screenVisualVoice;if(voice!=null)voice.onCharacterPresentationChanged(displayed);
        if(lease.hasIndependentCharacterKnowledge()||lease.hasCharacterKnowledge()||!ElysiumCharacterKnowledgeReference.exists(this,displayed))return;
        long sourceGeneration=lease.characterSelectionGeneration();
        java.util.function.BooleanSupplier valid=()->change==screenCharacterSelectionEpoch&&ticket==screenTranslationEpoch.get()&&screenVisualLease==lease&&lease.current()&&translationVisible()&&displayed.current().getAsBoolean()&&sourceGeneration==lease.characterSelectionGeneration();
        try{reads.execute(()->{
            ElysiumCharacterKnowledgeReference.Restored restored=null;try{restored=ElysiumCharacterKnowledgeReference.reopen(this,displayed,valid);}catch(Exception|OutOfMemoryError unavailable){}
            final ElysiumCharacterKnowledgeReference.Restored exact=restored;if(exact==null)return;
            if(!valid.getAsBoolean()){exact.lease().close();return;}
            if(!ui.post(()->{
                if(!valid.getAsBoolean()){exact.lease().close();return;}
                // An owner may have resumed speech during reference readback;
                // close that turn without starting another or erasing history.
                ElysiumVisualVoiceSession active=screenVisualVoice;if(active!=null)active.onCharacterPresentationChanged(displayed);
                try{lease.selectCharacterKnowledge(exact.original(),displayed);lease.bindPersistentCharacterReference(exact.lease());}
                catch(Exception unavailable){exact.lease().close();}
            }))exact.lease().close();
        });}catch(java.util.concurrent.RejectedExecutionException destroyed){}
    }
    private void showScreenUnderstandingChoices(java.util.List<ControlScreenTranslation.Region> regions,long ticket,ControlScreenTranslation.Pin pin,ElysiumScreenUnderstanding.Lease lease,JSONObject receipt){
        if(!lease.hasVisualObservation()){talkVisualScreen(ticket,lease);return;}
        boolean text=!regions.isEmpty()&&pin!=null&&pin.current();
        String[] choices=text?new String[]{"Ask about the visual screen","Talk about this preview","Explore screen layout, find text or translate"}:new String[]{"Ask about the visual screen","Talk about this preview"};
        android.app.AlertDialog choice=translationDialog().setTitle("Elysium · screen observation").setItems(choices,(d,i)->{
            if(i==0){questionVisualScreen(ticket,lease);return;}
            if(i==1){talkVisualScreen(ticket,lease);return;}
            if(i==2&&text){screenVisualLease=null;lease.close();selectScreenTranslation(regions,ticket,pin,receipt);}
        }).setNegativeButton("Close",null).create();
        if(!showVisualDialog(choice,ticket,lease))retireScreenTranslation();
    }
    /** Both visual and ordinary foreground dialogues pin exact immutable
     * project/conversation identity, not just a mutable Assistant object. */
    private ControlCognitionRuntime.ScreenLanguageScope exactScreenLanguageScope(AssistantConversation owner){
        if(owner==null||owner.privateWindows()||AssistantSession.INSTANCE.deletingConversation()||!ControlAssistantPreferences.reuseHistory(this))return null;
        String project=owner.project,conversation=owner.id;
        return new ControlCognitionRuntime.ScreenLanguageScope(project,conversation,()->ControlAssistantPreferences.reuseHistory(this)&&AssistantSession.INSTANCE.conversation==owner&&
            project.equals(owner.project)&&conversation.equals(owner.id)&&!owner.privateWindows()&&!AssistantSession.INSTANCE.deletingConversation());
    }
    private ElysiumScreenUnderstanding.Engine visualLanguageEngine(){
        final ControlCognitionRuntime.ScreenLanguageScope selected=screenLanguageScope;
        return new ElysiumScreenUnderstanding.Engine(){
            public boolean canonicalOwnerHistoryAllowed(){return selected!=null&&selected.reuseAllowed().getAsBoolean();}
            public ElysiumCanonicalHistory.Admission canonicalOwnerHistory(String question,java.util.function.BooleanSupplier cancelled)throws Exception{
                if(selected==null||!selected.reuseAllowed().getAsBoolean()||cancelled.getAsBoolean())return null;
                return ElysiumCanonicalHistory.open(ElysiumOverlayService.this,selected.project(),selected.conversation(),question,()->cancelled.getAsBoolean()||!selected.reuseAllowed().getAsBoolean());
            }
            public JSONObject observeVoicePrefix(NativeVoiceRuntime.ProvisionalHypothesis source,String invocation,JSONObject current,java.util.function.BooleanSupplier cancelled)throws Exception{
                boolean reuse=selected!=null&&selected.reuseAllowed().getAsBoolean()&&(current==null||current.optJSONObject("screenLanguagePin")!=null);
                if(current!=null&&current.optJSONObject("screenLanguagePin")!=null&&!reuse)return null;
                return runtime.liveVoicePrefixUnderstanding(source,invocation,reuse?selected.project():"Control",reuse?selected.conversation():"",current,reuse,null,cancelled);
            }
            public JSONObject observeLiveDemand(String exact,String acousticHint,JSONObject prior,java.util.function.BooleanSupplier cancelled)throws Exception{
                return runtime.liveObservationDemand(exact,acousticHint,prior,cancelled);
            }
            public JSONObject observeLiveDemand(String exact,String acousticHint,JSONObject prior,String invocation,String originalSource,String sourcePacketLease,JSONObject existingVoiceWindow,java.util.function.BooleanSupplier cancelled)throws Exception{
                return runtime.liveObservationDemand(exact,acousticHint,prior,invocation,originalSource,sourcePacketLease,existingVoiceWindow,cancelled);
            }
            public JSONObject ask(JSONObject request,JSONObject context,java.util.Set<String> turns,java.util.function.BooleanSupplier cancelled)throws Exception{
                return runtime.answerElysiumVisualJob(request,context,turns,cancelled,selected);
            }
            public JSONObject ask(JSONObject request,JSONObject context,java.util.Set<String> turns,java.util.function.BooleanSupplier cancelled,ControlNativeCognition.EphemeralProgress resume,
                                  java.util.function.Consumer<ControlNativeCognition.EphemeralProgress> progress)throws Exception{
                return runtime.answerElysiumVisualJob(request,context,turns,cancelled,selected,resume,progress);
            }
        };
    }
    private void chooseCharacterKnowledge(long ticket,ElysiumScreenUnderstanding.Lease lease,Runnable selected){
        java.util.function.BooleanSupplier valid=()->ticket==screenTranslationEpoch.get()&&screenVisualLease==lease&&lease.current()&&translationVisible();
        if(!valid.getAsBoolean())return;
        ElysiumFloatingCharacter.ReviewedPresentation displayed=floating==null?null:floating.reviewPresentation();
        String token=ElysiumSourceSelectionActivity.chooseCharacter(this,valid,displayed,selection->{
            if(!valid.getAsBoolean())return;
            try{ElysiumFloatingCharacter.ReviewedPresentation identity=selection.includeDisplayedRepresentation()?displayed:null;lease.selectCharacterKnowledge(selection.original(),identity);if(selection.persistentReference()!=null){try{lease.bindPersistentCharacterReference(ElysiumCharacterKnowledgeReference.remember(this,selection.persistentReference(),selection.original(),identity));}catch(Exception unavailable){Toast.makeText(this,"Live character source attached; the saved reference could not be retained.",Toast.LENGTH_SHORT).show();}}selected.run();}
            catch(Exception unavailable){Toast.makeText(this,"The selected character Knowledge source could not be admitted.",Toast.LENGTH_LONG).show();}
        });
        lease.trackSourceSelection(token);
        if(token==null)Toast.makeText(this,"Character source selection is unavailable.",Toast.LENGTH_SHORT).show();
    }
    private void talkVisualScreen(long ticket,ElysiumScreenUnderstanding.Lease lease){
        if(ticket!=screenTranslationEpoch.get()||lease!=screenVisualLease||!lease.current())return;
        android.widget.LinearLayout content=new android.widget.LinearLayout(new android.view.ContextThemeWrapper(overlayContext,android.R.style.Theme_Material_Dialog_Alert));
        content.setOrientation(android.widget.LinearLayout.VERTICAL);content.setPadding(24,16,24,16);
        android.widget.TextView state=new android.widget.TextView(content.getContext()),heard=new android.widget.TextView(content.getContext()),answer=new android.widget.TextView(content.getContext());
        state.setText((lease.hasVisualObservation()?"Start a local, foreground conversation about the already selected screen. ":lease.hasCameraPhoto()?"Start a local conversation about the owner-reviewed still camera photo. No new capture occurs. ":"Start a local, foreground conversation with Elysium. No screen or camera is observed. ")+ "Requires an accepted native recognition model and uses the existing experimental local voice synthesis. Voice quality remains unqualified. The microphone closes before each answer. With history reuse enabled, Elysium can use prior ordinary owner statements and their eligible prior assistant replies from the selected Control conversation as read-only attributed text. Sensor and action content is not imported. Prior assistant claims are not verified facts. No foreground transcript or raster is saved automatically. Exact ordinary voice-origin text may be retained only after your explicit review.");
        heard.setTextIsSelectable(true);answer.setTextIsSelectable(true);content.addView(state);content.addView(heard);content.addView(answer);
        ElysiumDialogueVisual.Surface visuals=new ElysiumDialogueVisual.Surface(content.getContext(),screenTranslationWork,
            ()->ticket==screenTranslationEpoch.get()&&screenVisualLease==lease&&translationVisible(),lease::dialogueVisualCurrent,
            ()->{ElysiumVisualVoiceSession active=screenVisualVoice;return active!=null&&active.settleForVisualDocument();});
        content.addView(visuals.view());
        android.widget.Button start=new android.widget.Button(content.getContext()),finish=new android.widget.Button(content.getContext()),stop=new android.widget.Button(content.getContext());
        start.setText("Start talking");finish.setText("Finish utterance");stop.setText("Stop microphone and speech");content.addView(start);
        android.widget.LinearLayout wakeControls=new android.widget.LinearLayout(content.getContext());wakeControls.setOrientation(android.widget.LinearLayout.HORIZONTAL);
        android.widget.EditText wakePhrase=new android.widget.EditText(content.getContext());wakePhrase.setSingleLine(true);wakePhrase.setSaveEnabled(false);wakePhrase.setText("Elysium");wakePhrase.setContentDescription("Foreground wake phrase, one to three words");wakePhrase.setFilters(new android.text.InputFilter[]{new android.text.InputFilter.LengthFilter(96)});
        android.widget.Button armWake=new android.widget.Button(content.getContext());armWake.setText("Arm wake once");wakeControls.addView(wakePhrase,new android.widget.LinearLayout.LayoutParams(0,android.widget.LinearLayout.LayoutParams.WRAP_CONTENT,1));wakeControls.addView(armWake);content.addView(wakeControls);
        content.addView(finish);content.addView(stop);android.widget.Button interrupt=new android.widget.Button(content.getContext());interrupt.setText("Interrupt reply and continue");content.addView(interrupt);
        android.widget.Button resumeAnalysis=new android.widget.Button(content.getContext());resumeAnalysis.setText("Resume original analysis");resumeAnalysis.setVisibility(View.GONE);content.addView(resumeAnalysis);
        android.widget.Button languageAlternatives=new android.widget.Button(content.getContext());languageAlternatives.setText("Review alternate-language text");languageAlternatives.setVisibility(View.GONE);content.addView(languageAlternatives);
        android.widget.Button retainVoiceExchange=new android.widget.Button(content.getContext());retainVoiceExchange.setText("Review retaining this voice exchange as text");retainVoiceExchange.setVisibility(View.GONE);content.addView(retainVoiceExchange);
        android.widget.Button sourceOptions=new android.widget.Button(content.getContext());sourceOptions.setText("Dialogue sources…");content.addView(sourceOptions);
        android.widget.CheckBox spokenInitiative=new android.widget.CheckBox(content.getContext());spokenInitiative.setText("Speak relevant next-step suggestions in my voice conversation");spokenInitiative.setChecked(lease.initiativeSpeechEnabled());content.addView(spokenInitiative);
        android.widget.ScrollView scroll=new android.widget.ScrollView(content.getContext());scroll.addView(content);
        android.app.AlertDialog dialog=translationDialog().setTitle(lease.hasVisualObservation()?"Elysium · visual conversation":"Elysium · live conversation").setView(scroll).setNegativeButton("Close",null).setNeutralButton("Text follow-up",(d,k)->{
            if(ticket!=screenTranslationEpoch.get()||screenVisualLease!=lease||!lease.current())return;
            ElysiumVisualVoiceSession old=screenVisualVoice;screenVisualVoice=null;boolean transferred=old!=null&&old.handoffToText();
            if(transferred&&lease.pausedVoiceTextCheckpointCurrent()){
                var checkpoint=lease.resumableFailurePresentation();String preview=checkpoint==null?"":checkpoint.nativePreview();
                showVisualAnswer(ticket,lease,lease.pendingQuestion(),(preview.isBlank()?"":preview+"\n\n")+"The original accepted voice objective remains paused. Resume its exact analysis as text; microphone and speech are closed.",null);
            }else questionVisualScreen(ticket,lease);
        }).create();
        if(!showVisualDialog(dialog,ticket,lease)){visuals.close();retireScreenTranslation();return;}
        screenDialogueVisual=visuals;
        ElysiumVisualVoiceSession session=new ElysiumVisualVoiceSession(this,lease,visualLanguageEngine(),
            ()->ticket==screenTranslationEpoch.get()&&screenVisualLease==lease&&screenTranslationDialog==dialog&&dialog.isShowing()&&dialog.getWindow()!=null&&dialog.getWindow().getDecorView().hasWindowFocus()&&translationVisible(),
            new ElysiumVisualVoiceSession.View(){
                public void state(String value){state.setText(value);}
                public void heard(String value){heard.setText(value);}
                public void reply(String value){answer.setText(value);}
                public void nativeVisual(ElysiumDialogueVisual.Presentation actual){if(screenDialogueVisual==visuals&&screenTranslationDialog==dialog&&ticket==screenTranslationEpoch.get()&&screenVisualLease==lease)visuals.bind(actual);}
                public void resumable(boolean available){resumeAnalysis.setVisibility(available?View.VISIBLE:View.GONE);}
                public void languageAlternatives(boolean available){languageAlternatives.setVisibility(available?View.VISIBLE:View.GONE);}
                public void ordinaryVoiceExchange(ElysiumOrdinaryHandoff.Exchange exchange){
                    boolean eligible=exchange!=null&&screenLanguageScope!=null&&screenLanguageScope.reuseAllowed().getAsBoolean()&&answer.getText().toString().equals(exchange.replyText());
                    retainVoiceExchange.setVisibility(eligible?View.VISIBLE:View.GONE);
                    retainVoiceExchange.setOnClickListener(v->{
                        if(!eligible||ticket!=screenTranslationEpoch.get()||screenVisualLease!=lease||!lease.ordinaryExchangeCurrent(exchange)){retainVoiceExchange.setVisibility(View.GONE);return;}
                        ElysiumVisualVoiceSession active=screenVisualVoice;screenVisualVoice=null;
                        if(active!=null)active.closeForReviewedTextFollowup();
                        if(lease.ordinaryExchangeCurrent(exchange))offerRetainOrdinaryExchange(ticket,lease,exchange);else questionVisualScreen(ticket,lease);
                    });
                }

                public void presencePlan(JSONObject plan){
                    if(plan==null){if(presence!=null)presence.bindNativePresence(lease,null);return;}
                    if(ticket!=screenTranslationEpoch.get()||screenVisualLease!=lease||!lease.current()||!dialog.isShowing()||settings.getBoolean("quiet",false))return;
                    if(presence!=null)presence.bindNativePresence(lease,plan);
                    JSONObject proposal=plan.optJSONObject("actualCurrentInitiative");
                    if(proposal!=null&&Boolean.TRUE.equals(proposal.opt("reviewOnly"))&&Boolean.FALSE.equals(proposal.opt("newCaptureOrExternalExecutionAuthorized"))){
                        String suggestion=proposal.optString("actualGroundedPresentationText");
                        if(!suggestion.isBlank()){if(!answer.getText().toString().contains(suggestion))answer.append("\n\nSuggested next step: "+suggestion);if(answer.getText().toString().contains(suggestion))lease.recordPresentedInitiative(plan); }
                    }
                }
            });
        ElysiumVisualVoiceSession old=screenVisualVoice;screenVisualVoice=session;if(old!=null)old.close();
        session.bindCurrentCharacter(floating==null?null:floating.reviewPresentation());
        ElysiumDialogueVisual.Presentation currentVisual=lease.dialogueVisual();if(currentVisual!=null)visuals.bind(currentVisual);
        state.append("\nCurrent voice: "+session.retainedPresentationDescription());
        spokenInitiative.setOnClickListener(v->{boolean requested=spokenInitiative.isChecked();if(session.active()||!lease.setInitiativeSpeech(requested)){spokenInitiative.setChecked(lease.initiativeSpeechEnabled());state.setText("Stop the current voice session before changing this foreground preference.");}});
        start.setOnClickListener(v->session.start());armWake.setOnClickListener(v->session.startWake(wakePhrase.getText().toString()));finish.setOnClickListener(v->session.finish());resumeAnalysis.setOnClickListener(v->session.resumePrevious());interrupt.setOnClickListener(v->session.interruptReplyAndContinue());stop.setOnClickListener(v->{session.stop();state.setText(lease.hasVisualObservation()?"Stopped. The selected screen remains available for a text or voice follow-up.":"Stopped. The foreground conversation remains available for a text or voice follow-up.");});
        languageAlternatives.setOnClickListener(v->{
            java.util.List<NativeVoicePrefixUnderstanding.ReviewedLanguageCandidate> choices=session.reviewedLanguageCandidates();if(choices.isEmpty()||session.active())return;String[] labels=new String[choices.size()];for(int i=0;i<choices.size();i++){var candidate=choices.get(i);labels[i]=java.util.Locale.forLanguageTag(candidate.language()).getDisplayName()+": "+candidate.text();}
            android.app.AlertDialog chooser=translationDialog().setTitle("Alternative text · not accepted speech").setItems(labels,(d,i)->{
                if(ticket!=screenTranslationEpoch.get()||screenVisualLease!=lease||screenVisualVoice!=session||!lease.current())return;ElysiumVoiceTextCorrection.Draft selected=session.consumeReviewedLanguageCandidate(choices.get(i));if(selected==null)return;
                screenVisualVoice=null;session.closeForReviewedTextFollowup();
                if(selected.acousticRoot()==null)Toast.makeText(this,"The original acoustic evidence is unavailable. Review this as ordinary typed text.",Toast.LENGTH_LONG).show();
                questionVisualScreen(ticket,lease,selected.candidate().text(),selected.acousticRoot()==null?null:selected);
            }).setNegativeButton("Cancel",null).create();chooser.getWindow().setType(WindowManager.LayoutParams.TYPE_APPLICATION_OVERLAY);chooser.getWindow().addFlags(WindowManager.LayoutParams.FLAG_SECURE);chooser.show();
        });
        sourceOptions.setOnClickListener(v->{
            session.pauseForSourceChange();java.util.ArrayList<String> labels=new java.util.ArrayList<>();java.util.ArrayList<Runnable> actions=new java.util.ArrayList<>();
            labels.add("Input language · "+java.util.Locale.forLanguageTag(session.selectedInputLanguage()).getDisplayName());actions.add(()->chooseForegroundInputLanguage(ticket,lease,session,state::setText));
            labels.add("Microphone · "+session.selectedRouteLabel(true));actions.add(()->chooseForegroundAudioRoute(ticket,lease,session,true,state::setText));
            labels.add("Reply output · "+session.selectedRouteLabel(false));actions.add(()->chooseForegroundAudioRoute(ticket,lease,session,false,state::setText));
            if(lease.anchoredForeground()){if(lease.hasVisualObservation()){labels.add("Remove current screen observation");actions.add(()->{lease.detachVisualObservation();state.setText("Screen observation removed. The same foreground conversation remains available.");});}else if(lease.hasCameraPhoto()){labels.add("Remove reviewed camera photo");actions.add(()->{lease.detachCameraPhoto();state.setText("Camera photo removed.");});labels.add("Replace reviewed camera photo");actions.add(()->requestCameraPhoto(ticket,lease,""));}else{labels.add("Attach current authorized screen preview");actions.add(()->attachVisualToForeground(ticket,lease,session,state::setText));labels.add("Take a camera photo");actions.add(()->requestCameraPhoto(ticket,lease,""));}}
            if(lease.hasVisualObservation()){
                boolean enabled=lease.contextualPreviewTurns();
                labels.add(enabled?"Stop automatic contextual previews":"Observe current published screen on ordinary turns");actions.add(()->{
                    if(lease.contextualPreviewTurns(!enabled))state.setText(enabled?"Automatic contextual previews stopped; earlier reviewed evidence remains in this conversation.":"Contextual previews enabled for this conversation only. Uses existing accepted voice-window frames, with no background capture.");
                });
            }
            labels.add(session.sourceCandidateCurrent()?"Replace source-fitted generic voice candidate":"Select source-fitted generic voice candidate");
            actions.add(()->{
                java.util.function.BooleanSupplier valid=()->ticket==screenTranslationEpoch.get()&&screenVisualLease==lease&&screenVisualVoice==session&&lease.current()&&translationVisible();
                String token=ElysiumSourceSelectionActivity.chooseVoice(this,valid,session::selectSynthesisCandidate);lease.trackSourceSelection(token);
                if(token==null)state.setText("Local synthesis source selection is unavailable.");
            });
            ElysiumFloatingCharacter.ReviewedPresentation voiceCharacter=floating==null?null:floating.reviewPresentation();
            if(voiceCharacter!=null){
                labels.add("Select reviewed source voice for "+voiceCharacter.displayName());actions.add(()->{
                    java.util.function.BooleanSupplier valid=()->ticket==screenTranslationEpoch.get()&&screenVisualLease==lease&&screenVisualVoice==session&&lease.current()&&translationVisible()&&voiceCharacter.current().getAsBoolean();
                    String token=ElysiumSourceSelectionActivity.chooseVoice(this,valid,source->session.selectCharacterSynthesisCandidate(source,voiceCharacter));lease.trackSourceSelection(token);
                    if(token==null)state.setText("Current character voice source selection is unavailable.");
                });
                if(session.canRememberCharacterVoice(voiceCharacter)){
                    labels.add("Remember exact voice sources for this Character");actions.add(()->{
                        String exact=session.rememberedVoiceDescription(voiceCharacter);if(exact.isBlank())return;
                        android.app.AlertDialog review=translationDialog().setTitle("Remember these exact Character voice references?")
                            .setMessage(voiceCharacter.displayName()+" · "+voiceCharacter.revision()+"\n\n"+exact+"\nOnly original document references and SHA-256 identities are retained. The existing read grants will be rechecked; no raw audio, Character speaker qualification or microphone activation is established.")
                            .setNegativeButton("Cancel",null).setPositiveButton("Remember references",(d,i)->{if(ticket==screenTranslationEpoch.get()&&screenVisualLease==lease&&screenVisualVoice==session&&lease.current())session.rememberCharacterVoice(voiceCharacter);}).create();
                        review.getWindow().setType(WindowManager.LayoutParams.TYPE_APPLICATION_OVERLAY);review.getWindow().addFlags(WindowManager.LayoutParams.FLAG_SECURE);review.show();
                    });
                }
                if(ElysiumCharacterVoiceReference.exists(this,voiceCharacter)){labels.add("Forget remembered Character voice references");actions.add(()->session.forgetRememberedCharacterVoice(voiceCharacter));}
            }
            if(session.complementaryVoiceSourceAvailable()){
                labels.add("Combine with complementary reviewed voice source");actions.add(()->{
                    java.util.function.BooleanSupplier valid=()->ticket==screenTranslationEpoch.get()&&screenVisualLease==lease&&screenVisualVoice==session&&lease.current()&&translationVisible();
                    String token=ElysiumSourceSelectionActivity.chooseVoice(this,valid,session::addSynthesisCandidate);lease.trackSourceSelection(token);
                    if(token==null)state.setText("Complementary native synthesis source selection is unavailable.");
                });
            }
            if(session.sourceCandidateCurrent()){labels.add("Use generic local voice instead");actions.add(()->session.selectSynthesisCandidate(null));}
            if(screenLanguageScope!=null&&screenLanguageScope.reuseAllowed().getAsBoolean()&&lease.anchoredForeground()){
                boolean history=lease.canonicalHistoryEnabled();
                labels.add(history?"Refresh selected Chat history on next turn":"Use selected Chat history on next turn");actions.add(()->{
                    if(screenLanguageScope==null||!screenLanguageScope.reuseAllowed().getAsBoolean())return;
                    session.pauseForSourceChange();if(lease.configureCanonicalHistory(true)){answer.setText("");heard.setText("");retainVoiceExchange.setVisibility(View.GONE);resumeAnalysis.setVisibility(View.GONE);state.setText("Previous Chat evidence retired. Next submitted turn will use the current same selected Chat. Speech stopped; choose Start explicitly.");}
                });
                if(history){labels.add("Stop using selected Chat history");actions.add(()->{session.pauseForSourceChange();if(lease.configureCanonicalHistory(false)){answer.setText("");heard.setText("");retainVoiceExchange.setVisibility(View.GONE);resumeAnalysis.setVisibility(View.GONE);state.setText("Selected Chat evidence retired. Live independently reviewed sources remain. Speech stopped; choose Start explicitly.");}});}
            }
            // A readback selection is not itself authority for dialogue
            // use. The owner explicitly chooses this current source again
            // for the active foreground Elysium conversation.
            ControlCognitionRuntime.ReadingPin reviewedReadings=ControlCognitionRuntime.selectedReadingPin(this);
            if(session.dialogueReadingsSelected()){labels.add("Stop using reviewed Japanese dialogue readings");actions.add(()->session.selectDialogueReadings(null));}
            else if(reviewedReadings!=null){labels.add("Use selected reviewed Japanese readings for this conversation");actions.add(()->session.selectDialogueReadings(reviewedReadings));}
            labels.add(lease.hasCharacterKnowledge()?"Replace character Knowledge text":"Select character Knowledge text");
            actions.add(()->chooseCharacterKnowledge(ticket,lease,()->state.setText("Owner-reviewed character Knowledge attached to this live dialogue.")));
            if(lease.hasCharacterKnowledge()){labels.add("Remove character Knowledge");actions.add(()->{lease.retireCharacterKnowledge();state.setText("Character Knowledge retired; shared Control intelligence remains active.");});}ElysiumFloatingCharacter.ReviewedPresentation currentCharacter=floating==null?null:floating.reviewPresentation();if(ElysiumCharacterKnowledgeReference.exists(this,currentCharacter)){labels.add("Forget saved character Knowledge reference");actions.add(()->{ElysiumCharacterKnowledgeReference.forget(this,currentCharacter);lease.retireCharacterKnowledge();state.setText("Saved source reference removed. No conversation or character text was stored in it.");});}
            android.app.AlertDialog sources=translationDialog().setTitle("Dialogue sources · current lease").setItems(labels.toArray(new String[0]),(d,i)->{
                if(ticket==screenTranslationEpoch.get()&&screenVisualLease==lease&&screenVisualVoice==session&&lease.current())actions.get(i).run();
            }).setNegativeButton("Close",null).create();
            sources.getWindow().setType(WindowManager.LayoutParams.TYPE_APPLICATION_OVERLAY);sources.getWindow().addFlags(WindowManager.LayoutParams.FLAG_SECURE);sources.show();
        });
    }
    private void chooseForegroundAudioRoute(long ticket,ElysiumScreenUnderstanding.Lease lease,ElysiumVisualVoiceSession session,boolean input,java.util.function.Consumer<String> state){
        java.util.function.BooleanSupplier valid=()->ticket==screenTranslationEpoch.get()&&screenVisualLease==lease&&screenVisualVoice==session&&!session.active()&&lease.current()&&translationVisible();
        if(!valid.getAsBoolean())return;
        try{java.util.List<NativeVoiceDeviceRoute.Pin> exact=NativeVoiceDeviceRoute.available(this,input);
            android.app.AlertDialog chooser=translationDialog().setTitle(input?"Microphone for this voice session":"Reply output for this voice session").setItems(NativeVoiceDeviceRoute.labels(exact),(d,i)->{if(valid.getAsBoolean())session.chooseAudioRoute(input,i==0?null:exact.get(i-1));}).setNegativeButton("Cancel",null).create();
            chooser.getWindow().setType(WindowManager.LayoutParams.TYPE_APPLICATION_OVERLAY);chooser.getWindow().addFlags(WindowManager.LayoutParams.FLAG_SECURE);chooser.show();
        }catch(RuntimeException unavailable){state.accept("Connected audio device selection is unavailable.");}
    }
    private void chooseForegroundInputLanguage(long ticket,ElysiumScreenUnderstanding.Lease lease,ElysiumVisualVoiceSession session,java.util.function.Consumer<String> state){
        java.util.function.BooleanSupplier valid=()->ticket==screenTranslationEpoch.get()&&screenVisualLease==lease&&screenVisualVoice==session&&lease.current()&&translationVisible();
        if(!valid.getAsBoolean())return;state.accept("Reviewing current independently accepted input languages…");
        try{screenTranslationWork.submit(()->{
            java.util.List<NativeVoiceKernelEngine.ActiveBinding> choices;try{choices=NativeVoiceKernelEngine.selectedLanguageBindings();}catch(Exception|LinkageError unavailable){choices=java.util.List.of();}
            final java.util.List<NativeVoiceKernelEngine.ActiveBinding> exact=choices;
            new android.os.Handler(android.os.Looper.getMainLooper()).post(()->{
                if(!valid.getAsBoolean())return;if(exact.isEmpty()){state.accept("No current independently selected native recognition language is available.");return;}
                String[] labels=new String[exact.size()];int current=-1;for(int i=0;i<exact.size();i++){String locale=exact.get(i).language();java.util.Locale name=java.util.Locale.forLanguageTag(locale);labels[i]=name.getDisplayLanguage(name);if(locale.equals(session.selectedInputLanguage()))current=i;}
                android.app.AlertDialog chooser=translationDialog().setTitle("Input language · current conversation").setSingleChoiceItems(labels,current,(d,i)->{d.dismiss();if(valid.getAsBoolean())session.chooseInputLanguage(exact.get(i));}).setNegativeButton("Cancel",null).create();
                chooser.getWindow().setType(WindowManager.LayoutParams.TYPE_APPLICATION_OVERLAY);chooser.getWindow().addFlags(WindowManager.LayoutParams.FLAG_SECURE);chooser.show();
            });
        });}catch(RuntimeException unavailable){state.accept("Native input language selection is unavailable.");}
    }
    private void questionVisualScreen(long ticket,ElysiumScreenUnderstanding.Lease lease){questionVisualScreen(ticket,lease,null);}
    private void questionVisualScreen(long ticket,ElysiumScreenUnderstanding.Lease lease,String reviewedText){questionVisualScreen(ticket,lease,reviewedText,null);}
    private void questionVisualScreen(long ticket,ElysiumScreenUnderstanding.Lease lease,String reviewedText,ElysiumVoiceTextCorrection.Draft correction){
        android.widget.EditText question=new android.widget.EditText(new android.view.ContextThemeWrapper(overlayContext,android.R.style.Theme_Material_Dialog_Alert));
        if(reviewedText!=null){question.setText(reviewedText);question.setSelection(question.length());}
        question.setHint(lease.hasVisualObservation()||lease.hasCameraPhoto()?"What would you like to understand about this image?":"What would you like to discuss?");
        question.setInputType(android.text.InputType.TYPE_CLASS_TEXT|android.text.InputType.TYPE_TEXT_FLAG_MULTI_LINE);
        android.app.AlertDialog dialog=translationDialog().setTitle(lease.hasVisualObservation()?"Ask Elysium about the visual screen":"Talk with Elysium")
            .setMessage(lease.hasCameraPhoto()?"Uses the owner-reviewed still camera photo. When its bounded original decoded working image is retained, follow-up questions can obtain additional local observations. It is not a live feed or proof of scene truth; no new capture or action occurs.":lease.hasVisualObservation()?"Uses the frozen, consented screen preview and Control’s local intelligence. With history reuse enabled, prior ordinary owner statements and eligible assistant replies from the selected Control conversation may be read as attributed text; replies are not verified facts. An explicit current-screen or comparison question uses one later preview within the same active consent session. "+(lease.contextualPreviewTurns()?"Contextual previews are enabled for ordinary submitted turns: existing published frames only, no idle/background capture. ":"You can enable contextual previews for ordinary turns in Dialogue sources. ")+"Existing separately enabled pixel-change tracking may contribute bounded aggregate intervals only while its visible grant remains active. Nothing is saved or sent; no action is performed.":"Uses the same local Control intelligence and this foreground conversation without opening a screen, camera or microphone. History reuse can provide prior ordinary statements and eligible assistant replies from the selected Control conversation, not verified claims; no previous sensor or action authority is imported. Nothing is saved or sent; no action is performed.")
            .setView(question).setNegativeButton("Cancel",null).setNeutralButton("Dialogue sources…",null).setPositiveButton("Ask",(d,i)->{
                String prompt=question.getText().toString().strip();if(prompt.isEmpty())return;
                if(correction!=null&&!lease.voiceTextCorrectionCurrent(correction)){
                    Toast.makeText(this,"The original alternate or audio source is no longer current. Review and submit as ordinary typed text if you wish.",Toast.LENGTH_LONG).show();questionVisualScreen(ticket,lease,prompt);return;
                }
                reasonVisualScreen(ticket,lease,prompt,false,correction);
            }).create();
        if(!showVisualDialog(dialog,ticket,lease)){retireScreenTranslation();return;}
        if(correction!=null){
            dialog.setTitle("Review your original utterance as text");
            dialog.setMessage("The alternate language candidate was not accepted as speech. Edit or confirm the text and press Ask. Your submitted text is the authoritative new owner input; its relation to the earlier untranscribed audio stays inside this foreground conversation. No microphone, saving or actions are enabled.");
            // Keep the source review decision explicit; ordinary source
            // selection becomes available again on the next conversation turn.
            dialog.getButton(android.app.AlertDialog.BUTTON_NEUTRAL).setVisibility(View.GONE);
            return;
        }
        dialog.getButton(android.app.AlertDialog.BUTTON_NEUTRAL).setOnClickListener(v->{
            // Changing the observed source need not start a voice session or
            // destroy an in-progress text draft. Every option uses this exact
            // foreground lease; no new screen capture grant is opened here.
            java.util.function.BooleanSupplier valid=()->ticket==screenTranslationEpoch.get()&&screenVisualLease==lease&&lease.current()&&screenTranslationDialog==dialog&&dialog.isShowing()&&translationVisible();
            if(!valid.getAsBoolean())return;
            java.util.ArrayList<String> labels=new java.util.ArrayList<>();java.util.ArrayList<Runnable> actions=new java.util.ArrayList<>();
            if(lease.anchoredForeground()){
                if(lease.hasVisualObservation()){
                    labels.add("Remove current screen observation");actions.add(()->{
                        if(!valid.getAsBoolean())return;String draft=question.getText().toString();lease.detachVisualObservation();questionVisualScreen(ticket,lease,draft);
                    });
                }else if(lease.hasCameraPhoto()){
                    labels.add("Remove reviewed camera photo");actions.add(()->{if(valid.getAsBoolean()){String draft=question.getText().toString();lease.detachCameraPhoto();questionVisualScreen(ticket,lease,draft);}});
                    labels.add("Replace reviewed camera photo");actions.add(()->{if(valid.getAsBoolean())requestCameraPhoto(ticket,lease,question.getText().toString());});
                }else{
                    labels.add("Take a camera photo");actions.add(()->{if(valid.getAsBoolean())requestCameraPhoto(ticket,lease,question.getText().toString());});
                    labels.add("Attach current authorized screen preview");actions.add(()->{
                        if(!valid.getAsBoolean())return;
                        dialog.getButton(android.app.AlertDialog.BUTTON_POSITIVE).setEnabled(false);dialog.getButton(android.app.AlertDialog.BUTTON_NEUTRAL).setEnabled(false);
                        attachVisualToForeground(ticket,lease,null,status->{if(valid.getAsBoolean())dialog.setMessage(status);},()->{
                            if(!valid.getAsBoolean())return;
                            String draft=question.getText().toString();if(!lease.hasVisualObservation())Toast.makeText(this,"No current authorized preview was attached. Your draft is retained.",Toast.LENGTH_SHORT).show();questionVisualScreen(ticket,lease,draft);
                        });
                    });
                }
            }
            if(lease.hasVisualObservation()){
                boolean enabled=lease.contextualPreviewTurns();
                labels.add(enabled?"Stop automatic contextual previews":"Observe current published screen on ordinary turns");actions.add(()->{
                    if(!valid.getAsBoolean())return;String draft=question.getText().toString();
                    if(lease.contextualPreviewTurns(!enabled))questionVisualScreen(ticket,lease,draft);
                });
            }
            if(lease.anchoredForeground()&&screenLanguageScope!=null&&screenLanguageScope.reuseAllowed().getAsBoolean()){
                boolean history=lease.canonicalHistoryEnabled();
                labels.add(history?"Refresh selected Chat history on next turn":"Use selected Chat history on next turn");actions.add(()->{
                    if(!valid.getAsBoolean()||screenLanguageScope==null||!screenLanguageScope.reuseAllowed().getAsBoolean())return;
                    if(lease.configureCanonicalHistory(true)){Toast.makeText(this,"Previous Chat evidence retired. The next question uses the current same selected Chat.",Toast.LENGTH_SHORT).show();}
                });
                if(history){labels.add("Stop using selected Chat history");actions.add(()->{if(valid.getAsBoolean()&&lease.configureCanonicalHistory(false))Toast.makeText(this,"Selected Chat evidence retired; independent live sources remain.",Toast.LENGTH_SHORT).show();});}
            }
            labels.add(lease.hasCharacterKnowledge()?"Replace character Knowledge text":"Select character Knowledge text");
            actions.add(()->chooseCharacterKnowledge(ticket,lease,()->Toast.makeText(this,"Character Knowledge attached to this dialogue.",Toast.LENGTH_SHORT).show()));
            if(lease.hasCharacterKnowledge()){
                labels.add("Remove current character Knowledge");actions.add(()->{lease.retireCharacterKnowledge();Toast.makeText(this,"Character Knowledge retired.",Toast.LENGTH_SHORT).show();});
                ElysiumFloatingCharacter.ReviewedPresentation currentCharacter=floating==null?null:floating.reviewPresentation();
                if(ElysiumCharacterKnowledgeReference.exists(this,currentCharacter)){
                    labels.add("Forget saved character Knowledge reference");actions.add(()->{ElysiumCharacterKnowledgeReference.forget(this,currentCharacter);lease.retireCharacterKnowledge();Toast.makeText(this,"Saved character Knowledge reference removed.",Toast.LENGTH_SHORT).show();});
                }
            }
            android.app.AlertDialog source=translationDialog().setTitle("Dialogue sources · current lease")
                .setItems(labels.toArray(new String[0]),(d,i)->{if(valid.getAsBoolean())actions.get(i).run();}).setNegativeButton("Close",null).create();
            source.getWindow().setType(WindowManager.LayoutParams.TYPE_APPLICATION_OVERLAY);source.getWindow().addFlags(WindowManager.LayoutParams.FLAG_SECURE);source.show();
        });
    }
    private void reasonVisualScreen(long ticket,ElysiumScreenUnderstanding.Lease lease,String question){reasonVisualScreen(ticket,lease,question,false);}
    private void offerRetainOrdinaryExchange(long ticket,ElysiumScreenUnderstanding.Lease lease,ElysiumOrdinaryHandoff.Exchange exchange){
        var selected=screenLanguageScope;var owner=AssistantSession.INSTANCE.conversation;
        if(selected==null||owner==null||!selected.reuseAllowed().getAsBoolean()||!owner.id.equals(selected.conversation())||!owner.project.equals(selected.project())||!lease.ordinaryExchangeCurrent(exchange)){questionVisualScreen(ticket,lease);return;}
        long revision=owner.revision;
        android.app.AlertDialog review=translationDialog().setTitle("Retain this exact exchange in Control?")
            .setMessage("Selected conversation: "+owner.title+" · "+owner.project+"\n\n"+(exchange.voiceOrigin()?"Accepted voice transcript (confirm this exact text): ":"You: ")+exchange.ownerText()+"\n\nElysium: "+exchange.replyText()+"\n\n"+(exchange.voiceOrigin()?"Confirm these two exact texts only. The retained owner message is explicitly marked as voice-origin text; no audio, acoustic timing, speaker identity or sensor evidence is retained. ":"Only these two ordinary texts and their original roles are retained. ")+"The selected chat is encrypted. No live source, action permission or native graph is transferred. You can delete the conversation or disable history reuse.")
            .setNegativeButton("Cancel",(d,i)->questionVisualScreen(ticket,lease)).setPositiveButton("Retain and continue",(d,i)->{
                if(ticket!=screenTranslationEpoch.get()||screenVisualLease!=lease||AssistantSession.INSTANCE.conversation!=owner||!owner.id.equals(selected.conversation())||!owner.project.equals(selected.project())||!lease.ordinaryExchangeCurrent(exchange)||!selected.reuseAllowed().getAsBoolean()||!AssistantSession.INSTANCE.retainElysiumOrdinaryExchange(this,owner,revision,exchange)){
                    Toast.makeText(this,"The original selected conversation or exchange changed. Nothing was retained.",Toast.LENGTH_LONG).show();questionVisualScreen(ticket,lease);return;
                }
                retireScreenTranslation();
                try{startActivity(new Intent(this,AssistantActivity.class).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK));}catch(RuntimeException unavailable){Toast.makeText(this,"Exchange retained in the selected Control chat.",Toast.LENGTH_LONG).show();}
            }).create();
        if(!showVisualDialog(review,ticket,lease))retireScreenTranslation();
    }
    private void showVisualAnswer(long ticket,ElysiumScreenUnderstanding.Lease lease,String question,String answer,JSONObject nativePlan){showVisualAnswer(ticket,lease,question,answer,nativePlan,null,null);}
    private void showVisualAnswer(long ticket,ElysiumScreenUnderstanding.Lease lease,String question,String answer,JSONObject nativePlan,JSONObject nativeFrontier,JSONObject nativeTextContinuation){showVisualAnswer(ticket,lease,question,answer,nativePlan,nativeFrontier,nativeTextContinuation,null);}
    private void showVisualAnswer(long ticket,ElysiumScreenUnderstanding.Lease lease,String question,String answer,JSONObject nativePlan,JSONObject nativeFrontier,JSONObject nativeTextContinuation,JSONObject contextualReview){showVisualAnswer(ticket,lease,question,answer,nativePlan,nativeFrontier,nativeTextContinuation,contextualReview,null);}
    private void showVisualAnswer(long ticket,ElysiumScreenUnderstanding.Lease lease,String question,String answer,JSONObject nativePlan,JSONObject nativeFrontier,JSONObject nativeTextContinuation,JSONObject contextualReview,ElysiumDialogueVisual.Presentation visual){
        if(ticket!=screenTranslationEpoch.get()||!lease.current())return;String suggestion="";
        if(nativePlan!=null&&!settings.getBoolean("quiet",false)){
            if(presence!=null)presence.bindNativePresence(lease,nativePlan);
            JSONObject proposal=nativePlan.optJSONObject("actualCurrentInitiative");if(proposal!=null&&Boolean.TRUE.equals(proposal.opt("reviewOnly"))&&Boolean.FALSE.equals(proposal.opt("newCaptureOrExternalExecutionAuthorized"))){String note=proposal.optString("actualGroundedPresentationText");if(!note.isBlank()&&(answer==null||!answer.contains(note)))suggestion="\n\nSuggested next step: "+note;}
        }
        String text=answer==null?(visual!=null&&lease.dialogueVisualCurrent(visual)?"A native visual result is available below. Its original objective status is unchanged.":"The local native engine could not establish an answer."):answer;
        var ordinary=lease.ordinaryExchangePresented(question,text);boolean retentionOffered=ordinary!=null&&screenLanguageScope!=null&&screenLanguageScope.reuseAllowed().getAsBoolean();
        String scope=lease.hasCameraPhoto()?"\n\nBased on the owner-reviewed still camera photo, not a live observation or verified real-world event. No action was performed.":!lease.hasVisualObservation()?"\n\nNo screen or camera observation was selected. No action was performed.":contextualReview!=null&&"asterion.control.same-lease-contextual-turn-preview/1".equals(contextualReview.opt("schema"))?(contextualReview.optBoolean("actualCurrentEndpointReviewed")?"\n\nA current same-consent contextual preview was reviewed for this turn. No verified physical event or action is established.":"\n\nOnly earlier reviewed screen evidence is available for this turn. No action was performed."):(ElysiumScreenUnderstanding.temporalObjective(question)||ElysiumScreenUnderstanding.currentVisualObjective(question)||ElysiumScreenUnderstanding.trackingObjective(question))?"\n\nBased on the frozen and later consented screen previews, not verified real-world events. No action was performed.":"\n\nBased on the original screen preview, not a new screenshot or verified real-world fact. No action was performed.";
        android.app.AlertDialog.Builder builder=translationDialog().setTitle(lease.hasVisualObservation()?"About the visual screen":"Elysium");
        ElysiumDialogueVisual.Surface localVisual=null;
        if(visual!=null&&lease.dialogueVisualCurrent(visual)){
            Context themed=new android.view.ContextThemeWrapper(overlayContext,android.R.style.Theme_Material_Dialog_Alert);
            LinearLayout body=DesignSystem.vertical(themed);body.setPadding(DesignSystem.dp(themed,18),DesignSystem.dp(themed,8),DesignSystem.dp(themed,18),DesignSystem.dp(themed,8));
            TextView prose=new TextView(themed);prose.setText(text+suggestion+scope);prose.setTextIsSelectable(true);body.addView(prose);
            localVisual=new ElysiumDialogueVisual.Surface(themed,screenTranslationWork,()->ticket==screenTranslationEpoch.get()&&screenVisualLease==lease&&translationVisible(),lease::dialogueVisualCurrent,null);
            body.addView(localVisual.view());android.widget.ScrollView scroll=new android.widget.ScrollView(themed);scroll.addView(body);builder.setView(scroll);
        }else builder.setMessage(text+suggestion+scope);
        builder.setNeutralButton(retentionOffered?"Retain / follow up…":"Follow up",(dialog,which)->{
                if(!retentionOffered){questionVisualScreen(ticket,lease);return;}
                android.app.AlertDialog choice=translationDialog().setTitle("Continue this conversation").setItems(new String[]{"Follow up here","Review retention in selected Control chat"},(d,i)->{if(i==0)questionVisualScreen(ticket,lease);else offerRetainOrdinaryExchange(ticket,lease,ordinary);}).setNegativeButton("Cancel",(d,i)->questionVisualScreen(ticket,lease)).create();
                if(!showVisualDialog(choice,ticket,lease))retireScreenTranslation();
            }).setPositiveButton("Talk",(dialog,which)->talkVisualScreen(ticket,lease));
        if(lease.resumeAvailable())builder.setNegativeButton("Resume analysis",(dialog,which)->reasonVisualScreen(ticket,lease,lease.pendingQuestion(),true));
        else builder.setNegativeButton("Close",null);
        if(!showVisualDialog(builder.create(),ticket,lease)){if(localVisual!=null)localVisual.close();retireScreenTranslation();}else {
            if(localVisual!=null){screenDialogueVisual=localVisual;localVisual.bind(visual);}
            if(!suggestion.isBlank())lease.recordPresentedInitiative(nativePlan);
            if(nativeFrontier!=null)lease.recordPresentedSemanticFrontier(nativeFrontier,text);
            if(nativeTextContinuation!=null)lease.recordPresentedTextContinuation(nativeTextContinuation,text);
        }
    }
    private void reasonVisualScreen(long ticket,ElysiumScreenUnderstanding.Lease lease,String question,boolean resume){reasonVisualScreen(ticket,lease,question,resume,null);}
    private void reasonVisualScreen(long ticket,ElysiumScreenUnderstanding.Lease lease,String question,boolean resume,ElysiumVoiceTextCorrection.Draft correction){
        if(resume&&!lease.resumeAvailable()){showVisualAnswer(ticket,lease,question,"The original source checkpoint is no longer current. No answer was replayed.",null);return;}
        long turn=screenVisualTurnEpoch.incrementAndGet();
        android.app.AlertDialog progress=translationDialog().setTitle("Elysium").setMessage(resume?"Resuming the exact original native objective…":lease.hasCameraPhoto()?"Considering the reviewed camera photo locally.":lease.hasVisualObservation()?"Considering the original visual screen locally.":"Considering your question locally.").setNegativeButton("Pause",null).create();
        if(!showVisualDialog(progress,ticket,lease)){retireScreenTranslation();return;}
        java.util.function.BooleanSupplier stopped=()->screenVisualTurnEpoch.get()!=turn||screenTranslationEpoch.get()!=ticket||!displayReady()||!Settings.canDrawOverlays(this)||!lease.current();
        progress.getButton(android.app.AlertDialog.BUTTON_NEGATIVE).setOnClickListener(v->{
            screenVisualTurnEpoch.incrementAndGet();lease.cancelActiveTurn();java.util.concurrent.Future<?> old=screenTranslationFuture;screenTranslationFuture=null;if(old!=null)old.cancel(true);screenTranslationWork.purge();
            ElysiumScreenUnderstanding.ProgressPresentation retained=lease.pendingPresentation();String partial=retained==null?"Paused before an exact source checkpoint was retained.":(retained.nativePreview().isBlank()?"":retained.nativePreview()+"\n\n")+"Paused. The original source checkpoint is retained; the objective is not complete.";
            showVisualAnswer(ticket,lease,question,partial,null);
        });
        java.util.function.Consumer<ElysiumScreenUnderstanding.ProgressPresentation> observer=actual->ui.post(()->{
            if(stopped.getAsBoolean()||screenTranslationDialog!=progress||!progress.isShowing())return;
            String candidate=actual.nativePreview();progress.setMessage((candidate.isBlank()?"Considering the original visual source…":candidate)+"\n\n"+(actual.awaitingResources()?"Original source checkpoint awaiting a current resource grant.":actual.label().isBlank()?"Native source processing continues.":actual.label()));
        });
        try{screenTranslationFuture=screenTranslationWork.submit(()->{
            String answer;JSONObject nativePresence=null,nativeFrontier=null,nativeTextContinuation=null,contextualReview=null;ElysiumDialogueVisual.Presentation visual=null;
            try{
                JSONObject result=resume?lease.resume(stopped,visualLanguageEngine(),observer):correction!=null?lease.askReviewedVoiceText(question,correction,stopped,visualLanguageEngine(),observer):lease.ask(question,stopped,visualLanguageEngine(),observer);
                ControlCognitivePresentation.Reply shown=result==null?null:ControlCognitivePresentation.interaction(result);
                answer=shown==null?null:shown.exactActionProposal()?"The screen conversation cannot authorize this action. Review it separately in Control.":shown.text();
                boolean suspended=result!=null&&"suspended".equals(result.optString("state"));
                nativeFrontier=!suspended&&shown!=null&&!shown.exactActionProposal()?ElysiumScreenUnderstanding.semanticFrontierPrompt(result):null;
                if(nativeFrontier!=null)answer=nativeFrontier.getString("exactPrompt");
                if(shown!=null&&!shown.objectiveComplete()&&!shown.completionLabel().isBlank())answer+="\n\n"+shown.completionLabel()+".";
                contextualReview=result==null?null:result.optJSONObject("actualContextualTurnPreviewReview");
                if(result!=null&&result.optJSONObject("actualResumedLiveObservationRevision")!=null)answer+="\n\nI re-evaluated the original question using the newer authorized preview rather than replaying the old analysis.";
                if((suspended||result==null)&&lease.resumeAvailable()){
                    ElysiumScreenUnderstanding.ProgressPresentation retained=lease.resumableFailurePresentation();
                    if((answer==null||answer.isBlank())&&retained!=null&&!retained.nativePreview().isBlank())answer="Provisional source answer:\n"+retained.nativePreview();
                    answer=(answer==null?"":answer+"\n\n")+"The exact current objective is paused; resume when resources are available.";
                }else if(result==null)answer="Native source processing did not return a result. No answer or objective completion was established.";
                nativePresence=!suspended&&shown!=null&&shown.meaningful()&&!shown.exactActionProposal()?ControlAffect.nativePresencePlan(result):null;
                if(!suspended&&shown!=null&&!shown.exactActionProposal())visual=lease.dialogueVisual();
                JSONObject answers=result==null?null:result.optJSONObject("answers");if(!suspended&&shown!=null&&shown.meaningful()&&!shown.exactActionProposal()&&answers!=null)nativeTextContinuation=answers.optJSONObject("actualNativeTextDeliveryOffer");
            }catch(InterruptedException interrupted){
                if(stopped.getAsBoolean())return;ElysiumScreenUnderstanding.ProgressPresentation retained=lease.pendingPresentation();
                answer=retained==null?"Native source processing stopped before an exact checkpoint was retained.":(retained.nativePreview().isBlank()?"":retained.nativePreview()+"\n\n")+"The exact current objective is paused.";
            }catch(SecurityException revoked){nativePresence=null;nativeFrontier=null;nativeTextContinuation=null;visual=null;answer="The original source or authority is no longer current. No answer was replayed.";}
            catch(Exception unavailable){
                nativePresence=null;nativeFrontier=null;nativeTextContinuation=null;visual=null;ElysiumScreenUnderstanding.ProgressPresentation retained=lease.resumableFailurePresentation();
                answer=retained==null?"Native source processing became unavailable before an exact resumable checkpoint could be established.":(retained.nativePreview().isBlank()?"":"Provisional source answer:\n"+retained.nativePreview()+"\n\n")+"The exact original objective is paused, not complete. You can resume its retained analysis.";
            }
            if(stopped.getAsBoolean())return;
            ScreenTranslationResult returned=new ScreenTranslationResult(ticket,answer,nativePresence,nativeFrontier,nativeTextContinuation,contextualReview,visual);screenTranslationReturn.set(returned);
            if(stopped.getAsBoolean()){screenTranslationReturn.compareAndSet(returned,null);return;}
            boolean posted=ui.post(()->{
                if(stopped.getAsBoolean()||screenTranslationDialog!=progress||!screenTranslationReturn.compareAndSet(returned,null))return;
                screenTranslationFuture=null;showVisualAnswer(ticket,lease,question,returned.text(),returned.nativePresence(),returned.nativeFrontier(),returned.nativeTextContinuation(),returned.contextualReview(),returned.visual());
            });
            if(!posted)screenTranslationReturn.compareAndSet(returned,null);
        });}catch(java.util.concurrent.RejectedExecutionException destroyed){retireScreenTranslation();}
    }
    private void selectScreenTranslation(java.util.List<ControlScreenTranslation.Region> regions,long ticket,ControlScreenTranslation.Pin pin,JSONObject receipt){
        String[] labels=new String[regions.size()];
        for(int i=0;i<labels.length;i++){
            ControlScreenTranslation.Region r=regions.get(i);
            if(r.layout()){labels[i]="Ask about the screen layout or changes";continue;}
            String preview=r.text();if(preview.length()>180){int end=180;if(Character.isHighSurrogate(preview.charAt(end-1)))end--;preview=preview.substring(0,end)+"…";}
            labels[i]=r.label()+": "+preview;
        }
        android.app.AlertDialog.Builder pickerBuilder=translationDialog().setTitle("Ask about the screen")
            .setItems(labels,(d,i)->{
                if(i<0||i>=regions.size())return;
                ControlScreenTranslation.Region selected=regions.get(i);
                if(selected.layout()){questionScreenRegion(selected,ticket,pin);return;}
                ElysiumScreenPointer.Target point=ElysiumScreenPointer.selected(selected.text(),selected.label(),receipt,pin.generation());
                String[] actions=point==null?new String[]{"Ask about this text","Translate"}:new String[]{"Ask about this text","Translate","Point to this visible region"};
                showTranslationDialog(translationDialog().setTitle("Selected "+selected.label().toLowerCase(java.util.Locale.ROOT))
                    .setItems(actions,(picker,index)->{
                        if(index==0)questionScreenRegion(selected,ticket,pin);
                        else if(index==1){
                            String[] languages={"English","French","German","Japanese","Spanish","Italian","Portuguese","Chinese","Korean"};
                            String[] codes={"en","fr","de","ja","es","it","pt","zh","ko"};
                            showTranslationDialog(translationDialog().setTitle("Translate sampled "+selected.label().toLowerCase(java.util.Locale.ROOT))
                                .setItems(languages,(languagePicker,language)->translateScreenRegion(selected,codes[language],ticket,pin))
                                .setNegativeButton("Cancel",null).create(),ticket,pin);
                        }else if(index==2&&point!=null)pointScreenRegion(point,ticket,pin);
                    }).setNegativeButton("Cancel",null).create(),ticket,pin);
            }).setNegativeButton("Close",null);
        if(!regions.isEmpty()&&regions.get(0).layout()){
            try{
                ControlScreenSearch.Scope scope=ControlScreenSearch.Scope.of(receipt);
                pickerBuilder.setNeutralButton("Find below",(d,w)->requestSearch(scope,ticket,pin));
            }catch(Exception unavailable){/* This sample cannot authorize navigation. */}
        }
        android.app.AlertDialog dialog=pickerBuilder.create();
        if(!showTranslationDialog(dialog,ticket,pin))Toast.makeText(this,"Screen observation expired.",Toast.LENGTH_SHORT).show();
    }
    /** An explicit selected-region pointer is a brief non-touchable border,
     * not a new perception grant, click, scroll, or proof of visual alignment. */
    private void pointScreenRegion(ElysiumScreenPointer.Target target,long ticket,ControlScreenTranslation.Pin pin){
        if(ticket!=screenTranslationEpoch.get()||!translationVisible()||passive||pin==null||!pin.current()||target.generation()!=pin.generation())return;
        retireScreenPointer();long request=screenPointerRequestEpoch,turn=screenVisualTurnEpoch.incrementAndGet();
        retireDialogueVisualSurface();
        android.app.AlertDialog previous=screenTranslationDialog;screenTranslationDialog=null;screenTranslationPin=null;ui.removeCallbacks(translationGrantCheck);
        // The target app must regain focus before checking the actual exact
        // window and region. No overlay/modal text is mistaken for that app.
        if(previous!=null)previous.dismiss();
        java.util.function.BooleanSupplier retired=()->request!=screenPointerRequestEpoch||ticket!=screenTranslationEpoch.get()||turn!=screenVisualTurnEpoch.get()||!translationVisible()||passive||!pin.current();
        try{screenTranslationFuture=screenTranslationWork.submit(()->{
            JSONObject page=null;long verified=0;
            try{for(int attempt=0;attempt<3&&!retired.getAsBoolean();attempt++){
                Thread.sleep(100);CaptureService.Frame frame=CaptureService.currentFrame(ControlScreenContext.FRESH_MS);
                if(frame==null||retired.getAsBoolean())break;
                page=pin.access().visibleScreen(frame);if(page!=null){verified=android.os.SystemClock.elapsedRealtime();break;}
            }}catch(InterruptedException stopped){Thread.currentThread().interrupt();return;}
            final long observed=verified;final boolean exact=ElysiumScreenPointer.current(target,page);
            ui.post(()->{if(retired.getAsBoolean())return;screenTranslationFuture=null;
                if(!exact||android.os.SystemClock.elapsedRealtime()-observed>400||!showScreenPointer(target,ticket,turn,pin,observed)){
                    Toast.makeText(this,"This region is no longer uniquely verified, visible, or clear of Elysium. Select it again.",Toast.LENGTH_SHORT).show();retireScreenTranslation();
                }
            });
        });}catch(java.util.concurrent.RejectedExecutionException destroyed){retireScreenTranslation();}
    }
    private boolean showScreenPointer(ElysiumScreenPointer.Target target,long ticket,long turn,ControlScreenTranslation.Pin pin,long observed){
        if(!translationVisible()||passive||!pin.current())return false;
        var b=target.bounds();Rect bounds=new Rect(b.left(),b.top(),b.right(),b.bottom());calculateBounds();
        if(!bounds.intersect(usable)||bounds.isEmpty()||Rect.intersects(bounds,new Rect(layout.x,layout.y,layout.x+layout.width,layout.y+layout.height)))return false;
        float opacity=.75f;
        if(Build.VERSION.SDK_INT>=31){InputManager input=getSystemService(InputManager.class);opacity=ElysiumOverlayInput.passiveAlpha(input==null?Float.NaN:input.getMaximumObscuringOpacityForTouch());}
        if(opacity<=0)return false;
        View marker=new View(overlayContext);android.graphics.drawable.GradientDrawable border=new android.graphics.drawable.GradientDrawable();
        border.setColor(android.graphics.Color.TRANSPARENT);border.setCornerRadius(DesignSystem.dp(overlayContext,5));border.setStroke(DesignSystem.dp(overlayContext,3),0xFF8BF0E8);marker.setBackground(border);
        marker.setImportantForAccessibility(View.IMPORTANT_FOR_ACCESSIBILITY_NO_HIDE_DESCENDANTS);
        WindowManager.LayoutParams ring=new WindowManager.LayoutParams(bounds.width(),bounds.height(),WindowManager.LayoutParams.TYPE_APPLICATION_OVERLAY,
            WindowManager.LayoutParams.FLAG_NOT_FOCUSABLE|WindowManager.LayoutParams.FLAG_NOT_TOUCHABLE|WindowManager.LayoutParams.FLAG_NOT_TOUCH_MODAL|WindowManager.LayoutParams.FLAG_LAYOUT_IN_SCREEN,PixelFormat.TRANSLUCENT);
        ring.gravity=Gravity.TOP|Gravity.LEFT;ring.x=bounds.left;ring.y=bounds.top;ring.alpha=opacity;ring.setTitle("Elysium verified region pointer");
        try{windows.addView(marker,ring);}catch(RuntimeException unavailable){return false;}
        screenPointer=marker;screenPointerTarget=target;screenPointerPin=pin;screenPointerTicket=ticket;screenPointerTurn=turn;
        screenPointerVerified=observed;screenPointerExpires=android.os.SystemClock.elapsedRealtime()+2200;screenPointerPending=false;
        ui.post(pointerCheck);return true;
    }
    private final Runnable pointerCheck=new Runnable(){public void run(){
        if(screenPointer==null)return;
        long now=android.os.SystemClock.elapsedRealtime();ControlScreenTranslation.Pin pin=screenPointerPin;ElysiumScreenPointer.Target target=screenPointerTarget;
        var b=target.bounds();Rect targetRect=new Rect(b.left(),b.top(),b.right(),b.bottom());
        if(now>=screenPointerExpires||now-screenPointerVerified>500||!translationVisible()||passive||screenPointerTicket!=screenTranslationEpoch.get()||screenPointerTurn!=screenVisualTurnEpoch.get()||!pin.current()||Rect.intersects(targetRect,new Rect(layout.x,layout.y,layout.x+layout.width,layout.y+layout.height))){retireScreenPointer();return;}
        if(!screenPointerPending){screenPointerPending=true;View exact=screenPointer;
            try{reads.execute(()->{CaptureService.Frame frame=CaptureService.currentFrame(ControlScreenContext.FRESH_MS);JSONObject page=frame==null||!pin.current()?null:pin.access().visibleScreen(frame);
                long observed=android.os.SystemClock.elapsedRealtime();boolean current=ElysiumScreenPointer.current(target,page);
                ui.post(()->{if(screenPointer!=exact)return;screenPointerPending=false;if(!current||!pin.current()||android.os.SystemClock.elapsedRealtime()-observed>400){retireScreenPointer();return;}screenPointerVerified=observed;});
            });}catch(java.util.concurrent.RejectedExecutionException unavailable){retireScreenPointer();return;}
        }
        ui.postDelayed(this,150);
    }};
    private void retireScreenPointer(){
        screenPointerRequestEpoch++;ui.removeCallbacks(pointerCheck);View old=screenPointer;screenPointer=null;screenPointerPin=null;screenPointerTarget=null;screenPointerPending=false;
        if(old!=null&&windows!=null)try{windows.removeViewImmediate(old);}catch(RuntimeException ignored){}
    }
    private void requestSearch(ControlScreenSearch.Scope scope,long ticket,ControlScreenTranslation.Pin pin){
        android.widget.EditText label=new android.widget.EditText(new android.view.ContextThemeWrapper(overlayContext,android.R.style.Theme_Material_Dialog_Alert));
        label.setHint("Exact visible label");
        label.setSingleLine(true);
        label.setImportantForAutofill(android.view.View.IMPORTANT_FOR_AUTOFILL_NO);
        label.setImeOptions(android.view.inputmethod.EditorInfo.IME_FLAG_NO_PERSONALIZED_LEARNING);
        if(!showTranslationDialog(translationDialog().setTitle("Find in "+scope.pkg())
            .setMessage("Check the current page and scroll down for up to 30 seconds in this window. Nothing will be clicked.")
            .setView(label).setNegativeButton("Cancel",null).setPositiveButton("Find and scroll",(d,w)->{
                String target=label.getText().toString().strip();
                if(!target.isBlank())searchBelow(scope,target,ticket,pin);
            }).create(),ticket,pin))retireScreenTranslation();
    }
    private void searchBelow(ControlScreenSearch.Scope scope,String target,long ticket,ControlScreenTranslation.Pin pin){
        android.app.AlertDialog progress=translationDialog().setTitle("Searching this window")
            .setNegativeButton("Stop",null).create();
        android.view.Window window=progress.getWindow();
        if(window==null){retireScreenTranslation();return;}
        // Keep the underlying application focused while the stop control is live.
        window.addFlags(WindowManager.LayoutParams.FLAG_NOT_FOCUSABLE|WindowManager.LayoutParams.FLAG_NOT_TOUCH_MODAL);
        window.setGravity(android.view.Gravity.TOP);
        if(!showTranslationDialog(progress,ticket,pin))return;
        try{screenTranslationFuture=screenTranslationWork.submit(()->{
            String answer;
            try{
                var authority=pin.access().forwardSearch(scope,pin);
                var outcome=ControlScreenSearch.run(target,scope,pin,
                    ()->ticket!=screenTranslationEpoch.get()||!displayReady()||!Settings.canDrawOverlays(this),
                    new ControlScreenSearch.Host(){
                        public long now(){return android.os.SystemClock.elapsedRealtime();}
                        public void pause(long ms)throws InterruptedException{Thread.sleep(ms);}
                        public JSONObject observe()throws Exception{
                            return runtime.execute(new JSONObject().put("operation","perception.screen.sample"));
                        }
                        public JSONObject temporal(JSONObject request,java.util.function.BooleanSupplier stopped)throws Exception{return runtime.screenTemporalJob(request,stopped);}
                    public boolean advance(ControlScreenSearch.Scope owner,ControlScreenSearch.Sample before,
                                               java.util.function.BooleanSupplier stopped){
                            return scope.equals(owner)&&authority.advance(before,stopped);
                        }
                    },runtime::answerScreenTextJob);
                answer=outcome.summary();
            }catch(InterruptedException stopped){return;}
            catch(Exception unavailable){answer=null;}
            returnScreenInterpretation(answer,ticket,pin,"Find below",
                "Search stopped. The same window, capture, input permission or a verified reading was unavailable. Check the current page before retrying.",
                "Based on sampled accessibility labels. No item was clicked.");
        });}catch(java.util.concurrent.RejectedExecutionException destroyed){retireScreenTranslation();}
    }
    private void questionScreenRegion(ControlScreenTranslation.Region selected,long ticket,ControlScreenTranslation.Pin pin){
        if(screenDialogue!=null)screenDialogue.retire();
        if(ticket!=screenTranslationEpoch.get()||!pin.current()){retireScreenTranslation();return;}
        try{screenDialogue=new ControlScreenTranslation.Dialogue(selected,pin);}
        catch(IllegalArgumentException expired){retireScreenTranslation();return;}
        AssistantConversation current=AssistantSession.INSTANCE.conversation;
        screenLanguageScope=exactScreenLanguageScope(current);
        questionScreenDialogue(ticket,pin);
    }
    private void questionScreenDialogue(long ticket,ControlScreenTranslation.Pin pin){
        ControlScreenTranslation.Dialogue dialogue=screenDialogue;
        if(dialogue==null||!dialogue.current()){retireScreenTranslation();return;}
        android.widget.EditText question=new android.widget.EditText(new android.view.ContextThemeWrapper(overlayContext,android.R.style.Theme_Material_Dialog_Alert));
        question.setHint(dialogue.layout()?"Ask about labels, positions or pixel changes":dialogue.hasContext()?"Ask a follow-up about this selected text":"What would you like to understand?");
        question.setInputType(android.text.InputType.TYPE_CLASS_TEXT|android.text.InputType.TYPE_TEXT_FLAG_MULTI_LINE);
        if(!showTranslationDialog(translationDialog().setTitle(dialogue.layout()?"Ask Elysium about this sample":"Ask Elysium about selected text")
            .setMessage(dialogue.layout()?"Uses sampled accessibility labels and bounds. Pixel changes are measured separately. No actions or saved history.":"Uses the original selected text and live dialogue, plus the current verified native language model when history reuse is enabled. No saved conversation content is shared; context expires with screen sharing.")
            .setView(question).setNegativeButton("Cancel",null).setPositiveButton("Ask",(dialog,which)->{
                String prompt=question.getText().toString().strip();
                if(!prompt.isEmpty())reasonScreenRegion(dialogue,prompt,ticket,pin);
            }).create(),ticket,pin))retireScreenTranslation();
    }
    private void reasonScreenRegion(ControlScreenTranslation.Dialogue dialogue,String prompt,long ticket,ControlScreenTranslation.Pin pin){
        android.app.AlertDialog progress=translationDialog().setTitle("Elysium")
            .setMessage(dialogue.layout()?"Comparing sampled regions locally.":"Considering the selected accessible text locally.").setNegativeButton("Stop",null).create();
        if(!showTranslationDialog(progress,ticket,pin)){retireScreenTranslation();return;}
        final ControlCognitionRuntime.ScreenLanguageScope languageScope=screenLanguageScope;
        try{screenTranslationFuture=screenTranslationWork.submit(()->{
            String answer;
            try{
                JSONObject result=dialogue.ask(prompt,
                    ()->screenTranslationEpoch.get()!=ticket||!displayReady()||!Settings.canDrawOverlays(this),
                    (request,context,stop)->runtime.answerScreenTextJob(request,context,stop,languageScope));
                answer=result==null?null:ControlCognitivePresentation.interaction(result).text();
            }catch(InterruptedException stopped){return;}
            catch(Exception unavailable){answer=null;}
            returnScreenInterpretation(answer,ticket,pin,dialogue.layout()?"About the sampled layout":"About the selected text",
                "The local reasoning engine could not establish a source-grounded answer.",
                dialogue.layout()?"Sampled positions may have changed. No action was performed.":"Based on the original selected accessibility text, not a fresh screen reading or independently verified source truth. No action was performed.",true);
        });}catch(java.util.concurrent.RejectedExecutionException destroyed){retireScreenTranslation();}
    }
    private void returnScreenInterpretation(String answer,long ticket,ControlScreenTranslation.Pin pin,String title,String unavailable,String note){
        returnScreenInterpretation(answer,ticket,pin,title,unavailable,note,false);
    }
    private void returnScreenInterpretation(String answer,long ticket,ControlScreenTranslation.Pin pin,String title,String unavailable,String note,boolean followup){
        if(ticket!=screenTranslationEpoch.get()||!pin.current())return;
        ScreenTranslationResult returned=new ScreenTranslationResult(ticket,answer);
        screenTranslationReturn.set(returned);
        if(ticket!=screenTranslationEpoch.get()||!pin.current()){screenTranslationReturn.compareAndSet(returned,null);return;}
        // Queue only the epoch and grant pin. Retiring the display clears the
        // actual response even if the UI callback has not run.
        boolean posted=ui.post(()->{
            ScreenTranslationResult ready=screenTranslationReturn.get();
            if(ready==null||ready.ticket()!=ticket||!screenTranslationReturn.compareAndSet(ready,null))return;
            if(ticket!=screenTranslationEpoch.get()||!pin.current()||!translationVisible())return;
            String output=ready.text();
            android.app.AlertDialog.Builder resultDialog=translationDialog().setTitle(title).setMessage(output==null?unavailable:output+"\n\n"+note)
                .setPositiveButton("Close",null);
            if(followup&&screenDialogue!=null&&screenDialogue.current())
                resultDialog.setNeutralButton("Ask follow-up",(d,w)->questionScreenDialogue(ticket,pin));
            showTranslationDialog(resultDialog.create(),ticket,pin);
        });
        if(!posted)screenTranslationReturn.compareAndSet(returned,null);
    }
    private void translateScreenRegion(ControlScreenTranslation.Region selected,String language,long ticket,ControlScreenTranslation.Pin pin){
        android.app.AlertDialog progress=translationDialog().setTitle("Native translation")
            .setMessage("Translating the selected accessibility text locally.").setNegativeButton("Stop",null).create();
        if(!showTranslationDialog(progress,ticket,pin))return;
        try{screenTranslationFuture=screenTranslationWork.submit(()->{
            String answer;
            try{answer=ControlScreenTranslation.translate(selected,language,pin,
                ()->screenTranslationEpoch.get()!=ticket||!displayReady()||!Settings.canDrawOverlays(this),runtime::answerTextJob);}
            catch(InterruptedException stopped){return;}
            catch(Exception unavailable){answer=null;}
            returnScreenInterpretation(answer,ticket,pin,"Sampled accessibility text",
                "The acquired native language knowledge could not verify this translation.",
                "Translation of the selected accessible text, not pixel OCR or the whole page.");
        });}catch(java.util.concurrent.RejectedExecutionException destroyed){retireScreenTranslation();}
    }
    /** The existing live dialogue can start without granting any screen
     * access. The ordinary canonical chat entry remains unchanged; only
     * the owner's explicit Talk action opens this volatile foreground lease. */
    private void openForegroundConversation(){
        if(runtime==null||passive||!translationVisible())return;
        retireScreenTranslation();long ticket=screenTranslationEpoch.get();
        ElysiumScreenUnderstanding.Lease lease=ElysiumScreenUnderstanding.foregroundConversation(this,()->ticket==screenTranslationEpoch.get()&&!passive&&translationVisible());
        if(lease==null)return;selectScreenUnderstanding(java.util.List.of(),ticket,null,lease,null);
    }
    private void attachVisualToForeground(long ticket,ElysiumScreenUnderstanding.Lease lease,ElysiumVisualVoiceSession session,java.util.function.Consumer<String> status){
        attachVisualToForeground(ticket,lease,session,status,()->{});
    }
    private void attachVisualToForeground(long ticket,ElysiumScreenUnderstanding.Lease lease,ElysiumVisualVoiceSession session,java.util.function.Consumer<String> status,Runnable finished){
        if(!translationVisible()||ticket!=screenTranslationEpoch.get()||screenVisualLease!=lease||!lease.anchoredForeground()||!lease.current()){finished.run();return;}
        if(screenVisualAttachmentTurn!=-1){status.accept("The previous selected preview is still being reviewed.");finished.run();return;}
        if(lease.hasVisualObservation()||lease.hasCameraPhoto()){status.accept("This foreground conversation already has a reviewed visual source. Ask about it or remove it first.");finished.run();return;}
        if(session!=null)session.pauseForSourceChange();long turn=screenVisualTurnEpoch.incrementAndGet();screenVisualAttachmentTurn=turn;
        java.util.concurrent.Future<?> old=screenTranslationFuture;screenTranslationFuture=null;if(old!=null)old.cancel(true);
        java.util.function.BooleanSupplier retired=()->turn!=screenVisualTurnEpoch.get()||ticket!=screenTranslationEpoch.get()||screenVisualLease!=lease||!translationVisible();
        status.accept("Reviewing the explicitly selected existing screen preview. The microphone remains closed.");
        try{screenTranslationFuture=screenTranslationWork.submit(()->{boolean attached=false;try{attached=lease.attachVisualObservation(retired);}catch(Exception|LinkageError|OutOfMemoryError unavailable){}boolean ready=attached;
            ui.post(()->{if(screenVisualAttachmentTurn==turn)screenVisualAttachmentTurn=-1;if(retired.getAsBoolean())return;screenTranslationFuture=null;status.accept(ready?"Screen attached to this same conversation. Continue with text or Start talking.":"A current independently authorized preview could not be attached. The foreground conversation is still available.");finished.run();});
        });}catch(java.util.concurrent.RejectedExecutionException unavailable){if(screenVisualAttachmentTurn==turn)screenVisualAttachmentTurn=-1;status.accept("The screen review worker is unavailable. The foreground conversation is unchanged.");finished.run();}
    }
    private void observeScreen(){
        if(runtime==null||!alive||retiring||!registered||!screenOn||!displayReady())return;
        ElysiumScreenUnderstanding.Lease active=screenVisualLease;
        if(active!=null&&active.anchoredForeground()&&active.current()&&!passive){attachVisualToForeground(screenTranslationEpoch.get(),active,screenVisualVoice,text->Toast.makeText(this,text,Toast.LENGTH_LONG).show());return;}
        retireScreenTranslation();long ticket=screenTranslationEpoch.get();
        long openedCapture=CaptureService.activeSession();ElysiumScreenUnderstanding.OpeningVisualScope opening=ElysiumScreenUnderstanding.OpeningVisualScope.current();
        // Observe itself is the owner's explicit opening gesture. Only a
        // subsequent published frame from this same capture can join the
        // anchored dialogue, and the original scoped raster-only path remains
        // available if a static screen cannot provide that publication.
        ElysiumScreenUnderstanding.Lease foreground=!passive&&openedCapture>0?ElysiumScreenUnderstanding.foregroundConversation(this,()->ticket==screenTranslationEpoch.get()&&!passive&&translationVisible()):null;
        if(foreground!=null){screenVisualLease=foreground;screenVisualAttachmentTurn=screenVisualTurnEpoch.incrementAndGet();}
        java.util.concurrent.atomic.AtomicReference<ControlScreenTranslation.Pin> pin=new java.util.concurrent.atomic.AtomicReference<>();
        observation.request(reads,ui::post,()->{
            if(!displayReady()||!settings.getBoolean("visible",false)||!Settings.canDrawOverlays(this))return null;
            pin.set(ControlScreenTranslation.pin());
            return runtime.execute(new JSONObject().put("operation","perception.screen.sample"));
        },result->{
            if(!displayReady()||!translationVisible()||ticket!=screenTranslationEpoch.get())return;
            ElysiumScreenUnderstanding.OpeningVisualScope exactOpening=opening==null?ElysiumScreenUnderstanding.OpeningVisualScope.current():opening;
            JSONObject pixels=result==null?null:result.optJSONObject("pixels");
            if(openedCapture<=0||exactOpening==null||exactOpening.session()!=openedCapture||CaptureService.activeSession()!=openedCapture||pixels==null||pixels.optLong("generation",-1)!=exactOpening.generation()){
                finishOpeningScreen(foreground,null,java.util.List.of(),ticket,null,null);return;
            }
            ControlScreenTranslation.Pin scope=pin.get();
            if(scope!=null&&(scope.capture()!=exactOpening.capture()||scope.generation()!=exactOpening.generation()))scope=null;
            java.util.List<ControlScreenTranslation.Region> regions=new java.util.ArrayList<>(ControlScreenTranslation.regions(result,scope));
            ControlScreenTranslation.Region layout=ControlScreenTranslation.layout(result,scope);
            if(layout!=null)regions.add(0,layout);
            if(!passive&&Observation.sampled(result)&&foreground!=null&&screenVisualLease==foreground&&foreground.current()){
                attachOpeningScreen(foreground,exactOpening,regions,ticket,scope,result);return;
            }
            finishOpeningScreen(foreground,exactOpening,regions,ticket,scope,result);
        });
    }
    private void attachOpeningScreen(ElysiumScreenUnderstanding.Lease foreground,ElysiumScreenUnderstanding.OpeningVisualScope opening,java.util.List<ControlScreenTranslation.Region> regions,long ticket,ControlScreenTranslation.Pin scope,JSONObject receipt){
        long turn=screenVisualAttachmentTurn;
        java.util.function.BooleanSupplier retired=()->ticket!=screenTranslationEpoch.get()||turn!=screenVisualTurnEpoch.get()||screenVisualLease!=foreground||!translationVisible()||passive;
        try{screenTranslationFuture=screenTranslationWork.submit(()->{
            boolean attached=false;try{attached=foreground.attachOpeningVisualObservation(opening,retired);}catch(Exception|LinkageError|OutOfMemoryError unavailable){}
            final boolean ready=attached;
            ui.post(()->{if(retired.getAsBoolean())return;screenTranslationFuture=null;screenVisualAttachmentTurn=-1;
                if(ready&&foreground.current()&&foreground.hasVisualObservation()){
                    try{selectScreenUnderstanding(regions,ticket,scope,foreground,receipt);return;}catch(RuntimeException unavailable){/* exact fallback below */}
                }
                finishOpeningScreen(foreground,opening,regions,ticket,scope,receipt);
            });
        });}catch(java.util.concurrent.RejectedExecutionException destroyed){finishOpeningScreen(foreground,opening,regions,ticket,scope,receipt);}
    }
    private void finishOpeningScreen(ElysiumScreenUnderstanding.Lease foreground,ElysiumScreenUnderstanding.OpeningVisualScope opening,java.util.List<ControlScreenTranslation.Region> regions,long ticket,ControlScreenTranslation.Pin scope,JSONObject receipt){
        if(ticket!=screenTranslationEpoch.get())return;
        screenVisualAttachmentTurn=-1;
        if(foreground!=null){if(screenVisualLease==foreground)screenVisualLease=null;foreground.close();}
        if(!passive&&translationVisible()&&Observation.sampled(receipt)){
            // Legacy fallback cannot borrow a new capture generation if the
            // original opening scope ended while the first frame was reviewed.
            ElysiumScreenUnderstanding.Lease visual=ElysiumScreenUnderstanding.capture(this,opening);
            if(visual!=null){try{selectScreenUnderstanding(regions,ticket,scope,visual,receipt);return;}catch(RuntimeException unavailable){visual.close();retireScreenTranslation();return;}}
            if(!regions.isEmpty())try{selectScreenTranslation(regions,ticket,scope,receipt);return;}catch(RuntimeException unavailable){retireScreenTranslation();}
        }
        Toast.makeText(this,observationMessage(receipt),Toast.LENGTH_LONG).show();
    }
    /** The embodiment is an entry to the existing AssistantSession, not
     * another chat mode, a new project or a screen/camera/microphone grant.
     * REORDER_TO_FRONT preserves the existing canonical conversation host
     * including its unsent draft and current durable Work/review state. */
    private void openCanonicalConversation(){
        if(!translationVisible()||passive)return;
        // A selected screen dialogue is intentionally volatile; opening the
        // ordinary conversation never imports its private source contents.
        if(screenTranslationDialog!=null||screenVisualLease!=null)retireScreenTranslation();
        try{startActivity(new Intent(this,AssistantActivity.class).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK|Intent.FLAG_ACTIVITY_REORDER_TO_FRONT|Intent.FLAG_ACTIVITY_SINGLE_TOP));}
        catch(RuntimeException denied){Toast.makeText(this,"Open the conversation from Asterion Control.",Toast.LENGTH_SHORT).show();}
    }
    private void openWorkspace(){
        try{startActivity(new Intent(this,ControlCognitionActivity.class).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK|Intent.FLAG_ACTIVITY_SINGLE_TOP));}
        catch(RuntimeException unavailable){Toast.makeText(this,"Open Asterion Control to continue.",Toast.LENGTH_SHORT).show();}
    }
    private void calculateBounds(){
        if(Build.VERSION.SDK_INT>=30){
            android.view.WindowMetrics metrics=windows.getCurrentWindowMetrics();Rect full=metrics.getBounds();
            WindowInsets current=metrics.getWindowInsets();
            android.graphics.Insets insets=android.graphics.Insets.max(
                current.getInsetsIgnoringVisibility(WindowInsets.Type.systemBars()|WindowInsets.Type.displayCutout()),
                current.getInsets(WindowInsets.Type.ime()));
            // LAYOUT_IN_SCREEN uses display coordinates. Android retains authority over protected surfaces.
            usable.set(insets.left,insets.top,Math.max(insets.left+1,full.width()-insets.right),Math.max(insets.top+1,full.height()-insets.bottom));
        }else{Point size=new Point();windows.getDefaultDisplay().getSize(size);usable.set(0,0,size.x,size.y);}
        int margin=DesignSystem.dp(overlayContext,6),minimum=DesignSystem.dp(overlayContext,48);
        usable.inset(Math.min(margin,Math.max(0,(usable.width()-minimum)/2)),
            Math.min(margin,Math.max(0,(usable.height()-minimum)/2)));
    }
    private void applyPlacement(){
        ElysiumPlacement.Frame frame=placement.fit(usable.width(),usable.height(),
            DesignSystem.dp(overlayContext,96),DesignSystem.dp(overlayContext,146),DesignSystem.dp(overlayContext,48));
        layout.width=frame.width();layout.height=frame.height();
        layout.x=usable.left+frame.x();layout.y=usable.top+frame.y();
    }
    private void reposition(){
        if(presence==null||layout==null)return;
        Rect previous=new Rect(usable);
        int x=layout.x,y=layout.y,width=layout.width,height=layout.height;
        calculateBounds();
        if(!usable.equals(previous))cancelGesture(false);
        applyPlacement();
        // Window updates may themselves deliver insets. Never feed an
        // unchanged frame back into WindowManager.
        if(workerPresence!=null&&!workerPresence.position())retireWorkerPresence();
        if(layout.x==x&&layout.y==y&&layout.width==width&&layout.height==height)return;
        try{if(presence.isAttachedToWindow())windows.updateViewLayout(presence,layout);}catch(RuntimeException revoked){hide();}
    }
    private boolean moveTo(int x,int y) {
        ElysiumPlacement previous=placement;
        int oldX=layout.x,oldY=layout.y;
        // Touch deltas are absolute from DOWN, not incremental from the last
        // rounded frame. Backtracking to the original pixel restores its anchor.
        ElysiumPlacement basis=gesture==null?previous:gesture.original;
        placement=basis.move(x-usable.left,y-usable.top,usable.width(),usable.height(),layout.width,layout.height);
        applyPlacement();
        // Keep the exact normalized anchor when clamping changed no pixels.
        if(layout.x==oldX&&layout.y==oldY){placement=previous;return false;}
        try{windows.updateViewLayout(presence,layout);if(workerPresence!=null&&!workerPresence.position())retireWorkerPresence();return true;}
        catch(RuntimeException revoked){placement=previous;applyPlacement();hide();return false;}
    }
    private void remember(String gesture){
        if(settings==null||placement==null)return;
        savePlacement(settings.edit(),placement,gesture,placementLayout);
        reportInteraction(gesture);
    }
    static void savePlacement(SharedPreferences.Editor edit,ElysiumPlacement placement,String gesture,ElysiumPlacement.Layout target){
        target.save(edit::putFloat,placement,gesture);
        edit.apply();
    }
    // The displayed frame can still be a cancellable preview, or be awaiting
    // a workspace resize callback. Only committed settings are evidence.
    record Interaction(String gesture,double horizontal,double vertical,double scale,boolean quiet,boolean visible){
        static Interaction snapshot(SharedPreferences prefs,String gesture,ElysiumPlacement.Layout target){
            ElysiumPlacement saved=target.load(prefs::getFloat);
            return new Interaction(gesture,saved.horizontal,saved.vertical,saved.scale,
                prefs.getBoolean("quiet",false),prefs.getBoolean("visible",false));
        }
        JSONObject request() throws org.json.JSONException{
            return new JSONObject().put("operation","presence.interaction").put("gesture",gesture)
                .put("horizontal",horizontal).put("vertical",vertical).put("scale",scale)
                .put("quiet",quiet).put("visible",visible);
        }
        // Only hide() and teardown report the same transition. An intervening
        // workspace edit is invisible to the overlay's local event history.
        boolean duplicateHide(Interaction previous){return "hide".equals(gesture)&&equals(previous);}
    }
    private void reportInteraction(String gesture){
        if(runtime==null||placement==null)return;
        try{
            Interaction committed=Interaction.snapshot(settings,gesture,placementLayout);
            if(committed.duplicateHide(lastInteraction))return;
            JSONObject event=committed.request();
            reads.execute(()->{try{runtime.execute(event);}catch(Exception unavailable){ui.post(()->{if(alive)Toast.makeText(this,"The presence change could not be saved to Control’s cognitive state.",Toast.LENGTH_LONG).show();});}});
            lastInteraction=committed;
        }catch(org.json.JSONException|java.util.concurrent.RejectedExecutionException destroyed){}
    }
    /** One queued frame at a time. Hidden displays invalidate any earlier
     * request without loading the working set on every observer notification. */
    static final class FrameGate {
        private final AtomicBoolean pending=new AtomicBoolean();
        private final java.util.concurrent.atomic.AtomicLong epoch=new java.util.concurrent.atomic.AtomicLong();
        long request(boolean visible){
            long ticket=epoch.incrementAndGet();
            return visible&&pending.compareAndSet(false,true)?ticket:0;
        }
        void invalidate(){epoch.incrementAndGet();}
        boolean current(long ticket){return ticket!=0&&ticket==epoch.get();}
        void release(){pending.set(false);}
    }
    /** A coarse, silent cue outside Control; exact task content is only
     * displayed after a foreground owner tap and a fresh source recheck. */
    private ElysiumInitiativeHandoff.Pending pendingInitiativeHandoff;
    private boolean initiativeEligible(){
        if(pendingReflectionHandoff!=null){if(pendingReflectionHandoff.current())return false;pendingReflectionHandoff.cancel();pendingReflectionHandoff=null;}
        if(pendingInitiativeHandoff!=null){if(pendingInitiativeHandoff.current())return false;pendingInitiativeHandoff.cancel();pendingInitiativeHandoff=null;}
        if(!translationVisible()||passive||settings.getBoolean("quiet",false)||screenTranslationDialog!=null||pendingCameraPhoto!=null||cameraSourceUri!=null)return false;
        try{NotificationManager manager=getSystemService(NotificationManager.class);PowerManager power=getSystemService(PowerManager.class);
            return manager!=null&&manager.getCurrentInterruptionFilter()==NotificationManager.INTERRUPTION_FILTER_ALL&&power!=null&&!power.isPowerSaveMode();
        }catch(RuntimeException unavailable){return false;}
    }
    private boolean reflectionOwnerCurrent(ElysiumContextReflection.Scope scope){
        if(scope==null||!scope.current()||!ControlAssistantPreferences.reuseHistory(this)||!translationVisible()||passive||settings.getBoolean("quiet",false)||screenTranslationDialog!=null)return false;
        try{NotificationManager manager=getSystemService(NotificationManager.class);PowerManager power=getSystemService(PowerManager.class);
            return manager!=null&&manager.getCurrentInterruptionFilter()==NotificationManager.INTERRUPTION_FILTER_ALL&&power!=null&&!power.isPowerSaveMode();
        }catch(RuntimeException unavailable){return false;}
    }
    private org.json.JSONArray reviewedReflections(){try{return new org.json.JSONArray(settings.getString("reflection_reviewed","[]"));}catch(Exception malformed){return new org.json.JSONArray();}}
    private boolean reflectionReviewed(ElysiumContextReflection.Proposal p,org.json.JSONArray reviewed){
        if(p==null)return false;for(int i=0;i<reviewed.length();i++)if(p.pairPin().equals(reviewed.optString(i)))return true;return false;
    }
    private boolean sameReflection(ElysiumContextReflection.Proposal p,ElysiumContextReflection.Scope scope){
        return p==visibleReflection&&java.util.Objects.equals(scope,visibleReflectionScope)||p!=null&&visibleReflection!=null&&java.util.Objects.equals(scope,visibleReflectionScope)&&p.pairPin().equals(visibleReflection.pairPin())&&p.result().toString().equals(visibleReflection.result().toString());
    }
    private JSONObject reviewedInitiatives(){try{return new JSONObject(settings.getString("initiative_reviewed","{}"));}catch(Exception malformed){return new JSONObject();}}
    private boolean sameInitiative(ElysiumInitiative.Proposal a,ElysiumInitiative.Proposal b){
        return a==b||a!=null&&b!=null&&a.created()==b.created()&&a.id().equals(b.id())&&a.digest().equals(b.digest())&&a.detail().equals(b.detail());
    }
    private void setInitiativeCue(ElysiumInitiative.Proposal proposal){setInitiativeCue(proposal,null,null);}
    private void setInitiativeCue(ElysiumInitiative.Proposal proposal,ElysiumContextReflection.Proposal reflection,ElysiumContextReflection.Scope scope){
        if(proposal!=null){reflection=null;scope=null;}
        if(!sameInitiative(visibleInitiative,proposal)||!sameReflection(reflection,scope)){
            initiativeReviewEpoch++;initiativeReviewPending=false;
            android.app.AlertDialog old=initiativeDialog;initiativeDialog=null;if(old!=null)try{old.dismiss();}catch(RuntimeException ignored){}
        }
        visibleInitiative=proposal;visibleReflection=reflection;visibleReflectionScope=scope;ui.removeCallbacks(reflectionCueGrantCheck);if(reflection!=null)ui.post(reflectionCueGrantCheck);if(presence instanceof ElysiumFloatingView avatar)avatar.setInitiativeAvailable(proposal!=null||reflection!=null);
    }
    private void clearInitiative(){
        setInitiativeCue(null);initiativeReviewEpoch++;initiativeReviewPending=false;nextInitiativeScan=0;nextReflectionScan=0;
        android.app.AlertDialog old=initiativeDialog;initiativeDialog=null;if(old!=null)try{old.dismiss();}catch(RuntimeException ignored){}
    }
    private record PresenceRead(ElysiumPresenceView.Frame frame,ElysiumInitiative.Proposal initiative,WorkerPresence worker,boolean workerActive,ElysiumContextReflection.Proposal reflection,ElysiumContextReflection.Scope reflectionScope){}
    private PresenceRead readPresence(boolean considerInitiative,WorkerPresence worker,ElysiumContextReflection.Scope scope){
        try{
            JSONObject snapshot=runtime.snapshot();ElysiumInitiative.Proposal suggestion=null;
            if(considerInitiative){
                JSONObject reviewed=reviewedInitiatives();long now=android.os.SystemClock.elapsedRealtime();
                if(readerInitiative!=null&&(!readerInitiative.current(snapshot)||readerInitiative.digest().equals(reviewed.opt(readerInitiative.id())))){readerInitiative=null;nextInitiativeScan=0;}
                if(now>=nextInitiativeScan){
                    // UI cadence only: the native selector receives the actual
                    // current task graph and feedback, not a capped problem set.
                    readerInitiative=ElysiumInitiative.selectAdaptive(snapshot,reviewed,false,runtime::selectPresenceInitiative);nextInitiativeScan=now+15_000;
                }
                suggestion=readerInitiative;
            }
            ElysiumContextReflection.Proposal reflection=null;
            // Do not surface private world or goal content outside Control.
            // Only one coarse cue competes with the existing actual Work cue.
            if(considerInitiative&&suggestion==null&&scope!=null&&scope.current()&&ControlAssistantPreferences.reuseHistory(this)){
                org.json.JSONArray reviewed=reviewedReflections();long now=android.os.SystemClock.elapsedRealtime();
                if(!scope.equals(readerReflectionScope)){readerReflectionScope=scope;readerReflection=null;nextReflectionScan=0;}
                if(readerReflection!=null&&(!readerReflection.scopedCurrent(snapshot,scope)||reflectionReviewed(readerReflection,reviewed))){readerReflection=null;nextReflectionScan=0;}
                if(now>=nextReflectionScan){
                    readerReflection=ElysiumContextReflection.select(snapshot,reviewed,false,runtime::selectPresenceReflection,scope);nextReflectionScan=now+60_000L;
                }
                reflection=readerReflection;
            }else{readerReflection=null;readerReflectionScope=null;}
            return new PresenceRead(ElysiumPresenceView.project(snapshot),suggestion,worker,worker!=null&&worker.pin.index(snapshot,true)>=0,reflection,reflection==null?null:scope);
        }catch(RuntimeException unavailable){return new PresenceRead(ElysiumPresenceView.project(null),null,worker,false,null,null);}
    }
    private void reviewInitiative(){
        ElysiumInitiative.Proposal selected=visibleInitiative;
        if(selected==null){reviewReflectionCue();return;}
        if(!initiativeEligible()||initiativeReviewPending||initiativeDialog!=null)return;
        initiativeReviewPending=true;long review=++initiativeReviewEpoch;
        try{reads.execute(()->{
            String resultPreview=null;
            try{JSONObject snapshot=runtime.snapshot();if(selected.current(snapshot)&&!selected.digest().equals(reviewedInitiatives().opt(selected.id()))){
                JSONObject result=snapshot.getJSONArray("tasks").getJSONObject(selected.index()).getJSONObject("result");
                String answer=result.optString("answer","");String exact=answer.isBlank()?"The original Work result and its exact source evidence are available in the Work review.":answer;
                resultPreview=exact.length()<=12000?exact:exact.substring(0,12000)+"\n… Open Work for the full source result.";
            }}catch(Exception unavailable){}
            final String preview=resultPreview;
            ui.post(()->{if(review!=initiativeReviewEpoch)return;initiativeReviewPending=false;if(!initiativeEligible()||!sameInitiative(visibleInitiative,selected)||initiativeDialog!=null)return;
                if(preview==null){setInitiativeCue(null);nextInitiativeScan=0;refresh();return;}
                android.app.AlertDialog dialog=translationDialog().setTitle(selected.title()).setMessage(selected.detail()+"\n\nOriginal result preview:\n"+preview)
                    .setPositiveButton("Open Work",(d,k)->settleInitiative(selected,true)).setNegativeButton("Dismiss suggestion",(d,k)->settleInitiative(selected,false)).setNeutralButton("Later",null).create();
                initiativeDialog=dialog;dialog.setOnDismissListener(ignored->{if(initiativeDialog==dialog)initiativeDialog=null;});
                try{dialog.getWindow().setType(WindowManager.LayoutParams.TYPE_APPLICATION_OVERLAY);dialog.getWindow().addFlags(WindowManager.LayoutParams.FLAG_SECURE);dialog.show();}
                catch(RuntimeException unavailable){initiativeDialog=null;}
            });
        });}catch(java.util.concurrent.RejectedExecutionException destroyed){initiativeReviewPending=false;}
    }
    /** Owner tap is a read-only navigation to the exact original native
     * reflection in Control. No witness text crosses the outside-app overlay. */
    private void reviewReflectionCue(){
        ElysiumContextReflection.Proposal selected=visibleReflection;ElysiumContextReflection.Scope scope=visibleReflectionScope;
        if(selected==null||!initiativeEligible()||!reflectionOwnerCurrent(scope)||initiativeReviewPending||initiativeDialog!=null)return;
        initiativeReviewPending=true;long review=++initiativeReviewEpoch;
        try{reads.execute(()->{
            boolean exact=false;try{exact=selected.scopedCurrent(runtime.snapshot(),scope)&&!reflectionReviewed(selected,reviewedReflections());}catch(Exception unavailable){}
            final boolean current=exact;ui.post(()->{
                if(review!=initiativeReviewEpoch)return;initiativeReviewPending=false;
                if(!initiativeEligible()||!reflectionOwnerCurrent(scope)||!sameReflection(selected,scope))return;
                if(!current){setInitiativeCue(null);nextReflectionScan=0;refresh();return;}
                ElysiumReflectionHandoff.Pending handoff=ElysiumReflectionHandoff.open(selected,scope,()->reflectionOwnerCurrent(scope));
                if(handoff==null)return;pendingReflectionHandoff=handoff;setInitiativeCue(null);nextReflectionScan=0;
                try{startActivity(new Intent(this,ControlCognitionActivity.class).putExtra(ElysiumReflectionHandoff.EXTRA,handoff.id).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK|Intent.FLAG_ACTIVITY_SINGLE_TOP));}
                catch(RuntimeException unavailable){handoff.cancel();pendingReflectionHandoff=null;refresh();}
            });
        });}catch(java.util.concurrent.RejectedExecutionException destroyed){initiativeReviewPending=false;}
    }
    private void settleInitiative(ElysiumInitiative.Proposal selected,boolean opened){
        if(!initiativeEligible()||!sameInitiative(visibleInitiative,selected))return;
        if(opened){
            // Opening a generic workspace is not an observed review of this
            // exact result. Pass only a one-shot identity; destination must
            // independently reopen it and actually show its Work sheet.
            var handoff=ElysiumInitiativeHandoff.open(selected,()->translationVisible()&&!passive&&!settings.getBoolean("quiet",false));
            if(handoff==null)return;pendingInitiativeHandoff=handoff;setInitiativeCue(null);nextInitiativeScan=0;
            try{startActivity(new Intent(this,ControlCognitionActivity.class).putExtra(ElysiumInitiativeHandoff.EXTRA,handoff.id).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK|Intent.FLAG_ACTIVITY_SINGLE_TOP));}
            catch(RuntimeException unavailable){handoff.cancel();pendingInitiativeHandoff=null;Toast.makeText(this,"The original Work review could not open.",Toast.LENGTH_LONG).show();refresh();}
            return;
        }
        setInitiativeCue(null);nextInitiativeScan=0;
        try{reads.execute(()->{
            try{JSONObject snapshot=runtime.snapshot();JSONObject previous=reviewedInitiatives();ElysiumInitiative.Proposal exact=selected.rebind(snapshot);
                if(exact!=null&&!exact.digest().equals(previous.opt(exact.id()))){
                    // The explicit owner dismissal, not mere badge or presentation,
                    // is the observation. Native validates surviving result backing.
                    runtime.recordInitiativeFeedback(exact,false);
                    settings.edit().putString("initiative_reviewed",exact.reviewed(reviewedInitiatives()).toString()).apply();
                }
            }catch(Exception unavailable){}
            ui.post(()->{if(!initiativeEligible())return;refresh();});
        });}catch(java.util.concurrent.RejectedExecutionException destroyed){}
    }
    private void refresh(){
        if(!alive||retiring||runtime==null||presence==null)return;
        if(screenOn&&!displayReady())setScreenAvailable(false);
        long ticket=frames.request(screenOn);
        if(!screenOn&&!Settings.canDrawOverlays(this)){hide();return;}
        if(ticket==0)return;boolean considerInitiative=initiativeEligible();if(!considerInitiative)clearInitiative();
        WorkerPresence worker=workerPresence;ElysiumContextReflection.Scope reflectionScope=considerInitiative&&ControlAssistantPreferences.reuseHistory(this)?ElysiumContextReflection.Scope.capture():null;try{reads.execute(()->{
            // The serial reader may have been occupied when the display went dark.
            PresenceRead captured=frames.current(ticket)&&displayReady()?readPresence(considerInitiative,worker,reflectionScope):null;
            if(!ui.post(()->{
                frames.release();
                if(!alive||retiring||presence==null)return;
                if(!Settings.canDrawOverlays(this)){hide();return;}
                if(!screenOn)return;
                if(!displayReady()){setScreenAvailable(false);return;}
                if(!frames.current(ticket)){refresh();return;}
                if(captured==null)return;
                if(captured.worker()!=null&&captured.worker()==workerPresence){if(!captured.workerActive()||!workerPresence.scopeCurrent())retireWorkerPresence();else workerPresence.checked=android.os.SystemClock.elapsedRealtime();}
                boolean quiet=settings.getBoolean("quiet",false);
                presence.bindFrame(captured.frame(),quiet);
                if(initiativeEligible())setInitiativeCue(captured.initiative(),reflectionOwnerCurrent(captured.reflectionScope())?captured.reflection():null,reflectionOwnerCurrent(captured.reflectionScope())?captured.reflectionScope():null);else setInitiativeCue(null);
                if(floating!=null){
                    if(quiet||passive)floating.disarmContext();
                    else{
                        ElysiumPresenceView.Work work=captured.frame().work();
                        floating.observeWork(work.running(),work.queued(),work.blocked(),work.paused(),work.unknown());
                    }
                }
            }))frames.release();
        });}catch(java.util.concurrent.RejectedExecutionException destroyed){frames.release();}
    }
    @Override public void onConfigurationChanged(Configuration configuration){
        super.onConfigurationChanged(configuration);
        retireScreenPointer();cancelGesture(false);
        if(placement==null)return;
        // A keyboard or inset change only fits the existing frame. Never
        // choose an orientation from the size of the remaining usable area.
        if(configuration.orientation!=Configuration.ORIENTATION_UNDEFINED){
            placementLayout=layoutFor(configuration);
            placement=placementLayout.load(settings::getFloat);
        }
        reposition();
    }
    @Override public void onDestroy(){
        alive=false;retireWorkerPresence();if(pendingReflectionHandoff!=null){pendingReflectionHandoff.cancel();pendingReflectionHandoff=null;}if(pendingInitiativeHandoff!=null){pendingInitiativeHandoff.cancel();pendingInitiativeHandoff=null;}stopWatchingOverlayGrant();if(current.get()==this)current.clear();if(floating!=null)floating.clear();frames.invalidate();observation.stop();retireScreenTranslation();clearInitiative();cancelGesture(false);ui.removeCallbacksAndMessages(null);if(runtime!=null){runtime.removeObserver(observer);if(registered)runtime.detachOverlayResourceOwner(this);}
        if(settings!=null){settings.unregisterOnSharedPreferenceChangeListener(preferenceChanged);settings.edit().putBoolean("visible",false).putBoolean("passive",false).apply();if(registered)reportInteraction("hide");}reads.shutdown();screenTranslationWork.shutdownNow();
        if(registered)unregisterReceiver(screen);
        // Completed gestures are saved on release. Writing the cached frame here
        // could undo a newer workspace override still queued for our listener.
        if(presence!=null){try{windows.removeView(presence);}catch(RuntimeException alreadyDetached){}}
        presence=null;stopForeground(STOP_FOREGROUND_REMOVE);super.onDestroy();
    }
    @Override public IBinder onBind(Intent intent){return null;}
}
