package com.asterion.control;

import android.content.Context;
import org.json.*;
import java.util.*;

/** One durable owner-reviewed pure local goal study. The operator chooses
 * original sources and their disjoint epistemic roles once, not the graph,
 * algorithm, skill mapping, candidate or expected answers. Each quantum
 * reloads exact source and retained competence scope from the host. */
final class ControlGoalLearningCycleWork {
    static final String OP="cognition.integration.unified_goal_learning.work";
    static final String NATIVE="cognition.integration.hybrid_workflow.unified_goal_learning_study";
    static final String AUTH="asterion.control.owner-reviewed-unified-goal-learning-study/1";
    private static final String[] ROLES={"goalSourceIds","fitSourceIds","competenceEvaluationSourceIds","wholeGoalEvaluationSourceIds","operatorSourceIds"};
    private ControlGoalLearningCycleWork(){}
    private static String pin(JSONObject x)throws Exception{return ControlCognitiveTasks.requestSha256(x);}
    static JSONObject partitions(JSONObject sourceBasis,JSONObject selected)throws Exception{
        if(selected.length()!=ROLES.length)throw new SecurityException("Select only the exact original source study roles.");
        HashMap<String,JSONObject> available=new HashMap<>();
        JSONArray actual=sourceBasis.getJSONArray("actualOriginalStudySources");
        for(int i=0;i<actual.length();i++){JSONObject row=actual.getJSONObject(i);available.put(row.getString("sourceId"),row);}
        HashSet<String> assigned=new HashSet<>();HashMap<String,String> contentRoles=new HashMap<>();
        JSONObject result=new JSONObject();
        for(String role:ROLES){
            JSONArray ids=selected.getJSONArray(role);TreeSet<String> ordered=new TreeSet<>();
            for(int i=0;i<ids.length();i++){
                String id=ids.getString(i);JSONObject row=available.get(id);
                if(row==null||!assigned.add(id)||!ordered.add(id))throw new SecurityException("Original source is unavailable or assigned to more than one study role.");
                JSONArray allowed=row.getJSONArray("allowedStudyRoles");boolean possible=false;
                for(int j=0;j<allowed.length();j++)if(role.equals(allowed.getString(j)))possible=true;
                if(!possible)throw new SecurityException("Original source is not an eligible independent assessment/fit observation for this role.");
                String old=contentRoles.put(row.getString("sourceSha256"),role);
                if(old!=null&&!old.equals(role))throw new SecurityException("Identical original source content crosses construction and assessment.");
                JSONArray upstream=row.optJSONArray("originalIndependentWitnessSha256s");for(int k=0;upstream!=null&&k<upstream.length();k++){
                    String witness=upstream.getString(k);String prior=contentRoles.put(witness,role);if(prior!=null&&!prior.equals(role))throw new SecurityException("The same original execution experience evidence crosses construction and assessment.");
                }
            }
            result.put(role,new JSONArray(ordered));
        }
        if(!assigned.equals(available.keySet())||result.getJSONArray("wholeGoalEvaluationSourceIds").length()==0||
            (result.getJSONArray("fitSourceIds").length()==0)!=(result.getJSONArray("competenceEvaluationSourceIds").length()==0))
            throw new SecurityException("Every selected original source needs one role; separately selected whole-goal outcomes and balanced component fit/holdout are required.");
        return result;
    }
    static JSONObject choices(Context app,ControlCognitiveTasks tasks,ControlCognitiveStore store,ControlNativeCognition engine,
            String project,String conversation,String objective,JSONArray selectedSources,ControlNativeCognition.Kernel call)throws Exception{
        JSONArray refs=ControlCompetenceAcquisitionWork.sourceRefs(store,project,selectedSources);
        return ControlGoalWorkflowSynthesis.goalLearningBasis(app,tasks,store,engine,project,conversation,objective,refs,call,false)
            .put("reviewedSourceRefs",refs).put("originalObjective",objective).put("automaticRoleAssignmentIsProposalOnly",true).put("externalEffectsAuthorized",false);
    }
    static JSONObject review(Context app,ControlCognitiveTasks tasks,ControlCognitiveStore store,ControlNativeCognition engine,
            String project,String conversation,String objective,JSONArray selectedSources,JSONObject selectedPartitions,ControlNativeCognition.Kernel call)throws Exception{
        if(project.isBlank()||conversation.isBlank()||objective.isBlank()||objective.length()>4096)
            throw new SecurityException("Exact original objective and project conversation required.");
        JSONObject basis=choices(app,tasks,store,engine,project,conversation,objective,selectedSources,call);
        JSONObject partition=partitions(basis,selectedPartitions);
        JSONObject scope=new JSONObject().put("schema",AUTH).put("project",project).put("conversation",conversation).put("originalObjective",objective)
            .put("reviewedSourceRefs",basis.getJSONArray("reviewedSourceRefs")).put("studyPartitions",partition)
            .put("sourceAndSkillBasisDigest",basis.getString("sourceAndSkillBasisDigest"))
            .put("sourceDependencies",basis.getJSONArray("sourceDependencies")).put("hostEvidenceTaskDependencies",basis.getJSONArray("hostEvidenceTaskDependencies"))
            .put("pureLocalCandidateStudyOnly",true).put("independenceLimitedToSelectedOriginalSourceRoles",true)
            .put("sourceBodiesCopiedIntoRequest",false).put("externalEffectsAuthorized",false).put("activationAuthorized",false);
        return scope.put("reviewDigest",pin(scope));
    }
    private static JSONObject request(JSONObject scope)throws Exception{
        return new JSONObject().put("operation",OP).put("hostGoalLearningCycleAuthority",AUTH).put("reviewedGoalLearningCycle",scope)
            .put("project",scope.getString("project")).put("conversation_id",scope.getString("conversation"))
            .put("sourceDependencies",scope.getJSONArray("sourceDependencies")).put("hostEvidenceTaskDependencies",scope.getJSONArray("hostEvidenceTaskDependencies"))
            .put("memory_bytes",512L<<20);
    }
    static void requireAdmitted(JSONObject req)throws Exception{
        JSONObject scope=req.getJSONObject("reviewedGoalLearningCycle"),unsigned=new JSONObject(scope.toString());String expected=unsigned.getString("reviewDigest");unsigned.remove("reviewDigest");
        if(!AUTH.equals(scope.optString("schema"))||!expected.equals(pin(unsigned))||!pin(request(scope)).equals(pin(req)))
            throw new SecurityException("Exact original reviewed goal learning study scope changed.");
    }
    static JSONObject admit(Context app,ControlCognitiveTasks tasks,ControlCognitiveStore store,ControlNativeCognition engine,
            JSONObject scope,ControlNativeCognition.Kernel call)throws Exception{
        JSONObject fresh=review(app,tasks,store,engine,scope.getString("project"),scope.getString("conversation"),scope.getString("originalObjective"),
            scope.getJSONArray("reviewedSourceRefs"),scope.getJSONObject("studyPartitions"),call);
        if(!pin(fresh).equals(pin(scope)))throw new SecurityException("Original selected source roles or retained capability corpus changed.");
        return request(fresh);
    }
    static JSONObject quantum(Context app,ControlCognitiveTasks tasks,ControlCognitiveStore store,ControlNativeCognition engine,
            JSONObject req,ControlNativeCognition.Kernel call)throws Exception{
        JSONObject stable=new JSONObject(req.toString());for(String k:new String[]{"requestId","grant","memoryBytes","checkpoint"})stable.remove(k);requireAdmitted(stable);
        JSONObject scope=req.getJSONObject("reviewedGoalLearningCycle");
        JSONObject result=ControlGoalWorkflowSynthesis.goalLearningQuantum(app,tasks,store,engine,scope,req.optJSONObject("checkpoint"),req.optJSONObject("grant"),call);
        if(!scope.getString("sourceAndSkillBasisDigest").equals(result.optString("sourceAndSkillBasisDigest"))||
            !result.getJSONArray("sourceDependencies").toString().equals(scope.getJSONArray("sourceDependencies").toString())||
            !result.getJSONArray("hostEvidenceTaskDependencies").toString().equals(scope.getJSONArray("hostEvidenceTaskDependencies").toString())||
            !Boolean.FALSE.equals(result.opt("externalEffectsAuthorized"))||!Boolean.FALSE.equals(result.opt("activationAuthorized")))
            throw new SecurityException("Original source/retained competence study scope changed.");
        return result.put("hostOriginalCompetenceSourcesRevalidated",true).put("hostSelectedOriginalSourcesRevalidated",true)
            .put("hostWholeGoalLearningStudySourcePartitionsRevalidated",true).put("reviewedUnifiedGoalStudyScopeDigest",scope.getString("reviewDigest"))
            .put("complete",!"suspended".equals(result.optString("state"))).put("objectiveComplete",false);
    }
    /** A settled Work may carry independently observed relational principles even
     * when the original whole goal remained unresolved. Reopen exact original
     * source roles and retained basis; a selected receipt gives no effect grant. */
    static JSONObject reviewedPrincipleAttachment(Context app,ControlCognitiveTasks tasks,ControlCognitiveStore store,ControlNativeCognition engine,
            ControlWorkEvidence.Lease lease,ControlNativeCognition.Kernel call)throws Exception{
        JSONObject request=lease.request();if(!OP.equals(request.opt("operation")))return null;
        requireAdmitted(request);
        JSONObject task=tasks.task(lease.id()),result=task==null?null:task.optJSONObject("result");
        if(result==null||!lease.current()||!lease.digest().equals(pin(result)))throw new SecurityException("Selected original principle Work changed.");
        JSONObject scope=request.getJSONObject("reviewedGoalLearningCycle"),study=result.optJSONObject("sourceRelationalPrincipleEvidence");
        if(study==null)return null;
        JSONObject capsule=study.optJSONObject("portablePrincipleCapsule"),body=capsule==null?null:capsule.optJSONObject("body"),report=study.optJSONObject("body");
        if(body==null||report==null)return null;
        if(!"asterion.control.portable-observed-principle-capsule/1".equals(body.opt("schema"))||
            !"asterion.control.source-relational-principle-evidence/1".equals(report.opt("schema"))||
            !pin(body).equals(capsule.opt("digest"))||!pin(report).equals(study.opt("digest"))||
            !Boolean.FALSE.equals(body.opt("historicalValuesRetained"))||!Boolean.FALSE.equals(body.opt("activationAuthorized"))||!Boolean.FALSE.equals(body.opt("externalEffectsAuthorized"))||
            !Boolean.TRUE.equals(result.opt("hostOriginalCompetenceSourcesRevalidated"))||!Boolean.TRUE.equals(result.opt("hostSelectedOriginalSourcesRevalidated"))||
            !Boolean.TRUE.equals(result.opt("hostWholeGoalLearningStudySourcePartitionsRevalidated"))||!Boolean.TRUE.equals(result.opt("complete"))||
            !Boolean.FALSE.equals(result.opt("externalEffectsAuthorized"))||!Boolean.FALSE.equals(result.opt("activationAuthorized"))||
            !scope.getString("reviewDigest").equals(result.opt("reviewedUnifiedGoalStudyScopeDigest"))||!scope.getString("sourceAndSkillBasisDigest").equals(result.opt("sourceAndSkillBasisDigest")))
            throw new SecurityException("Settled original principle Work provenance changed.");
        JSONArray rules=body.getJSONArray("rules");if(rules.length()==0)return null;if(rules.length()>256)throw new SecurityException("Portable principle extent changed.");
        JSONObject partitions=scope.getJSONObject("studyPartitions");
        if(!partitions.getJSONArray("fitSourceIds").toString().equals(report.getJSONArray("fitSourceIds").toString())||
            !partitions.getJSONArray("wholeGoalEvaluationSourceIds").toString().equals(report.getJSONArray("independentEvaluationSourceIds").toString()))throw new SecurityException("Portable principle partitions changed.");
        JSONObject fresh=review(app,tasks,store,engine,scope.getString("project"),scope.getString("conversation"),scope.getString("originalObjective"),
            scope.getJSONArray("reviewedSourceRefs"),partitions,call);
        if(!pin(fresh).equals(pin(scope)))throw new SecurityException("Portable principle original reviewed source basis is no longer current.");
        JSONObject basis=choices(app,tasks,store,engine,scope.getString("project"),scope.getString("conversation"),scope.getString("originalObjective"),scope.getJSONArray("reviewedSourceRefs"),call);
        HashMap<String,JSONObject> byId=new HashMap<>();JSONArray original=basis.getJSONArray("actualOriginalStudySources");
        for(int i=0;i<original.length();i++){JSONObject source=original.getJSONObject(i);byId.put(source.getString("sourceId"),source);}
        HashSet<String> fit=new HashSet<>(),heldout=new HashSet<>();for(int i=0;i<partitions.getJSONArray("fitSourceIds").length();i++)fit.add(partitions.getJSONArray("fitSourceIds").getString(i));
        for(int i=0;i<partitions.getJSONArray("wholeGoalEvaluationSourceIds").length();i++)heldout.add(partitions.getJSONArray("wholeGoalEvaluationSourceIds").getString(i));
        HashMap<String,String> witnessRoles=new HashMap<>();JSONArray deps=body.getJSONArray("sourceDependencies");
        for(int i=0;i<deps.length();i++){JSONObject dep=deps.getJSONObject(i),source=byId.get(dep.getString("sourceId"));String id=dep.getString("sourceId"),sha=dep.getString("sourceSha256");
            if(source==null||!sha.equals(source.opt("sourceSha256"))||!dep.getString("sourceScopeDigest").equals(source.opt("sourceScopeDigest"))||!fit.contains(id)&&!heldout.contains(id)||witnessRoles.put(sha,fit.contains(id)?"fit":"holdout")!=null)
                throw new SecurityException("Portable principle original observation pin changed.");}
        for(int i=0;i<rules.length();i++){JSONObject rule=rules.getJSONObject(i),r=rule.getJSONObject("body");if(!pin(r).equals(rule.opt("digest"))||!Boolean.TRUE.equals(r.opt("qualifiedOnObservedSourceDisjointCases")))throw new SecurityException("Portable principle rule changed.");
            JSONArray pins=r.getJSONArray("sourcePins");HashSet<String> seen=new HashSet<>();int train=0,evaluation=0;
            for(int j=0;j<pins.length();j++){String p=pins.getString(j),role=witnessRoles.get(p);if(role==null||!seen.add(p))throw new SecurityException("Portable principle witness changed.");if("fit".equals(role))train++;else evaluation++;}
            if(train<2||evaluation<1)throw new SecurityException("Portable principle independent witnesses unavailable.");}
        if(!lease.current())throw new SecurityException("Selected original principle Work changed during revalidation.");
        return new JSONObject().put("schema","asterion.control.reviewed-work-principle-attachment/1").put("taskId",lease.id()).put("resultDigest",lease.digest())
            .put("originalStudyDigest",study.getString("digest")).put("reviewedOriginalStudyScopeDigest",scope.getString("reviewDigest"))
            .put("portablePrincipleCapsule",capsule).put("sourceDependencies",scope.getJSONArray("sourceDependencies"))
            .put("hostSelectedOriginalSourcesRevalidated",true).put("historicalValuesAreNotInvocationDefaults",true)
            .put("externalEffectsAuthorized",false).put("activationAuthorized",false);
    }

}
