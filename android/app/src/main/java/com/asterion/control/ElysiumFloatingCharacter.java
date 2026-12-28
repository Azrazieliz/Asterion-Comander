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
    interface Motion {void stop();default boolean finished(){return false;}}
    // A user gives one exact signed clip a contextual role for the lifetime
    // of this visible lease. Never infer a clip's semantics from its index.
    enum Cue {
        WORK_STARTED("Native work starts"),
        ATTENTION_NEEDED("Native work becomes blocked"),
        WORK_IDLE("Native work becomes idle");
        final String label;
        Cue(String label){this.label=label;}
        boolean condition(int running,int queued,int blocked,int paused){
            return switch(this){
                case WORK_STARTED->running>0;
                case ATTENTION_NEEDED->blocked>0;
                case WORK_IDLE->running==0&&queued==0&&blocked==0&&paused==0;
            };
        }
    }
    private Cue cue;
    private Boolean priorCondition;
    private Object contextOwner,speechOwner;
    interface StartMotion {Motion start(ElysiumCharacterPicker.FloatingFrame frame,java.util.function.Consumer<Bitmap> draw,Runnable fail);}
    private StartMotion startMotion;
    private Motion motion;
    private boolean play;
    private volatile boolean presented;
    // The ordinary conversation receives only an opaque selection token.
    // The owner-reviewed Knowledge picker may explicitly include the exact
    // displayed representation metadata from this *same* live source.
    private volatile Object appearance;
    private Object motionOwner;
    record ReviewedPresentation(String namespace,String identity,String revision,String representation,String form,String displayName,
                                BooleanSupplier current){}
    ReviewedPresentation reviewPresentation(){
        if(android.os.Looper.myLooper()!=android.os.Looper.getMainLooper()||!eligible.getAsBoolean()||!presented||frame==null||!frame.authority().current())return null;
        Object exact=appearance;ElysiumCharacter.Selected source=frame.selected();ElysiumCharacterPicker.LibrarySource authority=frame.authority();
        return new ReviewedPresentation(source.namespace(),source.identity(),source.revision(),source.representation(),source.form(),source.displayName(),
            ()->appearance==exact&&presented&&authority.current());
    }
    Object clipToken(){
        return eligible.getAsBoolean()&&presented&&frame!=null&&frame.authority().current()
            &&frame.selected().mode()==ElysiumCharacter.MODEL&&frame.selected().timeline().selected()!=null?appearance:null;
    }
    Runnable linkClip(Object token,StartMotion start){
        if(token==null||clipToken()!=token)return null;
        Object owner=beginMotion(start);
        if(owner==null)return null;
        speechOwner=owner;
        // A dismissed Chat must not retain an old provider, bitmap, or window.
        var target=new java.lang.ref.WeakReference<>(this);
        return ()->{var view=target.get();if(view!=null)view.unlink(owner);};
    }
    // A frame can be shared by an ambient clip and successive speech turns.
    // Invalidate queued callbacks when playback stops even if the same
    // approved Character remains visible.
    private Object beginMotion(StartMotion start){
        stopMotion();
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
            if(motionOwner==owner)stopMotion();return null;
        }
        if(linked==null){if(motionOwner==owner)stopMotion();return null;}
        if(motionOwner!=owner||frame!=selected){linked.stop();return null;}
        motion=linked;return owner;
    }
    private void unlink(Object owner){
        if(motionOwner!=owner)return;
        stopMotion();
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
        show(next,playOnce,null);
    }
    void show(ElysiumCharacterPicker.FloatingFrame next,boolean playOnce,Cue selectedCue){
        if(selectedCue!=null&&(playOnce||next.selected().mode()!=ElysiumCharacter.MODEL||next.selected().timeline().selected()==null))
            throw new IllegalArgumentException("Select one authored contextual clip");
        clear();frame=next;appearance=new Object();play=playOnce;cue=selectedCue;draw.accept(null,"Checking");confirm();
    }
    void observeWork(int running,int queued,int blocked,int paused,boolean unknown){
        if(cue==null)return;
        if(!eligible.getAsBoolean()||frame==null||!frame.authority().current()){clear();return;}
        if(unknown){priorCondition=null;return;}
        boolean condition=cue.condition(running,queued,blocked,paused);
        Boolean old=priorCondition;priorCondition=condition;
        // A first or unknown observation is a baseline, not a transition.
        // Never start from a stale or unpresented permission, interrupt
        // spoken playback, or queue a gesture for a later cognitive state.
        if(old==null||old||!condition||!presented||startMotion==null||
                (speechOwner!=null&&motionOwner==speechOwner)||(motion!=null&&!motion.finished()))return;
        Object owner=beginMotion(startMotion);
        if(owner!=null)contextOwner=owner;
    }
    String contextCueLabel(){
        return cue!=null&&frame!=null&&frame.authority().current()&&eligible.getAsBoolean()?cue.label:null;
    }
    void disarmContext(){
        cue=null;priorCondition=null;
        if(contextOwner!=null&&motionOwner==contextOwner){
            stopMotion();
            if(frame!=null&&presented&&eligible.getAsBoolean()&&frame.authority().current())
                draw.accept(frame.pixels(),frame.selected().displayName());
        }
        contextOwner=null;
    }
    private void stopMotion(){
        play=false;motionOwner=null;contextOwner=null;speechOwner=null;
        if(motion!=null){motion.stop();motion=null;}
    }
    void pauseMotion(){cue=null;priorCondition=null;stopMotion();}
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
