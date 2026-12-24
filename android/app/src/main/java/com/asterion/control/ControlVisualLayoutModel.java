package com.asterion.control;

import java.io.InputStream;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.function.BooleanSupplier;
import java.util.zip.GZIPInputStream;
import org.json.JSONArray;
import org.json.JSONObject;

/** Original source-trained contextual panel classifier. It recognizes
 * structural visual roles from pixels, independent of the icon and text
 * recognizers. Its bounded predictions are not an app-state assertion. */
final class ControlVisualLayoutModel {
    static final int GRID=20, FEATURES=GRID*GRID*2+2;
    record Box(int left,int top,int right,int bottom){
        int width(){return right-left;}int height(){return bottom-top;}
        long area(){return (long)width()*height();}
        long intersection(Box b){return (long)Math.max(0,Math.min(right,b.right)-Math.max(left,b.left))*Math.max(0,Math.min(bottom,b.bottom)-Math.max(top,b.top));}
    }
    record Candidate(String label,double confidence,double margin,Box bounds,String evidenceKind){
        Candidate(String label,double confidence,double margin,Box bounds){this(label,confidence,margin,bounds,"learned-source-trained-classifier");}
    }
    record Result(List<Candidate> candidates,List<ControlVisualChartAnalysis.Chart> charts,List<ControlVisualDiagramAnalysis.Diagram> diagrams,String revision,String proposalProfile,int inspected,int fit,int calibration,int held,int heldAdmitted,int heldCorrect,int heldWrong,boolean resourceAdmitted){
        Result{candidates=List.copyOf(candidates);charts=List.copyOf(charts);diagrams=List.copyOf(diagrams);}
    }
    private final String[] labels;private final float[][][] weights;private final float[][] biases;
    private final double[] threshold;final String revision;private final int fit,calibration,held,heldAdmitted,heldCorrect,heldWrong;
    private ControlVisualLayoutModel(String[] labels,float[][][] weights,float[][] biases,double[] threshold,String revision,int fit,int calibration,int held,int heldAdmitted,int heldCorrect,int heldWrong){
        this.labels=labels;this.weights=weights;this.biases=biases;this.threshold=threshold;this.revision=revision;this.fit=fit;this.calibration=calibration;this.held=held;this.heldAdmitted=heldAdmitted;this.heldCorrect=heldCorrect;this.heldWrong=heldWrong;
    }
    static ControlVisualLayoutModel load(InputStream asset,long memory,BooleanSupplier cancelled)throws Exception{
        if(memory<24L<<20)throw new IllegalArgumentException("visual_layout_model_memory");
        byte[] raw;try(var gzip=new GZIPInputStream(asset)){raw=gzip.readNBytes(2<<20);if(gzip.read()!=-1)throw new IllegalArgumentException("visual_layout_model_extent");}
        byte[] digest=java.security.MessageDigest.getInstance("SHA-256").digest(raw);StringBuilder hex=new StringBuilder(64);for(byte b:digest)hex.append(Character.forDigit((b>>>4)&15,16)).append(Character.forDigit(b&15,16));String revision=hex.toString();
        JSONObject model=new JSONObject(new String(raw,java.nio.charset.StandardCharsets.UTF_8));Arrays.fill(raw,(byte)0);
        if(!"asterion.control.original-layout-network/1".equals(model.opt("schema"))||model.getInt("grid")!=GRID||!model.getBoolean("trainedFromScratch")||model.getBoolean("externalModelWeights")||model.getBoolean("generalVisualQualified"))throw new IllegalArgumentException("visual_layout_model_schema");
        JSONArray names=model.getJSONArray("labels"),limits=model.getJSONArray("thresholds"),layers=model.getJSONArray("weights"),offsets=model.getJSONArray("biases");
        if(names.length()<2||names.length()>128||limits.length()!=names.length()||layers.length()!=3||offsets.length()!=layers.length())throw new IllegalArgumentException("visual_layout_model_shape");
        String[] classes=new String[names.length()];double[] thresholds=new double[classes.length];var unique=new java.util.HashSet<String>();
        for(int i=0;i<classes.length;i++){classes[i]=names.getString(i);thresholds[i]=limits.getDouble(i);if(!unique.add(classes[i])||classes[i].isBlank()||!Double.isFinite(thresholds[i])||thresholds[i]<0||thresholds[i]>1.1)throw new IllegalArgumentException("visual_layout_model_class");}
        if(!unique.contains("other"))throw new IllegalArgumentException("visual_layout_model_negative_class");
        int inputs=FEATURES;float[][][] matrix=new float[layers.length()][][];float[][] bias=new float[layers.length()][];
        for(int l=0;l<layers.length();l++){ControlVisualRaster.check(cancelled);JSONArray rows=layers.getJSONArray(l),b=offsets.getJSONArray(l);int outputs=b.length();
            if(rows.length()!=inputs||outputs<1||outputs>128||l==layers.length()-1&&outputs!=classes.length)throw new IllegalArgumentException("visual_layout_model_layer");
            matrix[l]=new float[inputs][outputs];bias[l]=new float[outputs];
            for(int i=0;i<inputs;i++){JSONArray row=rows.getJSONArray(i);if(row.length()!=outputs)throw new IllegalArgumentException("visual_layout_model_weights");
                for(int j=0;j<outputs;j++){float value=(float)row.getDouble(j);if(!Float.isFinite(value))throw new IllegalArgumentException("visual_layout_model_weight");matrix[l][i][j]=value;}}
            for(int j=0;j<outputs;j++){float value=(float)b.getDouble(j);if(!Float.isFinite(value))throw new IllegalArgumentException("visual_layout_model_bias");bias[l][j]=value;}inputs=outputs;
        }
        JSONObject c=model.getJSONObject("counts");int fit=c.getInt("fit"),cal=c.getInt("calibration"),held=c.getInt("held"),admitted=c.getInt("admitted"),correct=c.getInt("correct"),wrong=c.getInt("wrong");
        if(fit<=0||cal<=0||held<=0||admitted<1||admitted>held||correct<0||wrong<0||correct+wrong!=admitted||correct*100L<admitted*90L)throw new IllegalArgumentException("visual_layout_model_held_precision");
        return new ControlVisualLayoutModel(classes,matrix,bias,thresholds,revision,fit,cal,held,admitted,correct,wrong);
    }
    static float[] features(int w,int h,byte[] rgb,Box box,BooleanSupplier cancelled)throws InterruptedException{
        if(w<1||h<1||(long)w*h*3!=rgb.length||box.left<0||box.top<0||box.right>w||box.bottom>h||box.width()<1||box.height()<1)throw new IllegalArgumentException("visual_layout_feature_extent");
        float[] sample=new float[GRID*GRID],border=new float[GRID*4];int k=0;
        for(int y=0;y<GRID;y++){ControlVisualRaster.check(cancelled);int yy=box.top+Math.min(box.height()-1,((2*y+1)*box.height())/(2*GRID));
            for(int x=0;x<GRID;x++){int xx=box.left+Math.min(box.width()-1,((2*x+1)*box.width())/(2*GRID)),at=(yy*w+xx)*3;
                sample[y*GRID+x]=((rgb[at]&255)*77+(rgb[at+1]&255)*150+(rgb[at+2]&255)*29)>>8;}}
        for(int i=0;i<GRID;i++){border[k++]=sample[i];border[k++]=sample[(GRID-1)*GRID+i];border[k++]=sample[i*GRID];border[k++]=sample[i*GRID+GRID-1];}
        Arrays.sort(border);float bg=(border[border.length/2-1]+border[border.length/2])*.5f,peak=16;
        for(int i=0;i<sample.length;i++){sample[i]=Math.abs(sample[i]-bg);peak=Math.max(peak,sample[i]);}
        float[] out=new float[FEATURES];float mean=0;for(int i=0;i<sample.length;i++){out[i]=sample[i]/peak;mean+=out[i];}
        for(int y=0;y<GRID;y++)for(int x=0;x<GRID;x++){int i=y*GRID+x;float edge=0;if(x>0)edge+=Math.abs(out[i]-out[i-1])*.5f;if(y>0)edge+=Math.abs(out[i]-out[i-GRID])*.5f;out[sample.length+i]=edge;}
        out[FEATURES-2]=(float)Math.tanh(Math.log((double)box.width()/box.height()));out[FEATURES-1]=mean/sample.length;return out;
    }
    Candidate classify(int w,int h,byte[] rgb,Box box,BooleanSupplier cancelled)throws InterruptedException{
        float[] in=features(w,h,rgb,box,cancelled);
        for(int l=0;l<weights.length;l++){ControlVisualRaster.check(cancelled);float[] out=biases[l].clone();for(int i=0;i<in.length;i++)for(int j=0;j<out.length;j++)out[j]+=in[i]*weights[l][i][j];
            if(l!=weights.length-1)for(int j=0;j<out.length;j++)out[j]=Math.max(0,out[j]);in=out;}
        float max=Float.NEGATIVE_INFINITY;int best=-1;for(int i=0;i<in.length;i++)if(in[i]>max){max=in[i];best=i;}
        double sum=0,second=0;for(int i=0;i<in.length;i++){double e=Math.exp(in[i]-max);sum+=e;if(i!=best)second=Math.max(second,e);}
        if(best<0||!Double.isFinite(sum)||sum<=0||"other".equals(labels[best])||1/sum<threshold[best])return null;
        return new Candidate(labels[best],1/sum,(1-second)/sum,box);
    }
    private static void propose(LinkedHashMap<String,Box> boxes,Box b,int w,int h){
        if(b.left<0||b.top<0||b.right>w||b.bottom>h||b.width()<40||b.height()<40||b.area()<((long)w*h)/96)return;
        boxes.putIfAbsent(b.left+":"+b.top+":"+b.right+":"+b.bottom,b);
    }
    Result inspect(int w,int h,byte[] rgb,ControlImageMeasurements.Result measured,ControlVisualTextLines.Result text,BooleanSupplier cancelled)throws InterruptedException{
        var proposals=new LinkedHashMap<String,Box>();var partition=new ArrayList<Box>();String profile="whole-image-and-large-observed-regions";
        if(text!=null&&text.panels().size()>1){
            for(var p:text.panels())partition.add(new Box(p.left(),p.top(),p.right(),p.bottom()));
        }else{
            // A colored panel can contain many glyphs and chart strokes, so
            // the measured background need not fill every pixel. Seek an
            // actual near-complete partition of large disjoint source bounds.
            var backgrounds=new ArrayList<Box>();
            for(var row:measured.observations()){
                if(!"sample_connected_color_region".equals(row.predicate())||row.values().size()!=8)continue;
                var v=row.values();if(v.get(1) instanceof Integer count&&v.get(2) instanceof Integer l&&v.get(3) instanceof Integer t&&v.get(4) instanceof Integer r&&v.get(5) instanceof Integer b){
                    Box box=new Box(l,t,r+1,b+1);long area=box.area();
                    if(area>=((long)w*h)/20&&area<((long)w*h)*9/10&&count*10L>=area*3)backgrounds.add(box);
                }
            }
            backgrounds.sort(java.util.Comparator.comparingLong(Box::area).reversed());
            long coverage=0;for(Box b:backgrounds){ControlVisualRaster.check(cancelled);
                if(partition.stream().noneMatch(p->p.intersection(b)>Math.min(p.area(),b.area())/100)){partition.add(b);coverage+=b.area();}
            }
            if(partition.size()<2||coverage*5<((long)w*h)*4)partition.clear();
        }
        if(partition.size()>1){
            // Do not classify arbitrary sliding windows spanning independent
            // panels as if they were coherent diagrams: the isolated-patch
            // held assessment provides no such guarantee.
            profile="observed-raster-panel-partition";
            for(Box b:partition)propose(proposals,b,w,h);
        }else{
            propose(proposals,new Box(0,0,w,h),w,h);
            for(var row:measured.observations()){
                if(!"sample_connected_color_region".equals(row.predicate())||row.values().size()!=8)continue;
                var v=row.values();if(v.get(1) instanceof Integer count&&v.get(2) instanceof Integer l&&v.get(3) instanceof Integer t&&v.get(4) instanceof Integer r&&v.get(5) instanceof Integer b){
                    Box box=new Box(l,t,r+1,b+1);
                    if(box.area()>=((long)w*h)*15/100&&count*10L>=box.area()*3)propose(proposals,box,w,h);
                }
            }
        }
        var result=new ArrayList<Candidate>();var unresolved=new ArrayList<Box>();int inspected=0;
        for(Box box:proposals.values()){ControlVisualRaster.check(cancelled);inspected++;Candidate candidate=classify(w,h,rgb,box,cancelled);if(candidate==null){unresolved.add(box);continue;}boolean retained=false;
            for(int i=0;i<result.size();i++){Candidate prior=result.get(i);if(!candidate.label.equals(prior.label))continue;
                long intersection=box.intersection(prior.bounds),union=box.area()+prior.bounds.area()-intersection;
                if(intersection*5>=union*4){if(candidate.confidence>prior.confidence)result.set(i,candidate);retained=true;break;}
            }
            if(!retained)result.add(candidate);
        }
        // The sparse learned panel representation can miss thin routed
        // connections. Recover an unresolved source panel only from a coherent
        // measured outline/connector topology, without inventing a network
        // probability or overriding another admitted learned panel.
        for(Box box:unresolved){
            ControlVisualRaster.check(cancelled);
            if(result.stream().anyMatch(c->box.intersection(c.bounds)*5>=Math.min(box.area(),c.bounds.area())*4))continue;
            // A learned panel can also miss a genuine multi-trajectory chart.
            // Propose its category from independent, overlapping measured
            // long and thin traces rather than letting an accidental diagram
            // closure mask the chart's actual quantitative structure.
            Candidate linePanel=new Candidate("line_chart",0,0,box,"measured-overlapping-color-trajectories");
            var lineTraces=ControlVisualChartAnalysis.inspect(w,h,rgb,measured,List.of(linePanel),cancelled);
            boolean coherent=false;
            for(int i=0;i<lineTraces.size();i++)for(int j=i+1;j<lineTraces.size();j++){
                var a=lineTraces.get(i).trace();var b=lineTraces.get(j).trace();if(a.size()<5||b.size()<5)continue;
                int al=a.get(0).left(),ar=a.get(a.size()-1).right(),bl=b.get(0).left(),br=b.get(b.size()-1).right();
                int overlap=Math.min(ar,br)-Math.max(al,bl);if(overlap>0&&overlap*4L>=3L*Math.min(ar-al,br-bl)){coherent=true;break;}
            }
            if(coherent){result.add(linePanel);continue;}
            Candidate structural=new Candidate("flow_diagram",0,0,box,"measured-outline-and-connector-topology");
            var diagrams=ControlVisualDiagramAnalysis.inspect(w,h,rgb,measured,List.of(structural),cancelled);
            for(var d:diagrams){var connected=new java.util.HashSet<Integer>();for(var e:d.edges()){connected.add(e.firstNode());connected.add(e.secondNode());}
                if(d.routingResourceAdmitted()&&d.edges().size()>=2&&connected.size()>=3){result.add(structural);break;}
            }
        }
        return new Result(result,ControlVisualChartAnalysis.inspect(w,h,rgb,measured,result,cancelled),ControlVisualDiagramAnalysis.inspect(w,h,rgb,measured,result,cancelled),revision,profile,inspected,fit,calibration,held,heldAdmitted,heldCorrect,heldWrong,true);
    }
}
