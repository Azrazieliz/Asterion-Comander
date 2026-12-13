package com.asterion.control;

/** No direct Frame construction or reflection: only the real native side can instantiate it. */
public final class ElysiumCharacterShrinkHost {
    public static void main(String[] args) {
        System.load(args[0]);
        ElysiumCharacter selection=new ElysiumCharacter();
        var request=selection.choose();
        var base=ElysiumCharacter.project(0,request);
        if(args.length==2&&args[1].equals("plate")){
            if(!selection.accept(request,base)||base.mode()!=ElysiumCharacter.PLATE
                    ||base.candidates()!=ElysiumCharacter.PLATE||base.argb()[51]!=0xffcf5a2e)
                throw new AssertionError("Unpainted model must leave only the signed canonical view");
            return;
        }
        if(!selection.accept(request,base)||base.mode()!=ElysiumCharacter.MODEL)
            throw new AssertionError("Shrunk JNI host did not display the signed input");
        if(args.length==2&&args[1].equals("multipart")){
            var middle=selection.selectKey(0,1);
            var posed=ElysiumCharacter.project(0,middle);
            if(!selection.accept(middle,posed)||!posed.timeline().sourceTime().equals("3/2"))
                throw new AssertionError("Lost the actual joint clock");
            int fixed=0,moving=0,posedArea=0;
            for(int i=0;i<base.argb().length;i++){
                int before=base.argb()[i],after=posed.argb()[i];
                if((before==0xffff0000)!=(after==0xffff0000))
                    throw new AssertionError("Joint moved the stationary panel");
                if(before==0xffff0000)fixed++;
                if(before==0xff00ff00)moving++;
                if(after==0xff00ff00)posedArea++;
            }
            if(fixed<1000||moving!=fixed||Math.abs(2*posedArea-moving)>=moving/50)
                throw new AssertionError("Missing or incorrectly weighted surface at 3/2 s");
            var left=selection.selected();
            var other=selection.anotherView();
            var another=other.viewAt(3);
            var right=ElysiumCharacter.project(0,another);
            if(!other.accept(another,right)||other.selected().turn()!=3||!right.timeline().equals(posed.timeline())
                    ||java.util.Arrays.equals(posed.argb(),right.argb()))
                throw new AssertionError("Second viewpoint lost the authored clock or reused left pixels");
            var move=other.sample(0,500);
            if(!other.accept(move,ElysiumCharacter.project(0,move))||other.selected().timeline().seconds()!=1.
                    ||selection.selected()!=left||left.timeline().key()!=1||left.turn()!=0)
                throw new AssertionError("Changing the second timeline changed the first");
            System.out.println("K01 actual JNI: signed multipart skin, stationary area "+fixed
                +", articulated area "+moving+" to "+posedArea+" at 3/2 s, independent 45° view at 1 s PASS");
            return;
        }
        if(args.length==2&&args[1].equals("glb-channels")){
            var clips=base.timeline().clips();
            if(clips.size()!=1||clips.get(0).start()!=4.||clips.get(0).end()!=6.||clips.get(0).keys()!=0)
                throw new AssertionError("Imported clock lost its original interval or claimed rational keys");
            var middle=selection.sample(0,500);
            var posed=ElysiumCharacter.project(0,middle);
            if(!selection.accept(middle,posed)||posed.timeline().seconds()!=5.||posed.timeline().key()!=-1
                    ||java.util.Arrays.equals(base.argb(),posed.argb()))
                throw new AssertionError("Imported midpoint did not change the rendered geometry");
            var last=selection.sample(0,1000);
            var end=ElysiumCharacter.project(0,last);
            if(!selection.accept(last,end)||end.timeline().seconds()!=6.)
                throw new AssertionError("Imported endpoint was lost");
            for(int i=0;i<base.argb().length;i++){
                if(end.argb()[i]!=base.argb()[base.argb().length-1-i])
                    throw new AssertionError("The imported 180 degree terminal surface did not match");
            }
            System.out.println("K01 actual JNI: signed glTF FLOAT rotation/scale from 4 to 6 s, changed 5 s pose, nonwrapped endpoint PASS");
            return;
        }
        if(args.length==2&&args[1].equals("resources")){
            if(!base.timeline().clips().isEmpty()||base.width()!=416||base.height()!=576
                    ||base.argb()[288*416+208]!=0xffff0000||base.argb()[0]!=0)
                throw new AssertionError("Original GLB geometry or authored color was not projected");
            var angled=selection.viewAt(1);
            var view=ElysiumCharacter.project(0,angled);
            if(!selection.accept(angled,view)||java.util.Arrays.equals(base.argb(),view.argb()))
                throw new AssertionError("Original GLB did not turn");
            var plate=selection.switchTo(ElysiumCharacter.PLATE,0);
            var png=ElysiumCharacter.project(0,plate);
            if(!selection.accept(plate,png)||png.width()!=3||png.height()!=2||!java.util.Arrays.equals(
                    png.argb(),new int[]{0xffff0000,0xff00ff00,0xff0000ff,0xff00ffff,0xffff00ff,0}))
                throw new AssertionError("Original PNG color cells or alpha changed");
            System.out.println("K01 actual JNI: signed multi-chunk GLB, owner turn, all original PNG color cells and alpha PASS");
            return;
        }
        var key=selection.selectKey(0,1);
        var selected=ElysiumCharacter.project(0,key);
        if(!selection.accept(key,selected)||!selected.timeline().sourceTime().equals("3/2")
                ||java.util.Arrays.equals(base.argb(),selected.argb()))
            throw new AssertionError("Shrunk JNI host lost the actual authored source key");
        var turn=selection.viewAt(6);
        var previous=selection.previousView(turn);
        try{
            ElysiumCharacter.project(0,turn);
            throw new AssertionError("An edge-on signed triangle should have no visible face");
        }catch(IllegalStateException noFace){
            if(previous==null||!selection.restoreView(turn,ElysiumCharacter.project(0,previous))
                    ||selection.selected().turn()!=0||selection.selected().timeline().key()!=1)
                throw new AssertionError("Optimized host lost the exact source pose after an edge-on turn");
        }
        var oblique=selection.viewAt(23);
        var changed=ElysiumCharacter.project(0,oblique);
        if(!selection.accept(oblique,changed)||java.util.Arrays.equals(selected.argb(),changed.argb()))
            throw new AssertionError("Optimized host failed to change camera angle");
        var drawing=selection.switchTo(ElysiumCharacter.PLATE,0);
        if(!selection.accept(drawing,ElysiumCharacter.project(0,drawing))||!selection.canResumePose())
            throw new AssertionError("Optimized host lost the manual resume choice");
        var resume=selection.resumePose();
        var resumed=ElysiumCharacter.project(0,resume);
        if(!selection.accept(resume,resumed)||selection.selected().turn()!=23||resumed.timeline().key()!=1
                ||!java.util.Arrays.equals(resumed.argb(),changed.argb()))
            throw new AssertionError("Optimized host lost the explicit angle and source key");
        try(var pending=new ElysiumCharacter.Projection()){
            pending.cancel();
            try{pending.project(0,resume);throw new AssertionError("Optimized host started a canceled projection");}
            catch(IllegalStateException expected){/* A canceled reservation cannot start native work. */}
        }
        System.out.println("K01 R8 classfile + actual JNI: signed geometry, exact key, changed pixels, revalidated view, resumed pose, cancellation symbol PASS");
    }
}
