"""Run Voice settings and its real callbacks against inert views and Boolean status."""
import os
from pathlib import Path
import shutil
import subprocess

import pytest


@pytest.fixture(scope="module")
def workspace(tmp_path_factory):
    home = os.environ.get("ASTERION_JAVA_HOME", os.environ.get("JAVA_HOME", ""))
    java = str(Path(home) / "bin/java") if home else shutil.which("java")
    javac = str(Path(home) / "bin/javac") if home else shutil.which("javac")
    jar = os.environ.get("ASTERION_JSON_JAR", "")
    if not java or not javac or not all(Path(x).is_file() for x in (java, javac, jar)):
        pytest.skip("Set ASTERION_JAVA_HOME and ASTERION_JSON_JAR for Voice settings tests")
    source = (Path(__file__).resolve().parents[2] /
              "android/app/src/main/java/com/asterion/control/MainActivity.java").read_text(encoding="utf-8")
    settings = source[source.index("  private static boolean sessionOnlyWakePause("):
                      source.index("  private void requestVoiceStop(")]
    temp = tmp_path_factory.mktemp("voice-settings")
    file = temp / "MainActivity.java"
    file.write_text(BORDERS + settings + CASES, encoding="utf-8")
    subprocess.run([javac, "-cp", jar, str(file)], check=True, timeout=30)
    return [java, "-cp", str(temp) + os.pathsep + jar, "MainActivity"]


@pytest.mark.parametrize("event", [
    "refresh", "ended", "replaced", "revoked", "lost_evidence", "lost_permission",
    "owner_stopped", "pause_changed", "later_pause", "blocked", "destroyed", "background",
    "tap_after_stop", "tap_after_replacement", "tap_after_revocation", "tap_after_change",
    "tap_after_dismiss", "tap_after_reopen", "tap_during_replacement", "tap_during_revocation",
    "tap_enable_replaced", "tap_pause", "tap_resume", "tap_retry", "tap_enable",
    "tap_no_permission", "tap_no_service", "tap_unconfirmed", "tap_save_pause",
    "tap_retry_stale", "tap_live_stale", "tap_turn_off", "dismiss", "reopen", "no_diagnostics",
    "tap_after_close_stop", "tap_after_close_revoked", "tap_after_close_replaced",
    "tap_after_close_reopen", "tap_live_close_replaced", "tap_background", "initial_permission_error",
])
def test_voice_settings(workspace, event):
    result = subprocess.run([*workspace, event], text=True, capture_output=True, timeout=10)
    assert result.returncode == 0, result.stdout + result.stderr


BORDERS = r'''
import org.json.JSONObject;
import java.util.HashMap;
public class MainActivity {
    static boolean requested=true, paused, granted=true, unavailable, permissionLost;
    static boolean blocked, ambient=true, stopping, uncertain, switchOnRead, revokeOnRead;
    static int reports, calls;
    static String action="";
    boolean destroyed,remoteHostResumed=true;
    boolean isFinishing(){return false;} boolean isDestroyed(){return destroyed;}
    static class Manifest {static class permission {static String RECORD_AUDIO="synthetic";}}
    static class PackageManager {static int PERMISSION_GRANTED=0;}
    int checkSelfPermission(String ignored){
        if(permissionLost)throw new IllegalStateException("private permission diagnostic");
        return granted?0:-1;
    }
    static class VoiceDialogueService {
        static VoiceDialogueService active=new VoiceDialogueService();
        static boolean wakeRequested(MainActivity a){return requested;}
        static boolean wakePaused(MainActivity a){return paused;}
        static boolean nativeOwnerRoute(MainActivity a){return true;}
        static boolean systemSpeechAllowed(MainActivity a){return false;}
        JSONObject report()throws Exception {reports++;return wakeDisplay();}
        JSONObject wakeDisplay()throws Exception {
            if(unavailable)throw new Exception("private provider diagnostic");
            JSONObject r=new JSONObject().put("enabled",!stopping).put("wake_requested",requested)
                .put("wake_paused_by_owner",paused||uncertain).put("wake_pause_persistence_unconfirmed",uncertain)
                .put("microphone_permission",granted).put("wake_blocked_for_permission",blocked)
                .put("always_listening_enabled",requested&&!paused&&!uncertain&&granted&&!blocked)
                .put("ambient_recognizer_active",ambient).put("microphone_active",ambient);
            if(switchOnRead)active=new VoiceDialogueService();
            if(revokeOnRead)granted=false;
            return r;
        }
    }
    static class PendingVoiceStore {
        static boolean hasSaved(MainActivity a){return false;}
        static boolean hasNativeClaim(MainActivity a){return false;}
    }
    static class VoiceLanguageSettings {
        static String locale(MainActivity a){return "fixture";}
        static void show(MainActivity a,Runnable r){throw new AssertionError();}
    }
    static class DesignSystem {static int TEXT;}
    static class TextView {String value;void setText(String s){value=s;}String getText(){return value;}}
    static class Dialog {
        boolean visible;
        Runnable closing=()->{};
        java.util.function.Consumer<Object> dismiss;
        void setOnDismissListener(java.util.function.Consumer<Object> f){dismiss=f;}
        boolean isShowing(){return visible;}
        void dismiss(){if(!visible)return;visible=false;if(dismiss!=null)dismiss.accept(null);closing.run();}
    }
    static class OwnerWorkspace {
        final Dialog dialog=new Dialog();final Object body=new Object();final TextView label=new TextView();
        final HashMap<String,Runnable> buttons=new HashMap<>();
        OwnerWorkspace(MainActivity a,String title){a.page=this;}
        void heading(String s){} void gap(int x){} void show(){dialog.visible=true;}
        TextView text(String s,int size,int style,boolean emphasis){label.setText(s);return label;}
        void add(Object target,TextView v){}
        void row(String icon,String name,String hint,Runnable click){buttons.put(name,click);}
    }
    static class Handler {
        final java.util.Set<Runnable> pending=new java.util.HashSet<>();
        boolean postDelayed(Runnable next,long ms){require(ms>0&&pending.add(next),"Duplicate timer");return true;}
        void removeCallbacks(Runnable item){pending.remove(item);}
        void tick(){for(Runnable old:java.util.Set.copyOf(pending)){pending.remove(old);old.run();}}
    }
    final Handler handler=new Handler();OwnerWorkspace page;
    void toast(String text){require(!text.contains("private"),"Diagnostic leaked to owner");}
    void requestVoiceStop(){record("stop");}void showVoiceAnswerStatus(){record("live");}
    void showOwnerVoiceRoute(){throw new AssertionError();}void showVoicePrivacy(){throw new AssertionError();}
    void reviewRetainedVoiceRequest(){throw new AssertionError();}
    void setWakeListeningFromOwner(boolean pause){record(pause?"pause":"resume");}
    static void record(String name){calls++;action=name;}
    static void require(boolean value,String reason){if(!value)throw new AssertionError(reason);}
'''


CASES = r'''
    void exercise(String event){
        if(event.equals("initial_permission_error")){
            permissionLost=true;showVoiceSettingsWorkspace();
            require(page==null&&calls==0&&handler.pending.isEmpty(),"Unreadable permission opened settings");return;
        }
        paused=event.startsWith("tap_after_")||event.startsWith("tap_during_")||event.equals("tap_resume")
                ||event.equals("tap_no_service")||event.equals("tap_unconfirmed");
        if(event.startsWith("tap_enable")||event.equals("tap_no_permission"))requested=false;
        if(!requested||event.equals("tap_no_service"))VoiceDialogueService.active=null;
        if(event.equals("tap_no_permission"))granted=false;
        blocked=event.startsWith("tap_retry");
        uncertain=event.equals("tap_save_pause")||event.equals("tap_unconfirmed");
        showVoiceSettingsWorkspace();
        OwnerWorkspace old=page;
        require(old.dialog.isShowing()&&calls==0,"Unexpected initial action");
        if(event.startsWith("tap_")){
            String button=event.equals("tap_turn_off")?"Turn off voice":event.equals("tap_save_pause")?
                "Retry saving pause":event.startsWith("tap_live_")?"Live voice session":blocked?
                "Retry wake listening":paused?"Resume wake listening":requested?"Pause wake listening":"Enable wake listening";
            Runnable tap=old.buttons.get(button);require(tap!=null,"Missing "+button);
            String expected="";
            switch(event){
                case "tap_after_stop":requested=paused=false;VoiceDialogueService.active=null;break;
                case "tap_after_replacement":case "tap_enable_replaced":case "tap_live_stale":
                    VoiceDialogueService.active=new VoiceDialogueService();break;
                case "tap_after_revocation":granted=false;break;
                case "tap_after_change":paused=false;break;
                case "tap_after_dismiss":old.dialog.dismiss();break;
                case "tap_after_reopen":showVoiceSettingsWorkspace();break;
                case "tap_during_replacement":switchOnRead=true;break;
                case "tap_during_revocation":revokeOnRead=true;break;
                case "tap_after_close_stop":old.dialog.closing=()->{requested=paused=false;VoiceDialogueService.active=null;};break;
                case "tap_after_close_revoked":old.dialog.closing=()->granted=false;break;
                case "tap_after_close_replaced":case "tap_live_close_replaced":
                    old.dialog.closing=()->VoiceDialogueService.active=new VoiceDialogueService();break;
                case "tap_after_close_reopen":old.dialog.closing=this::showVoiceSettingsWorkspace;break;
                case "tap_background":remoteHostResumed=false;break;
                case "tap_retry_stale":uncertain=true;break;
                case "tap_turn_off":expected="stop";break;
                case "tap_pause":case "tap_save_pause":expected="pause";break;
                default:expected="resume";
            }
            tap.run();require(calls==(expected.isEmpty()?0:1)&&action.equals(expected),
                "Stale or missing action: expected "+expected+", actual "+action);return;
        }
        require(old.label.value.endsWith(": Listening"),"No initial listening indicator");
        switch(event){
            case "refresh":
                ambient=false;handler.tick();
                require(old.dialog.isShowing()&&old.label.value.endsWith(": Not currently listening"),"Stale active banner");
                ambient=true;handler.tick();require(old.label.value.endsWith(": Listening"),"Did not refresh");return;
            case "no_diagnostics":handler.tick();handler.tick();require(reports==0,"Polled full diagnostic report");return;
            case "ended":stopping=true;break;
            case "replaced":VoiceDialogueService.active=new VoiceDialogueService();break;
            case "revoked":granted=false;break;
            case "lost_evidence":unavailable=true;break;
            case "lost_permission":permissionLost=true;break;
            case "owner_stopped":requested=false;VoiceDialogueService.active=null;break;
            case "pause_changed":paused=true;break;
            case "later_pause":uncertain=true;break;
            case "blocked":blocked=true;break;
            case "destroyed":destroyed=true;break;
            case "background":remoteHostResumed=false;break;
            case "dismiss":old.dialog.dismiss();break;
            case "reopen":
                var stale=java.util.Set.copyOf(handler.pending);
                showVoiceSettingsWorkspace();for(Runnable r:stale)r.run();
                require(!old.dialog.isShowing()&&page.dialog.isShowing()&&handler.pending.size()==1,
                        "A replaced page survived or interfered with a newer view");return;
        }
        handler.tick();require(!old.dialog.isShowing()&&handler.pending.isEmpty()&&calls==0,
                "Obsolete Voice settings survived "+event);
    }
    public static void main(String[] args){new MainActivity().exercise(args[0]);}
}
'''
