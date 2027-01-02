package com.asterion.control;

import java.nio.charset.StandardCharsets;
import java.util.List;
import java.util.Locale;
import java.util.HashSet;

/** Static, editable scientific SVG from actual paired measurements and
 * predictions. No fitted curve, jitter, interpolated data or external assets. */
final class ControlScienceScatterPlot {
    record Point(String sourceRoot,String input,double measured,double predicted,double residual,double sigma){}
    record Provenance(String project,String objective,String resultDigest,String constructionRoot,String constructionRevision,
        String constructionSha,String blindRoot,String blindRevision,String blindSha,String capsuleSha,String skillDigest,
        String responseUnit,String predictorUnits,double mae,double rmse){}
    private ControlScienceScatterPlot(){}
    private static String xml(String value){
        if(value==null)throw new IllegalArgumentException("Required source text");
        StringBuilder safe=new StringBuilder();
        value.codePoints().forEach(cp->{
            if(cp==9||cp==10||cp==13||cp>=32&&cp<=0xD7FF||cp>=0xE000&&cp<=0xFFFD||cp>=0x10000&&cp<=0x10FFFF){
                switch(cp){case '&'->safe.append("&amp;");case '<'->safe.append("&lt;");case '>'->safe.append("&gt;");case '"'->safe.append("&quot;");case '\''->safe.append("&apos;");default->safe.appendCodePoint(cp);}
            }else throw new IllegalArgumentException("Source text is not representable in XML");
        });
        return safe.toString();
    }
    private static String exact(double v){if(!Double.isFinite(v))throw new IllegalArgumentException("Nonfinite measurement");return Double.toString(v);}
    private static String label(double v){return v==0?"0":String.format(Locale.ROOT,"%.4g",v);}
    private static String xy(double v){if(!Double.isFinite(v))throw new IllegalArgumentException("Nonfinite plot coordinate");return String.format(Locale.ROOT,"%.3f",v);}
    private record Range(double lo,double hi){
        double at(double v){
            if(lo==hi)return .5;
            double scale=Math.max(Math.abs(lo),Math.abs(hi));
            double a=lo/scale,b=hi/scale,d=b-a;
            if(d==0)return (v-lo)/(hi-lo); // adjacent large values can round to the same scaled value
            return Math.max(0,Math.min(1,(v/scale-a)/d));
        }
        double tick(double t){return t==0?lo:t==1?hi:lo*(1-t)+hi*t;}
    }
    private static void text(StringBuilder out,double x,double y,String content,String extra){
        out.append("<text x=\"").append(xy(x)).append("\" y=\"").append(xy(y)).append("\" ").append(extra).append(">").append(xml(content)).append("</text>\n");
    }
    private static void line(StringBuilder out,double x,double y,double x2,double y2,String stroke){
        out.append("<line x1=\"").append(xy(x)).append("\" y1=\"").append(xy(y)).append("\" x2=\"").append(xy(x2)).append("\" y2=\"").append(xy(y2)).append("\" ").append(stroke).append("/>\n");
    }
    private static void grid(StringBuilder out,Range x,Range y,double left,double top,double width,double height){
        out.append("<rect x=\"").append(xy(left)).append("\" y=\"").append(xy(top)).append("\" width=\"").append(xy(width)).append("\" height=\"").append(xy(height)).append("\" fill=\"#f7fafc\" stroke=\"#475569\"/>\n");
        for(int i=0;i<5;i++){
            double fraction=i*.25;
            if(x.lo!=x.hi||i==2){
                double px=left+width*fraction;line(out,px,top,px,top+height,"stroke=\"#dbe3eb\"");
                text(out,px,top+height+23,label(x.tick(fraction)),"font-size=\"11\" text-anchor=\"middle\"");
            }
            if(y.lo!=y.hi||i==2){
                double py=top+height*(1-fraction);line(out,left,py,left+width,py,"stroke=\"#dbe3eb\"");
                text(out,left-8,py+4,label(y.tick(fraction)),"font-size=\"11\" text-anchor=\"end\"");
            }
        }
    }
    private static void point(StringBuilder out,String id,Point point,double x,double y,String fill){
        out.append("<circle id=\"").append(id).append("\" cx=\"").append(xy(x)).append("\" cy=\"").append(xy(y))
            .append("\" r=\"4\" fill=\"").append(fill).append("\" fill-opacity=\"0.7\" stroke=\"#17324d\" stroke-width=\"0.6\"><title>")
            .append(xml("Original measurement: "+point.sourceRoot+"\nActual input: "+point.input+"\nObserved: "+exact(point.measured)+
                "\nPredicted: "+exact(point.predicted)+"\nPrediction minus observation: "+exact(point.residual)+"\nMeasurement standard deviation used by assessment: "+exact(point.sigma)))
            .append("</title></circle>\n");
    }
    static String render(Provenance p,List<Point> rows)throws Exception{
        if(rows==null||rows.isEmpty()||rows.size()>4096||!Double.isFinite(p.mae)||!Double.isFinite(p.rmse)||p.mae<0||p.rmse<0)
            throw new IllegalArgumentException("Actual completed measurement rows required");
        double min=Double.POSITIVE_INFINITY,max=Double.NEGATIVE_INFINITY,resLo=0,resHi=0,abs=0,squares=0;
        HashSet<String> ids=new HashSet<>();
        for(Point row:rows){
            if(Thread.currentThread().isInterrupted())throw new InterruptedException("Plot cancelled");
            if(row.sourceRoot==null||row.sourceRoot.isBlank()||!ids.add(row.sourceRoot)||!Double.isFinite(row.measured)||
                !Double.isFinite(row.predicted)||!Double.isFinite(row.residual)||!Double.isFinite(row.sigma)||row.sigma<=0||
                row.predicted-row.measured!=row.residual)throw new IllegalArgumentException("Invalid actual measured/predicted row");
            min=Math.min(min,Math.min(row.measured,row.predicted));max=Math.max(max,Math.max(row.measured,row.predicted));
            resLo=Math.min(resLo,row.residual);resHi=Math.max(resHi,row.residual);abs+=Math.abs(row.residual);squares+=row.residual*row.residual;
        }
        if(!close(abs/rows.size(),p.mae)||!close(Math.sqrt(squares/rows.size()),p.rmse))throw new IllegalArgumentException("Recorded blind errors differ");
        Range both=new Range(min,max),residual=new Range(resLo,resHi);
        StringBuilder out=new StringBuilder(8192);
        out.append("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"1200\" height=\"720\" viewBox=\"0 0 1200 720\" font-family=\"sans-serif\" fill=\"#182c43\">\n")
            .append("<title>Frozen blind measurement assessment</title>\n<desc>Actual owner-provided observations and native frozen predictions. Overlapping points preserve distinct IDs without jitter. No independent instrument, causal, truth or acceptability qualification.</desc>\n<metadata>")
            .append(xml("Project: "+p.project+"\nObjective: "+p.objective+"\nExact Work result digest: "+p.resultDigest+"\nFrozen capsule SHA-256: "+p.capsuleSha+"\nSkill digest: "+p.skillDigest+
                "\nConstruction original: "+p.constructionRoot+"\nConstruction revision: "+p.constructionRevision+"\nConstruction SHA-256: "+p.constructionSha+
                "\nBlind original: "+p.blindRoot+"\nBlind revision: "+p.blindRevision+"\nBlind SHA-256: "+p.blindSha+
                "\nExact response-unit evidence: "+p.responseUnit+"\nExact predictor-unit evidence: "+p.predictorUnits+
                "\nNative response units plotted; no additional conversion.\nMAE: "+exact(p.mae)+"\nRMSE: "+exact(p.rmse))).append("</metadata>\n")
            .append("<rect width=\"1200\" height=\"720\" fill=\"#ffffff\"/>\n");
        text(out,40,44,"Frozen blind measurement assessment","font-size=\"26\" font-weight=\"bold\"");
        text(out,40,76,rows.size()+" completed native predictions | MAE "+label(p.mae)+" | RMSE "+label(p.rmse)+" (native response units)","font-size=\"15\"");
        text(out,100,115,"Predicted vs original observation","font-size=\"18\" font-weight=\"bold\"");
        text(out,700,115,"Residual vs original observation","font-size=\"18\" font-weight=\"bold\"");
        final double l=100,r=700,t=150,w=440,h=350;
        grid(out,both,both,l,t,w,h);grid(out,both,residual,r,t,w,h);
        if(both.lo!=both.hi)line(out,l,t+h,l+w,t,"stroke=\"#15803d\" stroke-width=\"1.5\" stroke-dasharray=\"7 6\"");
        double zero=t+h*(1-residual.at(0));line(out,r,zero,r+w,zero,"stroke=\"#15803d\" stroke-width=\"1.5\" stroke-dasharray=\"7 6\"");
        for(int i=0;i<rows.size();i++){
            if(Thread.currentThread().isInterrupted())throw new InterruptedException("Plot cancelled");
            Point row=rows.get(i);double x=w*both.at(row.measured);
            point(out,"prediction-"+(i+1),row,l+x,t+h*(1-both.at(row.predicted)),"#2563eb");
            point(out,"residual-"+(i+1),row,r+x,t+h*(1-residual.at(row.residual)),"#c2410c");
            if(out.length()>4*1024*1024)throw new IllegalArgumentException("Plot exceeds local artifact capacity");
        }
        text(out,l+w/2,555,"Original observation (native units)","font-size=\"13\" text-anchor=\"middle\"");
        text(out,r+w/2,555,"Original observation (native units)","font-size=\"13\" text-anchor=\"middle\"");
        text(out,l-48,t+h/2,"Native prediction","font-size=\"13\" text-anchor=\"middle\" transform=\"rotate(-90 "+(l-48)+" "+(t+h/2)+")\"");
        text(out,r-48,t+h/2,"Prediction minus observation","font-size=\"13\" text-anchor=\"middle\" transform=\"rotate(-90 "+(r-48)+" "+(t+h/2)+")\"");
        text(out,40,590,"Dashed lines: equality (left, if values vary); zero residual (right). Points may overlap; each retains its original ID.","font-size=\"13\"");
        text(out,40,618,"Blind original SHA-256: "+p.blindSha,"font-size=\"12\" font-family=\"monospace\"");
        text(out,40,642,"Exact Work result digest: "+p.resultDigest,"font-size=\"12\" font-family=\"monospace\"");
        text(out,40,670,"Owner-provided measurements; no independent source truth, error acceptability or skill activation established.","font-size=\"13\"");
        out.append("</svg>\n");String svg=out.toString();
        if(svg.getBytes(StandardCharsets.UTF_8).length>4*1024*1024)throw new IllegalArgumentException("Plot exceeds local artifact capacity");
        return svg;
    }
    private static boolean close(double actual,double recorded){return Double.isFinite(actual)&&Math.abs(actual-recorded)<=Math.max(Math.ulp(recorded)*32,Math.abs(recorded)*1e-12);}
}
