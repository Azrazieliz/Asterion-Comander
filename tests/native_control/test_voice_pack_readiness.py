"""Host-only checks of the offline inventory dialog. No Android runtime or speech I/O."""
import os
from pathlib import Path
import shutil
import subprocess

import pytest

ROOT = Path(__file__).resolve().parents[2]

# Intentionally omit all APIs for capture, synthesis, downloads, and changing settings.
HOST = {
    "android.os.Build": "public class Build{public static class VERSION{public static int SDK_INT=37;}}",
    "android.os.Looper": "public class Looper{public static Looper getMainLooper(){return null;}}",
    "android.os.Handler": """
public class Handler{
    public static Runnable timer,queued;
    public Handler(Looper ignored){}
    public void post(Runnable r){queued=r;}
    public void postDelayed(Runnable r,long ms){if(ms!=8000)throw new AssertionError();timer=r;}
    public void removeCallbacksAndMessages(Object ignored){timer=queued=null;}
}""",
    "android.app.Activity": """
public class Activity{
    public Activity getApplicationContext(){return this;}
    public java.util.concurrent.Executor getMainExecutor(){return Runnable::run;}
}""",
    "android.app.AlertDialog": """
public class AlertDialog{
    public static Runnable dismiss;
    public static class Builder{
        public Builder(Activity a){}
        public Builder setTitle(String s){return this;}public Builder setMessage(String s){return this;}
        public Builder setView(Object v){return this;}public Builder setPositiveButton(String s,Object o){return this;}
        public AlertDialog create(){return new AlertDialog();}public void show(){}
    }
    public void setOnDismissListener(java.util.function.Consumer<Object> c){dismiss=()->c.accept(this);}
    public void show(){}
}""",
    "android.widget.TextView": """
public class TextView{
    public static String report;
    public void setText(String s){report=s;}public void setPadding(int a,int b,int c,int d){}
}""",
    "android.widget.ScrollView": "public class ScrollView{public ScrollView(Object o){}public void addView(Object v){}}",
    "android.content.Intent": """
public class Intent{
    public Intent(String action){}
    public final java.util.Map<String,Object> extras=new java.util.HashMap<>();
    public Intent putExtra(String key,Object value){extras.put(key,value);return this;}
}""",
    "android.speech.RecognizerIntent": """
public class RecognizerIntent{
    public static final String ACTION_RECOGNIZE_SPEECH="query",EXTRA_LANGUAGE_MODEL="model",
        LANGUAGE_MODEL_FREE_FORM="free",EXTRA_LANGUAGE="language",EXTRA_PREFER_OFFLINE="offline";
}""",
    "android.speech.RecognitionSupport": """
import java.util.List;
public record RecognitionSupport(String state){
    public static int reads;
    public List<String> getInstalledOnDeviceLanguages(){
        reads++;
        if("throws".equals(state))throw new IllegalStateException("private host detail");
        return List.of("installed".equals(state)?"EN-us":"en-GB");
    }
    public List<String> getPendingOnDeviceLanguages(){return List.of("pending".equals(state)?"en-US":"fr-FR");}
    public List<String> getSupportedOnDeviceLanguages(){return List.of("supported".equals(state)?"en-US":"de-DE");}
}""",
    "android.speech.RecognitionSupportCallback": """
public interface RecognitionSupportCallback{void onSupportResult(RecognitionSupport s);void onError(int code);}""",
    "android.speech.SpeechRecognizer": """
public class SpeechRecognizer{
    public static RecognitionSupportCallback callback;
    public static boolean reject,reenter;
    public static int destroys;
    public static boolean isOnDeviceRecognitionAvailable(Object c){return true;}
    public static SpeechRecognizer createOnDeviceSpeechRecognizer(Object c){return new SpeechRecognizer();}
    public void checkRecognitionSupport(android.content.Intent i,java.util.concurrent.Executor e,RecognitionSupportCallback cb){
        if(!"en-US".equals(i.extras.get("language"))||!Boolean.TRUE.equals(i.extras.get("offline")))throw new AssertionError();
        callback=cb;
        if(reject)throw new IllegalStateException("private host detail");
    }
    public void destroy(){destroys++;if(reenter)callback.onError(41);}
}""",
    "android.speech.tts.TextToSpeech": """
public class TextToSpeech{
    public static int shutdowns;
    public static final int SUCCESS=0;
    public static class Engine{public static final String KEY_FEATURE_NOT_INSTALLED="missing";}
    public TextToSpeech(Object c,java.util.function.IntConsumer listener){listener.accept(SUCCESS);}
    public static java.util.Set<Voice> inventory=java.util.Set.of(new Voice(java.util.Locale.US,false,false));
    public java.util.Set<Voice> getVoices(){return inventory;}
    public void shutdown(){shutdowns++;}
}""",
    "android.speech.tts.Voice": """
public record Voice(java.util.Locale locale,boolean network,boolean pending,String name){
    public Voice(java.util.Locale locale,boolean network,boolean pending){this(locale,network,pending,"selectable");}
    public String getName(){return name;}
    public java.util.Locale getLocale(){return locale;}
    public java.util.Set<String> getFeatures(){return pending?java.util.Set.of("missing"):java.util.Set.of();}
    public boolean isNetworkConnectionRequired(){return network;}
}""",
    "com.asterion.control.InertInventory": """
class VoiceLanguageSettings{static String locale(Object o){return "en-US";}static String display(String s){return s;}}
class VoiceDialogueService{static Object active;static boolean systemSpeechAllowed(Object o){return false;}}
class DesignSystem{
    static int TEXT;static int dp(Object o,int n){return n;}
    static android.widget.TextView text(Object o,String s,int n,int c,boolean b){return new android.widget.TextView();}
}""",
}


@pytest.fixture(scope="module")
def pack_runner(tmp_path_factory):
    home = os.environ.get("ASTERION_JAVA_HOME", os.environ.get("JAVA_HOME", ""))
    javac = str(Path(home) / "bin/javac") if home else shutil.which("javac")
    java = str(Path(home) / "bin/java") if home else shutil.which("java")
    if not java or not javac or not all(Path(x).is_file() for x in (java, javac)):
        pytest.skip("Set ASTERION_JAVA_HOME to a JDK 17+ for offline inventory tests")
    temp = tmp_path_factory.mktemp("synthetic-offline-inventory")
    sources = [ROOT / "android/app/src/main/java/com/asterion/control/VoicePackReadiness.java",
               ROOT / "android/app/src/main/java/com/asterion/control/VoiceTransportPolicy.java",
               Path(__file__).with_name("VoicePackReadinessTest.java")]
    for qualified, body in HOST.items():
        package, name = qualified.rsplit(".", 1)
        file = temp / package.replace(".", "/") / (name + ".java")
        file.parent.mkdir(parents=True, exist_ok=True)
        file.write_text("package " + package + ";\n" + body, encoding="utf-8")
        sources.append(file)
    subprocess.run([javac, "-cp", str(temp), "-d", str(temp), *sources], check=True, timeout=30)
    return [java, "-cp", str(temp), "com.asterion.control.VoicePackReadinessTest"]


@pytest.mark.parametrize("case", [
    "timeout", "error", "rejected", "reentrant", "null", "throws", "dismissed",
    "installed", "pending", "supported", "other_locale", "tts_timeout",
    "active_session", "voices_mixed", "voices_remote", "voices_empty", "voices_unknown",
    "voices_invalid_only", "voices_valid_and_invalid",
])
def test_pack_terminal_evidence(pack_runner, case):
    result = subprocess.run([*pack_runner, case], text=True, capture_output=True, timeout=10)
    assert result.returncode == 0, result.stdout + result.stderr
