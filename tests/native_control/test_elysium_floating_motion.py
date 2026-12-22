"""Actual signed-clip controller, cursor and clock; fake time scheduling, provider and JNI pixels."""
import os, shutil, subprocess
from pathlib import Path
import pytest
from test_elysium_character import SRC, DOUBLES
from test_nexus_library_read import BOUNDARY

def test_pinned_clip_stop_revocation_and_terminal_frame(tmp_path):
    home=os.environ.get("ASTERION_JAVA_HOME",os.environ.get("JAVA_HOME",""))
    java=str(Path(home)/"bin/java") if home else shutil.which("java")
    javac=str(Path(home)/"bin/javac") if home else shutil.which("javac")
    if not java or not javac:pytest.skip("JDK required")
    files=[]
    def add(name,s):
        p=tmp_path/name;p.parent.mkdir(parents=True,exist_ok=True);p.write_text(s);files.append(p)
    for name in ("android/os/ParcelFileDescriptor.java","android/os/CancellationSignal.java"):
        add(name,BOUNDARY[name])
    add("android/graphics/Bitmap.java",DOUBLES["android/graphics/Bitmap.java"])
    add("android/os/Handler.java",'''package android.os;
import java.util.concurrent.*;
public final class Handler{
 public final LinkedBlockingQueue<Runnable> posts=new LinkedBlockingQueue<>();public Runnable delayed;
 public boolean post(Runnable r){return posts.offer(r);}public boolean postDelayed(Runnable r,long t){if(delayed!=null)throw new AssertionError("unbounded frames");delayed=r;return true;}
 public void removeCallbacks(Runnable r){posts.remove(r);if(delayed==r)delayed=null;}
 public void serve()throws Exception{Runnable r=posts.poll(2,TimeUnit.SECONDS);if(r==null)throw new AssertionError("no main callback");r.run();}
 public void tick(){Runnable r=delayed;if(r==null)throw new AssertionError("no scheduled frame");delayed=null;r.run();}
}''')
    s=(SRC/"ElysiumCharacter.java").read_text()
    add("ElysiumCharacter.java",s[:s.index("    static Frame project(")]+'''    static Frame project(int fd,Request request){return ClipHost.project(fd,request);}
    static void cancel(long token){ClipHost.cancelled++;}
}''')
    for n in ("ElysiumCharacterMotion","ElysiumFloatingMotion","ElysiumPlaybackClock"):files.append(SRC/(n+".java"))
    add("ClipHost.java",'''package com.asterion.control;
import android.os.*;import android.graphics.Bitmap;import java.util.*;import java.util.concurrent.*;
class ElysiumCharacterPicker{
 interface LibrarySource{boolean current();ParcelFileDescriptor open(CancellationSignal stop)throws Exception;}
 record FloatingFrame(Bitmap pixels,ElysiumCharacter.Selected selected,LibrarySource authority){}
}
class ElysiumFloatingCharacter{interface Motion{void stop();default boolean finished(){return false;}}}
public class ClipHost{
 static final String rev="a".repeat(64);
 static final ElysiumCharacter.Clip clip=new ElysiumCharacter.Clip(0,0,.001,4);
 static final ElysiumCharacter.Selected initial=new ElysiumCharacter.Selected(rev,"ns","id","model","Figure",ElysiumCharacter.MODEL,ElysiumCharacter.MODEL,2,
   new ElysiumCharacter.Timeline(List.of(clip),0,100,.0001,-1,""));
 static int cancelled,projects;static boolean switched;static CountDownLatch started,released;
 static final class Source implements ElysiumCharacterPicker.LibrarySource{
   volatile boolean active=true;int opened;
   public boolean current(){return active;}public ParcelFileDescriptor open(CancellationSignal stop)throws Exception{
     opened++;return new ParcelFileDescriptor(new byte[]{1,2,3},()->{});
   }
 }
 static ElysiumCharacter.Frame project(int fd,ElysiumCharacter.Request r){
   check(fd==9&&r.clip()==0&&r.turn()==2&&r.revision().equals(rev));projects++;
   if(started!=null){started.countDown();try{released.await(1500,TimeUnit.MILLISECONDS);}catch(InterruptedException stopped){}}
   return new ElysiumCharacter.Frame(switched?"b".repeat(64):rev,"ns","id","model","Figure",ElysiumCharacter.MODEL,ElysiumCharacter.MODEL,1,1,new int[]{r.phase()},
     new ElysiumCharacter.Timeline(List.of(clip),0,r.phase(),clip.at(r.phase()),-1,""));
 }
 static void check(boolean yes){if(!yes)throw new AssertionError();}
 public static void main(String[] args)throws Exception{
   for(String how:List.of("device","stopDuringRender","changedRate","rewind","stalledDuringRender","lateDuringRender")){
     Handler h=new Handler();Source src=new Source();ArrayList<Integer> phases=new ArrayList<>();int[] failed={0};
     started=null;released=null;switched=false;projects=0;
     ElysiumFloatingMotion.AudioPosition[] head={new ElysiumFloatingMotion.AudioPosition(0,0)};
     ElysiumFloatingMotion m=new ElysiumFloatingMotion(h,new ElysiumCharacterPicker.FloatingFrame(null,initial,src),
         image->phases.add(image.argb[0]),()->failed[0]++,()->head[0]);
     try{
       h.serve();h.tick();check(projects==0&&phases.isEmpty()&&src.opened==0); // elapsed real time cannot create speech
       head[0]=new ElysiumFloatingMotion.AudioPosition(4,8000);h.tick();h.serve();
       check(phases.equals(List.of(500)));h.tick();check(projects==1); // same head, no re-render
       if(how.equals("changedRate"))head[0]=new ElysiumFloatingMotion.AudioPosition(8,16000);
       else if(how.equals("rewind"))head[0]=new ElysiumFloatingMotion.AudioPosition(2,8000);
       else head[0]=new ElysiumFloatingMotion.AudioPosition(6,8000);
       h.tick();
       if(how.equals("changedRate")||how.equals("rewind")){check(h.delayed==null&&projects==1);continue;}
       if(how.equals("stopDuringRender"))head[0]=null;
       if(how.equals("stalledDuringRender"))head[0]=new ElysiumFloatingMotion.AudioPosition(0,0);
       if(how.equals("lateDuringRender"))head[0]=new ElysiumFloatingMotion.AudioPosition(5000,8000);
       h.serve();
       if(how.equals("lateDuringRender")){
           check(phases.equals(List.of(500))&&h.delayed!=null);
           h.tick();h.serve();check(phases.equals(List.of(500,1000))&&h.delayed==null);continue;
       }
       if(how.equals("stopDuringRender")){check(phases.equals(List.of(500))&&h.delayed==null);continue;}
       if(how.equals("stalledDuringRender")){check(phases.equals(List.of(500)));h.tick();}
       else check(phases.equals(List.of(500,750)));
       head[0]=new ElysiumFloatingMotion.AudioPosition(11,8000);h.tick();h.serve();
       check(phases.get(phases.size()-1)==1000&&h.delayed==null&&failed[0]==0&&src.opened==1);
     }finally{m.stop();}
   }
   for(String how:List.of("complete","changed","retired","interrupted")){
     Handler h=new Handler();Source src=new Source();ArrayList<Integer> phases=new ArrayList<>();int[] failed={0};
     switched=false;projects=0;started=null;released=null;
     ElysiumFloatingMotion m=new ElysiumFloatingMotion(h,new ElysiumCharacterPicker.FloatingFrame(null,initial,src),
       image->phases.add(image.argb[0]),()->failed[0]++);
     try{
       h.serve();h.serve();check(phases.equals(List.of(0))&&src.opened==1);
       Thread.sleep(8); // source clip lasts 1 millisecond
       if(how.equals("changed"))switched=true;
       if(how.equals("retired"))src.active=false;
       if(how.equals("interrupted")){started=new CountDownLatch(1);released=new CountDownLatch(1);}
       h.tick();
       if(how.equals("interrupted")){check(started.await(2,TimeUnit.SECONDS));m.stop();released.countDown();}
       if(!how.equals("retired"))h.serve();
       check(src.opened==1);
       if(how.equals("complete"))check(phases.equals(List.of(0,1000))&&projects==2&&failed[0]==0&&h.delayed==null);
       else if(how.equals("interrupted"))check(phases.equals(List.of(0))&&cancelled>0&&failed[0]==0&&h.delayed==null);
       else check(phases.equals(List.of(0))&&failed[0]==1);
     }finally{m.stop();}
   }
 }
}''')
    subprocess.run([javac,"--release","17","-d",str(tmp_path),*map(str,files)],check=True,timeout=40)
    subprocess.run([java,"-cp",str(tmp_path),"com.asterion.control.ClipHost"],check=True,timeout=12)
