package com.asterion.control;

import android.graphics.Bitmap;
import android.os.CancellationSignal;
import android.os.Handler;
import android.os.ParcelFileDescriptor;
import java.io.IOException;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;
import java.util.function.Consumer;

/** Play one signed, explicitly selected clip. Keep one verified original descriptor
 * and at most one outstanding native frame. The cursor verifies the exact signed
 * revision, model, identity, pose time and source clip before publishing pixels.
 * No disk copies, manufactured poses, autoplay, or looping. */
final class ElysiumFloatingMotion implements ElysiumFloatingCharacter.Motion {
    private final Handler ui;
    private final ElysiumCharacterPicker.FloatingFrame source;
    private final Consumer<Bitmap> draw;
    private final Runnable fail;
    private final ElysiumCharacter state;
    private final ExecutorService worker=Executors.newSingleThreadExecutor(r->{
        Thread t=new Thread(r,"Control selected clip");t.setDaemon(true);return t;
    });
    private final CancellationSignal signal=new CancellationSignal();
    private final Runnable next=this::advance;
    private ElysiumCharacterMotion clock;
    private ElysiumCharacter.Request pending;
    private ParcelFileDescriptor pinned;
    // Null means the exact source turn ended. A zero rate means its device
    // head has not yet advanced; never advance those frames from a timer.
    record AudioPosition(long frames,int rate){}
    interface SpeechClock { AudioPosition position(); }
    private final SpeechClock speech;
    private long lastFrames=-1;
    private int audioRate;
    private volatile boolean stopped;
    ElysiumFloatingMotion(Handler ui,ElysiumCharacterPicker.FloatingFrame source,Consumer<Bitmap> draw,Runnable fail){
        this(ui,source,draw,fail,null);
    }
    ElysiumFloatingMotion(Handler ui,ElysiumCharacterPicker.FloatingFrame source,Consumer<Bitmap> draw,Runnable fail,SpeechClock speech){
        this.ui=ui;this.source=source;this.draw=draw;this.fail=fail;this.speech=speech;
        state=ElysiumCharacter.motionCursor(source.selected());
        if(!ui.post(next)){stop();throw new IllegalStateException("Display stopped");}
    }
    // A render borrows an independent descriptor, so cancelling never invalidates
    // an fd underneath concurrent native code. Late opens close before handoff.
    private ParcelFileDescriptor borrow()throws Exception{
        synchronized(this){if(stopped)throw new IOException();if(pinned!=null)return ParcelFileDescriptor.dup(pinned.getFileDescriptor());}
        ParcelFileDescriptor opened=source.authority().open(signal);
        if(opened==null)throw new IOException();
        synchronized(this){
            if(stopped){opened.close();throw new IOException();}
            pinned=opened;return ParcelFileDescriptor.dup(opened.getFileDescriptor());
        }
    }
    private void advance(){
        if(stopped)return;
        if(!source.authority().current()){fail.run();return;}
        try{
            // Start the monotonic clock after pinning the first actually shown
            // authored pose; provider/renderer startup must not skip the clip.
            boolean initial=clock==null&&speech==null;
            final ElysiumCharacterMotion.Sample sample;
            if(speech!=null){
                AudioPosition played=speech.position();
                if(played==null){stop();return;}
                if(played.rate()==0){schedule();return;}
                if(audioRate!=0&&(played.rate()!=audioRate||played.frames()<lastFrames)){stop();return;}
                audioRate=played.rate();
                if(played.frames()==lastFrames){schedule();return;}
                if(clock==null)clock=new ElysiumCharacterMotion(source.selected(),0);
                sample=clock.samplePlayedFrames(played.frames(),played.rate());lastFrames=played.frames();
            }else sample=initial?null:clock.sample(System.nanoTime());
            int clip=source.selected().timeline().selected().index();
            ElysiumCharacter.Request request=state.sample(clip,initial?0:sample.phase());pending=request;
            final long sampledFrames=lastFrames;
            worker.execute(()->{
                ElysiumCharacter.Frame frame=null;Bitmap bitmap=null;
                try(ParcelFileDescriptor file=borrow()){
                    signal.throwIfCanceled();
                    if(!source.authority().current())throw new IOException();
                    frame=ElysiumCharacter.project(file.getFd(),request);
                    signal.throwIfCanceled();
                    if(!source.authority().current()||!source.selected().revision().equals(frame.revision()))throw new IOException();
                    bitmap=Bitmap.createBitmap(frame.argb(),frame.width(),frame.height(),Bitmap.Config.ARGB_8888);
                }catch(Exception|LinkageError unavailable){frame=null;bitmap=null;}
                ElysiumCharacter.Frame result=frame;Bitmap pixels=bitmap;
                boolean posted=ui.post(()->{
                    if(stopped||pending!=request){discard(pixels);return;}pending=null;
                    if(!source.authority().current()||pixels==null||!state.accept(request,result)){discard(pixels);fail.run();return;}
                    // Rendering can finish after Stop, a route change, or a
                    // stalled output. Never present that late pose as speech.
                    if(speech!=null){
                        AudioPosition now=speech.position();
                        if(now==null){discard(pixels);stop();return;}
                        if(now.rate()==0){discard(pixels);schedule();return;}
                        if(now.frames()<sampledFrames||now.rate()!=audioRate){discard(pixels);stop();return;}
                        if(!ElysiumPlaybackClock.presentationCurrent(sampledFrames,now.frames(),audioRate)){
                            discard(pixels);schedule();return;
                        }
                    }
                    draw.accept(pixels);if(stopped)return;
                    try{
                        if(initial)clock=new ElysiumCharacterMotion(source.selected(),System.nanoTime());
                        if(!initial&&sample.complete()){stop();return;}
                        // Backpressure: sample the real clock after rendering,
                        // skip missed intervals and never fill a frame queue.
                        schedule();
                    }catch(RuntimeException invalidClip){fail.run();}
                });
                if(!posted){
                    discard(pixels);signal.cancel();
                    // No UI turn can adopt this descriptor or frame again.
                    synchronized(this){if(pinned!=null){try{pinned.close();}catch(IOException ignored){}pinned=null;}}
                    worker.shutdown();
                }
            });
        }catch(RuntimeException|LinkageError unavailable){fail.run();}
    }
    private static void discard(Bitmap unpresented){if(unpresented!=null)unpresented.recycle();}
    private void schedule(){if(!ui.postDelayed(next,80))fail.run();}
    @Override public boolean finished(){return stopped;}
    @Override public void stop(){
        if(stopped)return;
        stopped=true;signal.cancel();ui.removeCallbacks(next);
        if(clock!=null)clock.stop();
        if(pending!=null){try{ElysiumCharacter.cancel(pending.token());}catch(RuntimeException|LinkageError unavailable){}pending=null;}
        synchronized(this){if(pinned!=null){try{pinned.close();}catch(IOException ignored){}pinned=null;}}
        worker.shutdownNow();state.clear();
    }
}
