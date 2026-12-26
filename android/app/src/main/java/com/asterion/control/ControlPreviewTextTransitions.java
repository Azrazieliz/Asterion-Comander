package com.asterion.control;

import org.json.JSONArray;
import org.json.JSONObject;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.List;
import java.util.Locale;
import java.util.function.BooleanSupplier;

/** Actual OCR on the exact two already consented sampled screen rasters.
 * Retains ambiguity: recognition candidates are not confirmed screen labels,
 * and missing OCR is not proof that a visible label appeared/disappeared. */
final class ControlPreviewTextTransitions {
    private record Line(int index, String text, String tentative, int admitted,int total,int l,int t,int r,int b) {
        double x(){return (l+r)*.5;}double y(){return(t+b)*.5;}
        JSONObject source(int w,int h)throws Exception{return new JSONObject().put("originalSourceLineIndex",index).put("actualAdmittedOcrCandidate",text).put("actualTentativeOcrCandidate",tentative).put("admittedGlyphs",admitted).put("candidateGlyphs",total).put("normalizedSampledPreviewBounds",new JSONArray().put((double)l/w).put((double)t/h).put((double)r/w).put((double)b/h));}
    }
    private static void stop(BooleanSupplier cancelled)throws InterruptedException{if(cancelled.getAsBoolean())throw new InterruptedException("preview_text_comparison_revoked");}
    private static List<Line> lines(ControlVisualTextLines.Result result,int w,int h){var out=new ArrayList<Line>();int index=0;
        for(var l:result.lines()){int i=index++;if(l.admitted()<1||l.total()<l.admitted()||l.text()==null||l.text().isBlank()||l.text().length()>160||l.left()<0||l.top()<0||l.right()>w||l.bottom()>h||l.right()<=l.left()||l.bottom()<=l.top())continue;
            out.add(new Line(i,l.text().strip(),l.tentative()==null?"":l.tentative().substring(0,Math.min(l.tentative().length(),160)),l.admitted(),l.total(),l.left(),l.top(),l.right(),l.bottom()));if(out.size()>=80)break;}
        return out;}
    private static String key(Line l){return l.text.toLowerCase(Locale.ROOT).replaceAll("\\s+"," ");}
    private static double overlap(Line a,Line b){int x=Math.max(0,Math.min(a.r,b.r)-Math.max(a.l,b.l)),y=Math.max(0,Math.min(a.b,b.b)-Math.max(a.t,b.t));double intersection=(double)x*y;return intersection/Math.max(1,(a.r-a.l)*(a.b-a.t)+(b.r-b.l)*(b.b-b.t)-intersection);}
    private static double score(Line a,Line b,int w,int h){double position=Math.hypot((a.x()-b.x())/w,(a.y()-b.y())/h);double content=key(a).equals(key(b))?1:0;return content*5+overlap(a,b)*3+Math.max(0,.35-position)*4;}
    static JSONObject inspect(int w,int h,byte[] first,byte[] second,String firstSha,String secondSha,BooleanSupplier cancelled)throws Exception{
        stop(cancelled);var a=ControlImageTextRecognition.inspect(w,h,first,cancelled);stop(cancelled);var b=ControlImageTextRecognition.inspect(w,h,second,cancelled);stop(cancelled);
        if(a==null||b==null||!a.resourceAdmitted()||!b.resourceAdmitted()||a.modelRevision()==null||!a.modelRevision().equals(b.modelRevision()))return null;
        List<Line> earlier=lines(a,w,h),later=lines(b,w,h);int[] forward=new int[earlier.size()],reverse=new int[later.size()];Arrays.fill(forward,-1);Arrays.fill(reverse,-1);
        for(int i=0;i<earlier.size();i++){stop(cancelled);double best=0,secondBest=0;for(int j=0;j<later.size();j++){double s=score(earlier.get(i),later.get(j),w,h);if(s>best){secondBest=best;best=s;forward[i]=j;}else if(s>secondBest)secondBest=s;}if(best<2||best-secondBest<.32)forward[i]=-1;}
        for(int j=0;j<later.size();j++){stop(cancelled);double best=0,secondBest=0;for(int i=0;i<earlier.size();i++){double s=score(earlier.get(i),later.get(j),w,h);if(s>best){secondBest=best;best=s;reverse[j]=i;}else if(s>secondBest)secondBest=s;}if(best<2||best-secondBest<.32)reverse[j]=-1;}
        JSONArray matches=new JSONArray(),unmatchedEarlier=new JSONArray(),unmatchedLater=new JSONArray();boolean[] retained=new boolean[later.size()];
        for(int i=0;i<earlier.size();i++){int j=forward[i];Line x=earlier.get(i);if(j<0||reverse[j]!=i){unmatchedEarlier.put(x.source(w,h));continue;}Line y=later.get(j);retained[j]=true;double delta=Math.hypot((x.x()-y.x())/w,(x.y()-y.y())/h);
            matches.put(new JSONObject().put("earlierOriginalCandidate",x.source(w,h)).put("laterOriginalCandidate",y.source(w,h)).put("candidateTextExactMatch",key(x).equals(key(y))).put("normalizedSourceCandidateDisplacement",delta).put("sourceCandidateOverlap",overlap(x,y)).put("actualReciprocalCandidateMatch",true).put("physicalUiControlIdentityEstablished",false));}
        for(int j=0;j<later.size();j++)if(!retained[j])unmatchedLater.put(later.get(j).source(w,h));
        return new JSONObject().put("schema","asterion.control.actual-preview-ocr-transitions/1").put("actualEarlierSampledRgbSha256",firstSha).put("actualLaterSampledRgbSha256",secondSha).put("sampledSourceWidth",w).put("sampledSourceHeight",h).put("ownedOcrModelRevision",a.modelRevision()).put("actualReciprocalOriginalOcrCandidatePairs",matches).put("unmatchedEarlierOcrCandidates",unmatchedEarlier).put("unmatchedLaterOcrCandidates",unmatchedLater).put("actualEarlierCandidateCount",earlier.size()).put("actualLaterCandidateCount",later.size()).put("physicalControlIdentityConfirmed",false).put("unmatchedCandidateMeansConfirmedAppearanceOrDisappearance",false);
    }
}
