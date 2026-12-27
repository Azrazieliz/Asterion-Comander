package com.asterion.control;

import org.json.JSONObject;
import java.nio.charset.StandardCharsets;
import java.util.UUID;

/** An explicitly selected original artifact is read once by the native static
 * analyzer. Only a private authenticated source receipt is retained; raw
 * bytes are never stored as conversational text or executed. */
final class ControlReviewedBinarySource {
    static final String STORAGE_SCHEMA="asterion.control.reviewed-static-artifact-storage/1";
    static final String ENVELOPE_SCHEMA="asterion.control.reviewed-static-artifact-source/1";
    static final String NAME_PREFIX="Static software source: ";
    static final int MAX_BYTES=32<<20;
    private ControlReviewedBinarySource(){}
    static boolean recognized(byte[] b){
        if(b==null||b.length<4)return false;
        return b[0]==0x7f&&b[1]=='E'&&b[2]=='L'&&b[3]=='F'||b[0]=='M'&&b[1]=='Z'||
            b[0]=='d'&&b[1]=='e'&&b[2]=='x'&&b[3]=='\n'||b[0]==0&&b[1]=='a'&&b[2]=='s'&&b[3]=='m'||
            b[0]=='P'&&b[1]=='K'&&b[2]==3&&b[3]==4;
    }
    static ProjectSourceText inspect(String project,String name,byte[] original)throws Exception{
        if(!recognized(original)||original.length>MAX_BYTES)throw new IllegalArgumentException("reviewed_binary_original_extent");
        if(ProjectSourceText.availableHeap()<Math.addExact(32L<<20,Math.multiplyExact(original.length,6L)))
            throw new ProjectSourceText.ResourceLimit("reviewed_binary_analysis_memory");
        final String sha=NexusLibraryProtocol.hash(original),id="binary-source-"+UUID.randomUUID();
        try{
            NativeControlKernel.call(new JSONObject().put("operation","foundation.prepare").put("requestId",id));
            if(Thread.currentThread().isInterrupted())throw new InterruptedException("reviewed_binary_cancelled");
            // No objective-derived reconstruction/action during import. A
            // later owner question may choose relevant exact static roles.
            JSONObject report=NativeControlKernel.callArtifactHost(original,sha,null,"","",id);
            if(!"asterion.control.static-artifact-analysis/1".equals(report.opt("schema"))||!sha.equals(report.opt("originalSha256"))||
                report.optLong("originalBytes",-1)!=original.length||!Boolean.TRUE.equals(report.opt("observedFromOriginalBytes"))||
                !Boolean.FALSE.equals(report.opt("executed"))||!Boolean.FALSE.equals(report.opt("externalEffectsAuthorized"))||report.optJSONObject("analysis")==null)
                throw new SecurityException("reviewed_binary_original_identity");
            JSONObject body=new JSONObject().put("schema",ENVELOPE_SCHEMA).put("actualOriginalArtifactSha256",sha)
                .put("actualOriginalArtifactBytes",original.length).put("actualNativeStaticAnalysis",report)
                .put("originalArtifactExecuted",false).put("rawOriginalArtifactRetained",false).put("externalEffectsAuthorized",false);
            String sealed=ControlAssistantMemory.sealReviewedBinarySource(project,body);
            byte[] receipt=sealed.getBytes(StandardCharsets.UTF_8);
            try{if(receipt.length>8*1024*1024)throw new ProjectSourceText.ResourceLimit("reviewed_binary_receipt_extent");
                String shown=name.length()>130?name.substring(0,130):name;
                return new ProjectSourceText(NAME_PREFIX+shown,receipt);
            }finally{java.util.Arrays.fill(receipt,(byte)0);}
        }finally{try{NativeControlKernel.call(new JSONObject().put("operation","foundation.release").put("requestId",id));}catch(Exception ignored){}}
    }
    static boolean storageReceipt(String text){return text!=null&&text.startsWith("{")&&text.contains("\""+STORAGE_SCHEMA+"\"");}
}
