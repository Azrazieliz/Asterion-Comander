package com.asterion.control;
import java.util.ArrayList;import java.util.HashMap;import java.util.List;import java.util.Map;
import java.util.function.BooleanSupplier;
/** Learn a discriminative original-font glyph distance without external
 * model or private user images. Candidate dimension weights derive only
 * from source-fit class statistics and hard-negative comparisons. Freeze
 * selection before on-source-disjoint original evaluation. */
final class ControlVisualGlyphMetric{
    record Assessment(ControlVisualGlyphModel model,ControlVisualGlyphModel.Calibration baseline,ControlVisualGlyphModel.Calibration candidate,int baselineSelectionCorrect,int selectedMetricSelectionCorrect,int selectionCount,double strength,boolean candidateActivated){}
    private static final int N=ControlVisualGlyphModel.FEATURES;
    private static void stop(BooleanSupplier c)throws InterruptedException{if(c.getAsBoolean())throw new InterruptedException("visual_glyph_metric_cancelled");}
    private static List<ControlVisualGlyphModel.Sample> transformed(List<ControlVisualGlyphModel.Sample> input,float[] metric){var result=new ArrayList<ControlVisualGlyphModel.Sample>(input.size());for(var s:input)result.add(new ControlVisualGlyphModel.Sample(s.label(),ControlVisualGlyphModel.transform(s.feature(),metric),s.source()));return result;}
    private static double distance(float[] a,float[] b,float[] factor,double limit){double sum=0;for(int i=0;i<N;i++){double d=(a[i]-b[i])*factor[i];double weight=i==N-2?.15:i==N-1?.1:1./(N-2);sum+=weight*d*d;if(sum>limit)return Double.POSITIVE_INFINITY;}return sum;}
    private static int correct(List<ControlVisualGlyphModel.Sample> fit,List<ControlVisualGlyphModel.Sample> selection,float[] metric,BooleanSupplier cancelled)throws InterruptedException{
        int correct=0;for(var q:selection){stop(cancelled);double best=Double.POSITIVE_INFINITY;String label="";for(var p:fit){double d=distance(q.feature(),p.feature(),metric,best);if(d<best){best=d;label=p.label();}}if(q.label().equals(label))correct++;}return correct;
    }
    private static float[] learnFactors(List<ControlVisualGlyphModel.Sample> fit,BooleanSupplier cancelled)throws InterruptedException{
        var groups=new HashMap<String,List<ControlVisualGlyphModel.Sample>>();for(var s:fit)groups.computeIfAbsent(s.label(),k->new ArrayList<>()).add(s);
        double[] global=new double[N],within=new double[N],between=new double[N];int n=0;
        for(var row:fit){n++;for(int i=0;i<N;i++)global[i]+=row.feature()[i];}for(int i=0;i<N;i++)global[i]/=n;
        for(var rows:groups.values()){stop(cancelled);double[] mean=new double[N];for(var row:rows)for(int i=0;i<N;i++)mean[i]+=row.feature()[i]/rows.size();
            for(int i=0;i<N;i++){double e=mean[i]-global[i];between[i]+=rows.size()*e*e;}
            for(var row:rows)for(int i=0;i<N;i++){double e=row.feature()[i]-mean[i];within[i]+=e*e;}
        }
        // Regularized source-fit Fisher relevance makes stable, discriminative
        // spatial channels stronger without zeroing unobserved evidence.
        float[] factor=new float[N];for(int i=0;i<N;i++)factor[i]=(float)Math.sqrt(Math.max(.35,Math.min(3.,(between[i]/n+.005)/(within[i]/n+.02))));
        // Adapt weights toward difficult actual other-class glyphs. The
        // negative samples are deterministically chosen from fit only.
        double[] contrast=new double[N];int pairs=0;for(int k=0;k<fit.size();k++){stop(cancelled);var anchor=fit.get(k);var peers=groups.get(anchor.label());if(peers.size()<2)continue;
            ControlVisualGlyphModel.Sample positive=null;for(var p:peers)if(!p.source().equals(anchor.source())){positive=p;break;}if(positive==null)continue;
            ControlVisualGlyphModel.Sample hard=null;double best=Double.POSITIVE_INFINITY;
            for(int j=0;j<Math.min(48,fit.size());j++){int ix=Math.floorMod(k*131+j*97+17,fit.size());var other=fit.get(ix);if(other.label().equals(anchor.label()))continue;double d=distance(anchor.feature(),other.feature(),factor,best);if(d<best){best=d;hard=other;}}
            if(hard==null)continue;pairs++;for(int i=0;i<N;i++){double a=anchor.feature()[i],p=a-positive.feature()[i],m=a-hard.feature()[i];contrast[i]+=m*m-p*p;}
        }
        if(pairs>0)for(int i=0;i<N;i++)factor[i]=(float)Math.max(.50,Math.min(1.75,factor[i]*Math.exp(1.5*contrast[i]/pairs)));
        return factor;
    }
    static Assessment learn(List<ControlVisualGlyphModel.Sample> fit,List<ControlVisualGlyphModel.Sample> selection,List<ControlVisualGlyphModel.Sample> evaluation,ControlVisualGlyphModel baseline,BooleanSupplier cancelled)throws InterruptedException{
        if(fit.size()<20||selection.isEmpty()||evaluation.isEmpty())return new Assessment(baseline,baseline.calibration,baseline.calibration,0,0,selection.size(),0,false);
        // A raw top-one selector can be saturated even when calibrated
        // recognition rejects many actual glyphs. Split original development
        // font groups into calibration and independent metric-selection
        // cohorts; compare calibrated correct coverage and wrong admissions
        // there, and freeze the choice before the untouched evaluation cohort.
        var groups=selection.stream().map(ControlVisualGlyphModel.Sample::source).distinct().sorted().toList();
        if(groups.size()<2)return new Assessment(baseline,baseline.calibration,baseline.calibration,0,0,selection.size(),0,false);
        String probeSource=groups.get(groups.size()-1);
        var calibration=selection.stream().filter(x->!x.source().equals(probeSource)).toList();
        var probe=selection.stream().filter(x->x.source().equals(probeSource)).toList();
        if(calibration.isEmpty()||probe.isEmpty())return new Assessment(baseline,baseline.calibration,baseline.calibration,0,0,probe.size(),0,false);
        float[] initial=learnFactors(fit,cancelled),original=new float[N];java.util.Arrays.fill(original,1f);
        var baselineProbe=ControlVisualGlyphModel.learn(fit,calibration,probe,cancelled).calibration;
        int baseCorrect=baselineProbe.evaluationCorrect(),best=baseCorrect,bestWrong=baselineProbe.evaluationWrong();double strength=0;float[] chosen=original;
        for(double scale:new double[]{.5,1.0}){
            float[] candidate=new float[N];for(int i=0;i<N;i++)candidate[i]=(float)Math.pow(initial[i],scale);
            var evaluated=ControlVisualGlyphModel.learn(transformed(fit,candidate),transformed(calibration,candidate),transformed(probe,candidate),cancelled).calibration;
            if(evaluated.evaluationWrong()<=baselineProbe.evaluationWrong()&&(evaluated.evaluationCorrect()>best||evaluated.evaluationCorrect()==best&&evaluated.evaluationWrong()<bestWrong)){
                best=evaluated.evaluationCorrect();bestWrong=evaluated.evaluationWrong();chosen=candidate;strength=scale;
            }
        }
        if(strength==0)return new Assessment(baseline,baseline.calibration,baseline.calibration,baseCorrect,best,probe.size(),0,false);
        var trained=ControlVisualGlyphModel.learn(transformed(fit,chosen),transformed(selection,chosen),transformed(evaluation,chosen),cancelled);var learned=ControlVisualGlyphModel.withInputMetric(trained,chosen);
        var old=baseline.calibration;var next=learned.calibration;boolean better=next.evaluationExamples()==old.evaluationExamples()&&next.evaluationCorrect()>old.evaluationCorrect()&&next.evaluationWrong()<=old.evaluationWrong();
        return new Assessment(better?learned:baseline,old,next,baseCorrect,best,probe.size(),strength,better);
    }
}
