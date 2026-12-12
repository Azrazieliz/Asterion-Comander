package com.asterion.control;

import com.asterion.control.ElysiumOverlayService.FrameGate;

/** Production overlay refresh gate, without a display or any device data. */
public final class ElysiumOverlayRefreshTest {
    private static int cases;
    private static void check(boolean value,String message){
        cases++;
        if(!value)throw new AssertionError(message);
    }

    public static void main(String[] args){
        FrameGate frames=new FrameGate();
        long beforeSleep=frames.request(true);
        check(frames.current(beforeSleep),"active display can read a frame");
        frames.invalidate();
        check(!frames.current(beforeSleep),"display off invalidates queued work even before the next observer");
        for(int i=0;i<256;i++)check(frames.request(false)==0,"hidden display queued an unnecessary snapshot");
        check(frames.request(true)==0,"a quick wake coalesces with the pending callback");
        check(!frames.current(beforeSleep),"pre-sleep frame cannot bind after wake");
        frames.release();
        long visible=frames.request(true);
        check(frames.current(visible),"a fresh wake request can replace the stale frame");
        check(frames.request(true)==0&&!frames.current(visible),"a newer observer supersedes rather than duplicates");
        frames.release();
        long newer=frames.request(true);
        check(frames.current(newer),"failed UI dispatch must not strand later requests");
        frames.release();
        check(frames.request(false)==0&&!frames.current(newer),"hidden observer cannot start a new read");
        check(!frames.current(0),"no ticket cannot be a valid frame");
        check(frames.current(frames.request(true)),"resume after hidden observers");
        System.out.println(cases+" overlay refresh gate assertions passed (host only)");
    }
}
