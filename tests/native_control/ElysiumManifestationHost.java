package com.asterion.control;

import android.content.Context;
import android.graphics.Bitmap;
import android.graphics.Canvas;
import android.net.Uri;
import org.json.JSONObject;
import java.util.concurrent.atomic.AtomicInteger;

/** Host counterexamples for source authority and presentation. Selected values
 * are synthetic. These are not signed-asset or physical manifestation claims. */
public final class ElysiumManifestationHost {
    private static int assertions;
    private static void check(boolean value,String reason){assertions++;if(!value)throw new AssertionError(reason);}
    private interface Checked {void run()throws Exception;}
    private static void rejected(Checked action,String reason)throws Exception{
        try{action.run();throw new AssertionError(reason);}catch(IllegalArgumentException|IllegalStateException|java.io.IOException|SecurityException expected){assertions++;}
    }
    private static ElysiumCharacter.Frame frame(String revision,String representation){
        return new ElysiumCharacter.Frame(revision,"namespace","individual",representation,"Authored person",2,3,2,2,
            new int[]{0,0xff123456,0xffabcdef,0x80112233},new double[]{0,0,2,3},0,0,1.5,1,"3/2");
    }
    private static ElysiumCharacter.Selected selected(){
        var source=frame("a".repeat(64),"mesh");return new ElysiumCharacter.Selected(source.revision(),source.namespace(),source.identity(),
            source.representation(),source.form(),source.mode(),source.candidates(),23,source.timeline());
    }
    private static ElysiumManifestation restart(Context context)throws Exception{
        var field=ElysiumManifestation.class.getDeclaredField("shared");field.setAccessible(true);field.set(null,null);
        return ElysiumManifestation.get(context);
    }
    private static void exactPins()throws Exception{
        var chosen=selected();var binding=new ElysiumCharacterBinding("content://documents.test/one",chosen,true);
        var restored=ElysiumCharacterBinding.read(new JSONObject(binding.json().toString()));
        check(binding.same(restored)&&restored.selected.timeline().sourceTime().equals("3/2"),"retention changed source identity, representation or exact rational key");
        var changed=new JSONObject(binding.json().toString()).put("persistent",false);
        rejected(()->ElysiumCharacterBinding.read(changed),"transient source became retained authority");
        rejected(()->ElysiumCharacterBinding.read(new JSONObject(binding.json().toString()).put("turn",24)),"camera overflow accepted");
        rejected(()->ElysiumCharacterBinding.read(new JSONObject(binding.json().toString()).put("seconds",1.4)),"retention altered authored time");
        rejected(()->new ElysiumCharacterBinding("file:///private",chosen,true),"file path accepted as source grant");
        var state=new ElysiumCharacter();var request=state.restore(restored.selected);
        check(request.revision().equals(chosen.revision())&&request.representation().equals("mesh")&&request.key()==1&&request.turn()==23,"restore did not pin the authored representation");
        check(binding.accepts(frame(chosen.revision(),"mesh"))&&state.accept(request,frame(chosen.revision(),"mesh")),"exact resumed representation rejected");
        check(!binding.accepts(frame("b".repeat(64),"mesh"))&&!binding.accepts(frame(chosen.revision(),"substitute")),"changed Character was accepted by retained binding");
        var stale=state.restore(chosen);var current=state.restore(chosen);
        check(!state.accept(stale,frame(chosen.revision(),"mesh"))&&state.accept(current,frame(chosen.revision(),"mesh")),"retired projection published into new manifestation");
        check(!state.accept(state.restore(chosen),frame("b".repeat(64),"mesh"))&&state.selected()==null,"restoration relabelled a changed revision");
        var auto=state.choosePinned(chosen.revision());
        var base=new ElysiumCharacter.Frame(chosen.revision(),"namespace","individual","mesh","Authored person",2,3,1,1,new int[]{1},new double[0],-1,0,-1,-1,"");
        check(auto.mode()==0&&state.accept(auto,base),"scoped first projection lost its exact revision pin");
        check(!state.accept(state.choosePinned("b".repeat(64)),base),"AUTO selected outside the admitted source revision");
    }
    private static void authority()throws Exception{
        Context context=new Context();var owner=restart(context);var uri=Uri.parse("content://documents.test/one");var chosen=selected();
        owner.select(uri,chosen,false);
        check(owner.snapshot().configured()&&!owner.snapshot().binding().persistent&&context.resolver.takes==0,"ordinary preview authority expanded without an offered persistent grant");
        check(!context.prefs.values.containsKey("character_selection"),"transient source URI was retained across process death");
        owner=restart(context);
        check(owner.snapshot().configured()&&owner.snapshot().binding()==null&&!owner.snapshot().unavailable().isEmpty(),"process restart invented transient access or substituted a default Character");
        context.resolver.offer=false;owner.select(uri,chosen,true);
        check(!owner.snapshot().binding().persistent&&context.resolver.takes==1,"provider refusal silently became persistent access");
        context.resolver.offer=true;owner.select(uri,chosen,true);
        check(owner.snapshot().binding().persistent&&context.resolver.takes==2,"offered owner-selected retention not acquired");
        owner=restart(context);
        check(owner.readable(owner.snapshot().binding())&&owner.snapshot().binding().selected.equals(chosen),"restart did not pin and recheck retained source");
        owner.select(uri,chosen,false);
        check(context.resolver.takes==2&&owner.snapshot().binding().persistent,"existing persistence required unnecessary reacquisition");
        var before=owner.snapshot().binding();var current=owner;var second=Uri.parse("content://documents.test/two");
        context.prefs.fail=true;rejected(()->current.select(second,chosen,true),"failed persistence transaction changed selection");context.prefs.fail=false;
        check(owner.snapshot().binding()==before&&context.resolver.releases==1&&!context.resolver.persisted.contains(second),"failed commit lost old binding or leaked newly acquired grant");
        AtomicInteger seen=new AtomicInteger();owner.attach(s->{throw new IllegalStateException("controlled bad surface");});
        owner.attach(s->seen.incrementAndGet());int first=seen.get();owner.clear();
        check(seen.get()==first+1&&!owner.snapshot().configured(),"one failed surface blocked retirement on another");
    }
    private static void revisionsAndRevocation()throws Exception{
        Context context=new Context();var owner=restart(context);var uri=Uri.parse("content://documents.test/one");var chosen=selected();
        owner.select(uri,chosen,true);AtomicInteger seen=new AtomicInteger();
        ElysiumManifestation.Listener listener=s->seen.incrementAndGet();owner.attach(listener);int initial=seen.get();
        var current=owner.snapshot().binding();long epoch=owner.snapshot().epoch();
        owner.invalidate(new ElysiumCharacterBinding(uri.toString(),chosen,true),"obsolete callback");
        check(owner.snapshot().epoch()==epoch&&owner.snapshot().unavailable().isEmpty(),"old source callback retired new binding");
        owner.invalidate(current,"revoked");
        check(seen.get()==initial+1&&!owner.snapshot().playing()&&owner.snapshot().unavailable().equals("revoked"),"revocation did not retire shared source-dependent outputs");
        var restarted=restart(context);
        check(restarted.snapshot().configured()&&!restarted.snapshot().unavailable().isEmpty(),"restart resurrected a retired Character");
        restarted.select(uri,chosen,false);context.allowed=false;context.resolver.persisted.clear();
        check(!restarted.readable(restarted.snapshot().binding()),"retained metadata bypassed current URI authority");
        rejected(()->restarted.select(uri,chosen,true),"expired source was newly selected");
        context.allowed=true;restarted.clear();
        check(!restarted.snapshot().configured()&&restarted.snapshot().binding()==null&&!context.prefs.values.containsKey("character_selection"),"explicit clear retained source metadata");
    }
    private static void nexusIsTransient()throws Exception{
        Context context=new Context();var owner=restart(context);var uri=Uri.parse("content://com.asterion.nexus.control-library/v1/read/"+"1".repeat(64)+"/"+"2".repeat(64)+"/"+"a".repeat(64));
        NexusLibraryClient.live=true;owner.select(uri,selected(),true);
        check(!owner.snapshot().binding().persistent&&context.resolver.takes==0&&!context.prefs.values.containsKey("character_selection"),"scoped partner source became a platform persisted grant");
        check(owner.readable(owner.snapshot().binding()),"live scoped source was treated as an Android document grant");
        rejected(()->owner.select(Uri.parse(uri.toString().substring(0,uri.toString().length()-64)+"b".repeat(64)),selected(),true),"a live scope relabelled its granted source revision");
        NexusLibraryClient.live=false;
        check(!owner.readable(owner.snapshot().binding()),"expired scoped source retained output authority");
        rejected(()->owner.select(uri,selected(),true),"expired Nexus session admitted a Character");
        var restarted=restart(context);
        check(restarted.snapshot().binding()==null&&restarted.snapshot().configured(),"scoped token persisted or silently selected a generic Character");
    }
    private static void sourcePresentation()throws Exception{
        Context context=new Context();var view=new ElysiumManifestationView(context);var old=new Canvas();view.onDraw(old);
        check(view.baseDraws==1,"unconfigured Control presence disappeared");
        Bitmap pixels=Bitmap.createBitmap(new int[]{0,0xff123456,0x80112233,0xffabcdef},1,4,Bitmap.Config.ARGB_8888);
        view.character(true,pixels,"signed representation");var source=new Canvas();view.onDraw(source);
        check(view.baseDraws==1&&source.bitmap==pixels&&source.text.isEmpty(),"accepted Character was substituted or decorated by invented anatomy");
        check(source.rectangle.left()==36&&source.rectangle.right()==76&&source.rectangle.top()==0&&source.rectangle.bottom()==160,"authored aspect ratio was distorted");
        view.bindFrame(new ElysiumPresenceView.Frame("working"),false);view.setQuiet(true);
        check(view.getContentDescription().toString().equals("quiet true Character: signed representation."),"shared cognitive accessibility label was lost or duplicated");
        view.character(true,null,"access ended");var unavailable=new Canvas();view.onDraw(unavailable);
        check(view.baseDraws==1&&unavailable.bitmap==null&&unavailable.text.equals(java.util.List.of("Character","unavailable")),"lost accepted binding silently fell back to a generic avatar");
        var owner=restart(context);owner.select(Uri.parse("content://documents.test/one"),selected(),false);
        try(var controller=new ElysiumManifestation.Controller(context,view)){
            controller.start();
            check(!owner.snapshot().unavailable().isEmpty()&&context.resolver.observers.isEmpty(),"unavailable native renderer retained an active source observer or false success");
            controller.stop();controller.start();
            check(context.resolver.opens==0,"unavailable Character repeatedly opened its source without reselection");
        }
        check(context.resolver.observers.isEmpty(),"destroy retained source observer");
    }
    public static void main(String[] args)throws Exception{
        exactPins();authority();revisionsAndRevocation();nexusIsTransient();sourcePresentation();
        System.out.println("Character manifestation authority, lifecycle and exact presentation assertions passed: "+assertions+"; Android services doubled, native rendering unavailable path only");
    }
}
