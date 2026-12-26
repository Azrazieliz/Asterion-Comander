package com.asterion.control;
import org.json.*;
import java.util.HashSet;
import java.util.Set;
import java.util.TreeSet;

/** The same native system inventor accepts already-reviewed repository Work,
 * without asking the owner to export/reimport their original source as JSON.
 * Exact original index, source leases and current project remain authoritative. */
final class ControlIndexedSystemInvention {
    static final String OP="cognition.integration.indexed_source_system_invention.work";
    static final String AUTH="asterion.control.owner-reviewed-indexed-source-system/1";
    private ControlIndexedSystemInvention(){}
    private static String pin(JSONObject value)throws Exception{return ControlCognitiveTasks.requestSha256(value);}
    private static JSONObject authority(ControlCognitiveTasks tasks,ControlCognitiveStore store,String project,JSONObject selected)throws Exception{
        JSONObject task=tasks.task(selected.getString("taskId"));JSONObject choice=ControlRepositoryEvidence.selection(task,project);
        if(choice==null||!selected.getString("snapshotDigest").equals(choice.getString("snapshotDigest")))throw new SecurityException("The selected original index is no longer available.");
        JSONObject request=task.getJSONObject("request");
        ControlRepositoryAcquisition.validateCurrent(store,request);
        if(!tasks.repositoryIndexCurrent(task.getString("id"),choice.getString("snapshotDigest"),project))throw new SecurityException("Original source index changed.");
        return new JSONObject().put("taskId",choice.getString("taskId")).put("snapshotDigest",choice.getString("snapshotDigest"))
            .put("requestDigest",pin(request)).put("originalResultDigest",pin(task.getJSONObject("result")));
    }
    static JSONObject review(ControlCognitiveTasks tasks,ControlCognitiveStore store,String project,String conversation,String objective,JSONArray selected)throws Exception{
        if(project==null||project.isBlank()||conversation==null||conversation.isBlank()||objective==null||objective.isBlank()||selected==null||selected.length()==0||selected.length()>8)
            throw new SecurityException("Exact original coding objective and reviewed repository sources required.");
        JSONArray pins=new JSONArray();TreeSet<String> roots=new TreeSet<>(),work=new TreeSet<>(),snapshots=new TreeSet<>();long bytes=0;
        for(int i=0;i<selected.length();i++){
            JSONObject row=authority(tasks,store,project,selected.getJSONObject(i));
            if(!work.add(row.getString("taskId"))||!snapshots.add(row.getString("snapshotDigest")))throw new SecurityException("Select distinct original repository snapshots.");
            JSONObject request=tasks.task(row.getString("taskId")).getJSONObject("request");JSONArray refs=request.getJSONArray("repositoryReferences");
            for(int j=0;j<refs.length();j++){JSONObject ref=refs.getJSONObject(j);roots.add(ref.getString("sourceId"));bytes=Math.addExact(bytes,ref.getLong("sourceBytes"));}
            pins.put(row);
        }
        JSONObject localBudget=new JSONObject().put("memoryBytes",192L<<20).put("steps",4000000).put("primitiveWork",150000000).put("maxAssignments",18000).put("maxObservationClasses",3000).put("maxCompositionDepth",3);
        JSONObject reviewed=new JSONObject().put("schema",AUTH).put("project",project).put("conversation",conversation).put("originalObjective",objective)
            .put("originalIndexes",pins).put("sourceDependencies",new JSONArray(roots)).put("hostEvidenceTaskDependencies",new JSONArray(work))
            .put("originalSourceBytes",bytes).put("localBudget",localBudget).put("publicationAuthorized",false).put("productionActivationAuthorized",false).put("externalEffectsAuthorized",false);
        return reviewed.put("reviewDigest",pin(reviewed));
    }
    static JSONObject reviewWholeGoal(ControlCognitiveTasks tasks,ControlCognitiveStore store,String project,String conversation,String objective,JSONArray selected)throws Exception{
        JSONObject scope=review(tasks,store,project,conversation,objective,selected);scope.remove("reviewDigest");scope.put("constructionMode","whole-original-goal").put("localBudget",new JSONObject().put("memoryBytes",224L<<20).put("steps",12000000).put("primitiveWork",450000000).put("maxSourceIndexWork",4096).put("maxRelevantSourceRoles",24).put("maxAssignments",18000).put("maxObservationClasses",3000).put("maxCompositionDepth",3));return scope.put("reviewDigest",pin(scope));
    }
    private static JSONObject executedAuthority(ControlCognitiveTasks tasks,ControlCognitiveStore store,String project,String conversation,JSONObject selected)throws Exception{
        String id=selected.getString("taskId"),resultPin=selected.getString("resultPin");if(!tasks.reviewedResultCurrent(id,resultPin,project,conversation))throw new SecurityException("Exact current previously executed source Work required.");JSONObject task=tasks.task(id),request=task.getJSONObject("request"),result=task.getJSONObject("result"),procedure=result.getJSONObject("retainedExecutedProcedureCandidate"),body=procedure.getJSONObject("body");
        if(!ControlProjectCompilerContinuation.OP.equals(request.opt("operation"))||!"reported-actual-candidate-compilation-and-original-behavior-qualified".equals(result.opt("state"))||!Boolean.TRUE.equals(result.opt("actualPairedWorkerReceiptSourceMatched"))||!"asterion.control.source-carrying-executed-procedure/1".equals(body.opt("schema"))||!result.getString("actualPairedWorkerReceiptSha256").equals(body.getJSONObject("actualWorkerObservation").getString("receiptSha256"))||!Boolean.FALSE.equals(body.opt("externalEffectsAuthorized"))||!Boolean.FALSE.equals(body.opt("publicationAuthorized"))||!Boolean.FALSE.equals(body.opt("productionActivationAuthorized")))throw new SecurityException("Previously assessed exact source-carrying procedure required.");
        JSONObject witnesses=body.getJSONObject("originalIndependentSourceWitnesses");if(witnesses.length()==0)throw new SecurityException("Original independent behavior witness missing.");for(var it=witnesses.keys();it.hasNext();){String root=it.next(),sha=witnesses.getString(root);JSONObject original=store.sourceSnapshot(root);if(original==null||!sha.equals(original.opt("sha256"))||!NexusLibraryProtocol.sha(sha))throw new SecurityException("Original independent procedure source changed.");}
        return new JSONObject().put("kind","executed-source-procedure").put("taskId",id).put("resultPin",resultPin).put("procedureDigest",procedure.getString("digest")).put("actualReceiptSha256",result.getString("actualPairedWorkerReceiptSha256"));
    }
    static JSONArray executedChoices(ControlCognitiveTasks tasks,ControlCognitiveStore store,String project,String conversation)throws Exception{
        JSONArray rows=tasks.snapshot().optJSONArray("tasks"),out=new JSONArray();for(int i=0;rows!=null&&i<rows.length();i++){JSONObject row=rows.getJSONObject(i),result=row.optJSONObject("result");if(result==null||result.optJSONObject("retainedExecutedProcedureCandidate")==null)continue;try{JSONObject choice=executedAuthority(tasks,store,project,conversation,new JSONObject().put("taskId",row.getString("id")).put("resultPin",pin(result)));JSONObject procedure=result.getJSONObject("retainedExecutedProcedureCandidate").getJSONObject("body");out.put(choice.put("name",procedure.getString("module")+"."+procedure.getString("symbol")+" · "+row.optString("objective","Actual independently executed source")));}catch(Exception gone){}}return out;
    }
    static JSONObject reviewExecutedGoal(ControlCognitiveTasks tasks,ControlCognitiveStore store,String project,String conversation,String objective,JSONArray selected,JSONArray repositories)throws Exception{
        if(project==null||project.isBlank()||conversation==null||conversation.isBlank()||objective==null||objective.isBlank()||selected==null||selected.length()<1||selected.length()>6||repositories==null||repositories.length()>8||(selected.length()<2&&repositories.length()==0))throw new SecurityException("Select two executed source procedures, or an executed procedure and a reviewed source repository, with a new original objective.");
        JSONArray pins=new JSONArray();TreeSet<String> roots=new TreeSet<>(),work=new TreeSet<>(),procedurePins=new TreeSet<>();long bytes=0;
        for(int i=0;i<selected.length();i++){JSONObject row=executedAuthority(tasks,store,project,conversation,selected.getJSONObject(i));if(!work.add(row.getString("taskId"))||!procedurePins.add(row.getString("procedureDigest")))throw new SecurityException("Distinct executed procedures required.");JSONObject task=tasks.task(row.getString("taskId")),procedure=task.getJSONObject("result").getJSONObject("retainedExecutedProcedureCandidate");JSONObject witnesses=procedure.getJSONObject("body").getJSONObject("originalIndependentSourceWitnesses");for(var it=witnesses.keys();it.hasNext();)roots.add(it.next());JSONArray originalDependencies=task.getJSONObject("request").optJSONArray("sourceDependencies");for(int j=0;originalDependencies!=null&&j<originalDependencies.length();j++)roots.add(originalDependencies.getString(j));bytes=Math.addExact(bytes,procedure.toString().getBytes(java.nio.charset.StandardCharsets.UTF_8).length);pins.put(row);}
        JSONArray sourcePins=new JSONArray();if(repositories.length()>0){
            JSONObject sourceScope=review(tasks,store,project,conversation,objective,repositories);sourcePins=sourceScope.getJSONArray("originalIndexes");
            JSONArray sourceRoots=sourceScope.getJSONArray("sourceDependencies"),sourceWork=sourceScope.getJSONArray("hostEvidenceTaskDependencies");
            for(int i=0;i<sourceRoots.length();i++)roots.add(sourceRoots.getString(i));
            for(int i=0;i<sourceWork.length();i++)if(!work.add(sourceWork.getString(i)))throw new SecurityException("Distinct repository and executed source Work required.");
            bytes=Math.addExact(bytes,sourceScope.getLong("originalSourceBytes"));
        }
        JSONObject scope=new JSONObject().put("schema",AUTH).put("project",project).put("conversation",conversation).put("originalObjective",objective).put("constructionMode","whole-original-goal").put("originalIndexes",sourcePins).put("executedProcedurePins",pins).put("sourceDependencies",new JSONArray(roots)).put("hostEvidenceTaskDependencies",new JSONArray(work)).put("originalSourceBytes",bytes).put("localBudget",new JSONObject().put("memoryBytes",224L<<20).put("steps",12000000).put("primitiveWork",450000000).put("maxSourceIndexWork",4096).put("maxRelevantSourceRoles",24).put("maxAssignments",18000).put("maxObservationClasses",3000).put("maxCompositionDepth",3)).put("publicationAuthorized",false).put("productionActivationAuthorized",false).put("externalEffectsAuthorized",false);return scope.put("reviewDigest",pin(scope));
    }
    private static JSONArray executedSources(ControlCognitiveTasks tasks,ControlCognitiveStore store,JSONObject scope)throws Exception{JSONArray rows=scope.optJSONArray("executedProcedurePins"),out=new JSONArray();for(int i=0;rows!=null&&i<rows.length();i++){JSONObject current=executedAuthority(tasks,store,scope.getString("project"),scope.getString("conversation"),rows.getJSONObject(i));if(!pin(current).equals(pin(rows.getJSONObject(i))))throw new SecurityException("Executed procedure review changed.");JSONObject procedure=tasks.task(current.getString("taskId")).getJSONObject("result").getJSONObject("retainedExecutedProcedureCandidate");out.put(new JSONObject().put("sourceRoot","reviewed-executed-procedure:"+current.getString("procedureDigest")).put("procedure",procedure));}return out;}
    static JSONObject admit(ControlCognitiveTasks tasks,ControlCognitiveStore store,JSONObject granted)throws Exception{
        JSONObject fresh=granted.has("executedProcedurePins")?reviewExecutedGoal(tasks,store,granted.getString("project"),granted.getString("conversation"),granted.getString("originalObjective"),granted.getJSONArray("executedProcedurePins"),granted.getJSONArray("originalIndexes")):"whole-original-goal".equals(granted.opt("constructionMode"))?reviewWholeGoal(tasks,store,granted.getString("project"),granted.getString("conversation"),granted.getString("originalObjective"),granted.getJSONArray("originalIndexes")):review(tasks,store,granted.getString("project"),granted.getString("conversation"),granted.getString("originalObjective"),granted.getJSONArray("originalIndexes"));
        if(!AUTH.equals(granted.opt("schema"))||!pin(fresh).equals(pin(granted)))throw new SecurityException("Exact original source invention scope changed.");
        long reservation=Math.addExact(Math.multiplyExact(fresh.getJSONObject("localBudget").getLong("memoryBytes"),4L),Math.multiplyExact(fresh.getLong("originalSourceBytes"),16L));
        return new JSONObject().put("operation",OP).put("hostIndexedSystemInventionAuthority",AUTH)
            .put("reviewedIndexedSystemInvention",fresh).put("project",fresh.getString("project")).put("conversation_id",fresh.getString("conversation"))
            .put("sourceDependencies",fresh.getJSONArray("sourceDependencies")).put("hostEvidenceTaskDependencies",fresh.getJSONArray("hostEvidenceTaskDependencies"))
            .put("memory_bytes",reservation);
    }
    /** Reopen exact original source inputs for the independent isolated
     * runtime evaluator, excluding grants and independent acceptance labels. */
    static JSONObject assessmentInput(ControlCognitiveTasks tasks,ControlCognitiveStore store,JSONObject request)throws Exception{
        JSONObject scope=request.getJSONObject("reviewedIndexedSystemInvention");admit(tasks,store,scope);
        JSONArray sources=new JSONArray(),indexes=scope.getJSONArray("originalIndexes");
        for(int i=0;i<indexes.length();i++){
            JSONObject row=indexes.getJSONObject(i),origin=tasks.task(row.getString("taskId")),original=origin.getJSONObject("request");
            if(!row.getString("requestDigest").equals(pin(original)))throw new SecurityException("Original independently indexed source changed.");
            sources.put(new JSONObject().put("sourceRoot","reviewed-repository:"+row.getString("snapshotDigest"))
                .put("snapshot",ControlRepositoryAcquisition.hydrate(tasks,store,original)));
        }
        boolean whole="whole-original-goal".equals(scope.opt("constructionMode"));String source="owner-objective:"+scope.getString("reviewDigest");
        JSONObject nativeRequest=new JSONObject().put("operation",whole?ControlWholeProjectGoal.NATIVE:ControlSourceSystemInvention.NATIVE)
            .put("objective",scope.getString("originalObjective")).put("sourceRoot",source).put("reviewedSourceRepositories",sources);
        if(scope.has("executedProcedurePins"))nativeRequest.put("reviewedExecutedSourceProcedures",executedSources(tasks,store,scope));
        if(whole&&!scope.has("executedProcedurePins")&&sources.length()==1){JSONObject selected=sources.getJSONObject(0);nativeRequest.put("sourceRoot",selected.getString("sourceRoot")).put("snapshot",selected.getJSONObject("snapshot")).put("reviewedSourceRepositories",new JSONArray());}
        return nativeRequest;
    }
    static JSONObject quantum(ControlCognitiveTasks tasks,ControlCognitiveStore store,JSONObject request,ControlNativeCognition.Kernel call)throws Exception{
        if(!OP.equals(request.opt("operation"))||!AUTH.equals(request.opt("hostIndexedSystemInventionAuthority")))throw new SecurityException("Exact owner-reviewed original source invention required.");
        JSONObject scope=request.getJSONObject("reviewedIndexedSystemInvention"),current=admit(tasks,store,scope);
        JSONObject stable=new JSONObject(request.toString());for(String key:new String[]{"requestId","grant","memoryBytes","checkpoint"})stable.remove(key);
        if(!pin(stable).equals(pin(current)))throw new SecurityException("Exact original Work request changed.");
        JSONArray sources=new JSONArray(),indexes=scope.getJSONArray("originalIndexes");
        for(int i=0;i<indexes.length();i++){
            JSONObject row=indexes.getJSONObject(i),task=tasks.task(row.getString("taskId")),original=task.getJSONObject("request");
            if(!row.getString("requestDigest").equals(pin(original)))throw new SecurityException("Original index input changed.");
            JSONObject snapshot=ControlRepositoryAcquisition.hydrate(tasks,store,original);
            sources.put(new JSONObject().put("sourceRoot","reviewed-repository:"+row.getString("snapshotDigest")).put("snapshot",snapshot));
        }
        String source="owner-objective:"+scope.getString("reviewDigest");
        boolean whole="whole-original-goal".equals(scope.opt("constructionMode"));JSONObject nativeRequest=new JSONObject().put("operation",whole?ControlWholeProjectGoal.NATIVE:ControlSourceSystemInvention.NATIVE).put("objective",scope.getString("originalObjective"))
            .put("sourceRoot",source).put("reviewedSourceRepositories",sources).put("grant",ControlSourceSystemInvention.admittedBudget(scope,request));
        // A single selected original repository may be revised, not simply
        // treated as a library of callable examples. Multiple independent
        // repositories remain separate until the owner selects a target.
        if(scope.has("executedProcedurePins"))nativeRequest.put("reviewedExecutedSourceProcedures",executedSources(tasks,store,scope));
        if(whole&&!scope.has("executedProcedurePins")&&sources.length()==1){JSONObject selected=sources.getJSONObject(0);source=selected.getString("sourceRoot");nativeRequest.put("sourceRoot",source).put("snapshot",selected.getJSONObject("snapshot")).put("reviewedSourceRepositories",new JSONArray());}
        if(whole&&request.has("checkpoint"))nativeRequest.put("checkpoint",request.getJSONObject("checkpoint"));
        JSONObject result=call.call(nativeRequest);JSONObject after=admit(tasks,store,scope);
        if(whole){if(!pin(current).equals(pin(after)))throw new SecurityException("Original whole project source changed.");return ControlWholeProjectGoal.finalizeResult(result,source,scope.getString("originalObjective")).put("sourceSelectedFromExistingRepositoryWork",true);}
        if(!pin(current).equals(pin(after))||!"asterion.control.invented-source-system/1".equals(result.opt("schema"))
            ||!source.equals(result.opt("sourceRoot"))||!scope.getString("originalObjective").equals(result.opt("originalObjective"))
            ||!Boolean.FALSE.equals(result.opt("productionActivationAuthorized"))||!Boolean.FALSE.equals(result.opt("publicationAuthorized"))
            ||!Boolean.FALSE.equals(result.opt("externalEffectsAuthorized"))||!Boolean.FALSE.equals(result.opt("actualTargetPackageCompilationEstablished")))
            throw new SecurityException("Exact original source invention receipt changed.");
        ControlSourceSystemInvention.validateFiles(result);
        return result.put("exactReviewedOriginalSourcesStillLive",true).put("sourceSelectedFromExistingRepositoryWork",true)
            .put("complete",true).put("objectiveComplete",false);
    }
}
