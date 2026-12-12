"""Execute MainActivity's wake presentation against synthetic status receipts only."""
import os
from pathlib import Path
import shutil
import subprocess

import pytest

ROOT = Path(__file__).resolve().parents[2]


def test_wake_status_and_owner_actions(tmp_path):
    home = os.environ.get("ASTERION_JAVA_HOME", os.environ.get("JAVA_HOME", ""))
    javac = str(Path(home) / "bin/javac") if home else shutil.which("javac")
    java = str(Path(home) / "bin/java") if home else shutil.which("java")
    jar = os.environ.get("ASTERION_JSON_JAR", "")
    if not javac or not java or not all(Path(x).is_file() for x in (javac, java, jar)):
        pytest.skip("Set ASTERION_JAVA_HOME and ASTERION_JSON_JAR for host voice presentation")

    main = (ROOT / "android/app/src/main/java/com/asterion/control/MainActivity.java").read_text()
    shared = main.split("  private String observedAudioTime(", 1)[1].split("\n  }", 1)[1]
    helper, settings = shared.split("  private void showVoiceSettingsWorkspace(){", 1)
    settings = settings.split('    if(running)page.row("activity","Live voice session"', 1)[0]
    audio = shared.split('audio.setText("Microphone permission: ', 1)[1].split(';\n        timings.setText(', 1)[0]
    source = r'''
import org.json.JSONObject;
public class MainActivity {
    static boolean requested=true, paused, granted=true;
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
        JSONObject report()throws Exception {if(receipt==null)throw new Exception();return receipt;}
    }
    static class DesignSystem {static int TEXT;}
    static class OwnerWorkspace {
        Object body;OwnerWorkspace dialog=this;
        OwnerWorkspace(MainActivity a,String title){} void dismiss(){} void gap(int x){} void heading(String s){}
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
