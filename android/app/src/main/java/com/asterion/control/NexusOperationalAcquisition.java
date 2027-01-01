package com.asterion.control;
import android.os.CancellationSignal;
import org.json.JSONArray;
import org.json.JSONObject;
import java.io.File;
import java.util.UUID;
import java.util.function.BooleanSupplier;

/** Transient native understanding of an actually owner-selected Nexus source.
 * It does not duplicate the Nexus corpus or create retained Knowledge merely
 * because a source read succeeded. No action resolver is used. */
final class NexusOperationalAcquisition {
    interface Reasoner{JSONObject ask(JSONObject request,BooleanSupplier cancelled)throws Exception;}
    private NexusOperationalAcquisition(){}
    static JSONObject askText(NexusOperationalLibraryClient.ReadLease scope,String itemId,String revision,String question,long admittedBytes,CancellationSignal stop,Reasoner nativeReasoner)throws Exception{
        if(question==null||question.isBlank())throw new IllegalArgumentException("original_nexus_source_question_required");
        try(NexusOperationalLibraryClient.VerifiedSource source=scope.read(itemId,revision,stop)){
            JSONObject admitted=source.exactText(admittedBytes),original=admitted.getJSONObject("reviewedSource"),receipt=admitted.getJSONObject("sourceReceipt");String id="nexus-source-"+UUID.randomUUID();
            JSONObject request=new JSONObject().put("operation","cognition.interact").put("text",question).put("language","auto").put("objectiveId",id).put("requestId",id).put("conversation_id",id).put("project","Control").put("reviewedSources",new JSONArray().put(original));
            JSONObject result=nativeReasoner.ask(request,()->!scope.current(stop));scope.requireCurrent(stop);
            JSONObject reviewed=result.optJSONObject("reviewedEvidence"),grounding=result.optJSONObject("grounding");
            JSONArray receipts=reviewed==null?null:reviewed.optJSONArray("sourceReceipts");JSONObject integrated=receipts==null||receipts.length()!=1?null:receipts.optJSONObject(0);
            if(!"volatile-history-disabled".equals(result.opt("retention"))||reviewed==null||reviewed.optInt("sourcesIntegrated")!=1||integrated==null||!original.getString("sourceRoot").equals(integrated.opt("sourceRoot"))||!original.getString("sourceRevision").equals(integrated.opt("sourceRevision"))||!original.getString("sourceSha256").equals(integrated.opt("sourceSha256"))||grounding==null||!Boolean.FALSE.equals(grounding.opt("worldEffectsExecuted")))throw new SecurityException("actual_transient_nexus_source_reasoning_required");
            return new JSONObject().put("schema","asterion.control.nexus-source-understanding/1").put("sourceReceipt",receipt).put("nativeResult",result).put("sourceReadEstablished",true).put("separateRetentionAuthorized",false).put("externalEffectsAuthorized",false);
        }
    }
    static JSONObject inspectNativeKnowledge(NexusOperationalLibraryClient.ReadLease scope,String itemId,String revision,CancellationSignal stop,ControlNativeCognition.Kernel nativeKernel)throws Exception{
        try(NexusOperationalLibraryClient.VerifiedSource source=scope.read(itemId,revision,stop)){
            NexusLibraryProtocol.require("application/x-asterion".equals(source.item.mime),"Original native Asterion Knowledge expected");File exact=source.exactFile();
            JSONObject inspected=inspectPackageIdentity(exact,nativeKernel);scope.requireCurrent(stop);
            NexusLibraryProtocol.require(revision.equals(inspected.opt("revision"))&&(!NexusOperationalLibraryProtocol.nativeRevision(source.item.type)||source.item.type.substring("native.".length()).equals(inspected.opt("profile")))&&Boolean.FALSE.equals(inspected.opt("compute"))&&Boolean.FALSE.equals(inspected.opt("edit"))&&Boolean.FALSE.equals(inspected.opt("tasks")),"Exact native package inspection required");
            return new JSONObject().put("schema","asterion.control.nexus-native-knowledge-observation/1").put("sourceReceipt",source.evidence()).put("nativeInspection",inspected).put("sourceReadEstablished",true).put("contentExecutionAuthorized",false).put("separateRetentionAuthorized",false).put("externalEffectsAuthorized",false);
        }
    }
    static JSONObject inspectPackageIdentity(File exact,ControlNativeCognition.Kernel nativeKernel)throws Exception{
        File canonical=exact.getCanonicalFile();NexusLibraryProtocol.require(canonical.equals(exact)&&canonical.isFile(),"Exact host-reviewed native package required");
        JSONObject opened=nativeKernel.call(new JSONObject().put("operation","foundation.package.open").put("path",canonical.getAbsolutePath()).put("options",new JSONObject().put("inspectUntrusted",true).put("compute",false).put("edit",false)));
        long handle=opened.optLong("handle",0);
        try{if(handle<=0||!Boolean.TRUE.equals(opened.opt("opened"))||!Boolean.FALSE.equals(opened.opt("computeGranted"))||!Boolean.FALSE.equals(opened.opt("editGranted")))throw new SecurityException("Read-only package inspection required");JSONObject identity=nativeKernel.call(new JSONObject().put("operation","foundation.package.request").put("handle",handle).put("request",new JSONObject().put("method","capabilities")));
            NexusLibraryProtocol.require("asterion.native/1".equals(identity.opt("protocol"))&&Boolean.FALSE.equals(identity.opt("compute"))&&Boolean.FALSE.equals(identity.opt("edit"))&&Boolean.FALSE.equals(identity.opt("tasks"))&&NexusLibraryProtocol.sha(identity.optString("revision")),"Exact native package identity inspection required");return identity;
        }finally{if(handle>0)nativeKernel.call(new JSONObject().put("operation","foundation.package.close").put("handle",handle));}
    }

}
