package com.asterion.control;
import org.json.JSONArray;
import org.json.JSONObject;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.Comparator;
import java.util.List;
import java.util.Locale;
import java.util.function.BooleanSupplier;

/** Raster-local readability evidence. Finds compact, substantially uniform
 * surfaces and text-like foreground row structure within them. It measures
 * actual color separation and geometry, never declares a recognized button,
 * actionable target, DOM property or accessibility conformance. */
final class ControlVisualInterfaceEvidence {
    private ControlVisualInterfaceEvidence(){}
    private record Box(int l,int t,int r,int b){int w(){return r-l;}int h(){return b-t;}long area(){return (long)w()*h();}}
    private record Mark(Box line,Box surface,int foreground,int background,double ratio,int groups,int pixels){}
    private static void check(BooleanSupplier stop)throws InterruptedException{if(stop.getAsBoolean())throw new InterruptedException("visual_interface_feedback_cancelled");}
    static boolean applicable(String objective){
        String q=objective==null?"":objective.toLowerCase(Locale.ROOT);
        return (q.contains("interface")||q.contains("screen")||q.contains("design")||q.contains("layout")||q.contains("app"))&&
            (q.contains("usability")||q.contains("readability")||q.contains("contrast")||q.contains("feedback")||q.contains("review")||q.contains("improve")||q.contains("quality")||q.contains("revision"));
    }
    private static int pixel(byte[] rgb,int i){int p=i*3;return (rgb[p]&255)<<16|(rgb[p+1]&255)<<8|(rgb[p+2]&255);}
    private static int quant(int c){return ((c>>20)&15)<<8|((c>>12)&15)<<4|((c>>4)&15);}
    private static int distance(int a,int b){return Math.max(Math.abs((a>>16&255)-(b>>16&255)),Math.max(Math.abs((a>>8&255)-(b>>8&255)),Math.abs((a&255)-(b&255))));}
    private static double linear(int c){double v=c/255.0;return v<=.04045?v/12.92:Math.pow((v+.055)/1.055,2.4);}
    private static double lum(int c){return .2126*linear(c>>16&255)+.7152*linear(c>>8&255)+.0722*linear(c&255);}
    private static double ratio(int a,int b){double x=lum(a),y=lum(b);return (Math.max(x,y)+.05)/(Math.min(x,y)+.05);}
    private static String hex(int c){return String.format(Locale.ROOT,"#%06X",c);}
    private static int mean(long r,long g,long b,int n){return (int)((r+n/2)/n)<<16|(int)((g+n/2)/n)<<8|(int)((b+n/2)/n);}
    private static int mainColor(byte[] rgb,int w,Box box,BooleanSupplier stop)throws InterruptedException{
        int[] counts=new int[4096];long[] r=new long[4096],g=new long[4096],b=new long[4096];
        for(int y=box.t;y<box.b;y++){check(stop);for(int x=box.l;x<box.r;x++){int color=pixel(rgb,y*w+x),k=quant(color);counts[k]++;r[k]+=color>>16&255;g[k]+=color>>8&255;b[k]+=color&255;}}
        int best=0;for(int k=1;k<counts.length;k++)if(counts[k]>counts[best])best=k;
        if(counts[best]<box.area()*.56)return -1;
        return mean(r[best],g[best],b[best],counts[best]);
    }
    private static List<Box> surfaces(int w,int h,ControlImageMeasurements.Result measurements){
        var boxes=new ArrayList<Box>();
        for(var ob:measurements.observations()){
            if(!"sample_connected_color_region".equals(ob.predicate())||ob.values().size()!=8)continue;
            var v=ob.values();if(!(v.get(1) instanceof Number count))continue;
            int l=((Number)v.get(2)).intValue(),t=((Number)v.get(3)).intValue(),r=((Number)v.get(4)).intValue()+1,b=((Number)v.get(5)).intValue()+1;Box box=new Box(l,t,r,b);
            if(l<0||t<0||r>w||b>h||box.w()<40||box.h()<18||box.h()>Math.max(64,h/3)||box.w()<box.h()*1.25||count.longValue()<box.area()*.60)continue;
            boxes.add(box);
        }
        boxes.sort(Comparator.comparingLong(Box::area));return boxes.subList(0,Math.min(96,boxes.size()));
    }
    private static List<Mark> marks(byte[] rgb,int w,Box surface,int bg,BooleanSupplier stop)throws InterruptedException{
        var result=new ArrayList<Mark>();int margin=Math.max(2,Math.min(surface.w(),surface.h())/12);
        Box b=new Box(surface.l+margin,surface.t+margin,surface.r-margin,surface.b-margin);if(b.w()<10||b.h()<8)return result;
        int start=-1;
        for(int y=b.t;y<=b.b;y++){
            check(stop);int ink=0;
            if(y<b.b)for(int x=b.l;x<b.r;x++)if(distance(pixel(rgb,y*w+x),bg)>=18)ink++;
            boolean active=ink>=3&&ink<b.w()*.78;
            if(active&&start<0)start=y;
            if(!active&&start>=0){
                int end=y;int hh=end-start;
                if(hh>=5&&hh<=Math.max(10,surface.h()*0.7)){
                    int left=b.r,right=b.l,total=0;boolean[] columns=new boolean[b.w()];int[] histogram=new int[4096];long[] rr=new long[4096],gg=new long[4096],bb=new long[4096];
                    for(int yy=start;yy<end;yy++)for(int x=b.l;x<b.r;x++){
                        int c=pixel(rgb,yy*w+x);if(distance(c,bg)<18)continue;left=Math.min(left,x);right=Math.max(right,x+1);columns[x-b.l]=true;total++;
                        int k=quant(c);histogram[k]++;rr[k]+=c>>16&255;gg[k]+=c>>8&255;bb[k]+=c&255;
                    }
                    int groups=0;boolean prev=false;for(boolean inked:columns){if(inked&&!prev)groups++;prev=inked;}
                    if(right-left>=hh*1.35&&right-left<=b.w()*.94&&groups>=3&&total>=12&&total<(long)(right-left)*hh*.72){
                        int best=0;for(int k=1;k<histogram.length;k++)if(histogram[k]>histogram[best])best=k;
                        if(histogram[best]>=Math.max(5,total*.18)){int fg=mean(rr[best],gg[best],bb[best],histogram[best]);result.add(new Mark(new Box(left,start,right,end),surface,fg,bg,ratio(fg,bg),groups,total));}
                    }
                }
                start=-1;
            }
        }
        return result;
    }
    private static double overlap(Box a,Box b){long n=(long)Math.max(0,Math.min(a.r,b.r)-Math.max(a.l,b.l))*Math.max(0,Math.min(a.b,b.b)-Math.max(a.t,b.t));return n/(double)Math.max(1,Math.min(a.area(),b.area()));}
    /** Appends only actual source-local measurements, exact sample identity
     * is the original reviewed image root already authenticated by native. */
    static void append(JSONObject source,int w,int h,byte[] rgb,ControlImageMeasurements.Result measurements,BooleanSupplier stop)throws Exception{
        if(w<1||h<1||(long)w*h*3!=rgb.length)throw new IllegalArgumentException("visual_interface_sample");
        String root=source.getString("sourceRoot");if(!root.startsWith("reviewed-image:"))throw new SecurityException("exact_reviewed_image_required");
        var selected=new ArrayList<Mark>();List<Box> surfaces=surfaces(w,h,measurements);
        for(Box surface:surfaces){check(stop);int background=mainColor(rgb,w,surface,stop);if(background<0)continue;
            for(Mark m:marks(rgb,w,surface,background,stop))if(selected.stream().noneMatch(prior->overlap(prior.line,m.line)>.65))selected.add(m);
        }
        JSONArray facts=source.getJSONArray("facts");int i=0;
        for(Mark m:selected){if(i>=100)break;String entity=root+":interface-raster-line:"+(++i);
            JSONArray args=new JSONArray().put(root).put(entity).put(m.line.l).put(m.line.t).put(m.line.r).put(m.line.b)
                .put(m.surface.l).put(m.surface.t).put(m.surface.r).put(m.surface.b).put(hex(m.foreground)).put(hex(m.background)).put(m.ratio).put(m.groups).put(m.pixels);
            facts.put(new JSONObject().put("id",entity).put("atom",new JSONObject().put("predicate","image_interface_local_readability_measurement").put("arguments",args).put("negative",false)).put("epistemic","observed").put("sources",new JSONArray().put(root)));
        }
        facts.put(new JSONObject().put("id",root+":interface-raster-audit-scope").put("atom",new JSONObject().put("predicate","image_interface_raster_audit_scope")
            .put("arguments",new JSONArray().put(root).put(w).put(h).put(surfaces.size()).put(i).put(false)).put("negative",false)).put("epistemic","observed").put("sources",new JSONArray().put(root)));
    }
}
