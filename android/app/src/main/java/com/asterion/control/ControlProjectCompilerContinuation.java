package com.asterion.control;
import android.content.Context;
import org.json.JSONArray;
import org.json.JSONObject;
import java.nio.charset.StandardCharsets;
import java.util.HashSet;
import java.util.Set;

/** Exact retained original Work source draft -> reviewed compiler plan ->
 * previously authorized paired worker observation -> isolated next candidate.
 * This host route cannot start a compiler, write an original repo or activate. */
final class ControlProjectCompilerContinuation {
    static final String OP="cognition.integration.project_compiler_continuation.work",NATIVE="cognition.engineering.project.compiler_repair_continuation",AUTH="asterion.control.owner-reviewed-project-compiler-continuation/1";
    private record Root(JSONObject task,JSONObject result,JSONObject request,JSONObject repository,String project){}
    private static JSONObject budget()throws Exception{return new JSONObject().put("memoryBytes",224L<<20).put("steps",8000000).put("primitiveWork",250000000);}
    private static String hash(String x){return NexusLibraryProtocol.hash(x.getBytes(StandardCharsets.UTF_8));}
    private static JSONObject settled(ControlCognitiveTasks tasks,String id,String pin)throws Exception{
        JSONObject t=tasks.task(id),r=t.getJSONObject("result");if(!Set.of("completed","blocked").contains(t.optString("status"))||t.optBoolean("workerActive",false)||t.optBoolean("deletionPending",false)||!t.optString("requestedControl").isEmpty()||!ControlCognitiveTasks.requestSha256(r).equals(pin))throw new SecurityException("Exact settled original source Work required.");
        return t;
    }
    private static Root root(ControlCognitiveTasks tasks,ControlCognitiveStore store,String id,String pin)throws Exception{
        JSONObject t=settled(tasks,id,pin),request=t.getJSONObject("request"),result=t.getJSONObject("result");String op=request.getString("operation");JSONObject repo=null;
        if(ControlNaturalSourceProject.OP.equals(op)){JSONObject scope=request.getJSONObject("reviewedNaturalSourceProject");ControlNaturalSourceProject.admit(store,scope);repo=scope.optJSONObject("reviewedRepository");}
        else if(ControlWholeProjectGoal.OP.equals(op)){JSONObject scope=request.getJSONObject("reviewedWholeProjectGoal");ControlWholeProjectGoal.admit(store,scope);repo=scope.getJSONObject("reviewedDocuments").optJSONObject("originalRepository");}
        else if(ControlSourceSystemInvention.OP.equals(op)){ControlSourceSystemInvention.admit(store,request.getJSONObject("reviewedSystemInvention"));}
        else if(ControlIndexedSystemInvention.OP.equals(op)){ControlIndexedSystemInvention.admit(tasks,store,request.getJSONObject("reviewedIndexedSystemInvention"));}
        else if(ControlRepositoryAlgorithmExtension.OP.equals(op)){JSONObject scope=request.getJSONObject("reviewedRepositoryAlgorithmExtension");ControlRepositoryAlgorithmExtension.admit(store,scope);repo=scope.getJSONObject("reviewedDocuments").getJSONObject("originalRepository");}
        else throw new SecurityException("Original independently reviewed ordinary source Work required.");
        if(result.optBoolean("productionActivationAuthorized",false)||result.optBoolean("externalEffectsAuthorized",false)||result.optBoolean("publicationAuthorized",false))throw new SecurityException("Isolated source artifact required.");
        return new Root(t,result,request,repo,request.getString("project"));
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
        return body;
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
    static JSONObject exportPlan(ControlCognitiveTasks tasks,ControlCognitiveStore store,String id,String pin)throws Exception{
        Prior p=prior(tasks,store,id,pin);checkedPlan(p.plan);return p.plan;
    }
    static JSONObject reviewPrepare(ControlCognitiveTasks tasks,ControlCognitiveStore store,String candidateTask,String candidatePin,JSONObject independent)throws Exception{
        Root r=root(tasks,store,candidateTask,candidatePin);JSONObject doc=ControlDocumentObjectiveWork.scope(store,independent,r.project);JSONArray used=r.request.optJSONArray("sourceDependencies");for(int i=0;used!=null&&i<used.length();i++)if(used.getString(i).equals(doc.getString("sourceRoot"))&&!reviewedOriginalAssessmentRoots(r.request).contains(doc.getString("sourceRoot")))throw new SecurityException("Select original independent assessment not used in candidate source Work.");
        JSONObject scope=new JSONObject().put("schema",AUTH).put("stage","prepare").put("project",r.project).put("candidateTask",candidateTask).put("candidateResultPin",candidatePin)
            .put("independentEvaluationDocument",doc).put("localBudget",budget()).put("productionActivationAuthorized",false).put("externalEffectsAuthorized",false);
        return scope.put("reviewDigest",ControlCognitiveTasks.requestSha256(scope));
    }
    private record Prior(JSONObject task,JSONObject scope,JSONObject plan,Root root){}
    private static Prior prior(ControlCognitiveTasks tasks,ControlCognitiveStore store,String id,String pin)throws Exception{return prior(tasks,store,id,pin,new HashSet<>());}
    private static Prior prior(ControlCognitiveTasks tasks,ControlCognitiveStore store,String id,String pin,Set<String> seen)throws Exception{
        if(!seen.add(id)||seen.size()>9)throw new SecurityException("Compiler continuation lineage cycle or extent.");
        JSONObject t=settled(tasks,id,pin),request=t.getJSONObject("request"),result=t.getJSONObject("result");if(!OP.equals(request.opt("operation"))||!AUTH.equals(request.opt("hostProjectCompilerContinuationAuthority")))throw new SecurityException("Original reviewed compiler Work required.");
        JSONObject scope=request.getJSONObject("reviewedProjectCompilerContinuation"),reviewBody=new JSONObject(scope.toString());String reviewPin=reviewBody.getString("reviewDigest");reviewBody.remove("reviewDigest");if(!reviewPin.equals(ControlCognitiveTasks.requestSha256(reviewBody)))throw new SecurityException("Original compiler continuation review changed.");Root r=root(tasks,store,scope.getString("candidateTask"),scope.getString("candidateResultPin"));
        if(!ControlDocumentObjectiveWork.current(store,scope.getJSONObject("independentEvaluationDocument")))throw new SecurityException("Independent original behavior evidence revoked.");
        JSONObject plan;
        if("prepare".equals(scope.opt("stage"))){JSONObject expected=reviewPrepare(tasks,store,scope.getString("candidateTask"),scope.getString("candidateResultPin"),scope.getJSONObject("independentEvaluationDocument"));if(!ControlCognitiveTasks.requestSha256(expected).equals(ControlCognitiveTasks.requestSha256(scope)))throw new SecurityException("Original compiler review changed.");plan=result.getJSONObject("plan");}
        else{Prior parent=prior(tasks,store,scope.getString("priorCompilerTask"),scope.getString("priorCompilerResultPin"),seen);plan=result.getJSONObject("nextReviewedWorkerPlan");JSONObject before=checkedPlan(parent.plan),after=checkedPlan(plan);if(after.getInt("generation")!=before.getInt("generation")+1||!parent.plan.getString("planSha256").equals(after.opt("previousReviewedPlanSha256"))||!before.getString("originalObjectiveSha256").equals(after.opt("originalObjectiveSha256")))throw new SecurityException("Compiler repair source generation lineage changed.");}
        checkedPlan(plan);return new Prior(t,scope,plan,r);
    }
    private static JSONObject workerFields(JSONObject plan)throws Exception{JSONObject b=checkedPlan(plan);return new JSONObject().put("plan",plan.getString("planSha256")).put("manifest",b.getString("candidateSourceManifestSha256"));}
    static JSONArray choices(Context app,ControlCognitiveTasks tasks,ControlCognitiveStore store,String id,String pin)throws Exception{
        Prior p=prior(tasks,store,id,pin);String pair=ControlIntegrationServices.pairedScope(app);JSONObject observed=ControlIntegrationServices.priorBuildRead(app,pair,"projects.whole_project_compiler_choices",workerFields(p.plan));prior(tasks,store,id,pin);
        JSONObject payload=observed.getJSONObject("payload");if(!"asterion.control.previous-whole-project-compiler-choices/1".equals(payload.opt("schema"))||!Boolean.FALSE.equals(payload.opt("newBuildAuthorized"))||payload.getJSONArray("choices").length()>32)throw new SecurityException("Exact prior worker observations unavailable.");
        JSONArray out=new JSONArray();for(int i=0;i<payload.getJSONArray("choices").length();i++){JSONObject row=payload.getJSONArray("choices").getJSONObject(i);if(NexusLibraryProtocol.sha(row.optString("receiptSha256")))out.put(new JSONObject().put("priorCompilerTask",id).put("priorCompilerResultPin",pin).put("pair",pair).put("choice",row));}return out;
    }
    static JSONObject reviewAdvance(Context app,ControlCognitiveTasks tasks,ControlCognitiveStore store,JSONObject choice)throws Exception{
        Prior p=prior(tasks,store,choice.getString("priorCompilerTask"),choice.getString("priorCompilerResultPin"));if(!choice.getString("pair").equals(ControlIntegrationServices.pairedScope(app))||!NexusLibraryProtocol.sha(choice.getJSONObject("choice").optString("receiptSha256")))throw new SecurityException("Original reviewed worker receipt selection changed.");
        JSONObject scope=new JSONObject().put("schema",AUTH).put("stage","advance").put("project",p.root.project).put("candidateTask",p.scope.getString("candidateTask")).put("candidateResultPin",p.scope.getString("candidateResultPin"))
            .put("independentEvaluationDocument",p.scope.getJSONObject("independentEvaluationDocument")).put("priorCompilerTask",choice.getString("priorCompilerTask")).put("priorCompilerResultPin",choice.getString("priorCompilerResultPin"))
            .put("pair",choice.getString("pair")).put("choice",choice.getJSONObject("choice")).put("localBudget",budget()).put("productionActivationAuthorized",false).put("externalEffectsAuthorized",false);
        return scope.put("reviewDigest",ControlCognitiveTasks.requestSha256(scope));
    }
    static JSONObject admit(Context app,ControlCognitiveTasks tasks,ControlCognitiveStore store,JSONObject scope)throws Exception{
        JSONObject fresh="prepare".equals(scope.opt("stage"))?reviewPrepare(tasks,store,scope.getString("candidateTask"),scope.getString("candidateResultPin"),scope.getJSONObject("independentEvaluationDocument")):reviewAdvance(app,tasks,store,scope);
        if(!ControlCognitiveTasks.requestSha256(fresh).equals(ControlCognitiveTasks.requestSha256(scope)))throw new SecurityException("Original compiler continuation review changed.");
        Root r=root(tasks,store,scope.getString("candidateTask"),scope.getString("candidateResultPin"));JSONArray deps=new JSONArray();Set<String> seen=new HashSet<>();JSONArray original=r.request.optJSONArray("sourceDependencies");if(original!=null)for(int i=0;i<original.length();i++)if(seen.add(original.getString(i)))deps.put(original.getString(i));String assessment=scope.getJSONObject("independentEvaluationDocument").getString("sourceRoot");if(seen.add(assessment))deps.put(assessment);
        JSONArray tasksDeps=new JSONArray().put(scope.getString("candidateTask"));if(scope.has("priorCompilerTask"))tasksDeps.put(scope.getString("priorCompilerTask"));
        return new JSONObject().put("operation",OP).put("hostProjectCompilerContinuationAuthority",AUTH).put("reviewedProjectCompilerContinuation",fresh).put("project",scope.getString("project")).put("sourceDependencies",deps).put("hostEvidenceTaskDependencies",tasksDeps).put("memory_bytes",Math.multiplyExact(fresh.getJSONObject("localBudget").getLong("memoryBytes"),4L));
    }
    static JSONObject quantum(Context app,ControlCognitiveTasks tasks,ControlCognitiveStore store,JSONObject request,ControlNativeCognition.Kernel call)throws Exception{
        if(!OP.equals(request.opt("operation"))||!AUTH.equals(request.opt("hostProjectCompilerContinuationAuthority")))throw new SecurityException("Reviewed original compiler continuation required.");
        for(String key:new String[]{"plan","workerObservation","candidateArtifact","originalSourceFiles","independentEvaluationDocument"})if(request.has(key))throw new SecurityException("Caller-directed compiler evidence or execution authority not admitted.");
        JSONObject scope=request.getJSONObject("reviewedProjectCompilerContinuation"),checked=admit(app,tasks,store,scope);if(!checked.getString("project").equals(request.opt("project")))throw new SecurityException("Original project scope changed.");
        JSONObject q=new JSONObject().put("operation",NATIVE).put("stage",scope.getString("stage")).put("grant",ControlSourceSystemInvention.admittedBudget(scope,request));JSONObject result;
        if("prepare".equals(scope.getString("stage"))){Root r=root(tasks,store,scope.getString("candidateTask"),scope.getString("candidateResultPin"));
            q.put("candidateArtifact",r.result).put("independentEvaluationDocument",document(store,scope.getJSONObject("independentEvaluationDocument")));
            if(r.repository!=null)q.put("originalSourceFiles",new JSONObject(load(store,r.repository)).getJSONArray("files"));
            else if(ControlIndexedSystemInvention.OP.equals(r.request.optString("operation"))){
                JSONObject review=r.request.getJSONObject("reviewedIndexedSystemInvention");JSONArray indexes=review.getJSONArray("originalIndexes");
                if(indexes.length()==1){JSONObject index=indexes.getJSONObject(0),origin=tasks.task(index.getString("taskId")),originalRequest=origin.getJSONObject("request");
                    if(!index.getString("requestDigest").equals(ControlCognitiveTasks.requestSha256(originalRequest)))throw new SecurityException("Exact original indexed repository changed.");
                    q.put("originalSourceFiles",ControlRepositoryAcquisition.hydrate(tasks,store,originalRequest).getJSONArray("files"));
                }
            }
            JSONObject plan=call.call(q);checkedPlan(plan);
            result=new JSONObject().put("schema","asterion.control.project-compiler-review-plan/1").put("state","native-owner-reviewed-isolated-compiler-plan-proposed").put("plan",plan).put("actualHostCompilationEstablished",false).put("productionActivationAuthorized",false).put("externalEffectsAuthorized",false).put("publicationAuthorized",false);
        }else{Prior p=prior(tasks,store,scope.getString("priorCompilerTask"),scope.getString("priorCompilerResultPin"));String pair=scope.getString("pair"),receipt=scope.getJSONObject("choice").getString("receiptSha256");
            JSONObject observed=ControlIntegrationServices.priorBuildRead(app,pair,"projects.whole_project_compiler_receipt",workerFields(p.plan).put("receipt_sha",receipt)),payload=observed.getJSONObject("payload");String raw=payload.getString("receiptJson");
            if(!"asterion.control.previous-whole-project-compiler-selection/1".equals(payload.opt("schema"))||!Boolean.FALSE.equals(payload.opt("newBuildAuthorized"))||!receipt.equals(payload.opt("receiptSha256"))||!receipt.equals(hash(raw)))throw new SecurityException("Exact previous isolated worker receipt changed.");
            q.put("plan",p.plan).put("workerObservation",new JSONObject().put("body",new JSONObject(raw)).put("receiptJson",raw).put("receiptSha256",receipt));result=call.call(q);
            if(!"asterion.control.project-compiler-repair-continuation/1".equals(result.opt("schema"))||!Boolean.FALSE.equals(result.opt("productionActivationAuthorized"))||!Boolean.FALSE.equals(result.opt("externalEffectsAuthorized"))||!Boolean.FALSE.equals(result.opt("publicationAuthorized")))throw new SecurityException("Unexpected compiler continuation result.");
            JSONObject next=result.optJSONObject("nextReviewedWorkerPlan");if(next!=null)checkedPlan(next);
            result.put("actualPairedWorkerReceiptSourceMatched",true).put("actualPairedWorkerReceiptSha256",receipt);
        }
        admit(app,tasks,store,scope);return result.put("complete",true).put("objectiveComplete",false);
    }
}
