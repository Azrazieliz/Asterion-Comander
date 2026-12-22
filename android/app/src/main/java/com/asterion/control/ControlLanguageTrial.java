package com.asterion.control;

import java.nio.charset.StandardCharsets;
import java.util.UUID;
import org.json.JSONArray;
import org.json.JSONObject;

/** Explicit isolated objective on an exact retained native model candidate.
 * The candidate model remains owned by its acquisition task. Trials neither
 * install it as Chat's default nor promote their results into canonical
 * conversation memory or execute external actions. */
final class ControlLanguageTrial {
    private ControlLanguageTrial(){}
    static boolean retained(JSONObject request){return "cognition.interact".equals(request.opt("operation"))&&Boolean.TRUE.equals(request.opt("retainedLanguageTrial"));}
    static JSONObject candidate(ControlCognitiveTasks tasks,String taskId,String revision)throws Exception{
        JSONObject task=tasks.task(taskId),result=task.optJSONObject("result");
        String status=task.optString("status"),operation=task.optString("operation");
        if(!operation.startsWith("cognition.language.")||!("completed".equals(status)||"blocked".equals(status))||
            task.optBoolean("workerActive",false)||task.optBoolean("deletionPending",false)||!task.optString("requestedControl","").isEmpty()||
            result==null||"suspended".equals(result.opt("state"))||"cancelled".equals(result.opt("state")))
            throw new SecurityException("Retained native model candidate unavailable");
        JSONObject model=result.optJSONObject("model");
        if(model==null||!"asterion.control.language/1".equals(model.opt("schema"))||
            !revision.matches("[0-9a-f]{64}")||!revision.equals(model.opt("revision")))
            throw new SecurityException("Retained language model revision changed");
        return task;
    }
    static JSONObject request(ControlCognitiveTasks tasks,ControlCognitiveStore store,String taskId,String revision,String objective,String language)throws Exception{
        if(taskId==null||taskId.isBlank()||revision==null||objective==null||objective.isBlank()||language==null||!language.matches("auto|[a-z]{2,3}"))
            throw new IllegalArgumentException("Select an exact retained model and enter a new objective");
        JSONObject task=candidate(tasks,taskId,revision),model=task.getJSONObject("result").getJSONObject("model");
        JSONObject parent=task.getJSONObject("request");
        ControlRepositoryAcquisition.validateGroundingCurrent(tasks,store,parent);
        String project=parent.optString("project","General"),digest=ControlCognitiveTasks.requestSha256(model);
        JSONObject provenance=ControlNativeCognition.evidenceDependencies(store.metadataSnapshot(),parent,model);
        String id="language-trial:"+UUID.randomUUID();
        return new JSONObject().put("operation","cognition.interact").put("retainedLanguageTrial",true).put("ownerLanguageTrialPermission",true)
            .put("candidateTaskId",taskId).put("candidateRevision",revision).put("candidateDigest",digest)
            .put("candidateBytes",model.toString().getBytes(StandardCharsets.UTF_8).length)
            .put("project",project).put("objectiveId",id).put("sourceId",id).put("text",objective).put("language",language)
            .put("sourceDependencies",provenance.getJSONArray("source_ids"))
            .put("record_ids",provenance.getJSONArray("record_ids"));
    }
    static JSONObject hydrate(ControlCognitiveTasks tasks,ControlCognitiveStore store,JSONObject request)throws Exception{
        return current(tasks,store,request);
    }
    static void validateCurrent(ControlCognitiveTasks tasks,ControlCognitiveStore store,JSONObject request)throws Exception{
        current(tasks,store,request);
    }
    private static JSONObject current(ControlCognitiveTasks tasks,ControlCognitiveStore store,JSONObject request)throws Exception{
        if(!retained(request)||!Boolean.TRUE.equals(request.opt("ownerLanguageTrialPermission")))
            throw new SecurityException("Owner-admitted native model trial required");
        JSONObject task=candidate(tasks,request.getString("candidateTaskId"),request.getString("candidateRevision"));
        JSONObject model=task.getJSONObject("result").getJSONObject("model");
        ControlRepositoryAcquisition.validateGroundingCurrent(tasks,store,task.getJSONObject("request"));
        if(!request.getString("project").equals(task.getJSONObject("request").optString("project","General"))||
            !request.getString("candidateDigest").equals(ControlCognitiveTasks.requestSha256(model))||
            request.getLong("candidateBytes")!=model.toString().getBytes(StandardCharsets.UTF_8).length)
            throw new SecurityException("Pinned language candidate changed");
        JSONObject metadata=store.metadataSnapshot();
        for(String field:new String[]{"sourceDependencies","record_ids"}){
            JSONArray ids=request.getJSONArray(field);JSONObject current=metadata.getJSONObject(field.equals("sourceDependencies")?"sources":"records");
            for(int i=0;i<ids.length();i++)if(!current.has(ids.getString(i)))throw new SecurityException("Original model evidence revoked");
        }
        return model;
    }
    /** An owner-selected candidate may contribute to a real, transient Chat
     * objective. The exact Work lease remains the authority, never the model
     * bytes alone. It does not activate a canonical model or any action. */
    record ReviewedModel(ControlWorkEvidence.Lease lease,JSONObject model,String revision,String modelDigest){
        boolean current(){
            try{return lease.current()&&revision.equals(model.opt("revision"))&&modelDigest.equals(ControlCognitiveTasks.requestSha256(model));}
            catch(Exception unavailable){return false;}
        }
    }
    static ReviewedModel reviewedModel(ControlCognitiveTasks tasks,ControlCognitiveStore store,String project,String conversation,String id,String resultDigest,String revision)throws Exception{
        ControlWorkEvidence.Admission admission=ControlWorkEvidence.open(tasks,store,project,conversation,id,resultDigest);
        JSONObject task=candidate(tasks,id,revision),result=task.getJSONObject("result"),model=result.getJSONObject("model");
        if(!"grounded-within-observations".equals(result.opt("state"))||!resultDigest.equals(ControlCognitiveTasks.requestSha256(result)))
            throw new SecurityException("Reviewed acquired model unavailable");
        ControlRepositoryAcquisition.validateGroundingCurrent(tasks,store,task.getJSONObject("request"));
        ReviewedModel selected=new ReviewedModel(admission.lease(),model,revision,ControlCognitiveTasks.requestSha256(model));
        if(!selected.current())throw new SecurityException("Reviewed acquired model revoked");
        return selected;
    }
    /** Owner-selected transition hypotheses can enter an isolated ordinary
     * language objective. They never gain execution authority or canonical
     * conversation memory, including after a successful hypothetical plan. */
    static final class TransitionTrial{
        private TransitionTrial(){}
        static boolean retained(JSONObject request){return "cognition.interact".equals(request.opt("operation"))&&Boolean.TRUE.equals(request.opt("retainedTransitionTrial"));}
        private static JSONObject candidate(ControlCognitiveTasks tasks,String id,String digest)throws Exception{
            JSONObject task=tasks.task(id),result=task.optJSONObject("result"),operator=result==null?null:result.optJSONObject("operator");
            if(!"cognition.plan.learn".equals(task.opt("operation"))||task.optBoolean("workerActive",false)||task.optBoolean("deletionPending",false)||!task.optString("requestedControl","").isEmpty())
                throw new SecurityException("Retained transition task is not a settled acquisition");
            if(!("completed".equals(task.opt("status"))||"blocked".equals(task.opt("status")))||"objective_completion_invalid".equals(task.opt("blockKind"))||"reconciliation_required".equals(task.opt("reason")))throw new SecurityException("Retained transition hypothesis is not a settled admissible candidate");
            if(result==null||operator==null||result.optBoolean("hostRejectedResult",false)||!"generalized-and-validated-on-supplied-evidence".equals(result.opt("state"))||!Boolean.TRUE.equals(result.opt("allMatchingBindingsChecked")))
                throw new SecurityException("Retained transition did not pass the declared assessment");
            if(!Boolean.FALSE.equals(result.opt("hostAuthorityGranted"))||!Boolean.FALSE.equals(operator.opt("independently_qualified")))
                throw new SecurityException("Retained transition candidate authority boundary changed");
            if(digest==null||!digest.matches("[0-9a-f]{64}")||!digest.equals(ControlCognitiveTasks.requestSha256(operator)))
                throw new SecurityException("Retained transition candidate digest changed");
            return task;
        }
        static JSONObject request(ControlCognitiveTasks tasks,ControlCognitiveStore store,String taskId,String digest,String text,String language,JSONArray premises)throws Exception{
            if(text==null||text.isBlank()||language==null||!language.matches("auto|[a-z]{2,3}")||premises==null)
                throw new IllegalArgumentException("Enter a new objective and explicit hypothetical initial conditions");
            JSONObject task=candidate(tasks,taskId,digest),operator=task.getJSONObject("result").getJSONObject("operator"),parent=task.getJSONObject("request");
            String project=parent.optString("project","General"),id="transition-trial:"+UUID.randomUUID();JSONArray facts=new JSONArray();
            for(int i=0;i<premises.length();i++){
                JSONObject atom=premises.getJSONObject(i);
                if(atom.length()!=3||atom.optString("predicate","").isBlank()||atom.optJSONArray("arguments")==null||!(atom.opt("negative") instanceof Boolean))
                    throw new IllegalArgumentException("Initial conditions require a predicate, arguments and explicit polarity");
                facts.put(new JSONObject().put("id",id+":"+i).put("atom",atom).put("epistemic","assumption").put("sources",new JSONArray().put(id)));
            }
            JSONObject provenance=ControlNativeCognition.evidenceDependencies(store.metadataSnapshot(),parent,operator);
            return new JSONObject().put("operation","cognition.interact").put("retainedTransitionTrial",true).put("ownerTransitionTrialPermission",true)
                .put("candidateTaskId",taskId).put("transitionDigest",digest).put("project",project).put("objectiveId",id).put("sourceId",id)
                .put("text",text).put("language",language).put("facts",facts).put("sourceDependencies",provenance.getJSONArray("source_ids"))
                .put("record_ids",provenance.getJSONArray("record_ids"));
        }
        static JSONObject current(ControlCognitiveTasks tasks,ControlCognitiveStore store,JSONObject request)throws Exception{
            if(!retained(request)||!Boolean.TRUE.equals(request.opt("ownerTransitionTrialPermission")))throw new SecurityException("Owner-admitted transition hypothesis trial required");
            JSONObject task=candidate(tasks,request.getString("candidateTaskId"),request.getString("transitionDigest"));
            if(!request.getString("project").equals(task.getJSONObject("request").optString("project","General")))throw new SecurityException("Transition trial project changed");
            JSONObject metadata=store.metadataSnapshot();
            for(String field:new String[]{"sourceDependencies","record_ids"}){
                JSONArray ids=request.getJSONArray(field);JSONObject current=metadata.getJSONObject(field.equals("sourceDependencies")?"sources":"records");
                for(int i=0;i<ids.length();i++)if(!current.has(ids.getString(i)))throw new SecurityException("Original transition evidence revoked");
            }
            return task.getJSONObject("result").getJSONObject("operator");
        }
        static void verifyQuantum(JSONObject quantum,JSONObject current)throws Exception{
            JSONArray operators=quantum.optJSONArray("operators");String digest=ControlCognitiveTasks.requestSha256(current);
            if(operators==null||operators.length()!=1||!digest.equals(ControlCognitiveTasks.requestSha256(operators.getJSONObject(0))))
                throw new SecurityException("Pinned transition changed in native work");
            JSONObject cursor=quantum.optJSONObject("checkpoint");
            if(cursor!=null){JSONArray retained=cursor.getJSONObject("value").getJSONArray("operators");
                if(retained.length()!=1||!digest.equals(ControlCognitiveTasks.requestSha256(retained.getJSONObject(0))))throw new SecurityException("Pinned transition changed in native continuation");}
        }
    }
}
