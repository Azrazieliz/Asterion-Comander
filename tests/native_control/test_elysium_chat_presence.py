"""Foreground shared Elysium frame ownership; fake runtime/Handler for lifecycle only.
This does not qualify emotional intelligence or physical Android appearance."""
from pathlib import Path
import os,shutil,subprocess,tempfile,unittest
SRC=Path(__file__).resolve().parents[2]/'android/app/src/main/java/com/asterion/control'
class ChatPresence(unittest.TestCase):
    def test_exact_foreground_frame_scope_and_observer_retirement(self):
        home=os.environ.get('ASTERION_JAVA_HOME') or os.environ.get('JAVA_HOME')
        javac=str(Path(home)/'bin/javac') if home else shutil.which('javac')
        java=str(Path(home)/'bin/java') if home else shutil.which('java')
        if not javac or not java:self.skipTest('JDK required')
        with tempfile.TemporaryDirectory() as output:
            d=Path(output);files={
            'Handler.java':'''package android.os;import java.util.*;public class Handler{
              final List<Runnable> jobs=new ArrayList<>();public synchronized boolean post(Runnable r){jobs.add(r);notifyAll();return true;}
              public boolean postDelayed(Runnable r,long delay){return post(r);}public synchronized void removeCallbacks(Runnable r){jobs.removeIf(x->x==r);}
              public void runNext()throws Exception{Runnable r;synchronized(this){long stop=System.currentTimeMillis()+3000;while(jobs.isEmpty()&&System.currentTimeMillis()<stop)wait(30);if(jobs.isEmpty())throw new AssertionError("no callback");r=jobs.remove(0);}r.run();}
              public synchronized int queued(){return jobs.size();}
            }''',
            'SystemClock.java':'''package android.os;public class SystemClock{public static long uptimeMillis(){return System.nanoTime()/1000000;}}''',
            'Host.java':'''package com.asterion.control;import java.util.*;import java.util.concurrent.*;import java.util.concurrent.atomic.*;
              class ElysiumPresenceView {record Frame(String value){} static Frame project(Object ignored){return new Frame("unknown");}}
              class ControlCognitionRuntime {
                final String name;ControlCognitionRuntime(String n){name=n;} final List<Runnable> listeners=new ArrayList<>();final CountDownLatch began=new CountDownLatch(1),release=new CountDownLatch(1);
                void addObserver(Runnable r){listeners.add(r);}void removeObserver(Runnable r){listeners.remove(r);}
                ElysiumPresenceView.Frame chatPresenceFrame(boolean reuse)throws Exception{began.countDown();if(!release.await(3,TimeUnit.SECONDS))throw new Exception("timeout");return new ElysiumPresenceView.Frame(name+":"+reuse);}
              }
              public class Host {static void require(boolean value){if(!value)throw new AssertionError();}
                public static void main(String[] args)throws Exception{
                  var handler=new android.os.Handler();var shown=new ArrayList<String>();var presence=new ElysiumChatPresence(handler,frame->shown.add(frame.value()));var old=new ControlCognitionRuntime("old");var fresh=new ControlCognitionRuntime("fresh");var owner=new Object();var moved=new AtomicBoolean(true);
                  presence.bind(old,owner,"project","conversation",true,()->moved.get());require(old.listeners.size()==1);handler.runNext();require(old.began.await(2,TimeUnit.SECONDS));
                  moved.set(false);presence.bind(fresh,owner,"other","conversation",false,()->true);require(old.listeners.isEmpty()&&fresh.listeners.size()==1);
                  old.release.countDown();handler.runNext();require(!shown.contains("old:true"));handler.runNext();require(fresh.began.await(2,TimeUnit.SECONDS));fresh.release.countDown();handler.runNext();require(shown.contains("fresh:false"));
                  for(int i=0;i<100;i++)fresh.listeners.get(0).run();require(handler.queued()==1);presence.stop();require(fresh.listeners.isEmpty()&&handler.queued()==0&&shown.get(shown.size()-1).equals("unknown"));
                }
              }'''}
            for name,value in files.items():(d/name).write_text(value)
            subprocess.run([javac,'-d',output,*[str(d/n) for n in files],str(SRC/'ElysiumChatPresence.java')],check=True,timeout=30)
            subprocess.run([java,'-cp',output,'com.asterion.control.Host'],check=True,timeout=30)
    def test_ordinary_chat_projection_and_exact_playback_wiring(self):
        chat=(SRC/'AssistantActivity.java').read_text();runtime=(SRC/'ControlCognitionRuntime.java').read_text();store=(SRC/'ControlCognitiveStore.java').read_text();tasks=(SRC/'ControlCognitiveTasks.java').read_text()
        self.assertIn('new ElysiumPresenceView(this,ElysiumPresenceView.Surface.CHAT)',chat)
        self.assertIn('landingCharacterRow.setVisibility(session.conversation.privateWindows()?View.GONE:View.VISIBLE)',chat)
        self.assertIn('new NativeVoiceTurnPanel(this,landingPresence,landingCharacter::roomResident,false)',chat)
        self.assertIn('landingPresence.bindSpeechPresentation(()->created.presentation(turn))',chat)
        self.assertIn('roomResident()',chat);self.assertIn('chatReadbackCharacterCurrent(localResident,approvedSource)',chat)
        self.assertIn('landingPresenceForeground=false;if(landingLivePresence!=null)landingLivePresence.stop()',chat)
        self.assertIn('runtime==chatStartup.attachedRuntime()&&reuse==ControlAssistantPreferences.reuseHistory(this)',chat)
        projection=runtime[runtime.index('ElysiumPresenceView.Frame chatPresenceFrame('):runtime.index('public JSONObject snapshot(){')]
        self.assertIn('cognition.presenceAffect(reuseHistory)',projection);self.assertIn('tasks.presenceStatusRows()',projection);self.assertNotIn('.snapshot()',projection)
        affect=store[store.index('JSONObject presenceAffect('):store.index('/** Exact host property metadata')]
        self.assertIn('!reuseConversationHistory&&row.optString("scope").startsWith("conversation:")',affect);self.assertNotIn('materialize(',affect)
        rows=tasks[tasks.index('synchronized JSONArray presenceStatusRows('):tasks.index('synchronized boolean hasAutomaticWork(')];self.assertNotIn('publicTask(',rows);self.assertNotIn('result',rows)
if __name__=='__main__':unittest.main()
