"""Execute MainActivity's wake and live voice presentation against synthetic receipts only."""
import os
from pathlib import Path
import shutil
import subprocess

import pytest

ROOT = Path(__file__).resolve().parents[2]


def _host():
    home = os.environ.get("ASTERION_JAVA_HOME", os.environ.get("JAVA_HOME", ""))
    javac = str(Path(home) / "bin/javac") if home else shutil.which("javac")
    java = str(Path(home) / "bin/java") if home else shutil.which("java")
    jar = os.environ.get("ASTERION_JSON_JAR", "")
    if not javac or not java or not all(Path(x).is_file() for x in (javac, java, jar)):
        pytest.skip("Set ASTERION_JAVA_HOME and ASTERION_JSON_JAR for host voice presentation")

    main = (ROOT / "android/app/src/main/java/com/asterion/control/MainActivity.java").read_text()
    return main, javac, java, jar


def test_wake_status_and_owner_actions(tmp_path):
    main, javac, java, jar = _host()
    shared = main.split("  private String observedAudioTime(", 1)[1].split("\n  }", 1)[1]
    helper, settings = shared.split("  private void showVoiceSettingsWorkspace(){", 1)
    settings = settings.split('    if(running)page.row("activity","Live voice session"', 1)[0]
    audio = shared.split('audio.setText("Microphone permission: ', 1)[1].split(';\n        timings.setText(', 1)[0]
    source = r'''
import org.json.JSONObject;
public class MainActivity {
    static boolean requested=true, paused, granted=true;
    boolean remoteHostResumed=true,destroyed;
    void toast(String message){}
    static String label, action;
    static Runnable retry, pause, savePause, resume;
    static JSONObject receipt;
    static class Manifest { static class permission {static String RECORD_AUDIO="fixture";} }
    static class PackageManager {static int PERMISSION_GRANTED=0;}
    int checkSelfPermission(String ignored){return granted?0:-1;}
    static class VoiceDialogueService {
        static VoiceDialogueService active=new VoiceDialogueService();
        static boolean wakeRequested(MainActivity a){return requested;}
        static boolean wakePaused(MainActivity a){return paused;}
        JSONObject wakeDisplay()throws Exception {return report();}
        JSONObject report()throws Exception {if(receipt==null)throw new Exception();return receipt;}
    }
    static class DesignSystem {static int TEXT;}
    static class OwnerWorkspace {
        Object body;OwnerWorkspace dialog=this;
        OwnerWorkspace(MainActivity a,String title){} void dismiss(){} void gap(int x){} void heading(String s){}
        boolean isShowing(){return true;}
        String text(String s,int size,int style,boolean emphasis){return s;}
        void add(Object target,String s){label=s;}
        void row(String icon,String name,String hint,Runnable click){
            if(name.equals("Retry wake listening"))retry=click;
            if(name.equals("Pause wake listening"))pause=click;
            if(name.equals("Retry saving pause"))savePause=click;
            if(name.equals("Resume wake listening"))resume=click;
        }
    }
    void setWakeListeningFromOwner(boolean value){action=value?"pause":"resume";}
    ''' + helper + "\n    void settings(){" + settings + r'''
    }
    String live(JSONObject r){return (""+ "Microphone permission: ''' + audio + r''';}
    void check(String saved,String status){
        label=action="";retry=pause=savePause=resume=null;
        settings();
        String expected="Saved wake setting: "+saved+"\nWake listening: "+status;
        if(!label.equals(expected)||!action.isEmpty())throw new AssertionError("Settings: "+label);
        if(receipt!=null&&VoiceDialogueService.active!=null&&!live(receipt).contains(expected))
            throw new AssertionError("Live: "+live(receipt));
    }
    public static void main(String[] args)throws Exception{
        MainActivity a=new MainActivity();
        receipt=new JSONObject().put("enabled",true).put("wake_requested",true).put("microphone_permission",true)
            .put("always_listening_enabled",false).put("wake_blocked_for_permission",true)
            .put("ambient_recognizer_active",true).put("microphone_active",true);
        a.check("On","Blocked: check microphone access");
        if(retry==null||pause==null||a.live(receipt).contains("Listening: Active"))
            throw new AssertionError("Blocked wake must offer retry and pause, never claim capture");
        VoiceDialogueService first=VoiceDialogueService.active;
        VoiceDialogueService.active=new VoiceDialogueService();retry.run();VoiceDialogueService.active=first;
        paused=true;retry.run();paused=false;
        if(!action.isEmpty())throw new AssertionError("Stale settings rearmed another session");
        retry.run();if(!action.equals("resume"))throw new AssertionError("Wrong retry action");
        pause.run();if(!action.equals("pause"))throw new AssertionError("Wrong pause action");
        granted=false;receipt.put("microphone_permission",false);
        a.check("On","Blocked: microphone permission missing");
        if(retry!=null||a.live(receipt).contains("Listening: Active"))throw new AssertionError("Unverified mic");
        granted=true;receipt.put("microphone_permission",true).put("wake_blocked_for_permission",false)
            .put("always_listening_enabled",true);
        a.check("On","Listening");
        if(retry!=null)throw new AssertionError("Unexpected retry action");
        receipt.put("ambient_recognizer_active",false);a.check("On","Not currently listening");
        if(!a.live(receipt).contains("Listening: Active"))throw new AssertionError("Hidden foreground mic");
        receipt.put("always_listening_enabled",false);a.check("On","Not active");
        receipt.put("wake_blocked_for_permission",true);a.check("On","Blocked: check microphone access");
        Runnable olderRetry=retry;
        receipt.put("wake_paused_by_owner",true).put("wake_pause_persistence_unconfirmed",true);
        olderRetry.run();
        if(!action.isEmpty())throw new AssertionError("A prior permission retry overrode the session-only pause");
        for(boolean memoryOnly:new boolean[]{false,true}){
            paused=memoryOnly;a.check("Unconfirmed","Paused for this session only");
            if(savePause==null||resume==null||pause!=null||retry!=null)
                throw new AssertionError("Session pause must offer persistence retry and explicit resume only");
            VoiceDialogueService.active=new VoiceDialogueService();savePause.run();resume.run();VoiceDialogueService.active=first;
            receipt.put("wake_pause_persistence_unconfirmed",false);savePause.run();resume.run();
            if(!action.isEmpty())throw new AssertionError("Stale pause actions changed a later session or decision");
            receipt.put("wake_pause_persistence_unconfirmed",true);
            savePause.run();if(!action.equals("pause"))throw new AssertionError("Save retry rearmed listening");
            resume.run();if(!action.equals("resume"))throw new AssertionError("Resume did not request explicit consent");
        }
        granted=false;receipt.put("microphone_permission",false);
        a.check("Unconfirmed","Paused for this session only");
        if(resume!=null||retry!=null||savePause==null)throw new AssertionError("Missing permission must still allow saving pause");
        savePause.run();if(!action.equals("pause"))throw new AssertionError("Missing permission rearmed wake");
        granted=true;receipt.put("microphone_permission",true);
        receipt.put("wake_pause_persistence_unconfirmed",false).put("wake_blocked_for_permission",false);
        a.check("Paused","Off");if(savePause!=null)throw new AssertionError("Saved pause still presented as transient");
        paused=false;receipt.put("wake_paused_by_owner",false);
        receipt.put("enabled",false);a.check("On","Session ending");
        receipt=null;a.check("On","Status unavailable");
        VoiceDialogueService.active=null;a.check("On","Service not running");
        paused=true;a.check("Paused","Off");
        paused=requested=false;a.check("Off","Off");
    }
}
'''
    file = tmp_path / "MainActivity.java"
    file.write_text(source)
    subprocess.run([javac, "-cp", jar, str(file)], check=True, timeout=30)
    result = subprocess.run([java, "-cp", str(tmp_path)+os.pathsep+jar, "MainActivity"],
                            text=True, capture_output=True, timeout=10)
    assert result.returncode == 0, result.stdout + result.stderr


@pytest.fixture(scope="module")
def live_dialog(tmp_path_factory):
    main, javac, java, jar = _host()
    tmp = tmp_path_factory.mktemp("voice_dialog")
    # Execute the entire production dialog, including its refresh and dismissal
    # callbacks. No Android classes, Handler threads, speech or owner data.
    methods = "\n".join(
        main[main.index("  private " + sig):].split("\n  }", 1)[0] + "\n  }"
        for sig in ("String observedAudioTime(", "static boolean sessionOnlyWakePause(",
                    "static String wakeStatus(", "void showVoiceAnswerStatus(")
    )
    source = r'''
import org.json.JSONObject;
import java.util.ArrayList;
public class MainActivity {
    static boolean destroyed, settingsLost;
    static Runnable reviewClick;
    static VoiceDialogueService reviewed;
    static int reviewCalls;
    static JSONObject receipt;
    static final ArrayList<TextView> fields=new ArrayList<>();
    static final ArrayList<LinearLayout> actions=new ArrayList<>();
    static final Handler handler=new Handler();
    static final AlertDialog dialog=new AlertDialog();
    static void require(boolean good,String message){if(!good)throw new AssertionError(message);}
    static class Handler {
        Runnable pending;
        void postDelayed(Runnable next,int ms){require(pending==null&&ms==500,"Duplicate refresh");pending=next;}
        void removeCallbacks(Runnable item){if(item==pending)pending=null;}
        void tick(){Runnable task=pending;pending=null;require(task!=null,"Missing refresh");task.run();}
    }
    static class VoiceDialogueService {
        static VoiceDialogueService active=new VoiceDialogueService();
        boolean unavailable, replaced;
        static boolean wakeRequested(MainActivity a){if(settingsLost)throw new IllegalStateException("private settings");return false;}
        static boolean wakePaused(MainActivity a){return false;}
        JSONObject wakeDisplay()throws Exception{return report();}
        JSONObject report()throws Exception{
            if(replaced)active=new VoiceDialogueService();
            if(unavailable)throw new Exception("private provider failure");
            return receipt;
        }
        void acknowledge(String id){throw new AssertionError("Unexpected acknowledgment");}
        void interruptAudioFromOwner(){throw new AssertionError("Unexpected interrupt");}
    }
    static class DesignSystem {static int TEXT,MUTED,WARNING;static int dp(MainActivity a,int n){return n;}}
    static class View {static int VISIBLE=0,GONE=8;}
    static class TextView extends View {String text="";void setText(String s){text=s;}}
    static class LinearLayout extends View {
        int visibility;
        void setPadding(int... n){} void setVisibility(int value){visibility=value;}
    }
    static class android {static class widget {static class ScrollView {
        ScrollView(MainActivity a){} void addView(Object v){}
    }}}
    interface Action {void accept(Object ignored);}
    static class AlertDialog {
        static int BUTTON_NEUTRAL;
        boolean showing,enabled;
        Action onShow,onDismiss;
        static class Builder {
            Builder(MainActivity a){} Builder setTitle(String s){return this;} Builder setView(Object v){return this;}
            Builder setPositiveButton(String s,Object a){return this;} Builder setNeutralButton(String s,Object a){return this;}
            AlertDialog create(){return dialog;}
        }
        AlertDialog getButton(int n){return this;} void setEnabled(boolean value){enabled=value;}
        void setOnClickListener(Action a){} void setOnShowListener(Action a){onShow=a;} void setOnDismissListener(Action a){onDismiss=a;}
        boolean isShowing(){return showing;} void show(){showing=true;onShow.accept(null);}
        void dismiss(){showing=false;onDismiss.accept(null);}
    }
    LinearLayout v(){return new LinearLayout();}
    TextView t(String s,int n,int style,boolean emph){TextView t=new TextView();fields.add(t);return t;}
    void wide(Object a,Object b){} void gap(Object a,int n){} void toast(String s){}
    void button(LinearLayout row,String title,String icon,boolean mode,Runnable action){
        actions.add(row);if(title.equals("Review saved voice request"))reviewClick=action;
    }
    void reviewRetainedVoiceRequest(){reviewed=VoiceDialogueService.active;reviewCalls++;}
''' + methods + r'''
    static String visible(){
        StringBuilder all=new StringBuilder();for(TextView field:fields)all.append(field.text).append('\n');return all.toString();
    }
    static void controls(boolean live){
        require(dialog.enabled==(live&&receipt.optBoolean("audio_interruptible")),"Interrupt action inconsistent");
        require(actions.size()==2&&actions.get(0).visibility==(live&&receipt.optBoolean("answer_pending_ack")?View.VISIBLE:View.GONE)
            &&actions.get(1).visibility==(live&&receipt.optBoolean("retained_voice_review_available")?View.VISIBLE:View.GONE),
            "Stale action");
    }
    static JSONObject sample(String tag,String mode)throws Exception{
        boolean processing=mode.equals("replacement_during_report")||mode.equals("lost_settings");
        boolean review=mode.equals("stopping")||mode.equals("replacement")||mode.startsWith("review_");
        return new JSONObject().put("enabled",true).put("phase",processing?"processing":review?"failed":"answered")
            .put("owner_voice_route","native").put("last_voice_dispatch",tag+" dispatch")
            .put("question",tag+" prompt").put("question_id",tag+" id").put("transcript",tag+" transcript")
            .put("on_device_recognition",true).put("answer_pending_ack",!processing&&!review)
            .put("audio_interruptible",processing).put("retained_voice_review_available",review)
            .put("error",review?tag+" warning":"")
            .put("audio_timing",new JSONObject().put("speaker_start_ms",tag.equals("previous")?712:41));
    }
    public static void main(String[] args)throws Exception{
        String mode=args[0];
        receipt=sample("previous",mode);
        new MainActivity().showVoiceAnswerStatus();controls(true);
        require(visible().contains("previous transcript")&&visible().contains("712 ms")
            &&visible().contains("Engine reported"),"Initial live status missing");
        VoiceDialogueService first=VoiceDialogueService.active;
        switch(mode){
            case "dismiss":dialog.dismiss();require(handler.pending==null,"Dismissed dialog still polling");return;
            case "review_current":case "review_replaced":case "review_ended":
                if(mode.equals("review_replaced"))VoiceDialogueService.active=new VoiceDialogueService();
                if(mode.equals("review_ended"))VoiceDialogueService.active=null;
                // Simulate an owner tap between refreshes, not a second render.
                reviewClick.run();
                if(mode.equals("review_current"))require(reviewCalls==1&&reviewed==first,"Lost current review action");
                else require(reviewCalls==0,"A stale dialog entered review for a different session or offline record");
                return;
            case "end":VoiceDialogueService.active=null;break;
            case "replacement":VoiceDialogueService.active=new VoiceDialogueService();break;
            case "replacement_during_report":first.replaced=true;break;
            case "replacement_during_error":first.replaced=true;first.unavailable=true;break;
            case "stopping":receipt.put("enabled",false).put("phase","stopping");break;
            case "lost_report":first.unavailable=true;break;
            case "lost_enabled":receipt.remove("enabled");break;
            case "lost_settings":settingsLost=true;break;
            case "inventory_unknown":case "inventory_absent":
                boolean known=mode.equals("inventory_absent");
                receipt.put("on_device_recognition",known?Boolean.FALSE:JSONObject.NULL);
                handler.tick();controls(true);
                require(visible().contains("previous transcript")&&visible().contains(
                    "Offline recognition available: "+(known?"Engine unavailable":"Not verified")),
                    "Inventory uncertainty was confused with absence or lost independent evidence");
                receipt.put("on_device_recognition",true);handler.tick();
                require(visible().contains("Engine reported"),"Engine recovery missing");return;
            default:throw new AssertionError(mode);
        }
        handler.tick();controls(false);
        require(!visible().contains("previous")&&!visible().contains("712 ms")&&!visible().contains("private")
            &&!visible().contains("Assistant route:")&&!visible().contains("Actual audio timing"),
            "Old or private state survived invalidation: "+visible());
        if(mode.startsWith("lost_")){
            require(visible().contains("temporarily unavailable"),"Lost observation was reported as session end");
            first.unavailable=false;settingsLost=false;receipt=sample("current",mode);handler.tick();controls(true);
            require(visible().contains("current transcript")&&visible().contains("41 ms")&&!visible().contains("previous"),
                "Fresh status did not recover cleanly");
        }else require(handler.pending==null&&visible().contains(mode.equals("stopping")?"Session ending":"Session ended"),
            "Inactive session kept polling or looked live");
    }
}
'''
    file = tmp / "MainActivity.java"
    file.write_text(source)
    subprocess.run([javac, "-cp", jar, str(file)], check=True, timeout=30)
    return [java, "-cp", str(tmp)+os.pathsep+jar, "MainActivity"]


@pytest.mark.parametrize("event", [
    "end", "replacement", "replacement_during_report", "replacement_during_error", "stopping",
    "lost_report", "lost_settings", "lost_enabled",
    "inventory_unknown", "inventory_absent", "dismiss", "review_current", "review_replaced", "review_ended",
])
def test_live_voice_dialog(live_dialog, event):
    result = subprocess.run([*live_dialog, event], text=True, capture_output=True, timeout=10)
    assert result.returncode == 0, result.stdout + result.stderr
