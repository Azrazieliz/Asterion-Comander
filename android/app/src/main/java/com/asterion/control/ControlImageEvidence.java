package com.asterion.control;

import org.json.JSONArray;
import org.json.JSONObject;
import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;

/** Typed exact sample evidence for the shared native workspace.
 * No pixels or original image permission are retained in this representation. */
final class ControlImageEvidence {
    private ControlImageEvidence(){}
    private static String sha(String text)throws Exception{
        // HexFormat is not available on all supported Android API levels.
        byte[] digest=MessageDigest.getInstance("SHA-256").digest(text.getBytes(StandardCharsets.UTF_8));
        StringBuilder out=new StringBuilder(64);
        for(byte b:digest)out.append(String.format(java.util.Locale.ROOT,"%02x",b&255));
        return out.toString();
    }
    private static JSONObject observed(String root,String identity,String predicate,JSONArray arguments)throws Exception{
        return new JSONObject().put("id",root+":"+identity).put("atom",new JSONObject().put("predicate",predicate)
            .put("arguments",arguments).put("negative",false)).put("epistemic","observed").put("sources",new JSONArray().put(root));
    }
    private static String region(String root,int first){return root+":region:"+first;}
    private static void relation(JSONArray facts,String root,String predicate,Object... values)throws Exception{
        JSONArray arguments=new JSONArray(java.util.Arrays.asList(values));
        facts.put(observed(root,predicate+":"+sha(arguments.toString()),predicate,arguments));
    }
    static JSONObject source(String pin,int originalWidth,int originalHeight,int width,int height,
                             ControlImageMeasurements.Result measured)throws Exception{
        if(measured==null||width<1||height<1||width>originalWidth||height>originalHeight)throw new IllegalArgumentException("invalid_measured_frame");
        String root="reviewed-image:"+pin,body=ControlImageMeasurements.bindFrameEvidence(measured.evidence(),pin)+"\n"+measured.answer();
        JSONArray facts=new JSONArray().put(observed(root,"width","width",new JSONArray().put(root).put(originalWidth)))
            .put(observed(root,"height","height",new JSONArray().put(root).put(originalHeight)))
            .put(observed(root,"sample_width","sample_width",new JSONArray().put(root).put(width)))
            .put(observed(root,"sample_height","sample_height",new JSONArray().put(root).put(height)));
        // Each actual frame is its own entity, not a conflict over one anonymous image.
        java.util.HashSet<Integer> regions=new java.util.HashSet<>();int rank=0;
        for(ControlImageMeasurements.Observation observation:measured.observations()){
            JSONArray arguments=new JSONArray().put(root);
            for(Object value:observation.values())arguments.put(value);
            facts.put(observed(root,observation.predicate()+":"+sha(arguments.toString()),observation.predicate(),arguments));
            if("sample_connected_color_region".equals(observation.predicate())&&observation.values().size()==8&&
                observation.values().get(0) instanceof Integer first&&regions.add(first)){
                // Source-local entity identity and relational projection.
                // Region labels are measured graph nodes, not recognized objects.
                String entity=region(root,first),label="region "+(++rank);
                relation(facts,root,"image_region",root,entity);
                relation(facts,root,"region_label",entity,label);
                relation(facts,root,"alias_of",label,entity);
                relation(facts,root,"alias_of","region-"+rank,entity);
                relation(facts,root,"has_color",entity,observation.values().get(7));
                relation(facts,root,"pixel_count",entity,observation.values().get(1));
            }
        }
        // Keep the exact numerical evidence above, and additionally expose
        // ordinary binary relations to the existing native semantic reasoner.
        for(ControlImageMeasurements.Observation observation:measured.observations()){
            String predicate=switch(observation.predicate()){
                case "sample_region_strictly_left_of"->"left_of";
                case "sample_region_strictly_above"->"above";
                case "sample_region_bounds_enclose"->"bounds_enclose";
                case "sample_region_boundary_adjacency"->"adjacent_to";
                default->"";
            };
            if(predicate.isEmpty()||observation.values().size()<2||!(observation.values().get(0) instanceof Integer a)||
                !(observation.values().get(1) instanceof Integer b)||a.equals(b)||!regions.contains(a)||!regions.contains(b))continue;
            String one=region(root,a),two=region(root,b);relation(facts,root,predicate,one,two);
            if("adjacent_to".equals(predicate))relation(facts,root,predicate,two,one);
        }
        return new JSONObject().put("sourceRoot",root).put("sourceRevision",pin)
            .put("sourceSha256",sha(body)).put("kind","local-image-measurement").put("text",body).put("facts",facts);
    }
}
