package com.asterion.control;

import android.content.SharedPreferences;
import com.asterion.control.ElysiumOverlayService.Gesture;
import com.asterion.control.ElysiumOverlayService.Interaction;
import java.lang.reflect.Proxy;
import java.util.HashMap;
import java.util.Map;
import static android.view.MotionEvent.*;

/** Production gesture state machine. No service, window or input injection is started. */
public final class ElysiumGestureTest {
    private static final ElysiumPlacement.Layout PORTRAIT=ElysiumPlacement.Layout.PORTRAIT;
    private static final ElysiumPlacement ORIGIN=new ElysiumPlacement(.5,.5,1);
    private static int assertions;

    private static Gesture begin(){return new Gesture(ORIGIN,100,100,125,120,8);}
    private static void check(boolean ok,String message){
        assertions++;
        if(!ok)throw new AssertionError(message);
    }
    private static void restored(Gesture.End end){
        check(end.placement()==ORIGIN&&end.change()==null,"rollback to the exact original anchor, no receipt");
    }

    private static void accessibility(){
        int action=0x01000001;
        for(Gesture.Nudge direction:Gesture.Nudge.values()){
            check(direction.action==action++&&Math.abs(direction.dx)+Math.abs(direction.dy)==1,
                "accessibility direction and action identity");
        }
        check(Gesture.Nudge.LEFT.dx==-1&&Gesture.Nudge.RIGHT.dx==1
            &&Gesture.Nudge.UP.dy==-1&&Gesture.Nudge.DOWN.dy==1,"positive screen axes");
        for(int step:new int[]{36,48,72,96,126,144,168,192}){
            ElysiumPlacement placement=ORIGIN;
            for(Gesture.Nudge direction:Gesture.Nudge.values()){
                int x=placement.x(1000,100)+step*direction.dx;
                int y=placement.y(1000,100)+step*direction.dy;
                placement=placement.move(x,y,1000,1000,100,100);
            }
            check(placement.x(1000,100)==450&&placement.y(1000,100)==450&&placement.scale==1,
                "opposite nudges at pixel step "+step);
        }
    }

    private static void savedAxes(){
        Map<String,Float> values=new HashMap<>();
        values.put(PORTRAIT.scale,1.4175f);
        int[] commits={0};
        SharedPreferences.Editor editor=(SharedPreferences.Editor)Proxy.newProxyInstance(
            SharedPreferences.Editor.class.getClassLoader(),new Class<?>[]{SharedPreferences.Editor.class},
            (proxy,method,args)->{
                if("putFloat".equals(method.getName())){values.put((String)args[0],(Float)args[1]);return proxy;}
                if("apply".equals(method.getName())){commits[0]++;return null;}
                throw new AssertionError(method.getName());
            });
        ElysiumOverlayService.savePlacement(editor,new ElysiumPlacement(.21,.57,1),"drag",PORTRAIT);
        check(values.get(PORTRAIT.scale)==1.4175f&&values.get(PORTRAIT.horizontal)==.21f&&values.get(PORTRAIT.vertical)==.57f,
            "a position-only commit cannot replace a newer size");
        ElysiumOverlayService.savePlacement(editor,new ElysiumPlacement(.22,.58,1.583),"scale",PORTRAIT);
        check(values.get(PORTRAIT.scale)==1.583f&&values.get(PORTRAIT.horizontal)==.22f&&values.get(PORTRAIT.vertical)==.58f,
            "an actual pinch may also commit its preceding drag");
        check(commits[0]==2,"one preference transaction per gesture");
    }

    private static void checkpoints(){
        Map<String,Object> values=new HashMap<>();
        values.put("scale",1.4175f);values.put("horizontal",.31f);values.put("vertical",.72f);
        values.put("quiet",true);values.put("visible",true);
        SharedPreferences saved=(SharedPreferences)Proxy.newProxyInstance(
            SharedPreferences.class.getClassLoader(),new Class<?>[]{SharedPreferences.class},
            (proxy,method,args)->{
                if("getFloat".equals(method.getName())||"getBoolean".equals(method.getName()))
                    return values.getOrDefault(args[0],args[1]);
                throw new AssertionError(method.getName());
            });
        Interaction quiet=Interaction.snapshot(saved,"quiet",PORTRAIT);
        check(quiet.horizontal()==.31f&&quiet.vertical()==.72f&&quiet.scale()==1.4175f,
            "quiet uses saved geometry, not an in-progress drag or pinch");
        values.put(PORTRAIT.scale,1.52f);
        check(Interaction.snapshot(saved,"scale",PORTRAIT).scale()==1.52f,"portrait size override");
        check(Interaction.snapshot(saved,"scale",ElysiumPlacement.Layout.LANDSCAPE).scale()==1.4175f,
            "a landscape receipt must not include the portrait pinch");
        values.put("quiet",false);
        check(quiet.quiet()&&quiet.visible()&&quiet.scale()==1.4175f,
            "later edits cannot rewrite a queued quiet receipt");
        for(String action:new String[]{"quiet","drag","scale"}){
            Interaction again=Interaction.snapshot(saved,action,PORTRAIT);
            check(!again.duplicateHide(Interaction.snapshot(saved,action,PORTRAIT)),
                "workspace can undo the prior overlay "+action);
        }
        values.put("visible",false);
        Interaction hide=Interaction.snapshot(saved,"hide",PORTRAIT);
        check(hide.duplicateHide(Interaction.snapshot(saved,"hide",PORTRAIT)),"hide and teardown share a single receipt");
        values.put("horizontal",.48f);
        check(!hide.duplicateHide(Interaction.snapshot(saved,"hide",PORTRAIT)),"distinct teardown placement must survive");
    }

    public static void main(String[] args) {
        savedAxes();checkpoints();accessibility();
        Gesture tap=begin();
        check(!tap.capture(ACTION_DOWN,1,false,125,120),"native press");
        check(!tap.capture(ACTION_MOVE,1,false,129,122),"touch slop");
        check(!tap.capture(ACTION_UP,1,false,129,122),"native click");
        restored(tap.finish(ACTION_CANCEL,1f,100,100,ORIGIN));

        check(!begin().capture(ACTION_UP,1,false,133,120),"release at touch slop is still native");
        Gesture quick=begin();
        check(quick.capture(ACTION_UP,1,false,150,108)&&quick.dx==25&&quick.dy==-12,
            "coalesced release outside slop must not become a click");
        Gesture endpoint=begin();
        endpoint.capture(ACTION_MOVE,1,false,137,123);
        check(endpoint.capture(ACTION_UP,1,false,170,134)&&endpoint.dx==45&&endpoint.dy==14,
            "release owns the final coordinates");
        Gesture backtrack=begin();
        backtrack.capture(ACTION_MOVE,1,false,180,120);
        check(backtrack.capture(ACTION_UP,1,false,125,120)&&backtrack.dx==0&&backtrack.dy==0,
            "final backtrack is consumed without displacement");
        restored(backtrack.finish(ACTION_UP,1f,100,100,ORIGIN));

        Gesture drag=begin();
        check(drag.capture(ACTION_MOVE,1,false,140,109)&&drag.dx==15&&drag.dy==-11,"raw displacement");
        ElysiumPlacement moved=ORIGIN.move(115,89,300,300,100,100);
        restored(drag.finish(ACTION_CANCEL,1f,115,89,moved));
        Gesture.End commit=drag.finish(ACTION_UP,1f,115,89,moved);
        check(commit.placement()==moved&&"drag".equals(commit.change()),"released drag");
        check(drag.capture(ACTION_MOVE,1,false,125,120),"keep ownership when returning inside slop");
        restored(drag.finish(ACTION_UP,1f,100,100,new ElysiumPlacement(.501,.501,1)));

        Gesture pinch=begin();
        check(pinch.capture(ACTION_POINTER_DOWN,2,false,125,120),"claim before scale threshold");
        check(pinch.capture(ACTION_POINTER_UP,2,false,125,120),"retain pointer handoff");
        check(pinch.capture(ACTION_MOVE,1,false,205,120)&&!pinch.dragging&&pinch.dx==0,"no jump from a new pointer zero");
        check(pinch.capture(ACTION_UP,1,false,205,120)&&pinch.dx==0&&pinch.dy==0,"do not drag or click after pointer handoff");
        restored(pinch.finish(ACTION_UP,1f,100,100,ORIGIN));
        ElysiumPlacement scaled=ORIGIN.resized(1.25);
        restored(pinch.finish(ACTION_POINTER_UP,1f,80,80,scaled));
        restored(pinch.finish(ACTION_CANCEL,1f,80,80,scaled));
        commit=pinch.finish(ACTION_UP,1f,80,80,scaled);
        check(commit.placement()==scaled&&"scale".equals(commit.change()),"only final release commits scale");

        Gesture.End override=pinch.finish(ACTION_UP,1.4175f,80,80,scaled);
        check(override.change()==null&&(float)override.placement().scale==1.4175f,
            "newer workspace size wins even before its preference listener runs");
        check(pinch.finish(ACTION_UP,1.25f,80,80,scaled).change()==null,"matching override must not emit a duplicate receipt");
        ElysiumPlacement precise=ORIGIN.resized(1.4175);
        Gesture fresh=new Gesture(precise,100,100,125,120,8);
        fresh.capture(ACTION_POINTER_DOWN,2,false,125,120);
        check("scale".equals(fresh.finish(ACTION_UP,1.4175f,80,80,scaled).change()),
            "float storage rounding is not a newer edit");

        Gesture mixed=begin();
        mixed.capture(ACTION_MOVE,1,false,140,109);
        check(mixed.capture(ACTION_MOVE,1,true,200,220)&&mixed.dx==15,"detector can take over without a second pointer");
        restored(mixed.finish(ACTION_CANCEL,1f,115,89,moved.resized(1.2)));
        check("scale".equals(mixed.finish(ACTION_UP,1f,115,89,moved.resized(1.2)).change()),"one final mixed change");
        check(!begin().capture(ACTION_MOVE,1,false,Float.NaN,200),"reject invalid coordinates");
        System.out.println(assertions+" overlay gesture state assertions passed (host only)");
    }
}
