package com.asterion.control;

/** Converts explicit one-finger owner gestures into already supported pointer
 * operations. Caller binds the original displayed frame/monitor and captured
 * mode, excludes multitouch and refuses stale/pending input. No remote effects
 * are performed here and no gesture is replayed. */
final class DesktopPointerGesture {
    static final int LEFT=0, RIGHT=1, DOUBLE=2, HOVER=3, WHEEL=4, PRECISION=5;
    static final String[] LABELS={"Left click / drag","Right click","Double click","Move pointer / hover","Scroll selected pane","Precision pointer (swipe / tap)"};
    static final String[] SHORT={"Left / drag","Right","Double","Hover","Scroll pane","Precision"};

    record Command(String action,int x,int y,int toX,int toY,int amount) {}

    static int mode(int raw){return raw>=LEFT&&raw<=PRECISION?raw:LEFT;}

    /** Positions already use inverse mapping on the exact physical monitor.
     * Wheel remains anchored at the initial selected pane rather than jumping
     * the pointer to the center of the phone screen. Swipe up scrolls down.
     * A move-only gesture never clicks or silently becomes a drag. */
    static Command finish(int mode,int[] start,int[] end,double dx,double dy,double density){
        if(start==null||start.length!=2||!Double.isFinite(dx)||!Double.isFinite(dy)||!Double.isFinite(density)||density<=0)return null;
        mode=mode(mode);
        if(mode==PRECISION)return null; // Actual cursor-bound relative interaction has its own admission.
        double distance=Math.hypot(dx,dy)/density;
        boolean moved=distance>9;
        if(mode==WHEEL){
            double vertical=Math.abs(dy)/density;
            if(vertical<=9||Math.abs(dx)>=Math.abs(dy))return null;
            int notches=(int)Math.min(100,Math.max(1,Math.round(vertical/48)));
            return new Command("scroll",start[0],start[1],0,0,dy>0?notches:-notches);
        }
        if(end==null||end.length!=2)return null;
        if(mode==HOVER)return new Command("move",end[0],end[1],0,0,0);
        // Right/double are deliberate click modes. Movement does not silently
        // change an explicitly selected right or double click to a left drag.
        if(moved){
            if(mode!=LEFT)return null;
            return new Command("drag",start[0],start[1],end[0],end[1],0);
        }
        return new Command(mode==RIGHT?"right_click":mode==DOUBLE?"double_click":"click",start[0],start[1],0,0,0);
    }
}
