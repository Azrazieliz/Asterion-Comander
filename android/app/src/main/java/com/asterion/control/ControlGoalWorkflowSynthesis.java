package com.asterion.control;

import android.content.Context;
import org.json.*;
import java.util.LinkedHashSet;
import java.nio.charset.StandardCharsets;

/** Review-only composition of current retained native capabilities and
 * explicitly selected original source records. Compilation is pure, and
 * carries no authority to run an external connector or later reuse a source. */
final class ControlGoalWorkflowSynthesis {
    static final String NATIVE="cognition.integration.hybrid_workflow.discover_objective";
    private ControlGoalWorkflowSynthesis(){}
    private static String pin(JSONObject x)throws Exception{return ControlCognitiveTasks.requestSha256(x);}
    private static String sha(String x)throws Exception{return NexusLibraryProtocol.hash(x.getBytes(StandardCharsets.UTF_8));}
    private record Selected(JSONArray observations,JSONArray scopes,JSONArray sourceDependencies,JSONArray evidenceDependencies){}
    private static void source(JSONArray observations,JSONArray scopes,String id,String kind,String scope,String name,String text,JSONArray pointers)throws Exception{
        scopes.put(new JSONObject().put("sourceId",id).put("sourceKind",kind).put("scopeDigest",scope)
            .put("name",name).put("description","Original selected source; availability of a typed reading must be established.")
            .put("ownerSelected",true).put("externalEffectsAuthorized",false));
        if(text==null||text.length()>512*1024)return;
        try{new JSONObject(text);}catch(JSONException notStructured){return;}
        JSONObject row=new JSONObject().put("sourceId",id).put("sourceKind",kind).put("sourceScopeDigest",scope)
            .put("sourceSha256",sha(text)).put("sourceJson",text).put("originalSourceSelected",true).put("externalEffectsAuthorized",false);
        if(pointers!=null)row.put("selectedPointers",pointers);
        observations.put(row);
    }
    private static Selected select(Context app,ControlCognitiveTasks ts,ControlCognitiveStore store,String project,String conversation,JSONArray refs,
                                   ControlNativeCognition.Kernel call,boolean replayContracts)throws Exception{
        if(refs.length()>16)throw new SecurityException("Select at most 16 exact original sources.");
        JSONArray observations=new JSONArray(),scopes=new JSONArray();
        LinkedHashSet<String> roots=new LinkedHashSet<>(),work=new LinkedHashSet<>(),seen=new LinkedHashSet<>();
        long extent=0;
        for(int i=0;i<refs.length();i++){
            JSONObject ref=refs.getJSONObject(i);
            String kind=ref.getString("kind");
            if("document".equals(kind)){
                JSONObject scope=ControlDocumentObjectiveWork.scope(store,ref.getJSONObject("source"),project);
                String id=scope.getString("sourceRoot");
                if(!seen.add(id))throw new SecurityException("Duplicate original source selection.");
                String text=store.sourceSnapshot(id).getString("text");
                if(!scope.getString("sourceSha256").equals(sha(text)))throw new SecurityException("Original source document changed.");
                source(observations,scopes,id,"reviewed-original-document",pin(scope),scope.getString("alias"),text,null);
                roots.add(id);extent+=text.length();
            }else if("contract".equals(kind)){
                String id=ref.getString("taskId"),resultPin=ref.getString("resultPin");
                if(!seen.add(id))throw new SecurityException("Duplicate original connector result.");
                JSONObject selected=ControlContractWork.currentEvidence(app,ts,store,project,id,resultPin,call);
                JSONObject original=selected.getJSONObject("contractQuery"),expected=selected.getJSONObject("expectedNativeResult");
                if(replayContracts&&!pin(call.call(original)).equals(pin(expected)))
                    throw new SecurityException("The selected connector result no longer reconstructs.");
                JSONObject definition=expected.getJSONObject("sourceBoundReadDefinition");
                JSONArray reads=original.getJSONArray("observations");
                JSONObject output=definition.getJSONObject("output");
                java.util.TreeMap<Integer,JSONArray> pointers=new java.util.TreeMap<>();
                if("observed-field-bundle".equals(output.optString("kind"))){
                    JSONArray fields=output.getJSONArray("fields");
                    for(int j=0;j<fields.length();j++){JSONObject f=fields.getJSONObject(j);pointers.computeIfAbsent(f.getInt("step"),n->new JSONArray()).put(f.getString("pointer"));}
                }else pointers.put(reads.length()-1,new JSONArray().put(output.getString("pointer")));
                for(var entry:pointers.entrySet()){
                    JSONObject receipt=reads.getJSONObject(entry.getKey()).getJSONObject("observation");
                    JSONObject payload=new JSONObject(receipt.getString("payloadJson"));
                    String text=payload.getString("responseText");
                    if(!payload.getString("responseSha256").equals(sha(text)))throw new SecurityException("Original connector response bytes changed.");
                    String bound=pin(new JSONObject().put("taskId",id).put("resultPin",resultPin)
                        .put("receipt",receipt.getString("payloadSha256")).put("pointers",entry.getValue()));
                    source(observations,scopes,"contract:"+id+":"+entry.getKey(),"reviewed-connector-observation",bound,
                        definition.getJSONArray("steps").getJSONObject(entry.getKey()).getString("operationId"),text,entry.getValue());
                    extent+=text.length();
                }
                roots.add(selected.getString("sourceRoot"));JSONArray lineage=selected.getJSONArray("originalReadTasks");
                for(int j=0;j<lineage.length();j++)work.add(lineage.getJSONObject(j).getString("taskId"));
            }else if("repository-work".equals(kind)){
                String id=ref.getString("taskId"),resultPin=ref.getString("resultPin");
                if(!seen.add(id))throw new SecurityException("Duplicate selected repository evidence.");
                ControlWorkEvidence.Admission admission=ControlWorkEvidence.open(ts,store,project,conversation,id,resultPin);
                ControlWorkEvidence.Lease lease=admission.lease();
                if(!lease.current()||!ControlRepositoryAcquisition.retained(lease.request()))
                    throw new SecurityException("Exact retained repository Work evidence required.");
                JSONObject body=admission.evidence();
                String text=body.getString("text");
                if(!body.getString("sourceSha256").equals(sha(text)))throw new SecurityException("Original repository evidence projection changed.");
                source(observations,scopes,body.getString("sourceRoot"),"reviewed-repository-observation",pin(new JSONObject().put("taskId",id).put("resultPin",resultPin)),
                    ts.task(id).optString("objective","Selected repository observation"),text,null);
                work.add(id);extent+=text.length();
            }else throw new SecurityException("Unknown source selection. Use current original document, connector result or retained repository evidence.");
            if(extent>3*1024*1024)throw new SecurityException("Choose a smaller original evidence set.");
        }
        return new Selected(observations,scopes,new JSONArray(roots),new JSONArray(work));
    }
    static JSONObject discover(Context app,ControlCognitiveTasks ts,ControlCognitiveStore store,ControlNativeCognition cognition,
                               String project,String conversation,String objective,JSONArray selectedSources,JSONObject priorDraft,
                               String reviewedDraftDigest,boolean originalConstraintsReviewed,ControlNativeCognition.Kernel call)throws Exception{
        if(project.isBlank()||conversation.isBlank()||objective.isBlank()||objective.length()>4096)
            throw new SecurityException("Original objective and exact project conversation required.");
        JSONObject context=cognition.reviewedContext(project,conversation);
        JSONObject discourse=context==null?null:context.optJSONObject("discourse");
        JSONObject skills=discourse==null?null:discourse.optJSONObject("nativeComputationSkillCatalog");
        if(skills==null)skills=new JSONObject();
        JSONObject catalog=ControlIntegrationServices.contextCatalog(app,"build hybrid workflow to "+objective,call);
        Selected selected=select(app,ts,store,project,conversation,selectedSources,call,true);
        JSONObject q=new JSONObject().put("operation",NATIVE).put("objective",objective).put("skills",skills)
            .put("sourceObservations",selected.observations).put("sourceScopes",selected.scopes)
            .put("grant",new JSONObject().put("memoryBytes",128L<<20).put("work",100_000_000L));
        if(catalog!=null)q.put("catalog",catalog);
        if(priorDraft!=null)q.put("priorDraft",priorDraft);
        if(reviewedDraftDigest!=null&&!reviewedDraftDigest.isBlank()){
            if(!reviewedDraftDigest.matches("[0-9a-f]{64}"))throw new SecurityException("Exact source-derived draft review required.");
            q.put("reviewedDraftDigest",reviewedDraftDigest).put("originalObjectiveConstraintsReviewed",originalConstraintsReviewed);
        }
        JSONObject result=call.call(q);
        Selected current=select(app,ts,store,project,conversation,selectedSources,call,false);
        JSONObject newContext=cognition.reviewedContext(project,conversation);
        JSONObject now=newContext==null?null:newContext.optJSONObject("discourse");
        JSONObject currentSkills=now==null?null:now.optJSONObject("nativeComputationSkillCatalog");
        if(currentSkills==null)currentSkills=new JSONObject();
        if(!pin(skills).equals(pin(currentSkills))||!selected.observations.toString().equals(current.observations.toString())
            ||!selected.scopes.toString().equals(current.scopes.toString())||!Boolean.FALSE.equals(result.opt("externalEffectsAuthorized")))
            throw new SecurityException("Current source or capability identity changed during planning.");
        return result.put("sourceDependencies",selected.sourceDependencies).put("hostEvidenceTaskDependencies",selected.evidenceDependencies)
            .put("hostSelectedOriginalSourcesRevalidated",true).put("executionAuthorized",false);
    }
}
