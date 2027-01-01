"""Execute the shipped transition and app-op watcher with inert Android endpoints."""
from pathlib import Path
import shutil
import subprocess
import pytest


def test_passive_overlay_modes_and_permission_revocation(tmp_path):
    javac, java = shutil.which("javac"), shutil.which("java")
    if not javac or not java:
        pytest.skip("JDK is required")
    root = Path(__file__).resolve().parents[2] / "android/app/src/main/java/com/asterion/control"
    src = (root / "ElysiumOverlayService.java").read_text(encoding="utf-8")
    fields = src[src.index("    private AppOpsManager overlayOps;"):src.index("    private final BroadcastReceiver screen=")]
    permission = src[src.index("    private void checkOverlayGrant()"):src.index("    private void showAuthorizedPresence()")]
    transitions = src[src.index("    private boolean applyPassive("):src.index("    private void setQuiet(")]
    hide = src[src.index("    private void hide()"):src.index("    private void hide()") + src[src.index("    private void hide()"):].index("\n    }") + 6]
    f=tmp_path / "ElysiumModeHost.java"
    f.write_text(r"""package com.asterion.control;
class ElysiumModeHost {
    boolean alive=true,registered=true,retiring,passive,screenOn=true;
    static final String CHANNEL="present";static final int NOTICE=8;
    static final class Build{static final class VERSION{static int SDK_INT=31;}}
    static final class Settings{static boolean grant=true;static boolean canDrawOverlays(ElysiumModeHost h){return grant;}}
    static final class AppOpsManager{
        static final String OPSTR_SYSTEM_ALERT_WINDOW="overlay";
        interface OnOpChangedListener{void onOpChanged(String op,String pkg);}
        OnOpChangedListener listener;
        void startWatchingMode(String op,String pkg,OnOpChangedListener next){check(OPSTR_SYSTEM_ALERT_WINDOW.equals(op)&&pkg.equals("control"));listener=next;}
        void stopWatchingMode(OnOpChangedListener old){check(listener==old);listener=null;}
    }
    static final class InputManager{float max=.8f;float getMaximumObscuringOpacityForTouch(){return max;}}
    static final class NotificationChannel{int importance=1;int getImportance(){return importance;}}
    static final class NotificationManager{
        static final int IMPORTANCE_NONE=0;
        boolean enabled=true,fail;int updates;boolean state;
        final NotificationChannel channel=new NotificationChannel();
        boolean areNotificationsEnabled(){return enabled;}NotificationChannel getNotificationChannel(String name){return channel;}
        void notify(int id,boolean p){if(fail)throw new IllegalStateException();updates++;state=p;}
    }
    static final class View{
        static final int GONE=8,IMPORTANT_FOR_ACCESSIBILITY_AUTO=0,IMPORTANT_FOR_ACCESSIBILITY_NO_HIDE_DESCENDANTS=4;
        int role,visibility;boolean isAttachedToWindow(){return true;}
        void setImportantForAccessibility(int access){role=access;}
        void setVisibility(int value){visibility=value;}
    }
    static final class WindowManager{
        static final class LayoutParams{static final int FLAG_NOT_TOUCHABLE=16;int flags=1;float alpha=.95f;}
        int updates;float alpha;int flags;
        void updateViewLayout(View v,LayoutParams l){updates++;alpha=l.alpha;flags=l.flags;}
    }
    static final class Queue{final java.util.ArrayDeque<Runnable> tasks=new java.util.ArrayDeque<>();void post(Runnable r){tasks.add(r);}}
    final Queue ui=new Queue();final AppOpsManager ops=new AppOpsManager();final NotificationManager notices=new NotificationManager();
    final InputManager input=new InputManager();final View presence=new View();final WindowManager windows=new WindowManager();
    final WindowManager.LayoutParams layout=new WindowManager.LayoutParams();
    static final class State{
        int resets;
        void stop(){resets++;}void clear(){resets++;}void invalidate(){resets++;}
    }
    final State floating=new State(),observation=new State(),frames=new State();
    static final class Prefs{
        final java.util.Map<String,Boolean> values=new java.util.HashMap<>();
        Prefs edit(){return this;}Prefs putBoolean(String key,boolean v){values.put(key,v);return this;}void apply(){}
    }
    final Prefs settings=new Prefs();int stops,translationRetirements;
    void clearInitiative(){}void retireScreenTranslation(){translationRetirements++;}
    <T>T getSystemService(Class<T> c){return c.cast(c==InputManager.class?input:c==AppOpsManager.class?ops:notices);}
    String getPackageName(){return "control";}void cancelGesture(boolean restore){}boolean notification(){return passive;}
    void reportInteraction(String name){}void stopSelf(){stops++;}
""" + fields + permission + transitions + hide + r"""
    static void check(boolean affirmed){if(!affirmed)throw new AssertionError();}
    public static void main(String[] args){
        var h=new ElysiumModeHost();h.watchOverlayGrant();
        for(float invalid:new float[]{Float.NaN,Float.NEGATIVE_INFINITY,-.1f,0,1.1f,Float.MIN_VALUE}){
            h.input.max=invalid;check(!h.applyPassive(true)&&h.windows.updates==0);
        }
        h.input.max=.5f;h.notices.enabled=false;check(!h.applyPassive(true));
        h.notices.enabled=true;h.notices.channel.importance=0;check(!h.applyPassive(true));
        h.notices.channel.importance=1;check(h.applyPassive(true)&&h.passive&&h.windows.updates==1&&h.translationRetirements==1);
        check(h.windows.alpha>0&&h.windows.alpha<.5f&&h.windows.flags==17&&h.presence.role==4&&h.notices.state);
        check(h.applyPassive(true)&&h.windows.updates==1);
        check(h.applyPassive(false)&&!h.passive&&h.windows.flags==1&&h.windows.alpha==.95f&&h.presence.role==0&&!h.notices.state);
        check(ElysiumOverlayInput.passiveAlpha(.8f)==.75f);

        h.ops.listener.onOpChanged("overlay","outside");h.ops.listener.onOpChanged("other","control");check(h.ui.tasks.isEmpty());
        h.ops.listener.onOpChanged("overlay","control");h.ui.tasks.remove().run();check(h.stops==0);
        check(h.applyPassive(true));
        Settings.grant=false;h.ops.listener.onOpChanged("overlay",null);h.ui.tasks.remove().run();
        check(h.retiring&&h.presence.visibility==View.GONE&&!h.screenOn&&h.floating.resets==1&&h.observation.resets==1&&
            h.frames.resets==1&&h.settings.values.get("visible")==false&&h.settings.values.get("passive")==false&&h.stops==1);
        check(!h.applyPassive(false));h.ops.listener.onOpChanged("overlay","control");h.ui.tasks.remove().run();check(h.stops==1);
        h.stopWatchingOverlayGrant();check(h.ops.listener==null);
        Settings.grant=true;
        var broken=new ElysiumModeHost();broken.notices.fail=true;check(!broken.applyPassive(true)&&broken.stops==1&&broken.presence.visibility==View.GONE);
    }
}""", encoding="utf-8")
    subprocess.run([javac,"-d",str(tmp_path),str(root / "ElysiumOverlayInput.java"),str(f)],check=True,timeout=30)
    subprocess.run([java,"-cp",str(tmp_path),"com.asterion.control.ElysiumModeHost"],check=True,timeout=15)
