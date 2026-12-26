package com.asterion.control;

import java.security.MessageDigest;
import java.util.Arrays;

import java.util.function.BooleanSupplier;
import org.json.JSONArray;
import org.json.JSONObject;

/** A bounded original-pixel projection to the owned automatic scene graph.
 * Candidate visual meanings remain hypotheses, not a basis for device actions. */
final class ControlVisualSceneEvidence {
    private static final int MAX_SIDE=384;
    private ControlVisualSceneEvidence(){}
    static boolean applicable(ControlVisualLayoutModel.Result layout,String objective){
        // Original full-scene held qualification is still weak. Keep this
        // candidate available for explicit scene-structure exploration,
        // never automatically substitute its hypotheses for factual vision.
        String lower=objective==null?"":objective.toLowerCase(java.util.Locale.ROOT);
        return lower.contains("scene graph")||lower.contains("scene hypotheses")||lower.contains("visual hypotheses")||lower.contains("possible visual relationships");
    }
    private static void check(BooleanSupplier cancelled)throws InterruptedException{if(cancelled!=null&&cancelled.getAsBoolean())throw new InterruptedException("visual_scene_cancelled");}
    static JSONObject inspect(int width,int height,byte[] rgb,BooleanSupplier cancelled)throws Exception{
        if(width<1||height<1||(long)width*height*3!=rgb.length)throw new IllegalArgumentException("invalid_scene_raster");
        double scale=Math.min(1.0,(double)MAX_SIDE/Math.max(width,height));int w=Math.max(1,(int)Math.round(width*scale)),h=Math.max(1,(int)Math.round(height*scale));
        byte[] sample=new byte[w*h*3];try{
            for(int y=0;y<h;y++){check(cancelled);int top=y*height/h,bottom=Math.max(top+1,(y+1)*height/h);
                for(int x=0;x<w;x++){int left=x*width/w,right=Math.max(left+1,(x+1)*width/w);long[] sums=new long[3];long n=0;
                    for(int sy=top;sy<bottom;sy++)for(int sx=left;sx<right;sx++){int i=(sy*width+sx)*3;for(int c=0;c<3;c++)sums[c]+=rgb[i+c]&255;n++;}
                    int out=(y*w+x)*3;for(int c=0;c<3;c++)sample[out+c]=(byte)Math.round((double)sums[c]/n);
                }
            }
            StringBuilder digest=new StringBuilder(64);for(byte b:MessageDigest.getInstance("SHA-256").digest(sample))digest.append(String.format(java.util.Locale.ROOT,"%02x",b&255));String hash=digest.toString();JSONArray pixels=new JSONArray();for(byte b:sample)pixels.put(b&255);
            JSONObject request=new JSONObject().put("operation","cognition.vision.embedded_scene_graph").put("width",w).put("height",h).put("rgb",pixels).put("regionLimit",16).put("sourceRelativeLocalization",true).put("graphNodeLimit",8).put("graphEdgeLimit",8).put("classChoices",3).put("grant",new JSONObject().put("memoryBytes",192L<<20));
            JSONObject result=NativeControlKernel.call(request);check(cancelled);
            if(!"asterion.control.owned-automatic-consistent-scene-graph/1".equals(result.opt("schema"))||!hash.equals(result.optString("originalRasterSha256"))||!Boolean.FALSE.equals(result.opt("verifiedSceneTruthEstablished"))||!Boolean.FALSE.equals(result.opt("externalModel")))throw new SecurityException("visual_scene_sample_identity_or_scope");
            result.put("sampleProjection",new JSONObject().put("decodedFrameWidth",width).put("decodedFrameHeight",height).put("sampleWidth",w).put("sampleHeight",h).put("method","original_integer_area_average"));return result;
        }finally{Arrays.fill(sample,(byte)0);}
    }
    static String appendToReviewedSource(JSONObject reviewed,JSONObject scene)throws Exception{
        if(scene==null||!"asterion.control.owned-automatic-consistent-scene-graph/1".equals(scene.opt("schema")))return "";
        if(!Boolean.FALSE.equals(scene.opt("verifiedSceneTruthEstablished"))||!Boolean.FALSE.equals(scene.opt("externalModel")))throw new SecurityException("visual_scene_hypothesis_scope");
        String root=reviewed.getString("sourceRoot");if(!root.startsWith("reviewed-image:"))throw new SecurityException("visual_scene_requires_exact_image");
        JSONArray facts=reviewed.getJSONArray("facts");JSONObject structure=scene.optJSONObject("actualSourceObjectStructure");boolean structured=false;
        if(structure!=null){JSONObject projection=scene.getJSONObject("sampleProjection");JSONArray extent=structure.getJSONArray("actualSourceRasterExtent");
            if(!"asterion.control.source-object-structure/1".equals(structure.opt("schema"))||!scene.getString("originalRasterSha256").equals(structure.optString("actualSourceRasterSha256"))||extent.length()!=2||extent.getInt(0)!=projection.getInt("sampleWidth")||extent.getInt(1)!=projection.getInt("sampleHeight")||!Boolean.TRUE.equals(structure.opt("sourcePixelsOnlyNoLetterboxOrArtificialPadding"))||!Boolean.FALSE.equals(structure.opt("physicalSceneTruthEstablished")))throw new SecurityException("visual_source_part_structure_scope");
            JSONObject structuralGraph=new JSONObject(structure.toString()).put("sampleProjection",projection);
            facts.put(new JSONObject().put("id",root+":source-object-structure").put("atom",new JSONObject().put("predicate","image_original_source_object_structure").put("arguments",new JSONArray().put(root).put(structuralGraph)).put("negative",false)).put("epistemic","hypothesis").put("sources",new JSONArray().put(root)));structured=true;
        }
        if(!"ranked".equals(scene.opt("state")))return structured?"\n\nLocal source region structure was measured, but class relationships remain unresolved.":"";
        if(!Boolean.TRUE.equals(scene.opt("exactGlobalDiscreteAssignment"))||!Boolean.FALSE.equals(scene.opt("relationshipExistsEstablished")))throw new SecurityException("visual_scene_hypothesis_scope");
        JSONArray nodes=scene.getJSONArray("nodes"),edges=scene.getJSONArray("edges");
        JSONObject graph=new JSONObject().put("nodes",nodes).put("edges",edges).put("sourceModelDigest",scene.getString("sourceModelDigest")).put("sampleRasterSha256",scene.getString("originalRasterSha256")).put("originalRasterSha256",scene.getString("originalRasterSha256")).put("sampleProjection",scene.getJSONObject("sampleProjection"))
            .put("exactGlobalDiscreteAssignment",true).put("globalRelativeLogScore",scene.getDouble("globalRelativeLogScore")).put("independentConsistentBaselineLogScore",scene.getDouble("independentConsistentBaselineLogScore")).put("sourceModelAssessment",scene.getJSONObject("sourceModelAssessment"));
        facts.put(new JSONObject().put("id",root+":owned-visual-scene-graph").put("atom",new JSONObject().put("predicate","image_consistent_scene_graph_hypothesis").put("arguments",new JSONArray().put(root).put(graph)).put("negative",false)).put("epistemic","hypothesis").put("sources",new JSONArray().put(root)));
        StringBuilder summary=new StringBuilder("\n\nOwned-model scene relationship hypotheses (not confirmed image content):");
        for(int i=0;i<Math.min(5,edges.length());i++){JSONObject e=edges.getJSONObject(i);summary.append("\n• ").append(e.optString("subjectLabel","unidentified region")).append(' ').append(e.optString("relation","related to")).append(' ').append(e.optString("objectLabel","unidentified region"));}
        summary.append("\nThe selected region labels are jointly consistent under the learned candidate model; neither object identity nor relationship existence is established.");return summary.toString();
    }

}
