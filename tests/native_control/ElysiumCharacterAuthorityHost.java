package com.asterion.control;

import android.app.Activity;
import android.graphics.Bitmap;
import android.net.Uri;
import java.lang.reflect.Field;
import java.util.concurrent.TimeUnit;
import java.util.concurrent.atomic.AtomicBoolean;

/** Counterexamples at the source-grant boundary after a synthetic accepted
 * projection. Native signature/rendering correctness has separate JNI tests. */
public final class ElysiumCharacterAuthorityHost {
    private static int assertions;
    private static void check(boolean value,String why){assertions++;if(!value)throw new AssertionError(why);}
    private static Field field(Object target,String name)throws Exception{Field f=target.getClass().getDeclaredField(name);f.setAccessible(true);return f;}
    private static void invoke(Object target,String name)throws Exception{var method=target.getClass().getDeclaredMethod(name);method.setAccessible(true);method.invoke(target);}
    private static void fixture(ElysiumCharacterPicker picker,Uri uri,boolean scoped)throws Exception{
        picker.clear();Object viewpoint=field(picker,"focused").get(picker);
        ElysiumCharacter state=(ElysiumCharacter)field(viewpoint,"state").get(viewpoint);
        var image=new ElysiumCharacter.Frame("a".repeat(64),"synthetic namespace","individual","mesh","Synthetic source",2,2,1,1,
            new int[]{0xff123456},new double[0],-1,0,-1.,-1,"");
        check(state.accept(state.choose(),image),"synthetic source fixture");
        field(viewpoint,"image").set(viewpoint,Bitmap.createBitmap(image.argb(),1,1,Bitmap.Config.ARGB_8888));
        field(picker,"source").set(picker,uri);field(picker,"scopedSource").set(picker,scoped?uri:null);
        invoke(picker,"watchSource");
    }
    private static void probe(ElysiumCharacterPicker picker)throws Exception{invoke(field(picker,"sourceWatch").get(picker),"probe");}
    private static Runnable notice(Activity screen)throws Exception{
        Runnable task=screen.ui.poll(2,TimeUnit.SECONDS);check(task!=null,"missing source retirement notification");return task;
    }
    public static void main(String[] args)throws Exception{
        Activity screen=new Activity();AtomicBoolean scope=new AtomicBoolean(true);
        ElysiumCharacterPicker picker=new ElysiumCharacterPicker(screen,()->{},message->{});
        picker.librarySource(new ElysiumCharacterPicker.LibrarySource(){
            public void choose(){}public boolean readable(Uri uri){return scope.get();}public String revision(Uri uri){return "a".repeat(64);}
        });
        try{
            picker.start();Uri document=new Uri("content","documents.test");fixture(picker,document,false);
            screen.allowed=false;probe(picker);notice(screen).run();
            check(picker.selected()==null&&picker.image()==null&&screen.resolver.opens==0,"ordinary revoked grant retained preview or unnecessarily reopened content");
            screen.allowed=true;Uri nexus=new Uri("content","com.asterion.nexus.control-library");fixture(picker,nexus,true);
            screen.resolver.throwOnOpen=true;probe(picker);notice(screen).run();
            check(scope.get()&&picker.selected()==null&&picker.image()==null&&screen.resolver.opens==1,"Nexus-side revocation was bypassed by locally live scope metadata");
            screen.resolver.throwOnOpen=false;fixture(picker,nexus,true);probe(picker);
            check(screen.resolver.opens==2&&screen.resolver.closed==1&&screen.ui.isEmpty()&&picker.selected()!=null,"healthy source probe retained a descriptor or disturbed the preview");
            scope.set(false);probe(picker);Runnable stale=notice(screen);
            scope.set(true);fixture(picker,nexus,true);var fresh=picker.selected();stale.run();
            check(picker.selected()==fresh&&picker.image()!=null,"late authority callback retired a newly accepted binding");
            scope.set(false);probe(picker);Runnable afterStop=notice(screen);picker.stop();picker.start();afterStop.run();
            check(picker.selected()==null&&field(picker,"sourceWatch").get(picker)==null,"source watcher survived Stop or republished an old result");
        }finally{picker.destroy();}
        System.out.println("Character preview source authority assertions passed: "+assertions+"; Android provider doubled, synthetic accepted projection");
    }
}
