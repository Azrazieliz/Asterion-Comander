package com.asterion.control;

/** No direct Frame construction or reflection: only the real native side can instantiate it. */
public final class ElysiumCharacterShrinkHost {
    public static void main(String[] args) {
        System.load(args[0]);
        ElysiumCharacter selection=new ElysiumCharacter();
        var request=selection.choose();
        var base=ElysiumCharacter.project(0,request);
        if(!selection.accept(request,base)||base.mode()!=ElysiumCharacter.MODEL)
            throw new AssertionError("Shrunk JNI host did not display the signed input");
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
        ElysiumCharacter.cancel(resume.token());
        System.out.println("K01 R8 classfile + actual JNI: signed geometry, exact key, changed pixels, revalidated view, resumed pose, cancellation symbol PASS");
    }
}
