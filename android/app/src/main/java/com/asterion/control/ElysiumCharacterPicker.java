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
import java.util.concurrent.Future;
import java.util.concurrent.RejectedExecutionException;
import java.util.concurrent.SynchronousQueue;
import java.util.concurrent.ScheduledThreadPoolExecutor;
import java.util.concurrent.ThreadPoolExecutor;
import java.util.concurrent.TimeUnit;
import java.util.function.Consumer;

/**
 * Foreground, one-document display. A picker result is neither a grant over
 * Nexus nor approval to execute, retain, or export anything in the package.
 */
final class ElysiumCharacterPicker {
    static final int REQUEST=7133,LIBRARY_REQUEST=7134;
    private static final String FAILED="Could not read this Character file. Choose a local, readable K01 .asterion document.";
    private final Activity screen;
    private final Runnable changed;
    private final Consumer<String> notice;
    @FunctionalInterface interface LibraryChooser {LibraryRequest prepare()throws Exception;}
    interface LibraryRequest {
        Intent intent();
        LibrarySource accept(Intent result)throws Exception;
    }
    interface LibrarySource {
        boolean current();
        ParcelFileDescriptor open(CancellationSignal stop)throws Exception;
        String revision();
        void confirm(CancellationSignal stop)throws Exception;
        void close();
    }
    static final class LibraryFailure extends IOException {
        LibraryFailure(String notice){super(notice);}
    }
    private final LibraryChooser libraryChooser;
    private LibraryRequest requestedLibrary;
    private LibrarySource library,deferredLibrary;
    private LibraryWatch watching;
    private static final ScheduledThreadPoolExecutor WATCHES=new ScheduledThreadPoolExecutor(1,r->{
        Thread thread=new Thread(r,"Control Character read authority");thread.setDaemon(true);return thread;
    });
    static {WATCHES.setRemoveOnCancelPolicy(true);}
    // No continuation or re-select on revoke. Nexus cannot recall delivered
    // bytes, so explicitly remove settled pixels if authority stops verifying.
    private final class LibraryWatch implements Runnable {
        final LibrarySource watched;
        final CancellationSignal stop=new CancellationSignal();
        private Future<?> next;
        LibraryWatch(LibrarySource watched){this.watched=watched;}
        synchronized void schedule(){
            if(!stop.isCanceled())next=WATCHES.schedule(this,1000,TimeUnit.MILLISECONDS);
        }
        synchronized void end(){
            stop.cancel();
            if(next!=null)next.cancel(true);
        }
        public void run(){
            try{
                if(stop.isCanceled())return;
                watched.confirm(stop);schedule();
            }catch(Exception unconfirmed){
                screen.runOnUiThread(()->{
                    if(active&&watching==this&&!stop.isCanceled()){
                        retire();notice.accept("Nexus access could not be confirmed. Character was cleared.");
                        changed.run();
                    }
                });
            }
        }
    }
    private static final class Viewpoint {
        final ElysiumCharacter state;
        Bitmap image;
        Viewpoint(ElysiumCharacter state){this.state=state;}
        void clear(){state.clear();image=null;}
    }
    private Viewpoint focused=new Viewpoint(new ElysiumCharacter()),other,projecting;
    private boolean editingB;
    // A provider can ignore cancellation until it returns a descriptor. Allow
    // one replacement without queuing stale picks or growing a pool per Activity.
    // The native renderer still enforces a single active projection.
    private static final ExecutorService PREVIEWS=new ThreadPoolExecutor(0,2,30,TimeUnit.SECONDS,
        new SynchronousQueue<>(),r->{
            Thread thread=new Thread(r,"Control Character preview");thread.setDaemon(true);return thread;
        });
    private static final String OCCUPIED="Character previews are still busy. Try again when a file has closed.";
    private Future<?> preview;
    private Uri source,deferredPick;
    private boolean active,picking;
    private CancellationSignal opening;

    ElysiumCharacterPicker(Activity screen,Runnable changed,Consumer<String> notice){
        this(screen,changed,notice,null);
    }
    ElysiumCharacterPicker(Activity screen,Runnable changed,Consumer<String> notice,LibraryChooser libraryChooser){
        this.screen=screen;this.changed=changed;this.notice=notice;this.libraryChooser=libraryChooser;
    }
    void start(){
        active=true;
        Uri uri=deferredPick;deferredPick=null;
        LibrarySource granted=deferredLibrary;deferredLibrary=null;
        if(granted!=null)openLibrary(granted);
        else if(uri!=null)openPicked(uri);
    }
    // A configuration change may replace the screen while the system picker
    // is still open. Move the gesture once, never a result, URI, or grant.
    static final class LocalPickerHandoff {
        private boolean pending=true;
        private LibraryRequest requestedLibrary;
        private LocalPickerHandoff(LibraryRequest requestedLibrary){this.requestedLibrary=requestedLibrary;}
        private boolean take(){boolean hadRequest=pending;pending=false;return hadRequest;}
    }
    LocalPickerHandoff detachLocalPickerForRecreation(){
        if(!picking)return null;
        picking=false;
        LibraryRequest request=requestedLibrary;requestedLibrary=null;
        return new LocalPickerHandoff(request);
    }
    void resumeLocalPickerAfterRecreation(Object retained){
        if(retained instanceof LocalPickerHandoff handoff&&handoff.take()&&!active&&!picking&&deferredPick==null
                &&deferredLibrary==null){
            requestedLibrary=handoff.requestedLibrary;handoff.requestedLibrary=null;picking=true;
        }
    }
    void stop(){
        active=false;
        // A system picker temporarily stops its caller. Keep the outstanding
        // gesture only, never any previous URI, content, or pending projection.
        retire();
    }
    void destroy(){stop();picking=false;requestedLibrary=null;}
    ElysiumCharacter.Selected selected(){return focused.state.selected();}
    Bitmap image(){return focused.image;}
    /** Borrow only the currently admitted foreground projection. No new read,
     * source grant, copied pixels or independently retained Character identity. */
    ElysiumRoomPanel.Resident roomResident(){
        ElysiumCharacter.Selected selected=selected();Bitmap pixels=image();
        if(!active||picking||busy()||selected==null||pixels==null||pixels.isRecycled())return null;
        try{
            if(library!=null){if(!selected.revision().equals(library.revision())||!library.current())return null;}
            else if(source==null||!readable(source))return null;
            return new ElysiumRoomPanel.Resident(selected,pixels);
        }catch(RuntimeException revoked){return null;}
    }
    ElysiumCharacter.Selected companion(){return other==null?null:other.state.selected();}
    Bitmap companionImage(){return other==null?null:other.image;}
    boolean editingB(){return editingB;}
    boolean busy(){return projecting!=null;}

    void choose(){
        if(!active||picking||busy())return;
        if(!NativeControlKernel.available()){
            notice.accept("Native Character rendering is unavailable in this build.");
            return;
        }
        Intent picker=new Intent(Intent.ACTION_OPEN_DOCUMENT).setType("*/*")
            .addCategory(Intent.CATEGORY_OPENABLE).putExtra(Intent.EXTRA_LOCAL_ONLY,true)
            .addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION);
        picking=true;
        try{screen.startActivityForResult(picker,REQUEST);}
        catch(RuntimeException unavailable){picking=false;notice.accept("No document picker is available.");}
    }

    boolean canChooseLibrary(){return libraryChooser!=null;}
    void chooseLibrary(){
        if(!active||picking||busy()||libraryChooser==null)return;
        if(!NativeControlKernel.available()){
            notice.accept("Native Character rendering is unavailable in this build.");return;
        }
        try{
            requestedLibrary=libraryChooser.prepare();
            picking=true;screen.startActivityForResult(requestedLibrary.intent(),LIBRARY_REQUEST);
        }catch(Exception unavailable){
            picking=false;requestedLibrary=null;
            notice.accept("Scoped Nexus access is unavailable. Check that the signed Nexus build supports it and is approved in app integrations.");
        }
    }
    void receiveLibrary(int resultCode,Intent data){
        if(!picking||requestedLibrary==null)return;
        LibraryRequest pending=requestedLibrary;
        picking=false;requestedLibrary=null;
        if(resultCode!=Activity.RESULT_OK)return;
        try{
            LibrarySource accepted=pending.accept(data);
            if(active)openLibrary(accepted);
            else deferredLibrary=accepted;
        }catch(Exception denied){notice.accept("Nexus access was not approved or ended. Select the Character again.");}
    }
    private void openLibrary(LibrarySource granted){
        if(!granted.current()){
            granted.close();notice.accept("Nexus access ended. Select the Character again.");return;
        }
        retire();library=granted;load(null,focused,focused.state.choose());
    }

    private boolean readable(Uri uri){
        try{
            return android.provider.DocumentsContract.isDocumentUri(screen,uri)&&
                screen.checkUriPermission(uri,android.os.Process.myPid(),android.os.Process.myUid(),
                    Intent.FLAG_GRANT_READ_URI_PERMISSION)==android.content.pm.PackageManager.PERMISSION_GRANTED;
        }catch(RuntimeException unavailable){return false;}
    }

    void receive(int resultCode,Intent data){
        if(!picking||requestedLibrary!=null)return;
        picking=false;
        if(resultCode!=Activity.RESULT_OK)return;
        Uri uri=data==null?null:data.getData();
        if(uri==null||!ContentResolver.SCHEME_CONTENT.equals(uri.getScheme())
                ||uri.getAuthority()==null||uri.getAuthority().isBlank()
                ||(data.getFlags()&Intent.FLAG_GRANT_READ_URI_PERMISSION)==0
                ||(data.getClipData()!=null&&(data.getClipData().getItemCount()!=1
                    ||!uri.equals(data.getClipData().getItemAt(0).getUri())))){
            if(active)notice.accept("Choose one readable document with the Android picker.");
            return;
        }
        // A result can arrive before onStart. Never retain the result Intent
        // or query the provider while the screen is stopped.
        if(active)openPicked(uri);else deferredPick=uri;
    }

    private void openPicked(Uri uri){
        if(!readable(uri)){
            notice.accept("Choose one readable document with the Android picker.");
            return;
        }
        retire();
        load(uri,focused,focused.state.choose());
    }

    private boolean ready(ElysiumCharacter.Selected expected){
        if(library!=null&&!library.current()){
            retire();notice.accept("Nexus access ended. Select the Character again.");changed.run();return false;
        }
        return active&&!picking&&!busy()&&expected!=null&&expected==selected()&&(source!=null||library!=null);
    }

    void display(ElysiumCharacter.Selected expected,int mode,int delta){
        if(ready(expected))load(source,focused,focused.state.switchTo(mode,delta));
    }

    /** A separate explicit gesture moves one approved Nexus projection, not the
     * source file, provider token or a persisted permission, to the visible service. */
    record FloatingFrame(Bitmap pixels,ElysiumCharacter.Selected selected,LibrarySource authority){}
    boolean canFloat(ElysiumCharacter.Selected expected){
        return active&&!picking&&!busy()&&expected!=null&&expected==selected()&&image()!=null&&library!=null;
    }
    FloatingFrame moveToFloating(ElysiumCharacter.Selected expected){
        if(!canFloat(expected)||!ready(expected)||!expected.revision().equals(library.revision()))return null;
        FloatingFrame frame=new FloatingFrame(image(),expected,library);
        library=null; // retire the picker and its watch, but ownership of this lease moved.
        retire();changed.run();return frame;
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
        if(library==null&&!readable(source)){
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
        focused.clear();
        if(other!=null)other.clear();
        if(projecting!=null&&projecting!=focused)projecting.clear();
        other=null;projecting=null;editingB=false;source=null;deferredPick=null;
        if(opening!=null){opening.cancel();opening=null;}
        if(preview!=null){preview.cancel(true);preview=null;}
        if(watching!=null){watching.end();watching=null;}
        if(library!=null){library.close();library=null;}
        if(deferredLibrary!=null){deferredLibrary.close();deferredLibrary=null;}
    }

    private boolean allowed(Uri uri,LibrarySource scoped){return scoped==null?readable(uri):scoped.current();}
    private ParcelFileDescriptor open(Uri uri,LibrarySource scoped,CancellationSignal signal)throws Exception{
        if(signal.isCanceled()||!allowed(uri,scoped)||signal.isCanceled())return null;
        return scoped==null?screen.getContentResolver().openFileDescriptor(uri,"r",signal):scoped.open(signal);
    }

    private void load(Uri uri,Viewpoint target,ElysiumCharacter.Request request){
        LibrarySource scoped=library;
        ElysiumCharacter.Request previous=target.state.previousView(request);
        CancellationSignal signal=new CancellationSignal();
        opening=signal;projecting=target;
        signal.setOnCancelListener(()->{
            try{ElysiumCharacter.cancel(request.token());}
            catch(LinkageError unavailable){/* No native work can be signalled in this build. */}
        });
        notice.accept("");changed.run();
        try{preview=PREVIEWS.submit(()->{
            if(signal.isCanceled())return;
            ElysiumCharacter.Frame frame=null;
            Bitmap bitmap=null;
            boolean recovered=false;
            String error=scoped==null?FAILED:"The selected Nexus Character could not be verified and rendered.";
            try(ParcelFileDescriptor file=open(uri,scoped,signal)){
                // A late return still owns a descriptor to close, but no
                // authority to inspect it if cancellation or revocation won.
                if(signal.isCanceled())return;
                if(file==null||!allowed(uri,scoped))throw new IOException();
                if(signal.isCanceled())return;
                if(file.getStatSize()<=0)throw new IOException();
                if(signal.isCanceled())return;
                int descriptor=file.getFd();
                if(descriptor<0)throw new IOException();
                if(signal.isCanceled())return;
                try{frame=ElysiumCharacter.project(descriptor,request);}
                catch(IllegalStateException failure){
                    // An edge-on mesh can have no visible face. Only on a turn,
                    // make at most one independent projection of the last exact
                    // view through this same descriptor. No provider retry, old
                    // pixels, or fallback to another representation.
                    error=failure.getMessage();
                    if(previous==null||signal.isCanceled()||!allowed(uri,scoped))throw new IOException();
                    if(signal.isCanceled())return;
                    frame=ElysiumCharacter.project(descriptor,previous);
                    recovered=true;
                }
                if(signal.isCanceled())return;
                if(scoped!=null){
                    if(!frame.revision().equals(scoped.revision()))
                        throw new LibraryFailure("The signed Character revision differs from the one selected in Nexus.");
                    scoped.confirm(signal);
                }
                if(signal.isCanceled())return;
                bitmap=Bitmap.createBitmap(frame.argb(),frame.width(),frame.height(),Bitmap.Config.ARGB_8888);
            }catch(Exception|LinkageError failure){
                if(failure instanceof LibraryFailure denied)error=denied.getMessage();
                frame=null;bitmap=null;
            }
            if(signal.isCanceled())return;
            ElysiumCharacter.Frame result=frame;
            Bitmap rendered=bitmap;
            String message=error;
            boolean restored=recovered;
            screen.runOnUiThread(()->{
                if(!active||projecting!=target||opening!=signal||!target.state.current(request)||signal.isCanceled())return;
                opening=null;preview=null;projecting=null;
                if(!allowed(uri,scoped)){
                    retire();notice.accept(scoped==null?"Document access ended. Select the file again.":
                        result!=null?"Nexus access ended. Select the Character again.":message);
                }else if(restored?target.state.restoreView(request,result):target.state.accept(request,result)){
                    if(target!=focused){
                        // A failed second angle can revalidate A, never mint B
                        // from the recovery frame or retain stale A pixels.
                        if(restored)focused.clear();
                        else{other=focused;editingB=true;}
                        focused=target;
                    }
                    source=uri;focused.image=rendered;
                    if(scoped!=null&&watching==null){watching=new LibraryWatch(scoped);watching.schedule();}
                    if(restored)notice.accept("That angle couldn’t be shown. The previous view was rendered again.");
                }else{
                    // A failed revision or source check invalidates both cursors.
                    retire();
                    notice.accept(result==null?message:"The Character revision changed. Select the file again.");
                }
                changed.run();
            });
        });}catch(RuntimeException unavailable){
            retire();notice.accept(unavailable instanceof RejectedExecutionException?OCCUPIED:FAILED);changed.run();
        }
    }
}
