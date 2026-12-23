package com.asterion.control;

import java.util.ArrayList;
import java.util.Arrays;
import java.util.HashMap;
import java.util.List;
import java.util.Map;
import java.util.function.BooleanSupplier;

/** Local supervised glyph recognition. Class labels and features originate
 * from labeled raster examples; source-independent holdout examples set
 * admission per label. No private pixels are retained in a learned model. */
final class ControlVisualGlyphModel {
    static final int GRID=16;
    static final int FEATURES=GRID*GRID+2;
    record Sample(String label,float[] feature,String source) {
        Sample{if(label==null||label.isBlank()||feature==null||feature.length!=FEATURES||source==null||source.isBlank())throw new IllegalArgumentException("invalid_visual_example");feature=feature.clone();}
    }
    record Candidate(String label,double distance,double margin,boolean admitted){}
    private record Limits(double maxDistance,double minMargin,int correct,int total){}
    record Calibration(int classes,int fit,int calibrationExamples,int evaluationExamples,int evaluationAccepted,int evaluationCorrect,int evaluationWrong){}
    private final List<Sample> fit;
    private final Map<String,Limits> limits;
    final Calibration calibration;final String revision;
    private ControlVisualGlyphModel(List<Sample> fit,Map<String,Limits> limits,Calibration calibration){this.fit=List.copyOf(fit);this.limits=Map.copyOf(limits);this.calibration=calibration;this.revision=modelRevision(this.fit,this.limits,calibration);}
    private static void check(BooleanSupplier cancelled)throws InterruptedException{if(cancelled.getAsBoolean())throw new InterruptedException("visual_recognition_cancelled");}
    /** Area-resampled normalized foreground shape; dimensions are independent
     * from the image resolution. Two continuous geometry dimensions prevent
     * reducing a tall narrow glyph to the same shape as a wide glyph. */
    static float[] features(byte[] ink,int stride,int x,int y,int w,int h,BooleanSupplier cancelled)throws InterruptedException{
        if(stride<=0||x<0||y<0||w<1||h<1||x+w>stride||(long)(y+h)*stride>ink.length)throw new IllegalArgumentException("visual_feature_extent");
        float[] f=new float[FEATURES];
        for(int gy=0;gy<GRID;gy++){check(cancelled);double y0=y+(double)gy*h/GRID,y1=y+(double)(gy+1)*h/GRID;
            for(int gx=0;gx<GRID;gx++){double x0=x+(double)gx*w/GRID,x1=x+(double)(gx+1)*w/GRID,total=0;
                for(int yy=(int)Math.floor(y0);yy<Math.ceil(y1);yy++)for(int xx=(int)Math.floor(x0);xx<Math.ceil(x1);xx++){
                    double weight=Math.max(0,Math.min(x1,xx+1)-Math.max(x0,xx))*Math.max(0,Math.min(y1,yy+1)-Math.max(y0,yy));total+=weight*(ink[yy*stride+xx]&255)/255d;}
                f[gy*GRID+gx]=(float)(total/((x1-x0)*(y1-y0)));
            }
        }
        // Preserve the contour at a normalized scale while reducing
        // dependence on a one-pixel rasterization phase. Fit and inference
        // always use this same learned-feature representation.
        float[] smooth=f.clone();for(int y0=0;y0<GRID;y0++)for(int x0=0;x0<GRID;x0++){
            double total=f[y0*GRID+x0]*4,weights=4;
            if(x0>0){total+=f[y0*GRID+x0-1];weights++;}if(x0+1<GRID){total+=f[y0*GRID+x0+1];weights++;}
            if(y0>0){total+=f[(y0-1)*GRID+x0];weights++;}if(y0+1<GRID){total+=f[(y0+1)*GRID+x0];weights++;}
            smooth[y0*GRID+x0]=(float)(total/weights);
        }
        smooth[GRID*GRID]=(float)Math.tanh(Math.log((double)w/h));float sum=0;for(int i=0;i<GRID*GRID;i++)sum+=f[i];smooth[GRID*GRID+1]=sum/(GRID*GRID);
        return smooth;
    }
    private static String identity(Sample row){
        try{var md=java.security.MessageDigest.getInstance("SHA-256");md.update(row.label.getBytes(java.nio.charset.StandardCharsets.UTF_8));var buffer=java.nio.ByteBuffer.allocate(row.feature.length*4);for(float v:row.feature)buffer.putFloat(v);byte[] bytes=md.digest(buffer.array());StringBuilder hex=new StringBuilder(64);for(byte b:bytes)hex.append(Character.forDigit((b>>>4)&15,16)).append(Character.forDigit(b&15,16));return hex.toString();}
        catch(java.security.NoSuchAlgorithmException impossible){throw new IllegalStateException(impossible);}
    }
    private static String modelRevision(List<Sample> samples,Map<String,Limits> limits,Calibration calibration){
        try{var md=java.security.MessageDigest.getInstance("SHA-256");md.update("control-local-supervised-glyph/1".getBytes(java.nio.charset.StandardCharsets.UTF_8));for(Sample row:samples){md.update(identity(row).getBytes(java.nio.charset.StandardCharsets.UTF_8));md.update(row.source.getBytes(java.nio.charset.StandardCharsets.UTF_8));md.update((byte)0);}
            for(var entry:new java.util.TreeMap<>(limits).entrySet()){md.update(entry.getKey().getBytes(java.nio.charset.StandardCharsets.UTF_8));md.update(entry.getValue().toString().getBytes(java.nio.charset.StandardCharsets.UTF_8));md.update((byte)0);}
            md.update(calibration.toString().getBytes(java.nio.charset.StandardCharsets.UTF_8));StringBuilder hex=new StringBuilder(64);for(byte b:md.digest())hex.append(Character.forDigit((b>>>4)&15,16)).append(Character.forDigit(b&15,16));return hex.toString();}
        catch(java.security.NoSuchAlgorithmException impossible){throw new IllegalStateException(impossible);}
    }
    private static double geometryDistance(float[] a,float[] b){double aspect=a[GRID*GRID]-b[GRID*GRID],density=a[GRID*GRID+1]-b[GRID*GRID+1];return .15*aspect*aspect+.1*density*density;}
    private static double distance(float[] a,float[] b,double lower,double limit){double sum=0;for(int i=0;i<GRID*GRID;i++){double d=a[i]-b[i];sum+=d*d;if(lower+sum/(GRID*GRID)>limit)return Double.POSITIVE_INFINITY;}return lower+sum/(GRID*GRID);}
    private static Candidate nearest(List<Sample> fit,float[] query,BooleanSupplier cancelled)throws InterruptedException{
        String first=null,second=null;double best=Double.POSITIVE_INFINITY,next=Double.POSITIVE_INFINITY;
        int checked=0;for(Sample row:fit){if((checked++&31)==0)check(cancelled);double lower=geometryDistance(row.feature,query),limit=row.label.equals(first)?best:next;if(lower>limit)continue;double d=distance(row.feature,query,lower,limit);
            if(row.label.equals(first)){best=Math.min(best,d);continue;}
            if(d<best){second=first;next=best;first=row.label;best=d;}
            else if(row.label.equals(second))next=Math.min(next,d);
            else if(d<next){second=row.label;next=d;}
        }
        return new Candidate(first==null?"":first,best,next-best,false);
    }
    static ControlVisualGlyphModel learn(List<Sample> fit,List<Sample> held,List<Sample> evaluation,BooleanSupplier cancelled)throws InterruptedException{
        if(fit.isEmpty()||held.isEmpty()||evaluation.isEmpty())throw new IllegalArgumentException("missing_visual_examples");
        var fitSources=new java.util.HashSet<String>();for(Sample s:fit){check(cancelled);fitSources.add(s.source);}
        var heldSources=new java.util.HashSet<String>();
        for(Sample s:held){if(fitSources.contains(s.source))throw new IllegalArgumentException("visual_holdout_source_overlap");heldSources.add(s.source);}
        for(Sample s:evaluation)if(fitSources.contains(s.source)||heldSources.contains(s.source))throw new IllegalArgumentException("visual_evaluation_source_overlap");
        // Identical fallback font rasters cannot serve as separate observations.
        var fitFeatures=new java.util.HashSet<String>();for(Sample row:fit)fitFeatures.add(identity(row));
        var selectionFeatures=new java.util.HashSet<String>();
        var byLabel=new HashMap<String,List<Candidate>>();var count=new HashMap<String,Integer>();int selectionCount=0;
        for(Sample row:held){check(cancelled);String identity=identity(row);if(fitFeatures.contains(identity)||!selectionFeatures.add(identity))continue;selectionCount++;count.merge(row.label,1,Integer::sum);Candidate c=nearest(fit,row.feature,cancelled);if(row.label.equals(c.label)&&Double.isFinite(c.margin)&&c.margin>0){byLabel.computeIfAbsent(row.label,k->new ArrayList<>()).add(c);}}
        var limits=new HashMap<String,Limits>();
        for(var e:byLabel.entrySet()){check(cancelled);List<Candidate> rows=e.getValue();double max=rows.stream().mapToDouble(Candidate::distance).max().orElse(0),min=rows.stream().mapToDouble(Candidate::margin).min().orElse(Double.POSITIVE_INFINITY);
            // Do not use correct-only thresholds to claim held accuracy;
            // independently count admitted *wrong* labels below as well.
            limits.put(e.getKey(),new Limits(max,min,rows.size(),count.get(e.getKey())));
        }
        int checked=0,accepted=0,correct=0,wrong=0;var seen=new java.util.HashSet<String>();
        for(Sample row:evaluation){check(cancelled);String identity=identity(row);if(fitFeatures.contains(identity)||selectionFeatures.contains(identity)||!seen.add(identity))continue;checked++;Candidate c=nearest(fit,row.feature,cancelled);Limits l=limits.get(c.label);if(l!=null&&c.distance<=l.maxDistance&&c.margin>=l.minMargin){accepted++;if(row.label.equals(c.label))correct++;else wrong++;}}
        return new ControlVisualGlyphModel(fit,limits,new Calibration(limits.size(),fit.size(),selectionCount,checked,accepted,correct,wrong));
    }
    Candidate recognize(float[] feature,BooleanSupplier cancelled)throws InterruptedException{
        if(feature.length!=FEATURES)throw new IllegalArgumentException("visual_feature_shape");Candidate c=nearest(fit,feature,cancelled);Limits l=limits.get(c.label);
        return new Candidate(c.label,c.distance,c.margin,l!=null&&c.distance<=l.maxDistance&&c.margin>=l.minMargin);
    }
}
