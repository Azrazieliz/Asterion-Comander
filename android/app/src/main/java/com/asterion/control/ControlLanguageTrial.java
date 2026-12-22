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
    private static JSONObject candidate(ControlCognitiveTasks tasks,String taskId,String revision)throws Exception{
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
}
