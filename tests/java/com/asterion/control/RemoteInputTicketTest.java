package com.asterion.control;

import java.util.concurrent.TimeUnit;
import java.util.concurrent.CountDownLatch;
import java.util.concurrent.atomic.AtomicBoolean;

public final class RemoteInputTicketTest {
    private static int assertions;
    private static void check(boolean value){
        assertions++;
        if(!value)throw new AssertionError("Input lifecycle assertion "+assertions+" failed");
    }
    public static void main(String[] args)throws Exception{
        RemoteInputTicket late=new RemoteInputTicket();
        check(!late.await(0,TimeUnit.MILLISECONDS));
        check(!late.begin());
        late.complete(true);
        check(!late.await(0,TimeUnit.MILLISECONDS));

        RemoteInputTicket rejected=new RemoteInputTicket();
        rejected.rejectBeforeDispatch();
        check(!rejected.begin());
        check(!rejected.await(0,TimeUnit.MILLISECONDS));

        RemoteInputTicket refused=new RemoteInputTicket();
        check(refused.begin());
        refused.complete(false);
        check(!refused.await(0,TimeUnit.MILLISECONDS));
        refused.complete(true);
        check(!refused.await(0,TimeUnit.MILLISECONDS));

        RemoteInputTicket executing=new RemoteInputTicket();
        check(executing.begin());
        try{
            executing.await(0,TimeUnit.MILLISECONDS);
            throw new AssertionError("Running input falsely reported a final rejection");
        }catch(IllegalStateException expected){
            check(expected.getMessage().contains("uncertain"));
        }
        check(!executing.begin());
        executing.complete(true);
        check(executing.await(0,TimeUnit.MILLISECONDS));
        executing.complete(false);
        check(executing.await(0,TimeUnit.MILLISECONDS));

        RemoteInputTicket interrupted=new RemoteInputTicket();
        Thread.currentThread().interrupt();
        check(!interrupted.await(1,TimeUnit.SECONDS));
        check(Thread.interrupted());
        check(!interrupted.begin());

        // The native handler executes only after the waiting worker has
        // timed out. No dispatch can escape through the actual ticket gate.
        RemoteInputTicket queued=new RemoteInputTicket();
        CountDownLatch release=new CountDownLatch(1);
        AtomicBoolean dispatched=new AtomicBoolean();
        Thread handler=new Thread(()->{
            try{release.await();dispatched.set(queued.begin());}
            catch(InterruptedException stopped){Thread.currentThread().interrupt();}
        });
        handler.start();
        check(!queued.await(0,TimeUnit.MILLISECONDS));
        release.countDown();handler.join(2000);
        check(!handler.isAlive()&&!dispatched.get());
        System.out.println("RemoteInputTicket: "+assertions+" assertions passed");
    }
}
