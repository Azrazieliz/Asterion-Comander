package com.asterion.control;

import android.app.Activity;
import android.content.ContentResolver;
import android.content.Intent;
import android.graphics.Bitmap;
import android.net.Uri;
import android.os.CancellationSignal;
import android.os.ParcelFileDescriptor;
import java.io.IOException;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;
import java.util.concurrent.ScheduledExecutorService;
import java.util.concurrent.ScheduledFuture;
import java.util.concurrent.TimeUnit;
import java.util.function.Consumer;

/**
 * Foreground, one-document display. A picker result is neither a grant over
 * Nexus nor approval to execute, retain, or export anything in the package.
 */
final class ElysiumCharacterPicker {
    static final int REQUEST=7133;
    private static final String FAILED="Could not read this Character file. Choose a local, readable K01 .asterion document.";
    private final Activity screen;
    private final Runnable changed;
    private final Consumer<String> notice;
    private static final class Viewpoint {
        final ElysiumCharacter state;
        Bitmap image;
        Viewpoint(ElysiumCharacter state){this.state=state;}
        void clear(){state.clear();image=null;}
    }
    private Viewpoint focused=new Viewpoint(new ElysiumCharacter()),other,projecting;
    private boolean editingB;
    private final ExecutorService worker=Executors.newSingleThreadExecutor();
    private final ScheduledExecutorService authorityChecks=Executors.newSingleThreadScheduledExecutor(r->{
        Thread thread=new Thread(r,"Control Character source authority");thread.setDaemon(true);return thread;
    });
    private volatile SourceWatch sourceWatch;
    private Uri source;
    private boolean active,picking,libraryPicking,offeredPersistence;
    private volatile Uri scopedSource;
    interface LibrarySource {
        void choose();boolean readable(Uri uri);String revision(Uri uri)throws Exception;
    }
    private LibrarySource librarySource;
    void librarySource(LibrarySource source){librarySource=source;}
    boolean canChooseLibrary(){return librarySource!=null;}
    interface PresenceActions {
        String use(Uri source,ElysiumCharacter.Selected selected,boolean persistable)throws Exception;
        boolean configured();String label();boolean canPlay();boolean playing();
        void clear();void play();void stop();
    }
    private PresenceActions presenceActions;
    void presenceActions(PresenceActions actions){presenceActions=actions;}
    boolean canAdopt(){return presenceActions!=null;}
    boolean presenceConfigured(){return presenceActions!=null&&presenceActions.configured();}
    String presenceLabel(){return presenceActions==null?"":presenceActions.label();}
    boolean presenceCanPlay(){return presenceActions!=null&&presenceActions.canPlay();}
    boolean presencePlaying(){return presenceActions!=null&&presenceActions.playing();}
    void useAsPresence(ElysiumCharacter.Selected expected){
        if(!ready(expected)||presenceActions==null)return;
        if(!readable(source)){retire();notice.accept("Document access ended. Select the file again.");changed.run();return;}
        try{notice.accept(presenceActions.use(source,expected,offeredPersistence));}
        catch(Exception unavailable){notice.accept("Could not use this Character for Elysium. The current selection was kept.");}
        changed.run();
    }
    void clearPresence(){if(presenceActions!=null){try{presenceActions.clear();notice.accept("Character manifestation cleared.");}catch(RuntimeException failure){notice.accept("Could not clear the Character selection.");}changed.run();}}
    void playPresence(){if(presenceActions!=null){try{presenceActions.play();}catch(RuntimeException failure){notice.accept("Choose an accessible authored model clip first.");}changed.run();}}
    void stopPresenceMotion(){if(presenceActions!=null){presenceActions.stop();changed.run();}}
    private CancellationSignal opening;
    /** A settled preview is still source-dependent output. Nexus can revoke a
     * scope without changing Control's local grant cache, so reopen that exact
     * URI periodically while visible. This reads no bytes and preserves no file
     * handle; ordinary document sources only need their current URI grant. */
    private final class SourceWatch implements AutoCloseable {
        final Uri uri;final boolean scoped;final CancellationSignal signal=new CancellationSignal();
        volatile ScheduledFuture<?> pending;
        SourceWatch(Uri uri){this.uri=uri;scoped=uri.equals(scopedSource);}
        boolean current(){return sourceWatch==this&&!signal.isCanceled();}
        void schedule(){
            if(!current())return;
            try{pending=authorityChecks.schedule(this::probe,1000,TimeUnit.MILLISECONDS);}
            catch(RuntimeException stopped){deny();}
        }
        void probe(){
            if(!current())return;boolean allowed=readable(uri);
            if(allowed&&scoped)try(ParcelFileDescriptor file=screen.getContentResolver().openFileDescriptor(uri,"r",signal)){
                allowed=file!=null&&file.getStatSize()>0&&file.getFd()>=0&&readable(uri);
            }catch(RuntimeException|IOException ended){allowed=false;}
            if(!current())return;if(allowed)schedule();else deny();
        }
        void deny(){
            if(!current())return;
            screen.runOnUiThread(()->{
                if(!active||!current()||!uri.equals(source))return;
                retire();notice.accept("Character source access ended. Select it again.");changed.run();
            });
        }
        public void close(){signal.cancel();ScheduledFuture<?> task=pending;if(task!=null)task.cancel(true);}
    }
    private void watchSource(){
        if(!active||source==null)return;SourceWatch old=sourceWatch;
        if(old!=null&&old.uri.equals(source)&&old.current())return;
        if(old!=null)old.close();SourceWatch next=new SourceWatch(source);sourceWatch=next;next.schedule();
    }
    private void unwatchSource(){SourceWatch prior=sourceWatch;sourceWatch=null;if(prior!=null)prior.close();}
    interface MotionScheduler extends AutoCloseable {
        long now();
        void after(Runnable callback,long delayMillis);
        void cancel();
        void close();
    }
    private static final class ForegroundMotionScheduler implements MotionScheduler {
        private final Activity screen;
        private final ScheduledExecutorService timer=Executors.newSingleThreadScheduledExecutor(r->{
            Thread thread=new Thread(r,"Control authored motion clock");thread.setDaemon(true);return thread;
        });
        private ScheduledFuture<?> pending;
        ForegroundMotionScheduler(Activity screen){this.screen=screen;}
        public long now(){return System.nanoTime();}
        public void after(Runnable callback,long delayMillis){
            cancel();pending=timer.schedule(()->screen.runOnUiThread(callback),delayMillis,TimeUnit.MILLISECONDS);
        }
        public void cancel(){if(pending!=null){pending.cancel(false);pending=null;}}
        public void close(){cancel();timer.shutdownNow();}
    }
    private final MotionScheduler motionScheduler;
    private ElysiumCharacterMotion motion;
    private long motionEpoch;
    private int displayedPhase=-1;
    private MotionBatch motionBatch;
    private static final class MotionBatch {
        final Viewpoint[] targets;
        final ElysiumCharacter.Request[] requests;
        final CancellationSignal signal=new CancellationSignal();
        final ElysiumCharacter.Projection projection;
        MotionBatch(Viewpoint[] targets,int clip,int phase){
            this.targets=targets;requests=new ElysiumCharacter.Request[targets.length];
            projection=new ElysiumCharacter.Projection();
            try{for(int i=0;i<targets.length;i++)requests[i]=targets[i].state.sample(clip,phase);}
            catch(RuntimeException failure){
                projection.close();for(int i=0;i<targets.length;i++)targets[i].state.cancelPending(requests[i]);throw failure;
            }
            signal.setOnCancelListener(projection::close);
        }
        void cancel(){signal.cancel();for(int i=0;i<targets.length;i++)targets[i].state.cancelPending(requests[i]);}
    }

    ElysiumCharacterPicker(Activity screen,Runnable changed,Consumer<String> notice){
        this(screen,changed,notice,new ForegroundMotionScheduler(screen));
    }
    ElysiumCharacterPicker(Activity screen,Runnable changed,Consumer<String> notice,MotionScheduler motionScheduler){
        this.screen=screen;this.changed=changed;this.notice=notice;
        this.motionScheduler=motionScheduler;
    }
    void start(){active=true;}
    void stop(){
        active=false;
        // A system picker temporarily stops its caller. Keep the outstanding
        // gesture only, never any previous URI, content, or pending projection.
        retire();
    }
    void destroy(){stop();picking=false;worker.shutdownNow();authorityChecks.shutdownNow();motionScheduler.close();}
    ElysiumCharacter.Selected selected(){return focused.state.selected();}
    Bitmap image(){return focused.image;}
    ElysiumCharacter.Selected companion(){return other==null?null:other.state.selected();}
    Bitmap companionImage(){return other==null?null:other.image;}
    boolean editingB(){return editingB;}
    boolean busy(){return projecting!=null||motion!=null;}
    boolean playing(){return motion!=null;}

    void play(ElysiumCharacter.Selected expected){
        if(!ready(expected)||expected.mode()!=ElysiumCharacter.MODEL||expected.timeline().selected()==null)return;
        ElysiumCharacterMotion clock;
        try{clock=new ElysiumCharacterMotion(expected,motionScheduler.now());}
        catch(IllegalArgumentException unavailable){notice.accept(unavailable.getMessage());return;}
        if(other!=null&&!clock.matches(other.state.selected())){
            notice.accept("Both views must show the same signed model before playing motion.");return;
        }
        motion=clock;displayedPhase=-1;long epoch=++motionEpoch;
        notice.accept("");changed.run();
        scheduleMotion(epoch,0);
    }
    void stopMotion(){
        if(motion==null)return;
        stopMotionWork();
        if(source!=null&&!readable(source))retire();
        if(active)changed.run();
    }
    private void stopMotionWork(){
        motionEpoch++;motionScheduler.cancel();
        if(motion!=null)motion.stop();motion=null;displayedPhase=-1;
        if(motionBatch!=null){
            motionBatch.cancel();motionBatch=null;opening=null;projecting=null;
        }
    }
    private void scheduleMotion(long epoch,long delay){
        try{motionScheduler.after(()->advanceMotion(epoch),delay);}
        catch(RuntimeException unavailable){
            stopMotionWork();notice.accept("Motion playback is unavailable. The last pose was kept.");changed.run();
        }
    }
    private void advanceMotion(long epoch){
        if(epoch!=motionEpoch||motion==null||!active||motionBatch!=null)return;
        if(source==null||!readable(source)){
            retire();notice.accept("Document access ended. Select the file again.");changed.run();return;
        }
        if(!motion.matches(selected())||(other!=null&&!motion.matches(other.state.selected()))){
            retire();notice.accept("The Character motion binding changed. Select the file again.");changed.run();return;
        }
        ElysiumCharacterMotion.Sample sample;
        try{sample=motion.sample(motionScheduler.now());}
        catch(IllegalStateException invalid){stopMotionWork();notice.accept(invalid.getMessage());changed.run();return;}
        if(sample.phase()==displayedPhase){scheduleMotion(epoch,33);return;}
        Viewpoint[] targets=other==null?new Viewpoint[]{focused}:new Viewpoint[]{focused,other};
        MotionBatch batch;
        try{batch=new MotionBatch(targets,motion.clip(),sample.phase());}
        catch(RuntimeException|LinkageError unavailable){
            stopMotionWork();notice.accept("Motion playback is unavailable. The last pose was kept.");changed.run();return;
        }
        motionBatch=batch;opening=batch.signal;projecting=focused;
        Uri uri=source;
        try{worker.execute(()->{
            ElysiumCharacter.Frame[] frames=new ElysiumCharacter.Frame[targets.length];
            Bitmap[] images=new Bitmap[targets.length];
            String error="Could not render the authored motion. Select the Character again.";
            try(ElysiumCharacter.Projection projection=batch.projection;
                ParcelFileDescriptor file=readable(uri)?openCharacter(uri,batch.signal):null){
                if(file==null||file.getStatSize()<=0||file.getFd()<0)throw new IOException();
                for(int i=0;i<targets.length;i++){
                    if(batch.signal.isCanceled()||!readable(uri))throw new IOException();
                    // The reservation predates publication of this batch. Stop
                    // retires it even between this check and native entry.
                    frames[i]=projection.project(file.getFd(),batch.requests[i]);
                    if(batch.signal.isCanceled())return;
                    images[i]=Bitmap.createBitmap(frames[i].argb(),frames[i].width(),frames[i].height(),Bitmap.Config.ARGB_8888);
                }
            }catch(RuntimeException|IOException|LinkageError failure){
                frames=new ElysiumCharacter.Frame[targets.length];images=new Bitmap[targets.length];
            }
            if(batch.signal.isCanceled())return;
            ElysiumCharacter.Frame[] result=frames;Bitmap[] rendered=images;
            screen.runOnUiThread(()->{
                if(epoch!=motionEpoch||motion==null||!active||motionBatch!=batch||batch.signal.isCanceled())return;
                for(int i=0;i<targets.length;i++)if(!targets[i].state.current(batch.requests[i])){
                    retire();notice.accept("The Character motion binding changed.");changed.run();return;
                }
                if(!readable(uri)){
                    retire();notice.accept("Document access ended. Select the file again.");changed.run();return;
                }
                // Both cameras are published together at exactly the same signed
                // clip/phase. A second-view failure must not expose half an update.
                for(int i=0;i<targets.length;i++){
                    if(!targets[i].state.accept(batch.requests[i],result[i])){
                        retire();notice.accept(error);changed.run();return;
                    }
                }
                for(int i=0;i<targets.length;i++)targets[i].image=rendered[i];
                motionBatch=null;opening=null;projecting=null;displayedPhase=sample.phase();
                if(sample.complete()){motion.stop();motion=null;motionScheduler.cancel();}
                changed.run();
                if(motion!=null)scheduleMotion(epoch,33);
            });
        });}catch(RuntimeException unavailable){
            stopMotionWork();notice.accept("Motion playback is unavailable. The last pose was kept.");changed.run();
        }
    }

    void choose(){
        if(!active||picking||busy())return;
        if(!NativeControlKernel.available()){
            notice.accept("Native Character rendering is unavailable in this build.");
            return;
        }
        Intent picker=new Intent(Intent.ACTION_OPEN_DOCUMENT).setType("*/*")
            .addCategory(Intent.CATEGORY_OPENABLE).putExtra(Intent.EXTRA_LOCAL_ONLY,true)
            .addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION);
        picking=true;libraryPicking=false;
        try{screen.startActivityForResult(picker,REQUEST);}
        catch(RuntimeException unavailable){picking=false;notice.accept("No document picker is available.");}
    }

    void chooseLibrary(){
        if(!active||picking||busy()||librarySource==null)return;
        if(!NativeControlKernel.available()){notice.accept("Native Character rendering is unavailable in this build.");return;}
        picking=true;libraryPicking=true;
        try{librarySource.choose();}
        catch(RuntimeException unavailable){picking=false;libraryPicking=false;notice.accept("Nexus Library is unavailable.");}
    }

    private boolean readable(Uri uri){
        try{
            // Scoped Library sources have process-held partner authority, not
            // Android URI grants. Never reinterpret one as a document grant.
            if(uri!=null&&uri.equals(scopedSource))return librarySource!=null&&librarySource.readable(uri);
            return android.provider.DocumentsContract.isDocumentUri(screen,uri)&&
                screen.checkUriPermission(uri,android.os.Process.myPid(),android.os.Process.myUid(),
                    Intent.FLAG_GRANT_READ_URI_PERMISSION)==android.content.pm.PackageManager.PERMISSION_GRANTED;
        }catch(RuntimeException unavailable){return false;}
    }

    void receive(int resultCode,Intent data){
        if(!picking||libraryPicking)return;
        picking=false;
        if(!active||resultCode!=Activity.RESULT_OK)return;
        Uri uri=data==null?null:data.getData();
        if(uri==null||!ContentResolver.SCHEME_CONTENT.equals(uri.getScheme())
                ||uri.getAuthority()==null||uri.getAuthority().isBlank()
                ||!readable(uri)
                ||(data.getFlags()&Intent.FLAG_GRANT_READ_URI_PERMISSION)==0
                ||(data.getClipData()!=null&&(data.getClipData().getItemCount()!=1
                    ||!uri.equals(data.getClipData().getItemAt(0).getUri())))){
            notice.accept("Choose one readable document with the Android picker.");
            return;
        }
        retire();
        // Android's FLAG_GRANT_PERSISTABLE_URI_PERMISSION is 0x40. Merely
        // receiving it does not retain access; only Use as Elysium may do so.
        offeredPersistence=(data.getFlags()&0x40)!=0;
        load(uri,focused,focused.state.choose());
    }

    void receiveLibrary(int resultCode,Intent data){
        if(!picking||!libraryPicking)return;
        picking=false;libraryPicking=false;
        if(!active||resultCode!=Activity.RESULT_OK||librarySource==null)return;
        Uri uri=data==null?null:data.getData();String revision;
        try{
            if(uri==null||!ContentResolver.SCHEME_CONTENT.equals(uri.getScheme())
                ||!librarySource.readable(uri)||(data.getClipData()!=null&&(data.getClipData().getItemCount()!=1
                ||!uri.equals(data.getClipData().getItemAt(0).getUri()))))throw new SecurityException();
            revision=librarySource.revision(uri);
            if(revision==null||!revision.matches("[0-9a-f]{64}"))throw new SecurityException();
        }catch(Exception unavailable){notice.accept("Nexus access or the selected revision changed. Choose the Character again.");return;}
        retire();scopedSource=uri;offeredPersistence=false;
        load(uri,focused,focused.state.choosePinned(revision));
    }

    private boolean ready(ElysiumCharacter.Selected expected){
        return active&&!picking&&!busy()&&expected!=null&&expected==selected()&&source!=null;
    }

    void display(ElysiumCharacter.Selected expected,int mode,int delta){
        if(ready(expected))load(source,focused,focused.state.switchTo(mode,delta));
    }

    boolean canResumePose(){return ready(selected())&&focused.state.canResumePose();}
    void resumePose(ElysiumCharacter.Selected expected){
        if(!canResumePose()||expected!=selected())return;
        load(source,focused,focused.state.resumePose());
    }

    void viewAt(ElysiumCharacter.Selected expected,int turn){
        if(!ready(expected)||expected.mode()!=ElysiumCharacter.MODEL||turn<0||turn>=24
                ||Math.floorMod(expected.turn(),24)==turn)return;
        load(source,focused,focused.state.viewAt(turn));
    }

    void compare(ElysiumCharacter.Selected expected,int turn){
        if(!ready(expected)||other!=null||expected.mode()!=ElysiumCharacter.MODEL||turn<0||turn>=24)return;
        // The comparison sheet owns same-angle feedback. A late duplicate
        // cannot overwrite an unrelated workspace notice after it closes.
        if(Math.floorMod(expected.turn(),24)==turn)return;
        // Keep A visible. B is published only after a new pinned projection
        // through the existing grant; no new picker, session or parallel read.
        Viewpoint next=new Viewpoint(focused.state.anotherView());
        load(source,next,next.state.viewAt(turn));
    }

    void changeFocus(ElysiumCharacter.Selected expected,boolean keepOnly){
        if(!ready(expected)||other==null)return;
        // Both views are already visible. Switching the controls should not
        // read the file, but must not expose either after access ends.
        if(!readable(source)){
            retire();notice.accept("Document access ended. Select the file again.");
        }else{
            if(keepOnly){
                other.clear();other=null;editingB=false;
            }else{
                Viewpoint old=focused;focused=other;other=old;editingB=!editingB;
            }
            focused.state.refocus();
            notice.accept("");
        }
        changed.run();
    }

    void sample(ElysiumCharacter.Selected expected,int clip,int phase){
        if(ready(expected))load(source,focused,focused.state.sample(clip,phase));
    }

    void selectKey(ElysiumCharacter.Selected expected,int clip,int key){
        if(ready(expected))load(source,focused,focused.state.selectKey(clip,key));
    }

    void clear(){
        retire();
        if(active)changed.run();
    }
    private void retire(){
        unwatchSource();
        stopMotionWork();
        focused.clear();
        if(other!=null)other.clear();
        if(projecting!=null&&projecting!=focused)projecting.clear();
        other=null;projecting=null;editingB=false;source=null;scopedSource=null;offeredPersistence=false;
        if(opening!=null){opening.cancel();opening=null;}
    }

    private ParcelFileDescriptor openCharacter(Uri uri,CancellationSignal signal)throws IOException{
        try{return NexusLibraryClient.openCharacter(screen,uri,signal);}
        catch(IOException failure){throw failure;}
        catch(Exception failure){throw new IOException("Character source unavailable",failure);}
    }
    private void load(Uri uri,Viewpoint target,ElysiumCharacter.Request request){
        ElysiumCharacter.Request previous=target.state.previousView(request);
        ElysiumCharacter.Projection projection;
        try{projection=new ElysiumCharacter.Projection();}
        catch(RuntimeException|LinkageError unavailable){retire();notice.accept(FAILED);changed.run();return;}
        CancellationSignal signal=new CancellationSignal();
        opening=signal;projecting=target;
        signal.setOnCancelListener(projection::close);
        notice.accept("");changed.run();
        try{worker.execute(()->{
            if(signal.isCanceled()){projection.close();return;}
            ElysiumCharacter.Frame frame=null;
            Bitmap bitmap=null;
            boolean recovered=false;
            String error=FAILED;
            try(ElysiumCharacter.Projection reserved=projection;
                ParcelFileDescriptor file=readable(uri)?openCharacter(uri,signal):null){
                if(file==null||file.getStatSize()<=0)throw new IOException();
                if(signal.isCanceled())return;
                int descriptor=file.getFd();
                if(descriptor<0)throw new IOException();
                try{frame=reserved.project(descriptor,request);}
                catch(IllegalStateException failure){
                    // An edge-on mesh can have no visible face. Only on a turn,
                    // make at most one independent projection of the last exact
                    // view through this same descriptor. No provider retry, old
                    // pixels, or fallback to another representation.
                    error=failure.getMessage();
                    if(previous==null||signal.isCanceled()||!readable(uri))throw new IOException();
                    if(signal.isCanceled())return;
                    frame=reserved.project(descriptor,previous);
                    recovered=true;
                }
                if(signal.isCanceled())return;
                bitmap=Bitmap.createBitmap(frame.argb(),frame.width(),frame.height(),Bitmap.Config.ARGB_8888);
            }catch(RuntimeException|IOException|LinkageError failure){
                frame=null;bitmap=null;
            }
            if(signal.isCanceled())return;
            ElysiumCharacter.Frame result=frame;
            Bitmap rendered=bitmap;
            String message=error;
            boolean restored=recovered;
            screen.runOnUiThread(()->{
                if(!active||projecting!=target||opening!=signal||!target.state.current(request)||signal.isCanceled())return;
                opening=null;projecting=null;
                if(!readable(uri)){
                    retire();notice.accept("Document access ended. Select the file again.");
                }else if(restored?target.state.restoreView(request,result):target.state.accept(request,result)){
                    if(target!=focused){
                        // A failed second angle can revalidate A, never mint B
                        // from the recovery frame or retain stale A pixels.
                        if(restored)focused.clear();
                        else{other=focused;editingB=true;}
                        focused=target;
                    }
                    source=uri;focused.image=rendered;watchSource();
                    if(restored)notice.accept("That angle couldn’t be shown. The previous view was rendered again.");
                }else{
                    // A failed revision or source check invalidates both cursors.
                    retire();
                    notice.accept(result==null?message:"The Character revision changed. Select the file again.");
                }
                changed.run();
            });
        });}catch(RuntimeException unavailable){projection.close();retire();notice.accept(FAILED);changed.run();}
    }
}
