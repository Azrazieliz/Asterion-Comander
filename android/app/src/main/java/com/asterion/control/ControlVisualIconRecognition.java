package com.asterion.control;
import java.io.DataInputStream;
import java.io.InputStream;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.Comparator;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.function.BooleanSupplier;
import java.util.zip.GZIPInputStream;
/** Learned visual recognition of source-labeled interface symbols. The
 * original source is Google Material icon artwork (not a pretrained AI).
 * The result is a calibrated visual hypothesis, never an action permission. */
final class ControlVisualIconRecognition {
    record Icon(String label,int left,int top,int right,int bottom,double distance,double margin,String foreground){}
    record Result(List<Icon> icons,ControlVisualGlyphModel.Calibration calibration,String revision,int proposals,int inspected,boolean resourceAdmitted){
        Result{icons=List.copyOf(icons);}
    }
    private ControlVisualIconRecognition(){}
    static ControlVisualGlyphModel load(InputStream asset,long memory,BooleanSupplier cancelled)throws Exception{
        try(var in=new DataInputStream(new GZIPInputStream(asset))){return ControlVisualGlyphModel.read(in,memory,cancelled);}
    }
    private static boolean textOverlap(ControlVisualRaster.Box box,List<ControlVisualTextLines.Line> lines){
        for(var line:lines){if(line.admitted()*2<line.total())continue;
            var text=new ControlVisualRaster.Box(line.left(),line.top(),line.right(),line.bottom(),0);
            if(box.overlap(text)*2>=box.area()&&text.width()>box.width()*1.5)return true;
        }return false;
    }
    private static int find(int[] parent,int i){while(i!=parent[i]){parent[i]=parent[parent[i]];i=parent[i];}return i;}
    private static List<ControlVisualRaster.Box> proposals(List<ControlVisualRaster.Box> components,int w,int h,List<ControlVisualTextLines.Line> lines,BooleanSupplier cancelled)throws InterruptedException{
        var boxes=new ArrayList<>(components);boxes.sort(Comparator.comparingInt(ControlVisualRaster.Box::left));
        int[] parent=new int[boxes.size()];for(int i=0;i<parent.length;i++)parent[i]=i;
        for(int i=0;i<boxes.size();i++){ControlVisualRaster.check(cancelled);var a=boxes.get(i);if(a.width()>w/2||a.height()>h/2)continue;
            int range=Math.max(2,Math.max(a.width(),a.height()));
            for(int j=i+1;j<boxes.size();j++){
                var b=boxes.get(j);if(b.left()-a.right()>range)break;
                if(b.width()>w/2||b.height()>h/2)continue;
                int gapX=Math.max(0,Math.max(a.left(),b.left())-Math.min(a.right(),b.right()));
                int gapY=Math.max(0,Math.max(a.top(),b.top())-Math.min(a.bottom(),b.bottom()));
                int scale=Math.max(2,Math.min(Math.max(a.width(),a.height()),Math.max(b.width(),b.height()))/2);
                var union=a.union(b);boolean aligned=a.overlap(b)>0||gapX==0||gapY==0;
                if(aligned&&gapX<=scale&&gapY<=scale&&union.width()<=Math.max(a.width(),b.width())*3+2&&union.height()<=Math.max(a.height(),b.height())*3+2)
                    parent[find(parent,j)]=find(parent,i);
            }
        }
        var groups=new LinkedHashMap<Integer,ControlVisualRaster.Box>();for(int i=0;i<boxes.size();i++)groups.merge(find(parent,i),boxes.get(i),ControlVisualRaster.Box::union);
        var distinct=new LinkedHashMap<String,ControlVisualRaster.Box>();
        for(var group:List.of(boxes,new ArrayList<>(groups.values())))for(var box:group){
            if(box.width()<6||box.height()<6||box.area()>=((long)w*h)/2||box.pixels()<12||box.width()>box.height()*4||box.height()>box.width()*4||textOverlap(box,lines))continue;
            distinct.putIfAbsent(box.left()+":"+box.top()+":"+box.right()+":"+box.bottom(),box);
        }
        return new ArrayList<>(distinct.values());
    }
    /** Reconstruct the original foreground contour against the measured
     * surrounding background, rather than recognizing an edge-only mask. */
    private static float[] foreground(int w,int h,byte[] gray,ControlVisualRaster.Box box,boolean dark,BooleanSupplier cancelled)throws InterruptedException{
        int pad=Math.max(1,Math.min(box.width(),box.height())/12);
        int l=Math.max(0,box.left()-pad),t=Math.max(0,box.top()-pad),r=Math.min(w,box.right()+pad),b=Math.min(h,box.bottom()+pad);
        int width=r-l,height=b-t;byte[] local=new byte[width*height];long sum=0;int count=0,extreme=dark?255:0;
        for(int y=t;y<b;y++){ControlVisualRaster.check(cancelled);for(int x=l;x<r;x++){
            int v=gray[y*w+x]&255;if(x<box.left()||x>=box.right()||y<box.top()||y>=box.bottom()){sum+=v;count++;}
            else{extreme=dark?Math.min(extreme,v):Math.max(extreme,v);}
        }}
        if(count==0)return null;int background=(int)(sum/count),range=dark?background-extreme:extreme-background;if(range<25)return null;
        int x0=width,y0=height,x1=0,y1=0;
        try{for(int y=t;y<b;y++){ControlVisualRaster.check(cancelled);for(int x=l;x<r;x++){
            int v=gray[y*w+x]&255,delta=dark?background-v:v-background;int ink=Math.max(0,Math.min(255,255*delta/range));int xx=x-l,yy=y-t;
            local[yy*width+xx]=(byte)ink;if(ink>32){x0=Math.min(x0,xx);y0=Math.min(y0,yy);x1=Math.max(x1,xx+1);y1=Math.max(y1,yy+1);}
        }}
        return x1>x0&&y1>y0?ControlVisualGlyphModel.quantized(ControlVisualGlyphModel.features(local,width,x0,y0,x1-x0,y1-y0,cancelled)):null;
        }finally{Arrays.fill(local,(byte)0);}
    }
    private static void retain(List<Icon> icons,Icon next){
        var box=new ControlVisualRaster.Box(next.left,next.top,next.right,next.bottom,0);
        for(int i=0;i<icons.size();i++){Icon prior=icons.get(i);var old=new ControlVisualRaster.Box(prior.left,prior.top,prior.right,prior.bottom,0);
            if(box.overlap(old)*3>=Math.min(box.area(),old.area())*2){
                if(next.distance<prior.distance&&next.margin>=prior.margin*.5)icons.set(i,next);return;
            }
        }icons.add(next);
    }
    static Result inspect(int w,int h,byte[] rgb,List<ControlVisualTextLines.Line> lines,ControlVisualGlyphModel model,BooleanSupplier cancelled)throws InterruptedException{
        if(w<1||h<1||(long)w*h*3!=rgb.length)throw new IllegalArgumentException("visual_icon_extent");
        long free=Runtime.getRuntime().maxMemory()-(Runtime.getRuntime().totalMemory()-Runtime.getRuntime().freeMemory());
        long required=(long)w*h*11+((long)w+h)*16; // gray, integral, mask, frontier, components
        if(required>free/2)return new Result(List.of(),model.calibration,model.revision,0,0,false);
        byte[] gray=ControlVisualRaster.grayscale(w,h,rgb,cancelled),ink=new byte[w*h];int[] integral=null;
        List<Icon> icons=new ArrayList<>();int proposed=0,inspected=0;
        try{
            integral=ControlVisualRaster.integral(w,h,gray,cancelled);
            // Multi-scale contrast windows adapt to a phone screenshot and
            // also support large source illustrations. All candidate boxes
            // remain tied to exact measured sample coordinates.
            int[] radii={Math.max(4,Math.min(w,h)/36),Math.max(7,Math.min(w,h)/15)};
            for(int radius:radii)for(boolean dark:new boolean[]{true,false}){
                ControlVisualRaster.localInk(w,h,gray,integral,ink,radius,dark,cancelled);
                var candidates=proposals(ControlVisualRaster.components(w,h,ink,cancelled),w,h,lines,cancelled);
                proposed+=candidates.size();
                for(var box:candidates){ControlVisualRaster.check(cancelled);inspected++;
                    var features=ControlVisualGlyphModel.quantized(ControlVisualGlyphModel.features(ink,w,box.left(),box.top(),box.width(),box.height(),cancelled));
                    var c=model.recognize(features,cancelled);
                    float[] original=foreground(w,h,gray,box,dark,cancelled);
                    if(original!=null){var direct=model.recognize(original,cancelled);if(direct.admitted()&&(!c.admitted()||direct.distance()<c.distance()))c=direct;}
                    if(c.admitted())retain(icons,new Icon(c.label(),box.left(),box.top(),box.right(),box.bottom(),c.distance(),c.margin(),dark?"dark":"light"));
                }
            }
            icons.sort(Comparator.comparingInt(Icon::top).thenComparingInt(Icon::left));
            return new Result(icons,model.calibration,model.revision,proposed,inspected,true);
        }finally{Arrays.fill(gray,(byte)0);Arrays.fill(ink,(byte)0);if(integral!=null)Arrays.fill(integral,0);}
    }
}
