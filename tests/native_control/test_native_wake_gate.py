"""Real foreground cue, exact frame-based endpointer and dialogue guard. No acoustic model or phone simulated as accepted."""
from pathlib import Path
import os, shutil, subprocess
import pytest

def test_local_wake_only_admits_an_accepted_cue_and_a_single_command(tmp_path):
    src=Path(__file__).resolve().parents[2]/"android/app/src/main/java/com/asterion/control"
    home=os.environ.get("ASTERION_JAVA_HOME",os.environ.get("JAVA_HOME",""))
    javac=str(Path(home)/"bin/javac") if home else shutil.which("javac")
    java=str(Path(home)/"bin/java") if home else shutil.which("java")
    if not java or not javac:pytest.skip("JDK required")
    f=tmp_path/"WakeHost.java";f.write_text(r"""package com.asterion.control;
import java.util.*;
final class WakeHost {
    static void check(boolean yes){if(!yes)throw new AssertionError();}
    static final class Dialogue implements NativeVoiceRuntime.Dialogue{
        String command,replyReason;long owner=-1;int cancels;
        public boolean submit(long turn,String text,String language,Reply reply){
            check(command==null&&language.equals("en"));owner=turn;command=text;reply.reviewRequired();return true;
        }
        public void cancel(long turn){check(turn==owner);cancels++;}
        Reply reply(){return new Reply(){
            public void complete(String ignored){throw new AssertionError("no synthetic speech");}
            public void failed(String reason){replyReason=reason;}
        };}
    }
    static void cue(){
        var gate=new NativeWakeGate("  Silver   Finch ");
        check("Silver Finch".equals(gate.cue));
        for(String stray:List.of("I heard Silver Finch today","Silver finches","Silver Finch’s coat","Silver Finch.com works",
                "Silver Finch:example","hey,Silver Finch, go","Hey! Silver Finch, go","SilverFinch, act","hey Silvery Finch, go","Silver (Finch)"))
            check(gate.command(stray)==null);
        for(String bare:List.of("Silver Finch","Hey Silver Finch!"," silver finch   ","Silver Finch, ?!"))
            check(gate.command(bare).isEmpty());
        String tail="don’t change folder A; show B instead.";
        for(String prefix:List.of("Hey SILVER FINCH, ","Hey, Silver Finch! ","silver\u2002finch ", "Silver Finch: "))
            check(tail.equals(gate.command(prefix+tail)));
        for(String invalid:List.of("",".*","one two three four","a".repeat(33),"x\n.*"))
            try{new NativeWakeGate(invalid);throw new AssertionError();}catch(IllegalArgumentException right){}
        var downstream=new Dialogue();var allowed=gate.guard(downstream);
        check(allowed.submit(12,"Hey Silver Finch! "+tail,"en",downstream.reply()));
        check(downstream.command.equals(tail)&&"owner_review_required".equals(downstream.replyReason));
        check(!allowed.submit(12,"Silver Finch, repeat","en",downstream.reply()));
        allowed.cancel(11);check(downstream.cancels==0);allowed.cancel(12);allowed.cancel(12);check(downstream.cancels==1);
        for(String word:List.of("Silver Finch!","ambient conversation")){
            var actual=new Dialogue();var only=gate.guard(actual);
            check(only.submit(33,word,"en",actual.reply()));check(actual.command==null);
            check(actual.replyReason.equals(word.startsWith("Silver")?"wake_without_command":"wake_not_matched"));
            check(!only.submit(33,"Silver Finch, late","en",actual.reply()));only.cancel(33);check(actual.cancels==0);
        }
    }
    static boolean feed(NativeWakeGate.Endpoint end,int frames,int channels,int amplitude,int split){
        int used=0;boolean done=false;
        while(used<frames){
            int count=Math.min(split,frames-used);short[] pcm=new short[count*channels];
            for(int i=0;i<pcm.length;i++)pcm[i]=(short)((i%2==0?1:-1)*amplitude);
            done|=end.accept(pcm);used+=count;
        }return done;
    }
    static void endpoint(){
        for(int rate:List.of(8000,16000,44100))for(int channels:List.of(1,2))for(int split:List.of(7,rate/50)){
            int window=rate/50;var end=new NativeWakeGate.Endpoint(rate,channels);
            check(!feed(end,window*60,channels,60,split)); // steady low background gives no final
            check(!feed(end,window,channels,30000,split)); // a click cannot arm the endpointer
            check(!feed(end,window*50,channels,50,split));
            check(!feed(end,window*10,channels,1800,split));
            check(!feed(end,window*38,channels,55,split)); // natural pause
            check(!feed(end,window*4,channels,1000,split));
            check(!feed(end,window*45-1,channels,40,split));check(feed(end,1,channels,40,1));
            check(end.accept(new short[0])); // terminal and no rearm
        }
    }
    static void runTurn(String mode)throws Exception{
        var downstream=new Dialogue();var gate=new NativeWakeGate("Asterion");
        var done=new java.util.concurrent.CountDownLatch(1);
        var recognized=new java.util.concurrent.atomic.AtomicInteger();var checked=new java.util.concurrent.atomic.AtomicInteger();
        var stopped=new java.util.concurrent.atomic.AtomicInteger();long[] observedFrames={0};
        String text=mode.equals("stray")?"not a command":mode.equals("bare")?"Hey, Asterion!":"Hey, Asterion, keep it local.";
        NativeVoiceRuntime.Engine engine=new NativeVoiceRuntime.Engine(){
            public NativeVoiceRuntime.NativeId open(int rate,int channels,String language){return new NativeVoiceRuntime.NativeId(17,1);}
            public void input(NativeVoiceRuntime.NativeId id,long first,short[] pcm){check(first==observedFrames[0]);observedFrames[0]+=pcm.length;}
            public NativeVoiceRuntime.Recognition finish(NativeVoiceRuntime.NativeId id,boolean truncated){
                return mode.equals("missing")||truncated?new NativeVoiceRuntime.Recognition(null,"en",false,false,"not_acquired"):
                    new NativeVoiceRuntime.Recognition(text,"en",true,true,"accepted_test_boundary");
            }
            public void validateRecognitionForDispatch(NativeVoiceRuntime.NativeId id,NativeVoiceRuntime.Recognition result){
                if(checked.incrementAndGet()==2&&mode.equals("revoked"))throw new SecurityException("lease revoked");
            }
            public NativeVoiceRuntime.Format beginSpeech(NativeVoiceRuntime.NativeId id,String content,String language,String voice,boolean authorized){throw new AssertionError();}
            public NativeVoiceRuntime.Chunk readSpeech(NativeVoiceRuntime.NativeId id,int max){throw new AssertionError();}
            public void stop(NativeVoiceRuntime.NativeId id,String reason){}public void close(NativeVoiceRuntime.NativeId id){}
        };
        try(var runtime=new NativeVoiceRuntime(engine,gate.guard(downstream),e->stopped.incrementAndGet(),(r,c,n)->{throw new AssertionError();},
            new NativeVoiceRuntime.Listener(){
                public void recognized(long turn,NativeVoiceRuntime.Recognition r){recognized.incrementAndGet();}
                public void changed(NativeVoiceRuntime.Status s){if(s.epoch()>0&&(s.state()==NativeVoiceRuntime.State.FAILED||s.state()==NativeVoiceRuntime.State.STOPPED))done.countDown();}
            },Runnable::run)){
            runtime.microphonePermission(!mode.equals("denied"));
            long e=runtime.beginInput(16000,1,"en",NativeVoiceRuntime.Input.OWNER_MICROPHONE);
            if(!mode.equals("denied")){
                long until=System.nanoTime()+2_000_000_000L;
                while(!runtime.captureReady(e)&&System.nanoTime()<until)Thread.sleep(2);
                check(runtime.captureReady(e)&&runtime.captureStarted(e));
                check(runtime.input(e,0,new short[320])&&runtime.finishInput(e,mode.equals("truncated")));
            }
            check(done.await(3,java.util.concurrent.TimeUnit.SECONDS));
            if(mode.equals("exact"))check("keep it local.".equals(downstream.command)&&runtime.status().reason().equals("owner_review_required"));
            else check(downstream.command==null);
            if(mode.equals("stray"))check(runtime.status().reason().equals("wake_not_matched"));
            if(mode.equals("bare"))check(runtime.status().reason().equals("wake_without_command"));
            if(mode.equals("revoked"))check(checked.get()==2&&runtime.status().reason().startsWith("recognition_authority_retired"));
            if(mode.equals("denied"))check(recognized.get()==0&&observedFrames[0]==0);
            else check(stopped.get()>0&&observedFrames[0]==320&&!runtime.status().microphoneActive());
        }
    }
    public static void main(String[] args)throws Exception{cue();endpoint();for(String mode:List.of("exact","bare","stray","revoked","denied","missing","truncated"))runTurn(mode);}
}""",encoding="utf-8")
    subprocess.run([javac,"--release","17","-d",str(tmp_path),*[str(src/(n+".java")) for n in
                   ("NativeVoiceRuntime","NativeVoicePlayback","NativeWakeGate")],str(f)],check=True,timeout=40)
    subprocess.run([java,"-cp",str(tmp_path),"com.asterion.control.WakeHost"],check=True,timeout=15)
