package com.asterion.control;

/** In-memory counterexamples. These exercise representation selection, not character competence. */
public final class ElysiumCharacterHost {
    private static void check(boolean yes,String message){if(!yes)throw new AssertionError(message);}
    private static ElysiumCharacter.Frame sample(String revision,int mode,int candidates){
        return new ElysiumCharacter.Frame(revision,"synthetic namespace","identity","surface-"+mode,"Synthetic geometry",
            mode,candidates,1,1,new int[]{0xfffed023},new double[0],-1,0,-1.,-1,"");
    }
    private static ElysiumCharacter.Frame timed(String revision,String representation,String fraction){
        boolean key=!fraction.isEmpty();
        return new ElysiumCharacter.Frame(revision,"synthetic namespace","identity",representation,"Synthetic geometry",
            ElysiumCharacter.MODEL,ElysiumCharacter.MODEL|ElysiumCharacter.PLATE,1,1,new int[]{0xfffed023},
            new double[]{0,0.,2.,3},key?0:-1,0,key?1.5:-1.,key?1:-1,fraction);
    }
    private static ElysiumCharacter withDrawing(String revision){
        ElysiumCharacter owner=new ElysiumCharacter();
        check(owner.accept(owner.choose(),timed(revision,"mesh","")),"test model");
        check(owner.accept(owner.selectKey(0,1),timed(revision,"mesh","3/2")),"test key");
        check(owner.accept(owner.switchTo(ElysiumCharacter.PLATE,0),
            sample(revision,ElysiumCharacter.PLATE,ElysiumCharacter.PLATE|ElysiumCharacter.MODEL)),"test drawing");
        check(owner.canResumePose()&&!owner.busy(),"no explicit resume or a premature request");
        return owner;
    }
    private static void expectRejected(Runnable action){
        try{action.run();throw new AssertionError("Invalid request admitted");}
        catch(IllegalArgumentException|IllegalStateException expected){}
    }
    private static void independentCursors(String revision){
        ElysiumCharacter a=new ElysiumCharacter();
        expectRejected(a::anotherView);
        expectRejected(a::refocus);
        expectRejected(withDrawing(revision)::anotherView);
        check(a.accept(a.choose(),timed(revision,"mesh","")),"initial model");
        var key=a.selectKey(0,1);
        expectRejected(a::anotherView);
        expectRejected(a::refocus);
        var frame=timed(revision,"mesh","3/2");
        check(a.accept(key,frame),"first pose");
        var before=a.selected();
        var b=a.anotherView();
        var cursor=b.selected();
        check(before!=cursor&&before.equals(cursor)&&!b.busy(),"second cursor inherited action authority or lost pose");
        b.refocus();
        check(b.selected()!=cursor&&cursor.equals(b.selected())&&a.selected()==before,"wrong cursor invalidated");
        var wrongOptions=new ElysiumCharacter.Frame(revision,frame.namespace(),frame.identity(),"mesh",frame.form(),
            ElysiumCharacter.MODEL,ElysiumCharacter.MODEL,1,1,frame.argb(),frame.timeline());
        for(var bad:new ElysiumCharacter.Frame[]{timed(revision,"mesh","6/4"),wrongOptions}){
            var other=a.anotherView();
            var turn=other.viewAt(4);
            check(!a.accept(turn,frame)&&!other.accept(turn,bad)&&other.selected()==null&&a.selected()==before,
                "a camera change replaced the source clock or available representations");
        }
        var old=b.viewAt(5);
        b.clear();
        check(!b.accept(old,frame)&&a.selected()==before,"obsolete camera changed the active view");
    }
    public static void main(String[] args) throws Exception {
        ElysiumCharacter owner=new ElysiumCharacter();
        String a="a".repeat(64),b="b".repeat(64);
        independentCursors(a);
        for(int sector=1;sector<24;sector++){
            var stepped=new ElysiumCharacter.Request(1,ElysiumCharacter.MODEL,a,sector-24,"mesh",0,125,-1);
            var direct=new ElysiumCharacter.Request(2,ElysiumCharacter.MODEL,a,sector,"mesh",0,125,-1);
            check(stepped.yaw()==direct.yaw()&&direct.yaw()==(float)(sector*Math.PI/12.),
                "camera mismatch at sector "+sector);
        }
        for(int invalid:new int[]{Integer.MIN_VALUE,-24,24,Integer.MAX_VALUE})
            expectRejected(()->new ElysiumCharacter.Request(3,ElysiumCharacter.MODEL,a,invalid,"mesh",0,125,-1).yaw());
        int plate=ElysiumCharacter.PLATE,model=ElysiumCharacter.MODEL,both=plate|model;
        expectRejected(()->owner.switchTo(model,0));
        expectRejected(owner::resumePose);
        for(var bad:new ElysiumCharacter.Frame[]{timed(b,"mesh","3/2"),timed(a,"substitute","3/2"),timed(a,"mesh","6/4")}){
            var session=withDrawing(a);
            var requested=session.resumePose();
            check(!session.canResumePose()&&!session.accept(requested,bad)&&session.selected()==null,
                "changed revision, representation or source fraction accepted for resume");
        }
        var fresh=withDrawing(a);
        var baseAction=fresh.switchTo(model,0);
        check(baseAction.turn()==0&&baseAction.clip()==-1&&baseAction.key()==-1
            &&fresh.accept(baseAction,timed(a,"mesh",""))&&!fresh.canResumePose(),"base action unexpectedly resumed");
        var replaced=withDrawing(a);
        var staleResume=replaced.resumePose();
        var replacement=replaced.choose();
        check(!replaced.accept(staleResume,timed(a,"mesh","3/2"))&&replaced.accept(replacement,sample(a,plate,both))
            &&!replaced.canResumePose(),"another selection inherited a cursor for identical content");
        ElysiumCharacter.Request late=owner.choose();
        check(late.mode()==0&&late.revision().isEmpty(),"selection incorrectly inherited a revision");
        owner.clear();
        check(!owner.accept(late,sample(a,plate,both)),"stopped screen accepted stale pixels");
        var first=owner.choose();
        check(owner.accept(first,sample(a,plate,both)),"first signed candidate");
        check(!owner.accept(first,sample(b,model,both)),"same callback published twice");
        expectRejected(()->owner.switchTo(plate,1));
        var switchToModel=owner.switchTo(model,0);
        check(switchToModel.revision().equals(a),"explicit mode did not pin the chosen file");
        check(owner.accept(switchToModel,sample(a,model,both)),"mode switch did not bind model");
        expectRejected(()->owner.sample(0,0));
        var turn=owner.switchTo(model,-1);
        check(turn.turn()==-1&&turn.revision().equals(a),"lost camera step or revision");
        check(owner.accept(turn,sample(a,model,both)),"owner turn failed");
        expectRejected(()->owner.viewAt(-1));expectRejected(()->owner.viewAt(24));
        var direct=owner.viewAt(5);
        var previous=owner.previousView(direct);
        check(previous!=null&&previous.turn()==-1&&previous.token()==direct.token(),"recovery did not pin the prior request");
        check(!owner.restoreView(direct,sample(b,model,both))&&owner.selected()==null,
            "restored a different revision after a failed angle");
        check(owner.accept(owner.choose(),sample(a,model,both)),"reopened model");
        var obsolete=owner.viewAt(6);
        owner.clear();
        check(owner.previousView(obsolete)==null&&!owner.restoreView(obsolete,sample(a,model,both))
            &&owner.selected()==null,"stopped session restored a view");
        check(owner.accept(owner.choose(),sample(a,model,both)),"reopened model again");
        var stale=owner.switchTo(model,1);
        check(!owner.accept(stale,sample(b,model,both)),"revision substitution");
        check(owner.selected()==null,"stale revision must retire the old image");
        var wrongMode=owner.choose();
        check(owner.accept(wrongMode,sample(a,plate,both)),"new selection failed");
        check(!owner.accept(owner.switchTo(model,0),sample(a,plate,both)),"explicit model silently used plate");
        var old=owner.choose();var newer=owner.choose();
        check(!owner.accept(old,sample(a,model,both)),"superseded selection won");
        check(owner.accept(newer,sample(b,plate,plate)),"newer selection lost");
        expectRejected(()->owner.switchTo(model,0));
        var interrupted=owner.choose();owner.clear();
        check(!owner.current(interrupted)&&owner.selected()==null,"stop persisted source");
        expectRejected(()->new ElysiumCharacter.Frame(a,"ns","id","object","Synthetic geometry",model,both,2,2,new int[]{42},new double[0],-1,0,-1.,-1,""));
        expectRejected(()->new ElysiumCharacter.Frame(a,"ns","id","object","Synthetic geometry",model,plate,1,1,new int[]{42},new double[0],-1,0,-1.,-1,""));
        expectRejected(()->ElysiumCharacter.Timeline.read(new double[]{0,2,2,0},-1,0,-1.,-1,""));
        expectRejected(()->ElysiumCharacter.Timeline.read(new double[]{0,2,4,0,0,9,10,0},-1,0,-1.,-1,""));
        expectRejected(()->ElysiumCharacter.Timeline.read(new double[]{2,4.5,6.,0},2,500,0.75,-1,""));
        expectRejected(()->ElysiumCharacter.Timeline.read(new double[]{2,4.5,6.,0},1,500,5.25,-1,""));
        var shifted=ElysiumCharacter.Timeline.read(new double[]{2,4.5,6.,0},2,500,5.25,-1,"");
        double[] clock={0,0.,1.,4};
        expectRejected(()->ElysiumCharacter.Timeline.read(clock,0,0,1./3.,4,"1/3"));
        expectRejected(()->ElysiumCharacter.Timeline.read(clock,0,333,1./3.,1,"1/3"));
        expectRejected(()->ElysiumCharacter.Timeline.read(clock,0,0,1./3.,1,"1/0"));
        expectRejected(()->ElysiumCharacter.Timeline.read(clock,0,0,0.333,1,"1/3"));
        var exact=ElysiumCharacter.Timeline.read(clock,0,0,1./3.,1,"1/3");
        check(exact.nearestPhase()==333&&exact.label().contains("1/3 s"),"exact source label rounded away");
        check(shifted.selected().at(1000)==6.&&shifted.selected().label(500).contains("5.25"),"source time offset lost");
        if(args.length!=0){
            // The test process receives only a signed synthetic K01 file on stdin.
            System.load(args[0]);
            var request=owner.choose();
            var pixels=ElysiumCharacter.project(0,request);
            check(pixels.mode()==model&&pixels.candidates()==both,"wrong native selection");
            check(owner.accept(request,pixels),"native model rejected");
            check(owner.selected().timeline().clips().size()==1,"actual timeline missing");
            // A left step records -1 in memory, whereas choosing 345 degrees
            // directly (or restoring the persisted camera) uses sector 23.
            // Both paths must show the exact same authored pose and pixels.
            var moving=owner.anotherView();
            var sampled=moving.sample(0,125);
            check(moving.accept(sampled,ElysiumCharacter.project(0,sampled)),"could not establish motion at 1/4 s");
            var directView=moving.anotherView();
            var leftStep=moving.switchTo(model,-1);
            var retained=directView.viewAt(23);
            var leftFrame=ElysiumCharacter.project(0,leftStep);
            var retainedFrame=ElysiumCharacter.project(0,retained);
            check(moving.accept(leftStep,leftFrame)&&directView.accept(retained,retainedFrame)
                    &&leftFrame.timeline().seconds()==.25&&leftFrame.timeline().equals(retainedFrame.timeline())
                    &&leftFrame.revision().equals(retainedFrame.revision())
                    &&leftFrame.representation().equals(retainedFrame.representation()),
                "same camera lost the signed motion identity");
            check(java.util.Arrays.equals(leftFrame.argb(),retainedFrame.argb()),
                "345 degree camera changed signed pixels between a left step and a direct view");
            var phase=owner.sample(0,750);
            check(owner.previousView(phase)==null,"motion selection offered a camera recovery");
            var posed=ElysiumCharacter.project(0,phase);
            check(posed.timeline().seconds()==1.5,"wrong clock");
            check(!java.util.Arrays.equals(posed.argb(),pixels.argb()),"motion sample returned initial pixels");
            check(owner.accept(phase,posed),"sample not applied");
            expectRejected(()->owner.selectKey(0,3));
            var selectedKey=owner.selectKey(0,1);
            var original=ElysiumCharacter.project(0,selectedKey);
            check(original.timeline().sourceTime().equals("3/2")&&original.timeline().key()==1,
                "JNI did not preserve the source rational");
            check(java.util.Arrays.equals(original.argb(),posed.argb())&&owner.accept(selectedKey,original),
                "source key diverged from the authored 3/2 s pose");
            var rotated=owner.switchTo(model,1);
            check(rotated.clip()==0&&rotated.key()==1&&rotated.phase()==0,"turn lost authored key");
            var next=ElysiumCharacter.project(0,rotated);
            check(!java.util.Arrays.equals(next.argb(),posed.argb()),"turn did not project new geometry");
            check(owner.accept(rotated,next),"native turn refused");
            var requestedPlate=owner.switchTo(plate,0);
            check(owner.previousView(requestedPlate)==null,"drawing switch offered a camera recovery");
            var image=ElysiumCharacter.project(0,requestedPlate);
            check(owner.accept(requestedPlate,image),"native plate rejected");
            check(owner.selected().timeline().clips().isEmpty(),"timeline leaked onto the plate");
            expectRejected(()->owner.sample(0,500));
            check(image.width()==16&&image.height()==24,"authored aspect lost");
            check(image.argb()[3*16+3]==0xffcf5a2e&&image.argb()[23*16+15]==0,"authored pixels/alpha changed");
            check(!image.representation().equals(pixels.representation()),"plate used model ID");
            check(image.revision().equals(next.revision())&&image.identity().equals(next.identity()),"changed identity");
            check(image.form().equals("Signed geometry"),"wrong signed canonical form");
            System.out.println("K01 JNI model, selected rational 3/2 s key, owner turn, canonical plate, pinned identity and exact ARGB PASS");
        }
        System.out.println("K01 selection, lifecycle, stale pin and explicit-mode checks PASS");
    }
}
