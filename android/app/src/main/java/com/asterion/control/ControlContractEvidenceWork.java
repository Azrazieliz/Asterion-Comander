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
    private record SkillOrigin(JSONObject capsule,JSONObject reference,JSONArray sourceDependencies,JSONArray evidenceDependencies){}
    private static SkillOrigin currentSkill(Context app,ControlCognitiveTasks ts,ControlCognitiveStore st,String project,String id,String resultPin,ControlNativeCognition.Kernel call,int depth)throws Exception{
        return currentSkill(app,ts,st,project,id,resultPin,call,new LinkedHashSet<>());
    }
    private static SkillOrigin currentSkill(Context app,ControlCognitiveTasks ts,ControlCognitiveStore st,String project,String id,String resultPin,ControlNativeCognition.Kernel call,Set<String> active)throws Exception{
        if(!active.add(id))throw new SecurityException("The selected source-work lineage contains a cycle.");
        JSONObject t=ts.task(id),r=t.getJSONObject("request"),v=t.getJSONObject("result");
        if(!project.equals(r.optString("project"))||!OP.equals(r.optString("operation"))||!AUTH.equals(r.optString("hostContractEvidenceAuthority"))
            ||!Set.of("completed","blocked").contains(t.optString("status"))||t.optBoolean("workerActive")||t.optBoolean("deletionPending")
            ||!t.optString("requestedControl").isEmpty()||!resultPin.equals(pin(v))
            ||!"asterion.control.source-evidence-document/1".equals(v.optString("schema"))||!"native-document-created".equals(v.optString("state"))
            ||!Boolean.TRUE.equals(v.opt("editableDocumentTextReadbackVerified"))||!Boolean.TRUE.equals(v.opt("originalObservationsReplayed"))
            ||!Boolean.FALSE.equals(v.opt("externalEffectsAuthorized"))||!Boolean.FALSE.equals(v.opt("publicationAuthorized")))
            throw new SecurityException("The selected verified source-work report is unavailable.");
        JSONObject scope=r.getJSONObject("reviewedReportScope");
        Selected original=select(app,ts,st,project,scope.getJSONArray("selectedResults"),scope.getString("objective"),call);
        JSONObject nativeQuery=original.nativeQuery.put("scopeDigest",scope.getString("scopeDigest")).put("replayAcquiredSkillOnly",true);JSONObject storedSkill=v.optJSONObject("sourceWorkSkill");if(storedSkill!=null&&!storedSkill.getJSONObject("body").has("portableExecutionGraph"))nativeQuery.put("legacySourceWorkSkillReplay",true);
        LinkedHashSet<String> roots=strings(original.sourceDependencies),deps=strings(original.evidenceDependencies);
        JSONObject prior=scope.optJSONObject("skillOrigin");
        if(prior!=null){
            SkillOrigin origin=currentSkill(app,ts,st,project,prior.getString("taskId"),prior.getString("resultPin"),call,active);
            if(!pin(origin.reference).equals(pin(prior)))throw new SecurityException("The original acquired skill changed.");
            nativeQuery.put("sourceSkill",origin.capsule).put("selectedSkillBindings",r.getJSONArray("selectedViewDigests"));
            roots.addAll(strings(origin.sourceDependencies));deps.addAll(strings(origin.evidenceDependencies));
        }else nativeQuery.put("selectedViewDigests",r.getJSONArray("selectedViewDigests"));
        if(!new JSONArray(roots).toString().equals(r.getJSONArray("sourceDependencies").toString())
            ||!new JSONArray(deps).toString().equals(r.getJSONArray("hostEvidenceTaskDependencies").toString()))
            throw new SecurityException("The original acquired source-work evidence dependencies changed.");
        JSONObject replay=call.call(nativeQuery);
        if(!"reconstructed-source-work-skill".equals(replay.optString("state"))
            ||!Boolean.TRUE.equals(replay.opt("originalObservationsReplayed"))||!Boolean.FALSE.equals(replay.opt("externalEffectsAuthorized"))
            ||!pin(replay.getJSONObject("knowledge")).equals(pin(v.getJSONObject("knowledge"))))
            throw new SecurityException("The verified source-work objective and original evidence did not reconstruct.");
        JSONObject capsule=replay.getJSONObject("sourceWorkSkill");
        if(v.has("sourceWorkSkill")&&!pin(capsule).equals(pin(v.getJSONObject("sourceWorkSkill"))))
            throw new SecurityException("The acquired source-work skill identity changed.");
        deps.add(id);
        JSONObject reference=new JSONObject().put("taskId",id).put("resultPin",resultPin).put("skillDigest",capsule.getString("digest"));
        return new SkillOrigin(capsule,reference,new JSONArray(roots),new JSONArray(deps));
    }
    static JSONObject reviewedPortableProcedure(Context app,ControlCognitiveTasks ts,ControlCognitiveStore store,String project,String id,String resultPin,ControlNativeCognition.Kernel call)throws Exception{
        SkillOrigin original=currentSkill(app,ts,store,project,id,resultPin,call,0);JSONObject body=original.capsule.getJSONObject("body"),graph=body.optJSONObject("portableExecutionGraph");if(graph==null)return null;
        return new JSONObject().put("schema","asterion.control.reviewed-source-work-procedure/1").put("origin",original.reference).put("portableExecutionGraph",graph).put("actualCurrentOriginalWorkReplayed",true).put("currentSourceDependencies",original.sourceDependencies).put("actualOwnerSelectedFreshRoleBindingRequired",true).put("automaticActivationAuthorized",false).put("externalEffectsAuthorized",false);
    }
    private static LinkedHashSet<String> strings(JSONArray rows)throws JSONException{
        LinkedHashSet<String> result=new LinkedHashSet<>();for(int i=0;i<rows.length();i++)result.add(rows.getString(i));return result;
    }
    private record Transfer(Selected fresh,SkillOrigin origin,JSONArray sources,JSONArray dependencies){}
    private static Transfer transfer(Context app,ControlCognitiveTasks ts,ControlCognitiveStore st,String project,String originId,String originPin,JSONArray refs,String destinationObjective,ControlNativeCognition.Kernel call)throws Exception{
        SkillOrigin origin=currentSkill(app,ts,st,project,originId,originPin,call,0);
        String objective=destinationObjective==null?origin.capsule.getJSONObject("body").getString("originalObjective"):destinationObjective;
        Selected fresh=select(app,ts,st,project,refs,objective,call);
        LinkedHashSet<String> oldDeps=strings(origin.evidenceDependencies),newDeps=strings(fresh.evidenceDependencies);
        for(String d:newDeps)if(oldDeps.contains(d))throw new SecurityException("Select genuinely fresh settled original reads, not historical Work from the acquired skill.");
        LinkedHashSet<String> roots=strings(fresh.sourceDependencies);roots.addAll(strings(origin.sourceDependencies));
        newDeps.addAll(oldDeps);
        return new Transfer(fresh,origin,new JSONArray(roots),new JSONArray(newDeps));
    }
    static JSONArray freshChoices(Context app,ControlCognitiveTasks ts,ControlCognitiveStore st,String project,String originId,String originPin,ControlNativeCognition.Kernel call)throws Exception{
        SkillOrigin origin=currentSkill(app,ts,st,project,originId,originPin,call,0);
        LinkedHashSet<String> historical=strings(origin.evidenceDependencies);
        JSONArray tasks=ts.snapshot().getJSONArray("tasks"),out=new JSONArray();
        for(int i=0;i<tasks.length()&&out.length()<64;i++){
            JSONObject row=tasks.getJSONObject(i);
            if(!available(row,project)||historical.contains(row.optString("id")))continue;
            JSONArray lineage=row.getJSONObject("request").optJSONArray("originalReadTasks");
            if(lineage==null)continue;
            boolean fresh=true;for(int j=0;j<lineage.length();j++)if(historical.contains(lineage.getJSONObject(j).getString("taskId"))){fresh=false;break;}
            if(fresh)out.put(description(row));
        }
        return out;
    }
    static JSONObject prepareTransfer(Context app,ControlCognitiveTasks ts,ControlCognitiveStore st,String project,String originId,String originPin,JSONArray refs,ControlNativeCognition.Kernel call)throws Exception{
        return prepareTransfer(app,ts,st,project,originId,originPin,refs,null,call);
    }
    static JSONObject prepareTransfer(Context app,ControlCognitiveTasks ts,ControlCognitiveStore st,String project,String originId,String originPin,JSONArray refs,String objective,ControlNativeCognition.Kernel call)throws Exception{
        Transfer t=transfer(app,ts,st,project,originId,originPin,refs,objective,call);
        JSONObject reviewed=call.call(t.fresh.nativeQuery.put("sourceSkill",t.origin.capsule));
        if(!"review-source-work-skill-bindings".equals(reviewed.optString("state"))
            ||!Boolean.TRUE.equals(reviewed.opt("originalObservationsReplayed"))||!Boolean.FALSE.equals(reviewed.opt("newNetworkReadExecuted"))
            ||!Boolean.FALSE.equals(reviewed.opt("externalEffectsAuthorized"))||!Boolean.FALSE.equals(reviewed.opt("publicationAuthorized")))
            throw new SecurityException("A fresh source-work role binding is unavailable.");
        return new JSONObject().put("schema",SCHEMA).put("project",project)
            .put("selectedResults",refs).put("objective",t.fresh.nativeQuery.getString("objective"))
            .put("skillOrigin",t.origin.reference).put("scopeDigest",reviewed.getString("scopeDigest"))
            .put("roleChoices",reviewed.getJSONObject("scope").getJSONArray("roleChoices"))
            .put("sourceDependencies",t.sources).put("hostEvidenceTaskDependencies",t.dependencies)
            .put("externalEffectsAuthorized",false).put("publicationAuthorized",false);
    }
    private static void validateBindings(JSONObject scope,JSONArray mappings)throws Exception{
        JSONArray roles=scope.getJSONArray("roleChoices");
        if(roles.length()==0||mappings.length()!=roles.length())throw new SecurityException("Choose one exact fresh field for each acquired role.");
        LinkedHashSet<String> usedRoles=new LinkedHashSet<>(),usedViews=new LinkedHashSet<>();
        for(int i=0;i<mappings.length();i++){
            JSONObject mapping=mappings.getJSONObject(i);
            String role=mapping.getString("roleId"),view=mapping.getString("viewDigest");
            if(mapping.length()!=2||!usedRoles.add(role)||!usedViews.add(view))throw new SecurityException("Choose distinct exact field-role mappings.");
            boolean offered=false;
            for(int j=0;j<roles.length();j++){
                JSONObject option=roles.getJSONObject(j);if(!role.equals(option.optString("roleId")))continue;
                JSONArray candidates=option.getJSONArray("compatibleFreshViews");
                for(int k=0;k<candidates.length();k++)if(view.equals(candidates.getJSONObject(k).optString("viewDigest")))offered=true;
            }
            if(!offered)throw new SecurityException("The selected fresh source does not satisfy the acquired role shape.");
        }
    }
    static JSONObject admit(Context app,ControlCognitiveTasks ts,ControlCognitiveStore st,JSONObject scope,JSONArray views,ControlNativeCognition.Kernel call)throws Exception{
        JSONObject origin=scope.optJSONObject("skillOrigin");
        JSONObject current=origin==null?prepare(app,ts,st,scope.getString("project"),scope.getJSONArray("selectedResults"),scope.getString("objective"),call):
            prepareTransfer(app,ts,st,scope.getString("project"),origin.getString("taskId"),origin.getString("resultPin"),scope.getJSONArray("selectedResults"),scope.getString("objective"),call);
        if(!SCHEMA.equals(scope.opt("schema"))||!pin(current).equals(pin(scope))||views.length()==0)
            throw new SecurityException("The exact selected report scope has changed.");
        if(origin!=null)validateBindings(current,views);
        else {
            LinkedHashSet<String> offered=new LinkedHashSet<>(),used=new LinkedHashSet<>();
            JSONArray choices=current.getJSONArray("views");
            for(int i=0;i<choices.length();i++)offered.add(choices.getJSONObject(i).getString("viewDigest"));
            for(int i=0;i<views.length();i++){String v=views.getString(i);if(!offered.contains(v)||!used.add(v))throw new SecurityException("Choose distinct exact report fields.");}
        }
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
        JSONObject origin=scope.optJSONObject("skillOrigin");
        Selected selected;
        Transfer trans=null;
        if(origin==null) selected=select(app,ts,st,scope.getString("project"),scope.getJSONArray("selectedResults"),scope.getString("objective"),call);
        else {
            trans=transfer(app,ts,st,scope.getString("project"),origin.getString("taskId"),origin.getString("resultPin"),scope.getJSONArray("selectedResults"),scope.getString("objective"),call);
            if(!pin(trans.origin.reference).equals(pin(origin)))throw new SecurityException("The selected acquired skill changed.");
            validateBindings(scope,views);selected=trans.fresh;
        }
        JSONArray roots=trans==null?selected.sourceDependencies:trans.sources,deps=trans==null?selected.evidenceDependencies:trans.dependencies;
        if(!roots.toString().equals(req.getJSONArray("sourceDependencies").toString())||!deps.toString().equals(req.getJSONArray("hostEvidenceTaskDependencies").toString()))
            throw new SecurityException("The original evidence dependencies changed.");
        String captured=pin(selected.nativeQuery);
        JSONObject admittedGrant=req.getJSONObject("grant");
        JSONObject bounded=new JSONObject().put("memoryBytes",Math.min(128L<<20,admittedGrant.getLong("memoryBytes")))
            .put("work",Math.min(100_000_000L,admittedGrant.optLong("work",100_000_000L)));
        JSONObject query=new JSONObject(selected.nativeQuery.toString()).put("scopeDigest",scope.getString("scopeDigest")).put("grant",bounded).put("resumableSourceWorkExecution",true);if(req.optJSONObject("checkpoint")!=null)query.put("checkpoint",req.getJSONObject("checkpoint"));
        if(trans==null)query.put("selectedViewDigests",views);
        else query.put("sourceSkill",trans.origin.capsule).put("selectedSkillBindings",views);
        JSONObject result=call.call(query);
        Selected after=select(app,ts,st,scope.getString("project"),scope.getJSONArray("selectedResults"),scope.getString("objective"),call);
        if(!captured.equals(pin(after.nativeQuery)))throw new SecurityException("Original evidence changed during document creation.");
        if("suspended".equals(result.optString("state"))){JSONObject cursor=result.getJSONObject("checkpoint");if(!Boolean.TRUE.equals(result.opt("actualSourceGraphAndLocalOperationFrozen"))||!Boolean.FALSE.equals(result.opt("externalEffectsAuthorized"))||!Boolean.FALSE.equals(result.opt("publicationAuthorized"))||!"asterion.control.reviewed-source-execution-cursor/1".equals(cursor.getJSONObject("body").optString("schema")))throw new SecurityException("Exact local source execution cursor unavailable.");if(trans!=null){SkillOrigin freshOrigin=currentSkill(app,ts,st,scope.getString("project"),origin.getString("taskId"),origin.getString("resultPin"),call,0);if(!pin(freshOrigin.reference).equals(pin(origin)))throw new SecurityException("The acquired execution graph origin changed.");}return result;}
        if(trans!=null){
            // Revalidate the prior acquired evidence scope before publishing a
            // local result; do not rebuild either editable document.
            SkillOrigin afterOrigin=currentSkill(app,ts,st,scope.getString("project"),origin.getString("taskId"),origin.getString("resultPin"),call,0);
            if(!pin(afterOrigin.reference).equals(pin(origin)))throw new SecurityException("The acquired skill origin changed during transfer.");
            JSONObject binding=result.getJSONObject("sourceWorkSkillTransfer");
            if(!origin.getString("skillDigest").equals(binding.optString("skillDigest"))
                ||!Boolean.FALSE.equals(binding.opt("historicalObservedValuesReused"))||!Boolean.FALSE.equals(binding.opt("networkAuthorityReused")))
                throw new SecurityException("The actual fresh role bindings did not reconcile.");
        }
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
