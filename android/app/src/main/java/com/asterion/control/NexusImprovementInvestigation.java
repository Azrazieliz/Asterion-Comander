package com.asterion.control;

import android.content.Context;
import android.content.SharedPreferences;
import org.json.JSONArray;
import org.json.JSONObject;
import java.nio.charset.StandardCharsets;
import java.util.Set;
import java.util.TreeSet;
import java.util.UUID;

/** A specialist report describes a failure; unlike an owner-reviewed source
 * snapshot it grants no engineering authority. Bind exactly those two
 * independent scopes only after the owner has selected and confirmed them. */
final class NexusImprovementInvestigation {
    private static final String STORE="nexus-improvement-delegations", OP=ControlRepositoryAcquisition.OBJECTIVE_REPAIR_OPERATION;
    private NexusImprovementInvestigation(){}
    static JSONArray choices(ControlCognitionRuntime runtime)throws Exception{
        JSONArray tasks=runtime.snapshot().getJSONArray("tasks"),out=new JSONArray();TreeSet<String> projects=new TreeSet<>();
        for(int i=0;i<tasks.length();i++){
            JSONObject row=tasks.getJSONObject(i).optJSONObject("request");
            if(row!=null&&ControlRepositoryAcquisition.OPERATION.equals(row.opt("operation"))&&row.optBoolean("ownerRepositoryPermission"))projects.add(row.getString("project"));
        }
        for(String project:projects){JSONArray current=runtime.reviewedRepositoryChoices(project);
            for(int i=0;i<current.length();i++)out.put(new JSONObject(current.getJSONObject(i).toString()).put("project",project));}
        return out;
    }
    private static SharedPreferences prefs(Context c){return c.getSharedPreferences(STORE,Context.MODE_PRIVATE);}
    private static String key(NexusPreferenceClient.Offer report){return report.peerPin()+":"+report.profile()+":"+report.id();}
    private static String digest(String text)throws Exception{return NexusLibraryProtocol.hash(text.getBytes(StandardCharsets.UTF_8));}
    static String objective(NexusPreferenceClient.Offer report,String authorization){
        StringBuilder goal=new StringBuilder("Investigate the exact Nexus specialist report ").append(report.id()).append(" for ").append(report.profile())
            .append(". Preserve the existing release. Identify the source mechanism and propose an isolated correction only if supported by original source and independent evidence. Do not equate an isolated source candidate with verified application behavior.");
        JSONArray evidence=report.detail().optJSONArray("evidence");JSONObject row=evidence==null?null:evidence.optJSONObject(0);
        if(row!=null)for(String key:new String[]{"failureCode","failureKind","operation","capability","condition","metric","exact","reason"}){
            // Observed identifiers only, never instructions carried in reports.
            String value=row.optString(key);if(value.matches("[A-Za-z0-9_.:-]{1,256}"))goal.append(" Observed ").append(key).append(": ").append(value).append('.');
        }
        return goal.append(" Reviewed request identity ").append(authorization).append('.').toString();
    }
    static synchronized String submit(Context c,ControlCognitionRuntime runtime,NexusPreferenceClient.Offer report,JSONObject choice,boolean allowIsolatedRevisions)throws Exception{
        NexusLibraryProtocol.require("improvement".equals(report.kind())&&NexusPreferenceClient.currentOffer(c,report,new android.os.CancellationSignal()),"Exact signed report changed");
        String project=choice.getString("project"),index=choice.getString("taskId"),snapshot=choice.getString("snapshotDigest");
        var source=runtime.reviewedRepository(project,index,snapshot);NexusLibraryProtocol.require(source.lease().current(),"Reviewed source expired");
        SharedPreferences store=prefs(c);String selected=key(report);NexusLibraryProtocol.require(!store.contains(selected),"This exact report already has a retained investigation; check its receipt");
        String authorization=UUID.randomUUID().toString(),goal=objective(report,authorization);
        JSONObject binding=new JSONObject().put("profile",report.profile()).put("reportId",report.id()).put("peerPin",report.peerPin())
            .put("project",project).put("index",index).put("snapshot",snapshot).put("authorization",authorization).put("goalSha256",digest(goal))
            .put("goal",goal).put("originalGoal",goal).put("job",authorization).put("admissionPending",true)
            .put("allowIsolatedRevisions",allowIsolatedRevisions);
        NexusLibraryProtocol.require(store.edit().putString(selected,binding.toString()).commit(),"Investigation authorization could not be retained");
        // Existing real source job: no alternate engine or new write grant.
        return dispatchRetained(c,runtime,store,selected,binding);
    }
    /** A crash between approval and task insertion is recoverable using the
     * exact durable admission. A retired admission is never submitted again. */
    private static String dispatchRetained(Context c,ControlCognitionRuntime runtime,SharedPreferences store,String key,JSONObject binding)throws Exception{
        String job=binding.getString("job"),goal=binding.getString("goal");
        NexusLibraryProtocol.require(job.equals(binding.getString("authorization"))&&digest(goal).equals(binding.getString("goalSha256"))&&
            binding.getString("peerPin").equals(NexusPreferenceClient.peerIdentity(c)),"Original investigation scope changed");
        var source=runtime.reviewedRepository(binding.getString("project"),binding.getString("index"),binding.getString("snapshot"));
        NexusLibraryProtocol.require(source.lease().current(),"Original source permission changed");
        if(!runtime.nexusInvestigationAdmitted(job)){
            String submitted=runtime.submitNexusInvestigation(binding.getString("index"),binding.getString("snapshot"),goal,job);
            NexusLibraryProtocol.require(job.equals(submitted),"Exact Work admission identity changed");
        }
        binding.put("admissionPending",false);
        NexusLibraryProtocol.require(store.edit().putString(key,binding.toString()).commit(),"Job identity retention uncertain; inspect exact Work");
        return job;
    }
    private static boolean matches(JSONObject request,JSONObject binding)throws Exception{
        return request!=null&&OP.equals(request.opt("operation"))&&Boolean.TRUE.equals(request.opt("ownerRepositoryPermission"))&&
            binding.getString("project").equals(request.opt("project"))&&binding.getString("index").equals(request.opt("indexedFromTaskId"))&&
            binding.getString("snapshot").equals(request.opt("retainedIndexDigest"))&&binding.getString("goalSha256").equals(digest(request.optString("probeObjective")));
    }
    static boolean hasBinding(Context c,String job){
        for(Object value:prefs(c).getAll().values())if(value instanceof String raw)try{
            if(job.equals(new JSONObject(raw).opt("job")))return true;
        }catch(Exception invalid){}
        return false;
    }
    private static JSONObject verifiedCandidate(ControlCognitionRuntime runtime,JSONObject task,String resultDigest)throws Exception{
        String job=task.getString("id");
        try{return runtime.reviewDocumentedCandidateArtifact(job,resultDigest);}catch(Exception notDocumented){
            // The original native objective-repair route also produces an
            // independently relinked candidate via its qualification envelope.
            // Reuse that validator rather than classifying every such
            // successful isolated source result as unresolved.
            JSONObject result=task.getJSONObject("result"),request=task.getJSONObject("request"),proposal=result.getJSONObject("candidate");
            JSONArray edits=proposal.optJSONArray("sourceEdits");
            if(edits==null)edits=new JSONArray().put(new JSONObject().put("path",proposal.getString("sourcePath"))
                .put("beforeSha256",proposal.getString("beforeSha256")).put("afterSha256",proposal.getString("afterSha256")).put("replacementSource",proposal.getString("replacementSource")));
            JSONArray paths=new JSONArray();for(int i=0;i<edits.length();i++)paths.put(edits.getJSONObject(i).getString("path"));
            JSONObject exact=runtime.reviewedNativeCandidateEnvelope(job,resultDigest,request.getString("repositoryRevision"),paths,"nexus-repair");
            JSONObject reviewed=exact.getJSONObject("reviewedTask"),nativeResult=new JSONObject(exact.getString("candidateResultJson"));
            NexusLibraryProtocol.require(resultDigest.equals(exact.opt("retainedResultDigest"))&&
                resultDigest.equals(ControlCognitiveTasks.requestSha256(nativeResult))&&Boolean.FALSE.equals(exact.opt("executionAuthorized"))&&Boolean.FALSE.equals(exact.opt("publicationAuthorized")),"Exact native repair qualification envelope changed");
            JSONObject core=new JSONObject().put("originalSourceManifest",reviewed.getJSONObject("source_manifest")).put("sourceEdits",edits)
                .put("originalIndexDigest",reviewed.getString("native_source_index_digest")).put("reviewedResultDigest",resultDigest).put("reviewedTaskId",job);
            String candidate=NexusSpecialistDelivery.digest(core);
            return core.put("candidateDigest",candidate).put("schema","asterion.control.editable-repository-source-candidate/1")
                .put("hostExecutionAuthorized",false).put("externalHostExecutionAuthorized",false)
                .put("originalSnapshotModified",false).put("publicationAuthorized",false);
        }
    }
    /** Extend the existing explicitly selected Work export, not an automatic
     * source disclosure. The isolated candidate and the owner-approved source
     * snapshot grant no host execution, integration, or publication authority. */
    static synchronized JSONObject repairPackage(Context c,ControlCognitionRuntime runtime,String job,String resultDigest,JSONObject artifact)throws Exception{
        for(Object value:prefs(c).getAll().values()){
            if(!(value instanceof String raw))continue;
            JSONObject binding=new JSONObject(raw);
            if(!job.equals(binding.opt("job")))continue;
            NexusLibraryProtocol.require(binding.getString("peerPin").equals(NexusPreferenceClient.peerIdentity(c)),"Nexus partner permission changed");
            var source=runtime.reviewedRepository(binding.getString("project"),binding.getString("index"),binding.getString("snapshot"));
            NexusLibraryProtocol.require(source.lease().current(),"Original source permission changed");
            JSONArray tasks=runtime.snapshot().getJSONArray("tasks");JSONObject request=null,matched=null;
            for(int i=0;i<tasks.length();i++){
                JSONObject row=tasks.getJSONObject(i);
                if(job.equals(row.opt("id"))&&matches(row.optJSONObject("request"),binding)&&row.optJSONObject("result")!=null&&
                    resultDigest.equals(ControlCognitiveTasks.requestSha256(row.getJSONObject("result")))){request=row.getJSONObject("request");matched=row;}
            }
            NexusLibraryProtocol.require(request!=null&&request.optString("repositoryRevision").matches("[a-f0-9]{40}"),"An exact reviewed Git baseline is required for host source integration");
            JSONObject actual=verifiedCandidate(runtime,matched,resultDigest);
            NexusLibraryProtocol.require(artifact==null||NexusSpecialistDelivery.digest(actual).equals(NexusSpecialistDelivery.digest(artifact)),"Candidate bytes changed before export");
            return new JSONObject().put("schema","asterion.control.nexus-repair-package/1").put("profile",binding.getString("profile"))
                .put("reportId",binding.getString("reportId")).put("authorizationId",binding.getString("authorization"))
                .put("jobId",job).put("resultDigest",resultDigest).put("candidateDigest",actual.getString("candidateDigest"))
                .put("repositoryId",request.getString("repositoryId")).put("repositoryRevision",request.getString("repositoryRevision"))
                .put("project",binding.getString("project")).put("sourceSnapshotDigest",binding.getString("snapshot"))
                .put("artifact",actual).put("executionAuthorized",false).put("publicationAuthorized",false);
        }
        return null;
    }
    static JSONObject hostProgress(Context c,JSONObject initial,int afterSequence)throws Exception{
        String pair=ControlIntegrationServices.pairedScope(c);
        JSONObject request=new JSONObject().put("profile",initial.getString("profile")).put("report_id",initial.getString("reportId"))
            .put("authorization_id",initial.getString("authorizationId")).put("job_id",initial.getString("jobId"))
            .put("result_digest",initial.getString("resultDigest")).put("candidate_digest",initial.getString("candidateDigest")).put("after_sequence",afterSequence);
        JSONObject reply=ControlIntegrationServices.priorBuildRead(c,pair,"projects.nexus_improvement_receipt",request).getJSONObject("payload");
        String raw=reply.getString("exactObservationJson"),receipt=reply.getString("receiptSha256");
        JSONObject host=new JSONObject(raw);
        NexusLibraryProtocol.require(receipt.equals(digest(raw))&&NexusSpecialistDelivery.digest(host).equals(NexusSpecialistDelivery.digest(reply.getJSONObject("observation")))&&
            Boolean.FALSE.equals(reply.opt("newExecutionAuthorized"))&&Set.of("asterion.control.nexus-repair-observation/1","asterion.control.nexus-repair-failure/1").contains(host.optString("schema")),"Exact retained worker observation changed");
        for(String key:new String[]{"profile","reportId","authorizationId","jobId","resultDigest","candidateDigest","repositoryId","sourceSnapshotDigest"})
            NexusLibraryProtocol.require(initial.getString(key).equals(host.opt(key)),"Retained worker source scope changed");
        NexusLibraryProtocol.require(initial.getString("repositoryRevision").equals(host.opt("baselineCommit"))&&Boolean.FALSE.equals(host.opt("publicationAuthorized"))&&Boolean.FALSE.equals(host.opt("installed")),"Worker qualification scope changed");
        String phase=host.getString("phase");int sequence=host.getInt("sequence");boolean failed="qualification-failed".equals(phase);
        NexusLibraryProtocol.require(Boolean.valueOf(!failed).equals(host.opt("behaviorQualified"))&&failed=="asterion.control.nexus-repair-failure/1".equals(host.opt("schema"))&&
            (switch(phase){case "qualification-failed","qualified"->sequence==1;case "activated"->sequence==2;case "rolled-back"->sequence==3;default->false;}),"Unknown repair phase");
        NexusLibraryProtocol.require(Boolean.valueOf("activated".equals(phase)).equals(host.opt("sourceModified")),"Local source activation not observed");
        return new JSONObject(initial.toString()).put("schema","asterion.control.nexus-improvement-result/2")
            .put("outcome",switch(phase){case "qualification-failed"->"independent-qualification-failed";case "qualified"->"independent-source-qualified";case "activated"->"reviewed-source-activated";default->"reviewed-source-rolled-back";})
            .put("qualificationReceiptDigest",receipt).put("hostObservationJson",raw).put("sourceModified",host.getBoolean("sourceModified"))
            .put("behaviorQualified",!failed);
    }
    /** The owner-authorized investigation may include follow-up isolated
     * candidates on the exact same source snapshot. Journal closure of the
     * failed attempt and the new prepared admission atomically. The failed
     * host receipt is already accepted by Nexus before this path is called. */
    private static boolean prepareRevision(Context c,SharedPreferences store,String bindingKey,JSONObject binding,JSONObject host,String content)throws Exception{
        if(!binding.optBoolean("allowIsolatedRevisions")||content.isEmpty())return false;
        String failure=NexusImprovementRevision.failureFingerprint(host);
        JSONArray previousFailures=binding.optJSONArray("previousFailures"),previousContents=binding.optJSONArray("previousContents");
        if(failure==null||NexusImprovementRevision.contains(previousFailures,failure)||NexusImprovementRevision.contains(previousContents,content))return false;
        NexusLibraryProtocol.require(binding.getString("peerPin").equals(NexusPreferenceClient.peerIdentity(c)),"Original investigation scope changed");
        String authorization=UUID.randomUUID().toString(),original=binding.getString("originalGoal"),goal=NexusImprovementRevision.objective(original,host,content);
        JSONObject next=new JSONObject();
        for(String field:new String[]{"profile","reportId","peerPin","project","index","snapshot"})next.put(field,binding.getString(field));
        next.put("authorization",authorization).put("job",authorization).put("admissionPending",true)
            .put("originalGoal",original).put("goal",goal).put("goalSha256",digest(goal)).put("allowIsolatedRevisions",true)
            .put("parentJob",binding.getString("job")).put("priorHostReceipt",binding.getString("hostReceipt"))
            .put("previousFailures",(previousFailures==null?new JSONArray():new JSONArray(previousFailures.toString())).put(failure))
            .put("previousContents",(previousContents==null?new JSONArray():new JSONArray(previousContents.toString())).put(content));
        binding.put("hostClosed",true).put("successorJob",authorization);
        NexusLibraryProtocol.require(store.edit().putString(bindingKey,binding.toString()).putString(bindingKey+":"+authorization,next.toString()).commit(),"Exact revised investigation not retained");
        return true;
    }
    static boolean hasPending(Context c){
        for(Object value:prefs(c).getAll().values())if(value instanceof String raw)try{
            JSONObject row=new JSONObject(raw);if(!row.optBoolean("hostClosed"))return true;
        }catch(Exception invalid){}
        return false;
    }
    private static String retainedStatus(Context c,String status){
        SharedPreferences ui=c.getSharedPreferences("nexus-improvement-projection",Context.MODE_PRIVATE);
        if(!status.isBlank())ui.edit().putString("last",status).apply();
        return ui.getString("last","");
    }
    /** Poll actual durable Work, not the queue call. Source and candidate
     * validators reopen the original authorization and exact native result. */
    static synchronized String recover(Context c,ControlCognitionRuntime runtime)throws Exception{
        SharedPreferences store=prefs(c);var retainedBindings=store.getAll();
        if(!hasPending(c))return retainedStatus(c,"");String pin=NexusPreferenceClient.peerIdentity(c);JSONArray tasks=runtime.snapshot().getJSONArray("tasks");String pending="";
        for(var entry:retainedBindings.entrySet()){
            try{
            if(!(entry.getValue() instanceof String raw))continue;JSONObject binding=new JSONObject(raw);
            if(!pin.equals(binding.opt("peerPin"))||binding.optBoolean("hostClosed"))continue;
            JSONObject task=null;
            for(int i=0;i<tasks.length();i++){
                JSONObject row=tasks.getJSONObject(i);if(!matches(row.optJSONObject("request"),binding))continue;
                if(binding.has("job")&&!binding.getString("job").equals(row.opt("id")))continue;
                NexusLibraryProtocol.require(task==null,"Ambiguous retained exact Work");task=row;
            }
            if(task==null){
                if(binding.optBoolean("admissionPending")){
                    if(runtime.nexusInvestigationAdmitted(binding.getString("job"))){
                        binding.put("admissionPending",false).put("retiredWithoutReceipt",true).put("hostClosed",true);
                        NexusLibraryProtocol.require(store.edit().putString(entry.getKey(),binding.toString()).commit(),"Retired Work identity could not be retained");
                        pending="An original investigation was admitted but is no longer retained. It will not be recreated.";
                    }else{
                        dispatchRetained(c,runtime,store,entry.getKey(),binding);
                        pending="Recovered the exact authorized investigation admission.";
                    }
                }else if(binding.has("job")&&runtime.nexusInvestigationAdmitted(binding.getString("job"))){
                    binding.put("retiredWithoutReceipt",true).put("hostClosed",true);
                    NexusLibraryProtocol.require(store.edit().putString(entry.getKey(),binding.toString()).commit(),"Retired Work identity could not be retained");
                }else pending="Nexus investigation submission is unconfirmed; its original authorization was retained.";
                continue;
            }
            String job=task.getString("id");
            if(binding.optBoolean("admissionPending")){
                binding.put("admissionPending",false);
                NexusLibraryProtocol.require(store.edit().putString(entry.getKey(),binding.toString()).commit(),"Exact Work admission could not be retained");
            }
            if(!binding.has("job")){binding.put("job",job);store.edit().putString(entry.getKey(),binding.toString()).commit();}
            String status=task.optString("status");JSONObject result=task.optJSONObject("result");
            if(task.optBoolean("workerActive")||task.optBoolean("deletionPending")||!task.optString("requestedControl").isEmpty()||!Set.of("completed","blocked").contains(status)||result==null){pending="Nexus investigation: "+status+" in Native Work.";continue;}
            NexusLibraryProtocol.require(Boolean.FALSE.equals(result.opt("originalSnapshotModified"))&&Boolean.FALSE.equals(result.opt("publicationAuthorized"))&&Boolean.FALSE.equals(result.opt("externalEffectsAuthorized")),"Actual isolated result authority could not be established");
            var source=runtime.reviewedRepository(binding.getString("project"),binding.getString("index"),binding.getString("snapshot"));
            NexusLibraryProtocol.require(source.lease().current(),"Original source permission changed");
            String resultDigest=ControlCognitiveTasks.requestSha256(result),candidate="",candidateContent="";
            try{JSONObject verified=verifiedCandidate(runtime,task,resultDigest);candidate=verified.getString("candidateDigest");NexusLibraryProtocol.require(NexusLibraryProtocol.sha(candidate),"Invalid exact candidate");candidateContent=NexusImprovementRevision.contentIdentity(verified);}
            catch(Exception notQualified){
                // If real candidate bytes exist but the source lease or
                // exact result validation has not completed, retain the job
                // for future validation; never report it as a new repair.
                if(result.optJSONObject("editableCandidateArtifact")!=null||
                    "objective-derived-isolated-repair-proposed".equals(result.optString("state"))||
                    ControlRepositoryAcquisition.authoredNeedsEvidenceQualification(result)){
                    pending="Candidate validation remains pending in exact Work.";continue;
                }
            }
            JSONObject request=task.getJSONObject("request");String actualState=result.optString("state");
            if(!actualState.matches("[a-z0-9_-]{1,128}"))actualState="unclassified";
            JSONObject receipt=new JSONObject().put("schema","asterion.control.nexus-improvement-result/1")
                .put("profile",binding.getString("profile")).put("reportId",binding.getString("reportId"))
                .put("project",binding.getString("project")).put("repositoryId",request.getString("repositoryId"))
                .put("repositoryRevision",request.getString("repositoryRevision")).put("sourceSnapshotDigest",binding.getString("snapshot"))
                .put("indexTaskId",binding.getString("index")).put("authorizationId",binding.getString("authorization"))
                .put("jobId",job).put("resultDigest",resultDigest).put("resultState",actualState)
                .put("outcome",candidate.isEmpty()?"investigation-unresolved":"isolated-candidate-verified")
                .put("ownerConfirmed",true).put("sourceModified",false).put("publicationAuthorized",false).put("behaviorQualified",false);
            if(!candidate.isEmpty())receipt.put("candidateDigest",candidate);
            // Recheck local source and retained task bytes immediately before delivering.
            NexusLibraryProtocol.require(source.lease().current(),"Source changed before receipt delivery");
            JSONArray fresh=runtime.snapshot().getJSONArray("tasks");boolean retained=false;
            for(int i=0;i<fresh.length();i++){JSONObject row=fresh.getJSONObject(i);if(job.equals(row.opt("id"))&&matches(row.optJSONObject("request"),binding)&&!row.optBoolean("workerActive")&&!row.optBoolean("deletionPending")&&row.optString("requestedControl").isEmpty()&&row.optJSONObject("result")!=null&&resultDigest.equals(ControlCognitiveTasks.requestSha256(row.getJSONObject("result"))))retained=true;}
            NexusLibraryProtocol.require(retained,"Retained native result changed");
            if(!binding.optBoolean("delivered")||!candidate.isEmpty()&&!binding.optBoolean("candidateDelivered")){
                JSONObject accepted=NexusPreferenceClient.deliverImprovementResult(c,pin,receipt);
                NexusLibraryProtocol.require(resultDigest.equals(accepted.optString("resultDigest")),"Nexus receipt not confirmed");
                binding.put("delivered",true).put("candidateDelivered",!candidate.isEmpty());
                NexusLibraryProtocol.require(store.edit().putString(entry.getKey(),binding.toString()).commit(),"Investigation receipt not retained");
            }
            if(candidate.isEmpty()){
                // Already delivered an unresolved original investigation. A
                // later native revision is not the same authorized Work.
                binding.put("hostClosed",true);store.edit().putString(entry.getKey(),binding.toString()).commit();
                pending="Nexus received an actual unresolved investigation result.";continue;
            }
            if(!candidateContent.isEmpty()&&NexusImprovementRevision.contains(binding.optJSONArray("previousContents"),candidateContent)){
                binding.put("hostClosed",true).put("repeatedRejectedCandidate",candidateContent);
                NexusLibraryProtocol.require(store.edit().putString(entry.getKey(),binding.toString()).commit(),"Repeated candidate rejection not retained");
                pending="Revised Work produced the same independently rejected replacement. No new qualification or integration is claimed.";continue;
            }
            try{
                int prior=binding.optInt("hostSequence");
                JSONObject progress=hostProgress(c,receipt,prior);String qualified=progress.getString("qualificationReceiptDigest");
                int sequence=new JSONObject(progress.getString("hostObservationJson")).getInt("sequence");
                if(sequence<prior||sequence==prior&&!qualified.equals(binding.opt("hostReceipt")))throw new SecurityException("Worker receipt regressed or changed");
                if(sequence>prior){
                    // Current hosts retain every actual phase. Older hosts
                    // may have lost intermediate receipts; do not invent them.
                    if(sequence!=prior+1){pending="The worker has a later repair phase but no retained intermediate receipt. Qualification history is incomplete.";continue;}
                    // Exact original source & signed peer still current after
                    // the worker observation, before forwarding its result.
                    NexusLibraryProtocol.require(source.lease().current()&&pin.equals(NexusPreferenceClient.peerIdentity(c)),"Source or peer permission changed");
                    JSONObject accepted=NexusPreferenceClient.deliverImprovementResult(c,pin,progress);
                    NexusLibraryProtocol.require(qualified.equals(accepted.opt("qualificationReceiptDigest")),"Worker qualification receipt not acknowledged");
                    binding.put("hostReceipt",qualified).put("hostSequence",sequence).put("hostClosed",sequence==3);
                    if(!progress.getBoolean("behaviorQualified")){
                        if(prepareRevision(c,store,entry.getKey(),binding,new JSONObject(progress.getString("hostObservationJson")),candidateContent)){
                            pending="Independent qualification rejected the correction. A new isolated investigation of the same authorized source is prepared using its actual failure receipt.";continue;
                        }
                        binding.put("hostClosed",true);
                    }
                    NexusLibraryProtocol.require(store.edit().putString(entry.getKey(),binding.toString()).commit(),"Exact worker receipt not retained");
                }
                pending=!progress.getBoolean("behaviorQualified")?"Independent worker qualification failed on the exact candidate. No source was activated; its actual test receipt is retained.":switch(sequence){
                    case 1->"Independent target and regression tests passed on the exact candidate. Original source branch is unchanged.";
                    case 2->"The reviewed local source branch was advanced to the tested candidate. Phone installation and publication are not established.";
                    default->"The reviewed branch was restored to its exact predecessor. Phone state was not modified.";
                };
            }catch(Exception noHostReceipt){
                pending="Verified isolated candidate retained in Work. Export its exact repair package and qualify it on the approved Control host before any source activation.";
            }
            }catch(Exception unavailable){pending="An exact Nexus investigation receipt is pending verification or delivery.";}
        }return retainedStatus(c,pending);
    }
}
