package com.asterion.control;

import android.content.Context;
import org.json.*;
import java.util.LinkedHashSet;

/** Durable native acquisition from exact original fit and independently
 * observed assessment sources. Each renewable quantum reconstructs current
 * source/operator scope; no raw source bodies are copied into the Work
 * request. The acquired candidate remains separate from project retention. */
final class ControlCompetenceAcquisitionWork {
    static final String OP="cognition.integration.project_competence.acquire_work";
    static final String AUTH="asterion.control.owner-reviewed-project-competence-acquisition/1";
    private ControlCompetenceAcquisitionWork(){}
    private static String pin(JSONObject x)throws Exception{return ControlCognitiveTasks.requestSha256(x);}
    private static boolean sha(String p){return p!=null&&p.matches("[0-9a-f]{64}");}
    private static JSONArray unique(JSONArray a)throws Exception{
        LinkedHashSet<String> ids=new LinkedHashSet<>();for(int i=0;i<a.length();i++){
            String x=a.getString(i);if(x.isBlank()||!ids.add(x))throw new SecurityException("Exact distinct original source identities required.");
        }return new JSONArray(ids);
    }
    static JSONArray sourceRefs(ControlCognitiveStore store,String project,JSONArray refs)throws Exception{
        if(refs.length()==0||refs.length()>16)throw new SecurityException("Select bounded actual original acquisition source references.");
        JSONArray out=new JSONArray();
        for(int i=0;i<refs.length();i++){
            JSONObject row=refs.getJSONObject(i);String kind=row.getString("kind");JSONObject x=new JSONObject().put("kind",kind);
            if("document".equals(kind))x.put("source",ControlDocumentObjectiveWork.scope(store,row.getJSONObject("source"),project));
            else if(java.util.Set.of("contract","repository-work","laboratory-work","source-experience",ControlProjectCompilerContinuation.REVISION_STUDY_KIND,ControlOriginalRelationStudySources.KIND).contains(kind)){
                String p=row.getString("resultPin");if(!sha(p))throw new SecurityException("Exact original source Work result required.");
                x.put("taskId",row.getString("taskId")).put("resultPin",p);
                if("laboratory-work".equals(kind)||ControlOriginalRelationStudySources.KIND.equals(kind))x.put("originalPointer",row.getString("originalPointer"));
            }else if("typed-partner-outcome".equals(kind)){
                String p=row.getString("scopeDigest");if(!sha(p))throw new SecurityException("Exact selected original provider outcome required.");
                x.put("package",row.getString("package")).put("requestId",row.getString("requestId")).put("scopeDigest",p)
                    .put("fieldDigests",unique(row.getJSONArray("fieldDigests")));
            }else throw new SecurityException("Unknown original acquisition evidence source.");
            out.put(x);
        }
        return out;
    }
    static JSONObject review(Context app,ControlCognitiveTasks tasks,ControlCognitiveStore store,ControlNativeCognition cognition,
            String project,String conversation,JSONObject originalGoalDraft,JSONObject selectedGap,JSONArray selectedSources,
            JSONArray fitSourceIds,JSONArray evaluationSourceIds,JSONArray operatorSourceIds,String scopeDigest,String mappingDigest,
            ControlNativeCognition.Kernel call)throws Exception{
        if(project.isBlank()||conversation.isBlank()||!sha(scopeDigest)||!sha(mappingDigest))
            throw new SecurityException("Exact original missing competence mapping review required.");
        JSONArray sources=sourceRefs(store,project,selectedSources),fit=unique(fitSourceIds),eval=unique(evaluationSourceIds),operators=unique(operatorSourceIds);
        JSONObject preview=ControlGoalWorkflowSynthesis.acquireCompetence(app,tasks,store,cognition,project,conversation,originalGoalDraft,selectedGap,
            sources,fit,eval,operators,null,null,null,call);
        if(!"review-original-competence-acquisition".equals(preview.optString("state"))||!scopeDigest.equals(preview.optString("scopeDigest"))||
            !Boolean.FALSE.equals(preview.opt("externalEffectsAuthorized"))||!Boolean.FALSE.equals(preview.opt("activationAuthorized")))
            throw new SecurityException("Original independently assessed competence mapping changed.");
        boolean found=false;JSONArray choices=preview.getJSONArray("choices");
        for(int i=0;i<choices.length();i++)if(mappingDigest.equals(choices.getJSONObject(i).optString("mappingDigest")))found=true;
        if(!found)throw new SecurityException("Select exact current original source-role mapping.");
        JSONObject scope=new JSONObject().put("schema",AUTH).put("project",project).put("conversation",conversation)
            .put("originalGoalDraft",originalGoalDraft).put("selectedGap",selectedGap==null?JSONObject.NULL:selectedGap)
            .put("reviewedSourceRefs",sources).put("fitSourceIds",fit).put("evaluationSourceIds",eval).put("operatorSourceIds",operators)
            .put("acquisitionScopeDigest",scopeDigest).put("mappingDigest",mappingDigest)
            .put("retainedOperatorCorpusPin",preview.getString("actualRetainedOperatorCorpusPin"))
            .put("sourceDependencies",preview.getJSONArray("sourceDependencies")).put("hostEvidenceTaskDependencies",preview.getJSONArray("hostEvidenceTaskDependencies"))
            .put("candidateActivationAuthorized",false).put("externalEffectsAuthorized",false).put("rawOriginalSourceBodiesCopiedIntoRequest",false);
        return scope.put("reviewDigest",pin(scope));
    }
    private static JSONObject request(JSONObject scope)throws Exception{
        return new JSONObject().put("operation",OP).put("hostCompetenceAcquisitionAuthority",AUTH).put("reviewedCompetenceAcquisition",scope)
            .put("project",scope.getString("project")).put("conversation_id",scope.getString("conversation"))
            .put("sourceDependencies",scope.getJSONArray("sourceDependencies")).put("hostEvidenceTaskDependencies",scope.getJSONArray("hostEvidenceTaskDependencies"))
            .put("memory_bytes",512L<<20);
    }
    static JSONObject admit(Context app,ControlCognitiveTasks tasks,ControlCognitiveStore store,ControlNativeCognition cognition,JSONObject scope,
                            ControlNativeCognition.Kernel call)throws Exception{
        JSONObject fresh=review(app,tasks,store,cognition,scope.getString("project"),scope.getString("conversation"),scope.getJSONObject("originalGoalDraft"),
            scope.optJSONObject("selectedGap"),scope.getJSONArray("reviewedSourceRefs"),scope.getJSONArray("fitSourceIds"),scope.getJSONArray("evaluationSourceIds"),
            scope.getJSONArray("operatorSourceIds"),scope.getString("acquisitionScopeDigest"),scope.getString("mappingDigest"),call);
        if(!pin(fresh).equals(pin(scope)))throw new SecurityException("Exact original competence acquisition Work review changed.");
        return request(fresh);
    }
    static void requireAdmitted(JSONObject req)throws Exception{
        JSONObject scope=req.getJSONObject("reviewedCompetenceAcquisition"),unsigned=new JSONObject(scope.toString());String expected=unsigned.getString("reviewDigest");unsigned.remove("reviewDigest");
        if(!AUTH.equals(scope.optString("schema"))||!expected.equals(pin(unsigned))||!pin(request(scope)).equals(pin(req)))
            throw new SecurityException("Exact admitted original competence acquisition request changed.");
    }
    static JSONObject quantum(Context app,ControlCognitiveTasks tasks,ControlCognitiveStore store,ControlNativeCognition cognition,
                              JSONObject req,ControlNativeCognition.Kernel call)throws Exception{
        if(!OP.equals(req.optString("operation"))||!AUTH.equals(req.optString("hostCompetenceAcquisitionAuthority")))
            throw new SecurityException("Original independently sourced competence Work authority required.");
        JSONObject scope=req.getJSONObject("reviewedCompetenceAcquisition"),stable=new JSONObject(req.toString());
        for(String k:new String[]{"requestId","grant","memoryBytes","checkpoint"})stable.remove(k);
        requireAdmitted(stable);
        JSONObject result=ControlGoalWorkflowSynthesis.acquireCompetence(app,tasks,store,cognition,scope.getString("project"),scope.getString("conversation"),
            scope.getJSONObject("originalGoalDraft"),scope.optJSONObject("selectedGap"),scope.getJSONArray("reviewedSourceRefs"),scope.getJSONArray("fitSourceIds"),
            scope.getJSONArray("evaluationSourceIds"),scope.getJSONArray("operatorSourceIds"),scope.getString("acquisitionScopeDigest"),scope.getString("mappingDigest"),
            req.optJSONObject("checkpoint"),call);
        if(!scope.getString("retainedOperatorCorpusPin").equals(result.getString("actualRetainedOperatorCorpusPin"))||
            !result.getJSONArray("sourceDependencies").toString().equals(scope.getJSONArray("sourceDependencies").toString())||
            !result.getJSONArray("hostEvidenceTaskDependencies").toString().equals(scope.getJSONArray("hostEvidenceTaskDependencies").toString())||
            !Boolean.FALSE.equals(result.opt("externalEffectsAuthorized"))||!Boolean.FALSE.equals(result.opt("activationAuthorized")))
            throw new SecurityException("Original independently sourced competence Work scope changed.");
        return result.put("hostOriginalCompetenceSourcesRevalidated",true).put("reviewedCompetenceAcquisitionScopeDigest",scope.getString("reviewDigest"))
            .put("candidateActivationAuthorized",false).put("complete",!"suspended".equals(result.optString("state")))
            .put("objectiveComplete",false);
    }
}
