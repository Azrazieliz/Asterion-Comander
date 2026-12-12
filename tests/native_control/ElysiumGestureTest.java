package com.asterion.control;

import com.asterion.control.ElysiumOverlayService.Gesture;
import static android.view.MotionEvent.*;

/** Production gesture state machine. No service, window or input injection is started. */
public final class ElysiumGestureTest {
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

    public static void main(String[] args) {
        Gesture tap=begin();
        check(!tap.capture(ACTION_DOWN,1,false,125,120),"native press");
        check(!tap.capture(ACTION_MOVE,1,false,129,122),"touch slop");
        check(!tap.capture(ACTION_UP,1,false,129,122),"native click");
        restored(tap.finish(ACTION_CANCEL,100,100,ORIGIN));

        Gesture drag=begin();
        check(drag.capture(ACTION_MOVE,1,false,140,109)&&drag.dx==15&&drag.dy==-11,"raw displacement");
        ElysiumPlacement moved=ORIGIN.move(115,89,300,300,100,100);
        restored(drag.finish(ACTION_CANCEL,115,89,moved));
        Gesture.End commit=drag.finish(ACTION_UP,115,89,moved);
        check(commit.placement()==moved&&"drag".equals(commit.change()),"released drag");
        check(drag.capture(ACTION_MOVE,1,false,125,120),"keep ownership when returning inside slop");
        restored(drag.finish(ACTION_UP,100,100,new ElysiumPlacement(.501,.501,1)));

        Gesture pinch=begin();
        check(pinch.capture(ACTION_POINTER_DOWN,2,false,125,120),"claim before scale threshold");
        check(pinch.capture(ACTION_POINTER_UP,2,false,125,120),"retain pointer handoff");
        check(pinch.capture(ACTION_MOVE,1,false,205,120)&&!pinch.dragging&&pinch.dx==0,"no jump from a new pointer zero");
        check(pinch.capture(ACTION_UP,1,false,205,120),"suppress accidental release click");
        restored(pinch.finish(ACTION_UP,100,100,ORIGIN));
        ElysiumPlacement scaled=ORIGIN.resized(1.25);
        restored(pinch.finish(ACTION_POINTER_UP,80,80,scaled));
        restored(pinch.finish(ACTION_CANCEL,80,80,scaled));
        commit=pinch.finish(ACTION_UP,80,80,scaled);
        check(commit.placement()==scaled&&"scale".equals(commit.change()),"only final release commits scale");

        Gesture mixed=begin();
        mixed.capture(ACTION_MOVE,1,false,140,109);
        check(mixed.capture(ACTION_MOVE,1,true,200,220)&&mixed.dx==15,"detector can take over without a second pointer");
        restored(mixed.finish(ACTION_CANCEL,115,89,moved.resized(1.2)));
        check("scale".equals(mixed.finish(ACTION_UP,115,89,moved.resized(1.2)).change()),"one final mixed change");
        check(!begin().capture(ACTION_MOVE,1,false,Float.NaN,200),"reject invalid coordinates");
        System.out.println(assertions+" overlay gesture state assertions passed (host only)");
    }
}
