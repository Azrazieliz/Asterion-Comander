package com.asterion.control;

import org.json.JSONArray;
import org.json.JSONObject;
import java.nio.charset.StandardCharsets;

/** Owner-selected private original CSV, consumed by the existing native
 * scientific table acquisition/discovery mechanism. No copied source in the
 * admitted request, no new independent measurement or automatic activation. */
final class ControlScientificTableWork {
    static final String OP="cognition.integration.original_scientific_table.work";
    static final String NATIVE="cognition.science.discover_table";
    static final String AUTH="asterion.control.owner-reviewed-scientific-table/1";
    private ControlScientificTableWork(){}
    static JSONObject review(ControlCognitiveStore store,String project,JSONObject selected,String objective,String sourceColumn,boolean independent)throws Exception{
        if(!independent||objective==null||objective.isBlank()||objective.getBytes(StandardCharsets.UTF_8).length>16384||
           sourceColumn==null||sourceColumn.length()>256)throw new IllegalArgumentException("Need an original predictive objective and independently acquired row declaration");
        JSONObject source=ControlDocumentObjectiveWork.scope(store,selected,project);
        long extent=store.reviewedProjectSourceUtf8Extent(source);
        if(extent<=0)throw new IllegalArgumentException("Need a nonempty original measurement table");
        JSONObject reviewed=new JSONObject().put("schema",AUTH).put("project",project).put("source",source).put("sourceUtf8Bytes",extent)
            .put("objective",objective).put("sourceColumn",sourceColumn).put("rowSourcesDeclaredIndependent",true)
            .put("externalEffectsAuthorized",false).put("automaticSkillAdmission",false);
        return reviewed.put("reviewDigest",ControlCognitiveTasks.requestSha256(reviewed));
    }
    static void current(ControlCognitiveStore store,JSONObject reviewed)throws Exception{
        JSONObject source=reviewed.getJSONObject("source");
        JSONObject expectedScope=ControlDocumentObjectiveWork.scope(store,source,reviewed.getString("project"));
        JSONObject body=new JSONObject(reviewed.toString());String digest=body.getString("reviewDigest");body.remove("reviewDigest");
        if(!AUTH.equals(reviewed.opt("schema"))||reviewed.getLong("sourceUtf8Bytes")<=0||
            !Boolean.TRUE.equals(reviewed.opt("rowSourcesDeclaredIndependent"))||!Boolean.FALSE.equals(reviewed.opt("externalEffectsAuthorized"))||
            !Boolean.FALSE.equals(reviewed.opt("automaticSkillAdmission"))||
            !ControlCognitiveTasks.requestSha256(expectedScope).equals(ControlCognitiveTasks.requestSha256(source))||
            !digest.equals(ControlCognitiveTasks.requestSha256(body)))throw new SecurityException("Exact original table review changed");
    }
    /** The native CSV parser uses one third of its admitted memory with
     * a measured input extent multiplier of 16. The host gives one fourth
     * of its physical reservation to native Work. No arbitrary row limit. */
    static long reservation(JSONObject request,long base)throws Exception{
        long bytes=request.getJSONObject("reviewedScientificTable").getLong("sourceUtf8Bytes");
        if(bytes<=0)throw new IllegalArgumentException("Original table extent required");
        return Math.addExact(base,Math.multiplyExact(bytes,192L));
    }
    static JSONObject admit(ControlCognitiveStore store,JSONObject reviewed)throws Exception{
        current(store,reviewed);
        return new JSONObject().put("operation",OP).put("hostScientificTableAuthority",AUTH)
            .put("project",reviewed.getString("project")).put("reviewedScientificTable",reviewed)
            .put("sourceDependencies",new JSONArray().put(reviewed.getJSONObject("source").getString("sourceRoot")));
    }
    static JSONObject quantum(ControlCognitiveStore store,JSONObject request,ControlNativeCognition.Kernel call)throws Exception{
        JSONObject review=request.getJSONObject("reviewedScientificTable"),scope=review.getJSONObject("source");
        if(!OP.equals(request.opt("operation"))||!AUTH.equals(request.opt("hostScientificTableAuthority"))||
            !review.getString("project").equals(request.opt("project")))throw new SecurityException("Exact owner-reviewed scientific original required");
        current(store,review);
        String root=scope.getString("sourceRoot"),revision=scope.getString("sourceRevision"),sha=scope.getString("sourceSha256");
        long extent=review.getLong("sourceUtf8Bytes");
        JSONObject grant=request.optJSONObject("grant");long nativeMemory=grant==null?0:grant.optLong("memoryBytes");
        if(nativeMemory/3/16<extent)throw new ProjectSourceText.ResourceLimit("Original scientific table exceeds actual native parser memory grant");
        ProjectSourceText.admitWholeSource(extent);
        JSONObject original=store.sourceSnapshot(root);if(original==null)throw new SecurityException("Exact original CSV revoked");
        String source=original.getString("text");byte[] bytes=source.getBytes(StandardCharsets.UTF_8);
        try{
            if(bytes.length!=extent||!revision.equals(original.opt("revision"))||!sha.equals(original.opt("sha256"))||!sha.equals(NexusLibraryProtocol.hash(bytes)))
                throw new SecurityException("Exact original CSV changed");
        }finally{java.util.Arrays.fill(bytes,(byte)0);}
        // The native API distinguishes the objective's identity from the
        // physical table root and the observed per-row source identities.
        String objectiveRoot="owner-scientific-objective:"+review.getString("reviewDigest");
        JSONObject nativeRequest=new JSONObject().put("operation",NATIVE).put("sourceRoot",objectiveRoot)
            .put("tableRoot",root).put("objective",review.getString("objective")).put("tableCsv",source)
            .put("rowSourcesDeclaredIndependent",true).put("contractOnly",false).put("proposeReusableSkill",false)
            .put("grant",grant);
        if(!review.getString("sourceColumn").isBlank())nativeRequest.put("sourceColumn",review.getString("sourceColumn"));
        JSONObject result=call.call(nativeRequest);current(store,review);
        if(!"asterion.control.native-scientific-table-contract/1".equals(result.opt("schema"))||
           !root.equals(result.opt("tableRoot"))||!objectiveRoot.equals(result.opt("sourceRoot"))||
           !NexusLibraryProtocol.sha(result.optString("exactTableDigest"))||!Boolean.FALSE.equals(result.opt("externalEffectsAuthorized")))
            throw new SecurityException("Native scientific result identity changed");
        String state=result.getString("state");
        if(!"scientific-source-contract-unresolved".equals(state)&&!review.getString("objective").equals(result.opt("originalObjective")))
            throw new SecurityException("Native original scientific objective changed");
        JSONObject discovery=result.optJSONObject("actualScientificDiscovery"),investigation=discovery==null?null:discovery.optJSONObject("independentInvestigation");
        boolean assessed="native-scientific-source-contract-and-discovery-completed".equals(state)&&
            investigation!=null&&Boolean.TRUE.equals(investigation.opt("computationComplete"))&&
            Boolean.FALSE.equals(discovery.opt("physicalExperimentExecuted"))&&Boolean.FALSE.equals(discovery.opt("causalClaim"))&&
            Boolean.FALSE.equals(discovery.opt("externalEffectsAuthorized"))&&Boolean.FALSE.equals(discovery.opt("publicationAuthorized"));
        if("native-scientific-source-contract-and-discovery-completed".equals(state)&&!assessed)
            throw new SecurityException("Native scientific assessment contract changed");
        return new JSONObject().put("schema","asterion.control.reviewed-scientific-table-result/1").put("state",state)
            .put("complete",true).put("objectiveComplete",false).put("externalEffectsAuthorized",false)
            .put("originalSourceRoot",root).put("originalSourceRevision",revision).put("originalSourceSha256",sha)
            .put("originalObjective",review.getString("objective")).put("hostExactOriginalSourceRevalidated",true)
            .put("actualNativeInvestigationComplete",assessed).put("nativeResult",result);
    }
    static String preview(JSONObject result){
        if(result==null||!"asterion.control.reviewed-scientific-table-result/1".equals(result.opt("schema"))||
            !Boolean.TRUE.equals(result.opt("hostExactOriginalSourceRevalidated")))return null;
        JSONObject nativeResult=result.optJSONObject("nativeResult");if(nativeResult==null)return null;
        StringBuilder text=new StringBuilder("Original measurement table\n").append(result.optString("originalObjective"));
        if(Boolean.TRUE.equals(result.opt("actualNativeInvestigationComplete"))){
            JSONObject discovery=nativeResult.optJSONObject("actualScientificDiscovery"),
                investigation=discovery==null?null:discovery.optJSONObject("independentInvestigation"),
                assessment=investigation==null?null:investigation.optJSONObject("assessment");
            JSONArray posterior=assessment==null?null:assessment.optJSONArray("posterior");
            text.append("\nNative comparison completed. Models evaluated: ").append(discovery==null?0:discovery.optInt("modelStructuresEvaluated"));
            if(posterior!=null)for(int i=0;i<posterior.length();i++){JSONObject h=posterior.optJSONObject(i);if(h!=null)text.append("\n").append(h.optString("hypothesis")).append(": conditional posterior ").append(h.optString("probability"));}
            if(assessment!=null)text.append("\nOriginal assessment measurements processed: ").append(assessment.optInt("measurementsProcessed"));
        }else text.append("\nNot established: ").append(nativeResult.optString("unresolvedReason","Native investigation remains incomplete."));
        text.append("\nSource SHA-256: ").append(result.optString("originalSourceSha256"))
            .append("\nSource independence is owner-declared. No new physical experiment, causal proof, activated skill or external effect. Open Exact evidence for original observations, hypotheses and conditional assessment.");
        return text.toString();
    }
}
