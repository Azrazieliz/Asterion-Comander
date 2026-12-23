package com.asterion.control;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.Comparator;
import java.util.HashSet;
import java.util.List;
import java.util.function.BooleanSupplier;

/** Recover geometry under a learned chart-category hypothesis. Measured
 * coordinates are preserved separately from inferred chart meaning: there
 * is no assumption of a zero baseline, linear axis or numeric scale. */
final class ControlVisualChartAnalysis {
    record Mark(int first,int left,int top,int right,int bottom,int pixels){
        int width(){return right-left;} int height(){return bottom-top;} long area(){return (long)width()*height();}
    }
    record Trace(int left,int right,double sampleY,int pixels){}
    record Chart(int panelIndex,String proposedKind,List<Mark> marks,List<Trace> trace,String relativeGeometry){
        Chart{marks=List.copyOf(marks);trace=List.copyOf(trace);}
    }
    private static boolean contains(ControlVisualLayoutModel.Box p,Mark b){return b.left>=p.left()&&b.top>=p.top()&&b.right<=p.right()&&b.bottom<=p.bottom();}
    private static List<Mark> measured(ControlImageMeasurements.Result image){
        var rows=new ArrayList<Mark>();for(var obs:image.observations()){
            if(!"sample_connected_color_region".equals(obs.predicate())||obs.values().size()!=8)continue;
            var v=obs.values();if(v.get(0) instanceof Integer first&&v.get(1) instanceof Integer count&&v.get(2) instanceof Integer l&&v.get(3) instanceof Integer t&&v.get(4) instanceof Integer r&&v.get(5) instanceof Integer b&&count>0&&r>=l&&b>=t)
                rows.add(new Mark(first,l,t,r+1,b+1,count));
        }return rows;
    }
    private static String geometry(List<Double> values){
        if(values.size()<3)return "insufficient";
        boolean ascending=true,descending=true,changed=false;
        for(int i=1;i<values.size();i++){double d=values.get(i)-values.get(i-1);if(d>1.5){descending=false;changed=true;}else if(d< -1.5){ascending=false;changed=true;}}
        return !changed?"approximately_level":ascending?"increasing_visible_height":descending?"decreasing_visible_height":"mixed_visible_heights";
    }
    private static Chart bars(int panel,ControlVisualLayoutModel.Box bounds,List<Mark> all,BooleanSupplier cancelled)throws InterruptedException{
        var candidates=new ArrayList<Mark>();
        for(Mark b:all)if(contains(bounds,b)&&b.width()>=4&&b.height()>=4&&b.width()<=bounds.width()/3&&b.height()<bounds.height()&&b.pixels*10L>=b.area()*7)candidates.add(b);
        List<Mark> best=List.of();var identities=new HashSet<String>();int tolerance=Math.max(2,bounds.height()/35);
        for(Mark baseline:candidates){ControlVisualRaster.check(cancelled);
            var group=new ArrayList<Mark>();
            for(Mark m:candidates)if(Math.abs(m.bottom-baseline.bottom)<=tolerance&&Math.max(m.width(),baseline.width())<=Math.min(m.width(),baseline.width())*2)group.add(m);
            group.sort(Comparator.comparingInt(Mark::left));var disjoint=new ArrayList<Mark>();
            for(Mark m:group){if(disjoint.isEmpty()||disjoint.get(disjoint.size()-1).right<=m.left)disjoint.add(m);}
            if(disjoint.size()<3||disjoint.get(disjoint.size()-1).right-disjoint.get(0).left<bounds.width()/3)continue;
            // Do not call a row of equally tall table cells a chart series
            // under the category hypothesis unless some heights actually vary.
            if(disjoint.stream().mapToInt(Mark::height).max().orElse(0)-disjoint.stream().mapToInt(Mark::height).min().orElse(0)<=tolerance)continue;
            String id=disjoint.stream().map(m->Integer.toString(m.first)).collect(java.util.stream.Collectors.joining(","));
            if(disjoint.size()>best.size()){best=List.copyOf(disjoint);identities.clear();identities.add(id);}
            else if(disjoint.size()==best.size())identities.add(id);
        }
        if(best.isEmpty()||identities.size()!=1)return null;
        return new Chart(panel,"vertical_bar_series",best,List.of(),geometry(best.stream().map(m->(double)m.height()).toList()));
    }
    private static int bin(byte[] rgb,int index){int p=index*3;return (((rgb[p]&255)>>4)<<8)|(((rgb[p+1]&255)>>4)<<4)|((rgb[p+2]&255)>>4);}
    /** Group exact original sampled color bins inside the recognized chart,
     * including strokes separated by antialiasing. A shared color alone is
     * not a series: reject background, axis/grid concentration and colors
     * occupying multiple vertically separated values at a typical column. */
    private static Chart line(int panel,ControlVisualLayoutModel.Box p,List<Mark> all,int w,int h,byte[] rgb,BooleanSupplier cancelled)throws InterruptedException{
        int[] count=new int[4096],minX=new int[4096],minY=new int[4096],maxX=new int[4096],maxY=new int[4096],first=new int[4096];
        Arrays.fill(minX,w);Arrays.fill(minY,h);Arrays.fill(maxX,-1);Arrays.fill(maxY,-1);Arrays.fill(first,-1);
        for(int y=p.top();y<p.bottom();y++){ControlVisualRaster.check(cancelled);
            for(int x=p.left();x<p.right();x++){int i=y*w+x,color=bin(rgb,i);if(first[color]<0)first[color]=i;count[color]++;minX[color]=Math.min(minX[color],x);maxX[color]=Math.max(maxX[color],x);minY[color]=Math.min(minY[color],y);maxY[color]=Math.max(maxY[color],y);}
        }
        var found=new ArrayList<Chart>();
        for(int c=0;c<count.length;c++){ControlVisualRaster.check(cancelled);int sw=maxX[c]-minX[c]+1,sh=maxY[c]-minY[c]+1;
            if(count[c]<30||sw*5<p.width()*3||sh*7<p.height()||count[c]*4L>(long)sw*sh)continue;
            int[] rowCounts=new int[sh],colMin=new int[sw],colMax=new int[sw],sections=new int[5];long[] sumY=new long[5];
            Arrays.fill(colMin,h);Arrays.fill(colMax,-1);
            for(int y=minY[c];y<=maxY[c];y++){ControlVisualRaster.check(cancelled);for(int x=minX[c];x<=maxX[c];x++){
                if(bin(rgb,y*w+x)!=c)continue;int xx=x-minX[c],section=Math.min(4,xx*5/sw);rowCounts[y-minY[c]]++;colMin[xx]=Math.min(colMin[xx],y);colMax[xx]=Math.max(colMax[xx],y);sections[section]++;sumY[section]+=y;
            }}
            int maxRow=Arrays.stream(rowCounts).max().orElse(0),occupied=0;long dispersion=0;
            for(int i=0;i<sw;i++)if(colMax[i]>=0){occupied++;dispersion+=colMax[i]-colMin[i];}
            // An axis or horizontal grid color usually has concentrated
            // rows and a repeated vertical extent across many columns.
            // A flat series indistinguishable from such a grid is unresolved.
            if(maxRow*5L>count[c]||occupied*5<sw*3||dispersion*6L>(long)occupied*p.height())continue;
            var trace=new ArrayList<Trace>();for(int i=0;i<5;i++){if(sections[i]==0){trace.clear();break;}trace.add(new Trace(minX[c]+i*sw/5,minX[c]+(i+1)*sw/5,(double)sumY[i]/sections[i],sections[i]));}
            if(trace.size()==5)found.add(new Chart(panel,"visible_color_series_trace",List.of(new Mark(first[c],minX[c],minY[c],maxX[c]+1,maxY[c]+1,count[c])),trace,geometry(trace.stream().map(t->-t.sampleY).toList())));
        }
        // Multiple plausible series are retained as separate geometry
        // candidates rather than incorrectly merging their trajectories.
        // This bounded first interpretation only admits a unique series.
        return found.size()==1?found.get(0):null;
    }
    static List<Chart> inspect(int w,int h,byte[] rgb,ControlImageMeasurements.Result image,List<ControlVisualLayoutModel.Candidate> panels,BooleanSupplier cancelled)throws InterruptedException{
        var rows=measured(image);var out=new ArrayList<Chart>();int i=0;for(var panel:panels){i++;ControlVisualRaster.check(cancelled);
            Chart candidate=switch(panel.label()){case "bar_chart"->bars(i,panel.bounds(),rows,cancelled);case "line_chart"->line(i,panel.bounds(),rows,w,h,rgb,cancelled);default->null;};
            if(candidate!=null)out.add(candidate);
        }return List.copyOf(out);
    }
}
