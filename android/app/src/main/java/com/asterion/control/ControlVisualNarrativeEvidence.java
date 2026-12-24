package com.asterion.control;

import java.util.Arrays;
import java.util.function.BooleanSupplier;
import org.json.JSONArray;
import org.json.JSONObject;

/** Owned visual–language source analogue retrieval. No network, external
 * model or current-scene assertions. The model sees the complete letterboxed
 * decoded raster, not a histogram or user-authored object labels. */
final class ControlVisualNarrativeEvidence {
    private static final int SIDE=96;
    private ControlVisualNarrativeEvidence(){}
    private static void check(BooleanSupplier cancelled)throws InterruptedException{
        if(cancelled!=null&&cancelled.getAsBoolean())throw new InterruptedException("user_cancelled");
    }
    private record Axis(int[] positions,double[] weights){}
    private static Axis weighting(int source,int target,int at){
        double scale=(double)source/target,filter=Math.max(1.0,scale),center=(at+.5)*scale-.5;
        int left=Math.max(0,(int)Math.ceil(center-filter)),right=Math.min(source-1,(int)Math.floor(center+filter));
        if(right<left)left=right=Math.max(0,Math.min(source-1,(int)Math.round(center)));
        int[] positions=new int[right-left+1];double[] weights=new double[positions.length];double sum=0;
        for(int i=0;i<positions.length;i++){positions[i]=left+i;weights[i]=Math.max(0,1-Math.abs(positions[i]-center)/filter);sum+=weights[i];}
        if(sum==0)weights[0]=1;else for(int i=0;i<weights.length;i++)weights[i]/=sum;
        return new Axis(positions,weights);
    }
    static byte[] raster(int width,int height,byte[] rgb,BooleanSupplier cancelled)throws InterruptedException{
        if(width<1||height<1||(long)width*height*3!=rgb.length)throw new IllegalArgumentException("invalid_visual_narrative_raster");
        double scale=(double)SIDE/Math.max(width,height);int nw=Math.max(1,(int)Math.rint(width*scale)),nh=Math.max(1,(int)Math.rint(height*scale));
        int dx=(SIDE-nw)/2,dy=(SIDE-nh)/2;byte[] out=new byte[SIDE*SIDE*3];Arrays.fill(out,(byte)128);
        Axis[] horizontal=new Axis[nw],vertical=new Axis[nh];for(int i=0;i<nw;i++)horizontal[i]=weighting(width,nw,i);for(int i=0;i<nh;i++)vertical[i]=weighting(height,nh,i);
        for(int y=0;y<nh;y++){check(cancelled);Axis v=vertical[y];for(int x=0;x<nw;x++){Axis h=horizontal[x];double[] sum=new double[3];
            for(int j=0;j<v.positions().length;j++)for(int i=0;i<h.positions().length;i++){
                double w=v.weights()[j]*h.weights()[i];int at=(v.positions()[j]*width+h.positions()[i])*3;
                for(int c=0;c<3;c++)sum[c]+=(rgb[at+c]&255)*w;
            }
            int target=((dy+y)*SIDE+dx+x)*3;for(int c=0;c<3;c++)out[target+c]=(byte)Math.max(0,Math.min(255,(int)Math.round(sum[c])));
        }}
        return out;
    }
    static JSONObject inspect(int width,int height,byte[] rgb,String objective,BooleanSupplier cancelled)throws Exception{
        check(cancelled);byte[] scaled=raster(width,height,rgb,cancelled);
        try{
            JSONArray pixels=new JSONArray();for(byte b:scaled)pixels.put(b&255);
            JSONObject request=new JSONObject().put("operation","cognition.vision.source_analogues").put("rgb96",pixels)
                .put("objective",objective==null?"":objective).put("presentationCount",3).put("includeCurrentConceptHypotheses",true).put("grant",new JSONObject().put("memoryBytes",64L<<20));
            JSONObject result=NativeControlKernel.call(request);check(cancelled);
            if(!"asterion.control.owned-visual-source-analogues/1".equals(result.opt("schema"))||!"ranked".equals(result.opt("state"))||
                !Boolean.FALSE.equals(result.opt("externalModel"))||!Boolean.FALSE.equals(result.opt("visualDescriptionVerified"))||
                !Boolean.TRUE.equals(result.opt("sourceNarrativesDescribeDifferentOriginalImages")))throw new IllegalStateException("invalid_visual_source_analogue_result");
            return result;
        }finally{Arrays.fill(scaled,(byte)0);}
    }
    static String summary(JSONObject result)throws Exception{
        StringBuilder text=new StringBuilder("Local visual–language analogues (descriptions of other source photos, not confirmed content of your image):");
        JSONArray rows=result.getJSONArray("sourceAnalogueCandidates");for(int i=0;i<rows.length();i++){
            JSONObject row=rows.getJSONObject(i);
            text.append("\n• ").append(row.getString("sourceNarrative")).append(" [source image ").append(row.getString("sourceImageId")).append("]");
        }
        text.append("\nSource: Localized Narratives, CC BY 4.0. Similarity indicates a learned comparison, not recognition certainty.");
        JSONObject concepts=result.optJSONObject("currentImageConceptHypotheses");
        if(concepts!=null){
            if(!"asterion.control.owned-current-image-concept-hypotheses/1".equals(concepts.opt("schema"))||!Boolean.FALSE.equals(concepts.opt("verifiedSceneTruthEstablished")))throw new SecurityException("visual_concept_hypothesis_scope");
            JSONArray ranked=concepts.getJSONArray("conceptHypotheses");
            JSONArray order=concepts.optJSONArray("objectiveMentionRanking");
            if(order!=null){java.util.Map<Integer,JSONObject> byIndex=new java.util.HashMap<>();for(int i=0;i<ranked.length();i++){JSONObject row=ranked.getJSONObject(i);byIndex.put(row.getInt("classIndex"),row);}JSONArray ordered=new JSONArray();for(int i=0;i<order.length();i++){JSONObject row=byIndex.get(order.getInt(i));if(row!=null)ordered.put(row);}if(ordered.length()==ranked.length())ranked=ordered;}

            text.append("\n\nPhoto-trained current-image concept hypotheses, not confirmed object identities:");
            for(int i=0;i<Math.min(5,ranked.length());i++){JSONObject row=ranked.getJSONObject(i);text.append("\n• ").append(row.getString("label")).append(" · image score ").append(String.format(java.util.Locale.ROOT,"%.2f",row.getDouble("learnedPositiveScore")));if(!row.isNull("objectiveTextSimilarity"))text.append(" · objective similarity ").append(String.format(java.util.Locale.ROOT,"%.2f",row.getDouble("objectiveTextSimilarity")));}
            text.append("\nObjective ordering learns explicit mentions in human photo narratives. Scores are not verified relevance, scene truth or calibrated probabilities.");
        }
        return text.toString();
    }
}
