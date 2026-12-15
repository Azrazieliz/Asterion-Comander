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
    public static void main(String[] args)throws Exception{
        if(args.length>1)System.load(args[1]);
        var host=new ElysiumCharacterProviderHost();host.picker.start();
        try{
            switch(args[0]){
                case "replace" -> host.replace(args.length>1);
                case "saturated" -> host.saturated();
                case "revoked" -> host.revoked();
                default -> throw new AssertionError(args[0]);
            }
            System.out.println("K01 provider "+args[0]+(args.length>1?" with signed JNI fixture":"")+" PASS");
        }finally{host.picker.destroy();}
    }
}
