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
    private final ElysiumCharacter state=new ElysiumCharacter();
    private final ExecutorService worker=Executors.newSingleThreadExecutor();
    private Uri source;
    private Bitmap image;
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
    ElysiumCharacter.Selected selected(){return state.selected();}
    Bitmap image(){return image;}
    boolean busy(){return state.busy();}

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
        load(uri,state.choose());
    }

    void display(ElysiumCharacter.Selected expected,int mode,int delta){
        if(!active||picking||busy()||expected==null||expected!=state.selected()||source==null)return;
        load(source,state.switchTo(mode,delta));
    }

    boolean canResumePose(){return active&&!picking&&source!=null&&state.canResumePose();}
    void resumePose(ElysiumCharacter.Selected expected){
        if(!canResumePose()||expected!=state.selected())return;
        load(source,state.resumePose());
    }

    void viewAt(ElysiumCharacter.Selected expected,int turn){
        if(!active||picking||busy()||expected==null||expected!=state.selected()||source==null
                ||expected.mode()!=ElysiumCharacter.MODEL||turn<0||turn>=24
                ||Math.floorMod(expected.turn(),24)==turn)return;
        load(source,state.viewAt(turn));
    }

    void sample(ElysiumCharacter.Selected expected,int clip,int phase){
        if(!active||picking||busy()||expected==null||expected!=state.selected()||source==null)return;
        load(source,state.sample(clip,phase));
    }

    void selectKey(ElysiumCharacter.Selected expected,int clip,int key){
        if(!active||picking||busy()||expected==null||expected!=state.selected()||source==null)return;
        load(source,state.selectKey(clip,key));
    }

    void clear(){
        retire();
        if(active)changed.run();
    }
    private void retire(){
        state.clear();source=null;image=null;
        if(opening!=null){opening.cancel();opening=null;}
    }

    private void load(Uri uri,ElysiumCharacter.Request request){
        ElysiumCharacter.Request previous=state.previousView(request);
        CancellationSignal signal=new CancellationSignal();
        opening=signal;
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
                if(!active||!state.current(request)||signal.isCanceled())return;
                opening=null;
                if(!readable(uri)){
                    retire();notice.accept("Document access ended. Select the file again.");
                }else if(restored?state.restoreView(request,result):state.accept(request,result)){
                    source=uri;image=rendered;
                    if(restored)notice.accept("That angle couldn’t be shown. The previous view was rendered again.");
                }else{
                    source=null;image=null;
                    notice.accept(result==null?message:"The Character revision changed. Select the file again.");
                }
                changed.run();
            });
        });
    }
}
