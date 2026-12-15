package com.asterion.control;
import android.app.Activity;
import android.content.Intent;
import android.net.Uri;
import android.os.CancellationSignal;
import java.util.concurrent.CountDownLatch;
import java.util.concurrent.TimeUnit;
import java.util.concurrent.atomic.AtomicReference;

/** Real picker; Android doubles hold a provider call across revocation or cancellation. */
public final class ElysiumCharacterProviderHost {
    private static void check(boolean yes,String message){if(!yes)throw new AssertionError(message);}
    private static final class LateOpen {
        final CountDownLatch entered=new CountDownLatch(1),release=new CountDownLatch(1),closed=new CountDownLatch(1);
        volatile CancellationSignal signal;
        Runnable hold(CancellationSignal signal){
            this.signal=signal;entered.countDown();
            while(true)try{
                check(release.await(20,TimeUnit.SECONDS),"test provider was not released");
                return closed::countDown;
            }catch(InterruptedException ignored){/* A remote provider need not return on a local interrupt. */}
        }
    }
    private final Activity screen=new Activity();
    private final AtomicReference<String> notice=new AtomicReference<>("");
    private final ElysiumCharacterPicker picker=new ElysiumCharacterPicker(screen,()->{},notice::set);
    private void pick(){
        picker.choose();
        picker.receive(Activity.RESULT_OK,new Intent("result").setData(new Uri("content","local.documents"))
            .addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION));
    }
    private void hold(LateOpen late)throws Exception{
        screen.resolver.nextOpen=late::hold;pick();
        check(late.entered.await(4,TimeUnit.SECONDS)&&picker.busy(),"provider did not start");
    }
    private void cancel(LateOpen late)throws Exception{
        hold(late);picker.clear();
        check(late.signal.isCanceled()&&!picker.busy()&&picker.selected()==null&&picker.image()==null,
            "clear did not retire the blocked preview");
    }
    private void replace(boolean signed)throws Exception{
        var late=new LateOpen();
        try{
            cancel(late);
            // Without a signed JNI fixture, fail the replacement descriptor on purpose.
            screen.resolver.badDescriptor=!signed;
            pick();
            Runnable result=screen.ui.poll(5,TimeUnit.SECONDS);
            check(result!=null,"cancelled provider monopolized the next preview");
            result.run();
            check(!picker.busy()&&screen.resolver.opens==2&&screen.resolver.closed==1,
                "replacement descriptor lifecycle");
            if(signed)check(picker.selected()!=null&&picker.selected().mode()==ElysiumCharacter.MODEL
                &&picker.image()!=null&&notice.get().isEmpty(),"signed replacement was not rendered");
            else check(picker.image()==null&&!notice.get().isEmpty()&&!notice.get().contains("PRIVATE"),
                "bad replacement descriptor presented as success");
        }finally{late.release.countDown();}
        check(late.closed.await(4,TimeUnit.SECONDS)&&!screen.resolver.inspectedRetired&&screen.resolver.closed==2
            &&screen.ui.isEmpty(),"retired descriptor read, leaked or published");
    }
    private void saturated()throws Exception{
        var first=new LateOpen();var second=new LateOpen();
        var replacement=new ElysiumCharacterProviderHost();
        try{
            cancel(first);cancel(second);replacement.picker.start();
            for(int i=0;i<4;i++){
                replacement.pick();
                check(!replacement.picker.busy()&&replacement.picker.image()==null&&replacement.picker.selected()==null
                    &&replacement.screen.resolver.opens==0&&replacement.notice.get().contains("busy"),
                    "saturated picker queued a new selection or left a spinner");
            }
        }finally{replacement.picker.destroy();first.release.countDown();second.release.countDown();}
        check(first.closed.await(4,TimeUnit.SECONDS)&&second.closed.await(4,TimeUnit.SECONDS)
            &&screen.resolver.opens==2&&screen.resolver.closed==2&&!screen.resolver.inspectedRetired
            &&screen.ui.isEmpty()&&replacement.screen.ui.isEmpty(),"late provider escaped cancellation");
    }
    private void revoked()throws Exception{
        var late=new LateOpen();
        try{hold(late);screen.allowed=false;}
        finally{late.release.countDown();}
        Runnable result=screen.ui.poll(5,TimeUnit.SECONDS);
        check(result!=null,"missing revocation callback");result.run();
        check(!picker.busy()&&picker.image()==null&&!notice.get().isEmpty()&&screen.resolver.closed==1
            &&!screen.resolver.inspectedRetired,"inspected a descriptor after grant ended during open");
    }
    private void waiting(String action)throws Exception{
        var peer=new ElysiumCharacterProviderHost();
        var third=new ElysiumCharacterProviderHost();
        var entered=new CountDownLatch(1);
        var release=new CountDownLatch(1);
        var opened=new CountDownLatch(1);
        var closed=new CountDownLatch(1);
        var worker=new AtomicReference<Thread>();
        var handedOff=new java.util.concurrent.atomic.AtomicBoolean();
        // Hold the first admitted descriptor on a worker, without JNI. Both
        // providers are still independent; if either request makes it as far
        // as the descriptor hook its native handoff will fail intentionally.
        screen.resolver.badDescriptor=true;
        screen.resolver.onDescriptor=()->{
            entered.countDown();
            try{check(release.await(15,TimeUnit.SECONDS),"UI failed to release first worker");}
            catch(InterruptedException e){throw new AssertionError(e);}
        };
        peer.screen.resolver.badDescriptor=true;
        peer.screen.resolver.nextOpen=signal->closed::countDown;
        peer.screen.resolver.onStat=()->{worker.set(Thread.currentThread());opened.countDown();};
        peer.screen.resolver.onDescriptor=()->handedOff.set(true);
        peer.picker.start();third.picker.start();
        try{
            pick();check(entered.await(5,TimeUnit.SECONDS),"First handoff did not enter");
            peer.pick();check(opened.await(5,TimeUnit.SECONDS),"Renderer serialized provider opens");
            // Do not race retirement against the second worker arriving.
            long deadline=System.nanoTime()+TimeUnit.SECONDS.toNanos(5);
            while(worker.get().getState()!=Thread.State.WAITING&&closed.getCount()!=0&&System.nanoTime()<deadline)
                java.util.concurrent.locks.LockSupport.parkNanos(1000000);
            check(!handedOff.get()&&closed.getCount()==1&&worker.get().getState()==Thread.State.WAITING,
                "Second descriptor was not waiting for native entry");
            third.pick();
            check(third.screen.resolver.opens==0&&!third.picker.busy()&&third.notice.get().contains("busy"),
                "Renderer queue bypassed bounded provider admission");
            if(action.equals("wait-revoked"))peer.screen.allowed=false;
            else{
                if(action.equals("wait-cleared"))peer.picker.clear();else worker.get().interrupt();
                check(closed.await(5,TimeUnit.SECONDS),"Queued cancellation waited for another renderer");
            }
            release.countDown();
            check(closed.await(5,TimeUnit.SECONDS)&&!handedOff.get()&&peer.screen.resolver.closed==1,
                "Retired queued request touched the raw descriptor or did not close it");
            if(action.equals("wait-cleared"))check(peer.screen.ui.isEmpty(),"Cancelled view published a callback");
            else{
                Runnable denied=peer.screen.ui.poll(5,TimeUnit.SECONDS);
                check(denied!=null,"Missing refusal");denied.run();
                check(!peer.notice.get().isEmpty()&&!peer.notice.get().contains("PRIVATE"),"Failure not contained");
            }
            check(!peer.picker.busy()&&peer.picker.image()==null&&peer.picker.selected()==null,
                "Inactive queued request published pixels or stayed busy");
            Runnable first=screen.ui.poll(5,TimeUnit.SECONDS);
            check(first!=null,"Retirement interrupted the unrelated holder");first.run();
            check(!picker.busy()&&screen.resolver.closed==1,"Unrelated descriptor leaked");
        }finally{release.countDown();peer.picker.destroy();third.picker.destroy();}
    }
    private void parallel()throws Exception{
        var peer=new ElysiumCharacterProviderHost();
        var both=new java.util.concurrent.CyclicBarrier(2);
        // Both provider calls must enter concurrently. Serialize only the
        // single-flight native renderer, never source opening or the UI.
        java.util.function.Function<CancellationSignal,Runnable> open=signal->{
            try{both.await(5,TimeUnit.SECONDS);}
            catch(Exception timeout){throw new AssertionError("Independent provider opens were serialized",timeout);}
            return null;
        };
        screen.resolver.nextOpen=open;peer.screen.resolver.nextOpen=open;
        peer.picker.start();
        try{
            pick();peer.pick();
            for(var host:new ElysiumCharacterProviderHost[]{this,peer}){
                Runnable result=host.screen.ui.poll(10,TimeUnit.SECONDS);
                check(result!=null,"Missing concurrent preview callback");
                result.run();
                check(!host.picker.busy()&&host.picker.selected()!=null&&host.picker.image()!=null
                    &&host.screen.resolver.opens==1&&host.screen.resolver.closed==1,
                    "Lost a valid concurrent signed projection: "+host.notice.get());
            }
            check(picker.selected().equals(peer.picker.selected())&&picker.image()!=peer.picker.image()
                &&java.util.Arrays.equals(picker.image().argb,peer.picker.image().argb),
                "Separate previews did not agree on the source pixels");
        }finally{peer.picker.destroy();}
    }
    public static void main(String[] args)throws Exception{
        if(args.length>1)System.load(args[1]);
        var host=new ElysiumCharacterProviderHost();host.picker.start();
        try{
            switch(args[0]){
                case "replace" -> host.replace(args.length>1);
                case "parallel" -> host.parallel();
                case "wait-revoked", "wait-cleared", "wait-interrupted" -> host.waiting(args[0]);
                case "saturated" -> host.saturated();
                case "revoked" -> host.revoked();
                default -> throw new AssertionError(args[0]);
            }
            System.out.println("K01 provider "+args[0]+(args.length>1?" with signed JNI fixture":"")+" PASS");
        }finally{host.picker.destroy();}
    }
}
