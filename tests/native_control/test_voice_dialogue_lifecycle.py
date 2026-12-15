"""Run production voice lifecycle logic, never any actual speech or device services.

All callbacks are synthetic. The test substitutes inert Android and storage borders
during host compilation; it neither installs nor configures a service or a model.
"""
import os
from pathlib import Path
import shutil
import subprocess

import pytest

ROOT = Path(__file__).resolve().parents[2]

HOST = {
    "android.util.Log": """
public class Log{public static void w(String tag,String message,Throwable... failures){}}""",
    "android.os.SystemClock": """
public class SystemClock{public static long now=100;public static long elapsedRealtime(){return now;}}""",
    "android.os.Looper": """
public class Looper{
    private static final Looper main=new Looper();
    public static boolean worker;
    public static Looper myLooper(){return worker?null:main;}public static Looper getMainLooper(){return main;}
}""",
    "android.os.Handler": """
import java.util.*;
public class Handler{
    static final ArrayDeque<Runnable> tasks=new ArrayDeque<>();
    record Delay(long delay,long due){}
    static final Map<Runnable,Delay> delays=new LinkedHashMap<>();
    public Handler(Looper l){}
    public boolean post(Runnable r){tasks.add(r);return true;}
    public boolean postDelayed(Runnable r,long ms){delays.put(r,new Delay(ms,SystemClock.now+ms));return true;}
    public void removeCallbacks(Runnable r){tasks.remove(r);delays.remove(r);}
    public static boolean waiting(long ms){return delays.values().stream().anyMatch(d->d.delay()==ms);}
    public static void flush(){while(!tasks.isEmpty())tasks.remove().run();}
    public static void advance(long ms){runTimer(ms);flush();}
    public static void runTimer(long ms){
        Runnable r=delays.keySet().stream().filter(k->delays.get(k).delay()==ms).findFirst().orElseThrow();
        SystemClock.now=Math.max(SystemClock.now,delays.remove(r).due());r.run();
    }
}""",
    "android.os.Bundle": """
import java.util.*;
public class Bundle{
    public String phrase;
    public ArrayList<String> getStringArrayList(String key){return new ArrayList<>(Collections.singletonList(phrase));}
}""",
    "android.os.PowerManager": """
public class PowerManager{
    public static final int PARTIAL_WAKE_LOCK=1;
    public WakeLock newWakeLock(int k,String tag){return new WakeLock();}
    public boolean isInteractive(){return true;}
    public static class WakeLock{
        public static boolean expired;
        boolean held;public boolean isHeld(){return held;}
        public void acquire(long ms){held=true;}
        public void release(){held=false;if(expired)throw new RuntimeException("Simulated timeout during wake release");}
    }
}""",
    "android.os.Build": "public class Build{public static class VERSION{public static int SDK_INT=37;}}",
    "android.content.Context": """
public class Context{
    public static final int MODE_PRIVATE=0,RECEIVER_NOT_EXPORTED=4;
    public static final String POWER_SERVICE="power",KEYGUARD_SERVICE="lock";
    public final SharedPreferences prefs=new SharedPreferences(),presence=new SharedPreferences();
    public int syntheticPermission;public int checkSelfPermission(String permission){return syntheticPermission;}
    public boolean presenceUnavailable;
    public SharedPreferences getSharedPreferences(String name,int mode){
        if(!"control_native_presence".equals(name))return prefs;
        if(presenceUnavailable)throw new IllegalStateException("private preference open diagnostic");
        return presence;
    }
    public void startForegroundService(Intent i){throw new AssertionError("Unexpected service launch");}
    public int stopRequests;public boolean stopService(Intent i){stopRequests++;return true;}
    public void registerReceiver(BroadcastReceiver r,IntentFilter f,int... flags){}
    public void unregisterReceiver(BroadcastReceiver r){}
    public Object getSystemService(String k){return k.equals(POWER_SERVICE)?new android.os.PowerManager():null;}
    public <T>T getSystemService(Class<T> c){
        return c.cast(c==android.os.PowerManager.class?new android.os.PowerManager():new android.app.NotificationManager());
    }
}""",
    "android.content.SharedPreferences": """
public class SharedPreferences{
    final java.util.Map<String,Object> entries=new java.util.HashMap<>();
    public interface OnSharedPreferenceChangeListener{void onSharedPreferenceChanged(SharedPreferences p,String key);}
    final java.util.Set<OnSharedPreferenceChangeListener> observers=new java.util.HashSet<>();
    public boolean rejectRegistration,rejectRemoval;
    public void registerOnSharedPreferenceChangeListener(OnSharedPreferenceChangeListener o){
        if(rejectRegistration)throw new IllegalStateException("private preference registration diagnostic");
        observers.add(o);
    }
    public void unregisterOnSharedPreferenceChangeListener(OnSharedPreferenceChangeListener o){
        if(rejectRemoval)throw new IllegalStateException("private preference removal diagnostic");
        observers.remove(o);
    }
    public int listeners(){return observers.size();}
    public void quietBeforeNotification(boolean value){entries.put("quiet",value);}
    private String changed;
    public String unreadable="";public int commitAttempts;public boolean throwCommit,refuseCommit;
    public boolean getBoolean(String k,boolean v){
        if(k.equals(unreadable))throw new IllegalStateException("private preference diagnostic");
        return (boolean)entries.getOrDefault(k,v);
    }
    public float getFloat(String k,float v){return (float)entries.getOrDefault(k,v);}
    public String getString(String k,String v){return (String)entries.getOrDefault(k,v);}
    public boolean throwEdit;public Runnable onCommit=()->{};
    // The pair is staged until apply, not visible when putFloat returns.
    private final java.util.Map<String,Float> stagedStyle=new java.util.HashMap<>();
    public String rejectStyleWrite="";
    public SharedPreferences edit(){
        if(throwEdit)throw new IllegalStateException("private edit diagnostic");
        stagedStyle.clear();return this;
    }
    public SharedPreferences putBoolean(String k,boolean v){entries.put(k,v);changed=k;return this;}
    public SharedPreferences putString(String k,String v){entries.put(k,v);changed=k;return this;}
    public SharedPreferences putFloat(String k,float v){
        if(k.equals(rejectStyleWrite))throw new IllegalStateException("private staging diagnostic");
        stagedStyle.put(k,v);return this;
    }
    public SharedPreferences remove(String k){entries.remove(k);return this;}
    public boolean commit(){
        commitAttempts++;onCommit.run();if(throwCommit)throw new IllegalStateException("private commit diagnostic");
        apply();return !refuseCommit;
    }
    public void apply(){
        if(!stagedStyle.isEmpty()){
            if("apply".equals(rejectStyleWrite))throw new IllegalStateException("private apply diagnostic");
            entries.putAll(stagedStyle);stagedStyle.clear();
        }
        String key=changed;changed=null;
        if(key!=null)for(var o:java.util.Set.copyOf(observers))o.onSharedPreferenceChanged(this,key);
    }
}""",
    "android.content.Intent": """
public class Intent{
    public static final String ACTION_USER_PRESENT="present",ACTION_SCREEN_ON="on";
    private String action;
    final java.util.Map<String,Object> values=new java.util.HashMap<>();
    public Intent(String a){action=a;}public Intent(Context c,Class<?> k){}
    public String getAction(){return action;}public Intent setAction(String a){action=a;return this;}
    public Intent putExtra(String k,Object v){values.put(k,v);return this;}
    public String getStringExtra(String k){return (String)values.get(k);}
}""",
    "android.content.BroadcastReceiver": """
public abstract class BroadcastReceiver{public abstract void onReceive(Context c,Intent i);}""",
    "android.content.IntentFilter": "public class IntentFilter{public void addAction(String action){}}",
    "android.app.Service": """
public class Service extends android.content.Context{
    public static final int START_NOT_STICKY=2,START_STICKY=1;
    public void onCreate(){}public void startForeground(int id,Notification n,int flags){}
    public int selfStops;public void stopSelf(){selfStops++;} // onDestroy is deliberately later than owner Stop
    public int onStartCommand(android.content.Intent i,int flags,int id){return START_NOT_STICKY;}
    public android.os.IBinder onBind(android.content.Intent i){return null;}public void onDestroy(){}
}""",
    "android.app.Notification": """
public class Notification{
    public static final int VISIBILITY_PUBLIC=1;
    public static class Builder{
        public Builder(android.content.Context c,String id){}
        public Builder setSmallIcon(int i){return this;}public Builder setContentTitle(String s){return this;}
        public Builder setContentText(String s){return this;}public Builder setVisibility(int i){return this;}
        public Builder addAction(int i,String s,PendingIntent p){return this;}
        public Builder setOngoing(boolean v){return this;}public Notification build(){return new Notification();}
    }
}""",
    "android.app.PendingIntent": """
public class PendingIntent{
    public static final int FLAG_IMMUTABLE=1,FLAG_UPDATE_CURRENT=2;
    public static PendingIntent getService(android.content.Context c,int i,android.content.Intent it,int f){return new PendingIntent();}
}""",
    "android.app.NotificationManager": """
public class NotificationManager{
    public static final int IMPORTANCE_LOW=2;
    public void createNotificationChannel(NotificationChannel c){}
    public void notify(int id,Notification n){}
}""",
    "android.app.NotificationChannel": """
public class NotificationChannel{public NotificationChannel(String id,String name,int importance){}}""",
    "android.media.AudioAttributes": """
public class AudioAttributes{
    public static final int USAGE_ASSISTANT=1,CONTENT_TYPE_SPEECH=2;
    public static class Builder{
        public Builder setUsage(int x){return this;}public Builder setContentType(int x){return this;}
        public AudioAttributes build(){return new AudioAttributes();}
    }
}""",
    "android.speech.tts.Voice": """
import java.util.*;
public class Voice{
    public static final int QUALITY_HIGH=400;
    public static boolean network,absent;
    public static String suffix="";
    public static Locale replacementLocale;
    private final Locale locale;
    public Voice(Locale locale){this.locale=locale;}
    public Set<String> getFeatures(){return absent?Set.of("missing"):Set.of();}
    public boolean isNetworkConnectionRequired(){return network;}
    public String getName(){return "synthetic-"+locale.toLanguageTag()+suffix;}
    public Locale getLocale(){return replacementLocale==null?locale:replacementLocale;}public int getQuality(){return QUALITY_HIGH;}
}""",
    "android.speech.tts.UtteranceProgressListener": """
public abstract class UtteranceProgressListener{
    public abstract void onStart(String id);public abstract void onDone(String id);
    public abstract void onStop(String id,boolean played);public abstract void onError(String id);public abstract void onError(String id,int code);
}""",
    "android.speech.tts.TextToSpeech": """
import java.util.*;
public class TextToSpeech{
    public static final int SUCCESS=0,ERROR=-1,LANG_MISSING_DATA=-1,LANG_NOT_SUPPORTED=-2,QUEUE_FLUSH=0;
    public static class Engine{public static final String KEY_FEATURE_NOT_INSTALLED="missing";}
    public static int languageStatus,queued,stops;public static String token;
    public static UtteranceProgressListener events;public static Runnable onInstall=()->{};
    private Voice voice;
    public TextToSpeech(android.content.Context c,java.util.function.IntConsumer ready){ready.accept(SUCCESS);}
    public static boolean throwOnStop;
    public static int stopStatus=SUCCESS;
    public int stop(){stops++;if(throwOnStop)throw new IllegalStateException("synthetic backend detail");return stopStatus;}
    public static int shutdowns;
    public static boolean throwOnShutdown;
    public void shutdown(){shutdowns++;if(throwOnShutdown)throw new IllegalStateException("synthetic release failure");}
    public void setAudioAttributes(android.media.AudioAttributes a){}
    public int setLanguage(Locale locale){voice=new Voice(locale);return languageStatus;}
    public static Set<Voice> inventory;
    public Set<Voice> getVoices(){return inventory==null?Set.of(voice):inventory;}
    public static Runnable onVoiceRead=()->{};
    public static boolean voiceMissing;
    public Voice getVoice(){onVoiceRead.run();return voiceMissing?null:voice;}
    public int setVoice(Voice v){voice=v;return SUCCESS;}
    public static int styleChanges;
    public static String rejectStyle="",refusedStyle="";
    public static float queuedRate,queuedPitch;
    private float rate,pitch;
    private void update(String field){styleChanges++;if(field.equals(rejectStyle))throw new IllegalStateException();}
    public int setSpeechRate(float n){update("rate");if("rate".equals(refusedStyle))return ERROR;rate=n;return SUCCESS;}
    public int setPitch(float n){update("pitch");if("pitch".equals(refusedStyle))return ERROR;pitch=n;return SUCCESS;}
    public int setOnUtteranceProgressListener(UtteranceProgressListener e){events=e;onInstall.run();return SUCCESS;}
    public int speak(String ignored,int queue,Object extras,String id){
        queuedRate=rate;queuedPitch=pitch;queued++;token=id;return SUCCESS;
    }
}""",
    "android.speech.SpeechRecognizer": """
import android.content.*;import android.os.*;
public class SpeechRecognizer{
    public static final int ERROR_INSUFFICIENT_PERMISSIONS=9,ERROR_LANGUAGE_NOT_SUPPORTED=12,
        ERROR_LANGUAGE_UNAVAILABLE=13,ERROR_RECOGNIZER_BUSY=8,ERROR_NO_MATCH=7,ERROR_SPEECH_TIMEOUT=6,ERROR_AUDIO=3,ERROR_CLIENT=5;
    public static final String RESULTS_RECOGNITION="result";
    public static int starts,cancels,destroys;public static boolean available=true;
    public static RecognitionListener events;public static Runnable onFactory=()->{},onInstall=()->{},onStart=()->{},onDestroy=()->{};
    public static boolean deviceProbeFails,systemProbeFails,systemAvailable;
    public static boolean isOnDeviceRecognitionAvailable(Context c){
        if(deviceProbeFails)throw new IllegalStateException("synthetic resource detail");
        return available;
    }
    public static boolean isRecognitionAvailable(Context c){
        if(systemProbeFails)throw new IllegalStateException("synthetic registry detail");
        return systemAvailable;
    }
    public static SpeechRecognizer createOnDeviceSpeechRecognizer(Context c){onFactory.run();return new SpeechRecognizer();}
    public static SpeechRecognizer createSpeechRecognizer(Context c){throw new AssertionError("No external engine allowed");}
    public void setRecognitionListener(RecognitionListener l){events=l;onInstall.run();}
    public static boolean rejectCancel;
    public void startListening(Intent request){starts++;onStart.run();}
    public void cancel(){cancels++;if(rejectCancel)throw new IllegalStateException("private provider detail");}
    public void destroy(){destroys++;onDestroy.run();}
    public static void result(String text){Bundle b=new Bundle();b.phrase=text;events.onResults(b);}
}""",
    "com.asterion.control.InertBorders": """
import android.content.*;import org.json.*;
class ElysiumOverlayService{static final String PREFERENCES="control_native_presence";}
class MainActivity{static Object syntheticForeground;static Object foregroundActivity(){return syntheticForeground;}}
class VoiceLanguageSettings{static String locale(Context c){return "en-US";}}
class AssistantConversation{
    static final class Message{
        String role="assistant",state="completed",text;
        Message(String value){text=value;}
    }
    final java.util.List<Message> messages=new java.util.ArrayList<>();
    String id="chat-one",pendingSourceId="";Object researchSelection;
    boolean generating;long revision;boolean running(){return generating;}
}
class AssistantSession{
    static final AssistantSession INSTANCE=new AssistantSession();
    final AssistantConversation conversation=new AssistantConversation();
    final java.util.Set<Runnable> listeners=new java.util.HashSet<>();
    int submissions,cancels;
    boolean busy(){return conversation.running();}
    void sendVoice(Context c,String text,String locale){
        if(!PendingVoiceStore.fixture||!PendingVoiceStore.claimed||!text.equals(PendingVoiceStore.INPUT)||
            !"en-US".equals(locale)||submissions!=0)throw new AssertionError("Only one synthetic request allowed");
        submissions++;conversation.generating=true;conversation.revision++;
    }
    void complete(String text){
        conversation.messages.add(new AssistantConversation.Message(text));conversation.generating=false;
        for(var callback:java.util.Set.copyOf(listeners))callback.run();
    }
    void cancel(){cancels++;conversation.generating=false;}
}
class ControlAccessibilityService{
    static ControlAccessibilityService active;
    String currentPackage(){throw new AssertionError();}JSONObject requestChatForeground(){throw new AssertionError();}
    JSONObject prepareChatKeyboard(){throw new AssertionError();}JSONObject sendChatMessage(String s){throw new AssertionError();}
}
class PendingVoiceStore{
    enum ReviewRemoval {REPLACED,REMOVED}static class ReviewSnapshot{}
    static int writes,clears,clearAttempts;static boolean fixture,claimed,blockClear,clearUnavailable;
    static final String INPUT="synthetic-native-fixture";
    static String restore(Context c){return fixture&&clears==0?INPUT:"";}
    static String restoreLocale(Context c){return fixture?"en-US":"";}
    static String restoreRoute(Context c){return fixture?"native":"";}
    static int holdAttempts;static boolean throwHold,refuseHold,throwReview;
    static boolean requiresReview(Context c){
        if(throwReview)throw new IllegalStateException("private review diagnostic");
        return hasNativeClaim(c);
    }
    static void save(Context c,String message,String locale,String route){writes++;throw new IllegalStateException("Recording disabled");}
    static boolean holdForOwnerStop(Context c){
        holdAttempts++;if(throwHold)throw new IllegalStateException("private hold diagnostic");
        return !refuseHold;
    }
    static String claimRoute(Context c){return "";}static boolean hasSaved(Context c){return false;}
    static boolean hasNativeClaim(Context c){return claimed;}static boolean releaseClaim(Context c,String claim){return false;}
    static String claimForDispatch(Context c,String s,String locale,String route){
        if(!fixture||claimed||clears!=0||!INPUT.equals(s)||!"native".equals(route)||!"en-US".equals(locale))
            throw new AssertionError("No external dispatch");
        claimed=true;return "synthetic-claim";
    }
    static boolean clearClaim(Context c,String claim){
        clearAttempts++;if(clearUnavailable)throw new IllegalStateException("Synthetic local cleanup unavailable");
        if(blockClear||!claimCurrent(c,claim))return false;
        clears++;claimed=false;return true;
    }
    static boolean claimReplaced,claimUnreadable;
    static boolean claimCurrent(Context c,String claim){
        if(claimUnreadable)throw new IllegalStateException("private claim diagnostic");
        return fixture&&claimed&&!claimReplaced&&"synthetic-claim".equals(claim);
    }
    static ReviewSnapshot reviewSnapshot(Context c){return null;}
    static ReviewRemoval removeReviewedRecord(Context c,ReviewSnapshot r){throw new AssertionError();}
}""",
}


# Android-free fallback for the remaining API signatures. When the Android
# classpath is supplied we continue checking these against that platform.
# No stub offers a microphone, speaker, network route or live system state.
PLATFORM_SIGNATURES = {
    "android.Manifest": """
public class Manifest{public static class permission{public static final String RECORD_AUDIO="synthetic";}}""",
    "android.R": """
public class R{public static class drawable{public static final int ic_btn_speak_now=1,ic_menu_close_clear_cancel=2;}}""",
    "android.content.pm.PackageManager": "public class PackageManager{public static final int PERMISSION_GRANTED=0;}",
    "android.content.pm.ServiceInfo": "public class ServiceInfo{public static final int FOREGROUND_SERVICE_TYPE_MICROPHONE=128;}",
    "android.os.IBinder": "public interface IBinder{}",
    "android.app.KeyguardManager": "public class KeyguardManager{public boolean isDeviceLocked(){throw new AssertionError();}}",
    "android.media.AudioFocusRequest": "public class AudioFocusRequest{}",
    "android.media.AudioManager": """
public class AudioManager{public int abandonAudioFocusRequest(AudioFocusRequest r){throw new AssertionError();}}""",
    "android.speech.RecognizerIntent": """
public class RecognizerIntent{
    public static final String ACTION_RECOGNIZE_SPEECH="synthetic",EXTRA_LANGUAGE_MODEL="model",
        LANGUAGE_MODEL_FREE_FORM="free",EXTRA_LANGUAGE="language",EXTRA_MAX_RESULTS="count",
        EXTRA_PARTIAL_RESULTS="partials",EXTRA_PREFER_OFFLINE="offline";
}""",
    "android.speech.RecognitionListener": """
import android.os.Bundle;
public interface RecognitionListener{
    void onReadyForSpeech(Bundle data);void onBeginningOfSpeech();void onRmsChanged(float rms);
    void onBufferReceived(byte[] bytes);void onEndOfSpeech();void onError(int code);
    void onResults(Bundle data);void onPartialResults(Bundle data);void onEvent(int type,Bundle data);
}""",
}


@pytest.fixture(scope="module")
def dialogue_runner(tmp_path_factory):
    home = os.environ.get("ASTERION_JAVA_HOME", os.environ.get("JAVA_HOME", ""))
    javac = str(Path(home) / "bin/javac") if home else shutil.which("javac")
    java = str(Path(home) / "bin/java") if home else shutil.which("java")
    android = os.environ.get("ASTERION_ANDROID_JAR", "")
    json = os.environ.get("ASTERION_JSON_JAR", "")
    if not javac or not Path(javac).is_file() or not java or not Path(json).is_file():
        pytest.skip("Set ASTERION_JAVA_HOME and ASTERION_JSON_JAR for host voice tests")
    if android and not Path(android).is_file():
        pytest.fail("Configured ASTERION_ANDROID_JAR is missing")
    temp = tmp_path_factory.mktemp("synthetic-voice")
    sources = []
    borders = HOST if android else {**HOST, **PLATFORM_SIGNATURES}
    for qualified, source in borders.items():
        package, name = qualified.rsplit(".", 1)
        file = temp / package.replace(".", "/") / (name + ".java")
        file.parent.mkdir(parents=True, exist_ok=True)
        file.write_text("package " + package + ";\n" + source, encoding="utf-8")
        sources.append(str(file))
    base = ROOT / "android/app/src/main/java/com/asterion/control"
    # The inert preference namespace must match the one the overlay controls.
    overlay = (base / "ElysiumOverlayService.java").read_text(encoding="utf-8")
    assert 'PREFERENCES="control_native_presence"' in "".join(overlay.split())
    sources.extend(str(base / (name + ".java")) for name in (
        "VoiceDialogueService", "VoiceSessionTrace", "VoiceTransportPolicy", "VoiceReplyPolicy", "VoiceWakeWords",
        "VoiceNativeAssistant"))
    sources.extend(str(Path(__file__).with_name(name)) for name in
                   ("VoiceDialogueLifecycleTest.java", "VoiceQuietModeTest.java", "VoicePlaybackReceiptTest.java",
                    "VoiceSelfTestIsolationTest.java", "VoiceWakeAfterReplyTest.java",
                    "VoiceNativeTerminalTest.java", "VoiceCallbackTimingTest.java",
                    "VoiceTerminalTimingTest.java", "VoiceRecognizerProgressTest.java",
                    "VoiceWakeFollowupTest.java", "VoiceTalkDispatchTest.java",
                    "VoicePendingOwnershipTest.java", "VoicePauseStorageTest.java"))
    cp = os.pathsep.join([json, android]) if android else json
    subprocess.run([javac, "-cp", cp, "-d", str(temp), *sources], check=True, timeout=60)
    return [java, "-cp", str(temp) + os.pathsep + cp, "com.asterion.control.VoiceDialogueLifecycleTest"]


@pytest.mark.parametrize("case", [
    "style_default", "style_low", "style_high", "style_custom", "style_neutral", "style_integer_pair", "style_bounds",
    "style_reject_empty", "style_reject_missing_rate", "style_reject_missing_pitch", "style_reject_null",
    "style_reject_boolean", "style_reject_text", "style_reject_numeric_string", "style_reject_object",
    "style_reject_low", "style_reject_high",
    "style_gate_pending_talk", "style_gate_pending_test", "style_gate_stop", "style_gate_worker_stop",
    "style_gate_destroyed", "style_gate_speaking", "style_gate_listening", "style_gate_processing",
    "style_save_idle", "style_save_initializing", "style_save_after_playback",
    "style_save_retry", "style_save_stop", "style_save_normal",
    "style_write_edit", "style_write_rate", "style_write_pitch", "style_write_apply",
    "style_write_receipt", "style_write_normal",
    "style_status_say_rate", "style_status_say_pitch", "style_status_ask_rate", "style_status_ask_pitch",
    "style_status_talk_rate", "style_status_talk_pitch", "style_status_test_rate", "style_status_test_pitch",
    "speaker_then_ambient", "test_missing_locale", "stop_before_playback", "stop_before_done",
    "ambient_probe_device", "ambient_probe_system", "probe_after_device", "probe_after_system", "probe_error_system",
    "ambient_probe_normal", "probe_after_normal", "probe_error_normal",
    "probe_before_device", "probe_before_system", "probe_before_normal",
    "probe_test_device", "probe_test_system", "probe_test_normal",
    "probe_system_unknown", "probe_system_registry", "probe_system_local", "probe_system_denied",
    "ambient_owner_stop_api_hold_throw", "ambient_owner_stop_api_wake_throw", "ambient_owner_stop_api_review_throw",
    "ambient_owner_stop_api_both_throw", "ambient_owner_stop_api_worker_hold_throw", "ambient_owner_stop_api_worker_wake_throw",
    "ambient_owner_stop_api_hold_refused", "ambient_owner_stop_api_wake_refused", "ambient_owner_stop_api_normal",
    "ambient_owner_stop_notice_migration_throw", "ambient_owner_stop_notice_hold_throw",
    "ambient_owner_stop_notice_wake_throw", "ambient_owner_stop_notice_both_throw", "ambient_owner_stop_notice_normal",
    "stop_before_listen", "stop_before_final", "blank_answer", "blank_command",
    "normal_turn", "done_without_start", "wrong_token", "network_voice", "uninstalled_voice",
    "offline_name_null", "offline_name_blank", "offline_name_empty", "playback_shutdown_failure",
    "handoff_say_network", "handoff_ask_network", "handoff_test_network", "handoff_talk_network",
    "handoff_say_missing", "handoff_say_uninstalled", "handoff_say_locale", "handoff_say_identity",
    "handoff_say_unavailable", "handoff_say_stop", "handoff_say_deadline", "handoff_say_stable",
    "stop_from_api", "stop_during_test", "blank_ambient", "format_only_answer", "completed_test_stop",
    "queued_worker_stop", "stop_on_speaker_setup", "stop_on_recognizer_setup", "wake_release_race",
    "ambient_setup_throws", "ambient_start_throws", "ambient_setup_late_result",
    "ambient_setup_retry", "ambient_setup_early_result", "ambient_factory_stop",
    "ambient_setup_pause", "ambient_setup_replaced", "ambient_start_error",
    "foreground_start_terminal", "foreground_setup_throws", "foreground_setup_stop",
    "ambient_setup_permission", "foreground_setup_permission",
    "foreground_setup_cleanup_stop", "foreground_start_cleanup_stop",
    "ambient_setup_cleanup_throw",
    "ambient_permission_before_start", "ambient_permission_on_refresh",
    "ambient_permission_during_setup", "ambient_permission_error",
    "ambient_permission_after_result", "ambient_permission_late_ready",
    "ambient_permission_test_receipt", "ambient_permission_manual_resume",
    "foreground_permission_after_result", "foreground_permission_on_test_setup",
    "ambient_permission_talk", "ambient_permission_test",
    "ambient_permission_provider_refused", "ambient_permission_on_deadline",
    "ambient_permission_held_answer", "ambient_permission_separate_playback",
    "ambient_previous_test_engine_missing", "foreground_permission_cleanup_result",
    "foreground_permission_cleanup_stop", "foreground_permission_cleanup_error",
    "ambient_permission_cleanup_result", "ambient_permission_throw",
    "deadline_queue_admission", "deadline_queue_expired",
    "deadline_reply_expired", "deadline_speaker_setup",
    "deadline_late_completion", "deadline_valid_edges",
    "deadline_queued_microphone", "deadline_recognizer_setup",
    "deadline_late_answer", "deadline_late_command",
    "ambient_deadline_late_wake", "ambient_deadline_stale_setup",
    "deadline_cancel_replacement",
    "ambient_deadline_shared_boundary", "deadline_timer_first", "deadline_mic_timer_first",
])
def test_voice_lifecycle(dialogue_runner, case):
    result = subprocess.run([*dialogue_runner, case], text=True, capture_output=True, timeout=10)
    assert result.returncode == 0, result.stdout + result.stderr


@pytest.mark.parametrize("case", [
    "quiet_at_admission", "quiet_during_generation", "quiet_before_completion",
    "quiet_unknown_registration", "quiet_unknown_admission", "quiet_unknown_generation",
    "quiet_unknown_reply", "quiet_unknown_queue", "quiet_unknown_setup", "quiet_unknown_active",
    "quiet_unknown_started_callback", "quiet_unknown_stop_refused", "quiet_unknown_malformed",
    "quiet_unknown_explicit", "quiet_unknown_open", "quiet_unknown_done", "quiet_removal_error",
    "quiet_while_queued", "quiet_during_provider_setup", "quiet_after_queue",
    "quiet_while_active", "quiet_then_explicit", "quiet_overlap",
    "quiet_stop_unsent", "quiet_stop_queued", "quiet_stop_active",
    "quiet_stop_throws", "quiet_stop_before_notification",
    "native_ordinary", "native_interrupted", "native_stop",
    "native_interrupt_refused", "native_test_interrupt_refused",
    "explicit_talk_interrupt_refused", "explicit_question_interrupt_refused",
    "native_cleanup_failure", "explicit_playback", "explicit_talk",
    "explicit_test",
    "native_timeout", "native_unavailable", "native_unrelated_pref",
    "native_style_status_rate", "native_style_status_pitch",
    "native_voice_changed",
    "native_no_review", "quiet_preserves_wake", "native_explicit_overlap",
])
def test_quiet_mode(dialogue_runner, case):
    result = subprocess.run([*dialogue_runner[:-1], "com.asterion.control.VoiceQuietModeTest", case],
                            text=True, capture_output=True, timeout=10)
    assert result.returncode == 0, result.stdout + result.stderr


@pytest.mark.parametrize("case", [
    "ambient_empty_question", "ambient_empty_reply",
    "playback_completed", "playback_empty_after_completion",
    "report_device_error", "report_system_error", "report_both_error", "report_legacy", "report_absent",
    "playback_provider_error", "playback_provider_stop",
    "playback_unconfirmed", "playback_interrupted_queue",
    "playback_interrupted_active", "playback_session_stop",
    "playback_stop_rejected", "playback_stop_throws", "playback_stop_queued", "playback_stop_before_handoff",
    "playback_timeout", "ambient_playback_failed",
    "boundary_session_active", "boundary_session_queued", "boundary_session_unsent",
    "boundary_session_throws", "boundary_session_worker", "boundary_session_test",
    "boundary_timeout_active", "boundary_timeout_queued", "boundary_timeout_unsent",
    "boundary_timeout_throws", "boundary_timeout_test",
    "pending_boundary_session_native", "pending_boundary_timeout_native",
    "playback_followed_by_test", "playback_replacement",
    "pending_automatic_after_manual", "pending_manual_interrupt",
    "pending_no_audio", "pending_dispatch_after_start", "pending_failed_cleanup",
    "pending_quiet_after_explicit", "playback_followed_by_error", "playback_reject_invisible_while_active",
])
def test_explicit_playback(dialogue_runner, case):
    result = subprocess.run([*dialogue_runner[:-1], "com.asterion.control.VoicePlaybackReceiptTest", case],
                            text=True, capture_output=True, timeout=10)
    assert result.returncode == 0, result.stdout + result.stderr


@pytest.mark.parametrize("case", [
    "ordinary_before_test", "ordinary_during_test", "ordinary_after_playback",
    "ambient_ordinary_after_wake", "ordinary_ack_test", "ordinary_valid_prefix",
    "ordinary_loses_permission", "answered_enable", "permission_enable",
    "answered_talk_no_engine", "permission_talk_no_engine", "ambient_denied_after_answer",
    "startup_busy_talk", "startup_first_test", "active_first_test",
    "permission_new_test", "ordinary_answer_then_test",
])
def test_local_self_test_isolation(dialogue_runner, case):
    result = subprocess.run([*dialogue_runner[:-1], "com.asterion.control.VoiceSelfTestIsolationTest", case],
                            text=True, capture_output=True, timeout=10)
    assert result.returncode == 0, result.stdout + result.stderr


@pytest.mark.parametrize("case", [
    "completed", "interrupted", "failed", "timeout", "quiet", "speaker_first", "reply_first",
    "paused", "disabled", "denied", "unsettled_claim", "stopped",
    "pause_before_retry", "stop_before_retry", "deny_before_retry",
    "replace_with_test", "replace_with_speaker",
])
def test_wake_after_native_reply(dialogue_runner, case):
    result = subprocess.run([*dialogue_runner[:-1], "com.asterion.control.VoiceWakeAfterReplyTest", case],
                            text=True, capture_output=True, timeout=10)
    assert result.returncode == 0, result.stdout + result.stderr


@pytest.mark.parametrize("case", [
    "empty", "blank", "format", "null_text", "missing", "wrong_role", "superseded",
    "suspended", "unresolved", "manual_unresolved", "wake_suspended", "blocked_suspended",
    "claim_replaced", "claim_unavailable", "source_document", "source_research", "source_switched", "source_stop",
    "cancelled", "interrupted", "truncated", "unknown", "failed", "ordinary", "review",
    "quiet_empty", "quiet_review", "manual_empty", "wake_failed", "wake_manual_failed",
    "blocked_empty", "blocked_review", "blocked_cancelled", "wake_blocked_failed",
    "blocked_manual_failed", "blocked_throw_failed", "blocked_throw_review", "readback_error",
])
def test_native_response_terminal(dialogue_runner, case):
    result = subprocess.run([*dialogue_runner[:-1], "com.asterion.control.VoiceNativeTerminalTest", case],
                            text=True, capture_output=True, timeout=10)
    assert result.returncode == 0, result.stdout + result.stderr


@pytest.mark.parametrize("case", [
    "manual_batch", "manual_split", "manual_duplicate_start", "manual_provider_stop",
    "manual_provider_error", "manual_cancel_before_start", "manual_cancel_after_start",
    "manual_without_start", "manual_replacement", "question_batch", "question_late_pair",
    "question_late_done", "test_live", "test_batch", "test_interrupt", "test_stop",
    "native_batch", "native_quiet",
])
def test_speaker_callback_timing(dialogue_runner, case):
    result = subprocess.run([*dialogue_runner[:-1], "com.asterion.control.VoiceCallbackTimingTest", case],
                            text=True, capture_output=True, timeout=10)
    assert result.returncode == 0, result.stdout + result.stderr


@pytest.mark.parametrize("case", [
    "question_answered", "question_acknowledged", "question_stop_after_answer", "question_live",
    "question_failed", "question_timeout", "question_interrupt", "question_interrupt_listening",
    "question_reuse", "manual_completed", "manual_failed", "manual_interrupt", "manual_worker_stop",
    "test_answered", "test_permission", "test_interrupt", "startup_interrupt",
    "ambient_denied", "ambient_unavailable", "ambient_setup", "ambient_pause",
    "ambient_error", "ambient_completed", "direct_mic", "talk_unavailable_speaker",
])
def test_terminal_audio_timing(dialogue_runner, case):
    result = subprocess.run([*dialogue_runner[:-1], "com.asterion.control.VoiceTerminalTimingTest", case],
                            text=True, capture_output=True, timeout=10)
    assert result.returncode == 0, result.stdout + result.stderr


@pytest.mark.parametrize("case", [
    "question_late_ready", "question_no_ready", "question_error", "question_no_endpoint",
    "question_cleanup_stop_failure", "talk_cleanup_stop_failure", "test_cleanup_stop_failure",
    "question_cleanup_timeout_failure", "talk_cleanup_timeout_failure", "test_cleanup_timeout_failure",
    "question_cleanup_interrupt_failure", "talk_cleanup_interrupt_failure", "test_cleanup_interrupt_failure",
    "question_cleanup_interrupt_cancel", "question_cleanup_interrupt_destroy",
    "question_cleanup_interrupt_success", "question_cleanup_async",
    "question_cleanup_stop_worker_failure", "ambient_cleanup_timeout_failure", "question_cleanup_replacement",
    "question_terminal", "question_interrupt", "question_replacement", "question_revoked_ready",
    "question_expired_ready", "test_late_ready", "test_repeat_endpoint", "test_permission_error",
    "talk_late_ready", "ambient_late_ready", "ambient_late_partial", "ambient_duplicate_ready",
    "ambient_early_partial", "ambient_revoked_partial", "ambient_expired_partial", "ambient_retry",
])
def test_recognizer_progress(dialogue_runner, case):
    result = subprocess.run([*dialogue_runner[:-1], "com.asterion.control.VoiceRecognizerProgressTest", case],
                            text=True, capture_output=True, timeout=10)
    assert result.returncode == 0, result.stdout + result.stderr


@pytest.mark.parametrize("case", [
    "speaker_gap", "speaker_active", "speaker_endpoint", "speaker_error", "speaker_interrupt",
    "speaker_retry", "question_answer", "question_error", "test_answer", "test_error",
    "talk_error", "direct_error", "ordinary", "retry", "expired",
    "boundary", "new_wake", "new_followup", "rejected_speaker", "pause_resume",
    "permission_resume", "repeated_wake",
])
def test_wake_followup(dialogue_runner, case):
    result = subprocess.run([*dialogue_runner[:-1], "com.asterion.control.VoiceWakeFollowupTest", case],
                            text=True, capture_output=True, timeout=10)
    assert result.returncode == 0, result.stdout + result.stderr


@pytest.mark.parametrize("case", [
    "queued_invitation", "queued_direct", "invitation_active", "provider_pending", "ready",
    "ready_while_revoked", "endpoint", "no_match", "direct_no_match", "wake_after_error",
    "empty_final", "mic_timeout", "prompt_error", "prompt_timeout", "provider_error",
    "permission", "interrupted", "stopped", "worker_stop", "save_denied",
    "another_talk", "question_answer", "test_answer", "rejected_talk",
])
def test_talk_dispatch(dialogue_runner, case):
    result = subprocess.run([*dialogue_runner[:-1], "com.asterion.control.VoiceTalkDispatchTest", case],
                            text=True, capture_output=True, timeout=10)
    assert result.returncode == 0, result.stdout + result.stderr


@pytest.mark.parametrize("case", [
    "busy_idle", "busy_idle_route", "busy_pending_start", "busy_playing",
    "busy_interrupt", "busy_error", "busy_timeout", "busy_done",
    "busy_active_stop", "busy_earlier_done", "busy_early_start", "busy_stop_service",
    "expired_idle", "expired_pending_start", "expired_playing", "expired_interrupt",
    "expired_error", "expired_timeout", "expired_earlier_done", "expired_early_start",
    "mismatch_idle", "mismatch_playing", "mismatch_interrupt", "mismatch_timeout",
])
def test_pending_talk_ownership(dialogue_runner, case):
    result = subprocess.run([*dialogue_runner[:-1], "com.asterion.control.VoicePendingOwnershipTest", case],
                            text=True, capture_output=True, timeout=10)
    assert result.returncode == 0, result.stdout + result.stderr


@pytest.mark.parametrize("case", [
    "normal", "order", "pending", "retry", "followup", "active_refuse", "active_throw", "active_edit",
    "resume_refuse", "resume_throw", "permission", "talk_edit", "test_edit",
    "foreground_speaker_throw", "foreground_question_edit", "foreground_answer_refuse",
])
def test_wake_pause_storage(dialogue_runner, case):
    result = subprocess.run([*dialogue_runner[:-1], "com.asterion.control.VoicePauseStorageTest", case],
                            text=True, capture_output=True, timeout=10)
    assert result.returncode == 0, result.stdout + result.stderr


@pytest.fixture(scope="module")
def live_controls(dialogue_runner, tmp_path_factory):
    # Reuse the compiled production service, replacing only its inert activity
    # shell with the production live panel. Never dispatch its 500ms timer.
    java, _, cp, _ = dialogue_runner
    temp = tmp_path_factory.mktemp("live-controls")
    main = (ROOT / "android/app/src/main/java/com/asterion/control/MainActivity.java").read_text()
    methods = "\n".join(
        main[main.index("  private " + sig):].split("\n  }", 1)[0] + "\n  }"
        for sig in ("String observedAudioTime(", "static boolean sessionOnlyWakePause(",
                    "static String wakeStatus(", "void showVoiceAnswerStatus(")
    )
    fixture = Path(__file__).with_name("VoiceLiveControls.java.in").read_text()
    source = temp / "MainActivity.java"
    source.write_text(fixture.replace("/* LIVE_PANEL */", methods), encoding="utf-8")
    subprocess.run([str(Path(java).with_name("javac")), "-cp", cp, "-d", str(temp), str(source)],
                   check=True, timeout=30)
    return [java, "-cp", str(temp) + os.pathsep + cp, "com.asterion.control.MainActivity"]


@pytest.mark.parametrize("event", ["answer", "review", "listening"])
@pytest.mark.parametrize("state", ["current", "command", "worker", "dismissed"])
def test_live_controls_before_refresh(live_controls, event, state):
    result = subprocess.run([*live_controls, event, state], text=True, capture_output=True, timeout=10)
    assert result.returncode == 0, result.stdout + result.stderr
