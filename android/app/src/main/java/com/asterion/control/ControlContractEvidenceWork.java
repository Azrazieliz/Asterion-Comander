package com.asterion.control;

import android.content.Context;
import org.json.*;
import java.util.LinkedHashSet;
import java.util.Set;

/** Compose owner-selected settled connector evidence into editable local
 * documents. Work stores only exact result pins and view selections, never
 * another copy of the complete original response bodies in its request. */
final class ControlContractEvidenceWork {
    static final String OP="cognition.integration.original_contract_evidence.work";
    static final String AUTH="asterion.control.owner-selected-original-service-evidence/1";
    static final String NATIVE="cognition.integration.original_contract_evidence.prepare";
    private ControlContractEvidenceWork(){}
    private static String pin(JSONObject x)throws Exception{return ControlCognitiveTasks.requestSha256(x);}
    private static final String SCHEMA="asterion.control.selected-original-service-report-scope/1";

    /** Offer metadata for settled originals in the explicitly selected project.
     * The selected records are reconstructed only when preparing the document. */
    static JSONArray choices(ControlCognitiveTasks ts,String project,String primaryId,String primaryPin)throws Exception{
        JSONObject primary=ts.task(primaryId);
        if(!available(primary,project)||!primaryPin.equals(pin(primary.getJSONObject("result"))))
            throw new SecurityException("The original service result is unavailable.");
        JSONArray out=new JSONArray().put(description(primary));
        JSONArray rows=ts.snapshot().getJSONArray("tasks");
        for(int i=0;i<rows.length()&&out.length()<64;i++){
            JSONObject row=rows.getJSONObject(i);
            if(!primaryId.equals(row.optString("id"))&&available(row,project))out.put(description(row));
        }
        return out;
    }
    private static boolean available(JSONObject t,String project){
        JSONObject r=t.optJSONObject("request"),v=t.optJSONObject("result");
        return r!=null&&v!=null&&project.equals(r.optString("project"))
            &&ControlContractWork.OP.equals(r.optString("operation"))
            &&ControlContractWork.AUTH.equals(r.optString("hostContractGetAuthority"))
            &&Set.of("completed","blocked").contains(t.optString("status"))
            &&!t.optBoolean("workerActive")&&!t.optBoolean("deletionPending")
            &&t.optString("requestedControl").isEmpty()
            &&"observed-original-service-result".equals(v.optString("state"))
            &&Boolean.FALSE.equals(v.opt("externalEffectsAuthorized"));
    }
    private static JSONObject description(JSONObject t)throws Exception{
        JSONObject r=t.getJSONObject("request");
        return new JSONObject().put("taskId",t.getString("id"))
            .put("resultPin",pin(t.getJSONObject("result")))
            .put("objective",r.getJSONObject("purpose").getString("objective"))
            .put("origin",r.getJSONObject("purpose").getString("reviewedOrigin"));
    }
    private record Selected(JSONObject nativeQuery,JSONArray sourceDependencies,JSONArray evidenceDependencies){}
    private static Selected select(Context app,ControlCognitiveTasks ts,ControlCognitiveStore st,String project,JSONArray refs,String objective,ControlNativeCognition.Kernel call)throws Exception{
        if(project.isBlank()||objective.isBlank()||objective.length()>1024||refs.length()==0||refs.length()>8)
            throw new SecurityException("Select 1–8 exact settled results and a local reporting objective.");
        LinkedHashSet<String> seen=new LinkedHashSet<>(),sources=new LinkedHashSet<>(),dependencies=new LinkedHashSet<>();
        JSONArray runs=new JSONArray();long extent=0;
        for(int i=0;i<refs.length();i++){
            JSONObject ref=refs.getJSONObject(i);
            String id=ref.getString("taskId"),resultPin=ref.getString("resultPin");
            if(!seen.add(id)||ref.length()!=2)throw new SecurityException("Choose distinct exact Work results.");
            JSONObject evidence=ControlContractWork.currentEvidence(app,ts,st,project,id,resultPin,call);
            sources.add(evidence.getString("sourceRoot"));
            JSONArray originals=evidence.getJSONArray("originalReadTasks");
            for(int j=0;j<originals.length();j++)dependencies.add(originals.getJSONObject(j).getString("taskId"));
            evidence.remove("sourceRoot");evidence.remove("originalReadTasks");
            extent+=evidence.toString().length();
            if(extent>6*1024*1024)throw new SecurityException("Choose a smaller original evidence set.");
            runs.put(evidence);
        }
        JSONObject query=new JSONObject().put("operation",NATIVE).put("objective",objective)
            .put("selectedRuns",runs).put("externalEffectsAuthorized",false).put("publicationAuthorized",false)
            .put("grant",new JSONObject().put("memoryBytes",128L<<20).put("work",100_000_000L));
        return new Selected(query,new JSONArray(sources),new JSONArray(dependencies));
    }
    static JSONObject prepare(Context app,ControlCognitiveTasks ts,ControlCognitiveStore st,String project,JSONArray refs,String objective,ControlNativeCognition.Kernel call)throws Exception{
        Selected selected=select(app,ts,st,project,refs,objective,call);
        JSONObject reviewed=call.call(selected.nativeQuery);
        if(!"review-original-service-report".equals(reviewed.optString("state"))||
            !Boolean.TRUE.equals(reviewed.opt("originalObservationsReplayed"))||
            !Boolean.FALSE.equals(reviewed.opt("newNetworkReadExecuted"))||
            !Boolean.FALSE.equals(reviewed.opt("externalEffectsAuthorized"))||
            !Boolean.FALSE.equals(reviewed.opt("publicationAuthorized")))
            throw new SecurityException("The original evidence report preview is unavailable.");
        return new JSONObject().put("schema",SCHEMA).put("project",project)
            .put("selectedResults",refs).put("objective",objective)
            .put("scopeDigest",reviewed.getString("scopeDigest")).put("views",reviewed.getJSONObject("scope").getJSONArray("views"))
            .put("sourceDependencies",selected.sourceDependencies).put("hostEvidenceTaskDependencies",selected.evidenceDependencies)
            .put("externalEffectsAuthorized",false).put("publicationAuthorized",false);
    }
    static JSONObject admit(Context app,ControlCognitiveTasks ts,ControlCognitiveStore st,JSONObject scope,JSONArray views,ControlNativeCognition.Kernel call)throws Exception{
        JSONObject current=prepare(app,ts,st,scope.getString("project"),scope.getJSONArray("selectedResults"),scope.getString("objective"),call);
        if(!SCHEMA.equals(scope.opt("schema"))||!pin(current).equals(pin(scope))||views.length()==0)
            throw new SecurityException("The exact selected report scope has changed.");
        LinkedHashSet<String> offered=new LinkedHashSet<>(),used=new LinkedHashSet<>();
        JSONArray choices=current.getJSONArray("views");
        for(int i=0;i<choices.length();i++)offered.add(choices.getJSONObject(i).getString("viewDigest"));
        for(int i=0;i<views.length();i++){String v=views.getString(i);if(!offered.contains(v)||!used.add(v))throw new SecurityException("Choose distinct exact report fields.");}
        return new JSONObject().put("operation",OP).put("hostContractEvidenceAuthority",AUTH)
            .put("project",scope.getString("project")).put("reviewedReportScope",scope).put("selectedViewDigests",views)
            .put("sourceDependencies",scope.getJSONArray("sourceDependencies"))
            .put("hostEvidenceTaskDependencies",scope.getJSONArray("hostEvidenceTaskDependencies"))
            .put("grant",new JSONObject().put("memoryBytes",128L<<20).put("work",100_000_000L));
    }
    static JSONObject quantum(Context app,ControlCognitiveTasks ts,ControlCognitiveStore st,JSONObject req,ControlNativeCognition.Kernel call)throws Exception{
        if(!OP.equals(req.optString("operation"))||!AUTH.equals(req.optString("hostContractEvidenceAuthority")))
            throw new SecurityException("An exact settled evidence selection is required.");
        JSONObject scope=req.getJSONObject("reviewedReportScope");JSONArray views=req.getJSONArray("selectedViewDigests");
        if(!SCHEMA.equals(scope.opt("schema"))||!scope.getString("project").equals(req.optString("project")))
            throw new SecurityException("The selected report scope changed.");
        Selected selected=select(app,ts,st,scope.getString("project"),scope.getJSONArray("selectedResults"),scope.getString("objective"),call);
        if(!selected.sourceDependencies.toString().equals(req.getJSONArray("sourceDependencies").toString())
            ||!selected.evidenceDependencies.toString().equals(req.getJSONArray("hostEvidenceTaskDependencies").toString()))
            throw new SecurityException("The original evidence dependencies changed.");
        String captured=pin(selected.nativeQuery);
        JSONObject admittedGrant=req.getJSONObject("grant");
        JSONObject bounded=new JSONObject().put("memoryBytes",Math.min(128L<<20,admittedGrant.getLong("memoryBytes")))
            .put("work",Math.min(100_000_000L,admittedGrant.optLong("work",100_000_000L)));
        JSONObject result=call.call(new JSONObject(selected.nativeQuery.toString()).put("scopeDigest",scope.getString("scopeDigest"))
            .put("selectedViewDigests",views).put("grant",bounded));
        // Reconfirm the exact Work and source origin after native execution
        // without repeating native analysis or constructing the document again.
        Selected after=select(app,ts,st,scope.getString("project"),scope.getJSONArray("selectedResults"),scope.getString("objective"),call);
        if(!captured.equals(pin(after.nativeQuery)))throw new SecurityException("Original evidence changed during document creation.");
        if(!"asterion.control.source-evidence-document/1".equals(result.optString("schema"))||
            !"native-document-created".equals(result.optString("state"))||
            !scope.getString("scopeDigest").equals(result.optString("scopeDigest"))||
            !Boolean.TRUE.equals(result.opt("editableDocumentTextReadbackVerified"))||
            !Boolean.TRUE.equals(result.opt("originalObservationsReplayed"))||
            !Boolean.FALSE.equals(result.opt("newNetworkReadExecuted"))||
            !Boolean.FALSE.equals(result.opt("externalEffectsAuthorized"))||
            !Boolean.FALSE.equals(result.opt("publicationAuthorized")))
            throw new SecurityException("The actual editable evidence artifact did not reconcile.");
        return result.put("complete",true).put("objectiveComplete",true);
    }
}
