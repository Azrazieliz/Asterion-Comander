package com.asterion.control;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.List;
import java.util.function.BooleanSupplier;
/** Exact local-contrast raster proposals shared by text and icon perception.
 * Every window is a candidate extent in the selected original sample; no
 * image identity, action authority, or external provider is inferred. */
final class ControlVisualRaster {
    record Box(int left,int top,int right,int bottom,int pixels){
        int width(){return right-left;}int height(){return bottom-top;}
        long area(){return (long)width()*height();}
        Box union(Box b){return new Box(Math.min(left,b.left),Math.min(top,b.top),Math.max(right,b.right),Math.max(bottom,b.bottom),pixels+b.pixels);}
        long overlap(Box b){return (long)Math.max(0,Math.min(right,b.right)-Math.max(left,b.left))*Math.max(0,Math.min(bottom,b.bottom)-Math.max(top,b.top));}
    }
    private ControlVisualRaster(){}
    static void check(BooleanSupplier cancelled)throws InterruptedException{if(cancelled.getAsBoolean())throw new InterruptedException("visual_perception_cancelled");}
    static byte[] grayscale(int w,int h,byte[] rgb,BooleanSupplier cancelled)throws InterruptedException{
        if(w<1||h<1||(long)w*h*3!=rgb.length)throw new IllegalArgumentException("visual_sample_extent");
        byte[] gray=new byte[w*h];for(int y=0;y<h;y++){check(cancelled);for(int x=0;x<w;x++){
            int p=y*w+x,a=p*3;gray[p]=(byte)(((rgb[a]&255)*77+(rgb[a+1]&255)*150+(rgb[a+2]&255)*29)>>8);
        }}return gray;
    }
    static int[] integral(int w,int h,byte[] gray,BooleanSupplier cancelled)throws InterruptedException{
        if((long)w*h!=gray.length||(long)w*h*255>Integer.MAX_VALUE)throw new IllegalArgumentException("visual_integral_extent");
        int stride=w+1;int[] sum=new int[Math.multiplyExact(stride,h+1)];
        for(int y=0;y<h;y++){check(cancelled);int row=0;for(int x=0;x<w;x++){row+=gray[y*w+x]&255;sum[(y+1)*stride+x+1]=sum[y*stride+x+1]+row;}}return sum;
    }
    /** Locally normalize contrast against surrounding original image
     * intensity. Multiple panel backgrounds no longer become foreground. */
    static void localInk(int w,int h,byte[] gray,int[] integral,byte[] ink,int radius,boolean dark,BooleanSupplier cancelled)throws InterruptedException{
        int stride=w+1;for(int y=0;y<h;y++){check(cancelled);int y0=Math.max(0,y-radius),y1=Math.min(h,y+radius+1);
            for(int x=0;x<w;x++){int x0=Math.max(0,x-radius),x1=Math.min(w,x+radius+1);
                int total=integral[y1*stride+x1]-integral[y0*stride+x1]-integral[y1*stride+x0]+integral[y0*stride+x0];
                int mean=total/((x1-x0)*(y1-y0)),g=gray[y*w+x]&255,delta=dark?mean-g:g-mean;
                int scale=Math.max(32,dark?mean:255-mean);ink[y*w+x]=(byte)(delta<=8?0:Math.min(255,255*(delta-8)/Math.max(1,scale-8)));
            }
        }
    }
    static List<Box> components(int w,int h,byte[] ink,BooleanSupplier cancelled)throws InterruptedException{
        int total=Math.multiplyExact(w,h);if(ink.length!=total)throw new IllegalArgumentException("visual_component_extent");
        var seen=new java.util.BitSet(total);int[] queue=new int[total];var boxes=new ArrayList<Box>();
        try{for(int start=0;start<total;start++){
            if((start&4095)==0)check(cancelled);if(seen.get(start)||(ink[start]&255)<=32)continue;
            int head=0,tail=0;queue[tail++]=start;seen.set(start);int l=w,t=h,r=0,b=0;
            while(head<tail){
                if((head&2047)==0)check(cancelled);int p=queue[head++],x=p%w,y=p/w;
                l=Math.min(l,x);r=Math.max(r,x+1);t=Math.min(t,y);b=Math.max(b,y+1);
                for(int yy=Math.max(0,y-1);yy<=Math.min(h-1,y+1);yy++)for(int xx=Math.max(0,x-1);xx<=Math.min(w-1,x+1);xx++){
                    int next=yy*w+xx;if(!seen.get(next)&&(ink[next]&255)>32){seen.set(next);queue[tail++]=next;}
                }
            }
            if(tail>=4)boxes.add(new Box(l,t,r,b,tail));
        }}finally{Arrays.fill(queue,0);seen.clear();}
        return boxes;
    }
}
