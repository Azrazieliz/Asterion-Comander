package com.asterion.control;

import android.app.Activity;
import android.content.Intent;
import android.net.Uri;
import java.util.Arrays;
import java.util.List;
import java.util.concurrent.CountDownLatch;
import java.util.concurrent.TimeUnit;
import java.util.concurrent.atomic.AtomicReference;

/** Host lifecycle tests. For JNI the input is the existing signed synthetic GLB
 * with source clip [4,6] seconds, X scale and Z rotation. It is not a Character
 * asset or a claim that Elysium's expressive behavior is acquired. */
public final class ElysiumCharacterMotionHost {
    private static int checks;
    private static long preEntryCloseNanos;
    private static void check(boolean yes,String message){checks++;if(!yes)throw new AssertionError(message);}
    private static void rejected(Runnable operation,String message){
        try{operation.run();throw new AssertionError(message);}catch(IllegalArgumentException|IllegalStateException expected){checks++;}
    }
    private static ElysiumCharacter.Selected selected(String revision,int phase){
        var clip=new ElysiumCharacter.Clip(0,4,6,0);
        var timeline=new ElysiumCharacter.Timeline(List.of(clip),0,phase,clip.at(phase),-1,"");
        return new ElysiumCharacter.Selected(revision,"namespace","individual","representation","Authored fixture",
            ElysiumCharacter.MODEL,ElysiumCharacter.MODEL,0,timeline);
    }
    private static void clocks(){
        var identity=selected("a".repeat(64),750);
        var clock=new ElysiumCharacterMotion(identity,-5_000_000_000L);
        check(clock.sample(-5_000_000_000L).sourceSeconds()==4,"play must begin at signed clip start, not a guessed zero");
        var quarter=clock.sample(-4_500_000_000L);
        check(quarter.phase()==250&&quarter.sourceSeconds()==4.5&&!quarter.complete(),"monotonic source mapping");
        check(clock.sample(-4_500_000_000L).equals(quarter),"same monotonic instant changed pose");
        check(clock.matches(selected("a".repeat(64),1000)),"same individual and revision did not match a later sampled pose");
        check(!clock.matches(selected("b".repeat(64),0)),"new revision inherited old motion");
        var end=clock.sample(-2_000_000_000L);
        check(end.phase()==1000&&end.sourceSeconds()==6&&end.complete(),"end wrapped to start");
        clock.stop();rejected(()->clock.sample(0),"Stop allowed a later sample");
        var backwards=new ElysiumCharacterMotion(identity,10);
        backwards.sample(30);rejected(()->backwards.sample(20),"backwards host clock accepted");
        rejected(()->backwards.sample(40),"invalidated clock resumed");
        var wrap=new ElysiumCharacterMotion(identity,Long.MAX_VALUE-500_000_000L);
        check(wrap.sample(Long.MIN_VALUE+499_999_999L).phase()==500,"nanoTime signed wrap broke relative elapsed time");
        var noClip=new ElysiumCharacter.Selected(identity.revision(),identity.namespace(),identity.identity(),identity.representation(),
            identity.form(),ElysiumCharacter.MODEL,ElysiumCharacter.MODEL,0,
            new ElysiumCharacter.Timeline(identity.timeline().clips(),-1,0,-1,-1,""));
        rejected(()->new ElysiumCharacterMotion(noClip,0),"invented a clip selection");
    }

    private static final class Clock implements ElysiumCharacterPicker.MotionScheduler {
        long now;
        Runnable task;
        boolean closed,fail;
        public long now(){return now;}
        public void after(Runnable callback,long ignored){
            check(!closed,"scheduled after close");
            if(fail)throw new java.util.concurrent.RejectedExecutionException("controlled timer rejection");
            task=callback;
        }
        public void cancel(){task=null;}
        public void close(){closed=true;cancel();}
        void advance(long instant){now=instant;Runnable next=task;task=null;check(next!=null,"missing motion tick");next.run();}
    }
    private static void nativeReservations()throws Exception{
        var state=new ElysiumCharacter();var request=state.choose();
        try(var older=new ElysiumCharacter.Projection();var newer=new ElysiumCharacter.Projection()){
            newer.cancel();
            rejected(()->newer.project(0,request),"canceled-before-entry reservation started a native projection");
            check(older.project(0,request).mode()==ElysiumCharacter.MODEL,
                "newer cancellation stopped an independent older reservation");
            var entered=new CountDownLatch(1);var enterNative=new CountDownLatch(1);
            var result=new AtomicReference<Throwable>();
            var queued=new ElysiumCharacter.Projection();
            var waiting=new Thread(()->{
                entered.countDown();
                try{
                    if(!enterNative.await(5,TimeUnit.SECONDS))throw new AssertionError("missing entry release");
                    queued.project(0,request);result.set(new AssertionError("retired queued projection returned pixels"));
                }catch(Throwable failure){result.set(failure);}
            },"controlled projection entry");
            waiting.start();check(entered.await(5,TimeUnit.SECONDS),"worker did not reach controlled entry barrier");
            long start=System.nanoTime();queued.close();preEntryCloseNanos=System.nanoTime()-start;
            enterNative.countDown();waiting.join(5000);
            check(!waiting.isAlive()&&result.get() instanceof IllegalStateException,
                "Stop before native entry did not retire the queued work");
            rejected(()->queued.project(0,request),"a released projection handle was reused");
            queued.close();
            check(older.project(0,request).mode()==ElysiumCharacter.MODEL,
                "retired reservation affected unrelated work");
        }
    }
    private final Activity screen=new Activity();
    private final Clock clock=new Clock();
    private final AtomicReference<String> notice=new AtomicReference<>("");
    private final ElysiumCharacterPicker picker=new ElysiumCharacterPicker(screen,()->{},notice::set,clock);
    private Runnable callback()throws Exception{
        Runnable callback=screen.ui.poll(15,TimeUnit.SECONDS);check(callback!=null,"missing native frame callback: "+notice.get());return callback;
    }
    private void settle()throws Exception{callback().run();check(screen.resolver.opens==screen.resolver.closed,"borrowed descriptor leaked");}
    private void open()throws Exception{
        picker.choose();picker.receive(Activity.RESULT_OK,new Intent("result").setData(new Uri("content","motion.fixture"))
            .addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION));settle();
        check(picker.selected()!=null&&picker.selected().mode()==ElysiumCharacter.MODEL,"signed model missing");
    }
    private void preparePair()throws Exception{
        picker.sample(picker.selected(),0,500);settle();picker.compare(picker.selected(),3);settle();
        check(picker.companion()!=null&&picker.selected().timeline().seconds()==5,"pair did not retain authored clock");
    }
    private void atomicPose(int phase){
        check(picker.selected()!=null&&picker.companion()!=null&&picker.selected().timeline().phase()==phase
            &&picker.companion().timeline().phase()==phase,"camera pair published different source phases");
        check(picker.selected().revision().equals(picker.companion().revision())
            &&picker.selected().identity().equals(picker.companion().identity())
            &&picker.selected().representation().equals(picker.companion().representation()),"pair changed signed identity");
        check(picker.selected().turn()==3&&picker.companion().turn()==0,"animation moved the camera instead of source geometry");
    }
    private void nativePlayback()throws Exception{
        try{
            picker.start();open();
            picker.play(picker.selected());check(!picker.playing(),"played without explicitly selected source clip");
            preparePair();var stable=picker.selected();
            clock.fail=true;picker.play(stable);clock.fail=false;
            check(!picker.playing()&&!picker.busy()&&picker.selected()==stable&&notice.get().contains("unavailable"),
                "timer rejection left active playback or discarded the last pose");
            clock.now=0;picker.play(stable);check(picker.playing()&&picker.busy(),"authored playback not active");
            clock.advance(0);settle();atomicPose(0);
            int[] startA=picker.image().argb.clone(),startB=picker.companionImage().argb.clone();
            clock.advance(1_000_000_000L);
            Runnable publish=callback();atomicPose(0); // Nothing from either pending camera may leak.
            publish.run();atomicPose(500);
            check(!Arrays.equals(startA,picker.image().argb)&&!Arrays.equals(startB,picker.companionImage().argb),
                "signed GLB rotation/scale did not change actual pixels in both views");
            clock.advance(2_000_000_000L);settle();atomicPose(1000);
            check(!picker.playing()&&!picker.busy()&&clock.task==null,"clip repeated or did not close at its authored endpoint");

            picker.play(stable);check(!picker.playing(),"stale Play control restarted motion");
            clock.now=3_000_000_000L;picker.play(picker.selected());clock.advance(3_000_000_000L);
            Runnable late=callback();var frozen=picker.selected();var image=picker.image();var second=picker.companionImage();
            picker.stopMotion();check(!picker.busy()&&picker.selected()==frozen,"Stop lost last accepted pose");
            late.run();check(picker.image()==image&&picker.companionImage()==second&&picker.selected()==frozen,
                "late motion callback published after Stop");
            check(clock.task==null,"Stop left a future motion tick");

            clock.now=4_000_000_000L;picker.play(picker.selected());Runnable oldTick=clock.task;picker.stopMotion();
            clock.now=5_000_000_000L;picker.play(picker.selected());oldTick.run();
            check(picker.playing()&&screen.ui.isEmpty(),"prior epoch tick changed replacement playback");
            clock.advance(5_000_000_000L);late=callback();screen.allowed=false;late.run();
            check(!picker.playing()&&picker.selected()==null&&picker.companion()==null&&picker.image()==null,
                "grant revocation exposed Character frames");

            screen.allowed=true;open();picker.sample(picker.selected(),0,0);settle();
            clock.now=6_000_000_000L;picker.play(picker.selected());clock.advance(6_000_000_000L);late=callback();
            picker.stop();late.run();
            check(!picker.playing()&&picker.selected()==null&&picker.image()==null&&clock.task==null,"backgrounded workspace retained motion");
            picker.start();check(!picker.playing()&&picker.selected()==null,"foreground return revived an old Character");
            check(screen.resolver.opens==screen.resolver.closed,"motion leaked a document descriptor");
        }finally{picker.destroy();check(clock.closed,"motion scheduler survived destruction");}
    }
    public static void main(String[] args)throws Exception{
        clocks();
        if(args.length>0){System.load(args[0]);nativeReservations();new ElysiumCharacterMotionHost().nativePlayback();}
        System.out.println("{\"schema\":\"asterion.control.character-motion-host/1\",\"ok\":true,\"checks\":"+checks+
            ",\"nativeJni\":"+(args.length>0)+",\"preEntryReservationCloseNanos\":"+preEntryCloseNanos+
            ",\"androidServices\":\"doubles\",\"fixture\":\"synthetic signed geometry, not an Elysium asset\"}");
    }
}
