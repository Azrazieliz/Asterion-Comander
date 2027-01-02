"""Execute the Elysium display lifecycle with inert Android power and lock services."""
from pathlib import Path
import shutil
import subprocess

import pytest

ROOT = Path(__file__).resolve().parents[2]
SRC = ROOT / "android/app/src/main/java/com/asterion/control/ElysiumOverlayService.java"


def test_overlay_never_starts_visible_over_a_locked_display(tmp_path):
    javac, java = shutil.which("javac"), shutil.which("java")
    if not javac or not java:
        pytest.skip("JDK is required")
    service = SRC.read_text(encoding="utf-8")
    fields = service[service.index("    private boolean alive,"):service.index("    private Interaction lastInteraction;")]
    receiver = service[service.index("    private final BroadcastReceiver screen="):
                       service.index("    @Override public void onCreate()")]
    source = tmp_path / "ElysiumDisplayHost.java"
    source.write_text(r"""class ElysiumDisplayHost {
    static final class Context {}
    record Intent(String action){
        static final String ACTION_SCREEN_OFF="off",ACTION_SCREEN_ON="on",ACTION_USER_PRESENT="present";
        String getAction(){return action;}
    }
    abstract static class BroadcastReceiver{public abstract void onReceive(Context context,Intent intent);}
    static final class NotificationManager{static final String ACTION_INTERRUPTION_FILTER_CHANGED="dnd";}
    static final class PowerManager{
        boolean interactive; boolean isInteractive(){return interactive;}
    }
    static final class KeyguardManager{
        boolean locked,device;boolean isKeyguardLocked(){return locked;} boolean isDeviceLocked(){return device;}
    }
    static final class View{static final int VISIBLE=0,GONE=8;}
    static final class Presence{
        int visibility=View.GONE,clears;
        void setVisibility(int state){visibility=state;}
        void bindSnapshot(Object snapshot,boolean quiet){if(snapshot!=null)throw new AssertionError();clears++;}
    }
    static final class Observation{
        boolean active;void start(){active=true;}void stop(){active=false;}
    }
    static final class FrameGate{int invalidations;void invalidate(){invalidations++;}}
    PowerManager power=new PowerManager();
    KeyguardManager lock=new KeyguardManager();
    <T>T getSystemService(Class<T> type){return type.cast(type==PowerManager.class?power:lock);}
    final Presence presence=new Presence();
    static final class Floating{void clear(){}}
    final Floating floating=new Floating();
    final Observation observation=new Observation();
    final FrameGate frames=new FrameGate();
    static final class Settings{boolean getBoolean(String name,boolean otherwise){return otherwise;}}
    final Settings settings=new Settings();
    static final class Runtime{boolean foreground;void setOverlayResourceForeground(Object exact,boolean visible){foreground=visible;}}
    final Runtime runtime=new Runtime();
    void retireWorkerPresence(){}
    int reads,layouts,cancels,translationRetirements,initiativeRetirements;
    boolean initiativeAllowed;
    boolean initiativeEligible(){return initiativeAllowed;}
    void clearInitiative(){initiativeRetirements++;}
    void retireScreenTranslation(){translationRetirements++;}
    void refresh(){if(screenOn)reads++;}
    void reposition(){layouts++;}
    void cancelGesture(boolean restore){if(restore)cancels++;}
""" + fields + receiver + r"""
    void event(String action){screen.onReceive(new Context(),new Intent(action));}
    static void check(boolean ok,String label){if(!ok)throw new AssertionError(label);}
    public static void main(String[] args){
        var host=new ElysiumDisplayHost();
        check(!host.screenOn,"new service must not assume a visible display");
        host.registered=true;
        host.event(Intent.ACTION_SCREEN_ON);
        check(!host.screenOn,"noninteractive wake must not show presence");
        host.power.interactive=true;host.lock.locked=true;
        host.event(Intent.ACTION_SCREEN_ON);
        check(!host.screenOn&&host.reads==0,"keyguard not yet dismissed");
        host.lock.locked=false;host.lock.device=true;
        host.event(Intent.ACTION_USER_PRESENT);
        check(!host.screenOn&&host.presence.visibility==View.GONE,"device remains locked");
        host.lock.device=false;
        host.event(Intent.ACTION_USER_PRESENT);
        check(host.screenOn&&host.observation.active&&host.reads==1&&host.presence.visibility==View.VISIBLE&&host.runtime.foreground,
            "actual unlock reveals presence");
        host.event(Intent.ACTION_USER_PRESENT);
        check(host.reads==1,"duplicate unlock must not restart manifestation");

        int cues=host.initiativeRetirements;
        host.event(NotificationManager.ACTION_INTERRUPTION_FILTER_CHANGED);
        check(host.initiativeRetirements==cues+1,"DND revokes private initiative cue");
        host.event(Intent.ACTION_SCREEN_OFF);
        check(!host.screenOn&&!host.observation.active&&host.presence.visibility==View.GONE&&!host.runtime.foreground&&
            host.cancels>=1&&host.frames.invalidations>=1&&host.presence.clears>=1&&host.translationRetirements>=1,"screen off discards the frame and translation");
        host.event(Intent.ACTION_SCREEN_ON);
        check(host.screenOn&&host.reads==2,"no-keyguard wake does not require user-present signal");
        host.lock=null;host.event(Intent.ACTION_USER_PRESENT);
        check(!host.screenOn&&!host.observation.active&&host.presence.visibility==View.GONE,"missing lock service fails closed");
        host.lock=new KeyguardManager();host.power=null;host.event(Intent.ACTION_SCREEN_ON);
        check(!host.screenOn&&host.reads==2,"missing power service fails closed");
        host.power=new PowerManager();host.power.interactive=true;host.retiring=true;
        host.event(Intent.ACTION_USER_PRESENT);
        check(!host.screenOn&&host.reads==2&&host.presence.visibility==View.GONE,"retired service cannot flash on unlock");
    }
}
""", encoding="utf-8")
    subprocess.run([javac, "-d", str(tmp_path), str(source)], check=True)
    subprocess.run([java, "-cp", str(tmp_path), "ElysiumDisplayHost"], check=True)
    launch = service[service.index("    @Override public void onCreate()"):
                     service.index("    /** One stream owns")]
    assert launch.index("presence.setVisibility(View.GONE)") < launch.index("windows.addView(presence,layout)")
    assert launch.index("registered=true") < launch.index("setScreenAvailable(displayReady())")
    assert "filter.addAction(Intent.ACTION_SCREEN_ON)" in launch
    requests = service[service.index("    private void observeScreen()"):service.index("    private void openWorkspace()")]
    assert requests.count("displayReady()") == 3  # admission, native sample and presentation
