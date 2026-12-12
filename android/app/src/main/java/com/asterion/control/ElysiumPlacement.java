package com.asterion.control;

/** Density-independent persistent placement. Insets and rendered size are supplied by the host. */
public final class ElysiumPlacement {
    public final double horizontal, vertical, scale;
    public ElysiumPlacement(double horizontal, double vertical, double scale) {
        this.horizontal=finiteClamp(horizontal,0,1,.88);
        this.vertical=finiteClamp(vertical,0,1,.36);
        this.scale=finiteClamp(scale,.65,1.6,1);
    }
    public static double finiteClamp(double value,double low,double high,double fallback) {
        return Double.isFinite(value)?Math.max(low,Math.min(high,value)):fallback;
    }
    public int width(int available,int base) {return size(available,base);}
    public int height(int available,int base) {return size(available,base);}
    private int size(int available,int base) {
        long pixels=Math.round(Math.max(1,base)*scale);
        return (int)Math.max(1,Math.min((long)Math.max(1,available),pixels));
    }
    /** The requested scale is persistent. Fitting a transient viewport must
     * shrink both axes together, not leave a tall invisible input rectangle
     * around a tiny drawing. Retain the host's minimum touch size where possible. */
    record Frame(int x,int y,int width,int height) {}

    Frame fit(int availableWidth,int availableHeight,int baseWidth,int baseHeight,int minTouch) {
        int w=Math.max(1,availableWidth),h=Math.max(1,availableHeight);
        int bw=Math.max(1,baseWidth),bh=Math.max(1,baseHeight),minimum=Math.max(1,minTouch);
        double effective=Math.min(scale,Math.min((double)w/bw,(double)h/bh));
        int width=(int)Math.min(w,Math.max(minimum,Math.round(bw*effective)));
        int height=(int)Math.min(h,Math.max(minimum,Math.round(bh*effective)));
        return new Frame(x(w,width),y(h,height),width,height);
    }

    public int x(int available,int rendered) {return (int)Math.round(Math.max(0,available-rendered)*horizontal);}
    public int y(int available,int rendered) {return (int)Math.round(Math.max(0,available-rendered)*vertical);}
    public ElysiumPlacement move(int x,int y,int availableWidth,int availableHeight,int renderedWidth,int renderedHeight) {
        int dx=Math.max(0,availableWidth-renderedWidth),dy=Math.max(0,availableHeight-renderedHeight);
        return new ElysiumPlacement(movedAnchor(horizontal,x,dx),movedAnchor(vertical,y,dy),scale);
    }
    private static double movedAnchor(double anchor,int position,int travel) {
        int bounded=Math.max(0,Math.min(position,travel));
        // A vertical drag must not round an unchanged horizontal anchor to
        // a different percentage (and vice versa), especially at 0–1px travel.
        return travel==0||bounded==Math.round(travel*anchor)?anchor:(double)bounded/travel;
    }
    public ElysiumPlacement resized(double proposedScale) {return new ElysiumPlacement(horizontal,vertical,proposedScale);}
}
