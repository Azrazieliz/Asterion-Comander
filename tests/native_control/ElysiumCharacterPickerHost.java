package com.asterion.control;
import android.app.Activity;
import android.content.Intent;
import android.net.Uri;
import java.util.concurrent.TimeUnit;
import java.util.concurrent.atomic.AtomicInteger;
import java.util.concurrent.atomic.AtomicReference;

/** Android boundaries are test doubles. Selection, cancellation, JNI and rendering are production code. */
public final class ElysiumCharacterPickerHost {
    private static void check(boolean yes,String message){if(!yes)throw new AssertionError(message);}
    private static Intent grant(String scheme,int permission){
        return new Intent("result").setData(new Uri(scheme,"selected.documents")).addFlags(permission);
    }
    private static void dispatch(Activity screen)throws Exception{
        Runnable callback=screen.ui.poll(10,TimeUnit.SECONDS);
        check(callback!=null,"missing projection callback");
        callback.run();
    }
    public static void main(String[] args)throws Exception{
        if(args.length>0)System.load(args[0]);
        Activity screen=new Activity();
        AtomicInteger updates=new AtomicInteger();
        AtomicReference<String> notice=new AtomicReference<>("");
        ElysiumCharacterPicker picker=new ElysiumCharacterPicker(screen,updates::incrementAndGet,notice::set);
        try{
            picker.choose();check(screen.launches==0,"inactive picker launched");
            picker.start();
            Intent readable=grant("content",1);
            picker.receive(Activity.RESULT_OK,readable);
            check(screen.resolver.opens==0,"unsolicited result opened");
            picker.choose();picker.choose();
            check(screen.launches==1&&screen.last.getFlags()==1&&screen.last.localOnly&&screen.last.openable
                &&screen.last.action.equals(Intent.ACTION_OPEN_DOCUMENT),"wrong picker authority");
            picker.receive(Activity.RESULT_OK,grant("file",1));
            picker.choose();picker.receive(Activity.RESULT_OK,grant("content",0));
            screen.allowed=false;picker.choose();picker.receive(Activity.RESULT_OK,readable);screen.allowed=true;
            check(!picker.busy()&&screen.resolver.opens==0,"invalid source opened");
            picker.choose();picker.receive(Activity.RESULT_OK,new Intent("result").setData(new Uri("content","selected.documents")).addFlags(1).multiple());
            check(screen.resolver.opens==0,"multiple input accepted");
            picker.choose();picker.stop();picker.receive(Activity.RESULT_OK,readable);
            notice.set("");screen.allowed=false;
            check(!picker.busy()&&screen.resolver.opens==0,"background result opened before foreground");
            picker.start();
            check(!notice.get().isEmpty()&&screen.resolver.opens==0,"deferred document grant was not rechecked");
            screen.allowed=true;notice.set("");picker.start();
            check(notice.get().isEmpty()&&screen.resolver.opens==0&&!picker.busy(),"rejected document was retried");
            picker.choose();picker.stop();picker.receive(Activity.RESULT_OK,readable);picker.stop();picker.start();
            check(!picker.busy()&&screen.resolver.opens==0,"second stop did not discard a deferred result");
            picker.choose();picker.stop();picker.receive(Activity.RESULT_OK,readable);picker.clear();picker.start();
            check(!picker.busy()&&screen.resolver.opens==0,"clear did not discard a deferred result");
            picker.choose();picker.stop();picker.receive(0,readable);picker.receive(Activity.RESULT_OK,readable);picker.start();
            check(!picker.busy()&&screen.resolver.opens==0,"cancelled selection was revived");
            picker.choose();picker.stop();picker.receive(Activity.RESULT_OK,grant("content",1).multiple());picker.start();
            check(!picker.busy()&&screen.resolver.opens==0,"deferred multiple selection opened");
            picker.choose();picker.stop();picker.receive(Activity.RESULT_OK,grant("content",0));picker.start();
            check(!picker.busy()&&screen.resolver.opens==0,"deferred selection accepted missing grant");
            if(args.length==0)screen.resolver.throwOnOpen=true;
            picker.choose();picker.stop();picker.receive(Activity.RESULT_OK,readable);
            picker.receive(0,null);
            check(!picker.busy()&&screen.resolver.opens==0,"background descriptor access");
            picker.start();picker.start();
            check(picker.busy(),"valid foreground selection was lost");
            if(args.length==0){
                dispatch(screen);
                check(screen.resolver.opens==1&&!picker.busy()&&picker.image()==null
                    &&!notice.get().isEmpty()&&!notice.get().contains("PRIVATE"),"failed provider retried or leaked");
                System.out.println("K01 picker grant, deferred selection, duplicate, clear, inactive and source tests PASS");return;
            }
            dispatch(screen);
            if(args.length==2&&args[1].equals("plate")){
                check(picker.selected()!=null&&picker.selected().mode()==ElysiumCharacter.PLATE
                        &&!picker.selected().has(ElysiumCharacter.MODEL)&&picker.image().argb[51]==0xffcf5a2e,
                    "unpainted mesh did not use the signed drawing");
                new ElysiumCharacterSheetHost(picker).drawing(false);
                check(screen.resolver.opens==1&&screen.resolver.closed==1,"unexpected drawing read");
                System.out.println("K01 picker doubles + actual JNI: signed drawing explains unavailable 3D PASS");
                return;
            }
            check(picker.selected()!=null&&picker.image()!=null&&picker.selected().mode()==ElysiumCharacter.MODEL,
                "selected model not bound: "+notice.get());
            check(screen.resolver.opens==1&&screen.resolver.closed==1&&screen.resolver.mode.equals("r"),"descriptor lifetime");
            var first=picker.selected();
            int[] initial=picker.image().argb;
            if(args.length==2&&args[1].equals("multipart")){
                new ElysiumCharacterSheetHost(picker).selectKey(first);dispatch(screen);
                var middle=picker.image();
                check(picker.selected().timeline().sourceTime().equals("3/2")
                        &&!java.util.Arrays.equals(initial,middle.argb),"joint pose was not displayed");
                picker.display(picker.selected(),ElysiumCharacter.PLATE,0);dispatch(screen);
                check(picker.selected().mode()==ElysiumCharacter.PLATE&&picker.image().argb[51]==0xffcf5a2e,
                    "lost the independent drawing");
                new ElysiumCharacterSheetHost(picker).drawing(true);
                new ElysiumCharacterSheetHost(picker).modelAction(picker.selected(),true,true).run();dispatch(screen);
                check(picker.selected().timeline().key()==1&&middle!=picker.image()
                        &&java.util.Arrays.equals(middle.argb,picker.image().argb),"joint pose was not freshly reprojected");
                check(screen.resolver.opens==4&&screen.resolver.closed==4,"joint fixture leaked a descriptor");
                picker.stop();
                check(!picker.canResumePose()&&picker.image()==null&&picker.selected()==null,"joint pose survived stop");
                System.out.println("K01 picker doubles + actual JNI: weighted skin, alternate drawing, fresh selected key, stop PASS");
                return;
            }
            if(args.length==2&&args[1].equals("glb-channels")){
                new ElysiumCharacterSheetHost(picker).noRationalKeys(first);
                new ElysiumCharacterSheetHost(picker).sample(first,500,"5 s");dispatch(screen);
                check(picker.selected().timeline().seconds()==5.&&!java.util.Arrays.equals(initial,picker.image().argb),
                    "imported sample did not update the picker");
                var midpoint=picker.image();
                picker.display(picker.selected(),ElysiumCharacter.PLATE,0);dispatch(screen);
                new ElysiumCharacterSheetHost(picker).modelAction(picker.selected(),true,true).run();dispatch(screen);
                check(picker.selected().timeline().phase()==500&&picker.selected().timeline().seconds()==5.
                        &&midpoint!=picker.image()&&java.util.Arrays.equals(midpoint.argb,picker.image().argb),
                    "imported source time changed across the independent drawing");
                check(screen.resolver.opens==4&&screen.resolver.closed==4,"imported clip leaked a descriptor");
                System.out.println("K01 picker doubles + actual JNI: imported 5 s pose, drawing, exact foreground pose resume PASS");
                return;
            }
            if(args.length==2&&args[1].equals("resources")){
                check(initial[288*416+208]==0xffff0000&&initial[0]==0&&first.timeline().clips().isEmpty(),
                    "picker did not bind the authored GLB");
                picker.display(first,ElysiumCharacter.PLATE,0);dispatch(screen);
                check(java.util.Arrays.equals(picker.image().argb,
                    new int[]{0xffff0000,0xff00ff00,0xff0000ff,0xff00ffff,0xffff00ff,0}),"bitmap did not bind original PNG");
                check(screen.resolver.opens==2&&screen.resolver.closed==2,"resource projection leaked a descriptor");
                picker.stop();
                check(picker.image()==null&&picker.selected()==null,"resource image survived stop");
                System.out.println("K01 picker doubles + actual JNI: GLB and PNG byte-backed view switching PASS");
                return;
            }
            new ElysiumCharacterSheetHost(picker).sample(first,750);dispatch(screen);
            check(picker.selected().timeline().seconds()==1.5&&!java.util.Arrays.equals(initial,picker.image().argb),
                "signed phase not materialized in picker");
            int[] atPhase=picker.image().argb;
            new ElysiumCharacterSheetHost(picker).selectKey(picker.selected());dispatch(screen);
            check(picker.selected().timeline().key()==1&&picker.selected().timeline().sourceTime().equals("3/2")
                &&java.util.Arrays.equals(atPhase,picker.image().argb),"signed key time or pixels lost in picker");
            picker.display(picker.selected(),ElysiumCharacter.MODEL,1);dispatch(screen);
            check(picker.selected()!=null&&picker.selected().turn()==1,"model turn");
            picker.display(first,ElysiumCharacter.PLATE,0);
            check(!picker.busy()&&screen.resolver.opens==4,"stale button acted");
            check(picker.selected().timeline().key()==1&&picker.selected().timeline().label().contains("3/2 s"),"turn reset key");
            // The signed planar mesh has no visible face at exactly 90 degrees.
            for(int step=2;step<=5;step++){
                picker.display(picker.selected(),ElysiumCharacter.MODEL,1);dispatch(screen);
                check(picker.selected()!=null&&picker.selected().turn()==step,"unexpected missing frame before edge-on view");
            }
            var beforeEdge=picker.image();
            var beforeTurn=picker.selected();
            Runnable staleDialog=new ElysiumCharacterSheetHost(picker).angle(beforeTurn,23);
            picker.display(beforeTurn,ElysiumCharacter.MODEL,1);dispatch(screen);
            check(picker.selected()!=null,"edge-on frame erased the selected signed K01 model and its current source key");
            check(picker.selected().turn()==5&&picker.selected().timeline().key()==1&&!notice.get().isEmpty(),
                "unavailable camera position labelled as successful or lost signed key");
            check(beforeEdge!=picker.image()&&java.util.Arrays.equals(beforeEdge.argb,picker.image().argb),
                "previous frame was not freshly revalidated and rendered");
            staleDialog.run();
            check(!picker.busy()&&screen.resolver.opens==9&&screen.resolver.closed==9,
                "retry reopened the provider, leaked a descriptor, or accepted a stale dialog");
            new ElysiumCharacterSheetHost(picker).angle(picker.selected(),23).run();dispatch(screen);
            check(picker.selected().turn()==23&&picker.selected().timeline().key()==1&&notice.get().isEmpty()
                    &&!java.util.Arrays.equals(beforeEdge.argb,picker.image().argb),"could not jump to the 345° authored pose");
            new ElysiumCharacterSheetHost(picker).angle(picker.selected(),23).run();
            check(!picker.busy()&&screen.resolver.opens==10,"unchanged angle requested a redundant read");
            new ElysiumCharacterSheetHost(picker).selectKey(picker.selected());dispatch(screen);
            check(picker.selected().timeline().key()==1,"reopening source keys lost selection");
            var savedPose=picker.image();
            picker.display(picker.selected(),ElysiumCharacter.PLATE,0);dispatch(screen);
            check(picker.selected().mode()==ElysiumCharacter.PLATE&&picker.selected().timeline().clips().isEmpty(),
                "drawing must not show a model clock");
            Runnable resume=new ElysiumCharacterSheetHost(picker).modelAction(picker.selected(),true,true);
            resume.run();dispatch(screen);
            resume.run();check(!picker.busy()&&!picker.canResumePose(),"stale resume action still active");
            check(picker.selected().turn()==23&&picker.selected().timeline().key()==1
                &&picker.selected().timeline().sourceTime().equals("3/2")
                &&savedPose!=picker.image()&&java.util.Arrays.equals(savedPose.argb,picker.image().argb),
                "after 345 degrees at key 3/2 s and canonical drawing, returned angle="+(picker.selected().turn()*15)
                    +" key="+picker.selected().timeline().key()+" timestamp="+picker.selected().timeline().sourceTime());
            new ElysiumCharacterSheetHost(picker).sample(picker.selected(),750);dispatch(screen);
            check(picker.selected().timeline().seconds()==1.5&&picker.selected().timeline().key()==-1,"switch to phase lost time");
            picker.display(picker.selected(),ElysiumCharacter.PLATE,0);dispatch(screen);
            check(picker.selected().mode()==ElysiumCharacter.PLATE&&picker.image().argb[51]==0xffcf5a2e,"plate pixels lost");
            new ElysiumCharacterSheetHost(picker).modelAction(picker.selected(),true,true).run();
            Runnable queued=screen.ui.poll(10,TimeUnit.SECONDS);check(queued!=null,"missing queued render");
            screen.allowed=false;
            queued.run();
            check(picker.selected()==null&&picker.image()==null&&!picker.canResumePose(),"grant revoked before resume publish");
            screen.allowed=true;
            picker.choose();picker.receive(Activity.RESULT_OK,readable);dispatch(screen);
            picker.sample(picker.selected(),0,375);dispatch(screen);
            picker.display(picker.selected(),ElysiumCharacter.PLATE,0);dispatch(screen);
            Runnable stoppedResume=new ElysiumCharacterSheetHost(picker).modelAction(picker.selected(),true,true);
            picker.stop();picker.start();stoppedResume.run();
            check(!picker.busy()&&!picker.canResumePose()&&picker.selected()==null&&picker.image()==null,"pose survived stop");
            picker.choose();picker.receive(Activity.RESULT_OK,readable);dispatch(screen);
            picker.display(picker.selected(),ElysiumCharacter.PLATE,0);dispatch(screen);
            new ElysiumCharacterSheetHost(picker).modelAction(picker.selected(),false,false).run();dispatch(screen);
            check(picker.selected().turn()==0&&picker.selected().timeline().clip()==-1,"fresh model unexpectedly resumed");
            new ElysiumCharacterSheetHost(picker).angle(picker.selected(),6).run();
            queued=screen.ui.poll(10,TimeUnit.SECONDS);check(queued!=null,"missing recovery callback");
            screen.allowed=false;queued.run();
            check(picker.selected()==null&&picker.image()==null,"restored a view after permission ended");
            screen.allowed=true;
            picker.choose();picker.receive(Activity.RESULT_OK,readable);
            queued=screen.ui.poll(10,TimeUnit.SECONDS);check(queued!=null,"missing second callback");
            picker.stop();picker.start();int before=updates.get();queued.run();
            check(picker.selected()==null&&picker.image()==null&&updates.get()==before,"post-stop disclosure");
            screen.resolver.badDescriptor=true;
            picker.choose();picker.receive(Activity.RESULT_OK,readable);dispatch(screen);
            check(!notice.get().contains("PRIVATE")&&picker.image()==null,"provider descriptor error leaked");
            screen.resolver.badDescriptor=false;
            screen.resolver.throwOnOpen=true;
            picker.choose();picker.receive(Activity.RESULT_OK,readable);dispatch(screen);
            check(!notice.get().contains("PRIVATE")&&!notice.get().isEmpty(),"provider exception disclosed");
            check(!picker.busy()&&picker.image()==null,"failed request retained pixels");
            check(screen.resolver.closed==25,"not all successful opens closed");
            System.out.println("K01 Android boundary doubles + actual JNI: grants, selected pixels, exact key controls, turn recovery, angle jump, explicit pose resume, stale callbacks, release, private errors PASS");
        }finally{picker.destroy();}
    }
}
