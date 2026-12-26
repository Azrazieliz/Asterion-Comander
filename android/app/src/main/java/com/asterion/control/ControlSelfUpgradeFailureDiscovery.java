package com.asterion.control;

import android.content.Context;
import org.json.*;
import java.util.LinkedHashMap;
import java.nio.charset.StandardCharsets;

/** Actual retained isolated worker failure, not a model's source claim.
 * Reopen exact prior candidate bytes in memory for the next diagnosis; the
 * installed Control source archive and original rollback baseline stay intact. */
final class ControlSelfUpgradeFailureDiscovery {
    private static final String SCHEMA="asterion.control.actual-paired-worker-upgrade-revision-basis/1";
    private ControlSelfUpgradeFailureDiscovery(){}
    private static String pin(JSONObject x)throws Exception{return ControlCognitiveTasks.requestSha256(x);}
    private static String sha(String x)throws Exception{return NexusLibraryProtocol.hash(x.getBytes(StandardCharsets.UTF_8));}
    private record Origin(JSONObject assessment,JSONObject candidate,JSONObject assessmentScope,String candidateId,String candidatePin){}
    private static Origin origin(ControlCognitiveTasks tasks,String assessmentId,String resultPin)throws Exception{
        if(!tasks.reviewedResultCurrent(assessmentId,resultPin,"Control",""))throw new SecurityException("Original independently observed worker assessment changed.");
        JSONObject task=tasks.task(assessmentId),req=task.getJSONObject("request"),result=task.getJSONObject("result");
        if(!ControlSelfUpgradeAssessment.OP.equals(req.optString("operation"))||!pin(result).equals(resultPin)
            ||!"asterion.control.self-upgrade-worker-assessment/1".equals(result.optString("schema"))
            ||!"actual_self_upgrade_candidate_needs_revision".equals(result.optString("state"))
            ||!Boolean.TRUE.equals(result.opt("exactPairedWorkerReceiptRevalidated"))
            ||!Boolean.FALSE.equals(result.opt("externalEffectsAuthorized")))
            throw new SecurityException("Select the actual earlier failed isolated worker source candidate assessment.");
        JSONObject scope=req.getJSONObject("reviewedSelfUpgradeAssessment");
        String candidateId=scope.getString("taskId"),candidatePin=scope.getString("resultDigest");
        if(!candidateId.equals(result.optString("actualOriginalSourceUpgradeTaskId"))||
            !tasks.reviewedResultCurrent(candidateId,candidatePin,"Control",""))
            throw new SecurityException("Original exact source candidate was withdrawn.");
        JSONObject candidateTask=tasks.task(candidateId),candidateResult=candidateTask.getJSONObject("result");
        if(!ControlSelfSourceWork.OP.equals(candidateTask.getJSONObject("request").optString("operation"))||!pin(candidateResult).equals(candidatePin))
            throw new SecurityException("Original source candidate Work receipt changed.");
        JSONObject tx=candidateResult.getJSONObject("selfSourceEvolutionTransaction"),body=tx.getJSONObject("body");
        if(!pin(body).equals(tx.getString("digest"))||
            !body.getString("transportBindingSha256").equals(result.getString("approvedTransportSha256"))||
            !body.getString("actualBaseBuiltSourceIdentity").equals(result.getString("actualBuiltSourceIdentity"))||
            !scope.getString("receiptSha256").equals(result.getString("actualWorkerReceiptSha256")))
            throw new SecurityException("Original candidate/worker receipt identity mismatch.");
        return new Origin(result,tx,scope,candidateId,candidatePin);
    }
    static JSONObject review(Context app,ControlCognitiveTasks tasks,String assessmentId,String assessmentResultPin,ControlNativeCognition.Kernel call)throws Exception{
        Origin original=origin(tasks,assessmentId,assessmentResultPin);
        JSONObject proposal=call.call(new JSONObject().put("operation","cognition.integration.self_evolution.discover_upgrade_failure")
            .put("actualAssessment",original.assessment).put("candidateTransaction",original.candidate)
            .put("assessmentResultPin",assessmentResultPin).put("sourceCandidateResultPin",original.candidatePin));
        Origin current=origin(tasks,assessmentId,assessmentResultPin);
        if(!pin(original.assessment).equals(pin(current.assessment))||!pin(original.candidate).equals(pin(current.candidate))
            ||!Boolean.FALSE.equals(proposal.opt("externalEffectsAuthorized")))
            throw new SecurityException("Original worker diagnostic or source candidate changed.");
        JSONObject body=proposal.getJSONObject("body"),archive=ControlSelfSource.scope(app);
        if(!archive.getString("archiveIdentity").equals(body.getString("actualBuiltSourceIdentity")))
            throw new SecurityException("Original installed baseline archive changed.");
        JSONObject basis=new JSONObject().put("schema",SCHEMA).put("assessmentTaskId",assessmentId)
            .put("assessmentResultPin",assessmentResultPin).put("originalCandidateTaskId",original.candidateId)
            .put("originalCandidateResultPin",original.candidatePin).put("originalCandidateTransactionDigest",original.candidate.getString("digest"))
            .put("actualBuiltSourceScopePin",pin(archive)).put("actualWorkerReceiptSha256",body.getString("actualWorkerReceiptSha256"))
            .put("priorCandidateTransport",body.getString("priorCandidateTransport")).put("revisionProposalDigest",proposal.getString("digest"))
            .put("revisionObjectiveSha256",sha(body.getString("revisionObjective"))).put("diagnosticTextRetainedInBasis",false)
            .put("previousCandidateSourceIsRevisionBase",true).put("externalEffectsAuthorized",false);
        basis.put("basisDigest",pin(basis));
        return proposal.put("upgradeRevisionBasis",basis);
    }
    /** Cheap exact prior receipt/source identity check per construction quantum. */
    static JSONObject current(Context app,ControlCognitiveTasks tasks,JSONObject basis,String revisedObjective)throws Exception{
        JSONObject unsigned=new JSONObject(basis.toString());String expected=unsigned.getString("basisDigest");unsigned.remove("basisDigest");
        if(!SCHEMA.equals(basis.optString("schema"))||!expected.equals(pin(unsigned))||
            !basis.getString("revisionObjectiveSha256").equals(sha(revisedObjective)))
            throw new SecurityException("Original independently observed revision basis changed.");
        Origin original=origin(tasks,basis.getString("assessmentTaskId"),basis.getString("assessmentResultPin"));
        if(!basis.getString("originalCandidateTaskId").equals(original.candidateId)||
            !basis.getString("originalCandidateResultPin").equals(original.candidatePin)||
            !basis.getString("originalCandidateTransactionDigest").equals(original.candidate.getString("digest"))||
            !basis.getString("actualWorkerReceiptSha256").equals(original.assessment.getString("actualWorkerReceiptSha256"))||
            !basis.getString("priorCandidateTransport").equals(original.assessment.getString("approvedTransportSha256"))||
            !basis.getString("actualBuiltSourceScopePin").equals(pin(ControlSelfSource.scope(app))))
            throw new SecurityException("Actual previous candidate, paired worker receipt, or original built source changed.");
        return original.candidate;
    }
    /** Apply only the exact old candidate transaction to a fresh read of
     * the original installed baseline. Never touch the actual source tree. */
    static JSONObject candidateSnapshot(JSONObject originalSnapshot,JSONObject transaction)throws Exception{
        JSONObject body=transaction.getJSONObject("body");
        if(!pin(body).equals(transaction.getString("digest"))||
            !originalSnapshot.getString("revision").equals(body.getString("actualBaseBuiltSourceIdentity")))
            throw new SecurityException("Exact original built source and candidate transaction mismatch.");
        JSONObject copy=new JSONObject(originalSnapshot.toString());
        JSONArray files=copy.getJSONArray("files"),changes=body.getJSONArray("exactChangedFileTransaction");
        JSONObject pins=body.getJSONObject("originalBuiltSourcePins");
        LinkedHashMap<String,JSONObject> byPath=new LinkedHashMap<>();
        for(int i=0;i<files.length();i++){
            JSONObject row=files.getJSONObject(i);String path=row.getString("path"),source=row.getString("source");
            if(byPath.put(path,row)!=null||!sha(source).equals(row.getString("sha256"))||!row.getString("sha256").equals(pins.optString(path)))
                throw new SecurityException("Original built source preimage mismatch.");
        }
        if(byPath.size()!=pins.length())throw new SecurityException("Original complete built source manifest changed.");
        java.util.HashSet<String> seen=new java.util.HashSet<>();
        for(int i=0;i<changes.length();i++){
            JSONObject change=changes.getJSONObject(i);String path=change.getString("path");JSONObject file=byPath.get(path);
            String after=change.getString("afterSource");
            if(!seen.add(path)||!sha(after).equals(change.getString("afterSha256")))throw new SecurityException("Original prior source candidate transaction changed.");
            if(file==null){
                String language=ControlSelfSourceWork.additionalLanguage(path);
                if(!change.has("beforeSha256")||!change.isNull("beforeSha256")||!change.has("beforeSource")||!change.isNull("beforeSource")||pins.has(path))throw new SecurityException("Original new module absence changed.");
                file=new JSONObject().put("path",path).put("language",language);byPath.put(path,file);files.put(file);
            }else if(!file.getString("sha256").equals(change.opt("beforeSha256"))||!file.getString("source").equals(change.opt("beforeSource")))throw new SecurityException("Original prior source module preimage changed.");
            file.put("source",after).put("sha256",change.getString("afterSha256"));
        }
        // Keep original revision identity for eventual rollback; separately
        // record exact candidate transport for the isolated revision engine.
        return copy.put("priorCandidateTransport",body.getString("transportBindingSha256"))
            .put("previousCandidateSourceAppliedInMemory",true);
    }
}
