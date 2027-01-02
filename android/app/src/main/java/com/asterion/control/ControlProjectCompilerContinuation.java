package com.asterion.control;
import android.content.Context;
import org.json.JSONArray;
import org.json.JSONObject;
import java.nio.charset.StandardCharsets;
import java.util.HashSet;
import java.util.HashMap;
import java.util.TreeSet;
import java.util.Set;

/** Exact retained original Work source draft -> reviewed compiler plan ->
 * previously authorized paired worker observation -> isolated next candidate.
 * This host route cannot start a compiler, write an original repo or activate. */
final class ControlProjectCompilerContinuation {
    static final String OP="cognition.integration.project_compiler_continuation.work",NATIVE="cognition.engineering.project.compiler_repair_continuation",AUTH="asterion.control.owner-reviewed-project-compiler-continuation/1";
    private record Root(JSONObject task,JSONObject result,JSONObject request,JSONObject repository,String project,JSONObject indexedSnapshot){}
    private static JSONObject budget()throws Exception{return new JSONObject().put("memoryBytes",224L<<20).put("steps",8000000).put("primitiveWork",250000000);}
    private static String hash(String x)throws Exception{return NexusLibraryProtocol.hash(x.getBytes(StandardCharsets.UTF_8));}
    private static JSONObject settled(ControlCognitiveTasks tasks,String id,String pin)throws Exception{
        JSONObject t=tasks.task(id),r=t.getJSONObject("result");if(!Set.of("completed","blocked").contains(t.optString("status"))||t.optBoolean("workerActive",false)||t.optBoolean("deletionPending",false)||!t.optString("requestedControl").isEmpty()||!ControlCognitiveTasks.requestSha256(r).equals(pin))throw new SecurityException("Exact settled original source Work required.");
        return t;
    }
    private static Root root(ControlCognitiveTasks tasks,ControlCognitiveStore store,String id,String pin)throws Exception{
        JSONObject t=settled(tasks,id,pin),request=t.getJSONObject("request"),result=t.getJSONObject("result");String op=request.getString("operation");JSONObject repo=null,indexedSnapshot=null;
        if(ControlNaturalSourceProject.OP.equals(op)){JSONObject scope=request.getJSONObject("reviewedNaturalSourceProject");ControlNaturalSourceProject.admit(store,scope);repo=scope.optJSONObject("reviewedRepository");}
        else if(ControlWholeProjectGoal.OP.equals(op)){JSONObject scope=request.getJSONObject("reviewedWholeProjectGoal");ControlWholeProjectGoal.admit(store,scope);repo=scope.getJSONObject("reviewedDocuments").optJSONObject("originalRepository");}
        else if(ControlSourceSystemInvention.OP.equals(op)){ControlSourceSystemInvention.admit(store,request.getJSONObject("reviewedSystemInvention"));}
        else if(ControlIndexedSystemInvention.OP.equals(op)){ControlIndexedSystemInvention.admit(tasks,store,request.getJSONObject("reviewedIndexedSystemInvention"));}
        else if(ControlRepositoryAlgorithmExtension.OP.equals(op)){JSONObject scope=request.getJSONObject("reviewedRepositoryAlgorithmExtension");ControlRepositoryAlgorithmExtension.admit(store,scope);repo=scope.getJSONObject("reviewedDocuments").getJSONObject("originalRepository");}
        else if(ControlRepositoryAcquisition.OBJECTIVE_REPAIR_OPERATION.equals(op)&&ControlRepositoryAcquisition.productionCandidateQualification(result)){
            // Preserve the established native-replayed production candidate
            // qualification path. It already reopens the entire source basis.
            ControlRepositoryAcquisition.reviewedDocumentedCandidateArtifact(tasks,store,id,pin);
        }
        else if(ControlRepositoryAcquisition.OBJECTIVE_REPAIR_OPERATION.equals(op)){
            boolean staticCandidate=ControlExactCompilerSource.staticCandidateAvailable(result),diagnostic=ControlExactCompilerSource.originalDiagnosticAvailable(result);
            if(!staticCandidate&&!diagnostic)throw new SecurityException("Original independently reviewed ordinary source Work required.");
            if(!ControlRepositoryAcquisition.retained(request)||!Boolean.TRUE.equals(request.opt("ownerRepositoryPermission"))||
                !request.getString("probeObjective").equals(result.opt("originalObjective"))||
                !tasks.reviewedResultCurrent(id,pin,request.getString("project"),request.optString("conversation_id","")))
                throw new SecurityException("Original retained repository objective or evidence changed.");
            // The original retained source/index must still exist. Lack of
            // executable native representation is not a compiler prerequisite.
            ControlRepositoryAcquisition.validateCurrent(store,request);ControlRepositoryAcquisition.validateContractCurrent(tasks,store,request);
            indexedSnapshot=ControlRepositoryAcquisition.hydrate(tasks,store,request);
            if(staticCandidate)ControlExactCompilerSource.verifyStaticCandidate(indexedSnapshot,result,request.getString("probeObjective"));
            if(!tasks.reviewedResultCurrent(id,pin,request.getString("project"),request.optString("conversation_id","")))
                throw new SecurityException("Original static source Work was withdrawn.");
        }
        else throw new SecurityException("Original independently reviewed ordinary source Work required.");
        if(result.optBoolean("productionActivationAuthorized",false)||result.optBoolean("externalEffectsAuthorized",false)||result.optBoolean("publicationAuthorized",false))throw new SecurityException("Isolated source artifact required.");
        return new Root(t,result,request,repo,request.getString("project"),indexedSnapshot);
    }
    private static String load(ControlCognitiveStore store,JSONObject pin)throws Exception{if(!ControlDocumentObjectiveWork.current(store,pin))throw new SecurityException("Original assessment/source evidence revoked.");
        JSONObject d=store.sourceSnapshot(pin.getString("sourceRoot"));String text=d.getString("text");if(text.getBytes(StandardCharsets.UTF_8).length>1024*1024||!hash(text).equals(pin.opt("sourceSha256"))||!pin.getString("sourceRevision").equals(d.opt("revision")))throw new SecurityException("Original source evidence bytes changed.");return text;}
    private static JSONObject document(ControlCognitiveStore store,JSONObject pin)throws Exception{return new JSONObject().put("sourceRoot",pin.getString("sourceRoot")).put("sha256",pin.getString("sourceSha256")).put("text",load(store,pin));}
    private static JSONObject checkedPlan(JSONObject plan)throws Exception{
        String raw=plan.getString("planJson"),pin=plan.getString("planSha256");JSONObject body=plan.getJSONObject("body"),decoded=new JSONObject(raw);
        if(!hash(raw).equals(pin)||!ControlCognitiveTasks.requestSha256(body).equals(ControlCognitiveTasks.requestSha256(decoded))||!"asterion.control.reviewed-project-verification-plan/1".equals(body.opt("schema"))||!Boolean.TRUE.equals(body.opt("ownerApprovalRequired"))||!Boolean.FALSE.equals(body.opt("newBuildAuthorized"))||!Boolean.FALSE.equals(body.opt("externalEffectsAuthorized"))||!Boolean.FALSE.equals(body.opt("productionActivationAuthorized")))throw new SecurityException("Exact original source worker plan changed.");
        JSONObject manifest=body.getJSONObject("candidateSourceManifest");JSONArray files=body.getJSONArray("candidateSourceFiles");if(files.length()==0||files.length()>256||manifest.length()!=files.length()||!NexusLibraryProtocol.sha(body.optString("candidateSourceManifestSha256")))throw new SecurityException("Exact candidate source inventory required.");
        Set<String> seen=new HashSet<>();for(int i=0;i<files.length();i++){JSONObject f=files.getJSONObject(i);String path=f.getString("path"),sha=hash(f.getString("source"));if(!seen.add(path)||path.startsWith("/")||path.contains("..")||path.contains("\\")||!sha.equals(f.opt("sha256"))||!sha.equals(manifest.opt(path)))throw new SecurityException("Exact candidate source file changed.");}
        if(!hash(body.getString("originalObjective")).equals(body.opt("originalObjectiveSha256")))throw new SecurityException("Original source objective changed.");
        verifyRetainedIncumbent(body);
        return body;
    }
    private static Set<String> jsonKeys(JSONObject object){Set<String> out=new HashSet<>();java.util.Iterator<String> keys=object.keys();while(keys.hasNext())out.add(keys.next());return out;}
    private static void verifyRetainedIncumbent(JSONObject body)throws Exception{
        JSONObject sealed=body.optJSONObject("retainedOriginalSourceIncumbent");if(sealed==null)return;JSONObject journal=sealed.getJSONObject("body"),record=journal.getJSONObject("actualOriginalIncumbentObservation"),current=body.getJSONObject("candidateSourceManifest"),old=record.getJSONObject("actualOriginalSourceManifest");
        if(!NexusLibraryProtocol.sha(sealed.optString("digest"))||!"asterion.control.original-source-incumbent-recovery/1".equals(journal.opt("schema"))||!same(body.getString("originalObjectiveSha256"),journal.opt("actualOriginalObjectiveSha256"))||!same(current,journal.getJSONObject("actualCurrentCandidateSourceManifest"))||!Boolean.FALSE.equals(journal.opt("externalEffectsAuthorized"))||!Boolean.FALSE.equals(journal.opt("productionActivationAuthorized"))||!Boolean.FALSE.equals(journal.opt("publicationAuthorized"))||!jsonKeys(current).equals(jsonKeys(old)))throw new SecurityException("Original source incumbent recovery changed.");
        JSONArray history=body.getJSONArray("priorCompilerAndBehaviorReceipts");if(history.length()!=body.getLong("generation"))throw new SecurityException("Original source incumbent generation lineage changed.");long ordinal=record.getLong("actualObservedGeneration");if(ordinal<0||ordinal>=history.length())throw new SecurityException("Original observed incumbent generation unavailable.");JSONObject observed=history.getJSONObject(Math.toIntExact(ordinal));
        if(observed.getLong("generation")!=ordinal||!same(old,observed.getJSONObject("sourceManifest"))||!same(record.opt("actualOriginalWorkerReceiptSha256"),observed.opt("workerReceiptSha256"))||!same(record.opt("actualOriginalApprovedPlanSha256"),observed.opt("approvedPlanSha256"))||!same(record.opt("actualOriginalWorkerProfileSha256"),observed.opt("workerProfileSha256"))||!same(record.opt("actualOriginalWorkerImageDigest"),observed.opt("workerImageDigest"))||!same(record.opt("actualOriginalMatchedProbeIds"),observed.opt("matchedOriginalProbeIds"))||!Boolean.valueOf(observed.getInt("compilerExitCode")==0).equals(record.opt("actualOriginalReportedCompilerAccepted")))throw new SecurityException("Original source incumbent observation changed.");
        JSONArray probes=body.getJSONArray("independentProbePlan"),checks=observed.getJSONArray("actualReportedProbeObservations");boolean complete=checks.length()==probes.length();for(int i=0;i<checks.length();i++)complete&=Boolean.TRUE.equals(checks.getJSONObject(i).opt("actualWorkerObservationPresent"));boolean fresh=complete&&probes.length()>0&&observed.getJSONArray("matchedOriginalProbeIds").length()==probes.length()&&observed.getInt("compilerExitCode")==0&&observed.optInt("actualIndependentAcceptanceExitCode",-1)==0&&"independent-original".equals(observed.optString("actualProbeEvidenceRole"));
        if(!Boolean.valueOf(complete).equals(record.opt("actualAllOriginalProbeObservationsPresent"))||!Boolean.valueOf(fresh).equals(record.opt("actualFreshIndependentOriginalBehaviorReported")))throw new SecurityException("Original source incumbent behavior receipt semantics changed.");
        JSONObject reconstructed=new JSONObject(current.toString());Set<String> seen=new HashSet<>();JSONArray units=journal.getJSONArray("actualRecoverableOriginalSourceUnits");for(int i=0;i<units.length();i++){JSONObject unit=units.getJSONObject(i);String path=unit.getString("path"),source=unit.getString("originalIncumbentSource"),pin=hash(source);if(!seen.add(path)||!current.has(path)||!current.getString(path).equals(unit.opt("actualCurrentSourceSha256"))||!pin.equals(unit.opt("actualOriginalIncumbentSourceSha256"))||!pin.equals(old.opt(path))||pin.equals(current.opt(path)))throw new SecurityException("Original source incumbent rollback preimage changed.");reconstructed.put(path,pin);}
        if(!same(reconstructed,old))throw new SecurityException("Original source incumbent rollback omitted changed source units.");
    }
    /** The separately reviewed original independent evaluation already
     * used to assess a draft may be replayed as regression evidence. Other
     * construction sources cannot be silently re-labelled independent. */
    private static Set<String> reviewedOriginalAssessmentRoots(JSONObject request)throws Exception{
        Set<String> out=new HashSet<>();String operation=request.optString("operation");JSONObject scope=null;
        if(ControlNaturalSourceProject.OP.equals(operation))scope=request.optJSONObject("reviewedNaturalSourceProject");
        else if(ControlWholeProjectGoal.OP.equals(operation)){JSONObject r=request.optJSONObject("reviewedWholeProjectGoal");scope=r==null?null:r.optJSONObject("reviewedDocuments");}
        else if(ControlSourceSystemInvention.OP.equals(operation))scope=request.optJSONObject("reviewedSystemInvention");
        else if(ControlRepositoryAlgorithmExtension.OP.equals(operation)){JSONObject r=request.optJSONObject("reviewedRepositoryAlgorithmExtension");scope=r==null?null:r.optJSONObject("reviewedDocuments");}
        if(scope!=null)for(String key:new String[]{"independentEvaluationDocument","featureAcceptance","repositoryWorkflowAcceptance"}){
            JSONObject doc=scope.optJSONObject(key);if(doc!=null)out.add(doc.getString("sourceRoot"));
        }
        return out;
    }
    static JSONArray assessmentChoices(ControlCognitiveTasks tasks,ControlCognitiveStore store,String candidateTask,String candidatePin)throws Exception{
        Root r=root(tasks,store,candidateTask,candidatePin);JSONArray all=ControlSourceSystemInvention.choices(store,r.project),selected=new JSONArray();
        Set<String> used=new HashSet<>();JSONArray original=r.request.optJSONArray("sourceDependencies");for(int i=0;original!=null&&i<original.length();i++)used.add(original.getString(i));
        Set<String> prior=reviewedOriginalAssessmentRoots(r.request);for(int i=0;i<all.length();i++){JSONObject row=all.getJSONObject(i);String root=row.optString("sourceRoot");if(!used.contains(root)||prior.contains(root))selected.put(row);}
        return selected;
    }
    static JSONObject exportPlan(ControlCognitiveTasks tasks,ControlCognitiveStore store,String id,String pin)throws Exception{return exportPlan(tasks,store,id,pin,"");}
    static JSONObject exportPlan(ControlCognitiveTasks tasks,ControlCognitiveStore store,String id,String pin,String alternative)throws Exception{
        Prior p=prior(tasks,store,id,pin,alternative);checkedPlan(p.plan);return p.plan;
    }
    static JSONArray candidateChoices(ControlCognitiveTasks tasks,ControlCognitiveStore store,String candidateTask,String candidatePin)throws Exception{
        Root r=root(tasks,store,candidateTask,candidatePin);JSONArray choices=new JSONArray(),routes=r.result.optJSONArray("nativeEngineeringRouteResults");
        if(routes==null){
            boolean originalOnly=ControlRepositoryAcquisition.OBJECTIVE_REPAIR_OPERATION.equals(r.request.opt("operation"))&&
                !ControlRepositoryAcquisition.productionCandidateQualification(r.result)&&!ControlExactCompilerSource.staticCandidateAvailable(r.result);
            if(!originalOnly&&ControlExactCompilerSource.hasSource(r.result))choices.put(new JSONObject().put("selector","").put("name","Original isolated source candidate"));
            return choices;
        }
        for(int i=0;i<routes.length();i++){
            JSONObject row=routes.getJSONObject(i),candidate=row.optJSONObject("result");
            if(!ControlExactCompilerSource.hasSource(candidate))continue;
            String selector=row.optString("reviewableOriginalSourceCandidateDigest","");choices.put(new JSONObject().put("selector",selector).put("name",row.optString("route","Original source strategy")));
        }
        if(choices.length()>1)for(int i=0;i<choices.length();i++)if(!NexusLibraryProtocol.sha(choices.getJSONObject(i).optString("selector")))throw new SecurityException("Original source candidate needs exact reviewed identity.");
        return choices;
    }
    private static String sourceCandidate(ControlCognitiveTasks tasks,ControlCognitiveStore store,String task,String pin,String selector)throws Exception{
        JSONArray choices=candidateChoices(tasks,store,task,pin);if(choices.length()==1&&selector.isEmpty())return "";
        if(!NexusLibraryProtocol.sha(selector))throw new SecurityException("Choose the exact original generated source candidate.");
        int matches=0;for(int i=0;i<choices.length();i++)if(selector.equals(choices.getJSONObject(i).optString("selector")))matches++;if(matches!=1)throw new SecurityException("Original source alternative no longer available.");return selector;
    }
    static JSONObject reviewPrepareCandidateDiagnostics(ControlCognitiveTasks tasks,ControlCognitiveStore store,String candidateTask,String candidatePin,String selector)throws Exception{
        Root r=root(tasks,store,candidateTask,candidatePin);selector=sourceCandidate(tasks,store,candidateTask,candidatePin,selector);
        JSONObject scope=new JSONObject().put("schema",AUTH).put("stage","prepare-candidate-diagnostics").put("project",r.project).put("candidateTask",candidateTask).put("candidateResultPin",candidatePin).put("diagnosticOnly",true).put("candidateDiagnosticOnly",true).put("reviewedOriginalSourceCandidateDigest",selector).put("localBudget",budget()).put("productionActivationAuthorized",false).put("externalEffectsAuthorized",false);
        return scope.put("reviewDigest",ControlCognitiveTasks.requestSha256(scope));
    }
    static JSONObject reviewPrepare(ControlCognitiveTasks tasks,ControlCognitiveStore store,String candidateTask,String candidatePin,JSONObject independent)throws Exception{return reviewPrepare(tasks,store,candidateTask,candidatePin,independent,"");}
    static JSONObject reviewPrepare(ControlCognitiveTasks tasks,ControlCognitiveStore store,String candidateTask,String candidatePin,JSONObject independent,String selector)throws Exception{
        selector=sourceCandidate(tasks,store,candidateTask,candidatePin,selector);
        Root r=root(tasks,store,candidateTask,candidatePin);JSONObject doc=ControlDocumentObjectiveWork.scope(store,independent,r.project);JSONArray used=r.request.optJSONArray("sourceDependencies");for(int i=0;used!=null&&i<used.length();i++)if(used.getString(i).equals(doc.getString("sourceRoot"))&&!reviewedOriginalAssessmentRoots(r.request).contains(doc.getString("sourceRoot")))throw new SecurityException("Select original independent assessment not used in candidate source Work.");
        JSONObject scope=new JSONObject().put("schema",AUTH).put("stage","prepare").put("project",r.project).put("candidateTask",candidateTask).put("candidateResultPin",candidatePin)
            .put("independentEvaluationDocument",doc).put("localBudget",budget()).put("productionActivationAuthorized",false).put("externalEffectsAuthorized",false);
        if(!selector.isEmpty())scope.put("reviewedOriginalSourceCandidateDigest",selector);
        if(reviewedOriginalAssessmentRoots(r.request).contains(doc.getString("sourceRoot")))scope.put("actualInitialAssessmentReusesOriginalCaseMaterial",true);
        return scope.put("reviewDigest",ControlCognitiveTasks.requestSha256(scope));
    }
    /** A settled original repository can be investigated by the actual
     * authorized compiler even if no native candidate or independent
     * outcome document exists. This review freezes only its original source. */
    private record DiagnosticSource(JSONObject snapshot,JSONObject document,JSONObject indexed){}
    private static DiagnosticSource diagnosticSource(ControlCognitiveTasks tasks,ControlCognitiveStore store,Root r)throws Exception{
        if(r.repository!=null)return new DiagnosticSource(new JSONObject(load(store,r.repository)),r.repository,null);
        if(r.indexedSnapshot!=null){
            String indexId=r.request.getString("indexedFromTaskId");JSONObject index=tasks.task(indexId),originalRequest=index.getJSONObject("request");
            JSONObject binding=new JSONObject().put("taskId",indexId).put("requestDigest",ControlCognitiveTasks.requestSha256(originalRequest))
                .put("objectiveWorkRequestDigest",ControlCognitiveTasks.requestSha256(r.request))
                .put("originalSourceManifestSha256",ControlCognitiveTasks.requestSha256(ControlExactCompilerSource.sourceManifest(r.indexedSnapshot)));
            return new DiagnosticSource(r.indexedSnapshot,null,binding);
        }
        if(ControlIndexedSystemInvention.OP.equals(r.request.optString("operation"))){JSONObject review=r.request.getJSONObject("reviewedIndexedSystemInvention");JSONArray indexes=review.getJSONArray("originalIndexes");if(indexes.length()==1){JSONObject index=indexes.getJSONObject(0),origin=tasks.task(index.getString("taskId")),originalRequest=origin.getJSONObject("request");if(!index.getString("requestDigest").equals(ControlCognitiveTasks.requestSha256(originalRequest)))throw new SecurityException("Exact original indexed diagnostic repository changed.");return new DiagnosticSource(ControlRepositoryAcquisition.hydrate(tasks,store,originalRequest),null,index);}}
        throw new SecurityException("Exact single reviewed original repository source required.");
    }
    static JSONObject reviewPrepareDiagnostics(ControlCognitiveTasks tasks,ControlCognitiveStore store,String candidateTask,String candidatePin)throws Exception{
        Root r=root(tasks,store,candidateTask,candidatePin);DiagnosticSource original=diagnosticSource(tasks,store,r);
        if(original.snapshot.optJSONArray("files")==null||original.snapshot.getJSONArray("files").length()==0||r.result.optString("originalObjective","").isBlank())throw new SecurityException("Original repository and objective must still be retained.");
        JSONObject scope=new JSONObject().put("schema",AUTH).put("stage","prepare-original-diagnostics").put("project",r.project).put("candidateTask",candidateTask).put("candidateResultPin",candidatePin).put("diagnosticOnly",true).put("localBudget",budget()).put("productionActivationAuthorized",false).put("externalEffectsAuthorized",false);
        if(original.document!=null)scope.put("originalRepository",original.document);else scope.put("originalIndexedRepository",original.indexed);
        return scope.put("reviewDigest",ControlCognitiveTasks.requestSha256(scope));
    }
    private record Prior(JSONObject task,JSONObject scope,JSONObject plan,Root root){}
    private static JSONObject alternative(JSONObject result,String id)throws Exception{
        if(!NexusLibraryProtocol.sha(id))throw new SecurityException("Exact compiler source alternative identity required.");
        JSONArray rows=result.getJSONArray("actualReviewedCompilerRepairAlternativePlans");JSONObject match=null;
        for(int i=0;i<rows.length();i++){JSONObject row=rows.getJSONObject(i);if(id.equals(row.optString("alternativeId"))){if(match!=null)throw new SecurityException("Ambiguous compiler source alternative.");match=row;}}
        if(match==null||!Boolean.TRUE.equals(match.opt("requiresSeparateExistingOwnerWorkerReview"))||!Boolean.FALSE.equals(match.opt("actualCompilerOrRuntimeExecuted"))||!Boolean.FALSE.equals(match.opt("actualOriginalBehaviorQualified")))throw new SecurityException("Exact unexecuted compiler source alternative no longer available.");
        JSONObject artifact=match.getJSONObject("actualExactOriginalCauseSourceRepair"),plan=match.getJSONObject("reviewedWorkerPlan"),body=checkedPlan(plan);
        if(!id.equals(artifact.opt("frozenCandidateDigest"))||!id.equals(body.opt("sourceRepairDigest"))||!same(artifact.getJSONObject("candidateSourceManifest"),body.getJSONObject("candidateSourceManifest")))throw new SecurityException("Exact original source alternative plan changed.");return match;
    }
    private static JSONObject repairArtifact(JSONObject result,String id)throws Exception{return id.isEmpty()?result.getJSONObject("isolatedSourceRepair"):alternative(result,id).getJSONObject("actualExactOriginalCauseSourceRepair");}
    private static Prior prior(ControlCognitiveTasks tasks,ControlCognitiveStore store,String id,String pin)throws Exception{return prior(tasks,store,id,pin,"");}
    private record PriorLink(String id,String pin,String alternative){}
    private static Prior prior(ControlCognitiveTasks tasks,ControlCognitiveStore store,String id,String pin,String alternative)throws Exception{
        // Every generation is separately reviewed. Walk its actual immutable
        // Work lineage iteratively rather than a fixed generation ceiling or
        // Java call-stack depth, and validate every edge in original order.
        java.util.ArrayDeque<PriorLink> chain=new java.util.ArrayDeque<>();Set<String> seen=new HashSet<>();
        while(true){if(!seen.add(id))throw new SecurityException("Compiler continuation lineage cycle.");JSONObject t=settled(tasks,id,pin),request=t.getJSONObject("request");
            if(!OP.equals(request.opt("operation"))||!AUTH.equals(request.opt("hostProjectCompilerContinuationAuthority")))throw new SecurityException("Original reviewed compiler Work required.");
            JSONObject scope=request.getJSONObject("reviewedProjectCompilerContinuation"),check=new JSONObject(scope.toString());String review=check.getString("reviewDigest");check.remove("reviewDigest");if(!review.equals(ControlCognitiveTasks.requestSha256(check)))throw new SecurityException("Original compiler continuation review changed.");
            chain.push(new PriorLink(id,pin,alternative));String stage=scope.getString("stage");if(Set.of("prepare","prepare-original-diagnostics","prepare-candidate-diagnostics").contains(stage))break;
            if(!Set.of("advance","prepare-fresh-assessment").contains(stage))throw new SecurityException("Original compiler continuation stage changed.");id=scope.getString("priorCompilerTask");pin=scope.getString("priorCompilerResultPin");alternative=scope.optString("priorCompilerAlternativeId","");
        }
        Prior parent=null;while(!chain.isEmpty()){PriorLink link=chain.pop();parent=priorFrame(tasks,store,link.id,link.pin,link.alternative,parent);}return parent;
    }
    private static boolean runtimeRepair(JSONObject artifact)throws Exception{
        String kind=artifact.optString("actualRepairEvidenceKind"),schema=artifact.optString("schema");if(kind.isEmpty())return false;
        boolean exact=switch(kind){
            case "reviewed-runtime-source-diagnostics-or-documentary-countermodel" -> Set.of("asterion.control.original-runtime-static-source-repair-candidate/1","asterion.control.runtime-documentary-static-source-repair-candidate/1","asterion.control.reviewed-runtime-original-architecture-source-repair/1").contains(schema)&&Boolean.FALSE.equals(artifact.opt("actualNativeInterpreterExecutionRequired"));
            case "reviewed-runtime-atomic-original-source-transaction-composition-unqualified" -> "asterion.control.reviewed-original-joint-runtime-source-repair/1".equals(schema);
            case "observed-runtime-native-interpreter-development-source-proposal-unqualified" -> "asterion.control.reviewed-native-development-runtime-source-repair/1".equals(schema)&&Boolean.TRUE.equals(artifact.opt("actualContainsInterpreterBasedDevelopmentCandidate"));
            default -> false;
        };
        if(!exact||!Boolean.FALSE.equals(artifact.opt("actualIndependentOriginalBehaviorEstablished"))||!Boolean.TRUE.equals(artifact.opt("freshIndependentOriginalBehaviorAssessmentRequired"))||!Boolean.FALSE.equals(artifact.opt("externalEffectsAuthorized"))||!Boolean.FALSE.equals(artifact.opt("productionActivationAuthorized"))||!Boolean.FALSE.equals(artifact.opt("publicationAuthorized")))throw new SecurityException("Unadmitted runtime source repair evidence contract.");return true;
    }
    private static Prior priorFrame(ControlCognitiveTasks tasks,ControlCognitiveStore store,String id,String pin,String selectedAlternative,Prior parent)throws Exception{
        JSONObject t=settled(tasks,id,pin),request=t.getJSONObject("request"),result=t.getJSONObject("result");if(!OP.equals(request.opt("operation"))||!AUTH.equals(request.opt("hostProjectCompilerContinuationAuthority")))throw new SecurityException("Original reviewed compiler Work required.");
        JSONObject scope=request.getJSONObject("reviewedProjectCompilerContinuation"),reviewBody=new JSONObject(scope.toString());String reviewPin=reviewBody.getString("reviewDigest");reviewBody.remove("reviewDigest");if(!reviewPin.equals(ControlCognitiveTasks.requestSha256(reviewBody)))throw new SecurityException("Original compiler continuation review changed.");Root r=parent==null?root(tasks,store,scope.getString("candidateTask"),scope.getString("candidateResultPin")):parent.root;
        boolean diagnostic=scope.optBoolean("diagnosticOnly",false),candidateDiagnostic=scope.optBoolean("candidateDiagnosticOnly",false);if(parent==null){if(candidateDiagnostic){sourceCandidate(tasks,store,scope.getString("candidateTask"),scope.getString("candidateResultPin"),scope.optString("reviewedOriginalSourceCandidateDigest",""));}else if(diagnostic){DiagnosticSource original=diagnosticSource(tasks,store,r);String key=original.document!=null?"originalRepository":"originalIndexedRepository";JSONObject exact=original.document!=null?original.document:original.indexed;if(!ControlCognitiveTasks.requestSha256(exact).equals(ControlCognitiveTasks.requestSha256(scope.getJSONObject(key))))throw new SecurityException("Original reviewed diagnostic repository revoked.");}
        else if(!ControlDocumentObjectiveWork.current(store,scope.getJSONObject("independentEvaluationDocument")))throw new SecurityException("Independent original behavior evidence revoked.");}
        JSONObject plan;
        if(Set.of("prepare","prepare-original-diagnostics","prepare-candidate-diagnostics").contains(scope.optString("stage"))){if(parent!=null)throw new SecurityException("Original compiler root unexpectedly has a parent.");JSONObject expected=candidateDiagnostic?reviewPrepareCandidateDiagnostics(tasks,store,scope.getString("candidateTask"),scope.getString("candidateResultPin"),scope.optString("reviewedOriginalSourceCandidateDigest","")):diagnostic?reviewPrepareDiagnostics(tasks,store,scope.getString("candidateTask"),scope.getString("candidateResultPin")):reviewPrepare(tasks,store,scope.getString("candidateTask"),scope.getString("candidateResultPin"),scope.getJSONObject("independentEvaluationDocument"),scope.optString("reviewedOriginalSourceCandidateDigest",""));if(!ControlCognitiveTasks.requestSha256(expected).equals(ControlCognitiveTasks.requestSha256(scope)))throw new SecurityException("Original compiler review changed.");if(!selectedAlternative.isEmpty())throw new SecurityException("Initial plan has no compiler repair alternative.");plan=result.getJSONObject("plan");}
        else if("prepare-fresh-assessment".equals(scope.optString("stage"))){
            if(parent==null||!selectedAlternative.isEmpty()||diagnostic||candidateDiagnostic)throw new SecurityException("Fresh source assessment must reopen an exact prior observed source phase.");
            verifyFreshScope(tasks,store,scope,parent);plan=result.getJSONObject("plan");verifyFreshPlan(parent.plan,plan,scope);
        }
        else{if(parent==null||!scope.getString("candidateTask").equals(parent.scope.getString("candidateTask"))||!scope.getString("candidateResultPin").equals(parent.scope.getString("candidateResultPin"))||!scope.getString("project").equals(parent.scope.getString("project"))||diagnostic!=parent.scope.optBoolean("diagnosticOnly",false)||candidateDiagnostic!=parent.scope.optBoolean("candidateDiagnosticOnly",false)||!same(scope.opt("independentEvaluationDocument"),parent.scope.opt("independentEvaluationDocument"))||!same(scope.opt("originalRepository"),parent.scope.opt("originalRepository"))||!same(scope.opt("originalIndexedRepository"),parent.scope.opt("originalIndexedRepository"))||!same(scope.opt("reviewedOriginalSourceCandidateDigest"),parent.scope.opt("reviewedOriginalSourceCandidateDigest")))throw new SecurityException("Original source root lineage changed.");JSONObject row=selectedAlternative.isEmpty()?null:alternative(result,selectedAlternative);if(row==null){JSONObject isolated=result.optJSONObject("isolatedSourceRepair");if(isolated!=null&&result.optJSONArray("actualReviewedCompilerRepairAlternativePlans")!=null&&NexusLibraryProtocol.sha(isolated.optString("frozenCandidateDigest")))row=alternative(result,isolated.getString("frozenCandidateDigest"));}plan=row==null?result.getJSONObject("nextReviewedWorkerPlan"):row.getJSONObject("reviewedWorkerPlan");JSONObject before=checkedPlan(parent.plan),after=checkedPlan(plan);if(after.getLong("generation")!=Math.addExact(before.getLong("generation"),1L)||!parent.plan.getString("planSha256").equals(after.opt("previousReviewedPlanSha256"))||!before.getString("originalObjectiveSha256").equals(after.opt("originalObjectiveSha256"))||!before.optString("diagnosticMode","").equals(after.optString("diagnosticMode","")))throw new SecurityException("Compiler repair source generation lineage changed.");
            if(row!=null){JSONObject artifact=row.getJSONObject("actualExactOriginalCauseSourceRepair"),edge=new JSONObject(artifact.toString()),binding=row.getJSONObject("actualPriorWorkerObservationBoundToSourceCandidate");
                if(runtimeRepair(artifact)){
                    edge.put("actualOriginalRuntimeDiagnostics",result.getJSONObject("actualWorkerRuntimeDiagnosticEvidence"));
                    JSONArray history=result.getJSONArray("actualRetainedWorkerReceiptHistory");if(history.length()==0)throw new SecurityException("Original runtime repair receipt lineage missing.");
                    JSONObject last=history.getJSONObject(history.length()-1);if(!binding.getString("actualOriginalWorkerReceiptSha256").equals(last.opt("workerReceiptSha256"))||!parent.plan.getString("planSha256").equals(last.opt("approvedPlanSha256")))throw new SecurityException("Original runtime diagnostic receipt lineage changed.");
                    edge.put("actualOriginalRuntimeBehaviorComparisons",last.getJSONArray("actualReportedProbeObservations"));
                }else edge.put("actualOriginalCompilerDiagnostics",result.getJSONObject("actualCompilerDiagnostics"));
                if(!Boolean.TRUE.equals(result.opt("actualPairedWorkerReceiptSourceMatched"))||!scope.getJSONObject("choice").getString("receiptSha256").equals(binding.opt("actualOriginalWorkerReceiptSha256"))||!binding.getString("actualOriginalWorkerReceiptSha256").equals(result.opt("actualPairedWorkerReceiptSha256"))||!parent.plan.getString("planSha256").equals(binding.opt("actualOriginalReviewedPlanSha256"))||!before.getString("originalObjectiveSha256").equals(binding.opt("actualOriginalObjectiveSha256"))||before.getLong("generation")!=binding.getLong("actualOriginalGeneration")||
                    !same(artifact.getJSONObject("originalSourceManifest"),before.getJSONObject("candidateSourceManifest"))||!same(before.opt("originalObligationContract"),after.opt("originalObligationContract"))||!same(before.getJSONArray("independentProbePlan"),after.getJSONArray("independentProbePlan"))||!same(before.opt("requiredWorkerProfileKind"),after.opt("requiredWorkerProfileKind"))||!same(before.opt("originalDiagnosticRepositoryIdentity"),after.opt("originalDiagnosticRepositoryIdentity"))||!same(before.opt("candidateDerivedSelfAssessment"),after.opt("candidateDerivedSelfAssessment")))
                    throw new SecurityException("Original source alternative preimage, obligation or worker lineage changed.");verifyRevisionEdits(before,after,edge);}}

        JSONObject planBody=checkedPlan(plan);if(diagnostic!="original-source-compiler-diagnostics-only".equals(planBody.opt("diagnosticMode")))throw new SecurityException("Original compiler diagnostic mode changed.");return new Prior(t,scope,plan,r);
    }
    private static JSONObject workerFields(JSONObject plan)throws Exception{JSONObject b=checkedPlan(plan);return new JSONObject().put("plan",plan.getString("planSha256")).put("manifest",b.getString("candidateSourceManifestSha256"));}
    static JSONArray choices(Context app,ControlCognitiveTasks tasks,ControlCognitiveStore store,String id,String pin)throws Exception{return choices(app,tasks,store,id,pin,"");}
    static JSONArray choices(Context app,ControlCognitiveTasks tasks,ControlCognitiveStore store,String id,String pin,String alternative)throws Exception{
        Prior p=prior(tasks,store,id,pin,alternative);String pair=ControlIntegrationServices.pairedScope(app);JSONObject observed=ControlIntegrationServices.priorBuildRead(app,pair,"projects.whole_project_compiler_choices",workerFields(p.plan));prior(tasks,store,id,pin,alternative);
        JSONObject payload=observed.getJSONObject("payload");if(!"asterion.control.previous-whole-project-compiler-choices/1".equals(payload.opt("schema"))||!Boolean.FALSE.equals(payload.opt("newBuildAuthorized"))||payload.getJSONArray("choices").length()>32)throw new SecurityException("Exact prior worker observations unavailable.");
        JSONArray out=new JSONArray();for(int i=0;i<payload.getJSONArray("choices").length();i++){JSONObject row=payload.getJSONArray("choices").getJSONObject(i);if(NexusLibraryProtocol.sha(row.optString("receiptSha256"))){JSONObject choice=new JSONObject().put("priorCompilerTask",id).put("priorCompilerResultPin",pin).put("pair",pair).put("choice",row);if(!alternative.isEmpty())choice.put("priorCompilerAlternativeId",alternative);out.put(choice);}}return out;
    }
    /** Reopen the exact settled prior observation, not its claimed source
     * success or an arbitrary task. The source plan and authenticated
     * paired receipt remain bound even though the next probe set is new. */
    private static JSONObject freshObservation(ControlCognitiveTasks tasks,String taskId,String pin)throws Exception{
        JSONObject task=settled(tasks,taskId,pin),request=task.getJSONObject("request"),result=task.getJSONObject("result"),scope=request.getJSONObject("reviewedProjectCompilerContinuation"),copy=new JSONObject(scope.toString());String review=copy.getString("reviewDigest");copy.remove("reviewDigest");
        if(!OP.equals(request.optString("operation"))||!AUTH.equals(request.optString("hostProjectCompilerContinuationAuthority"))||!"advance".equals(scope.optString("stage"))||!review.equals(ControlCognitiveTasks.requestSha256(copy))||!Boolean.TRUE.equals(result.opt("actualPairedWorkerReceiptSourceMatched"))||!Boolean.TRUE.equals(result.opt("actualFreshSourceAssessmentPreparationAvailable"))||!Set.of("reported-actual-compiler-accepted-source-diagnostic-only","reported-actual-runtime-regression-restored-needs-fresh-original-assessment").contains(result.optString("state"))||!scope.getJSONObject("choice").getString("receiptSha256").equals(result.optString("actualPairedWorkerReceiptSha256")))throw new SecurityException("Exact earlier accepted diagnostic or restored development observation required.");
        return scope;
    }
    private static Set<String> priorAssessmentIdentity(ControlCognitiveStore store,Prior p)throws Exception{
        Set<String> out=new HashSet<>();java.util.List<String> roots=new java.util.ArrayList<>();JSONArray original=p.root.request.optJSONArray("sourceDependencies");for(int i=0;original!=null&&i<original.length();i++){String root=original.getString(i);out.add(root);roots.add(root);}if(!roots.isEmpty()){JSONObject metadata=store.sourceMetadataFor(roots);for(String root:roots){JSONObject source=metadata.optJSONObject(root);if(source!=null&&NexusLibraryProtocol.sha(source.optString("sha256")))out.add(source.getString("sha256"));}}
        JSONObject body=checkedPlan(p.plan);JSONArray probes=body.getJSONArray("independentProbePlan");for(int i=0;i<probes.length();i++){JSONObject source=probes.getJSONObject(i).getJSONObject("body").getJSONObject("originalEvidence");out.add(source.getString("sourceRoot"));out.add(source.getString("sourceSha256"));}
        JSONObject old=body.optJSONObject("actualPriorAssessmentPhase");if(old!=null){JSONArray witnesses=old.getJSONObject("body").getJSONArray("actualPriorAssessmentSourceWitnesses");for(int i=0;i<witnesses.length();i++){JSONObject source=witnesses.getJSONObject(i);out.add(source.getString("sourceRoot"));out.add(source.getString("sourceSha256"));}}return out;
    }
    static JSONArray freshAssessmentChoices(ControlCognitiveTasks tasks,ControlCognitiveStore store,String observedTask,String observedPin)throws Exception{
        JSONObject old=freshObservation(tasks,observedTask,observedPin);Prior p=prior(tasks,store,old.getString("priorCompilerTask"),old.getString("priorCompilerResultPin"),old.optString("priorCompilerAlternativeId",""));Set<String> excluded=priorAssessmentIdentity(store,p);JSONArray all=ControlSourceSystemInvention.choices(store,p.root.project),out=new JSONArray();for(int i=0;i<all.length();i++){JSONObject row=all.getJSONObject(i);if(!excluded.contains(row.optString("sourceRoot"))&&!excluded.contains(row.optString("sourceSha256")))out.put(row);}return out;
    }
    private static void verifyFreshScope(ControlCognitiveTasks tasks,ControlCognitiveStore store,JSONObject scope,Prior parent)throws Exception{
        JSONObject old=freshObservation(tasks,scope.getString("priorObservationTask"),scope.getString("priorObservationResultPin"));
        for(String key:new String[]{"project","candidateTask","candidateResultPin","priorCompilerTask","priorCompilerResultPin","priorCompilerAlternativeId","pair","choice","reviewedOriginalSourceCandidateDigest"})if(!same(old.opt(key),scope.opt(key)))throw new SecurityException("Fresh source phase changed earlier exact observation lineage.");
        if(!same(parent.scope.opt("candidateTask"),scope.opt("candidateTask"))||!same(parent.scope.opt("candidateResultPin"),scope.opt("candidateResultPin")))throw new SecurityException("Fresh source phase changed original objective root.");
        JSONObject source=scope.getJSONObject("independentEvaluationDocument");Set<String> excluded=priorAssessmentIdentity(store,parent);if(!ControlDocumentObjectiveWork.current(store,source)||excluded.contains(source.getString("sourceRoot"))||excluded.contains(source.getString("sourceSha256")))throw new SecurityException("Fresh independent assessment cannot reuse previous development or construction evidence.");
    }
    private static boolean freshCompilerProfileBinding(JSONObject fresh,JSONObject phase)throws Exception{
        Object pin=phase.opt("actualPriorWorkerCompilerProfileSha256");
        if(pin==null||pin==JSONObject.NULL)return same(fresh.opt("previousWorkerProfileSha256"),phase.opt("actualPriorWorkerProfileSha256"))&&fresh.isNull("previousWorkerCompilerProfileSha256");
        return NexusLibraryProtocol.sha(phase.optString("actualPriorWorkerCompilerProfileSha256"))&&same(fresh.opt("previousWorkerCompilerProfileSha256"),pin)&&fresh.isNull("previousWorkerProfileSha256");
    }
    private static void verifyFreshActualProfile(JSONObject freshPlan,JSONObject actualReceipt)throws Exception{
        JSONObject body=checkedPlan(freshPlan),phase=body.getJSONObject("actualPriorAssessmentPhase").getJSONObject("body");
        if(!same(phase.opt("actualPriorWorkerProfileSha256"),actualReceipt.opt("workerProfileSha256"))||!same(phase.opt("actualPriorWorkerCompilerProfileSha256"),actualReceipt.opt("workerCompilerProfileSha256")))throw new SecurityException("Fresh assessment changed exact authenticated prior worker profile.");
        checkedCompilerToolchain(actualReceipt);
    }
    private static void verifyFreshPlan(JSONObject oldPlan,JSONObject freshPlan,JSONObject scope)throws Exception{
        JSONObject old=checkedPlan(oldPlan),fresh=checkedPlan(freshPlan),phase=fresh.getJSONObject("actualPriorAssessmentPhase").getJSONObject("body"),doc=scope.getJSONObject("independentEvaluationDocument");
        if(fresh.getLong("generation")!=0||fresh.getJSONArray("priorCompilerAndBehaviorReceipts").length()!=0||fresh.getJSONArray("previouslyMatchedOriginalProbeIds").length()!=0||!fresh.isNull("diagnosticMode")||!fresh.isNull("behaviorProbeRole")||!same(old.opt("originalObjectiveSha256"),fresh.opt("originalObjectiveSha256"))||!same(old.opt("originalObligationContract"),fresh.opt("originalObligationContract"))||!same(old.opt("candidateSourceManifest"),fresh.opt("candidateSourceManifest"))||!same(old.opt("candidateSourceFiles"),fresh.opt("candidateSourceFiles"))||!same(old.opt("requiredWorkerProfileKind"),fresh.opt("requiredWorkerProfileKind"))||!same(old.opt("candidateArtifactDigest"),fresh.opt("candidateArtifactDigest"))||!same(old.opt("sourceCausalReviewBasis"),fresh.opt("sourceCausalReviewBasis"))||!freshCompilerProfileBinding(fresh,phase)||!oldPlan.getString("planSha256").equals(phase.opt("actualPriorReviewedPlanSha256"))||!scope.getJSONObject("choice").getString("receiptSha256").equals(phase.opt("actualPriorWorkerReceiptSha256"))||!same(old.opt("candidateSourceManifest"),phase.opt("actualPriorSourceManifest"))||!doc.getString("sourceRoot").equals(phase.opt("actualFreshIndependentSourceRoot"))||!doc.getString("sourceSha256").equals(phase.opt("actualFreshIndependentSourceSha256")))throw new SecurityException("Fresh source assessment changed exact prior source or evidence authority.");
        JSONArray probes=fresh.getJSONArray("independentProbePlan");if(probes.length()<2)throw new SecurityException("Distinct independently authored behavior cases required.");for(int i=0;i<probes.length();i++){JSONObject e=probes.getJSONObject(i).getJSONObject("body").getJSONObject("originalEvidence");if(!doc.getString("sourceRoot").equals(e.opt("sourceRoot"))||!doc.getString("sourceSha256").equals(e.opt("sourceSha256")))throw new SecurityException("Fresh assessment probe evidence changed.");}
    }
    static JSONObject reviewFresh(Context app,ControlCognitiveTasks tasks,ControlCognitiveStore store,String observedTask,String observedPin,JSONObject independent)throws Exception{
        JSONObject old=freshObservation(tasks,observedTask,observedPin);Prior p=prior(tasks,store,old.getString("priorCompilerTask"),old.getString("priorCompilerResultPin"),old.optString("priorCompilerAlternativeId",""));if(!old.getString("pair").equals(ControlIntegrationServices.pairedScope(app)))throw new SecurityException("Original reviewed paired worker scope changed.");JSONObject doc=ControlDocumentObjectiveWork.scope(store,independent,p.root.project);
        JSONObject scope=new JSONObject().put("schema",AUTH).put("stage","prepare-fresh-assessment").put("priorObservationTask",observedTask).put("priorObservationResultPin",observedPin).put("independentEvaluationDocument",doc).put("localBudget",budget()).put("productionActivationAuthorized",false).put("externalEffectsAuthorized",false);
        for(String key:new String[]{"project","candidateTask","candidateResultPin","priorCompilerTask","priorCompilerResultPin","priorCompilerAlternativeId","pair","choice","reviewedOriginalSourceCandidateDigest"})if(old.has(key))scope.put(key,old.get(key));verifyFreshScope(tasks,store,scope,p);return scope.put("reviewDigest",ControlCognitiveTasks.requestSha256(scope));
    }
    private static String resumeCheckpointKey(JSONObject result){
        if(!Boolean.FALSE.equals(result.opt("actualCompilerRepairAlternativeSearchComplete")))return "";
        boolean compiler=result.optJSONObject("compilerRepairSearchCheckpoint")!=null,runtime=result.optJSONObject("runtimeJointRepairSearchCheckpoint")!=null;
        if(compiler==runtime)return "";
        if(compiler&&("native-compiler-repair-alternative-search-suspended".equals(result.optString("state"))||"suspended".equals(result.optString("state"))&&"native-compiler-repair-alternative-search-suspended".equals(result.optString("actualNativeCompilerSearchState"))))return "compilerRepairSearchCheckpoint";
        JSONObject report=result.optJSONObject("actualRenewableJointRuntimeSourceRepair");if(runtime&&report!=null&&Boolean.FALSE.equals(report.opt("complete")))return "runtimeJointRepairSearchCheckpoint";
        return "";
    }
    static boolean hasResumeCheckpoint(JSONObject result){return !resumeCheckpointKey(result).isEmpty();}
    static JSONObject reviewAdvance(Context app,ControlCognitiveTasks tasks,ControlCognitiveStore store,JSONObject choice)throws Exception{
        String selectedAlternative=choice.optString("priorCompilerAlternativeId","");Prior p=prior(tasks,store,choice.getString("priorCompilerTask"),choice.getString("priorCompilerResultPin"),selectedAlternative);if(!choice.getString("pair").equals(ControlIntegrationServices.pairedScope(app))||!NexusLibraryProtocol.sha(choice.getJSONObject("choice").optString("receiptSha256")))throw new SecurityException("Original reviewed worker receipt selection changed.");
        JSONObject scope=new JSONObject().put("schema",AUTH).put("stage","advance").put("project",p.root.project).put("candidateTask",p.scope.getString("candidateTask")).put("candidateResultPin",p.scope.getString("candidateResultPin"))
            .put("priorCompilerTask",choice.getString("priorCompilerTask")).put("priorCompilerResultPin",choice.getString("priorCompilerResultPin"))
            .put("pair",choice.getString("pair")).put("choice",choice.getJSONObject("choice")).put("localBudget",budget()).put("productionActivationAuthorized",false).put("externalEffectsAuthorized",false);
        if(!selectedAlternative.isEmpty())scope.put("priorCompilerAlternativeId",selectedAlternative);
        if(p.scope.has("reviewedOriginalSourceCandidateDigest"))scope.put("reviewedOriginalSourceCandidateDigest",p.scope.getString("reviewedOriginalSourceCandidateDigest"));
        if(p.scope.optBoolean("diagnosticOnly",false)){scope.put("diagnosticOnly",true);if(p.scope.optBoolean("candidateDiagnosticOnly",false))scope.put("candidateDiagnosticOnly",true);else{String key=p.scope.has("originalRepository")?"originalRepository":"originalIndexedRepository";scope.put(key,p.scope.getJSONObject(key));}}else scope.put("independentEvaluationDocument",p.scope.getJSONObject("independentEvaluationDocument"));
        if(choice.has("compilerSearchResumeTask")){String id=choice.getString("compilerSearchResumeTask"),pin=choice.getString("compilerSearchResumeResultPin");JSONObject old=settled(tasks,id,pin),request=old.getJSONObject("request"),result=old.getJSONObject("result"),review=request.getJSONObject("reviewedProjectCompilerContinuation");
            JSONObject oldReviewBody=new JSONObject(review.toString());String oldReviewPin=oldReviewBody.getString("reviewDigest");oldReviewBody.remove("reviewDigest");
            if(!oldReviewPin.equals(ControlCognitiveTasks.requestSha256(oldReviewBody))||!OP.equals(request.optString("operation"))||!AUTH.equals(request.optString("hostProjectCompilerContinuationAuthority"))||!"advance".equals(review.optString("stage"))||!hasResumeCheckpoint(result)||!Boolean.TRUE.equals(result.opt("actualPairedWorkerReceiptSourceMatched"))||!choice.getJSONObject("choice").getString("receiptSha256").equals(result.optString("actualPairedWorkerReceiptSha256")))throw new SecurityException("Exact previous compiler alternative source search unavailable.");
            for(String key:new String[]{"project","candidateTask","candidateResultPin","priorCompilerTask","priorCompilerResultPin","priorCompilerAlternativeId","pair","choice"})if(!same(scope.opt(key),review.opt(key)))throw new SecurityException("Original compiler source search owner/receipt lineage changed.");
            scope.put("compilerSearchResumeTask",id).put("compilerSearchResumeResultPin",pin);
        }
        return scope.put("reviewDigest",ControlCognitiveTasks.requestSha256(scope));
    }
    static JSONObject reviewResume(Context app,ControlCognitiveTasks tasks,ControlCognitiveStore store,String id,String pin)throws Exception{
        JSONObject task=settled(tasks,id,pin),choice=new JSONObject(task.getJSONObject("request").getJSONObject("reviewedProjectCompilerContinuation").toString());choice.put("compilerSearchResumeTask",id).put("compilerSearchResumeResultPin",pin);return reviewAdvance(app,tasks,store,choice);
    }
    static JSONObject admit(Context app,ControlCognitiveTasks tasks,ControlCognitiveStore store,JSONObject scope)throws Exception{
        JSONObject fresh="prepare-fresh-assessment".equals(scope.opt("stage"))?reviewFresh(app,tasks,store,scope.getString("priorObservationTask"),scope.getString("priorObservationResultPin"),scope.getJSONObject("independentEvaluationDocument")):"prepare-candidate-diagnostics".equals(scope.opt("stage"))?reviewPrepareCandidateDiagnostics(tasks,store,scope.getString("candidateTask"),scope.getString("candidateResultPin"),scope.optString("reviewedOriginalSourceCandidateDigest","")):"prepare-original-diagnostics".equals(scope.opt("stage"))?reviewPrepareDiagnostics(tasks,store,scope.getString("candidateTask"),scope.getString("candidateResultPin")):"prepare".equals(scope.opt("stage"))?reviewPrepare(tasks,store,scope.getString("candidateTask"),scope.getString("candidateResultPin"),scope.getJSONObject("independentEvaluationDocument"),scope.optString("reviewedOriginalSourceCandidateDigest","")):reviewAdvance(app,tasks,store,scope);
        if(!ControlCognitiveTasks.requestSha256(fresh).equals(ControlCognitiveTasks.requestSha256(scope)))throw new SecurityException("Original compiler continuation review changed.");
        Root r=root(tasks,store,scope.getString("candidateTask"),scope.getString("candidateResultPin"));JSONArray deps=new JSONArray();Set<String> seen=new HashSet<>();JSONArray original=r.request.optJSONArray("sourceDependencies");if(original!=null)for(int i=0;i<original.length();i++)if(seen.add(original.getString(i)))deps.put(original.getString(i));if(!scope.optBoolean("diagnosticOnly",false)||scope.has("originalRepository")){String assessment=scope.getJSONObject(scope.optBoolean("diagnosticOnly",false)?"originalRepository":"independentEvaluationDocument").getString("sourceRoot");if(seen.add(assessment))deps.put(assessment);}
        JSONArray tasksDeps=new JSONArray().put(scope.getString("candidateTask"));if(scope.has("priorCompilerTask"))tasksDeps.put(scope.getString("priorCompilerTask"));if(scope.has("priorObservationTask"))tasksDeps.put(scope.getString("priorObservationTask"));if(scope.has("compilerSearchResumeTask"))tasksDeps.put(scope.getString("compilerSearchResumeTask"));if(scope.has("originalIndexedRepository"))tasksDeps.put(scope.getJSONObject("originalIndexedRepository").getString("taskId"));
        return new JSONObject().put("operation",OP).put("hostProjectCompilerContinuationAuthority",AUTH).put("reviewedProjectCompilerContinuation",fresh).put("project",scope.getString("project")).put("sourceDependencies",deps).put("hostEvidenceTaskDependencies",tasksDeps).put("memory_bytes",Math.multiplyExact(fresh.getJSONObject("localBudget").getLong("memoryBytes"),4L));
    }
    static final String REVISION_STUDY_KIND="source-revision-experience";
    private static boolean same(Object a,Object b)throws Exception{
        return ControlCognitiveTasks.requestSha256(new JSONObject().put("value",a==null?JSONObject.NULL:a)).equals(ControlCognitiveTasks.requestSha256(new JSONObject().put("value",b==null?JSONObject.NULL:b)));
    }
    private static String checkedCompilerToolchain(JSONObject receipt)throws Exception{
        if(receipt.isNull("workerCompilerProfile")&&receipt.isNull("workerCompilerProfileJson")&&receipt.isNull("workerCompilerProfileSha256"))return null;
        JSONObject compiler=receipt.getJSONObject("workerCompilerProfile");String text=receipt.getString("workerCompilerProfileJson"),pin=receipt.getString("workerCompilerProfileSha256");
        if(!NexusLibraryProtocol.sha(pin)||!hash(text).equals(pin)||!same(new JSONObject(text),compiler)||!"asterion.control.immutable-compiler-toolchain/1".equals(compiler.opt("schema"))||!same(compiler.opt("kind"),receipt.opt("workerProfileKind"))||!same(compiler.opt("image"),receipt.opt("workerImageDigest"))||!same(compiler.opt("compiler"),receipt.opt("compiler"))||!"asterion.control.whole-project-isolated-container-v1".equals(compiler.opt("runnerPolicy")))throw new SecurityException("Exact actual compiler toolchain identity changed.");
        return pin;
    }
    private static JSONObject checkedWorkerReceipt(String raw,String sha,JSONObject plan)throws Exception{
        JSONObject body=checkedPlan(plan),r=new JSONObject(raw);
        if(!NexusLibraryProtocol.sha(sha)||!hash(raw).equals(sha)||!"asterion.control.isolated-project-verification-observation/1".equals(r.opt("schema"))||
            !plan.getString("planSha256").equals(r.opt("approvedPlanSha256"))||!same(body.getJSONObject("candidateSourceManifest"),r.optJSONObject("sourceManifest"))||
            !body.getString("requiredWorkerProfileKind").equals(r.opt("workerProfileKind"))||!"isolated_container".equals(r.opt("runnerKind"))||
            !Boolean.FALSE.equals(r.opt("newBuildAuthorized"))||!Boolean.FALSE.equals(r.opt("originalRepositoryModified"))||!Boolean.FALSE.equals(r.opt("publicationAuthorized"))||
            !Boolean.FALSE.equals(r.opt("externalEffectsAuthorized"))||!NexusLibraryProtocol.sha(r.optString("workerProfileSha256"))||
            !hash(r.getString("diagnosticText")).equals(r.opt("diagnosticSha256"))||!(r.opt("exitCode") instanceof Number))
            throw new SecurityException("Exact original isolated compiler receipt changed.");
        if(body.has("previousWorkerProfileSha256")&&!body.getString("previousWorkerProfileSha256").equals(r.opt("workerProfileSha256")))throw new SecurityException("Original compiler worker profile changed.");
        String compiler=checkedCompilerToolchain(r);if(!body.isNull("previousWorkerCompilerProfileSha256")&&!body.getString("previousWorkerCompilerProfileSha256").equals(compiler))throw new SecurityException("Original compiler toolchain changed between assessment phases.");
        return r;
    }
    private static JSONObject readWorkerReceipt(Context app,String pair,JSONObject plan,String receipt)throws Exception{
        JSONObject found=ControlIntegrationServices.priorBuildRead(app,pair,"projects.whole_project_compiler_receipt",workerFields(plan).put("receipt_sha",receipt)),payload=found.getJSONObject("payload");
        String raw=payload.getString("receiptJson");
        if(!"asterion.control.previous-whole-project-compiler-selection/1".equals(payload.opt("schema"))||!Boolean.FALSE.equals(payload.opt("newBuildAuthorized"))||!receipt.equals(payload.opt("receiptSha256"))||!receipt.equals(hash(raw)))throw new SecurityException("Exact prior original worker receipt unavailable.");
        checkedWorkerReceipt(raw,receipt,plan);return new JSONObject().put("receiptSha256",receipt).put("receiptJson",raw);
    }
    /** Exact already-executed worker observation, opened for owner review
     * without submitting another native task or passing oracle material to a worker. */
    static JSONObject reviewPriorWorkerTest(Context app,ControlCognitiveTasks tasks,ControlCognitiveStore store,JSONObject choice)throws Exception{
        JSONObject review=reviewAdvance(app,tasks,store,choice);String id=review.getString("priorCompilerTask"),pin=review.getString("priorCompilerResultPin"),pair=review.getString("pair"),alternative=review.optString("priorCompilerAlternativeId","");
        Prior p=prior(tasks,store,id,pin,alternative);JSONObject receipt=readWorkerReceipt(app,pair,p.plan,review.getJSONObject("choice").getString("receiptSha256"));
        JSONObject plan=checkedPlan(p.plan),worker=new JSONObject(receipt.getString("receiptJson"));
        JSONObject summary=ControlPriorWorkerTestReview.summarize(worker,plan,review.getJSONObject("choice"));
        if(!same(review,reviewAdvance(app,tasks,store,choice))||!pair.equals(ControlIntegrationServices.pairedScope(app)))throw new SecurityException("Original reviewed worker receipt withdrawn.");
        return receipt.put("summary",summary).put("originalPlanSha256",p.plan.getString("planSha256")).put("originalSourceManifestSha256",plan.getString("candidateSourceManifestSha256"))
            .put("originalTaskId",id).put("originalResultPin",pin).put("reviewScopeDigest",review.getString("reviewDigest"));
    }
    private static Object pointer(Object value,String path)throws Exception{
        if(path.isEmpty())return value;if(!path.startsWith("/"))throw new SecurityException("Original probe JSON pointer changed.");
        Object at=value;for(String raw:path.substring(1).split("/",-1)){
            for(int i=0;i<raw.length();i++)if(raw.charAt(i)=='~'){if(++i>=raw.length()||raw.charAt(i)!='0'&&raw.charAt(i)!='1')throw new SecurityException("Invalid original probe pointer.");}
            String key=raw.replace("~1","/").replace("~0","~");
            if(at instanceof JSONObject object){if(!object.has(key))throw new SecurityException("Original observed field absent.");at=object.get(key);}
            else if(at instanceof JSONArray array){if(!key.matches("0|[1-9][0-9]*"))throw new SecurityException("Original observed index invalid.");at=array.get(Integer.parseInt(key));}
            else throw new SecurityException("Original observed field absent.");
        }return at;
    }
    private static boolean probeMatches(JSONObject entry,Object expected,Object actual)throws Exception{
        if(!"complete-return-with-independent-projection".equals(entry.opt("returnMode")))return same(expected,actual);
        if(!(expected instanceof JSONObject labels))return false;
        JSONArray paths=entry.getJSONArray("returnProjection");Set<String> seen=new HashSet<>();
        if(paths.length()==0||paths.length()!=labels.length()||paths.length()>32)return false;
        for(int i=0;i<paths.length();i++){String p=paths.getString(i);if(!p.startsWith("/")||!seen.add(p)||!labels.has(p)||!same(labels.get(p),pointer(actual,p)))return false;}
        return true;
    }
    /** Revalidate every independent original expectation against exact actual
     * reported output, not merely a previous native matched flag. The
     * independent evidence document and all witness source revisions must
     * still exist in the exact current project. */
    private static JSONArray verifyRevisionProbes(ControlCognitiveStore store,String project,JSONObject plan,JSONObject raw,JSONObject summary,JSONObject witnesses,JSONArray matched)throws Exception{
        JSONObject body=checkedPlan(plan);JSONArray probes=body.getJSONArray("independentProbePlan"),actual=raw.getJSONArray("probeOutcomes"),claims=summary.getJSONArray("actualReportedProbeObservations");
        if(probes.length()==0||probes.length()!=actual.length()||probes.length()!=claims.length()||probes.length()!=matched.length())throw new SecurityException("Original independent compiler outcomes incomplete.");
        HashMap<String,JSONObject> byProbe=new HashMap<>(),byClaim=new HashMap<>();
        Set<String> matchedIds=new HashSet<>();for(int i=0;i<matched.length();i++)if(!matchedIds.add(matched.getString(i)))throw new SecurityException("Duplicate original matched probe identity.");
        for(int i=0;i<actual.length();i++){JSONObject row=actual.getJSONObject(i);if(!row.has("actual")||byProbe.put(row.getString("probeId"),row)!=null)throw new SecurityException("Ambiguous actual compiler observation.");}
        for(int i=0;i<claims.length();i++){JSONObject row=claims.getJSONObject(i);if(byClaim.put(row.getString("probeId"),row)!=null)throw new SecurityException("Ambiguous original compiler comparison.");}
        TreeSet<String> roots=new TreeSet<>();
        for(int i=0;i<probes.length();i++){JSONObject probe=probes.getJSONObject(i),p=probe.getJSONObject("body"),e=p.getJSONObject("originalEvidence");String id=probe.getString("id"),root=e.getString("sourceRoot"),pin=e.getString("sourceSha256");
            JSONObject a=byProbe.remove(id),claim=byClaim.remove(id);
            if(a==null||claim==null||!matchedIds.remove(id)||!Boolean.TRUE.equals(claim.opt("matched"))||!same(p.get("expected"),claim.get("originalExpected"))||
                !same(a.get("actual"),claim.get("actualReportedWorkerOutcome"))||!probeMatches(p.getJSONObject("entry"),p.get("expected"),a.get("actual"))||
                !pin.equals(witnesses.opt(root))||!NexusLibraryProtocol.sha(pin))throw new SecurityException("Original independent compiler outcome comparison changed.");
            JSONObject original=store.sourceSnapshot(root);if(original==null||!pin.equals(original.optString("sha256"))||!pin.equals(hash(original.getString("text"))))throw new SecurityException("Original independent compiler assessment source changed.");
            roots.add(root);
        }
        if(!byProbe.isEmpty()||!byClaim.isEmpty()||!matchedIds.isEmpty()||roots.size()!=witnesses.length())throw new SecurityException("Original independent compiler outcome scope changed.");
        JSONObject metadata=store.sourceMetadataFor(roots);for(String root:roots){JSONObject m=metadata.optJSONObject(root);if(m==null||!project.equals(m.optString("project"))||!m.optString("conversation_id","").isEmpty()||!Set.of("project","owner_decision").contains(m.optString("kind")))throw new SecurityException("Current project-scope independent compiler source required.");}
        return new JSONArray(roots);
    }
    private static HashMap<String,String> sourceFiles(JSONObject planBody)throws Exception{
        HashMap<String,String> files=new HashMap<>();JSONArray a=planBody.getJSONArray("candidateSourceFiles");
        for(int i=0;i<a.length();i++){JSONObject f=a.getJSONObject(i);if(files.put(f.getString("path"),f.getString("source"))!=null)throw new SecurityException("Ambiguous original compiler source file.");}return files;
    }
    private static byte[] exactSlice(byte[] bytes,int a,int z)throws Exception{
        if(a<0||z<a||z>bytes.length)throw new SecurityException("Original source edit byte extent changed.");
        return java.util.Arrays.copyOfRange(bytes,a,z);
    }
    private static void verifyRevisionEdits(JSONObject oldBody,JSONObject newBody,JSONObject edge)throws Exception{
        HashMap<String,String> old=sourceFiles(oldBody),now=sourceFiles(newBody);if(!old.keySet().equals(now.keySet()))throw new SecurityException("Original compiler revision file inventory changed.");
        Set<String> changed=new HashSet<>();for(String p:old.keySet())if(!old.get(p).equals(now.get(p)))changed.add(p);
        JSONArray tx=edge.getJSONArray("actualSourceTransaction"),edits=edge.getJSONArray("exactSourceExpressionEdits");
        HashMap<String,java.util.List<JSONObject>> byFile=new HashMap<>();
        for(int i=0;i<edits.length();i++){JSONObject e=edits.getJSONObject(i);byFile.computeIfAbsent(e.getString("path"),k->new java.util.ArrayList<>()).add(e);}
        Set<String> seen=new HashSet<>();
        for(int i=0;i<tx.length();i++){
            JSONObject f=tx.getJSONObject(i);String path=f.getString("path"),before=f.getString("beforeSource"),after=f.getString("afterSource");
            if(!seen.add(path)||!changed.contains(path)||!before.equals(old.get(path))||!after.equals(now.get(path))||!hash(before).equals(f.opt("beforeSha256"))||!hash(after).equals(f.opt("afterSha256")))throw new SecurityException("Exact original adjacent source transaction changed.");
            java.util.List<JSONObject> part=byFile.remove(path);if(part==null||part.isEmpty())throw new SecurityException("Exact original source edit span missing.");
            part.sort((a,b)->{int cmp=Integer.compare(b.optInt("startByte",-1),a.optInt("startByte",-1));return cmp!=0?cmp:Integer.compare(b.optInt("endByte",-1),a.optInt("endByte",-1));});
            byte[] original=before.getBytes(StandardCharsets.UTF_8),revised=original;int last=original.length+1;Set<Integer> inserted=new HashSet<>();
            for(JSONObject edit:part){int a=edit.getInt("startByte"),z=edit.getInt("endByte");byte[] oldSpan=edit.getString("exactBefore").getBytes(StandardCharsets.UTF_8),replacement=edit.getString("replacement").getBytes(StandardCharsets.UTF_8);
                if(z>last||a==z&&!inserted.add(a)||!java.util.Arrays.equals(exactSlice(original,a,z),oldSpan))throw new SecurityException("Exact original compiler edit bytes changed or overlap.");
                java.io.ByteArrayOutputStream out=new java.io.ByteArrayOutputStream();out.write(exactSlice(revised,0,a));out.write(replacement);out.write(exactSlice(revised,z,revised.length));revised=out.toByteArray();last=a;
            }
            if(!java.util.Arrays.equals(revised,after.getBytes(StandardCharsets.UTF_8)))throw new SecurityException("Actual original compiler source edits do not reproduce the successful source.");
        }
        if(!seen.equals(changed)||!byFile.isEmpty())throw new SecurityException("Original compiler revision omitted source changes.");
        if(runtimeRepair(edge)){
            JSONObject runtime=edge.getJSONObject("actualOriginalRuntimeDiagnostics");JSONArray frames=runtime.getJSONArray("diagnostics");
            if(runtime.has("actualSourceManifest")&&!same(runtime.getJSONObject("actualSourceManifest"),oldBody.getJSONObject("candidateSourceManifest")))throw new SecurityException("Original runtime diagnostic source manifest changed.");
            for(int i=0;i<frames.length();i++){JSONObject f=frames.getJSONObject(i);String source=old.get(f.getString("path"));
                if(source==null||!hash(source).equals(f.opt("sourceSha256"))||!Boolean.TRUE.equals(f.opt("actualExactSourceCoordinateEstablished"))||!hash(new String(exactSlice(source.getBytes(StandardCharsets.UTF_8),f.getInt("startByte"),f.getInt("endByte")),StandardCharsets.UTF_8)).equals(f.opt("exactOriginalSourceLineSha256")))throw new SecurityException("Original runtime diagnostic source frame changed.");
            }
            JSONArray claims=edge.getJSONArray("actualOriginalRuntimeBehaviorComparisons");boolean mismatch=false;
            for(int i=0;i<claims.length();i++){JSONObject claim=claims.getJSONObject(i);if(Boolean.TRUE.equals(claim.opt("actualWorkerObservationPresent"))&&!Boolean.TRUE.equals(claim.opt("matched")))mismatch=true;}
            if(frames.length()==0&&!mismatch)throw new SecurityException("Original runtime repair has neither a retained source frame nor an actual failing behavioral observation.");
            return;
        }
        JSONObject diagnostics=edge.getJSONObject("actualOriginalCompilerDiagnostics");if(!same(oldBody.getJSONObject("candidateSourceManifest"),diagnostics.getJSONObject("exactSourceManifest")))throw new SecurityException("Original compiler diagnostic source scope changed.");
        JSONArray rows=diagnostics.getJSONArray("diagnostics");for(int i=0;i<rows.length();i++){JSONObject d=rows.getJSONObject(i);String path=d.getString("path"),source=old.get(path);
            if(source==null||!hash(source).equals(d.opt("sourceSha256"))||!Boolean.TRUE.equals(d.opt("extentVerifiedFromExactSource"))||
               !java.util.Arrays.equals(exactSlice(source.getBytes(StandardCharsets.UTF_8),d.getInt("startByte"),d.getInt("endByte")),d.getString("exactToken").getBytes(StandardCharsets.UTF_8)))throw new SecurityException("Exact original compiler diagnostic source span changed.");
            JSONArray related=d.optJSONArray("actualExactRelatedCompilerSourceEvidence");for(int j=0;related!=null&&j<related.length();j++){JSONObject note=related.getJSONObject(j);String original=old.get(note.getString("path"));if(original==null||!hash(original).equals(note.opt("sourceSha256"))||!Boolean.TRUE.equals(note.opt("extentVerifiedFromExactSource"))||!java.util.Arrays.equals(exactSlice(original.getBytes(StandardCharsets.UTF_8),note.getInt("startByte"),note.getInt("endByte")),note.getString("exactToken").getBytes(StandardCharsets.UTF_8)))throw new SecurityException("Exact original related compiler declaration source changed.");}
        }
    }
    private static void verifyFailedRevisionProbes(JSONObject plan,JSONObject raw,JSONObject summary)throws Exception{
        JSONArray probes=checkedPlan(plan).getJSONArray("independentProbePlan"),actual=raw.optJSONArray("probeOutcomes"),claims=summary.getJSONArray("actualReportedProbeObservations");
        if(actual==null)actual=new JSONArray();
        if(claims.length()!=probes.length())throw new SecurityException("Original failed compiler comparison scope changed.");
        HashMap<String,JSONObject> byProbe=new HashMap<>(),byClaim=new HashMap<>();
        for(int i=0;i<actual.length();i++){JSONObject a=actual.getJSONObject(i);if(!a.has("actual")||byProbe.put(a.getString("probeId"),a)!=null)throw new SecurityException("Ambiguous actual prior compiler outcome.");}
        for(int i=0;i<claims.length();i++){JSONObject a=claims.getJSONObject(i);if(byClaim.put(a.getString("probeId"),a)!=null)throw new SecurityException("Ambiguous prior compiler comparison.");}
        for(int i=0;i<probes.length();i++){JSONObject probe=probes.getJSONObject(i),p=probe.getJSONObject("body");String id=probe.getString("id");JSONObject a=byProbe.remove(id),claim=byClaim.remove(id);
            Object result=a==null?JSONObject.NULL:a.get("actual");boolean matched=false;
            if(a!=null)try{matched=probeMatches(p.getJSONObject("entry"),p.get("expected"),result);}catch(Exception missingOrWrongObservable){matched=false;}
            if(claim==null||!same(p.get("expected"),claim.get("originalExpected"))||!same(result,claim.get("actualReportedWorkerOutcome"))||!Boolean.valueOf(matched).equals(claim.opt("matched")))throw new SecurityException("Original prior compiler behavior comparison changed.");
        }
        if(!byProbe.isEmpty()||!byClaim.isEmpty())throw new SecurityException("Unexpected original prior compiler outcomes.");
    }
    /** Both exact reviewed plans, failed and successful worker receipts,
     * and actual source/probe comparisons bind an optional portable
     * revision experience. No compiler invocation or new authority. */
    private static JSONObject revisionPair(Context app,ControlCognitiveTasks tasks,ControlCognitiveStore store,JSONObject scope,JSONObject result,
            JSONObject suppliedBefore,JSONObject suppliedAfter)throws Exception{
        JSONObject artifact=result.getJSONObject("actualQualifiedCompilerRevisionExperience"),b=artifact.getJSONObject("body"),edge=b.getJSONObject("pendingRevisionEdge"),e=edge.getJSONObject("body");
        if(!"asterion.control.actual-qualified-compiler-revision-experience/1".equals(b.opt("schema"))||!NexusLibraryProtocol.sha(artifact.optString("digest"))||
            !Boolean.TRUE.equals(b.opt("actualAdjacentCompilerFailureToSuccessObserved"))||!Boolean.TRUE.equals(b.opt("actualOriginalIndependentBehaviorChecksAllMatched"))||
            !Boolean.FALSE.equals(b.opt("externalEffectsAuthorized"))||!Boolean.FALSE.equals(b.opt("productionActivationAuthorized"))||!Boolean.FALSE.equals(b.opt("publicationAuthorized"))||
            !"reported-actual-candidate-compilation-and-original-behavior-qualified".equals(result.opt("state"))||
            !Boolean.TRUE.equals(result.opt("actualPairedWorkerReceiptSourceMatched"))||!scope.getJSONObject("choice").getString("receiptSha256").equals(result.opt("actualPairedWorkerReceiptSha256")))
            throw new SecurityException("Actual original compiler revision experience not qualified.");
        // The immediately prior Work was the failed generation and proposed
        // this exact next isolated plan. Reopen its actual previous plan.
        Prior repaired=prior(tasks,store,scope.getString("priorCompilerTask"),scope.getString("priorCompilerResultPin"),scope.optString("priorCompilerAlternativeId",""));
        JSONObject failedTask=repaired.task,failedResult=failedTask.getJSONObject("result"),failedScope=repaired.scope;
        String pair=scope.getString("pair"),project=scope.getString("project");
        if(!pair.equals(ControlIntegrationServices.pairedScope(app))||!pair.equals(failedScope.opt("pair"))||
            !"advance".equals(failedScope.opt("stage"))||!Boolean.TRUE.equals(failedResult.opt("actualPairedWorkerReceiptSourceMatched"))||
            !same(failedScope.getJSONObject("independentEvaluationDocument"),scope.getJSONObject("independentEvaluationDocument")))
            throw new SecurityException("Original adjacent compiler worker scope changed.");
        String priorConversation=failedTask.getJSONObject("request").optString("conversation_id","");
        if(!tasks.reviewedResultCurrent(scope.getString("priorCompilerTask"),scope.getString("priorCompilerResultPin"),project,priorConversation))throw new SecurityException("Original prior compiler Work revoked.");
        Prior failed=prior(tasks,store,failedScope.getString("priorCompilerTask"),failedScope.getString("priorCompilerResultPin"),failedScope.optString("priorCompilerAlternativeId",""));
        if(!tasks.reviewedResultCurrent(failedScope.getString("priorCompilerTask"),failedScope.getString("priorCompilerResultPin"),project,failed.task.getJSONObject("request").optString("conversation_id","")))throw new SecurityException("Original failed source plan Work revoked.");
        JSONObject oldPlan=failed.plan,newPlan=repaired.plan,oldBody=checkedPlan(oldPlan),newBody=checkedPlan(newPlan);
        if(!same(newBody.getJSONObject("pendingActualCompilerRevisionEdge"),edge)||newBody.getInt("generation")!=oldBody.getInt("generation")+1||
            !oldPlan.getString("planSha256").equals(newBody.opt("previousReviewedPlanSha256"))||!same(oldBody.getJSONArray("independentProbePlan"),newBody.getJSONArray("independentProbePlan"))||
            !same(oldBody.getJSONObject("candidateSourceManifest"),e.getJSONObject("beforeSourceManifest"))||!same(newBody.getJSONObject("candidateSourceManifest"),e.getJSONObject("afterSourceManifest"))||
            !same(failedResult.getJSONObject("actualCompilerDiagnostics"),e.getJSONObject("actualOriginalCompilerDiagnostics"))||
            !same(repairArtifact(failedResult,scope.optString("priorCompilerAlternativeId","")).getJSONArray("actualSourceTransaction"),e.getJSONArray("actualSourceTransaction"))||
            !same(repairArtifact(failedResult,scope.optString("priorCompilerAlternativeId","")).getJSONArray("exactSourceExpressionEdits"),e.getJSONArray("exactSourceExpressionEdits")))
            throw new SecurityException("Original source revision transaction or diagnostic scope changed.");
        verifyRevisionEdits(oldBody,newBody,e);
        String beforeSha=failedScope.getJSONObject("choice").getString("receiptSha256"),afterSha=scope.getJSONObject("choice").getString("receiptSha256");
        if(beforeSha.equals(afterSha)||!beforeSha.equals(failedResult.opt("actualPairedWorkerReceiptSha256"))||
            !beforeSha.equals(e.opt("actualPriorFailedWorkerReceiptSha256")))throw new SecurityException("Actual distinct adjacent compiler receipts required.");
        JSONObject beforeReceipt=suppliedBefore==null?readWorkerReceipt(app,pair,oldPlan,beforeSha):suppliedBefore,afterReceipt=suppliedAfter;
        if(afterReceipt==null||!beforeSha.equals(beforeReceipt.opt("receiptSha256"))||!afterSha.equals(afterReceipt.opt("receiptSha256")))throw new SecurityException("Original actual paired compiler receipt identity changed.");
        String beforeRaw=beforeReceipt.getString("receiptJson"),afterRaw=afterReceipt.getString("receiptJson");
        if(beforeRaw.getBytes(StandardCharsets.UTF_8).length+afterRaw.getBytes(StandardCharsets.UTF_8).length>384*1024)throw new SecurityException("Original compiler receipt pair exceeds portable evidence budget.");
        JSONObject oldReceipt=checkedWorkerReceipt(beforeRaw,beforeSha,oldPlan),newReceipt=checkedWorkerReceipt(afterRaw,afterSha,newPlan);
        JSONObject oldSummary=b.getJSONObject("actualBeforeWorkerReceipt"),newSummary=b.getJSONObject("actualAfterWorkerReceipt");
        if(oldReceipt.getInt("exitCode")==0||newReceipt.getInt("exitCode")!=0||newReceipt.getInt("independentAcceptanceExitCode")!=0||
           !oldReceipt.getString("workerProfileSha256").equals(newReceipt.opt("workerProfileSha256"))||
           !same(oldReceipt.opt("workerImageDigest"),newReceipt.opt("workerImageDigest"))||oldReceipt.optString("workerImageDigest").isBlank()||
           !oldReceipt.getString("diagnosticSha256").equals(e.getJSONObject("actualOriginalCompilerDiagnostics").opt("diagnosticSha256"))||
           !same(newSummary.getJSONArray("matchedOriginalProbeIds"),b.getJSONArray("actualOriginalMatchedProbeIds")))throw new SecurityException("Original actual compiler failure/success comparison changed.");
        for(int i=0;i<2;i++){JSONObject receipt=i==0?oldReceipt:newReceipt,summary=i==0?oldSummary:newSummary,plan=i==0?oldPlan:newPlan;
            String receiptSha=i==0?beforeSha:afterSha;
            if(!receiptSha.equals(summary.opt("workerReceiptSha256"))||!plan.getString("planSha256").equals(summary.opt("approvedPlanSha256"))||
                !same(receipt.getJSONObject("sourceManifest"),summary.getJSONObject("sourceManifest"))||receipt.getInt("exitCode")!=summary.getInt("compilerExitCode")||
                !receipt.getString("workerProfileSha256").equals(summary.opt("workerProfileSha256"))||!same(receipt.opt("workerImageDigest"),summary.opt("workerImageDigest")))throw new SecurityException("Original actual compiler receipt summary changed.");
        }
        verifyFailedRevisionProbes(oldPlan,oldReceipt,oldSummary);
        JSONArray roots=verifyRevisionProbes(store,project,newPlan,newReceipt,newSummary,b.getJSONObject("actualIndependentOriginalSourceWitnesses"),b.getJSONArray("actualOriginalMatchedProbeIds"));
        return new JSONObject().put("schema","asterion.control.host-authenticated-compiler-revision-pair/1").put("artifactDigest",artifact.getString("digest"))
            .put("priorCompilerTask",scope.getString("priorCompilerTask")).put("priorCompilerResultPin",scope.getString("priorCompilerResultPin"))
            .put("beforePlanSha256",oldPlan.getString("planSha256")).put("afterPlanSha256",newPlan.getString("planSha256"))
            .put("beforeReceipt",beforeReceipt).put("afterReceipt",afterReceipt).put("originalIndependentSourceRoots",roots)
            .put("actualPairedWorkerReceiptSourcesRevalidated",true).put("originalIndependentOutcomeComparisonsRevalidated",true).put("externalEffectsAuthorized",false);
    }
    static boolean hasRevisionStudy(JSONObject task){
        JSONObject r=task==null?null:task.optJSONObject("result");
        return r!=null&&r.optJSONObject("actualQualifiedCompilerRevisionExperience")!=null&&r.optJSONObject("hostAuthenticatedCompilerRevisionPair")!=null&&r.optJSONObject("hostAuthenticatedCompilerRevisionPair").optBoolean("actualPairedWorkerReceiptSourcesRevalidated");
    }
    static JSONObject revisionStudySource(Context app,ControlCognitiveTasks tasks,ControlCognitiveStore store,String project,String conversation,String id,String resultPin)throws Exception{
        if(!tasks.reviewedResultCurrent(id,resultPin,project,conversation))throw new SecurityException("Original current compiler revision Work withdrawn.");
        JSONObject t=settled(tasks,id,resultPin),result=t.getJSONObject("result"),request=t.getJSONObject("request");
        if(!hasRevisionStudy(t)||!OP.equals(request.optString("operation"))||!AUTH.equals(request.optString("hostProjectCompilerContinuationAuthority")))throw new SecurityException("Original authenticated compiler revision Work required.");
        JSONObject scope=request.getJSONObject("reviewedProjectCompilerContinuation"),reviewed=admit(app,tasks,store,scope);
        if(!project.equals(reviewed.getString("project"))||!tasks.reviewedResultCurrent(scope.getString("priorCompilerTask"),scope.getString("priorCompilerResultPin"),project,conversation))throw new SecurityException("Original adjacent compiler source scope withdrawn.");
        JSONObject saved=result.getJSONObject("hostAuthenticatedCompilerRevisionPair"),rechecked=revisionPair(app,tasks,store,scope,result,saved.getJSONObject("beforeReceipt"),saved.getJSONObject("afterReceipt"));
        if(!same(saved,rechecked))throw new SecurityException("Original paired compiler revision authentication changed.");
        JSONObject artifact=result.getJSONObject("actualQualifiedCompilerRevisionExperience"),witnesses=artifact.getJSONObject("body").getJSONObject("actualIndependentOriginalSourceWitnesses");
        TreeSet<String> pins=new TreeSet<>(),roots=new TreeSet<>();for(var it=witnesses.keys();it.hasNext();){String root=it.next();roots.add(root);pins.add(witnesses.getString(root));}
        pins.add(saved.getJSONObject("beforeReceipt").getString("receiptSha256"));pins.add(saved.getJSONObject("afterReceipt").getString("receiptSha256"));
        JSONArray deps=reviewed.getJSONArray("sourceDependencies");for(int i=0;i<deps.length();i++)roots.add(deps.getString(i));
        JSONArray work=reviewed.getJSONArray("hostEvidenceTaskDependencies");TreeSet<String> workIds=new TreeSet<>();workIds.add(id);for(int i=0;i<work.length();i++)workIds.add(work.getString(i));
        String text=artifact.toString();if(text.getBytes(StandardCharsets.UTF_8).length>512*1024||pins.size()>96)throw new SecurityException("Exact original compiler revision operator evidence too large.");
        JSONObject identity=new JSONObject().put("taskId",id).put("resultPin",resultPin).put("artifactDigest",artifact.getString("digest"))
            .put("beforeWorkerReceiptSha256",saved.getJSONObject("beforeReceipt").getString("receiptSha256")).put("afterWorkerReceiptSha256",saved.getJSONObject("afterReceipt").getString("receiptSha256")).put("originalIndependentSources",witnesses);
        String scopePin=ControlCognitiveTasks.requestSha256(identity);
        if(!tasks.reviewedResultCurrent(id,resultPin,project,conversation))throw new SecurityException("Original compiler revision source withdrawn.");
        return new JSONObject().put("sourceId","revision-experience:"+id+":"+scopePin).put("sourceKind","reviewed-actual-compiler-revision-experience")
            .put("scopeDigest",scopePin).put("name","Compiler revision mechanism: "+t.optString("objective","original source repair")).put("sourceJson",text)
            .put("originalIndependentWitnessSha256s",new JSONArray(pins)).put("sourceDependencies",new JSONArray(roots)).put("hostEvidenceTaskDependencies",new JSONArray(workIds));
    }
    /** The existing reviewed Work's pure native search can renew its own
     * actual cursor without a new owner or compiler action. Its durable
     * checkpoint owns all earlier emitted alternatives; the native cursor
     * itself intentionally contains only emitted identities, not those files. */
    private static final String SEARCH_CURSOR="asterion.control.reviewed-compiler-search-host-cursor/1";
    private static JSONObject rebindSearchCursor(JSONObject request,JSONObject scope,JSONObject plan,String receipt)throws Exception{
        JSONObject retained=request.optJSONObject("checkpoint");if(retained==null)return null;
        JSONObject body=retained.getJSONObject("body");
        if(!SEARCH_CURSOR.equals(body.opt("schema"))||!ControlCognitiveTasks.requestSha256(body).equals(retained.opt("digest"))||!scope.getString("reviewDigest").equals(body.opt("reviewDigest"))||!plan.getString("planSha256").equals(body.opt("planSha256"))||!receipt.equals(body.opt("receiptSha256"))||!Set.of("compilerRepairSearchCheckpoint","runtimeJointRepairSearchCheckpoint").contains(body.optString("nativeCursorKey"))||body.optJSONObject("nativeCursor")==null||body.optJSONArray("retainedAlternatives")==null)throw new SecurityException("Original reviewed compiler search continuation changed.");
        // Earlier candidate bodies were checked at their actual emission;
        // the authenticated host checkpoint digest covers every exact byte.
        // Owner-selected execution will independently revalidate the plan.
        return body;
    }
    private static void validateSearchAlternatives(JSONArray rows,JSONObject plan,String receipt)throws Exception{
        JSONObject before=checkedPlan(plan);Set<String> seen=new HashSet<>();
        for(int i=0;i<rows.length();i++){
            JSONObject row=rows.getJSONObject(i);String id=row.getString("alternativeId");if(!seen.add(id))throw new SecurityException("Repeated compiler search alternative identity.");
            // Single-row adapter reuses the established exact immutable plan
            // checks without rescanning the entire growing portfolio.
            alternative(new JSONObject().put("actualReviewedCompilerRepairAlternativePlans",new JSONArray().put(row)),id);
            JSONObject binding=row.getJSONObject("actualPriorWorkerObservationBoundToSourceCandidate"),next=checkedPlan(row.getJSONObject("reviewedWorkerPlan"));
            if(!receipt.equals(binding.opt("actualOriginalWorkerReceiptSha256"))||!plan.getString("planSha256").equals(binding.opt("actualOriginalReviewedPlanSha256"))||!before.getString("originalObjectiveSha256").equals(binding.opt("actualOriginalObjectiveSha256"))||before.getLong("generation")!=binding.getLong("actualOriginalGeneration")||!plan.getString("planSha256").equals(next.opt("previousReviewedPlanSha256"))||next.getLong("generation")!=Math.addExact(before.getLong("generation"),1L))throw new SecurityException("Compiler source alternative belongs to another reviewed failure.");
        }
    }
    private static JSONObject renewableSearchResult(JSONObject result,JSONObject saved,JSONObject scope,JSONObject plan,String receipt,JSONObject request)throws Exception{
        JSONArray old=saved==null?new JSONArray():saved.getJSONArray("retainedAlternatives"),page=result.optJSONArray("actualReviewedCompilerRepairAlternativePlans");
        if(page==null)page=new JSONArray();validateSearchAlternatives(page,plan,receipt);
        java.util.LinkedHashMap<String,JSONObject> portfolio=new java.util.LinkedHashMap<>();
        for(int i=0;i<old.length();i++){JSONObject row=old.getJSONObject(i);portfolio.put(row.getString("alternativeId"),row);}
        for(int i=0;i<page.length();i++){JSONObject row=page.getJSONObject(i),prior=portfolio.putIfAbsent(row.getString("alternativeId"),row);if(prior!=null&&!same(prior,row))throw new SecurityException("Actual compiler search alternative changed after renewal.");}
        JSONArray retained=new JSONArray();for(JSONObject row:portfolio.values())retained.put(row);
        if(old.length()>0||page.length()>0)result.put("actualReviewedCompilerRepairAlternativePlans",retained);
        if(old.length()>0){
            // A later search page cannot silently select its own apparent
            // unique result while earlier alternatives remain reviewable.
            result.remove("nextReviewedWorkerPlan");result.remove("isolatedSourceRepair");
            if(Boolean.TRUE.equals(result.opt("actualCompilerRepairAlternativeSearchComplete"))&&retained.length()>0)result.put("state","native-compiler-repair-alternative-plans-await-exact-owner-choice-and-review");
        }
        if(saved!=null)result.put("actualEarlierReviewableCompilerSearchAlternativesRetained",old.length());
        String key=resumeCheckpointKey(result);if(key.isEmpty())return result;
        JSONObject body=new JSONObject().put("schema",SEARCH_CURSOR).put("reviewDigest",scope.getString("reviewDigest")).put("planSha256",plan.getString("planSha256")).put("receiptSha256",receipt).put("nativeCursorKey",key).put("nativeCursor",result.getJSONObject(key)).put("retainedAlternatives",retained);
        JSONObject cursor=new JSONObject().put("body",body).put("digest",ControlCognitiveTasks.requestSha256(body));
        // Avoid retaining unbounded duplicate source packages inside the
        // physical Work reservation. The actual result/cursor and every
        // candidate remain available for the existing explicit review/resume
        // if this combined working set no longer fits autonomous renewal.
        // No predefined count or lifetime search ceiling is assigned.
        long wire=cursor.toString().getBytes(StandardCharsets.UTF_8).length;
        long reservation=request.optLong("memory_bytes",0);
        if(reservation<=0||wire>reservation/8)return result.put("actualCompilerSearchPortfolioRequiresNewReviewedPhysicalGrant",true);
        JSONObject report="compilerRepairSearchCheckpoint".equals(key)?result.optJSONObject("actualCompilerRepairAlternativeSearch"):result.optJSONObject("actualRenewableJointRuntimeSourceRepair");
        JSONObject nativeBlock=report==null?null:report.optJSONObject("compilerRepairSearchCheckpoint".equals(key)?"blocker":"actualUnexploredOriginalSourceCompositionBlocker");
        if(nativeBlock!=null){String kind=nativeBlock.optString("kind");result.put("blocker",new JSONObject(nativeBlock.toString()).put("kind",kind.equals("memory-renewal")?"memory":kind));}
        return result.put("actualNativeCompilerSearchState",result.getString("state")).put("state","suspended").put("checkpoint",cursor).put("complete",false).put("objectiveComplete",false).put("actualRenewedNativeSearchDoesNotAuthorizeCompilerExecution",true);
    }
    static JSONObject quantum(Context app,ControlCognitiveTasks tasks,ControlCognitiveStore store,JSONObject request,ControlNativeCognition.Kernel call)throws Exception{
        if(!OP.equals(request.opt("operation"))||!AUTH.equals(request.opt("hostProjectCompilerContinuationAuthority")))throw new SecurityException("Reviewed original compiler continuation required.");
        for(String key:new String[]{"plan","workerObservation","candidateArtifact","originalSourceFiles","independentEvaluationDocument","snapshot","originalObligationContract","targetLanguage","compilerRepairSearchCheckpoint","reviewedOriginalSourceCandidateDigest","actualInitialAssessmentReusesOriginalCaseMaterial"})if(request.has(key))throw new SecurityException("Caller-directed compiler evidence or execution authority not admitted.");
        JSONObject scope=request.getJSONObject("reviewedProjectCompilerContinuation"),checked=admit(app,tasks,store,scope);if(!checked.getString("project").equals(request.opt("project")))throw new SecurityException("Original project scope changed.");
        if(request.optJSONObject("checkpoint")!=null&&!"advance".equals(scope.getString("stage")))throw new SecurityException("Compiler search continuation has no original observed source failure.");
        JSONObject q=new JSONObject().put("operation",NATIVE).put("stage",scope.getString("stage")).put("grant",ControlSourceSystemInvention.admittedBudget(scope,request));JSONObject result;
        if("prepare-original-diagnostics".equals(scope.getString("stage"))){Root r=root(tasks,store,scope.getString("candidateTask"),scope.getString("candidateResultPin"));DiagnosticSource original=diagnosticSource(tasks,store,r);
            q.put("snapshot",original.snapshot).put("objective",r.result.getString("originalObjective")).put("originalObligationContract",r.result.opt("originalObligationContract"));
            JSONObject plan=call.call(q),body=checkedPlan(plan);if(!"original-source-compiler-diagnostics-only".equals(body.opt("diagnosticMode"))||!Boolean.FALSE.equals(body.opt("independentBehaviorQualificationPermitted"))||body.getJSONArray("independentProbePlan").length()!=0)throw new SecurityException("Original compile-only diagnostic plan changed.");
            result=new JSONObject().put("schema","asterion.control.project-compiler-review-plan/1").put("state","native-owner-reviewed-original-source-diagnostic-plan-proposed").put("plan",plan).put("actualOriginalCompilerDiagnosticOnly",true).put("actualHostCompilationEstablished",false).put("actualOriginalBehaviorStillUnresolved",true).put("productionActivationAuthorized",false).put("externalEffectsAuthorized",false).put("publicationAuthorized",false);
        }else if("prepare-candidate-diagnostics".equals(scope.getString("stage"))){Root r=root(tasks,store,scope.getString("candidateTask"),scope.getString("candidateResultPin"));
            q.put("candidateArtifact",r.result).put("reviewedOriginalSourceCandidateDigest",scope.optString("reviewedOriginalSourceCandidateDigest",""));
            if(r.repository!=null)q.put("originalSourceFiles",new JSONObject(load(store,r.repository)).getJSONArray("files"));
            else if(r.indexedSnapshot!=null)q.put("originalSourceFiles",r.indexedSnapshot.getJSONArray("files"));
            JSONObject plan=call.call(q),body=checkedPlan(plan);if(!"original-source-compiler-diagnostics-only".equals(body.opt("diagnosticMode"))||!Boolean.TRUE.equals(body.opt("actualGeneratedCandidateDiagnosticOnly"))||!Boolean.FALSE.equals(body.opt("independentBehaviorQualificationPermitted"))||body.getJSONArray("independentProbePlan").length()!=0)throw new SecurityException("Original candidate compile-only plan changed.");
            result=new JSONObject().put("schema","asterion.control.project-compiler-review-plan/1").put("state","native-owner-reviewed-generated-source-diagnostic-plan-proposed").put("plan",plan).put("actualOriginalCompilerDiagnosticOnly",true).put("actualHostCompilationEstablished",false).put("actualOriginalBehaviorStillUnresolved",true).put("productionActivationAuthorized",false).put("externalEffectsAuthorized",false).put("publicationAuthorized",false);
        }else if("prepare".equals(scope.getString("stage"))){Root r=root(tasks,store,scope.getString("candidateTask"),scope.getString("candidateResultPin"));
            q.put("candidateArtifact",r.result).put("independentEvaluationDocument",document(store,scope.getJSONObject("independentEvaluationDocument"))).put("reviewedOriginalSourceCandidateDigest",scope.optString("reviewedOriginalSourceCandidateDigest","")).put("actualInitialAssessmentReusesOriginalCaseMaterial",scope.optBoolean("actualInitialAssessmentReusesOriginalCaseMaterial",false));
            if(r.repository!=null)q.put("originalSourceFiles",new JSONObject(load(store,r.repository)).getJSONArray("files"));
            else if(r.indexedSnapshot!=null)q.put("originalSourceFiles",r.indexedSnapshot.getJSONArray("files"));
            else if(ControlIndexedSystemInvention.OP.equals(r.request.optString("operation"))){
                JSONObject review=r.request.getJSONObject("reviewedIndexedSystemInvention");JSONArray indexes=review.getJSONArray("originalIndexes");
                if(indexes.length()==1){JSONObject index=indexes.getJSONObject(0),origin=tasks.task(index.getString("taskId")),originalRequest=origin.getJSONObject("request");
                    if(!index.getString("requestDigest").equals(ControlCognitiveTasks.requestSha256(originalRequest)))throw new SecurityException("Exact original indexed repository changed.");
                    q.put("originalSourceFiles",ControlRepositoryAcquisition.hydrate(tasks,store,originalRequest).getJSONArray("files"));
                }
            }
            JSONObject plan=call.call(q);checkedPlan(plan);
            result=new JSONObject().put("schema","asterion.control.project-compiler-review-plan/1").put("state","native-owner-reviewed-isolated-compiler-plan-proposed").put("plan",plan).put("actualHostCompilationEstablished",false).put("productionActivationAuthorized",false).put("externalEffectsAuthorized",false).put("publicationAuthorized",false);
        }else if("prepare-fresh-assessment".equals(scope.getString("stage"))){Prior p=prior(tasks,store,scope.getString("priorCompilerTask"),scope.getString("priorCompilerResultPin"),scope.optString("priorCompilerAlternativeId",""));verifyFreshScope(tasks,store,scope,p);String pair=scope.getString("pair"),receipt=scope.getJSONObject("choice").getString("receiptSha256");
            JSONObject observed=ControlIntegrationServices.priorBuildRead(app,pair,"projects.whole_project_compiler_receipt",workerFields(p.plan).put("receipt_sha",receipt)),payload=observed.getJSONObject("payload");String raw=payload.getString("receiptJson");
            if(!"asterion.control.previous-whole-project-compiler-selection/1".equals(payload.opt("schema"))||!Boolean.FALSE.equals(payload.opt("newBuildAuthorized"))||!receipt.equals(payload.opt("receiptSha256"))||!receipt.equals(hash(raw)))throw new SecurityException("Exact prior paired source receipt changed.");
            q.put("plan",p.plan).put("workerObservation",new JSONObject().put("body",checkedWorkerReceipt(raw,receipt,p.plan)).put("receiptJson",raw).put("receiptSha256",receipt)).put("independentEvaluationDocument",document(store,scope.getJSONObject("independentEvaluationDocument")));
            JSONObject plan=call.call(q);verifyFreshPlan(p.plan,plan,scope);verifyFreshActualProfile(plan,new JSONObject(raw));result=new JSONObject().put("schema","asterion.control.project-compiler-review-plan/1").put("state","native-owner-reviewed-fresh-source-behavior-plan-proposed").put("plan",plan).put("actualPriorPairedWorkerReceiptSourceMatched",true).put("actualPriorPairedWorkerReceiptSha256",receipt).put("actualNewHostCompilationEstablished",false).put("actualFreshIndependentOriginalBehaviorEstablished",false).put("productionActivationAuthorized",false).put("externalEffectsAuthorized",false).put("publicationAuthorized",false);
        }else{Prior p=prior(tasks,store,scope.getString("priorCompilerTask"),scope.getString("priorCompilerResultPin"),scope.optString("priorCompilerAlternativeId",""));String pair=scope.getString("pair"),receipt=scope.getJSONObject("choice").getString("receiptSha256");
            JSONObject observed=ControlIntegrationServices.priorBuildRead(app,pair,"projects.whole_project_compiler_receipt",workerFields(p.plan).put("receipt_sha",receipt)),payload=observed.getJSONObject("payload");String raw=payload.getString("receiptJson");
            if(!"asterion.control.previous-whole-project-compiler-selection/1".equals(payload.opt("schema"))||!Boolean.FALSE.equals(payload.opt("newBuildAuthorized"))||!receipt.equals(payload.opt("receiptSha256"))||!receipt.equals(hash(raw)))throw new SecurityException("Exact previous isolated worker receipt changed.");
            q.put("plan",p.plan).put("workerObservation",new JSONObject().put("body",checkedWorkerReceipt(raw,receipt,p.plan)).put("receiptJson",raw).put("receiptSha256",receipt));
            JSONObject saved=rebindSearchCursor(request,scope,p.plan,receipt);
            if(saved!=null)q.put(saved.getString("nativeCursorKey"),saved.getJSONObject("nativeCursor"));
            else if(scope.has("compilerSearchResumeTask")){JSONObject old=settled(tasks,scope.getString("compilerSearchResumeTask"),scope.getString("compilerSearchResumeResultPin"));JSONObject retained=old.getJSONObject("result");String checkpointKey=resumeCheckpointKey(retained);if(checkpointKey.isEmpty())throw new SecurityException("Exact retained source repair frontier changed.");q.put(checkpointKey,retained.getJSONObject(checkpointKey));}
            result=call.call(q);
            if(!"asterion.control.project-compiler-repair-continuation/1".equals(result.opt("schema"))||!Boolean.FALSE.equals(result.opt("productionActivationAuthorized"))||!Boolean.FALSE.equals(result.opt("externalEffectsAuthorized"))||!Boolean.FALSE.equals(result.opt("publicationAuthorized")))throw new SecurityException("Unexpected compiler continuation result.");
            JSONObject next=result.optJSONObject("nextReviewedWorkerPlan");if(next!=null)checkedPlan(next);
            result.put("actualPairedWorkerReceiptSourceMatched",true).put("actualPairedWorkerReceiptSha256",receipt);
            result=renewableSearchResult(result,saved,scope,p.plan,receipt,request);
            if(result.optJSONObject("actualQualifiedCompilerRevisionExperience")!=null){
                try{JSONObject pairProof=revisionPair(app,tasks,store,scope,result,null,new JSONObject().put("receiptSha256",receipt).put("receiptJson",raw));result.put("hostAuthenticatedCompilerRevisionPair",pairProof);}
                catch(Exception unavailable){result.put("hostCompilerRevisionExperienceAdmissionBlocked",true);}
            }
        }
        admit(app,tasks,store,scope);return result.put("complete",!"suspended".equals(result.opt("state"))).put("objectiveComplete",false);
    }
}
