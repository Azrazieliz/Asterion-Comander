package com.asterion.control;

import android.graphics.Bitmap;
import android.os.CancellationSignal;
import android.os.Handler;
import java.util.concurrent.Executor;
import java.util.concurrent.RejectedExecutionException;
import java.util.function.BiConsumer;
import java.util.function.BooleanSupplier;

/** One transient foreground manifestation. The UI owns all state transitions;
 * the worker confirms the original signed Nexus provider and exact revision.
 * No disk, Intent payload, sensor authority, new grant or persisted pixels. */
final class ElysiumFloatingCharacter {
    private final Handler ui;
    private final Executor reads;
    private final BooleanSupplier eligible;
    private final BiConsumer<Bitmap,String> draw;
    private ElysiumCharacterPicker.FloatingFrame frame;
    private CancellationSignal checking;
    private final Runnable check=this::confirm;
    private final Runnable timeout=this::ended;
    ElysiumFloatingCharacter(Handler ui,Executor reads,BooleanSupplier eligible,BiConsumer<Bitmap,String> draw){
        this.ui=ui;this.reads=reads;this.eligible=eligible;this.draw=draw;
    }
    void show(ElysiumCharacterPicker.FloatingFrame next){
        clear();frame=next;draw.accept(null,"Checking");confirm();
    }
    void clear(){
        ui.removeCallbacks(check);ui.removeCallbacks(timeout);
        if(checking!=null){checking.cancel();checking=null;}
        ElysiumCharacterPicker.FloatingFrame old=frame;frame=null;
        draw.accept(null,null);
        if(old!=null)old.authority().close();
    }
    private void ended(){
        clear();draw.accept(null,"Unavailable");
    }
    private void confirm(){
        ElysiumCharacterPicker.FloatingFrame selected=frame;
        if(selected==null)return;
        if(!eligible.getAsBoolean()){clear();return;}
        final CancellationSignal signal=new CancellationSignal();
        checking=signal;
        // A busy reader or stalled provider must not leave unverified pixels on screen.
        ui.postDelayed(timeout,3500);
        try{reads.execute(()->{
            boolean verified=false;
            try{
                if(!signal.isCanceled()&&selected.authority().current()){
                    selected.authority().confirm(signal);
                    verified=selected.selected().revision().equals(selected.authority().revision());
                }
            }catch(Exception unavailable){/* a failed check retires this exact selection */}
            final boolean ok=verified;
            ui.post(()->{
                if(checking!=signal||frame!=selected)return;
                checking=null;ui.removeCallbacks(timeout);
                if(!eligible.getAsBoolean()){clear();return;}
                if(!ok||!selected.authority().current()){ended();return;}
                draw.accept(selected.pixels(),selected.selected().displayName());
                ui.postDelayed(check,1000);
            });
        });}catch(RejectedExecutionException stopped){ended();}
    }
}
