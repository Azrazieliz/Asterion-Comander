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
    interface Motion {void stop();}
    interface StartMotion {Motion start(ElysiumCharacterPicker.FloatingFrame frame,java.util.function.Consumer<Bitmap> draw,Runnable fail);}
    private StartMotion startMotion;
    private Motion motion;
    private boolean play,presented;
    // The conversation receives only an opaque current-selection token, never
    // the provider lease, metadata, pixels, or a permission over another view.
    private Object appearance,motionOwner;
    Object clipToken(){
        return eligible.getAsBoolean()&&presented&&frame!=null&&frame.authority().current()
            &&frame.selected().mode()==ElysiumCharacter.MODEL&&frame.selected().timeline().selected()!=null?appearance:null;
    }
    Runnable linkClip(Object token,StartMotion start){
        if(token==null||clipToken()!=token)return null;
        Object owner=beginMotion(start);
        if(owner==null)return null;
        // A dismissed Chat must not retain an old provider, bitmap, or window.
        var target=new java.lang.ref.WeakReference<>(this);
        return ()->{var view=target.get();if(view!=null)view.unlink(owner);};
    }
    // A frame can be shared by an ambient clip and successive speech turns.
    // Invalidate queued callbacks when playback stops even if the same
    // approved Character remains visible.
    private Object beginMotion(StartMotion start){
        pauseMotion();
        var selected=frame;
        final Object owner=new Object();motionOwner=owner;
        final Motion linked;
        try{
            linked=start.start(selected,pixels->{
                if(frame!=selected||motionOwner!=owner){if(pixels!=null)pixels.recycle();return;}
                if(!eligible.getAsBoolean()||!selected.authority().current()){if(pixels!=null)pixels.recycle();ended();return;}
                draw.accept(pixels,selected.selected().displayName());
            },()->{if(frame==selected&&motionOwner==owner)ended();});
        }catch(RuntimeException|LinkageError unavailable){
            if(motionOwner==owner)pauseMotion();return null;
        }
        if(linked==null){if(motionOwner==owner)pauseMotion();return null;}
        if(motionOwner!=owner||frame!=selected){linked.stop();return null;}
        motion=linked;return owner;
    }
    private void unlink(Object owner){
        if(motionOwner!=owner)return;
        pauseMotion();
        if(frame==null)return;
        if(!eligible.getAsBoolean()||!frame.authority().current()){ended();return;}
        draw.accept(frame.pixels(),frame.selected().displayName());
    }
    void enableClips(StartMotion begin){startMotion=begin;}
    private ElysiumCharacterPicker.FloatingFrame frame;
    private CancellationSignal checking;
    private final Runnable check=this::confirm;
    private final Runnable timeout=this::ended;
    ElysiumFloatingCharacter(Handler ui,Executor reads,BooleanSupplier eligible,BiConsumer<Bitmap,String> draw){
        this.ui=ui;this.reads=reads;this.eligible=eligible;this.draw=draw;
    }
    void show(ElysiumCharacterPicker.FloatingFrame next){
        show(next,false);
    }
    void show(ElysiumCharacterPicker.FloatingFrame next,boolean playOnce){
        clear();frame=next;appearance=new Object();play=playOnce;draw.accept(null,"Checking");confirm();
    }
    void pauseMotion(){
        play=false;motionOwner=null;if(motion!=null){motion.stop();motion=null;}
    }
    void clear(){
        ui.removeCallbacks(check);ui.removeCallbacks(timeout);
        pauseMotion();presented=false;appearance=null;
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
                if(!presented){
                    presented=true;draw.accept(selected.pixels(),selected.selected().displayName());
                    if(play&&(startMotion==null||beginMotion(startMotion)==null)){
                        if(frame==selected&&motionOwner==null)ended();
                        return;
                    }
                }
                if(frame!=selected)return;
                ui.postDelayed(check,1000);
            });
        });}catch(RejectedExecutionException stopped){ended();}
    }
}
