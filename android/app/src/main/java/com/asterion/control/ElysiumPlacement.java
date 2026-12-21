package com.asterion.control;

/** Density-independent persistent placement. Insets and rendered size are supplied by the host. */
public final class ElysiumPlacement {
    static final int MIN_PERCENT=65,MAX_PERCENT=160;

    @FunctionalInterface interface ReadFloat {float get(String key,float fallback);}
    @FunctionalInterface interface WriteFloat {void put(String key,float value);}

    // The original global preferences remain immutable defaults for each
    // orientation. A first edit must not change the other orientation's seed.
    enum Layout {
        PORTRAIT("portrait."),LANDSCAPE("landscape.");
        final String horizontal,vertical,scale;
        Layout(String prefix){
            horizontal=prefix+"horizontal";vertical=prefix+"vertical";scale=prefix+"scale";
        }
        float size(ReadFloat read){
            return (float)preferredScale(read.get(scale,read.get("scale",1f)));
        }
        ElysiumPlacement load(ReadFloat read){
            return new ElysiumPlacement(read.get(horizontal,read.get("horizontal",.88f)),
                read.get(vertical,read.get("vertical",.36f)),size(read));
        }
        void save(WriteFloat write,ElysiumPlacement placement,String gesture){
            write.put(horizontal,(float)placement.horizontal);
            write.put(vertical,(float)placement.vertical);
            // A drag cannot replace a concurrent size edit from the workspace.
            if("scale".equals(gesture))write.put(scale,(float)placement.scale);
        }
    }

    private static double preferredScale(double scale) {
        return finiteClamp(scale,MIN_PERCENT/100d,MAX_PERCENT/100d,1);
    }

    /** Display rounding is one-way. A passive bind must not overwrite
     * the more precise fractional size chosen by a pinch gesture. */
    static int percent(double scale) {return (int)Math.round(preferredScale(scale)*100);}
    static float scaleAt(int percent) {return Math.max(MIN_PERCENT,Math.min(MAX_PERCENT,percent))/100f;}

    /** Android sends start/stop for touch, but keyboard and accessibility
     * changes can arrive without either. Only report an effective owner edit. */
    static final class SizeEdit {
        private boolean tracking;
        private float original,lastWritten;
        boolean tracking(){return tracking;}
        void start(float saved){tracking=true;original=saved;lastWritten=Float.NaN;}
        boolean written(float size){
            if(!tracking)return true;
            lastWritten=size;
            return false;
        }
        boolean stop(float saved){
            if(!tracking)return false;
            tracking=false;
            return saved==lastWritten&&saved!=original;
        }
    }

    public final double horizontal, vertical, scale;
    public ElysiumPlacement(double horizontal, double vertical, double scale) {
        this.horizontal=finiteClamp(horizontal,0,1,.88);
        this.vertical=finiteClamp(vertical,0,1,.36);
        this.scale=preferredScale(scale);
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
