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
    static synchronized String submit(Context c,ControlCognitionRuntime runtime,NexusPreferenceClient.Offer report,JSONObject choice)throws Exception{
        NexusLibraryProtocol.require("improvement".equals(report.kind())&&NexusPreferenceClient.currentOffer(c,report,new android.os.CancellationSignal()),"Exact signed report changed");
        String project=choice.getString("project"),index=choice.getString("taskId"),snapshot=choice.getString("snapshotDigest");
        var source=runtime.reviewedRepository(project,index,snapshot);NexusLibraryProtocol.require(source.lease().current(),"Reviewed source expired");
        SharedPreferences store=prefs(c);String selected=key(report);NexusLibraryProtocol.require(!store.contains(selected),"This exact report already has a retained investigation; check its receipt");
        String authorization=UUID.randomUUID().toString(),goal=objective(report,authorization);
        JSONObject binding=new JSONObject().put("profile",report.profile()).put("reportId",report.id()).put("peerPin",report.peerPin())
            .put("project",project).put("index",index).put("snapshot",snapshot).put("authorization",authorization).put("goalSha256",digest(goal));
        NexusLibraryProtocol.require(store.edit().putString(selected,binding.toString()).commit(),"Investigation authorization could not be retained");
        // Existing real source job: no alternate engine or new write grant.
        String job=runtime.submitRepositoryObjectiveRepair(index,snapshot,goal);
        binding.put("job",job);NexusLibraryProtocol.require(store.edit().putString(selected,binding.toString()).commit(),"Job identity retention uncertain; inspect exact Work");
        return job;
    }
    private static boolean matches(JSONObject request,JSONObject binding)throws Exception{
        return request!=null&&OP.equals(request.opt("operation"))&&Boolean.TRUE.equals(request.opt("ownerRepositoryPermission"))&&
            binding.getString("project").equals(request.opt("project"))&&binding.getString("index").equals(request.opt("indexedFromTaskId"))&&
            binding.getString("snapshot").equals(request.opt("retainedIndexDigest"))&&binding.getString("goalSha256").equals(digest(request.optString("probeObjective")));
    }
    /** Poll actual durable Work, not the queue call. Source and candidate
     * validators reopen the original authorization and exact native result. */
    static synchronized String recover(Context c,ControlCognitionRuntime runtime)throws Exception{
        SharedPreferences store=prefs(c);var retainedBindings=store.getAll();boolean undelivered=false;
        for(Object value:retainedBindings.values())if(value instanceof String raw&&!new JSONObject(raw).optBoolean("delivered")){undelivered=true;break;}
        if(!undelivered)return "";String pin=NexusPreferenceClient.peerIdentity(c);JSONArray tasks=runtime.snapshot().getJSONArray("tasks");String pending="";
        for(var entry:retainedBindings.entrySet()){
            try{
            if(!(entry.getValue() instanceof String raw))continue;JSONObject binding=new JSONObject(raw);
            if(!pin.equals(binding.opt("peerPin"))||binding.optBoolean("delivered"))continue;
            JSONObject task=null;
            for(int i=0;i<tasks.length();i++){
                JSONObject row=tasks.getJSONObject(i);if(!matches(row.optJSONObject("request"),binding))continue;
                if(binding.has("job")&&!binding.getString("job").equals(row.opt("id")))continue;
                NexusLibraryProtocol.require(task==null,"Ambiguous retained exact Work");task=row;
            }
            if(task==null){pending="Nexus investigation submission is unconfirmed; its original authorization was retained.";continue;}
            String job=task.getString("id");
            if(!binding.has("job")){binding.put("job",job);store.edit().putString(entry.getKey(),binding.toString()).commit();}
            String status=task.optString("status");JSONObject result=task.optJSONObject("result");
            if(task.optBoolean("workerActive")||task.optBoolean("deletionPending")||!task.optString("requestedControl").isEmpty()||!Set.of("completed","blocked").contains(status)||result==null){pending="Nexus investigation: "+status+" in Native Work.";continue;}
            NexusLibraryProtocol.require(Boolean.FALSE.equals(result.opt("originalSnapshotModified"))&&Boolean.FALSE.equals(result.opt("publicationAuthorized"))&&Boolean.FALSE.equals(result.opt("externalEffectsAuthorized")),"Actual isolated result authority could not be established");
            var source=runtime.reviewedRepository(binding.getString("project"),binding.getString("index"),binding.getString("snapshot"));
            NexusLibraryProtocol.require(source.lease().current(),"Original source permission changed");
            String resultDigest=ControlCognitiveTasks.requestSha256(result),candidate="";
            try{JSONObject verified=runtime.reviewDocumentedCandidateArtifact(job,resultDigest);candidate=verified.getString("candidateDigest");NexusLibraryProtocol.require(NexusLibraryProtocol.sha(candidate),"Invalid exact candidate");}catch(Exception notQualified){candidate="";}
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
            JSONObject accepted=NexusPreferenceClient.deliverImprovementResult(c,pin,receipt);
            NexusLibraryProtocol.require(resultDigest.equals(accepted.optString("resultDigest")),"Nexus receipt not confirmed");
            binding.put("delivered",true);store.edit().putString(entry.getKey(),binding.toString()).commit();
            return candidate.isEmpty()?"Nexus received an actual unresolved investigation result.":"Nexus received a verified isolated source candidate receipt. Application behavior is not yet qualified.";
            }catch(Exception unavailable){pending="An exact Nexus investigation receipt is pending verification or delivery.";}
        }return pending;
    }
}
