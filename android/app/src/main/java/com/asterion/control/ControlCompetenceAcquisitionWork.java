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
            else if(java.util.Set.of("contract","repository-work","laboratory-work","source-experience","public-research-document",ControlProjectCompilerContinuation.REVISION_STUDY_KIND,ControlOriginalRelationStudySources.KIND,ControlFailedCompetenceOperatorSource.KIND).contains(kind)){
                String p=row.getString("resultPin");if(!sha(p))throw new SecurityException("Exact original source Work result required.");
                x.put("taskId",row.getString("taskId")).put("resultPin",p);
                if("laboratory-work".equals(kind)||ControlOriginalRelationStudySources.KIND.equals(kind))x.put("originalPointer",row.getString("originalPointer"));
                if("public-research-document".equals(kind))x.put("originalSourceRoot",row.getString("originalSourceRoot"));
            }else if("typed-partner-outcome".equals(kind)){
                String p=row.getString("scopeDigest");if(!sha(p))throw new SecurityException("Exact selected original provider outcome required.");
                x.put("package",row.getString("package")).put("requestId",row.getString("requestId")).put("scopeDigest",p)
                    .put("fieldDigests",unique(row.getJSONArray("fieldDigests")));
            }else throw new SecurityException("Unknown original acquisition evidence source.");
            out.put(x);
        }
        return out;
    }
    static boolean supportsRevision(JSONObject full){
        if(!Boolean.TRUE.equals(full.opt("hostOriginalCompetenceSourcesRevalidated"))||!Boolean.TRUE.equals(full.opt("complete"))||!Boolean.FALSE.equals(full.opt("externalEffectsAuthorized")))return false;
        JSONObject r=full.optJSONObject("nativeContinuationResult");if(r==null)r=full;
        if("original-goal-study-component-acquisition-unqualified".equals(r.opt("state")))r=r.optJSONObject("nextOriginalStudyRequirement");
        return r!=null&&"competence-independent-evaluation-failed".equals(r.opt("state"))&&r.optJSONObject("failureLearningReceipt")!=null;
    }
    record PriorFailure(JSONObject reference,JSONObject receipt,JSONObject goalDraft,JSONObject selectedGap,JSONArray sourceDependencies,JSONArray taskDependencies){}
    /** Exact settled earlier failed native assessment selected by the owner.
     * No previous fit/holdout body or executable is persisted in the new request. */
    static PriorFailure priorFailure(ControlCognitiveTasks tasks,String project,String conversation,JSONObject selected)throws Exception{
        if(selected==null)return null;String id=selected.getString("taskId"),resultPin=selected.getString("resultPin");
        if(id.isBlank()||!sha(resultPin)||!tasks.reviewedResultCurrent(id,resultPin,project,conversation))throw new SecurityException("Original failed competence Work changed.");
        JSONObject task=tasks.task(id),request=task.getJSONObject("request"),full=task.getJSONObject("result"),result=full.optJSONObject("nativeContinuationResult");if(result==null)result=full;
        if(!pin(full).equals(resultPin)||!Boolean.TRUE.equals(full.opt("hostOriginalCompetenceSourcesRevalidated"))||!Boolean.TRUE.equals(full.opt("complete"))||!Boolean.FALSE.equals(full.opt("externalEffectsAuthorized")))throw new SecurityException("The selected Work does not contain a host-qualified settled failed assessment.");
        JSONObject goal,gap=null,failed;
        if(OP.equals(request.opt("operation"))&&"competence-independent-evaluation-failed".equals(result.opt("state"))){
            requireAdmitted(request);JSONObject scope=request.getJSONObject("reviewedCompetenceAcquisition");goal=scope.getJSONObject("originalGoalDraft");gap=scope.optJSONObject("selectedGap");failed=result;
        }else if(ControlGoalLearningCycleWork.OP.equals(request.opt("operation"))&&"original-goal-study-component-acquisition-unqualified".equals(result.opt("state"))&&Boolean.TRUE.equals(full.opt("hostWholeGoalLearningStudySourcePartitionsRevalidated"))){
            ControlGoalLearningCycleWork.requireAdmitted(request);goal=result.getJSONObject("originalGoalDraft");failed=result.getJSONObject("nextOriginalStudyRequirement");
            if(!"competence-independent-evaluation-failed".equals(failed.opt("state")))throw new SecurityException("No actual failed independent component assessment in this Work.");
            JSONObject obligation=failed.getJSONObject("failureLearningReceipt").getJSONObject("body").getJSONObject("originalStableRoleObligation"),consumer=obligation.optJSONObject("originalConsumerContract");
            if(consumer!=null){JSONArray missing=goal.getJSONObject("body").optJSONArray("missingEvidence"),nodes=goal.getJSONObject("body").optJSONArray("nodes");if(missing!=null&&nodes!=null)for(int i=0;i<missing.length();i++){JSONObject m=missing.getJSONObject(i);if(!consumer.optString("inputPath").equals(m.opt("inputPath")))continue;for(int j=0;j<nodes.length();j++){JSONObject n=nodes.getJSONObject(j);if(m.optString("node").equals(n.opt("id"))&&consumer.optString("capabilityDigest").equals(n.opt("capabilityDigest"))){if(gap!=null)throw new SecurityException("Ambiguous original failed component role.");gap=new JSONObject().put("node",m.getString("node")).put("inputPath",m.getString("inputPath"));}}}
                if(gap==null)throw new SecurityException("Exact original failed component role unavailable.");}
        }else throw new SecurityException("Select actual earlier failed native competence Work.");
        JSONObject receipt=failed.getJSONObject("failureLearningReceipt"),body=receipt.getJSONObject("body"),assessment=body.getJSONObject("originalAssessment");
        if(!sha(receipt.optString("digest"))||!"asterion.control.original-competence-failure/1".equals(body.opt("schema"))||!Boolean.FALSE.equals(body.opt("externalEffectsAuthorized"))||!"evaluated".equals(assessment.opt("state"))||!Boolean.FALSE.equals(assessment.opt("passed"))||!goal.getString("digest").equals(body.opt("goalDigest")))throw new SecurityException("Original actual independently failed mechanism changed.");
        if(selected.has("failureLearningReceiptDigest")&&!receipt.getString("digest").equals(selected.opt("failureLearningReceiptDigest")))throw new SecurityException("Exact prior failure receipt changed.");
        JSONObject ref=new JSONObject().put("taskId",id).put("resultPin",resultPin).put("failureLearningReceiptDigest",receipt.getString("digest"));
        LinkedHashSet<String> roots=new LinkedHashSet<>(),deps=new LinkedHashSet<>();deps.add(id);
        for(JSONObject row:new JSONObject[]{request,full}){JSONArray r=row.optJSONArray("sourceDependencies"),w=row.optJSONArray("hostEvidenceTaskDependencies");for(int i=0;r!=null&&i<r.length();i++)roots.add(r.getString(i));for(int i=0;w!=null&&i<w.length();i++)deps.add(w.getString(i));}
        return new PriorFailure(ref,receipt,goal,gap,new JSONArray(roots),new JSONArray(deps));
    }
    static JSONObject review(Context app,ControlCognitiveTasks tasks,ControlCognitiveStore store,ControlNativeCognition cognition,
            String project,String conversation,JSONObject originalGoalDraft,JSONObject selectedGap,JSONArray selectedSources,
            JSONArray fitSourceIds,JSONArray evaluationSourceIds,JSONArray operatorSourceIds,String scopeDigest,String mappingDigest,
            ControlNativeCognition.Kernel call)throws Exception{
        return review(app,tasks,store,cognition,project,conversation,originalGoalDraft,selectedGap,selectedSources,fitSourceIds,evaluationSourceIds,operatorSourceIds,scopeDigest,mappingDigest,null,call);
    }
    static JSONObject review(Context app,ControlCognitiveTasks tasks,ControlCognitiveStore store,ControlNativeCognition cognition,
            String project,String conversation,JSONObject originalGoalDraft,JSONObject selectedGap,JSONArray selectedSources,
            JSONArray fitSourceIds,JSONArray evaluationSourceIds,JSONArray operatorSourceIds,String scopeDigest,String mappingDigest,JSONObject selectedPriorFailure,
            ControlNativeCognition.Kernel call)throws Exception{
        return review(app,tasks,store,cognition,project,conversation,originalGoalDraft,selectedGap,selectedSources,fitSourceIds,evaluationSourceIds,operatorSourceIds,scopeDigest,mappingDigest,selectedPriorFailure,null,call);
    }
    static JSONObject review(Context app,ControlCognitiveTasks tasks,ControlCognitiveStore store,ControlNativeCognition cognition,
            String project,String conversation,JSONObject originalGoalDraft,JSONObject selectedGap,JSONArray selectedSources,
            JSONArray fitSourceIds,JSONArray evaluationSourceIds,JSONArray operatorSourceIds,String scopeDigest,String mappingDigest,JSONObject selectedPriorFailure,
            JSONObject ordinaryFailureCurriculum,ControlNativeCognition.Kernel call)throws Exception{
        PriorFailure prior=priorFailure(tasks,project,conversation,selectedPriorFailure);
        if(ordinaryFailureCurriculum!=null&&prior!=null)throw new SecurityException("Select one exact original failure scope.");
        if(prior!=null&&(!pin(prior.goalDraft()).equals(pin(originalGoalDraft))||!java.util.Objects.equals(prior.selectedGap()==null?null:pin(prior.selectedGap()),selectedGap==null?null:pin(selectedGap))))throw new SecurityException("Original failed goal or role changed before repair review.");
        if(project.isBlank()||conversation.isBlank()||!sha(scopeDigest)||!sha(mappingDigest))
            throw new SecurityException("Exact original missing competence mapping review required.");
        JSONArray sources=sourceRefs(store,project,selectedSources),fit=unique(fitSourceIds),eval=unique(evaluationSourceIds),operators=unique(operatorSourceIds);
        JSONObject preview=ControlGoalWorkflowSynthesis.acquireCompetence(app,tasks,store,cognition,project,conversation,originalGoalDraft,selectedGap,
            sources,fit,eval,operators,null,null,null,prior==null?null:prior.reference(),ordinaryFailureCurriculum,null,call);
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
        if(prior!=null)scope.put("reviewedPriorFailureRef",prior.reference()).put("previousFailureDiagnosticReviewed",true);
        if(ordinaryFailureCurriculum!=null){
            if(!Boolean.TRUE.equals(preview.opt("hostExactOrdinaryFailureCurriculumRevalidated"))||!ordinaryFailureCurriculum.getString("digest").equals(preview.opt("actualReviewedOrdinaryFailureCurriculumDigest")))throw new SecurityException("Original ordinary source-backed failure changed.");
            scope.put("reviewedOrdinaryFailureCurriculum",ordinaryFailureCurriculum).put("actualOrdinaryFailureIsConstructionOnly",true);
        }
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
            scope.getJSONArray("operatorSourceIds"),scope.getString("acquisitionScopeDigest"),scope.getString("mappingDigest"),scope.optJSONObject("reviewedPriorFailureRef"),scope.optJSONObject("reviewedOrdinaryFailureCurriculum"),call);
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
            req.optJSONObject("checkpoint"),scope.optJSONObject("reviewedPriorFailureRef"),scope.optJSONObject("reviewedOrdinaryFailureCurriculum"),null,call);
        if(!scope.getString("retainedOperatorCorpusPin").equals(result.getString("actualRetainedOperatorCorpusPin"))||
            !result.getJSONArray("sourceDependencies").toString().equals(scope.getJSONArray("sourceDependencies").toString())||
            !result.getJSONArray("hostEvidenceTaskDependencies").toString().equals(scope.getJSONArray("hostEvidenceTaskDependencies").toString())||
            !Boolean.FALSE.equals(result.opt("externalEffectsAuthorized"))||!Boolean.FALSE.equals(result.opt("activationAuthorized")))
            throw new SecurityException("Original independently sourced competence Work scope changed.");
        if(scope.has("reviewedPriorFailureRef")&&(!Boolean.TRUE.equals(scope.opt("previousFailureDiagnosticReviewed"))||!pin(scope.getJSONObject("reviewedPriorFailureRef")).equals(pin(result.getJSONObject("actualReviewedPriorFailureRef")))))throw new SecurityException("Exact prior failed mechanism Work scope changed.");
        if(scope.has("reviewedOrdinaryFailureCurriculum")&&(!Boolean.TRUE.equals(scope.opt("actualOrdinaryFailureIsConstructionOnly"))||
            !Boolean.TRUE.equals(result.opt("hostExactOrdinaryFailureCurriculumRevalidated"))||
            !scope.getJSONObject("reviewedOrdinaryFailureCurriculum").getString("digest").equals(result.opt("actualReviewedOrdinaryFailureCurriculumDigest"))))
            throw new SecurityException("Exact ordinary source-backed failure Work review changed.");
        return result.put("hostOriginalCompetenceSourcesRevalidated",true).put("reviewedCompetenceAcquisitionScopeDigest",scope.getString("reviewDigest"))
            .put("candidateActivationAuthorized",false).put("complete",!"suspended".equals(result.optString("state")))
            .put("objectiveComplete",false);
    }
}
