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
    private volatile boolean stopped;
    ElysiumFloatingMotion(Handler ui,ElysiumCharacterPicker.FloatingFrame source,Consumer<Bitmap> draw,Runnable fail){
        this.ui=ui;this.source=source;this.draw=draw;this.fail=fail;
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
            boolean initial=clock==null;
            ElysiumCharacterMotion.Sample sample=initial?null:clock.sample(System.nanoTime());
            int clip=source.selected().timeline().selected().index();
            ElysiumCharacter.Request request=state.sample(clip,initial?0:sample.phase());pending=request;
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
                ui.post(()->{
                    if(stopped||pending!=request)return;pending=null;
                    if(!source.authority().current()||pixels==null||!state.accept(request,result)){fail.run();return;}
                    draw.accept(pixels);if(stopped)return;
                    try{
                        if(initial)clock=new ElysiumCharacterMotion(source.selected(),System.nanoTime());
                        if(!initial&&sample.complete()){stop();return;}
                        // Backpressure: sample the real clock after rendering,
                        // skip missed intervals and never fill a frame queue.
                        if(!ui.postDelayed(next,80))fail.run();
                    }catch(RuntimeException invalidClip){fail.run();}
                });
            });
        }catch(RuntimeException|LinkageError unavailable){fail.run();}
    }
    @Override public void stop(){
        if(stopped)return;
        stopped=true;signal.cancel();ui.removeCallbacks(next);
        if(clock!=null)clock.stop();
        if(pending!=null){try{ElysiumCharacter.cancel(pending.token());}catch(RuntimeException|LinkageError unavailable){}pending=null;}
        synchronized(this){if(pinned!=null){try{pinned.close();}catch(IOException ignored){}pinned=null;}}
        worker.shutdownNow();state.clear();
    }
}
