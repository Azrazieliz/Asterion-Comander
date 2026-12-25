package com.asterion.control;

import java.util.concurrent.CountDownLatch;
import java.util.concurrent.TimeUnit;

/** One authorized input command: a timed-out queued command must not execute
 * later, and a dispatched command without a final callback is uncertain. */
final class RemoteInputTicket {
    private static final int QUEUED=0, RUNNING=1, COMPLETE=2, CANCELLED=3;
    private final CountDownLatch finished=new CountDownLatch(1);
    private int state=QUEUED;
    private boolean accepted;

    synchronized boolean begin(){
        if(state!=QUEUED)return false;
        state=RUNNING;return true;
    }
    synchronized void complete(boolean value){
        if(state!=RUNNING)return;
        accepted=value;state=COMPLETE;finished.countDown();
    }
    synchronized void uncertain(){
        // Leave RUNNING so the waiter cannot interpret a transport exception
        // during a possible dispatch as permission to try again.
        if(state==RUNNING)finished.countDown();
    }
    synchronized void rejectBeforeDispatch(){
        if(state==QUEUED){state=CANCELLED;finished.countDown();}
    }
    boolean await(long timeout,TimeUnit unit){
        try{finished.await(timeout,unit);}
        catch(InterruptedException stopped){Thread.currentThread().interrupt();}
        synchronized(this){
            if(state==COMPLETE)return accepted;
            if(state==QUEUED){state=CANCELLED;finished.countDown();return false;}
            if(state==CANCELLED)return false;
            throw new IllegalStateException("Remote input outcome uncertain; inspect before retry");
        }
    }
}
