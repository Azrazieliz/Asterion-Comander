package com.asterion.control;

import org.json.JSONArray;
import org.json.JSONObject;
import java.util.Set;

/** Exact owner-selected, settled work evidence. A measured computation or
 * assessment is a fact about that work, not permission to act in the world. */
final class ControlWorkEvidence {
    private ControlWorkEvidence(){}
    record Lease(ControlCognitiveTasks tasks,ControlCognitiveStore store,String id,String digest,String project,String conversation,JSONObject request){
        boolean current(){
            try{
                if(!tasks.reviewedResultCurrent(id,digest,project,conversation))return false;
                if(ControlLanguageTrial.Integration.retained(request))ControlLanguageTrial.validateModelLineage(tasks,store,request);
                if(ControlRepositoryAcquisition.retained(request)){
                    ControlRepositoryAcquisition.validateCurrent(store,request);
                    ControlRepositoryAcquisition.validateGroundingCurrent(tasks,store,request);
                    ControlRepositoryAcquisition.validateContractCurrent(tasks,store,request);
                }
                if(ControlDocumentAcquisition.retained(request))ControlDocumentAcquisition.validateCurrent(store,request);
                if(ControlCorpusAcquisition.retained(request))ControlCorpusAcquisition.validateCurrent(store,request);
                if(ControlLanguageTrial.retained(request))ControlLanguageTrial.validateCurrent(tasks,store,request);
                if(ControlLanguageTrial.TransitionTrial.retained(request))ControlLanguageTrial.TransitionTrial.current(tasks,store,request);
                return tasks.reviewedResultCurrent(id,digest,project,conversation);
            }catch(Exception unavailable){return false;}
        }
    }
    record Admission(Lease lease,JSONObject evidence){}
    static JSONObject selection(JSONObject task,String project,String conversation)throws Exception{
        JSONObject request=task==null?null:task.optJSONObject("request"),result=task==null?null:task.optJSONObject("result");
        if(request==null||result==null||!request.optString("operation").startsWith("cognition.")||
            !project.equals(request.optString("project","General"))||
            !request.optString("conversation_id","").isEmpty()&&!conversation.equals(request.opt("conversation_id"))||
            !Set.of("completed","blocked").contains(task.optString("status"))||
            task.optBoolean("workerActive",false)||task.optBoolean("deletionPending",false)||!task.optString("requestedControl","").isEmpty()||
            !Boolean.TRUE.equals(result.opt("ok"))||result.has("hostRejectedResult")&&!Boolean.FALSE.equals(result.opt("hostRejectedResult"))||
            Boolean.TRUE.equals(result.opt("worldEffectsExecuted"))||Boolean.TRUE.equals(result.opt("authorizationPending"))||
            Boolean.TRUE.equals(result.opt("providerCompleted")))return null;
        JSONObject grounding=result.optJSONObject("grounding");
        boolean bounded=Boolean.FALSE.equals(result.opt("externalEffectsAuthorized"))||
            Boolean.FALSE.equals(result.opt("publicationAuthorized"))||
            grounding!=null&&Boolean.FALSE.equals(grounding.opt("worldEffectsExecuted"));
        if(!bounded||Boolean.TRUE.equals(result.opt("ambientCodeExecuted")))return null;
        return new JSONObject().put("taskId",task.getString("id")).put("name",task.optString("objective","Native work"))
            .put("resultDigest",ControlCognitiveTasks.requestSha256(result)).put("state",result.optString("state","settled"));
    }
    private static void observed(JSONArray facts,String root,String predicate,Object value)throws Exception{
        // Compound results are exact inert JSON text. A returned {"var":...}
        // is not a new unification variable or an instruction.
        Object literal=value instanceof JSONObject||value instanceof JSONArray?value.toString():value;
        JSONObject atom=new JSONObject().put("predicate",predicate).put("arguments",new JSONArray().put(root).put(literal)).put("negative",false);
        facts.put(new JSONObject().put("id","work-observation:"+ControlCognitiveTasks.requestSha256(atom))
            .put("atom",atom).put("epistemic","observed").put("sources",new JSONArray().put(root)));
    }
    static Admission open(ControlCognitiveTasks tasks,ControlCognitiveStore store,String project,String conversation,String id,String digest)throws Exception{
        JSONObject task=tasks.task(id),choice=selection(task,project,conversation);
        if(choice==null||!digest.equals(choice.opt("resultDigest")))throw new SecurityException("reviewed_work_result_revoked_or_changed");
        Lease lease=new Lease(tasks,store,id,digest,project,conversation,task.getJSONObject("request"));
        if(!lease.current())throw new SecurityException("reviewed_work_result_revoked_or_changed");
        JSONObject result=task.getJSONObject("result"),request=task.getJSONObject("request");
        String root="reviewed-work:"+ControlCognitiveTasks.requestSha256(new JSONObject().put("id",id).put("digest",digest));
        JSONArray facts=new JSONArray();
        observed(facts,root,"work_operation",request.getString("operation"));
        observed(facts,root,"work_objective",task.optString("objective","Native work"));
        observed(facts,root,"work_reported_state",result.optString("state","settled"));
        if(result.opt("objectiveComplete") instanceof Boolean value)observed(facts,root,"work_reported_objective_complete",value);
        if("repository-computed".equals(result.opt("state"))&&Boolean.TRUE.equals(result.opt("sourceExecutionObserved"))&&
            Boolean.FALSE.equals(result.opt("ambientCodeExecuted"))&&result.has("result")){
            observed(facts,root,"work_native_computed_value",result.opt("result"));
        }
        JSONObject answers=result.optJSONObject("answers"),detail=result.optJSONObject("detail");
        if(answers!=null&&"grounded-concept-computed".equals(answers.opt("status"))&&
            Boolean.FALSE.equals(answers.opt("externalEffectsAuthorized"))&&
            (Boolean.TRUE.equals(answers.opt("executionObserved"))||Boolean.TRUE.equals(answers.opt("independentReplayVerified")))&&answers.has("result"))
            observed(facts,root,"work_native_computed_value",answers.opt("result"));
        if("repository-revision-assessed".equals(result.opt("state"))&&detail!=null&&detail.opt("declaredCasesPassed") instanceof Boolean passed){
            observed(facts,root,"work_declared_cases_passed",passed);
            JSONObject proposal=result.optJSONObject("proposal"),patch=proposal==null?null:proposal.optJSONObject("patch");
            if(patch!=null&&patch.opt("sourcePath") instanceof String path)observed(facts,root,"work_repair_source_path",path);
        }
        if(Boolean.FALSE.equals(result.opt("publicationAuthorized")))observed(facts,root,"work_publication_authorized",false);
        if(answers!=null&&answers.optJSONObject("acquisitionObjective")!=null)observed(facts,root,"work_acquisition_objective",answers.getJSONObject("acquisitionObjective"));
        String descriptor="Reviewed immutable native work result "+id+" at "+digest+". These facts describe the reported work, not independently established world outcomes.";
        byte[] bytes=java.security.MessageDigest.getInstance("SHA-256").digest(descriptor.getBytes(java.nio.charset.StandardCharsets.UTF_8));
        StringBuilder sha=new StringBuilder(64);for(byte b:bytes)sha.append(String.format(java.util.Locale.ROOT,"%02x",b&255));
        JSONObject evidence=new JSONObject().put("sourceRoot",root).put("sourceRevision",digest).put("sourceSha256",sha.toString())
            .put("kind","typed-observation").put("text",descriptor).put("facts",facts);
        if(!lease.current())throw new SecurityException("reviewed_work_result_revoked_or_changed");
        return new Admission(lease,evidence);
    }
}
