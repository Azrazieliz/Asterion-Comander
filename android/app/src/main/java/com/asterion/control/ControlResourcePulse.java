package com.asterion.control;

import java.util.concurrent.ScheduledFuture;
import java.util.concurrent.ScheduledThreadPoolExecutor;
import java.util.concurrent.TimeUnit;

/** Local cognition owns its physical resource observations even when the
 * paired transport service is not running. One timer exists only while a
 * valid foreground owner or existing service keeps the host available. It
 * observes resources; it does not create, resume or authorize work. */
final class ControlResourcePulse implements AutoCloseable {
    private final ScheduledThreadPoolExecutor executor;
    private final Runnable observe;
    private final long intervalMs;
    private ScheduledFuture<?> pulse;
    private long generation;
    private boolean closed;
    ControlResourcePulse(long intervalMs,Runnable observe){
        if(intervalMs<=0||observe==null)throw new IllegalArgumentException("Invalid resource observation");
        this.intervalMs=intervalMs;this.observe=observe;
        executor=new ScheduledThreadPoolExecutor(1,work->{
            Thread thread=new Thread(work,"control-local-resource-observation");thread.setDaemon(true);return thread;
        });
        executor.setRemoveOnCancelPolicy(true);
        // Keep the sole timer worker while scheduled, but release the idle
        // process-local thread after the owner detaches.
        executor.setKeepAliveTime(30,TimeUnit.SECONDS);
        executor.allowCoreThreadTimeOut(true);
    }
    synchronized void setActive(boolean active){
        if(closed)return;
        if(active==(pulse!=null))return;
        generation++;
        if(!active){pulse.cancel(false);pulse=null;return;}
        long issued=generation;
        pulse=executor.scheduleWithFixedDelay(()->{
            synchronized(this){if(closed||pulse==null||issued!=generation)return;}
            // The runtime rechecks its actual host owner under its own
            // resource gate. An in-flight old pulse cannot re-enable Work.
            try{observe.run();}catch(RuntimeException unavailable){/* Next physical observation may recover. */}
        },intervalMs,intervalMs,TimeUnit.MILLISECONDS);
    }
    @Override public synchronized void close(){
        if(closed)return;closed=true;generation++;
        if(pulse!=null)pulse.cancel(false);
        pulse=null;executor.shutdown();
    }
}
