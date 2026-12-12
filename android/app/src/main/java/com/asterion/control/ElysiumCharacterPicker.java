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
    private Uri source;
    private boolean active,picking;
    private CancellationSignal opening;

    ElysiumCharacterPicker(Activity screen,Runnable changed,Consumer<String> notice){
        this.screen=screen;this.changed=changed;this.notice=notice;
    }
    void start(){active=true;}
    void stop(){
        active=false;
        // A system picker temporarily stops its caller. Keep the outstanding
        // gesture only, never any previous URI, content, or pending projection.
        retire();
    }
    void destroy(){stop();picking=false;worker.shutdownNow();}
    ElysiumCharacter.Selected selected(){return focused.state.selected();}
    Bitmap image(){return focused.image;}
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

    private boolean readable(Uri uri){
        try{
            return android.provider.DocumentsContract.isDocumentUri(screen,uri)&&
                screen.checkUriPermission(uri,android.os.Process.myPid(),android.os.Process.myUid(),
                    Intent.FLAG_GRANT_READ_URI_PERMISSION)==android.content.pm.PackageManager.PERMISSION_GRANTED;
        }catch(RuntimeException unavailable){return false;}
    }

    void receive(int resultCode,Intent data){
        if(!picking)return;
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
        load(uri,focused,focused.state.choose());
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
        focused.clear();
        if(other!=null)other.clear();
        if(projecting!=null&&projecting!=focused)projecting.clear();
        other=null;projecting=null;editingB=false;source=null;
        if(opening!=null){opening.cancel();opening=null;}
    }

    private void load(Uri uri,Viewpoint target,ElysiumCharacter.Request request){
        ElysiumCharacter.Request previous=target.state.previousView(request);
        CancellationSignal signal=new CancellationSignal();
        opening=signal;projecting=target;
        signal.setOnCancelListener(()->{
            try{ElysiumCharacter.cancel(request.token());}
            catch(LinkageError unavailable){/* No native work can be signalled in this build. */}
        });
        notice.accept("");changed.run();
        worker.execute(()->{
            if(signal.isCanceled())return;
            ElysiumCharacter.Frame frame=null;
            Bitmap bitmap=null;
            boolean recovered=false;
            String error=FAILED;
            try(ParcelFileDescriptor file=readable(uri)?screen.getContentResolver().openFileDescriptor(uri,"r",signal):null){
                if(file==null||file.getStatSize()<=0)throw new IOException();
                if(signal.isCanceled())return;
                int descriptor=file.getFd();
                if(descriptor<0)throw new IOException();
                try{frame=ElysiumCharacter.project(descriptor,request);}
                catch(IllegalStateException failure){
                    // An edge-on mesh can have no visible face. Only on a turn,
                    // make at most one independent projection of the last exact
                    // view through this same descriptor. No provider retry, old
                    // pixels, or fallback to another representation.
                    error=failure.getMessage();
                    if(previous==null||signal.isCanceled()||!readable(uri))throw new IOException();
                    if(signal.isCanceled())return;
                    frame=ElysiumCharacter.project(descriptor,previous);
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
                    source=uri;focused.image=rendered;
                    if(restored)notice.accept("That angle couldn’t be shown. The previous view was rendered again.");
                }else{
                    // A failed revision or source check invalidates both cursors.
                    retire();
                    notice.accept(result==null?message:"The Character revision changed. Select the file again.");
                }
                changed.run();
            });
        });
    }
}
