package com.asterion.control;

import org.json.JSONArray;
import org.json.JSONObject;
import java.nio.charset.StandardCharsets;
import java.util.HashMap;
import java.util.ArrayList;
import java.util.List;
import java.util.HashSet;
import java.util.Map;
import java.util.Set;

/** Isolated, source-grounded interconnected evolution. Actual current
 * original source documents and predecessor Work receipt are loaded by the
 * host; source snapshots, replacement code, and activation commands cannot
 * be supplied by an arbitrary caller. The successor remains a proposal. */
final class ControlSelfEvolutionBundle {
    static final String OP="cognition.integration.self_evolution_bundle.work",NATIVE="cognition.engineering.self.evolution_bundle.qualify",
        ROLLBACK="cognition.engineering.self.evolution_bundle.rollback",AUTH="asterion.control.owner-reviewed-interconnected-self-evolution/1";
    private static JSONObject budget()throws Exception{
        return new JSONObject().put("memoryBytes",192L<<20).put("steps",24000000).put("primitiveWork",900000000)
            .put("maxSourceAlternatives",256).put("maxCandidateEvaluations",640).put("maxChangedSourceExpressions",3)
            .put("maxRetainedRepairFrontier",12).put("maxTrainingPerPort",24).put("maxAssignments",18000)
            .put("maxObservationClasses",3000).put("maxCompositionDepth",3);
    }
    private record Prior(JSONObject task,JSONObject scope,JSONObject result,JSONArray sourceOverlays){}
    private record EvolutionLink(JSONObject result){}
    /** Resolve the exact predecessor chain iteratively. A long valid history
     * is not a permanent source competence ceiling. Check every live source
     * and every immutable successor pin, without recursive stack growth or
     * repeatedly copying the accumulated overlay array. */
    private static Prior prior(ControlCognitiveTasks tasks,ControlCognitiveStore store,String id,String digest)throws Exception{
        Set<String> seen=new HashSet<>();List<EvolutionLink> links=new ArrayList<>();
        long retained=0;Runtime runtime=Runtime.getRuntime();
        JSONObject selected=null,scope=null,previous=null;
        while(true){
            if(!seen.add(id))throw new SecurityException("Original source evolution lineage cycle.");
            JSONObject task=tasks.task(id),request=task.getJSONObject("request"),result=task.getJSONObject("result");
            if(selected==null)selected=task;
            if(!("completed".equals(task.opt("status"))||"blocked".equals(task.opt("status")))||
                task.optBoolean("workerActive",false)||task.optBoolean("deletionPending",false)||!task.optString("requestedControl").isEmpty()||
                !ControlCognitiveTasks.requestSha256(result).equals(digest)||!Boolean.FALSE.equals(result.opt("publicationAuthorized"))||
                !Boolean.FALSE.equals(result.opt("externalEffectsAuthorized")))throw new SecurityException("Exact independently assessed predecessor source system required.");
            // Approximate retained decoded JSON size conservatively. Resource
            // exhaustion is deferred, not evidence that the chain is invalid.
            retained=Math.addExact(retained,Math.multiplyExact((long)task.toString().length(),8L));
            long available=runtime.maxMemory()-(runtime.totalMemory()-runtime.freeMemory());
            if(retained>runtime.maxMemory()||available<0)throw new IllegalStateException("Resource grant cannot presently retain the original evolution lineage.");
            if(OP.equals(request.opt("operation"))){
                if(!"native-interconnected-self-evolution-independently-qualified".equals(result.opt("state"))||!Boolean.FALSE.equals(result.opt("productionKernelActivated"))||!Boolean.FALSE.equals(result.opt("productionKernelActivationAuthorized")))throw new SecurityException("Only a previously independently qualified isolated evolution can succeed.");
                JSONObject priorScope=request.getJSONObject("reviewedSelfEvolutionBundle"),scopeBody=new JSONObject(priorScope.toString());String scopePin=scopeBody.getString("reviewDigest");scopeBody.remove("reviewDigest");
                if(!scopePin.equals(ControlCognitiveTasks.requestSha256(scopeBody)))throw new SecurityException("Original prior evolution review changed.");
                JSONArray upgrades=priorScope.getJSONArray("reviewedUpgrades");for(int i=0;i<upgrades.length();i++)if(!ControlDocumentObjectiveWork.current(store,upgrades.getJSONObject(i).getJSONObject("independentReference")))throw new SecurityException("Prior component reference revoked.");
                for(String k:new String[]{"independentEvaluationDocument","independentEvolutionScenarioDocument","independentMigrationEvaluationDocument"}){JSONObject d=priorScope.optJSONObject(k);if(d!=null&&!ControlDocumentObjectiveWork.current(store,d))throw new SecurityException("Prior independent evolution assessment revoked.");}
                links.add(new EvolutionLink(result));id=priorScope.getString("priorTaskId");digest=priorScope.getString("priorResultDigest");continue;
            }
            if(!ControlSourceSystemInvention.OP.equals(request.opt("operation"))||!"asterion.control.invented-source-system/1".equals(result.opt("schema"))||
                !"native-independent-source-system-package-proposed".equals(result.opt("state"))||!Boolean.FALSE.equals(result.opt("productionActivationAuthorized"))||
                !NexusLibraryProtocol.sha(result.optString("frozenProgramDigest")))throw new SecurityException("Exact independently assessed predecessor source system required.");
            scope=request.getJSONObject("reviewedSystemInvention");ControlSourceSystemInvention.admit(store,scope);previous=result;break;
        }
        JSONArray overlays=new JSONArray();
        for(int i=links.size()-1;i>=0;i--){EvolutionLink link=links.get(i);JSONObject result=link.result;
            JSONObject sealed=result.getJSONObject("qualifiedEvolutionBundle"),body=sealed.getJSONObject("body"),successor=body.getJSONObject("successorSystem");
            if(!NexusLibraryProtocol.sha(sealed.optString("digest"))||!Boolean.FALSE.equals(body.opt("productionKernelActivationAuthorized"))||
                !previous.getString("frozenProgramDigest").equals(body.opt("predecessorProgramDigest"))||
                !successor.getString("frozenProgramDigest").equals(body.opt("successorProgramDigest"))||
                !ControlCognitiveTasks.requestSha256(new JSONObject().put("rows",body.getJSONArray("componentUpgrades"))).equals(ControlCognitiveTasks.requestSha256(new JSONObject().put("rows",result.getJSONArray("actualComponentUpgrades")))))throw new SecurityException("Isolated predecessor successor lineage changed.");
            JSONArray changes=body.getJSONArray("componentUpgrades");for(int j=0;j<changes.length();j++)overlays.put(changes.getJSONObject(j));previous=successor;
        }
        return new Prior(selected,scope,previous,overlays);
    }
    static JSONObject review(ControlCognitiveTasks tasks,ControlCognitiveStore store,String priorTask,String priorDigest,String objective,
                              JSONArray upgrades,JSONObject acceptance,JSONObject scenarios,String migrationObjective,JSONObject migrationAcceptance)throws Exception{
        Prior p=prior(tasks,store,priorTask,priorDigest);String project=p.scope.getString("project");
        if(objective==null||objective.isBlank()||objective.length()>32768||upgrades==null||upgrades.length()<2)
            throw new SecurityException("Original interconnected evolution objective and at least two source upgrade objectives required.");
        JSONArray originals=p.scope.getJSONArray("reviewedSourceRepositoryDocuments");Map<String,JSONObject> byRoot=new HashMap<>();
        Set<String> used=new HashSet<>(),roots=new HashSet<>(),hashes=new HashSet<>();
        for(int i=0;i<originals.length();i++){JSONObject source=originals.getJSONObject(i);String root=source.getString("sourceRoot");roots.add(root);hashes.add(source.getString("sourceSha256"));byRoot.put(root,source);}
        JSONObject priorAssessment=p.scope.optJSONObject("independentEvaluationDocument");
        if(priorAssessment!=null){roots.add(priorAssessment.getString("sourceRoot"));hashes.add(priorAssessment.getString("sourceSha256"));}
        JSONArray priorDeps=p.task.getJSONObject("request").optJSONArray("sourceDependencies");if(priorDeps!=null){for(int i=0;i<priorDeps.length();i++)roots.add(priorDeps.getString(i));JSONObject live=store.sourceMetadataFor(roots);for(String root:roots){JSONObject meta=live.optJSONObject(root);if(meta!=null&&!meta.optString("sha256").isEmpty())hashes.add(meta.getString("sha256"));}}

        JSONArray reviewed=new JSONArray();
        for(int i=0;i<upgrades.length();i++){JSONObject row=upgrades.getJSONObject(i);String root=row.getString("sourceRoot"),repairObjective=row.getString("repairObjective");
            if(!byRoot.containsKey(root)||!used.add(root)||repairObjective.isBlank()||repairObjective.length()>16384)throw new SecurityException("Upgrade must name each exact original source component and its actual objective.");
            JSONObject reference=independent(store,project,row.getJSONObject("independentReference"),roots,hashes);
            reviewed.put(new JSONObject().put("sourceRoot",root).put("repairObjective",repairObjective).put("independentReference",reference));}
        JSONObject accept=independent(store,project,acceptance,roots,hashes),workflow=independent(store,project,scenarios,roots,hashes);
        boolean migrationRequested=migrationObjective!=null&&!migrationObjective.isBlank();if(migrationRequested&&(migrationObjective.length()>32768||migrationAcceptance==null)||!migrationRequested&&migrationAcceptance!=null)
            throw new SecurityException("Changed state representation requires an exact separate migration objective and assessment.");
        JSONObject migration=migrationRequested?independent(store,project,migrationAcceptance,roots,hashes):null;
        JSONObject s=new JSONObject().put("schema",AUTH).put("project",project).put("priorTaskId",priorTask).put("priorResultDigest",priorDigest)
            .put("priorSourceReviewDigest",p.scope.getString("reviewDigest")).put("objective",objective).put("reviewedUpgrades",reviewed)
            .put("independentEvaluationDocument",accept).put("independentEvolutionScenarioDocument",workflow)
            .put("migrationObjective",migrationRequested?migrationObjective:"").put("independentMigrationEvaluationDocument",migration==null?JSONObject.NULL:migration)
            .put("localBudget",budget()).put("productionKernelActivationAuthorized",false).put("publicationAuthorized",false).put("externalEffectsAuthorized",false);
        return s.put("reviewDigest",ControlCognitiveTasks.requestSha256(s));
    }
    private static JSONObject independent(ControlCognitiveStore store,String project,JSONObject selected,Set<String> roots,Set<String> hashes)throws Exception{
        JSONObject doc=ControlDocumentObjectiveWork.scope(store,selected,project);
        if(!roots.add(doc.getString("sourceRoot"))||!hashes.add(doc.getString("sourceSha256")))throw new SecurityException("Distinct original source evidence and independent assessment required.");
        return doc;
    }
    static JSONObject admit(ControlCognitiveTasks tasks,ControlCognitiveStore store,JSONObject granted)throws Exception{
        JSONObject fresh=review(tasks,store,granted.getString("priorTaskId"),granted.getString("priorResultDigest"),granted.getString("objective"),granted.getJSONArray("reviewedUpgrades"),
            granted.getJSONObject("independentEvaluationDocument"),granted.getJSONObject("independentEvolutionScenarioDocument"),granted.optString("migrationObjective"),
            granted.optJSONObject("independentMigrationEvaluationDocument"));
        if(!ControlCognitiveTasks.requestSha256(fresh).equals(ControlCognitiveTasks.requestSha256(granted)))throw new SecurityException("Original source evolution review changed.");
        Prior p=prior(tasks,store,fresh.getString("priorTaskId"),fresh.getString("priorResultDigest"));JSONArray docs=p.scope.getJSONArray("reviewedSourceRepositoryDocuments"),deps=new JSONArray();
        for(int i=0;i<docs.length();i++)deps.put(docs.getJSONObject(i).getString("sourceRoot"));
        JSONObject priorAssessment=p.scope.optJSONObject("independentEvaluationDocument");if(priorAssessment!=null)deps.put(priorAssessment.getString("sourceRoot"));
        JSONArray predecessorDeps=p.task.getJSONObject("request").optJSONArray("sourceDependencies");Set<String> dependencyIds=new HashSet<>();for(int i=0;i<deps.length();i++)dependencyIds.add(deps.getString(i));
        if(predecessorDeps!=null)for(int i=0;i<predecessorDeps.length();i++){String id=predecessorDeps.getString(i);if(dependencyIds.add(id))deps.put(id);}

        JSONArray upgrades=fresh.getJSONArray("reviewedUpgrades");for(int i=0;i<upgrades.length();i++)deps.put(upgrades.getJSONObject(i).getJSONObject("independentReference").getString("sourceRoot"));
        for(String k:new String[]{"independentEvaluationDocument","independentEvolutionScenarioDocument","independentMigrationEvaluationDocument"}){JSONObject d=fresh.optJSONObject(k);if(d!=null)deps.put(d.getString("sourceRoot"));}
        return new JSONObject().put("operation",OP).put("hostSelfEvolutionBundleAuthority",AUTH).put("reviewedSelfEvolutionBundle",fresh).put("project",fresh.getString("project"))
            .put("sourceDependencies",deps).put("hostEvidenceTaskDependencies",new JSONArray().put(fresh.getString("priorTaskId")))
            .put("memory_bytes",Math.multiplyExact(fresh.getJSONObject("localBudget").getLong("memoryBytes"),4L));
    }
    private static String load(ControlCognitiveStore store,JSONObject selected)throws Exception{
        if(!ControlDocumentObjectiveWork.current(store,selected))throw new SecurityException("Original source evidence revoked.");
        JSONObject doc=store.sourceSnapshot(selected.getString("sourceRoot"));String text=doc.getString("text");ControlSourceSystemInvention.requireSourceByteHeadroom((long)text.length()*8L);byte[] bytes=text.getBytes(StandardCharsets.UTF_8);
        if(!NexusLibraryProtocol.hash(bytes).equals(selected.opt("sourceSha256"))||!selected.getString("sourceRevision").equals(doc.opt("revision")))
            throw new SecurityException("Original source evidence changed.");return text;
    }
    private static JSONObject manifest(JSONObject snapshot)throws Exception{
        JSONObject out=new JSONObject();JSONArray files=snapshot.getJSONArray("files");for(int i=0;i<files.length();i++){JSONObject f=files.getJSONObject(i);String path=f.getString("path"),sha=NexusLibraryProtocol.hash(f.getString("source").getBytes(StandardCharsets.UTF_8));if(out.has(path)||f.has("sha256")&&!sha.equals(f.opt("sha256")))throw new SecurityException("Exact source overlay manifest changed.");out.put(path,sha);}return out;
    }
    private static JSONObject materialize(ControlCognitiveStore store,JSONObject pin,JSONArray overlays)throws Exception{
        JSONObject snapshot=new JSONObject(load(store,pin));String root=pin.getString("sourceRoot");
        for(int i=0;i<overlays.length();i++){JSONObject upgrade=overlays.getJSONObject(i);if(!root.equals(upgrade.opt("sourceRoot")))continue;
            if(!ControlCognitiveTasks.requestSha256(manifest(snapshot)).equals(ControlCognitiveTasks.requestSha256(upgrade.getJSONObject("sourceManifestBefore"))))
                throw new SecurityException("Isolated source successor does not preserve exact preceding snapshot.");
            JSONArray changes=upgrade.getJSONObject("actualSourceTransaction").getJSONArray("sourceEdits"),files=snapshot.getJSONArray("files");Set<String> seen=new HashSet<>();
            for(int j=0;j<changes.length();j++){JSONObject edit=changes.getJSONObject(j);String path=edit.getString("path"),before=edit.getString("beforeSource"),after=edit.getString("afterSource");JSONObject row=null;
                for(int k=0;k<files.length();k++)if(path.equals(files.getJSONObject(k).opt("path"))){row=files.getJSONObject(k);break;}
                if(!seen.add(path)||row==null||!before.equals(row.opt("source"))||before.equals(after)||!NexusLibraryProtocol.hash(before.getBytes(StandardCharsets.UTF_8)).equals(edit.opt("beforeSha256"))||
                    !NexusLibraryProtocol.hash(after.getBytes(StandardCharsets.UTF_8)).equals(edit.opt("afterSha256")))throw new SecurityException("Prior qualified source replacement bytes changed.");
                row.put("source",after).put("sha256",edit.getString("afterSha256"));}
            if(!ControlCognitiveTasks.requestSha256(manifest(snapshot)).equals(ControlCognitiveTasks.requestSha256(upgrade.getJSONObject("sourceManifestAfter"))))
                throw new SecurityException("Qualified source overlay manifest differs.");
        }return snapshot;
    }
    private static JSONObject assessment(ControlCognitiveStore store,JSONObject doc)throws Exception{
        return new JSONObject().put("sourceRoot",doc.getString("sourceRoot")).put("sha256",doc.getString("sourceSha256")).put("text",load(store,doc));
    }
    static JSONObject quantum(ControlCognitiveTasks tasks,ControlCognitiveStore store,JSONObject request,ControlNativeCognition.Kernel call)throws Exception{
        if(!OP.equals(request.opt("operation"))||!AUTH.equals(request.opt("hostSelfEvolutionBundleAuthority")))throw new SecurityException("Exact reviewed interconnected evolution required.");
        for(String k:new String[]{"priorSystem","reviewedComponents","program","snapshot","checkpoint","qualifiedEvolutionBundle"})if(request.has(k))throw new SecurityException("Arbitrary source replacement or activation is not admitted.");
        JSONObject scope=request.getJSONObject("reviewedSelfEvolutionBundle"),checked=admit(tasks,store,scope);
        if(!checked.getString("project").equals(request.opt("project")))throw new SecurityException("Original evolution project scope changed.");
        Prior prior=prior(tasks,store,scope.getString("priorTaskId"),scope.getString("priorResultDigest"));
        Map<String,JSONObject> upgrades=new HashMap<>();JSONArray selected=scope.getJSONArray("reviewedUpgrades");for(int i=0;i<selected.length();i++){JSONObject row=selected.getJSONObject(i);upgrades.put(row.getString("sourceRoot"),row);}
        JSONArray original=prior.scope.getJSONArray("reviewedSourceRepositoryDocuments"),components=new JSONArray();for(int i=0;i<original.length();i++){
            JSONObject pin=original.getJSONObject(i);String root=pin.getString("sourceRoot");JSONObject row=new JSONObject().put("sourceRoot",root).put("snapshot",materialize(store,pin,prior.sourceOverlays)),upgrade=upgrades.get(root);
            if(upgrade!=null)row.put("repairObjective",upgrade.getString("repairObjective")).put("referenceSnapshot",new JSONObject(load(store,upgrade.getJSONObject("independentReference"))));components.put(row);}
        JSONObject q=new JSONObject().put("operation",NATIVE).put("objective",scope.getString("objective")).put("sourceRoot","owner-evolution:"+scope.getString("reviewDigest"))
            .put("priorSystem",prior.result).put("reviewedComponents",components).put("grant",ControlSourceSystemInvention.admittedBudget(scope,request))
            .put("independentEvaluationDocument",assessment(store,scope.getJSONObject("independentEvaluationDocument")))
            .put("independentEvolutionScenarioDocument",assessment(store,scope.getJSONObject("independentEvolutionScenarioDocument")));
        if(!scope.optString("migrationObjective").isBlank())q.put("migrationObjective",scope.getString("migrationObjective")).put("independentMigrationEvaluationDocument",assessment(store,scope.getJSONObject("independentMigrationEvaluationDocument")));
        JSONObject r=call.call(q);admit(tasks,store,scope);
        if(!"asterion.control.interconnected-self-evolution-assessment/1".equals(r.opt("schema"))||!scope.getString("objective").equals(r.opt("originalEvolutionObjective"))||
            !Boolean.FALSE.equals(r.opt("productionKernelActivated"))||!Boolean.FALSE.equals(r.opt("productionKernelActivationAuthorized"))||
            !Boolean.FALSE.equals(r.opt("publicationAuthorized"))||!Boolean.FALSE.equals(r.opt("externalEffectsAuthorized")))throw new SecurityException("Unexpected source evolution authority.");
        JSONObject qualified=r.optJSONObject("qualifiedEvolutionBundle");
        if(qualified!=null&&(!"native-interconnected-self-evolution-independently-qualified".equals(r.opt("state"))||
            !NexusLibraryProtocol.sha(qualified.optString("digest"))||r.optInt("actualPreservedPublicOutputObservations",0)<=0||r.optInt("actualImprovedPublicWorkflowSteps",0)<=0||
            !Boolean.FALSE.equals(qualified.getJSONObject("body").opt("productionKernelActivationAuthorized"))))throw new SecurityException("Unqualified source evolution cannot be retained.");
        return r.put("exactReviewedOriginalSourcesStillLive",true).put("isolatedCandidateOnly",true).put("complete",true).put("objectiveComplete",false);
    }
    /** Resolve exact completed bundle and every live original source in its
     * prior chain; runtime never accepts a caller-supplied signed-looking bundle. */
    static JSONObject runtimeBinding(ControlCognitiveTasks tasks,ControlCognitiveStore store,String taskId,String resultDigest)throws Exception{
        Prior resolved=prior(tasks,store,taskId,resultDigest);JSONObject task=resolved.task,request=task.getJSONObject("request"),result=task.getJSONObject("result");
        if(!OP.equals(request.opt("operation"))||!"native-interconnected-self-evolution-independently-qualified".equals(result.opt("state")))throw new SecurityException("Independent interconnected source evolution Work required.");
        JSONObject reviewed=request.getJSONObject("reviewedSelfEvolutionBundle"),admitted=admit(tasks,store,reviewed),seal=result.getJSONObject("qualifiedEvolutionBundle");
        return new JSONObject().put("taskId",taskId).put("resultDigest",resultDigest).put("project",reviewed.getString("project")).put("qualifiedBundleDigest",seal.getString("digest")).put("qualifiedEvolutionBundle",seal).put("sourceDependencies",admitted.getJSONArray("sourceDependencies"));
    }

}
