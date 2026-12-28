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
    /** Reconstruct the evolutionary ancestry from retained exact Work records,
     * not a caller-supplied list of previous successes. The first owner objective
     * remains the root; later generated revision objectives do not replace it. */
    private static JSONObject lineage(ControlCognitiveTasks tasks,String assessmentId,String resultPin)throws Exception{
        JSONArray chain=new JSONArray();java.util.HashSet<String> seen=new java.util.HashSet<>();String rootObjective="",base="";
        String id=assessmentId,digest=resultPin;
        while(true){
            if(!seen.add(id))throw new SecurityException("Evolution ancestry is cyclic.");
            Origin o=origin(tasks,id,digest);JSONObject tx=o.candidate.getJSONObject("body"),req=tasks.task(o.candidateId).getJSONObject("request"),originalScope=req.getJSONObject("reviewedSelfSourceObjective");
            String built=tx.getString("actualBaseBuiltSourceIdentity"),transport=tx.getString("transportBindingSha256");
            if(base.isEmpty())base=built;else if(!base.equals(built))throw new SecurityException("Evolution ancestry changed original built source.");
            JSONObject row=new JSONObject().put("assessmentTaskId",id).put("assessmentResultPin",digest).put("candidateTaskId",o.candidateId).put("candidateResultPin",o.candidatePin).put("candidateTransport",transport).put("workerReceiptSha256",o.assessment.getString("actualWorkerReceiptSha256")).put("actualOwnedSourceConstructionRoute",tx.optString("actualOwnedSourceConstructionRoute",""));
            // Retain outcome identities and dispositions, not raw diagnostic
            // transcripts, original conversations, or independent oracle values.
            JSONArray profiles=new JSONArray(),cases=new JSONArray(),continuity=new JSONArray(),added=new JSONArray();
            JSONArray observed=o.assessment.optJSONArray("actualBaselineCandidateComparison");
            for(int i=0;observed!=null&&i<observed.length();i++){JSONObject c=observed.getJSONObject(i);if(NexusLibraryProtocol.sha(c.optString("exactIndependentProfileIdentity")))profiles.put(new JSONObject().put("profile",c.getString("profile")).put("exactIndependentProfileIdentity",c.getString("exactIndependentProfileIdentity")).put("baselineExitCode",c.getInt("baselineExitCode")).put("candidateExitCode",c.getInt("candidateExitCode")));}
            JSONObject suite=o.assessment.optJSONObject("actualIndependentWholeIntelligenceSuiteAssessment");
            if(suite!=null){JSONObject comparison=suite.optJSONObject("actualOriginalIndependentSuiteComparison"),report=comparison==null?null:comparison.optJSONObject("report"),body=report==null?null:report.optJSONObject("body");
                row.put("independentSuiteDigest",suite.optString("inputSuiteDigest"));JSONArray compared=body==null||!body.optBoolean("actualRegisteredOrdinaryUtteranceIdentitiesUsed",false)?null:body.optJSONArray("actualOriginalBehaviorComparisons");
                for(int i=0;compared!=null&&i<compared.length();i++){JSONObject c=compared.getJSONObject(i);cases.put(new JSONObject().put("caseId",c.getString("caseId")).put("domain",c.getString("domain")).put("originalInputWitness",c.get("originalInputWitness")).put("independentOriginalOracleWitness",c.get("independentOriginalOracleWitness")).put("candidateMatchedOriginalOracle",c.getBoolean("candidateMatchedOriginalOracle")));}
                JSONObject cc=suite.optJSONObject("actualCrossVersionConversationContinuity");JSONArray ccRows=cc==null?null:cc.optJSONArray("actualCases");
                for(int i=0;ccRows!=null&&i<ccRows.length();i++){JSONObject c=ccRows.getJSONObject(i);if(!c.optBoolean("registeredOrdinaryUtteranceIdentities",false))continue;continuity.put(new JSONObject().put("caseId",c.getString("caseId")).put("actualOriginalPrefixContextSha256",c.getString("actualOriginalPrefixContextSha256")).put("exactOriginalFinalTurnSha256",c.getString("exactOriginalFinalTurnSha256")).put("candidateContinuedOriginalContext",c.getBoolean("candidateContinuedOriginalContext")));}
            }
            JSONArray coverage=o.assessment.optJSONArray("actualOutstandingAddedSourceCoverage");for(int i=0;coverage!=null&&i<coverage.length();i++){JSONObject c=coverage.getJSONObject(i);added.put(new JSONObject().put("path",c.getString("path")).put("actualCompilerDependencyObservationUnavailable",c.optBoolean("actualCompilerDependencyObservationUnavailable",false)));}
            // Retain the exact source changes of each actually assessed
            // candidate relative to the same installed baseline. Hashes only:
            // a differential lineage must not leak the independent oracle.
            JSONObject changePins=new JSONObject();JSONArray transaction=tx.getJSONArray("exactChangedFileTransaction");
            for(int i=0;i<transaction.length();i++){JSONObject file=transaction.getJSONObject(i);String path=file.getString("path"),after=file.getString("afterSha256");Object before=file.opt("beforeSha256");
                if(changePins.has(path)||!NexusLibraryProtocol.sha(after)||before!=JSONObject.NULL&&(!(before instanceof String b)||!NexusLibraryProtocol.sha(b)))throw new SecurityException("Exact prior source-change identity changed.");
                changePins.put(path,new JSONObject().put("beforeSha256",before).put("afterSha256",after));}
            JSONObject unified=o.assessment.optJSONObject("actualUnifiedExperienceOutcome"),ub=unified==null?null:unified.optJSONObject("body");
            if(ub!=null&&"asterion.control.unified-native-experience-outcome/1".equals(ub.opt("schema"))&&transport.equals(ub.opt("mechanismArtifactDigest"))&&built.equals(ub.opt("recoverablePredecessorArtifactDigest"))
                &&Boolean.TRUE.equals(ub.opt("actualEvaluationEstablished"))&&Boolean.FALSE.equals(ub.opt("historicalValuesRetained"))&&Boolean.FALSE.equals(ub.opt("externalEffectsAuthorized"))&&NexusLibraryProtocol.sha(unified.optString("digest")))row.put("actualUnifiedExperienceOutcome",unified);
            JSONObject migration=tx.optJSONObject("actualSourceMechanismMigration");
            if(migration!=null&&"novel-source-defined-qualified-operator-composition".equals(tx.optString("actualOwnedSourceConstructionRoute"))&&NexusLibraryProtocol.sha(migration.optString("actualCanonicalComposedGraphIdentity"))&&NexusLibraryProtocol.sha(migration.optString("actualOriginalTypedCallableSignatureDigest"))){
                // The exact actually assessed candidate transport owns this
                // graph identity. Never reopen or pass prior oracle values.
                JSONObject proof=new JSONObject();for(String key:new String[]{"actualCanonicalComposedGraphIdentity","actualOriginalTypedCallableSignatureDigest","actualOriginalSourceCallable","actualOriginalSourceFile"})proof.put(key,migration.get(key));row.put("actualSourceMechanismMigrationIdentity",proof);
            }
            row.put("actualCandidateChangedSourcePins",changePins).put("profiles",profiles).put("cases",cases).put("continuity",continuity).put("addedSourceCoverageFailures",added);
            chain.put(row);JSONObject prior=originalScope.optJSONObject("upgradeRevisionBasis");
            if(prior==null){rootObjective=originalScope.getString("originalObjective");break;}
            if(!tx.optString("priorCandidateTransport").equals(prior.getString("priorCandidateTransport")))throw new SecurityException("Evolution edge failed exact source transport binding.");
            id=prior.getString("assessmentTaskId");digest=prior.getString("assessmentResultPin");
        }
        JSONObject out=new JSONObject().put("schema","asterion.control.actual-source-upgrade-lineage/1").put("actualOriginalBuiltSourceIdentity",base).put("originalOwnerObjective",rootObjective).put("latestToEarliest",chain).put("allLinkedActualRecordsRevalidated",true);
        return out.put("digest",pin(out));
    }
    static JSONObject review(Context app,ControlCognitiveTasks tasks,String assessmentId,String assessmentResultPin,ControlNativeCognition.Kernel call)throws Exception{
        Origin original=origin(tasks,assessmentId,assessmentResultPin);JSONObject ancestry=lineage(tasks,assessmentId,assessmentResultPin);
        JSONObject request=new JSONObject().put("operation","cognition.integration.self_evolution.discover_upgrade_failure")
            .put("actualAssessment",original.assessment).put("candidateTransaction",original.candidate)
            .put("assessmentResultPin",assessmentResultPin).put("sourceCandidateResultPin",original.candidatePin).put("actualEvolutionLineage",ancestry);
        android.app.ActivityManager manager=app.getSystemService(android.app.ActivityManager.class);
        android.app.ActivityManager.MemoryInfo measured=new android.app.ActivityManager.MemoryInfo();
        if(manager==null)throw new IllegalStateException("Current physical memory is unavailable for native source investigation.");
        manager.getMemoryInfo(measured);
        long usable=Math.max(0,measured.availMem-Math.max(0,measured.threshold));
        long nativeGrant=usable/4;
        long sourceBytes=request.toString().getBytes(StandardCharsets.UTF_8).length;
        if(measured.lowMemory||sourceBytes>nativeGrant/8)throw new IllegalStateException("Actual original source investigation needs more currently available device memory.");
        // Resource expenditure follows the size of the exact source and
        // actual retained outcome cohort. No historical revision-count cap.
        long work=Math.min(nativeGrant*2,Math.max(2_000_000L,sourceBytes*96L));
        request.put("grant",new JSONObject().put("memoryBytes",nativeGrant).put("primitiveWork",work));
        JSONObject proposal=call.call(request);
        Origin current=origin(tasks,assessmentId,assessmentResultPin);
        if(!pin(original.assessment).equals(pin(current.assessment))||!pin(original.candidate).equals(pin(current.candidate))
            ||!Boolean.FALSE.equals(proposal.opt("externalEffectsAuthorized")))
            throw new SecurityException("Original worker diagnostic or source candidate changed.");
        JSONObject body=proposal.getJSONObject("body"),archive=ControlSelfSource.scope(app);
        if(!archive.getString("archiveIdentity").equals(body.getString("actualBuiltSourceIdentity")))
            throw new SecurityException("Original installed baseline archive changed.");
        JSONObject longitudinal=body.optJSONObject("actualLongitudinalEvolutionObservations");boolean persistentFailure=false;
        JSONArray longitudinalRows=longitudinal==null?null:longitudinal.optJSONArray("actualComparablePriorOutcomes");
        for(int i=0;longitudinalRows!=null&&i<longitudinalRows.length();i++)if(longitudinalRows.getJSONObject(i).optInt("consecutiveActuallyObservedFailures",0)>1){persistentFailure=true;break;}
        JSONObject basis=new JSONObject().put("schema",SCHEMA).put("assessmentTaskId",assessmentId)
            .put("assessmentResultPin",assessmentResultPin).put("originalCandidateTaskId",original.candidateId)
            .put("originalCandidateResultPin",original.candidatePin).put("originalCandidateTransactionDigest",original.candidate.getString("digest"))
            .put("actualBuiltSourceScopePin",pin(archive)).put("actualWorkerReceiptSha256",body.getString("actualWorkerReceiptSha256"))
            .put("priorCandidateTransport",body.getString("priorCandidateTransport")).put("revisionProposalDigest",proposal.getString("digest"))
            .put("revisionObjectiveSha256",sha(body.getString("revisionObjective"))).put("actualEvolutionLineageDigest",ancestry.getString("digest")).put("originalOwnerObjectiveSha256",sha(ancestry.getString("originalOwnerObjective"))).put("actualPersistentComparableFailureObserved",persistentFailure).put("diagnosticTextRetainedInBasis",false)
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
        if(basis.has("actualEvolutionLineageDigest")){
            JSONObject ancestry=lineage(tasks,basis.getString("assessmentTaskId"),basis.getString("assessmentResultPin"));
            if(!basis.getString("actualEvolutionLineageDigest").equals(ancestry.getString("digest"))||!basis.getString("originalOwnerObjectiveSha256").equals(sha(ancestry.getString("originalOwnerObjective"))))throw new SecurityException("Retained evolution ancestry changed.");
        }
        return original.candidate;
    }
    /** Provide only authenticated prior route/transport outcomes, not prior
     * acceptance values or transcript instructions, to native construction. */
    static JSONObject constructionHistory(ControlCognitiveTasks tasks,JSONObject basis)throws Exception{
        JSONObject history=lineage(tasks,basis.getString("assessmentTaskId"),basis.getString("assessmentResultPin"));
        JSONArray source=history.getJSONArray("latestToEarliest"),routes=new JSONArray(),images=new JSONArray(),jointImages=new JSONArray();
        for(int i=0;i<source.length();i++){JSONObject row=source.getJSONObject(i);
            JSONObject route=new JSONObject().put("candidateTransport",row.getString("candidateTransport")).put("actualOwnedSourceConstructionRoute",row.getString("actualOwnedSourceConstructionRoute")).put("workerReceiptSha256",row.getString("workerReceiptSha256"))
                .put("actualCandidateChangedSourcePins",row.getJSONObject("actualCandidateChangedSourcePins")).put("profiles",row.getJSONArray("profiles")).put("cases",row.getJSONArray("cases")).put("continuity",row.getJSONArray("continuity")).put("addedSourceCoverageFailures",row.getJSONArray("addedSourceCoverageFailures"));
            JSONObject unified=row.optJSONObject("actualUnifiedExperienceOutcome");if(unified!=null)route.put("actualUnifiedExperienceOutcome",unified);JSONObject migration=row.optJSONObject("actualSourceMechanismMigrationIdentity");if(migration!=null)route.put("actualSourceMechanismMigrationIdentity",migration);routes.put(route);
        }
        // Only transport exact source bytes for isolated one-file historical
        // changes. Native independently compares the observed outcomes and
        // refuses to recreate any previously failed complete transport.
        Runtime runtime=Runtime.getRuntime();long heapAvailable=Math.max(0,runtime.maxMemory()-(runtime.totalMemory()-runtime.freeMemory()));long retainedBytes=0;
        for(int i=0;i+1<source.length();i++){
            JSONObject newer=source.getJSONObject(i),older=source.getJSONObject(i+1),np=newer.getJSONObject("actualCandidateChangedSourcePins"),op=older.getJSONObject("actualCandidateChangedSourcePins");
            java.util.TreeSet<String> paths=new java.util.TreeSet<>();np.keys().forEachRemaining(paths::add);op.keys().forEachRemaining(paths::add);
            String difference=null;boolean multiple=false;
            for(String path:paths){JSONObject n=np.optJSONObject(path),o=op.optJSONObject(path);Object original=n!=null?n.opt("beforeSha256"):o.opt("beforeSha256");
                if(n!=null&&o!=null&&!java.util.Objects.equals(n.opt("beforeSha256"),o.opt("beforeSha256")))throw new SecurityException("Original source baseline differs in evolution ancestry.");
                Object current=n!=null?n.opt("afterSha256"):original,prior=o!=null?o.opt("afterSha256"):original;
                if(!java.util.Objects.equals(current,prior)){if(difference!=null){multiple=true;break;}difference=path;}}
            if(multiple||difference==null||!difference.startsWith("native/control-")||!difference.contains("/src/")||!difference.endsWith(".rs")||difference.endsWith("/independent_intelligence_suite.rs")||difference.contains("/tests/"))continue;
            JSONObject now=np.optJSONObject(difference),old=op.optJSONObject(difference);
            if(now==null||old==null&&now.isNull("beforeSha256"))continue;
            Origin witness=old!=null?origin(tasks,older.getString("assessmentTaskId"),older.getString("assessmentResultPin")):origin(tasks,newer.getString("assessmentTaskId"),newer.getString("assessmentResultPin"));
            JSONArray tx=witness.candidate.getJSONObject("body").getJSONArray("exactChangedFileTransaction");
            for(int j=0;j<tx.length();j++){JSONObject file=tx.getJSONObject(j);if(!difference.equals(file.getString("path")))continue;
                String priorSource=file.getString(old!=null?"afterSource":"beforeSource"),priorPin=file.getString(old!=null?"afterSha256":"beforeSha256");
                long bytes=priorSource.getBytes(StandardCharsets.UTF_8).length;if(bytes>Math.max(0,heapAvailable/8-retainedBytes))break;
                if(!sha(priorSource).equals(priorPin))throw new SecurityException("Earlier exact source image changed.");
                images.put(new JSONObject().put("edgeIndex",i).put("path",difference).put("newerSha256",now.getString("afterSha256")).put("olderSha256",priorPin).put("olderSource",priorSource));retainedBytes+=bytes;break;
            }
        }
        // Open complete historical source-change edges, not just one-file
        // changes. Both exact images are necessary to isolate changed
        // declarations without undoing unrelated intervening source work.
        // Partial memory admission is explicitly excluded from the native
        // dependency closure; the encrypted Work records remain available.
        boolean jointCoverageComplete=true;
        for(int i=0;i+1<source.length();i++){
            JSONObject newer=source.getJSONObject(i),older=source.getJSONObject(i+1),np=newer.getJSONObject("actualCandidateChangedSourcePins"),op=older.getJSONObject("actualCandidateChangedSourcePins");
            java.util.TreeSet<String> paths=new java.util.TreeSet<>();np.keys().forEachRemaining(paths::add);op.keys().forEachRemaining(paths::add);
            java.util.TreeSet<String> changed=new java.util.TreeSet<>();for(String p:paths){JSONObject n=np.optJSONObject(p),o=op.optJSONObject(p);Object base=n!=null?n.opt("beforeSha256"):o.opt("beforeSha256");if(n!=null&&o!=null&&!java.util.Objects.equals(n.opt("beforeSha256"),o.opt("beforeSha256")))throw new SecurityException("Original source baseline differs in joint evolution ancestry.");Object x=n==null?base:n.opt("afterSha256"),y=o==null?base:o.opt("afterSha256");if(!java.util.Objects.equals(x,y))changed.add(p);}
            if(changed.isEmpty())continue;
            Origin nOrigin=origin(tasks,newer.getString("assessmentTaskId"),newer.getString("assessmentResultPin")),oOrigin=origin(tasks,older.getString("assessmentTaskId"),older.getString("assessmentResultPin"));
            JSONArray nt=nOrigin.candidate.getJSONObject("body").getJSONArray("exactChangedFileTransaction"),ot=oOrigin.candidate.getJSONObject("body").getJSONArray("exactChangedFileTransaction"),edge=new JSONArray();
            long edgeBytes=0;boolean complete=true;
            for(String p:changed){
                if(!p.startsWith("native/control-")||!p.contains("/src/")||!p.endsWith(".rs")||p.endsWith("/independent_intelligence_suite.rs")||p.contains("/tests/")){complete=false;break;}
                JSONObject n=null,o=null;for(int j=0;j<nt.length();j++)if(p.equals(nt.getJSONObject(j).opt("path")))n=nt.getJSONObject(j);for(int j=0;j<ot.length();j++)if(p.equals(ot.getJSONObject(j).opt("path")))o=ot.getJSONObject(j);
                JSONObject ns=n==null?o:n,os=o==null?n:o;String nf=n==null?"beforeSource":"afterSource",of=o==null?"beforeSource":"afterSource";
                if(ns==null||os==null||ns.isNull(nf)||os.isNull(of)){complete=false;break;}
                String next=ns.getString(nf),prior=os.getString(of),nextPin=ns.getString(n==null?"beforeSha256":"afterSha256"),priorPin=os.getString(o==null?"beforeSha256":"afterSha256");
                if(!sha(next).equals(nextPin)||!sha(prior).equals(priorPin))throw new SecurityException("Exact historical declaration preimage changed.");
                long cost=(long)next.getBytes(StandardCharsets.UTF_8).length+prior.getBytes(StandardCharsets.UTF_8).length;
                if(cost>Math.max(0,heapAvailable/8-retainedBytes-edgeBytes)){complete=false;break;}edgeBytes+=cost;
                edge.put(new JSONObject().put("path",p).put("newerSha256",nextPin).put("olderSha256",priorPin).put("newerSource",next).put("olderSource",prior));
            }
            if(!complete||edge.length()!=changed.size()){jointCoverageComplete=false;continue;}
            retainedBytes+=edgeBytes;jointImages.put(new JSONObject().put("edgeIndex",i).put("actualCompleteChangedSourcePaths",new JSONArray(changed)).put("actualExactDifferentialSourceImages",edge));
        }
        JSONObject originalFailureScope=null;
        JSONObject first=source.getJSONObject(source.length()-1);
        Origin originalOwnerCandidate=origin(tasks,first.getString("assessmentTaskId"),first.getString("assessmentResultPin"));
        JSONObject firstRequest=tasks.task(originalOwnerCandidate.candidateId()).getJSONObject("request"),firstScope=firstRequest.getJSONObject("reviewedSelfSourceObjective"),failure=firstScope.optJSONObject("failureBasis");
        if(failure!=null&&failure.optJSONArray("actualNativeFailureComponentWitnesses")!=null){
            originalFailureScope=new JSONObject().put("actualOriginalCandidateTaskId",originalOwnerCandidate.candidateId()).put("actualOriginalCandidateResultPin",originalOwnerCandidate.candidatePin())
                .put("actualOriginalOwnerScopePin",pin(firstScope)).put("actualOriginalFailureBasisPin",pin(failure)).put("actualOriginalRepairObjectiveDigest",failure.getString("repairObjectiveSha256"))
                .put("actualOriginalFailureComponentWitnesses",failure.getJSONArray("actualNativeFailureComponentWitnesses"))
                .put("actualOriginalOwnerObjective",history.getString("originalOwnerObjective")).put("actualOriginalFailureBasisWorkLeaseRevalidated",true).put("externalEffectsAuthorized",false);
        }
        return new JSONObject().put("schema","asterion.control.actual-owned-source-construction-history/1").put("actualOriginalFailureComponentScope",originalFailureScope==null?JSONObject.NULL:originalFailureScope).put("lineageDigest",history.getString("digest")).put("actualOriginalBuiltSourceIdentity",history.getString("actualOriginalBuiltSourceIdentity")).put("latestToEarliest",routes).put("actualDifferentialSourceImages",images).put("actualJointDifferentialSourceImages",jointImages).put("actualJointSourceImageTransportComplete",jointCoverageComplete).put("actualPersistentComparableFailureObserved",basis.optBoolean("actualPersistentComparableFailureObserved",false)).put("allLinkedActualRecordsRevalidated",true);
    }
    /** Actual prior failed compiler evidence from an authenticated paired
     * worker assessment. Diagnostics are supplied as source data only; the
     * current isolated candidate has already been reconstructed from exact
     * preimages and transport. They cannot authorize commands or installation. */
    static JSONObject compilerObservation(ControlCognitiveTasks tasks,JSONObject basis)throws Exception{
        Origin original=origin(tasks,basis.getString("assessmentTaskId"),basis.getString("assessmentResultPin"));
        JSONArray failures=original.assessment.optJSONArray("actualOutstandingWorkerDiagnostics"),selected=new JSONArray();
        for(int i=0;failures!=null&&i<failures.length();i++){
            JSONObject row=failures.getJSONObject(i);String profile=row.getString("verificationProfile"),text=row.optString("originalCandidateDiagnosticText","");
            if(!"reviewed-locked-offline-rust-integration-v1".equals(profile)||text.isBlank()||text.length()>65536)continue;
            if(!basis.getString("priorCandidateTransport").equals(row.optString("sourceUpgradeTransport"))||row.getInt("actualCandidateExitCode")==0)throw new SecurityException("Previous actual compiler candidate identity changed.");
            selected.put(new JSONObject().put("verificationProfile",profile).put("actualCandidateExitCode",row.getInt("actualCandidateExitCode")).put("originalCandidateDiagnosticText",text).put("diagnosticTextSha256",sha(text)));
        }
        if(selected.length()==0)return null;
        return new JSONObject().put("schema","asterion.control.actual-owned-rust-compiler-failure-observation/1").put("actualBuiltSourceIdentity",original.assessment.getString("actualBuiltSourceIdentity"))
            .put("priorCandidateTransport",basis.getString("priorCandidateTransport")).put("actualWorkerReceiptSha256",original.assessment.getString("actualWorkerReceiptSha256"))
            .put("actualObservedFailures",selected).put("exactPairedWorkerFailureRevalidated",true).put("externalEffectsAuthorized",false);
    }
    static boolean repeatsFailedTransport(ControlCognitiveTasks tasks,JSONObject basis,String transport)throws Exception{
        JSONArray rows=lineage(tasks,basis.getString("assessmentTaskId"),basis.getString("assessmentResultPin")).getJSONArray("latestToEarliest");
        for(int i=0;i<rows.length();i++)if(transport.equals(rows.getJSONObject(i).getString("candidateTransport")))return true;
        return false;
    }
    /** Apply only the exact old candidate transaction to a fresh read of
     * the original installed baseline. Never touch the actual source tree. */
    static JSONObject candidateSnapshot(JSONObject originalSnapshot,JSONObject transaction)throws Exception{
        JSONObject body=transaction.getJSONObject("body");
        if(!pin(body).equals(transaction.getString("digest"))||
            !originalSnapshot.getString("revision").equals(body.getString("actualBaseBuiltSourceIdentity"))||body.has("actualBaseBuiltAssetInventorySha256")&&!originalSnapshot.optString("actualBuiltAssetInventorySha256").equals(body.optString("actualBaseBuiltAssetInventorySha256")))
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
