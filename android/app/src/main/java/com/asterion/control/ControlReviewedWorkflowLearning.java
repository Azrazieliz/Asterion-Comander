package com.asterion.control;

import org.json.JSONArray;
import org.json.JSONObject;

/** Derive reusable transition hypotheses from exact actual local Work
 * receipts, with source-disjoint fit and independent retained assessment.
 * An observed Work return is a fact about the computation, never a claim
 * about published code or a new execution permission. */
final class ControlReviewedWorkflowLearning {
    private static final String SCHEMA="asterion.control.reviewed-workflow-learning/1";
    private ControlReviewedWorkflowLearning(){}
    static boolean retained(JSONObject request){return "cognition.plan.learn".equals(request.opt("operation"))&&SCHEMA.equals(request.opt("retainedWorkflowEvidence"));}
    private record Sample(JSONObject pin,JSONObject observation,java.util.Set<String> originalSources,java.util.Set<String> backingSources,java.util.Set<String> backingRecords){}
    private static JSONObject atom(String predicate,Object... args)throws Exception{
        return new JSONObject().put("predicate",predicate).put("arguments",new JSONArray(java.util.Arrays.asList(args))).put("negative",false);
    }
    private static Sample sample(ControlCognitiveTasks tasks,ControlCognitiveStore store,String project,String conversation,String goalRoot,String id,String digest,int projection)throws Exception{
        ControlWorkEvidence.CheckedReceipt admission=ControlWorkEvidence.checkedReceipt(tasks,store,project,conversation,id,digest);
        if(!"reviewed-local-work-result".equals(admission.kind()))throw new SecurityException("actual_local_work_receipt_required");
        JSONObject task=admission.task(),request=task.getJSONObject("request"),result=task.getJSONObject("result"),goal=request.getJSONObject("reviewedLocalWorkObjective");
        JSONObject plan=goal.getJSONObject("plan");
        String originalGoal=goal.optString("originalGoalSource",goal.optString("sourceRoot"));
        if(!originalGoal.matches("transient:[0-9a-f]{64}")||projection!=3&&!goalRoot.equals(originalGoal)||ControlReviewedLocalWork.capability(plan)==null||
            !Boolean.FALSE.equals(result.opt("externalEffectsAuthorized"))||!(result.opt("state") instanceof String state)||state.isBlank())
            throw new SecurityException("reviewed_workflow_original_objective_changed");
        String snapshot=request.getString("retainedIndexDigest"),capability=plan.getString("capability"),root=admission.root();
        // A payload is a literal observed value even when its structure
        // resembles the native planner's variable representation.
        String typedInputs=plan.getJSONObject("inputs").toString();
        if(projection>=2){
            JSONObject admitted=ControlReviewedLocalWork.request(plan,tasks,store,request.getString("indexedFromTaskId"),snapshot);
            if(!request.getString("operation").equals(admitted.opt("operation"))||
                !snapshot.equals(admitted.opt("retainedIndexDigest")))throw new SecurityException("reviewed_workflow_capability_admission_changed");
        }
        JSONArray before=new JSONArray().put(atom("reviewed_repository_indexed",snapshot))
            .put(atom(projection==1?"owner_selected_local_work":"local_work_capability_admitted",snapshot,capability,typedInputs));
        JSONArray after=new JSONArray(before.toString()).put(projection==1?atom("local_work_reported_state",snapshot,capability,state):
            atom("local_work_reported_state",snapshot,capability,typedInputs,state));
        JSONObject action=new JSONObject().put("kind","local-work").put("capability",capability).put("typedInputsJson",typedInputs).put("snapshotDigest",snapshot);
        JSONObject observation=new JSONObject().put("id","workflow:"+id).put("source",root).put("before",before).put("action",action).put("after",after);
        java.util.TreeSet<String> originals=new java.util.TreeSet<>(),sources=new java.util.TreeSet<>(),records=new java.util.TreeSet<>();
        JSONArray refs=request.getJSONArray("repositoryReferences");for(int i=0;i<refs.length();i++){
            JSONObject ref=refs.getJSONObject(i);String sourceId=ref.getString("sourceId");
            sources.add(sourceId);originals.add("id:"+sourceId);originals.add("bytes:"+ref.getString("sourceSha256"));
        }
        JSONObject backing=ControlNativeCognition.evidenceDependencies(store.evidenceMetadata(),request,result);
        for(String field:new String[]{"source_ids","record_ids"}){
            JSONArray ids=backing.getJSONArray(field);for(int i=0;i<ids.length();i++)("source_ids".equals(field)?sources:records).add(ids.getString(i));
        }
        if(originals.isEmpty()||!admission.lease().current())throw new SecurityException("reviewed_workflow_source_revoked");
        JSONObject pin=new JSONObject().put("taskId",id).put("resultDigest",digest).put("sourceRoot",root).put("snapshotDigest",snapshot);
        if(projection==3)pin.put("originalGoalSource",originalGoal).put("capability",capability);
        return new Sample(pin,observation,originals,sources,records);
    }
    static JSONObject request(ControlCognitiveTasks tasks,ControlCognitiveStore store,String project,String conversation,String root,JSONArray choices)throws Exception{
        return request(tasks,store,project,conversation,root,choices,2);
    }
    /** The explicitly selected batch has its own identity, separate from
     * every original owner utterance. Do not mislabel it as a new goal. */
    private static String batchRoot(String project,String conversation,JSONArray choices)throws Exception{
        if(project==null||project.isBlank()||conversation==null||conversation.isBlank()||choices==null||choices.length()<3)
            throw new IllegalArgumentException("Three source-disjoint Work receipts in this conversation are required");
        java.util.TreeMap<String,String> selected=new java.util.TreeMap<>();
        for(int i=0;i<choices.length();i++){
            JSONObject row=choices.getJSONObject(i);String id=row.getString("taskId"),digest=row.getString("resultDigest");
            if(id.isBlank()||!digest.matches("[0-9a-f]{64}")||selected.putIfAbsent(id,digest)!=null)
                throw new SecurityException("reviewed_workflow_batch_identity");
        }
        JSONArray pins=new JSONArray();for(var pin:selected.entrySet())pins.put(new JSONObject().put("taskId",pin.getKey()).put("resultDigest",pin.getValue()));
        return "transient:"+ControlCognitiveTasks.requestSha256(new JSONObject().put("project",project).put("conversation",conversation).put("selectedWork",pins));
    }
    static JSONObject acrossGoals(ControlCognitiveTasks tasks,ControlCognitiveStore store,String project,String conversation,JSONArray choices)throws Exception{
        return request(tasks,store,project,conversation,batchRoot(project,conversation,choices),choices,3);
    }
    private static JSONObject request(ControlCognitiveTasks tasks,ControlCognitiveStore store,String project,String conversation,String root,JSONArray choices,int projection)throws Exception{
        if(projection!=1&&projection!=2&&projection!=3)throw new SecurityException("unknown_reviewed_workflow_projection");
        if(root==null||!root.matches("transient:[0-9a-f]{64}")||choices==null||choices.length()<3)
            throw new IllegalArgumentException("Three distinct actual Work receipts are required for fit and independent assessment.");
        if(projection==3&&!root.equals(batchRoot(project,conversation,choices)))throw new SecurityException("reviewed_workflow_batch_identity");
        java.util.ArrayList<Sample> samples=new java.util.ArrayList<>();
        java.util.HashSet<String> snapshots=new java.util.HashSet<>(),used=new java.util.HashSet<>(),goals=new java.util.HashSet<>(),capabilities=new java.util.HashSet<>();
        for(int i=0;i<choices.length();i++){
            JSONObject row=choices.getJSONObject(i);Sample sample=sample(tasks,store,project,conversation,root,row.getString("taskId"),row.getString("resultDigest"),projection);
            if(!snapshots.add(sample.pin().getString("snapshotDigest"))||!java.util.Collections.disjoint(used,sample.originalSources()))
                throw new SecurityException("reviewed_workflow_original_sources_not_disjoint");
            used.addAll(sample.originalSources());samples.add(sample);
            if(projection==3){goals.add(sample.pin().getString("originalGoalSource"));capabilities.add(sample.pin().getString("capability"));}
        }
        if(projection==3&&(goals.size()<2||capabilities.size()!=1))
            throw new IllegalArgumentException("Select actual independent Work results across different objectives using the same capability");
        // Split from immutable identities, before looking at reported state.
        // No outcome-based cherry-picking or relabelled fit samples.
        samples.sort(java.util.Comparator.comparing(s->s.pin().optString("snapshotDigest")));
        JSONArray fit=new JSONArray(),validation=new JSONArray(),pins=new JSONArray();
        java.util.TreeSet<String> sources=new java.util.TreeSet<>(),records=new java.util.TreeSet<>();
        for(int i=0;i<samples.size();i++){
            Sample sample=samples.get(i);boolean independent=i==samples.size()-1;
            (independent?validation:fit).put(sample.observation());
            pins.put(new JSONObject(sample.pin().toString()).put("partition",independent?"evaluation":"fit"));
            sources.addAll(sample.backingSources());records.addAll(sample.backingRecords());
        }
        JSONObject candidate=new JSONObject().put("operation","cognition.plan.learn").put("retainedWorkflowEvidence",SCHEMA)
            .put("project",project).put("conversation_id",conversation).put(projection==3?"reviewedWorkflowBatchRoot":"originalWorkGoalSource",root)
            .put("reviewedWorkflowWorkPins",pins).put("observations",fit).put("validation",validation)
            .put("sourceDependencies",new JSONArray(sources)).put("record_ids",new JSONArray(records));
        // v1 retained requests keep their exact original observations and ID.
        if(projection>=2)candidate.put("workflowProjection",projection);
        return candidate;
    }
    static void validateCurrent(ControlCognitiveTasks tasks,ControlCognitiveStore store,JSONObject request)throws Exception{
        if(!retained(request))throw new SecurityException("reviewed_workflow_owner_admission_required");
        int projection=request.optInt("workflowProjection",1);
        JSONObject current=request(tasks,store,request.getString("project"),request.getString("conversation_id"),
            request.getString(projection==3?"reviewedWorkflowBatchRoot":"originalWorkGoalSource"),request.getJSONArray("reviewedWorkflowWorkPins"),projection);
        for(String field:new String[]{"reviewedWorkflowWorkPins","observations","validation","sourceDependencies","record_ids"}){
            if(!ControlCognitiveTasks.requestSha256(new JSONObject().put("value",current.get(field))).equals(
                ControlCognitiveTasks.requestSha256(new JSONObject().put("value",request.get(field)))))throw new SecurityException("reviewed_workflow_observations_changed");
        }
    }
}
