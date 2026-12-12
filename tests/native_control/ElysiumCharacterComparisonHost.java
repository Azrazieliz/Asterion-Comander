package com.asterion.control;

import android.app.Activity;
import android.content.Intent;
import android.net.Uri;
import java.util.Arrays;
import java.util.concurrent.TimeUnit;
import java.util.concurrent.atomic.AtomicReference;

/** Real owner controls, picker and JNI with a synthetic signed two-panel skin on stdin. */
public final class ElysiumCharacterComparisonHost {
    private final Activity screen=new Activity();
    private final AtomicReference<String> notice=new AtomicReference<>("");
    private final ElysiumCharacterPicker picker=new ElysiumCharacterPicker(screen,this::changed,notice::set);
    private final ElysiumCharacterSheetHost header=new ElysiumCharacterSheetHost(picker);

    private void changed(){header.changed();}
    private static void check(boolean yes,String message){if(!yes)throw new AssertionError(message);}
    private ElysiumCharacterSheetHost panel(){return new ElysiumCharacterSheetHost(picker);}
    private Runnable queued()throws Exception{
        Runnable task=screen.ui.poll(10,TimeUnit.SECONDS);
        check(task!=null,"missing owner projection");
        return task;
    }
    private void finish()throws Exception{
        queued().run();
        check(!picker.busy()&&screen.resolver.opens==screen.resolver.closed,"pending work or leaked descriptor");
    }
    private void open()throws Exception{
        picker.choose();
        picker.receive(Activity.RESULT_OK,new Intent("result").setData(new Uri("content","owner.documents"))
            .addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION));
        finish();
        check(picker.selected()!=null&&picker.selected().mode()==ElysiumCharacter.MODEL,"missing initial model");
    }
    private void empty(){
        check(!picker.busy()&&picker.selected()==null&&picker.image()==null&&!picker.canResumePose(),"retained view");
        check(header.hero().isEmpty(),"stale Character description");
        panel().views(null,null,"");
    }
    private void exercise()throws Exception{
        picker.start();open();
        var base=picker.image();
        panel().abandonTransform("Choose view angle",3);
        panel().abandonTransform("Sample authored motion",500);
        panel().abandonTransform("Select source key",1);
        check(picker.image()==base&&screen.resolver.opens==1,"abandoned transform reopened the selected file");
        panel().selectKey(picker.selected());finish();
        var first=picker.selected();
        var a=picker.image();
        String single=header.hero();
        panel().views(a,null,"A");
        panel().compare(0).run();
        check(notice.get().isEmpty()&&!picker.busy()&&screen.resolver.opens==2,
            "same angle created stale workspace feedback, a duplicate view or provider read");
        var oldDialog=panel().angle(first,5);
        var add=header.compareAfterNavigation(3);
        add.run();add.run();
        check(picker.busy(),"second view did not start or superseded the first");
        check(header.hero().equals(single),"announced unverified second view");
        panel().views(a,null,"A");
        finish();
        var second=picker.selected();
        var b=picker.image();
        check(screen.resolver.opens==3&&first!=second&&first.identity().equals(second.identity())
                &&first.revision().equals(second.revision())&&first.representation().equals(second.representation())
                &&second.turn()==3&&second.timeline().equals(first.timeline())
                &&second.timeline().sourceTime().equals("3/2")&&!Arrays.equals(a.argb,b.argb),
            "second projection lost the signed pose or reused the first bitmap");
        panel().views(a,b,"B");
        picker.compare(second,4);
        check(!picker.busy()&&screen.resolver.opens==3,"unexpected third projection");
        String right=header.hero();
        panel().action("Edit A").run();
        String left=header.hero();
        check(!left.equals(right),"different signed viewpoints had identical accessible labels: "+left);
        check(left.contains("View A")&&left.contains("0°")&&left.contains("3/2 s")
                &&right.contains("View B")&&right.contains("45°")&&right.contains("3/2 s"),
            "header announced the wrong focus, angle or authored clock");
        panel().action("Edit B").run();
        check(header.hero().equals(right),"B focus description did not return");
        panel().action("Return to base view").run();finish();
        var baseB=picker.image();
        check(picker.selected().turn()==3&&picker.selected().timeline().clip()==-1
                &&!Arrays.equals(b.argb,baseB.argb),"B did not move independently");
        panel().views(a,baseB,"B");
        check(!header.hero().contains("3/2 s"),"base pose retained an old clock");
        var staleKeep=panel().action("Keep B only");
        panel().action("Edit A").run();
        oldDialog.run();staleKeep.run();
        check(!picker.busy()&&screen.resolver.opens==4&&picker.image()==a&&picker.selected().turn()==0
                &&picker.selected().timeline().key()==1,"A lost its own state or a stale action launched");
        panel().views(a,baseB,"A");
        panel().action("View canonical drawing").run();finish();
        var drawing=picker.image();
        check(picker.canResumePose()&&drawing.argb[51]==0xffcf5a2e,"A lost its exact drawing or model cursor");
        panel().views(drawing,baseB,"A");
        check(header.hero().contains("View A")&&header.hero().contains("2D drawing")
                &&!header.hero().contains("°")&&!header.hero().contains("3/2 s"),
            "drawing advertised a hidden pose");
        panel().action("Edit B").run();
        check(!picker.canResumePose()&&picker.image()==baseB,"B inherited A's private cursor");
        panel().sample(picker.selected(),500,"1 s");finish();
        var atOne=picker.image();
        check(header.hero().contains("View B")&&header.hero().contains("1 s"),"wrong sampled clock");
        check(picker.selected().timeline().seconds()==1.&&picker.selected().turn()==3,"wrong B sample");
        panel().angle(picker.selected(),6).run();finish();
        check(picker.image()!=atOne&&Arrays.equals(picker.image().argb,atOne.argb)
                &&picker.selected().turn()==3&&!notice.get().isEmpty(),"invisible angle damaged B");
        var recoveredB=picker.image();
        panel().views(drawing,recoveredB,"B");
        panel().action("Edit A").run();
        panel().action("Resume model pose").run();finish();
        var resumed=picker.image();
        check(resumed!=a&&Arrays.equals(resumed.argb,a.argb)&&picker.selected().timeline().sourceTime().equals("3/2"),
            "lost A's original pose after independent work on B");
        panel().views(resumed,recoveredB,"A");
        header.keep("A",true,false,false);
        panel().views(resumed,null,"A");
        check(header.hero().equals(single)&&!single.contains("View A")&&single.contains("3/2 s"),
            "single view retained a comparison label or lost its source key");

        // A failed second view cannot become an apparent side-by-side success.
        panel().compare(6).run();finish();
        check(!notice.get().isEmpty()&&picker.image()!=resumed&&Arrays.equals(resumed.argb,picker.image().argb),
            "missing second angle was silently substituted");
        panel().views(picker.image(),null,"A");
        header.compare(2).run();finish();
        var last=picker.image();
        header.keep("B",false,true,true);
        check(picker.image()==last&&picker.selected().turn()==2,"could not retain B alone");
        panel().views(last,null,"A");
        header.compare(3).run();finish();
        header.keep("B",true,false,true);

        // The source is shared: a single failed grant retires both views.
        panel().compare(1).run();finish();
        var focus=panel().action("Edit A");
        screen.allowed=false;focus.run();empty();
        screen.allowed=true;open();
        panel().compare(2).run();
        var late=queued();picker.stop();header.stopped();picker.start();late.run();empty();
        open();panel().compare(2).run();finish();
        var obsolete=panel().action("Edit A");
        panel().action("Turn right").run();
        var cancelled=queued();
        panel().action("Cancel and clear").run();empty();
        open();var replacement=picker.image();
        obsolete.run();cancelled.run();panel().views(replacement,null,"A");
        check(!picker.busy()&&picker.selected().turn()==0,"prior comparison leaked into a reselected document");
        panel().action("Clear Character").run();empty();
        open();
        // A late duplicate confirmation must not overwrite an unrelated workspace notice.
        notice.set("Unrelated workspace warning");
        picker.compare(picker.selected(),0);
        panel().action("Clear Character").run();empty();
        check(notice.get().equals("Unrelated workspace warning"),"duplicate-angle feedback survived Clear Character: "+notice.get());
        open();panel().compare(3).run();finish();
        panel().action("Turn right").run();
        var denied=queued();screen.allowed=false;denied.run();empty();
        screen.allowed=true;open();panel().compare(3).run();finish();
        screen.resolver.throwOnOpen=true;
        panel().action("Turn left").run();queued().run();empty();
        check(!notice.get().contains("PRIVATE")&&screen.resolver.opens==screen.resolver.closed+1,
            "provider failure leaked data or a successfully opened descriptor");
        System.out.println("K01 two foreground views: actual separate projections, exact keys, accessible focus and pose, independent motion, drawing and pose recovery, stale actions, grant loss, stop PASS");
    }
    public static void main(String[] args)throws Exception{
        System.load(args[0]);
        var test=new ElysiumCharacterComparisonHost();
        try{test.exercise();}finally{test.picker.destroy();}
    }
}
