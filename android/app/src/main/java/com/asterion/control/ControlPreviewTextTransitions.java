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
    private record Line(int index, String text, String tentative, int admitted,int total,int l,int t,int r,int b,String authority) {
        double x(){return (l+r)*.5;}double y(){return(t+b)*.5;}
        JSONObject source(int w,int h)throws Exception{return new JSONObject().put("originalSourceLineIndex",index).put("actualAdmittedOcrCandidate",text).put("actualTentativeOcrCandidate",tentative).put("admittedGlyphs",admitted).put("candidateGlyphs",total).put("actualCandidateRecognitionAuthority",authority).put("normalizedSampledPreviewBounds",new JSONArray().put((double)l/w).put((double)t/h).put((double)r/w).put((double)b/h));}
    }
    private static void stop(BooleanSupplier cancelled)throws InterruptedException{if(cancelled.getAsBoolean())throw new InterruptedException("preview_text_comparison_revoked");}
    private static List<Line> lines(ControlVisualTextLines.Result result,int w,int h){var out=new ArrayList<Line>();int index=0;
        for(var l:result.lines()){int i=index++;if(l.admitted()<1||l.total()<l.admitted()||l.text()==null||l.text().isBlank()||l.text().length()>160||l.left()<0||l.top()<0||l.right()>w||l.bottom()>h||l.right()<=l.left()||l.bottom()<=l.top())continue;
            out.add(new Line(i,l.text().strip(),l.tentative()==null?"":l.tentative().substring(0,Math.min(l.tentative().length(),160)),l.admitted(),l.total(),l.left(),l.top(),l.right(),l.bottom(),"fresh-actual-source-ocr"));if(out.size()>=80)break;}
        return out;}
    private static String key(Line l){return l.text.toLowerCase(Locale.ROOT).replaceAll("\\s+"," ");}
    private static double overlap(Line a,Line b){int x=Math.max(0,Math.min(a.r,b.r)-Math.max(a.l,b.l)),y=Math.max(0,Math.min(a.b,b.b)-Math.max(a.t,b.t));double intersection=(double)x*y;return intersection/Math.max(1,(a.r-a.l)*(a.b-a.t)+(b.r-b.l)*(b.b-b.t)-intersection);}
    private static double score(Line a,Line b,int w,int h){double position=Math.hypot((a.x()-b.x())/w,(a.y()-b.y())/h);double content=key(a).equals(key(b))?1:0;return content*5+overlap(a,b)*3+Math.max(0,.35-position)*4;}
    private static List<Line> priorLines(JSONObject prior,int w,int h,String sha,String revision)throws Exception{
        if(prior==null||revision.isBlank()||!"asterion.control.actual-preview-ocr-transitions/1".equals(prior.optString("schema"))||!sha.equals(prior.optString("actualLaterSampledRgbSha256"))||!revision.equals(prior.optString("ownedOcrModelRevision"))||prior.optInt("sampledSourceWidth")!=w||prior.optInt("sampledSourceHeight")!=h)return null;
        java.util.TreeMap<Integer,Line> out=new java.util.TreeMap<>();JSONArray matched=prior.getJSONArray("actualReciprocalOriginalOcrCandidatePairs"),unmatched=prior.getJSONArray("unmatchedLaterOcrCandidates");
        for(int i=0;i<matched.length()+unmatched.length();i++){JSONObject row=i<matched.length()?matched.getJSONObject(i).getJSONObject("laterOriginalCandidate"):unmatched.getJSONObject(i-matched.length());JSONArray b=row.getJSONArray("normalizedSampledPreviewBounds");if(b.length()!=4)return null;int l=(int)Math.round(b.getDouble(0)*w),t=(int)Math.round(b.getDouble(1)*h),r=(int)Math.round(b.getDouble(2)*w),bottom=(int)Math.round(b.getDouble(3)*h);int index=row.getInt("originalSourceLineIndex"),admitted=row.getInt("admittedGlyphs"),total=row.getInt("candidateGlyphs");String text=row.getString("actualAdmittedOcrCandidate"),tentative=row.optString("actualTentativeOcrCandidate","");if(index<0||admitted<1||total<admitted||text.isBlank()||text.length()>160||l<0||t<0||r>w||bottom>h||r<=l||bottom<=t||out.containsKey(index))return null;out.put(index,new Line(index,text,tentative,admitted,total,l,t,r,bottom,"exact-previous-admitted-endpoint-ocr"));}
        return out.size()==prior.optInt("actualLaterCandidateCount",-1)&&out.size()<=80?new ArrayList<>(out.values()):null;
    }
    private static int[] changedBounds(int w,int h,byte[] a,byte[] b,BooleanSupplier cancelled)throws InterruptedException{int l=w,t=h,r=0,bottom=0,count=0;for(int y=0;y<h;y++){stop(cancelled);for(int x=0;x<w;x++){int k=(y*w+x)*3;if(a[k]!=b[k]||a[k+1]!=b[k+1]||a[k+2]!=b[k+2]){l=Math.min(l,x);r=Math.max(r,x+1);t=Math.min(t,y);bottom=Math.max(bottom,y+1);count++;}}}return count==0?null:new int[]{Math.max(0,l-12),Math.max(0,t-12),Math.min(w,r+12),Math.min(h,bottom+12),count};}
    private static boolean unchanged(Line x,int w,int h,byte[] a,byte[] b){for(int y=Math.max(0,x.t-3);y<Math.min(h,x.b+3);y++){int start=(y*w+Math.max(0,x.l-3))*3,end=(y*w+Math.min(w,x.r+3))*3;for(int p=start;p<end;p++)if(a[p]!=b[p])return false;}return true;}
    static JSONObject inspect(int w,int h,byte[] first,byte[] second,String firstSha,String secondSha,BooleanSupplier cancelled)throws Exception{return inspect(w,h,first,second,firstSha,secondSha,null,null,cancelled);}
    static JSONObject inspect(int w,int h,byte[] first,byte[] second,String firstSha,String secondSha,JSONObject priorOcr,String priorPairRoot,BooleanSupplier cancelled)throws Exception{
        stop(cancelled);String revision=ControlImageTextRecognition.loadedModelRevision();List<Line> earlier=priorPairRoot!=null&&priorPairRoot.matches("reviewed-preview:[a-f0-9]{64}")?priorLines(priorOcr,w,h,firstSha,revision):null;boolean reusedEarlier=earlier!=null;
        if(earlier==null){var a=ControlImageTextRecognition.inspect(w,h,first,cancelled);stop(cancelled);if(a==null||!a.resourceAdmitted()||a.modelRevision()==null)return null;revision=a.modelRevision();earlier=lines(a,w,h);}
        List<Line> later=null;boolean selectiveLater=false;int[] inspected=null;int reusedLater=0;
        if(firstSha.equals(secondSha)){later=new ArrayList<>();for(Line x:earlier)later.add(new Line(x.index,x.text,x.tentative,x.admitted,x.total,x.l,x.t,x.r,x.b,"exact-unchanged-sampled-region-ocr"));reusedLater=later.size();}
        else if(reusedEarlier&&!revision.isBlank()){
            int[] changed=changedBounds(w,h,first,second,cancelled);if(changed!=null&&(long)(changed[2]-changed[0])*(changed[3]-changed[1])<=(long)w*h/4&&changed[4]<=(long)w*h/8){int cw=changed[2]-changed[0],ch=changed[3]-changed[1];byte[] crop=new byte[cw*ch*3];try{for(int y=0;y<ch;y++)System.arraycopy(second,((y+changed[1])*w+changed[0])*3,crop,y*cw*3,cw*3);var local=ControlImageTextRecognition.inspect(cw,ch,crop,cancelled);stop(cancelled);
                if(local!=null&&local.resourceAdmitted()&&revision.equals(local.modelRevision())){later=new ArrayList<>();int next=0;for(Line x:earlier){next=Math.max(next,x.index+1);if(unchanged(x,w,h,first,second)){later.add(new Line(x.index,x.text,x.tentative,x.admitted,x.total,x.l,x.t,x.r,x.b,"exact-unchanged-sampled-region-ocr"));reusedLater++;}}
                    for(Line x:lines(local,cw,ch)){if(later.size()>=80)break;Line mapped=new Line(next++,x.text,x.tentative,x.admitted,x.total,x.l+changed[0],x.t+changed[1],x.r+changed[0],x.b+changed[1],"fresh-actual-changed-source-subregion-ocr");if(later.stream().noneMatch(r->key(r).equals(key(mapped))&&overlap(r,mapped)>.75))later.add(mapped);if(later.size()>=80)break;}selectiveLater=true;inspected=changed;}
            }finally{Arrays.fill(crop,(byte)0);}}}
        if(later==null){var b=ControlImageTextRecognition.inspect(w,h,second,cancelled);stop(cancelled);if(b==null||!b.resourceAdmitted()||b.modelRevision()==null||!revision.equals(b.modelRevision()))return null;later=lines(b,w,h);}
int[] forward=new int[earlier.size()],reverse=new int[later.size()];Arrays.fill(forward,-1);Arrays.fill(reverse,-1);
        for(int i=0;i<earlier.size();i++){stop(cancelled);double best=0,secondBest=0;for(int j=0;j<later.size();j++){double s=score(earlier.get(i),later.get(j),w,h);if(s>best){secondBest=best;best=s;forward[i]=j;}else if(s>secondBest)secondBest=s;}if(best<2||best-secondBest<.32)forward[i]=-1;}
        for(int j=0;j<later.size();j++){stop(cancelled);double best=0,secondBest=0;for(int i=0;i<earlier.size();i++){double s=score(earlier.get(i),later.get(j),w,h);if(s>best){secondBest=best;best=s;reverse[j]=i;}else if(s>secondBest)secondBest=s;}if(best<2||best-secondBest<.32)reverse[j]=-1;}
        JSONArray matches=new JSONArray(),unmatchedEarlier=new JSONArray(),unmatchedLater=new JSONArray();boolean[] retained=new boolean[later.size()];
        for(int i=0;i<earlier.size();i++){int j=forward[i];Line x=earlier.get(i);if(j<0||reverse[j]!=i){unmatchedEarlier.put(x.source(w,h));continue;}Line y=later.get(j);retained[j]=true;double delta=Math.hypot((x.x()-y.x())/w,(x.y()-y.y())/h);
            matches.put(new JSONObject().put("earlierOriginalCandidate",x.source(w,h)).put("laterOriginalCandidate",y.source(w,h)).put("candidateTextExactMatch",key(x).equals(key(y))).put("normalizedSourceCandidateDisplacement",delta).put("sourceCandidateOverlap",overlap(x,y)).put("actualReciprocalCandidateMatch",true).put("physicalUiControlIdentityEstablished",false));}
        for(int j=0;j<later.size();j++)if(!retained[j])unmatchedLater.put(later.get(j).source(w,h));
        return new JSONObject().put("schema","asterion.control.actual-preview-ocr-transitions/1").put("actualEarlierSampledRgbSha256",firstSha).put("actualLaterSampledRgbSha256",secondSha).put("sampledSourceWidth",w).put("sampledSourceHeight",h).put("ownedOcrModelRevision",revision).put("actualEarlierOcrExactPreviousEndpointReuse",reusedEarlier).put("actualPreviousOcrPairRoot",reusedEarlier?priorPairRoot:JSONObject.NULL).put("actualLaterOcrSelectiveChangedRegion",selectiveLater).put("actualLaterOcrExactUnchangedCandidateReuseCount",reusedLater).put("actualLaterFreshOcrInspectedSampleBounds",inspected==null?JSONObject.NULL:new JSONArray().put(inspected[0]).put(inspected[1]).put(inspected[2]).put(inspected[3])).put("uninspectedSourceRegionNotClaimedTextAbsent",true).put("actualReciprocalOriginalOcrCandidatePairs",matches).put("unmatchedEarlierOcrCandidates",unmatchedEarlier).put("unmatchedLaterOcrCandidates",unmatchedLater).put("actualEarlierCandidateCount",earlier.size()).put("actualLaterCandidateCount",later.size()).put("physicalControlIdentityConfirmed",false).put("unmatchedCandidateMeansConfirmedAppearanceOrDisappearance",false);
    }
}
