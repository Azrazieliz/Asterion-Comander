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
    public int x(int available,int rendered) {return (int)Math.round(Math.max(0,available-rendered)*horizontal);}
    public int y(int available,int rendered) {return (int)Math.round(Math.max(0,available-rendered)*vertical);}
    public ElysiumPlacement move(int x,int y,int availableWidth,int availableHeight,int renderedWidth,int renderedHeight) {
        int dx=Math.max(0,availableWidth-renderedWidth),dy=Math.max(0,availableHeight-renderedHeight);
        return new ElysiumPlacement(dx==0?horizontal:(double)x/dx,dy==0?vertical:(double)y/dy,scale);
    }
    public ElysiumPlacement resized(double proposedScale) {return new ElysiumPlacement(horizontal,vertical,proposedScale);}
}
