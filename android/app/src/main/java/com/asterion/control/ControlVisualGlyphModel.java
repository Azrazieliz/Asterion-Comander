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
    private final float[] inputMetric;
    final Calibration calibration;final String revision;
    private ControlVisualGlyphModel(List<Sample> fit,Map<String,Limits> limits,Calibration calibration){this(fit,limits,calibration,null);}
    private ControlVisualGlyphModel(List<Sample> fit,Map<String,Limits> limits,Calibration calibration,float[] inputMetric){
        this.fit=List.copyOf(fit);this.limits=Map.copyOf(limits);this.calibration=calibration;this.inputMetric=inputMetric==null?null:inputMetric.clone();
        String base=modelRevision(this.fit,this.limits,calibration);this.revision=this.inputMetric==null?base:metricRevision(base,this.inputMetric);
    }
    static ControlVisualGlyphModel withInputMetric(ControlVisualGlyphModel transformed,float[] factors){
        if(transformed.inputMetric!=null||factors.length!=FEATURES)throw new IllegalArgumentException("visual_metric_shape");
        for(float x:factors)if(!Float.isFinite(x)||x<=0||x>4)throw new IllegalArgumentException("visual_metric_factor");
        return new ControlVisualGlyphModel(transformed.fit,transformed.limits,transformed.calibration,factors);
    }
    static float[] transform(float[] feature,float[] factors){float[] result=feature.clone();for(int i=0;i<result.length;i++)result[i]*=factors[i];return result;}
    private static String metricRevision(String base,float[] factors){
        try{var md=java.security.MessageDigest.getInstance("SHA-256");md.update("control-local-supervised-glyph/3-metric".getBytes(java.nio.charset.StandardCharsets.UTF_8));md.update(base.getBytes(java.nio.charset.StandardCharsets.UTF_8));var b=java.nio.ByteBuffer.allocate(factors.length*4);for(float x:factors)b.putFloat(x);byte[] bytes=md.digest(b.array());StringBuilder hex=new StringBuilder(64);for(byte v:bytes)hex.append(Character.forDigit((v>>>4)&15,16)).append(Character.forDigit(v&15,16));return hex.toString();}
        catch(java.security.NoSuchAlgorithmException impossible){throw new IllegalStateException(impossible);}
    }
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
    /** Portable owner-trained raster classifier. The same matcher and
     * independent evidence thresholds are used by training and phone serving. */
    static float[] quantized(float[] features){
        float[] out=features.clone();for(int i=0;i<out.length;i++)out[i]=Math.round(out[i]*127f)/127f;return out;
    }
    void write(java.io.DataOutputStream out)throws java.io.IOException{
        write(out,false);
    }
    void write(java.io.DataOutputStream out,boolean quantize)throws java.io.IOException{
        if(inputMetric!=null&&quantize)throw new java.io.IOException("learned_metric_quantization_not_qualified");
        out.writeUTF(inputMetric!=null?"control-local-supervised-glyph/3-metric":quantize?"control-local-supervised-glyph/2-int8":"control-local-supervised-glyph/1");out.writeUTF(revision);
        if(inputMetric!=null){out.writeInt(inputMetric.length);for(float x:inputMetric)out.writeFloat(x);}
        out.writeInt(fit.size());
        for(Sample row:fit){out.writeUTF(row.label);out.writeUTF(row.source);for(float v:row.feature){if(quantize){int n=Math.round(v*127f);if(v!=n/127f)throw new java.io.IOException("untrained_visual_quantization");out.writeByte(n);}else out.writeFloat(v);}}
        out.writeInt(limits.size());for(var entry:new java.util.TreeMap<>(limits).entrySet()){
            Limits row=entry.getValue();out.writeUTF(entry.getKey());out.writeDouble(row.maxDistance);out.writeDouble(row.minMargin);out.writeInt(row.correct);out.writeInt(row.total);
        }
        out.writeInt(calibration.classes);out.writeInt(calibration.fit);out.writeInt(calibration.calibrationExamples);out.writeInt(calibration.evaluationExamples);
        out.writeInt(calibration.evaluationAccepted);out.writeInt(calibration.evaluationCorrect);out.writeInt(calibration.evaluationWrong);
    }
    static ControlVisualGlyphModel read(java.io.DataInputStream in,long memory,BooleanSupplier cancelled)throws java.io.IOException,InterruptedException{
        String schema=in.readUTF();boolean quantized="control-local-supervised-glyph/2-int8".equals(schema);
        boolean metric="control-local-supervised-glyph/3-metric".equals(schema);
        if(!quantized&&!metric&&!"control-local-supervised-glyph/1".equals(schema))throw new java.io.IOException("visual_model_schema");
        String revision=in.readUTF();float[] factors=null;if(metric){if(in.readInt()!=FEATURES)throw new java.io.IOException("visual_metric_shape");factors=new float[FEATURES];for(int i=0;i<FEATURES;i++){factors[i]=in.readFloat();if(!Float.isFinite(factors[i])||factors[i]<=0||factors[i]>4)throw new java.io.IOException("visual_metric_factor");}}
        int count=in.readInt();
        if(count<1||(long)count*(FEATURES*8L+1024)>memory)throw new java.io.IOException("visual_model_memory_admission");
        var samples=new ArrayList<Sample>(count);var labels=new java.util.HashSet<String>();
        for(int i=0;i<count;i++){check(cancelled);String label=in.readUTF(),source=in.readUTF();float[] f=new float[FEATURES];
            for(int j=0;j<f.length;j++){f[j]=quantized?in.readByte()/127f:in.readFloat();if(!Float.isFinite(f[j])||f[j]< (metric?-4:-1)||f[j]>(metric?4:1))throw new java.io.IOException("invalid_visual_model_feature");}
            samples.add(new Sample(label,f,source));labels.add(label);
        }
        int n=in.readInt();if(n<1||n>labels.size())throw new java.io.IOException("visual_model_class_count");
        var limits=new HashMap<String,Limits>();for(int i=0;i<n;i++){check(cancelled);String label=in.readUTF();double distance=in.readDouble(),margin=in.readDouble();int correct=in.readInt(),total=in.readInt();
            if(!labels.contains(label)||!Double.isFinite(distance)||distance<0||!Double.isFinite(margin)||margin<=0||correct<1||total<correct||
                limits.put(label,new Limits(distance,margin,correct,total))!=null)throw new java.io.IOException("invalid_visual_model_calibration");
        }
        Calibration calibration=new Calibration(in.readInt(),in.readInt(),in.readInt(),in.readInt(),in.readInt(),in.readInt(),in.readInt());
        if(calibration.classes!=n||calibration.fit!=count||calibration.calibrationExamples<1||calibration.evaluationExamples<1||
            calibration.evaluationAccepted<0||calibration.evaluationAccepted>calibration.evaluationExamples||calibration.evaluationCorrect<0||
            calibration.evaluationWrong<0||calibration.evaluationCorrect+calibration.evaluationWrong!=calibration.evaluationAccepted||in.read()!=-1)throw new java.io.IOException("visual_model_evaluation_receipt");
        var result=new ControlVisualGlyphModel(samples,limits,calibration,factors);if(!revision.equals(result.revision))throw new java.io.IOException("visual_model_revision_changed");return result;
    }
    Candidate recognize(float[] feature,BooleanSupplier cancelled)throws InterruptedException{
        if(feature.length!=FEATURES)throw new IllegalArgumentException("visual_feature_shape");Candidate c=nearest(fit,inputMetric==null?feature:transform(feature,inputMetric),cancelled);Limits l=limits.get(c.label);
        return new Candidate(c.label,c.distance,c.margin,l!=null&&c.distance<=l.maxDistance&&c.margin>=l.minMargin);
    }
    /** Actual alternative original-glyph measurements, not textual guesses.
     * Only the admitted global winner is promoted by the existing model. */
    List<Candidate> ambiguity(float[] raw,int requested,BooleanSupplier cancelled)throws InterruptedException{
        int k=Math.max(1,Math.min(4,requested));float[] query=inputMetric==null?raw:transform(raw,inputMetric);
        var bestByClass=new HashMap<String,Double>();double cutoff=Double.POSITIVE_INFINITY;int checked=0;
        for(Sample row:fit){if((checked++&31)==0)check(cancelled);double old=bestByClass.getOrDefault(row.label,Double.POSITIVE_INFINITY),limit=Math.min(old,cutoff),lower=geometryDistance(row.feature,query);if(lower>limit)continue;
            double d=distance(row.feature,query,lower,limit);if(!Double.isFinite(d)||d>=old)continue;bestByClass.put(row.label,d);
            if(bestByClass.size()>=k)cutoff=bestByClass.values().stream().mapToDouble(Double::doubleValue).sorted().skip(k-1).findFirst().orElse(Double.POSITIVE_INFINITY);
        }
        var sorted=bestByClass.entrySet().stream().sorted(Map.Entry.<String,Double>comparingByValue().thenComparing(Map.Entry.comparingByKey())).limit(k).toList();
        var out=new ArrayList<Candidate>();for(int i=0;i<sorted.size();i++){var row=sorted.get(i);double margin=i+1<sorted.size()?sorted.get(i+1).getValue()-row.getValue():0;Limits l=limits.get(row.getKey());boolean admitted=i==0&&sorted.size()>1&&l!=null&&row.getValue()<=l.maxDistance&&margin>=l.minMargin;out.add(new Candidate(row.getKey(),row.getValue(),margin,admitted));}return List.copyOf(out);
    }

}
