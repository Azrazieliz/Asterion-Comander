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
    static JSONObject source(String pin,int originalWidth,int originalHeight,int width,int height,
                             ControlImageMeasurements.Result measured)throws Exception{
        if(measured==null||width<1||height<1||width>originalWidth||height>originalHeight)throw new IllegalArgumentException("invalid_measured_frame");
        String root="reviewed-image:"+pin,body=ControlImageMeasurements.bindFrameEvidence(measured.evidence(),pin)+"\n"+measured.answer();
        JSONArray facts=new JSONArray().put(observed(root,"width","width",new JSONArray().put(root).put(originalWidth)))
            .put(observed(root,"height","height",new JSONArray().put(root).put(originalHeight)))
            .put(observed(root,"sample_width","sample_width",new JSONArray().put(root).put(width)))
            .put(observed(root,"sample_height","sample_height",new JSONArray().put(root).put(height)));
        // Each actual frame is its own entity, not a conflict over one anonymous image.
        for(ControlImageMeasurements.Observation observation:measured.observations()){
            JSONArray arguments=new JSONArray().put(root);
            for(Object value:observation.values())arguments.put(value);
            facts.put(observed(root,observation.predicate()+":"+sha(arguments.toString()),observation.predicate(),arguments));
        }
        return new JSONObject().put("sourceRoot",root).put("sourceRevision",pin)
            .put("sourceSha256",sha(body)).put("kind","local-image-measurement").put("text",body).put("facts",facts);
    }
}
