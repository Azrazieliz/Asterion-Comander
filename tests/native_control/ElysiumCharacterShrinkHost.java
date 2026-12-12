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
        ElysiumCharacter.cancel(key.token());
        System.out.println("K01 R8 classfile + actual JNI: signed geometry, exact key, changed pixels, cancellation symbol PASS");
    }
}
