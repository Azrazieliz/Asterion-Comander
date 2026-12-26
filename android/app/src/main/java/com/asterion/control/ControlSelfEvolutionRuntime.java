package com.asterion.control;

import org.json.JSONArray;
import org.json.JSONObject;
import org.json.JSONTokener;
import java.nio.charset.StandardCharsets;
import java.util.Set;
import java.util.TreeSet;

/** A durable live native interpreted subsystem, not an installed APK or a
 * replacement Rust kernel. The source-qualified evolution changes the actual
 * running capability's program and typed state atomically; each invocation
 * uses the active version, original evidence and current state. */
final class ControlSelfEvolutionRuntime {
    static final String OP="cognition.integration.self_evolution_runtime.work",NATIVE="cognition.engineering.self.evolution_bundle.runtime_transition",
        AUTH="asterion.control.owner-reviewed-evolving-capability-runtime/1",PREDICATE="native_interconnected_evolving_capability_head";
    private static String pin(JSONObject value)throws Exception{return ControlCognitiveTasks.requestSha256(value);}
    private static JSONObject copy(JSONObject value)throws Exception{return new JSONObject(value.toString());}
    private static boolean validId(String s){return s!=null&&s.matches("[A-Za-z0-9._:-]{1,128}");}
    private static JSONObject rows(ControlCognitiveStore store,String project,String component)throws Exception{
        JSONObject all=store.scopedHostPropertyRecords(project,PREDICATE),out=new JSONObject();for(var it=all.keys();it.hasNext();){String id=it.next();JSONObject row=all.getJSONObject(id);
            if(!component.equals(row.optString("subject")))continue;
            if(!AUTH.equals(row.opt("native_origin"))||!AUTH.equals(row.getJSONObject("value").opt("schema")))throw new SecurityException("Unexpected evolving capability record.");out.put(id,row);
        }return out;
    }
    private static JSONObject head(JSONObject rows)throws Exception{JSONObject selected=null;for(var it=rows.keys();it.hasNext();){JSONObject row=rows.getJSONObject(it.next());if(row.optBoolean("active",true)){if(selected!=null)throw new SecurityException("Ambiguous live capability head.");selected=row;}}return selected;}
    private static JSONObject replay(JSONObject rows,String task)throws Exception{JSONObject selected=null;for(var it=rows.keys();it.hasNext();){JSONObject row=rows.getJSONObject(it.next());if(task.equals(row.getJSONObject("value").opt("lastTaskId"))){if(selected!=null)throw new SecurityException("Duplicated runtime transition receipt.");selected=row;}}return selected;}
    private static void collect(TreeSet<String> out,JSONArray values)throws Exception{for(int i=0;values!=null&&i<values.length();i++)out.add(values.getString(i));}
    private static JSONObject liveBinding(ControlCognitiveTasks tasks,ControlCognitiveStore store,JSONObject state)throws Exception{
        JSONObject b=ControlSelfEvolutionBundle.runtimeBinding(tasks,store,state.getString("qualifiedWorkId"),state.getString("qualifiedResultDigest"));
        if(!state.getString("qualifiedBundleDigest").equals(b.opt("qualifiedBundleDigest"))||!state.getString("project").equals(b.opt("project")))throw new SecurityException("Live capability source changed.");return b;
    }
    static JSONObject activationChoices(ControlCognitiveTasks tasks,ControlCognitiveStore store,String qualifiedWorkId,String resultDigest)throws Exception{
        JSONObject binding=ControlSelfEvolutionBundle.runtimeBinding(tasks,store,qualifiedWorkId,resultDigest);String project=binding.getString("project"),predecessor=binding.getJSONObject("qualifiedEvolutionBundle").getJSONObject("body").getString("predecessorProgramDigest");
        JSONObject all=store.scopedHostPropertyRecords(project,PREDICATE);JSONArray active=new JSONArray();for(var it=all.keys();it.hasNext();){JSONObject r=all.getJSONObject(it.next()),v=r.optJSONObject("value");if(r.optBoolean("active",true)&&v!=null&&predecessor.equals(v.opt("programDigest"))){liveBinding(tasks,store,v);active.put(new JSONObject().put("componentId",r.getString("subject")).put("stateDigest",v.getString("stateDigest")));}}
        return new JSONObject().put("project",project).put("suggestedComponentId","evolved-"+predecessor.substring(0,16)).put("activePredecessors",active).put("initialStateDocuments",ControlDocumentObjectiveWork.choices(store,project));
    }
    static JSONObject review(ControlCognitiveTasks tasks,ControlCognitiveStore store,JSONObject intent)throws Exception{
        String project=intent.getString("project"),component=intent.getString("componentId"),action=intent.getString("runtimeAction");
        if(project.isBlank()||!validId(component)||!Set.of("activate","invoke","rollback").contains(action))throw new SecurityException("Exact evolving capability and action required.");
        JSONObject normalized=new JSONObject().put("project",project).put("componentId",component).put("runtimeAction",action);
        JSONObject active=head(rows(store,project,component)),value=active==null?null:active.getJSONObject("value");JSONObject prior=value==null?null:liveBinding(tasks,store,value);
        JSONObject qualified,stateDocument=null;TreeSet<String> sources=new TreeSet<>(),work=new TreeSet<>();
        if(value!=null){collect(sources,value.getJSONArray("sourceDependencies"));collect(work,value.getJSONArray("hostEvidenceTaskDependencies"));}
        if("activate".equals(action)){
            String task=intent.getString("qualifiedWorkId"),digest=intent.getString("qualifiedResultDigest");qualified=ControlSelfEvolutionBundle.runtimeBinding(tasks,store,task,digest);
            normalized.put("qualifiedWorkId",task).put("qualifiedResultDigest",digest);JSONObject selected=intent.optJSONObject("initialStateDocument");
            String predecessor=qualified.getJSONObject("qualifiedEvolutionBundle").getJSONObject("body").getString("predecessorProgramDigest");
            if(value==null){if(selected==null)throw new SecurityException("Select exact original durable state for initial activation.");stateDocument=ControlDocumentObjectiveWork.scope(store,selected,project);normalized.put("initialStateDocument",stateDocument);sources.add(stateDocument.getString("sourceRoot"));}
            else if(selected!=null||!predecessor.equals(value.opt("programDigest")))throw new SecurityException("Evolution must start from actual currently active program and state.");
        }else{
            if(value==null||prior==null)throw new SecurityException("No current independently qualified evolving capability.");qualified=prior;
            if("invoke".equals(action))normalized.put("input",copy(intent.getJSONObject("input")));
            else if(value.optJSONObject("rollbackSnapshot")==null||!qualified.getJSONObject("qualifiedEvolutionBundle").getJSONObject("body").getString("successorProgramDigest").equals(value.opt("programDigest")))throw new SecurityException("No retained rollback snapshot for current successor.");
        }
        if(!project.equals(qualified.opt("project")))throw new SecurityException("Evolution project scope changed.");
        collect(sources,qualified.getJSONArray("sourceDependencies"));work.add(qualified.getString("taskId"));
        JSONObject budget=new JSONObject().put("memoryBytes",192L<<20).put("steps",12000000).put("primitiveWork",600000000);
        JSONObject scope=new JSONObject().put("schema",AUTH).put("intent",normalized).put("project",project).put("componentId",component).put("runtimeAction",action)
            .put("expectedHeadId",active==null?"":active.getString("id")).put("expectedHeadValuePin",value==null?"":pin(value))
            .put("qualifiedWorkId",qualified.getString("taskId")).put("qualifiedResultDigest",qualified.getString("resultDigest")).put("qualifiedBundleDigest",qualified.getString("qualifiedBundleDigest"))
            .put("expectedProgramDigest",value==null?qualified.getJSONObject("qualifiedEvolutionBundle").getJSONObject("body").getString("predecessorProgramDigest"):value.getString("programDigest"))
            .put("expectedStateDigest",value==null?JSONObject.NULL:value.getString("stateDigest")).put("initialStateDocument",stateDocument==null?JSONObject.NULL:stateDocument)
            .put("sourceDependencies",new JSONArray(sources)).put("hostEvidenceTaskDependencies",new JSONArray(work)).put("localBudget",budget)
            .put("productionKernelActivationAuthorized",false).put("externalEffectsAuthorized",false).put("publicationAuthorized",false);
        return scope.put("reviewDigest",pin(scope));
    }
    static JSONObject admit(ControlCognitiveTasks tasks,ControlCognitiveStore store,JSONObject scope)throws Exception{
        JSONObject fresh=review(tasks,store,scope.getJSONObject("intent"));if(!pin(fresh).equals(pin(scope)))throw new SecurityException("Live evolving capability review changed.");
        return new JSONObject().put("operation",OP).put("hostSelfEvolutionRuntimeAuthority",AUTH).put("reviewedSelfEvolutionRuntime",fresh).put("project",fresh.getString("project"))
            .put("sourceDependencies",fresh.getJSONArray("sourceDependencies")).put("hostEvidenceTaskDependencies",fresh.getJSONArray("hostEvidenceTaskDependencies"))
            .put("memory_bytes",Math.multiplyExact(fresh.getJSONObject("localBudget").getLong("memoryBytes"),4L));
    }
    private static Object originalState(ControlCognitiveStore store,JSONObject doc)throws Exception{
        if(!ControlDocumentObjectiveWork.current(store,doc))throw new SecurityException("Original runtime state source withdrawn.");
        JSONObject row=store.sourceSnapshot(doc.getString("sourceRoot"));String text=row.getString("text");if(!doc.getString("sourceSha256").equals(NexusLibraryProtocol.hash(text.getBytes(StandardCharsets.UTF_8)))||!doc.getString("sourceRevision").equals(row.optString("revision")))throw new SecurityException("Original state source changed.");
        JSONTokener tokener=new JSONTokener(text);Object value=tokener.nextValue();if(tokener.nextClean()!=0)throw new SecurityException("Original state source must contain one exact JSON value.");return value;
    }
    static JSONObject quantum(ControlCognitiveTasks tasks,ControlCognitiveStore store,JSONObject request,ControlCognitiveTasks.Execution execution,ControlNativeCognition.Kernel call)throws Exception{
        String workId=execution.taskId();execution.checkCancelled();
        if(!OP.equals(request.opt("operation"))||!AUTH.equals(request.opt("hostSelfEvolutionRuntimeAuthority")))throw new SecurityException("Reviewed evolving runtime action required.");
        JSONObject scope=request.getJSONObject("reviewedSelfEvolutionRuntime"),rows=rows(store,scope.getString("project"),scope.getString("componentId")),previous=replay(rows,workId);
        if(previous!=null){JSONObject saved=previous.getJSONObject("value");if(!scope.getString("reviewDigest").equals(saved.opt("reviewDigest")))throw new SecurityException("Prior transition replay identity changed.");liveBinding(tasks,store,saved);return copy(saved.getJSONObject("transitionReceipt")).put("durableTransitionReplayed",true).put("currentlyActive",previous.optBoolean("active",true));}
        JSONObject admitted=admit(tasks,store,scope),stable=copy(request);for(String key:new String[]{"requestId","grant","memoryBytes"})stable.remove(key);
        if(!pin(admitted).equals(pin(stable)))throw new SecurityException("Evolving runtime admission changed.");
        JSONObject active=head(rows),state=active==null?null:active.getJSONObject("value"),qualified=ControlSelfEvolutionBundle.runtimeBinding(tasks,store,scope.getString("qualifiedWorkId"),scope.getString("qualifiedResultDigest"));
        Object current=state==null?originalState(store,scope.getJSONObject("initialStateDocument")):state.get("state");String action=scope.getString("runtimeAction");
        JSONObject q=new JSONObject().put("operation",NATIVE).put("runtimeAction",action).put("qualifiedEvolutionBundle",qualified.getJSONObject("qualifiedEvolutionBundle"))
            .put("expectedProgramDigest",scope.getString("expectedProgramDigest")).put("expectedStateDigest",scope.get("expectedStateDigest")).put("currentState",current)
            .put("grant",ControlSourceSystemInvention.admittedBudget(scope,request));
        if("invoke".equals(action))q.put("input",scope.getJSONObject("intent").getJSONObject("input"));if("rollback".equals(action))q.put("rollbackSnapshot",state.getJSONObject("rollbackSnapshot"));
        JSONObject r=call.call(q);execution.checkCancelled();admit(tasks,store,scope);JSONObject body=qualified.getJSONObject("qualifiedEvolutionBundle").getJSONObject("body");
        String expected="activate".equals(action)?body.getString("successorProgramDigest"):"rollback".equals(action)?body.getString("predecessorProgramDigest"):scope.getString("expectedProgramDigest");
        if(!"asterion.control.native-evolving-capability-transition/1".equals(r.opt("schema"))||!action.equals(r.opt("runtimeAction"))||!qualified.getString("qualifiedBundleDigest").equals(r.opt("qualifiedBundleDigest"))||!scope.getString("expectedProgramDigest").equals(r.opt("priorProgramDigest"))||!scope.isNull("expectedStateDigest")&&!scope.getString("expectedStateDigest").equals(r.opt("priorStateDigest"))||!expected.equals(r.opt("programDigest"))||!NexusLibraryProtocol.sha(r.optString("nextStateDigest"))||!r.has("nextState")||!Boolean.FALSE.equals(r.opt("externalEffectsAuthorized"))||!Boolean.FALSE.equals(r.opt("publicationAuthorized"))||!Boolean.FALSE.equals(r.opt("productionKernelActivated")))throw new SecurityException("Native evolving capability transition changed.");
        JSONObject rollback="activate".equals(action)?r.getJSONObject("activationRollbackSnapshot"):"rollback".equals(action)?null:state.optJSONObject("rollbackSnapshot");
        String id="native-evolving-capability:"+pin(new JSONObject().put("task",workId).put("scope",scope.getString("reviewDigest")).put("state",r.getString("nextStateDigest")));
        JSONObject receipt=copy(r);receipt.remove("nextState");receipt.remove("activationRollbackSnapshot");receipt.put("durableRuntimeRecordId",id).put("durableRuntimeStateCommitted",true).put("currentlyActive",true).put("runtimeComponentId",scope.getString("componentId")).put("runtimeProject",scope.getString("project"));
        JSONObject retained=new JSONObject().put("schema",AUTH).put("project",scope.getString("project")).put("componentId",scope.getString("componentId")).put("lastTaskId",workId).put("reviewDigest",scope.getString("reviewDigest"))
            .put("qualifiedWorkId",scope.getString("qualifiedWorkId")).put("qualifiedResultDigest",scope.getString("qualifiedResultDigest")).put("qualifiedBundleDigest",scope.getString("qualifiedBundleDigest"))
            .put("programDigest",r.getString("programDigest")).put("stateDigest",r.getString("nextStateDigest")).put("state",r.get("nextState")).put("rollbackSnapshot",rollback==null?JSONObject.NULL:rollback)
            .put("sourceDependencies",scope.getJSONArray("sourceDependencies")).put("hostEvidenceTaskDependencies",scope.getJSONArray("hostEvidenceTaskDependencies")).put("transitionReceipt",receipt);
        JSONArray chain=new JSONArray();if(active!=null)chain.put(active.getString("id"));JSONObject record=new JSONObject().put("id",id).put("project",scope.getString("project")).put("subject",scope.getString("componentId")).put("predicate",PREDICATE).put("native_origin",AUTH).put("value",retained).put("epistemic","inference").put("source_ids",scope.getJSONArray("sourceDependencies")).put("supersedes",chain);
        execution.checkCancelled();store.apply("native.context.publish",new JSONObject().put("context",record),"project:"+scope.getString("project"));return receipt;
    }
}
