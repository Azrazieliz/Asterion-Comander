package com.asterion.control;

import android.Manifest;
import android.app.Notification;
import android.app.NotificationChannel;
import android.app.NotificationManager;
import android.app.PendingIntent;
import android.app.KeyguardManager;
import android.app.Service;
import android.content.Intent;
import android.content.SharedPreferences;
import android.content.Context;
import android.content.BroadcastReceiver;
import android.content.IntentFilter;
import android.content.pm.PackageManager;
import android.content.pm.ServiceInfo;
import android.media.AudioManager;
import android.media.AudioFocusRequest;
import android.media.AudioAttributes;
import android.os.Build;
import android.os.Bundle;
import android.os.Handler;
import android.os.IBinder;
import android.os.Looper;
import android.os.PowerManager;
import android.speech.RecognitionListener;
import android.speech.RecognizerIntent;
import android.speech.SpeechRecognizer;
import android.speech.tts.TextToSpeech;
import android.speech.tts.Voice;
import android.speech.tts.UtteranceProgressListener;
import org.json.JSONObject;
import java.util.ArrayList;
import java.util.Locale;
import java.util.Set;
import java.util.UUID;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;
import java.util.concurrent.atomic.AtomicBoolean;

/**
 * Owner-started Android foreground speaker -> on-device microphone Q&A.
 * Owner-only authenticated remote requests; no recording storage or continuous hot microphone.
 */
public final class VoiceDialogueService extends Service {
  public static volatile VoiceDialogueService active;
  private final Handler ui=new Handler(Looper.getMainLooper());
  private TextToSpeech speaker;
  private final VoiceTransportPolicy.Playback playback=new VoiceTransportPolicy.Playback();
  private AudioManager speechAudioManager;
  private AudioFocusRequest speechAudioRequest;
  private volatile boolean exclusiveSpeechAudio=false;
  private volatile SpeechRecognizer listener;
  private volatile long recognitionGeneration;
  private volatile String phase="stopped", question="", transcript="", error="";
  private volatile long updatedAt=0L;
  private volatile String questionId="";
  private volatile boolean speakerReady=false,speakerInitializationFinished=false;
  private volatile boolean audioPausedByOwner=false;
  // A failed commit can still change Android's in-memory preference view.
  // Keep the session veto independent until a later explicit write succeeds.
  private volatile boolean wakePauseSaveUnconfirmed;
  private volatile String listeningLocale="en-US";
  private final VoiceSessionTrace audioTrace=new VoiceSessionTrace();
  private volatile boolean appliedVoiceNeedsNetwork=false;
  private volatile boolean appliedVoiceConfirmed=false;
  private volatile boolean localeRecognitionObserved=false;
  static final String SYSTEM_SPEECH_PREF="owner_allow_system_network_speech";
  static boolean systemSpeechAllowed(Context c){
    return c.getSharedPreferences("voice_style",MODE_PRIVATE).getBoolean(SYSTEM_SPEECH_PREF,false);
  }
  // Android resource or package inventory can be temporarily unavailable.
  // Unknown is not absence, and never authorizes switching to a network engine.
  private Boolean recognitionEngine(boolean local){
    try{return local?Build.VERSION.SDK_INT>=31&&SpeechRecognizer.isOnDeviceRecognitionAvailable(this)
                    :SpeechRecognizer.isRecognitionAvailable(this);}
    catch(RuntimeException unavailable){return null;}
  }
  private record RecognitionOptions(Boolean local,boolean consent,Boolean system){
    boolean offline(){return Boolean.TRUE.equals(local);}
    boolean standard(){return VoiceTransportPolicy.systemAllowed(consent,Boolean.TRUE.equals(system));}
    boolean available(){return VoiceTransportPolicy.canRecognize(offline(),consent,Boolean.TRUE.equals(system));}
    String reason(String absent){
      return local==null||system==null?"Android speech recognition availability could not be verified; try again":absent;
    }
  }
  // One snapshot per decision. Never consult a disallowed system engine to
  // admit an on-device turn. Later fallback and setup still check live consent.
  private RecognitionOptions recognitionOptions(){
    Boolean local=recognitionEngine(true);
    boolean consent=systemSpeechAllowed(this);
    Boolean system=consent&&local!=null?recognitionEngine(false):Boolean.FALSE;
    return new RecognitionOptions(local,consent,system);
  }
  private boolean systemRecognitionAllowed(){
    boolean consent=systemSpeechAllowed(this);
    return VoiceTransportPolicy.systemAllowed(consent,consent&&Boolean.TRUE.equals(recognitionEngine(false)));
  }
  // Admit only an actual speaker, microphone or authorized wake turn.
  // Recognition setup, fallback, cancellation tokens and status changes
  // must not open another trace or restart the clock.
  private void admitAudioTiming(){
    if(!ownerStopping)audioTrace.admit(questionId,android.os.SystemClock.elapsedRealtime());
  }
  private void audioEvent(String id,String event){
    audioTrace.observe(id,event,android.os.SystemClock.elapsedRealtime());
  }
  private volatile float naturalRate=0.96f,naturalPitch=1.00f;
  private volatile String chosenVoice="system_default";
  private volatile int chosenVoiceQuality=-1;
  private static final int NOTIFICATION_ID=2107;
  private static final long SPEAKER_TIMEOUT_MS=90000L;
  private static final long ANSWER_TIMEOUT_MS=45000L;
  private volatile boolean consumed=true;
  private volatile boolean microphoneActive=false;
  private boolean speakerPlaybackSubmitted;
  private volatile boolean speakerPlaybackStarted=false;
  private volatile boolean speakerPlaybackCompleted=false;
  private final VoiceTransportPolicy.Startup startup=new VoiceTransportPolicy.Startup();
  private Runnable startupDeadline;
  private static final String PHONE_TEST_ID="selftest-[a-f0-9-]{36}";
  private volatile String testRequestId="",testReceiptJson="{}";
  private boolean testOpen;
  private void testReceipt(String id,String status,String problem){
    if(!testOpen||!id.equals(testRequestId))return;
    // The global phase can subsequently change without a new question ID
    // (for example enabling wake or a failed Talk). Keep the first terminal
    // result for the phone's monitor until a distinct TEST is admitted.
    if("answered".equals(status)||"failed".equals(status)||"permission_required".equals(status)||
        "unavailable".equals(status)||"rejected".equals(status)||"interrupted".equals(status))
      testOpen=false;
    try{
      boolean current=id.equals(questionId);
      JSONObject receipt=new JSONObject().put("id",id).put("phase",status).put("error",problem)
        .put("locale",current?listeningLocale:VoiceLanguageSettings.locale(this))
        .put("speaker_started",current&&speakerPlaybackStarted)
        .put("speaker_finished",current&&speakerPlaybackCompleted)
        .put("recognizer_backend",current?recognizerBackend:"none")
        .put("transcript",current?transcript:"")
        .put("system_speech_explicitly_allowed",systemSpeechAllowed(this))
        .put("audio_timing",audioTrace.report(id,android.os.SystemClock.elapsedRealtime()));
      testReceiptJson=receipt.toString();
    }catch(Exception unavailable){testReceiptJson="{}";}
  }
  private volatile String recognizerBackend="none";
  private final ExecutorService voiceControlWorker=Executors.newSingleThreadExecutor();
  private volatile boolean speakOnly=false;
  private String lastPlaybackReceipt="{}";
  private volatile boolean ownerCommandMode=false;
  private volatile String lastVoiceDispatch="not_started";
  private static final long VOICE_WAKE_MAX_MS=150000L;
  private PowerManager.WakeLock speechWakeLock;
  private volatile String pendingOwnerSpeech="",pendingSpeechLocale="en-US",pendingSpeechRoute="";
  private final AtomicBoolean voiceRequestDispatching=new AtomicBoolean(false);
  private volatile long lastVoiceDispatchAt=0L;
  private volatile long lastChatForegroundRequestAt=0L;
  private volatile int ownerDispatchRetryCount=0;
  private Runnable ownerDispatchRetry;
  private static final int MAX_OWNER_DISPATCH_RETRIES=20;
  private BroadcastReceiver unlockedReceiver;
  static final String ALWAYS_ON_PREF="voice_always_on_enabled";
  private static final String OWNER_WAKE_PAUSED_PREF="owner_voice_wake_paused_v1";
  static boolean wakeRequested(Context context){
    return context.getSharedPreferences("voice_style",MODE_PRIVATE).getBoolean(ALWAYS_ON_PREF,false);
  }
  static boolean wakePaused(Context context){
    return wakeRequested(context)&&context.getSharedPreferences("voice_style",MODE_PRIVATE).getBoolean(OWNER_WAKE_PAUSED_PREF,false);
  }
  static boolean pauseWakeBeforeServiceStart(Context owner){
    return wakeRequested(owner)&&owner.getSharedPreferences("voice_style",MODE_PRIVATE).edit()
      .putBoolean(OWNER_WAKE_PAUSED_PREF,true).commit();
  }
  static final String MUSIC_SAFE_MIGRATION_PREF="voice_music_safe_migrated_v923";
  /**
   * Older builds silently enabled persistent listening on first activity resume.
   * Force that legacy default off exactly once; future explicit user choices persist.
   * No microphone permission or service startup is required for this migration.
   */
  static void migrateMusicSafePreferences(Context owner){
    SharedPreferences prefs=owner.getSharedPreferences("voice_style",Context.MODE_PRIVATE);
    if(!prefs.getBoolean(MUSIC_SAFE_MIGRATION_PREF,false)){
      prefs.edit().putBoolean(ALWAYS_ON_PREF,false)
        .putBoolean(MUSIC_SAFE_MIGRATION_PREF,true).apply();
    }
  }
  private volatile boolean ambientEnabled=false;
  // Session suspension is distinct from the owner's saved wake decision.
  private volatile boolean wakePermissionBlocked=false;
  private volatile boolean ambientCapture=false;
  private volatile boolean ambientAwaitingCommand=false;
  private volatile long lastWakePhraseAtMs=0L;
  private volatile boolean ownerStopping=false;
  private boolean audioRetired;
  private volatile boolean pendingRestored=false;
  private final VoiceNativeAssistant nativeAssistant=new VoiceNativeAssistant();
  private volatile String nativeDispatchClaim="";
  private String deferredComposerId="";
  private boolean nativeVoiceBusy(){return !nativeDispatchClaim.isEmpty();}
  private enum QuietSetting {
    OFF,ON,UNVERIFIED;
    String suppression(boolean began){
      return (began?"interrupted_quiet":"suppressed_quiet")+(this==UNVERIFIED?"_unverified":"");
    }
  }
  private SharedPreferences presenceSettings;
  private boolean quietObserverReady,nativeResponseReviewRequired;
  private QuietSetting quietForNativeReply=QuietSetting.OFF;
  private volatile String nativeResponseStatus="none";
  private String nativeReadbackId="",nativeReadbackStatus="none";
  private final SharedPreferences.OnSharedPreferenceChangeListener quietChange=(settings,key)->{
    if(key==null||"quiet".equals(key))suppressNativeReadbackIfNeeded();
  };
  static boolean nativeOwnerRoute(Context c){
    return !"chatgpt".equals(c.getSharedPreferences("voice_style",MODE_PRIVATE)
      .getString("owner_voice_route","native"));
  }
  private volatile boolean preferSystemRecognizer=false;
  private volatile int ambientErrors=0;
  private volatile int recognizedWakeCount=0;
  // The Android on-device engine may exist while the selected language pack
  // is absent. Request its own offline pack only following an owner voice
  // enable or manual voice request. This never enables network recognition.
  private SpeechRecognizer offlineDownload;
  private String offlineDownloadLocale="";
  private long lastOfflineDownloadRequest;
  private boolean offlineDownloadRequested;
  private void closeOfflineDownload(){
    SpeechRecognizer old=offlineDownload;offlineDownload=null;
    if(old!=null)try{old.destroy();}catch(RuntimeException ignored){}
  }
  private boolean offlineDownloadCurrent(SpeechRecognizer exact,String locale){
    return active==this&&!ownerStopping&&!audioPausedByOwner&&microphoneGranted()
      &&offlineDownload==exact&&locale.equals(VoiceLanguageSettings.locale(this));
  }
  private void offlineDownloadFinished(SpeechRecognizer exact,String locale,String message,long retry){
    if(offlineDownload!=exact)return;
    boolean current=offlineDownloadCurrent(exact,locale);
    closeOfflineDownload();
    if(!current)return;
    state("ambient_retry",message);
    if(ambientEnabled)scheduleAmbient(retry);
  }
  private boolean provisionOfflineLanguage(String locale){
    if(Build.VERSION.SDK_INT<33||active!=this||ownerStopping||audioPausedByOwner||!microphoneGranted())return false;
    long now=android.os.SystemClock.elapsedRealtime();
    if(offlineDownload!=null)return true;
    if(offlineDownloadRequested&&locale.equals(offlineDownloadLocale)&&now-lastOfflineDownloadRequest<300000L)return false;
    offlineDownloadRequested=true;offlineDownloadLocale=locale;lastOfflineDownloadRequest=now;
    try{
      SpeechRecognizer exact=SpeechRecognizer.createOnDeviceSpeechRecognizer(this);offlineDownload=exact;
      Intent request=new Intent(RecognizerIntent.ACTION_RECOGNIZE_SPEECH)
        .putExtra(RecognizerIntent.EXTRA_LANGUAGE_MODEL,RecognizerIntent.LANGUAGE_MODEL_FREE_FORM)
        .putExtra(RecognizerIntent.EXTRA_LANGUAGE,locale).putExtra(RecognizerIntent.EXTRA_PREFER_OFFLINE,true);
      state("offline_language_download","Preparing offline speech for "+locale+". No speech is sent to the cloud.");
      if(Build.VERSION.SDK_INT>=34){
        exact.triggerModelDownload(request,getMainExecutor(),new android.speech.ModelDownloadListener(){
          @Override public void onProgress(int percent){
            if(offlineDownloadCurrent(exact,locale))state("offline_language_download","Preparing offline speech · "+Math.max(0,Math.min(100,percent))+"%");
          }
          @Override public void onSuccess(){offlineDownloadFinished(exact,locale,"Offline speech downloaded. Checking wake listening…",500L);}
          @Override public void onScheduled(){offlineDownloadFinished(exact,locale,"Android scheduled the offline language download. Wake listening will retry.",30000L);}
          @Override public void onError(int reason){offlineDownloadFinished(exact,locale,"Android could not download offline speech ("+reason+").",30000L);}
        });
        ui.postDelayed(()->{if(offlineDownload==exact)offlineDownloadFinished(exact,locale,"Checking the pending offline language download.",30000L);},180000L);
      }else{
        exact.triggerModelDownload(request);
        offlineDownloadFinished(exact,locale,"Android requested the offline language download. Wake listening will retry.",30000L);
      }
      return true;
    }catch(RuntimeException unavailable){
      closeOfflineDownload();state("ambient_retry","Android could not start the offline language download.");return false;
    }
  }

  private Runnable ambientRetry;
  private PowerManager.WakeLock ambientWakeLock;
  private Runnable ambientWakeRefresh;
  private boolean microphoneGranted(){
    return checkSelfPermission(Manifest.permission.RECORD_AUDIO)==PackageManager.PERMISSION_GRANTED;
  }
  private void suspendWakeForPermission(){
    wakePermissionBlocked=true;ambientAwaitingCommand=false;
    if(ambientRetry!=null)ui.removeCallbacks(ambientRetry);
    ambientRetry=null;
    stopAmbientWake();
  }
  private synchronized void recognitionPermissionLost(){
    suspendWakeForPermission();
    String id=questionId;
    ambientCapture=false;clearDeadline();
    long retired=closeRecognizer(true);
    if(!ownsRecognitionSlot(id,retired))return;
    ownerCommandMode=false;
    state("permission_required","Android speech recognition requires microphone access");
  }
  private synchronized void updateAmbientWake(){
    if(!ambientEnabled||audioPausedByOwner||wakePermissionBlocked||active!=this||ownerStopping)return;
    if(!microphoneGranted()){
      // The refresh timer must never renew a CPU hold without permission.
      // Suspend wake only; an unrelated speaker turn or retained answer survives.
      if(listener!=null||ambientCapture)recognitionPermissionLost();
      else suspendWakeForPermission();
      return;
    }
    PowerManager pm=getSystemService(PowerManager.class);
    if(pm!=null){
      if(ambientWakeLock==null)
        ambientWakeLock=pm.newWakeLock(PowerManager.PARTIAL_WAKE_LOCK,"AsterionControl:AmbientVoice");
      if(!ambientWakeLock.isHeld())ambientWakeLock.acquire(180000L);
    }
    ambientWakeRefresh=()->{if(ambientEnabled&&!audioPausedByOwner&&active==this){
      releaseTimedWake(ambientWakeLock);
      updateAmbientWake();
    }};
    ui.postDelayed(ambientWakeRefresh,90000L);
  }
  private static void releaseTimedWake(PowerManager.WakeLock lock){
    if(lock==null)return;
    try{if(lock.isHeld())lock.release();}
    catch(RuntimeException expired){
      // A timed lock can expire between isHeld and release. Never abandon the
      // microphone, speaker or pending-request hold on a cleanup error.
      android.util.Log.w("AsterionVoice","Timed CPU wake release unavailable");
    }
  }
  private void stopAmbientWake(){
    if(ambientWakeRefresh!=null)ui.removeCallbacks(ambientWakeRefresh);
    ambientWakeRefresh=null;
    releaseTimedWake(ambientWakeLock);
  }
  private static final String RECOGNITION_STOP_UNCONFIRMED="Recognition stop was not confirmed by Android";
  // Keep one text-free, session-local receipt. Returning from a provider call
  // is observable; physical microphone release is not established by this API.
  private record RecognitionCleanup(long generation,String id,boolean cancelRequested,
      Boolean cancelReturned,Boolean destroyReturned){
    boolean unconfirmed(){
      return cancelRequested&&Boolean.FALSE.equals(cancelReturned)&&Boolean.FALSE.equals(destroyReturned);
    }
    JSONObject report()throws Exception{
      return new JSONObject().put("question_id",id).put("pending",destroyReturned==null)
        .put("cancel_requested",cancelRequested)
        .put("cancel_returned",cancelReturned==null?JSONObject.NULL:cancelReturned)
        .put("destroy_returned",destroyReturned==null?JSONObject.NULL:destroyReturned)
        .put("stop_unconfirmed",unconfirmed());
    }
  }
  private RecognitionCleanup recognizerCleanup;
  private boolean unconfirmedRecognitionStop(long generation){
    return recognizerCleanup!=null&&recognizerCleanup.generation()==generation&&recognizerCleanup.unconfirmed();
  }
  // Invalidate before posting cleanup. A delayed cleanup always closes the
  // captured recognizer, never whichever recognizer was installed later.
  private synchronized long closeRecognizer(boolean cancel){
    final SpeechRecognizer old=listener;
    listener=null;
    long generation=++recognitionGeneration;
    microphoneActive=false;
    if(old!=null){
      RecognitionCleanup pending=new RecognitionCleanup(generation,questionId,cancel,null,null);
      recognizerCleanup=pending;
      Runnable cleanup=()->{
        Boolean cancelled=null;
        if(cancel)try{old.cancel();cancelled=true;}catch(RuntimeException refused){cancelled=false;}
        boolean destroyed;
        try{old.destroy();destroyed=true;}catch(RuntimeException refused){destroyed=false;}
        synchronized(VoiceDialogueService.this){
          if(recognizerCleanup==pending)
            recognizerCleanup=new RecognitionCleanup(generation,pending.id(),cancel,cancelled,destroyed);
        }
      };
      if(Looper.myLooper()==Looper.getMainLooper())cleanup.run();
      else if(!ui.post(cleanup))
        recognizerCleanup=new RecognitionCleanup(generation,pending.id(),cancel,cancel?Boolean.FALSE:null,false);
    }
    return generation;
  }
  private boolean ownsRecognitionSlot(String id,long generation){
    return !ownerStopping&&VoiceReplyPolicy.currentExchange(active==this,id,questionId,
        generation,recognitionGeneration);
  }
  private boolean allowRecognitionSlot(String id,long generation){
    if(!ownsRecognitionSlot(id,generation))return false;
    if(microphoneGranted())return withinDeadline(id);
    recognitionPermissionLost();
    return false;
  }
  private boolean acceptRecognitionEvent(String id,long generation,SpeechRecognizer source){
    return listener==source&&allowRecognitionSlot(id,generation);
  }
  private synchronized void cancelAmbient(){
    // A bare wake belongs to uninterrupted wake listening only. A foreground
    // turn can take over between recognizers, when ambientCapture is false.
    // Ordinary wake retries use scheduleAmbient and keep the original window.
    ambientAwaitingCommand=false;lastWakePhraseAtMs=0L;
    if(ambientRetry!=null)ui.removeCallbacks(ambientRetry);
    ambientRetry=null;
    if(ambientCapture){
      ambientCapture=false;
      clearDeadline();
      closeRecognizer(true);
      microphoneActive=false;
      state("ready","");
    }
  }
  private boolean wakeMayStart(){
    return active==this&&!ownerStopping&&ambientEnabled&&!audioPausedByOwner&&!wakePermissionBlocked&&offlineDownload==null&&
      VoiceTransportPolicy.wakeMayStart(phase,consumed,ambientCapture||listener!=null||ownerCommandMode||
        startup.pending()!=null||!pendingOwnerSpeech.isEmpty()||
        nativeVoiceBusy()||voiceRequestDispatching.get()||PendingVoiceStore.requiresReview(this));
  }
  private synchronized void scheduleAmbient(long delayMs){
    if(ambientRetry!=null)ui.removeCallbacks(ambientRetry);
    ambientRetry=null;
    if(!ambientEnabled||audioPausedByOwner||wakePermissionBlocked||active!=this||ownerStopping)return;
    ambientRetry=new Runnable(){@Override public void run(){startAmbient(this);}};
    ui.postDelayed(ambientRetry,delayMs);
  }
  private synchronized void startAmbient(Runnable retry){
    if(ambientRetry!=retry)return;
    ambientRetry=null;
    if(!wakeMayStart())return;
    // A denied or unavailable wake attempt must not replace the previous
    // foreground test's terminal receipt or inherit its audio evidence.
    String id="ambient-"+UUID.randomUUID();
    resetAudioEvidence();
    questionId=id;question="";transcript="";consumed=true;
    if(!microphoneGranted()){recognitionPermissionLost();return;}
    RecognitionOptions options=recognitionOptions();
    if(!options.available()){
      state("ambient_retry",options.reason("No authorized speech recognizer. Install an offline pack or explicitly allow Android system speech."));
      scheduleAmbient(30000L);
      return;
    }
    ambientCapture=true;
    admitAudioTiming();
    scheduleDeadline(id,20000L);
    boolean offline=options.offline()&&(!preferSystemRecognizer||!options.standard());
    try{beginRecognition(VoiceLanguageSettings.locale(this),id,offline);}
    catch(Exception e){
      if(!withinDeadline(id))return;
      clearDeadline();ambientCapture=false;
      ambientErrors=Math.min(6,ambientErrors+1);
      state("ambient_retry","Recognition unavailable: "+e.getClass().getSimpleName());
      scheduleAmbient(Math.min(30000L,1000L*(1L<<Math.min(5,ambientErrors))));
    }
  }
  private void onAmbientTranscript(String heard,String admittedRoute){
    final long now=android.os.SystemClock.elapsedRealtime();
    VoiceWakeWords.Decision parsed=VoiceWakeWords.decide(
      heard,ambientAwaitingCommand,lastWakePhraseAtMs,now);
    ambientAwaitingCommand=parsed.awaitingCommand;
    if(parsed.heardWake){
      recognizedWakeCount++;
      if(parsed.awaitingCommand){
        lastWakePhraseAtMs=now;
        state("wake_detected","Asterion heard. Listening for the request.");
      }
    }
    if(VoiceReplyPolicy.hasSpeechText(parsed.command)){
      retainOwnerSpeech(parsed.command,admittedRoute,"recognized_ambient_wake");
    }else if(ambientEnabled){
      state("ambient_ready","");
      scheduleAmbient(300L);
    }
  }
  private void retainOwnerSpeech(String spoken,String route,String observed){
    String language=listeningLocale;
    ownerDispatchRetryCount=0;
    try{
      synchronized(PendingVoiceStore.class){
        if(ownerStopping||active!=this)return;
        PendingVoiceStore.save(this,spoken,language,route);
      }
    }
    catch(Exception failure){
      lastVoiceDispatch="recognized_not_persisted";
      state("failed","Voice command was not submitted. Review any retained request or record again.");
      return;
    }
    deferredComposerId="";
    pendingSpeechLocale=language;pendingSpeechRoute=route;
    pendingOwnerSpeech=spoken;lastVoiceDispatch=observed;
    onChatWindowVisible();
  }
  static void ensureOwnerRequestedAlwaysOn(Context owner){
    if(owner.checkSelfPermission(Manifest.permission.RECORD_AUDIO)!=PackageManager.PERMISSION_GRANTED)
      return;
    if(active!=null)return;
    if(!wakeRequested(owner)||wakePaused(owner))return;
    try{owner.startForegroundService(new Intent(owner,VoiceDialogueService.class));}
    catch(RuntimeException e){android.util.Log.w("AsterionVoice","Foreground microphone start denied",e);}
  }
  private void keepCpuForExchange() {
    PowerManager pm=(PowerManager)getSystemService(POWER_SERVICE);
    if(pm==null)throw new IllegalStateException("Power manager unavailable");
    if(speechWakeLock==null)
      speechWakeLock=pm.newWakeLock(PowerManager.PARTIAL_WAKE_LOCK,"AsterionControl:VoiceExchange");
    if(!speechWakeLock.isHeld())speechWakeLock.acquire(VOICE_WAKE_MAX_MS);
  }
  private void releaseCpuForExchange(){
    releaseTimedWake(speechWakeLock);
  }
  private synchronized void localVoiceTest(String id){
    if(active!=this||ownerStopping||!testOpen||id.isEmpty()||!id.equals(testRequestId))return;
    try{
      if(!VoiceTransportPolicy.canInterrupt(!pendingOwnerSpeech.isEmpty(),voiceRequestDispatching.get(),
          nativeVoiceBusy(),PendingVoiceStore.requiresReview(this))||ownerCommandMode||
          (!ambientCapture&&("speaking".equals(phase)||"processing".equals(phase)||"listening".equals(phase)||"fallback".equals(phase)))||
          ("answered".equals(phase)&&!consumed)){
        testReceipt(id,"rejected","Finish or review the active voice exchange first.");
        return;
      }
      cancelAmbient();
      String locale=VoiceLanguageSettings.locale(this);
      String prompt=VoiceReplyPolicy.testPrompt(locale);
      if(prompt.isEmpty())throw new IllegalStateException("Use an explicit test question in the selected language.");
      // Even without an installed offline speech pack, TEST must exercise the
      // speaker and then report the *specific* missing microphone prerequisite.
      if(recognitionOptions().available()){
        admitQuestion(prompt,locale,id);
      }else{
        resetAudioEvidence();
        question=prompt;questionId=id;transcript="";consumed=true;listeningLocale=locale;
        admitAudioTiming();
        state("speaking","");
        scheduleDeadline(id,SPEAKER_TIMEOUT_MS);
        speakNow(prompt,locale,id);
      }
    }catch(Exception e){
      String reason="Speaker test failed: "+e.getClass().getSimpleName()+(e.getMessage()==null?"":": "+e.getMessage());
      if(id.equals(questionId))state("failed",reason);
      else testReceipt(id,"failed",reason);
    }
  }
  private Runnable deadline;
  private long deadlineElapsedMs;
  private synchronized void clearDeadline(){
    if(deadline!=null){ui.removeCallbacks(deadline);deadline=null;}
    deadlineElapsedMs=0L;
  }
  private synchronized void scheduleDeadline(String id,long delay){
    clearDeadline();
    deadlineElapsedMs=android.os.SystemClock.elapsedRealtime()+delay;
    deadline=new Runnable(){@Override public void run(){expireTurn(id,this);}};
    ui.postDelayed(deadline,delay);
  }
  // Handler delivery can lag elapsed time (sleep, a busy main loop, provider
  // setup). A delayed timeout runnable must not extend consent to a later turn.
  private synchronized boolean withinDeadline(String id){
    if(deadline==null||active!=this||ownerStopping||!id.equals(questionId))return false;
    if(android.os.SystemClock.elapsedRealtime()<deadlineElapsedMs)return true;
    expireTurn(id,deadline);
    return false;
  }
  private synchronized void expireTurn(String id,Runnable expired){
    if(deadline!=expired||active!=this||ownerStopping||!id.equals(questionId))return;
    clearDeadline();
    if("answered".equals(phase)||"acknowledged".equals(phase))return;
    if((listener!=null||ambientCapture)&&!microphoneGranted()){recognitionPermissionLost();return;}
    long retired=closeRecognizer(true);
    if(!ownsRecognitionSlot(id,retired))return;
    if(ambientCapture&&ambientEnabled){
      ambientCapture=false;
      ambientErrors=Math.min(6,ambientErrors+1);
      state("ambient_retry",unconfirmedRecognitionStop(retired)
          ?"Recognition session timed out; "+RECOGNITION_STOP_UNCONFIRMED:"Recognition session timed out");
      scheduleAmbient(Math.min(20000L,1000L*(1L<<Math.min(4,ambientErrors))));
    }else{
      String problem=unconfirmedRecognitionStop(retired)
          ?"Speech exchange timed out; "+RECOGNITION_STOP_UNCONFIRMED:"Speech exchange timed out";
      if("speaking".equals(phase)){
        // Preserve the receipt owner before releasing the automatic readback ID.
        boolean explicit=explicitSpeakerTurn();
        audioTrace.finish(questionId,android.os.SystemClock.elapsedRealtime(),false);
        boolean stopped=stopPlayback("timed_out");
        if(!stopped)problem+="; "+STOP_UNCONFIRMED;
        if(explicit)finishExplicitPlayback("timed_out",
            stopped?"Speaker deadline elapsed":"Speaker deadline elapsed; "+STOP_UNCONFIRMED);
      }
      ownerCommandMode=false;speakOnly=false;
      state("failed",problem);
    }
  }
  private static final String STOP_UNCONFIRMED="Speaker stop was not confirmed by Android";
  private boolean stopPlayback(String readbackResult){
    // Retire callbacks first. Only an outstanding utterance handed to Android
    // needs a stop acknowledgement, not a local queue or completed prompt.
    boolean submitted="speaking".equals(phase)&&speakerPlaybackSubmitted&&!speakerPlaybackCompleted;
    boolean automatic=!nativeReadbackId.isEmpty()&&nativeReadbackId.equals(questionId);
    finishNativeReadback(readbackResult);
    playback.invalidate();
    boolean accepted;
    try{accepted=speaker!=null&&speaker.stop()==TextToSpeech.SUCCESS;}
    catch(RuntimeException unavailable){accepted=false;}
    if(!accepted&&submitted&&automatic)nativeReadbackStatus="stop_unconfirmed";
    return accepted||!submitted;
  }
  private void acquireAudioFocus() {
    // Never request audio focus: preserve music/media playback during voice control.
    exclusiveSpeechAudio=false;
    speechAudioRequest=null;
  }
  private void releaseAudioFocus(){
    if(!exclusiveSpeechAudio)return;
    exclusiveSpeechAudio=false;
    if(speechAudioManager!=null&&speechAudioRequest!=null)
      speechAudioManager.abandonAudioFocusRequest(speechAudioRequest);
    speechAudioRequest=null;
  }
  private synchronized void state(String value,String message){
    if("answered".equals(value)||"failed".equals(value)||"ready".equals(value)||
        "permission_required".equals(value)||"ambient_ready".equals(value)||"ambient_retry".equals(value))
      audioTrace.finish(questionId,android.os.SystemClock.elapsedRealtime(),false);
    phase=value;error=message;updatedAt=System.currentTimeMillis();
    if(testOpen&&questionId.equals(testRequestId))testReceipt(questionId,value,message);
    if("answered".equals(value)||"failed".equals(value)||"acknowledged".equals(value)
        ||"ready".equals(value)||"delivered".equals(value)
        ||"awaiting_device".equals(value)||"ambient_ready".equals(value)||"permission_required".equals(value)) {
      releaseAudioFocus();
      releaseCpuForExchange();
    }
    if(("ready".equals(value)||"failed".equals(value)||"acknowledged".equals(value)||
        ("answered".equals(value)&&consumed))&&wakeMayStart())scheduleAmbient(800L);
  }
  @Override public void onCreate(){
    SharedPreferences saved=getSharedPreferences(VOICE_PREFS,MODE_PRIVATE);
    naturalRate=Math.max(0.85f,Math.min(1.15f,saved.getFloat("rate",0.96f)));
    naturalPitch=Math.max(0.90f,Math.min(1.10f,saved.getFloat("pitch",1.00f)));
    super.onCreate();
    try{
      presenceSettings=getSharedPreferences(ElysiumOverlayService.PREFERENCES,MODE_PRIVATE);
      presenceSettings.registerOnSharedPreferenceChangeListener(quietChange);
      quietObserverReady=true;
    }catch(RuntimeException unavailable){
      // A one-time read cannot protect a reply from later Quiet changes.
      quietObserverReady=false;
    }
    pendingOwnerSpeech=PendingVoiceStore.restore(this);
    pendingRestored=!pendingOwnerSpeech.isEmpty();
    if(pendingRestored){
      pendingSpeechLocale=PendingVoiceStore.restoreLocale(this);
      pendingSpeechRoute=PendingVoiceStore.restoreRoute(this);
      lastVoiceDispatch="restored_pending_voice";
    }else if(PendingVoiceStore.requiresReview(this)){
      lastVoiceDispatch="pending_voice_requires_review";
      state("failed","Retained voice record requires review. It will not be sent automatically.");
    }
    unlockedReceiver=new BroadcastReceiver(){
      @Override public void onReceive(Context context,Intent intent){
        if(active==VoiceDialogueService.this)onChatWindowVisible();
      }
    };
    IntentFilter resume=new IntentFilter();
    resume.addAction(Intent.ACTION_USER_PRESENT);
    resume.addAction(Intent.ACTION_SCREEN_ON);
    if(Build.VERSION.SDK_INT>=33)registerReceiver(unlockedReceiver,resume,Context.RECEIVER_NOT_EXPORTED);
    else registerReceiver(unlockedReceiver,resume);
    // TTS may callback before construction returns or fail to callback.
    // Always deliver to the main looper after the engine reference is installed.
    try{speaker=new TextToSpeech(this,status->ui.post(()->speakerInitialized(status==TextToSpeech.SUCCESS)));}
    catch(RuntimeException unavailable){ui.post(()->speakerInitialized(false));}
  }
  private synchronized void speakerInitialized(boolean ready){
    if(ownerStopping||speakerInitializationFinished)return;
    speakerReady=ready&&speaker!=null;speakerInitializationFinished=true;
    if("stopped".equals(phase)||"initializing".equals(phase))
      state(speakerReady?"ready":"unavailable",speakerReady?"":"Android text-to-speech engine unavailable");
    completeVoiceStartup(startup.pending());
    if(wakeMayStart())scheduleAmbient(500L);
  }
  private synchronized void completeVoiceStartup(VoiceTransportPolicy.Startup.Attempt exact){
    if(active!=this||ownerStopping)return;
    VoiceTransportPolicy.Startup.Outcome outcome=startup.finish(exact,speakerInitializationFinished,speakerReady,
      android.os.SystemClock.elapsedRealtime());
    if(outcome==VoiceTransportPolicy.Startup.Outcome.STALE||outcome==VoiceTransportPolicy.Startup.Outcome.WAIT)return;
    if(startupDeadline!=null)ui.removeCallbacks(startupDeadline);
    startupDeadline=null;
    if(exact.kind()==VoiceTransportPolicy.Startup.Kind.TALK)
      startPendingOwnerTalk(outcome==VoiceTransportPolicy.Startup.Outcome.MICROPHONE_ONLY);
    else if(outcome==VoiceTransportPolicy.Startup.Outcome.SPEAKER_FAILED){
      testReceipt(exact.testId(),"failed",speakerInitializationFinished&&!speakerReady
        ?"Android text-to-speech engine unavailable":"Android text-to-speech initialization timed out; no audio was started");
    }else localVoiceTest(exact.testId());
    if(wakeMayStart())scheduleAmbient(500L);
  }
  private synchronized void enqueueVoiceStartup(VoiceTransportPolicy.Startup.Kind kind,String id){
    long now=android.os.SystemClock.elapsedRealtime();
    VoiceTransportPolicy.Startup.Attempt attempt=startup.admit(kind,id,now);
    if(attempt==null){
      if(kind==VoiceTransportPolicy.Startup.Kind.TEST)
        testReceipt(id,"rejected","Another voice request is starting. Finish it before starting a speaker test.");
      return;
    }
    startupDeadline=()->completeVoiceStartup(attempt);
    ui.postDelayed(startupDeadline,attempt.deadlineMs()-now);
    completeVoiceStartup(attempt);
  }
  private synchronized VoiceTransportPolicy.Startup.Attempt cancelVoiceStartup(){
    if(startupDeadline!=null)ui.removeCallbacks(startupDeadline);
    startupDeadline=null;
    return startup.cancel();
  }
  private Notification notification(){
    NotificationManager manager=getSystemService(NotificationManager.class);
    manager.createNotificationChannel(new NotificationChannel("asterion_voice",
      "Asterion voice questions",NotificationManager.IMPORTANCE_LOW));
    Intent stop=new Intent(this,VoiceDialogueService.class).setAction("STOP");
    PendingIntent action=PendingIntent.getService(this,2107,stop,
      PendingIntent.FLAG_IMMUTABLE|PendingIntent.FLAG_UPDATE_CURRENT);
    Intent talk=new Intent(this,VoiceDialogueService.class).setAction("TALK");
    PendingIntent talkAction=PendingIntent.getService(this,2108,talk,
      PendingIntent.FLAG_IMMUTABLE|PendingIntent.FLAG_UPDATE_CURRENT);
    return new Notification.Builder(this,"asterion_voice")
      .setSmallIcon(android.R.drawable.ic_btn_speak_now)
      .setContentTitle("Asterion voice control")
      .setContentText(pendingOwnerSpeech.isEmpty()
        ?(wakePauseSaveUnconfirmed?"Wake paused for this session; change not saved":
          wakePaused(this)?"Wake listening paused; use Talk for one request":"Ready for voice questions while other apps are open")
        :(nativeOwnerRoute(this)?"Voice command waiting for native assistant":"Voice command recognized. Open ChatGPT after unlocking to send."))
      .setVisibility(Notification.VISIBILITY_PUBLIC)
      .addAction(android.R.drawable.ic_btn_speak_now,"Talk to Asterion",talkAction)
      .addAction(android.R.drawable.ic_menu_close_clear_cancel,"Stop",action)
      .setOngoing(true).build();
  }
  @Override public int onStartCommand(Intent intent,int flags,int startId){
    // Owner Stop must not depend on reading startup or migration settings.
    if(intent!=null&&"STOP".equals(intent.getAction())){
      try{
        if(!prepareOwnerStop(this,this))
          android.util.Log.w("AsterionVoice","Stop requested; wake preference or review hold could not be saved");
      }finally{stopSelf();}
      return START_NOT_STICKY;
    }
    migrateMusicSafePreferences(this);
    if(intent==null && !getSharedPreferences("voice_style",MODE_PRIVATE)
        .getBoolean(ALWAYS_ON_PREF,false)){
      stopSelf();return START_NOT_STICKY;
    }
    if(ownerStopping){stopSelf();return START_NOT_STICKY;}
    if(!microphoneGranted()){
      requestAudioStop();stopSelf();return START_NOT_STICKY;
    }
    // A one-shot TALK or TEST is not consent to rearm suspended wake.
    startForeground(NOTIFICATION_ID,notification(),
      ServiceInfo.FOREGROUND_SERVICE_TYPE_MICROPHONE);
    active=this;
    if(pendingRestored)ui.postDelayed(this::onChatWindowVisible,600L);
    ambientEnabled=wakeRequested(this);
    audioPausedByOwner=wakePauseSaveUnconfirmed||wakePaused(this);
    if(ambientEnabled&&!audioPausedByOwner){
      if(ambientWakeRefresh==null)updateAmbientWake();
      // Wake recognition needs the microphone, NOT a working TTS engine.
      // Previously a missing/unavailable speaker silently disabled hotword.
      scheduleAmbient(400L);
    }
    if(intent!=null&&"TALK".equals(intent.getAction())){
      enqueueVoiceStartup(VoiceTransportPolicy.Startup.Kind.TALK,"");
    }else if(intent!=null&&"TEST".equals(intent.getAction())){
      String requested=intent.getStringExtra("test_id");
      if(requested==null||!requested.matches(PHONE_TEST_ID))requested="selftest-"+UUID.randomUUID();
      synchronized(this){
        if(!requested.equals(testRequestId)){
          VoiceTransportPolicy.Startup.Attempt pending=startup.pending();
          // A pending Talk is not an in-progress TEST, even when both IDs
          // are still empty. Its busy rejection must reach the test monitor.
          if(!testOpen&&(pending==null||pending.kind()!=VoiceTransportPolicy.Startup.Kind.TEST)){
            testRequestId=requested;testOpen=true;testReceipt(requested,"initializing","");
            enqueueVoiceStartup(VoiceTransportPolicy.Startup.Kind.TEST,requested);
          }
        }
      }
    }else if(!speakerInitializationFinished&&"stopped".equals(phase))state("initializing","");
    // A one-shot foreground request is not a request for Android to recreate
    // the voice service after interruption. Persistent wake remains opt-in.
    return ambientEnabled?START_STICKY:START_NOT_STICKY;
  }
  private synchronized void startPendingOwnerTalk(boolean microphoneOnly){
    if(active!=this||ownerStopping)return;
    // Reject a repeated notification tap without changing the state of the
    // microphone, speaker, outstanding answer or already admitted request.
    if(!ambientCapture&&!VoiceTransportPolicy.wakeMayStart(phase,consumed,
        listener!=null||ownerCommandMode||nativeVoiceBusy()||voiceRequestDispatching.get()||
        !pendingOwnerSpeech.isEmpty()||PendingVoiceStore.requiresReview(this)))return;
    try{beginOwnerVoiceControl(VoiceLanguageSettings.locale(this),microphoneOnly);}
    catch(Exception e){state("failed","Voice start failed: "+e.getMessage());}
  }
  // Owner-only native API, with Android microphone consent and foreground rules.
  static JSONObject enableFromOwnerApi(Context owner)throws Exception{
    migrateMusicSafePreferences(owner);
    if(owner.checkSelfPermission(Manifest.permission.RECORD_AUDIO)!=PackageManager.PERMISSION_GRANTED)
      throw new IllegalStateException("Android microphone permission is required");
    if(MainActivity.foregroundActivity()==null)
      throw new IllegalStateException("Open Asterion Control on phone before enabling voice in the foreground");
    VoiceDialogueService previous=active;
    if(previous!=null&&previous.ownerStopping)
      throw new IllegalStateException("Wait for the previous voice session to stop.");
    // Previously the UI only started the service; ALWAYS_ON_PREF stayed false,
    // so the advertised hotword was never actually armed.
    if(!owner.getSharedPreferences("voice_style",MODE_PRIVATE).edit()
         .putBoolean(ALWAYS_ON_PREF,true).remove(OWNER_WAKE_PAUSED_PREF).commit())
      throw new IllegalStateException("Wake preference not persisted");
    VoiceDialogueService running=active;
    if(running!=null){
      running.enableAmbientFromOwner();
      return running.report().put("already_listening",running.ambientCapture&&running.microphoneActive);
    }
    owner.startForegroundService(new Intent(owner,VoiceDialogueService.class));
    return new JSONObject().put("ok",true).put("start_requested",true)
      .put("wake_word","asterion").put("phase","initializing");
  }
  private synchronized void enableAmbientFromOwner(){
    if(active!=this||ownerStopping)return;
    wakePermissionBlocked=false;
    wakePauseSaveUnconfirmed=false; // enableFromOwnerApi already committed the explicit enable
    if(offlineDownload==null)offlineDownloadRequested=false;
    ambientEnabled=wakeRequested(this);
    audioPausedByOwner=wakePaused(this);
    if(ambientWakeRefresh==null)updateAmbientWake();
    if(wakeMayStart()){
      state("ambient_starting","Listening for Asterion");
      scheduleAmbient(250L);
    }
  }
  // Stop is a cancellation boundary now, not at some future onDestroy.
  // Android callbacks queued before the owner stopped must never start
  // another speaker/recognizer or retain a late recognition result.
  private void requestAudioStop(){
    ownerStopping=true;
    // Worker-thread Stop is effective now, not when main-thread cleanup runs.
    audioTrace.finish(questionId,android.os.SystemClock.elapsedRealtime(),true);
    if(Looper.myLooper()==Looper.getMainLooper())retireAudio();
    else ui.post(this::retireAudio);
  }
  private synchronized void retireAudio(){
    if(audioRetired)return;
    audioRetired=true;closeOfflineDownload();
    boolean explicit=explicitSpeakerTurn();
    VoiceTransportPolicy.Startup.Attempt pending=cancelVoiceStartup();
    ambientEnabled=false;ambientCapture=false;ambientAwaitingCommand=false;
    cancelAmbient();clearDeadline();
    long retired=closeRecognizer(true);
    boolean stopped=stopPlayback("interrupted");
    stopAmbientWake();
    String failure=unconfirmedRecognitionStop(retired)?RECOGNITION_STOP_UNCONFIRMED:stopped?"":STOP_UNCONFIRMED;
    if(!failure.isEmpty())error=failure;
    if(explicit)finishExplicitPlayback(stopped?"interrupted":"stop_unconfirmed",
        stopped?"Voice session stopped":STOP_UNCONFIRMED);
    if(pending!=null&&pending.kind()==VoiceTransportPolicy.Startup.Kind.TEST)
      testReceipt(pending.testId(),"interrupted","Voice session stopped during test startup");
    else if(!testRequestId.isEmpty()&&questionId.equals(testRequestId)&&
        ("speaking".equals(phase)||"listening".equals(phase)||"processing".equals(phase)||"fallback".equals(phase)))
      testReceipt(questionId,"interrupted",failure.isEmpty()?"Voice session stopped before the test completed":failure);
    ownerCommandMode=false;speakOnly=false;
    releaseAudioFocus();releaseCpuForExchange();
  }
  private static boolean prepareOwnerStop(Context owner,VoiceDialogueService running){
    if(running!=null)running.requestAudioStop();
    // Independent writes: failure to hold a retained request must not
    // prevent disabling wake, or vice versa. Never clear a record on Stop.
    boolean held,saved;
    try{held=PendingVoiceStore.holdForOwnerStop(owner);}
    catch(RuntimeException unavailable){held=false;}
    try{
      saved=owner.getSharedPreferences("voice_style",MODE_PRIVATE).edit()
        .putBoolean(ALWAYS_ON_PREF,false).remove(OWNER_WAKE_PAUSED_PREF).commit();
    }catch(RuntimeException unavailable){saved=false;}
    return held&&saved;
  }
  static JSONObject stopFromOwnerApi(Context owner)throws Exception{
    VoiceDialogueService running=active;
    boolean saved,stopRequested;
    try{saved=prepareOwnerStop(owner,running);}
    finally{stopRequested=owner.stopService(new Intent(owner,VoiceDialogueService.class));}
    Object review;
    try{review=PendingVoiceStore.requiresReview(owner);}
    catch(RuntimeException unavailable){review=JSONObject.NULL;}
    return new JSONObject().put("ok",saved).put("stop_requested",stopRequested||running==null)
      .put("was_running",running!=null).put("stop_preferences_saved",saved)
      .put("retained_voice_requires_review",review);
  }
  synchronized JSONObject ask(String text,String locale)throws Exception {
    return ask(text,locale,"");
  }
  synchronized JSONObject ask(String text,String locale,String requestId)throws Exception {
    // Reject the exact phone namespace before retries, wake cancellation or
    // any audio work. Only localVoiceTest may admit one of these IDs.
    if(requestId!=null&&requestId.matches(PHONE_TEST_ID))
      throw new IllegalArgumentException("Question identifier reserved for a phone voice test");
    return admitQuestion(text,locale,requestId);
  }
  private JSONObject admitQuestion(String text,String locale,String requestId)throws Exception {
    if(active!=this||ownerStopping)throw new IllegalStateException("Enable voice questions from the phone first");
    if(startup.pending()!=null)throw new IllegalStateException("Wait for the foreground audio request to start");
    if(!speakerReady)throw new IllegalStateException("Android speaker not ready");
    if(text==null||text.length()>700||!VoiceReplyPolicy.hasSpeechText(text))
      throw new IllegalArgumentException("Question must contain 1-700 characters");
    final String languageTag=VoiceReplyPolicy.canonicalLocale(locale);
    if(requestId!=null&&!requestId.isEmpty()&&
       !requestId.matches("[A-Za-z0-9_.-]{3,100}"))
      throw new IllegalArgumentException("Invalid voice question identifier");
    if(requestId!=null&&!requestId.isEmpty()&&requestId.equals(questionId)){
      if(!text.equals(question)||!languageTag.equals(listeningLocale))throw new IllegalStateException("Question ID was already used");
      return report();  // Safe retry: never speak a question twice.
    }
    if(!pendingOwnerSpeech.isEmpty()||nativeVoiceBusy()||voiceRequestDispatching.get()||PendingVoiceStore.requiresReview(this))
      throw new IllegalStateException("Review or finish the admitted voice request first");
    if(ambientCapture)cancelAmbient();
    if("fallback".equals(phase)||"speaking".equals(phase)||"listening".equals(phase)||"processing".equals(phase))
      throw new IllegalStateException("Another voice exchange is active");
    if("answered".equals(phase)&&!consumed)
      throw new IllegalStateException("Previous voice answer has not been acknowledged");
    RecognitionOptions options=recognitionOptions();
    if(!options.available())
      throw new IllegalStateException(options.reason("No authorized speech recognizer; check offline pack or system speech consent"));
    if(checkSelfPermission(Manifest.permission.RECORD_AUDIO)!=PackageManager.PERMISSION_GRANTED)
      throw new IllegalStateException("Android microphone consent is missing");
    cancelAmbient();
    acquireAudioFocus(); // Preserve music; do not request exclusive audio focus.
    try{keepCpuForExchange();}catch(Exception e){releaseAudioFocus();throw e;}
    speakOnly=false;
    question=text;transcript="";consumed=false;
    resetAudioEvidence();
    questionId=requestId==null||requestId.isEmpty()?UUID.randomUUID().toString():requestId;
    listeningLocale=languageTag;
    admitAudioTiming();
    state("speaking","");
    final String id=questionId;
    queuePlayback(text,languageTag,id);
    return new JSONObject().put("ok",true).put("question_id",id).put("phase","speaking");
  }
  synchronized JSONObject acknowledge(String id)throws Exception {
    if(id==null||!id.equals(questionId)||!"answered".equals(phase)||consumed)
      throw new IllegalStateException("No completed voice answer with this question ID");
    consumed=true;
    transcript="";question="";
    state("acknowledged","");
    if(ambientEnabled)scheduleAmbient(600L);
    return new JSONObject().put("ok",true).put("question_id",id)
      .put("phase","acknowledged");
  }
  private static final String VOICE_PREFS="voice_style";
  // Snapshot provider data, not a mutable Voice object. A later selection
  // with the same locale need not use the same voice or transport.
  private record VoiceSelection(String name,int quality,boolean network,boolean allowed){
    boolean stillMatches(VoiceSelection first){
      return allowed&&first.allowed&&name.equals(first.name)&&network==first.network;
    }
  }
  private VoiceSelection selectedVoice(Locale language){
    Voice applied=speaker.getVoice();
    if(applied==null)return new VoiceSelection("system_default",-1,false,false);
    String name=applied.getName();
    Locale locale=applied.getLocale();
    boolean network=applied.isNetworkConnectionRequired();
    Set<String> features=applied.getFeatures();
    boolean allowed=VoiceTransportPolicy.hasVoiceId(name)&&locale!=null&&VoiceTransportPolicy.voiceAllowed(
        language.toLanguageTag(),locale.toLanguageTag(),network,
        features!=null&&features.contains(TextToSpeech.Engine.KEY_FEATURE_NOT_INSTALLED),
        systemSpeechAllowed(this));
    return new VoiceSelection(name==null?"system_default":name,applied.getQuality(),network,allowed);
  }
  /** Default to an installed, high-quality OFFLINE voice for the requested accent.
   * Never substitute another country/accent silently or require network audio. */
  private VoiceSelection applyNaturalVoice(Locale language){
    try{
      Set<Voice> installed=speaker.getVoices();
      Voice best=null;
      if(installed!=null)for(Voice candidate:installed){
        if(candidate==null||candidate.isNetworkConnectionRequired() ||
            candidate.getLocale()==null ||
            !candidate.getLocale().toLanguageTag().equalsIgnoreCase(language.toLanguageTag()))continue;
        if(!VoiceTransportPolicy.hasVoiceId(candidate.getName()))continue;
        if(candidate.getFeatures()!=null &&
            candidate.getFeatures().contains(TextToSpeech.Engine.KEY_FEATURE_NOT_INSTALLED))continue;
        if(best==null||candidate.getQuality()>best.getQuality())best=candidate;
      }
      if(best!=null)speaker.setVoice(best);
    }catch(Exception ignored){/* Retain Android's selected locale voice. */}
    return selectedVoice(language);
  }
  private String applySavedStyle(){
    // A provider can reject a setter by status instead of throwing. Never
    // queue a mixture of the previous turn's style and this saved pair.
    if(speaker.setSpeechRate(naturalRate)!=TextToSpeech.SUCCESS)return "Android rejected the saved speech rate";
    if(speaker.setPitch(naturalPitch)!=TextToSpeech.SUCCESS)return "Android rejected the saved speech pitch";
    return null;
  }
  // Android JSON widens a float to double. Preserve the float's decimal
  // form so that even 0.90f and 1.10f survive our strict input bounds on replay.
  private static double reportedStyle(float value){
    return Double.parseDouble(Float.toString(value));
  }
  synchronized JSONObject voiceSettings()throws Exception{
    return voiceSettingsSnapshot(naturalRate,naturalPitch);
  }
  private JSONObject voiceSettingsSnapshot(float rate,float pitch)throws Exception{
    return new JSONObject().put("ok",true).put("rate",reportedStyle(rate))
      .put("pitch",reportedStyle(pitch)).put("voice",chosenVoice)
      .put("voice_quality",chosenVoiceQuality)
      .put("locale",listeningLocale)
      .put("owner_locale",VoiceLanguageSettings.locale(this))
      .put("offline_voice_preferred",true)
      .put("system_speech_explicitly_allowed",systemSpeechAllowed(this));
  }
  synchronized JSONObject configureVoiceSettings(JSONObject input)throws Exception{
    if(input==null)throw new IllegalArgumentException("Missing voice preferences");
    // The configuration API requires the pair. Defaults belong to first use,
    // not to incomplete requests that would silently reset a saved preference.
    Object rate=input.opt("rate"),pitch=input.opt("pitch");
    if(!(rate instanceof Number)||!(pitch instanceof Number))
      throw new IllegalArgumentException("Rate and pitch must both be numbers");
    double r=((Number)rate).doubleValue(),p=((Number)pitch).doubleValue();
    if(!Double.isFinite(r)||r<0.85||r>1.15||!Double.isFinite(p)||p<0.90||p>1.10)
      throw new IllegalArgumentException("Rate must be 0.85–1.15 and pitch 0.90–1.10");
    // A caller can still hold this service after Stop, and a pending Talk or
    // Test owns its exchange before Android finishes speaker initialization.
    if(active!=this||ownerStopping)throw new IllegalStateException("Enable voice session first");
    if(startup.pending()!=null||"speaking".equals(phase)||"listening".equals(phase)||"processing".equals(phase))
      throw new IllegalStateException("Finish current spoken exchange before changing voice");
    float nextRate=(float)r,nextPitch=(float)p;
    JSONObject reply;
    try{
      // Finish fallible receipt reads before editing. A rejected request must
      // not quietly restyle the next utterance or expose storage diagnostics.
      reply=voiceSettingsSnapshot(nextRate,nextPitch);
      getSharedPreferences(VOICE_PREFS,MODE_PRIVATE).edit()
        .putFloat("rate",nextRate).putFloat("pitch",nextPitch).apply();
    }catch(RuntimeException unavailable){
      throw new IllegalStateException("Voice settings update could not be confirmed");
    }
    // Publish only after in-memory acceptance. apply() is not disk proof;
    // applySavedStyle still configures the engine only at playback.
    naturalRate=nextRate;naturalPitch=nextPitch;
    return reply;
  }
  /** New exchange only; preserve its own playback proof while listening or
   * falling back. A prior locale or engine must not qualify this exchange. */
  private void resetAudioEvidence(){
    speakerPlaybackSubmitted=false;speakerPlaybackStarted=false;speakerPlaybackCompleted=false;
    appliedVoiceConfirmed=false;appliedVoiceNeedsNetwork=false;
    chosenVoice="system_default";chosenVoiceQuality=-1;
    localeRecognitionObserved=false;recognizerBackend="none";
  }
  private boolean explicitSpeakerTurn(){
    return speakOnly&&"speaking".equals(phase)&&!questionId.isEmpty()&&!questionId.equals(nativeReadbackId);
  }
  private JSONObject playbackReceipt(String result,String problem)throws Exception{
    return new JSONObject().put("speech_id",questionId).put("phase",result)
        .put("locale",listeningLocale).put("error",problem)
        .put("speaker_started",speakerPlaybackStarted).put("speaker_finished",speakerPlaybackCompleted)
        .put("audio_timing",audioTrace.report(questionId,android.os.SystemClock.elapsedRealtime()));
  }
  // One bounded, text-free receipt. Capture before the active turn changes;
  // wake, tests and automatic readback have separate evidence and cannot erase it.
  private void finishExplicitPlayback(String result,String problem){
    if(!explicitSpeakerTurn())return;
    audioTrace.finish(questionId,android.os.SystemClock.elapsedRealtime(),false);
    try{lastPlaybackReceipt=playbackReceipt(result,problem).toString();}
    catch(Exception unavailable){lastPlaybackReceipt="{}";}
  }
  private void queuePlayback(String text,String locale,String id){
    String token=playback.admit();
    scheduleDeadline(id,SPEAKER_TIMEOUT_MS);
    ui.post(()->speakAdmitted(text,locale,id,token));
  }
  private void speakNow(String text,String locale,String id){
    // Local speaker self-test is already on the main thread.
    speakAdmitted(text,locale,id,playback.admit());
  }
  private boolean currentPlayback(String id,String token){
    if(!"speaking".equals(phase)||!playback.current(token)||!withinDeadline(id))return false;
    // The preference may have changed before its main-thread observer runs.
    if(id.equals(nativeReadbackId)&&suppressNativeReadbackIfNeeded())return false;
    return true;
  }
  private synchronized void speechStarted(String id,String token,long observedAt){
    if(currentPlayback(id,token)&&playback.started(token)){
      speakerPlaybackStarted=true;
      if(id.equals(nativeReadbackId))nativeReadbackStatus="started";
      audioTrace.observe(id,"speaker_started",observedAt,android.os.SystemClock.elapsedRealtime());
      if(testOpen&&id.equals(testRequestId))testReceipt(id,"speaking","");
    }
  }
  private synchronized void speechEnded(String id,String locale,String token,VoiceTransportPolicy.Playback.Event event,
                                       String reason,long observedAt){
    if(!currentPlayback(id,token))return;
    VoiceTransportPolicy.Playback.End outcome=playback.finish(token,event);
    if(outcome==VoiceTransportPolicy.Playback.End.STALE)return;
    clearDeadline();
    if(outcome!=VoiceTransportPolicy.Playback.End.COMPLETED){
      boolean unconfirmed=outcome==VoiceTransportPolicy.Playback.End.UNCONFIRMED;
      String problem=unconfirmed?"Speaker completion arrived without a start callback":reason;
      finishExplicitPlayback(unconfirmed?"unconfirmed":
        outcome==VoiceTransportPolicy.Playback.End.STOPPED?"stopped":"failed",problem);
      if(id.equals(nativeReadbackId))finishNativeReadback("failed");
      ownerCommandMode=false;speakOnly=false;
      state("failed",problem);
      return;
    }
    speakerPlaybackCompleted=true;
    audioTrace.observe(id,"speaker_finished",observedAt,android.os.SystemClock.elapsedRealtime());
    finishExplicitPlayback("completed","");
    if(id.equals(nativeReadbackId))finishNativeReadback("completed");
    releaseAudioFocus();
    if(speakOnly){speakOnly=false;state("ready","");}
    else requestListening(locale,id,false);
  }
  private void speakerUnavailableBeforeQueue(String id,String locale,String token,String reason){
    if(!currentPlayback(id,token))return;
    if(ownerCommandMode&&!speakOnly&&id.startsWith("owner-command-")&&!id.equals(testRequestId)){
      playback.invalidate();clearDeadline();
      appliedVoiceConfirmed=false;
      requestListening(locale,id,false);
    }else speechEnded(id,locale,token,VoiceTransportPolicy.Playback.Event.ERROR,reason,-1);
  }
  private synchronized void speakAdmitted(String text,String locale,String id,String token){
    if(!currentPlayback(id,token))return;
    Locale language=Locale.forLanguageTag(locale);
    try{
      speaker.setAudioAttributes(new android.media.AudioAttributes.Builder()
        .setUsage(android.media.AudioAttributes.USAGE_ASSISTANT)
        .setContentType(android.media.AudioAttributes.CONTENT_TYPE_SPEECH).build());
      int languageResult=speaker.setLanguage(language);
      if(languageResult==TextToSpeech.LANG_MISSING_DATA || languageResult==TextToSpeech.LANG_NOT_SUPPORTED){
        speakerUnavailableBeforeQueue(id,locale,token,"Requested speech voice data is unavailable");return;
      }
      appliedVoiceConfirmed=false;
      VoiceSelection selected=applyNaturalVoice(language);
      if(!currentPlayback(id,token))return;
      if(!selected.allowed()){
        appliedVoiceNeedsNetwork=selected.network();
        speakerUnavailableBeforeQueue(id,locale,token,"Exact installed voice unavailable or network speech not authorized");return;
      }
      String setupFailure=applySavedStyle();
      if(setupFailure!=null){
        // Like an exception during setup this cannot authorize microphone fallback.
        speechEnded(id,locale,token,VoiceTransportPolicy.Playback.Event.ERROR,setupFailure,-1);
        return;
      }
      int callbackResult=speaker.setOnUtteranceProgressListener(new UtteranceProgressListener(){
        // Callback time is evidence, never authority. currentPlayback still
        // checks the exact turn, quiet setting and deadline at delivery.
        @Override public void onStart(String utteranceId){
          if(!token.equals(utteranceId))return;
          long observedAt=android.os.SystemClock.elapsedRealtime();
          ui.post(()->speechStarted(id,token,observedAt));
        }
        private void postEnd(String utteranceId,VoiceTransportPolicy.Playback.Event event,String reason){
          if(!token.equals(utteranceId))return;
          long observedAt=android.os.SystemClock.elapsedRealtime();
          ui.post(()->speechEnded(id,locale,token,event,reason,observedAt));
        }
        @Override public void onDone(String utteranceId){
          postEnd(utteranceId,VoiceTransportPolicy.Playback.Event.DONE,"");
        }
        @Override public void onStop(String utteranceId,boolean played){
          postEnd(utteranceId,VoiceTransportPolicy.Playback.Event.STOP,"Android stopped speech playback; microphone stayed closed");
        }
        @Override public void onError(String utteranceId){
          postEnd(utteranceId,VoiceTransportPolicy.Playback.Event.ERROR,"Android speech playback failed");
        }
        @Override public void onError(String utteranceId,int code){onError(utteranceId);}
      });
      if(callbackResult!=TextToSpeech.SUCCESS){
        speakerUnavailableBeforeQueue(id,locale,token,"Could not observe Android speech playback");return;
      }
      if(!currentPlayback(id,token))return;
      // Style and listener setup may change the provider's actual selection.
      // Re-read it before releasing any text. The read can itself block or
      // trigger Stop, so re-check the exact turn before publishing evidence.
      VoiceSelection current=selectedVoice(language);
      if(!currentPlayback(id,token))return;
      appliedVoiceNeedsNetwork=current.network();
      if(!current.stillMatches(selected)){
        speechEnded(id,locale,token,VoiceTransportPolicy.Playback.Event.ERROR,
          "The selected voice changed or could not be verified before playback",-1);return;
      }
      chosenVoice=current.name();chosenVoiceQuality=current.quality();appliedVoiceConfirmed=true;
      int response=speaker.speak(text,TextToSpeech.QUEUE_FLUSH,null,token);
      if(response!=TextToSpeech.SUCCESS)
        speechEnded(id,locale,token,VoiceTransportPolicy.Playback.Event.ERROR,"Could not start speaker",-1);
      else if(playback.current(token))speakerPlaybackSubmitted=true;
    }catch(RuntimeException unavailable){
      speechEnded(id,locale,token,VoiceTransportPolicy.Playback.Event.ERROR,"Android speech playback is unavailable",-1);
    }
  }
  private void requestListening(String locale,String id,boolean queue){
    scheduleDeadline(id,ANSWER_TIMEOUT_MS);
    Runnable exact=deadline;
    if(queue)ui.post(()->startListening(locale,id,exact));
    else startListening(locale,id,exact);
  }
  private synchronized void startListening(String locale,String id,Runnable exact){
    if(deadline!=exact||!withinDeadline(id))return;
    if(!microphoneGranted()){recognitionPermissionLost();return;}
    RecognitionOptions options=recognitionOptions();
    boolean offline=options.offline(),standard=options.standard();
    if(!options.available()){
      clearDeadline();closeRecognizer(true);ownerCommandMode=false;
      state("failed",options.reason("No authorized speech recognition engine; check offline language pack or system speech consent"));
      if(ambientEnabled)scheduleAmbient(30000L);
      return;
    }
    try{beginRecognition(locale,id,offline);}
    catch(Exception e){
      if(offline&&standard){
        try{beginRecognition(locale,id,false);return;}
        catch(Exception fallback){e=fallback;}
      }
      clearDeadline();closeRecognizer(true);ownerCommandMode=false;
      state("failed","Android speech recognition could not start: "+
        e.getClass().getSimpleName());
      if(ambientEnabled)scheduleAmbient(30000L);
    }
  }
  private boolean allowRecognition(boolean offline){
    if(!microphoneGranted()){recognitionPermissionLost();return false;}
    if(!offline&&!systemRecognitionAllowed())
      throw new SecurityException("Android system speech has not been explicitly authorized");
    return true;
  }
  /** The Android system recognizer is a one-time fallback when the offline
   * language model is missing (error 13). It may use Android's network speech
   * service; the app never uploads audio to Asterion servers or embeds AI.
   */
  private synchronized void beginRecognition(String locale,String id,boolean offline)throws Exception {
    if(!withinDeadline(id))return;
    if(Looper.myLooper()!=Looper.getMainLooper())
      throw new IllegalStateException("Recognition must start on Android main thread");
    if(!allowRecognition(offline))return;
    final long generation=closeRecognizer(true);
    if(!ownsRecognitionSlot(id,generation))return;
    listeningLocale=VoiceReplyPolicy.canonicalLocale(locale);
    localeRecognitionObserved=false;
    final String commandRoute=nativeOwnerRoute(this)?"native":"chatgpt";
    Intent request=new Intent(RecognizerIntent.ACTION_RECOGNIZE_SPEECH);
    request.putExtra(RecognizerIntent.EXTRA_LANGUAGE_MODEL,
        RecognizerIntent.LANGUAGE_MODEL_FREE_FORM);
    request.putExtra(RecognizerIntent.EXTRA_LANGUAGE,locale);
    request.putExtra(RecognizerIntent.EXTRA_MAX_RESULTS,ambientCapture?3:1);
    if(ambientCapture&&Build.VERSION.SDK_INT>=33)request.putStringArrayListExtra(RecognizerIntent.EXTRA_BIASING_STRINGS,new ArrayList<>(java.util.List.of("Asterion","Astérion")));
    request.putExtra(RecognizerIntent.EXTRA_PARTIAL_RESULTS,true);
    if(offline)request.putExtra(RecognizerIntent.EXTRA_PREFER_OFFLINE,true);
    final SpeechRecognizer source;
    try{
      source=offline?SpeechRecognizer.createOnDeviceSpeechRecognizer(this)
        :SpeechRecognizer.createSpeechRecognizer(this);
    }catch(RuntimeException failure){
      if(!allowRecognitionSlot(id,generation))return;
      throw failure;
    }
    RecognitionListener callbacks=new RecognitionListener(){
      // This is a single-utterance attempt. End of input closes progress,
      // not the final result/error window. Even stale progress must run the
      // existing access and elapsed-time checks before being ignored.
      private boolean inputEnded,readySeen,wakePreview;
      private boolean acceptProgress(){
        return acceptRecognitionEvent(id,generation,source)&&!inputEnded;
      }
      @Override public void onReadyForSpeech(Bundle extras){
        synchronized(VoiceDialogueService.this){
          if(acceptProgress()&&!readySeen){
            readySeen=true;microphoneActive=true;audioEvent(id,"microphone_ready");
            if(!wakePreview)state("listening","");
          }
        }
      }
      @Override public void onBeginningOfSpeech(){
        synchronized(VoiceDialogueService.this){
          if(acceptProgress())audioEvent(id,"speech_started");
        }
      }
      @Override public void onRmsChanged(float rmsdB){}
      @Override public void onBufferReceived(byte[] data){}
      @Override public void onEndOfSpeech(){
        synchronized(VoiceDialogueService.this){
          if(acceptProgress()){
            inputEnded=true;microphoneActive=false;audioEvent(id,"speech_ended");state("processing","");
          }
        }
      }
      @Override public void onError(int code){
        synchronized(VoiceDialogueService.this){
          if(!acceptRecognitionEvent(id,generation,source))return;
          if(code==SpeechRecognizer.ERROR_INSUFFICIENT_PERMISSIONS){recognitionPermissionLost();return;}
          long closedGeneration=closeRecognizer(false);
          if(!allowRecognitionSlot(id,closedGeneration))return;
          if(offline&&code==SpeechRecognizer.ERROR_LANGUAGE_UNAVAILABLE&&provisionOfflineLanguage(locale)){
            clearDeadline();ambientCapture=false;ownerCommandMode=false;return;
          }
          if(offline && (code==SpeechRecognizer.ERROR_LANGUAGE_UNAVAILABLE
              || code==SpeechRecognizer.ERROR_LANGUAGE_NOT_SUPPORTED
              || code==SpeechRecognizer.ERROR_CLIENT)
              && systemRecognitionAllowed()){
            preferSystemRecognizer=true;
            state("fallback","Offline recognizer unavailable (error "+code+"); trying Android system speech");
            ui.post(()->resumeSystemRecognition(id,locale,closedGeneration));
            return;
          }
          clearDeadline();
          boolean ambient=ambientCapture;
          ambientCapture=false;
          if(ambient&&ambientEnabled){
            ambientErrors=code==SpeechRecognizer.ERROR_NO_MATCH||
              code==SpeechRecognizer.ERROR_SPEECH_TIMEOUT?0:Math.min(6,ambientErrors+1);
            state("ambient_retry",speechError(code));
            scheduleAmbient(ambientErrors==0?400L:
              Math.min(30000L,600L*(1L<<Math.min(5,ambientErrors))));
          }else{ownerCommandMode=false;state("failed",speechError(code));}
        }
      }
      @Override public void onResults(Bundle results){
        synchronized(VoiceDialogueService.this){
          if(!acceptRecognitionEvent(id,generation,source))return;
          long closedGeneration=closeRecognizer(false);
          // Provider teardown may synchronously retire this exchange. Check
          // generation and access again before touching any transcript.
          if(!allowRecognitionSlot(id,closedGeneration))return;
          clearDeadline();
          ArrayList<String> phrases=results==null?null:results.getStringArrayList(SpeechRecognizer.RESULTS_RECOGNITION);
          transcript=phrases==null||phrases.isEmpty()?"":phrases.get(0);
          if(!VoiceReplyPolicy.hasSpeechText(transcript))transcript="";
          if(!transcript.isEmpty()){
            localeRecognitionObserved=true;audioEvent(id,"recognized");
          }
          // A command may continue into storage or dispatch. Neither the
          // operation nor waiting for a later acknowledgement is audio time.
          audioTrace.finish(id,android.os.SystemClock.elapsedRealtime(),false);
          if(ambientCapture){
            ambientCapture=false;ambientErrors=0;
            String detected=transcript;
            if(!ambientAwaitingCommand&&!VoiceWakeWords.matchesWake(detected)&&phrases!=null){
              for(String alternative:phrases)if(VoiceWakeWords.matchesWake(alternative)){detected="Asterion";break;}
            }
            transcript="";
            state("ambient_ready","");
            onAmbientTranscript(detected,commandRoute);
            return;
          }
          boolean command=ownerCommandMode;
          ownerCommandMode=false;
          boolean localTest=testOpen&&id.equals(testRequestId);
          if(localTest){consumed=true;command=false;}
          state(transcript.isEmpty()?"failed":command?"processing":"answered",
            transcript.isEmpty()?"No recognized speech":"");
          if(localTest&&ambientEnabled)scheduleAmbient(1500L);
          if(command&&!transcript.isEmpty()){
            releaseAudioFocus();
            releaseCpuForExchange();
            retainOwnerSpeech(transcript,commandRoute,"recognized");
          }
        }
      }
      @Override public void onPartialResults(Bundle results){
        synchronized(VoiceDialogueService.this){
          if(results==null||!ambientCapture||!acceptProgress()||wakePreview)return;
          ArrayList<String> partial=results.getStringArrayList(
            SpeechRecognizer.RESULTS_RECOGNITION);
          if(partial==null||partial.isEmpty())return;
          // Preview only. Dispatch exclusively from final recognition to avoid
          // sending duplicate or incomplete owner instructions.
          if(VoiceWakeWords.matchesWake(partial.get(0))){
            wakePreview=true;
            state("ambient_listening","Asterion wake phrase heard; awaiting final recognition");
          }
        }
      }
      @Override public void onEvent(int type,Bundle params){}
    };
    // Setup can throw or re-enter Stop, Pause or a replacement turn. Do not
    // publish a recognizer (or trust its callbacks) until registration succeeds.
    try{
      try{
        if(!allowRecognitionSlot(id,generation))return;
        source.setRecognitionListener(callbacks);
        if(!ownsRecognitionSlot(id,generation))return;
        if(!allowRecognition(offline))return;
        if(!ownsRecognitionSlot(id,generation)||!withinDeadline(id))return;
        listener=source;
      }finally{
        if(listener!=source)try{source.destroy();}catch(RuntimeException ignored){}
      }
      audioEvent(id,"recognition_requested");
      recognizerBackend=offline?"on_device":"android_system";
      state("listening","");
      if(acceptRecognitionEvent(id,generation,source))source.startListening(request);
    }catch(RuntimeException failure){
      // A synchronous terminal callback already retired this exact session.
      // Never undo its answer, its retry or a newer owner's request.
      if(!allowRecognitionSlot(id,generation))return;
      // The caller clears the turn on failure. An authorized fallback keeps
      // the original remaining time rather than starting another full window.
      if(listener==source){
        long retired=closeRecognizer(true);
        if(!allowRecognitionSlot(id,retired))return;
      }
      throw failure;
    }
  }
  private synchronized void resumeSystemRecognition(String id,String locale,long closedGeneration){
    if(ownerStopping||!VoiceReplyPolicy.currentExchange(active==this,id,questionId,closedGeneration,recognitionGeneration)||
       !"fallback".equals(phase))return;
    try{beginRecognition(locale,id,false);}
    catch(Exception failure){
      clearDeadline();closeRecognizer(true);ownerCommandMode=false;ambientCapture=false;
      state("failed","Android system speech fallback unavailable: "+failure.getClass().getSimpleName());
    }
  }
  /** One explicit owner-initiated voice turn. The recognizer transcribes what the
   * owner says, then Control submits to the selected owner voice route.
   * This never creates a queue or fabricates an AI response.
   */
  synchronized JSONObject beginOwnerVoiceControl(String locale)throws Exception{
    return beginOwnerVoiceControl(locale,false);
  }
  private synchronized JSONObject beginOwnerVoiceControl(String locale,boolean microphoneOnly)throws Exception{
    if(active!=this||ownerStopping)throw new IllegalStateException("Enable voice session first");
    if(ownerCommandMode||nativeVoiceBusy()||startup.pending()!=null)throw new IllegalStateException("Voice command already running");
    if(PendingVoiceStore.requiresReview(this))throw new IllegalStateException("Previous submission uncertain; review assistant history and stop/restart voice");
    if(!pendingOwnerSpeech.isEmpty())
      throw new IllegalStateException("Previous spoken instruction is waiting for dispatch");
    ownerCommandMode=true;
    try{
      String language=VoiceReplyPolicy.canonicalLocale(locale);
      String invitation=VoiceReplyPolicy.invitation(language);
      JSONObject started;
      if(invitation.isEmpty()||!speakerReady||microphoneOnly){
        cancelAmbient();
        if("speaking".equals(phase)||"listening".equals(phase)||"processing".equals(phase)||"fallback".equals(phase)||
           ("answered".equals(phase)&&!consumed))throw new IllegalStateException("Another voice exchange is active");
        if(checkSelfPermission(Manifest.permission.RECORD_AUDIO)!=PackageManager.PERMISSION_GRANTED)
          throw new IllegalStateException("Android microphone consent is missing");
        RecognitionOptions options=recognitionOptions();
        if(!options.available())throw new IllegalStateException(options.reason("No authorized speech recognizer; check offline pack or system speech consent"));
        acquireAudioFocus();
        try{keepCpuForExchange();}catch(Exception failure){releaseAudioFocus();throw failure;}
        speakOnly=false;question="";transcript="";consumed=false;
        resetAudioEvidence();
        questionId="owner-command-"+UUID.randomUUID();listeningLocale=language;
        final String id=questionId;
        admitAudioTiming();
        state("listening",microphoneOnly?"Speaker startup timed out; using the microphone without a spoken invitation.":"");
        requestListening(language,id,true);
        started=new JSONObject().put("ok",true).put("question_id",id).put("phase","listening_requested")
          .put("speaker_invitation",false);
      }else started=ask(invitation,language,"owner-command-"+UUID.randomUUID());
      // Admission alone confirms neither microphone readiness nor submission.
      // Keep a truthful terminal disposition until retention or interruption
      // supplies its own result. Live progress belongs only to this Talk.
      lastVoiceDispatch="owner_speech_not_submitted";
      return started.put("voice_control",true);
    }catch(Exception e){ownerCommandMode=false;throw e;}
  }
  /** Speak an assistant reply without reopening the microphone. Follow-up
   * questions continue through the existing question/listen endpoint.
   */
  synchronized JSONObject sayOnly(String text,String locale)throws Exception{
    if(active!=this||ownerStopping||!speakerReady)throw new IllegalStateException("Speaker not ready");
    if(startup.pending()!=null)throw new IllegalStateException("Wait for the foreground audio request to start");
    if(text==null||text.length()>700||!VoiceReplyPolicy.hasSpeechText(text))
      throw new IllegalArgumentException("Invalid spoken reply");
    final String languageTag=VoiceReplyPolicy.canonicalLocale(locale);
    if(ambientCapture)cancelAmbient();
    if("fallback".equals(phase)||"listening".equals(phase)||"processing".equals(phase)||"speaking".equals(phase)||
       ("answered".equals(phase)&&!consumed))
      throw new IllegalStateException("Voice conversation is busy or an answer awaits acknowledgment");
    cancelAmbient();
    acquireAudioFocus();
    try{keepCpuForExchange();}catch(Exception e){releaseAudioFocus();throw e;}
    speakOnly=true;ownerCommandMode=false;consumed=true;
    resetAudioEvidence();
    String id="spoken-reply-"+UUID.randomUUID();
    questionId=id;question=text;transcript="";listeningLocale=languageTag;
    admitAudioTiming();
    state("speaking","");
    queuePlayback(text,languageTag,id);
    return new JSONObject().put("ok",true).put("phase","speaking").put("speech_id",id);
  }
  /** Called when ChatGPT becomes visible or Android reports an unlocked device.
   * Only one recognized owner command may be outstanding. No resubmission after
   * an uncertain result, and never operate a locked or inactive display.
   */
  synchronized void onChatWindowVisible(){
    if(active!=this||ownerStopping||pendingOwnerSpeech.isEmpty())return;
    long now=android.os.SystemClock.elapsedRealtime();
    if(now-lastVoiceDispatchAt<1100L||!voiceRequestDispatching.compareAndSet(false,true))return;
    lastVoiceDispatchAt=now;
    try{voiceControlWorker.execute(()->{
      try{dispatchOwnerVoiceRequest();}
      finally{
        voiceRequestDispatching.set(false);
        if("failed".equals(phase)&&wakeMayStart())scheduleAmbient(800L);
      }
    });}catch(java.util.concurrent.RejectedExecutionException stopped){voiceRequestDispatching.set(false);}
  }
  private void retryOwnerVoiceWhenChatReady(){
    if(ownerDispatchRetry!=null)ui.removeCallbacks(ownerDispatchRetry);
    if(active!=this||pendingOwnerSpeech.isEmpty()||
       ownerDispatchRetryCount>=MAX_OWNER_DISPATCH_RETRIES){
      if(!pendingOwnerSpeech.isEmpty()){
        boolean local="native".equals(pendingSpeechRoute);
        lastVoiceDispatch=local?"native_assistant_busy":"awaiting_manual_chat_foreground";
        pendingVoiceState("awaiting_device",local?"Spoken command saved; native assistant remains busy":"Spoken command saved; return to ChatGPT to continue");
        refreshVoiceNotification();
      }
      return;
    }
    ownerDispatchRetryCount++;
    ownerDispatchRetry=()->{
      ownerDispatchRetry=null;
      if(active==this&&!pendingOwnerSpeech.isEmpty())onChatWindowVisible();
    };
    // onChatWindowVisible rate-limits 1100ms; retry strictly after it.
    ui.postDelayed(ownerDispatchRetry,1400L);
  }
  private void refreshVoiceNotification(){
    try{
      NotificationManager manager=getSystemService(NotificationManager.class);
      if(manager!=null)manager.notify(NOTIFICATION_ID,notification());
    }catch(Exception ignored){}
  }
  private boolean boundVoiceRequestAvailable(String route,String spoken){
    if(active!=this||ownerStopping||spoken.isEmpty())return false;
    String currentRoute=nativeOwnerRoute(this)?"native":"chatgpt";
    if(!route.equals(currentRoute)||!route.equals(pendingSpeechRoute)){
      lastVoiceDispatch="saved_voice_route_changed";
      pendingVoiceState("awaiting_device","Voice request not sent: its recorded assistant route does not match the current setting.");
      refreshVoiceNotification();return false;
    }
    if(!route.equals(PendingVoiceStore.restoreRoute(this))||!spoken.equals(PendingVoiceStore.restore(this))){
      pendingOwnerSpeech="";pendingRestored=false;
      lastVoiceDispatch="saved_voice_record_unavailable";
      pendingVoiceState("failed","Voice request expired or requires review. It was not submitted or re-queued.");
      refreshVoiceNotification();return false;
    }
    return true;
  }
  private void dispatchOwnerVoiceRequest(){
    String spoken=pendingOwnerSpeech,route=pendingSpeechRoute;
    if(!boundVoiceRequestAvailable(route,spoken))return;
    if("native".equals(route)){ui.post(this::dispatchNativeOwnerVoice);return;}
    PowerManager power=(PowerManager)getSystemService(POWER_SERVICE);
    KeyguardManager lock=(KeyguardManager)getSystemService(KEYGUARD_SERVICE);
    if(power==null||!power.isInteractive()||(lock!=null&&lock.isDeviceLocked())){
      lastVoiceDispatch="waiting_for_owner_unlock";
      state("awaiting_device","Voice request recognized; unlock the phone to send through ChatGPT");
      refreshVoiceNotification();
      return;
    }
    ControlAccessibilityService access=ControlAccessibilityService.active;
    if(access==null){
      lastVoiceDispatch="accessibility_unavailable";
      state("awaiting_device","Enable Android accessibility to send the recognized voice request");
      refreshVoiceNotification();return;
    }
    if(!"com.openai.chatgpt".equals(access.currentPackage())){
      // Ask Android to foreground ChatGPT only once per 20s. Retry the
      // FOREGROUND READ, not the start activity. No owner text is sent yet.
      long now=android.os.SystemClock.elapsedRealtime();
      if(lastChatForegroundRequestAt==0L||
         now-lastChatForegroundRequestAt>20000L){
        lastChatForegroundRequestAt=now;
        JSONObject outcome=access.requestChatForeground();
        lastVoiceDispatch="waiting_for_chatgpt_foreground";
        state("awaiting_device",outcome.optString("reason","Waiting for ChatGPT writing bar"));
      }
      retryOwnerVoiceWhenChatReady();
      refreshVoiceNotification();
      return;
    }
    JSONObject focused=access.prepareChatKeyboard();
    if(!focused.optBoolean("ready",false)){
      lastVoiceDispatch="waiting_for_visible_keyboard";
      state("awaiting_device","Waiting for visible ChatGPT writing bar and keyboard");
      retryOwnerVoiceWhenChatReady();
      return;
    }
    String message="ASTERION CONTROL — OWNER VOICE REQUEST\n"+
      "Spoken instruction: "+spoken+"\n"+
      "Recognized language: "+pendingSpeechLocale+". Use that locale for speaker playback unless the owner requested another language.\n"+
      "Execute the authorized request using Asterion Control. "+
      "Use the speaker endpoint for a spoken reply, and ask a "+
      "microphone question only if a response is required.";
    if(ownerDispatchRetry!=null)ui.removeCallbacks(ownerDispatchRetry);
    ownerDispatchRetry=null;ownerDispatchRetryCount=0;
    String claim="";
    try{
      if(active!=this||nativeOwnerRoute(this)||!spoken.equals(pendingOwnerSpeech))return;
      claim=PendingVoiceStore.claimForDispatch(this,spoken,pendingSpeechLocale,"chatgpt");
      if(claim.isEmpty()){
        lastVoiceDispatch="voice_claim_unavailable";
        state("awaiting_device","Exact saved voice command or prior dispatch requires review");
        refreshVoiceNotification();return;
      }
      if(active!=this||ownerStopping||nativeOwnerRoute(this)){
        PendingVoiceStore.releaseClaim(this,claim);return;
      }
      JSONObject result=access.sendChatMessage(message);
      if(active!=this||!PendingVoiceStore.claimCurrent(this,claim))return;
      if(result.optBoolean("sent",false)){
        pendingOwnerSpeech="";pendingRestored=false;transcript="";consumed=true;
        boolean cleared=PendingVoiceStore.clearClaim(this,claim);
        lastVoiceDispatch=cleared?"submitted_unverified":"submission_cleanup_requires_review";
        state(cleared?"delivered":"failed",cleared?"":"Submitted; retained claim requires review");
        if(cleared&&ambientEnabled)scheduleAmbient(800L);
      }else if(result.optBoolean("uncertain",false)){
        pendingOwnerSpeech="";pendingRestored=false;
        lastVoiceDispatch="needs_review";
        state("failed",result.optString("reason","ChatGPT Send not verified"));
      }else if(PendingVoiceStore.releaseClaim(this,claim)){
        lastVoiceDispatch="not_sent";
        state("awaiting_device",result.optString("reason","ChatGPT cannot accept voice text yet"));
      }else{
        lastVoiceDispatch="voice_claim_release_failed";
        state("failed","Dispatch claim requires review");
      }
    }catch(Exception failure){
      if(!claim.isEmpty()){pendingOwnerSpeech="";pendingRestored=false;}
      lastVoiceDispatch=claim.isEmpty()?"voice_storage_unavailable":"needs_review";
      state("failed",claim.isEmpty()?"Voice request was not dispatched; encrypted storage unavailable":"Voice dispatch not confirmed; review conversation");
    }
    refreshVoiceNotification();
  }
  private QuietSetting quietSetting(){
    if(!quietObserverReady||presenceSettings==null)return QuietSetting.UNVERIFIED;
    try{return presenceSettings.getBoolean("quiet",false)?QuietSetting.ON:QuietSetting.OFF;}
    catch(RuntimeException unavailable){return QuietSetting.UNVERIFIED;}
  }
  private void finishNativeReadback(String status){
    if(nativeReadbackId.isEmpty())return;
    nativeReadbackId="";nativeReadbackStatus=status;
  }
  /** Quiet applies only to automatic readback, not an explicit Talk, TEST,
   * standalone speaker request or the owner's separate wake preference. */
  private synchronized boolean suppressNativeReadbackIfNeeded(){
    if(active!=this||ownerStopping)return true;
    QuietSetting quiet=quietSetting();
    if(quiet==QuietSetting.OFF)return false;
    // Keep the first blocker for this response. Recovery must not replay it.
    if(nativeVoiceBusy()&&quietForNativeReply==QuietSetting.OFF)quietForNativeReply=quiet;
    if(nativeReadbackId.isEmpty()||!nativeReadbackId.equals(questionId)||!speakOnly)return true;
    // Retire local callbacks immediately, but do not claim that Android
    // stopped an already submitted utterance if the engine refused the stop.
    clearDeadline();
    boolean stopped=stopPlayback(quiet.suppression(speakerPlaybackStarted));
    speakOnly=false;
    state("ready",stopped?"":STOP_UNCONFIRMED);
    refreshVoiceNotification();
    return true;
  }
  private synchronized void presentNativeReply(String text,boolean review,String responseLocale){
    lastVoiceDispatch="completed".equals(nativeResponseStatus)?"native_response_completed":review?"native_response_awaiting_review":"native_response_partial";
    if(ownerStopping||active!=this){nativeReadbackStatus="interrupted";return;}
    QuietSetting quiet=quietForNativeReply==QuietSetting.OFF?quietSetting():quietForNativeReply;
    if(!"native_generating".equals(phase)){
      // An explicit foreground turn took the speaker while text was prepared.
      nativeReadbackStatus=quiet==QuietSetting.OFF?"suppressed_foreground":quiet.suppression(false);
      // If the speaker settled first, the outstanding native claim blocked
      // its normal wake retry. Only the last owner to finish may schedule it.
      // startAmbient rechecks both the current turn and permission at delivery.
      if(wakeMayStart()){
        if(microphoneGranted())scheduleAmbient(800L);
        else suspendWakeForPermission();
      }
      return;
    }
    state("ready","");
    if(quiet!=QuietSetting.OFF){nativeReadbackStatus=quiet.suppression(false);return;}
    String spoken=VoiceReplyPolicy.speech(text,review,responseLocale);
    try{
      if(spoken.isBlank())throw new IllegalStateException("No localized spoken preview");
      JSONObject queued=sayOnly(spoken,responseLocale);
      nativeReadbackId=queued.getString("speech_id");
      nativeReadbackStatus="queued";
      suppressNativeReadbackIfNeeded();
    }catch(Exception failure){
      nativeReadbackStatus="failed";
      state("failed","Native response saved in assistant; speech playback unavailable");
      if(ambientEnabled)scheduleAmbient(800L);
    }
  }
  // Pending and submitted requests have their own status. Even a terminal
  // retry, route mismatch or expired record must leave the explicit speaker
  // in charge of its timer, provider callbacks, CPU hold and Interrupt button.
  private synchronized void pendingVoiceState(String value,String message){
    if(!explicitSpeakerTurn())state(value,message);
  }
  // A response and the local claim are different evidence. In either
  // terminal path, settle only the exact submission, once. Never speak or
  // retry a response when cleanup is unconfirmed; surface owner review.
  private synchronized boolean settleNativeResponse(String claim,String result,boolean review){
    // Only the exact local turn may leave busy. An unreadable or replaced
    // persistent claim blocks readback, not future access to owner review.
    if(active!=this||claim.isEmpty()||!claim.equals(nativeDispatchClaim))return false;
    nativeDispatchClaim="";
    nativeResponseStatus="claim_unverified";
    nativeResponseReviewRequired=false;
    try{
      if(PendingVoiceStore.claimCurrent(this,claim)){
        nativeResponseStatus=result;
        nativeResponseReviewRequired=review;
        if(PendingVoiceStore.clearClaim(this,claim))return true;
      }
    }catch(RuntimeException unavailable){/* Same review path as a failed local commit. */}
    nativeReadbackStatus="blocked_claim";
    lastVoiceDispatch="native_submission_cleanup_requires_review";
    pendingVoiceState("failed","Native voice claim cleanup requires review");
    refreshVoiceNotification();return false;
  }
  private void dispatchNativeOwnerVoice(){
    if(active!=this||pendingOwnerSpeech.isEmpty()||nativeVoiceBusy())return;
    String spoken=pendingOwnerSpeech;
    if(!boundVoiceRequestAvailable("native",spoken))return;
    PowerManager power=(PowerManager)getSystemService(POWER_SERVICE);
    KeyguardManager lock=(KeyguardManager)getSystemService(KEYGUARD_SERVICE);
    if(power==null||!power.isInteractive()||(lock!=null&&lock.isDeviceLocked())){
      lastVoiceDispatch="waiting_for_owner_unlock";
      pendingVoiceState("awaiting_device","Unlock the phone to submit the native voice request");
      refreshVoiceNotification();return;
    }
    // Chat.begin consumes the selected source. A voice turn cannot use
    // that attachment, and must not steal it from the owner's draft.
    AssistantConversation composer=AssistantSession.INSTANCE.conversation;
    boolean switched=!deferredComposerId.isEmpty()&&!deferredComposerId.equals(composer.id);
    if(switched||!composer.pendingSourceId.isEmpty()||composer.researchSelection!=null||composer.pendingReviewedSources!=null){
      if(!switched)deferredComposerId=composer.id;
      lastVoiceDispatch=switched?"native_waiting_for_original_chat":"native_waiting_for_chat_source";
      pendingVoiceState("awaiting_device",switched?
        "Spoken request saved. Return to the original conversation before sending.":
        "Spoken request saved. Send or clear the selected Chat source first.");
      if(ownerDispatchRetryCount<MAX_OWNER_DISPATCH_RETRIES)retryOwnerVoiceWhenChatReady();
      refreshVoiceNotification();return;
    }
    if(composer.running()){
      lastVoiceDispatch="native_assistant_busy";
      pendingVoiceState("awaiting_device","Native assistant is busy; spoken request retained");
      retryOwnerVoiceWhenChatReady();refreshVoiceNotification();return;
    }
    final String responseLocale=pendingSpeechLocale;
    String claim="";
    try{
      claim=PendingVoiceStore.claimForDispatch(this,spoken,responseLocale,"native");
      if(claim.isEmpty()){
        lastVoiceDispatch="native_submission_uncertain_review_history";
        pendingVoiceState("failed","Review native assistant history before retrying");
        refreshVoiceNotification();return;
      }
      if(active!=this||ownerStopping||!nativeOwnerRoute(this)){
        PendingVoiceStore.releaseClaim(this,claim);return;
      }
      final String dispatchClaim=claim;
      nativeDispatchClaim=dispatchClaim;
      quietForNativeReply=quietSetting();nativeResponseReviewRequired=false;
      nativeResponseStatus="none";nativeReadbackStatus="none";
      pendingVoiceState("native_generating","Native assistant is preparing a response");
      boolean submitted=nativeAssistant.submit(this,spoken,responseLocale,new VoiceNativeAssistant.Listener(){
        public void accepted(){
          if(active!=VoiceDialogueService.this||!PendingVoiceStore.claimCurrent(VoiceDialogueService.this,dispatchClaim))return;
          deferredComposerId="";
          pendingOwnerSpeech="";pendingRestored=false;transcript="";consumed=true;
          ownerDispatchRetryCount=0;
          nativeResponseStatus="pending";lastVoiceDispatch="native_submitted";
          refreshVoiceNotification();
        }
        public void completed(String text,boolean review){completed(text,review,"");}
        public void completed(String text,boolean review,String nativeLanguage){completed(text,review,nativeLanguage,null,false);}
        public void completed(String text,boolean review,String nativeLanguage,String nativeExpression,boolean objectiveFulfilled){
          if(!settleNativeResponse(dispatchClaim,review?"awaiting-action":objectiveFulfilled?"completed":"unresolved",review))return;
          presentNativeReply(text,review,AssistantNativeSpeech.responseLocale(nativeLanguage,responseLocale));
          refreshVoiceNotification();
        }
        public void failed(String reason){
          if(!settleNativeResponse(dispatchClaim,reason,false))return;
          lastVoiceDispatch="native_response_"+reason;
          // state() already schedules an eligible wake. If explicit audio
          // owns the turn, it must finish before requesting its own retry.
          // Ready means the audio channel is free, never that Work is complete.
          if("suspended".equals(reason))
            pendingVoiceState("ready","Native work is suspended. Check the conversation for progress.");
          else if("unresolved".equals(reason))
            pendingVoiceState("ready","The request is unresolved. Check the conversation for details.");
          else pendingVoiceState("failed","Native assistant did not complete; review conversation");
          refreshVoiceNotification();
        }
      });
      if(!submitted){
        nativeDispatchClaim="";
        if(!PendingVoiceStore.releaseClaim(this,dispatchClaim)){
          pendingVoiceState("failed","Native voice claim requires review");refreshVoiceNotification();return;
        }
        pendingVoiceState("awaiting_device","Native assistant busy; spoken request retained");
        retryOwnerVoiceWhenChatReady();
      }
    }catch(Exception failure){
      nativeDispatchClaim="";
      if(!claim.isEmpty()){pendingOwnerSpeech="";pendingRestored=false;}
      lastVoiceDispatch=!claim.isEmpty()?"native_submission_uncertain_review_history":"native_storage_unavailable";
      pendingVoiceState("failed","Native voice submission not confirmed; review assistant history");
      refreshVoiceNotification();
    }
  }
  private static String speechError(int code){
    switch(code){
      case SpeechRecognizer.ERROR_INSUFFICIENT_PERMISSIONS:
        return "Microphone access denied by Android";
      case SpeechRecognizer.ERROR_LANGUAGE_NOT_SUPPORTED:
        return "Offline recognition does not support the requested language";
      case SpeechRecognizer.ERROR_LANGUAGE_UNAVAILABLE:
        return "Android speech language is unavailable; install or enable its language model";
      case SpeechRecognizer.ERROR_RECOGNIZER_BUSY:
        return "Android speech recognizer is busy";
      case SpeechRecognizer.ERROR_NO_MATCH:
        return "No matching speech recognized";
      case SpeechRecognizer.ERROR_SPEECH_TIMEOUT:
        return "No speech heard before the recognition timeout";
      case SpeechRecognizer.ERROR_AUDIO:
        return "Android microphone audio capture failed";
      case SpeechRecognizer.ERROR_CLIENT:
        return "Android recognition service rejected the session (client error 5)";
      default:
        return "Android speech recognition error "+code;
    }
  }
  /** Pause takes effect before storage. Resume requires a successful save. */
  synchronized JSONObject setWakePausedFromOwner(boolean paused)throws Exception{
    if(Looper.myLooper()!=Looper.getMainLooper()||active!=this||ownerStopping||!ambientEnabled)
      throw new IllegalStateException("Enable wake monitoring before changing its pause setting");
    if(!paused&&checkSelfPermission(Manifest.permission.RECORD_AUDIO)!=PackageManager.PERMISSION_GRANTED)
      throw new IllegalStateException("Allow microphone access before resuming wake listening");
    if(paused){
      audioPausedByOwner=true;wakePauseSaveUnconfirmed=true;
      cancelAmbient();stopAmbientWake();
    }
    boolean saved;
    try{saved=getSharedPreferences("voice_style",MODE_PRIVATE).edit().putBoolean(OWNER_WAKE_PAUSED_PREF,paused).commit();}
    catch(RuntimeException unavailable){saved=false;}
    wakePauseSaveUnconfirmed=!saved&&audioPausedByOwner;
    if(!saved){
      refreshVoiceNotification();
      throw new IllegalStateException(wakePauseSaveUnconfirmed
          ?"Wake is paused for this session. The change could not be saved."
          :"Wake pause preference could not be saved");
    }
    if(!paused){
      audioPausedByOwner=false;
      wakePermissionBlocked=false;
      if(ambientWakeRefresh==null)updateAmbientWake();
      if(wakeMayStart())scheduleAmbient(250L);
    }
    refreshVoiceNotification();
    return report();
  }
  private boolean canReviewRetainedVoice(){
    return active==this&&!voiceRequestDispatching.get()&&!nativeVoiceBusy()&&
        (PendingVoiceStore.hasSaved(this)||PendingVoiceStore.hasNativeClaim(this));
  }
  synchronized PendingVoiceStore.ReviewSnapshot retainedVoiceForOwnerReview(){
    return canReviewRetainedVoice()?PendingVoiceStore.reviewSnapshot(this):null;
  }
  /** Owner-confirmed local removal, never a remote cancellation or replay. */
  synchronized PendingVoiceStore.ReviewRemoval removeReviewedVoiceFromOwner(PendingVoiceStore.ReviewSnapshot confirmed){
    if(Looper.myLooper()!=Looper.getMainLooper()||!canReviewRetainedVoice())
      return PendingVoiceStore.ReviewRemoval.REPLACED;
    PendingVoiceStore.ReviewRemoval result=PendingVoiceStore.removeReviewedRecord(this,confirmed);
    if(result!=PendingVoiceStore.ReviewRemoval.REMOVED)return result;
    if(ownerDispatchRetry!=null)ui.removeCallbacks(ownerDispatchRetry);
    ownerDispatchRetry=null;ownerDispatchRetryCount=0;
    deferredComposerId="";
    pendingOwnerSpeech="";pendingSpeechRoute="";pendingRestored=false;
    lastVoiceDispatch="retained_voice_removed_by_owner";
    if(listener==null&&!ownerCommandMode&&("awaiting_device".equals(phase)||"failed".equals(phase))){
      transcript="";question="";consumed=true;
      state("ready","Local voice record removed. Nothing was sent or replayed by this action.");
    }
    refreshVoiceNotification();
    return result;
  }
  private boolean speakerOnlyControl(){
    return explicitSpeakerTurn()&&listener==null&&!ambientCapture&&!ownerCommandMode&&startup.pending()==null;
  }
  private boolean canInterruptCurrentAudio(){
    if(ownerStopping||active!=this)return false;
    if(speakerOnlyControl())return true;
    boolean blocked=!VoiceTransportPolicy.canInterrupt(!pendingOwnerSpeech.isEmpty(),voiceRequestDispatching.get(),
        nativeVoiceBusy(),PendingVoiceStore.requiresReview(this));
    return VoiceTransportPolicy.explicitAudioInterruptible(phase,ambientCapture,
        startup.pending()!=null,blocked);
  }
  /** Explicit owner interruption of audio only. No cancellation or replay
   * of an already admitted assistant/remote submission is inferred. */
  synchronized JSONObject interruptAudioFromOwner()throws Exception{
    if(Looper.myLooper()!=Looper.getMainLooper()||active!=this)
      throw new IllegalStateException("Interrupt audio from the active phone interface");
    if(!canInterruptCurrentAudio())
      throw new IllegalStateException("No foreground audio to interrupt. Pending answers and requests are retained.");
    audioTrace.finish(questionId,android.os.SystemClock.elapsedRealtime(),true);
    if(speakerOnlyControl()){
      // Stop only this explicit utterance. Do not touch the recognizer, a
      // protected submission, its dispatch status, or a retained owner request.
      clearDeadline();
      boolean stopped=stopPlayback("interrupted");
      String detail=stopped?"Playback interrupted by owner":STOP_UNCONFIRMED;
      finishExplicitPlayback(stopped?"interrupted":"stop_unconfirmed",detail);
      questionId="interrupted-"+UUID.randomUUID();question="";speakOnly=false;
      resetAudioEvidence();releaseAudioFocus();releaseCpuForExchange();
      state("interrupted",detail+"; saved requests were not changed");
      if(wakeMayStart())scheduleAmbient(800L);
      if(!stopped)throw new IllegalStateException(detail);
      return report();
    }
    if(ambientRetry!=null)ui.removeCallbacks(ambientRetry);
    ambientRetry=null;ambientCapture=false;ambientAwaitingCommand=false;
    clearDeadline();
    long retired=closeRecognizer(true);
    // Invalidate all queued recognition, TTS and deadline callbacks before
    // stopping playback, which itself can produce asynchronous callbacks.
    VoiceTransportPolicy.Startup.Attempt cancelled=cancelVoiceStartup();
    if(cancelled!=null&&cancelled.kind()==VoiceTransportPolicy.Startup.Kind.TEST)
      testReceipt(cancelled.testId(),"interrupted","Audio stopped by owner before speaker startup");
    boolean stopped=stopPlayback("interrupted");
    boolean recognitionUnconfirmed=unconfirmedRecognitionStop(retired);
    String detail=recognitionUnconfirmed?RECOGNITION_STOP_UNCONFIRMED:stopped?"Audio interrupted by owner":STOP_UNCONFIRMED;
    if(questionId.equals(testRequestId))testReceipt(questionId,"interrupted",detail);
    questionId="interrupted-"+UUID.randomUUID();
    // Interrupting a readback, test or question cannot undo a prior submission.
    if(ownerCommandMode)lastVoiceDispatch="audio_interrupted_by_owner";
    question="";transcript="";consumed=true;ownerCommandMode=false;speakOnly=false;
    microphoneActive=false;
    resetAudioEvidence();
    releaseAudioFocus();releaseCpuForExchange();
    state("interrupted",detail+"; wake preference and dispatched requests were not changed");
    if(wakeMayStart())scheduleAmbient(800L);
    if(!stopped||recognitionUnconfirmed)throw new IllegalStateException(detail);
    return report();
  }
  private String voiceDispatchStatus(boolean granted){
    if(!ownerCommandMode||ownerStopping||active!=this)return lastVoiceDispatch;
    if(!granted)return "owner_speech_permission_required";
    if(microphoneActive)return "listening_for_owner";
    return "processing".equals(phase)?"recognizing_owner_speech":"owner_speech_requested";
  }
  // Diagnostics only: missing Android resources or a failed package-manager
  // query leave that engine unknown, not absent. Never lose an independent
  // playback receipt or the ability to interrupt it over an unrelated probe.
  private Object reportedRecognitionEngine(boolean onDevice){
    Boolean known=recognitionEngine(onDevice);
    return known==null?JSONObject.NULL:known;
  }
  // Internal, read-only view for the open settings page. Never poll a transcript,
  // retained request, dispatch receipt or installed recognition engine here.
  synchronized JSONObject wakeDisplay()throws org.json.JSONException{
    boolean granted=microphoneGranted(),blocked=ambientEnabled&&(wakePermissionBlocked||!granted);
    return new JSONObject().put("enabled",active==this&&!ownerStopping)
        .put("wake_requested",ambientEnabled)
        .put("wake_paused_by_owner",audioPausedByOwner)
        .put("wake_pause_persistence_unconfirmed",wakePauseSaveUnconfirmed)
        .put("wake_blocked_for_permission",blocked)
        .put("microphone_permission",granted)
        .put("always_listening_enabled",ambientEnabled&&!audioPausedByOwner&&!blocked&&!ownerStopping)
        .put("ambient_recognizer_active",ambientCapture)
        .put("microphone_active",microphoneActive);
  }
  synchronized JSONObject report()throws Exception {
    PowerManager power=(PowerManager)getSystemService(POWER_SERVICE);
    KeyguardManager lock=(KeyguardManager)getSystemService(KEYGUARD_SERVICE);
    boolean granted=microphoneGranted();
    boolean permissionBlocked=ambientEnabled&&(wakePermissionBlocked||!granted);
    return new JSONObject().put("screen_interactive",power!=null&&power.isInteractive())
      .put("device_locked",lock!=null&&lock.isDeviceLocked())
      .put("bounded_cpu_wake_held",speechWakeLock!=null&&speechWakeLock.isHeld())
      .put("screen_off_mode","active_foreground_microphone_session")
      .put("enabled",active==this&&!ownerStopping)
      .put("phase",ownerStopping?"stopping":phase).put("question_id",questionId)
      .put("question",question).put("transcript",transcript)
      .put("microphone_active",microphoneActive)
      .put("recognizer_cleanup",recognizerCleanup==null?new JSONObject():recognizerCleanup.report())
      .put("voice_control_active",ownerCommandMode||nativeVoiceBusy())
      .put("owner_voice_route",nativeOwnerRoute(this)?"native":"chatgpt")
      .put("native_submission_claimed",PendingVoiceStore.hasNativeClaim(this))
      .put("native_response_status",nativeResponseStatus)
      .put("native_readback_status",nativeReadbackStatus)
      .put("native_response_review_required",nativeResponseReviewRequired)
      .put("retained_voice_requires_review",PendingVoiceStore.requiresReview(this))
      .put("retained_voice_review_available",canReviewRetainedVoice())
      .put("pending_voice_route",pendingOwnerSpeech.isEmpty()?"":pendingSpeechRoute)
      .put("voice_dispatch_claim_route",PendingVoiceStore.claimRoute(this))
      .put("always_listening_enabled",ambientEnabled&&!audioPausedByOwner&&!permissionBlocked&&!ownerStopping)
      .put("wake_blocked_for_permission",permissionBlocked)
      .put("wake_requested",ambientEnabled)
      .put("wake_paused_by_owner",audioPausedByOwner)
      .put("wake_pause_persistence_unconfirmed",wakePauseSaveUnconfirmed)
      .put("audio_interruptible",canInterruptCurrentAudio())
      .put("foreground_audio_waiting_for_speaker",startup.pending()!=null)
      .put("speaker_initialization_finished",speakerInitializationFinished)
      .put("assistant_dispatch_active",voiceRequestDispatching.get()||nativeVoiceBusy())
      .put("ambient_recognizer_active",ambientCapture)
      .put("wake_word","asterion")
      .put("recognized_wake_count",recognizedWakeCount)
      .put("ambient_recognizer_failures",ambientErrors)
      .put("background_cpu_wake_held",ambientWakeLock!=null&&ambientWakeLock.isHeld())
      .put("last_voice_dispatch",voiceDispatchStatus(granted))
      .put("chat_foreground_retries",ownerDispatchRetryCount)
      .put("voice_request_awaiting_send",!pendingOwnerSpeech.isEmpty())
      .put("pending_voice_recovered",pendingRestored)
      .put("pending_voice_encrypted",PendingVoiceStore.hasSaved(this))
      .put("speaker_started",speakerPlaybackStarted)
      .put("speaker_finished",speakerPlaybackCompleted)
      .put("speaker_active",!audioRetired&&VoiceTransportPolicy.speakerPlaying(phase,speakerPlaybackStarted,speakerPlaybackCompleted))
      .put("answer_pending_ack","answered".equals(phase)&&!consumed)
      .put("error",error).put("updated_at_ms",updatedAt)
      .put("on_device_recognition",reportedRecognitionEngine(true))
      .put("android_system_recognition",reportedRecognitionEngine(false))
      .put("recognizer_backend",recognizerBackend)
      .put("locale",listeningLocale)
      .put("system_speech_explicitly_allowed",systemSpeechAllowed(this))
      .put("locale_recognition_observed",localeRecognitionObserved)
      .put("offline_locale_recognition_observed",localeRecognitionObserved&&"on_device".equals(recognizerBackend))
      .put("applied_voice_confirmed",appliedVoiceConfirmed)
      .put("applied_voice_needs_network",appliedVoiceNeedsNetwork)
      .put("high_quality_offline_voice",appliedVoiceConfirmed&&!appliedVoiceNeedsNetwork&&chosenVoiceQuality>=Voice.QUALITY_HIGH)
      .put("microphone_permission",granted)
      .put("audio_timing",audioTrace.report(questionId,android.os.SystemClock.elapsedRealtime()))
      .put("interrupted_audio_timing",audioTrace.interruption())
      .put("local_test_receipt",new JSONObject(testReceiptJson))
      .put("playback_receipt",explicitSpeakerTurn()?playbackReceipt(speakerPlaybackStarted?"started":"queued",""):
        new JSONObject(lastPlaybackReceipt))
      .put("voice",chosenVoice).put("voice_quality",chosenVoiceQuality)
      .put("speech_rate",reportedStyle(naturalRate)).put("speech_pitch",reportedStyle(naturalPitch))
      .put("exclusive_audio_focus",exclusiveSpeechAudio);
  }
  @Override public void onDestroy(){
    requestAudioStop();
    quietObserverReady=false;
    if(presenceSettings!=null)try{presenceSettings.unregisterOnSharedPreferenceChangeListener(quietChange);}
    catch(RuntimeException unavailable){/* Remaining voice teardown must still run. */}
    if(active==this)active=null;
    nativeAssistant.interrupt();nativeDispatchClaim="";
    if(unlockedReceiver!=null){
      try{unregisterReceiver(unlockedReceiver);}catch(Exception ignored){}
      unlockedReceiver=null;
    }
    ui.post(()->{
      // Detach first. A failed provider release must not crash the main
      // looper or leave the retired engine reachable on a second cleanup.
      TextToSpeech retired=speaker;
      speaker=null;speakerReady=false;
      if(retired!=null)try{retired.shutdown();}catch(RuntimeException unavailable){
        // No release or audible-stop confirmation can be inferred here.
      }
    });
    if(ownerDispatchRetry!=null)ui.removeCallbacks(ownerDispatchRetry);
    ownerDispatchRetry=null;
    voiceControlWorker.shutdownNow();
    super.onDestroy();
  }
  @Override public IBinder onBind(Intent intent){return null;}
}
