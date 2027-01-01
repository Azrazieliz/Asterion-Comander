package com.asterion.control;

import android.app.Activity;
import android.content.Intent;
import java.util.concurrent.TimeUnit;
import org.json.JSONArray;
import org.json.JSONObject;

public final class NexusLibraryReadHost {
    private static final String TOKEN="c".repeat(64), ITEM="a".repeat(64), REV="b".repeat(64), OTHER="d".repeat(64);
    private static final String CONTRACT="asterion.control.library/1";
    private static final String AUTHORITY="com.asterion.nexus.control-library";
    private static int projections;
    private static String nativeRevision=REV;
    private static Runnable onProject=()->{};
    private final Activity screen=new Activity();
    private final byte[] content=new byte[256];
    private final ElysiumCharacterPicker picker=new ElysiumCharacterPicker(screen,()->{},msg->notice=msg,
        ()->NexusLibraryClient.prepare(screen));
    private String notice="";
    private NexusLibraryReadHost()throws Exception{
        for(int i=0;i<content.length;i++)content[i]=(byte)i;
        screen.resolver.content=content;screen.resolver.scope=TOKEN;
        screen.resolver.expectedUri="content://"+AUTHORITY+"/v1/read/"+TOKEN+"/"+ITEM+"/"+REV;
        rows(new JSONArray().put(k01()));
        picker.start();
    }
    private static boolean model;
    static ElysiumCharacter.Frame project(int descriptor,ElysiumCharacter.Request request){
        require(descriptor==9);projections++;onProject.run();
        if(model)return new ElysiumCharacter.Frame(nativeRevision,"host-only","neutral-character","neutral-model","Neutral model",
            ElysiumCharacter.MODEL,ElysiumCharacter.MODEL,1,1,new int[]{-1},new double[]{0,0,1,2},request.clip(),request.phase(),
            request.clip()==-1?-1:request.phase()/1000.,-1,"");
        return new ElysiumCharacter.Frame(nativeRevision,"host-only","neutral-character","neutral-surface","Neutral fixture",
            ElysiumCharacter.PLATE,ElysiumCharacter.PLATE,1,1,new int[]{-1},new double[0],-1,0,-1,-1,"");
    }
    private JSONObject k01()throws Exception{
        return new JSONObject().put("itemId",ITEM).put("revision",REV).put("type","K01")
            .put("bytes",256).put("sha256",NexusLibraryProtocol.hash(content)).put("mime","application/x-asterion");
    }
    private void rows(JSONArray items)throws Exception{
        screen.resolver.receipt=new JSONObject().put("contract",CONTRACT).put("items",items);
    }
    private static Intent grant(){
        return new Intent("fixture").putExtra("contract",CONTRACT).putExtra("authority",AUTHORITY)
            .putExtra("scope",TOKEN).putExtra("expires_at_ms",System.currentTimeMillis()+840000L);
    }
    private void choose(){
        picker.chooseLibrary();require(screen.launches==1);
        require(screen.last.action.equals("asterion.control.library.v1.request_read"));
        require(screen.last.component.name().equals("com.asterion.nexus.NexusControlLibraryConsentActivity"));
        require(screen.last.extras.isEmpty()&&screen.last.getData()==null&&screen.last.getFlags()==0);
    }
    private void settle()throws Exception{
        Runnable callback=screen.ui.poll(3500,TimeUnit.MILLISECONDS);
        if(callback==null)throw new AssertionError("No picker callback");
        callback.run();
        require(!picker.busy());
    }
    private void visible(){require(picker.selected()!=null&&picker.image()!=null);}
    private void blank(){require(picker.selected()==null&&picker.image()==null);}
    private static void require(boolean good){if(!good)throw new AssertionError();}
    private void run(String name)throws Exception{
        if(name.equals("missing-owner-approval"))AppBridge.version="";
        if(name.equals("provider-changed"))screen.pm.provider.grantUriPermissions=true;
        if(name.equals("missing-owner-approval")||name.equals("provider-changed")){
            picker.chooseLibrary();
            require(screen.launches==0&&screen.resolver.opens==0&&notice.contains("unavailable"));return;
        }

        model=name.equals("float-linked")||name.equals("float-contextual");
        choose();
        // Consent pauses Control. Do not fetch Library data before Control returns.
        picker.stop();
        Intent result=grant();
        switch(name){
            case "original"->rows(new JSONArray().put(k01()).put(new JSONObject().put("type","original").put("itemId",OTHER)
                .put("revision",OTHER).put("parentItemId",ITEM).put("parentRevision",REV)
                .put("sha256",OTHER).put("bytes",242).put("mime","image/png")));
            case "expired"->result.putExtra("expires_at_ms",System.currentTimeMillis()-100);
            case "app-replaced"->AppBridge.version="new installed revision";
            case "wrong-contract"->result.putExtra("contract","unrecognized fixture");
            case "extra-data"->result.putExtra("another","not part of the selection");
            case "modified-bytes"->screen.resolver.content=new byte[256];
            case "mutated-after-verification"->{
                screen.resolver.readFinished=()->content[0]=42;
                onProject=()->{try{require(android.os.ParcelFileDescriptor.presentedFirstByte()==0);}
                    catch(java.io.IOException failed){throw new AssertionError(failed);}};
            }
            case "truncated-file"->screen.resolver.content=new byte[255];
            case "other-revision"->nativeRevision=OTHER;
            case "out-of-scope"->screen.resolver.refusal="OUT_OF_SCOPE";
            case "revoked-before-project"->screen.resolver.readFinished=()->screen.resolver.refusal="REVOKED";
            case "revoked-after-project"->onProject=()->screen.resolver.refusal="REVOKED";
        }
        if(name.equals("rotation")){
            Object handoff=picker.detachLocalPickerForRecreation();
            picker.destroy();
            ElysiumCharacterPicker replacement=new ElysiumCharacterPicker(screen,()->{},msg->{});
            replacement.resumeLocalPickerAfterRecreation(handoff);
            replacement.receiveLibrary(Activity.RESULT_OK,result);require(screen.resolver.lists==0);
            replacement.start();
            Runnable publish=screen.ui.poll(3500,TimeUnit.MILLISECONDS);
            require(publish!=null);publish.run();
            require(replacement.selected()!=null&&replacement.image()!=null&&screen.resolver.opens==1);
            replacement.destroy();return;
        }
        picker.receiveLibrary(name.equals("cancelled")?0:Activity.RESULT_OK,result);
        require(screen.resolver.lists==0&&screen.resolver.opens==0);blank();
        picker.start();
        switch(name){
            case "wrong-contract","expired","cancelled","app-replaced","extra-data"->{
                require(!picker.busy()&&screen.resolver.lists==0&&screen.resolver.opens==0);blank();return;
            }
            case "late-revocation"->{
                Runnable publish=screen.ui.poll(3500,TimeUnit.MILLISECONDS);
                require(publish!=null);AppBridge.version="replaced after verification";publish.run();
                blank();require(projections==1);return;
            }
        }
        settle();
        switch(name){
            case "modified-bytes","truncated-file","revoked-before-project",
                 "revoked-after-project","other-revision","out-of-scope"->{
                blank();require(!notice.isBlank()&&(!notice.contains(TOKEN)));
                require(projections==(name.equals("revoked-after-project")||name.equals("other-revision")?1:0));
                if(name.equals("out-of-scope"))require(notice.contains("scope")&&screen.resolver.opens==0);
                if(name.equals("revoked-before-project")||name.equals("revoked-after-project"))require(notice.contains("access ended"));
                if(name.equals("truncated-file"))require(notice.contains("unreadable"));
                if(name.equals("modified-bytes"))require(notice.contains("approved bytes"));
                if(name.equals("other-revision"))require(notice.contains("revision differs"));
            }
            case "exact","original","mutated-after-verification"->{visible();require(projections==1&&screen.resolver.opens==1&&screen.resolver.lists==3);}
            case "idle-revocation"->{
                visible();screen.resolver.refusal="REVOKED";
                settle();blank();require(projections==1&&notice.contains("cleared"));
            }
            case "float-linked"->{
                visible();picker.sample(picker.selected(),0,500);settle();visible();
                var frame=picker.moveToFloating(picker.selected());picker.stop();blank();
                var jobs=new java.util.ArrayDeque<Runnable>();var h=new android.os.Handler();
                android.graphics.Bitmap[] image={null};boolean[] eligible={true};
                var overlay=new ElysiumFloatingCharacter(h,jobs::add,()->eligible[0],(pixels,text)->image[0]=pixels);
                class Motion implements ElysiumFloatingCharacter.StartMotion,ElysiumFloatingCharacter.Motion{
                    int stops;java.util.function.Consumer<android.graphics.Bitmap> draw;Runnable fail;
                    public void stop(){stops++;}
                    public ElysiumFloatingCharacter.Motion start(ElysiumCharacterPicker.FloatingFrame f,
                            java.util.function.Consumer<android.graphics.Bitmap> draw,Runnable fail){
                        require(f==frame);this.draw=draw;this.fail=fail;return this;
                    }
                }
                Motion ambient=new Motion();
                overlay.enableClips(ambient);
                overlay.show(frame,true);require(overlay.clipToken()==null);
                jobs.remove().run();h.posted.remove().run();
                Object selection=overlay.clipToken();require(selection!=null&&image[0]==frame.pixels());
                var reviewed=overlay.reviewPresentation();
                require(reviewed!=null&&reviewed.identity().equals(frame.selected().identity())&&reviewed.current().getAsBoolean());
                var offUi=new java.util.concurrent.atomic.AtomicReference<ElysiumFloatingCharacter.ReviewedPresentation>();
                var background=new Thread(()->offUi.set(overlay.reviewPresentation()));
                background.start();background.join();require(offUi.get()==null);
                // A queued ambient draw or failure must not outlive quiet mode.
                overlay.pauseMotion();
                require(ambient.stops==1);
                ambient.draw.accept(null);ambient.fail.run();
                require(image[0]==frame.pixels()&&overlay.clipToken()==selection);
                Motion a=new Motion(),b=new Motion();
                require(overlay.linkClip(new Object(),a)==null&&a.draw==null);
                var unlinkA=overlay.linkClip(selection,a);
                ambient.fail.run();ambient.draw.accept(null);
                require(image[0]==frame.pixels()&&overlay.clipToken()==selection&&a.stops==0);
                var unlinkB=overlay.linkClip(selection,b);
                require(unlinkA!=null&&unlinkB!=null&&a.stops==1&&b.stops==0);
                unlinkA.run();a.fail.run();a.draw.accept(null);
                require(b.stops==0&&image[0]==frame.pixels()&&overlay.clipToken()==selection);
                eligible[0]=false;require(overlay.clipToken()==null);
                unlinkB.run();unlinkB.run();require(b.stops==1&&image[0]==null&&overlay.clipToken()==null);
                require(overlay.reviewPresentation()==null&&!reviewed.current().getAsBoolean());
            }
            case "float-contextual"->{
                visible();picker.sample(picker.selected(),0,500);settle();visible();
                var frame=picker.moveToFloating(picker.selected());picker.stop();blank();
                var jobs=new java.util.ArrayDeque<Runnable>();var h=new android.os.Handler();
                android.graphics.Bitmap[] image={null};boolean[] eligible={true};
                var overlay=new ElysiumFloatingCharacter(h,jobs::add,()->eligible[0],(pixels,text)->image[0]=pixels);
                class Motion implements ElysiumFloatingCharacter.StartMotion,ElysiumFloatingCharacter.Motion{
                    int starts,stops;boolean done;
                    public void stop(){stops++;done=true;}
                    public boolean finished(){return done;}
                    public ElysiumFloatingCharacter.Motion start(ElysiumCharacterPicker.FloatingFrame f,
                            java.util.function.Consumer<android.graphics.Bitmap> draw,Runnable fail){
                        require(f==frame);starts++;done=false;return this;
                    }
                }
                Motion context=new Motion(),speech=new Motion();overlay.enableClips(context);
                overlay.show(frame,false,ElysiumFloatingCharacter.Cue.WORK_STARTED);
                overlay.observeWork(0,0,0,0,false);
                require(context.starts==0);
                jobs.remove().run();h.posted.remove().run();
                require(image[0]==frame.pixels()&&context.starts==0);
                overlay.observeWork(1,0,0,0,false);require(context.starts==1);
                overlay.observeWork(2,0,0,0,false);require(context.starts==1);
                context.done=true;overlay.observeWork(0,0,0,0,true);
                overlay.observeWork(1,0,0,0,false);require(context.starts==1);
                overlay.observeWork(0,0,0,0,false);
                overlay.observeWork(1,0,0,0,false);require(context.starts==2);
                var unlink=overlay.linkClip(overlay.clipToken(),speech);
                require(unlink!=null&&speech.starts==1);
                speech.done=true; // a completed visual clip can still belong to active speech
                overlay.observeWork(0,0,0,0,false);
                overlay.observeWork(1,0,0,0,false);require(context.starts==2&&speech.stops==0);
                overlay.disarmContext();require(speech.stops==0);
                unlink.run();require(speech.stops==1&&image[0]==frame.pixels());
                overlay.observeWork(0,0,0,0,false);
                overlay.observeWork(1,0,0,0,false);require(context.starts==2);
                overlay.clear();require(overlay.clipToken()==null);
            }
            case "float-revoke","float-timeout","float-lock","float-dismiss"->{
                visible();var selected=picker.selected();var exact=picker.image();
                require(picker.canFloat(selected));
                require(picker.moveToFloating(null)==null);
                var frame=picker.moveToFloating(selected);
                require(frame!=null&&frame.pixels()==exact&&frame.selected()==selected);
                picker.stop();blank();require(frame.authority().current()&&screen.resolver.closes==0);
                require(!picker.canFloat(selected)&&picker.moveToFloating(selected)==null);
                var jobs=new java.util.ArrayDeque<Runnable>();
                var handler=new android.os.Handler();
                android.graphics.Bitmap[] shown={null};String[] label={null};boolean[] allowed={true};
                var overlay=new ElysiumFloatingCharacter(handler,jobs::add,()->allowed[0],(pixels,text)->{
                    shown[0]=pixels;label[0]=text;
                });
                overlay.show(frame);require(shown[0]==null&&jobs.size()==1);
                if(name.equals("float-timeout")){
                    handler.fire(3500);require(shown[0]==null&&"Unavailable".equals(label[0]));
                    jobs.remove().run();handler.posted.remove().run();require(shown[0]==null);
                }else{
                    jobs.remove().run();handler.posted.remove().run();
                    require(shown[0]==exact&&label[0].equals(selected.displayName())&&overlay.clipToken()==null);
                    handler.fire(1000);
                    if(name.equals("float-revoke"))screen.resolver.refusal="REVOKED";
                    if(name.equals("float-lock"))allowed[0]=false;
                    jobs.remove().run();
                    if(name.equals("float-dismiss"))overlay.clear();
                    handler.posted.remove().run();require(shown[0]==null);
                }
                for(int i=0;i<100&&screen.resolver.closes==0;i++)Thread.sleep(5);
                require(!frame.authority().current()&&screen.resolver.closes==1&&screen.resolver.opens==1&&projections==1);
            }
            case "background"->{
                visible();picker.stop();blank();require(projections==1);
            }
            default->throw new AssertionError(name);
        }
    }
    public static void main(String[] args)throws Exception{
        android.os.Looper.prepareMainLooper();
        NexusLibraryReadHost test=new NexusLibraryReadHost();
        try{test.run(args[0]);}finally{test.picker.destroy();}
    }
}
