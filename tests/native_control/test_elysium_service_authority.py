"""Exercise the actual service command handler, including replay after process death."""
from pathlib import Path
import os, shutil, subprocess
import pytest
def test_only_foreground_show_can_start_presence(tmp_path):
    java_home=os.environ.get("ASTERION_JAVA_HOME",os.environ.get("JAVA_HOME",""))
    java=str(Path(java_home)/"bin/java") if java_home else shutil.which("java")
    javac=str(Path(java_home)/"bin/javac") if java_home else shutil.which("javac")
    if not java or not javac:pytest.skip("JDK required")
    root=Path(__file__).resolve().parents[2]/"android/app/src/main/java/com/asterion/control"
    src=(root/"ElysiumOverlayService.java").read_text()
    cold=src[src.index("@Override public void onCreate()"):src.index("private void showAuthorizedPresence()")]
    assert "startForeground" not in cold and "addView" not in cold and "runtime=" not in cold
    assert ".setAction(ElysiumOverlayService.SHOW)" in (root/"ControlCognitionActivity.java").read_text()
    handler=src[src.index("    @Override public int onStartCommand("):src.index("    private boolean applyPassive(")].replace("@Override ","")
    code="""class PresenceCommand {
      static final String SHOW="show",HIDE="hide",QUIET="quiet",OBSERVE="observe",INTERACTIVE="interactive";static final int START_NOT_STICKY=2;
      String notificationGeneration="current";boolean registered,retiring,passive;int shows,stops,hides,quiet,samples,modes;
      final Prefs settings=new Prefs();static class Prefs { boolean visible=true;boolean getBoolean(String k,boolean fallback){return "visible".equals(k)?visible:false;}}
      record Uri(String getScheme,String getSchemeSpecificPart){}
      record Intent(String getAction,Uri getData){}
      static class Settings {static boolean granted=true;static boolean canDrawOverlays(PresenceCommand ignored){return granted;}}
      void showAuthorizedPresence(){shows++;registered=true;}void stopSelf(int id){stops++;}void hide(){hides++;}
      void applyPassive(boolean enabled){if(enabled)throw new AssertionError();modes++;passive=false;}
      void setQuiet(boolean q){quiet++;}void observeScreen(){samples++;}
    """+handler+"""
      void send(String cmd,String gen){onStartCommand(cmd==null?null:new Intent(cmd,new Uri("asterion-presence",gen)),0,1);}
      static void check(boolean ok){if(!ok)throw new AssertionError();}
      public static void main(String[] args){PresenceCommand h=new PresenceCommand();
        for(String action:new String[]{HIDE,QUIET,OBSERVE,INTERACTIVE,null})h.send(action,"old");
        check(h.stops==5&&h.shows==0&&h.samples==0&&h.quiet==0&&h.hides==0);
        h.send(SHOW,"");check(h.shows==1);
        for(String action:new String[]{HIDE,QUIET,OBSERVE,INTERACTIVE})h.send(action,"old");
        check(h.shows==1&&h.samples==0&&h.quiet==0&&h.hides==0);
        h.send(OBSERVE,"current");h.send(QUIET,"current");check(h.samples==1&&h.quiet==1);
        h.passive=true;h.send(INTERACTIVE,"old");check(h.modes==0&&h.passive);
        h.send(INTERACTIVE,"current");check(h.modes==1&&!h.passive);
        h.send(INTERACTIVE,"current");check(h.modes==1);
        h.retiring=true;h.send(OBSERVE,"current");check(h.samples==1);h.retiring=false;
        h.settings.visible=false;h.send(OBSERVE,"current");check(h.samples==1);
        h.settings.visible=true;Settings.granted=false;h.send(OBSERVE,"current");check(h.samples==1&&h.hides==1);
      }
    }"""
    path=tmp_path/"PresenceCommand.java";path.write_text(code)
    subprocess.run([javac,"-d",str(tmp_path),str(path)],check=True)
    subprocess.run([java,"-cp",str(tmp_path),"PresenceCommand"],check=True)
