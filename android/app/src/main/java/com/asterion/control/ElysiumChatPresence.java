package com.asterion.control;

import android.os.Handler;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;
import java.util.function.BooleanSupplier;
import java.util.function.Consumer;

/** A bounded foreground projection of the one shared expressive state.
 * It owns neither a cognition session nor an executable/sensor authority. */
final class ElysiumChatPresence {
    private static final ExecutorService READS=Executors.newSingleThreadExecutor(job->{Thread t=new Thread(job,"Elysium Chat presence");t.setDaemon(true);return t;});
    private record Scope(ControlCognitionRuntime runtime,Object owner,String project,String conversation,boolean reuseHistory,BooleanSupplier current){
        boolean same(ControlCognitionRuntime r,Object o,String p,String c,boolean reuse){return runtime==r&&owner==o&&project.equals(p)&&conversation.equals(c)&&reuseHistory==reuse;}
    }
    private final Handler ui;
    private final Consumer<ElysiumPresenceView.Frame> present;
    private Scope scope;
    private boolean reading;
    private long scheduledAt=-1;
    private final Runnable refresh=this::read;
    private final Runnable changed=()->schedule(750);
    ElysiumChatPresence(Handler ui,Consumer<ElysiumPresenceView.Frame> present){this.ui=ui;this.present=present;}
    void bind(ControlCognitionRuntime runtime,Object owner,String project,String conversation,boolean reuseHistory,BooleanSupplier current){
        if(runtime==null||owner==null||!current.getAsBoolean()){stop();return;}
        if(scope!=null&&scope.same(runtime,owner,project,conversation,reuseHistory))return;
        stop();scope=new Scope(runtime,owner,project,conversation,reuseHistory,current);runtime.addObserver(changed);schedule(0);
    }
    private boolean current(Scope exact){return scope==exact&&exact!=null&&exact.current().getAsBoolean();}
    private void schedule(long delay){
        if(scope==null||reading)return;
        long due=android.os.SystemClock.uptimeMillis()+delay;
        if(scheduledAt>=0&&scheduledAt<=due)return; // coalesce frequent scheduler events, never starve projection
        ui.removeCallbacks(refresh);scheduledAt=due;if(!ui.postDelayed(refresh,delay))scheduledAt=-1;
    }
    private void read(){
        scheduledAt=-1;Scope exact=scope;if(!current(exact)){stop();return;}if(reading)return;reading=true;
        try{READS.execute(()->{
            ElysiumPresenceView.Frame frame;
            try{frame=exact.runtime().chatPresenceFrame(exact.reuseHistory());}catch(Exception|LinkageError unavailable){frame=ElysiumPresenceView.project(null);}
            ElysiumPresenceView.Frame ready=frame;
            ui.post(()->{reading=false;if(current(exact))present.accept(ready);if(scope!=null)schedule(current(exact)?15000:0);});
        });}catch(RuntimeException unavailable){reading=false;if(current(exact)){present.accept(ElysiumPresenceView.project(null));schedule(15000);}}
    }
    void stop(){
        Scope previous=scope;scope=null;ui.removeCallbacks(refresh);scheduledAt=-1;
        if(previous!=null){previous.runtime().removeObserver(changed);present.accept(ElysiumPresenceView.project(null));}
    }
}
