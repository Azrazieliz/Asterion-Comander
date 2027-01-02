package com.asterion.control;

import org.json.JSONArray;
import org.json.JSONObject;
import java.io.File;
import java.io.IOException;
import java.nio.channels.FileChannel;
import java.nio.channels.FileLock;
import java.nio.channels.OverlappingFileLockException;
import java.nio.charset.StandardCharsets;
import java.nio.file.AtomicMoveNotSupportedException;
import java.nio.file.Files;
import java.nio.file.StandardCopyOption;
import java.nio.file.StandardOpenOption;
import java.security.MessageDigest;
import java.util.ArrayList;
import java.util.Comparator;
import java.util.HashMap;
import java.util.HashSet;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;
import java.util.Set;
import java.util.UUID;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;
import java.util.concurrent.ThreadFactory;

/** Durable dependency-aware parallel execution for typed Control mechanisms.
 * The trusted host supplies computation, grants and encryption. There is no
 * shell launcher, wall-clock task timeout or invented progress. A requested
 * pause/cancel is distinct from acknowledgement by the actual running worker.
 * Uncertain effects require independent reconciliation before any replay.
 */
public final class ControlCognitiveTasks implements AutoCloseable {
    public interface Codec{byte[] seal(byte[] plaintext)throws Exception;byte[] open(byte[] ciphertext)throws Exception;}
    public interface Handler{JSONObject execute(JSONObject request,Execution execution)throws Exception;}
    public interface ReceiptVerifier{boolean verify(JSONObject request,JSONObject receipt)throws Exception;}
    public interface RetentionVerifier{boolean mayRetain(JSONObject task,String deletedConversation)throws Exception;}
    public interface MemoryEstimator{/** Upper reservation, or -1 when unknown. */long estimate(JSONObject request)throws Exception;}
    private interface Change{void apply()throws Exception;}
    private static final String SCHEMA="asterion.control.cognitive-tasks/1";
    private static final String DELETED_INPUT="dependency_input_deleted";
    private static final String RESOURCE_RENEWAL_SCHEMA="asterion.control.resource-renewal/1";
    private static final Set<String> RENEWABLE_GRANT_FIELDS=Set.of("work","steps","transitions","executionSteps","primitiveWork","memoryBytes","modelTurns");
    private static final Set<String> EVIDENCE_FIELDS=Set.of("sourceId","source_id","source","sourceRoot","sources","source_ids","sourceRoots","sourceDependencies","sourceWork","sourceWorks","source_roots","source_works","evidence","utteranceSource","native_evidence_records","priorRecord","contextRecordId","predecessorContextRecord","record_ids","recordIds","revokedEvidenceRoot");
    private final File directory,stateFile;
    private final Handler handler;
    private final Codec codec;
    private final ExecutorService workers;
    private final FileChannel leaseChannel;
    private final FileLock lease;
    private final LinkedHashMap<String,JSONObject> tasks=new LinkedHashMap<>();
    private final Map<String,Execution> active=new HashMap<>();
    private final Set<String> revokedConversations=new HashSet<>();
    private final Set<String> revokedEvidenceDigests=new HashSet<>();
    // Small opaque admission tombstones only; deleting a Work result must
    // not let a disconnected preference receipt recreate its old job.
    private final Set<String> nexusInvestigationAdmissions=new HashSet<>();
    synchronized boolean nexusInvestigationAdmitted(String id){return nexusInvestigationAdmissions.contains(id);}
    /** Derived index of immutable settled pure computation receipts. Keep
     * only weak references to the original owner objects and opaque hashes;
     * every lookup still checks status, scope and current revocation. */
    private record ReviewedReceiptIndex(java.lang.ref.WeakReference<JSONObject> request,
        java.lang.ref.WeakReference<JSONObject> result,String digest,Set<String> evidenceDigests){}
    private final Map<String,ReviewedReceiptIndex> reviewedReceiptIndexes=new HashMap<>();

    private JSONObject health=new JSONObject();
    private int workerLimit=Math.max(1,Runtime.getRuntime().availableProcessors()-1);
    private long revision,dispatchTurn;
    private boolean closed,leaseReleased,executionAvailable,automaticResourceRenewal;
    private String persistenceProblem="";
    private boolean retryableWrite;
    private Runnable storageWake;
    private byte[] lastSealDigest;
    private volatile Runnable observer;
    private volatile ReceiptVerifier receiptVerifier;
    private volatile RetentionVerifier retentionVerifier;
    private volatile MemoryEstimator memoryEstimator;

    public ControlCognitiveTasks(File directory,Handler handler,Codec codec)throws Exception{
        if(directory==null||handler==null||codec==null)throw new IllegalArgumentException("directory_handler_codec_required");
        this.directory=directory.getCanonicalFile();this.handler=handler;this.codec=codec;
        if(!this.directory.isDirectory()&&!this.directory.mkdirs())throw new IOException("task_directory_unavailable");
        stateFile=new File(this.directory,"cognitive-tasks.sealed");
        leaseChannel=FileChannel.open(new File(this.directory,"cognitive-tasks.lock").toPath(),StandardOpenOption.CREATE,StandardOpenOption.WRITE);
        FileLock acquired=null;
        try{acquired=leaseChannel.tryLock();}catch(OverlappingFileLockException held){leaseChannel.close();throw new IOException("task_store_already_open",held);}
        if(acquired==null){leaseChannel.close();throw new IOException("task_store_already_open");}lease=acquired;
        ThreadFactory factory=work->{Thread thread=new Thread(work,"ControlCognitiveWorker");thread.setDaemon(true);return thread;};
        workers=Executors.newCachedThreadPool(factory);
        try{
            if(stateFile.exists())readState(Files.readAllBytes(stateFile.toPath()));
            File pending=new File(this.directory,"cognitive-tasks.pending");
            if(pending.exists()&&!pending.delete())throw new IOException("stale_task_transaction_unremovable");
            boolean recovered=false;Set<String> retiring=new HashSet<>();
            for(java.util.Iterator<JSONObject> iterator=tasks.values().iterator();iterator.hasNext();){
                JSONObject task=iterator.next();
                if(task.optBoolean("deletionPending",false)){
                    retiring.add(task.getString("id"));iterator.remove();recovered=true;continue;
                }
                if(demoteLegacyCompletion(task))recovered=true;
                if("blocked".equals(task.opt("status"))&&!task.has("result")&&nativeCheckpointRejection(task,task.optString("blockKind"))){
                    // Old journals could already be waiting on a rejected cursor
                    // without any terminal diagnostic for the live surface.
                    blockInvalid(task,task.optString("blockKind"),System.currentTimeMillis());recovered=true;
                }
                if(task.has("retainedInputs")){
                    // A legacy child grant was not an independent grant for
                    // copies of removed source records, even if they had data.
                    JSONArray old=task.optJSONArray("retainedInputs");task.remove("retainedInputs");
                    if(old==null||old.length()>0)revokeInput(task,false,uncertainInput(task));
                    recovered=true;
                }
                if("running".equals(task.optString("status"))){recoverInterrupted(task,"process_interrupted");recovered=true;}
            }
            // Older hosts could accept a late dependency while its input was
            // waiting for a stop acknowledgement. Only detach edges proven
            // by this same sealed snapshot; graph validation remains strict.
            if(!retiring.isEmpty())for(JSONObject task:tasks.values()){
                if(detachDependencies(task,retiring))revokeInput(task,false,uncertainInput(task));
            }
            if(recovered)persistLocked();
        }catch(Exception failure){workers.shutdownNow();lease.release();leaseChannel.close();throw failure;}
        // Opening private state is not authority to start recovered work.
    }
    public void setObserver(Runnable observer){this.observer=observer;}
    synchronized void setStorageWake(Runnable wake){storageWake=wake;}
    synchronized boolean storageBlocked(){return !persistenceProblem.isEmpty();}
    synchronized boolean transientWritePending(){return !closed&&retryableWrite&&storageBlocked()&&active.isEmpty();}
    public synchronized void setReceiptVerifier(ReceiptVerifier verifier){receiptVerifier=verifier;}
    public synchronized void setRetentionVerifier(RetentionVerifier verifier){retentionVerifier=verifier;}
    public void setMemoryEstimator(MemoryEstimator estimator){memoryEstimator=estimator;}
    /** Host policy, never a request-supplied permission or task lifetime limit. */
    public void setAutomaticResourceRenewal(boolean enabled)throws Exception{
        synchronized(this){ensureOpen();automaticResourceRenewal=enabled;scheduleLocked();}changed();
    }
    public void start()throws Exception{synchronized(this){ensureOpen();scheduleLocked();}changed();}
    public void setExecutionAvailable(boolean available)throws Exception{
        synchronized(this){
            ensureOpen();executionAvailable=available;
            for(JSONObject task:tasks.values()){
                String id=task.getString("id");
                if(!available&&active.containsKey(id)&&task.optBoolean("replaySafe",false)&&task.optString("requestedControl","").isEmpty())
                    mutateLocked(()->task.put("requestedControl","suspend").put("reason","host_suspension_requested"));
                if(available&&"paused".equals(task.optString("status"))&&"host_suspended".equals(task.optString("reason")))
                    mutateLocked(()->task.put("status","queued").put("reason","host_available"));
            }
            scheduleLocked();
        }changed();
    }
    private enum ContinuationClaim{
        GOAL("reviewedGoalContinuationChild","reviewedGoalContinuationTaskId","reviewedGoalContinuationResultDigest"),
        WORKFLOW("reviewedWorkflowLearningChild","reviewedWorkflowAnchorTaskId","reviewedWorkflowAnchorResultDigest"),
        DRAFT("reviewedDraftContinuationChild","reviewedDraftParentTaskId","reviewedDraftParentResultDigest");
        final String marker,parent,digest;
        ContinuationClaim(String marker,String parent,String digest){this.marker=marker;this.parent=parent;this.digest=digest;}
    }
    public JSONObject submit(JSONObject specification)throws Exception{return submit(specification,null,null,ContinuationClaim.GOAL);}
    JSONObject submitReviewedGoalContinuation(JSONObject specification,String parentId,String parentDigest)throws Exception{
        return submit(specification,parentId,parentDigest,ContinuationClaim.GOAL);
    }
    JSONObject submitReviewedWorkflowCandidate(JSONObject specification,String parentId,String parentDigest)throws Exception{
        return submit(specification,parentId,parentDigest,ContinuationClaim.WORKFLOW);
    }
    JSONObject submitReviewedDraftContinuation(JSONObject specification,String parentId,String parentDigest)throws Exception{
        return submit(specification,parentId,parentDigest,ContinuationClaim.DRAFT);
    }
    private JSONObject submit(JSONObject specification,String continuationParent,String continuationDigest,ContinuationClaim claim)throws Exception{
        JSONObject result;
        synchronized(this){
            ensureOpen();if(specification==null)throw new IllegalArgumentException("task_specification_required");
            JSONObject spec=copy(specification);String id=spec.optString("id",UUID.randomUUID().toString());requireIdentifier(id);
            if(tasks.containsKey(id)||nexusInvestigationAdmissions.contains(id))throw new IllegalArgumentException("task_id_already_exists");
            String objective=spec.optString("objective","").trim();JSONObject request=spec.optJSONObject("request");
            if(objective.isEmpty()||request==null)throw new IllegalArgumentException("objective_and_typed_request_required");
            JSONObject continuationTask=continuationParent==null?null:requireTask(continuationParent);
            String marker=claim.marker,parentField=claim.parent,digestField=claim.digest;
            for(ContinuationClaim possible:ContinuationClaim.values()){
                if(request.has(possible.parent)||request.has(possible.digest)){
                    if(continuationTask==null)throw new SecurityException("reviewed_continuation_requires_host_claim");
                    if(possible!=claim)throw new SecurityException("reviewed_continuation_claim_kind_changed");
                }
            }
            if(continuationTask!=null){
                JSONObject prior=continuationTask.optJSONObject("result");
                if(prior==null||!java.util.Set.of("completed","blocked").contains(continuationTask.optString("status"))||active.containsKey(continuationParent)||
                    continuationTask.optBoolean("deletionPending",false)||!continuationTask.optString("requestedControl","").isEmpty()||
                    !continuationParent.equals(request.opt(parentField))||
                    !continuationDigest.equals(request.opt(digestField))||
                    !continuationDigest.equals(requestSha256(prior))||continuationTask.has(marker)||
                    claim==ContinuationClaim.WORKFLOW&&!workflowScopeMatches(continuationTask,request)||
                    claim==ContinuationClaim.DRAFT&&!draftScopeMatches(continuationTask,request))
                    throw new SecurityException("reviewed_goal_continuation_already_claimed_or_changed");
            }
            String operation=request.optString("operation",request.optString("op","")).trim();
            if(operation.isEmpty())throw new IllegalArgumentException("typed_operation_required");
            boolean nexusAdmission=spec.has("nexusInvestigationAdmission");
            if(nexusAdmission&&(!id.equals(spec.opt("nexusInvestigationAdmission"))||!java.util.UUID.fromString(id).toString().equals(id)||
                !ControlRepositoryAcquisition.OBJECTIVE_REPAIR_OPERATION.equals(operation)||!Boolean.TRUE.equals(request.opt("ownerRepositoryPermission"))))
                throw new SecurityException("exact_nexus_investigation_admission_required");
            JSONArray dependencies=stringSet(spec.optJSONArray("dependencies"),"dependency");
            for(int i=0;i<dependencies.length();i++){
                String dependency=dependencies.getString(i);JSONObject parent=tasks.get(dependency);
                if(dependency.equals(id)||parent==null)throw new IllegalArgumentException("unknown_or_cyclic_dependency");
                // A retiring row only awaits a stop acknowledgement. Its output can
                // never be acquired and its identity will disappear at exit.
                if(parent.optBoolean("deletionPending",false))throw new IllegalArgumentException(DELETED_INPUT);
            }
            JSONArray resources=stringSet(spec.optJSONArray("resources"),"resource");
            long memory=spec.has("memoryBytes")?spec.getLong("memoryBytes"):-1;
            if(memory<0&&spec.has("memoryBytes"))throw new IllegalArgumentException("negative_memory_reservation");
            JSONArray conversations=conversationSources(spec,request);
            for(int i=0;i<conversations.length();i++)if(revokedConversations.contains(conversations.getString(i)))throw new IllegalArgumentException("conversation_was_deleted");
            requireEvidenceAvailable(request);
            long now=System.currentTimeMillis();
            JSONObject task=new JSONObject().put("id",id).put("objective",objective).put("request",request).put("operation",operation)
                .put("dependencies",dependencies).put("resources",resources).put("replaySafe",spec.optBoolean("replaySafe",false))
                .put("priority",spec.optInt("priority",0)).put("memoryBytes",memory).put("memoryKnown",memory>=0)
                .put("foreground",spec.optBoolean("foreground",false)).put("difficulty",spec.optDouble("difficulty",1))
                .put("uncertainty",spec.optDouble("uncertainty",1)).put("consequence",spec.optDouble("consequence",1))
                .put("status","queued").put("reason","ready").put("createdAt",now).put("updatedAt",now)
                .put("checkpoint",new JSONObject()).put("attempts",0).put("requestedControl","").put("conversationSources",conversations);
            if(spec.has("effort"))task.put("effort",spec.getString("effort"));
            if(spec.has("conversationId"))task.put("conversationId",spec.getString("conversationId"));
            if(!spec.optString("retentionAuthority","").isBlank())task.put("retentionAuthority",spec.getString("retentionAuthority"));
            // The parent claim and successor insertion are one durable
            // mutation. Cancellation or deletion of that child cannot cause
            // automatic re-creation on a later service wake.
            mutateLocked(()->{tasks.put(id,task);if(nexusAdmission)nexusInvestigationAdmissions.add(id);if(continuationTask!=null)continuationTask.put(marker,id);});
            scheduleLocked();result=publicTask(tasks.get(id));
        }changed();return result;
    }
    private static boolean draftScopeMatches(JSONObject anchor,JSONObject candidate)throws Exception{
        JSONObject prior=anchor.optJSONObject("request"),result=anchor.optJSONObject("result");
        if(prior==null||result==null||!Boolean.TRUE.equals(prior.opt("reviewedDraftContinuationAuthorized"))||
            !Boolean.TRUE.equals(result.opt("complete"))||!Boolean.FALSE.equals(result.opt("externalEffectsAuthorized"))||
            !Boolean.FALSE.equals(result.opt("publicationAuthorized"))||
            !java.util.Objects.equals(prior.opt("project"),candidate.opt("project"))||
            !java.util.Objects.equals(prior.opt("repositoryId"),candidate.opt("repositoryId")))return false;
        String id=anchor.getString("id"),digest=requestSha256(result);
        if(ControlRepositoryAcquisition.MAINTENANCE_OPERATION.equals(prior.opt("operation"))){
            return ControlRepositoryAcquisition.ASSEMBLY_OPERATION.equals(candidate.opt("operation"))&&
                "maintenance-assessment-completed".equals(result.opt("state"))&&result.optInt("assessedRevisionProposals",0)>0&&
                Boolean.TRUE.equals(candidate.opt("reviewedDraftContinuationAuthorized"))&&id.equals(candidate.opt("maintenanceTaskId"))&&digest.equals(candidate.opt("maintenanceResultDigest"))&&
                java.util.Objects.equals(prior.opt("repositoryRevision"),candidate.opt("repositoryRevision"))&&
                java.util.Objects.equals(prior.opt("indexedFromTaskId"),candidate.opt("indexedFromTaskId"))&&
                java.util.Objects.equals(prior.opt("retainedIndexDigest"),candidate.opt("retainedIndexDigest"))&&
                requestSha256(new JSONObject().put("v",prior.getJSONArray("repositoryReferences"))).equals(requestSha256(new JSONObject().put("v",candidate.getJSONArray("repositoryReferences"))));
        }
        JSONObject draft=result.optJSONObject("draft");
        return ControlRepositoryAcquisition.ASSEMBLY_OPERATION.equals(prior.opt("operation"))&&ControlRepositoryAcquisition.OPERATION.equals(candidate.opt("operation"))&&
            "draft-contracts-assessed".equals(result.opt("state"))&&Boolean.TRUE.equals(result.opt("compatibilityChecksPassed"))&&
            Boolean.FALSE.equals(result.opt("originalSnapshotModified"))&&draft!=null&&
            !candidate.has("reviewedDraftContinuationAuthorized")&&id.equals(candidate.opt("draftAssemblyTaskId"))&&digest.equals(candidate.opt("draftAssemblyResultDigest"))&&
            java.util.Objects.equals(prior.opt("repositoryRevision"),candidate.opt("draftBaseRepositoryRevision"))&&
            java.util.Objects.equals(draft.opt("revision"),candidate.opt("repositoryRevision"));
    }
    synchronized JSONArray reviewedDraftContinuationCandidates()throws Exception{
        JSONArray rows=new JSONArray();
        for(JSONObject task:tasks.values()){
            JSONObject request=task.optJSONObject("request"),result=task.optJSONObject("result");
            if(request==null||result==null||!Boolean.TRUE.equals(request.opt("reviewedDraftContinuationAuthorized"))||
                !Set.of(ControlRepositoryAcquisition.MAINTENANCE_OPERATION,ControlRepositoryAcquisition.ASSEMBLY_OPERATION).contains(request.optString("operation"))||
                !Set.of("completed","blocked").contains(task.optString("status"))||active.containsKey(task.optString("id"))||
                task.optBoolean("deletionPending",false)||!task.optString("requestedControl","").isEmpty()||
                task.has("reviewedDraftContinuationChild")||task.has("reviewedDraftContinuationStopped")||!Boolean.TRUE.equals(result.opt("complete")))continue;
            rows.put(new JSONObject().put("id",task.getString("id")).put("digest",requestSha256(result)));
        }
        return rows;
    }
    void markReviewedDraftContinuationStopped(String id,String digest,String reason)throws Exception{
        synchronized(this){
            JSONObject task=requireTask(id),request=task.getJSONObject("request"),result=task.optJSONObject("result");
            if(!Boolean.TRUE.equals(request.opt("reviewedDraftContinuationAuthorized"))||result==null||!digest.equals(requestSha256(result))||
                !Set.of("completed","blocked").contains(task.optString("status"))||active.containsKey(id)||task.optBoolean("deletionPending",false)||
                task.has("reviewedDraftContinuationChild")||task.has("reviewedDraftContinuationStopped")||!Boolean.TRUE.equals(result.opt("complete")))return;
            mutateLocked(()->task.put("reviewedDraftContinuationStopped",reason));
        }
        changed();
    }
    private static boolean workflowScopeMatches(JSONObject anchor,JSONObject candidate)throws Exception{
        JSONObject request=anchor.optJSONObject("request"),goal=request==null?null:request.optJSONObject("reviewedLocalWorkObjective");
        JSONArray approved=request==null?null:request.optJSONArray("reviewedWorkflowLearningScope"),pins=candidate.optJSONArray("reviewedWorkflowWorkPins");
        if(request==null||goal==null||!Boolean.TRUE.equals(request.opt("reviewedWorkflowLearningAuthorized"))||approved==null||pins==null||
            approved.length()<3||approved.length()!=pins.length()||!java.util.Objects.equals(goal.opt("sourceRoot"),candidate.opt("originalWorkGoalSource"))||
            !java.util.Objects.equals(request.opt("project"),candidate.opt("project"))||!java.util.Objects.equals(request.opt("conversation_id"),candidate.opt("conversation_id")))return false;
        java.util.HashSet<String> selected=new java.util.HashSet<>(),actual=new java.util.HashSet<>();
        for(int i=0;i<approved.length();i++){JSONObject row=approved.getJSONObject(i);selected.add(row.getString("taskId")+"\n"+row.getString("snapshotDigest"));}
        for(int i=0;i<pins.length();i++){JSONObject row=pins.getJSONObject(i);actual.add(row.getString("taskId")+"\n"+row.getString("snapshotDigest"));}
        return selected.size()==approved.length()&&actual.equals(selected)&&anchor.getString("id").equals(approved.getJSONObject(0).getString("taskId"));
    }
    synchronized void claimExistingReviewedWorkflowCandidate(String anchorId,String anchorDigest,String candidateId)throws Exception{
        JSONObject anchor=requireTask(anchorId),candidate=requireTask(candidateId),result=anchor.optJSONObject("result"),request=candidate.getJSONObject("request");
        if(anchor.has("reviewedWorkflowLearningChild"))return;
        if(result==null||!anchorDigest.equals(requestSha256(result))||!java.util.Set.of("completed","blocked").contains(anchor.optString("status"))||
            active.containsKey(anchorId)||anchor.optBoolean("deletionPending",false)||!workflowScopeMatches(anchor,request))throw new SecurityException("reviewed_workflow_claim_changed");
        mutateLocked(()->anchor.put("reviewedWorkflowLearningChild",candidateId));
    }
    synchronized void markReviewedWorkflowNotApplicable(String anchorId,String anchorDigest)throws Exception{
        JSONObject anchor=requireTask(anchorId),result=anchor.optJSONObject("result"),request=anchor.getJSONObject("request");
        if(anchor.has("reviewedWorkflowLearningChild")||anchor.has("reviewedWorkflowLearningBlocked"))return;
        if(!Boolean.TRUE.equals(request.opt("reviewedWorkflowLearningAuthorized"))||result==null||!anchorDigest.equals(requestSha256(result))||
            !java.util.Set.of("completed","blocked").contains(anchor.optString("status"))||active.containsKey(anchorId)||anchor.optBoolean("deletionPending",false))
            throw new SecurityException("reviewed_workflow_claim_changed");
        mutateLocked(()->anchor.put("reviewedWorkflowLearningBlocked","source_disjoint_originals_required"));
    }
    synchronized JSONArray reviewedGoalContinuationCandidates()throws Exception{
        JSONArray rows=new JSONArray();
        for(JSONObject task:tasks.values()){
            JSONObject request=task.optJSONObject("request"),result=task.optJSONObject("result");
            if(request==null||result==null||request.optJSONArray("reviewedGoalApprovedRepositories")==null||
                !java.util.Set.of("blocked","completed").contains(task.optString("status"))||active.containsKey(task.optString("id"))||
                task.optBoolean("deletionPending",false)||!task.optString("requestedControl","").isEmpty()||
                task.has("reviewedGoalContinuationChild")||task.optBoolean("reviewedGoalQueueExhausted",false)||
                ControlReviewedGoalOutcome.classify(result)!=ControlReviewedGoalOutcome.State.UNESTABLISHED)continue;
            rows.put(new JSONObject().put("id",task.getString("id")).put("digest",requestSha256(result)));
        }
        return rows;
    }
    void markReviewedGoalQueueExhausted(String id,String digest)throws Exception{
        synchronized(this){
            JSONObject task=requireTask(id),result=task.optJSONObject("result");
            if(result==null||!digest.equals(requestSha256(result))||task.has("reviewedGoalContinuationChild")||
                task.optBoolean("deletionPending",false)||task.optBoolean("reviewedGoalQueueExhausted",false))return;
            mutateLocked(()->task.put("reviewedGoalQueueExhausted",true));
        }
        changed();
    }
    public JSONObject pause(String id)throws Exception{return requestControl(id,"pause");}
    public JSONObject cancel(String id)throws Exception{return requestControl(id,"cancel");}
    private JSONObject requestControl(String id,String control)throws Exception{return requestControl(id,control,null);}
    private JSONObject requestControl(String id,String control,OwnerControlReview review)throws Exception{
        JSONObject result;
        synchronized(this){
            if(review!=null)requireReviewedOwnerControl(id,control,review);
            try{requestControlLocked(id,control);}
            catch(Exception failure){
                // An owner stop that did not seal cannot be acknowledged. Do not
                // automatically replay its prior proof during this outage.
                JSONObject target=tasks.get(id);
                if(retryableWrite&&target!=null&&!terminal(target)&&!target.optBoolean("deletionPending",false)){
                    retryableWrite=false;persistenceProblem="task_stop_not_durable";
                }
                throw failure;
            }
            scheduleLocked();result=publicTask(tasks.get(id));
        }changed();return result;
    }
    private void requestControlLocked(String id,String control)throws Exception{
        ensureOpen();JSONObject task=requireTask(id);
        // Pausing an objective that already stopped for missing evidence
        // must not turn a later resume into a retry of the same evidence.
        boolean evidenceBlocked="blocked".equals(task.optString("status"))&&!runnableContinuation(task)&&!resourceSuspension(task)
            &&!unstartedDependencyWait(task)
            &&Boolean.FALSE.equals(task.opt("objectiveComplete"));
        // A normal pause/cancel acknowledgement cannot settle an unknown
        // outcome. Preserve the checkpoint for independently verified reconciliation.
        boolean reconciliationBlocked="blocked".equals(task.optString("status"))&&"reconciliation_required".equals(task.optString("reason"));
        if(!terminal(task)&&!reconciliationBlocked&&!(evidenceBlocked&&"pause".equals(control)))mutateLocked(()->{
            task.remove("readySinceTurn");
            if(active.containsKey(id)){
                if(!"cancel".equals(task.optString("requestedControl")))task.put("requestedControl",control).put("reason",control+"_requested");
            }else{
                if("cancel".equals(control)&&resourceSuspension(task))acknowledgeNativeCancellation(task,"owner_cancel");
                else task.put("status","pause".equals(control)?"paused":"cancelled").put("reason","owner_"+control);
                task.put("requestedControl","");
            }
            task.put("updatedAt",System.currentTimeMillis());
        });
    }
    public JSONObject resume(String id)throws Exception{return resume(id,null);}
    private JSONObject resume(String id,OwnerControlReview review)throws Exception{
        JSONObject result;synchronized(this){ensureOpen();JSONObject task=requireTask(id);
            if(review!=null)requireReviewedOwnerControl(id,"resume",review);
            if("paused".equals(task.optString("status")))mutateLocked(()->{
                if(resourceSuspension(task)){
                    // Resume waiting for the grant, not running the old grant.
                    JSONObject report=task.getJSONObject("result");
                    task.put("status","blocked").put("reason",report.optString("reason","resource-admission"));
                }else if(unstartedDependencyWait(task)){
                    // The owner resumed the waiting objective, not its failed prerequisite.
                    task.put("status","blocked").put("reason","dependency_unsatisfied");
                }else task.put("status","queued").put("reason","resumed");
                task.put("requestedControl","").put("updatedAt",System.currentTimeMillis());
            });
            else if(active.containsKey(id)&&"pause".equals(task.optString("requestedControl"))){
                // Withdrawing an owner pause does not withdraw a concurrent
                // device or host gate. The worker may still be stopping.
                if(!executionAvailable&&task.optBoolean("replaySafe",false))
                    mutateLocked(()->task.put("requestedControl","suspend").put("reason","host_suspension_requested"));
                else{
                    Execution worker=active.get(id);
                    mutateLocked(()->task.put("requestedControl","").put("reason","running"));
                    // The native invocation may already have seen the pause
                    // signal. Only this live attempt can retain that history.
                    worker.pauseWithdrawn=true;
                    reassessActiveLocked();
                }
            }
            scheduleLocked();result=publicTask(tasks.get(id));
        }changed();return result;
    }
    /** Shared owner controls: the same scheduler-admitted waits are offered
     * by Work and revalidated atomically when the owner touches a card. */
    record OwnerTaskControls(String primary,String requested,boolean cancel){}
    record OwnerControlReview(long createdAt,String operation){}
    static OwnerTaskControls ownerTaskControls(JSONObject task,boolean liveWorker){
        if(task==null)return new OwnerTaskControls("","",false);
        String status=task.optString("status"),reason=task.optString("reason");
        if(!(task.opt("id") instanceof String id)||id.isBlank()||
            !("queued".equals(status)||"running".equals(status)||"paused".equals(status)||"blocked".equals(status))||
            "reconciliation_required".equals(reason)||"durability_uncertain".equals(reason))
            return new OwnerTaskControls("","",false);
        String requested=task.optString("requestedControl");
        if(task.optBoolean("deletionPending"))return new OwnerTaskControls("",requested,false);
        if(!requested.isBlank())
            return new OwnerTaskControls("pause".equals(requested)&&liveWorker?"resume":"",requested,!"cancel".equals(requested));
        // These exact waits can really be paused and resumed by the scheduler.
        // Never relabel a stopped evidence report as a replayable checkpoint.
        if(resourceSuspension(task)||unstartedDependencyWait(task))
            return new OwnerTaskControls("paused".equals(status)?"resume":"pause","",true);
        boolean nativePending=Boolean.TRUE.equals(task.opt("cognitiveContinuationPending"))&&
            Boolean.FALSE.equals(task.opt("objectiveComplete"))&&Boolean.TRUE.equals(task.opt("replaySafe"))&&task.optString("operation").startsWith("cognition.");
        boolean incomplete=task.has("objectiveComplete")&&!task.optBoolean("objectiveComplete",true)&&
            !Boolean.TRUE.equals(task.opt("continuationPending"))&&!nativePending;
        boolean waiting="blocked".equals(status)&&(!"device_admission".equals(task.optString("blockKind"))||"dependency_unsatisfied".equals(reason));
        String primary=incomplete||waiting?"":"paused".equals(status)?"resume":"pause";
        return new OwnerTaskControls(primary,"",true);
    }
    private void requireReviewedOwnerControl(String id,String action,OwnerControlReview review)throws Exception{
        JSONObject task=publicTask(requireTask(id));OwnerTaskControls controls=ownerTaskControls(task,active.containsKey(id));
        if(review.createdAt()<=0||task.optLong("createdAt",-1)!=review.createdAt()||review.operation().isBlank()||
            !review.operation().equals(task.opt("operation"))||!("cancel".equals(action)?controls.cancel():action.equals(controls.primary())))
            throw new SecurityException("This work changed. Review its current status before controlling it.");
    }
    JSONObject reviewedOwnerControl(String id,String action,long createdAt,String operation)throws Exception{
        OwnerControlReview review=new OwnerControlReview(createdAt,operation);
        if("pause".equals(action)||"cancel".equals(action))return requestControl(id,action,review);
        if("resume".equals(action))return resume(id,review);
        throw new IllegalArgumentException("unsupported_work_action");
    }
    private static boolean uncertainInput(JSONObject task){
        return "reconciliation_required".equals(task.opt("reason"))
            ||("running".equals(task.opt("status"))&&!task.optBoolean("replaySafe",false));
    }
    private static boolean detachDependencies(JSONObject task,Set<String> removed)throws Exception{
        JSONArray original=task.getJSONArray("dependencies"),kept=new JSONArray();
        for(int i=0;i<original.length();i++){
            String dependency=original.getString(i);
            if(!removed.contains(dependency))kept.put(dependency);
        }
        if(original.length()==kept.length())return false;
        task.put("dependencies",kept);return true;
    }
    /** An independently retained objective is not an independent grant for
     * its inputs. Keep its identity, not a detached copy of removed work.
     * A new legitimate input must be submitted separately; pause/resume,
     * receipt verification and reuse of the old source ID cannot supply it. */
    private static void revokeInput(JSONObject task,boolean running,boolean uncertain)throws Exception{
        task.remove("blockedBy");task.remove("readySinceTurn");task.remove("continuationPending");task.remove("cognitiveContinuationPending");
        task.put("checkpoint",new JSONObject()).put("updatedAt",System.currentTimeMillis());
        if(!"completed".equals(task.opt("status")))task.remove("result");
        if(terminal(task))return;
        task.put("objectiveComplete",false).put("blockKind",DELETED_INPUT);
        if(running)task.put("requestedControl","cancel").put("reason","dependency_deletion_waiting_worker");
        else task.put("requestedControl","").put("status","blocked").put("reason",uncertain?"reconciliation_required":DELETED_INPUT);
    }
    // A validated candidate hypothesis is permitted as an input to an
    // isolated trial without claiming its acquisition objective is completed.
    // This evidence-only edge still participates in source/conversation
    // revocation. It never satisfies an executable scheduling dependency.
    private static boolean candidateEvidenceRemoved(JSONObject task,Set<String> removed){
        JSONObject request=task.optJSONObject("request");
        JSONArray originals=request==null?null:request.optJSONArray("hostEvidenceTaskDependencies");for(int i=0;originals!=null&&i<originals.length();i++)if(removed.contains(originals.optString(i,"")))return true;
        JSONArray workflow=request==null?null:request.optJSONArray("reviewedWorkflowWorkPins");
        for(int i=0;workflow!=null&&i<workflow.length();i++){
            JSONObject pin=workflow.optJSONObject(i);
            if(pin!=null&&removed.contains(pin.optString("taskId")))return true;
        }
        if(request!=null&&ControlRepositoryAcquisition.retained(request)&&Boolean.TRUE.equals(request.opt("ownerRepositoryPermission"))){
            for(String field:new String[]{"baseModelTaskId","contractTaskId","groundedFromContractsTaskId","groundedFromExecutionTaskId","maintenanceTaskId","indexedFromTaskId","reviewedGoalContinuationTaskId","draftAssemblyTaskId"})
                if(removed.contains(request.optString(field,"")))return true;
            JSONArray repositories=request.optJSONArray("reviewedPlannedRepositoryPins");
            for(int i=0;repositories!=null&&i<repositories.length();i++){
                JSONObject pin=repositories.optJSONObject(i);if(pin!=null&&removed.contains(pin.optString("taskId","")))return true;
            }
            JSONArray work=request.optJSONArray("reviewedGoalWorkPins");
            for(int i=0;work!=null&&i<work.length();i++){
                JSONObject pin=work.optJSONObject(i);if(pin!=null&&removed.contains(pin.optString("taskId","")))return true;
            }
        }
        if(request!=null&&ControlDocumentAcquisition.hasModel(request)&&Boolean.TRUE.equals(request.opt("ownerDocumentModelPermission")))
            return removed.contains(request.optString("documentModelTaskId",""));
        if(request!=null&&ControlLanguageTrial.Integration.retained(request)&&Boolean.TRUE.equals(request.opt("ownerLanguageIntegrationPermission")))
            return removed.contains(request.optString("candidateTaskId",""));
        return request!=null&&"cognition.interact".equals(request.opt("operation"))&&
            (Boolean.TRUE.equals(request.opt("retainedLanguageTrial"))&&Boolean.TRUE.equals(request.opt("ownerLanguageTrialPermission"))||
             Boolean.TRUE.equals(request.opt("retainedTransitionTrial"))&&Boolean.TRUE.equals(request.opt("ownerTransitionTrialPermission")))&&removed.contains(request.optString("candidateTaskId",""));
    }
    private Set<String> deletionSet(String conversation,Set<String> retained)throws Exception{
        Set<String> removed=new HashSet<>();
        for(JSONObject task:tasks.values()){
            String id=task.getString("id");
            if(!retained.contains(id)&&hasConversation(task,conversation))removed.add(id);
        }
        boolean expanded;
        do{expanded=false;for(JSONObject task:tasks.values()){
            String id=task.getString("id");if(removed.contains(id)||retained.contains(id))continue;
            if(candidateEvidenceRemoved(task,removed)){removed.add(id);expanded=true;continue;}
            JSONArray dependencies=task.getJSONArray("dependencies");
            for(int i=0;i<dependencies.length();i++)if(removed.contains(dependencies.getString(i))){removed.add(id);expanded=true;break;}
        }}while(expanded);
        return removed;
    }
    private Map<String,JSONObject> reviewCandidates(String conversation)throws Exception{
        Map<String,JSONObject> rows=new LinkedHashMap<>();
        for(String id:deletionSet(conversation,Set.of())){
            JSONObject row=requireTask(id);
            if(!row.optString("retentionAuthority","").isBlank())rows.put(id,row);
        }
        return rows;
    }
    /** Renew only physical resources for a native computation which retained its
     * exact cursor. A new grant cannot replace evidence, permissions or inputs,
     * or convert a completed/failed/cancelled objective into new work. */
    public JSONObject renewResourceGrant(String id,JSONObject renewal)throws Exception{
        JSONObject result;synchronized(this){
            ensureOpen();JSONObject task=requireTask(id);
            applyResourceRenewalLocked(task,renewal,false,null);
            // Renewal preserves the normal ownership and live device admission.
            scheduleLocked();result=publicTask(tasks.get(id));
        }changed();return result;
    }
    /** Supply new attributed evidence to an existing intellectual acquisition.
     * The caller supplies fresh inputs, never a cursor, candidate replacement,
     * qualification receipt or execution authority. The native stage verifies
     * the evidence and retains its protected assessment boundary. */
    public JSONObject advanceAcquisition(String id,JSONObject advance)throws Exception{
        return advanceAcquisition(id,advance,new JSONObject());
    }
    JSONObject advanceAcquisition(String id,JSONObject advance,JSONObject hostEvidence)throws Exception{
        JSONObject result;synchronized(this){
            ensureOpen();JSONObject task=requireTask(id);
            if(advance==null)throw new IllegalArgumentException("acquisition_evidence_required");
            advance=copy(advance); // Do not retain externally mutable evidence across admission.
            String action=advance.optString("action");Set<String> fields;
            switch(action){
                case "sources":fields=Set.of("action","corpus");break;
                case "observe":fields=Set.of("action","observations","absoluteTolerances");break;
                case "assess":fields=Set.of("action","cases");break;
                case "experiment":fields=Set.of("action","probeInputs");break;
                case "scientific_models":fields=Set.of("action","measurements","experiments");break;
                case "alternative":case "reuse":fields=Set.of("action");break;
                default:throw new IllegalArgumentException("unsupported_acquisition_transition");
            }
            for(java.util.Iterator<String> it=advance.keys();it.hasNext();)if(!fields.contains(it.next()))
                throw new SecurityException("acquisition_transition_cannot_replace_computation_or_authority");
            JSONObject envelope=task.optJSONObject("checkpoint"),saved=envelope==null?null:envelope.optJSONObject("nativeComputation");
            JSONObject checkpoint=saved==null?null:saved.optJSONObject("checkpoint"),state=checkpoint==null?null:checkpoint.optJSONObject("state");
            if(active.containsKey(id)||task.optBoolean("deletionPending",false)||!task.optString("requestedControl").isEmpty()
                ||!Set.of("blocked","failed").contains(task.optString("status"))||!task.optBoolean("replaySafe",false)
                ||!task.optString("operation").startsWith("cognition.acquire.")||state==null
                ||!"asterion.control.intellectual-acquisition/1".equals(state.optString("schema"))
                ||DELETED_INPUT.equals(task.optString("blockKind")))
                throw new IllegalStateException("no_retained_acquisition_boundary");
            String phase=state.optString("phase");boolean allowed;
            switch(action){
                case "sources":case "observe":allowed=Set.of("awaiting-assessment","awaiting-observation","needs-evidence").contains(phase);break;
                case "assess":case "alternative":case "experiment":allowed="awaiting-assessment".equals(phase);break;
                case "reuse":allowed="assessed".equals(phase)&&state.optJSONObject("assessment")!=null&&state.getJSONObject("assessment").optBoolean("passed",false);break;
                default:allowed=state.optJSONObject("candidate")!=null;
            }
            if(!allowed)throw new IllegalStateException("fresh_evidence_does_not_match_retained_acquisition_phase");
            requireEvidenceAvailable(task.getJSONObject("request"));requireEvidenceAvailable(envelope);requireEvidenceAvailable(advance);
            JSONObject request=copy(task.getJSONObject("request"));
            request.put("operation","cognition.acquire."+action);
            for(String field:fields)if(!field.equals("action")&&advance.has(field))request.put(field,advance.get(field));
            // This closure comes from the application's retained source/record
            // graph, never from the public evidence payload.
            JSONObject closure=request.optJSONObject("hostEvidenceDependencies");closure=closure==null?new JSONObject():copy(closure);
            for(String field:new String[]{"source_ids","record_ids"}){
                Set<String> ids=new java.util.TreeSet<>();
                JSONArray previous=closure.optJSONArray(field),incoming=hostEvidence.optJSONArray(field);
                if(previous!=null)for(int i=0;i<previous.length();i++)ids.add(previous.getString(i));
                if(incoming!=null)for(int i=0;i<incoming.length();i++)ids.add(incoming.getString(i));
                closure.put(field,new JSONArray(ids));
            }
            request.put("hostEvidenceDependencies",closure);requireEvidenceAvailable(request);
            JSONObject next=copy(request).put("checkpoint",copy(checkpoint)),nextEnvelope=copy(envelope).put("nativeComputation",next);
            nextEnvelope.remove("typedNativeReturn"); // New attributed evidence changes the request.
            long number=Math.addExact(task.optLong("acquisitionTransitions",0),1),now=System.currentTimeMillis();
            JSONObject receipt=new JSONObject().put("schema","asterion.control.acquisition-transition/1").put("number",number)
                .put("fromPhase",phase).put("action",action).put("nativeCheckpointDigest",checkpoint.optString("digest"))
                .put("freshEvidenceSha256",requestSha256(advance)).put("priorRequestSha256",requestSha256(task.getJSONObject("request")))
                .put("candidateReplacementAllowed",false).put("nativeContinuationUnchanged",true);
            mutateLocked(()->{
                task.put("request",request).put("checkpoint",nextEnvelope).put("operation",request.getString("operation"))
                    .put("acquisitionTransitions",number).put("acquisitionTransition",receipt)
                    // Fresh evidence changes the working set, not the native grant.
                    .put("memoryKnown",false).put("status","queued").put("reason","fresh_acquisition_evidence").put("updatedAt",now).put("cognitiveContinuationPending",true);
                task.remove("result");task.remove("error");task.remove("objectiveComplete");task.remove("blockKind");task.remove("blockedBy");task.remove("automaticResources");
            });
            scheduleLocked();result=publicTask(tasks.get(id));
        }changed();return result;
    }
    private void applyResourceRenewalLocked(JSONObject task,JSONObject renewal,boolean automatic,JSONObject diagnosis)throws Exception{
            String id=task.getString("id");
            if(renewal==null||!RESOURCE_RENEWAL_SCHEMA.equals(renewal.optString("schema")))
                throw new IllegalArgumentException("unsupported_resource_renewal_schema");
            for(java.util.Iterator<String> it=renewal.keys();it.hasNext();)
                if(!Set.of("schema","grant","memoryBytes").contains(it.next()))throw new IllegalArgumentException("resource_renewal_cannot_change_computation");
            JSONObject priorResult=task.optJSONObject("result"),checkpoint=task.getJSONObject("checkpoint");
            if(active.containsKey(id)||task.optBoolean("deletionPending",false)||!task.optString("requestedControl").isEmpty()||
               !"blocked".equals(task.optString("status"))||!"resource-admission".equals(task.optString("blockKind"))||
               !task.optBoolean("replaySafe",false)||!task.optString("operation").startsWith("cognition.")||
               !Boolean.FALSE.equals(task.opt("objectiveComplete"))||priorResult==null||
               !Boolean.FALSE.equals(priorResult.opt("objectiveComplete"))||!"suspended".equals(priorResult.optString("state"))||
               !"resource-admission".equals(priorResult.optString("blockKind"))||
               !priorResult.optBoolean("continuationInTaskCheckpoint",false)||checkpoint.length()==0)
                throw new IllegalStateException("task_does_not_have_a_renewable_resource_continuation");
            requireEvidenceAvailable(task.getJSONObject("request"));requireEvidenceAvailable(checkpoint);
            JSONObject request=copy(task.getJSONObject("request"));
            JSONObject oldGrant=request.has("grant")?request.getJSONObject("grant"):new JSONObject(),grant=copy(oldGrant);
            long priorMemory=task.optLong("memoryBytes",-1);
            long memory=renewal.has("memoryBytes")?positiveResource(renewal.get("memoryBytes"),"memoryBytes"):priorMemory;
            if(memory<=0)throw new IllegalArgumentException("positive_host_memory_reservation_required");
            boolean changed=memory!=priorMemory;
            if(renewal.has("grant")){
                JSONObject additional=renewal.getJSONObject("grant");
                for(java.util.Iterator<String> it=additional.keys();it.hasNext();){
                    String field=it.next();if(!RENEWABLE_GRANT_FIELDS.contains(field))throw new IllegalArgumentException("unsupported_physical_grant_field:"+field);
                    long value=positiveResource(additional.get(field),field);
                    if(!sameResource(grant.opt(field),value))changed=true;
                    grant.put(field,value);
                }
            }
            if(!changed)throw new IllegalArgumentException("resource_grant_unchanged");
            if(grant.has("memoryBytes")&&positiveResource(grant.get("memoryBytes"),"memoryBytes")>memory/4)
                throw new IllegalArgumentException("native_memory_grant_requires_fourfold_host_reservation");
            request.put("grant",grant).put("memory_bytes",memory);
            long now=System.currentTimeMillis(),number=Math.addExact(task.optLong("resourceRenewals",0),1);
            JSONObject receipt=new JSONObject().put("schema",RESOURCE_RENEWAL_SCHEMA).put("number",number)
                .put("checkpointSha256",hex(MessageDigest.getInstance("SHA-256").digest(checkpoint.toString().getBytes(StandardCharsets.UTF_8))))
                .put("previousMemoryBytes",priorMemory).put("memoryBytes",memory).put("previousGrant",copy(oldGrant)).put("grant",copy(grant))
                .put("previousResult",copy(priorResult)).put("renewedAt",now).put("computationInputsUnchanged",true);
            if(automatic)receipt.put("automatic",true).put("policy","asterion.control.adaptive-resources/1").put("diagnosis",diagnosis);
            mutateLocked(()->{
                task.put("request",request).put("memoryBytes",memory).put("memoryKnown",true)
                    .put("resourceRenewals",number).put("resourceRenewal",receipt).put("status","queued")
                    .put("reason","physical_grant_renewed").put("requestedControl","").put("updatedAt",now);
                if(automatic)task.put("automaticResources",diagnosis);else task.remove("automaticResources");
                // A suspended result is evidence about the previous grant, never the new one.
                checkpoint.remove("typedNativeReturn");
                JSONObject conversation=checkpoint.optJSONObject("nativeCognition");
                if(conversation!=null)conversation.remove("suspendedReturn");
                task.remove("result");task.remove("objectiveComplete");task.remove("blockKind");task.remove("blockedBy");task.remove("controlTooLate");
            });
    }
    private static long positiveResource(Object value,String field){
        if(!(value instanceof Byte||value instanceof Short||value instanceof Integer||value instanceof Long||value instanceof java.math.BigInteger))
            throw new IllegalArgumentException("positive_integer_resource_required:"+field);
        try{long exact=new java.math.BigDecimal(value.toString()).longValueExact();if(exact>0)return exact;}
        catch(NumberFormatException|ArithmeticException invalid){}
        throw new IllegalArgumentException("positive_integer_resource_required:"+field);
    }
    private static boolean sameResource(Object old,long value){
        if(!(old instanceof Number))return false;
        try{return new java.math.BigDecimal(old.toString()).compareTo(java.math.BigDecimal.valueOf(value))==0;}
        catch(NumberFormatException invalid){return false;}
    }
    private static JSONObject resourceBlocker(JSONObject value){
        if(value==null)return null;
        if(Set.of("memory","primitive-grant","native-verification-resource","native-realization-resource","formal-primitive-admission").contains(value.optString("kind")))return value;
        for(String key:new String[]{"blocker","detail","suspension","source","translation"}){
            JSONObject found=resourceBlocker(value.optJSONObject(key));if(found!=null)return found;
        }return null;
    }
    private static boolean fixedBoundary(JSONObject value){
        if(value==null)return false;
        JSONObject boundary=value.optJSONObject("policyBoundary");
        if(boundary!=null&&Boolean.FALSE.equals(boundary.opt("renewableByPrimitiveGrant")))return true;
        if(Set.of("interrupted","cancelled","missing-execution-competence","observational-closure").contains(value.optString("kind")))return true;
        for(String key:new String[]{"blocker","detail","suspension","source","translation"})if(fixedBoundary(value.optJSONObject(key)))return true;
        return false;
    }
    private static long resourceHint(JSONObject value,String field){
        if(value==null||!value.has(field))return -1;
        try{return positiveResource(value.get(field),field);}catch(Exception invalid){return -1;}
    }
    /** A native resource diagnosis is evidence for an admission proposal, not
     * permission to change source, evaluator, profile or computational state.
     * Every retry must increase a resource explicitly identified by the native
     * blocker. Identical grants and absent/contradictory hints do not retry. */
    private JSONObject automaticResourceDecision(JSONObject task,long now)throws Exception{
        JSONObject decision=new JSONObject().put("schema","asterion.control.adaptive-resources/1");
        JSONObject result=task.optJSONObject("result"),blocked=resourceBlocker(result);
        if(fixedBoundary(result))return decision.put("state","requires-investigation").put("reason","nonrenewable-native-boundary");
        if(blocked==null)return decision.put("state","requires-investigation").put("reason","no-actionable-native-resource-diagnosis");
        JSONObject envelope=task.getJSONObject("checkpoint"),cursor=envelope.optJSONObject("nativeComputation");
        JSONObject chat=envelope.optJSONObject("nativeCognition");
        if(chat!=null)cursor=chat.optJSONObject("nativeRequest");
        JSONObject effective=cursor==null?null:cursor.optJSONObject("grant");
        if(effective==null)effective=task.getJSONObject("request").optJSONObject("grant");
        if(effective==null)effective=new JSONObject();
        long reservation=task.optLong("memoryBytes",-1);
        if(reservation<=0)return decision.put("state","requires-investigation").put("reason","host-reservation-unknown");
        long oldMemory=effective.optLong("memoryBytes",reservation/4);
        long wantedMemory=Math.max(resourceHint(blocked,"minimumMemoryBytes"),resourceHint(blocked,"requestedMemoryBytes"));
        long defaultWork=1000000;String operation=cursor==null?"":cursor.optString("operation");
        if("cognition.language.parse".equals(operation)||"cognition.language.realize".equals(operation)||"cognition.language.learn".equals(operation)){
            // These native entry points read Limits.work unless a renewable
            // primitiveWork value overrides it. Compare against what ran.
            JSONObject limits=cursor.optJSONObject("limits");
            long explicitWork=resourceHint(limits,"work");if(explicitWork>0)defaultWork=explicitWork;
        }
        long oldWork=effective.optLong("primitiveWork",defaultWork),wantedWork=resourceHint(blocked,"requestedPrimitiveWork");
        JSONObject grant=new JSONObject();
        if(wantedMemory>oldMemory)grant.put("memoryBytes",wantedMemory);
        if(wantedWork>oldWork&&!"memory".equals(blocked.optString("kind")))grant.put("primitiveWork",wantedWork);
        long wantedSteps=resourceHint(blocked,"requestedExecutionSteps");
        if(wantedSteps>effective.optLong("executionSteps",0))grant.put("executionSteps",wantedSteps);
        long wantedWorkspace=resourceHint(blocked,"requestedWorkspaceWork");
        if(wantedWorkspace>effective.optLong("work",20000))grant.put("work",wantedWorkspace);
        if(grant.length()==0)return decision.put("state","requires-investigation").put("reason","native-diagnosis-does-not-increase-required-resources");
        if(wantedMemory>Long.MAX_VALUE/4)return decision.put("state","waiting-physical").put("reason","required-memory-outside-exact-host-representation");
        long proposed=Math.max(reservation,wantedMemory>0?wantedMemory*4:reservation);
        JSONObject renewal=new JSONObject().put("schema",RESOURCE_RENEWAL_SCHEMA).put("grant",grant).put("memoryBytes",proposed);
        decision.put("renewal",renewal).put("nativeBlocker",copy(blocked)).put("identicalGrantRetry",false);
        long observed=health.has("observedAt")?health.optLong("observedAt",0):health.optLong("observed_at_ms",0);
        if(observed<=0||observed>now+5000||now-observed>120000)
            return decision.put("state","waiting-telemetry").put("reason","fresh-device-resource-observation-required");
        JSONObject proposedTask=new JSONObject().put("memoryBytes",proposed);
        for(String field:new String[]{"effort","difficulty","uncertainty","consequence","foreground"})if(task.has(field))proposedTask.put(field,task.get(field));
        long otherReservations=0;String taskId=task.optString("id","");
        for(String running:active.keySet())if(!running.equals(taskId))otherReservations=reserve(otherReservations,requireTask(running));
        ControlAttentionPolicy.Decision admission=ControlAttentionPolicy.assess(health,proposedTask,otherReservations,0,workerLimit,now);
        decision.put("availableMemoryBytes",admission.availableBytes).put("availableMemoryObservedAt",observed);
        if(!admission.admitted)return decision.put("state","waiting-physical").put("reason",admission.reason);
        // A growing search frontier can request a few more bytes at every
        // insertion. Replaying a minimum-sized physical renewal hundreds of
        // times is not recovery. Reserve adaptive headroom only after a real
        // native memory diagnosis and fresh telemetry, respecting other
        // admitted workers and retaining the exact original cursor.
        if(grant.has("memoryBytes")){
            long physicalNative=Math.max(0,admission.availableBytes-Math.min(admission.availableBytes,otherReservations))/4;
            long growth=oldMemory>Long.MAX_VALUE/2?Long.MAX_VALUE:oldMemory*2;
            long headroom=Math.min(physicalNative,Math.max(wantedMemory,growth));
            if(headroom>wantedMemory&&headroom<=Long.MAX_VALUE/4){
                long largerReservation=Math.max(reservation,headroom*4);proposedTask.put("memoryBytes",largerReservation);
                ControlAttentionPolicy.Decision larger=ControlAttentionPolicy.assess(health,proposedTask,otherReservations,0,workerLimit,now);
                if(larger.admitted){grant.put("memoryBytes",headroom);renewal.put("memoryBytes",largerReservation);
                    decision.put("nativeMinimumMemoryBytes",wantedMemory).put("memoryHeadroomBytes",headroom-wantedMemory);}
            }
        }
        return decision.put("state","renew").put("reason","larger-native-grant-physically-admissible");
    }
    // A volatile turn shares the same resource diagnosis, but never enters
    // the durable task graph or its journal. Only grant data reaches here.
    synchronized JSONObject transientRenewal(JSONObject grant,long reservation,JSONObject blocker)throws Exception{
        JSONObject task=new JSONObject().put("memoryBytes",reservation).put("foreground",true)
            .put("request",new JSONObject().put("grant",grant)).put("checkpoint",new JSONObject())
            .put("result",new JSONObject().put("blocker",blocker));
        long now=System.currentTimeMillis();
        JSONObject decision=automaticResourceDecision(task,now);
        if("renew".equals(decision.optString("state"))){
            long reserved=0;
            for(String running:active.keySet())reserved=reserve(reserved,requireTask(running));
            task.put("memoryBytes",decision.getJSONObject("renewal").getLong("memoryBytes"));
            ControlAttentionPolicy.Decision state=ControlAttentionPolicy.assess(health,task,reserved,active.size(),workerLimit,now);
            if(!state.admitted)decision.put("state","waiting-physical").put("reason",state.reason);
        }
        return decision;
    }
    private static boolean memorySampleField(String field){
        return "availableMemoryBytes".equals(field)||"availableMemoryObservedAt".equals(field);
    }
    private static boolean sameWaitingDecision(JSONObject previous,JSONObject next)throws Exception{
        if(previous==null||(next.has("availableMemoryObservedAt")&&!previous.has("availableMemoryObservedAt")))return false;
        int matched=0;
        for(java.util.Iterator<String> it=previous.keys();it.hasNext();){String field=it.next();
            if(memorySampleField(field))continue;
            if(!next.has(field)||!same(previous.get(field),next.get(field)))return false;
            matched++;
        }
        int nextFields=0;
        for(java.util.Iterator<String> it=next.keys();it.hasNext();)if(!memorySampleField(it.next()))nextFields++;
        return matched==nextFields;
    }
    private void automaticallyRenewLocked(JSONObject task,long now)throws Exception{
        if(!automaticResourceRenewal||active.containsKey(task.getString("id"))||!renewableCognitive(task)
            ||task.optBoolean("deletionPending",false)||!task.optString("requestedControl").isEmpty())return;
        JSONObject decision=automaticResourceDecision(task,now);
        if("renew".equals(decision.optString("state"))){
            applyResourceRenewalLocked(task,decision.getJSONObject("renewal"),true,decision);
        }else if(!sameWaitingDecision(task.optJSONObject("automaticResources"),decision)){
            // Keep the sample that produced the last changed decision. New
            // telemetry is still checked immediately: fluctuation alone must
            // not re-encrypt and fsync the task graph or replay this cursor.
            mutateLocked(()->task.put("automaticResources",decision));
        }
    }
    /** A candidate's retention string alone cannot defeat conversation deletion.
     * The injected verifier must establish separate authority for every exception.
     * Active private data is scrubbed now; acknowledgement remains explicit. */
    public JSONObject discardConversation(String conversationId)throws Exception{
        if(conversationId==null||conversationId.isBlank())throw new IllegalArgumentException("conversation_id_required");
        RetentionVerifier verifier;Map<String,JSONObject> owners,reviewed=new LinkedHashMap<>();
        synchronized(this){
            ensureOpen();verifier=retentionVerifier;
            owners=verifier==null?new LinkedHashMap<>():reviewCandidates(conversationId);
            for(String id:owners.keySet())reviewed.put(id,copy(owners.get(id)));
        }
        // Verify detached copies outside the worker lock. Neither another
        // task with a reused ID nor a changed row inherits this decision.
        Set<String> retained=new HashSet<>();
        for(String id:reviewed.keySet())if(verifier.mayRetain(copy(reviewed.get(id)),conversationId))retained.add(id);
        JSONObject receipt;synchronized(this){
            ensureOpen();
            if(retentionVerifier!=verifier)throw new IllegalStateException("retention_state_changed");
            if(verifier!=null){
                Map<String,JSONObject> current=reviewCandidates(conversationId);
                if(!owners.keySet().equals(current.keySet()))throw new IllegalStateException("retention_state_changed");
                for(String id:owners.keySet())if(owners.get(id)!=current.get(id)||!same(reviewed.get(id),copy(current.get(id))))
                    throw new IllegalStateException("retention_state_changed");
            }
            Set<String> removed=deletionSet(conversationId,retained);
            JSONArray deleted=new JSONArray(),exceptions=new JSONArray();
            Set<String> waiting=new HashSet<>();
            mutateLocked(()->{
                revokedConversations.add(conversationId);
                for(String id:retained){
                    JSONObject task=tasks.get(id);if(task==null)continue;
                    boolean detached=detachDependencies(task,removed);
                    if(detached){
                        boolean running=active.containsKey(id);
                        revokeInput(task,running,uncertainInput(task));
                        if(running)waiting.add(id);
                    }
                    if(detached||hasConversation(task,conversationId)){task.put("retainedAfterConversationDeletion",true);
                        exceptions.put(new JSONObject().put("id",id).put("authority",task.getString("retentionAuthority")));}
                }
                for(String id:removed){JSONObject task=tasks.get(id);if(task==null)continue;
                    if(active.containsKey(id)){
                        task.put("deletionPending",true).put("requestedControl","cancel").put("reason","conversation_deletion_waiting_worker")
                            .put("objective","Deleted conversation task").put("request",new JSONObject()).put("checkpoint",new JSONObject())
                            .put("operation","revoked").put("dependencies",new JSONArray());
                        task.remove("result");task.remove("error");task.remove("blockedBy");waiting.add(id);
                    }else{tasks.remove(id);reviewedReceiptIndexes.remove(id);deleted.put(id);}
                }
            });
            // Rechecking a committed deletion must still wait for the exact
            // workers holding old inputs, even after their edges were detached.
            for(String id:waiting)active.get(id).deletions.add("conversation:"+conversationId);
            for(Execution worker:active.values())if(worker.deletions.contains("conversation:"+conversationId))waiting.add(worker.id);
            receipt=new JSONObject().put("ok",true).put("conversationId",conversationId).put("deletedTasks",deleted)
                .put("awaitingWorkers",new JSONArray(waiting)).put("retained",exceptions).put("complete",waiting.isEmpty()).put("tombstoneCommitted",true);
            scheduleLocked();
        }changed();return receipt;
    }
    /** Remove every retained computation depending on an explicitly revoked source. */
    public JSONObject discardSource(String sourceId)throws Exception{
        return discardSource(sourceId,sourceId);
    }
    JSONObject discardSource(String sourceId,String recoveryRoot)throws Exception{
        if(sourceId==null||sourceId.isBlank())throw new IllegalArgumentException("source_id_required");
        String revokedDigest=evidenceDigest(sourceId);
        JSONObject receipt;synchronized(this){ensureOpen();Set<String> removed=new HashSet<>();
            for(JSONObject task:tasks.values())if(evidenceReference(task,sourceId))removed.add(task.getString("id"));
            boolean expanded;do{expanded=false;for(JSONObject task:tasks.values()){
                String id=task.getString("id");if(removed.contains(id))continue;if(candidateEvidenceRemoved(task,removed)){removed.add(id);expanded=true;continue;}JSONArray deps=task.getJSONArray("dependencies");
                for(int i=0;i<deps.length();i++)if(removed.contains(deps.getString(i))){removed.add(id);expanded=true;break;}
            }}while(expanded);
            JSONArray deleted=new JSONArray();Set<String> waiting=new HashSet<>();
            mutateLocked(()->{revokedEvidenceDigests.add(revokedDigest);for(String id:removed){JSONObject task=tasks.get(id);
                if(active.containsKey(id)){task.put("deletionPending",true).put("requestedControl","cancel").put("reason","source_deletion_waiting_worker")
                    .put("source_id",sourceId)
                    .put("revokedEvidenceRoot",recoveryRoot)
                    .put("objective","Deleted source task").put("request",new JSONObject()).put("checkpoint",new JSONObject())
                    .put("operation","revoked").put("dependencies",new JSONArray());task.remove("result");task.remove("error");task.remove("retainedInputs");waiting.add(id);}
                else{tasks.remove(id);reviewedReceiptIndexes.remove(id);deleted.put(id);}
            }});
            for(String id:waiting)active.get(id).deletions.add("source:"+recoveryRoot);
            for(Execution worker:active.values())if(worker.deletions.contains("source:"+recoveryRoot))waiting.add(worker.id);
            JSONArray awaiting=new JSONArray();for(String id:waiting)awaiting.put(id);
            receipt=new JSONObject().put("ok",true).put("sourceId",sourceId).put("deletedTasks",deleted).put("awaitingWorkers",awaiting).put("complete",awaiting.length()==0);
            scheduleLocked();
        }changed();return receipt;
    }
    private static boolean evidenceReference(Object value,String source)throws Exception{
        Set<String> references=new HashSet<>();collectEvidenceReferences(value,references);return references.contains(source);
    }
    private static void collectEvidenceReferences(Object value,Set<String> references)throws Exception{
        if(value instanceof JSONObject){JSONObject object=(JSONObject)value;for(java.util.Iterator<String> it=object.keys();it.hasNext();){
            String name=it.next();Object item=object.get(name);
            if(EVIDENCE_FIELDS.contains(name)){
                if(item instanceof String)references.add((String)item);else if(item instanceof JSONArray){JSONArray ids=(JSONArray)item;for(int i=0;i<ids.length();i++)if(ids.opt(i) instanceof String)references.add(ids.getString(i));}}
            collectEvidenceReferences(item,references);
        }}else if(value instanceof JSONArray){JSONArray array=(JSONArray)value;for(int i=0;i<array.length();i++)collectEvidenceReferences(array.get(i),references);}
    }
    private static String evidenceDigest(String source)throws Exception{
        return hex(MessageDigest.getInstance("SHA-256").digest(source.getBytes(StandardCharsets.UTF_8)));
    }
    /** Called under the task-store lock, before any new private bytes are sealed.
     * A source read before deletion cannot acquire a later checkpoint grant. */
    private void requireEvidenceAvailable(Object value)throws Exception{
        if(revokedEvidenceDigests.isEmpty())return;
        Set<String> references=new HashSet<>();collectEvidenceReferences(value,references);
        for(String reference:references)if(revokedEvidenceDigests.contains(evidenceDigest(reference)))
            throw new SecurityException("cognitive_evidence_was_deleted");
    }
    // Legacy operations can omit the objective flag. Present flags are never
    // string-coerced, and an explicit block must not also claim completion.
    static boolean validCompletionFlags(JSONObject report){
        return ControlObjectiveOutcome.taskFlagsValid(report)&&(!report.has("objectiveComplete")||report.opt("objectiveComplete") instanceof Boolean)
            &&(!report.has("blocked")||report.opt("blocked") instanceof Boolean)
            &&(!Boolean.TRUE.equals(report.opt("blocked"))||Boolean.FALSE.equals(report.opt("objectiveComplete")));
    }
    /** Settle only the reviewed Chat proposal. Provider metadata can answer
     * an observation request. It cannot certify a separate external effect. */
    void recordChatObservation(String id,String conversation,String pkg,String action,String requestId,
                               String status,JSONObject data,String summary)throws Exception{
        synchronized(this){
            ensureOpen();JSONObject task=tasks.get(id);
            if(task==null||active.containsKey(id)||task.optBoolean("deletionPending",false)||
               !ControlNativeCognition.OPERATION.equals(task.opt("operation"))||!"blocked".equals(task.opt("status"))||
               DELETED_INPUT.equals(task.opt("blockKind"))||!hasConversation(task,conversation))return;
            JSONObject result=task.optJSONObject("result");
            if(result==null||!pkg.equals(result.opt("partnerPackage"))||!action.equals(result.opt("partnerAction"))||
               (!Boolean.TRUE.equals(result.opt("authorizationPending"))&&!requestId.equals(result.opt("providerRequestId")))||
               (result.has("providerRequestId")&&!requestId.equals(result.opt("providerRequestId"))))return;
            if("completed".equals(result.opt("providerObservation"))&&!"completed".equals(status))return;
            requireEvidenceAvailable(result);
            ControlObjectiveOutcome.HostFrame hostFrame=ControlObjectiveOutcome.beforeHostResolution(result);
            boolean finished="completed".equals(status);
            boolean answered=finished&&data!=null&&"provider_reported_metadata_only".equals(data.opt("scope"))
                &&data.optJSONObject("values")!=null&&data.getJSONObject("values").length()>0;
            String reason=answered?"observed_provider_metadata":finished?"awaiting_postcondition_evidence":"awaiting_provider_observation";
            if(status.equals(result.opt("providerObservation"))&&!answered)return;
            long now=System.currentTimeMillis();
            mutateLocked(()->{
                result.put("authorizationPending",false).put("providerRequestId",requestId)
                    .put("providerObservation",status).put("providerCompleted",finished).put("outputVerified",false)
                    .put("providerMetadata",data).put("answer",summary)
                    .put("answers",new JSONObject().put("status","provider-observation"))
                    .put("objectiveComplete",answered).put("blocked",!answered)
                    .put("state",answered?"answered":"awaiting-action").put("phase",answered?"done":"awaiting-action");
                // Keep the original objective ledger bound when a real
                // provider observation supersedes the pending proposal.
                // The whitelisted bound metadata above answers a read only;
                // it does not independently verify a requested world effect.
                if(answered)result.remove("blockKind");else result.put("blockKind",reason);
                ControlObjectiveOutcome.afterHostResolution(hostFrame,result,answered||PartnerDispatchPolicy.terminal(status));
                ControlObjectiveOutcome.View objective=ControlObjectiveOutcome.inspect(result);
                boolean objectiveFulfilled=objective.present()?objective.valid()&&objective.objectiveComplete():answered;
                String objectiveReason=objectiveFulfilled?reason:finished?"awaiting_postcondition_evidence":reason;
                task.put("objectiveComplete",objectiveFulfilled).put("updatedAt",now).put("reason",objectiveReason);
                if(objective.present()&&objective.valid())task.put("objectiveFulfillmentState",objective.fulfillment())
                    .put("meaningfulAnswerDelivered",objective.meaningful()).put("verifiedExternalEffect",objective.verifiedExternalEffect())
                    .put("independentlyDemonstratedCompetence",objective.independentCompetence()).put("successfulTransferEstablished",objective.transfer());
                if(objectiveFulfilled){
                    task.put("status","completed").put("completedAt",now);
                    task.remove("blockKind");
                }else{task.put("blockKind",objectiveReason);task.remove("completedAt");}
            });
            scheduleLocked();
        }
        changed();
    }

    /** No uncertain external effect is replayed on an unsupported self-report. */
    public JSONObject reconcile(String id,JSONObject receipt,boolean rerunAuthorized)throws Exception{
        ReceiptVerifier verifier;JSONObject owner,snapshot;
        synchronized(this){
            ensureOpen();owner=requireTask(id);verifier=receiptVerifier;
            if(active.containsKey(id)||!"blocked".equals(owner.opt("status"))||!"reconciliation_required".equals(owner.opt("reason")))
                throw new IllegalStateException("task_does_not_require_reconciliation");
            snapshot=copy(owner);
        }
        if(verifier==null||receipt==null)throw new IllegalArgumentException("independent_receipt_verification_required");
        JSONObject reviewed=copy(receipt);
        if(!verifier.verify(copy(snapshot.getJSONObject("request")),copy(reviewed)))
            throw new IllegalArgumentException("independent_receipt_verification_required");
        // A malformed completion flag is not evidence that a retry is safe,
        // even if another field happens to be a genuine Boolean.
        boolean typed=validCompletionFlags(reviewed)&&(!reviewed.has("completed")||reviewed.opt("completed") instanceof Boolean)
            &&(!reviewed.has("safeToRetry")||reviewed.opt("safeToRetry") instanceof Boolean);
        boolean completed=typed&&Boolean.TRUE.equals(reviewed.opt("completed"));
        boolean retry=typed&&Boolean.TRUE.equals(reviewed.opt("safeToRetry"))
            &&!Boolean.TRUE.equals(reviewed.opt("objectiveComplete"))&&!Boolean.TRUE.equals(reviewed.opt("blocked"));
        JSONObject result;synchronized(this){
            ensureOpen();JSONObject task=tasks.get(id);
            if(receiptVerifier!=verifier||task!=owner||active.containsKey(id)||!same(snapshot,copy(task)))
                throw new IllegalStateException("reconciliation_state_changed");
            mutateLocked(()->{
                task.put("reconciliation",reviewed).put("updatedAt",System.currentTimeMillis());
                if(DELETED_INPUT.equals(task.opt("blockKind"))){
                    // Settling uncertainty supplies no replacement for a deleted input.
                    if(completed||retry)task.put("reason",DELETED_INPUT);
                }else if(completed&&Boolean.FALSE.equals(reviewed.opt("objectiveComplete"))){
                    // Settle the observed effect, not its unresolved objective.
                    // Keep the receipt without promoting its text to scheduler controls.
                    task.put("status","blocked").put("reason","reconciled_objective_incomplete").put("blockKind","objective_incomplete")
                        .put("objectiveComplete",false).put("result",copy(reviewed)).put("computationReturnedAt",System.currentTimeMillis());
                    task.remove("completedAt");
                }else if(completed)task.put("status","completed").put("reason","independently_reconciled").put("result",copy(reviewed)).put("completedAt",System.currentTimeMillis());
                else if(rerunAuthorized&&retry)task.put("status","queued").put("reason","verified_retry_authorized");
                else task.put("reason","reconciliation_required");
            });scheduleLocked();result=publicTask(task);
        }changed();return result;
    }
    private static long reserve(long used,JSONObject task){
        long need=task.optLong("memoryBytes",-1);
        return need<0||Long.MAX_VALUE-used<need?Long.MAX_VALUE:used+need;
    }
    /** Plan a viable set of workers after actual stop acknowledgements.
     * Irreversible work is never interrupted by this policy. Already stopping
     * replayable work is not selected twice. Until a worker really stops,
     * scheduleLocked still charges its slot, memory and resource ownership. */
    private void reassessActiveLocked()throws Exception{
        long now=System.currentTimeMillis(),reserved=0;
        int kept=0;
        List<JSONObject> adjustable=new ArrayList<>();
        for(String id:active.keySet()){
            JSONObject task=requireTask(id);
            if(!task.optBoolean("replaySafe",false)){
                reserved=reserve(reserved,task);kept++;
            }else if(task.optString("requestedControl","").isEmpty())adjustable.add(task);
        }
        adjustable.sort(Comparator.comparingDouble((JSONObject t)->ControlAttentionPolicy.priority(t,now)).reversed()
            .thenComparingLong(t->t.optLong("lastServedTurn",0)).thenComparing(t->t.optString("id")));
        Map<String,String> suspend=new LinkedHashMap<>();
        for(JSONObject task:adjustable){
            ControlAttentionPolicy.Decision state=ControlAttentionPolicy.assess(health,task,reserved,kept,workerLimit,now);
            if(state.admitted){reserved=reserve(reserved,task);kept++;}
            else suspend.put(task.getString("id"),state.reason);
        }
        if(!suspend.isEmpty())mutateLocked(()->{
            for(Map.Entry<String,String> stop:suspend.entrySet())requireTask(stop.getKey())
                .put("requestedControl","suspend").put("reason","device_suspension_requested")
                .put("suspensionReason",stop.getValue()).put("updatedAt",now);
        });
    }
    /** Exact active native invocation IDs, without allocating a snapshot of
     * historical requests/results during actual memory pressure. A successor
     * attempt on the same task never inherits an older stop signal. */
    synchronized java.util.List<String> suspendedNativeInvocations(){
        java.util.ArrayList<String> stopped=new java.util.ArrayList<>();
        for(Execution execution:active.values()){
            JSONObject task=tasks.get(execution.id);
            if(task!=null&&"suspend".equals(task.optString("requestedControl"))&&
                task.optLong("attempts")==execution.attempt)stopped.add("work:"+execution.id+":"+execution.attempt);
        }
        return java.util.List.copyOf(stopped);
    }
    public void updateHealth(JSONObject telemetry)throws Exception{
        synchronized(this){
            // Device pressure can change while the task store is unavailable.
            // Preserve the sample for readmission, not permission to write or run.
            if(!closed&&!persistenceProblem.isEmpty()){
                if(telemetry!=null)health=copy(telemetry);
                return;
            }
            ensureOpen();health=telemetry==null?new JSONObject():copy(telemetry);
            reassessActiveLocked();scheduleLocked();
        }changed();
    }
    public void setWorkerLimit(int maximum)throws Exception{
        if(maximum<1)throw new IllegalArgumentException("positive_worker_limit_required");
        synchronized(this){ensureOpen();workerLimit=maximum;reassessActiveLocked();scheduleLocked();}changed();
    }
    public synchronized JSONObject snapshot()throws Exception{
        JSONArray rows=new JSONArray();int queued=0,blocked=0,completed=0;
        for(JSONObject task:tasks.values()){
            JSONObject row=publicTask(task);rows.put(row);
            if("queued".equals(row.optString("status")))queued++;if("blocked".equals(row.optString("status")))blocked++;if("completed".equals(row.optString("status")))completed++;
        }
        return new JSONObject().put("schema",SCHEMA).put("revision",revision).put("tasks",rows).put("running",active.size())
            .put("queued",queued).put("blocked",blocked).put("completed",completed).put("workerLimit",workerLimit)
            .put("closed",closed).put("executionAvailable",executionAvailable).put("automaticResourceRenewal",automaticResourceRenewal)
            .put("health",copy(health)).put("persistenceProblem",persistenceProblem).put("persistenceRetryable",retryableWrite);
    }
    public synchronized JSONObject task(String id)throws Exception{return publicTask(requireTask(id));}
    /** Coarse live Work status only; never copy requests, results or task payloads. */
    synchronized JSONArray presenceStatusRows()throws Exception{
        JSONArray rows=new JSONArray();
        for(JSONObject task:tasks.values()){
            String status=task.optString("status");
            if("running".equals(status)&&!active.containsKey(task.getString("id"))&&!persistenceProblem.isEmpty())status="blocked";
            JSONObject row=new JSONObject().put("status",status);
            JSONObject reassessment=task.optJSONObject("semanticReassessment");
            if(reassessment!=null&&Boolean.TRUE.equals(reassessment.opt("reassessmentRequired")))row.put("semanticReassessment",new JSONObject().put("reassessmentRequired",true));
            rows.put(row);
        }
        return rows;
    }
    synchronized boolean hasAutomaticWork(String project,String conversation,java.util.function.BooleanSupplier cancelled)throws Exception{
        for(JSONObject task:tasks.values()){
            if(cancelled.getAsBoolean())throw new InterruptedException("work_retrieval_cancelled");
            if(!active.containsKey(task.getString("id"))&&ControlWorkEvidence.automaticSelectable(task,project,conversation))return true;
        }
        return false;
    }
    /** Rank lightweight exact scoped Work metadata with the existing
     * source relevance mechanism. No copy of the complete Work journal or
     * unrelated result/checkpoint is required. */
    synchronized JSONArray automaticWorkChoices(String project,String conversation,String query,
                                                java.util.function.BooleanSupplier cancelled)throws Exception{
        AssistantMemorySearch ranker=new AssistantMemorySearch(query);
        for(JSONObject task:tasks.values()){
            if(cancelled.getAsBoolean())throw new InterruptedException("work_retrieval_cancelled");
            String id=task.getString("id");if(active.containsKey(id)||!ControlWorkEvidence.automaticSelectable(task,project,conversation))continue;
            JSONObject request=task.getJSONObject("request"),result=task.getJSONObject("result");
            ranker.add(id,project,request.getString("operation"),task.optString("objective","Native work")+" "+result.optString("state","settled"),
                task.optLong("updatedAt",task.optLong("createdAt",0)),true);
        }
        JSONArray selected=new JSONArray();
        for(AssistantMemorySearch.Hit hit:ranker.selectedHits()){
            if(cancelled.getAsBoolean())throw new InterruptedException("work_retrieval_cancelled");
            JSONObject choice=automaticWorkChoice(hit.id,project,conversation);
            if(choice!=null)selected.put(choice);
        }
        return selected;
    }
    synchronized JSONObject automaticWorkChoice(String id,String project,String conversation)throws Exception{
        JSONObject task=tasks.get(id);
        if(task==null||active.containsKey(id)||!ControlWorkEvidence.automaticSelectable(task,project,conversation))return null;
        return ControlWorkEvidence.selection(task,project,conversation);
    }
    /** Actual current project-visible goal identities. Other private
     * conversation-scoped Work is not imported. This is a volatile scheduler
     * observation, not a belief, new source grant or completion claim. */
    synchronized JSONObject projectIntentContinuity(String project,String conversation,String query)throws Exception{
        java.util.ArrayList<JSONObject> eligible=new java.util.ArrayList<>();AssistantMemorySearch ranker=new AssistantMemorySearch(query==null?"":query);
        for(JSONObject task:tasks.values()){
            JSONObject request=task.optJSONObject("request");if(request==null||!project.equals(request.optString("project","General"))||!ElysiumInitiative.visible(task)||!java.util.Set.of("queued","running","blocked","paused","completed").contains(task.optString("status")))continue;
            String owner=request.optString("conversation_id",request.optString("conversationId",""));if(!owner.isEmpty()&&!conversation.equals(owner))continue;
            String operation=request.optString("operation");if(!operation.startsWith("cognition.")||ControlNativeCognition.OPERATION.equals(operation)||"cognition.interact".equals(operation))continue;
            String objective=projectWorkObjective(task,request);if(objective.isBlank()||objective.length()>8192)continue;
            eligible.add(task);ranker.add(task.getString("id"),project,"Work original objective "+operation,objective+" "+task.optString("status"),task.optLong("updatedAt",0),true);
        }
        java.util.LinkedHashMap<String,JSONObject> selected=new java.util.LinkedHashMap<>();for(AssistantMemorySearch.Hit hit:ranker.selectedHits()){JSONObject t=tasks.get(hit.id);if(t!=null&&eligible.contains(t)){selected.put(hit.id,t);if(selected.size()>=16)break;}}
        eligible.sort((a,b)->{int p=Boolean.compare("completed".equals(a.optString("status")),"completed".equals(b.optString("status")));return p!=0?p:Long.compare(b.optLong("updatedAt",0),a.optLong("updatedAt",0));});
        for(JSONObject t:eligible){if(selected.size()>=24)break;selected.putIfAbsent(t.getString("id"),t);}
        long observed=System.currentTimeMillis();JSONArray rows=new JSONArray();for(JSONObject t:selected.values()){
            JSONObject req=t.getJSONObject("request"),result=t.optJSONObject("result");String id=t.getString("id"),objective=projectWorkObjective(t,req),requestPin=requestSha256(req),resultPin=result==null?"":requestSha256(result),status=t.getString("status");
            String root="project-work:"+requestSha256(new JSONObject().put("taskId",id).put("requestDigest",requestPin).put("resultDigest",resultPin).put("status",status));
            rows.put(new JSONObject().put("taskId",id).put("requestDigest",requestPin).put("resultDigest",resultPin).put("status",status).put("objective",objective).put("sourceRoot",root).put("observedAtMs",observed));
        }
        return new JSONObject().put("schema","asterion.control.project-work-intent-context/1").put("project",project).put("rows",rows).put("observedAtMs",observed).put("externalEffectsAuthorized",false);
    }
    private static String projectWorkObjective(JSONObject task,JSONObject request){
        for(String key:new String[]{"originalObjective","probeObjective","parallelOriginalObjective","objective"})if(request.opt(key) instanceof String value&&!value.isBlank())return value;
        return task.optString("objective","");
    }
    private boolean scopedPendingWork(JSONObject task,String project,String conversation){
        JSONObject request=task.optJSONObject("request");
        return request!=null&&(request.optString("operation").startsWith("cognition.")||groundedOperation(request.opt("operation")))&&
            project.equals(request.optString("project","General"))&&
            (request.optString("conversation_id","").isEmpty()||conversation.equals(request.opt("conversation_id")))&&
            java.util.Set.of("queued","running","blocked","paused").contains(task.optString("status"))&&
            !task.optBoolean("deletionPending",false);
    }
    synchronized boolean hasWorkStatus(String project,String conversation,java.util.function.BooleanSupplier cancelled)throws Exception{
        for(JSONObject task:tasks.values()){
            if(cancelled.getAsBoolean())throw new InterruptedException("work_status_cancelled");
            if(scopedPendingWork(task,project,conversation))return true;
        }
        return false;
    }
    private JSONObject workStatusSnapshot(JSONObject task,String project,String conversation,long observedAt)throws Exception{
        String id=task.getString("id");JSONObject request=task.getJSONObject("request");
        JSONObject snapshot=new JSONObject().put("taskId",id).put("project",project).put("conversation",conversation)
            .put("objective",task.optString("objective","Native Work")).put("operation",request.getString("operation"))
            .put("state",task.getString("status")).put("workerActive",active.containsKey(id))
            .put("objectiveComplete",task.optBoolean("objectiveComplete",false)).put("blockKind",task.optString("blockKind",""))
            .put("taskCreatedAt",task.getLong("createdAt")).put("observedAt",observedAt);
        ControlObjectiveOutcome.View outcome=ControlObjectiveOutcome.inspect(task.optJSONObject("result"));
        if(outcome.present()&&outcome.valid())snapshot.put("objectiveFulfillmentState",outcome.fulfillment()).put("meaningfulAnswerDelivered",outcome.meaningful())
            .put("verifiedExternalEffect",outcome.verifiedExternalEffect()).put("independentlyDemonstratedCompetence",outcome.independentCompetence()).put("successfulTransferEstablished",outcome.transfer());
        return snapshot;
    }
    /** Exact active invocation receipt for owner-selected Work manifestation.
     * A retained result can predate the current scheduler attempt: expose only
     * its receipt identity, never claim the active worker produced it. */
    private JSONObject manifestationStatus(JSONObject task,ElysiumWorkerManifestation.Pin pin,String project,String conversation,long observedAt)throws Exception{
        if(task==null||!project.equals(pin.project())||(!pin.conversation().isEmpty()&&!pin.conversation().equals(conversation))||
            !pin.equals(ElysiumWorkerManifestation.Pin.active(publicTask(task))))throw new SecurityException("work_manifestation_invocation_changed");
        JSONObject status=workStatusSnapshot(task,project,conversation,observedAt);
        // Existing Work result semantics may belong to a prior attempt.
        // Keep only the scheduler state and the separately identified receipt.
        for(String field:new String[]{"objectiveFulfillmentState","meaningfulAnswerDelivered","verifiedExternalEffect","independentlyDemonstratedCompetence","successfulTransferEstablished"})status.remove(field);
        JSONObject result=task.optJSONObject("result");
        return status.put("actualWorkerInvocationReceipt",new JSONObject().put("attempt",pin.attempt()).put("requestDigest",pin.requestDigest())
            .put("bundleDigest",pin.bundle()).put("laneId",pin.lane()).put("sourceSnapshotDigest",pin.source())
            .put("ownerConversation",pin.conversation()).put("actualRetainedResultPresent",result!=null)
            .put("actualRetainedResultDigest",result==null?"":requestSha256(result)).put("retainedResultAttributedToCurrentAttempt",false)
            .put("externalEffectsAuthorized",false));
    }
    synchronized ControlWorkEvidence.StatusAdmission exactManifestationStatus(ElysiumWorkerManifestation.Pin pin,String project,String conversation)throws Exception{
        if(pin==null)throw new SecurityException("work_manifestation_invocation_required");
        return ControlWorkEvidence.observedStatus(this,manifestationStatus(tasks.get(pin.taskId()),pin,project,conversation,System.currentTimeMillis()));
    }
    private boolean exactManifestationStatusCurrent(JSONObject observed,JSONObject task)throws Exception{
        JSONObject receipt=observed.getJSONObject("actualWorkerInvocationReceipt");
        ElysiumWorkerManifestation.Pin pin=new ElysiumWorkerManifestation.Pin(observed.getString("taskId"),observed.getLong("taskCreatedAt"),
            receipt.getLong("attempt"),observed.getString("project"),receipt.getString("ownerConversation"),receipt.getString("bundleDigest"),
            receipt.getString("laneId"),receipt.getString("sourceSnapshotDigest"),receipt.getString("requestDigest"));
        JSONObject now=manifestationStatus(task,pin,observed.getString("project"),observed.getString("conversation"),observed.getLong("observedAt"));
        return requestSha256(observed).equals(requestSha256(now));
    }
    /** Current owner-scoped task observations. The underlying scheduler
     * remains the only task owner; reading status never queues or resumes
     * anything, and no pending result is presented as completed. */
    synchronized JSONArray workStatusChoices(String project,String conversation,String query,
                                             java.util.function.BooleanSupplier cancelled)throws Exception{
        AssistantMemorySearch ranker=new AssistantMemorySearch(query);
        for(JSONObject task:tasks.values()){
            if(cancelled.getAsBoolean())throw new InterruptedException("work_status_cancelled");
            if(!scopedPendingWork(task,project,conversation))continue;
            JSONObject request=task.getJSONObject("request");String id=task.getString("id");
            ranker.add(id,project,"Work task status progress "+request.getString("operation"),
                task.optString("objective","Native Work")+" "+task.getString("status"),task.optLong("updatedAt",0),true);
        }
        JSONArray result=new JSONArray();long observedAt=System.currentTimeMillis();
        for(AssistantMemorySearch.Hit hit:ranker.selectedHits()){
            if(cancelled.getAsBoolean())throw new InterruptedException("work_status_cancelled");
            JSONObject task=tasks.get(hit.id);if(task!=null&&scopedPendingWork(task,project,conversation))
                result.put(workStatusSnapshot(task,project,conversation,observedAt));
        }
        return result;
    }
    /** A genuine captured status is immutable historical evidence. A task
     * moving from queued to running does not erase the old observation;
     * its current state must be refreshed separately. Deletion or scope/
     * identity withdrawal still invalidates the historical reference. */
    synchronized boolean workStatusObservationCurrent(JSONObject observed){
        try{
            JSONObject task=tasks.get(observed.getString("taskId")),request=task==null?null:task.optJSONObject("request");
            if(task==null||request==null||task.optBoolean("deletionPending",false))return false;
            if(observed.has("actualWorkerInvocationReceipt"))return exactManifestationStatusCurrent(observed,task);
            return observed.getLong("taskCreatedAt")==task.getLong("createdAt")&&
                observed.getString("project").equals(request.optString("project","General"))&&
                (request.optString("conversation_id","").isEmpty()||observed.getString("conversation").equals(request.opt("conversation_id")))&&
                observed.getString("objective").equals(task.optString("objective","Native Work"))&&
                observed.getString("operation").equals(request.getString("operation"));
        }catch(Exception changed){return false;}
    }
    /** A task may report new progress without changing the state we observed.
     * A changed state, worker activity, scope or owner objective revokes this
     * current-state reference before it can be delivered. */
    synchronized boolean workStatusCurrent(JSONObject observed){
        try{
            JSONObject task=tasks.get(observed.getString("taskId"));
            String project=observed.getString("project"),conversation=observed.getString("conversation");
            if(task==null)return false;
            if(observed.has("actualWorkerInvocationReceipt"))return exactManifestationStatusCurrent(observed,task);
            if(!scopedPendingWork(task,project,conversation))return false;
            JSONObject now=workStatusSnapshot(task,project,conversation,observed.getLong("observedAt"));
            return requestSha256(observed).equals(requestSha256(now));
        }catch(Exception changed){return false;}
    }
    /** Bound reviewed Work result; reject withdrawal or any changed receipt. */
    synchronized boolean reviewedResultCurrent(String id,String digest,String project,String conversation){
        try{
            JSONObject row=requireTask(id),request=row.optJSONObject("request"),result=row.optJSONObject("result");
            if(active.containsKey(id)||!java.util.Set.of("completed","blocked").contains(row.optString("status"))||
                row.optBoolean("deletionPending",false)||!row.optString("requestedControl","").isEmpty()||
                request==null||result==null||!project.equals(request.optString("project","General"))||
                !request.optString("conversation_id","").isEmpty()&&!conversation.equals(request.opt("conversation_id")))return false;
            if(ControlRepositoryAcquisition.retained(request)||"cognition.plan.learn".equals(request.opt("operation"))){
                ReviewedReceiptIndex index=reviewedReceiptIndexes.get(id);
                // Only these settled pure results are immutable. Partner
                // observation results are updated in place and never cached.
                if(index==null||index.request().get()!=request||index.result().get()!=result){
                    Set<String> references=new HashSet<>(),hashes=new HashSet<>();
                    collectEvidenceReferences(request,references);collectEvidenceReferences(result,references);
                    for(String reference:references)hashes.add(evidenceDigest(reference));
                    index=new ReviewedReceiptIndex(new java.lang.ref.WeakReference<>(request),new java.lang.ref.WeakReference<>(result),
                        requestSha256(result),Set.copyOf(hashes));reviewedReceiptIndexes.put(id,index);
                }
                return digest.equals(index.digest())&&java.util.Collections.disjoint(revokedEvidenceDigests,index.evidenceDigests());
            }
            if(!digest.equals(requestSha256(result)))return false;
            requireEvidenceAvailable(request);requireEvidenceAvailable(result);return true;
        }catch(Exception unavailable){return false;}
    }
    /** Exact settled repository index identity, without copying its entire result on every reasoning quantum. */
    synchronized boolean repositoryIndexCurrent(String id,String digest,String project){
        try{
            JSONObject row=requireTask(id),request=row.optJSONObject("request"),result=row.optJSONObject("result");
            return !active.containsKey(id)&&java.util.Set.of("completed","blocked").contains(row.optString("status"))&&
                !row.optBoolean("deletionPending",false)&&row.optString("requestedControl","").isEmpty()&&
                request!=null&&ControlRepositoryAcquisition.OPERATION.equals(request.opt("operation"))&&
                project.equals(request.opt("project"))&&Boolean.TRUE.equals(request.opt("ownerRepositoryPermission"))&&
                ControlRepositoryAcquisition.retained(request)&&result!=null&&"indexed".equals(result.opt("state"))&&
                Boolean.TRUE.equals(result.opt("complete"))&&digest.equals(result.opt("snapshotDigest"));
        }catch(Exception unavailable){return false;}
    }
    /** Read only immutable candidate identity at the audio publication fence.
     * Never copy the full acquired lexicon on each delivered PCM chunk. */
    synchronized boolean readingCandidateCurrent(String id,String revision){
        try{
            JSONObject row=requireTask(id),request=row.optJSONObject("request"),result=row.optJSONObject("result");
            JSONObject model=result==null?null:result.optJSONObject("readingModel");
            return !active.containsKey(id)&&java.util.Set.of("blocked","completed").contains(row.optString("status"))
                &&request!=null&&"cognition.language.acquire_corpus_readings".equals(request.opt("operation"))
                &&Boolean.TRUE.equals(request.opt("retainedCorpus"))&&Boolean.TRUE.equals(request.opt("ownerCorpusPermission"))
                &&Boolean.FALSE.equals(request.opt("automaticModelActivation"))&&result!=null&&"fitted_unaccepted".equals(result.opt("state"))
                &&Boolean.FALSE.equals(result.opt("activationAuthorized"))&&model!=null
                &&"asterion.control.japanese-lexeme-readings/1".equals(model.opt("schema"))
                &&revision.equals(model.opt("revision"))&&Boolean.FALSE.equals(model.opt("activationAuthorized"))
                &&Boolean.FALSE.equals(model.opt("pronunciationQualified"))
                &&(!result.has("hostRejectedResult")||Boolean.FALSE.equals(result.opt("hostRejectedResult")))
                &&!"objective_completion_invalid".equals(row.opt("blockKind"));
        }catch(Exception unavailable){return false;}
    }
    /** Exact owner-visible identity of an independently numerically qualified
     * dense language checkpoint. Raw packed bytes remain an internal Work
     * input; neither the choice list nor public result exposes them. */
    synchronized JSONObject reviewedSequencePredecessor(String id,String digest,String project,boolean includePacked)throws Exception{
        if(!reviewedResultCurrent(id,digest,project,""))throw new SecurityException("sequence_predecessor_revoked");
        JSONObject task=requireTask(id),request=task.getJSONObject("request"),result=task.getJSONObject("result");
        JSONObject scope=request.optJSONObject("sequenceScope");
        if(!"completed".equals(task.optString("status"))||!ControlSequenceWork.OP.equals(request.optString("operation"))||
            scope==null||!"native-candidate-study-complete".equals(result.optString("state"))||
            !result.optBoolean("candidateRetainedInPrivateWorkCheckpoint")||result.optBoolean("candidateActivated",true)||
            !ControlSequenceWork.numericalEvidence(result.optJSONObject("selectionAssessment"))||
            !ControlSequenceWork.numericalEvidence(result.optJSONObject("heldoutAssessment")))throw new SecurityException("sequence_predecessor_not_independently_qualified");
        if(scope.optBoolean("empiricalReferenceRequired")&&(result.optJSONObject("selectionEmpiricalReferenceComparison")==null||result.optJSONObject("heldoutEmpiricalReferenceComparison")==null||!result.getJSONObject("selectionEmpiricalReferenceComparison").optBoolean("referenceComparisonQualified")||!result.getJSONObject("heldoutEmpiricalReferenceComparison").optBoolean("referenceComparisonQualified")))throw new SecurityException("sequence_predecessor_not_independently_reference_qualified");
        JSONObject envelope=task.getJSONObject("checkpoint").getJSONObject("nativeComputation").getJSONObject("checkpoint");
        JSONObject cfg=envelope.optJSONObject("actualOriginalStructuralRoleConfiguration");
        if(cfg==null)cfg=scope.getJSONObject("configuration");
        requireEvidenceAvailable(envelope);
        String packed=envelope.optString("checkpointPacked",""),pin=envelope.optString("checkpointSha256","");
        if(packed.isEmpty()||!pin.matches("[a-f0-9]{64}")||!pin.equals(result.optString("checkpointSha256")))throw new SecurityException("sequence_predecessor_dense_checkpoint_changed");
        JSONArray groups=new JSONArray(),references=scope.getJSONArray("references");
        for(int i=0;i<references.length();i++)groups.put(references.getJSONObject(i).getString("sourceGroup"));
        JSONObject descriptor=new JSONObject().put("taskId",id).put("resultDigest",digest).put("project",project)
            .put("checkpointSha256",pin).put("configuration",copy(cfg)).put("originalSourceGroups",groups)
            .put("sourceDependencies",new JSONArray(request.getJSONArray("sourceDependencies").toString()))
            .put("selectionAssessmentPin",requestSha256(result.getJSONObject("selectionAssessment")))
            .put("heldoutAssessmentPin",requestSha256(result.getJSONObject("heldoutAssessment")));
        JSONArray learnedRoles=envelope.optJSONArray("actualOriginalStructuralRoleInventory");
        if(learnedRoles==null)learnedRoles=envelope.optJSONArray("actualOriginalFitStructuralRoleLabels");
        if(learnedRoles==null)learnedRoles=new JSONArray();
        if(learnedRoles.length()!=cfg.optInt("structural_role_classes",0))throw new SecurityException("exact native predecessor role inventory unavailable");
        descriptor.put("actualOriginalStructuralRoleInventory",new JSONArray(learnedRoles.toString()))
            .put("actualIndependentlyQualifiedStructuralRoles",ControlSequenceRoleCompetition.protectedRoles(result.optJSONObject("selectionAssessment"),result.optJSONObject("heldoutAssessment"),pin));
        JSONObject observed=ControlSequenceWork.reviewedObservedContextQualification(result.optJSONObject("selectionAssessment"),result.optJSONObject("heldoutAssessment"),pin);
        if(observed!=null)descriptor.put("actualIndependentlyQualifiedObservedContextLanguages",observed.getJSONArray("actualQualifiedOriginalLanguages")).put("actualIndependentlyQualifiedOriginalPrecedingContextLanguages",observed.getJSONArray("actualQualifiedOriginalPrecedingContextLanguages"));
        if("owned-causal-transformer".equals(cfg.optString("nativeArchitectureKind"))){JSONArray preceding=ControlSequenceWork.reviewedTransformerPrecedingContextQualification(result.optJSONObject("selectionAssessment"),result.optJSONObject("heldoutAssessment"),pin);if(preceding!=null&&preceding.length()>0)descriptor.put("actualIndependentlyQualifiedOriginalPrecedingContextLanguages",preceding).put("actualIndependentNativeCausalTransformerPrecedingContextEvidence",true);}
        java.util.Set<String> originalContextKinds=ControlSequenceWork.protectedOriginalContextKinds(result.optJSONObject("selectionAssessment"),result.optJSONObject("heldoutAssessment"),pin);
        if(!originalContextKinds.isEmpty())descriptor.put("actualIndependentlyQualifiedOriginalContextKinds",new JSONArray(originalContextKinds));
        if(includePacked)descriptor.put("checkpointPacked",packed);
        return descriptor;
    }
    /** Explicitly reviewed Work may contribute independently measured role
     * and/or contextual numerical competence. A context specialist need not
     * have a structural head or qualified role labels. No activation,
     * generation authority or new source access follows. */
    synchronized JSONObject reviewedSequenceRoleCandidate(String id,String digest,String project,String conversation,boolean includePacked)throws Exception{
        if(!reviewedResultCurrent(id,digest,project,conversation))throw new SecurityException("reviewed_structural_role_work_revoked");
        JSONObject task=requireTask(id),request=task.getJSONObject("request"),result=task.getJSONObject("result"),scope=request.optJSONObject("sequenceScope");String state=result.optString("state");JSONObject decision=result.optJSONObject("architectureDecision");
        boolean structuralSpecialist="native-structural-specialist-candidate-retained".equals(state)&&result.optBoolean("actualIncumbentRemainsSelected")&&result.optJSONObject("actualOriginalStructuralRoleCompetition")!=null&&result.getJSONObject("actualOriginalStructuralRoleCompetition").optBoolean("actualRoleSpecialistCanBeRetainedSeparately");
        boolean contextSpecialist="native-context-specialist-candidate-retained".equals(state)&&result.optBoolean("actualIncumbentRemainsSelected")&&decision!=null&&decision.optBoolean("actualSeparateContextSpecialistRetained")&&Boolean.FALSE.equals(decision.opt("candidateActivated"));
        if(!"completed".equals(task.optString("status"))||!ControlSequenceWork.OP.equals(request.optString("operation"))||scope==null||!Boolean.FALSE.equals(scope.opt("activationAuthorized"))||(!"native-candidate-study-complete".equals(state)&&!structuralSpecialist&&!contextSpecialist)||!result.optBoolean("candidateRetainedInPrivateWorkCheckpoint")||result.optBoolean("candidateActivated",true))throw new SecurityException("reviewed_structural_role_work_not_current");
        JSONObject envelope=task.getJSONObject("checkpoint").getJSONObject("nativeComputation").getJSONObject("checkpoint");requireEvidenceAvailable(envelope);String pin=envelope.getString("checkpointSha256");String packed=envelope.optString("checkpointPacked","");if(packed.isEmpty()||!pin.matches("[a-f0-9]{64}")||!pin.equals(result.optString("checkpointSha256"))||contextSpecialist&&!pin.equals(decision.optString("challengerCheckpointSha256")))throw new SecurityException("reviewed_structural_role_checkpoint_changed");
        JSONObject selectionAssessment=result.getJSONObject("selectionAssessment"),heldAssessment=result.getJSONObject("heldoutAssessment");
        if(!pin.equals(selectionAssessment.optString("checkpointSha256"))||!pin.equals(heldAssessment.optString("checkpointSha256"))||!requestSha256(selectionAssessment).equals(requestSha256(envelope.getJSONObject("selectionAssessment")))||!requestSha256(heldAssessment).equals(requestSha256(envelope.getJSONObject("heldoutAssessment"))))throw new SecurityException("reviewed_original_independent_assessment_changed");
        JSONObject cfg=envelope.optJSONObject("actualOriginalStructuralRoleConfiguration");if(cfg==null)cfg=scope.getJSONObject("configuration");
        JSONObject selection=selectionAssessment.optJSONObject("actualOriginalRoleAssessment"),held=heldAssessment.optJSONObject("actualOriginalRoleAssessment");
        boolean roles=scope.optBoolean("originalStructuralRoleCapacityAdmitted")&&cfg.optInt("structural_role_classes",0)>0&&reviewedRolePartition(selection,pin,"selection")&&reviewedRolePartition(held,pin,"heldout");
        JSONObject out=new JSONObject().put("taskId",id).put("resultDigest",digest).put("checkpointSha256",pin)
            .put("selectionRoleAssessmentDigest",roles?selection.getString("actualRoleAssessmentDigest"):JSONObject.NULL).put("heldoutRoleAssessmentDigest",roles?held.getString("actualRoleAssessmentDigest"):JSONObject.NULL)
            .put("actualReviewedStructuralRoleComponent",roles).put("selectionContextAssessmentDigest",requestSha256(selectionAssessment)).put("heldoutContextAssessmentDigest",requestSha256(heldAssessment));
        JSONObject latent=null;if(reviewedLatentPartition(selectionAssessment,pin)&&reviewedLatentPartition(heldAssessment,pin)&&!selectionAssessment.getString("evaluationSourceDigest").equals(heldAssessment.getString("evaluationSourceDigest"))&&reviewedLatentPartitionsDisjoint(selectionAssessment,heldAssessment)){
            latent=new JSONObject().put("schema","asterion.control.reviewed-latent-context-qualification/1").put("exactCheckpointSha256",pin).put("selectionAssessmentDigest",requestSha256(selectionAssessment)).put("heldoutAssessmentDigest",requestSha256(heldAssessment)).put("selectionEvaluationSourceDigest",selectionAssessment.getString("evaluationSourceDigest")).put("heldoutEvaluationSourceDigest",heldAssessment.getString("evaluationSourceDigest")).put("actualOriginalSelectionAndHeldQualified",true).put("candidateActivated",false).put("externalEffectsAuthorized",false);out.put("actualReviewedLatentContextQualification",latent);
        }
        JSONObject observed=ControlSequenceWork.reviewedObservedContextQualification(selectionAssessment,heldAssessment,pin);if(observed!=null)out.put("actualReviewedObservedContextQualification",observed);
        JSONObject causal=ControlSequenceWork.reviewedCausalContextQualification(selectionAssessment,heldAssessment,pin);if(causal!=null)out.put("actualReviewedCausalContextQualification",causal);
        boolean contextQualified=latent!=null||causal!=null||observed!=null&&observed.getJSONArray("actualQualifiedOriginalPrecedingContextLanguages").length()>0;
        if(contextQualified){JSONObject plan=envelope.optJSONObject("corpusPlan");if(plan==null||!requestSha256(plan).equals(envelope.optString("corpusPlanSha256"))||!reviewedContextPartitions(plan)){if(!roles||contextSpecialist)throw new SecurityException("reviewed_original_context_partition_plan_changed");contextQualified=false;latent=null;observed=null;causal=null;out.remove("actualReviewedLatentContextQualification");out.remove("actualReviewedObservedContextQualification");out.remove("actualReviewedCausalContextQualification");}else out.put("actualOriginalContextCorpusPlanSha256",envelope.getString("corpusPlanSha256")).put("actualOriginalContextSelectionOrderedRowsPin",plan.getJSONObject("selection").getString("orderedRowsPin")).put("actualOriginalContextHeldoutOrderedRowsPin",plan.getJSONObject("heldout").getString("orderedRowsPin"));}
        if((!roles&&!contextQualified)||contextSpecialist&&!contextQualified)throw new SecurityException("reviewed_structural_or_context_independent_receipts_missing");
        out.put("actualIndependentlyReviewedContextComponent",contextQualified).put("actualReviewedContextOnlyCandidate",!roles&&contextQualified).put("candidateActivated",false).put("externalEffectsAuthorized",false);
        if(includePacked){out.put("checkpointPacked",packed).put("configuration",copy(cfg)).put("request",copy(request));if(roles)out.put("selectionRoleAssessment",copy(selection)).put("heldoutRoleAssessment",copy(held));if(contextQualified)out.put("selectionContextAssessment",copy(selectionAssessment)).put("heldoutContextAssessment",copy(heldAssessment));if(observed!=null)out.put("selectionObservedContextAssessment",copy(selectionAssessment.getJSONObject("actualOriginalObservedContextAssessment"))).put("heldoutObservedContextAssessment",copy(heldAssessment.getJSONObject("actualOriginalObservedContextAssessment")));}
        return out;
    }
    private static boolean reviewedContextPartitions(JSONObject plan)throws Exception{
        Set<String> all=new java.util.HashSet<>(),ordered=new java.util.HashSet<>();for(String p:new String[]{"train","selection","heldout"}){JSONObject row=plan.optJSONObject(p);if(row==null||!row.optString("orderedRowsPin").matches("[a-f0-9]{64}")||!ordered.add(row.getString("orderedRowsPin")))return false;JSONArray pins=row.optJSONArray("rowPins");if(pins==null||pins.length()==0)return false;for(int i=0;i<pins.length();i++){String pin=pins.optString(i,"");if(!pin.matches("[a-f0-9]{64}")||!all.add(pin))return false;}}return true;
    }
    private static boolean reviewedRolePartition(JSONObject row,String pin,String partition){return row!=null&&"asterion.control.native-original-role-assessment/2".equals(row.opt("schema"))&&partition.equals(row.opt("originalPartition"))&&pin.equals(row.optString("exactCheckpointSha256"))&&row.optString("actualRoleAssessmentDigest").matches("[a-f0-9]{64}")&&!row.optBoolean("weightsUpdated",true)&&row.optBoolean("exactSourceAndTextDisjoint");}
    /** Reopen the original independent selection and reserved partition
     * comparisons, never infer a latent qualification from a role result. */
    private static boolean reviewedLatentPartition(JSONObject assessment,String pin){
        if(!pin.equals(assessment.optString("checkpointSha256"))||!assessment.optBoolean("assessmentComplete")||
            !assessment.optBoolean("exactSourceAndTextDisjoint")||!Boolean.FALSE.equals(assessment.opt("candidateActivated"))||
            !Boolean.FALSE.equals(assessment.opt("weightsUpdated"))||
            !assessment.optString("evaluationSourceDigest").matches("[a-f0-9]{64}"))return false;
        JSONObject compared=assessment.optJSONObject("latentContextExpertCompetition");
        if(compared==null||!compared.optBoolean("independentlyQualifiedForThisPartition")||
            !compared.optBoolean("actualSameOriginalTokenAndContextComparisons")||
            !Boolean.FALSE.equals(compared.opt("candidateActivated"))||compared.optLong("actualLatentContextualAppliedTargets")<=0||
            !compared.optString("actualExactSuffixCheckpointSha256").matches("[a-f0-9]{64}")||
            pin.equals(compared.optString("actualExactSuffixCheckpointSha256")))return false;
        JSONArray groups=compared.optJSONArray("actualLatentAppliedIndependentSourceGroups");
        if(groups==null||groups.length()<2)return false;
        Set<String> seen=new java.util.HashSet<>();
        for(int i=0;i<groups.length();i++){String group=groups.optString(i,"");if(!group.matches("[a-f0-9]{64}")||!seen.add(group))return false;}
        return true;
    }
    private static boolean reviewedLatentPartitionsDisjoint(JSONObject selection,JSONObject held)throws Exception{
        JSONObject a=selection.getJSONObject("latentContextExpertCompetition"),b=held.getJSONObject("latentContextExpertCompetition");
        if(!a.getString("actualExactSuffixCheckpointSha256").equals(b.getString("actualExactSuffixCheckpointSha256")))return false;
        Set<String> seen=new java.util.HashSet<>();JSONArray x=a.getJSONArray("actualLatentAppliedIndependentSourceGroups"),y=b.getJSONArray("actualLatentAppliedIndependentSourceGroups");
        for(int i=0;i<x.length();i++)seen.add(x.getString(i));
        for(int i=0;i<y.length();i++)if(seen.contains(y.getString(i)))return false;
        return true;
    }
    /** A numerical model may contribute read-only ordinary language proposals
     * only from an exact already retained, independently assessed project study.
     * Token/context evidence is not final conversational qualification. The
     * selected architecture competition continues to own incumbent retention. */
    synchronized JSONObject reviewedDialogueCandidate(String project,String conversation,boolean packed)throws Exception{
        java.util.ArrayList<JSONObject> eligible=new java.util.ArrayList<>();
        for(JSONObject row:tasks.values()){
            JSONObject req=row.optJSONObject("request"),result=row.optJSONObject("result");
            if(req==null||result==null||!ControlSequenceWork.OP.equals(req.optString("operation"))||
                !project.equals(req.optString("project"))||!req.optString("conversation_id","").isEmpty()&&!conversation.equals(req.optString("conversation_id")))continue;
            JSONObject scope=req.optJSONObject("sequenceScope");
            // Ordinary proposal admission never resurrects the rejected
            // 4%-accuracy predecessor or a numerical source with no actual
            // held out comparison against the same empirical reference.
            if(scope==null||!scope.optBoolean("empiricalReferenceRequired")||
                result.optLong("corroboratedAssistantSourceTargets",0)<=0)continue;
            JSONObject selectionReference=result.optJSONObject("selectionEmpiricalReferenceComparison"),heldReference=result.optJSONObject("heldoutEmpiricalReferenceComparison");
            if(selectionReference!=null&&Boolean.FALSE.equals(selectionReference.opt("actualCompleteCandidateFitDigestMatchesReference"))||heldReference!=null&&Boolean.FALSE.equals(heldReference.opt("actualCompleteCandidateFitDigestMatchesReference")))continue;
            try{
                String id=row.getString("id"),digest=requestSha256(result);
                JSONObject candidate=reviewedSequencePredecessor(id,digest,project,false);
                if(candidate==null||candidate.optJSONArray("actualIndependentlyQualifiedOriginalPrecedingContextLanguages")==null||
                    candidate.getJSONArray("actualIndependentlyQualifiedOriginalPrecedingContextLanguages").length()==0)continue;
                String actualPacked=row.getJSONObject("checkpoint").getJSONObject("nativeComputation").getJSONObject("checkpoint").getString("checkpointPacked");
                candidate.put("actualNativePackedCheckpointCharacterExtent",actualPacked.length());
                eligible.add(new JSONObject().put("candidate",candidate).put("createdAt",row.optLong("createdAt",0))
                    .put("architectureDecision",result.optJSONObject("architectureDecision")));
            }catch(Exception unavailable){}
        }
        if(eligible.isEmpty())return null;
        // Independent source partitions need not be comparable across studies.
        // Keep the oldest still-qualified lineage until the already existing
        // matched native competition establishes an actual successor. An
        // unrelated later completion is not grounds to discard competence.
        eligible.sort(java.util.Comparator.comparingLong((JSONObject r)->r.optLong("createdAt"))
            .thenComparing(r->r.optJSONObject("candidate").optString("taskId")));
        JSONObject selected=eligible.get(0).getJSONObject("candidate");
        java.util.Set<String> lineage=new java.util.HashSet<>();lineage.add(selected.getString("taskId"));
        boolean changed;do{changed=false;for(JSONObject row:eligible){
            JSONObject next=row.getJSONObject("candidate"),decision=row.optJSONObject("architectureDecision");
            if(lineage.contains(next.optString("taskId"))||decision==null||!"native-architecture-candidate-selected".equals(decision.optString("state"))||
                !next.optString("checkpointSha256").equals(decision.optString("selectedCheckpointSha256"))||
                !decision.optBoolean("sameFreshSourceComparisonsEstablished")||!decision.optBoolean("allNumericalNonRegressionCriteriaPassed")||
                !decision.optBoolean("actualPriorQualifiedObservedContextLanguagesRetained")||!decision.optBoolean("actualPriorQualifiedOriginalContextKindsRetained"))continue;
            JSONObject prior=decision.optJSONObject("exactPriorArchitectureWork");
            if(prior==null||!selected.optString("taskId").equals(prior.optString("taskId"))||
                !selected.optString("resultDigest").equals(prior.optString("resultDigest"))||
                !selected.optString("checkpointSha256").equals(prior.optString("checkpointSha256"))||
                next.optString("checkpointSha256").equals(selected.optString("checkpointSha256")))continue;
            selected=next;lineage.add(next.getString("taskId"));changed=true;break;
        }}while(changed);
        if(!packed)return selected;
        JSONObject current=reviewedSequencePredecessor(selected.getString("taskId"),selected.getString("resultDigest"),project,true);
        current.put("request",copy(requireTask(selected.getString("taskId")).getJSONObject("request")));return current;
    }
    /** Review a compact exact existing predecessor without copying its packed
     * weights into the UI or opening an assessment/training invocation. */
    synchronized JSONObject reviewedSequenceModelReport(String id,String digest,String project,String conversation)throws Exception{
        if(!reviewedResultCurrent(id,digest,project,conversation))throw new SecurityException("Original reviewed model withdrawn");
        JSONObject descriptor=reviewedSequencePredecessor(id,digest,project,false),task=requireTask(id),request=task.getJSONObject("request");
        return ControlNativeModelReview.project(descriptor,request,task.getJSONObject("result")).put("reviewedSourceRequest",copy(request));
    }
    synchronized JSONArray reviewedSequencePredecessorChoices(String project)throws Exception{
        JSONArray choices=new JSONArray();
        for(JSONObject row:tasks.values()){
            JSONObject request=row.optJSONObject("request"),result=row.optJSONObject("result");
            if(request==null||result==null||!ControlSequenceWork.OP.equals(request.optString("operation"))||!project.equals(request.optString("project")))continue;
            try{choices.put(reviewedSequencePredecessor(row.getString("id"),requestSha256(result),project,false));}catch(Exception ineligible){}
        }
        return choices;
    }
    synchronized JSONObject readingCandidateRequest(String id,String revision)throws Exception{
        if(!readingCandidateCurrent(id,revision))throw new SecurityException("reading_candidate_revoked");
        return copy(requireTask(id).getJSONObject("request"));
    }
    synchronized JSONObject readingCandidateModel(String id,String revision)throws Exception{
        if(!readingCandidateCurrent(id,revision))throw new SecurityException("reading_candidate_revoked");
        return copy(requireTask(id).getJSONObject("result").getJSONObject("readingModel"));
    }
    public void retryPersistence()throws Exception{
        synchronized(this){
            if(closed)throw new IllegalStateException("task_scheduler_closed");
            recoverStoreLocked();scheduleLocked();
        }changed();
    }
    // A maintenance recovery never opens admission. The host must first
    // reconcile any pending deletions and recheck actual availability.
    synchronized boolean recoverTransientWrite()throws Exception{
        if(!transientWritePending())return false;
        recoverStoreLocked();executionAvailable=false;return true;
    }
    private void recoverStoreLocked()throws Exception{
        boolean unchanged;
        try{unchanged=sealUnchanged();}
        catch(Exception unreadable){persistenceProblem="task_seal_unreadable";retryableWrite=false;throw unreadable;}
        if(!unchanged){persistenceProblem="task_seal_changed";retryableWrite=false;throw new IOException(persistenceProblem);}
        // Recovery is itself a transaction. A second failed seal must
        // expose neither an uncommitted outcome nor a runnable proof.
        transactLocked(()->{
            for(java.util.Iterator<JSONObject> it=tasks.values().iterator();it.hasNext();){
                JSONObject task=it.next();
                if(active.containsKey(task.getString("id")))continue;
                if(task.optBoolean("deletionPending",false))it.remove();
                else if("running".equals(task.opt("status")))recoverInterrupted(task,"durability_interrupted");
            }
        });
        persistenceProblem="";retryableWrite=false;
    }
    private boolean sealUnchanged()throws Exception{
        java.nio.file.Path path=stateFile.toPath();
        if(lastSealDigest==null)return Files.notExists(path,java.nio.file.LinkOption.NOFOLLOW_LINKS);
        if(!Files.isRegularFile(path,java.nio.file.LinkOption.NOFOLLOW_LINKS))return false;
        MessageDigest digest=MessageDigest.getInstance("SHA-256");
        try(java.io.InputStream stream=Files.newInputStream(path)){
            byte[] buffer=new byte[8192];int count;
            while((count=stream.read(buffer))!=-1)digest.update(buffer,0,count);
        }
        return MessageDigest.isEqual(lastSealDigest,digest.digest());
    }
    // The request sealed in the task store is the identity. Never hash the
    // worker's detached copy after it receives requestId or resume metadata.
    /** Exact compact JSON transport extent without constructing an entire
     * source record string merely to reserve working memory. Escaping and
     * numeric formatting use the same JSONObject implementation as transport. */
    static long compactJsonUtf8Extent(Object value)throws Exception{
        if(value instanceof JSONObject object){
            long total=2;boolean comma=false;
            for(java.util.Iterator<String> it=object.keys();it.hasNext();){String key=it.next();
                if(comma)total=Math.addExact(total,1);comma=true;
                total=Math.addExact(total,Math.addExact(JSONObject.quote(key).getBytes(StandardCharsets.UTF_8).length,1L));
                total=Math.addExact(total,compactJsonUtf8Extent(object.get(key)));
            }
            return total;
        }
        if(value instanceof JSONArray array){long total=2;for(int i=0;i<array.length();i++){if(i>0)total=Math.addExact(total,1);total=Math.addExact(total,compactJsonUtf8Extent(array.get(i)));}return total;}
        if(value==null||JSONObject.NULL.equals(value))return 4;
        if(value instanceof String text)return JSONObject.quote(text).getBytes(StandardCharsets.UTF_8).length;
        if(value instanceof Boolean)return Boolean.TRUE.equals(value)?4:5;
        if(value instanceof Number number)return JSONObject.numberToString(number).getBytes(StandardCharsets.UTF_8).length;
        return JSONObject.quote(value.toString()).getBytes(StandardCharsets.UTF_8).length;
    }
    public static String requestSha256(JSONObject request)throws Exception{
        if(request==null)throw new IllegalArgumentException("typed_request_required");
        MessageDigest digest=MessageDigest.getInstance("SHA-256");
        digestValue(digest,request);return hex(digest.digest());
    }
    private static void digestValue(MessageDigest digest,Object value)throws Exception{
        if(value instanceof JSONObject){
            JSONObject object=(JSONObject)value;List<String> keys=new ArrayList<>();
            for(java.util.Iterator<String> it=object.keys();it.hasNext();)keys.add(it.next());
            keys.sort(String::compareTo);digest.update((byte)'{');
            boolean comma=false;
            for(String key:keys){
                if(comma)digest.update((byte)',');comma=true;
                digestValue(digest,key);digest.update((byte)':');digestValue(digest,object.get(key));
            }
            digest.update((byte)'}');
        }else if(value instanceof JSONArray){
            JSONArray array=(JSONArray)value;digest.update((byte)'[');
            for(int i=0;i<array.length();i++){if(i>0)digest.update((byte)',');digestValue(digest,array.get(i));}
            digest.update((byte)']');
        }else{
            String encoded;
            if(value instanceof String)encoded=JSONObject.quote((String)value);
            else if(value==JSONObject.NULL)encoded="null";
            else if(value instanceof Number)encoded=JSONObject.numberToString((Number)value);
            else if(value instanceof Boolean)encoded=value.toString();
            else throw new IllegalArgumentException("invalid_request_value");
            if(!StandardCharsets.UTF_8.newEncoder().canEncode(encoded))throw new IllegalArgumentException("invalid_request_text");
            digest.update(encoded.getBytes(StandardCharsets.UTF_8));
        }
    }
    private static final String DEDUCE="reasoning.deduce",COUNTERFACTUAL="reasoning.counterfactual";
    private static boolean groundedOperation(Object op){return DEDUCE.equals(op)||COUNTERFACTUAL.equals(op);}
    private static boolean branchPin(Object op,JSONObject object){
        return object!=null&&(COUNTERFACTUAL.equals(op)?pin(object.opt("branch_digest")):!object.has("branch_digest"));
    }
    private static final String CONTINUATION="asterion.control.reasoning-continuation/1";
    private static final String GROUND="asterion.control.grounded-reasoning/1";
    private static final class InvalidContinuation extends Exception {
        final String kind;
        InvalidContinuation(String kind){super(kind);this.kind=kind;}
    }
    private static void valid(boolean condition)throws InvalidContinuation{
        if(!condition)throw new InvalidContinuation("reasoning_checkpoint_invalid");
    }
    private static boolean integer(Object value,long expected){
        return (value instanceof Integer||value instanceof Long)&&((Number)value).longValue()==expected;
    }
    private static boolean pin(Object digest){
        return digest instanceof String&&((String)digest).matches("[0-9a-f]{64}");
    }
    // Exact JSON equality without depending on JSONObject iteration order or
    // comparing stringified numbers, booleans and strings as the same type.
    private static boolean same(Object a,Object b)throws Exception{
        if(a==b)return true;
        if(a instanceof JSONObject&&b instanceof JSONObject){
            JSONObject x=(JSONObject)a,y=(JSONObject)b;if(x.length()!=y.length())return false;
            for(java.util.Iterator<String> it=x.keys();it.hasNext();){
                String key=it.next();if(!y.has(key)||!same(x.get(key),y.get(key)))return false;
            }
            return true;
        }
        if(a instanceof JSONArray&&b instanceof JSONArray){
            JSONArray x=(JSONArray)a,y=(JSONArray)b;if(x.length()!=y.length())return false;
            for(int i=0;i<x.length();i++)if(!same(x.get(i),y.get(i)))return false;
            return true;
        }
        return a!=null&&b!=null&&a.equals(b);
    }
    private static void extendsProof(JSONArray before,JSONArray after,boolean advance)throws Exception{
        valid(before!=null&&after!=null&&after.length()>=before.length());
        for(int i=0;i<before.length();i++)valid(same(before.get(i),after.get(i)));
        if(advance&&before.length()==after.length())throw new InvalidContinuation("reasoning_no_progress");
    }
    private static void validateProofIds(JSONArray steps)throws Exception{
        valid(steps!=null);
        Set<String> ids=new HashSet<>();
        for(int i=0;i<steps.length();i++){
            JSONObject row=steps.optJSONObject(i);
            valid(row!=null&&row.opt("id") instanceof String&&!row.getString("id").isEmpty()&&ids.add(row.getString("id")));
        }
    }
    private static void validateSeed(Object operation,JSONObject seed)throws Exception{
        valid(seed!=null&&pin(seed.opt("input_digest"))&&branchPin(operation,seed));
        validateProofIds(seed.optJSONArray("derivations"));
    }
    // Persistence protects the transport. The native operation must still
    // replay the steps: this boundary does not confer truth or qualification.
    private static void validateEnvelope(JSONObject task,JSONObject value,long attempt)throws Exception{
        JSONObject request=task.getJSONObject("request");
        String operation=task.optString("operation");
        valid(value!=null&&task.optBoolean("replaySafe",false)&&groundedOperation(operation)
            &&operation.equals(request.has("operation")?request.opt("operation"):request.opt("op"))
            &&(!request.has("op")||operation.equals(request.opt("op"))));
        valid(CONTINUATION.equals(value.opt("schema"))&&operation.equals(value.opt("operation"))
            &&task.getString("id").equals(value.opt("taskId"))&&attempt>0&&integer(value.opt("attempt"),attempt)
            &&requestSha256(request).equals(value.opt("requestSha256"))&&pin(value.opt("queryDigest")));
        JSONObject kernel=value.optJSONObject("kernelCheckpoint");
        valid(kernel!=null&&pin(kernel.opt("input_digest"))&&branchPin(operation,kernel));
        JSONArray steps=kernel.optJSONArray("derivations");
        valid(steps!=null&&integer(value.opt("completedWork"),steps.length()));
        validateProofIds(steps);
        JSONObject seed=request.optJSONObject("checkpoint");
        if(request.has("checkpoint")){
            valid(seed!=null&&branchPin(operation,seed)&&same(kernel.opt("branch_digest"),seed.opt("branch_digest"))&&kernel.getString("input_digest").equals(seed.opt("input_digest")));
            extendsProof(seed.optJSONArray("derivations"),steps,true);
        }else if(steps.length()==0)throw new InvalidContinuation("reasoning_no_progress");
    }
    private static void validateAdvance(JSONObject task,JSONObject previous,JSONObject next,long attempt)throws Exception{
        validateEnvelope(task,next,attempt);
        if(previous==null)return;
        JSONObject current=next.getJSONObject("kernelCheckpoint"),prior=previous.getJSONObject("kernelCheckpoint");
        valid(current.getString("input_digest").equals(prior.opt("input_digest"))
            &&same(current.opt("branch_digest"),prior.opt("branch_digest"))
            &&next.getString("queryDigest").equals(previous.opt("queryDigest")));
        extendsProof(prior.optJSONArray("derivations"),current.optJSONArray("derivations"),true);
    }
    private static void validateStored(JSONObject task,JSONObject value)throws Exception{
        long written=value==null?0:value.optLong("attempt",0);
        valid(written>0&&written<=task.optLong("attempts",0));
        validateEnvelope(task,value,written);
    }
    private static JSONObject continuation(JSONObject task)throws Exception{
        return task.getJSONObject("checkpoint").optJSONObject("continuation");
    }
    private static boolean pending(JSONObject task){
        return task.optBoolean("continuationPending",false);
    }
    private static boolean cognitivePending(JSONObject task){return task.optBoolean("cognitiveContinuationPending",false);}
    private static boolean runnableContinuation(JSONObject task){return pending(task)||cognitivePending(task);}
    private static boolean hasNativeCursor(JSONObject task){
        JSONObject envelope=task.optJSONObject("checkpoint");
        if(envelope==null)return false;
        JSONObject request;
        if("cognition.converse".equals(task.optString("operation"))){
            JSONObject context=envelope.optJSONObject("nativeCognition");
            request=context==null?null:context.optJSONObject("nativeRequest");
        }else request=envelope.optJSONObject("nativeComputation");
        return request!=null&&(request.optJSONObject("checkpoint")!=null||request.optJSONObject("generationCheckpoint")!=null);
    }
    public final class Execution{
        private final String id;private final long attempt;
        private boolean invoked,advanced,nativeQuantumSaved,nativeYield,pauseWithdrawn;
        private volatile long handlerEnteredNanos=Long.MIN_VALUE,handlerReturnedNanos=Long.MIN_VALUE;
        private final Set<String> deletions=new HashSet<>();
        private Execution(String id,long attempt){this.id=id;this.attempt=attempt;}
        public String taskId(){return id;}public long attempt(){return attempt;}
        public String requestSha256()throws Exception{
            synchronized(ControlCognitiveTasks.this){
                checkCancelled();JSONObject task=requireTask(id);requireActive(task,this);
                return ControlCognitiveTasks.requestSha256(task.getJSONObject("request"));
            }
        }
        public JSONObject checkpoint()throws Exception{
            synchronized(ControlCognitiveTasks.this){
                checkCancelled();JSONObject task=requireTask(id);requireActive(task,this);
                return copy(task.getJSONObject("checkpoint"));
            }
        }
        public JSONArray dependencies()throws Exception{
            synchronized(ControlCognitiveTasks.this){
                checkCancelled();JSONObject task=requireTask(id);
                JSONArray result=new JSONArray();JSONArray ids=task.getJSONArray("dependencies");
                for(int i=0;i<ids.length();i++){JSONObject dependency=requireTask(ids.getString(i));result.put(new JSONObject().put("id",dependency.getString("id")).put("result",copy(dependency.getJSONObject("result"))));}
                return result;
            }
        }
        public void checkpoint(JSONObject value)throws Exception{
            boolean written=false;
            synchronized(ControlCognitiveTasks.this){JSONObject task=requireTask(id);requireActive(task,this);checkCancelled();JSONObject detached=value==null?new JSONObject():copy(value);
                requireEvidenceAvailable(detached);
                JSONObject prior=continuation(task),next=detached.optJSONObject("continuation");
                boolean fresh=next!=null&&!same(prior,next);
                if(detached.has("continuation")||prior!=null)valid(next!=null);
                if(fresh){
                    valid(!advanced);validateAdvance(task,prior,next,attempt);
                }
                JSONObject saved=task.getJSONObject("checkpoint");
                String operation=task.optString("operation");
                boolean duplicateStart=false;
                if(task.optBoolean("replaySafe",false)&&operation.startsWith("cognition.")
                    &&operation.equals(detached.opt("operation"))&&detached.has("last_started_at_ms")
                    &&saved.optLong("last_started_at_ms",-1)==task.getLong("startedAt")){
                    // The dispatch already sealed the exact attempt and start
                    // time. Rewriting that timestamp is not quantum progress.
                    detached.put("last_started_at_ms",task.getLong("startedAt"));
                    duplicateStart=!fresh&&same(saved,detached);
                }
                if(!duplicateStart){
                    mutateLocked(()->{
                        task.put("checkpoint",detached).put("updatedAt",System.currentTimeMillis());
                        if(fresh)task.put("continuationPending",true).put("objectiveComplete",false);
                    });
                    if(fresh)advanced=true;
                    written=true;
                }
            }if(written)changed();checkCancelled();
        }
        public boolean cancelled(){
            synchronized(ControlCognitiveTasks.this){
                JSONObject task=tasks.get(id);
                return !ownsAttempt(task,this)||task.optBoolean("deletionPending",false)||!task.optString("requestedControl","").isEmpty()||closed;
            }
        }
        /** Save a completed pure native quantum before acknowledging suspension.
         * This active execution owns the row; deletion cannot be undone. */
        public void checkpointCompletedQuantum(JSONObject value)throws Exception{
            synchronized(ControlCognitiveTasks.this){JSONObject task=requireTask(id);requireActive(task,this);
                if(task.optBoolean("deletionPending",false)||DELETED_INPUT.equals(task.opt("blockKind")))throw new Cancelled();
                JSONObject detached=value==null?new JSONObject():copy(value);
                requireEvidenceAvailable(detached);
                mutateLocked(()->task.put("checkpoint",detached).put("updatedAt",System.currentTimeMillis()));
                nativeQuantumSaved=true;
            }changed();checkCancelled();
        }
        /** Only the authenticated host adapter can request another scheduler turn. */
        void yieldNativeQuantum()throws Exception{
            synchronized(ControlCognitiveTasks.this){
                JSONObject task=requireTask(id);requireActive(task,this);checkCancelled();
                if(!nativeQuantumSaved||!task.optBoolean("replaySafe",false)
                    ||!task.optString("operation").startsWith("cognition.")||!hasNativeCursor(task))
                    throw new InvalidContinuation("native_continuation_not_committed");
                nativeYield=true;
            }
        }
        /** A withdrawn owner pause can leave the old native stop signal set.
         * A saved cursor may start a new scheduler attempt, never reuse that signal. */
        boolean interruptedPauseMayResume()throws Exception{
            synchronized(ControlCognitiveTasks.this){
                checkCancelled();JSONObject task=requireTask(id);requireActive(task,this);
                return pauseWithdrawn&&nativeQuantumSaved&&task.optBoolean("replaySafe",false)&&hasNativeCursor(task);
            }
        }
        boolean nativeYieldRequested(){return nativeYield;}
        public void checkCancelled()throws InterruptedException{
            synchronized(ControlCognitiveTasks.this){JSONObject task=tasks.get(id);
                if(!ownsAttempt(task,this)||task.optBoolean("deletionPending",false)||"cancel".equals(task.optString("requestedControl")))throw new Cancelled();
                if(closed||"suspend".equals(task.optString("requestedControl"))||"pause".equals(task.optString("requestedControl")))throw new Paused();
                if(!persistenceProblem.isEmpty())throw new InterruptedException("task_store_unavailable");
            }
        }
    }
    private static final class Paused extends InterruptedException{Paused(){super("task_paused");}}
    private static final class Cancelled extends InterruptedException{Cancelled(){super("task_cancelled");}}
    private static final class ComputationFailed extends Exception{final JSONObject result;ComputationFailed(JSONObject result){super("native_computation_failed");this.result=result;}}
    // Age by actual competing grants, not wall time, observer callbacks or
    // telemetry samples. A busy foreground task retains its normal priority
    // until another runnable objective has yielded three grants. Thereafter
    // the oldest waiting cohort wins, with normal priority breaking ties.
    // Every choice still passes dependency, ownership and device admission.
    private static final long FAIR_AFTER_GRANTS=3;
    private long readyTurn(JSONObject task){
        long since=task.optLong("readySinceTurn",-1);
        return since>=0&&since<=dispatchTurn&&dispatchTurn-since>=FAIR_AFTER_GRANTS?since:Long.MAX_VALUE;
    }
    private void grantTurn(List<JSONObject> candidates,JSONObject selected,long now)throws Exception{
        for(JSONObject waiter:candidates){
            if(waiter==selected||active.containsKey(waiter.getString("id")))continue;
            // Owning a worker or its entire memory slot must not prevent a
            // competitor from aging. Assess whether it could run by itself;
            // an unsatisfied dependency or a real device blocker cannot age.
            boolean ready=ControlAttentionPolicy.assess(health,waiter,0,0,workerLimit,now).admitted;
            if(!ready)waiter.remove("readySinceTurn");
            else if(!waiter.has("readySinceTurn"))waiter.put("readySinceTurn",dispatchTurn);
        }
        selected.remove("readySinceTurn");
        dispatchTurn=Math.addExact(dispatchTurn,1L);
        selected.put("lastServedTurn",dispatchTurn);
    }
    /** Resolve immutable input and memory readiness before selecting the
     * holder of a shared resource. Estimation is not an execution grant:
     * the worker still has to acquire ownership and pass live admission. */
    private boolean prepareAdmissionLocked(JSONObject task,long now)throws Exception{
        JSONObject resume=continuation(task),request=task.getJSONObject("request");
        try{
            if(groundedOperation(task.opt("operation"))&&request.has("checkpoint"))
                validateSeed(task.opt("operation"),request.optJSONObject("checkpoint"));
            if(cognitivePending(task)&&(!task.optString("operation").startsWith("cognition.")||!hasNativeCursor(task)))
                throw new InvalidContinuation("native_continuation_not_committed");
            if(pending(task)||task.getJSONObject("checkpoint").has("continuation")){
                valid(pending(task));validateStored(task,resume);
            }
        }catch(Exception invalid){
            String kind=invalid instanceof InvalidContinuation?((InvalidContinuation)invalid).kind:
                task.optString("operation").startsWith("cognition.")?"native_checkpoint_invalid":"reasoning_checkpoint_invalid";
            mutateLocked(()->blockInvalid(task,kind,now));return false;
        }
        MemoryEstimator estimator=memoryEstimator;
        boolean known=task.optBoolean("memoryKnown",task.optLong("memoryBytes",-1)>=0);
        boolean missing="memory_estimate_required".equals(task.optString("reason"));
        if(known&&!missing&&(resume==null||estimator==null))return true;
        long estimate=-1;
        if(estimator!=null)try{
            JSONObject toEstimate=copy(task.getJSONObject("request"));
            if(resume!=null)toEstimate.put("checkpoint",copy(resume.getJSONObject("kernelCheckpoint")));
            else if(cognitivePending(task)&&task.has("acquisitionTransition")&&task.optString("operation").startsWith("cognition.acquire."))
                toEstimate.put("checkpoint",copy(task.getJSONObject("checkpoint").getJSONObject("nativeComputation").getJSONObject("checkpoint")));
            estimate=estimator.estimate(toEstimate);
        }catch(Exception unavailable){}
        if(estimate<0){
            if(!missing||known)mutateLocked(()->{
                task.remove("readySinceTurn");
                // A pause may replace the reason; the invalid estimate must
                // remain unknown across control changes and process restart.
                task.put("memoryKnown",false).put("status","blocked").put("blockKind","device_admission").put("reason","memory_estimate_required");
            });
            return false;
        }
        // Charge the larger working set only for admission; never change
        // the immutable request's memory_bytes or maximumWork.
        long allocation=Math.max(estimate,task.optLong("memoryBytes",-1));
        if(!known||missing||allocation!=task.optLong("memoryBytes",-1))mutateLocked(()->{
            task.put("memoryBytes",allocation).put("memoryKnown",true);
            if(missing){
                task.put("status","queued").put("reason","ready");
                task.remove("blockKind");
            }
        });
        return true;
    }
    private record NativeContextScope(String conversation,String project){}
    private static NativeContextScope nativeContextScope(JSONObject task){
        if(!ControlNativeCognition.OPERATION.equals(task.opt("operation")))return null;
        JSONObject request=task.optJSONObject("request");if(request==null)return null;
        String conversation=request.optString("conversation_id","");
        return conversation.isBlank()?null:new NativeContextScope(conversation,request.optString("project","General"));
    }
    private Map<NativeContextScope,JSONObject> contextContinuations(List<JSONObject> eligible,long now){
        Map<NativeContextScope,JSONObject> continuing=new HashMap<>();
        for(JSONObject task:eligible){
            NativeContextScope scope=nativeContextScope(task);
            if(scope==null||!hasNativeCursor(task)||!ControlAttentionPolicy.assess(health,task,0,0,workerLimit,now).admitted)continue;
            JSONObject prior=continuing.get(scope);
            long created=task.optLong("createdAt",now),priorCreated=prior==null?now:prior.optLong("createdAt",now);
            if(prior==null||created<priorCreated||(created==priorCreated&&task.optString("id").compareTo(prior.optString("id"))<0))
                continuing.put(scope,task);
        }
        return continuing;
    }
    private record FairDrain(JSONObject waiter,long spare){}
    private FairDrain fairDrain(JSONObject waiter,long now)throws Exception{
        if(readyTurn(waiter)==Long.MAX_VALUE)return null;
        ControlAttentionPolicy.Decision alone=ControlAttentionPolicy.assess(health,waiter,0,0,workerLimit,now);
        if(!alone.admitted)return null;
        long spare=alone.availableBytes-waiter.optLong("memoryBytes",0),compatible=0;
        // Only holders that could coexist with the waiter can still be active
        // at its turn. All holders remain charged to real admission above.
        for(String id:active.keySet()){
            JSONObject held=requireTask(id);
            if(held.optLong("memoryBytes",0)>spare||sharesResource(waiter,held))continue;
            compatible=reserve(compatible,held);
        }
        return new FairDrain(waiter,Math.max(0,spare-compatible));
    }
    private void scheduleLocked()throws Exception{
        if(closed||!executionAvailable||!persistenceProblem.isEmpty())return;
        long now=System.currentTimeMillis();
        List<JSONObject> eligible=new ArrayList<>();
        Map<String,String> stoppedBy=new LinkedHashMap<>();
        for(JSONObject task:tasks.values()){
            automaticallyRenewLocked(task,now);
            String state=task.optString("status");
            if("paused".equals(state)&&"host_suspended".equals(task.optString("reason"))){mutateLocked(()->task.put("status","queued").put("reason","host_available"));state="queued";}
            if("blocked".equals(state)&&unstartedDependencyWait(task)&&allDependenciesReturned(task)){
                // Fresh evidence can finish a previously failed acquisition.
                // Reopen only an unstarted child whose own work never failed.
                mutateLocked(()->{
                    task.remove("blockedBy");task.remove("objectiveComplete");
                    task.put("status","queued").put("reason","dependencies_recovered").put("updatedAt",now);
                });
                state="queued";
            }
            boolean objectiveIncomplete=!runnableContinuation(task)&&task.has("objectiveComplete")&&!task.optBoolean("objectiveComplete",true);
            if(objectiveIncomplete||task.optBoolean("deletionPending",false))continue;
            if(!"queued".equals(state)&&!("blocked".equals(state)&&"device_admission".equals(task.optString("blockKind"))))continue;
            if(dependenciesReady(task,stoppedBy)&&prepareAdmissionLocked(task,now))eligible.add(task);
        }
        // Submission only permits existing parents. Propagate stopped work
        // through the ordered graph, then seal all affected descendants once.
        if(!stoppedBy.isEmpty())mutateLocked(()->{
            for(Map.Entry<String,String> edge:stoppedBy.entrySet()){
                JSONObject task=requireTask(edge.getKey());
                task.put("status","blocked").put("reason","dependency_unsatisfied").put("blockedBy",edge.getValue())
                    .put("objectiveComplete",false).put("updatedAt",now);
                task.remove("blockKind");task.remove("readySinceTurn");task.remove("continuationPending");task.remove("cognitiveContinuationPending");
            }
        });
        eligible.sort(Comparator.comparingLong(this::readyTurn).thenComparing(
            Comparator.comparingDouble((JSONObject value)->ControlAttentionPolicy.priority(value,now)).reversed()));
        // Alternating owners can keep a multi-resource waiter one release
        // short forever. Protect only the first aged, independently runnable
        // waiter in this pass. No slot is acquired and no worker interrupted.
        FairDrain drain=null;
        Map<NativeContextScope,JSONObject> continuing=contextContinuations(eligible,now);
        for(JSONObject task:eligible){
            // Context rebases deliberately invalidate context-dependent
            // parsing and learning trials. Don't let a later turn in the
            // same scope publish between every slice of runnable work.
            // A paused or genuinely blocked turn holds no scope priority.
            JSONObject prior=continuing.get(nativeContextScope(task));
            if(prior!=null&&prior!=task){task.put("reason","waiting_native_context");continue;}
            if(conflicts(task)){
                if(drain==null)drain=fairDrain(task,now);
                task.put("reason","waiting_ownership");continue;
            }
            long reserved=0;
            for(String running:active.keySet())reserved=reserve(reserved,requireTask(running));
            ControlAttentionPolicy.Decision admission=ControlAttentionPolicy.assess(health,task,reserved,active.size(),workerLimit,now);
            if(!admission.admitted){
                if(drain==null&&"memory_pressure".equals(admission.reason))drain=fairDrain(task,now);
                if(!"worker_capacity".equals(admission.reason)&&!admission.reason.equals(task.optString("reason")))mutateLocked(()->task.put("status","blocked").put("blockKind","device_admission").put("reason",admission.reason));
                else if("worker_capacity".equals(admission.reason))task.put("reason","waiting_worker");continue;
            }
            if(drain!=null){
                if(sharesResource(drain.waiter(),task)){task.put("reason","waiting_ownership");continue;}
                long need=task.optLong("memoryBytes",0);
                if(need>drain.spare()){task.put("reason","waiting_worker");continue;}
                drain=new FairDrain(drain.waiter(),drain.spare()-need);
            }
            String id=task.getString("id");long attempt=task.optLong("attempts",0)+1;Execution execution=new Execution(id,attempt);
            mutateLocked(()->{
                grantTurn(eligible,task,now);
                long startedAt=System.currentTimeMillis();
                task.put("status","running").put("reason","running").put("attempts",attempt).put("requestedControl","")
                    .put("startedAt",startedAt).put("updatedAt",startedAt).put("effort",admission.effort);
                String operation=task.optString("operation");
                if(task.optBoolean("replaySafe",false)&&operation.startsWith("cognition."))
                    task.getJSONObject("checkpoint").put("operation",operation).put("last_started_at_ms",startedAt);
                task.remove("blockKind");task.remove("suspensionReason");
            });
            active.put(id,execution);
            try{workers.execute(()->run(execution));}catch(RuntimeException rejected){active.remove(id);mutateLocked(()->task.put("status","queued").put("reason","worker_launch_failed"));throw rejected;}
        }
    }
    /** Only the explicitly integrated replay-safe Horn operation may yield.
     * A native checkpoint is not a completion and a generic success flag is
     * never a request to repeat another operation. */
    private static boolean yielded(JSONObject task,Execution execution,JSONObject result)throws Exception{
        if(execution.nativeYieldRequested()){
            if(!task.optString("operation").startsWith("cognition.")||!execution.nativeQuantumSaved
                ||!hasNativeCursor(task)||!Boolean.FALSE.equals(result.opt("objectiveComplete")))
                throw new InvalidContinuation("native_continuation_not_committed");
            return true;
        }
        boolean checkpoint="checkpointed".equals(result.opt("status"));
        boolean signal="reasoning_checkpoint".equals(result.opt("blockKind"));
        if(Boolean.FALSE.equals(result.opt("objectiveComplete"))&&!signal)return false;
        boolean groundedPartial=checkpoint&&GROUND.equals(result.opt("schema"));
        if(!signal&&!groundedPartial&&!groundedOperation(task.opt("operation"))&&!pending(task))return false;
        valid(groundedOperation(task.opt("operation"))&&GROUND.equals(result.opt("schema"))&&Boolean.TRUE.equals(result.opt("ok")));
        JSONObject verification=result.optJSONObject("verification"),slice=result.optJSONObject("work_slice");
        JSONArray steps=result.optJSONArray("derivations");
        valid(verification!=null&&Boolean.TRUE.equals(verification.opt("proof_replayed"))&&steps!=null&&slice!=null
            &&pin(verification.opt("query_digest"))&&pin(verification.opt("input_digest"))&&branchPin(task.opt("operation"),verification));
        if(COUNTERFACTUAL.equals(task.opt("operation"))){
            JSONObject delta=result.optJSONObject("counterfactual");valid(delta!=null&&Boolean.TRUE.equals(delta.opt("isolated"))&&Boolean.FALSE.equals(delta.opt("base_modified")));
        }else valid(!result.has("counterfactual"));
        JSONObject current=continuation(task);
        if(current!=null)valid(current.getString("queryDigest").equals(verification.opt("query_digest")));
        // A request can be submitted with a valid proof prefix that is
        // already closed. Even its very first successful result must retain
        // the input binding and exact steps; growth is only required to yield.
        JSONObject prior=current==null?task.getJSONObject("request").optJSONObject("checkpoint"):
            current.getJSONObject("kernelCheckpoint");
        if(prior!=null){
            valid(prior.getString("input_digest").equals(verification.opt("input_digest"))&&same(prior.opt("branch_digest"),verification.opt("branch_digest")));
            extendsProof(prior.optJSONArray("derivations"),steps,false);
        }
        if(!signal){
            validateProofIds(steps);
            valid(!execution.advanced&&"complete".equals(result.opt("status"))&&result.opt("checkpoint")==JSONObject.NULL
                &&"fixed_point".equals(slice.opt("stop"))&&Boolean.FALSE.equals(slice.opt("round_incomplete"))
                &&(!result.has("objectiveComplete")||Boolean.TRUE.equals(result.opt("objectiveComplete"))));
            return false;
        }
        valid(checkpoint&&Boolean.FALSE.equals(result.opt("objectiveComplete"))
            &&"reasoning_checkpointed".equals(result.opt("reason")));
        if(!execution.advanced)throw new InvalidContinuation("reasoning_no_progress");
        validateEnvelope(task,current,execution.attempt);
        JSONObject kernel=current.getJSONObject("kernelCheckpoint");
        valid(same(kernel,result.opt("checkpoint"))&&same(kernel.opt("derivations"),steps)&&same(kernel.opt("branch_digest"),verification.opt("branch_digest")));
        valid(("round_limit".equals(slice.opt("stop"))&&Boolean.FALSE.equals(slice.opt("round_incomplete")))
           ||("resource_grant".equals(slice.opt("stop"))&&Boolean.TRUE.equals(slice.opt("round_incomplete"))));
        return true;
    }
    private static boolean nativeCheckpointRejection(JSONObject task,String kind){
        return task.optString("operation").startsWith("cognition.")
            &&("native_continuation_not_committed".equals(kind)||"native_checkpoint_invalid".equals(kind)
                ||"reasoning_checkpoint_invalid".equals(kind));
    }
    private static void blockInvalid(JSONObject task,String kind,long now)throws Exception{
        task.put("status","blocked").put("objectiveComplete",false).put("blockKind",kind).put("reason",kind).put("updatedAt",now);
        task.remove("continuationPending");task.remove("cognitiveContinuationPending");task.remove("completedAt");
        if("objective_completion_invalid".equals(kind)||nativeCheckpointRejection(task,kind)){
            // A waiter needs a terminal diagnostic, not another pending slice.
            // Keep historical evidence out of the result fields it consumes.
            JSONObject rejected=new JSONObject().put("ok",false).put("state","blocked").put("blocked",true)
                .put("objectiveComplete",false).put("blockKind",kind).put("hostRejectedResult",true);
            if(task.has("result"))rejected.put("legacyReturn",task.get("result"));
            task.put("result",rejected);
        }
    }
    private static void acknowledgeNativeCancellation(JSONObject task,String reason)throws Exception{
        task.put("status","cancelled").put("reason",reason).put("objectiveComplete",false)
            .put("result",new JSONObject().put("state","cancelled").put("objectiveComplete",false).put("blocked",false).put("reason",reason));
        task.remove("blockKind");task.remove("automaticResources");task.remove("controlTooLate");
    }
    private static void settleSlice(JSONObject task,String requested,long now)throws Exception{
        boolean cognitive=task.optString("operation").startsWith("cognition.");
        task.put("objectiveComplete",false).put(cognitive?"cognitiveContinuationPending":"continuationPending",true).put("sliceReturnedAt",now);
        task.remove("result");task.remove("completedAt");task.remove("blockKind");task.remove("controlTooLate");
        if("cancel".equals(requested))task.put("status","cancelled").put("reason","cancellation_acknowledged");
        else if("pause".equals(requested))task.put("status","paused").put("reason","checkpoint_paused");
        else if("suspend".equals(requested))task.put("status","paused").put("reason","host_suspended");
        else task.put("status","queued").put("reason",cognitive?"cognitive_checkpointed":"reasoning_checkpointed");
    }
    /** Actual overlapping handler invocation intervals for two exact
     * independent owner-admitted bundle lanes, retained in the existing
     * encrypted task records. Scheduler capacity and lock decisions unchanged.
     * CPU simultaneity or independent competence is not inferred. */
    private void recordParallelInvocationWitnesses(JSONObject task,Execution execution,long observedAt)throws Exception{
        JSONObject request=task.getJSONObject("request");String bundle=request.optString("parallelBundleDigest"),lane=request.optString("parallelLaneId"),scope=request.optString("parallelSourceSnapshotDigest");
        if(!Boolean.TRUE.equals(request.opt("parallelBundleOwnerAdmitted"))||!pin(bundle)||!pin(scope)||lane.isBlank()||execution.handlerEnteredNanos==Long.MIN_VALUE||execution.handlerReturnedNanos==Long.MIN_VALUE)return;
        for(var entry:active.entrySet()){Execution peer=entry.getValue();if(peer==execution||peer.handlerEnteredNanos==Long.MIN_VALUE)continue;JSONObject other=tasks.get(entry.getKey());if(other==null||other.optBoolean("deletionPending",false))continue;JSONObject otherRequest=other.getJSONObject("request");String otherLane=otherRequest.optString("parallelLaneId"),otherScope=otherRequest.optString("parallelSourceSnapshotDigest");
            if(!Boolean.TRUE.equals(otherRequest.opt("parallelBundleOwnerAdmitted"))||!bundle.equals(otherRequest.opt("parallelBundleDigest"))||lane.equals(otherLane)||otherLane.isBlank()||scope.equals(otherScope)||!pin(otherScope)||!request.optString("project").equals(otherRequest.optString("project")))continue;
            long left=Math.max(execution.handlerEnteredNanos,peer.handlerEnteredNanos),right=peer.handlerReturnedNanos==Long.MIN_VALUE?execution.handlerReturnedNanos:Math.min(execution.handlerReturnedNanos,peer.handlerReturnedNanos);if(right-left<=0)continue;
            JSONObject witness=new JSONObject().put("bundleDigest",bundle).put("taskId",execution.id).put("laneId",lane).put("sourceSnapshotDigest",scope).put("attempt",execution.attempt)
                .put("peerTaskId",peer.id).put("peerLaneId",otherLane).put("peerSourceSnapshotDigest",otherScope).put("peerAttempt",peer.attempt).put("actualOverlapNanos",right-left).put("observedAt",observedAt).put("basis","overlapping host handler invocation intervals").put("cpuSimultaneityEstablished",false).put("independentQualificationEstablished",false);
            retainParallelWitness(task,witness,peer.id);retainParallelWitness(other,witness,execution.id);
        }
    }
    private static void retainParallelWitness(JSONObject task,JSONObject witness,String peerId)throws Exception{
        JSONArray rows=task.optJSONArray("actualParallelWorkerObservations");if(rows==null){rows=new JSONArray();task.put("actualParallelWorkerObservations",rows);}
        for(int i=0;i<rows.length();i++){JSONObject prior=rows.getJSONObject(i);String taskId=task.getString("id"),other=taskId.equals(prior.opt("taskId"))?prior.optString("peerTaskId"):prior.optString("taskId");if(peerId.equals(other))return;}
        if(rows.length()<16)rows.put(witness);
    }
    private void run(Execution execution){
        JSONObject result=null;Throwable failure=null;
        try{
            execution.checkCancelled();JSONObject request;
            synchronized(this){JSONObject task=requireTask(execution.id);requireActive(task,execution);execution.checkCancelled();request=copy(task.getJSONObject("request"));execution.invoked=true;}
            execution.handlerEnteredNanos=System.nanoTime();
            try{result=handler.execute(request,execution);}finally{execution.handlerReturnedNanos=System.nanoTime();}
            if(result==null)throw new IllegalStateException("handler_returned_no_result");
            result=copy(result);if(!Boolean.TRUE.equals(result.opt("ok")))throw new ComputationFailed(result);
            // Validate before the durable transition. A malformed return is a
            // local worker problem, not an outage of the shared task store.
            if(!validCompletionFlags(result))throw new InvalidContinuation(
                groundedOperation(request.opt("operation"))||GROUND.equals(result.opt("schema"))
                    ?"reasoning_checkpoint_invalid":"objective_completion_invalid");
        }catch(Throwable error){failure=error;}
        final JSONObject outcome=result;
        synchronized(this){JSONObject task=tasks.get(execution.id);if(task==null||active.get(execution.id)!=execution)return;
            boolean again=false;
            boolean missingInput=DELETED_INPUT.equals(task.opt("blockKind"));
            if(failure==null&&!missingInput&&!task.optBoolean("deletionPending",false))try{requireEvidenceAvailable(outcome);again=yielded(task,execution,outcome);}
            catch(InvalidContinuation invalid){failure=invalid;}
            catch(SecurityException revoked){failure=revoked;}
            catch(Exception malformed){failure=new InvalidContinuation("reasoning_checkpoint_invalid");}
            final boolean continueWork=again;final Throwable error=failure;
            try{mutateLocked(()->{
                long now=System.currentTimeMillis();String requested=task.optString("requestedControl","");
                if(task.optBoolean("deletionPending",false)){tasks.remove(execution.id);reviewedReceiptIndexes.remove(execution.id);return;}
                recordParallelInvocationWitnesses(task,execution,now);
                if(missingInput){revokeInput(task,false,execution.invoked&&!task.optBoolean("replaySafe",false));return;}
                if(continueWork)settleSlice(task,requested,now);
                else if(error instanceof InvalidContinuation&&task.optBoolean("replaySafe",false)){
                    blockInvalid(task,((InvalidContinuation)error).kind,now);
                }else if(error==null){
                    task.put("result",copy(outcome));task.remove("continuationPending");task.remove("cognitiveContinuationPending");
                    // Retire the staging receipt in the same seal as the final
                    // result, not before. A recovery still needs it after a crash.
                    JSONObject sealedCheckpoint=task.getJSONObject("checkpoint");
                    JSONObject cognition=sealedCheckpoint.optJSONObject("nativeCognition");
                    if(cognition!=null){
                        cognition.remove("contextPublication");
                        cognition.remove("suspendedReturn");
                    }
                    sealedCheckpoint.remove("typedNativeReturn");
                    ControlObjectiveOutcome.View objective=ControlObjectiveOutcome.inspect(outcome);
                    boolean incomplete=objective.present()?!objective.valid()||!objective.objectiveComplete():
                        Boolean.FALSE.equals(outcome.opt("objectiveComplete"))||
                        ControlObjectiveOutcome.INTERACTION.equals(outcome.opt("schema"))&&(!Boolean.TRUE.equals(outcome.opt("objectiveComplete"))||ControlObjectiveOutcome.legacyIncomplete(outcome));
                    if(objective.present()&&objective.valid())task.put("objectiveFulfillmentState",objective.fulfillment())
                        .put("meaningfulAnswerDelivered",objective.meaningful()).put("verifiedExternalEffect",objective.verifiedExternalEffect())
                        .put("independentlyDemonstratedCompetence",objective.independentCompetence()).put("successfulTransferEstablished",objective.transfer());
                    if(incomplete){
                        String kind=outcome.optString("blockKind","objective_incomplete");
                        String reason=outcome.optString("reason",kind.equals("independent_evidence")?"independent_evidence_required":"objective_incomplete");
                        task.put("status","blocked").put("reason",reason).put("blockKind",kind)
                            .put("objectiveComplete",false).put("computationReturnedAt",now);
                        task.remove("completedAt");
                    }else{
                        task.put("status","completed").put("reason","computation_returned").put("completedAt",now);
                        if(task.optString("operation").startsWith("cognition."))task.put("objectiveComplete",true);
                        if(groundedOperation(task.opt("operation"))){
                            task.put("objectiveComplete",true);task.getJSONObject("checkpoint").remove("continuation");
                            task.remove("blockKind");task.remove("suspensionReason");
                        }
                    }
                    if(!requested.isEmpty()){
                        if(incomplete&&task.optBoolean("replaySafe",false)&&task.optString("operation").startsWith("cognition.")){
                            // A returned resource or evidence stop is not a
                            // completion. Honor the owner's late stop before
                            // the scheduler can automatically renew resources.
                            task.remove("controlTooLate");
                            if("cancel".equals(requested))acknowledgeNativeCancellation(task,"cancellation_acknowledged");
                            else if("pause".equals(requested)&&resourceSuspension(task))
                                task.put("status","paused").put("reason","checkpoint_paused");
                        }else task.put("controlTooLate",requested);
                    }
                }
                else if(error instanceof Paused||error instanceof Cancelled){
                    // The exception only acknowledges that the worker stopped.
                    // A newer control can supersede its original stop signal
                    // while the handler is unwinding. Read that durable control
                    // under the same lock as the final state transition.
                    if(execution.invoked&&!task.optBoolean("replaySafe",false))
                        task.put("status","blocked").put("reason","reconciliation_required");
                    else if(error instanceof Cancelled||"cancel".equals(requested))
                        task.put("status","cancelled").put("reason","cancellation_acknowledged");
                    else if("pause".equals(requested))task.put("status","paused").put("reason","checkpoint_paused");
                    else if(closed||"suspend".equals(requested))task.put("status","paused").put("reason","host_suspended");
                    else task.put("status","queued").put("reason","resumed");
                }else if(execution.invoked&&!task.optBoolean("replaySafe",false))task.put("status","blocked").put("reason","reconciliation_required").put("error",error.getClass().getSimpleName());
                else{task.put("status","failed").put("reason","computation_failed").put("error",error.getClass().getSimpleName());if(error instanceof ComputationFailed)task.put("result",((ComputationFailed)error).result);}
                task.put("requestedControl","").put("updatedAt",now);
            });}catch(Exception durableFailure){if(persistenceProblem.isEmpty())persistenceProblem="task_transition_not_durable";}finally{execution.deletions.clear();active.remove(execution.id);}
            try{scheduleLocked();}catch(Exception durableFailure){if(persistenceProblem.isEmpty())persistenceProblem="task_transition_not_durable";}if(closed&&active.isEmpty())releaseLease();
        }changed();
    }
    private boolean conflicts(JSONObject candidate)throws Exception{
        for(String id:active.keySet())if(sharesResource(candidate,requireTask(id)))return true;
        return false;
    }
    private static boolean sharesResource(JSONObject left,JSONObject right)throws Exception{
        JSONArray wanted=left.getJSONArray("resources"),held=right.getJSONArray("resources");
        for(int a=0;a<wanted.length();a++)for(int b=0;b<held.length();b++)if(overlap(wanted.getString(a),held.getString(b)))return true;
        return false;
    }
    private static boolean overlap(String a,String b){return a.equals(b)||a.startsWith(b.endsWith("/")?b:b+"/")||b.startsWith(a.endsWith("/")?a:a+"/");}
    private static boolean renewableCognitive(JSONObject task){
        return "blocked".equals(task.optString("status"))&&resourceSuspension(task);
    }
    private static boolean resourceSuspension(JSONObject task){
        JSONObject result=task.optJSONObject("result");
        return "resource-admission".equals(task.optString("blockKind"))
            &&task.optBoolean("replaySafe",false)&&task.optString("operation").startsWith("cognition.")
            &&Boolean.FALSE.equals(task.opt("objectiveComplete"))&&result!=null
            &&Boolean.FALSE.equals(result.opt("objectiveComplete"))&&"suspended".equals(result.optString("state"))
            &&"resource-admission".equals(result.optString("blockKind"))
            &&Boolean.TRUE.equals(result.opt("continuationInTaskCheckpoint"))&&hasNativeCursor(task);
    }
    // A real staged acquisition can accept fresh evidence through work.acquire.advance.
    // Wait for that input; neither run its dependents nor seal a permanent failure.
    // A phase label alone is not a continuation: require the matching private native cursor.
    private static boolean awaitingAcquisitionInput(JSONObject task){
        if(!task.optString("operation").startsWith("cognition.acquire.")||!Boolean.TRUE.equals(task.opt("replaySafe"))
            ||!"independent-evidence-or-competence".equals(task.opt("blockKind"))
            ||!Boolean.FALSE.equals(task.opt("objectiveComplete"))||task.has("deletionPending")
            ||!task.optString("requestedControl").isEmpty())return false;
        JSONObject result=task.optJSONObject("result"),envelope=task.optJSONObject("checkpoint");
        if(result==null||envelope==null||!Boolean.TRUE.equals(result.opt("continuationInTaskCheckpoint"))
            ||!Boolean.TRUE.equals(result.opt("blocked"))||!Boolean.FALSE.equals(result.opt("objectiveComplete"))
            ||!"asterion.control.host-cognition/1".equals(result.opt("hostSchema")))return false;
        JSONObject saved=envelope.optJSONObject("nativeComputation");
        if(saved==null||!"cognition.acquire.resume".equals(saved.opt("operation")))return false;
        JSONObject cursor=saved.optJSONObject("checkpoint");
        if(cursor==null||!pin(cursor.opt("digest")))return false;
        JSONObject state=cursor.optJSONObject("state");
        if(state==null||!"asterion.control.intellectual-acquisition/1".equals(state.opt("schema"))
            ||!(state.opt("phase") instanceof String phase)||!phase.equals(result.opt("phase")))return false;
        if("assessed".equals(phase)){
            JSONObject assessment=state.optJSONObject("assessment");
            return "assessed".equals(result.opt("state"))&&Boolean.TRUE.equals(result.opt("computationComplete"))
                &&assessment!=null&&Boolean.TRUE.equals(assessment.opt("passed"));
        }
        return "awaiting-evidence".equals(result.opt("state"))&&Boolean.FALSE.equals(result.opt("computationComplete"))
            &&Set.of("needs-evidence","awaiting-assessment","awaiting-observation").contains(phase);
    }
    private static boolean unstartedDependencyWait(JSONObject task){
        String reason=task.optString("reason"),status=task.optString("status");
        if(!(("dependency_unsatisfied".equals(reason)&&"blocked".equals(status))||
             ("owner_pause".equals(reason)&&"paused".equals(status))))return false;
        if(!Boolean.FALSE.equals(task.opt("objectiveComplete"))||task.optLong("attempts",-1)!=0||
            task.has("result")||task.has("blockKind")||task.optBoolean("deletionPending",false)||
            !task.optString("requestedControl","").isEmpty()||runnableContinuation(task))return false;
        JSONObject checkpoint=task.optJSONObject("checkpoint");JSONArray deps=task.optJSONArray("dependencies");
        if(checkpoint==null||checkpoint.length()!=0||deps==null||!(task.opt("blockedBy") instanceof String parent))return false;
        for(int i=0;i<deps.length();i++)if(parent.equals(deps.opt(i)))return true;
        return false;
    }
    private boolean allDependenciesReturned(JSONObject task)throws Exception{
        JSONArray deps=task.getJSONArray("dependencies");
        for(int i=0;i<deps.length();i++){
            JSONObject parent=requireTask(deps.getString(i));
            if(!"completed".equals(parent.opt("status"))||parent.optBoolean("deletionPending",false)||
                Boolean.FALSE.equals(parent.opt("objectiveComplete"))||parent.optJSONObject("result")==null)return false;
        }
        return true;
    }
    private boolean dependenciesReady(JSONObject task,Map<String,String> stoppedBy)throws Exception{
        JSONArray dependencies=task.getJSONArray("dependencies");boolean ready=true;
        for(int i=0;i<dependencies.length();i++){
            String id=dependencies.getString(i);JSONObject parent=requireTask(id);
            String status=parent.optString("status"),reason=parent.optString("reason");
            // An ID (including one starting with "failed:") is not a state.
            // Admission, running slices and pending reconciliation can recover.
            boolean stopped="blocked".equals(status)&&!"reconciliation_required".equals(reason)&&!runnableContinuation(parent)&&!renewableCognitive(parent)&&!awaitingAcquisitionInput(parent)
                &&(Boolean.FALSE.equals(parent.opt("objectiveComplete"))||"dependency_unsatisfied".equals(reason));
            if(stoppedBy.containsKey(id)||stopped||"failed".equals(status)||"cancelled".equals(status)){
                stoppedBy.put(task.getString("id"),id);return false;
            }
            if(!"completed".equals(status))ready=false;
        }
        if(!ready)task.put("reason","waiting_dependencies");
        return ready;
    }
    private JSONObject publicTask(JSONObject task)throws Exception{
        JSONObject value=copy(task);String id=value.getString("id");value.put("workerActive",active.containsKey(id));
        if("running".equals(value.optString("status"))&&!active.containsKey(id)&&!persistenceProblem.isEmpty())value.put("status","blocked").put("reason","durability_uncertain");
        return value.put("qualification","not_established_by_scheduler");
    }
    // Older hosts accepted partial proofs, coerced flags and receipts for
    // completed suboperations as evidence of objective completion.
    // Keep the original result, but never let it release dependencies or
    // silently repeat work that has no versioned continuation identity.
    // No claim is made about prior appraisals in other stores.
    private static boolean demoteLegacyCompletion(JSONObject task)throws Exception{
        if(!"completed".equals(task.opt("status")))return false;
        String op=task.optString("operation","");
        JSONObject report=task.optJSONObject("result");
        if(report==null)return false;
        boolean partialProof=(DEDUCE.equals(op)||"reasoning.counterfactual".equals(op))
            &&GROUND.equals(report.opt("schema"))&&"checkpointed".equals(report.opt("status"));
        boolean receipt="independently_reconciled".equals(task.opt("reason"));
        boolean malformed=!validCompletionFlags(report)
            ||(!receipt&&report.has("ok")&&!Boolean.TRUE.equals(report.opt("ok")));
        if(!partialProof&&!malformed&&!Boolean.FALSE.equals(report.opt("objectiveComplete"))&&!ControlObjectiveOutcome.legacyIncomplete(report))return false;
        if(task.has("completedAt")&&!task.has("computationReturnedAt"))
            task.put("computationReturnedAt",task.get("completedAt"));
        task.remove("readySinceTurn");
        blockInvalid(task,partialProof?"reasoning_resume_unsupported":malformed?"objective_completion_invalid":"objective_incomplete",
            System.currentTimeMillis());
        if(partialProof)task.put("reason","legacy_reasoning_checkpoint_requires_review");
        else if(malformed&&!task.optBoolean("replaySafe",false)){
            // Same unresolved state as a fresh uncertain return. Only an
            // independent observation can settle or authorize a retry.
            task.put("reason","reconciliation_required");task.remove("blockKind");task.remove("objectiveComplete");
        }else if(!malformed&&receipt)task.put("reason","reconciled_objective_incomplete");
        return true;
    }
    private static void recoverInterrupted(JSONObject task,String reason)throws Exception{
        String requested=task.optString("requestedControl","");task.put("recoveredFrom",reason).put("requestedControl","").put("updatedAt",System.currentTimeMillis());
        if(DELETED_INPUT.equals(task.opt("blockKind")))revokeInput(task,false,!task.optBoolean("replaySafe",false));
        else if(task.optBoolean("replaySafe",false))task.put("status","cancel".equals(requested)?"cancelled":"pause".equals(requested)?"paused":"queued").put("reason","checkpoint_recovered");
        else task.put("status","blocked").put("reason","reconciliation_required");
    }
    private void mutateLocked(Change change)throws Exception{
        if(!persistenceProblem.isEmpty())throw new IOException("task_store_unavailable");
        transactLocked(change);
    }
    private static boolean temporaryWrite(Exception failure){
        if(failure instanceof java.io.SyncFailedException||failure instanceof java.io.InterruptedIOException)return true;
        // Never retry generic, access, integrity, key or input failures.
        if(failure.getClass()!=java.nio.file.FileSystemException.class)return false;
        String reason=((java.nio.file.FileSystemException)failure).getReason();
        return "Resource temporarily unavailable".equals(reason)||"Device or resource busy".equals(reason)
            ||"No space left on device".equals(reason)||"Too many open files".equals(reason);
    }
    private void transactLocked(Change change)throws Exception{
        JSONObject before=state();long priorRevision=revision;boolean writing=false;
        try{change.apply();writing=true;persistLocked();}
        catch(Exception failure){
            restoreState(before);revision=priorRevision;persistenceProblem="task_transition_not_durable";
            retryableWrite=writing&&temporaryWrite(failure);
            if(retryableWrite&&storageWake!=null)try{storageWake.run();}catch(RuntimeException ignored){}
            throw failure;
        }
    }
    private void requireSealUnchanged()throws Exception{
        if(!sealUnchanged())throw new IOException("task_seal_changed");
    }
    private void persistLocked()throws Exception{
        // A live writer lease is not proof that the sealed root is unchanged.
        // Never install cached work over lost or replaced authenticated data.
        requireSealUnchanged();
        long next=Math.addExact(revision,1L);JSONObject content=state();content.put("revision",next);byte[] plain=content.toString().getBytes(StandardCharsets.UTF_8);
        JSONObject envelope=new JSONObject().put("sha256",hex(MessageDigest.getInstance("SHA-256").digest(plain))).put("content",new String(plain,StandardCharsets.UTF_8));
        byte[] sealed=codec.seal(envelope.toString().getBytes(StandardCharsets.UTF_8));if(sealed==null||sealed.length==0)throw new IOException("empty_encrypted_task_transaction");
        byte[] pin=MessageDigest.getInstance("SHA-256").digest(sealed);
        File pending=new File(directory,"cognitive-tasks.pending");
        try(FileChannel output=FileChannel.open(pending.toPath(),StandardOpenOption.CREATE,StandardOpenOption.WRITE,
                StandardOpenOption.TRUNCATE_EXISTING,java.nio.file.LinkOption.NOFOLLOW_LINKS)){
            java.nio.ByteBuffer data=java.nio.ByteBuffer.wrap(sealed);
            while(data.hasRemaining())output.write(data);
            output.force(true);
        }
        requireSealUnchanged();
        try{Files.move(pending.toPath(),stateFile.toPath(),StandardCopyOption.ATOMIC_MOVE,StandardCopyOption.REPLACE_EXISTING);}
        catch(AtomicMoveNotSupportedException unavailable){if(!pending.renameTo(stateFile))throw new IOException("atomic_task_installation_unavailable",unavailable);}
        try(FileChannel parent=FileChannel.open(directory.toPath(),StandardOpenOption.READ)){parent.force(true);}catch(IOException unsupportedDirectorySync){}
        lastSealDigest=pin;revision=next;
    }
    private JSONObject state()throws Exception{
        JSONArray rows=new JSONArray();for(JSONObject task:tasks.values())rows.put(copy(task));return new JSONObject().put("schema",SCHEMA).put("revision",revision).put("dispatchTurn",dispatchTurn)
            .put("tasks",rows).put("revokedConversations",new JSONArray(revokedConversations)).put("revokedEvidenceDigests",new JSONArray(revokedEvidenceDigests))
            .put("nexusInvestigationAdmissions",new JSONArray(nexusInvestigationAdmissions));
    }
    private void readState(byte[] ciphertext)throws Exception{
        byte[] plain=codec.open(ciphertext);if(plain==null)throw new IOException("task_decryption_failed");
        JSONObject envelope=new JSONObject(new String(plain,StandardCharsets.UTF_8));String encoded=envelope.getString("content");
        String digest=hex(MessageDigest.getInstance("SHA-256").digest(encoded.getBytes(StandardCharsets.UTF_8)));
        if(!digest.equals(envelope.getString("sha256")))throw new IOException("task_integrity_check_failed");restoreState(new JSONObject(encoded));
        lastSealDigest=MessageDigest.getInstance("SHA-256").digest(ciphertext);
    }
    /** Encryption authenticity does not make coercive JSON coordinates valid. */
    private static long stateInteger(Object value,String field)throws IOException{
        if(value instanceof Byte||value instanceof Short||value instanceof Integer||value instanceof Long)
            return ((Number)value).longValue();
        if(value instanceof java.math.BigInteger)try{return ((java.math.BigInteger)value).longValueExact();}
        catch(ArithmeticException overflow){}
        throw new IOException("invalid_task_integer:"+field);
    }
    private void restoreState(JSONObject content)throws Exception{
        if(!SCHEMA.equals(content.optString("schema")))throw new IOException("unsupported_task_schema");
        long nextRevision=stateInteger(content.get("revision"),"revision");
        long nextTurn=content.has("dispatchTurn")?stateInteger(content.get("dispatchTurn"),"dispatchTurn"):0;
        if(nextRevision<0||nextTurn<0||nextTurn>nextRevision)throw new IOException("invalid_persistent_dispatch_turn");
        LinkedHashMap<String,JSONObject> loaded=new LinkedHashMap<>();JSONArray rows=content.getJSONArray("tasks");
        for(int i=0;i<rows.length();i++){
            JSONObject task=copy(rows.getJSONObject(i));String id=task.getString("id");requireIdentifier(id);
            if(loaded.put(id,task)!=null)throw new IOException("duplicate_persistent_task_id");
            if(!Set.of("queued","running","paused","blocked","completed","failed","cancelled").contains(task.getString("status")))throw new IOException("unknown_persistent_task_status");
            task.getJSONObject("request");task.getJSONObject("checkpoint");task.getJSONArray("dependencies");task.getJSONArray("resources");
            for(String field:new String[]{"readySinceTurn","lastServedTurn"})if(task.has(field)){
                long turn=stateInteger(task.get(field),field);
                if(turn<0||turn>nextTurn)throw new IOException("invalid_task_dispatch_coordinate:"+field);
            }
        }
        Set<String> visited=new HashSet<>(),visiting=new HashSet<>();for(String id:loaded.keySet())checkGraph(id,loaded,visited,visiting);
        dispatchTurn=nextTurn;
        tasks.clear();reviewedReceiptIndexes.clear();tasks.putAll(loaded);revision=nextRevision;revokedConversations.clear();
        JSONArray revoked=content.optJSONArray("revokedConversations");if(revoked!=null)for(int i=0;i<revoked.length();i++)revokedConversations.add(revoked.getString(i));
        revokedEvidenceDigests.clear();JSONArray evidence=content.optJSONArray("revokedEvidenceDigests");
        if(evidence!=null)for(int i=0;i<evidence.length();i++)revokedEvidenceDigests.add(evidence.getString(i));
        nexusInvestigationAdmissions.clear();JSONArray admissions=content.optJSONArray("nexusInvestigationAdmissions");
        if(admissions!=null)for(int i=0;i<admissions.length();i++){
            String id=admissions.getString(i);if(!UUID.fromString(id).toString().equals(id)||!nexusInvestigationAdmissions.add(id))throw new IOException("invalid_nexus_investigation_admission");
        }
    }
    private static JSONArray conversationSources(JSONObject spec,JSONObject request)throws Exception{
        Set<String> sources=new HashSet<>();JSONArray declared=spec.optJSONArray("conversationSources");if(declared!=null)for(int i=0;i<declared.length();i++)sources.add(declared.getString(i));
        for(JSONObject value:new JSONObject[]{spec,request})for(String name:new String[]{"conversationId","conversation_id"}){String id=value.optString(name,"");if(!id.isBlank())sources.add(id);}
        sources.remove("");return new JSONArray(sources);
    }
    private static boolean hasConversation(JSONObject task,String id)throws Exception{
        if(id.equals(task.optString("conversationId")))return true;JSONArray sources=task.optJSONArray("conversationSources");if(sources!=null)for(int i=0;i<sources.length();i++)if(id.equals(sources.getString(i)))return true;
        JSONObject request=task.optJSONObject("request");return request!=null&&(id.equals(request.optString("conversationId"))||id.equals(request.optString("conversation_id")));
    }
    private static void checkGraph(String id,Map<String,JSONObject> all,Set<String> visited,Set<String> visiting)throws Exception{
        if(visited.contains(id))return;JSONObject task=all.get(id);if(task==null||!visiting.add(id))throw new IOException("invalid_persistent_dependency_graph");
        JSONArray dependencies=task.getJSONArray("dependencies");for(int i=0;i<dependencies.length();i++)checkGraph(dependencies.getString(i),all,visited,visiting);visiting.remove(id);visited.add(id);
    }
    private static JSONArray stringSet(JSONArray source,String kind)throws Exception{
        JSONArray result=new JSONArray();Set<String> seen=new HashSet<>();if(source==null)return result;
        for(int i=0;i<source.length();i++){
            Object raw=source.get(i);if(!(raw instanceof String))throw new IllegalArgumentException(kind+"_must_be_string");String value=((String)raw).trim();
            if(value.isEmpty()||value.indexOf('\u0000')>=0||value.contains("/../")||value.endsWith("/..")||value.contains("/./"))throw new IllegalArgumentException("invalid_"+kind);
            if(!seen.add(value))throw new IllegalArgumentException("duplicate_"+kind);result.put(value);
        }return result;
    }
    // A task may outlive many workers. Only the exact live invocation owns
    // dependency reads, cancellation state and checkpoint access.
    private boolean ownsAttempt(JSONObject task,Execution execution){
        return task!=null&&active.get(execution.id)==execution&&task.optLong("attempts")==execution.attempt;
    }
    private void requireActive(JSONObject task,Execution execution){if(!ownsAttempt(task,execution))throw new IllegalStateException("stale_worker_checkpoint");}
    private JSONObject requireTask(String id){JSONObject task=tasks.get(id);if(task==null)throw new IllegalArgumentException("task_not_found");return task;}
    private static void requireIdentifier(String value){if(!ControlTaskIdentity.valid(value))throw new IllegalArgumentException("invalid_task_id");}
    private static boolean terminal(JSONObject task){String state=task.optString("status");return "completed".equals(state)||"failed".equals(state)||"cancelled".equals(state);}
    private static JSONObject copy(JSONObject value)throws Exception{return new JSONObject(value.toString());}
    private static String hex(byte[] value){StringBuilder text=new StringBuilder();for(byte b:value)text.append(String.format(java.util.Locale.ROOT,"%02x",b&255));return text.toString();}
    private void ensureOpen()throws IOException{if(closed)throw new IllegalStateException("task_scheduler_closed");if(!persistenceProblem.isEmpty())throw new IOException("task_store_unavailable");}
    private void changed(){Runnable listener=observer;if(listener!=null)try{listener.run();}catch(RuntimeException ignored){}}
    @Override public void close(){synchronized(this){
        if(closed)return;closed=true;reviewedReceiptIndexes.clear();for(JSONObject task:tasks.values())if(active.containsKey(task.optString("id")))try{if(task.optString("requestedControl","").isEmpty())task.put("requestedControl","suspend");}catch(Exception ignored){}
        try{persistLocked();}catch(Exception failure){persistenceProblem="task_shutdown_not_durable";}workers.shutdown();if(active.isEmpty())releaseLease();
    }changed();}
    private void releaseLease(){if(leaseReleased)return;leaseReleased=true;try{lease.release();}catch(IOException ignored){}try{leaseChannel.close();}catch(IOException ignored){}}
}
