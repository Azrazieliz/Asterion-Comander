package com.asterion.control;

import android.app.ActivityManager;
import android.content.Context;
import android.os.BatteryManager;
import android.os.Handler;
import android.os.Looper;
import android.os.PowerManager;
import android.security.keystore.KeyGenParameterSpec;
import android.security.keystore.KeyProperties;
import org.json.JSONArray;
import org.json.JSONObject;
import java.io.File;
import java.math.BigInteger;
import java.nio.charset.StandardCharsets;
import java.security.KeyStore;
import java.security.MessageDigest;
import java.util.LinkedHashSet;
import java.util.List;
import java.util.ArrayList;
import java.util.Set;
import java.util.UUID;
import java.util.concurrent.CopyOnWriteArrayList;
import java.util.concurrent.atomic.AtomicInteger;
import javax.crypto.Cipher;
import javax.crypto.KeyGenerator;
import javax.crypto.SecretKey;
import javax.crypto.spec.GCMParameterSpec;

/** Shared phone-local cognition for conversation, durable workers, host operations and Elysium. */
public final class ControlCognitionRuntime {
    private static final String SCREEN_SAMPLE="perception.screen.sample";
    private static volatile ControlCognitionRuntime instance;
    private final Context app;
    private final ControlCognitiveStore cognition;
    private final ControlCognitiveTasks tasks;
    private final ControlNativeCognition nativeCognition;
    private final File evolutionRoot;
    private final Handler main=new Handler(Looper.getMainLooper());
    private final CopyOnWriteArrayList<Runnable> observers=new CopyOnWriteArrayList<>();
    private final AtomicInteger visibleOwners=new AtomicInteger();
    // An owner-approved overlay may keep the existing host alive while
    // hidden or passive. That is not foreground battery-reserve authority.
    private final java.util.IdentityHashMap<Object,Boolean> overlayResourceOwners=new java.util.IdentityHashMap<>();
    private record OverlayResourcePresence(int attached,int visible){}
    private volatile OverlayResourcePresence overlayResourcePresence=new OverlayResourcePresence(0,0);
    private final java.util.concurrent.ConcurrentHashMap<String,String> nativeCalls=new java.util.concurrent.ConcurrentHashMap<>();
    private record ReviewedGoalScope(String project,String conversation){}
    private record ReviewedGoalOffer(String invocation,String contextDigest,JSONObject objective){}
    private final java.util.concurrent.ConcurrentHashMap<ReviewedGoalScope,ReviewedGoalOffer> reviewedGoalOffers=new java.util.concurrent.ConcurrentHashMap<>();
    private final ThreadLocal<ControlCognitiveTasks.Execution> currentExecution=new ThreadLocal<>();
    private final ThreadLocal<java.util.function.BooleanSupplier> conversationalCancellation=new ThreadLocal<>();
    private final java.util.concurrent.ScheduledExecutorService maintenance=java.util.concurrent.Executors.newSingleThreadScheduledExecutor(work->{
        Thread thread=new Thread(work,"control-cognition-recovery");thread.setDaemon(true);return thread;
    });
    private final java.util.concurrent.atomic.AtomicBoolean recoveringDeletions=new java.util.concurrent.atomic.AtomicBoolean();
    private final java.util.concurrent.atomic.AtomicBoolean recoveryScheduled=new java.util.concurrent.atomic.AtomicBoolean();
    private final java.util.concurrent.atomic.AtomicBoolean goalScanRunning=new java.util.concurrent.atomic.AtomicBoolean();
    private final java.util.concurrent.atomic.AtomicBoolean goalScanPending=new java.util.concurrent.atomic.AtomicBoolean();
    private final java.util.concurrent.atomic.AtomicBoolean hostActive=new java.util.concurrent.atomic.AtomicBoolean();
    private final AtomicInteger writeAttempts=new AtomicInteger();
    private volatile boolean serviceAvailable;
    private volatile String persistenceIssue="";
    private static final long RESOURCE_SAMPLE_MS=3000;
    private final Object resourceGate=new Object(),nativeResourceSignalGate=new Object();
    private final ControlResourcePulse resourcePulse=new ControlResourcePulse(RESOURCE_SAMPLE_MS,this::observeActiveResources);
    private long lastHealthSample=-1;
    private volatile JSONObject health=new JSONObject();
    private volatile int nativeThermal=-1;
    private final JSONObject nativeState;

    public static ControlCognitionRuntime get(Context context){
        ControlCognitionRuntime existing=instance;if(existing!=null)return existing;
        synchronized(ControlCognitionRuntime.class){
            if(instance==null)try{instance=new ControlCognitionRuntime(context.getApplicationContext());}
            catch(Exception failure){throw new IllegalStateException("Private cognition could not be opened; retained files were preserved",failure);}
            instance.scheduleDeletionRecovery();return instance;
        }
    }
    static ControlCognitionRuntime existing(){return instance;}
    private ControlCognitionRuntime(Context context)throws Exception{
        app=context;File directory=new File(app.getNoBackupFilesDir(),"native-cognition-v1");
        if(!directory.isDirectory()&&!directory.mkdirs())throw new java.io.IOException("cognition_directory_unavailable");
        evolutionRoot=new File(directory,"evolution");
        if(!evolutionRoot.isDirectory()&&!evolutionRoot.mkdirs())throw new java.io.IOException("evolution_directory_unavailable");
        cognition=new ControlCognitiveStore(new File(directory,"cognition"),key("asterion_control_native_memory_v1"));
        nativeCognition=new ControlNativeCognition(cognition);
        final SecretKey taskKey=key("asterion_control_native_work_v1");
        tasks=new ControlCognitiveTasks(new File(directory,"work"),(request,execution)->runTask(request,execution),new ControlCognitiveTasks.Codec(){
            public byte[] seal(byte[] bytes)throws Exception{return encrypt(taskKey,bytes);}
            public byte[] open(byte[] bytes)throws Exception{return decrypt(taskKey,bytes);}
        });
        nativeState=NativeControlKernel.availability();
        try{
            cognition.bindReviewedGoalValidator(request->{
                validateReviewedGoalProjectPins(request);validateReviewedGoalWorkPins(request);validatePlannedRepositoryContext(request);
                ControlRepositoryAcquisition.validateDraftIndexLineage(tasks,cognition,request);
            });
            tasks.setObserver(()->{changed();scheduleDeletionRecovery();scheduleReviewedGoalRecovery();});
            tasks.setStorageWake(this::scheduleStorageRecovery);
            tasks.setMemoryEstimator(this::resourceReservation);
            tasks.setAutomaticResourceRenewal(true);
            tasks.start();
        }
        catch(Exception failure){tasks.close();throw failure;}
        try{observeImplementation();}catch(Exception unavailable){persistenceIssue="Implementation observation could not be retained";}
        updateDeviceHealth();
    }
    private JSONObject runTask(JSONObject request,ControlCognitiveTasks.Execution execution)throws Exception{
        execution.checkCancelled();normalizeConversation(request);
        String operation=operation(request);
        // Pre-upgrade queued records must not open a capture or persist its response.
        requireDurableOperation(operation);
        if(operation.startsWith(ControlSequenceWork.PREFIX)&&!operation.endsWith(".capacity")&&!operation.endsWith(".inspect"))throw new SecurityException("sequence_candidates_require_owner_selected_local_work");
        if(request.has("reviewedSources")||request.has("reviewedSourcePins"))
            throw new SecurityException("reviewed_source_evidence_requires_owner_selection");
        String invocation="work:"+execution.taskId()+":"+execution.attempt();
        long began=android.os.SystemClock.elapsedRealtime();
        request.put("requestId",invocation);nativeCalls.put(execution.taskId(),invocation);currentExecution.set(execution);
        try{
            ControlSourceCompetence.Admission sourceCompetence=null;
            if(ControlSourceCompetence.operation(operation)){
                if(!Boolean.TRUE.equals(request.opt("sourceCompetenceOwnerAdmitted")))throw new SecurityException("source_competence_requires_exact_owner_admission");
                JSONObject sourceCheckpoint=execution.checkpoint();sourceCompetence=ControlSourceCompetence.prepare(cognition,request,tasks::task,execution.taskId(),sourceCheckpoint);execution.checkpoint(sourceCheckpoint);
            }
            ControlSourceSuccession.Admission sourceSuccession=null;
            if(ControlSourceSuccession.operation(operation)){
                if(!Boolean.TRUE.equals(request.opt("sourceSuccessionOwnerAdmitted")))throw new SecurityException("source_succession_requires_explicit_owner_component_scope");
                JSONObject sourceCheckpoint=execution.checkpoint();sourceSuccession=ControlSourceSuccession.prepare(cognition,request,tasks::task,execution.taskId(),sourceCheckpoint);execution.checkpoint(sourceCheckpoint);
            }
            if(ControlDocumentAcquisition.retained(request)){
                if(request.has("sourceText"))throw new SecurityException("retained_document_source_must_be_host_loaded");
                request.put("sourceText",ControlDocumentAcquisition.hydrate(cognition,request));
                if(ControlDocumentAcquisition.hasModel(request)){
                    if(request.has("model"))throw new SecurityException("retained_document_model_must_be_host_loaded");
                    request.put("model",ControlDocumentAcquisition.hydrateModel(tasks,cognition,request));
                }
            }
            if(ControlCorpusAcquisition.retained(request)){
                if(request.has("documents"))throw new SecurityException("retained_corpus_sources_must_be_host_loaded");
                request.put("documents",ControlCorpusAcquisition.hydrate(cognition,request));
            }
            if(ControlRepositoryAcquisition.retained(request)){
                if(request.has("snapshot"))throw new SecurityException("retained_repository_sources_must_be_host_loaded");
                ControlRepositoryAcquisition.validateGroundingCurrent(tasks,cognition,request);
                ControlRepositoryAcquisition.validateContractCurrent(tasks,cognition,request);validateReviewedGoalProjectPins(request);
                request.put("snapshot",ControlRepositoryAcquisition.hydrate(tasks,cognition,request));
                if(request.has("compilerContinuationParentTaskId")){
                    if(request.has("priorCompilerCandidate"))throw new SecurityException("prior compiler candidate must be host loaded");
                    request.put("priorCompilerCandidate",ControlRepositoryAcquisition.hydrateCompilerCandidate(tasks,cognition,request));
                }

                if(ControlRepositoryAcquisition.PRODUCT_DESIGN_OPERATION.equals(operation)){
                    if(request.has("reviewedSourceIndex"))throw new SecurityException("product_source_index_must_be_host_loaded");
                    request.put("reviewedSourceIndex",ControlRepositoryAcquisition.hydrateProductSourceIndex(tasks,cognition,request));
                }
                if(ControlRepositoryAcquisition.ASSEMBLY_OPERATION.equals(operation)){
                    if(request.has("maintenance"))throw new SecurityException("retained_maintenance_report_must_be_host_loaded");
                    request.put("maintenance",ControlRepositoryAcquisition.hydrateAssembly(tasks,cognition,request));
                }
                if(ControlRepositoryAcquisition.hasGroundingBase(request)){
                    if(request.has("model"))throw new SecurityException("retained_grounding_model_must_be_host_loaded");
                    request.put("model",ControlRepositoryAcquisition.hydrateGroundingBase(tasks,cognition,request));
                }
            }
            if(ControlLanguageTrial.retained(request)){
                if(request.has("model"))throw new SecurityException("retained_language_trial_model_must_be_host_loaded");
                request.put("model",ControlLanguageTrial.hydrate(tasks,cognition,request));
            }
            if(ControlLanguageTrial.Integration.retained(request)){
                if(request.has("model"))throw new SecurityException("retained_language_integration_model_must_be_host_loaded");
                request.put("model",ControlLanguageTrial.Integration.hydrate(tasks,cognition,request));
            }
            if(ControlLanguageTrial.TransitionTrial.retained(request)){
                if(request.has("operators"))throw new SecurityException("retained_transition_candidate_must_be_host_loaded");
                request.put("operators",new JSONArray().put(ControlLanguageTrial.TransitionTrial.current(tasks,cognition,request)));
            }
            if(ControlReviewedWorkflowLearning.retained(request))ControlReviewedWorkflowLearning.validateCurrent(tasks,cognition,request);
            execution.checkpoint(execution.checkpoint().put("operation",operation).put("last_started_at_ms",System.currentTimeMillis()));
            JSONObject result=ControlSequenceWork.operation(operation)?ControlSequenceWork.run(app,cognition,tasks,request,execution,this::cognitiveQuantum):
                operation.equals("competence.construct")?constructCompetence(request,execution):
                operation.equals(ControlNativeCognition.OPERATION)?nativeCognition.run(request,execution,quantum->conversationQuantum(request,quantum,null)):
                operation.equals(ControlHybridWork.OPERATION)?ControlNativeCognition.runComputation(request,execution,quantum->ControlHybridWork.quantum(app,quantum,this::cognitiveQuantum)):
                operation.equals(ControlPublicResearchWork.OPERATION)?ControlNativeCognition.runComputation(request,execution,quantum->{ControlResearchFollowup.validateRequest(tasks,quantum);JSONObject outcome=ControlPublicResearchWork.quantum(app,quantum,this::cognitiveQuantum);ControlResearchFollowup.validateRequest(tasks,quantum);return outcome;}):
                operation.equals(ControlActiveProjectStudy.OP)?ControlNativeCognition.runComputation(request,execution,quantum->ControlActiveProjectStudy.quantum(tasks,nativeCognition,cognition,quantum,this::cognitiveQuantum)):
                operation.equals(ControlRepositoryDifferentialStudy.OP)?ControlNativeCognition.runComputation(request,execution,quantum->ControlRepositoryDifferentialStudy.quantum(cognition,quantum,this::cognitiveQuantum)):
                operation.equals(ControlProjectCompilerContinuation.OP)?ControlNativeCognition.runComputation(request,execution,quantum->ControlProjectCompilerContinuation.quantum(app,tasks,cognition,quantum,this::cognitiveQuantum)):
                operation.equals(ControlWholeProjectGoal.OP)?ControlNativeCognition.runComputation(request,execution,quantum->ControlWholeProjectGoal.quantum(tasks,cognition,quantum,this::cognitiveQuantum)):
                operation.equals(ControlNaturalSourceProject.OP)?ControlNativeCognition.runComputation(request,execution,quantum->ControlNaturalSourceProject.quantum(tasks,cognition,quantum,this::cognitiveQuantum)):
                operation.equals(ControlRepositoryAlgorithmExtension.OP)?ControlNativeCognition.runComputation(request,execution,quantum->ControlRepositoryAlgorithmExtension.quantum(cognition,quantum,this::cognitiveQuantum)):
                operation.equals(ControlSourceSystemInvention.OP)?ControlNativeCognition.runComputation(request,execution,quantum->ControlSourceSystemInvention.quantum(tasks,cognition,quantum,this::cognitiveQuantum)):
                operation.equals(ControlIndexedSystemInvention.OP)?ControlNativeCognition.runComputation(request,execution,quantum->ControlIndexedSystemInvention.quantum(tasks,cognition,quantum,this::cognitiveQuantum)):
                operation.equals(ControlCompetenceAcquisitionWork.OP)?ControlNativeCognition.runComputation(request,execution,quantum->ControlCompetenceAcquisitionWork.quantum(app,tasks,cognition,nativeCognition,quantum,this::cognitiveQuantum)):
                operation.equals(ControlSourceSynthesisWork.OP)?ControlNativeCognition.runComputation(request,execution,quantum->ControlSourceSynthesisWork.quantum(app,tasks,cognition,nativeCognition,quantum,this::cognitiveQuantum)):
                operation.equals(ControlGoalLearningCycleWork.OP)?ControlNativeCognition.runComputation(request,execution,quantum->ControlGoalLearningCycleWork.quantum(app,tasks,cognition,nativeCognition,quantum,this::cognitiveQuantum)):
                operation.equals(ControlCrossProjectLearningWork.OP)?ControlNativeCognition.runComputation(request,execution,quantum->ControlCrossProjectLearningWork.quantum(app,tasks,cognition,nativeCognition,quantum,this::cognitiveQuantum)):
                operation.equals(ControlProjectCompetence.OP)?ControlNativeCognition.runComputation(request,execution,quantum->ControlProjectCompetence.quantum(tasks,cognition,quantum,this::cognitiveQuantum)):
                operation.equals(ControlIndependentSuiteWork.OP)?ControlNativeCognition.runComputation(request,execution,quantum->ControlIndependentSuiteWork.quantum(app,tasks,cognition,quantum,this::cognitiveQuantum)):
                operation.equals(ControlSelfUpgradeAssessment.OP)?ControlNativeCognition.runComputation(request,execution,quantum->ControlSelfUpgradeAssessment.quantum(app,tasks,quantum,this::cognitiveQuantum)):
                operation.equals(ControlSelfSourceWork.OP)?ControlNativeCognition.runComputation(request,execution,quantum->ControlSelfSourceWork.quantum(app,tasks,cognition,quantum,execution,this::cognitiveQuantum)):
                operation.equals(ControlSelfEvolutionRuntime.OP)?ControlNativeCognition.runComputation(request,execution,quantum->ControlSelfEvolutionRuntime.quantum(tasks,cognition,quantum,execution,this::cognitiveQuantum)):
                operation.equals(ControlSelfEvolutionBundle.OP)?ControlNativeCognition.runComputation(request,execution,quantum->ControlSelfEvolutionBundle.quantum(tasks,cognition,quantum,this::cognitiveQuantum)):
                operation.equals(ControlObservedProjectStudy.OP)?ControlNativeCognition.runComputation(request,execution,quantum->ControlObservedProjectStudy.quantum(tasks,nativeCognition,cognition,quantum,this::cognitiveQuantum)):
                operation.equals(ControlObservedProjectBuild.OPERATION)?ControlNativeCognition.runComputation(request,execution,quantum->ControlObservedProjectBuild.quantum(app,tasks,cognition,quantum,this::cognitiveQuantum)):
                operation.equals(ControlPrivateLabSkill.OPERATION)?ControlNativeCognition.runComputation(request,execution,quantum->ControlPrivateLabSkill.quantum(tasks,cognition,quantum,this::cognitiveQuantum)):
                operation.equals(ControlImportedPortableSkill.OPERATION)?ControlNativeCognition.runComputation(request,execution,quantum->ControlImportedPortableSkill.quantum(cognition,quantum,this::cognitiveQuantum)):
                operation.equals(ControlScientificTableWork.OP)?ControlNativeCognition.runComputation(request,execution,quantum->ControlScientificTableWork.quantum(cognition,quantum,this::cognitiveQuantum)):
                operation.equals(ControlMeasurementLabWork.OPERATION)?ControlNativeCognition.runComputation(request,execution,quantum->ControlMeasurementLabWork.quantum(cognition,quantum,this::cognitiveQuantum)):
                operation.equals(ControlProjectIntervention.OP)?ControlNativeCognition.runComputation(request,execution,quantum->ControlProjectIntervention.quantum(tasks,nativeCognition,cognition,quantum,this::cognitiveQuantum)):
                operation.equals(ControlContractWork.OP)?ControlContractWork.advance(app,tasks,cognition,request,execution,this::cognitiveQuantum):
                operation.equals(ControlContractEvidenceWork.OP)?ControlNativeCognition.runComputation(request,execution,quantum->ControlContractEvidenceWork.quantum(app,tasks,cognition,quantum,this::cognitiveQuantum)):
                operation.equals(ControlArchivedResearchStudy.OP)?ControlNativeCognition.runComputation(request,execution,quantum->ControlArchivedResearchStudy.quantum(tasks,quantum,this::cognitiveQuantum)):
                operation.equals(ControlPrivateResearchStudy.OPERATION)?ControlNativeCognition.runComputation(request,execution,quantum->ControlPrivateResearchStudy.quantum(tasks,cognition,quantum,this::cognitiveQuantum)):
                operation.equals(ControlApprovedSkillWork.OPERATION)?ControlNativeCognition.runComputation(request,execution,quantum->ControlApprovedSkillWork.quantum(app,quantum,this::cognitiveQuantum)):
                operation.equals(ControlDocumentObjectiveWork.OPERATION)?ControlNativeCognition.runComputation(request,execution,quantum->ControlDocumentObjectiveWork.quantum(cognition,quantum,this::cognitiveQuantum)):
                operation.startsWith("cognition.")?ControlNativeCognition.runComputation(request,execution,quantum->{
                    if(ControlDocumentAcquisition.retained(request)){ControlDocumentAcquisition.validateCurrent(cognition,request);
                        if(ControlDocumentAcquisition.hasModel(request))ControlDocumentAcquisition.hydrateModel(tasks,cognition,request);}
                    if(ControlCorpusAcquisition.retained(request))ControlCorpusAcquisition.validateCurrent(cognition,request);
                    if(ControlRepositoryAcquisition.retained(request)){ControlRepositoryAcquisition.validateCurrent(cognition,request);ControlRepositoryAcquisition.validateGroundingCurrent(tasks,cognition,request);ControlRepositoryAcquisition.validateContractCurrent(tasks,cognition,request);validateReviewedGoalProjectPins(request);}
                    if(ControlLanguageTrial.retained(request))ControlLanguageTrial.validateCurrent(tasks,cognition,request);
                    if(ControlLanguageTrial.Integration.retained(request))ControlLanguageTrial.validateModelLineage(tasks,cognition,request);
                    if(ControlLanguageTrial.TransitionTrial.retained(request))ControlLanguageTrial.TransitionTrial.verifyQuantum(quantum,ControlLanguageTrial.TransitionTrial.current(tasks,cognition,request));
                    if(ControlReviewedWorkflowLearning.retained(request))ControlReviewedWorkflowLearning.validateCurrent(tasks,cognition,request);
                    JSONObject returned=cognitiveQuantum(quantum);
                    if(ControlReviewedWorkflowLearning.retained(request))ControlReviewedWorkflowLearning.validateCurrent(tasks,cognition,request);
                    if(ControlDocumentAcquisition.retained(request)){ControlDocumentAcquisition.validateCurrent(cognition,request);
                        if(ControlDocumentAcquisition.hasModel(request))ControlDocumentAcquisition.hydrateModel(tasks,cognition,request);}
                    if(ControlCorpusAcquisition.retained(request))ControlCorpusAcquisition.validateCurrent(cognition,request);
                    if(ControlRepositoryAcquisition.retained(request)){ControlRepositoryAcquisition.validateCurrent(cognition,request);ControlRepositoryAcquisition.validateGroundingCurrent(tasks,cognition,request);ControlRepositoryAcquisition.validateContractCurrent(tasks,cognition,request);validateReviewedGoalProjectPins(request);}
                    if(ControlLanguageTrial.retained(request))ControlLanguageTrial.validateCurrent(tasks,cognition,request);
                    if(ControlLanguageTrial.Integration.retained(request))ControlLanguageTrial.validateModelLineage(tasks,cognition,request);
                    if(ControlLanguageTrial.TransitionTrial.retained(request))ControlLanguageTrial.TransitionTrial.current(tasks,cognition,request);
                    return returned;
                }):
                operation.equals("ecosystem.invoke")?executePartnerTask(request,execution):execute(request);
            execution.checkCancelled();
            if(sourceCompetence!=null&&!execution.nativeYieldRequested())result=ControlSourceCompetence.publish(cognition,sourceCompetence,tasks::task,result);
            if(sourceSuccession!=null&&!execution.nativeYieldRequested())result=ControlSourceSuccession.publish(cognition,sourceSuccession,tasks::task,result);
            if(ControlLanguageTrial.retained(request)&&!execution.nativeYieldRequested()){
                ControlLanguageTrial.validateCurrent(tasks,cognition,request);
                result.put("candidateTaskId",request.getString("candidateTaskId")).put("candidateRevision",request.getString("candidateRevision"))
                    .put("candidateModelActivated",false).put("candidateModelChanged",false).put("trialIsolated",true);
            }
            if(ControlLanguageTrial.TransitionTrial.retained(request)&&!execution.nativeYieldRequested()){
                ControlLanguageTrial.TransitionTrial.current(tasks,cognition,request);
                result.put("candidateTaskId",request.getString("candidateTaskId")).put("transitionDigest",request.getString("transitionDigest"))
                    .put("trialIsolated",true).put("externalEffectsAuthorized",false);
            }
            if(ControlDocumentAcquisition.retained(request)&&!execution.nativeYieldRequested()){
                JSONObject record=ControlDocumentAcquisition.conditionalRecord(request,result);
                if(record!=null){
                    ControlDocumentAcquisition.validateCurrent(cognition,request);
                    if(ControlDocumentAcquisition.hasModel(request))ControlDocumentAcquisition.hydrateModel(tasks,cognition,request);
                    execution.checkCancelled();
                    String conversation=request.optString("conversation_id","");
                    String scope=conversation.isEmpty()?"project:"+request.getString("project"):"conversation:"+conversation;
                    JSONObject receipt=cognition.apply("memory.put",record,scope);
                    result.put("conditionalClaimsRetained",true).put("conditionalRecordId",receipt.getJSONArray("affected").getString(0));
                }
            }
            if(Boolean.TRUE.equals(request.opt("parallelBundleOwnerAdmitted"))&&!execution.nativeYieldRequested()&&!Boolean.TRUE.equals(result.opt("objectiveComplete"))){result.put("objectiveComplete",false);result.put("parallelObjectiveFulfillmentEstablished",false);}
            if(operation.equals("competence.construct")&&!result.optBoolean("competence_acquired",false))
                result.put("objectiveComplete",false).put("blocked",true).put("blockKind","independent_evidence");
            // Never omit an actual terminal reasoning failure merely because
            // it was not successful. Renewable slices are still not outcomes.
            // Retain the original task identity and its diagnostic separately
            // from whether this native invocation returned successfully.
            boolean renewableGrounded=grounded(operation)&&
                (Boolean.TRUE.equals(result.opt("continuationSaved"))||"reasoning_checkpoint".equals(result.opt("blockKind")));
            if(!execution.nativeYieldRequested()&&!renewableGrounded)
                recordExperience(operation,result,request,android.os.SystemClock.elapsedRealtime()-began,!result.has("ok")||result.optBoolean("ok"));
            if(!result.has("ok"))result.put("ok",true);return result;
        }catch(Exception failure){
            if(execution.cancelled())execution.checkCancelled();
            if(!execution.cancelled())recordExperience(operation,new JSONObject().put("failure_class",failure.getClass().getSimpleName()),request,
                android.os.SystemClock.elapsedRealtime()-began,false);
            throw failure;
        }finally{nativeCalls.remove(execution.taskId(),invocation);currentExecution.remove();}
    }
    private static SecretKey key(String alias)throws Exception{
        KeyStore keys=KeyStore.getInstance("AndroidKeyStore");keys.load(null);
        if(keys.containsAlias(alias))return (SecretKey)keys.getKey(alias,null);
        KeyGenerator generator=KeyGenerator.getInstance(KeyProperties.KEY_ALGORITHM_AES,"AndroidKeyStore");
        generator.init(new KeyGenParameterSpec.Builder(alias,KeyProperties.PURPOSE_ENCRYPT|KeyProperties.PURPOSE_DECRYPT)
            .setBlockModes(KeyProperties.BLOCK_MODE_GCM).setEncryptionPaddings(KeyProperties.ENCRYPTION_PADDING_NONE).setKeySize(256).build());
        return generator.generateKey();
    }
    private static byte[] encrypt(SecretKey key,byte[] plain)throws Exception{
        Cipher cipher=Cipher.getInstance("AES/GCM/NoPadding");cipher.init(Cipher.ENCRYPT_MODE,key);
        byte[] iv=cipher.getIV(),body=cipher.doFinal(plain),out=new byte[1+iv.length+body.length];out[0]=(byte)iv.length;
        System.arraycopy(iv,0,out,1,iv.length);System.arraycopy(body,0,out,1+iv.length,body.length);return out;
    }
    private static byte[] decrypt(SecretKey key,byte[] sealed)throws Exception{
        if(sealed.length<30||(sealed[0]&255)!=12)throw new java.io.IOException("invalid_work_ciphertext");
        Cipher cipher=Cipher.getInstance("AES/GCM/NoPadding");cipher.init(Cipher.DECRYPT_MODE,key,new GCMParameterSpec(128,sealed,1,12));
        return cipher.doFinal(sealed,13,sealed.length-13);
    }
    public void addObserver(Runnable listener){observers.addIfAbsent(listener);}
    public void removeObserver(Runnable listener){observers.remove(listener);}
    private void changed(){main.post(()->{for(Runnable listener:observers)listener.run();});}
    public synchronized void attach(){visibleOwners.incrementAndGet();availabilityChanged();}
    public synchronized void detach(){visibleOwners.updateAndGet(value->Math.max(0,value-1));availabilityChanged();}
    private boolean hostOwnerPresent(){return serviceAvailable||visibleOwners.get()>0||overlayResourcePresence.attached()>0;}
    private boolean foregroundOwnerPresent(){return visibleOwners.get()>0||overlayResourcePresence.visible()>0;}
    private void updateOverlayResourcePresence(){
        int foreground=0;for(Boolean visible:overlayResourceOwners.values())if(Boolean.TRUE.equals(visible))foreground++;
        overlayResourcePresence=new OverlayResourcePresence(overlayResourceOwners.size(),foreground);
    }
    synchronized void attachOverlayResourceOwner(Object exactOwner){
        if(exactOwner==null||overlayResourceOwners.containsKey(exactOwner))return;
        overlayResourceOwners.put(exactOwner,false);updateOverlayResourcePresence();availabilityChanged();
    }
    synchronized void setOverlayResourceForeground(Object exactOwner,boolean foreground){
        Boolean original=overlayResourceOwners.get(exactOwner);
        if(original==null||original==foreground)return; // Retired/stale overlay cannot acquire an owner.
        overlayResourceOwners.put(exactOwner,foreground);updateOverlayResourcePresence();
        JSONObject observed=null;
        synchronized(resourceGate){
            if(hostActive.get())try{observed=sampleDeviceHealthLocked(true);}
            catch(Exception unavailable){persistenceIssue="Device resource observation unavailable";}
        }
        if(observed!=null)publishNativeResourceSignals(observed);
    }
    synchronized void detachOverlayResourceOwner(Object exactOwner){
        if(overlayResourceOwners.remove(exactOwner)==null)return;
        updateOverlayResourcePresence();availabilityChanged();
    }
    static void serviceAvailability(Context context,boolean available){serviceAvailability(context,available,()->true);}
    static boolean serviceAvailability(Context context,boolean available,java.util.function.BooleanSupplier ownerCurrent){
        if(!ownerCurrent.getAsBoolean())return false;
        ControlCognitionRuntime current=available?get(context):instance;
        if(current==null)return false;
        synchronized(current){
            // Opening private state may finish after the originating service
            // stops or a successor has taken ownership. Never re-enable Work
            // on behalf of that stale lifecycle.
            if(!ownerCurrent.getAsBoolean())return false;
            current.serviceAvailable=available;current.availabilityChanged();return true;
        }
    }
    private void availabilityChanged(){
        JSONObject observed=null;
        boolean available=hostOwnerPresent();
        synchronized(resourceGate){
            boolean previously=hostActive.getAndSet(available);
            // Retire actual dispatch before deletion recovery or any other
            // potentially lengthy work on a closing owner.
            resourcePulse.setActive(available);
            try{
                if(!available)tasks.setExecutionAvailable(false);
                recoverPendingDeletions();
                if(available){
                    // The initial/reattached host must not start a retained
                    // task using an old thermal/memory/battery reading.
                    observed=sampleDeviceHealthLocked(!previously||health.optBoolean("foreground",false)!=foregroundOwnerPresent());
                    tasks.setExecutionAvailable(true);
                }
            }catch(Exception failure){
                try{tasks.setExecutionAvailable(false);}catch(Exception unavailable){}
                persistenceIssue="Work is waiting for private state and deletion recovery";
            }
        }
        publishNativeResourceSignals(observed);
        scheduleStorageRecovery();scheduleReviewedGoalRecovery();changed();
    }
    private void observeActiveResources(){
        JSONObject observed=null;
        synchronized(resourceGate){
            if(!hostActive.get())return;
            try{observed=sampleDeviceHealthLocked(false);}
            catch(Exception unavailable){persistenceIssue="Device resource observation unavailable";}
        }
        if(observed!=null)publishNativeResourceSignals(observed);
    }
    public void updateDeviceHealth(){
        JSONObject observed=null;
        synchronized(resourceGate){
            try{observed=sampleDeviceHealthLocked(false);}
            catch(Exception unavailable){persistenceIssue="Device resource observation unavailable";}
        }
        if(observed!=null)publishNativeResourceSignals(observed);
    }
    /** Sample and publish to the existing durable scheduler under one
     * ownership gate. Failed Android telemetry is an actual wait condition,
     * not a healthy zero/default value or permission to replay. */
    private JSONObject sampleDeviceHealthLocked(boolean force)throws Exception{
        long now=android.os.SystemClock.elapsedRealtime();
        if(!force&&lastHealthSample>=0&&now>=lastHealthSample&&now-lastHealthSample<RESOURCE_SAMPLE_MS)return null;
        lastHealthSample=now;
        JSONObject observed=new JSONObject().put("observed_at_ms",System.currentTimeMillis())
            .put("device_observation_required",true).put("foreground",false)
            .put("execution_available",hostActive.get());
        try{
            ActivityManager.MemoryInfo memory=new ActivityManager.MemoryInfo();
            ((ActivityManager)app.getSystemService(Context.ACTIVITY_SERVICE)).getMemoryInfo(memory);
            BatteryManager battery=(BatteryManager)app.getSystemService(Context.BATTERY_SERVICE);
            PowerManager power=(PowerManager)app.getSystemService(Context.POWER_SERVICE);
            int thermal=power.getCurrentThermalStatus(),percent=battery.getIntProperty(BatteryManager.BATTERY_PROPERTY_CAPACITY);
            if(memory.availMem<0||memory.totalMem<=0||memory.threshold<0||thermal<0||thermal>6||percent<0||percent>100)
                throw new IllegalStateException("Physical Android resource measurement unavailable");
            observed.put("foreground",foregroundOwnerPresent()&&power.isInteractive())
                .put("available_memory_bytes",memory.availMem).put("total_memory_bytes",memory.totalMem)
                .put("reserve_memory_bytes",memory.threshold).put("memory_pressure",memory.lowMemory)
                .put("thermal_status",thermal).put("battery_percent",percent).put("charging",battery.isCharging())
                .put("power_save",power.isPowerSaveMode()).put("available_processors",Runtime.getRuntime().availableProcessors())
                .put("device_observation_available",true).put("device_available",true);
        }catch(Exception unavailable){
            // Preserve the actual failure as a denied production sample.
            // A future observed healthy sample can readmit the same cursor.
            observed.put("device_observation_available",false).put("device_available",false);
        }
        health=observed;tasks.updateHealth(observed);return observed;
    }
    private void publishNativeResourceSignals(JSONObject observed){
        try{signalSuspendedWork();}
        catch(Exception unavailable){persistenceIssue="Native stop signal was not acknowledged; the task retains its stop request";}
        if(observed==null)return;
        // Don't hold the host ownership/resource gate while invoking native
        // controls. A stale sample cannot replace the newest thermal state.
        synchronized(nativeResourceSignalGate){
            if(observed!=health||!observed.optBoolean("device_observation_available",false))return;
            try{
                int thermal=observed.getInt("thermal_status");
                if(NativeControlKernel.available()&&nativeThermal!=thermal){
                    NativeControlKernel.call(new JSONObject().put("operation","foundation.thermal").put("status",thermal));nativeThermal=thermal;
                }
                if(NativeControlKernel.available()&&observed.optBoolean("memory_pressure"))
                    NativeControlKernel.call(new JSONObject().put("operation","foundation.trim"));
            }catch(Exception unavailable){persistenceIssue="Native resource control observation unavailable";}
        }
    }
    private void observeImplementation()throws Exception{
        String identity="control:wp09:0fdb60ae13975f1c1f4b2d9d5e711a82123082fe";
        cognition.apply("source.put",new JSONObject().put("id",identity).put("kind","device").put("project","Control")
            .put("revision","0fdb60ae13975f1c1f4b2d9d5e711a82123082fe")
            .put("text","Control host code binds the exact embedded WP09 source; runtime loading and competence are measured separately."),"device:control");
        JSONObject all=cognition.evidenceMetadata().getJSONObject("records");JSONArray supersedes=new JSONArray();boolean seen=false;
        for(java.util.Iterator<String> it=all.keys();it.hasNext();){JSONObject row=all.getJSONObject(it.next());
            if(row.optString("subject").equals("Control")&&row.optString("predicate").equals("native_runtime_loaded")&&row.optBoolean("active",true)){
                if(row.optBoolean("value")==NativeControlKernel.available())seen=true;else supersedes.put(row.getString("id"));}}
        if(seen)return;
        cognition.apply("world.observe",new JSONObject().put("subject","Control").put("predicate","native_runtime_loaded")
            .put("value",NativeControlKernel.available()).put("project","Control").put("epistemic","observation")
            .put("supersedes",supersedes).put("source_ids",new JSONArray().put(identity)),"device:control");
    }
    private static String operation(JSONObject request){return request.optString("operation",request.optString("op",""));}
    private static void normalizeConversation(JSONObject request)throws Exception{
        if(request.has("conversationId")){String camel=request.getString("conversationId");
            if(request.has("conversation_id")&&!camel.equals(request.getString("conversation_id")))throw new IllegalArgumentException("conflicting_conversation_provenance");
            request.put("conversation_id",camel);}
    }
    private static void requireDurableOperation(String operation){
        if(SCREEN_SAMPLE.equals(operation))throw new SecurityException("screen_sample_requires_transient_owner_interaction");
        if("cognition.vision.temporal.observe".equals(operation)||"cognition.vision.temporal.revalidate".equals(operation))throw new SecurityException("visual_temporal_requires_transient_owner_interaction");
    }
    private static boolean pure(String operation){
        return operation.startsWith("cognition.")||operation.startsWith("reasoning.")||operation.equals("foundation.inspect")||operation.equals("foundation.program.execute")||operation.equals("foundation.evaluate")||
            operation.equals("memory.recall")||operation.equals("ecosystem.discover")||operation.equals("ecosystem.capabilities")||operation.equals("architecture.sources")||operation.equals("architecture.source")||
            operation.equals("evolution.invoke")||operation.equals("evolution.inspect")||operation.equals("evolution.verify_current")||operation.equals("evolution.optimize")||operation.equals("competence.construct");
    }
    private static long integralGrant(Object value){
        if(value instanceof Byte||value instanceof Short||value instanceof Integer||value instanceof Long
            ||(value instanceof BigInteger&&((BigInteger)value).bitLength()<=63))return ((Number)value).longValue();
        return 0;
    }
    private static long positiveGroundedGrant(JSONObject supplied,JSONObject admitted,String field){
        // Durable host grants must be exact JSON integers in 1..Long.MAX_VALUE.
        // Android can parse a larger u64 as Double, then stringify it as
        // Long.MAX_VALUE. Check both the caller and the copy, without coercion.
        if(!supplied.has(field)&&!admitted.has(field))return Long.MAX_VALUE;
        long value=integralGrant(supplied.opt(field));
        if(value<=0||value!=integralGrant(admitted.opt(field)))
            throw new IllegalArgumentException("E_RESOURCE: positive integer "+field+" required");
        return value;
    }
    private static long physicalInteger(Object value){
        return integralGrant(value);
    }
    private static void validateCognitiveGrants(JSONObject supplied,JSONObject admitted,boolean corpusAuthority)throws Exception{
        if(!operation(admitted).startsWith("cognition."))return;
        if(supplied.has("reviewedSources")||supplied.has("reviewedSourcePins"))
            throw new SecurityException("reviewed_source_evidence_requires_owner_selection");
        if(supplied.has("memory_bytes")){long value=physicalInteger(supplied.get("memory_bytes"));
            if(value<=0||value!=physicalInteger(admitted.opt("memory_bytes")))throw new IllegalArgumentException("positive_exact_physical_grant_required:memory_bytes");}
        if(supplied.has("grant")){JSONObject original=supplied.getJSONObject("grant"),copy=admitted.getJSONObject("grant");
            for(java.util.Iterator<String> it=original.keys();it.hasNext();){String field=it.next();
                if("checkpointAfterSources".equals(field)){
                    // A host-owned orchestration fence, not a physical grant
                    // or a capability accepted through generic task submission.
                    if(!corpusAuthority||!ControlCorpusAcquisition.OPERATION.equals(operation(admitted))||!ControlCorpusAcquisition.retained(admitted)
                        ||!Boolean.TRUE.equals(original.opt(field))||!Boolean.TRUE.equals(copy.opt(field)))
                        throw new SecurityException("retained_corpus_source_fence_requires_owner_admission");
                    continue;
                }
                long value=physicalInteger(original.get(field));
                if(value<=0||value!=physicalInteger(copy.opt(field)))throw new IllegalArgumentException("positive_exact_physical_grant_required:"+field);}}
    }
    public String submit(JSONObject specification)throws Exception{return submit(specification,false);}
    JSONObject recommendSequenceWork(String project,java.util.List<String> fit,java.util.List<String> selection,java.util.List<String> heldout)throws Exception{
        return ControlSequenceWork.recommendedConfiguration(app,cognition,project,fit,selection,heldout);
    }
    String submitSequenceWork(String project,String language,java.util.List<String> fit,java.util.List<String> selection,java.util.List<String> heldout,JSONObject configuration)throws Exception{
        JSONObject request=ControlSequenceWork.request(app,cognition,project,language,fit,selection,heldout,configuration);
        return submit(new JSONObject().put("objective","Train and independently assess an owner-selected native communication candidate").put("request",request),true);
    }
    JSONArray reviewedSequenceEvolutionChoices(String project)throws Exception{return tasks.reviewedSequencePredecessorChoices(project);}
    JSONObject reviewSequenceModel(String project,String conversation,String task,String digest)throws Exception{
        JSONObject report=tasks.reviewedSequenceModelReport(task,digest,project,conversation),request=report.getJSONObject("reviewedSourceRequest");
        ControlSequenceWork.verifyRoleSourceMetadata(cognition,request);report.remove("reviewedSourceRequest");
        if(!tasks.reviewedResultCurrent(task,digest,project,conversation))throw new SecurityException("Original model review withdrawn");return report;
    }
    JSONObject reviewOrdinaryDialogueModel(String project,String conversation)throws Exception{
        JSONObject selected=tasks.reviewedDialogueCandidate(project,conversation,false);
        if(selected==null)return new JSONObject().put("eligible",false);
        String task=selected.getString("taskId"),result=selected.getString("resultDigest"),pin=selected.getString("checkpointSha256");
        JSONObject report=reviewSequenceModel(project,conversation,task,result);
        if(!pin.equals(report.opt("checkpointSha256")))throw new SecurityException("Original ordinary model selected identity changed");
        report.put("nativeResidency","not established");
        try{
            JSONObject resident=cognitiveQuantum(new JSONObject().put("operation",ControlSequenceWork.PREFIX+"dialogue_candidate_status").put("checkpointSha256",pin));
            if(pin.equals(resident.opt("checkpointSha256"))&&Boolean.FALSE.equals(resident.opt("externalEffectsAuthorized"))&&resident.opt("actualReadOnlyNativeDialogueInferenceAvailable") instanceof Boolean available){
                report.put("nativeResidency",available?"this exact read-only candidate was resident at inspection":"this exact candidate was not resident at inspection");
                if(available&&resident.opt("actualNativeResponseObjective") instanceof String objective)report.put("actualNativeResponseObjective",objective);
            }
        }catch(Exception unavailable){/* A failed residency read is not proof of absence. */}
        JSONObject current=tasks.reviewedDialogueCandidate(project,conversation,false);
        if(current==null||!task.equals(current.opt("taskId"))||!result.equals(current.opt("resultDigest"))||!pin.equals(current.opt("checkpointSha256"))||!tasks.reviewedResultCurrent(task,result,project,conversation))throw new SecurityException("Ordinary model changed during review");
        return report.put("eligible",true);
    }

    String submitSequenceEvolutionWork(String project,String language,java.util.List<String> fit,java.util.List<String> selection,java.util.List<String> heldout,String priorTask,String priorDigest)throws Exception{
        return submitSequenceEvolutionWork(project,language,fit,selection,heldout,priorTask,priorDigest,new JSONObject());
    }
    String submitSequenceEvolutionWork(String project,String language,java.util.List<String> fit,java.util.List<String> selection,java.util.List<String> heldout,String priorTask,String priorDigest,JSONObject reviewedSourceOptions)throws Exception{
        JSONObject request=ControlSequenceWork.requestFromPredecessor(app,cognition,tasks,project,language,fit,selection,heldout,priorTask,priorDigest,reviewedSourceOptions);
        return submit(new JSONObject().put("objective","Evolve and independently compare a reviewed native communication predecessor").put("request",request),true);
    }
    String submitRetainedCorpus(String project,String language,java.util.List<String> fit,java.util.List<String> selection)throws Exception{
        JSONObject request=ControlCorpusAcquisition.request(cognition,project,language,fit,selection);
        return submit(new JSONObject().put("objective","Learn from owner-admitted original language corpora").put("request",request),true);
    }
    String submitRetainedReadings(String project,java.util.List<String> fit)throws Exception{
        JSONObject request=ControlCorpusAcquisition.readingRequest(cognition,project,fit);
        return submit(new JSONObject().put("objective","Acquire Japanese lexeme reading candidates from original owner-admitted fit evidence").put("request",request),true);
    }
    // Selection persists only the exact owner-chosen work/digest identity, not
    // raw text, a voice installation or permission to play automatically.
    record ReadingPin(String taskId,String revision){}
    private static final String READING_PREFS="native_reading_candidate";
    static ReadingPin selectedReadingPin(Context context){
        try{
            var prefs=context.getSharedPreferences(READING_PREFS,Context.MODE_PRIVATE);
            String id=prefs.getString("task",""),revision=prefs.getString("revision","");
            return !id.isBlank()&&id.length()<=200&&revision.matches("[a-f0-9]{64}")?new ReadingPin(id,revision):null;
        }catch(RuntimeException invalid){return null;}
    }
    private JSONObject requireReadingCandidate(ReadingPin pin)throws Exception{
        if(pin==null||!tasks.readingCandidateCurrent(pin.taskId(),pin.revision()))throw new SecurityException("reading_candidate_unavailable");
        JSONObject request=tasks.readingCandidateRequest(pin.taskId(),pin.revision());
        ControlCorpusAcquisition.validateCurrent(cognition,request);
        if(!tasks.readingCandidateCurrent(pin.taskId(),pin.revision()))throw new SecurityException("reading_candidate_revoked");
        return request;
    }
    ReadingPin selectReadbackReadingCandidate(String id,String revision)throws Exception{
        ReadingPin pin=new ReadingPin(id,revision);requireReadingCandidate(pin);
        if(!app.getSharedPreferences(READING_PREFS,Context.MODE_PRIVATE).edit().putString("task",id).putString("revision",revision).commit())
            throw new java.io.IOException("reading_candidate_selection_not_saved");
        return pin;
    }
    void clearReadbackReadingCandidate(ReadingPin expected)throws Exception{
        if(!expected.equals(selectedReadingPin(app)))throw new SecurityException("reading_candidate_selection_changed");
        if(!app.getSharedPreferences(READING_PREFS,Context.MODE_PRIVATE).edit().remove("task").remove("revision").commit())
            throw new java.io.IOException("reading_candidate_selection_not_saved");
    }
    final class ReadingLease{
        private final ReadingPin pin;
        private final JSONObject request;
        private ReadingLease(ReadingPin pin,JSONObject request){this.pin=pin;this.request=request;}
        void validate()throws Exception{
            if(!pin.equals(selectedReadingPin(app))||!tasks.readingCandidateCurrent(pin.taskId(),pin.revision()))
                throw new SecurityException("reading_candidate_revoked");
            ControlCorpusAcquisition.validateCurrent(cognition,request);
        }
        JSONObject project(String text)throws Exception{
            validate();
            JSONObject candidate=tasks.readingCandidateModel(pin.taskId(),pin.revision());
            JSONObject result=NativeControlKernel.call(new JSONObject().put("operation","cognition.language.project_readings")
                .put("text",text).put("readingModel",candidate));
            JSONObject projected=result.getJSONObject("readingCandidate");
            if(!"projected_unaccepted".equals(result.opt("state"))||!Boolean.FALSE.equals(result.opt("activationAuthorized"))
                ||!pin.revision().equals(projected.opt("parentRevision"))||!Boolean.FALSE.equals(projected.opt("activationAuthorized")))
                throw new SecurityException("reading_projection_binding_changed");
            validate();return projected;
        }
    }
    ReadingLease readingLease(ReadingPin pin)throws Exception{
        if(pin==null||!pin.equals(selectedReadingPin(app)))throw new SecurityException("reading_candidate_selection_changed");
        JSONObject request=requireReadingCandidate(pin);
        ReadingLease lease=new ReadingLease(pin,request);lease.validate();return lease;
    }
    String submitRetainedRepository(String project,String repositoryId,String revision,java.util.List<ControlRepositoryAcquisition.Selection> sources)throws Exception{
        JSONObject request=ControlRepositoryAcquisition.request(cognition,project,repositoryId,revision,sources);
        return submit(new JSONObject().put("objective","Index repository "+repositoryId+" at "+revision).put("request",request),false,true);
    }
    JSONArray reviewedWorkChoices(String project,String conversation)throws Exception{
        JSONArray result=new JSONArray(),rows=tasks.snapshot().optJSONArray("tasks");
        for(int i=0;rows!=null&&i<rows.length();i++){
            JSONObject row=rows.optJSONObject(i),choice=ControlWorkEvidence.selection(row,project,conversation);
            if(choice!=null&&tasks.reviewedResultCurrent(choice.getString("taskId"),choice.getString("resultDigest"),project,conversation))result.put(choice);
        }
        return result;
    }
    /** One exact settled result, tied to the original shared conversation.
     * This is selection evidence only, not authority to execute or publish. */
    record SharedWorkAttachment(WorkConversationScope scope,AssistantProjectSelection.WorkRef ref){}
    SharedWorkAttachment reviewedSharedWorkResult(String taskId,String digest)throws Exception{
        if(!ControlTaskIdentity.valid(taskId)||!NexusLibraryProtocol.sha(digest))throw new SecurityException("work_chat_result_identity");
        WorkConversationScope scope=workConversationScope(taskId);
        JSONObject choice=ControlWorkEvidence.selection(tasks.task(taskId),scope.project(),scope.conversation());
        if(choice==null||!taskId.equals(choice.opt("taskId"))||!digest.equals(choice.opt("resultDigest"))||
            !tasks.reviewedResultCurrent(taskId,digest,scope.project(),scope.conversation())||!scope.equals(workConversationScope(taskId)))
            throw new SecurityException("work_chat_result_changed");
        return new SharedWorkAttachment(scope,new AssistantProjectSelection.WorkRef(taskId,choice.getString("name"),digest));
    }
    record AutomaticWorkSource(String name,ControlWorkEvidence.Admission admission,JSONArray retainedExperienceIds){
        AutomaticWorkSource(String name,ControlWorkEvidence.Admission admission){this(name,admission,new JSONArray());}
    }
    record OrdinaryComparisonSource(JSONObject archive,String historicalWorkRoot){}
    record AutomaticWorkRecall(java.util.List<AutomaticWorkSource> sources,java.util.List<ControlWorkEvidence.StatusAdmission> statuses,java.util.List<OrdinaryComparisonSource> ordinaryComparisons,boolean partial){
        AutomaticWorkRecall(java.util.List<AutomaticWorkSource> sources,boolean partial){this(sources,java.util.List.of(),java.util.List.of(),partial);}
    }
    record ContextRepresentationRecall(java.util.List<JSONObject> archives,boolean partial){}
    /** A representation archive is pure retained competence, not a document
     * retrieval or Work-status query. Explicit current source selections may
     * reuse it without introducing unrelated historical source bodies. */
    ContextRepresentationRecall contextRepresentationRecall(String project,String conversation,String objective,java.util.function.BooleanSupplier cancelled)throws Exception{
        if(!ControlAssistantPreferences.reuseHistory(app)||BrowserResearchText.PROJECT.equals(project))return new ContextRepresentationRecall(java.util.List.of(),false);
        java.util.ArrayList<JSONObject> rows=new java.util.ArrayList<>();java.util.HashSet<String> seen=new java.util.HashSet<>();long cap=ProjectSourceText.availableHeap()/128L,used=0,lastGeneration=-1;JSONObject cursor=null;String lastCursor="";long deadline=android.os.SystemClock.elapsedRealtime()+Math.max(100L,cap/1024L);boolean complete=false;
        while(used<cap&&android.os.SystemClock.elapsedRealtime()<deadline){if(cancelled.getAsBoolean())throw new InterruptedException("context representation recall cancelled");JSONObject page=ControlAssistantMemory.contextRepresentationArchivePage(app,project,conversation,objective,null,cursor,cap-used,cancelled);JSONArray candidates=page.getJSONArray("records");for(int i=0;i<candidates.length();i++){JSONObject archive=candidates.getJSONObject(i);if(!seen.add(archive.getString("recordId")))continue;long n=archive.toString().getBytes(java.nio.charset.StandardCharsets.UTF_8).length;if(n>cap-used)continue;rows.add(archive);used+=n;}
            complete=page.getBoolean("complete");if(complete)break;JSONObject next=page.optJSONObject("nextCursor");long generation=page.optLong("indexGeneration",-1);String nextPin=next==null?"":next.toString();if(generation==lastGeneration&&lastCursor.equals(nextPin))break;lastGeneration=generation;lastCursor=nextPin;cursor=next;
        }
        return ControlAssistantPreferences.reuseHistory(app)?new ContextRepresentationRecall(java.util.List.copyOf(rows),!complete):new ContextRepresentationRecall(java.util.List.of(),false);
    }
    /** The historical immutable Work must independently carry the exact
     * original successful executable case. The archived replay comparison
     * remains a separate ordinary observation, not a Work result. */
    private static boolean ordinaryHistoricalQualification(JSONObject archive,ControlWorkEvidence.Admission admission)throws Exception{
        JSONObject w=archive.getJSONObject("witness"),e=w.getJSONObject("originalEvidenceReceipt"),b=e.getJSONObject("actualOrdinaryArchiveReopeningIndex").getJSONObject("body"),pin=archive.getJSONObject("historicalWorkLeasePin");
        if(!admission.lease().current()||!pin.getString("taskId").equals(admission.lease().id())||!pin.getString("resultDigest").equals(admission.lease().digest())||
            !b.optString("actualHistoricalWorkSourceRoot").equals(admission.evidence().opt("sourceRoot")))return false;
        JSONObject attachment=new JSONObject(admission.evidence().getString("text"));JSONArray primary=attachment.optJSONArray("actualRetainedQualifiedExperienceWitnesses");boolean primaryExact=false;
        for(int i=0;primary!=null&&i<primary.length();i++){JSONObject p=primary.getJSONObject(i);if(e.optString("actualRetainedPrimaryQualificationWitnessDigest").equals(p.opt("witnessDigest"))&&b.optString("actualRetainedPrimaryQualificationExperienceId").equals(p.opt("experienceId"))&&w.optString("artifactIdentity").equals(p.opt("artifactIdentity"))&&"independent-native-success".equals(p.opt("epistemicState")))primaryExact=true;}
        if(!primaryExact)return false;JSONArray outcomes=attachment.optJSONArray("actualNativeIndependentOutcomes");
        for(int i=0;outcomes!=null&&i<outcomes.length();i++){JSONObject output=outcomes.getJSONObject(i),body=output.getJSONObject("body"),study=body.optJSONObject("actualIndependentExecutableCaseStudy");
            if(study==null||!b.optString("actualRetainedNativeOutcomeDigest").equals(output.opt("digest"))||!w.optString("artifactIdentity").equals(body.opt("mechanismArtifactDigest"))||
                !b.optString("actualExactNativeProgramDigest").equals(body.opt("nativeProgramDigest"))||!Boolean.TRUE.equals(body.opt("independentActualBehaviorPassed"))||
                !b.optString("actualRetainedOriginalIndependentCaseStudyDigest").equals(study.opt("digest")))continue;
            JSONArray cases=study.getJSONObject("body").optJSONArray("actualIndependentExecutableCaseComparisons");
            for(int j=0;cases!=null&&j<cases.length();j++){JSONObject row=cases.getJSONObject(j),scope=row.optJSONObject("actualExactIndependentExecutableCase"),profile=row.optJSONObject("actualRelationalApplicationProfile");
                if(scope!=null&&profile!=null&&b.optString("actualRetainedOriginalExecutableCasePin").equals(scope.opt("digest"))&&b.optString("actualExactNativeProgramDigest").equals(row.opt("actualEvaluatedProgramDigest"))&&
                    Boolean.TRUE.equals(row.opt("actualCompleteOutcomeMatched"))&&Boolean.TRUE.equals(row.opt("semanticBehaviorComparisonEstablished"))&&ControlCognitiveTasks.requestSha256(profile).equals(ControlCognitiveTasks.requestSha256(e.getJSONObject("actualRelationalApplicationProfile"))))return true;}
        }
        return false;
    }
    /** Acquired meaning refines relevance and excludes known non-query
     * speech acts. Unfamiliar wording may still locate inert references
     * by lexical evidence for the native contextual reasoner to examine.
     * This never authorizes continuation, execution or new learning. */
    boolean admitsReadOnlyConnectionReference(String project,String conversation,String original,String language,
                                                JSONObject liveContext,boolean useSavedContext,java.util.function.BooleanSupplier cancelled)throws Exception{
        if(!new AssistantMemorySearch(original).matchesMetadata(ControlConnectionEvidence.METADATA))return false;
        JSONObject context=retrievalContext(project,conversation,liveContext,useSavedContext);
        return !projectRetrievalInterpretation(project,conversation,original,language,context,cancelled).nonQuery();
    }
    AutomaticWorkRecall automaticWorkRecall(String project,String conversation,String original,String language,
                                           java.util.function.BooleanSupplier cancelled)throws Exception{
        return automaticWorkRecall(project,conversation,original,language,null,true,cancelled);
    }
    AutomaticWorkRecall automaticWorkRecall(String project,String conversation,String original,String language,
                                           JSONObject liveContext,boolean useSavedContext,java.util.function.BooleanSupplier cancelled)throws Exception{
        boolean settled=tasks.hasAutomaticWork(project,conversation,cancelled),pending=tasks.hasWorkStatus(project,conversation,cancelled);
        JSONObject context=retrievalContext(project,conversation,liveContext,useSavedContext);
        RetrievalInterpretation interpretation=projectRetrievalInterpretation(project,conversation,original,language,context,cancelled);
        String query=original+" "+interpretation.hint();
        // Share the actual current memory reservation between both exact
        // retrieval categories. Further ranked pages can contribute after
        // older valid evidence or current index backfill becomes reachable.
        JSONObject retained=context==null?null:context.optJSONObject("discourse");
        JSONObject typed=retained==null&&interpretation.typedRoles()==null?null:new JSONObject();
        if(retained!=null){typed.put("actualRetainedDiscourse",retained);for(String key:new String[]{"actualExperienceArtifactContentPins","actualExactExperienceCohortOnly","actualExperienceFamilyDigests","actualExperienceExecutableIndexesOnly"})if(retained.has(key))typed.put(key,retained.get(key));}
        if(interpretation.typedRoles()!=null)typed.put("actualCurrentVerifiedRetrievalProjection",interpretation.typedRoles());
        JSONObject recall=ControlAssistantMemory.continualExperienceRecall(app,project,conversation,query,java.util.Set.of(),typed,ProjectSourceText.availableHeap()/64L,cancelled);
        JSONArray recalled=recall.getJSONArray("workRecords"),ordinaryRows=recall.getJSONArray("ordinaryRecords");boolean partial=!Boolean.TRUE.equals(recall.opt("complete"));
        // Prior qualified competence may inform a new goal as a conditional
        // read-only reference, while generic Work/status retrieval remains
        // restricted to existing query intents.
        if(interpretation.nonQuery()){settled=false;pending=false;}
        if(!settled&&!pending&&recalled.length()==0&&ordinaryRows.length()==0)return new AutomaticWorkRecall(java.util.List.of(),partial);
        JSONArray choices=settled?tasks.automaticWorkChoices(project,conversation,query,cancelled):new JSONArray();
        java.util.ArrayList<AutomaticWorkSource> selected=new java.util.ArrayList<>();
        for(int i=0;i<choices.length();i++){
            if(cancelled.getAsBoolean())throw new InterruptedException("work_retrieval_cancelled");
            JSONObject choice=choices.getJSONObject(i);
            try{
                ControlWorkEvidence.Admission admission=reviewedAutomaticWork(project,conversation,choice.getString("taskId"),choice.getString("resultDigest"));
                selected.add(new AutomaticWorkSource(choice.getString("name"),admission));
            }catch(SecurityException|IllegalArgumentException unavailable){partial=true;}
        }
        // The general automatic Work selector excludes original goal
        // studies. Reopen only an individually retained independently
        // qualified witness with exact original Work lease, not that Work's
        // historical inputs or execution proposal.
        java.util.LinkedHashMap<String,JSONArray> groups=new java.util.LinkedHashMap<>();
        for(int i=0;i<recalled.length();i++){JSONObject v=recalled.getJSONObject(i);String task=v.getJSONObject("originalWorkPin").getString("taskId");groups.computeIfAbsent(task,k->new JSONArray()).put(v.getString("recordId"));}
        java.util.ArrayList<JSONObject> eligibleOrdinary=new java.util.ArrayList<>();
        for(int i=0;i<ordinaryRows.length();i++){if(cancelled.getAsBoolean())throw new InterruptedException("ordinary_comparison_retrieval_cancelled");
            JSONObject archive=ordinaryRows.getJSONObject(i);try{
                if(!ControlReviewedEvidence.ordinaryComparisonSourcesCurrent(app,project,archive)){partial=true;continue;}
                JSONObject historic=archive.getJSONObject("historicalWorkLeasePin");String task=historic.getString("taskId"),record=archive.getString("historicalWorkQualificationRecordId");
                if(!project.equals(historic.opt("project"))||!conversation.equals(historic.opt("conversation"))){partial=true;continue;}
                JSONArray ids=groups.computeIfAbsent(task,k->new JSONArray());boolean existing=false;for(int j=0;j<ids.length();j++)existing|=record.equals(ids.getString(j));if(!existing)ids.put(record);eligibleOrdinary.add(archive);
            }catch(InterruptedException stopped){throw stopped;}catch(Exception unavailable){partial=true;}
        }
        for(var entry:groups.entrySet()){
            if(cancelled.getAsBoolean())throw new InterruptedException("continual_experience_retrieval_cancelled");
            try{ControlWorkEvidence.Admission a=reviewedRetainedExperience(project,conversation,entry.getValue());if(a!=null){selected.removeIf(x->x.admission().lease().id().equals(a.lease().id()));selected.add(new AutomaticWorkSource("Retained original source qualification",a,entry.getValue()));}else partial=true;}
            catch(SecurityException|IllegalStateException unavailable){partial=true;}
        }
        java.util.ArrayList<ControlWorkEvidence.StatusAdmission> statuses=new java.util.ArrayList<>();
        JSONArray state=pending?tasks.workStatusChoices(project,conversation,query,cancelled):new JSONArray();
        for(int i=0;i<state.length();i++){
            if(cancelled.getAsBoolean())throw new InterruptedException("work_status_cancelled");
            try{statuses.add(ControlWorkEvidence.observedStatus(tasks,state.getJSONObject(i)));}
            catch(SecurityException changed){partial=true;}
        }
        java.util.ArrayList<OrdinaryComparisonSource> ordinary=new java.util.ArrayList<>();for(JSONObject archive:eligibleOrdinary){
            if(cancelled.getAsBoolean())throw new InterruptedException("ordinary_comparison_retrieval_cancelled");String task=archive.getJSONObject("historicalWorkLeasePin").getString("taskId");boolean admitted=false;
            for(AutomaticWorkSource candidate:selected)if(task.equals(candidate.admission().lease().id())){try{
                if(ordinaryHistoricalQualification(archive,candidate.admission())){ordinary.add(new OrdinaryComparisonSource(archive,candidate.admission().evidence().getString("sourceRoot")));admitted=true;break;}
            }catch(InterruptedException stopped){throw stopped;}catch(Exception unavailable){/* This ordinary comparison is unavailable; never substitute a Work claim. */}}
            if(!admitted)partial=true;
        }
        return new AutomaticWorkRecall(java.util.List.copyOf(selected),java.util.List.copyOf(statuses),java.util.List.copyOf(ordinary),partial);
    }
    private static java.util.TreeSet<String> exactDocumentStrings(JSONArray rows)throws Exception{
        java.util.TreeSet<String> values=new java.util.TreeSet<>();if(rows!=null)for(int i=0;i<rows.length();i++)values.add(rows.getString(i));return values;
    }
    /** The Work's original fit/mapping and independent outcome source
     * partition is the authority for a document-derived native candidate.
     * Validate the compact retained identities against that exact selected
     * original study, not any current document with a similar role name. */
    private static boolean attributedMechanismSourceProofMatches(JSONObject evidence,JSONObject study,JSONObject mechanism,JSONObject report)throws Exception{
        if(!evidence.has("actualAttributedSourceConceptCanBeNativeCandidate"))return true; // legacy ordinary dialogue witness
        if(!Boolean.TRUE.equals(evidence.opt("actualAttributedSourceConceptCanBeNativeCandidate"))||!Boolean.FALSE.equals(evidence.opt("priorOwnedProgramIndependentlyQualified")))return false;
        JSONObject body=study.getJSONObject("body");JSONArray rows=evidence.optJSONArray("actualOriginalSourceIdentities");
        if(rows==null)return false;
        java.util.TreeSet<String> original=new java.util.TreeSet<>(),fitContent=new java.util.TreeSet<>(),heldContent=new java.util.TreeSet<>();
        java.util.TreeSet<String> fitInputs=exactDocumentStrings(mechanism.optJSONArray("actualPriorFitInputRelationPins")),heldInputs=new java.util.TreeSet<>();
        java.util.TreeSet<String> fitRoots=exactDocumentStrings(body.optJSONArray("originalFitSourceRoots")),
            mappingRoots=exactDocumentStrings(body.optJSONArray("originalDestinationRoleSourceRoots")),heldRoots=exactDocumentStrings(body.optJSONArray("originalHeldOutcomeSourceRoots"));
        JSONArray originalFit=mechanism.getJSONArray("actualFitStructuralWitnesses");
        for(int i=0;i<originalFit.length();i++){JSONObject r=originalFit.getJSONObject(i);String root=r.getString("sourceRoot");if(!fitRoots.contains(root))return false;
            original.add(root);fitContent.add(r.getString("sourceSha256"));fitContent.add(r.getString("receiptSha256"));}
        JSONArray mapping=report.getJSONArray("actualInputOnlyRoleCorrespondenceSourceRecords"),held=report.getJSONArray("actualIndependentDestinationAssessmentSourceRecords");
        for(int partition=0;partition<2;partition++){boolean independent=partition==1;JSONArray contexts=independent?held:mapping;
            java.util.TreeSet<String> content=independent?heldContent:fitContent,inputs=independent?heldInputs:fitInputs;
            for(int i=0;i<contexts.length();i++){JSONObject r=contexts.getJSONObject(i);String root=r.getString("sourceId");
                if(!(independent?heldRoots:mappingRoots).contains(root))return false;original.add(root);content.add(r.getString("sourceSha256"));content.addAll(exactDocumentStrings(r.optJSONArray("originalIndependentWitnessSha256s")));inputs.add(r.getString("actualInputDigest"));}
        }
        if(!original.equals(exactDocumentStrings(evidence.optJSONArray("originalSourceDependencies")))||rows.length()!=original.size())return false;
        JSONArray scopes=body.getJSONArray("actualIndependentOriginalSourceScopePins");java.util.TreeMap<String,JSONObject> byRoot=new java.util.TreeMap<>();
        for(int i=0;i<scopes.length();i++){JSONObject r=scopes.getJSONObject(i);String root=r.getString("sourceRoot");if(byRoot.put(root,r)!=null)return false;if(original.contains(root)&&!heldRoots.contains(root))fitContent.addAll(exactDocumentStrings(r.optJSONArray("originalIndependentWitnessSha256s")));}
        if(!fitContent.equals(exactDocumentStrings(evidence.optJSONArray("constructionContentPins")))||!heldContent.equals(exactDocumentStrings(evidence.optJSONArray("independentHeldContentPins")))||
            !fitInputs.equals(exactDocumentStrings(evidence.optJSONArray("originalFitInputRelationPins")))||!heldInputs.equals(exactDocumentStrings(evidence.optJSONArray("originalIndependentHeldInputRelationPins")))||
            !java.util.Collections.disjoint(fitContent,heldContent)||!java.util.Collections.disjoint(fitInputs,heldInputs))return false;
        java.util.TreeSet<String> seen=new java.util.TreeSet<>();
        for(int i=0;i<rows.length();i++){JSONObject r=rows.getJSONObject(i);String root=r.getString("sourceRoot");JSONObject source=byRoot.get(root);
            if(source==null||!original.contains(root)||!seen.add(root))return false;boolean independent=heldRoots.contains(root);
            String pin=source.getString("sourceSha256"),scope=source.getString("receiptSha256");java.util.TreeSet<String> upstream=exactDocumentStrings(source.optJSONArray("originalIndependentWitnessSha256s"));
            JSONArray contexts=independent?held:mapping;for(int j=0;j<contexts.length();j++){JSONObject context=contexts.getJSONObject(j);if(!root.equals(context.opt("sourceId")))continue;
                if(!pin.equals(context.opt("sourceSha256"))||!scope.equals(context.opt("sourceScopeDigest")))return false;upstream.addAll(exactDocumentStrings(context.optJSONArray("originalIndependentWitnessSha256s")));}
            java.util.TreeSet<String> content=independent?heldContent:fitContent;
            if(!pin.equals(r.opt("sourceSha256"))||!scope.equals(r.opt("sourceScopeDigest"))||!(independent?"held":"fit").equals(r.opt("partition"))||
                !upstream.equals(exactDocumentStrings(r.optJSONArray("originalIndependentWitnessSha256s")))||!content.contains(pin)||!content.contains(scope)||!content.containsAll(upstream))return false;}
        return seen.equals(original);
    }
    ControlWorkEvidence.Admission reviewedRetainedExperience(String project,String conversation,JSONArray ids)throws Exception{
        if(!ControlAssistantPreferences.reuseHistory(app)||ids.length()==0)throw new SecurityException("retained_experience_history_scope");
        long memory=ProjectSourceText.availableHeap()/32L,used=ids.toString().getBytes(StandardCharsets.UTF_8).length;
        if(used>memory)throw new IllegalStateException("retained_experience_physical_memory_deferred");
        JSONArray witnesses=new JSONArray();JSONObject work=null;java.util.HashSet<String> seen=new java.util.HashSet<>();
        for(int i=0;i<ids.length();i++){String id=ids.getString(i);if(!seen.add(id))throw new SecurityException("duplicate_retained_experience");JSONObject retained=ControlAssistantMemory.currentContinualExperience(app,project,conversation,id);
            if(retained==null)throw new SecurityException("retained_experience_revoked");JSONObject pin=retained.getJSONObject("originalWorkPin");
            if(work!=null&&!ControlCognitiveTasks.requestSha256(work).equals(ControlCognitiveTasks.requestSha256(pin)))throw new SecurityException("retained_experience_work_scope");
            JSONObject witness=retained.getJSONObject("witness");long n=witness.toString().getBytes(StandardCharsets.UTF_8).length;
            if(n>memory-used)throw new IllegalStateException("retained_experience_physical_memory_deferred");used+=n;work=pin;witnesses.put(witness);}
        ControlWorkEvidence.Admission original=ControlWorkEvidence.open(tasks,cognition,project,conversation,work.getString("taskId"),work.getString("resultDigest"));
        if(!original.lease().current()||!work.getString("sourceRoot").equals(original.evidence().opt("sourceRoot")))throw new SecurityException("retained_experience_original_work_revoked");
        // Revalidate exact original source/pointer identities; this only
        // reopens the existing receipt and never executes its old study.
        JSONObject current=ControlGoalWorkflowSynthesis.reviewedContinualExperienceAttachment(app,tasks,cognition,nativeCognition,original.lease(),this::cognitiveQuantum);
        JSONObject principle=null,documentResearch=null;java.util.LinkedHashMap<String,JSONObject> selectedNativeOutcomes=new java.util.LinkedHashMap<>();JSONArray selectedNativeOutcomeArtifacts=new JSONArray();java.util.HashSet<String> selectedNativeArtifactKeys=new java.util.HashSet<>();
        for(int i=0;i<witnesses.length();i++){JSONObject w=witnesses.getJSONObject(i),e=w.getJSONObject("originalEvidenceReceipt");
            if("native-qualified-observed-principle".equals(w.opt("kind"))){
                if(principle==null)principle=ControlGoalLearningCycleWork.reviewedPrincipleAttachment(app,tasks,cognition,nativeCognition,original.lease(),this::cognitiveQuantum);
                if(principle==null||!principle.getString("originalStudyDigest").equals(e.opt("actualOriginalPrincipleStudyDigest")))throw new SecurityException("retained_observed_principle_original_study_changed");
            }else if("native-qualified-document-explanation".equals(w.opt("kind"))||"native-attributed-explanation-mechanism".equals(w.opt("kind"))){
                if(documentResearch==null)documentResearch=ControlGoalWorkflowSynthesis.reviewedPublicResearchAttachment(tasks,original.lease());
                JSONObject study=documentResearch==null?null:documentResearch.getJSONObject("actualOriginalResearchStudy").getJSONObject("researchResult").optJSONObject("actualGeneralizedDocumentExplanationStudy");
                if(study==null&&current!=null){JSONArray local=current.optJSONArray("actualIndependentDocumentExplanationStudies");if(local!=null)for(int j=0;j<local.length();j++){JSONObject candidate=local.getJSONObject(j).optJSONObject("documentExplanationStudy");if(candidate!=null&&candidate.optString("digest").equals(e.opt("originalDocumentExplanationStudyDigest"))){study=candidate;break;}}}
                if(study==null||!study.optString("digest").equals(e.opt("originalDocumentExplanationStudyDigest")))throw new SecurityException("retained_document_explanation_original_study_changed");
                boolean exact=false;
                if("native-attributed-explanation-mechanism".equals(w.opt("kind"))){
                    JSONArray mechanisms=study.getJSONObject("body").optJSONArray("actualInducedDestinationExplanationMechanisms");
                    if(mechanisms!=null)for(int j=0;j<mechanisms.length();j++){JSONObject mechanism=mechanisms.getJSONObject(j);if(!mechanism.optString("abstractExplanationGraphIdentity").equals(e.opt("actualAbstractExplanationGraphIdentity")))continue;JSONArray reports=mechanism.optJSONArray("actualNewDestinationRoleMapAssessments");if(reports==null)continue;for(int k=0;k<reports.length();k++){JSONArray assessments=reports.getJSONObject(k).getJSONArray("actualIndependentMappingAssessments");for(int l=0;l<assessments.length();l++){JSONObject a=assessments.getJSONObject(l);if(e.optString("actualInducedMappingDigest").equals(a.opt("mappingDigest"))&&(!e.has("actualFreshContextualRoleBindingDigest")||e.optString("actualFreshContextualRoleBindingDigest").equals(a.optString("actualFreshContextualRoleBindingDigest")))&&(!e.has("actualFreshFieldRoleBindingDigest")||e.optString("actualFreshFieldRoleBindingDigest").equals(a.optString("actualFreshFieldRoleBindingDigest")))&&a.optLong("actualSupportedConditionalConsequenceCount")==e.optLong("actualSupportingConditionalCount")&&a.optLong("actualExplicitCounterexampleCount")==e.optLong("actualContraryConditionalCount")&&ControlCognitiveTasks.requestSha256(a.getJSONObject("conditionalCandidateRule")).equals(ControlCognitiveTasks.requestSha256(e.getJSONObject("conditionalCandidateRule")))&&attributedMechanismSourceProofMatches(e,study,mechanism,reports.getJSONObject(k)))exact=true;}}}
                }else{JSONArray assessments=study.getJSONObject("body").getJSONArray("actualIndependentConditionalAssessments");
                    for(int j=0;j<assessments.length();j++){JSONObject a=assessments.getJSONObject(j);if(w.optString("artifactIdentity").equals(a.optString("abstractExplanationGraphIdentity",a.optString("abstractExplanationGraphDigest")))&&a.optLong("actualSupportedConditionalConsequenceCount")==e.optLong("actualSupportingConditionalCount")&&a.optLong("actualExplicitCounterexampleCount")==e.optLong("actualContraryConditionalCount")&&ControlCognitiveTasks.requestSha256(a.getJSONObject("abstractExplanationGraph")).equals(ControlCognitiveTasks.requestSha256(e.getJSONObject("abstractExplanationGraph"))))exact=true;}}
                if(!exact)throw new SecurityException("retained_document_explanation_actual_comparison_changed");
             }else if("native-acquired-relational-concept-bridge".equals(w.opt("kind"))){
                JSONArray bridges=current==null?null:current.optJSONArray("actualAcquiredRelationalConceptBridges");boolean exact=false;
                if(bridges!=null)for(int j=0;j<bridges.length();j++){JSONObject bridge=bridges.getJSONObject(j),expected=new JSONObject(e.toString());
                    if(!bridge.optString("digest").equals(expected.opt("actualOriginalAcquiredConceptBridgeDigest")))continue;
                    expected.remove("actualOriginalAcquiredConceptBridgeDigest");expected.remove("actualComparisonDigest");
                    if(ControlCognitiveTasks.requestSha256(expected).equals(ControlCognitiveTasks.requestSha256(bridge.getJSONObject("body"))))exact=true;}
                if(!exact)throw new SecurityException("retained_source_acquired_relation_original_computation_changed");
            }else if("native-executable-outcome".equals(w.opt("kind"))){
                // Reopen the exact completed Work outcome which produced
                // this concrete executable assessment or compact current
                // case witness. Competing incumbents are not new skills.
                JSONArray outcomes=current==null?null:current.optJSONArray("actualNativeIndependentOutcomes");boolean exact=false;JSONObject selectedOutcome=null;
                if(outcomes!=null)for(int j=0;j<outcomes.length();j++){JSONObject outcome=outcomes.getJSONObject(j),b=outcome.optJSONObject("body");
                    if(b==null||!outcome.optString("digest").equals(e.opt("nativeOutcomeDigest")))continue;
                    JSONArray compact=e.optJSONArray("actualCompactIndependentExecutableCaseComparisons");JSONObject origin=e.optJSONObject("actualOriginalComparedIncumbent");
                    if(compact==null&&origin==null){boolean passed="independent-native-success".equals(w.opt("epistemicState")),failed="independent-native-counterexample".equals(w.opt("epistemicState"));
                        if(w.optString("artifactIdentity").equals(b.opt("mechanismArtifactDigest"))&&e.optString("actualAssessmentDigest").equals(b.opt("actualNativeAssessmentDigest"))&&e.optString("actualFrozenAssessmentEvidenceDigest").equals(b.opt("actualFrozenAssessmentEvidenceDigest"))&&
                           (passed&&Boolean.TRUE.equals(b.opt("independentActualBehaviorPassed"))||failed&&Boolean.TRUE.equals(b.opt("independentActualBehaviorFailed")))){exact=true;selectedOutcome=outcome;}
                        continue;
                    }
                    JSONObject study=null;JSONArray fit=null,held=b.optJSONArray("originalIndependentSourcePins");
                    if(origin==null){if(!w.optString("artifactIdentity").equals(b.opt("mechanismArtifactDigest")))continue;study=b.optJSONObject("actualIndependentExecutableCaseStudy");fit=b.optJSONArray("originalConstructionSourcePins");}
                    else{JSONObject competition=b.optJSONObject("exactNativeIncumbentComparison");JSONArray comparisons=competition==null?null:competition.optJSONArray("actualSameFreshSourceCompetitorComparisons");
                        if(comparisons!=null)for(int k=0;k<comparisons.length();k++){JSONObject row=comparisons.getJSONObject(k);boolean sameContract=row.optBoolean("exactSameExternalRoleContract");
                            String artifact=sameContract?row.optString("retainedCapsuleDigest"):row.optString("actualComparedProgramDigest");
                            if(!artifact.equals(w.opt("artifactIdentity"))||!row.optString("retainedCapsuleDigest").equals(origin.opt("actualRetainedCapsuleDigest"))||sameContract!=origin.optBoolean("actualExactSameExternalRoleContract")||!row.optString("actualComparedProgramDigest").equals(origin.opt("actualComparedProgramDigest"))||!row.optString("actualIndependentResultDigest").equals(origin.opt("actualIndependentlyObservedSameFreshCaseOutcome")))continue;
                            study=row.optJSONObject("actualIndependentExecutableCaseStudy");fit=row.optJSONArray("actualIncumbentComparisonConstructionContentPins");break;}}
                    if(study==null||fit==null||held==null||!study.optString("digest").equals(e.opt("actualOriginalExecutableCaseStudyDigest")))continue;
                    if(!exactDocumentStrings(fit).equals(exactDocumentStrings(e.optJSONArray("constructionContentPins")))||!exactDocumentStrings(held).equals(exactDocumentStrings(e.optJSONArray("independentHeldContentPins"))))continue;
                    JSONObject body=study.getJSONObject("body");if(!body.optString("actualNativeAssessmentDigest").equals(e.opt("actualNativeAssessmentDigest"))||!body.optString("actualOriginalFrozenAssessmentEvidenceDigest").equals(e.opt("actualFrozenAssessmentEvidenceDigest"))||!body.optString("actualEvaluatedProgramDigest").equals(e.opt("actualEvaluatedProgramDigest")))continue;
                    JSONArray actual=body.getJSONArray("actualIndependentExecutableCaseComparisons");
                    if(compact==null){if(!"independently-compared-native-executable-study-index".equals(w.opt("epistemicState"))||!Boolean.TRUE.equals(e.opt("actualOriginalIndependentExecutableCaseStudyIndex"))||e.optLong("actualOriginalIndependentExecutableCaseCount",-1)!=body.optLong("actualIndependentCaseCount",-2))continue;exact=true;selectedOutcome=outcome;continue;}
                    if(compact.length()==0)continue;java.util.HashSet<String> pins=new java.util.HashSet<>();
                    for(int k=0;k<actual.length();k++)pins.add(ControlCognitiveTasks.requestSha256(actual.getJSONObject(k)));
                    boolean all=true;for(int k=0;k<compact.length();k++)if(!pins.contains(ControlCognitiveTasks.requestSha256(compact.getJSONObject(k)))){all=false;break;}if(all){exact=true;selectedOutcome=outcome;}
                }
                if(!exact||selectedOutcome==null)throw new SecurityException("retained_exact_native_executable_assessment_changed");
                String outcomeDigest=selectedOutcome.getString("digest"),artifact=w.getString("artifactIdentity");selectedNativeOutcomes.put(outcomeDigest,selectedOutcome);
                if(selectedNativeArtifactKeys.add(outcomeDigest+":"+artifact))selectedNativeOutcomeArtifacts.put(new JSONObject().put("outcomeDigest",outcomeDigest).put("artifactIdentity",artifact));
            }else if("native-abstract-production-carrier-outcome".equals(w.opt("kind"))){
                // Reopen the exact original *whole carrier* assessment and
                // selected abstract production. A failed carrier is negative
                // contextual evidence, never disqualification of the macro.
                JSONArray outcomes=current==null?null:current.optJSONArray("actualNativeIndependentOutcomes");JSONObject selectedOutcome=null;
                if(!Boolean.TRUE.equals(e.opt("actualCarrierAssociationEvidenceOnly"))||!Boolean.FALSE.equals(e.opt("standaloneMacroCausalAttributionEstablished")))throw new SecurityException("retained_abstract_carrier_attribution_scope");
                for(int j=0;outcomes!=null&&j<outcomes.length();j++){JSONObject outcome=outcomes.getJSONObject(j),b=outcome.optJSONObject("body");if(b==null||!outcome.optString("digest").equals(e.opt("nativeOutcomeDigest")))continue;
                    JSONObject macroStudy=b.optJSONObject("actualAbstractProductionOutcomeStudy"),mb=macroStudy==null?null:macroStudy.optJSONObject("body"),caseStudy=b.optJSONObject("actualIndependentExecutableCaseStudy"),cb=caseStudy==null?null:caseStudy.optJSONObject("body");
                    if(mb==null||cb==null||!"asterion.control.actual-source-abstract-production-carrier-outcome/1".equals(mb.opt("schema"))||!macroStudy.optString("digest").equals(e.opt("actualAbstractProductionOutcomeStudyDigest"))||
                        !caseStudy.optString("digest").equals(e.opt("actualOriginalExecutableCaseStudyDigest"))||!caseStudy.optString("digest").equals(mb.opt("actualCarrierIndependentCaseStudyDigest"))||
                        !b.optString("nativeProgramDigest").equals(e.opt("actualCarrierWholeProgramDigest"))||!b.optString("nativeProgramDigest").equals(mb.opt("actualCarrierProgramDigest"))||
                        !b.optString("actualNativeAssessmentDigest").equals(e.opt("actualNativeAssessmentDigest"))||!b.optString("actualNativeAssessmentDigest").equals(mb.opt("actualCarrierIndependentAssessmentDigest"))||
                        !b.optString("actualFrozenAssessmentEvidenceDigest").equals(e.opt("actualFrozenAssessmentEvidenceDigest"))||!b.optString("actualFrozenAssessmentEvidenceDigest").equals(mb.opt("actualCarrierIndependentEvidenceDigest"))||
                        !Boolean.FALSE.equals(mb.opt("standaloneMacroCausalAttributionEstablished"))||!Boolean.FALSE.equals(mb.opt("historicalValuesRetained"))||!Boolean.FALSE.equals(mb.opt("externalEffectsAuthorized"))||
                        !exactDocumentStrings(b.optJSONArray("originalConstructionSourcePins")).equals(exactDocumentStrings(e.optJSONArray("constructionContentPins")))||
                        !exactDocumentStrings(b.optJSONArray("originalIndependentSourcePins")).equals(exactDocumentStrings(e.optJSONArray("independentHeldContentPins")))||
                        !exactDocumentStrings(mb.optJSONArray("actualOriginalConstructionSourceContentPins")).equals(exactDocumentStrings(e.optJSONArray("constructionContentPins")))||
                        !exactDocumentStrings(mb.optJSONArray("actualOriginalIndependentHeldSourceContentPins")).equals(exactDocumentStrings(e.optJSONArray("independentHeldContentPins"))))continue;
                    JSONArray selected=mb.optJSONArray("actualSelectedProductionCarrierComparisons");boolean matched=false;
                    for(int k=0;selected!=null&&k<selected.length();k++){JSONObject receipt=selected.getJSONObject(k),r=receipt.optJSONObject("body");
                        if(r!=null&&receipt.optString("digest").equals(e.opt("actualSelectedAbstractProductionCarrierComparisonDigest"))&&w.optString("artifactIdentity").equals(r.opt("productionDigest"))&&
                           r.optString("actualCarrierProgramDigest").equals(e.opt("actualCarrierWholeProgramDigest"))&&r.optString("actualCarrierIndependentAssessmentDigest").equals(e.opt("actualNativeAssessmentDigest"))&&
                           r.optString("actualCarrierIndependentCaseStudyDigest").equals(e.opt("actualOriginalExecutableCaseStudyDigest"))&&Boolean.TRUE.equals(r.opt("actualSelectedCarrierUsedProduction"))&&
                           Boolean.FALSE.equals(r.opt("standaloneMacroCausalAttributionEstablished"))&&Boolean.FALSE.equals(r.opt("historicalValuesRetained"))&&Boolean.FALSE.equals(r.opt("externalEffectsAuthorized"))&&
                           java.util.Objects.equals(r.opt("actualWholeCarrierIndependentOutcomePassed"),e.opt("actualWholeCarrierIndependentOutcomePassed"))&&java.util.Objects.equals(cb.opt("actualFullOutcomePassed"),e.opt("actualWholeCarrierIndependentOutcomePassed"))&&
                           exactDocumentStrings(r.optJSONArray("actualOriginalMacroSourceContentPins")).equals(exactDocumentStrings(e.optJSONArray("actualOriginalMacroSourceContentPins")))&&
                           exactDocumentStrings(r.optJSONArray("actualOriginalMacroSourceRoots")).equals(exactDocumentStrings(e.optJSONArray("actualOriginalMacroSourceRoots")))){matched=true;break;}}
                    if(!matched||e.optLong("actualOriginalIndependentExecutableCaseCount",-1)!=cb.optLong("actualIndependentCaseCount",-2))continue;
                    JSONArray compact=e.optJSONArray("actualCompactIndependentExecutableCaseComparisons");if(compact==null){if(!"actual-independent-abstract-carrier-study-index".equals(w.opt("epistemicState")))continue;}
                    else{if(!"actual-independent-abstract-carrier-case-comparison".equals(w.opt("epistemicState"))||compact.length()==0)continue;JSONArray actual=cb.getJSONArray("actualIndependentExecutableCaseComparisons");java.util.HashSet<String> pins=new java.util.HashSet<>();for(int k=0;k<actual.length();k++)pins.add(ControlCognitiveTasks.requestSha256(actual.getJSONObject(k)));boolean all=true;for(int k=0;k<compact.length();k++)if(!pins.contains(ControlCognitiveTasks.requestSha256(compact.getJSONObject(k)))){all=false;break;}if(!all)continue;}
                    selectedOutcome=outcome;break;
                }
                if(selectedOutcome==null)throw new SecurityException("retained_exact_abstract_production_carrier_assessment_changed");
                String outcomeDigest=selectedOutcome.getString("digest"),artifact=w.getString("artifactIdentity");selectedNativeOutcomes.put(outcomeDigest,selectedOutcome);
                if(selectedNativeArtifactKeys.add(outcomeDigest+":"+artifact))selectedNativeOutcomeArtifacts.put(new JSONObject().put("outcomeDigest",outcomeDigest).put("artifactIdentity",artifact));
            }else if("native-inductive-rule-outcome".equals(w.opt("kind"))){
                if(current==null)throw new SecurityException("retained_relational_original_qualification_revoked");
                JSONArray studies=current.optJSONArray("actualIndependentRelationalMechanismStudies");boolean exact=false;
                if(studies!=null)for(int j=0;j<studies.length();j++){
                    JSONObject study=studies.getJSONObject(j),report=study.optJSONObject("nativeIndependentRelationalAssessment");
                    String state=w.optString("epistemicState");boolean shard="independently-observed-conditional-mechanism-comparison".equals(state);
                    if(report==null||(!shard&&!study.optString("originalRelationalSourceBasisDigest").equals(e.opt("actualOriginalRelationalSourceBasisDigest")))||
                        !report.optString("frozenCandidateSetSha256").equals(e.opt("frozenCandidateSetSha256")))continue;
                    JSONArray assessments=report.optJSONArray("independentAssessment");
                    if(assessments==null)continue;for(int k=0;k<assessments.length();k++){
                        JSONObject a=assessments.getJSONObject(k);if(!w.optString("artifactIdentity").equals(a.opt("ruleDigest")))continue;
                        if(shard){JSONArray compact=e.optJSONArray("actualCompactIndependentOutcomeComparisons"),actual=a.optJSONArray("actualIndependentOutcomeComparisons");
                            if(compact==null||compact.length()==0||actual==null)continue;boolean all=true;
                            for(int l=0;l<compact.length();l++){JSONObject wanted=compact.getJSONObject(l);boolean found=false;
                                for(int m=0;m<actual.length();m++){JSONObject observed=actual.getJSONObject(m);boolean same=true;
                                    for(String key:new String[]{"sourceSha256","exactOriginalInputRelationDigest","actualObservedOutcomePolarity","actualFrozenCandidatePrediction","actualPredictionMatched"})if(!java.util.Objects.equals(wanted.opt(key),observed.opt(key))){same=false;break;}
                                    JSONObject wantedCase=wanted.optJSONObject("actualExactIndependentRelationalCase"),actualCase=observed.optJSONObject("actualExactIndependentRelationalCase");
                                    if(wantedCase!=null&&(actualCase==null||!ControlCognitiveTasks.requestSha256(wantedCase).equals(ControlCognitiveTasks.requestSha256(actualCase))))same=false;
                                    if(same){found=true;break;}}
                                if(!found){all=false;break;}}
                            if(all)exact=true;continue;
                        }
                        if(!"independently-qualified-conditional-relation-mechanism".equals(state)&&!"independently-observed-conditional-mechanism-counterexample".equals(state))continue;
                        if(!ControlCognitiveTasks.requestSha256(a.getJSONObject("actualFrozenCandidateRule")).equals(ControlCognitiveTasks.requestSha256(e.getJSONObject("conditionalCandidateRule"))))continue;
                        if("independently-qualified-conditional-relation-mechanism".equals(state)&&!Boolean.TRUE.equals(a.opt("allIndependentlyObservedHeldOutcomesMatched")))continue;
                        if("independently-observed-conditional-mechanism-counterexample".equals(state)&&!Boolean.FALSE.equals(a.opt("allIndependentlyObservedHeldOutcomesMatched")))continue;
                        if(e.has("actualIndependentlyQualifiedOwnedProgramDigest")){
                            if(!Boolean.TRUE.equals(a.opt("actualOwnedProgramIndependentlyQualified"))||a.optJSONObject("actualIndependentlyQualifiedOwnedProgram")==null)continue;
                            JSONArray comparisons=a.optJSONArray("actualIndependentOutcomeComparisons"),pins=e.optJSONArray("actualOwnedProgramIndependentComparisonDigests");
                            if(comparisons==null||pins==null||comparisons.length()!=e.optLong("actualOwnedProgramIndependentComparisonCount")||pins.length()!=comparisons.length())continue;
                            boolean all=true;for(int l=0;l<comparisons.length();l++){JSONObject row=comparisons.getJSONObject(l),nativeResult=row.optJSONObject("actualOwnedNativeExecution");
                                if(nativeResult==null||!e.optString("actualIndependentlyQualifiedOwnedProgramDigest").equals(nativeResult.opt("actualOwnedProgramDigest"))||
                                    !Boolean.TRUE.equals(nativeResult.opt("actualNativeAgreesWithInterpreter"))||!Boolean.TRUE.equals(nativeResult.opt("actualNativeMatchesOriginalOutcome"))||
                                    !pins.getString(l).equals(row.has("actualOriginalNativeComparisonDigest")?row.getString("actualOriginalNativeComparisonDigest"):ControlCognitiveTasks.requestSha256(row))){all=false;break;}}
                            if(!all)continue;
                        }
                        exact=true;
                    }
                }
                if(!exact)throw new SecurityException("retained_relational_exact_candidate_or_comparison_changed");
            }else if(current==null)throw new SecurityException("retained_experience_original_qualification_revoked");
        }
        JSONObject row=new JSONObject(original.evidence().toString()),attachment=new JSONObject().put("schema","asterion.control.reviewed-work-continual-experience-attachment/1")
            .put("taskId",original.lease().id()).put("resultDigest",original.lease().digest()).put("sourceRoot",row.getString("sourceRoot"))
            .put("actualNativeIndependentOutcomes",new JSONArray(selectedNativeOutcomes.values())).put("actualRetainedNativeOutcomeArtifactSelection",selectedNativeOutcomeArtifacts).put("actualIndependentRelationalMechanismStudies",new JSONArray()).put("actualRetainedQualifiedExperienceWitnesses",witnesses)
            .put("hostSelectedOriginalSourcesRevalidated",true).put("historicalValuesAreNotInvocationDefaults",true).put("activationAuthorized",false).put("externalEffectsAuthorized",false);
        String text=attachment.toString();row.put("text",text).put("sourceSha256",sha256(text)).put("facts",new JSONArray());
        return new ControlWorkEvidence.Admission(original.lease(),row);
    }
    ControlWorkEvidence.Admission reviewedAutomaticWork(String project,String conversation,String id,String digest)throws Exception{
        JSONObject choice=tasks.automaticWorkChoice(id,project,conversation);
        if(choice==null||!digest.equals(choice.opt("resultDigest")))throw new SecurityException("automatic_work_receipt_revoked");
        ControlWorkEvidence.Admission admission=reviewedWork(project,conversation,id,digest);
        if(!"typed-observation".equals(admission.evidence().opt("kind"))||!admission.lease().current())
            throw new SecurityException("automatic_work_reference_only");
        return admission;
    }
    ControlWorkEvidence.Admission reviewedWork(String project,String conversation,String task,String digest)throws Exception{
        ControlWorkEvidence.Admission admission=ControlWorkEvidence.open(tasks,cognition,project,conversation,task,digest);
        if(ControlSequenceWork.OP.equals(admission.lease().request().opt("operation"))){
            // Explicit Work source review; automatic recall excludes learned
            // sequence candidates. Only compact exact result identity enters
            // the selected source. Packed parameters remain internal.
            try{JSONObject role=tasks.reviewedSequenceRoleCandidate(task,digest,project,conversation,false);JSONObject row=new JSONObject(admission.evidence().toString());String root=row.getString("sourceRoot");role.put("schema","asterion.control.reviewed-native-role-candidate/1").put("sourceRoot",root).put("externalEffectsAuthorized",false);String body=role.toString();row.put("text",body).put("sourceSha256",sha256(body));return new ControlWorkEvidence.Admission(admission.lease(),row);}catch(SecurityException unavailable){return admission;}
        }
        if("cognition.language.acquire_parallel_lexicon".equals(admission.lease().request().optString("operation"))){
            JSONObject learned="argument-relations".equals(admission.lease().request().optString("method"))?ControlOriginalRelationStudySources.parallelRoleProgramAttachment(tasks,admission.lease()):ControlOriginalRelationStudySources.parallelContextAttachment(tasks,admission.lease());
            if(learned!=null){JSONObject row=new JSONObject(admission.evidence().toString());learned.put("sourceRoot",row.getString("sourceRoot"));String text=learned.toString();row.put("text",text).put("sourceSha256",sha256(text)).put("facts",new JSONArray());return new ControlWorkEvidence.Admission(admission.lease(),row);}
        }
        JSONObject attachment=ControlGoalLearningCycleWork.reviewedPrincipleAttachment(app,tasks,cognition,nativeCognition,admission.lease(),this::cognitiveQuantum);
        JSONObject experience=ControlGoalWorkflowSynthesis.reviewedContinualExperienceAttachment(app,tasks,cognition,nativeCognition,admission.lease(),this::cognitiveQuantum);
        JSONObject research=ControlGoalWorkflowSynthesis.reviewedPublicResearchAttachment(tasks,admission.lease());
        if(attachment==null&&experience==null&&research==null)return admission;
        JSONObject row=new JSONObject(admission.evidence().toString());String root=row.getString("sourceRoot");
        if(experience!=null){experience.put("sourceRoot",root);if(attachment==null)attachment=experience;else attachment.put("actualContinualExperienceAttachment",experience);}
        if(research!=null){research.put("sourceRoot",root);if(attachment==null)attachment=research;else attachment.put("actualPublicResearchAttachment",research);}
        attachment.put("sourceRoot",root);String text=attachment.toString();
        row.put("text",text).put("sourceSha256",NexusLibraryProtocol.hash(text.getBytes(java.nio.charset.StandardCharsets.UTF_8)));
        return new ControlWorkEvidence.Admission(admission.lease(),row);
    }
    boolean reviewedPrincipleWorkCurrent(ControlWorkEvidence.Lease lease)throws Exception{
        if(!ControlGoalLearningCycleWork.OP.equals(lease.request().opt("operation")))return true;
        ControlGoalLearningCycleWork.reviewedPrincipleAttachment(app,tasks,cognition,nativeCognition,lease,this::cognitiveQuantum);
        ControlGoalWorkflowSynthesis.reviewedContinualExperienceAttachment(app,tasks,cognition,nativeCognition,lease,this::cognitiveQuantum);return lease.current();
    }
    JSONArray reviewedNativeModelChoices(String project,String conversation)throws Exception{
        JSONArray choices=new JSONArray(),rows=repositoryGroundingBases(project);
        for(int i=0;i<rows.length();i++){
            JSONObject row=rows.getJSONObject(i);
            try{
                JSONObject task=tasks.task(row.getString("taskId")),result=task.getJSONObject("result");
                String digest=ControlCognitiveTasks.requestSha256(result);
                ControlLanguageTrial.reviewedModel(tasks,cognition,project,conversation,row.getString("taskId"),digest,row.getString("revision"));
                choices.put(new JSONObject(row.toString()).put("resultDigest",digest));
            }catch(SecurityException|IllegalArgumentException unavailable){/* No stale or cross-scope candidates. */}
        }
        return choices;
    }
    ControlLanguageTrial.ReviewedModel reviewedNativeModel(String project,String conversation,String task,String digest,String revision)throws Exception{
        return ControlLanguageTrial.reviewedModel(tasks,cognition,project,conversation,task,digest,revision);
    }
    JSONArray reviewedRepositoryChoices(String project)throws Exception{
        JSONArray result=new JSONArray(),rows=tasks.snapshot().optJSONArray("tasks");
        for(int i=0;rows!=null&&i<rows.length();i++){
            JSONObject row=rows.optJSONObject(i),choice=ControlRepositoryEvidence.selection(row,project);
            if(choice==null)continue;
            try{ControlRepositoryAcquisition.validateCurrent(cognition,row.getJSONObject("request"));result.put(choice);}
            catch(Exception unavailable){/* Withdrawn index sources are not selectable. */}
        }
        return result;
    }
    JSONArray reviewedApprovedSkillChoices()throws Exception{return ControlApprovedSkillWork.choices(app);}
    JSONObject reviewedApprovedSkillContract(JSONObject choice)throws Exception{return ControlApprovedSkillWork.prepare(app,choice,this::execute);}
    String runStandaloneApprovedSkill(String project,JSONObject selected)throws Exception{
        JSONObject scope=ControlApprovedSkillWork.scope(app,selected,project,this::execute),request=ControlApprovedSkillWork.admitStandalone(app,scope,project);
        return submit(new JSONObject().put("objective","Run approved local skill: "+scope.getString("alias")).put("request",request),false,false,false,false,false,false,false,false,ReviewedToolAuthority.APPROVED_SKILL);
    }
    JSONArray assistantWorkspaceSourceProjects()throws Exception{return ControlAssistantMemory.projectSourceProjects(app);}
    JSONObject searchWorkspaceSources(String project,String literal,JSONObject cursor)throws Exception{
        return ControlWorkspaceSearchFlow.page(project,literal,cursor,cognition::searchWorkspaceSources,
            (p,q,c)->ControlAssistantMemory.searchWorkspaceSources(app,p,q,c));
    }
    JSONObject askWorkspaceSearchSource(String project,String literal,JSONObject hit,String question,java.util.function.BooleanSupplier cancelled)throws Exception{
        return ControlWorkspaceSearchAnswer.ask(app,cognition,project,literal,hit,question,this::answerTextJob,cancelled);
    }
    JSONArray reviewedParallelDocumentChoices(String project)throws Exception{return ControlDocumentObjectiveWork.choices(cognition,project);}
    /** Owner-selected indexed repository sources -> native multi-objective
     * supervisor plan. Same pure repository registry; no new task authority. */
    JSONObject prepareParallelReviewedObjective(String project,JSONArray selected,String objective,String ownerSource)throws Exception{
        if(project==null||project.isBlank()||objective==null||objective.isBlank()||ownerSource==null||!ownerSource.startsWith("owner-reviewed-parallel:")||selected==null||selected.length()<1||selected.length()>16)throw new SecurityException("exact_owner_parallel_objective_scope_required");
        JSONArray current=reviewedRepositoryChoices(project),sources=new JSONArray();java.util.HashSet<String> seen=new java.util.HashSet<>();
        JSONArray skillDescriptors=new JSONArray();java.util.HashSet<String> skillIds=new java.util.HashSet<>();boolean publicSource=false,documentSource=false;for(int i=0;i<selected.length();i++){JSONObject requested=selected.getJSONObject(i);if(ControlApprovedSkillWork.SOURCE_KIND.equals(requested.opt("sourceKind"))){JSONObject exact=ControlApprovedSkillWork.scope(app,requested,project,this::execute);if(!seen.add(exact.getString("scopeDigest")))throw new SecurityException("duplicate_parallel_source");sources.put(exact);if(skillIds.add(exact.getString("capabilityId")))skillDescriptors.put(ControlApprovedSkillWork.descriptor(exact));continue;}if(ControlDocumentObjectiveWork.SOURCE_KIND.equals(requested.opt("sourceKind"))){JSONObject exact=ControlDocumentObjectiveWork.scope(cognition,requested,project);if(!seen.add(exact.getString("scopeDigest")))throw new SecurityException("duplicate_parallel_source");sources.put(exact);documentSource=true;continue;}if(ControlPublicResearchWork.SUPERVISOR_SOURCE_KIND.equals(requested.opt("sourceKind"))){JSONObject exact=ControlPublicResearchWork.supervisorScope(app,requested,project);if(!seen.add(exact.getString("scopeDigest")))throw new SecurityException("duplicate_parallel_source");sources.put(exact);publicSource=true;continue;}String taskId=requested.getString("taskId"),digest=requested.getString("snapshotDigest");if(!seen.add(digest))throw new SecurityException("duplicate_parallel_source");JSONObject found=null;
            for(int j=0;j<current.length();j++){JSONObject row=current.getJSONObject(j);if(taskId.equals(row.opt("taskId"))&&digest.equals(row.opt("snapshotDigest"))){found=row;break;}}
            if(found==null||!reviewedRepository(project,taskId,digest).lease().current())throw new SecurityException("parallel_original_source_changed");String name=found.getString("name");int delimiter=name.lastIndexOf(" @ ");String alias=delimiter>0?name.substring(0,delimiter):name;String shortAlias=alias.substring(Math.max(alias.lastIndexOf('/'),alias.lastIndexOf('\\'))+1);
            sources.put(new JSONObject().put("sourceKind","exact-reviewed-repository").put("taskId",taskId).put("snapshotDigest",digest).put("name",name).put("alias",alias).put("shortAlias",shortAlias).put("project",project));}
        long reservation=Math.max(64L<<20,Math.min(768L<<20,health.optLong("available_memory_bytes",Runtime.getRuntime().maxMemory())/4));
        JSONArray descriptors=ControlReviewedLocalWork.descriptors();if(publicSource)descriptors.put(ControlPublicResearchWork.supervisorDescriptor());if(documentSource)descriptors.put(ControlDocumentObjectiveWork.descriptor());for(int i=0;i<skillDescriptors.length();i++)descriptors.put(skillDescriptors.getJSONObject(i));
        return execute(new JSONObject().put("operation","cognition.integration.parallel_objective.plan").put("objective",objective).put("sourceRoot",ownerSource).put("descriptors",descriptors).put("sources",sources).put("grant",new JSONObject().put("memoryBytes",reservation)));
    }
    /** Called only by the explicit contextual owner review action. Re-plan
     * against current exact source scopes, then queue actual isolated lanes
     * using existing repository-authorized scheduler submission. */
    JSONObject submitParallelReviewedObjective(String project,JSONArray selected,String objective,String ownerSource,JSONObject reviewedPlan)throws Exception{
        JSONObject confirmed=prepareParallelReviewedObjective(project,selected,objective,ownerSource);
        if(!"asterion.control.native-parallel-objective-plan/1".equals(confirmed.opt("schema"))||!"review-required".equals(confirmed.opt("state"))||!ControlCognitiveTasks.requestSha256(confirmed).equals(ControlCognitiveTasks.requestSha256(reviewedPlan)))throw new SecurityException("parallel_owner_reviewed_plan_changed");
        JSONObject body=confirmed.getJSONObject("body");String digest=confirmed.getString("digest");
        if(!NexusLibraryProtocol.sha(digest)||!Boolean.TRUE.equals(body.opt("ownerReviewRequired"))||!Boolean.FALSE.equals(body.opt("sourcePublicationAuthorized"))||!Boolean.FALSE.equals(body.opt("externalEffectsAuthorized"))||!ownerSource.equals(body.opt("originalSource"))||!objective.equals(body.opt("originalObjective")))throw new SecurityException("parallel_bundle_authority_changed");
        JSONArray lanes=body.getJSONArray("lanes");java.util.LinkedHashMap<String,JSONObject> requests=new java.util.LinkedHashMap<>();java.util.LinkedHashMap<String,ControlRepositoryEvidence.Lease> scopes=new java.util.LinkedHashMap<>();java.util.LinkedHashMap<String,JSONObject> publicScopes=new java.util.LinkedHashMap<>(),documentScopes=new java.util.LinkedHashMap<>(),skillScopes=new java.util.LinkedHashMap<>();java.util.LinkedHashMap<String,String> taskIds=new java.util.LinkedHashMap<>();java.util.LinkedHashMap<String,String> preparationFailures=new java.util.LinkedHashMap<>();
        for(int i=0;i<lanes.length();i++){JSONObject lane=lanes.getJSONObject(i),scope=lane.getJSONObject("sourceScope"),plan=lane.getJSONObject("plan");String id=lane.getString("id"),kind=lane.optString("sourceKind","exact-reviewed-repository");boolean publicLane=ControlPublicResearchWork.SUPERVISOR_SOURCE_KIND.equals(kind),documentLane=ControlDocumentObjectiveWork.SOURCE_KIND.equals(kind),skillLane=ControlApprovedSkillWork.SOURCE_KIND.equals(kind);String snapshot=publicLane||documentLane||skillLane?scope.getString("scopeDigest"):scope.getString("snapshotDigest");String capabilityId=lane.getString("capability");
            if(!project.equals(scope.opt("project"))||!Boolean.FALSE.equals(lane.opt("publicationAuthorized"))||!Boolean.FALSE.equals(lane.opt("externalEffectsAuthorized"))||!plan.getJSONObject("inputs").getString("objective").equals(lane.getString("originalSubobjective"))||taskIds.containsKey(id)||!snapshot.equals(lane.optString("sourceScopeDigest",snapshot)))throw new SecurityException("parallel_registered_lane_changed");
            taskIds.put(id,"parallel-work:"+sha256(digest+"\n"+id));JSONObject request;
            try{if(skillLane){if(!scope.getString("capabilityId").equals(capabilityId)||!scope.getString("resourceScope").equals(lane.opt("actualHostResourceScope")))throw new SecurityException("approved skill capability changed");request=ControlApprovedSkillWork.admit(app,scope,plan,project);skillScopes.put(id,scope);}else if(publicLane){if(!ControlPublicResearchWork.SUPERVISOR_CAPABILITY.equals(capabilityId)||!scope.getString("resourceScope").equals(lane.opt("actualHostResourceScope")))throw new SecurityException("parallel public capability changed");request=ControlPublicResearchWork.admitSupervisorLane(app,scope,plan,project,this::execute);publicScopes.put(id,scope);}else if(documentLane){if(!ControlDocumentObjectiveWork.CAPABILITY.equals(capabilityId)||!scope.getString("resourceScope").equals(lane.opt("actualHostResourceScope")))throw new SecurityException("parallel document capability changed");request=ControlDocumentObjectiveWork.admit(cognition,scope,plan,project);documentScopes.put(id,scope);}else{
                String sourceTask=scope.getString("taskId");ControlReviewedLocalWork.Capability capability=ControlReviewedLocalWork.capability(plan);if(capability==null||!capability.id().equals(capabilityId)||!"exact-reviewed-repository".equals(kind)||!("reviewed-repository:"+snapshot).equals(lane.opt("actualHostResourceScope")))throw new SecurityException("parallel registered repository capability changed");ControlRepositoryEvidence.Lease lease=reviewedRepository(project,sourceTask,snapshot).lease();if(!lease.current())throw new SecurityException("parallel_original_source_changed");
                request=ControlReviewedLocalWork.request(plan,tasks,cognition,sourceTask,snapshot);if(!project.equals(request.optString("project"))||!snapshot.equals(request.opt("retainedIndexDigest")))throw new SecurityException("parallel_exact_prepared_source_changed");scopes.put(id,lease);}
            }catch(SecurityException revoked){preparationFailures.put(id,"exact reviewed source authorization changed");continue;}catch(IllegalArgumentException|org.json.JSONException inapplicable){preparationFailures.put(id,"selected capability not applicable to this exact source");continue;}catch(Exception unavailable){preparationFailures.put(id,"existing scoped Work request preparer unavailable");continue;}
            request.put("parallelBundleOwnerAdmitted",true).put("parallelBundleDigest",digest).put("parallelLaneId",id).put("parallelOriginalObjective",objective).put("parallelOriginalClauseSpans",lane.getJSONArray("originalSourceSpans"))
                .put("parallelSourceSnapshotDigest",snapshot).put("parallelSourceKind",kind).put("parallelCapability",capabilityId);requests.put(id,request);
        }
        JSONArray queued=new JSONArray(),blocked=new JSONArray();java.util.HashSet<String> submitted=new java.util.HashSet<>();
        for(int i=0;i<lanes.length();i++){JSONObject lane=lanes.getJSONObject(i);String id=lane.getString("id"),taskId=taskIds.get(id),resource=lane.getString("actualHostResourceScope");JSONArray required=lane.getJSONArray("dependencies"),dependencies=new JSONArray();boolean missing=false;for(int j=0;j<required.length();j++){String parent=required.getString(j);if(!submitted.contains(parent)){missing=true;break;}dependencies.put(taskIds.get(parent));}
            boolean publicLane=publicScopes.containsKey(id),documentLane=documentScopes.containsKey(id),skillLane=skillScopes.containsKey(id),currentScope=false;try{currentScope=skillLane?ControlApprovedSkillWork.current(app,skillScopes.get(id)):publicLane?ControlPublicResearchWork.currentSupervisorScope(app,publicScopes.get(id)):documentLane?ControlDocumentObjectiveWork.current(cognition,documentScopes.get(id)):scopes.containsKey(id)&&scopes.get(id).current();}catch(Exception unavailable){currentScope=false;}
            if(missing||preparationFailures.containsKey(id)||!currentScope){blocked.put(new JSONObject().put("laneId",id).put("reason",missing?"prerequisite lane was not admitted":preparationFailures.getOrDefault(id,"owner reviewed scope changed")));continue;}
            JSONObject request=requests.get(id);boolean retained=false;
            try{JSONObject old=tasks.task(taskId).getJSONObject("request");retained=digest.equals(old.opt("parallelBundleDigest"))&&id.equals(old.opt("parallelLaneId"))&&request.optString("parallelSourceSnapshotDigest").equals(old.opt("parallelSourceSnapshotDigest"))&&request.optString("parallelCapability").equals(old.opt("parallelCapability"))&&objective.equals(old.opt("parallelOriginalObjective"));if(!retained)throw new SecurityException("parallel_task_identity_collision");}catch(IllegalArgumentException absent){}
            try{if(!retained)submit(new JSONObject().put("id",taskId).put("objective",lane.getString("originalSubobjective")).put("request",request).put("dependencies",dependencies).put("resources",new JSONArray().put(resource)),false,!publicLane&&!documentLane&&!skillLane,false,false,false,false,publicLane,documentLane,skillLane?ReviewedToolAuthority.APPROVED_SKILL:ReviewedToolAuthority.NONE);
                submitted.add(id);queued.put(new JSONObject().put("laneId",id).put("taskId",taskId).put("sourceSnapshotDigest",request.getString("parallelSourceSnapshotDigest")).put("sourceKind",request.getString("parallelSourceKind")).put("capability",request.getString("parallelCapability")));
            }catch(Exception unavailable){blocked.put(new JSONObject().put("laneId",id).put("reason","exact durable lane queue receipt unavailable"));}
        }
        return new JSONObject().put("schema","asterion.control.reviewed-parallel-work-queue/1").put("bundleDigest",digest).put("queued",queued).put("blocked",blocked).put("candidateFrontiers",body.getJSONArray("candidateFrontiers")).put("actualConcurrentExecutionEstablished",false).put("objectiveComplete",false).put("externalEffectsAuthorized",false);
    }
    JSONArray parallelReviewedObjectiveBundles(String project)throws Exception{
        JSONArray all=tasks.snapshot().getJSONArray("tasks");java.util.LinkedHashMap<String,JSONObject> groups=new java.util.LinkedHashMap<>();
        for(int i=0;i<all.length();i++){JSONObject task=all.getJSONObject(i),request=task.optJSONObject("request");ControlParallelBundleView.Scope scope=ControlParallelBundleView.scope(task);if(scope==null||!project.equals(scope.project()))continue;
            String digest=request.getString("parallelBundleDigest"),objective=request.getString("parallelOriginalObjective");JSONObject group=groups.get(digest);if(group==null){group=new JSONObject().put("bundleDigest",digest).put("originalObjective",objective).put("laneCount",0).put("settledLaneCount",0);groups.put(digest,group);}else if(!objective.equals(group.opt("originalObjective")))throw new SecurityException("parallel_retained_bundle_objective_changed");
            group.put("laneCount",group.getInt("laneCount")+1);if(java.util.Set.of("completed","failed","cancelled","blocked").contains(task.optString("status"))&&!task.optBoolean("workerActive"))group.put("settledLaneCount",group.getInt("settledLaneCount")+1);}
        return new JSONArray(groups.values());
    }
    JSONObject parallelReviewedObjectiveProgress(String project,String bundleDigest)throws Exception{
        if(!NexusLibraryProtocol.sha(bundleDigest))throw new SecurityException("exact_parallel_bundle_identity_required");JSONArray all=tasks.snapshot().getJSONArray("tasks"),rows=new JSONArray();java.util.ArrayList<JSONObject> eligible=new java.util.ArrayList<>();
        for(int i=0;i<all.length();i++){JSONObject task=all.getJSONObject(i),request=task.optJSONObject("request");ControlParallelBundleView.Scope scope=ControlParallelBundleView.scope(task);if(scope==null||!project.equals(scope.project())||!bundleDigest.equals(scope.digest()))continue;
            JSONObject result=task.optJSONObject("result");JSONObject row=new JSONObject().put("taskId",task.getString("id")).put("laneId",request.getString("parallelLaneId")).put("capability",request.getString("parallelCapability")).put("sourceSnapshotDigest",request.getString("parallelSourceSnapshotDigest")).put("sourceKind",request.optString("parallelSourceKind","exact-reviewed-repository")).put("status",task.opt("status")).put("workerActive",task.optBoolean("workerActive")).put("actualAttempts",task.optLong("attempts")).put("startedAt",task.opt("startedAt")).put("completedAt",task.opt("completedAt"));
            JSONArray persisted=task.optJSONArray("actualParallelWorkerObservations");if(persisted!=null)row.put("actualParallelWorkerObservations",persisted);
            if(result!=null)row.put("actualResultSha256",ControlCognitiveTasks.requestSha256(result)).put("actualResultState",result.opt("state")).put("actualObjectiveComplete",result.opt("objectiveComplete"));rows.put(row);eligible.add(row);}
        JSONArray overlaps=new JSONArray();for(int i=0;i<eligible.size();i++)for(int j=i+1;j<eligible.size();j++){JSONObject a=eligible.get(i),b=eligible.get(j);if(a.optBoolean("workerActive")&&b.optBoolean("workerActive")&&!a.optString("sourceSnapshotDigest").equals(b.optString("sourceSnapshotDigest")))overlaps.put(new JSONObject().put("firstLane",a.getString("laneId")).put("secondLane",b.getString("laneId")).put("observedAt",System.currentTimeMillis()).put("basis","simultaneously active scheduler workers"));}
        boolean retainedOverlap=false;for(JSONObject row:eligible){JSONArray observed=row.optJSONArray("actualParallelWorkerObservations");if(observed!=null&&observed.length()>0){retainedOverlap=true;break;}}
        return new JSONObject().put("schema","asterion.control.parallel-work-actual-progress/1").put("bundleDigest",bundleDigest).put("lanes",rows).put("simultaneouslyActiveWorkerWitnesses",overlaps).put("actualSimultaneousWorkerActivityObserved",overlaps.length()>0||retainedOverlap).put("durableOverlappingHandlerInvocationWitnessEstablished",retainedOverlap).put("independentQualificationEstablished",false).put("externalEffectsAuthorized",false);
    }
    ControlRepositoryEvidence.Admission reviewedRepository(String project,String taskId,String snapshotDigest)throws Exception{
        return ControlRepositoryEvidence.open(tasks,cognition,project,taskId,snapshotDigest);
    }
    String submitRepositoryExecution(String indexTaskId,String indexDigest,JSONObject entry,Object input)throws Exception{
        JSONObject request=ControlRepositoryAcquisition.executionRequest(tasks,cognition,indexTaskId,indexDigest,entry,input);
        return submit(new JSONObject().put("objective","Run original "+entry.optString("module",entry.optString("path"))+" · "+entry.getString("symbol")).put("request",request),false,true);
    }
    String submitRepositoryCorrection(String executionTaskId,String resultDigest,Object expected,JSONArray checks)throws Exception{
        JSONObject task=tasks.task(executionTaskId),request=task.optJSONObject("request"),actual=task.optJSONObject("result");
        if(request==null||actual==null||!ControlRepositoryAcquisition.EXECUTE_OPERATION.equals(request.opt("operation"))||
            !ControlRepositoryAcquisition.retained(request)||!"completed".equals(task.opt("status"))||
            task.optBoolean("workerActive",false)||task.optBoolean("deletionPending",false)||
            !"repository-computed".equals(actual.opt("state"))||!Boolean.TRUE.equals(actual.opt("sourceExecutionObserved"))||
            !Boolean.FALSE.equals(actual.opt("ambientCodeExecuted"))||!Boolean.FALSE.equals(actual.opt("publicationAuthorized"))||
            resultDigest==null||!resultDigest.equals(ControlCognitiveTasks.requestSha256(actual)))
            throw new SecurityException("original_source_computation_revoked_or_changed");
        ControlRepositoryAcquisition.validateCurrent(cognition,request);
        Object wanted=expected==null?JSONObject.NULL:expected;
        if(ControlCognitiveTasks.requestSha256(new JSONObject().put("value",wanted)).equals(
            ControlCognitiveTasks.requestSha256(new JSONObject().put("value",actual.get("result")))))
            throw new IllegalArgumentException("Expected behavior already matches original computation");
        String correctionId=java.util.UUID.randomUUID().toString();
        JSONArray fit=new JSONArray().put(new JSONObject().put("id","correction:"+correctionId)
            .put("sourceRoot","owner-correction:"+executionTaskId+":"+resultDigest+":"+correctionId).put("partition","fit")
            .put("input",request.get("input")).put("output",wanted));
        return submitRepositoryRepair(request.getString("indexedFromTaskId"),request.getString("retainedIndexDigest"),
            request.getJSONObject("entry"),new JSONArray(),fit,checks);
    }
    JSONArray repositoryGroundingBases(String project)throws Exception{return ControlRepositoryAcquisition.groundingBases(tasks,cognition,project);}
    synchronized JSONObject reviewedNativeCandidateEnvelope(String taskId,String digest,String baseline,JSONArray paths,String hostTaskId)throws Exception{
        return ControlRepositoryAcquisition.reviewedNativeCandidateEnvelope(tasks,cognition,taskId,digest,baseline,paths,hostTaskId);
    }
    synchronized String submitAssessedDraftIndex(String assemblyId,String digest)throws Exception{
        JSONObject request=ControlRepositoryAcquisition.draftIndexRequest(tasks,cognition,assemblyId,digest),anchor=tasks.task(assemblyId);
        String id="draft-index:"+sha256(assemblyId+"\n"+digest);
        boolean continueApproved=Boolean.TRUE.equals(anchor.getJSONObject("request").opt("reviewedDraftContinuationAuthorized"));
        if(continueApproved)request.put("reviewedDraftParentTaskId",assemblyId).put("reviewedDraftParentResultDigest",digest);
        try{
            JSONObject prior=tasks.task(id),old=prior.getJSONObject("request");
            if(!ControlRepositoryAcquisition.OPERATION.equals(old.opt("operation"))||!assemblyId.equals(old.opt("draftAssemblyTaskId"))||
                !digest.equals(old.opt("draftAssemblyResultDigest"))||!request.getString("repositoryRevision").equals(old.opt("repositoryRevision"))||
                continueApproved&&!id.equals(anchor.opt("reviewedDraftContinuationChild")))
                throw new SecurityException("assessed_draft_index_identity_conflict");
            return id;
        }catch(IllegalArgumentException absent){/* Explicit owner review may create the exact candidate once. */}
        if(continueApproved&&anchor.has("reviewedDraftContinuationChild"))throw new SecurityException("reviewed_draft_continuation_already_consumed");
        return submit(new JSONObject().put("id",id).put("objective","Index assessed isolated draft "+request.getString("repositoryId")+" at "+request.getString("repositoryRevision"))
            .put("request",request),false,true);
    }
    synchronized String submitRepositoryAssembly(String maintenanceId,String digest)throws Exception{
        JSONObject request=ControlRepositoryAcquisition.assemblyRequest(tasks,cognition,maintenanceId,digest),anchor=tasks.task(maintenanceId);
        JSONObject spec=new JSONObject().put("objective","Assemble isolated assessed repository repairs and recheck original contracts").put("request",request);
        if(Boolean.TRUE.equals(anchor.getJSONObject("request").opt("reviewedDraftContinuationAuthorized"))){
            String id="draft-assembly:"+sha256(maintenanceId+"\n"+digest);
            if(anchor.has("reviewedDraftContinuationChild")){
                if(!id.equals(anchor.opt("reviewedDraftContinuationChild")))throw new SecurityException("reviewed_draft_continuation_identity_conflict");
                JSONObject existing=tasks.task(id).getJSONObject("request");
                if(!maintenanceId.equals(existing.opt("maintenanceTaskId"))||!digest.equals(existing.opt("maintenanceResultDigest")))
                    throw new SecurityException("reviewed_draft_continuation_identity_conflict");
                return id;
            }
            request.put("reviewedDraftContinuationAuthorized",true).put("reviewedDraftParentTaskId",maintenanceId)
                .put("reviewedDraftParentResultDigest",digest);
            spec.put("id",id);
        }
        return submit(spec,false,true);
    }
    synchronized String submitProductConstruction(String designId,String digest)throws Exception{
        JSONObject request=ControlRepositoryAcquisition.productConstructionRequest(tasks,cognition,designId,digest);
        String id="product-construction:"+sha256(designId+"\n"+digest);
        try{
            JSONObject existing=tasks.task(id).getJSONObject("request");
            ControlRepositoryAcquisition.validateProductConstructionCurrent(tasks,cognition,existing);
            return id;
        }catch(IllegalArgumentException absent){/* Explicit owner review may initiate this exact design. */}
        return submit(new JSONObject().put("id",id).put("objective","Construct and independently assess the reviewed product architecture").put("request",request),false,true);
    }
    String submitDocumentModelAcquisition(String sourceId,String modelTaskId,String revision)throws Exception{
        JSONObject request=ControlDocumentAcquisition.modelRequest(tasks,cognition,sourceId,modelTaskId,revision);
        return submit(new JSONObject().put("objective","Reacquire retained document Knowledge with reviewed source model").put("request",request),false,false,true);
    }
    JSONObject submitProjectModelAcquisition(String modelTaskId,String revision)throws Exception{
        JSONObject candidate=ControlLanguageTrial.candidate(tasks,modelTaskId,revision),request=candidate.getJSONObject("request"),result=candidate.getJSONObject("result");
        if(!ControlLanguageTrial.supportedModelResult(result))throw new SecurityException("Select supported original model evidence");
        ControlRepositoryAcquisition.validateGroundingCurrent(tasks,cognition,request);
        String project=request.optString("project","General");
        JSONObject records=cognition.evidenceMetadata().getJSONObject("records");
        java.util.Set<String> all=new java.util.TreeSet<>(),current=new java.util.HashSet<>();
        for(java.util.Iterator<String> it=records.keys();it.hasNext();){
            JSONObject row=records.getJSONObject(it.next()),value=row.optJSONObject("value");
            if(!ControlProjectKnowledge.PREDICATE.equals(row.opt("predicate"))||!row.optBoolean("active",true)||
                !project.equals(row.opt("project"))||!("project:"+project).equals(row.opt("scope"))||value==null)continue;
            String root=value.optString("sourceRoot","");if(root.isBlank())continue;all.add(root);
            if(modelTaskId.equals(value.opt("modelTaskId"))&&revision.equals(value.opt("modelRevision")))current.add(root);
        }
        JSONArray queued=new JSONArray(),unavailable=new JSONArray();
        for(String root:all)if(!current.contains(root)){
            try{queued.put(submitDocumentModelAcquisition(root,modelTaskId,revision));}
            catch(SecurityException missing){unavailable.put(root);}
        }
        return new JSONObject().put("queued",queued).put("alreadyCurrent",current.size()).put("unavailable",unavailable);
    }
    String submitRepositoryConceptAcquisition(String indexId,String digest,String language,String baseTaskId,String baseRevision)throws Exception{
        JSONObject request=ControlRepositoryAcquisition.bulkGroundingRequest(tasks,cognition,indexId,digest,language,baseTaskId,baseRevision);
        return submit(new JSONObject().put("objective","Acquire reusable native mechanisms from original repository contracts").put("request",request),false,true);
    }
    // Called only after an explicit, live Chat owner selection. The exact
    // source index and acquired candidate are rechecked before a durable
    // isolated Work objective. No source writes or model activation occur.
    String submitReviewedMechanismAcquisition(String project,String conversation,String indexId,String digest,JSONObject context)throws Exception{
        return submitReviewedMechanismAcquisitionSequence(project,conversation,new JSONArray().put(new JSONObject().put("taskId",indexId).put("snapshotDigest",digest)),context);
    }
    String submitReviewedMechanismAcquisitionSequence(String project,String conversation,JSONArray choices,JSONObject context)throws Exception{
        return submitReviewedMechanismAcquisitionSequence(project,conversation,choices,context,new JSONArray());
    }
    String submitReviewedMechanismAcquisitionSequence(String project,String conversation,JSONArray choices,JSONObject context,JSONArray projectPins)throws Exception{
        return submitReviewedMechanismAcquisitionSequence(project,conversation,choices,context,projectPins,new JSONArray());
    }
    /** The same exact source admission is used for model mechanism
     * acquisition and local engineering objectives. */
    private record ReviewedRepositoryScope(JSONArray approved,java.util.List<ControlRepositoryEvidence.Lease> leases,JSONArray projectPins,JSONArray workPins,JSONObject workBacking){
        boolean current(){for(ControlRepositoryEvidence.Lease lease:leases)if(!lease.current())return false;return true;}
    }
    private ReviewedRepositoryScope reviewedRepositoryScope(String project,String conversation,JSONArray choices,JSONObject context,JSONArray projectPins,JSONArray workPins)throws Exception{
        projectPins=projectPins==null?new JSONArray():new JSONArray(projectPins.toString());
        workPins=workPins==null?new JSONArray():new JSONArray(workPins.toString());
        if(choices==null||choices.length()==0)throw new IllegalArgumentException("reviewed_repositories_required");
        java.util.HashSet<String> roots=new java.util.HashSet<>(),digests=new java.util.HashSet<>();
        JSONArray dependencies=context.getJSONArray("sourceDependencies"),approved=new JSONArray();
        for(int i=0;i<dependencies.length();i++)roots.add(dependencies.getString(i));
        Set<String> externalRoots=new java.util.HashSet<>();
        for(String root:roots)if(root.startsWith("reviewed-project:"))externalRoots.add(root);
        Set<String> pinnedRoots=new java.util.HashSet<>();
        for(int i=0;projectPins!=null&&i<projectPins.length();i++){
            JSONObject pin=projectPins.getJSONObject(i);String root=verifiedProjectLeaseRoot(pin);
            if(!externalRoots.contains(root)||!pinnedRoots.add(root))throw new SecurityException("reviewed_goal_project_scope_changed");
        }
        if(!externalRoots.equals(pinnedRoots))throw new SecurityException("reviewed_goal_original_project_sources_required");
        Set<String> expectedWorkRoots=new java.util.HashSet<>(),pinnedWorkRoots=new java.util.HashSet<>();
        for(String root:roots)if(root.startsWith("reviewed-work:"))expectedWorkRoots.add(root);
        for(int i=0;workPins!=null&&i<workPins.length();i++){
            JSONObject pin=workPins.getJSONObject(i);String root=verifiedGoalWorkRoot(pin,project,conversation);
            if(!expectedWorkRoots.contains(root)||!pinnedWorkRoots.add(root))throw new SecurityException("reviewed_goal_work_scope_changed");
        }
        // A reviewed learned candidate already pins its original Work
        // observations. Native plans preserve those transitive source roots;
        // requiring the owner to select every original receipt again would
        // prevent the candidate being reused on an unfamiliar objective.
        Set<String> coveredWorkRoots=new java.util.HashSet<>(pinnedWorkRoots);
        for(int i=0;i<workPins.length();i++){
            JSONObject pin=workPins.getJSONObject(i);
            ControlWorkEvidence.Admission admitted=reviewedWork(project,conversation,pin.getString("taskId"),pin.getString("resultDigest"));
            coveredWorkRoots.addAll(ControlWorkEvidence.dependencyIdentities(admitted.lease()));
        }
        if(!coveredWorkRoots.containsAll(expectedWorkRoots))throw new SecurityException("reviewed_goal_original_work_receipts_required");
        JSONObject workBacking=reviewedGoalWorkBacking(project,conversation,workPins);
        java.util.ArrayList<ControlRepositoryEvidence.Lease> leases=new java.util.ArrayList<>();
        for(int i=0;i<choices.length();i++){
            JSONObject row=choices.getJSONObject(i);String index=row.getString("taskId"),digest=row.getString("snapshotDigest");
            if(!digests.add(digest))throw new SecurityException("duplicate_reviewed_repository_snapshot");
            ControlRepositoryEvidence.Admission repository=reviewedRepository(project,index,digest);
            if(!repository.lease().current())throw new SecurityException("reviewed_repository_revoked");
            JSONArray reviewed=repository.evidence();
            for(int j=0;j<reviewed.length();j++)if(!roots.contains(reviewed.getJSONObject(j).getString("sourceRoot")))
                throw new SecurityException("repository_not_reviewed_for_this_goal");
            leases.add(repository.lease());approved.put(new JSONObject().put("taskId",index).put("snapshotDigest",digest));
        }
        return new ReviewedRepositoryScope(approved,java.util.List.copyOf(leases),projectPins,workPins,workBacking);
    }
    private void bindReviewedRepositoryScope(JSONObject request,ReviewedRepositoryScope admission)throws Exception{
        if(admission.projectPins().length()>0){
            java.util.LinkedHashSet<String> ids=new java.util.LinkedHashSet<>();
            JSONArray existing=request.getJSONArray("sourceDependencies");for(int i=0;i<existing.length();i++)ids.add(existing.getString(i));
            for(int i=0;i<admission.projectPins().length();i++){JSONObject pin=admission.projectPins().getJSONObject(i);ids.add(retainProjectLease(pin));}
            request.put("reviewedGoalProjectPins",new JSONArray(admission.projectPins().toString())).put("sourceDependencies",new JSONArray(ids));
            validateReviewedGoalProjectPins(request);
        }
        if(admission.workPins().length()>0){
            java.util.LinkedHashSet<String> ids=new java.util.LinkedHashSet<>();
            JSONArray existing=request.getJSONArray("sourceDependencies"),backing=admission.workBacking().getJSONArray("source_ids");
            for(int i=0;i<existing.length();i++)ids.add(existing.getString(i));
            for(int i=0;i<backing.length();i++)ids.add(backing.getString(i));
            request.put("reviewedGoalWorkPins",new JSONArray(admission.workPins().toString())).put("reviewedGoalWorkBacking",admission.workBacking())
                .put("sourceDependencies",new JSONArray(ids));
            validateReviewedGoalWorkPins(request);
        }
    }
    String submitReviewedMechanismAcquisitionSequence(String project,String conversation,JSONArray choices,JSONObject context,JSONArray projectPins,JSONArray workPins)throws Exception{
        if(!reviewedResearchContextCurrent(project,conversation,context))throw new SecurityException("reviewed_goal_context_revoked");
        ReviewedGoalScope scope=new ReviewedGoalScope(project,conversation);
        ReviewedGoalOffer offer=reviewedGoalOffers.get(scope);
        if(offer==null||offer.objective()==null||!"asterion.control.reviewed-goal-replay-request/1".equals(offer.objective().opt("schema"))||
            offer.contextDigest().isEmpty()||!offer.contextDigest().equals(ControlCognitiveTasks.requestSha256(context)))
            throw new SecurityException("reviewed_goal_acquisition_receipt_required");
        ReviewedRepositoryScope admission=reviewedRepositoryScope(project,conversation,choices,context,projectPins,workPins);
        JSONArray approved=admission.approved();
        String base=context.optString("reviewedNativeModelTaskId","");
        String revision=base.isEmpty()?"":context.getString("modelRevision");
        JSONObject first=approved.getJSONObject(0);
        JSONObject request=ControlRepositoryAcquisition.bulkGroundingRequest(tasks,cognition,first.getString("taskId"),first.getString("snapshotDigest"),"und",base,revision)
            .put("conversation_id",conversation).put("reviewedGoal",offer.objective());
        if(approved.length()>1)request.put("reviewedGoalApprovedRepositories",approved);
        if(!admission.current())throw new SecurityException("reviewed_repository_revoked");
        if(!project.equals(request.optString("project"))||!reviewedResearchContextCurrent(project,conversation,context)||
            !reviewedGoalOffers.remove(scope,offer))throw new SecurityException("reviewed_goal_scope_changed");
        bindReviewedRepositoryScope(request,admission);
        return submit(new JSONObject().put("objective","Acquire additional native mechanisms from reviewed repository contracts")
            .put("request",request),false,true);
    }
    /** A local-work offer is a one-use, direct-owner semantic receipt, not
     * arbitrary operation JSON from a document. Each approved snapshot is
     * prepared by its owning pure repository engine. No publication occurs. */
    JSONObject submitReviewedLocalWork(String project,String conversation,JSONArray choices,JSONObject context,JSONArray projectPins,JSONArray workPins,JSONObject reviewedPlan)throws Exception{
        return submitReviewedLocalWork(project,conversation,choices,context,projectPins,workPins,reviewedPlan,false);
    }
    JSONObject submitReviewedLocalWork(String project,String conversation,JSONArray choices,JSONObject context,JSONArray projectPins,JSONArray workPins,JSONObject reviewedPlan,boolean learnWhenReady)throws Exception{
        if(!reviewedResearchContextCurrent(project,conversation,context))throw new SecurityException("reviewed_work_context_revoked");
        ReviewedGoalScope scope=new ReviewedGoalScope(project,conversation);
        ReviewedGoalOffer offer=reviewedGoalOffers.get(scope);
        if(offer==null||offer.objective()==null||!"asterion.control.reviewed-local-work/1".equals(offer.objective().opt("schema"))||
            !offer.contextDigest().equals(ControlCognitiveTasks.requestSha256(context)))throw new SecurityException("reviewed_local_work_receipt_required");
        JSONArray originalDependencies=context.getJSONArray("sourceDependencies");
        for(int i=0;i<originalDependencies.length();i++)if(ControlSourceVisualObjectiveEvidence.transientSourceRoot(originalDependencies.getString(i)))
            throw new SecurityException("durable_work_requires_retained_original_evidence");
        JSONObject plan=offer.objective().getJSONObject("plan");
        if(reviewedPlan==null||!ControlCognitiveTasks.requestSha256(plan).equals(ControlCognitiveTasks.requestSha256(reviewedPlan)))
            throw new SecurityException("reviewed_local_work_arguments_changed");
        ControlReviewedLocalWork.Capability capability=ControlReviewedLocalWork.capability(plan);
        if(capability==null)throw new SecurityException("unregistered_reviewed_local_work");
        // A planned step is bound to the exact snapshot the native proof
        // selected. The owner may accept or cancel, not substitute a different
        // repository under the existing plan receipt.
        String plannedSnapshot=offer.objective().optString("snapshotDigest","");
        if(!plannedSnapshot.isEmpty()&&(choices==null||choices.length()!=1||
            !plannedSnapshot.equals(choices.getJSONObject(0).opt("snapshotDigest"))))
            throw new SecurityException("planned_local_work_snapshot_changed");
        ReviewedRepositoryScope admission=reviewedRepositoryScope(project,conversation,choices,context,projectPins,workPins);
        java.util.ArrayList<JSONObject> prepared=new java.util.ArrayList<>();
        JSONArray failures=new JSONArray(),queued=new JSONArray(),approved=admission.approved();
        if(ControlReviewedLocalWork.COMPLETE_SYSTEM.equals(capability.id())){
            JSONObject exact=ControlIndexedSystemInvention.reviewWholeGoal(tasks,cognition,project,conversation,plan.getJSONObject("inputs").getString("objective"),approved);
            if(!admission.current()||!reviewedResearchContextCurrent(project,conversation,context)||!reviewedGoalOffers.remove(scope,offer))
                throw new SecurityException("reviewed_original_system_source_changed");
            JSONObject request=ControlSourceConstructionCompetence.admit(tasks,cognition,ControlIndexedSystemInvention.admit(tasks,cognition,exact),exact.getString("originalObjective"),exact.getJSONObject("localBudget").getLong("memoryBytes"),this::cognitiveQuantum);
            String digest=exact.getString("reviewDigest"),id="reviewed-work:"+sha256(offer.invocation()+"\n"+capability.id()+"\n"+digest);
            submit(new JSONObject().put("id",id).put("objective",capability.title()).put("request",request),false,false,false,false,false,false,false,false,ReviewedToolAuthority.INDEXED_SYSTEM_INVENTION);
            queued.put(new JSONObject().put("taskId",id).put("snapshotDigest",digest));
            return new JSONObject().put("schema","asterion.control.reviewed-local-work-queue/1").put("capability",capability.id()).put("queued",queued).put("blocked",failures).put("workflowLearningRequested",false).put("workflowLearningAuthorized",false);
        }

        for(int i=0;i<approved.length();i++){
            JSONObject row=approved.getJSONObject(i);
            try{
                JSONObject request=ControlReviewedLocalWork.request(plan,tasks,cognition,row.getString("taskId"),row.getString("snapshotDigest"))
                    .put("conversation_id",conversation).put("reviewedLocalWorkObjective",offer.objective());
                if(!project.equals(request.optString("project")))throw new SecurityException("reviewed_work_scope_changed");
                if(ControlRepositoryAcquisition.PRODUCT_DESIGN_OPERATION.equals(request.opt("operation"))){
                    // The single-use reviewed owner offer already binds the
                    // exact delivered context. Load the workshop from that
                    // context, never caller supplied plan data.
                    JSONObject workshop=context.getJSONObject("discourse").getJSONObject("productArchitectureDraft"),body=workshop.getJSONObject("body");
                    if(!request.getString("workshopDigest").equals(workshop.opt("digest"))||
                        !request.getString("originalWorkshopObjective").equals(body.getJSONObject("outline").opt("originalIdea"))||
                        !"asterion.control.product-definition-dialogue/1".equals(body.opt("schema")))
                        throw new SecurityException("reviewed_product_workshop_changed");
                    java.util.HashSet<String> roots=new java.util.HashSet<>();
                    JSONArray contextRoots=context.getJSONArray("sourceDependencies"),workshopRoots=body.getJSONArray("sourceDependencies");
                    for(int j=0;j<contextRoots.length();j++)roots.add(contextRoots.getString(j));
                    for(int j=0;j<workshopRoots.length();j++)if(!roots.contains(workshopRoots.getString(j)))throw new SecurityException("reviewed_product_original_source_missing");
                    request.put("workshop",new JSONObject(workshop.toString()));
                }
                bindReviewedRepositoryScope(request,admission);
                if(!plannedSnapshot.isEmpty())bindPlannedRepositoryContext(request,context,offer.objective());
                prepared.add(request);
            }catch(IllegalArgumentException|org.json.JSONException unavailable){
                // An inapplicable entry on one exact repository does not
                // suppress independently applicable approved work.
                failures.put(new JSONObject().put("taskId",row.getString("taskId")).put("snapshotDigest",row.getString("snapshotDigest")).put("reason","selected capability is not applicable to this exact snapshot"));
            }
        }
        if(!admission.current()||!reviewedResearchContextCurrent(project,conversation,context)||!reviewedGoalOffers.remove(scope,offer))
            throw new SecurityException("reviewed_work_scope_changed");
        boolean learningAuthorized=learnWhenReady&&prepared.size()>=3;
        if(learningAuthorized){
            JSONArray learningScope=new JSONArray();
            for(JSONObject request:prepared){
                String digest=request.getString("retainedIndexDigest");
                String id="reviewed-work:"+sha256(offer.invocation()+"\n"+capability.id()+"\n"+digest);
                learningScope.put(new JSONObject().put("taskId",id).put("snapshotDigest",digest));
            }
            for(JSONObject request:prepared)request.put("reviewedWorkflowLearningAuthorized",true)
                .put("reviewedWorkflowLearningScope",new JSONArray(learningScope.toString()));
        }
        for(JSONObject request:prepared){
            String digest=request.getString("retainedIndexDigest");boolean current;
            try{current=admission.current()&&reviewedResearchContextCurrent(project,conversation,context);}catch(Exception revoked){current=false;}
            if(!current){failures.put(new JSONObject().put("snapshotDigest",digest).put("reason","reviewed source changed before queueing"));continue;}
            String id="reviewed-work:"+sha256(offer.invocation()+"\n"+capability.id()+"\n"+digest);
            try{
                submit(new JSONObject().put("id",id).put("objective",capability.title()).put("request",request),false,true);
                queued.put(new JSONObject().put("taskId",id).put("snapshotDigest",digest));
            }catch(Exception unavailable){
                // If notification failed after the encrypted task was saved,
                // read the exact receipt instead of duplicating or claiming
                // failure for an existing objective.
                boolean retained=false;
                try{
                    JSONObject saved=tasks.task(id).getJSONObject("request");
                    retained=digest.equals(saved.opt("retainedIndexDigest"))&&project.equals(saved.opt("project"))&&conversation.equals(saved.opt("conversation_id"))&&
                        ControlCognitiveTasks.requestSha256(offer.objective()).equals(ControlCognitiveTasks.requestSha256(saved.getJSONObject("reviewedLocalWorkObjective")));
                }catch(Exception missing){}
                if(retained)queued.put(new JSONObject().put("taskId",id).put("snapshotDigest",digest));
                else failures.put(new JSONObject().put("snapshotDigest",digest).put("reason","local Work queue receipt could not be confirmed"));
            }
        }
        return new JSONObject().put("schema","asterion.control.reviewed-local-work-queue/1").put("capability",capability.id())
            .put("queued",queued).put("blocked",failures).put("workflowLearningRequested",learnWhenReady)
            .put("workflowLearningAuthorized",learningAuthorized).put("objectiveComplete",false).put("externalEffectsAuthorized",false);
    }
    private final ThreadLocal<Set<String>> validatingGoalWork=new ThreadLocal<>();
    private static String verifiedGoalWorkRoot(JSONObject pin,String project,String conversation)throws Exception{
        if(pin==null||pin.length()!=5||!project.equals(pin.opt("project"))||!conversation.equals(pin.opt("conversation")))
            throw new SecurityException("reviewed_goal_work_pin_scope_changed");
        String id=pin.getString("taskId"),digest=pin.getString("resultDigest");
        if(id.isBlank()||!digest.matches("[0-9a-f]{64}"))throw new SecurityException("reviewed_goal_work_pin_invalid");
        String root="reviewed-work:"+ControlCognitiveTasks.requestSha256(new JSONObject().put("id",id).put("digest",digest));
        if(!root.equals(pin.opt("sourceRoot")))throw new SecurityException("reviewed_goal_work_pin_changed");
        return root;
    }
    private JSONObject reviewedGoalWorkBacking(String project,String conversation,JSONArray pins)throws Exception{
        java.util.TreeSet<String> sources=new java.util.TreeSet<>(),records=new java.util.TreeSet<>();
        Set<String> open=validatingGoalWork.get();boolean outer=open==null;
        if(outer){open=new java.util.HashSet<>();validatingGoalWork.set(open);}
        try{
            for(int i=0;pins!=null&&i<pins.length();i++){
                JSONObject pin=pins.getJSONObject(i);verifiedGoalWorkRoot(pin,project,conversation);
                String id=pin.getString("taskId"),digest=pin.getString("resultDigest");
                if(!open.add(id))throw new SecurityException("cyclic_reviewed_goal_work_evidence");
                try{
                    ControlWorkEvidence.CheckedReceipt admission=ControlWorkEvidence.checkedReceipt(tasks,cognition,project,conversation,id,digest);
                    if(!pin.getString("sourceRoot").equals(admission.root()))
                        throw new SecurityException("reviewed_goal_work_result_changed");
                    JSONObject task=admission.task(),backing=ControlNativeCognition.evidenceDependencies(cognition.evidenceMetadata(),
                        task.getJSONObject("request"),task.getJSONObject("result"));
                    JSONArray sourceIds=backing.getJSONArray("source_ids"),recordIds=backing.getJSONArray("record_ids");
                    for(int j=0;j<sourceIds.length();j++)sources.add(sourceIds.getString(j));
                    for(int j=0;j<recordIds.length();j++)records.add(recordIds.getString(j));
                    if(!admission.lease().current())throw new SecurityException("reviewed_goal_work_result_revoked");
                }finally{open.remove(id);}
            }
        }finally{if(outer)validatingGoalWork.remove();}
        return new JSONObject().put("source_ids",new JSONArray(sources)).put("record_ids",new JSONArray(records));
    }
    void validateReviewedGoalWorkPins(JSONObject request)throws Exception{
        JSONArray pins=request.optJSONArray("reviewedGoalWorkPins");if(pins==null)return;
        JSONObject current=reviewedGoalWorkBacking(request.getString("project"),request.getString("conversation_id"),pins);
        if(!ControlCognitiveTasks.requestSha256(current).equals(ControlCognitiveTasks.requestSha256(request.getJSONObject("reviewedGoalWorkBacking"))))
            throw new SecurityException("reviewed_goal_work_backing_revoked_or_changed");
    }
    // A native Work source identity for a specialist-owned original. The
    // device record contains only the exact revocable lease descriptor, not
    // document text, rendered DOM, pixel data or a second source store.
    private static String verifiedProjectLeaseRoot(JSONObject pin)throws Exception{
        if(pin==null||pin.length()!=4)throw new SecurityException("reviewed_project_source_pin_invalid");
        String project=pin.getString("project"),id=pin.getString("id"),digest=pin.getString("sha256");
        if(project.isBlank()||id.isBlank()||project.contains("\n")||id.contains("\n")||!digest.matches("[0-9a-f]{64}"))
            throw new SecurityException("reviewed_project_source_pin_invalid");
        String root="reviewed-project:"+sha256(project+"\n"+id+"\n"+digest);
        if(!root.equals(pin.opt("sourceRoot")))throw new SecurityException("reviewed_project_source_pin_changed");
        return root;
    }
    private static String projectLeaseText(JSONObject pin)throws Exception{
        return new JSONObject().put("schema","asterion.control.specialist-project-source-lease/1")
            .put("project",pin.getString("project")).put("id",pin.getString("id")).put("sha256",pin.getString("sha256")).toString();
    }
    private boolean projectLeaseCurrent(JSONObject pin)throws Exception{
        String root=verifiedProjectLeaseRoot(pin);
        if(!ControlAssistantMemory.projectSourceRevisionCurrent(app,pin.getString("project"),pin.getString("id"),pin.getString("sha256")))return false;
        JSONObject row=cognition.sourceSnapshot(root);
        return row!=null&&"device".equals(row.opt("kind"))&&"Control".equals(row.opt("project"))&&
            pin.getString("sha256").equals(row.opt("revision"))&&projectLeaseText(pin).equals(row.opt("text"));
    }
    private String retainProjectLease(JSONObject pin)throws Exception{
        String root=verifiedProjectLeaseRoot(pin);
        if(!ControlAssistantMemory.projectSourceRevisionCurrent(app,pin.getString("project"),pin.getString("id"),pin.getString("sha256")))
            throw new SecurityException("reviewed_goal_project_source_revoked");
        if(cognition.sourceSnapshot(root)==null)cognition.apply("source.put",new JSONObject().put("id",root).put("kind","device")
            .put("project","Control").put("revision",pin.getString("sha256")).put("text",projectLeaseText(pin)),"device:control");
        if(!projectLeaseCurrent(pin))throw new SecurityException("reviewed_goal_project_lease_changed");
        return root;
    }
    void validateReviewedGoalProjectPins(JSONObject request)throws Exception{
        JSONArray pins=request.optJSONArray("reviewedGoalProjectPins");
        if(pins==null)return;
        Set<String> roots=new java.util.HashSet<>();
        JSONArray dependencies=request.getJSONArray("sourceDependencies");
        for(int i=0;i<dependencies.length();i++)roots.add(dependencies.getString(i));
        for(int i=0;i<pins.length();i++){
            JSONObject pin=pins.getJSONObject(i);String root=verifiedProjectLeaseRoot(pin);
            if(!roots.contains(root)||!projectLeaseCurrent(pin))throw new SecurityException("reviewed_goal_project_source_revoked");
        }
    }
    // A pre-commit deletion witness survives a crash between the specialist
    // SQLite transaction and the native task/store revocation fence.
    static void prepareSpecialistSourceDeletion(Context context,String project,String id,String digest)throws Exception{
        String root="reviewed-project:"+sha256(project+"\n"+id+"\n"+digest);
        JSONObject pin=new JSONObject().put("project",project).put("id",id).put("sha256",digest).put("sourceRoot",root);
        verifiedProjectLeaseRoot(pin);
        android.content.SharedPreferences journal=context.getSharedPreferences("native_cognition_lifecycle",Context.MODE_PRIVATE);
        if(!journal.edit().putString("reviewed-project-revoke:"+root,pin.toString()).commit())
            throw new java.io.IOException("specialist_source_deletion_intent_not_durable");
    }
    static void completeSpecialistSourceDeletion(){
        ControlCognitionRuntime current=existing();if(current!=null)current.scheduleDeletionRecovery();
    }
    JSONArray reviewedGoalContinuationChoices(String priorId,String priorDigest)throws Exception{
        Set<String> studied=ControlRepositoryAcquisition.reviewedGoalSnapshots(tasks,cognition,priorId,priorDigest);
        JSONObject prior=tasks.task(priorId);if(prior.has("reviewedGoalContinuationChild"))return new JSONArray();
        String project=prior.getJSONObject("request").getString("project");
        JSONArray choices=reviewedRepositoryChoices(project),available=new JSONArray();
        for(int i=0;i<choices.length();i++){
            JSONObject row=choices.getJSONObject(i);
            if(!studied.contains(row.getString("snapshotDigest")))available.put(row);
        }
        return available;
    }
    String submitReviewedGoalContinuation(String priorId,String priorDigest,String indexId,String digest)throws Exception{
        JSONObject request=ControlRepositoryAcquisition.continueReviewedGoal(tasks,cognition,priorId,priorDigest,indexId,digest);
        return submit(new JSONObject().put("objective","Continue original native goal across another reviewed repository")
            .put("request",request),false,true);
    }
    JSONObject reviewedIsolatedDraftProgress(String project,String conversation,String maintenanceId)throws Exception{
        return ControlReviewedWorkProgress.isolatedDraft(tasks,cognition,project,conversation,maintenanceId);
    }
    JSONArray reviewedLocalWorkProgress(String project,String conversation,String root)throws Exception{
        JSONArray rows=ControlReviewedWorkProgress.read(tasks,project,conversation,root);
        for(int i=0;i<rows.length();i++){
            JSONObject row=rows.getJSONObject(i);
            for(JSONObject receipt:new JSONObject[]{row,row.optJSONObject("workflowLearning")}){
                if(receipt==null||!receipt.optBoolean("reviewable"))continue;
                try{
                    var admitted=reviewedWork(project,conversation,receipt.getString("taskId"),receipt.getString("resultDigest"));
                    if(!admitted.lease().current())throw new SecurityException("work_source_changed");
                }catch(Exception revoked){
                    receipt.put("reviewable",false).put("status","source unavailable");receipt.remove("resultDigest");
                }
            }
            if(row.optBoolean("reviewable")){
                try{
                    JSONObject draft=reviewedIsolatedDraftProgress(project,conversation,row.getString("taskId"));
                    if(draft!=null)row.put("isolatedDraft",draft);
                }catch(Exception revoked){/* original receipt remains independently reviewable */}
            }
            if(row.optBoolean("reviewable")&&row.optBoolean("plannedOperation")){
                JSONArray origins=new JSONArray(),pins=row.optJSONArray("originalReviewedWorkPins");
                for(int j=0;pins!=null&&j<pins.length();j++){
                    JSONObject pin=pins.getJSONObject(j);
                    var original=reviewedWork(project,conversation,pin.getString("taskId"),pin.getString("resultDigest"));
                    if(!original.lease().current()||!pin.getString("sourceRoot").equals(original.evidence().opt("sourceRoot")))
                        throw new SecurityException("original_planned_goal_work_revoked");
                    JSONObject work=tasks.task(pin.getString("taskId"));
                    origins.put(new JSONObject().put("taskId",pin.getString("taskId")).put("name",work.optString("objective","Reviewed original Work"))
                        .put("resultDigest",pin.getString("resultDigest")));
                }
                row.put("originalReviewedWork",origins);
                JSONObject modelPin=row.optJSONObject("originalReviewedModelPin");
                if(modelPin!=null){
                    try{
                        var model=reviewedNativeModel(project,conversation,modelPin.getString("taskId"),modelPin.getString("resultDigest"),modelPin.getString("revision"));
                        if(!model.current())throw new SecurityException("original_planned_goal_model_revoked");
                        row.put("originalReviewedModel",new JSONObject(modelPin.toString()).put("name",tasks.task(modelPin.getString("taskId")).optString("objective","Reviewed original model")));
                    }catch(Exception unavailable){row.put("originalReviewedModelUnavailable",true);}
                }
            }
        }
        return rows;
    }
    JSONArray reviewedCrossGoalWorkflowChoices(String project,String conversation,String capability)throws Exception{
        if(project.isBlank()||conversation.isBlank()||capability.isBlank())throw new SecurityException("workflow_learning_scope_required");
        JSONArray current=reviewedWorkChoices(project,conversation),out=new JSONArray();
        for(int i=0;i<current.length();i++){
            JSONObject choice=current.getJSONObject(i);
            try{
                ControlWorkEvidence.CheckedReceipt original=ControlWorkEvidence.checkedReceipt(tasks,cognition,project,conversation,
                    choice.getString("taskId"),choice.getString("resultDigest"));
                if(!"reviewed-local-work-result".equals(original.kind()))continue;
                JSONObject goal=original.task().getJSONObject("request").getJSONObject("reviewedLocalWorkObjective");
                if(!capability.equals(goal.getJSONObject("plan").opt("capability")))continue;
                out.put(new JSONObject().put("taskId",choice.getString("taskId")).put("resultDigest",choice.getString("resultDigest"))
                    .put("name",choice.optString("name","Native Work")).put("state",choice.optString("state"))
                    .put("originalGoalSource",goal.optString("originalGoalSource",goal.optString("sourceRoot")))
                    .put("snapshotDigest",original.task().getJSONObject("request").getString("retainedIndexDigest")));
            }catch(SecurityException|IllegalArgumentException unavailable){/* No stale Work proposal. */}
        }
        return out;
    }
    synchronized String submitReviewedWorkflowLearningAcrossGoals(String project,String conversation,JSONArray choices)throws Exception{
        return submitWorkflowLearningCandidate(ControlReviewedWorkflowLearning.acrossGoals(tasks,cognition,project,conversation,choices));
    }
    synchronized String submitReviewedWorkflowLearning(String project,String conversation,String root,JSONArray choices)throws Exception{
        return submitWorkflowLearningCandidate(ControlReviewedWorkflowLearning.request(tasks,cognition,project,conversation,root,choices));
    }
    private String submitWorkflowLearningCandidate(JSONObject request)throws Exception{
        String id="reviewed-workflow:"+ControlCognitiveTasks.requestSha256(request);
        JSONObject prior=null;try{prior=tasks.task(id);}catch(IllegalArgumentException absent){}
        if(prior!=null){ControlReviewedWorkflowLearning.validateCurrent(tasks,cognition,prior.getJSONObject("request"));return id;}
        return submit(new JSONObject().put("id",id).put("objective","Acquire reusable engineering transition from actual source-disjoint Work receipts").put("request",request),false,false,true);
    }
    String submitRepositoryFocusedMaintenance(String indexId,String digest,String objective,boolean prepareCandidate)throws Exception{
        JSONObject request=ControlRepositoryAcquisition.maintenanceFocusRequest(tasks,cognition,indexId,digest,objective);
        if(prepareCandidate)request.put("reviewedDraftContinuationAuthorized",true);
        return submit(new JSONObject().put("objective",objective).put("request",request),false,true);
    }
    String submitInventedInterface(String objective)throws Exception{
        if(objective==null||objective.isBlank())throw new IllegalArgumentException("Describe the original application interaction and behavior");
        JSONObject request=new JSONObject().put("operation","cognition.engineering.interface.invent").put("objective",objective)
            .put("sourceRoot","owner-original-objective:"+sha256(objective));
        return submit(new JSONObject().put("objective",objective).put("request",request));
    }
    String submitInventedMechanism(String objective)throws Exception{
        if(objective==null||objective.isBlank())throw new IllegalArgumentException("Describe the original computational objective");
        JSONObject request=new JSONObject().put("operation","cognition.engineering.mechanism.invent").put("objective",objective)
            .put("sourceRoot","owner-original-objective:"+sha256(objective));
        return submit(new JSONObject().put("objective",objective).put("request",request));
    }
    String submitSourceInventedMechanism(String indexId,String digest,String objective)throws Exception{
        JSONObject request=ControlRepositoryAcquisition.sourceMechanismRequest(tasks,cognition,indexId,digest,objective);
        return submit(new JSONObject().put("objective",objective).put("request",request),false,true);
    }
    String submitRepositoryObjectiveRepair(String indexId,String digest,String objective)throws Exception{
        JSONObject request=ControlRepositoryAcquisition.objectiveRepairRequest(tasks,cognition,indexId,digest,objective);
        return submit(new JSONObject().put("objective",objective).put("request",request),false,true);
    }
    /** Dedicated admission identity for a reviewed Nexus investigation.
     * Its encrypted Work journal retains the ID even if the task is deleted. */
    String submitNexusInvestigation(String indexId,String digest,String objective,String admission)throws Exception{
        JSONObject request=ControlRepositoryAcquisition.objectiveRepairRequest(tasks,cognition,indexId,digest,objective);
        return submit(new JSONObject().put("id",admission).put("nexusInvestigationAdmission",admission).put("objective",objective).put("request",request),false,true);
    }
    boolean nexusInvestigationAdmitted(String admission){return tasks.nexusInvestigationAdmitted(admission);}
    String submitRepositoryAuthoredRepair(String probeId,String resultDigest)throws Exception{
        JSONObject request=ControlRepositoryAcquisition.authoredRepairRequest(tasks,cognition,probeId,resultDigest);
        return submit(new JSONObject().put("objective","Prepare an isolated correction from original repository-authored test evidence").put("request",request),false,true);
    }
    String submitRepositoryCompilerRepair(String indexId,String digest,String objective,JSONObject observation,JSONArray signatures)throws Exception{
        JSONObject request=ControlRepositoryAcquisition.compilerRepairRequest(tasks,cognition,indexId,digest,objective,observation,signatures);
        return submit(new JSONObject().put("objective",objective).put("request",request),false,true);
    }
    String submitRepositoryCompilerAssessment(String priorId,String resultDigest,JSONObject observation)throws Exception{
        JSONObject request=ControlRepositoryAcquisition.compilerContinuationRequest(tasks,cognition,priorId,resultDigest,observation);
        return submit(new JSONObject().put("objective",request.getString("probeObjective")).put("request",request),false,true);
    }
    String submitRepositoryProbe(String indexId,String digest,String objective)throws Exception{
        JSONObject request=ControlRepositoryAcquisition.probeRequest(tasks,cognition,indexId,digest,objective);
        return submit(new JSONObject().put("objective",objective.isBlank()?"Explore original repository behavior through typed cases":objective).put("request",request),false,true);
    }
    String submitRepositoryMaintenance(String indexId,String digest)throws Exception{return submitRepositoryMaintenance(indexId,digest,false);}
    String submitRepositoryMaintenance(String indexId,String digest,boolean prepareCandidate)throws Exception{
        JSONObject request=ControlRepositoryAcquisition.maintenanceRequest(tasks,cognition,indexId,digest);
        if(prepareCandidate)request.put("reviewedDraftContinuationAuthorized",true);
        return submit(new JSONObject().put("objective",prepareCandidate?"Assess original repository and prepare a compatible isolated candidate":"Maintain indexed original repository from actual test contracts")
            .put("request",request),false,true);
    }
    String submitRepositoryMaintenanceEntry(String indexId,String digest,JSONObject entry)throws Exception{
        JSONObject request=ControlRepositoryAcquisition.maintenanceEntryRequest(tasks,cognition,indexId,digest,entry);
        return submit(new JSONObject().put("objective","Assess and repair selected original source entry: "+entry.getString("symbol"))
            .put("request",request),false,true);
    }
    String submitRepositoryContracts(String indexId,String digest,JSONObject entry)throws Exception{
        JSONObject request=ControlRepositoryAcquisition.contractsRequest(tasks,cognition,indexId,digest,entry);
        return submit(new JSONObject().put("objective","Recover exact original test contracts: "+entry.getString("symbol")).put("request",request),false,true);
    }
    String submitContractRepair(String contractId,String digest,String fitRoot)throws Exception{
        JSONObject request=ControlRepositoryAcquisition.contractRepairRequest(tasks,cognition,contractId,digest,fitRoot);
        return submit(new JSONObject().put("objective","Repair from original source-authored contracts: "+request.getJSONObject("entry").getString("symbol")).put("request",request),false,true);
    }
    String submitContractGrounding(String contractId,String digest,String fitRoot,String name,String language,String baseTaskId,String baseRevision)throws Exception{
        JSONObject request=ControlRepositoryAcquisition.contractGroundingRequest(tasks,cognition,contractId,digest,fitRoot,name,language,baseTaskId,baseRevision);
        return submit(new JSONObject().put("objective","Acquire source-linked native mechanism from original contracts: "+name).put("request",request),false,true);
    }
    String submitRepositoryGrounding(String executionId,String digest,String name,String language,JSONArray evaluation)throws Exception{
        return submitRepositoryGrounding(executionId,digest,name,language,evaluation,"","");
    }
    String submitRepositoryGrounding(String executionId,String digest,String name,String language,JSONArray evaluation,String baseTaskId,String baseRevision)throws Exception{
        JSONObject request=ControlRepositoryAcquisition.groundingRequest(tasks,cognition,executionId,digest,name,language,evaluation,baseTaskId,baseRevision);
        return submit(new JSONObject().put("objective","Acquire reusable source mechanism: "+name).put("request",request)
            .put("dependencies",new JSONArray().put(executionId)),false,true);
    }
    String submitRepositoryRepair(String indexTaskId,String indexDigest,JSONObject entry,JSONArray referenceEntries,JSONArray observations,JSONArray checks)throws Exception{
        return submitRepositoryRepair(indexTaskId,indexDigest,entry,referenceEntries,observations,checks,referenceEntries!=null&&referenceEntries.length()==0);
    }
    String submitRepositoryRepair(String indexTaskId,String indexDigest,JSONObject entry,JSONArray referenceEntries,JSONArray observations,JSONArray checks,boolean discover)throws Exception{
        JSONObject request=ControlRepositoryAcquisition.repairRequest(tasks,cognition,indexTaskId,indexDigest,entry,referenceEntries,observations,checks,discover);
        return submit(new JSONObject().put("objective","Propose repair of "+entry.optString("module",entry.optString("path"))+" · "+entry.getString("symbol")).put("request",request),false,true);
    }
    private String submit(JSONObject specification,boolean corpusAuthority)throws Exception{return submit(specification,corpusAuthority,false);}
    String submitLanguageTrial(String taskId,String revision,String objective,String language)throws Exception{
        JSONObject request=ControlLanguageTrial.request(tasks,cognition,taskId,revision,objective,language);
        return submit(new JSONObject().put("objective","Evaluate retained model: "+objective).put("request",request),false,false,true);
    }
    String submitLanguageIntegration(String id,String revision,String digest,JSONArray observations,JSONArray retention,JSONObject policy)throws Exception{
        JSONObject request=ControlLanguageTrial.Integration.request(tasks,cognition,id,revision,digest,observations,retention,policy);
        return submit(new JSONObject().put("objective","Integrate new independently evidenced language competence").put("request",request),false,false,true);
    }
    String submitParaphraseIntegration(String id,String revision,String digest,JSONArray examples)throws Exception{
        JSONObject request=ControlLanguageTrial.Integration.paraphrases(tasks,cognition,id,revision,digest,examples);
        return submit(new JSONObject().put("objective","Learn independently confirmed new request phrasing").put("request",request),false,false,true);
    }
    String submitTransitionTrial(String taskId,String digest,String objective,String language,JSONArray premises)throws Exception{
        JSONObject request=ControlLanguageTrial.TransitionTrial.request(tasks,cognition,taskId,digest,objective,language,premises);
        return submit(new JSONObject().put("objective","Plan with retained transition: "+objective).put("request",request),false,false,true);
    }
    private String submit(JSONObject specification,boolean corpusAuthority,boolean repositoryAuthority)throws Exception{
        return submit(specification,corpusAuthority,repositoryAuthority,false);
    }
    private String submit(JSONObject specification,boolean corpusAuthority,boolean repositoryAuthority,boolean trialAuthority)throws Exception{
        return submit(specification,corpusAuthority,repositoryAuthority,trialAuthority,false);
    }
    String submitHybridWorkflow(JSONObject owner,JSONObject nativeResult)throws Exception{
        JSONObject request=ControlHybridWork.prepare(app,owner,nativeResult);
        return submit(new JSONObject().put("objective","Execute owner-admitted hybrid workflow "+request.getString("workflowName")).put("request",request),false,false,false,true);
    }
    private String submit(JSONObject specification,boolean corpusAuthority,boolean repositoryAuthority,boolean trialAuthority,boolean hybridAuthority)throws Exception{
        return submit(specification,corpusAuthority,repositoryAuthority,trialAuthority,hybridAuthority,false);
    }
    String submitSourceCompetence(JSONObject ownerRequest)throws Exception{
        JSONObject request=new JSONObject(ownerRequest.toString());ControlSourceCompetence.validateOwnerRequest(request);request.put("sourceCompetenceOwnerAdmitted",true);
        return submit(new JSONObject().put("objective","Retain and use independent source engineering competence").put("request",request),false,false,false,false,true);
    }
    String submitSourceSuccession(JSONObject ownerRequest)throws Exception{
        JSONObject request=new JSONObject(ownerRequest.toString());ControlSourceSuccession.validateOwnerRequest(request);request.put("sourceSuccessionOwnerAdmitted",true);
        return submit(new JSONObject().put("objective","Qualify, invoke or roll back explicitly owner-admitted isolated native source component").put("request",request),false,false,false,false,false,true);
    }
    private String submit(JSONObject specification,boolean corpusAuthority,boolean repositoryAuthority,boolean trialAuthority,boolean hybridAuthority,boolean sourceCompetenceAuthority)throws Exception{
        return submit(specification,corpusAuthority,repositoryAuthority,trialAuthority,hybridAuthority,sourceCompetenceAuthority,false);
    }
    JSONObject privateEvidenceWorkbook(String task,String pin,String selectedScope,JSONArray selected)throws Exception{return ControlPrivateEvidenceWorkbook.prepare(tasks,cognition,task,pin,selectedScope,selected,this::cognitiveQuantum);}
    JSONObject privateMeasurementPlot(String task,String pin)throws Exception{return ControlMeasurementPlot.prepare(tasks,cognition,task,pin);}
    void verifyPrivateWorkbookOrigin(String task,String pin)throws Exception{ControlPrivateEvidenceWorkbook.current(tasks,cognition,task,pin);}
    JSONObject privatePortableSkillExport(String task,String resultPin)throws Exception{return ControlPrivateLabSkill.portableExport(tasks,cognition,task,resultPin,this::cognitiveQuantum);}
    void verifyPrivatePortableSkillOrigin(String task,String resultPin,String artifactPin)throws Exception{ControlPrivateLabSkill.verifyPortableOrigin(tasks,cognition,task,resultPin,artifactPin);}
    JSONObject projectExperimentChoices(String id,String pin)throws Exception{return ControlProjectIntervention.preview(tasks,nativeCognition,cognition,id,pin,this::cognitiveQuantum);}
    String runProjectExperiment(JSONObject scope,JSONObject plan)throws Exception{JSONObject reviewed=projectExperimentChoices(scope.getString("taskId"),scope.getString("resultPin"));ControlProjectIntervention.select(reviewed,plan);JSONObject r=ControlProjectIntervention.admit(tasks,nativeCognition,cognition,scope,plan);return submit(new JSONObject().put("objective","Isolate which model inputs reproduce the selected observed difference").put("request",r),false,false,false,false,false,false,false,false,ReviewedToolAuthority.MODEL_EXPERIMENT);}
    JSONObject reviewRetainedContractDefinition(String project,JSONObject selected)throws Exception{return ControlContractWork.reviewDefinition(cognition,project,selected);}
    JSONObject sourceContractDesigns(JSONObject reviewed,String goal,JSONObject inputs)throws Exception{JSONObject p=ControlContractWork.purposeFromReview(cognition,reviewed,goal,inputs);return new JSONObject().put("purpose",p).put("designs",ControlContractWork.designs(cognition,p,this::cognitiveQuantum));}
    private final ControlContractWork.ReviewSlot contractReadReview=new ControlContractWork.ReviewSlot();
    JSONObject nextContractGet(JSONObject p,JSONObject d)throws Exception{return contractReadReview.issue(ControlContractWork.next(app,tasks,cognition,p,d,new JSONArray(),ControlIntegrationServices.pairedScope(app),this::cognitiveQuantum));}
    JSONObject reuseContractGet(String id,String pin,JSONObject newPublicInputs)throws Exception{return contractReadReview.issue(ControlContractWork.reuse(app,tasks,cognition,id,pin,newPublicInputs,this::cognitiveQuantum));}
    JSONObject continueContractGet(String id,String pin)throws Exception{return contractReadReview.issue(ControlContractWork.continueReview(app,tasks,cognition,id,pin,this::cognitiveQuantum));}
    void discardContractGet(JSONObject reviewed){contractReadReview.discard(reviewed);}
    String admitContractGet(JSONObject reviewed)throws Exception{JSONObject bare=contractReadReview.consume(reviewed);JSONObject req=ControlContractWork.admit(app,tasks,cognition,bare,this::cognitiveQuantum);return submit(new JSONObject().put("objective",bare.getJSONObject("purpose").getString("objective")).put("request",req),false,false,false,false,false,false,false,false,ReviewedToolAuthority.ONE_PUBLIC_CONTRACT_GET);}
    JSONObject reviewProjectCompetenceAcquisition(String project,String conversation,JSONObject goalDraft,JSONObject selectedGap,
        JSONArray selectedSources,JSONArray fitSourceIds,JSONArray evaluationSourceIds,JSONArray operatorSourceIds,String scopeDigest,String mappingDigest)throws Exception{
        return ControlCompetenceAcquisitionWork.review(app,tasks,cognition,nativeCognition,project,conversation,goalDraft,selectedGap,
            selectedSources,fitSourceIds,evaluationSourceIds,operatorSourceIds,scopeDigest,mappingDigest,this::cognitiveQuantum);
    }
    /** Reopen an actual ordinary native error from the exact selected
     * source partitions. This is a read-only candidate mapping review, not
     * independent qualification or permission to replace a retained skill. */
    JSONObject ordinaryProjectCompetenceRevisionChoices(String project,String conversation,String objective,JSONArray refs,JSONArray fit,JSONArray evaluation,JSONArray operators)throws Exception{
        return ControlGoalWorkflowSynthesis.acquireCompetence(app,tasks,cognition,nativeCognition,project,conversation,null,null,refs,fit,evaluation,operators,
            null,null,null,null,null,objective,this::cognitiveQuantum);
    }
    JSONObject previewOrdinaryProjectCompetenceRevision(String project,String conversation,JSONObject goal,JSONObject curriculum,JSONArray refs,JSONArray fit,JSONArray evaluation,JSONArray operators)throws Exception{
        return ControlGoalWorkflowSynthesis.acquireCompetence(app,tasks,cognition,nativeCognition,project,conversation,goal,null,refs,fit,evaluation,operators,
            null,null,null,null,curriculum,null,this::cognitiveQuantum);
    }
    JSONObject reviewOrdinaryProjectCompetenceRevision(String project,String conversation,JSONObject goal,JSONObject curriculum,JSONArray refs,JSONArray fit,JSONArray evaluation,JSONArray operators,String scope,String mapping)throws Exception{
        return ControlCompetenceAcquisitionWork.review(app,tasks,cognition,nativeCognition,project,conversation,goal,null,refs,fit,evaluation,operators,scope,mapping,null,curriculum,this::cognitiveQuantum);
    }
    JSONObject failedProjectCompetenceRevisionBasis(String project,String conversation,String task,String resultPin)throws Exception{
        ControlCompetenceAcquisitionWork.PriorFailure prior=ControlCompetenceAcquisitionWork.priorFailure(tasks,project,conversation,new JSONObject().put("taskId",task).put("resultPin",resultPin));
        return new JSONObject().put("reviewedPriorFailureRef",prior.reference()).put("originalGoalDraft",prior.goalDraft()).put("selectedGap",prior.selectedGap()==null?JSONObject.NULL:prior.selectedGap()).put("externalEffectsAuthorized",false);
    }
    JSONObject projectCompetenceRevisionSourceChoices(String project,String conversation,JSONObject reviewedPriorFailure,JSONArray sources)throws Exception{
        ControlCompetenceAcquisitionWork.PriorFailure prior=ControlCompetenceAcquisitionWork.priorFailure(tasks,project,conversation,reviewedPriorFailure);
        JSONObject basis=originalGoalLearningStudySourceChoices(project,conversation,prior.goalDraft().getJSONObject("body").getString("originalObjective"),sources);
        JSONObject failure=prior.receipt().getJSONObject("body"),program=failure.getJSONObject("failedExecutable");
        java.util.HashSet<String> priorFit=new java.util.HashSet<>(),priorHoldout=new java.util.HashSet<>();
        for(boolean hold:new boolean[]{false,true}){String one=hold?"previousEvaluationTable":"previousFitTable",many=hold?"previousEvaluationTables":"previousFitTables";JSONArray rows=failure.optJSONArray(many);if(rows==null)rows=new JSONArray().put(failure.getJSONObject(one));java.util.Set<String> pins=hold?priorHoldout:priorFit;
            for(int i=0;i<rows.length();i++){JSONObject row=rows.getJSONObject(i);pins.add(row.getString("sourceSha256"));JSONArray upstream=row.optJSONArray("originalIndependentWitnessSha256s");for(int j=0;upstream!=null&&j<upstream.length();j++)pins.add(upstream.getString(j));}}
        JSONObject sourceScope=program.optJSONObject("exactOriginalConstructionScope"),body=sourceScope==null?null:sourceScope.optJSONObject("body");JSONArray old=body==null?null:body.optJSONArray("originalConstructionContentPins");for(int i=0;old!=null&&i<old.length();i++)priorFit.add(old.getString(i));
        JSONArray rows=basis.getJSONArray("actualOriginalStudySources");for(int i=0;i<rows.length();i++){JSONObject row=rows.getJSONObject(i);java.util.HashSet<String> current=new java.util.HashSet<>();current.add(row.getString("sourceSha256"));JSONArray upstream=row.optJSONArray("originalIndependentWitnessSha256s");for(int j=0;upstream!=null&&j<upstream.length();j++)current.add(upstream.getString(j));
            JSONArray allowed=row.getJSONArray("allowedStudyRoles"),eligible=new JSONArray();boolean protectedInput=!java.util.Collections.disjoint(current,priorHoldout),historical=!java.util.Collections.disjoint(current,priorFit);
            for(int j=0;j<allowed.length();j++){String role=allowed.getString(j);if(!protectedInput&&(role.equals("fitSourceIds")||role.equals("operatorSourceIds")||role.equals("competenceEvaluationSourceIds")&&!historical))eligible.put(role);}
            row.put("allowedRevisionRoles",eligible);}
        return basis.put("reviewedPriorFailureRef",prior.reference()).put("externalEffectsAuthorized",false);
    }
    JSONObject previewProjectCompetenceRevision(String project,String conversation,JSONObject reviewedPriorFailure,JSONArray selectedSources,JSONArray fit,JSONArray evaluation,JSONArray operators)throws Exception{
        ControlCompetenceAcquisitionWork.PriorFailure prior=ControlCompetenceAcquisitionWork.priorFailure(tasks,project,conversation,reviewedPriorFailure);
        return ControlGoalWorkflowSynthesis.acquireCompetence(app,tasks,cognition,nativeCognition,project,conversation,prior.goalDraft(),prior.selectedGap(),selectedSources,fit,evaluation,operators,null,null,null,prior.reference(),this::cognitiveQuantum);
    }
    JSONObject reviewProjectCompetenceRevision(String project,String conversation,JSONObject reviewedPriorFailure,JSONArray selectedSources,JSONArray fit,JSONArray evaluation,JSONArray operators,String scope,String mapping)throws Exception{
        ControlCompetenceAcquisitionWork.PriorFailure prior=ControlCompetenceAcquisitionWork.priorFailure(tasks,project,conversation,reviewedPriorFailure);
        return ControlCompetenceAcquisitionWork.review(app,tasks,cognition,nativeCognition,project,conversation,prior.goalDraft(),prior.selectedGap(),selectedSources,fit,evaluation,operators,scope,mapping,prior.reference(),this::cognitiveQuantum);
    }
    String submitProjectCompetenceAcquisition(JSONObject scope)throws Exception{
        JSONObject req=ControlCompetenceAcquisitionWork.admit(app,tasks,cognition,nativeCognition,scope,this::cognitiveQuantum);
        return submit(new JSONObject().put("objective",scope.getJSONObject("originalGoalDraft").getJSONObject("body").getString("originalObjective")).put("request",req),
            false,false,false,false,false,false,false,false,ReviewedToolAuthority.PROJECT_COMPETENCE_ACQUISITION);
    }
    JSONObject crossProjectLearningSourceChoices(String originProject,String alias,String recordId,String destinationProject,String conversation,String objective,JSONArray selectedSources)throws Exception{
        return ControlCrossProjectLearningWork.choices(app,tasks,cognition,nativeCognition,originProject,alias,recordId,destinationProject,conversation,objective,selectedSources,this::cognitiveQuantum);
    }
    JSONObject reviewCrossProjectLearningStudy(String originProject,String alias,String recordId,String destinationProject,String conversation,String objective,
            JSONArray selectedSources,JSONArray fitSourceIds,JSONArray evaluationSourceIds)throws Exception{
        return ControlCrossProjectLearningWork.review(app,tasks,cognition,nativeCognition,originProject,alias,recordId,destinationProject,conversation,objective,selectedSources,fitSourceIds,evaluationSourceIds,this::cognitiveQuantum);
    }
    String submitCrossProjectLearningStudy(JSONObject scope)throws Exception{
        JSONObject req=ControlCrossProjectLearningWork.admit(app,tasks,cognition,nativeCognition,scope,this::cognitiveQuantum);
        return submit(new JSONObject().put("objective",scope.getString("originalDestinationObjective")).put("request",req),false,false,false,false,false,false,false,false,ReviewedToolAuthority.CROSS_PROJECT_LEARNING_STUDY);
    }
    JSONObject originalGoalLearningStudySourceChoices(String project,String conversation,String objective,JSONArray selectedSources)throws Exception{
        return ControlGoalLearningCycleWork.choices(app,tasks,cognition,nativeCognition,project,conversation,objective,selectedSources,this::cognitiveQuantum);
    }
    JSONObject reviewOriginalGoalLearningStudy(String project,String conversation,String objective,JSONArray selectedSources,JSONObject sourcePartitions)throws Exception{
        return ControlGoalLearningCycleWork.review(app,tasks,cognition,nativeCognition,project,conversation,objective,selectedSources,sourcePartitions,this::cognitiveQuantum);
    }
    String submitOriginalGoalLearningStudy(JSONObject scope)throws Exception{
        JSONObject req=ControlGoalLearningCycleWork.admit(app,tasks,cognition,nativeCognition,scope,this::cognitiveQuantum);
        return submit(new JSONObject().put("objective",scope.getString("originalObjective")).put("request",req),false,false,false,false,false,false,false,false,ReviewedToolAuthority.ORIGINAL_GOAL_LEARNING_STUDY);
    }
    JSONObject reviewOriginalSourceSynthesis(String project,String conversation,String objective,JSONArray selectedSources)throws Exception{
        return ControlSourceSynthesisWork.review(app,tasks,cognition,nativeCognition,project,conversation,objective,selectedSources,this::cognitiveQuantum);
    }
    String submitOriginalSourceSynthesis(JSONObject scope)throws Exception{
        JSONObject req=ControlSourceSynthesisWork.admit(app,tasks,cognition,nativeCognition,scope,this::cognitiveQuantum);
        return submit(new JSONObject().put("objective",scope.getString("originalObjective")).put("request",req),false,false,false,false,false,false,false,false,ReviewedToolAuthority.ORIGINAL_SOURCE_SYNTHESIS);
    }
    JSONObject reviewProjectCompetenceFromWork(String taskId,String resultPin,String alias)throws Exception{
        return ControlProjectCompetence.reviewFromWork(tasks,cognition,taskId,resultPin,alias,this::cognitiveQuantum);
    }
    JSONObject reviewProjectCompetenceFromWork(String taskId,String resultPin,String alias,String artifactDigest)throws Exception{
        return ControlProjectCompetence.reviewFromWork(tasks,cognition,taskId,resultPin,alias,artifactDigest,this::cognitiveQuantum);
    }
    JSONObject reviewProjectCompetenceRollbackFromWork(String taskId,String resultPin)throws Exception{
        return ControlProjectCompetence.reviewRollbackFromWork(tasks,cognition,taskId,resultPin,this::cognitiveQuantum);
    }
    JSONObject reviewProjectCompetenceRetention(String project,String conversation,String alias,String taskId,String resultPin,String expectedPriorRecord)throws Exception{
        return ControlProjectCompetence.review(tasks,cognition,project,conversation,alias,taskId,resultPin,expectedPriorRecord,this::cognitiveQuantum);
    }
    JSONObject reviewProjectCompetenceRollback(String project,String alias,String currentRecordId,String restoredRecordId)throws Exception{
        return ControlProjectCompetence.reviewRollback(tasks,cognition,project,alias,currentRecordId,restoredRecordId,this::cognitiveQuantum);
    }
    String submitProjectCompetenceRetention(JSONObject scope)throws Exception{
        JSONObject req=ControlProjectCompetence.admit(tasks,cognition,scope,this::cognitiveQuantum);
        return submit(new JSONObject().put("objective","Retain independently assessed project competence "+scope.getString("alias")).put("request",req),
            false,false,false,false,false,false,false,false,ReviewedToolAuthority.PROJECT_COMPETENCE_RETENTION);
    }
    JSONObject transferRetainedProjectResearch(String project,String conversation,String alias,String recordId,String objective,JSONArray freshSources,
        JSONArray freshResearch,JSONObject selectedStudy,String scopeDigest,JSONArray selectedHypothesisSkills,JSONObject assessmentCheckpoint)throws Exception{
        return ControlProjectCompetenceTransfer.research(app,tasks,cognition,nativeCognition,project,conversation,alias,recordId,objective,
            freshSources,freshResearch,selectedStudy,scopeDigest,selectedHypothesisSkills,assessmentCheckpoint,this::cognitiveQuantum);
    }
    JSONArray retainedProjectSourceWorkChoices(String project,String alias,String recordId)throws Exception{
        return ControlProjectCompetenceTransfer.sourceWorkChoices(app,tasks,cognition,project,alias,recordId,this::cognitiveQuantum);
    }
    JSONObject transferRetainedProjectSourceWork(String project,String alias,String recordId,JSONArray freshResults)throws Exception{
        return ControlProjectCompetenceTransfer.sourceWork(app,tasks,cognition,project,alias,recordId,freshResults,this::cognitiveQuantum);
    }
    JSONObject retainedProjectCompetenceCatalog(String project,String objective)throws Exception{
        JSONObject catalog=ControlProjectCompetence.catalog(tasks,cognition,project,objective,32,this::cognitiveQuantum);
        return new JSONObject().put("descriptors",catalog.getJSONArray("descriptors")).put("externalEffectsAuthorized",false);
    }
    JSONObject acquireGoalWorkflowCompetence(String project,String conversation,JSONObject goalDraft,JSONObject selectedGap,JSONArray selectedSources,
        JSONArray fitSourceIds,JSONArray evaluationSourceIds,String scopeDigest,String mappingDigest,JSONObject checkpoint)throws Exception{
        return ControlGoalWorkflowSynthesis.acquireCompetence(app,tasks,cognition,nativeCognition,project,conversation,goalDraft,selectedGap,selectedSources,
            fitSourceIds,evaluationSourceIds,scopeDigest,mappingDigest,checkpoint,this::cognitiveQuantum);
    }
    JSONObject prepareDiscoveredGoalRead(String project,String conversation,JSONObject goalDraft,String candidateDigest,JSONObject selectedDocument,JSONObject publicInputs)throws Exception{
        return ControlGoalWorkflowSynthesis.prepareDiscoveredRead(app,tasks,cognition,project,conversation,goalDraft,candidateDigest,selectedDocument,publicInputs,this::cognitiveQuantum);
    }
    JSONObject resumeExplanatoryResearchSkillAssessment(String project,String conversation,String objective,JSONArray selectedSources,JSONArray selectedResearch,
        JSONObject selectedStudy,String scopeDigest,JSONObject priorAgenda,JSONObject researchSkill,JSONArray selectedHypothesisSkills,JSONObject skillAssessmentCheckpoint)throws Exception{
        return ControlGoalWorkflowSynthesis.explanatoryResearch(app,tasks,cognition,nativeCognition,project,conversation,objective,selectedSources,selectedResearch,
            selectedStudy,scopeDigest,priorAgenda,researchSkill,selectedHypothesisSkills,skillAssessmentCheckpoint,this::cognitiveQuantum);
    }
    JSONObject explanatoryResearchAgenda(String project,String conversation,String objective,JSONArray selectedSources,JSONArray selectedResearch,
        JSONObject selectedStudy,String scopeDigest,JSONObject priorAgenda,JSONObject researchSkill,JSONArray selectedHypothesisSkills)throws Exception{
        return ControlGoalWorkflowSynthesis.explanatoryResearch(app,tasks,cognition,nativeCognition,project,conversation,objective,selectedSources,selectedResearch,
            selectedStudy,scopeDigest,priorAgenda,researchSkill,selectedHypothesisSkills,this::cognitiveQuantum);
    }
    JSONObject nextGoalDiscovery(String project,String conversation,String objective,JSONArray selectedSources,JSONArray selectedWork,
        JSONObject goalDraft,JSONObject researchAgenda,JSONObject priorDiscovery,JSONObject continuationInputs)throws Exception{
        return ControlGoalWorkflowSynthesis.nextDiscovery(app,tasks,cognition,nativeCognition,project,conversation,objective,selectedSources,selectedWork,
            goalDraft,researchAgenda,priorDiscovery,null,null,continuationInputs,this::cognitiveQuantum);
    }
    JSONObject advanceGoalDiscovery(String project,String conversation,String objective,JSONArray selectedSources,JSONArray selectedWork,
        JSONObject goalDraft,JSONObject researchAgenda,JSONObject priorDiscovery,JSONObject reviewedDiscovery,String selectedActionDigest,JSONObject continuationInputs)throws Exception{
        return ControlGoalWorkflowSynthesis.nextDiscovery(app,tasks,cognition,nativeCognition,project,conversation,objective,selectedSources,selectedWork,
            goalDraft,researchAgenda,priorDiscovery,reviewedDiscovery,selectedActionDigest,continuationInputs,this::cognitiveQuantum);
    }
    JSONObject reviewIndependentIntelligenceSuiteWork(String project,String conversation,String objective,JSONArray inputRefs,JSONArray oracleRefs,
        String candidateTask,String candidateResultPin,boolean independentlyAuthoredOracleReviewed,String scopeDigest,JSONArray reviewedBindings)throws Exception{
        return ControlIndependentSuiteWork.review(app,tasks,cognition,project,conversation,objective,inputRefs,oracleRefs,
            candidateTask,candidateResultPin,independentlyAuthoredOracleReviewed,scopeDigest,reviewedBindings,this::cognitiveQuantum);
    }
    String submitIndependentIntelligenceSuiteWork(JSONObject scope)throws Exception{
        JSONObject request=ControlIndependentSuiteWork.admit(app,tasks,cognition,scope,this::cognitiveQuantum);
        return submit(new JSONObject().put("objective",scope.getString("originalEvaluationObjective")).put("request",request),
            false,false,false,false,false,false,false,false,ReviewedToolAuthority.INDEPENDENT_INTELLIGENCE_SUITE);
    }
    JSONObject reviewIndependentWorkerInputOnly(String project,String conversation,String taskId,String resultPin)throws Exception{
        return ControlIndependentSuiteWork.workerInputOnly(app,tasks,cognition,project,conversation,taskId,resultPin,this::cognitiveQuantum);
    }
    JSONObject exportExactIndependentSuite(String taskId,String resultPin,boolean inputOnly)throws Exception{
        JSONObject request=tasks.task(taskId).getJSONObject("request"),scope=request.getJSONObject("reviewedIndependentSuiteWork");String project=scope.getString("project"),conversation=scope.getString("conversation");
        if(inputOnly)return ControlIndependentSuiteWork.workerInputOnly(app,tasks,cognition,project,conversation,taskId,resultPin,this::cognitiveQuantum);
        JSONObject current=ControlIndependentSuiteWork.current(app,tasks,cognition,project,conversation,taskId,resultPin,this::cognitiveQuantum);
        return new JSONObject().put("suite",current.getJSONObject("suite")).put("originalInputOnlySuiteDigest",current.getString("exactOriginalInputOnlySuiteSha256"));
    }
    JSONObject acquireIndependentIntelligenceCases(String project,String conversation,String objective,JSONArray inputRefs,JSONArray oracleRefs,
        String candidateTaskId,String candidateResultPin,boolean independentlyAuthoredOracleReviewed,String scopeDigest,JSONArray reviewedBindings)throws Exception{
        return ControlIndependentEvidenceSuiteAcquisition.acquire(app,tasks,cognition,project,conversation,objective,inputRefs,oracleRefs,
            candidateTaskId,candidateResultPin,independentlyAuthoredOracleReviewed,scopeDigest,reviewedBindings,this::cognitiveQuantum);
    }
    JSONObject prepareIndependentIntelligenceSuite(String project,String conversation,String objective,JSONArray selectedSources,JSONArray inputSourceIds,
        JSONArray oracleSourceIds,String candidateTaskId,String candidateResultPin,boolean independentlyAuthoredOracleReviewed)throws Exception{
        return ControlGoalWorkflowSynthesis.prepareIndependentIntelligenceSuite(app,tasks,cognition,project,conversation,objective,selectedSources,
            inputSourceIds,oracleSourceIds,candidateTaskId,candidateResultPin,independentlyAuthoredOracleReviewed,this::cognitiveQuantum);
    }
    JSONObject qualifyWholeNativeWorkflow(String project,String conversation,String baselineName,String baselineDigest,JSONArray replacements,
        JSONArray selectedSources,JSONArray assessmentSourceIds,String scopeDigest,String mappingDigest,JSONObject checkpoint)throws Exception{
        return ControlGoalWorkflowSynthesis.qualifyWholeWorkflow(app,tasks,cognition,nativeCognition,project,conversation,baselineName,baselineDigest,
            replacements,selectedSources,assessmentSourceIds,scopeDigest,mappingDigest,checkpoint,this::cognitiveQuantum);
    }
    JSONObject reviewTypedPartnerOutcome(String project,String conversation,String pkg,String requestId)throws Exception{
        return ControlTypedToolEvidence.review(app,project,conversation,pkg,requestId,this::cognitiveQuantum);
    }
    JSONObject selectTypedPartnerOutcome(String project,String conversation,JSONObject selection)throws Exception{
        return ControlTypedToolEvidence.select(app,project,conversation,selection,this::cognitiveQuantum);
    }
    JSONObject prepareTypedPartnerFollowUp(String project,String conversation,JSONObject selection)throws Exception{
        return ControlTypedToolEvidence.followUp(app,project,conversation,selection,this::cognitiveQuantum);
    }
    JSONObject discoverGoalWorkflow(String project,String conversation,String objective,JSONArray selectedSources,JSONObject priorDraft,String reviewedDraftDigest,boolean originalConstraintsReviewed)throws Exception{
        return ControlGoalWorkflowSynthesis.discover(app,tasks,cognition,nativeCognition,project,conversation,objective,selectedSources,priorDraft,reviewedDraftDigest,originalConstraintsReviewed,this::cognitiveQuantum);
    }
    JSONArray originalServiceEvidenceChoices(String project,String task,String pin)throws Exception{return ControlContractEvidenceWork.choices(tasks,project,task,pin);}
    JSONObject answerCapturedContract(String taskId,String resultPin,String question,java.util.function.BooleanSupplier cancelled)throws Exception{
        String project=tasks.task(taskId).getJSONObject("request").getString("project");return ControlContractWork.answerCaptured(app,tasks,cognition,project,taskId,resultPin,question,this::cognitiveQuantum,this::answerTextJob,cancelled);
    }
    JSONObject prepareOriginalServiceEvidence(String project,JSONArray selectedResults,String objective)throws Exception{return ControlContractEvidenceWork.prepare(app,tasks,cognition,project,selectedResults,objective,this::cognitiveQuantum);}
    JSONArray originalServiceSkillFreshChoices(String project,String acquiredReportTask,String acquiredReportPin)throws Exception{
        return ControlContractEvidenceWork.freshChoices(app,tasks,cognition,project,acquiredReportTask,acquiredReportPin,this::cognitiveQuantum);
    }
    JSONObject prepareOriginalServiceSkillTransfer(String project,String acquiredReportTask,String acquiredReportPin,JSONArray freshResults)throws Exception{
        return ControlContractEvidenceWork.prepareTransfer(app,tasks,cognition,project,acquiredReportTask,acquiredReportPin,freshResults,this::cognitiveQuantum);
    }
    JSONObject prepareOriginalServiceSkillTransfer(String project,String acquiredReportTask,String acquiredReportPin,JSONArray freshResults,String destinationObjective)throws Exception{
        return ControlContractEvidenceWork.prepareTransfer(app,tasks,cognition,project,acquiredReportTask,acquiredReportPin,freshResults,destinationObjective,this::cognitiveQuantum);
    }
    String submitOriginalServiceEvidence(JSONObject scope,JSONArray selectedViews)throws Exception{
        JSONObject req=ControlContractEvidenceWork.admit(app,tasks,cognition,scope,selectedViews,this::cognitiveQuantum);
        return submit(new JSONObject().put("objective",scope.getString("objective")).put("request",req),false,false,false,false,false,false,false,false,ReviewedToolAuthority.ORIGINAL_SERVICE_REPORT);
    }
    JSONArray archivedResearchChoices(String id,String pin)throws Exception{return ControlArchivedResearchStudy.alternatives(tasks,id,pin);}
    String compareArchivedResearch(JSONObject reviewed)throws Exception{JSONObject r=ControlArchivedResearchStudy.admit(tasks,reviewed);return submit(new JSONObject().put("objective","Compare two previously captured original studies").put("request",r),false,false,false,false,false,false,false,false,ReviewedToolAuthority.ARCHIVED_RESEARCH_PAIR);}
    JSONObject selfUpgradeAssessmentChoices(String id,String pin)throws Exception{return ControlSelfUpgradeAssessment.choices(app,tasks,id,pin);}
    String submitSelfUpgradeAssessment(String id,String pin,String pair,String receipt)throws Exception{JSONObject scope=ControlSelfUpgradeAssessment.review(app,tasks,id,pin,pair,receipt),r=ControlSelfUpgradeAssessment.admit(app,tasks,scope);return submit(new JSONObject().put("objective","Assess actual earlier Control source-upgrade verification").put("request",r),false,false,false,false,false,false,false,false,ReviewedToolAuthority.SELF_UPGRADE_ASSESSMENT);}
    JSONObject reviewOrdinaryCognitionFailure(String project,String conversation,JSONObject selection)throws Exception{
        JSONObject failure=ControlCognitionFailureDiscovery.capture(app,tasks,project,conversation,selection,this::cognitiveQuantum);String digest=failure.getString("digest");
        JSONObject replay=null,cursor=null;String last="";
        do{replay=ControlCognitionFailureDiscovery.replay(app,tasks,project,conversation,selection,digest,cursor,this::cognitiveQuantum);if(!"suspended".equals(replay.optString("state")))break;cursor=replay.optJSONObject("replayCheckpoint");if(cursor==null||last.equals(cursor.optString("digest")))break;last=cursor.getString("digest");}while(!Thread.currentThread().isInterrupted());
        JSONObject agenda=ControlCognitionFailureDiscovery.diagnose(app,tasks,cognition,project,conversation,selection,digest,new JSONArray(),this::cognitiveQuantum);
        return new JSONObject().put("reviewedFailureDigest",digest).put("actualIsolatedReplay",replay).put("originalSourceDiagnosis",agenda);
    }
    String submitOrdinaryFailureSourceRepair(String project,String conversation,JSONObject selection,String failureDigest,String agendaDigest,String repairDigest)throws Exception{
        JSONObject scope=ControlCognitionFailureDiscovery.reviewBuiltRepair(app,tasks,cognition,project,conversation,selection,failureDigest,new JSONArray(),agendaDigest,repairDigest,false,this::cognitiveQuantum);
        // This scope was just reconstructed from the native original failure
        // and actual source diagnosis, not supplied by an outside caller.
        JSONObject r=ControlSelfSourceWork.admit(app,tasks,cognition,scope,this::cognitiveQuantum);
        return submit(new JSONObject().put("objective",scope.getString("originalObjective")).put("request",r),false,false,false,false,false,false,false,false,ReviewedToolAuthority.SELF_SOURCE_OBJECTIVE);
    }
    JSONObject reviewFailedSelfUpgrade(String id,String pin)throws Exception{return ControlSelfUpgradeFailureDiscovery.review(app,tasks,id,pin,this::cognitiveQuantum);}
    String submitFailedSelfUpgradeRevision(String id,String pin,String proposalDigest)throws Exception{
        JSONObject proposal=ControlSelfUpgradeFailureDiscovery.review(app,tasks,id,pin,this::cognitiveQuantum);if(!proposalDigest.equals(proposal.optString("digest")))throw new SecurityException("Original worker failure revision objective changed.");
        JSONObject scope=ControlSelfSourceWork.reviewRevision(app,proposal),r=ControlSelfSourceWork.admit(app,tasks,cognition,scope,this::cognitiveQuantum);
        return submit(new JSONObject().put("objective",scope.getString("originalObjective")).put("request",r),false,false,false,false,false,false,false,false,ReviewedToolAuthority.SELF_SOURCE_OBJECTIVE);
    }
    JSONObject reviewSelfSourceObjective(String objective,boolean authoredEvidence)throws Exception{return ControlSelfSourceWork.review(app,objective,authoredEvidence);}
    String submitSelfSourceObjective(JSONObject scope)throws Exception{
        JSONObject basis=scope.optJSONObject("failureBasis");if(basis!=null){JSONObject exact=ControlCognitionFailureDiscovery.reviewBuiltRepair(app,tasks,cognition,basis.getString("project"),basis.getString("conversation"),basis.getJSONObject("selection"),basis.getString("reviewedFailureDigest"),basis.getJSONArray("reviewedSourceScopes"),basis.getString("agendaDigest"),basis.getString("selectedRepairDigest"),basis.getBoolean("repairFromOriginalAuthoredEvidence"),this::cognitiveQuantum);if(!ControlCognitiveTasks.requestSha256(exact).equals(ControlCognitiveTasks.requestSha256(scope)))throw new SecurityException("Original failure repair candidate changed before admission.");}
        JSONObject r=ControlSelfSourceWork.admit(app,tasks,cognition,scope,this::cognitiveQuantum);return submit(new JSONObject().put("objective",scope.getString("originalObjective")).put("request",r),false,false,false,false,false,false,false,false,ReviewedToolAuthority.SELF_SOURCE_OBJECTIVE);}
    JSONObject selfEvolutionRuntimeActivationChoices(String task,String pin)throws Exception{return ControlSelfEvolutionRuntime.activationChoices(tasks,cognition,task,pin);}
    JSONObject reviewSelfEvolutionRuntime(JSONObject intent)throws Exception{return ControlSelfEvolutionRuntime.review(tasks,cognition,intent);}
    String submitSelfEvolutionRuntime(JSONObject scope)throws Exception{JSONObject r=ControlSelfEvolutionRuntime.admit(tasks,cognition,scope);return submit(new JSONObject().put("objective","Evolving native capability: "+scope.getString("runtimeAction")+" "+scope.getString("componentId")).put("request",r),false,false,false,false,false,false,false,false,ReviewedToolAuthority.SELF_EVOLUTION_RUNTIME);}
    JSONObject reviewSelfEvolutionBundle(String priorTask,String priorDigest,String objective,JSONArray upgrades,JSONObject acceptance,JSONObject scenarios,String migrationObjective,JSONObject migrationAcceptance)throws Exception{return ControlSelfEvolutionBundle.review(tasks,cognition,priorTask,priorDigest,objective,upgrades,acceptance,scenarios,migrationObjective,migrationAcceptance);}
    String submitSelfEvolutionBundle(JSONObject scope)throws Exception{JSONObject r=ControlSelfEvolutionBundle.admit(tasks,cognition,scope);return submit(new JSONObject().put("objective",scope.getString("objective")).put("request",r),false,false,false,false,false,false,false,false,ReviewedToolAuthority.SELF_EVOLUTION_BUNDLE);}
    JSONObject retainCompositeSourceSystem(String taskId,String pin)throws Exception{
        JSONArray rows=tasks.snapshot().optJSONArray("tasks");JSONObject task=null;for(int i=0;rows!=null&&i<rows.length();i++){JSONObject row=rows.getJSONObject(i);if(taskId.equals(row.opt("id")))task=row;}
        if(task==null)throw new SecurityException("Original source system Work is unavailable.");JSONObject request=task.getJSONObject("request"),result=task.getJSONObject("result");String project=request.getString("project"),conversation=request.optString("conversation_id","");
        if(!ControlSourceSystemInvention.OP.equals(request.opt("operation"))||!tasks.reviewedResultCurrent(taskId,pin,project,conversation)||!"asterion.control.invented-source-system/1".equals(result.opt("schema"))||!"native-independent-source-system-package-proposed".equals(result.opt("state"))||!Boolean.FALSE.equals(result.opt("productionActivationAuthorized"))||!Boolean.FALSE.equals(result.opt("publicationAuthorized"))||!Boolean.FALSE.equals(result.opt("externalEffectsAuthorized"))||!Boolean.TRUE.equals(result.opt("exactReviewedOriginalSourcesStillLive"))||result.optJSONArray("derivedCompositeSourceAbstractions")==null||result.getJSONArray("derivedCompositeSourceAbstractions").length()==0)
            throw new SecurityException("Exact independently assessed reusable source system required.");
        ControlSourceSystemInvention.admit(cognition,request.getJSONObject("reviewedSystemInvention"));String text=result.toString();if(text.getBytes(StandardCharsets.UTF_8).length>1024*1024)throw new SecurityException("Prior composite artifact exceeds exact retained source review budget.");String sha=sha256(text);
        if(!tasks.reviewedResultCurrent(taskId,pin,project,conversation))throw new SecurityException("Original result withdrawn before retention.");
        return acquireSource(new JSONObject().put("operation","source.acquire").put("project",project).put("retention","project").put("title","Reusable source system: "+result.getString("frozenProgramDigest").substring(0,12)).put("uri","asterion-source-system://work/"+taskId+"/"+pin).put("revision",pin).put("sha256",sha).put("content",text).put("analyze_source",false));
    }
    JSONArray sourceSystemInventionChoices(String project)throws Exception{return ControlSourceSystemInvention.choices(cognition,project);}
    JSONArray originalSourceStudyChoices(String project,String conversation)throws Exception{
        JSONArray choices=sourceSystemInventionChoices(project),rows=tasks.snapshot().optJSONArray("tasks");
        for(int i=0;rows!=null&&i<rows.length();i++){
            JSONObject row=rows.optJSONObject(i),request=row==null?null:row.optJSONObject("request"),result=row==null?null:row.optJSONObject("result");
            if(request!=null&&result!=null&&ControlFailedCompetenceOperatorSource.supports(result)){
                String failedId=row.getString("id"),failedPin=ControlCognitiveTasks.requestSha256(result);
                if(tasks.reviewedResultCurrent(failedId,failedPin,project,conversation))choices.put(new JSONObject().put("kind",ControlFailedCompetenceOperatorSource.KIND).put("taskId",failedId).put("resultPin",failedPin).put("name","Failed computation abstraction: "+row.optString("objective","original learned computation")));
            }
            if(request==null||result==null||!ControlProjectCompilerContinuation.OP.equals(request.optString("operation"))||!Boolean.TRUE.equals(result.opt("actualPairedWorkerReceiptSourceMatched")))continue;
            JSONObject experience=result.optJSONObject("actualSourceExecutionExperience");
            if(experience==null||experience.optJSONArray("actualOriginalObservedRecords")==null||experience.getJSONArray("actualOriginalObservedRecords").length()==0||!result.optString("actualPairedWorkerReceiptSha256").equals(experience.optString("actualWorkerReceiptSha256")))continue;
            String id=row.getString("id"),pin=ControlCognitiveTasks.requestSha256(result);
            if(tasks.reviewedResultCurrent(id,pin,project,conversation)){
                choices.put(new JSONObject().put("kind","source-experience").put("taskId",id).put("resultPin",pin).put("name","Execution experience: "+row.optString("objective","original source observations")));
                if(ControlProjectCompilerContinuation.hasRevisionStudy(row))choices.put(new JSONObject().put("kind",ControlProjectCompilerContinuation.REVISION_STUDY_KIND).put("taskId",id).put("resultPin",pin).put("name","Compiler revision mechanism: "+row.optString("objective","original source repair")));
            }
        }
        JSONArray relation=ControlOriginalRelationStudySources.choices(tasks,project,conversation,rows);for(int i=0;i<relation.length();i++)choices.put(relation.getJSONObject(i));
        for(int i=0;rows!=null&&i<rows.length();i++){JSONObject row=rows.optJSONObject(i),request=row==null?null:row.optJSONObject("request"),result=row==null?null:row.optJSONObject("result");
            if(request==null||result==null||!ControlPublicResearchWork.OPERATION.equals(request.opt("operation"))||!"completed-source-comparison".equals(result.opt("state")))continue;String id=row.getString("id"),pin=ControlCognitiveTasks.requestSha256(result);
            if(!tasks.reviewedResultCurrent(id,pin,project,conversation))continue;
            JSONObject research=result.optJSONObject("research");JSONArray original=research==null?null:research.optJSONArray("sourceRows");
            for(int j=0;original!=null&&j<original.length();j++){JSONObject captured=original.getJSONObject(j);if(captured.optString("sourceRoot").startsWith("crawler-source:")&&captured.optString("sourceSha256").matches("[a-f0-9]{64}"))choices.put(new JSONObject().put("kind","public-research-document").put("taskId",id).put("resultPin",pin).put("originalSourceRoot",captured.getString("sourceRoot")).put("name","Captured original: "+captured.optString("url")));}
        }
        return choices;
    }
    JSONObject reviewSourceSystemInvention(String project,String objective,JSONArray selected,JSONObject independent)throws Exception{return ControlSourceSystemInvention.review(cognition,project,objective,selected,independent);}
    JSONObject reviewSourceSystemInventionWithEffects(String project,String objective,JSONArray selected,JSONObject independent,JSONObject service,JSONObject workflow)throws Exception{return ControlSourceSystemInvention.reviewWithEffects(cognition,project,objective,selected,independent,service,workflow);}
    JSONObject reviewSourceSystemInventionWithAlgorithms(String project,String objective,JSONArray selected,JSONObject independent,JSONObject service,JSONObject effects,JSONArray algorithms,JSONObject stateWorkflow)throws Exception{return ControlSourceSystemInvention.reviewWithAlgorithms(cognition,project,objective,selected,independent,service,effects,algorithms,stateWorkflow);}
    JSONArray executedProcedureCompositionChoices(String originTask,String originPin)throws Exception{
        JSONObject task=tasks.task(originTask),request=task.getJSONObject("request");String project=request.getString("project"),conversation=request.optString("conversation_id","");if(conversation.isBlank())conversation="workspace";
        JSONArray choices=ControlIndexedSystemInvention.executedChoices(tasks,cognition,project,conversation);boolean found=false;for(int i=0;i<choices.length();i++){JSONObject row=choices.getJSONObject(i);if(originTask.equals(row.opt("taskId"))&&originPin.equals(row.opt("resultPin")))found=true;}if(!found)throw new SecurityException("Original independently executed procedure withdrawn.");
        JSONArray repositories=reviewedRepositoryChoices(project);for(int i=0;i<repositories.length();i++){JSONObject row=repositories.getJSONObject(i);row.put("kind","indexed-source-repository").put("name","Repository · "+row.getString("name"));choices.put(row);}return choices;
    }
    String submitExecutedProcedureComposition(String originTask,String originPin,String objective,JSONArray selected)throws Exception{
        JSONObject task=tasks.task(originTask),request=task.getJSONObject("request");String project=request.getString("project"),conversation=request.optString("conversation_id","");if(conversation.isBlank())conversation="workspace";boolean found=false;for(int i=0;i<selected.length();i++){JSONObject row=selected.getJSONObject(i);found|=originTask.equals(row.opt("taskId"))&&originPin.equals(row.opt("resultPin"));}if(!found)throw new SecurityException("Original reviewed source procedure selection changed.");
        JSONArray prior=new JSONArray(),repositories=new JSONArray();for(int i=0;i<selected.length();i++){JSONObject row=selected.getJSONObject(i);if("indexed-source-repository".equals(row.optString("kind")))repositories.put(row);else if("executed-source-procedure".equals(row.optString("kind")))prior.put(row);else throw new SecurityException("Unknown reviewed source selection.");}
        JSONObject scope=ControlIndexedSystemInvention.reviewExecutedGoal(tasks,cognition,project,conversation,objective,prior,repositories),r=ControlSourceConstructionCompetence.admit(tasks,cognition,ControlIndexedSystemInvention.admit(tasks,cognition,scope),scope.getString("originalObjective"),scope.getJSONObject("localBudget").getLong("memoryBytes"),this::cognitiveQuantum);return submit(new JSONObject().put("objective",objective).put("request",r),false,false,false,false,false,false,false,false,ReviewedToolAuthority.INDEXED_SYSTEM_INVENTION);
    }
    String submitIndexedWholeProjectGoal(String project,String conversation,String objective,JSONArray selected)throws Exception{JSONObject scope=ControlIndexedSystemInvention.reviewWholeGoal(tasks,cognition,project,conversation,objective,selected),r=ControlSourceConstructionCompetence.admit(tasks,cognition,ControlIndexedSystemInvention.admit(tasks,cognition,scope),scope.getString("originalObjective"),scope.getJSONObject("localBudget").getLong("memoryBytes"),this::cognitiveQuantum);return submit(new JSONObject().put("objective",objective).put("request",r),false,false,false,false,false,false,false,false,ReviewedToolAuthority.INDEXED_SYSTEM_INVENTION);}
    JSONArray projectCompilerAssessmentChoices(String candidateTask,String candidatePin)throws Exception{return ControlProjectCompilerContinuation.assessmentChoices(tasks,cognition,candidateTask,candidatePin);}
    JSONArray projectCompilerFreshAssessmentChoices(String observedTask,String observedPin)throws Exception{return ControlProjectCompilerContinuation.freshAssessmentChoices(tasks,cognition,observedTask,observedPin);}
    JSONObject reviewProjectCompilerFreshAssessment(String observedTask,String observedPin,JSONObject independent)throws Exception{return ControlProjectCompilerContinuation.reviewFresh(app,tasks,cognition,observedTask,observedPin,independent);}
    JSONObject exportExactProjectCompilerPlan(String taskId,String pin)throws Exception{return ControlProjectCompilerContinuation.exportPlan(tasks,cognition,taskId,pin);}
    JSONObject exportExactProjectCompilerPlan(String taskId,String pin,String alternative)throws Exception{return ControlProjectCompilerContinuation.exportPlan(tasks,cognition,taskId,pin,alternative);}
    JSONArray projectCompilerCandidateChoices(String candidateTask,String candidatePin)throws Exception{return ControlProjectCompilerContinuation.candidateChoices(tasks,cognition,candidateTask,candidatePin);}
    JSONObject reviewProjectCompilerCandidateDiagnostics(String candidateTask,String candidatePin,String selector)throws Exception{return ControlProjectCompilerContinuation.reviewPrepareCandidateDiagnostics(tasks,cognition,candidateTask,candidatePin,selector);}
    JSONObject reviewProjectCompilerPrepare(String candidateTask,String candidatePin,JSONObject independent,String selector)throws Exception{return ControlProjectCompilerContinuation.reviewPrepare(tasks,cognition,candidateTask,candidatePin,independent,selector);}
    JSONObject reviewProjectCompilerPrepare(String candidateTask,String candidatePin,JSONObject independent)throws Exception{return ControlProjectCompilerContinuation.reviewPrepare(tasks,cognition,candidateTask,candidatePin,independent);}
    JSONObject reviewProjectCompilerDiagnostics(String candidateTask,String candidatePin)throws Exception{return ControlProjectCompilerContinuation.reviewPrepareDiagnostics(tasks,cognition,candidateTask,candidatePin);}
    JSONArray projectCompilerObservationChoices(String priorTask,String priorPin)throws Exception{return ControlProjectCompilerContinuation.choices(app,tasks,cognition,priorTask,priorPin);}
    JSONArray projectCompilerObservationChoices(String priorTask,String priorPin,String alternative)throws Exception{return ControlProjectCompilerContinuation.choices(app,tasks,cognition,priorTask,priorPin,alternative);}
    JSONObject reviewProjectCompilerSearchResume(String taskId,String pin)throws Exception{return ControlProjectCompilerContinuation.reviewResume(app,tasks,cognition,taskId,pin);}
    JSONObject reviewProjectCompilerAdvance(JSONObject choice)throws Exception{return ControlProjectCompilerContinuation.reviewAdvance(app,tasks,cognition,choice);}
    JSONObject reviewPriorWorkerTest(JSONObject choice)throws Exception{return ControlProjectCompilerContinuation.reviewPriorWorkerTest(app,tasks,cognition,choice);}
    String submitProjectCompilerContinuation(JSONObject scope)throws Exception{JSONObject r=ControlProjectCompilerContinuation.admit(app,tasks,cognition,scope);return submit(new JSONObject().put("objective","Continue exact original project compiler verification").put("request",r),false,false,false,false,false,false,false,false,ReviewedToolAuthority.PROJECT_COMPILER_CONTINUATION);}
    JSONObject reviewWholeProjectGoal(String project,String objective,JSONArray sources,JSONObject selected)throws Exception{return ControlWholeProjectGoal.review(cognition,project,objective,sources,selected);}
    String submitWholeProjectGoal(JSONObject scope)throws Exception{JSONObject r=ControlSourceConstructionCompetence.admit(tasks,cognition,ControlWholeProjectGoal.admit(cognition,scope),scope.getString("objective"),scope.getJSONObject("localBudget").getLong("memoryBytes"),this::cognitiveQuantum);return submit(new JSONObject().put("objective",scope.getString("objective")).put("request",r),false,false,false,false,false,false,false,false,ReviewedToolAuthority.WHOLE_PROJECT_GOAL);}
    JSONObject reviewNaturalSourceProject(String project,String objective,String targetLanguage,JSONObject repository,JSONObject independent)throws Exception{return ControlNaturalSourceProject.review(cognition,project,objective,targetLanguage,repository,independent);}
    String submitNaturalSourceProject(JSONObject scope)throws Exception{JSONObject r=ControlSourceConstructionCompetence.admit(tasks,cognition,ControlNaturalSourceProject.admit(cognition,scope),scope.getString("objective"),scope.getJSONObject("localBudget").getLong("memoryBytes"),this::cognitiveQuantum);return submit(new JSONObject().put("objective",scope.getString("objective")).put("request",r),false,false,false,false,false,false,false,false,ReviewedToolAuthority.NATURAL_SOURCE_PROJECT);}
    JSONObject reviewRepositoryAlgorithmExtension(String project,String objective,JSONObject selected)throws Exception{return ControlRepositoryAlgorithmExtension.review(cognition,project,objective,selected);}
    String submitRepositoryAlgorithmExtension(JSONObject scope)throws Exception{JSONObject r=ControlRepositoryAlgorithmExtension.admit(cognition,scope);return submit(new JSONObject().put("objective",scope.getString("objective")).put("request",r),false,false,false,false,false,false,false,false,ReviewedToolAuthority.REPOSITORY_ALGORITHM_EXTENSION);}
    String submitSourceSystemInvention(JSONObject scope)throws Exception{JSONObject r=ControlSourceConstructionCompetence.admit(tasks,cognition,ControlSourceSystemInvention.admit(cognition,scope),scope.getString("objective"),scope.getJSONObject("localBudget").getLong("memoryBytes"),this::cognitiveQuantum);return submit(new JSONObject().put("objective",scope.getString("objective")).put("request",r),false,false,false,false,false,false,false,false,ReviewedToolAuthority.SOURCE_SYSTEM_INVENTION);}
    JSONObject reviewDocumentedCandidateArtifact(String id,String digest)throws Exception{return ControlRepositoryAcquisition.reviewedDocumentedCandidateArtifact(tasks,cognition,id,digest);}
    JSONObject reviewOriginalSourceComparison(String id,String digest)throws Exception{return ControlReviewedSourceComparison.review(tasks,cognition,id,digest);}
    boolean originalSourceComparisonCurrent(String id,String digest,String project,String conversation){return tasks.reviewedResultCurrent(id,digest,project,conversation);}

    JSONArray differentialRepositoryChoices(String project)throws Exception{return ControlRepositoryDifferentialStudy.choices(cognition,project);}
    JSONObject reviewDifferentialRepository(String project,String objective,JSONObject target,JSONObject reference,boolean independentlyReviewed)throws Exception{return ControlRepositoryDifferentialStudy.review(cognition,project,objective,target,reference,independentlyReviewed);}
    String submitDifferentialRepository(JSONObject scope)throws Exception{JSONObject r=ControlRepositoryDifferentialStudy.admit(cognition,scope);return submit(new JSONObject().put("objective",scope.getString("originalObjective")).put("request",r),false,false,false,false,false,false,false,false,ReviewedToolAuthority.DIFFERENTIAL_REPOSITORY_STUDY);}
    JSONObject reviewActiveProjectStudy(String id,String pin)throws Exception{return ControlActiveProjectStudy.review(tasks,nativeCognition,cognition,id,pin);}
    JSONObject reviewActiveProjectStudy(String id,String pin,JSONArray reviewedOperatorRepositories)throws Exception{return ControlActiveProjectStudy.review(tasks,nativeCognition,cognition,id,pin,reviewedOperatorRepositories);}
    JSONArray activeProjectRepositoryChoices(String id,String pin)throws Exception{return ControlActiveProjectStudy.repositoryChoices(tasks,nativeCognition,cognition,id,pin);}
    String submitActiveProjectStudy(JSONObject scope)throws Exception{JSONObject r=ControlActiveProjectStudy.admit(tasks,nativeCognition,cognition,scope);return submit(new JSONObject().put("objective","Study the original program's public behavior and propose a separate implementation").put("request",r),false,false,false,false,false,false,false,false,ReviewedToolAuthority.ACTIVE_PROJECT_STUDY);}
    JSONArray observedProjectDocuments(String id,String pin)throws Exception{return ControlObservedProjectStudy.sources(tasks,nativeCognition,cognition,id,pin);}
    JSONObject prepareObservedProjectStudy(String id,String pin,JSONObject doc)throws Exception{return ControlObservedProjectStudy.preview(tasks,nativeCognition,cognition,id,pin,doc,true,this::cognitiveQuantum);}
    String submitObservedProjectStudy(JSONObject scope,JSONObject selected)throws Exception{JSONObject o=scope.getJSONObject("projectOrigin"),p=prepareObservedProjectStudy(o.getString("taskId"),o.getString("ownerResultDigest"),scope.getJSONObject("originalDocument"));ControlObservedProjectStudy.checkSelection(p,selected);JSONObject r=ControlObservedProjectStudy.admit(tasks,nativeCognition,cognition,scope,selected);return submit(new JSONObject().put("objective","Compare the exact original project with an independent dataset").put("request",r),false,false,false,false,false,false,false,false,ReviewedToolAuthority.OBSERVED_PROJECT_STUDY);}
    JSONArray observedBuildChoices(String id,String pin)throws Exception{return ControlObservedProjectBuild.choices(app,tasks,cognition,id,pin);}
    String observeExistingBuild(JSONObject s)throws Exception{JSONObject r=ControlObservedProjectBuild.admit(app,tasks,cognition,s);return submit(new JSONObject().put("objective","Inspect a previously authorized build for this exact product draft").put("request",r),false,false,false,false,false,false,false,false,ReviewedToolAuthority.PRIOR_PROJECT_BUILD);}
    private enum ReviewedToolAuthority{NONE,ONE_PUBLIC_CONTRACT_GET,ORIGINAL_SERVICE_REPORT,MODEL_EXPERIMENT,ACTIVE_PROJECT_STUDY,ARCHIVED_RESEARCH_PAIR,APPROVED_SKILL,LOCAL_EVIDENCE,MEASUREMENT_LAB,SCIENTIFIC_TABLE,MEASURED_SKILL,IMPORTED_PRIVATE_SKILL_TRIAL,PRIOR_PROJECT_BUILD,OBSERVED_PROJECT_STUDY,DIFFERENTIAL_REPOSITORY_STUDY,SOURCE_SYSTEM_INVENTION,REPOSITORY_ALGORITHM_EXTENSION,NATURAL_SOURCE_PROJECT,WHOLE_PROJECT_GOAL,PROJECT_COMPILER_CONTINUATION,INDEXED_SYSTEM_INVENTION,SELF_EVOLUTION_BUNDLE,SELF_EVOLUTION_RUNTIME,SELF_SOURCE_OBJECTIVE,SELF_UPGRADE_ASSESSMENT,INDEPENDENT_INTELLIGENCE_SUITE,PROJECT_COMPETENCE_ACQUISITION,PROJECT_COMPETENCE_RETENTION,ORIGINAL_SOURCE_SYNTHESIS,ORIGINAL_GOAL_LEARNING_STUDY,CROSS_PROJECT_LEARNING_STUDY}
    JSONObject reviewPrivateSkillComposition(String project,JSONArray ordered)throws Exception{return ControlImportedPortableSkill.compositionSources(cognition,project,ordered);}
    ControlImportedPortableSkill.Composed composePrivateSkills(JSONObject scope,String name,String objective,JSONArray links,boolean infer,java.util.function.BooleanSupplier active)throws Exception{
        conversationalCancellation.set(()->!active.getAsBoolean());try{return ControlImportedPortableSkill.compose(cognition,scope,name,objective,links,infer,this::cognitiveQuantum,active);}finally{conversationalCancellation.remove();}
    }
    JSONObject retainPrivateSkillComposition(ControlImportedPortableSkill.Composed result,java.util.function.BooleanSupplier active)throws Exception{JSONObject retained=ControlImportedPortableSkill.retainComposition(cognition,result,active);changed();return retained;}
    byte[] privateSkillCompositionBytes(ControlImportedPortableSkill.Composed result)throws Exception{return ControlImportedPortableSkill.compositionBytes(cognition,result);}
    void verifyPrivateSkillComposition(ControlImportedPortableSkill.Composed result)throws Exception{ControlImportedPortableSkill.verifyCompositionCurrent(cognition,result);}
    ControlImportedPortableSkill.Review inspectImportedPortableSkill(String project,byte[] raw)throws Exception{return ControlImportedPortableSkill.inspect(project,raw,this::cognitiveQuantum);}
    JSONObject retainImportedPortableSkill(ControlImportedPortableSkill.Review review)throws Exception{JSONObject retained=ControlImportedPortableSkill.retain(cognition,review);changed();return retained;}
    JSONArray importedPortableSkillCandidates(String project)throws Exception{return ControlImportedPortableSkill.choices(cognition,project);}
    JSONObject reviewImportedPortableSkillRegistryDraft(JSONObject selected)throws Exception{return ControlImportedPortableSkill.registryDraftReview(cognition,selected,ControlIntegrationServices.pairedScope(app));}
    JSONObject createImportedPortableSkillRegistryDraft(JSONObject review,java.util.function.BooleanSupplier ownerCurrent)throws Exception{
        String pairing=ControlIntegrationServices.pairedScope(app),raw=ControlImportedPortableSkill.exactRegistryDraftSource(cognition,review,pairing);
        java.util.function.BooleanSupplier current=()->{try{return ownerCurrent.getAsBoolean()&&pairing.equals(ControlIntegrationServices.pairedScope(app))&&raw.equals(ControlImportedPortableSkill.exactRegistryDraftSource(cognition,review,pairing));}catch(Exception retired){return false;}};
        JSONObject receipt=ControlIntegrationServices.preciseRetainedNativeDraft(app,review,raw,this::cognitiveQuantum,current);
        if(!current.getAsBoolean())throw new SecurityException("Reviewed private candidate changed after registry receipt");changed();return receipt;
    }
    JSONObject discardImportedPortableSkill(JSONObject selected)throws Exception{return forgetSource(ControlImportedPortableSkill.verifyDeletionSelection(cognition,selected));}
    String runImportedPortableSkillTrial(JSONObject selected,JSONObject inputs)throws Exception{JSONObject review=ControlImportedPortableSkill.trialReview(cognition,selected,inputs),request=ControlImportedPortableSkill.admitTrial(cognition,review);return submit(new JSONObject().put("objective","Isolated trial of imported portable native candidate: "+selected.getString("title")).put("request",request),false,false,false,false,false,false,false,false,ReviewedToolAuthority.IMPORTED_PRIVATE_SKILL_TRIAL);}
    JSONArray privateMeasuredSkills(String project)throws Exception{return ControlPrivateLabSkill.choices(tasks,cognition,project);}
    String runPrivateMeasuredSkill(String project,JSONObject selected,JSONObject inputs)throws Exception{JSONObject s=ControlPrivateLabSkill.prepare(tasks,cognition,project,selected,inputs),request=ControlPrivateLabSkill.admit(tasks,cognition,s);return submit(new JSONObject().put("objective","Use my locally learned skill: "+selected.getString("title")).put("request",request),false,false,false,false,false,false,false,false,ReviewedToolAuthority.MEASURED_SKILL);}
    JSONObject reviewOriginalSqlTable(String project,JSONObject selected)throws Exception{return ControlSqlTableWork.scope(cognition,project,selected);}
    JSONObject runOriginalSqlTable(JSONObject scoped,String sql,android.os.CancellationSignal stop)throws Exception{return ControlSqlTableWork.execute(cognition,scoped,sql,stop);}
    void verifyOriginalSqlTable(JSONObject scoped)throws Exception{ControlSqlTableWork.current(cognition,scoped);}
    String submitScientificTable(String project,JSONObject selected,String objective,String sourceColumn,boolean independent)throws Exception{
        JSONObject review=ControlScientificTableWork.review(cognition,project,selected,objective,sourceColumn,independent);
        JSONObject request=ControlScientificTableWork.admit(cognition,review);
        return submit(new JSONObject().put("objective",objective).put("request",request),false,false,false,false,false,false,false,false,ReviewedToolAuthority.SCIENTIFIC_TABLE);
    }
    JSONObject prepareMeasurementLab(String project,JSONObject construction,JSONObject blind,String objective,boolean independent)throws Exception{return ControlMeasurementLabWork.prepare(cognition,project,construction,blind,objective,independent);}
    String submitMeasurementLab(JSONObject reviewed)throws Exception{JSONObject request=ControlMeasurementLabWork.admit(cognition,reviewed);return submit(new JSONObject().put("objective",reviewed.getString("objective")).put("request",request),false,false,false,false,false,false,false,false,ReviewedToolAuthority.MEASUREMENT_LAB);}
    JSONArray privateResearchSources(String project)throws Exception{return ControlPrivateResearchStudy.choices(tasks,project);}
    JSONObject preparePrivateStudy(String project,JSONObject publicSource,JSONArray docs,String question)throws Exception{return ControlPrivateResearchStudy.prepare(tasks,cognition,project,publicSource,docs,question);}
    String submitPrivateStudy(JSONObject reviewed)throws Exception{JSONObject request=ControlPrivateResearchStudy.admit(tasks,cognition,reviewed);return submit(new JSONObject().put("objective",reviewed.getString("question")).put("request",request),false,false,false,false,false,false,false,false,ReviewedToolAuthority.LOCAL_EVIDENCE);}
    JSONObject preparePublicResearch(JSONObject scope)throws Exception{return ControlPublicResearchWork.prepare(app,scope,this::execute);}
    JSONArray crossOriginResearchChoices(String task,String pin)throws Exception{return ControlResearchFollowup.choices(tasks,task,pin);}
    JSONObject prepareCrossOriginResearch(JSONObject selected,int pages,int depth)throws Exception{JSONObject reviewed=ControlResearchFollowup.review(tasks,selected,pages,depth);return new JSONObject().put("followup",reviewed).put("nativeReview",ControlPublicResearchWork.prepare(app,reviewed.getJSONObject("scope"),this::execute));}
    String submitCrossOriginResearch(JSONObject prepared)throws Exception{
        JSONObject reviewed=ControlResearchFollowup.revalidate(tasks,prepared.getJSONObject("followup")),selected=reviewed.getJSONObject("selected"),nativeReview=prepared.getJSONObject("nativeReview");
        if(!ControlCognitiveTasks.requestSha256(reviewed.getJSONObject("scope")).equals(ControlCognitiveTasks.requestSha256(nativeReview.getJSONObject("scope"))))throw new SecurityException("The selected additional native research scope changed");
        JSONObject request=ControlPublicResearchWork.admit(app,nativeReview,selected.getString("project"),this::execute).put(ControlResearchFollowup.FIELD,reviewed).put("hostEvidenceTaskDependencies",new JSONArray().put(selected.getString("parentTaskId")));
        ControlResearchFollowup.validateRequest(tasks,request);return submit(new JSONObject().put("objective",selected.getString("originalObjective")).put("request",request),false,false,false,false,false,false,true);
    }
    String submitPublicResearch(JSONObject reviewed,String project)throws Exception{
        JSONObject request=ControlPublicResearchWork.admit(app,reviewed,project,this::execute);
        return submit(new JSONObject().put("objective",request.getJSONObject("reviewedScope").getString("originalObjective")).put("request",request),false,false,false,false,false,false,true);
    }
    private String submit(JSONObject specification,boolean corpusAuthority,boolean repositoryAuthority,boolean trialAuthority,boolean hybridAuthority,boolean sourceCompetenceAuthority,boolean sourceSuccessionAuthority)throws Exception{
        return submit(specification,corpusAuthority,repositoryAuthority,trialAuthority,hybridAuthority,sourceCompetenceAuthority,sourceSuccessionAuthority,false);
    }
    private String submit(JSONObject specification,boolean corpusAuthority,boolean repositoryAuthority,boolean trialAuthority,boolean hybridAuthority,boolean sourceCompetenceAuthority,boolean sourceSuccessionAuthority,boolean publicResearchAuthority)throws Exception{
        return submit(specification,corpusAuthority,repositoryAuthority,trialAuthority,hybridAuthority,sourceCompetenceAuthority,sourceSuccessionAuthority,publicResearchAuthority,false,ReviewedToolAuthority.NONE);
    }
    private String submit(JSONObject specification,boolean corpusAuthority,boolean repositoryAuthority,boolean trialAuthority,boolean hybridAuthority,boolean sourceCompetenceAuthority,boolean sourceSuccessionAuthority,boolean publicResearchAuthority,boolean documentObjectiveAuthority,ReviewedToolAuthority reviewedToolAuthority)throws Exception{
        boolean approvedSkillAuthority=reviewedToolAuthority==ReviewedToolAuthority.APPROVED_SKILL,privateStudyAuthority=reviewedToolAuthority==ReviewedToolAuthority.LOCAL_EVIDENCE;
        JSONObject spec=new JSONObject(specification.toString()),request=spec.getJSONObject("request");normalizeConversation(request);
        validateCognitiveGrants(specification.getJSONObject("request"),request,corpusAuthority);
        String operation=operation(request);requireDurableOperation(operation);
        if(ControlSequenceWork.operation(operation)){if(!corpusAuthority)throw new SecurityException("owner_selected_sequence_work_required");ControlSequenceWork.hydrate(app,cognition,request);}
        else if(operation.startsWith(ControlSequenceWork.PREFIX)&&!operation.endsWith(".capacity")&&!operation.endsWith(".inspect"))throw new SecurityException("sequence_candidates_require_owner_selected_local_work");
        if(ControlHybridWork.OPERATION.equals(operation)!=hybridAuthority)throw new SecurityException("hybrid_work_requires_exact_owner_admission");
        if(ControlPublicResearchWork.OPERATION.equals(operation)!=publicResearchAuthority||(!publicResearchAuthority&&request.has("hostPublicResearchAuthority"))||(publicResearchAuthority&&!ControlPublicResearchWork.AUTHORITY.equals(request.opt("hostPublicResearchAuthority"))))throw new SecurityException("public_research_requires_exact_owner_admission");
        if(request.has(ControlResearchFollowup.FIELD)){if(!publicResearchAuthority)throw new SecurityException("source_followup_requires_explicit_public_research_review");ControlResearchFollowup.validateRequest(tasks,request);}
        boolean experiment=reviewedToolAuthority==ReviewedToolAuthority.MODEL_EXPERIMENT;if(ControlProjectIntervention.OP.equals(operation)!=experiment||(!experiment&&request.has("hostProjectInterventionAuthority"))||(experiment&&!ControlProjectIntervention.AUTH.equals(request.opt("hostProjectInterventionAuthority"))))throw new SecurityException("separate_project_experiment_review_required");
        if(experiment){JSONObject a=ControlProjectIntervention.admit(tasks,nativeCognition,cognition,request.getJSONObject("reviewedInterventionOrigin"),request.getJSONObject("selectedExperiment"));for(String k:new String[]{"project","conversation_id","sourceDependencies","hostEvidenceTaskDependencies"})if(!a.get(k).toString().equals(request.get(k).toString()))throw new SecurityException("experiment basis changed");}
        boolean contractGet=reviewedToolAuthority==ReviewedToolAuthority.ONE_PUBLIC_CONTRACT_GET;if(ControlContractWork.OP.equals(operation)!=contractGet||(!contractGet&&request.has("hostContractGetAuthority"))||(contractGet&&!ControlContractWork.AUTH.equals(request.opt("hostContractGetAuthority"))))throw new SecurityException("separate_exact_public_get_approval_required");
        if(contractGet){JSONObject a=ControlContractWork.admit(app,tasks,cognition,ControlContractWork.reviewFrom(request),this::cognitiveQuantum);for(String k:new String[]{"project","sourceDependencies","hostEvidenceTaskDependencies"})if(!a.get(k).toString().equals(request.get(k).toString()))throw new SecurityException("Original source/worker scope changed.");}
        boolean serviceReport=reviewedToolAuthority==ReviewedToolAuthority.ORIGINAL_SERVICE_REPORT;
        if(ControlContractEvidenceWork.NATIVE.equals(operation)||ControlContractEvidenceWork.OP.equals(operation)!=serviceReport||
            (!serviceReport&&request.has("hostContractEvidenceAuthority"))||(serviceReport&&!ControlContractEvidenceWork.AUTH.equals(request.opt("hostContractEvidenceAuthority"))))
            throw new SecurityException("separate exact original service evidence selection required");
        if(serviceReport){
            JSONObject a=ControlContractEvidenceWork.admit(app,tasks,cognition,request.getJSONObject("reviewedReportScope"),request.getJSONArray("selectedViewDigests"),this::cognitiveQuantum);
            for(String k:new String[]{"project","sourceDependencies","hostEvidenceTaskDependencies"})
                if(!a.get(k).toString().equals(request.get(k).toString()))throw new SecurityException("Original service report dependencies changed.");
        }
        boolean archived=reviewedToolAuthority==ReviewedToolAuthority.ARCHIVED_RESEARCH_PAIR;if(ControlArchivedResearchStudy.OP.equals(operation)!=archived||(!archived&&request.has("hostArchivedResearchAuthority"))||(archived&&!ControlArchivedResearchStudy.AUTH.equals(request.opt("hostArchivedResearchAuthority"))))throw new SecurityException("separate archived history selection required");
        if(archived){JSONObject a=ControlArchivedResearchStudy.admit(tasks,request.getJSONObject("reviewedHistory"));if(!a.getString("project").equals(request.opt("project"))||!a.getJSONArray("hostEvidenceTaskDependencies").toString().equals(request.getJSONArray("hostEvidenceTaskDependencies").toString()))throw new SecurityException("original research tasks changed");}
        boolean crossProjectLearning=reviewedToolAuthority==ReviewedToolAuthority.CROSS_PROJECT_LEARNING_STUDY;
        if(ControlCrossProjectLearningWork.NATIVE.equals(operation)||ControlCrossProjectLearningWork.OP.equals(operation)!=crossProjectLearning||(!crossProjectLearning&&request.has("hostCrossProjectLearningAuthority")))
            throw new SecurityException("exact_original_cross_project_learning_review_required");
        if(crossProjectLearning)ControlCrossProjectLearningWork.requireAdmitted(request);
        boolean goalLearning=reviewedToolAuthority==ReviewedToolAuthority.ORIGINAL_GOAL_LEARNING_STUDY;
        if(ControlGoalLearningCycleWork.NATIVE.equals(operation)||ControlGoalLearningCycleWork.OP.equals(operation)!=goalLearning||(!goalLearning&&request.has("hostGoalLearningCycleAuthority")))
            throw new SecurityException("exact_original_goal_learning_study_review_required");
        if(goalLearning)ControlGoalLearningCycleWork.requireAdmitted(request);
        boolean sourceSynthesis=reviewedToolAuthority==ReviewedToolAuthority.ORIGINAL_SOURCE_SYNTHESIS;
        if(ControlSourceSynthesisWork.NATIVE.equals(operation)||ControlSourceSynthesisWork.OP.equals(operation)!=sourceSynthesis||(!sourceSynthesis&&request.has("hostSourceSynthesisAuthority")))
            throw new SecurityException("exact_original_source_synthesis_review_required");
        if(sourceSynthesis)ControlSourceSynthesisWork.requireAdmitted(request);
        boolean projectAcquire=reviewedToolAuthority==ReviewedToolAuthority.PROJECT_COMPETENCE_ACQUISITION,
            projectRetain=reviewedToolAuthority==ReviewedToolAuthority.PROJECT_COMPETENCE_RETENTION;
        if(ControlCompetenceAcquisitionWork.OP.equals(operation)!=projectAcquire||(!projectAcquire&&request.has("hostCompetenceAcquisitionAuthority"))||
            ControlProjectCompetence.OP.equals(operation)!=projectRetain||(!projectRetain&&request.has("hostProjectCompetenceAuthority"))||
            request.has("projectCompetenceCatalog"))throw new SecurityException("exact_original_project_competence_work_review_required");
        if(projectAcquire)ControlCompetenceAcquisitionWork.requireAdmitted(request);
        if(projectRetain&&!ControlCognitiveTasks.requestSha256(ControlProjectCompetence.admit(tasks,cognition,request.getJSONObject("reviewedProjectCompetence"),this::cognitiveQuantum)).equals(ControlCognitiveTasks.requestSha256(request)))
            throw new SecurityException("original_project_competence_retention_changed");
        boolean independentSuite=reviewedToolAuthority==ReviewedToolAuthority.INDEPENDENT_INTELLIGENCE_SUITE;
        if(ControlIndependentSuiteWork.NATIVE.equals(operation)||ControlIndependentSuiteWork.OP.equals(operation)!=independentSuite||
            (!independentSuite&&request.has("hostIndependentSuiteWorkAuthority")))
            throw new SecurityException("exact_original_independent_behavior_suite_review_required");
        if(independentSuite)ControlIndependentSuiteWork.requireAdmittedRequest(request);
        boolean selfUpgradeAssessment=reviewedToolAuthority==ReviewedToolAuthority.SELF_UPGRADE_ASSESSMENT;
        if(ControlSelfUpgradeAssessment.NATIVE.equals(operation)||ControlSelfUpgradeAssessment.OP.equals(operation)!=selfUpgradeAssessment||(!selfUpgradeAssessment&&request.has("hostSelfUpgradeAssessmentAuthority")))throw new SecurityException("exact_prior_self_upgrade_assessment_review_required");
        if(selfUpgradeAssessment&&!ControlCognitiveTasks.requestSha256(ControlSelfUpgradeAssessment.admit(app,tasks,request.getJSONObject("reviewedSelfUpgradeAssessment"))).equals(ControlCognitiveTasks.requestSha256(request)))throw new SecurityException("prior_self_upgrade_assessment_review_changed");
        boolean selfSourceObjective=reviewedToolAuthority==ReviewedToolAuthority.SELF_SOURCE_OBJECTIVE;
        if(ControlSelfSourceWork.OP.equals(operation)!=selfSourceObjective||(!selfSourceObjective&&request.has("hostSelfSourceObjectiveAuthority")))throw new SecurityException("exact_built_self_source_objective_review_required");
        if(selfSourceObjective&&!ControlCognitiveTasks.requestSha256(ControlSelfSourceWork.admit(app,tasks,cognition,request.getJSONObject("reviewedSelfSourceObjective"),this::cognitiveQuantum)).equals(ControlCognitiveTasks.requestSha256(request)))throw new SecurityException("built_self_source_review_changed");
        boolean selfEvolutionRuntime=reviewedToolAuthority==ReviewedToolAuthority.SELF_EVOLUTION_RUNTIME;
        if(ControlSelfEvolutionRuntime.NATIVE.equals(operation)||ControlSelfEvolutionRuntime.OP.equals(operation)!=selfEvolutionRuntime||(!selfEvolutionRuntime&&request.has("hostSelfEvolutionRuntimeAuthority")))throw new SecurityException("exact_evolving_runtime_owner_review_required");
        if(selfEvolutionRuntime){JSONObject reviewed=ControlSelfEvolutionRuntime.admit(tasks,cognition,request.getJSONObject("reviewedSelfEvolutionRuntime"));if(!ControlCognitiveTasks.requestSha256(reviewed).equals(ControlCognitiveTasks.requestSha256(request)))throw new SecurityException("evolving_runtime_review_changed");}
        boolean selfEvolutionBundle=reviewedToolAuthority==ReviewedToolAuthority.SELF_EVOLUTION_BUNDLE;
        if(ControlSelfEvolutionBundle.NATIVE.equals(operation)||ControlSelfEvolutionBundle.ROLLBACK.equals(operation)||ControlSelfEvolutionBundle.OP.equals(operation)!=selfEvolutionBundle||(!selfEvolutionBundle&&request.has("hostSelfEvolutionBundleAuthority")))throw new SecurityException("exact_original_self_evolution_requires_owner_review");
        if(selfEvolutionBundle){JSONObject reviewed=ControlSelfEvolutionBundle.admit(tasks,cognition,request.getJSONObject("reviewedSelfEvolutionBundle"));if(!ControlCognitiveTasks.requestSha256(reviewed).equals(ControlCognitiveTasks.requestSha256(request)))throw new SecurityException("self_evolution_bundle_scope_or_budget_changed");}
        boolean indexedSystemInvention=reviewedToolAuthority==ReviewedToolAuthority.INDEXED_SYSTEM_INVENTION;
        if(ControlIndexedSystemInvention.OP.equals(operation)!=indexedSystemInvention||(!indexedSystemInvention&&request.has("hostIndexedSystemInventionAuthority")))throw new SecurityException("exact_original_indexed_system_review_required");
        if(indexedSystemInvention){JSONObject checked=ControlIndexedSystemInvention.admit(tasks,cognition,request.getJSONObject("reviewedIndexedSystemInvention"));ControlSourceConstructionCompetence.verifyAdmission(tasks,cognition,request,checked,this::cognitiveQuantum);}
        boolean projectCompilerContinuation=reviewedToolAuthority==ReviewedToolAuthority.PROJECT_COMPILER_CONTINUATION;
        if(ControlProjectCompilerContinuation.NATIVE.equals(operation)||ControlProjectCompilerContinuation.OP.equals(operation)!=projectCompilerContinuation||(!projectCompilerContinuation&&request.has("hostProjectCompilerContinuationAuthority")))throw new SecurityException("exact_original_project_compiler_review_required");
        if(projectCompilerContinuation){JSONObject reviewed=ControlProjectCompilerContinuation.admit(app,tasks,cognition,request.getJSONObject("reviewedProjectCompilerContinuation"));if(!ControlCognitiveTasks.requestSha256(reviewed).equals(ControlCognitiveTasks.requestSha256(request)))throw new SecurityException("project_compiler_scope_or_budget_changed");}
        boolean wholeProjectGoal=reviewedToolAuthority==ReviewedToolAuthority.WHOLE_PROJECT_GOAL;
        if(ControlWholeProjectGoal.NATIVE.equals(operation)||ControlWholeProjectGoal.OP.equals(operation)!=wholeProjectGoal||(!wholeProjectGoal&&request.has("hostWholeProjectGoalAuthority")))throw new SecurityException("original_whole_project_goal_requires_owner_review");
        if(wholeProjectGoal){JSONObject reviewed=ControlWholeProjectGoal.admit(cognition,request.getJSONObject("reviewedWholeProjectGoal"));ControlSourceConstructionCompetence.verifyAdmission(tasks,cognition,request,reviewed,this::cognitiveQuantum);}
        boolean naturalSourceProject=reviewedToolAuthority==ReviewedToolAuthority.NATURAL_SOURCE_PROJECT;
        if(ControlNaturalSourceProject.NATIVE.equals(operation)||ControlNaturalSourceProject.OP.equals(operation)!=naturalSourceProject||(!naturalSourceProject&&request.has("hostNaturalSourceProjectAuthority")))throw new SecurityException("original_source_project_requires_owner_review");
        if(naturalSourceProject){JSONObject reviewed=ControlNaturalSourceProject.admit(cognition,request.getJSONObject("reviewedNaturalSourceProject"));ControlSourceConstructionCompetence.verifyAdmission(tasks,cognition,request,reviewed,this::cognitiveQuantum);}
        boolean repositoryAlgorithmExtension=reviewedToolAuthority==ReviewedToolAuthority.REPOSITORY_ALGORITHM_EXTENSION;
        if(ControlRepositoryAlgorithmExtension.NATIVE.equals(operation)||ControlRepositoryAlgorithmExtension.OP.equals(operation)!=repositoryAlgorithmExtension||(!repositoryAlgorithmExtension&&request.has("hostRepositoryAlgorithmExtensionAuthority")))throw new SecurityException("original_repository_algorithm_extension_requires_owner_review");
        if(repositoryAlgorithmExtension){JSONObject reviewed=ControlRepositoryAlgorithmExtension.admit(cognition,request.getJSONObject("reviewedRepositoryAlgorithmExtension"));if(!ControlCognitiveTasks.requestSha256(reviewed).equals(ControlCognitiveTasks.requestSha256(request)))throw new SecurityException("repository_algorithm_extension_scope_or_budget_changed");}
        boolean sourceSystemInvention=reviewedToolAuthority==ReviewedToolAuthority.SOURCE_SYSTEM_INVENTION;
        if(ControlSourceSystemInvention.NATIVE.equals(operation)||ControlSourceSystemInvention.OP.equals(operation)!=sourceSystemInvention||(!sourceSystemInvention&&request.has("hostSourceSystemInventionAuthority")))throw new SecurityException("exact_original_source_system_requires_owner_review");
        if(sourceSystemInvention){JSONObject reviewed=ControlSourceSystemInvention.admit(cognition,request.getJSONObject("reviewedSystemInvention"));ControlSourceConstructionCompetence.verifyAdmission(tasks,cognition,request,reviewed,this::cognitiveQuantum);}
        boolean differentialRepository=reviewedToolAuthority==ReviewedToolAuthority.DIFFERENTIAL_REPOSITORY_STUDY;
        if(ControlRepositoryDifferentialStudy.NATIVE.equals(operation)||ControlRepositoryDifferentialStudy.OP.equals(operation)!=differentialRepository||(!differentialRepository&&request.has("hostRepositoryDifferentialAuthority")))throw new SecurityException("exact_original_repository_pair_requires_owner_review");
        if(differentialRepository){JSONObject reviewed=ControlRepositoryDifferentialStudy.admit(cognition,request.getJSONObject("reviewedRepositoryDifferentialStudy"));if(!ControlCognitiveTasks.requestSha256(reviewed).equals(ControlCognitiveTasks.requestSha256(request)))throw new SecurityException("repository_differential_scope_or_budget_changed");}
        boolean activeProject=reviewedToolAuthority==ReviewedToolAuthority.ACTIVE_PROJECT_STUDY;if(ControlActiveProjectStudy.OP.equals(operation)!=activeProject||(!activeProject&&request.has("hostActiveProjectStudyAuthority"))||(activeProject&&!ControlActiveProjectStudy.AUTH.equals(request.opt("hostActiveProjectStudyAuthority"))))throw new SecurityException("separate_exact_project_study_required");
        if(activeProject){JSONObject a=ControlActiveProjectStudy.admit(tasks,nativeCognition,cognition,request.getJSONObject("reviewedActiveProjectStudy"));if(!ControlCognitiveTasks.requestSha256(a).equals(ControlCognitiveTasks.requestSha256(request)))throw new SecurityException("exact_pure_project_study_scope_or_budget_changed");}
        boolean observedProject=reviewedToolAuthority==ReviewedToolAuthority.OBSERVED_PROJECT_STUDY;if(ControlObservedProjectStudy.OP.equals(operation)!=observedProject||(!observedProject&&request.has("hostObservedProjectAuthority"))||(observedProject&&!ControlObservedProjectStudy.AUTH.equals(request.opt("hostObservedProjectAuthority"))))throw new SecurityException("separate_project_observation_review_required");
        if(observedProject){JSONObject a=ControlObservedProjectStudy.admit(tasks,nativeCognition,cognition,request.getJSONObject("originalComparisonScope"),request.getJSONObject("selectedBinding"));if(!a.getString("project").equals(request.opt("project"))||!a.getString("conversation_id").equals(request.opt("conversation_id"))||!a.getJSONArray("sourceDependencies").toString().equals(request.getJSONArray("sourceDependencies").toString())||!a.getJSONArray("hostEvidenceTaskDependencies").toString().equals(request.getJSONArray("hostEvidenceTaskDependencies").toString()))throw new SecurityException("retained_project_comparison_changed");}
        boolean previousBuild=reviewedToolAuthority==ReviewedToolAuthority.PRIOR_PROJECT_BUILD;if(ControlObservedProjectBuild.OPERATION.equals(operation)!=previousBuild||(!previousBuild&&request.has("hostPreviousBuildReadAuthority"))||(previousBuild&&!ControlObservedProjectBuild.AUTHORITY.equals(request.opt("hostPreviousBuildReadAuthority"))))throw new SecurityException("exact_previous_build_review_required");
        if(previousBuild){JSONObject a=ControlObservedProjectBuild.admit(app,tasks,cognition,request.getJSONObject("reviewedPreviousBuildScope"));if(!a.getString("project").equals(request.opt("project"))||!a.getJSONArray("sourceDependencies").toString().equals(request.getJSONArray("sourceDependencies").toString()))throw new SecurityException("previous_build_source_changed");}
        boolean labSkill=reviewedToolAuthority==ReviewedToolAuthority.MEASURED_SKILL;if(ControlPrivateLabSkill.OPERATION.equals(operation)!=labSkill||(!labSkill&&request.has("hostPrivateLabSkillAuthority"))||(labSkill&&!ControlPrivateLabSkill.AUTHORITY.equals(request.opt("hostPrivateLabSkillAuthority"))))throw new SecurityException("exact private predicted-input review required");
        if(labSkill){JSONObject expected=ControlPrivateLabSkill.admit(tasks,cognition,request.getJSONObject("reviewedPrivateLabSkill"));if(!expected.getString("project").equals(request.opt("project"))||!expected.getJSONArray("sourceDependencies").toString().equals(request.optJSONArray("sourceDependencies").toString()))throw new SecurityException("private skill originals changed");}
        boolean importedTrial=reviewedToolAuthority==ReviewedToolAuthority.IMPORTED_PRIVATE_SKILL_TRIAL;
        if(ControlImportedPortableSkill.OPERATION.equals(operation)!=importedTrial||(!importedTrial&&request.has("hostImportedSkillTrialAuthority"))||(importedTrial&&!ControlImportedPortableSkill.AUTHORITY.equals(request.opt("hostImportedSkillTrialAuthority"))))throw new SecurityException("exact_imported_candidate_trial_requires_separate_owner_review");
        if(importedTrial)ControlImportedPortableSkill.validateTrialRequest(cognition,request);
        boolean scientificTable=reviewedToolAuthority==ReviewedToolAuthority.SCIENTIFIC_TABLE;
        if(ControlScientificTableWork.OP.equals(operation)!=scientificTable||(!scientificTable&&request.has("hostScientificTableAuthority"))||
            (scientificTable&&!ControlScientificTableWork.AUTH.equals(request.opt("hostScientificTableAuthority"))))throw new SecurityException("exact_scientific_table_review_required");
        if(scientificTable){JSONObject exact=ControlScientificTableWork.admit(cognition,request.getJSONObject("reviewedScientificTable"));
            if(!exact.getString("project").equals(request.opt("project"))||!exact.getJSONArray("sourceDependencies").toString().equals(request.getJSONArray("sourceDependencies").toString()))throw new SecurityException("exact original table scope changed");}
        boolean labAuthority=reviewedToolAuthority==ReviewedToolAuthority.MEASUREMENT_LAB;
        if(ControlMeasurementLabWork.OPERATION.equals(operation)!=labAuthority||(!labAuthority&&request.has("hostMeasurementLabAuthority"))||(labAuthority&&!ControlMeasurementLabWork.AUTHORITY.equals(request.opt("hostMeasurementLabAuthority"))))throw new SecurityException("exact laboratory admission required");
        if(labAuthority){JSONObject expected=ControlMeasurementLabWork.admit(cognition,request.getJSONObject("reviewedLab"));if(!expected.getString("project").equals(request.opt("project"))||!expected.getJSONArray("sourceDependencies").toString().equals(request.optJSONArray("sourceDependencies").toString()))throw new SecurityException("laboratory original scope changed");}
        if(ControlPrivateResearchStudy.OPERATION.equals(operation)!=privateStudyAuthority||(!privateStudyAuthority&&request.has("hostPrivateStudyAuthority"))||(privateStudyAuthority&&!ControlPrivateResearchStudy.AUTHORITY.equals(request.opt("hostPrivateStudyAuthority"))))throw new SecurityException("local_study_requires_exact_owner_scope");
        if(privateStudyAuthority){JSONObject expected=ControlPrivateResearchStudy.admit(tasks,cognition,request.getJSONObject("retainedStudy"));if(!expected.getString("project").equals(request.opt("project"))||!expected.getJSONArray("sourceDependencies").toString().equals(request.getJSONArray("sourceDependencies").toString()))throw new SecurityException("local_study_scope_or_dependencies_changed");}
        if(ControlApprovedSkillWork.OPERATION.equals(operation)!=approvedSkillAuthority||(!approvedSkillAuthority&&(request.has("hostApprovedSkillAuthority")||request.has("standaloneSkillReviewDigest")))||(approvedSkillAuthority&&!ControlApprovedSkillWork.AUTHORITY.equals(request.opt("hostApprovedSkillAuthority"))))throw new SecurityException("approved_skill_requires_exact_owner_admission");
        if(approvedSkillAuthority){JSONObject reviewed=request.optJSONObject("reviewedSkillScope");if(request.has("standaloneSkillReviewDigest")){if(reviewed==null||!ControlApprovedSkillWork.standalone(request,reviewed)||!ControlApprovedSkillWork.current(app,reviewed))throw new SecurityException("standalone_approved_skill_scope_changed");}else if(!request.has("parallelBundleDigest"))throw new SecurityException("approved_skill_requires_exact_owner_admission");}
        if(ControlDocumentObjectiveWork.OPERATION.equals(operation)!=documentObjectiveAuthority||(!documentObjectiveAuthority&&request.has("hostDocumentObjectiveAuthority"))||(documentObjectiveAuthority&&!ControlDocumentObjectiveWork.AUTHORITY.equals(request.opt("hostDocumentObjectiveAuthority"))))throw new SecurityException("document_objective_requires_exact_owner_admission");
        if(ControlSourceCompetence.operation(operation)!=sourceCompetenceAuthority||(!sourceCompetenceAuthority&&request.has("sourceCompetenceOwnerAdmitted")))throw new SecurityException("source_competence_requires_exact_owner_admission");
        if(sourceCompetenceAuthority){if(!Boolean.TRUE.equals(request.opt("sourceCompetenceOwnerAdmitted")))throw new SecurityException("source_competence_owner_admission_changed");ControlSourceCompetence.validateOwnerRequest(request);}
        if(ControlSourceSuccession.operation(operation)!=sourceSuccessionAuthority||(!sourceSuccessionAuthority&&request.has("sourceSuccessionOwnerAdmitted")))throw new SecurityException("source_succession_requires_exact_owner_admission");
        if(sourceSuccessionAuthority){if(!Boolean.TRUE.equals(request.opt("sourceSuccessionOwnerAdmitted")))throw new SecurityException("source_succession_owner_admission_changed");ControlSourceSuccession.validateOwnerRequest(request);}
        if(ControlCorpusAcquisition.retained(request)){
            if(!corpusAuthority||request.has("documents"))throw new SecurityException("retained_corpus_requires_owner_admission");
            ControlCorpusAcquisition.validateCurrent(cognition,request);
        }
        if(request.has("parallelBundleDigest")||request.has("parallelBundleOwnerAdmitted")||request.has("parallelLaneId")){
            boolean repo=repositoryAuthority&&ControlRepositoryAcquisition.retained(request)&&request.optString("retainedIndexDigest").equals(request.opt("parallelSourceSnapshotDigest"))&&"exact-reviewed-repository".equals(request.optString("parallelSourceKind","exact-reviewed-repository"));JSONObject publicScope=request.optJSONObject("parallelPublicSourceScope");boolean research=publicResearchAuthority&&publicScope!=null&&ControlPublicResearchWork.SUPERVISOR_SOURCE_KIND.equals(request.opt("parallelSourceKind"))&&publicScope.optString("scopeDigest").equals(request.opt("parallelSourceSnapshotDigest"))&&ControlPublicResearchWork.SUPERVISOR_CAPABILITY.equals(request.opt("parallelCapability"))&&ControlPublicResearchWork.currentSupervisorScope(app,publicScope);
            JSONObject documentScope=request.optJSONObject("reviewedDocumentScope");boolean document=documentObjectiveAuthority&&documentScope!=null&&ControlDocumentObjectiveWork.SOURCE_KIND.equals(request.opt("parallelSourceKind"))&&documentScope.optString("scopeDigest").equals(request.opt("parallelSourceSnapshotDigest"))&&ControlDocumentObjectiveWork.CAPABILITY.equals(request.opt("parallelCapability"))&&ControlDocumentObjectiveWork.current(cognition,documentScope);
            JSONObject skillScope=request.optJSONObject("reviewedSkillScope");boolean skill=approvedSkillAuthority&&skillScope!=null&&ControlApprovedSkillWork.SOURCE_KIND.equals(request.opt("parallelSourceKind"))&&skillScope.optString("scopeDigest").equals(request.opt("parallelSourceSnapshotDigest"))&&skillScope.optString("capabilityId").equals(request.opt("parallelCapability"))&&ControlApprovedSkillWork.current(app,skillScope);
            if(!(repo||research||document||skill)||!Boolean.TRUE.equals(request.opt("parallelBundleOwnerAdmitted"))||!NexusLibraryProtocol.sha(request.optString("parallelBundleDigest"))||!request.optString("parallelLaneId").matches("lane[1-9][0-9]*")||request.optString("parallelCapability").isBlank())
                throw new SecurityException("parallel_owner_reviewed_source_lane_required");
        }
        if(ControlRepositoryAcquisition.retained(request)){
            if(!repositoryAuthority||request.has("snapshot")||request.has("maintenance")||request.has("reviewedSourceIndex")||request.has("priorCompilerCandidate"))throw new SecurityException("retained_repository_requires_owner_admission");
            ControlRepositoryAcquisition.validateCurrent(cognition,request);
            ControlRepositoryAcquisition.validateGroundingCurrent(tasks,cognition,request);
            ControlRepositoryAcquisition.validateContractCurrent(tasks,cognition,request);validateReviewedGoalProjectPins(request);
        }
        if(ControlLanguageTrial.retained(request)){
            if(!trialAuthority||request.has("model"))throw new SecurityException("retained_language_trial_requires_owner_admission");
            ControlLanguageTrial.validateCurrent(tasks,cognition,request);
        }
        if(ControlLanguageTrial.Integration.retained(request)){
            if(!trialAuthority||request.has("model"))throw new SecurityException("retained_language_integration_requires_owner_admission");
            ControlLanguageTrial.validateModelLineage(tasks,cognition,request);
        }
        if(request.has("retainedWorkflowEvidence")){
            if(!trialAuthority||!ControlReviewedWorkflowLearning.retained(request))throw new SecurityException("reviewed_workflow_learning_requires_owner_admission");
            ControlReviewedWorkflowLearning.validateCurrent(tasks,cognition,request);
        }
        if(ControlLanguageTrial.TransitionTrial.retained(request)){
            if(!trialAuthority||request.has("operators"))throw new SecurityException("retained_transition_trial_requires_owner_admission");
            ControlLanguageTrial.TransitionTrial.current(tasks,cognition,request);
        }
        if(operation.startsWith("cognition."))request.put("operation",operation);
        if(ControlDocumentAcquisition.retained(request)){
            if(request.has("sourceText")||request.has("model"))throw new SecurityException("retained_document_source_and_model_must_be_host_loaded");
            ControlDocumentAcquisition.hydrate(cognition,request);
            if(ControlDocumentAcquisition.hasModel(request)){
                if(!trialAuthority)throw new SecurityException("retained_document_model_requires_owner_admission");
                ControlDocumentAcquisition.hydrateModel(tasks,cognition,request);
            }
        }
        // This closure is host-authored, including for generic computations
        // whose input already contains copied values from retained records.
        request.remove("hostEvidenceDependencies");
        if(operation.startsWith("cognition.")&&!operation.equals(ControlNativeCognition.OPERATION))
            request.put("hostEvidenceDependencies",ControlNativeCognition.evidenceDependencies(cognition.evidenceMetadata(),request));
        spec.put("replaySafe",pure(operation));
        if(operation.equals(ControlNativeCognition.OPERATION)){
            if(!request.has("objectiveId"))request.put("objectiveId",spec.optString("id",UUID.randomUUID().toString()));
            request.put("sourceDependencies",new JSONArray().put(ControlNativeCognition.sourceIdentity(request)));
            JSONArray resources=spec.optJSONArray("resources");if(resources==null)resources=new JSONArray();
            resources.put("control:conversation:"+sha256(request.getString("conversation_id")));spec.put("resources",resources);}
        if(sourceCompetenceAuthority){JSONArray resources=spec.optJSONArray("resources");if(resources==null)resources=new JSONArray();resources.put("control:source-competence:"+sha256(request.getString("project")));spec.put("resources",resources);}
        if(publicResearchAuthority){JSONArray resources=spec.optJSONArray("resources");if(resources==null)resources=new JSONArray();String resource="control:scoped-public-research:"+sha256(request.getString("pairedScopePin")+"\n"+request.getJSONObject("reviewedScope").getString("origin"));boolean present=false;for(int i=0;i<resources.length();i++)present|=resource.equals(resources.opt(i));if(!present)resources.put(resource);spec.put("resources",resources);}
        if(sourceSuccessionAuthority){JSONArray resources=spec.optJSONArray("resources");if(resources==null)resources=new JSONArray();resources.put("control:source-succession:"+sha256(request.getString("project")+"\n"+request.getString("componentId")));spec.put("resources",resources);}
        if(operation.startsWith("evolution.")||operation.equals("competence.construct")){
            JSONArray resources=spec.optJSONArray("resources");if(resources==null)resources=new JSONArray();
            resources.put("control:evolution:"+skillWorkspace(request).getCanonicalPath());spec.put("resources",resources);}
        long reservation=resourceReservation(request);
        long memoryLimit=reservation;
        if(grounded(operation)){
            JSONObject supplied=specification.getJSONObject("request");
            positiveGroundedGrant(supplied,request,"maximumWork");
            memoryLimit=Math.min(reservation,positiveGroundedGrant(supplied,request,"memory_bytes"));
        }
        if(reservation>=0){
            // Physical admission belongs to the scheduler. A smaller caller
            // limit constrains each native slice, not the host or task lifetime.
            spec.put("memoryBytes",reservation);
            request.put("memory_bytes",memoryLimit);
        }else spec.remove("memoryBytes");
        JSONObject task=request.has("reviewedDraftParentTaskId")&&repositoryAuthority?
            tasks.submitReviewedDraftContinuation(spec,request.getString("reviewedDraftParentTaskId"),request.getString("reviewedDraftParentResultDigest")):
            request.has("reviewedWorkflowAnchorTaskId")&&trialAuthority&&ControlReviewedWorkflowLearning.retained(request)?
            tasks.submitReviewedWorkflowCandidate(spec,request.getString("reviewedWorkflowAnchorTaskId"),request.getString("reviewedWorkflowAnchorResultDigest")):
            request.has("reviewedGoalContinuationTaskId")&&repositoryAuthority?
                tasks.submitReviewedGoalContinuation(spec,request.getString("reviewedGoalContinuationTaskId"),request.getString("reviewedGoalContinuationResultDigest")):
                tasks.submit(spec);
        changed();return task.getString("id");
    }
    /** Owner-created schedules use the same persistent native computation
     * journal, but never the conversation action resolver or a personal chat.
     * Each occurrence has one exact identity; this method cannot accept an
     * arbitrary operation, provider, microphone or remote action. */
    private static String scheduledScope(String scheduleId){
        if(scheduleId==null||!scheduleId.matches("[a-f0-9-]{36}"))throw new IllegalArgumentException("Invalid schedule identity");
        return "native-schedule:"+scheduleId;
    }
    private static String scheduledSource(String scheduleId,String occurrence){
        scheduledScope(scheduleId);
        if(occurrence==null||!occurrence.startsWith("schedule-"+scheduleId+"-")||
            !occurrence.substring(("schedule-"+scheduleId+"-").length()).matches("[0-9]{1,19}"))
            throw new IllegalArgumentException("Invalid scheduled occurrence");
        return "scheduled-utterance:"+occurrence;
    }
    String submitScheduledText(String scheduleId,String occurrence,String prompt)throws Exception{
        String scope=scheduledScope(scheduleId),source=scheduledSource(scheduleId,occurrence);
        if(prompt==null||prompt.isBlank()||prompt.getBytes(java.nio.charset.StandardCharsets.UTF_8).length>12000)
            throw new IllegalArgumentException("Invalid scheduled native instructions");
        JSONObject request=new JSONObject().put("operation","cognition.interact").put("text",prompt)
            .put("language","auto").put("sourceId",source).put("objectiveId",occurrence)
            .put("conversation_id",scope).put("project","Native scheduled answers").put("scheduledOccurrence",occurrence);
        return submit(new JSONObject().put("id",occurrence).put("objective","Scheduled native answer")
            .put("request",request).put("resources",new JSONArray().put("control:schedule:"+scheduleId)));
    }
    JSONObject scheduledTextStatus(String scheduleId,String occurrence,String prompt)throws Exception{
        String scope=scheduledScope(scheduleId),source=scheduledSource(scheduleId,occurrence);
        JSONObject task=tasks.task(occurrence),request=task.getJSONObject("request");
        if(!occurrence.equals(task.opt("id"))||!"cognition.interact".equals(request.opt("operation"))||
            !scope.equals(request.opt("conversation_id"))||!source.equals(request.opt("sourceId"))||
            !occurrence.equals(request.opt("scheduledOccurrence"))||!occurrence.equals(request.opt("objectiveId"))||
            !"auto".equals(request.opt("language"))||!"Native scheduled answers".equals(request.opt("project"))||
            !prompt.equals(request.opt("text")))
            throw new SecurityException("scheduled_native_task_binding_changed");
        // Even a task with the right ID cannot import facts, model weights,
        // grants over personal context or a caller-authored continuation.
        Set<String> allowed=Set.of("operation","text","language","sourceId","objectiveId","conversation_id","project",
            "scheduledOccurrence","hostEvidenceDependencies","memory_bytes","grant");
        for(java.util.Iterator<String> fields=request.keys();fields.hasNext();)if(!allowed.contains(fields.next()))
            throw new SecurityException("scheduled_native_task_has_unapproved_input");
        ControlCognitiveTasks.OwnerTaskControls controls=ControlCognitiveTasks.ownerTaskControls(task,task.optBoolean("workerActive"));
        JSONObject observation=new JSONObject().put("state",task.getString("status")).put("occurrence",occurrence)
            .put("taskCreatedAt",task.optLong("createdAt",-1)).put("taskOperation",task.optString("operation"))
            .put("ownerPrimaryControl",controls.primary()).put("ownerRequestedControl",controls.requested()).put("ownerCanCancel",controls.cancel());
        JSONObject result=task.optJSONObject("result");
        if(result!=null)observation.put("nativeState",result.optString("state","")).put("blockKind",result.optString("blockKind",""));
        if("completed".equals(task.opt("status"))){
            JSONObject grounding=result==null?null:result.optJSONObject("grounding");
            JSONObject outer=task.optJSONObject("checkpoint"),cursor=outer==null?null:outer.optJSONObject("nativeComputation");
            JSONObject sealed=cursor==null?null:cursor.optJSONObject("checkpoint");
            if(result==null||!"asterion.control.interaction-result/1".equals(result.opt("schema"))||
                !"answered".equals(result.opt("state"))||!Boolean.TRUE.equals(result.opt("objectiveComplete"))||
                grounding==null||!source.equals(grounding.opt("utteranceSource"))||!Boolean.FALSE.equals(grounding.opt("worldEffectsExecuted"))||
                sealed==null||!sealed.optString("digest","").matches("[a-f0-9]{64}"))
                throw new SecurityException("scheduled_native_answer_unverified");
            ControlCognitivePresentation.Reply reply=ControlCognitiveResult.reply(ControlNativeCognition.OPERATION,result);
            if(!"completed".equals(reply.state())||reply.text().isBlank())throw new SecurityException("scheduled_native_answer_not_established");
            observation.put("text",reply.text()).put("answerSha256",sha256(reply.text()))
                .put("checkpointSha256",sealed.getString("digest")).put("worldEffectsExecuted",false);
        }
        return observation;
    }
    void cancelScheduledText(String scheduleId,String occurrence,String prompt)throws Exception{
        scheduledTextStatus(scheduleId,occurrence,prompt);taskAction(occurrence,"cancel");
    }
    void deleteScheduledText(String scheduleId)throws Exception{
        JSONObject receipt=forgetConversation(scheduledScope(scheduleId));
        JSONObject work=receipt.optJSONObject("task_deletion");
        if(work==null||!Boolean.TRUE.equals(work.opt("complete")))throw new IllegalStateException("Scheduled native work is still retiring");
    }
    public void taskAction(String id,String action)throws Exception{
        if("pause".equals(action))tasks.pause(id);else if("resume".equals(action))tasks.resume(id);else if("cancel".equals(action))tasks.cancel(id);
        else throw new IllegalArgumentException("unsupported_work_action");
        String invocation=nativeCalls.get(id);if(invocation!=null&&(action.equals("pause")||action.equals("cancel")))signalNative(invocation);changed();
    }
    /** Atomically apply the owner-selected durable Work identity and return
     * the scheduler's actual resulting state, not an unconditional toast. */
    JSONObject reviewedTaskAction(String id,String action,long createdAt,String operation)throws Exception{
        JSONObject result=tasks.reviewedOwnerControl(id,action,createdAt,operation);
        String invocation=nativeCalls.get(id);if(invocation!=null&&(action.equals("pause")||action.equals("cancel"))&&action.equals(result.opt("requestedControl")))signalNative(invocation);
        changed();return result;
    }
    public JSONObject renewTaskResources(String id,JSONObject renewal)throws Exception{
        if(renewal==null)throw new IllegalArgumentException("resource_renewal_required");
        JSONObject admitted=new JSONObject(renewal.toString());
        if(renewal.has("memoryBytes")){
            long value=physicalInteger(renewal.get("memoryBytes"));
            if(value<=0||value!=physicalInteger(admitted.opt("memoryBytes")))throw new IllegalArgumentException("positive_exact_physical_grant_required:memoryBytes");
        }
        if(renewal.has("grant")){
            JSONObject original=renewal.getJSONObject("grant"),copied=admitted.getJSONObject("grant");
            for(java.util.Iterator<String> it=original.keys();it.hasNext();){
                String key=it.next();long value=physicalInteger(original.get(key));
                if(value<=0||value!=physicalInteger(copied.opt(key)))throw new IllegalArgumentException("positive_exact_physical_grant_required:"+key);
            }
        }
        updateDeviceHealth();JSONObject result=tasks.renewResourceGrant(id,admitted);changed();return result;
    }
    private void signalNative(String invocation){
        if(!NativeControlKernel.available())return;
        try{NativeControlKernel.call(new JSONObject().put("operation","foundation.cancel").put("requestId",invocation));}
        catch(Exception unavailable){persistenceIssue="Native stop signal was not acknowledged; the task retains its stop request";}
    }
    private void signalSuspendedWork(){
        for(String invocation:tasks.suspendedNativeInvocations()){
            // The exact active attempt must have registered its invocation;
            // it is never appropriate to stop a successor or an unrelated ID.
            int separator=invocation.lastIndexOf(':');String taskId=invocation.substring("work:".length(),separator);
            if(invocation.equals(nativeCalls.get(taskId)))signalNative(invocation);
        }
    }
    private long resourceReservation(JSONObject request){
        String operation=operation(request);long bytes=request.toString().getBytes(StandardCharsets.UTF_8).length;
        if(ControlSequenceWork.operation(operation)){try{JSONObject scope=request.getJSONObject("sequenceScope");return ControlSequenceWork.reservation(scope.getJSONObject("configuration"),Math.max(scope.getLong("sourceBytes"),scope.optLong("resourceSourceBytes",0)));}catch(Exception invalid){return -1;}}

        if(ControlNativeCognition.OPERATION.equals(operation)){
            try{bytes=Math.addExact(bytes,cognition.projectKnowledgeSerializedExtent(request.optString("project","General")));}
            catch(ArithmeticException overflow){return -1;}catch(Exception unavailable){/* The exact admission path revalidates the store. */}
        }
        if(ControlDocumentAcquisition.hasModel(request)&&!request.has("model")){
            long extent=request.optLong("documentModelBytes",-1);
            if(extent<1||extent>Long.MAX_VALUE-bytes)return -1;
            bytes+=extent;
        }
        if(ControlDocumentAcquisition.retained(request)&&!request.has("sourceText")){
            long extent=request.optLong("sourceBytes",-1);
            if(extent<1||extent>Long.MAX_VALUE-bytes)return -1;
            bytes+=extent;
        }
        if((ControlLanguageTrial.retained(request)||ControlLanguageTrial.Integration.retained(request))&&!request.has("model")){
            long extent=request.optLong("candidateBytes",-1);
            if(extent<1||extent>Long.MAX_VALUE-bytes)return -1;
            bytes+=extent;
        }
        if(ControlRepositoryAcquisition.hasGroundingBase(request)&&!request.has("model")){
            long extent=request.optLong("baseModelBytes",-1);
            if(extent<1||extent>Long.MAX_VALUE-bytes)return -1;
            bytes+=extent;
        }
        if(ControlRepositoryAcquisition.ASSEMBLY_OPERATION.equals(operation)&&!request.has("maintenance")){
            long extent=request.optLong("maintenanceResultBytes",-1);
            if(extent<1||extent>Long.MAX_VALUE-bytes)return -1;
            bytes+=extent;
        }
        if(ControlRepositoryAcquisition.retained(request)&&!request.has("snapshot")){
            long extent=request.optLong("repositoryBytes",-1);
            if(request.has("draftAssemblyTaskId")){
                long candidate=request.optLong("draftRepositoryBytes",-1),lineage=request.optLong("draftLineageResultBytes",-1);
                if(extent<0||candidate<0||lineage<0||Math.max(extent,candidate)>Long.MAX_VALUE-lineage)return -1;
                extent=Math.max(extent,candidate)+lineage;
            }
            if(extent<0||extent>Long.MAX_VALUE-bytes)return -1;
            bytes+=extent;
        }
        if(ControlCorpusAcquisition.retained(request)&&!request.has("documents")){
            long extent=request.optLong("corpusBytes",-1);
            if(extent<1||extent>Long.MAX_VALUE-bytes)return -1;
            bytes+=extent;
        }
        if(operation.startsWith("memory.")||operation.startsWith("world.")||operation.startsWith("presence.")||operation.equals("preferences")||
           operation.equals("experience")||operation.startsWith("source.")||operation.startsWith("architecture.")||operation.startsWith("ecosystem.")||operation.equals("conversation.delete"))return Math.max(8L<<20,bytes*8L);
        if(!(operation.startsWith("cognition.")||operation.startsWith("reasoning.")||operation.startsWith("foundation.")||operation.startsWith("evolution.")||operation.equals("competence.construct")||operation.equals(SCREEN_SAMPLE)))return -1;
        long working=Math.max(32L<<20,Math.min(Long.MAX_VALUE/64,bytes)*64);JSONArray matrix=request.optJSONArray("matrix");
        if(ControlNativeCognition.OPERATION.equals(operation)||"cognition.interact".equals(operation))working=sharedDialogueReservation(working,request.optString("project","General"),request.optString("conversation_id",""));
        if(ControlScientificTableWork.OP.equals(operation)){try{working=ControlScientificTableWork.reservation(request,working);}catch(Exception invalid){return -1;}}
        if(ControlRepositoryAcquisition.retained(request)){
            long largest=request.optLong("largestRepositorySourceBytes",-1);
            if(request.has("draftAssemblyTaskId"))largest=Math.max(largest,request.optLong("largestDraftRepositorySourceBytes",-1));
            if(largest<0||largest>Long.MAX_VALUE/256||working>Long.MAX_VALUE-largest*256)return -1;
            working+=largest*256;
        }
        if(operation.startsWith("cognition.")){
            long requested=request.optLong("memory_bytes",0);if(requested>0)working=Math.max(working,requested);
            JSONObject grant=request.optJSONObject("grant");long nativeMemory=grant==null?0:grant.optLong("memoryBytes",0);
            if(nativeMemory>Long.MAX_VALUE/4)return -1;if(nativeMemory>0)working=Math.max(working,nativeMemory*4);
        }
        if(matrix!=null){long rows=matrix.length(),columns=rows==0||matrix.optJSONArray(0)==null?0:matrix.optJSONArray(0).length();
            double projected=32d*(1L<<20)+(rows*rows+2d*rows*columns+rows*columns*columns)*4096d;
            if(projected>=Long.MAX_VALUE)return -1;working=Math.max(working,(long)projected);}
        if(operation.equals("reasoning.synthesize")||operation.startsWith("evolution.")||operation.equals("competence.construct"))
            working=Math.max(working,Math.max(32L<<20,health.optLong("available_memory_bytes",Runtime.getRuntime().maxMemory())/5));
        return working;
    }
    public JSONObject execute(JSONObject untrusted)throws Exception{
        JSONObject request=new JSONObject(untrusted.toString());normalizeConversation(request);String operation=operation(request);
        if(ControlHybridWork.OPERATION.equals(operation))throw new SecurityException("hybrid_work_requires_durable_owner_admission");
        if(ControlPublicResearchWork.OPERATION.equals(operation)||request.has("hostPublicResearchAuthority")||request.has(ControlResearchFollowup.FIELD))throw new SecurityException("public_research_requires_durable_owner_admission");
        if(ControlPrivateLabSkill.OPERATION.equals(operation)||request.has("hostPrivateLabSkillAuthority"))throw new SecurityException("private skill reuse requires durable owner review");
        if(ControlImportedPortableSkill.OPERATION.equals(operation)||request.has("hostImportedSkillTrialAuthority"))throw new SecurityException("Imported candidate trial requires separate durable owner review");
        if(ControlProjectIntervention.OP.equals(operation)||request.has("hostProjectInterventionAuthority"))throw new SecurityException("choose a separate local experiment");
        if(ControlContractWork.OP.equals(operation)||request.has("hostContractGetAuthority"))throw new SecurityException("select and approve the concrete public GET");
        if(ControlContractEvidenceWork.OP.equals(operation)||ControlContractEvidenceWork.NATIVE.equals(operation)||request.has("hostContractEvidenceAuthority"))throw new SecurityException("select exact settled service evidence for a local report");
        if(ControlArchivedResearchStudy.OP.equals(operation)||request.has("hostArchivedResearchAuthority"))throw new SecurityException("select both original research tasks");
        if(ControlCrossProjectLearningWork.OP.equals(operation)||ControlCrossProjectLearningWork.NATIVE.equals(operation)||request.has("hostCrossProjectLearningAuthority"))throw new SecurityException("exact_original_cross_project_learning_review_required");
        if(ControlGoalLearningCycleWork.OP.equals(operation)||ControlGoalLearningCycleWork.NATIVE.equals(operation)||request.has("hostGoalLearningCycleAuthority"))throw new SecurityException("exact_original_goal_learning_study_review_required");
        if(ControlSourceSynthesisWork.OP.equals(operation)||ControlSourceSynthesisWork.NATIVE.equals(operation)||request.has("hostSourceSynthesisAuthority"))throw new SecurityException("exact_original_source_synthesis_review_required");
        if(ControlCompetenceAcquisitionWork.OP.equals(operation)||ControlProjectCompetence.OP.equals(operation)||request.has("hostCompetenceAcquisitionAuthority")||
            request.has("hostProjectCompetenceAuthority")||request.has("projectCompetenceCatalog"))
            throw new SecurityException("exact_original_project_competence_work_review_required");
        if(ControlIndependentSuiteWork.OP.equals(operation)||ControlIndependentSuiteWork.NATIVE.equals(operation)||request.has("hostIndependentSuiteWorkAuthority"))throw new SecurityException("exact_original_independent_behavior_suite_review_required");
        if(ControlSelfUpgradeAssessment.OP.equals(operation)||ControlSelfUpgradeAssessment.NATIVE.equals(operation)||request.has("hostSelfUpgradeAssessmentAuthority"))throw new SecurityException("exact_prior_self_upgrade_assessment_review_required");
        if(ControlSelfSourceWork.OP.equals(operation)||request.has("hostSelfSourceObjectiveAuthority"))throw new SecurityException("exact_built_self_source_objective_review_required");
        if(ControlSelfEvolutionRuntime.OP.equals(operation)||ControlSelfEvolutionRuntime.NATIVE.equals(operation)||request.has("hostSelfEvolutionRuntimeAuthority"))throw new SecurityException("exact_evolving_runtime_owner_review_required");
        if(ControlSelfEvolutionBundle.OP.equals(operation)||ControlSelfEvolutionBundle.NATIVE.equals(operation)||ControlSelfEvolutionBundle.ROLLBACK.equals(operation)||request.has("hostSelfEvolutionBundleAuthority"))throw new SecurityException("exact_original_self_evolution_requires_owner_review");
        if(ControlIndexedSystemInvention.OP.equals(operation)||request.has("hostIndexedSystemInventionAuthority"))throw new SecurityException("indexed_source_system_requires_durable_owner_review");
        if(ControlProjectCompilerContinuation.OP.equals(operation)||ControlProjectCompilerContinuation.NATIVE.equals(operation)||request.has("hostProjectCompilerContinuationAuthority"))throw new SecurityException("exact_original_project_compiler_review_required");
        if(ControlWholeProjectGoal.OP.equals(operation)||ControlWholeProjectGoal.NATIVE.equals(operation)||request.has("hostWholeProjectGoalAuthority"))throw new SecurityException("original_whole_project_goal_requires_owner_review");
        if(ControlNaturalSourceProject.OP.equals(operation)||ControlNaturalSourceProject.NATIVE.equals(operation)||request.has("hostNaturalSourceProjectAuthority"))throw new SecurityException("original_source_project_requires_owner_review");
        if(ControlRepositoryAlgorithmExtension.OP.equals(operation)||ControlRepositoryAlgorithmExtension.NATIVE.equals(operation)||request.has("hostRepositoryAlgorithmExtensionAuthority"))throw new SecurityException("original_repository_algorithm_extension_requires_owner_review");
        if(ControlSourceSystemInvention.OP.equals(operation)||ControlSourceSystemInvention.NATIVE.equals(operation)||request.has("hostSourceSystemInventionAuthority"))throw new SecurityException("exact_original_source_system_requires_owner_review");
        if(ControlRepositoryDifferentialStudy.OP.equals(operation)||ControlRepositoryDifferentialStudy.NATIVE.equals(operation)||request.has("hostRepositoryDifferentialAuthority"))throw new SecurityException("exact_original_repository_pair_requires_owner_review");
        if(ControlActiveProjectStudy.OP.equals(operation)||request.has("hostActiveProjectStudyAuthority"))throw new SecurityException("exact_independently_reviewed_original_required");
        if(ControlObservedProjectStudy.OP.equals(operation)||request.has("hostObservedProjectAuthority"))throw new SecurityException("literal_program_dataset_binding_must_be_reviewed");
        if(ControlObservedProjectBuild.OPERATION.equals(operation)||request.has("hostPreviousBuildReadAuthority"))throw new SecurityException("prior_build_read_must_be_reviewed");
        if(ControlScientificTableWork.OP.equals(operation)||request.has("hostScientificTableAuthority"))throw new SecurityException("exact scientific table requires durable owner admission");
        if(ControlMeasurementLabWork.OPERATION.equals(operation)||request.has("hostMeasurementLabAuthority"))throw new SecurityException("laboratory requires durable owner admission");
        if(ControlPrivateResearchStudy.OPERATION.equals(operation)||request.has("hostPrivateStudyAuthority"))throw new SecurityException("local_study_requires_durable_owner_scope");
        if(ControlApprovedSkillWork.OPERATION.equals(operation)||request.has("hostApprovedSkillAuthority"))throw new SecurityException("approved_skill_requires_durable_owner_admission");
        if(ControlDocumentObjectiveWork.OPERATION.equals(operation)||request.has("hostDocumentObjectiveAuthority"))throw new SecurityException("document_objective_requires_durable_owner_admission");
        if(ControlSourceCompetence.operation(operation))throw new SecurityException("source_competence_requires_owner_admitted_durable_work");
        if(ControlSourceSuccession.operation(operation))throw new SecurityException("source_succession_requires_owner_admitted_durable_work");
        if(ControlSequenceWork.operation(operation)||operation.startsWith(ControlSequenceWork.PREFIX)&&!operation.endsWith(".capacity")&&!operation.endsWith(".inspect"))throw new SecurityException("sequence_candidates_require_owner_selected_local_work");
        if(ControlCorpusAcquisition.retained(request))throw new SecurityException("retained_corpus_requires_owner_admitted_work");
        if(ControlRepositoryAcquisition.retained(request))throw new SecurityException("retained_repository_requires_owner_admitted_work");
        if(ControlLanguageTrial.retained(request))throw new SecurityException("retained_language_trial_requires_owner_admitted_work");
        if(ControlLanguageTrial.Integration.retained(request))throw new SecurityException("retained_language_integration_requires_owner_admitted_work");
        if(ControlLanguageTrial.TransitionTrial.retained(request))throw new SecurityException("retained_transition_trial_requires_owner_admitted_work");
        java.util.function.BooleanSupplier cancelled=conversationalCancellation.get();
        if(cancelled!=null&&cancelled.getAsBoolean())throw new InterruptedException("conversation_cancelled");
        ControlCognitiveTasks.Execution execution=currentExecution.get();if(execution!=null)execution.checkCancelled();
        if(!request.has("memory_bytes")){long reservation=resourceReservation(request);if(reservation>=0)request.put("memory_bytes",reservation);}
        switch(operation){
            case "control.capabilities.read":return readCapabilities(request);
            case "control.integration.catalog":return ControlIntegrationServices.catalog(app,false);
            case "control.integration.skill_catalog":return ControlIntegrationServices.observeSkillCatalog(app);
            case "memory.recall":return new JSONObject().put("records",cognition.recall(request.optString("query",""),request.optString("project","General"),request.optInt("limit",30),request.optString("conversation_id","")));
            case "work.resources.renew":return renewTaskResources(request.getString("id"),request.getJSONObject("renewal"));
            case "work.acquire.advance":{
                JSONObject evidence=request.getJSONObject("advance");
                return tasks.advanceAcquisition(request.getString("id"),evidence,ControlNativeCognition.evidenceDependencies(cognition.evidenceMetadata(),evidence));}
            case "conversation.delete":return deleteConversation(app,request.getString("conversation_id"));
            case "source.delete":return forgetSource(request.getString("id"));
            case "memory.forget":return forgetMemory(request.getString("id"));
            case "source.acquire":return acquireSource(request);
            case SCREEN_SAMPLE:return observeScreen();
            case "presence.interaction":return observePresence(request);
            case "architecture.sources":return ControlSelfSource.list(app,request);
            case "architecture.source":return ControlSelfSource.source(app,request.getString("path"));
            case "architecture.analyze":{
                JSONObject source=ControlSelfSource.source(app,request.getString("path"));source.put("project","Control").put("title",source.getString("path")).put("retention","project").put("analyze_source",true);
                if(request.has("requestId"))source.put("requestId",request.getString("requestId"));return acquireSource(source);}
            case "memory.put":case "world.observe":case "experience":case "preferences":{
                JSONObject payload=request.optJSONObject("payload")==null?request:request.getJSONObject("payload");ControlNativeCognition.requirePublicRecord(payload);
                JSONObject result=cognition.apply(operation,payload,request.optString("scope","conversation:"+request.optString("conversation_id","workspace")));changed();return result;}
            case "ecosystem.discover":return AppBridge.list(app);
            case "ecosystem.capabilities":return AppBridge.capabilities(app,request.getString("package"));
            case "ecosystem.invoke":{JSONObject proposal=request.getJSONObject("proposal");AssistantCapabilities.validate(app,proposal);return AppBridge.invoke(app,proposal);}
            case "ecosystem.observe":return AppBridge.operation(app,request.getString("package"),request.getString("request_id"),false);
        }
        if(operation.startsWith("evolution."))request.put("workspace",skillWorkspace(request).getCanonicalPath());
        if(operation.startsWith("foundation.package."))throw new SecurityException("Package openings require a separately granted native document session");
        if(operation.equals(ControlNativeCognition.OPERATION))throw new IllegalStateException("Use the durable conversation entry point");
        if(!operation.startsWith("cognition.")&&!operation.startsWith("foundation.")&&!operation.startsWith("reasoning.")&&!operation.startsWith("evolution."))throw new IllegalArgumentException("No acquired native executor for this operation");
        request.put("operation",operation);
        return grounded(operation)?groundedSlice(request,execution):nativeCall(request);
    }
    private static boolean grounded(String operation){
        return "reasoning.deduce".equals(operation)||"reasoning.counterfactual".equals(operation);
    }
    private static JSONObject reasoningBlock(JSONObject result,String kind,String reason)throws Exception{
        return result.put("objectiveComplete",false).put("blocked",true).put("continuationSaved",false)
            .put("blockKind",kind).put("reason",reason);
    }
    private static JSONObject invalidProof(JSONObject result)throws Exception{
        return reasoningBlock(result,"reasoning_checkpoint_invalid","reasoning_checkpoint_invalid");
    }
    private static boolean proofPin(Object pin){
        return pin instanceof String&&((String)pin).matches("[0-9a-f]{64}");
    }
    // Transport checks only: the native kernel, not Java, replays the proof.
    // Compare one node at a time; don't stringify an entire long proof twice.
    private static boolean proofPrefix(JSONArray before,JSONArray after,ControlCognitiveTasks.Execution execution)throws Exception{
        if(before==null||after==null||before.length()>after.length())return false;
        for(int i=0;i<before.length();i++){
            if(execution!=null&&(i&63)==0)execution.checkCancelled();
            if(!canonical(before.get(i)).equals(canonical(after.get(i))))return false;
        }
        return true;
    }
    private static boolean groundedGrantExhausted(String error){
        // Native work.rs also uses E_RESOURCE for malformed fields and depth.
        // Match only the fixed exhaustion diagnoses, never arbitrary error text.
        return "E_RESOURCE: grounded reasoning work grant exhausted".equals(error)
            ||"E_RESOURCE: proof records exceed memory grant".equals(error)
            ||"E_RESOURCE: grounded reasoning memory grant exhausted".equals(error)
            ||"E_RESOURCE: grounded reasoning working set".equals(error);
    }
    private JSONObject groundedSlice(JSONObject request,ControlCognitiveTasks.Execution execution)throws Exception{
        String operation=request.getString("operation");
        JSONObject progress=execution==null?null:execution.checkpoint();
        JSONObject saved=progress==null?null:progress.optJSONObject("continuation");
        // Only the scheduler's admitted copy supplies a continuation. Never
        // change its original request, invocation identity or resource grants.
        if(saved!=null)request.put("checkpoint",saved.getJSONObject("kernelCheckpoint"));
        JSONObject prior=request.optJSONObject("checkpoint"),result;
        try{result=nativeCall(request);}
        catch(IllegalStateException failure){
            if(execution!=null)execution.checkCancelled();
            String error=failure.getMessage();
            // Exhaustion may precede the first derivation. A block never
            // creates a proof prefix or queues a retry with the same grant.
            if(groundedGrantExhausted(error))return reasoningBlock(
                new JSONObject().put("status","resource_blocked").put("nativeError",error),
                "reasoning_resource","reasoning_resource_exhausted");
            if(saved==null||error==null)throw failure;
            if(error.startsWith("E_CHECKPOINT:")||error.startsWith("E_PROOF:")||error.startsWith("E_VERIFY:"))
                return invalidProof(new JSONObject().put("status","proof_rejected"));
            throw failure;
        }
        if(execution!=null)execution.checkCancelled();
        JSONObject verification=result.optJSONObject("verification"),slice=result.optJSONObject("work_slice");
        JSONArray steps=result.optJSONArray("derivations");
        if(!"asterion.control.grounded-reasoning/1".equals(result.opt("schema"))||verification==null||slice==null||steps==null
            ||(result.has("ok")&&!Boolean.TRUE.equals(result.opt("ok")))
            ||!Boolean.TRUE.equals(verification.opt("proof_replayed"))||!proofPin(verification.opt("input_digest"))
            ||!proofPin(verification.opt("query_digest")))return invalidProof(result);
        String input=verification.getString("input_digest"),query=verification.getString("query_digest");
        boolean counterfactual="reasoning.counterfactual".equals(operation);
        Object branch=verification.opt("branch_digest");
        JSONObject delta=result.optJSONObject("counterfactual");
        if(counterfactual?(!proofPin(branch)||delta==null||!Boolean.TRUE.equals(delta.opt("isolated"))||
            !Boolean.FALSE.equals(delta.opt("base_modified"))):(verification.has("branch_digest")||delta!=null))
            return invalidProof(result);
        if(prior!=null&&(counterfactual?!branch.equals(prior.opt("branch_digest")):prior.has("branch_digest")))
            return invalidProof(result);
        if(saved!=null&&!query.equals(saved.opt("queryDigest")))return invalidProof(result);
        JSONArray previous=prior==null?new JSONArray():prior.optJSONArray("derivations");
        if(prior!=null&&(!input.equals(prior.opt("input_digest"))||!proofPrefix(previous,steps,execution)))return invalidProof(result);
        java.util.Set<String> ids=new java.util.HashSet<>();
        for(int i=0;i<steps.length();i++){
            if(execution!=null&&(i&63)==0)execution.checkCancelled();
            JSONObject step=steps.optJSONObject(i);
            if(step==null||!(step.opt("id") instanceof String)||step.getString("id").isEmpty()||!ids.add(step.getString("id")))
                return invalidProof(result);
        }
        if("complete".equals(result.opt("status"))){
            if(result.opt("checkpoint")!=JSONObject.NULL||!"fixed_point".equals(slice.opt("stop"))
                ||!Boolean.FALSE.equals(slice.opt("round_incomplete"))||result.has("blockKind")
                ||(result.has("blocked")&&!Boolean.FALSE.equals(result.opt("blocked")))
                ||(result.has("objectiveComplete")&&!Boolean.TRUE.equals(result.opt("objectiveComplete"))))return invalidProof(result);
            return result.put("objectiveComplete",true);
        }
        JSONObject checkpoint=result.optJSONObject("checkpoint");
        boolean bounded="round_limit".equals(slice.opt("stop"))&&Boolean.FALSE.equals(slice.opt("round_incomplete"));
        boolean limited="resource_grant".equals(slice.opt("stop"))&&Boolean.TRUE.equals(slice.opt("round_incomplete"));
        if(!"checkpointed".equals(result.opt("status"))||!(bounded||limited)||checkpoint==null
            ||!input.equals(checkpoint.opt("input_digest"))||!proofPrefix(steps,checkpoint.optJSONArray("derivations"),execution)
            ||steps.length()!=checkpoint.getJSONArray("derivations").length())return invalidProof(result);
        if(counterfactual?!branch.equals(checkpoint.opt("branch_digest")):checkpoint.has("branch_digest"))
            return invalidProof(result);
        if(steps.length()==previous.length())return reasoningBlock(result,"reasoning_no_progress","reasoning_no_progress");
        result.put("objectiveComplete",false).put("blockKind","reasoning_checkpoint");
        if(execution==null)return result.put("reason","reasoning_checkpoint_available").put("continuationSaved",false);
        JSONObject next=new JSONObject().put("schema","asterion.control.reasoning-continuation/1")
            .put("operation",operation).put("taskId",execution.taskId()).put("attempt",execution.attempt())
            .put("requestSha256",execution.requestSha256()).put("completedWork",steps.length())
            .put("queryDigest",query).put("kernelCheckpoint",checkpoint);
        execution.checkpoint(progress.put("continuation",next));
        return result.put("reason","reasoning_checkpointed").put("continuationSaved",true);
    }
    private record ReviewedRoleProjectionLease(String taskId,String resultDigest,JSONObject sourceRequest){}
    private List<ReviewedRoleProjectionLease> attachReviewedRolePriors(JSONObject current,String project,String conversation,JSONObject context,java.util.function.BooleanSupplier live)throws Exception{
        JSONArray sources=current.optJSONArray("reviewedSources");if(sources==null||!(current.opt("text") instanceof String))return List.of();String text=current.getString("text");JSONArray updated=new JSONArray();List<ReviewedRoleProjectionLease> leases=new ArrayList<>();
        for(int i=0;i<sources.length();i++){JSONObject row=sources.getJSONObject(i);JSONObject descriptor=null;try{descriptor=new JSONObject(row.optString("text",""));}catch(Exception ignored){}
            if(descriptor!=null&&"asterion.control.reviewed-native-role-candidate/1".equals(descriptor.optString("schema"))&&row.optString("sourceRoot").equals(descriptor.optString("sourceRoot"))&&row.optString("sourceRevision").equals(descriptor.optString("resultDigest"))){
                if(!live.getAsBoolean())throw new SecurityException("reviewed_structural_role_scope_revoked");String id=descriptor.getString("taskId"),digest=descriptor.getString("resultDigest");JSONObject candidate=tasks.reviewedSequenceRoleCandidate(id,digest,project,conversation,true);if(!candidate.getString("checkpointSha256").equals(descriptor.optString("checkpointSha256")))throw new SecurityException("reviewed_structural_role_candidate_changed");
                nativeCognition.validateReviewedContextPin(context,project,conversation);JSONObject prior=ControlSequenceWork.inferReviewedRoleContext(app,cognition,candidate,text,context,this::cognitiveQuantum);nativeCognition.validateReviewedContextPin(context,project,conversation);
                if(prior!=null){JSONObject projected=new JSONObject(descriptor.toString()).put("schema","asterion.control.reviewed-native-role-context/1").put("actualCurrentQualifiedNativeRoleProjection",prior);String content=projected.toString();row=new JSONObject(row.toString()).put("text",content).put("sourceSha256",sha256(content));leases.add(new ReviewedRoleProjectionLease(id,digest,candidate.getJSONObject("request")));}
            }
            updated.put(row);
        }
        if(!leases.isEmpty())current.put("reviewedSources",updated);return List.copyOf(leases);
    }
    private void validateReviewedRoleProjections(List<ReviewedRoleProjectionLease> leases,String project,String conversation,boolean complete)throws Exception{
        for(ReviewedRoleProjectionLease lease:leases){if(!tasks.reviewedResultCurrent(lease.taskId(),lease.resultDigest(),project,conversation))throw new SecurityException("reviewed_structural_role_work_revoked");if(complete)ControlSequenceWork.verifySources(app,cognition,lease.sourceRequest());else ControlSequenceWork.verifyRoleSourceMetadata(cognition,lease.sourceRequest());}
    }
    /** Native numerical proposals are part of the ordinary interaction.
     * Use only a current, independently reviewed local Work candidate; the
     * native model is not copied into every checkpoint and never authorizes
     * a connector, source read, action or permanent model activation. */
    // The Rust host owns one resident numerical candidate. Different projects
    // must not replace it between an exact continuation's representation and
    // generation calls. Only turns actually using a learned candidate hold
    // this gate; unrelated computations keep their existing concurrency.
    private final java.util.concurrent.locks.ReentrantLock dialogueModelQuantum=new java.util.concurrent.locks.ReentrantLock(true);
    private JSONObject currentOrdinaryDialogueModel(String project,String conversation)throws Exception{
        JSONObject candidate=tasks.reviewedDialogueCandidate(project,conversation,false);
        if(candidate==null)return null;
        String id=candidate.getString("taskId"),resultPin=candidate.getString("resultDigest"),modelPin=candidate.getString("checkpointSha256");
        if(!tasks.reviewedResultCurrent(id,resultPin,project,conversation))return null;
        return new JSONObject().put("checkpointSha256",modelPin).put("actualReviewedDialogueTaskId",id).put("actualReviewedDialogueResultDigest",resultPin)
            .put("sourceDependencies",candidate.getJSONArray("sourceDependencies")).put("readOnlyNativeDialogueCandidate",true)
            .put("productionActivationAuthorized",false).put("externalEffectsAuthorized",false);
    }
    private void verifyOrdinaryDialogueModel(JSONObject selection,String project,String conversation)throws Exception{
        if(selection==null)return;
        String id=selection.optString("actualReviewedDialogueTaskId"),result=selection.optString("actualReviewedDialogueResultDigest"),model=selection.optString("checkpointSha256");
        if(id.isBlank()||!tasks.reviewedResultCurrent(id,result,project,conversation)){
            if(!model.isBlank())cognitiveQuantum(new JSONObject().put("operation",ControlSequenceWork.PREFIX+"retire_dialogue_candidate").put("checkpointSha256",model));
            throw new SecurityException("reviewed_native_dialogue_candidate_revoked");
        }
    }
    /** Reopen exactly the same qualified localized language candidate for a
     * volatile Elysium turn. No saved conversation, source body, connector
     * or operation authority is imported. A previously selected native model
     * may be reopened after another authorized project replaced the resident
     * numerical checkpoint; it must never be silently substituted. */
    private JSONObject checkedSharedDialogueSelection(JSONObject pin,String project,String conversation)throws Exception{
        if(pin==null)return null;
        verifyOrdinaryDialogueModel(pin,project,conversation);
        String id=pin.getString("actualReviewedDialogueTaskId"),resultPin=pin.getString("actualReviewedDialogueResultDigest"),model=pin.getString("checkpointSha256");
        JSONObject prior=tasks.reviewedSequencePredecessor(id,resultPin,project,false),task=tasks.task(id),request=task.getJSONObject("request"),result=task.getJSONObject("result"),scope=request.optJSONObject("sequenceScope");
        JSONArray languages=prior.optJSONArray("actualIndependentlyQualifiedOriginalPrecedingContextLanguages");
        if(scope==null||!scope.optBoolean("empiricalReferenceRequired")||result.optLong("corroboratedAssistantSourceTargets",0)<=0||languages==null||languages.length()==0||
            !model.equals(prior.optString("checkpointSha256"))||!ControlCognitiveTasks.requestSha256(new JSONObject().put("roots",pin.getJSONArray("sourceDependencies"))).equals(ControlCognitiveTasks.requestSha256(new JSONObject().put("roots",prior.getJSONArray("sourceDependencies")))))
            throw new SecurityException("elysium_shared_native_dialogue_model_identity_changed");
        return prior;
    }
    private boolean reopenExactSharedDialogue(JSONObject selection,String project,String conversation,long memory)throws Exception{
        if(selection==null)return false;
        JSONObject prior=checkedSharedDialogueSelection(selection,project,conversation);String pin=prior.getString("checkpointSha256"),id=prior.getString("taskId"),resultPin=prior.getString("resultDigest");
        JSONObject state=cognitiveQuantum(new JSONObject().put("operation",ControlSequenceWork.PREFIX+"dialogue_candidate_status").put("checkpointSha256",pin));
        if(state.optBoolean("actualReadOnlyNativeDialogueInferenceAvailable"))return true;
        JSONObject exact=tasks.reviewedSequencePredecessor(id,resultPin,project,true);if(!pin.equals(exact.optString("checkpointSha256")))throw new SecurityException("elysium_shared_dialogue_checkpoint_changed");
        JSONObject request=tasks.task(id).getJSONObject("request");ControlSequenceWork.verifySources(app,cognition,request);String packed=exact.getString("checkpointPacked");
        long minimum=Math.addExact(Math.multiplyExact((long)packed.length(),2L),1L);
        if(packed.length()>memory/2)throw new ControlNativeCognition.DialogueResourcePause(pin,minimum);
        JSONObject loaded;
        try{loaded=cognitiveQuantum(new JSONObject().put("operation",ControlSequenceWork.PREFIX+"register_dialogue_candidate").put("checkpointSha256",pin).put("checkpointPacked",packed)
            .put("readOnlyNativeDialogueCandidate",true).put("productionActivationAuthorized",false).put("externalEffectsAuthorized",false).put("grant",new JSONObject().put("memoryBytes",memory).put("work",Long.MAX_VALUE/16)));}
        catch(IllegalStateException refused){String detail=refused.getMessage();if(detail!=null&&detail.startsWith("E_RESOURCE"))throw new ControlNativeCognition.DialogueResourcePause(pin,Math.max(minimum,Math.addExact(memory,1L)));throw refused;}
        checkedSharedDialogueSelection(selection,project,conversation);
        if(!pin.equals(loaded.optString("checkpointSha256"))||!loaded.optBoolean("actualReadOnlyNativeDialogueInferenceAvailable"))throw new SecurityException("exact_reviewed_native_dialogue_model_admission_changed");
        return true;
    }
    private java.util.Set<String> sharedDialogueRoots(JSONArray pins,ScreenLanguageScope scope)throws Exception{
        java.util.HashSet<String> roots=new java.util.HashSet<>();if(pins==null||pins.length()==0)return roots;
        if(scope==null||!scope.reuseAllowed().getAsBoolean())throw new SecurityException("elysium_shared_native_dialogue_scope_revoked");
        for(int i=0;i<pins.length();i++){JSONObject pin=pins.getJSONObject(i);checkedSharedDialogueSelection(pin,scope.project(),scope.conversation());JSONArray deps=pin.getJSONArray("sourceDependencies");for(int j=0;j<deps.length();j++)roots.add(deps.getString(j));}
        return roots;
    }
    private static void retainSharedDialoguePin(JSONArray pins,JSONObject pin)throws Exception{
        if(pin==null)return;for(int i=0;i<pins.length();i++){JSONObject old=pins.getJSONObject(i);if(old.optString("actualReviewedDialogueTaskId").equals(pin.optString("actualReviewedDialogueTaskId"))&&old.optString("actualReviewedDialogueResultDigest").equals(pin.optString("actualReviewedDialogueResultDigest")))return;}
        pins.put(new JSONObject().put("actualReviewedDialogueTaskId",pin.getString("actualReviewedDialogueTaskId")).put("actualReviewedDialogueResultDigest",pin.getString("actualReviewedDialogueResultDigest"))
            .put("checkpointSha256",pin.getString("checkpointSha256")).put("sourceDependencies",new JSONArray(pin.getJSONArray("sourceDependencies").toString())).put("readOnlyNativeDialogueCandidate",true).put("externalEffectsAuthorized",false).put("productionActivationAuthorized",false));
    }
    /** Shared learned competence admission is independent of the surrounding
     * ordinary, reviewed-document or Elysium interaction transport. Only the
     * exact current native proposal model is added, never application action
     * capability. A source revoked during the turn cannot be reused. */
    private JSONObject executeReviewedDialogueQuantum(JSONObject quantum,String project,String conversation,boolean allow,
            java.util.concurrent.atomic.AtomicReference<JSONObject> selected,JSONArray retainedPins)throws Exception{
        if(!"cognition.interact".equals(quantum.opt("operation")))return cognitiveQuantum(quantum);
        JSONObject checkpoint=ControlNativeCognition.authenticatedHostCheckpoint(quantum);
        boolean initial=ControlNativeCognition.initialHostInteraction(quantum);
        JSONObject admitted=quantum,learner=selected.get();
        long memory=quantum.optJSONObject("grant")==null?0:quantum.getJSONObject("grant").optLong("memoryBytes");
        JSONObject value=checkpoint==null?null:checkpoint.optJSONObject("value"),prior=value==null?null:value.optJSONObject("learnedDialogue");
        if(checkpoint!=null){
            // The sealed previous quantum, not a new preferred model or an
            // objective-id cache, is authoritative for continuation.
            if(prior==null||!prior.has("actualReviewedDialogueTaskId")){learner=null;selected.set(null);}
            else{
                if(learner!=null&&(!prior.getString("checkpointSha256").equals(learner.opt("checkpointSha256"))||
                    !prior.getString("actualReviewedDialogueTaskId").equals(learner.opt("actualReviewedDialogueTaskId"))||
                    !prior.getString("actualReviewedDialogueResultDigest").equals(learner.opt("actualReviewedDialogueResultDigest"))))throw new SecurityException("exact_reviewed_native_dialogue_continuation_changed");
                learner=prior;selected.set(prior);
            }
        }else if(initial){
            admitted=new JSONObject(quantum.toString());admitted.remove("nativeConversationModel");
            if(allow&&learner==null)try{learner=currentOrdinaryDialogueModel(project,conversation);}catch(Exception unavailable){learner=null;}
        }
        if(learner!=null&&!allow)throw new InterruptedException("shared_native_dialogue_scope_revoked");
        if(learner==null)return cognitiveQuantum(admitted);
        // Waiting for another actual numerical quantum must still respect
        // the original owner/source cancellation before touching the model.
        for(;;){if(dialogueModelQuantum.tryLock(100,java.util.concurrent.TimeUnit.MILLISECONDS))break;
            ControlCognitiveTasks.Execution running=currentExecution.get();if(running!=null)running.checkCancelled();
            java.util.function.BooleanSupplier stopped=conversationalCancellation.get();if(stopped!=null&&stopped.getAsBoolean())throw new InterruptedException("conversation_cancelled");}
        try{
            ControlCognitiveTasks.Execution running=currentExecution.get();if(running!=null)running.checkCancelled();
            java.util.function.BooleanSupplier stopped=conversationalCancellation.get();if(stopped!=null&&stopped.getAsBoolean())throw new InterruptedException("conversation_cancelled");
            try{reopenExactSharedDialogue(learner,project,conversation,memory);}
            catch(InterruptedException stoppedTurn){throw stoppedTurn;}
            catch(Exception unavailable){if(!initial||selected.get()!=null)throw unavailable;
                // Only an as-yet-unadmitted optional proposal can be omitted.
                // A resumed exact candidate never becomes another model.
                return cognitiveQuantum(admitted);}
            if(initial)admitted.put("nativeConversationModel",learner);
            selected.set(learner);if(retainedPins!=null)retainSharedDialoguePin(retainedPins,learner);
            JSONObject result=cognitiveQuantum(admitted);
            checkedSharedDialogueSelection(learner,project,conversation);
            return result;
        }finally{dialogueModelQuantum.unlock();}
    }
    private long sharedDialogueReservation(long base,String project,String conversation){
        try{JSONObject selected=tasks.reviewedDialogueCandidate(project,conversation,false);if(selected==null)return base;
            long encoded=selected.optLong("actualNativePackedCheckpointCharacterExtent",0);if(encoded<=0)return base;
            // The grant is one quarter of host reservation. Account exact
            // packed and decoded model transport, validated header and the
            // resident inference state. This is a physical planning estimate,
            // not a parameter-count ceiling or an activation decision.
            return Math.max(base,Math.addExact(32L<<20,Math.multiplyExact(encoded,16L)));
        }catch(Exception unavailable){return base;}
    }
    private static void retainSharedDialogueContext(JSONObject next,JSONArray pins)throws Exception{
        if(next==null||pins.length()==0)return;JSONArray deps=next.optJSONArray("sourceDependencies"),livePins=new JSONArray();java.util.HashSet<String> required=new java.util.HashSet<>();
        for(int i=0;deps!=null&&i<deps.length();i++)required.add(deps.getString(i));
        for(int i=0;i<pins.length();i++){JSONObject learned=pins.getJSONObject(i);JSONArray modelDeps=learned.getJSONArray("sourceDependencies");boolean retained=false;
            for(int j=0;j<modelDeps.length();j++)retained|=required.contains(modelDeps.getString(j));if(retained)livePins.put(learned);}
        if(livePins.length()>0)next.put("screenLearnedDialoguePins",livePins);else next.remove("screenLearnedDialoguePins");
    }
    private JSONObject conversationQuantum(JSONObject owner,JSONObject request,java.util.List<AssistantActionRecord> live)throws Exception{
        JSONObject admitted=request;
        JSONObject retainedProjectCatalog=null;
        String project=owner.optString("project","General"),conversation=owner.optString("conversation_id","");
        if(ControlNativeCognition.initialHostInteraction(request)){
            admitted=new JSONObject(request.toString());admitted.remove("integrationCatalog");admitted.remove("projectIntentContinuity");
            if(live==null)admitted.put("projectIntentContinuity",tasks.projectIntentContinuity(owner.optString("project","General"),owner.getString("conversation_id"),request.getString("text")));
            String currentObjective=request.getString("text"),lookupObjective=currentObjective;
            JSONObject retainedDiscourse=request.optJSONObject("discourse"),acquisition=retainedDiscourse==null?null:retainedDiscourse.optJSONObject("projectSourceAcquisition");
            JSONObject acquisitionBody=acquisition==null?null:acquisition.optJSONObject("body");
            String cue=currentObjective.trim().toLowerCase(java.util.Locale.ROOT).replaceAll("[.!?]$","");
            if(acquisitionBody!=null&&java.util.Set.of("continue","continue with the evidence","answer now","continue the original objective","answer the original question","use the new evidence").contains(cue))
                lookupObjective=acquisitionBody.optString("originalObjective",currentObjective);
            if(retainedDiscourse!=null&&java.util.Set.of("continue the objective","continue with the new sources","continue with the evidence","reassess the objective","complete the original objective","continue the project goal").contains(cue)){
                JSONObject prior=retainedDiscourse.optJSONObject("pendingAutonomousSourceGoal"),goalBody=prior==null?null:prior.optJSONObject("body");
                if(goalBody!=null)lookupObjective=goalBody.optString("originalObjective",lookupObjective);
            }
            if(retainedDiscourse!=null&&lookupObjective.equals(currentObjective)&&cue.startsWith("use ")){
                JSONObject pending=retainedDiscourse.optJSONObject("projectSourceMethodPending"),body=pending==null?null:pending.optJSONObject("body");
                JSONArray choices=body==null?null:body.optJSONArray("candidateBindings");if(choices!=null)for(int i=0;i<choices.length();i++){
                    String field=choices.getJSONObject(i).optString("field").toLowerCase(java.util.Locale.ROOT);
                    if(!field.isBlank()&&cue.contains(field)){lookupObjective=body.optString("originalObjective",currentObjective);break;}
                }
            }
            JSONObject catalog=ControlIntegrationServices.contextCatalog(app,owner.optString("text",currentObjective),this::execute);
            if(catalog==null&&!lookupObjective.equals(currentObjective))catalog=ControlIntegrationServices.contextCatalog(app,"integration "+lookupObjective,this::execute);
            if(catalog!=null)admitted.put("integrationCatalog",catalog);
            JSONObject physical=request.optJSONObject("grant");long grantMemory=physical==null?(8L<<20):physical.optLong("memoryBytes",8L<<20);
            // Only the shared host-selected learned model admission below
            // may add a new numerical candidate to this first quantum.
            admitted.remove("nativeConversationModel");

            JSONObject projectCatalog=ControlProjectCompetence.catalog(tasks,cognition,project,lookupObjective,8,Math.min(2L<<20,grantMemory/8),this::cognitiveQuantum);
            if(projectCatalog.getJSONObject("capsules").length()>0||projectCatalog.getJSONObject("methods").length()>0){
                retainedProjectCatalog=projectCatalog;admitted.put("projectCompetenceCatalog",projectCatalog);
                // A previously learned source-work method can need a new
                // actual service even when the owner didn't say "connector".
                // Discover currently approved descriptions only; the native
                // plan still requires exact source / operation review.
                JSONObject methods=projectCatalog.getJSONObject("methods");boolean sourceMethod=false;
                for(var it=methods.keys();it.hasNext();){JSONObject m=methods.getJSONObject(it.next());
                    if("asterion.control.source-work-skill/1".equals(m.getJSONObject("body").optString("schema"))){sourceMethod=true;break;}}
                String objective=lookupObjective.toLowerCase(java.util.Locale.ROOT);
                boolean relational=objective.matches("(?s).*\\b(average|mean|sum|count|number|maximum|minimum|percentage|ratio|compare|highest|lowest)\\b.*");
                if(sourceMethod&&relational&&(catalog==null||catalog.optJSONArray("descriptors")==null||catalog.getJSONArray("descriptors").length()==0)){
                    JSONObject discovered=ControlIntegrationServices.contextCatalog(app,"integration "+lookupObjective,this::execute);
                    if(discovered!=null)admitted.put("integrationCatalog",discovered);
                }
            }
        }else if("cognition.interact".equals(request.opt("operation"))){
            JSONObject checkpoint=ControlNativeCognition.authenticatedHostCheckpoint(request),value=checkpoint==null?null:checkpoint.optJSONObject("value");
            retainedProjectCatalog=value==null?null:value.optJSONObject("projectCompetenceCatalog");
            if(retainedProjectCatalog!=null)ControlProjectCompetence.validateCatalog(tasks,cognition,project,retainedProjectCatalog,this::cognitiveQuantum);
        }
        JSONObject result=executeReviewedDialogueQuantum(admitted,project,conversation,true,new java.util.concurrent.atomic.AtomicReference<>(),null);
        if(retainedProjectCatalog!=null)ControlProjectCompetence.validateCatalog(tasks,cognition,project,retainedProjectCatalog,this::cognitiveQuantum);
        if(!"cognition.interact".equals(request.opt("operation")))return result;
        ControlObjectiveOutcome.HostFrame hostFrame=ControlObjectiveOutcome.beforeHostResolution(result);
        JSONObject resolved=ControlNativeActions.finish(app,cognition,owner,result,this::execute,live);
        if(hostFrame!=null)resolved=reassessAdmittedOriginalRead(owner,admitted,resolved);
        return ControlObjectiveOutcome.afterHostResolution(hostFrame,resolved,hostFrame!=null&&ControlCognitivePresentation.verifiedHostPresentation(resolved));
    }
    /** A selected, authenticated read may close a missing source role of an
     * earlier active goal. Reassess the exact original wording with the same
     * native interpreter and the actually admitted facts, inside the current
     * computation grant. This is not a new owner utterance or a second
     * provider action. Keep the prior goal when the native result is partial.
     */
    private JSONObject reassessAdmittedOriginalRead(JSONObject owner,JSONObject admitted,JSONObject result)throws Exception{
        JSONObject plan=result.optJSONObject("plan"),answers=result.optJSONObject("answers"),context=result.optJSONObject("context");
        if(plan==null||answers==null||context==null||!"integration-read".equals(plan.opt("kind"))||!"integration-observation".equals(answers.opt("status"))||
            !java.util.Set.of("public-source-read","local-read").contains(plan.optString("access"))||
            !"observed".equals(answers.optJSONObject("nativeObservationAdmission")==null?"":answers.getJSONObject("nativeObservationAdmission").optString("state")))return result;
        JSONObject discourse=context.optJSONObject("discourse"),receipt=answers.optJSONObject("observed");if(discourse==null||receipt==null)return result;
        JSONObject acquisition=discourse.optJSONObject("projectSourceAcquisition"),body=acquisition==null?null:acquisition.optJSONObject("body"),observation=discourse.optJSONObject("lastIntegrationObservation");
        if(body==null||observation==null||!Boolean.TRUE.equals(receipt.opt("observedOnly"))||!Boolean.FALSE.equals(receipt.opt("externalEffectsAuthorized"))||
            !plan.optString("originalSource").equals(body.optString("originalSource"))||!plan.optString("originalObjective").equals(body.optString("originalObjective"))||
            !plan.optString("originalSource").equals(observation.optString("originalSource"))||!plan.optString("originalObjective").equals(observation.optString("sourceObjective"))||
            !ControlCognitiveTasks.requestSha256(receipt).equals(ControlCognitiveTasks.requestSha256(observation.getJSONObject("receipt"))))return result;
        boolean offered=false;JSONArray reads=body.optJSONArray("offeredReads");if(reads!=null)for(int n=0;n<reads.length();n++){JSONObject item=reads.optJSONObject(n);if(item!=null&&receipt.optString("capability").equals(item.optString("capability"))&&receipt.optString("revision").equals(item.optString("revision")))offered=true;}
        String original=plan.optString("originalObjective"),source=plan.optString("originalSource"),readRoot=observation.optString("sourceRoot");
        if(!offered||original.isBlank()||!source.matches("utterance:[0-9a-f]{64}")||!readRoot.matches("acquired:[0-9a-f]{64}"))return result;
        String project=owner.optString("project","General"),conversation=owner.getString("conversation_id");
        JSONObject pinned=cognition.sourceMetadataFor(java.util.List.of(source,readRoot)),prior=pinned.optJSONObject(source),observed=pinned.optJSONObject(readRoot);
        if(prior==null||observed==null||!project.equals(prior.optString("project"))||!project.equals(observed.optString("project"))||!conversation.equals(prior.optString("conversation_id"))||!conversation.equals(observed.optString("conversation_id"))||
            !NexusLibraryProtocol.hash(original.getBytes(java.nio.charset.StandardCharsets.UTF_8)).equals(prior.optString("sha256"))||!receipt.optString("payloadSha256").equals(observed.optString("sha256")))return result;
        JSONObject grant=admitted.optJSONObject("grant"),progress=result.optJSONObject("progress");
        long remaining=grant==null||progress==null?0:Math.max(0,grant.optLong("work")-progress.optLong("workThisGrant"));
        JSONObject model=admitted.optJSONObject("model"),seal=result.optJSONObject("checkpoint"),sealed=seal==null?null:seal.optJSONObject("value");
        if(model==null&&sealed!=null)model=sealed.optJSONObject("model");
        if(remaining==0||model==null||context.optJSONObject("knowledge")==null||context.optJSONObject("selfModel")==null){
            answers.put("actualOriginalObjectiveReassessment",new JSONObject().put("state","deferred").put("reason","original-model-or-current-computational-grant-unavailable").put("originalSource",source).put("originalReadReceiptSha256",receipt.optString("payloadSha256")).put("additionalToolInvocation",false));return result;
        }
        // Keep the historical original source identity; the exact child
        // objective ID includes the new receipt, never the confirmation
        // wording. No host action resolution is called for this local child.
        String identity="source-reassessment-"+NexusLibraryProtocol.hash((source+"\n"+receipt.getString("payloadSha256")).getBytes(java.nio.charset.StandardCharsets.UTF_8));
        JSONObject childGrant=new JSONObject(grant.toString()).put("work",remaining);
        JSONObject request=new JSONObject().put("operation","cognition.interact").put("requestId",admitted.optString("requestId",identity)).put("objectiveId",identity).put("text",original).put("sourceId",source)
            .put("language",admitted.optString("language","auto")).put("objectiveAnalysisAuthorized",true).put("model",model)
            .put("knowledge",context.getJSONObject("knowledge")).put("selfModel",context.getJSONObject("selfModel")).put("discourse",discourse).put("grant",childGrant);
        if(context.optJSONObject("nativeLearning")!=null)request.put("nativeLearning",context.getJSONObject("nativeLearning"));
        for(String key:new String[]{"reviewedSources","integrationCatalog","objectiveCatalog","projectCompetenceCatalog","memory_bytes"})if(admitted.has(key))request.put(key,admitted.get(key));
        java.util.function.BooleanSupplier cancelled=conversationalCancellation.get();if(cancelled!=null&&cancelled.getAsBoolean())throw new InterruptedException("original_source_reassessment_cancelled");
        JSONObject child;try{child=cognitiveQuantum(request);}catch(InterruptedException stopped){throw stopped;}catch(Exception unavailable){
            answers.put("actualOriginalObjectiveReassessment",new JSONObject().put("state","unresolved").put("reason","native_local_reassessment_unavailable").put("originalSource",source).put("originalReadReceiptSha256",receipt.optString("payloadSha256")).put("additionalToolInvocation",false));return result;
        }
        if(cancelled!=null&&cancelled.getAsBoolean())throw new InterruptedException("original_source_reassessment_cancelled");
        if(!ControlCognitiveTasks.requestSha256(pinned).equals(ControlCognitiveTasks.requestSha256(cognition.sourceMetadataFor(java.util.List.of(source,readRoot)))))return result;
        ControlObjectiveOutcome.View proof=ControlObjectiveOutcome.inspectOwner(child,new JSONObject().put("text",original).put("objectiveId",identity),source);
        JSONObject childGrounding=child.optJSONObject("grounding");if(!proof.present()||!proof.valid()||proof.verifiedExternalEffect()||!"none".equals(proof.effect())||childGrounding==null||!Boolean.FALSE.equals(childGrounding.opt("worldEffectsExecuted")))return result;
        JSONObject compact=new JSONObject();for(String key:new String[]{"schema","state","phase","objectiveId","objectiveComplete","blocked","answer","objectiveOutcome","grounding"})if(child.has(key))compact.put(key,child.get(key));
        JSONObject record=new JSONObject().put("schema","asterion.control.original-goal-read-reassessment/1").put("state",child.optString("state")).put("originalSource",source).put("originalReadReceiptSha256",receipt.optString("payloadSha256"))
            .put("originalReadSourceRoot",readRoot).put("originalObjectiveSha256",prior.optString("sha256")).put("actualNativeOriginalObjectiveResult",compact)
            .put("actualNativeResultSha256",ControlCognitiveTasks.requestSha256(compact)).put("additionalToolInvocation",false).put("externalEffectsAuthorized",false);
        answers.put("actualOriginalObjectiveReassessment",record);
        // Current owner's selection has its own objective receipt. An
        // earlier goal's local answer is displayed as an independently
        // attributed continuation, not a second authorization or claim
        // of completing the selection's every unrelated obligation.
        String text=ControlIntegrationServices.verifiedOriginalReassessmentText(result);
        if(!text.isBlank()){
            result.put("answer",result.optString("answer","")+"\n\n"+text);
            if(proof.objectiveComplete()){
                JSONObject childContext=child.optJSONObject("context"),childDiscourse=childContext==null?null:childContext.optJSONObject("discourse");
                if(childDiscourse!=null&&!childDiscourse.has("projectSourceAcquisition")){discourse.remove("projectSourceAcquisition");discourse.remove("projectSourceAcquisitionObservations");}
                discourse.put("actualLastOriginalReadReassessment",record);
            }
        }
        return result;
    }
    /** Same local language model as the current authorized conversation. A
     * nonfinal acoustic observation is never a canonical turn or Work task. */
    JSONObject liveVoicePrefixUnderstanding(NativeVoiceRuntime.ProvisionalHypothesis hypothesis,String invocation,
            String project,String conversation,JSONObject liveContext,boolean useSavedContext,
            AssistantProjectSelection.WorkRef explicitModel,java.util.function.BooleanSupplier cancelled)throws Exception{
        if(hypothesis.nativeSource()==null||cancelled.getAsBoolean())return null;
        JSONObject canonicalContext=useSavedContext?nativeCognition.reviewedContext(project,conversation):null;
        JSONObject context=liveContext!=null?liveContext:canonicalContext;
        JSONObject modelContext=canonicalContext!=null?canonicalContext:context;
        ControlLanguageTrial.ReviewedModel selected=null;
        if(explicitModel!=null)selected=ControlLanguageTrial.reviewedModel(tasks,cognition,project,conversation,
            explicitModel.taskId(),explicitModel.resultDigest(),explicitModel.modelRevision());
        else if(modelContext!=null&&modelContext.has("reviewedNativeModelTaskId"))selected=ControlLanguageTrial.reviewedModel(tasks,cognition,project,conversation,
            modelContext.getString("reviewedNativeModelTaskId"),modelContext.getString("reviewedNativeModelResultDigest"),modelContext.getString("modelRevision"));
        JSONObject model=selected==null?(modelContext==null?null:modelContext.optJSONObject("model")):selected.model();
        if(model==null&&context!=null&&context.has("reviewedCanonicalRecord")){
            nativeCognition.validateReviewedContextPin(context,project,conversation);
            JSONObject canonical=nativeCognition.reviewedContext(project,conversation);
            if(canonical!=null&&context.optString("modelRevision").equals(canonical.opt("modelRevision")))model=canonical.optJSONObject("model");
        }
        if(cancelled.getAsBoolean()||(selected!=null&&!selected.current()))return null;
        if(context!=null&&model==null&&context.has("modelRevision"))return null;
        JSONObject original=new JSONObject(hypothesis.receipt());
        JSONObject request=new JSONObject().put("operation","cognition.voice.live_prefix_understanding")
            .put("requestId",invocation).put("handle",hypothesis.nativeSource().handle()).put("epoch",hypothesis.nativeSource().epoch())
            .put("conditionalPrefixObservation",original);
        // Elysium's accepted final dialogue uses the ordinary auto-language
        // parser. Its independent conditional grammar observation can use
        // exactly that input, while the actual acoustic locale remains a
        // separate witness for contextual interpretation.
        if(conversation!=null&&conversation.startsWith("elysium-screen:"))request.put("actualOrdinaryNativeGrammarUsesAutoLanguage",true);
        if(model!=null)request.put("model",model);
        if(context!=null&&context.optJSONObject("knowledge")!=null&&context.optJSONObject("discourse")!=null&&context.optJSONArray("sourceDependencies")!=null){
            // Exactly the reviewed or current ephemeral conversation context;
            // no new owner statement and no permission to retain a preview.
            request.put("actualLiveContext",new JSONObject().put("knowledge",context.getJSONObject("knowledge"))
                .put("discourse",context.getJSONObject("discourse")).put("sourceDependencies",context.getJSONArray("sourceDependencies"))
                .put("actualProjectIdentity",conversation!=null&&!conversation.startsWith("elysium-screen:")&&!conversation.isBlank()&&liveContext==null&&useSavedContext?project:JSONObject.NULL));
        }
        long reservation=resourceReservation(request);if(reservation<=0)return null;
        // A foreground preview does not take a durable computation grant or
        // compete with final completion; it may report unresolved honestly.
        request.put("memory_bytes",reservation).put("grant",new JSONObject().put("memoryBytes",reservation/4).put("work",20000));
        conversationalCancellation.set(cancelled);
        try{
            JSONObject observed=cognitiveQuantum(request);
            if(cancelled.getAsBoolean()||selected!=null&&!selected.current())return null;
            if(useSavedContext)nativeCognition.validateReviewedContextPin(canonicalContext,project,conversation);
            if(!"asterion.control.native-live-acoustic-meaning/1".equals(observed.optString("schema"))||
                observed.optLong("actualNativeSessionEpoch",-1)!=hypothesis.nativeSource().epoch()||
                observed.optLong("actualOriginalAcceptedPcmSourceFrames",-1)!=hypothesis.acceptedSourceFrames()||
                !original.getString("actualOriginalAcceptedPcmPrefixSha256").equals(observed.optString("actualOriginalAcceptedPcmPrefixSha256"))||
                !original.getString("actualAcceptedModelArtifactSha256").equals(observed.optString("actualAcceptedModelArtifactSha256"))||
                !original.getString("actualSpeechAcceptanceId").equals(observed.optString("actualSpeechAcceptanceId"))||
                observed.optBoolean("finalSegment",true)||observed.optBoolean("recognitionAcquired",true)||
                observed.optBoolean("canonicalWrite",true)||observed.optBoolean("externalEffectsAuthorized",true))return null;
            if(model!=null&&!model.getString("revision").equals(observed.optString("actualNativeLanguageModelRevision")))return null;
            return observed;
        }finally{conversationalCancellation.remove();}
    }
    /** Native structural source-demand proposal only; the foreground lease
     * remains the sole admission authority for any already published frame. */
    JSONObject liveObservationDemand(String exact,String acousticHint,JSONObject prior,java.util.function.BooleanSupplier cancelled)throws Exception{
        return liveObservationDemand(exact,acousticHint,prior,null,null,null,null,cancelled);
    }
    JSONObject liveObservationDemand(String exact,String acousticHint,JSONObject prior,String invocation,String originalSource,String sourcePacketLease,JSONObject existingVoiceWindow,java.util.function.BooleanSupplier cancelled)throws Exception{
        if(exact==null||exact.isBlank()||cancelled.getAsBoolean())return null;
        JSONObject request=new JSONObject().put("operation","cognition.elysium.live_observation_demand").put("requestId","elysium-live-demand:"+java.util.UUID.randomUUID()).put("text",exact);
        if(acousticHint!=null)request.put("actualAcousticSourceLanguageHint",acousticHint);if(prior!=null)request.put("actualPriorNativeVisualContext",prior);
        if(invocation!=null&&originalSource!=null&&sourcePacketLease!=null){request.put("actualOriginalDialogueInvocation",invocation).put("actualOriginalDialogueSource",originalSource).put("sourcePacketLease",sourcePacketLease);
            if(existingVoiceWindow!=null)request.put("actualExistingAcceptedForegroundVoiceWindow",existingVoiceWindow);}
        long reservation=resourceReservation(request);if(reservation<=0)return null;
        updateDeviceHealth();long available=health.optLong("available_memory_bytes",Runtime.getRuntime().maxMemory());reservation=Math.max(reservation,Math.min(768L<<20,Math.max(0,available/4)));
        request.put("memory_bytes",reservation).put("grant",new JSONObject().put("memoryBytes",reservation/4).put("work",20000));conversationalCancellation.set(cancelled);
        try{JSONObject result=cognitiveQuantum(request);if(cancelled.getAsBoolean()||!"asterion.control.native-live-observation-demand/1".equals(result.optString("schema"))||!NexusLibraryProtocol.hash(exact.getBytes(StandardCharsets.UTF_8)).equals(result.optString("actualOriginalObjectiveSha256"))||!Boolean.FALSE.equals(result.opt("newCaptureOrExternalExecutionAuthorized")))return null;return result;}
        finally{conversationalCancellation.remove();}
    }
    private JSONObject cognitiveQuantum(JSONObject request)throws Exception{
        updateDeviceHealth();return nativeCall(request,true);
    }
    /** An optional second relevance pass uses the actual acquired language
     * model's exact replayed interpretation, not handcrafted synonyms.
     * It never submits a conversation, provider invocation, learned change
     * or Work task. A bounded interactive parse that cannot settle is simply
     * not usable as a semantic search hint. */
    private JSONObject retrievalContext(String project,String conversation,JSONObject liveContext,boolean useSavedContext)throws Exception{
        // Source retrieval must see the same conversation mode as the actual
        // reply. A volatile history-disabled turn cannot inherit an older
        // canonical context simply because it has the same conversation ID.
        return useSavedContext?nativeCognition.reviewedContext(project,conversation):liveContext;
    }
    String projectRetrievalQuery(String project,String conversation,String text,String language,
                                 java.util.function.BooleanSupplier cancelled)throws Exception{
        return projectRetrievalQuery(project,conversation,text,language,null,true,cancelled);
    }
    String projectRetrievalQuery(String project,String conversation,String text,String language,
                                 JSONObject liveContext,boolean useSavedContext,java.util.function.BooleanSupplier cancelled)throws Exception{
        JSONObject context=retrievalContext(project,conversation,liveContext,useSavedContext);
        RetrievalInterpretation parsed=projectRetrievalInterpretation(project,conversation,text,language,context,cancelled);
        if(parsed.nonQuery())return "";
        // A lexical miss may be a contextual reference rather than a new
        // literal subject. Ask the same native discourse reasoner against
        // its exact current canonical context, without committing a turn.
        String contextual=contextualLocalRetrievalQuery(project,conversation,text,language,context,false,cancelled);
        return contextual.isBlank()?parsed.hint():contextual;
    }
    String contextualLocalRetrievalQuery(String project,String conversation,String text,String language,
                                         java.util.function.BooleanSupplier cancelled)throws Exception{
        return contextualLocalRetrievalQuery(project,conversation,text,language,null,true,cancelled);
    }
    String contextualLocalRetrievalQuery(String project,String conversation,String text,String language,
                                         JSONObject liveContext,boolean useSavedContext,java.util.function.BooleanSupplier cancelled)throws Exception{
        if(cancelled.getAsBoolean())throw new InterruptedException("project_retrieval_cancelled");
        JSONObject context=retrievalContext(project,conversation,liveContext,useSavedContext);
        JSONObject discourse=context==null?null:context.optJSONObject("discourse");
        if(discourse==null||discourse.optJSONArray("focus")==null||discourse.getJSONArray("focus").length()==0)return "";
        String probe="context-retrieval:"+UUID.randomUUID();
        JSONObject original=new JSONObject().put("operation",ControlNativeCognition.OPERATION).put("project",project)
            .put("conversation_id",conversation).put("objectiveId",probe).put("requestId",probe)
            .put("text",text).put("language",language);
        // This read-only computation uses the current resource admission but
        // does not submit a Work record, call host actions, publish context,
        // or renew a stalled optional retrieval probe.
        long reservation=resourceReservation(new JSONObject(original.toString()).put("context",context));
        if(reservation<=0)return "";
        original.put("memory_bytes",reservation);
        conversationalCancellation.set(cancelled);
        try{
            JSONObject result=ControlNativeCognition.runTransient(original,context,quantum->{
                nativeCognition.validateReviewedContextPin(context,project,conversation);
                JSONObject observed=cognitiveQuantum(quantum);
                nativeCognition.validateReviewedContextPin(context,project,conversation);
                JSONObject meaning=observed.optJSONObject("meaning");
                if("suspended".equals(observed.opt("state"))&&meaning!=null&&!meaning.optString("act").isEmpty()&&
                    !java.util.Set.of("query","count-query","alternative-query","counterfactual-query","causal-query").contains(meaning.optString("act")))
                    throw new IllegalStateException("optional_context_probe_nonquery");
                return observed;
            },cancelled);
            if(cancelled.getAsBoolean())throw new InterruptedException("project_retrieval_cancelled");
            JSONObject grounding=result.optJSONObject("grounding");
            if(grounding==null||!Boolean.FALSE.equals(grounding.opt("worldEffectsExecuted")))return "";
            // This host route never invokes action resolution or a provider.
            String gap=ControlCognitivePresentation.nativeLocalEvidenceGapQuery(result.put("externalEffectsAuthorized",false));
            return gap==null?"":gap;
        }catch(InterruptedException stopped){throw stopped;}
        catch(Exception unavailable){return "";}
        finally{conversationalCancellation.remove();}
    }
    /** Optional automatic context may join explicitly selected evidence only
     * when the actual acquired parse verifies a read-only query. Unknown intent
     * must not unexpectedly alter an explicit specialist/engineering request. */
    String verifiedMixedRetrievalQuery(String project,String conversation,String text,String language,
                                       java.util.function.BooleanSupplier cancelled)throws Exception{
        return verifiedMixedRetrievalQuery(project,conversation,text,language,null,true,cancelled);
    }
    String verifiedMixedRetrievalQuery(String project,String conversation,String text,String language,
                                       JSONObject liveContext,boolean useSavedContext,java.util.function.BooleanSupplier cancelled)throws Exception{
        RetrievalInterpretation interpretation=projectRetrievalInterpretation(project,conversation,text,language,retrievalContext(project,conversation,liveContext,useSavedContext),cancelled);
        return interpretation.verifiedQuery()?interpretation.hint():null;
    }
    private record RetrievalInterpretation(String hint,boolean nonQuery,boolean verifiedQuery,JSONObject typedRoles){RetrievalInterpretation(String hint,boolean nonQuery,boolean verifiedQuery){this(hint,nonQuery,verifiedQuery,null);}}
    private RetrievalInterpretation projectRetrievalInterpretation(String project,String conversation,String text,String language,
                                                                   JSONObject context,java.util.function.BooleanSupplier cancelled)throws Exception{
        if(cancelled.getAsBoolean())throw new InterruptedException("project_retrieval_cancelled");
        conversationalCancellation.set(cancelled);
        try{
            JSONObject model=context==null?null:context.optJSONObject("model");
            if(model==null)model=cognitiveQuantum(new JSONObject().put("operation","cognition.language.bootstrap")).getJSONObject("model");
            if(context!=null&&!model.getString("revision").equals(context.opt("modelRevision")))return new RetrievalInterpretation("",false,false);
            JSONObject request=new JSONObject().put("operation","cognition.language.parse").put("model",model)
                .put("text",text).put("requestId","project-retrieval:"+UUID.randomUUID()).put("actualValueFreeRetrievalProjectionRequested",true);
            if(!"auto".equals(language)&&!language.isBlank())request.put("language",language);
            if("en".equals(language)||"auto".equals(language)||language.isBlank())request.put("editorialReplay",true);
            long reservation=resourceReservation(request);if(reservation<=0)return new RetrievalInterpretation("",false,false);
            request.put("memory_bytes",reservation).put("grant",new JSONObject().put("work",20000).put("memoryBytes",reservation/4));
            JSONObject parsed=cognitiveQuantum(request);
            if(cancelled.getAsBoolean())throw new InterruptedException("project_retrieval_cancelled");
            nativeCognition.validateReviewedContextPin(context,project,conversation);
            JSONObject meaning=ControlCognitivePresentation.verifiedRetrievalMeaning(parsed,model.getString("revision"));
            boolean knownNonQuery=meaning!=null&&!java.util.Set.of("query","count-query","alternative-query",
                "counterfactual-query","causal-query").contains(meaning.optString("act"));
            JSONObject roles=parsed.optJSONObject("actualValueFreeRetrievalProjection");
            if(meaning==null||roles==null||!"asterion.control.exact-original-value-free-retrieval-roles/1".equals(roles.opt("schema"))||!sha256(text).equals(roles.opt("actualOriginalObjectiveSha256"))||!model.getString("revision").equals(roles.opt("actualNativeModelRevision"))||!Boolean.TRUE.equals(roles.opt("actualVerifiedNativeCurrentSourceInterpretation"))||!Boolean.FALSE.equals(roles.opt("historicalValuesRetained"))||!Boolean.FALSE.equals(roles.opt("externalEffectsAuthorized")))roles=null;
            return new RetrievalInterpretation(ControlCognitivePresentation.semanticRetrievalQuery(parsed,model.getString("revision")),knownNonQuery,meaning!=null&&!knownNonQuery,roles);
        }finally{conversationalCancellation.remove();}
    }
    JSONObject converseTransient(JSONObject original,JSONObject context,java.util.function.BooleanSupplier cancelled)throws Exception{
        return converseTransient(original,context,cancelled,java.util.Collections.emptyList());
    }
    JSONObject converseTransient(JSONObject original,JSONObject context,java.util.function.BooleanSupplier cancelled,java.util.List<AssistantActionRecord> live)throws Exception{
        JSONObject sanitized=new JSONObject(original.toString());sanitized.remove("objectiveCatalog");sanitized.remove("objectiveAnalysisAuthorized");sanitized.remove("integrationCatalog");sanitized.remove("projectIntentContinuity");
        long reservation=resourceReservation(sanitized);if(reservation>0)sanitized.put("memory_bytes",Math.max(reservation,sanitized.optLong("memory_bytes",0)));
        return transientInteraction(sanitized,context,cancelled,quantum->conversationQuantum(sanitized,quantum,live));
    }
    /** The native context retains facts, not executable transition objects.
     * Each selected transition Work must be reopened under its original
     * exact owner/project/conversation lease on following reviewed turns. */
    private record ReviewedTransitions(JSONArray sources,JSONArray pins,java.util.List<ControlWorkEvidence.Lease> leases){
        boolean current(){for(ControlWorkEvidence.Lease lease:leases)if(!lease.current())return false;return true;}
    }
    private ControlWorkEvidence.Admission reopenReviewedTransition(String project,String conversation,String task,String digest)throws Exception{
        try{return reviewedWork(project,conversation,task,digest);}
        catch(IllegalArgumentException unavailable){throw new SecurityException("reviewed_transition_source_revoked",unavailable);}
    }
    private ReviewedTransitions reviewedTransitions(String project,String conversation,JSONArray supplied,JSONObject context)throws Exception{
        JSONArray combined=new JSONArray(),pins=new JSONArray();java.util.ArrayList<ControlWorkEvidence.Lease> leases=new java.util.ArrayList<>();
        java.util.LinkedHashMap<String,JSONObject> byTask=new java.util.LinkedHashMap<>();java.util.HashSet<String> roots=new java.util.HashSet<>();
        java.util.HashMap<String,ControlWorkEvidence.Admission> opened=new java.util.HashMap<>();
        JSONArray prior=context==null?null:context.optJSONArray("reviewedTransitionPins");
        for(int i=0;prior!=null&&i<prior.length();i++){
            JSONObject pin=prior.getJSONObject(i);
            if(pin.length()!=5||!project.equals(pin.opt("project"))||!conversation.equals(pin.opt("conversation")))
                throw new SecurityException("reviewed_transition_context_scope");
            JSONArray dependencies=context.optJSONArray("sourceDependencies");boolean bound=false;
            for(int j=0;dependencies!=null&&j<dependencies.length();j++)if(pin.getString("sourceRoot").equals(dependencies.opt(j)))bound=true;
            if(!bound||byTask.putIfAbsent(pin.getString("taskId"),pin)!=null)throw new SecurityException("reviewed_transition_context_identity");
        }
        // Open the unmodified host-selected originals. A source text cannot
        // supply an operator merely by imitating a reviewed result descriptor.
        for(int i=0;supplied!=null&&i<supplied.length();i++){
            JSONObject row=supplied.getJSONObject(i);
            if("reviewed-local-work-result".equals(row.opt("kind"))){
                JSONObject descriptor=new JSONObject(row.getString("text"));String task=descriptor.getString("taskId"),digest=descriptor.getString("resultDigest");
                ControlWorkEvidence.Admission original=reopenReviewedTransition(project,conversation,task,digest);
                JSONObject exact=original.evidence();
                if(!"reviewed-local-work-result".equals(exact.opt("kind"))||
                    !ControlCognitiveTasks.requestSha256(row).equals(ControlCognitiveTasks.requestSha256(exact))||!roots.add(exact.getString("sourceRoot")))
                    throw new SecurityException("reviewed_local_work_result_changed");
                combined.put(exact);leases.add(original.lease());continue;
            }
            if(!"reviewed-transition-work".equals(row.opt("kind"))){combined.put(row);roots.add(row.getString("sourceRoot"));continue;}
            JSONObject descriptor=new JSONObject(row.getString("text"));String task=descriptor.getString("taskId"),digest=descriptor.getString("resultDigest");
            ControlWorkEvidence.Admission original=opened.get(task);
            if(original==null){original=reopenReviewedTransition(project,conversation,task,digest);opened.put(task,original);}
            if(!digest.equals(original.lease().digest()))throw new SecurityException("reviewed_transition_revision_conflict");
            JSONObject exact=original.evidence();
            if(!"reviewed-transition-work".equals(exact.opt("kind"))||!ControlCognitiveTasks.requestSha256(row).equals(ControlCognitiveTasks.requestSha256(exact)))
                throw new SecurityException("reviewed_transition_original_changed");
            JSONObject pin=new JSONObject().put("taskId",task).put("resultDigest",digest).put("project",project).put("conversation",conversation).put("sourceRoot",exact.getString("sourceRoot"));
            JSONObject old=byTask.putIfAbsent(task,pin);
            if(old!=null&&!ControlCognitiveTasks.requestSha256(pin).equals(ControlCognitiveTasks.requestSha256(old)))throw new SecurityException("reviewed_transition_revision_conflict");
        }
        for(JSONObject pin:byTask.values()){
            String task=pin.getString("taskId"),digest=pin.getString("resultDigest");
            ControlWorkEvidence.Admission original=opened.get(task);
            if(original==null)original=reopenReviewedTransition(project,conversation,task,digest);
            if(!digest.equals(original.lease().digest()))throw new SecurityException("reviewed_transition_revision_conflict");
            JSONObject exact=original.evidence();
            String root=pin.getString("sourceRoot");
            if(!"reviewed-transition-work".equals(exact.opt("kind"))||!root.equals(exact.opt("sourceRoot"))||!roots.add(root)||!original.lease().current())
                throw new SecurityException("reviewed_transition_source_revoked");
            combined.put(exact);pins.put(pin);leases.add(original.lease());
        }
        return new ReviewedTransitions(combined,pins,java.util.List.copyOf(leases));
    }
    /** Reviewed document, browser and measured-image evidence join one
     * native objective. Originals stay in their owning store; the temporary
     * combined reasoning context is not silently promoted into canonical
     * memory or routed into the external action resolver. */
    /** The same native reviewed-source computation as ordinary cognition,
     * without any retained context, provider dispatch, Work offers, project
     * learning or source acquisition. The sole original is a process-owned
     * read-only historical Windows snapshot. */
    JSONObject conversePrivateWindowsObservation(JSONObject original,JSONObject context,WindowsTransientObservation lease,
            java.util.function.BooleanSupplier cancelled)throws Exception{
        if(lease==null||!lease.current()||!ControlNativeCognition.OPERATION.equals(original.opt("operation")))throw new SecurityException("private_windows_source_revoked");
        JSONObject source=lease.source();String root=source.getString("sourceRoot");
        if(!root.startsWith("reviewed-windows-observation:")||!"typed-observation".equals(source.opt("kind"))||
            !ControlReviewedEvidence.sha(source.getString("text")).equals(source.opt("sourceSha256")))throw new SecurityException("private_windows_source_changed");
        JSONObject request=new JSONObject().put("operation",ControlNativeCognition.OPERATION).put("text",original.getString("text"))
            .put("objectiveId",original.getString("objectiveId")).put("requestId",original.getString("requestId"))
            .put("project",original.getString("project")).put("conversation_id",original.getString("conversation_id"))
            .put("language","auto").put("reviewedSources",new JSONArray().put(source));
        request.put("memory_bytes",resourceReservation(request));
        java.util.function.BooleanSupplier stop=()->cancelled.getAsBoolean()||!lease.current();
        java.util.concurrent.atomic.AtomicReference<JSONObject> learner=new java.util.concurrent.atomic.AtomicReference<>();
        JSONObject result=transientInteraction(request,context,stop,quantum->{
            if(stop.getAsBoolean())throw new InterruptedException("private_windows_source_revoked");
            JSONObject computed=executeReviewedDialogueQuantum(quantum,request.getString("project"),request.getString("conversation_id"),true,learner,null);
            if(stop.getAsBoolean())throw new InterruptedException("private_windows_source_revoked");return computed;
        });
        if(stop.getAsBoolean())throw new InterruptedException("private_windows_source_revoked");
        return result.put("retention","private-transient-windows-observation").put("externalEffectsAuthorized",false);
    }
    /** The ordinary native intelligence discusses one exact scheduler
     * observation, not an interactive channel to the executing worker. All
     * conversation state is volatile and this route never calls the action
     * resolver, integrates learning, queues Work, or contacts a provider. */
    final class WorkerDiscussion implements AutoCloseable {
        private final ControlWorkEvidence.StatusAdmission source;
        private final String project,conversation,transientConversation="elysium-worker:"+java.util.UUID.randomUUID();
        private final java.util.function.BooleanSupplier ownerScope;
        private final java.util.concurrent.atomic.AtomicBoolean closed=new java.util.concurrent.atomic.AtomicBoolean();
        private final java.util.concurrent.atomic.AtomicBoolean answering=new java.util.concurrent.atomic.AtomicBoolean();
        private volatile JSONObject context;
        private final boolean allowModel;
        private final JSONArray learnedPins=new JSONArray();
        WorkerDiscussion(ControlWorkEvidence.StatusAdmission source,String project,String conversation,java.util.function.BooleanSupplier ownerScope){
            this.source=source;this.project=project;this.conversation=conversation;this.ownerScope=ownerScope;
            allowModel=ControlAssistantPreferences.reuseHistory(app);
        }
        boolean current(){
            return !closed.get()&&ownerScope.getAsBoolean()&&(!allowModel||ControlAssistantPreferences.reuseHistory(app))&&source.lease().stateCurrent();
        }
        ControlCognitivePresentation.Reply ask(String text)throws Exception{
            if(text==null||text.isBlank()||!current()||!answering.compareAndSet(false,true))throw new SecurityException("work_manifestation_discussion_revoked");
            try{
                JSONObject evidence=source.evidence();String root=evidence.getString("sourceRoot");
                if(!root.startsWith("reviewed-work-status:")||!"typed-observation".equals(evidence.opt("kind"))||
                    !ControlReviewedEvidence.sha(evidence.getString("text")).equals(evidence.opt("sourceSha256")))throw new SecurityException("work_manifestation_source_changed");
                String turn=java.util.UUID.randomUUID().toString();
                JSONObject request=new JSONObject().put("operation",ControlNativeCognition.OPERATION).put("text",text)
                    .put("objectiveId",turn).put("requestId",turn).put("project",project).put("conversation_id",transientConversation)
                    .put("language","auto").put("reviewedSources",new JSONArray().put(evidence));
                JSONObject prior=context;
                long reservation=resourceReservation(new JSONObject(request.toString()).put("context",prior));
                if(allowModel)reservation=sharedDialogueReservation(reservation,project,conversation);
                request.put("memory_bytes",reservation);
                java.util.function.BooleanSupplier stop=()->!current();
                java.util.concurrent.atomic.AtomicReference<JSONObject> learner=new java.util.concurrent.atomic.AtomicReference<>();
                JSONObject result=transientInteraction(request,prior,stop,quantum->{
                    if(stop.getAsBoolean()||!"cognition.interact".equals(quantum.opt("operation")))throw new InterruptedException("work_manifestation_discussion_revoked");
                    if(allowModel)sharedDialogueRoots(learnedPins,new ScreenLanguageScope(project,conversation,()->!stop.getAsBoolean()));
                    JSONObject computed=executeReviewedDialogueQuantum(quantum,project,conversation,allowModel,learner,learnedPins);
                    if(stop.getAsBoolean())throw new InterruptedException("work_manifestation_discussion_revoked");return computed;
                });
                if(stop.getAsBoolean())throw new InterruptedException("work_manifestation_discussion_revoked");
                if(Boolean.TRUE.equals(result.opt("externalEffectsAuthorized")))throw new SecurityException("work_manifestation_effect_claim_unadmitted");
                result.put("retention","volatile-history-disabled");
                ControlCognitivePresentation.Reply reply=ControlCognitivePresentation.interaction(result);
                // An action proposal is not an answer from the worker and
                // must never become an actionable presentation in this path.
                if(reply.exactActionProposal()||"awaiting-action".equals(result.optString("state")))
                    return new ControlCognitivePresentation.Reply("This discussion is read-only. Use the original Work workspace to review any requested change.","unresolved");
                JSONObject next=result.optJSONObject("context");
                if(reply.communicative()){
                    if(next==null)throw new SecurityException("work_manifestation_answer_source_lost");
                    JSONArray dependencies=next.optJSONArray("sourceDependencies");boolean exact=false;
                    for(int i=0;dependencies!=null&&i<dependencies.length();i++)if(root.equals(dependencies.optString(i)))exact=true;
                    if(!exact)throw new SecurityException("work_manifestation_answer_source_lost");
                    retainSharedDialogueContext(next,learnedPins);
                    if(!stop.getAsBoolean())context=next;else context=null;
                }
                if(stop.getAsBoolean())throw new InterruptedException("work_manifestation_discussion_revoked");
                return reply;
            }finally{answering.set(false);}
        }
        public void close(){closed.set(true);context=null;}
    }
    WorkerDiscussion openWorkerDiscussion(ElysiumWorkerManifestation.Pin pin,String project,String conversation,
                                         java.util.function.BooleanSupplier ownerScope)throws Exception{
        if(ownerScope==null||!ownerScope.getAsBoolean())throw new SecurityException("work_manifestation_owner_scope_changed");
        ControlWorkEvidence.StatusAdmission status=tasks.exactManifestationStatus(pin,project,conversation);
        WorkerDiscussion discussion=new WorkerDiscussion(status,project,conversation,ownerScope);
        if(!discussion.current()){discussion.close();throw new SecurityException("work_manifestation_invocation_changed");}
        return discussion;
    }
    /** A suspended native reply is useful presentational evidence, never
     * a new committed context. Removing the alias does not touch the exact
     * predecessor or its separately reviewed proof. */
    static JSONObject retireSuspendedReviewedContext(JSONObject answer)throws Exception{
        if(!"suspended".equals(answer.opt("state")))throw new SecurityException("reviewed_suspension_required");
        answer.remove("context");
        return answer.put("retention","reviewed-evidence-turn-scoped").put("externalEffectsAuthorized",false);
    }
    JSONObject converseReviewedEvidence(JSONObject original,JSONObject context,JSONArray sources,
                                      java.util.function.BooleanSupplier current,boolean useSavedContext,
                                      java.util.function.BooleanSupplier cancelled)throws Exception{
        return converseReviewedEvidence(original,context,sources,current,useSavedContext,cancelled,null);
    }
    JSONObject converseReviewedEvidence(JSONObject original,JSONObject context,JSONArray sources,
                                      java.util.function.BooleanSupplier current,boolean useSavedContext,
                                      java.util.function.BooleanSupplier cancelled,ControlLanguageTrial.ReviewedModel reviewedModel)throws Exception{
        return converseReviewedEvidence(original,context,sources,current,useSavedContext,cancelled,reviewedModel,null);
    }
    JSONObject converseReviewedEvidence(JSONObject original,JSONObject context,JSONArray sources,
                                      java.util.function.BooleanSupplier current,boolean useSavedContext,
                                      java.util.function.BooleanSupplier cancelled,ControlLanguageTrial.ReviewedModel reviewedModel,java.util.function.Consumer<String> provisionalSourceAnswer)throws Exception{
        if(current==null||!current.getAsBoolean()||(reviewedModel!=null&&!reviewedModel.current()))throw new SecurityException("reviewed_source_revision_revoked");
        JSONObject request=new JSONObject(original.toString()).put("reviewedSources",sources);
        request.remove("objectiveCatalog");request.remove("objectiveAnalysisAuthorized");request.remove("projectIntentContinuity");
        if(context==null&&useSavedContext)
            context=nativeCognition.reviewedContext(request.optString("project","General"),request.getString("conversation_id"));
        final JSONObject pinnedContext=context;
        String project=request.optString("project","General"),conversation=request.getString("conversation_id");
        final ReviewedTransitions transitionAdmission=reviewedTransitions(project,conversation,sources,pinnedContext);
        final JSONArray reviewedBase=transitionAdmission.sources();
        request.put("reviewedSources",reviewedBase);
        // Objective hypotheses never authorize a source. The registry enters
        // only with actually reviewed repository evidence in this exact scope.
        java.util.TreeSet<String> objectiveRoots=new java.util.TreeSet<>();
        for(int i=0;i<reviewedBase.length();i++){JSONObject source=reviewedBase.getJSONObject(i);String root=source.optString("sourceRoot");
            if(root.startsWith("reviewed-repository:")&&"typed-observation".equals(source.opt("kind")))objectiveRoots.add(root);}
        if(!objectiveRoots.isEmpty()&&reviewedRepositoryChoices(project).length()>0&&current.getAsBoolean()){
            request.put("objectiveCatalog",new JSONObject().put("schema","asterion.control.objective-catalog/1").put("descriptors",ControlReviewedLocalWork.conversationDescriptors())
                .put("sourceRoots",new JSONArray(objectiveRoots)).put("externalEffectsAuthorized",false));
        }
        ReviewedGoalScope goalScope=new ReviewedGoalScope(project,conversation);
        ReviewedGoalOffer pendingGoal=new ReviewedGoalOffer(java.util.UUID.randomUUID().toString(),"",null);
        reviewedGoalOffers.put(goalScope,pendingGoal);
        ControlLanguageTrial.ReviewedModel selected=reviewedModel;
        if(selected==null&&context!=null&&context.has("reviewedNativeModelTaskId")){
            try{selected=ControlLanguageTrial.reviewedModel(tasks,cognition,project,conversation,context.getString("reviewedNativeModelTaskId"),
                context.getString("reviewedNativeModelResultDigest"),context.getString("modelRevision"));}
            catch(IllegalArgumentException unavailable){throw new SecurityException("reviewed_native_model_revoked_or_changed",unavailable);}
            if(context.optJSONObject("model")!=null&&!selected.modelDigest().equals(ControlCognitiveTasks.requestSha256(context.getJSONObject("model"))))
                throw new SecurityException("reviewed_native_model_context_changed");
        }
        final ControlLanguageTrial.ReviewedModel selectedModel=selected;
        if(selectedModel!=null&&(!project.equals(selectedModel.lease().project())||!conversation.equals(selectedModel.lease().conversation())))
            throw new SecurityException("reviewed_native_model_scope");
        final String modelTaskId=selectedModel==null?"":selectedModel.lease().id(),modelResultDigest=selectedModel==null?"":selectedModel.lease().digest(),
            modelDigest=selectedModel==null?"":selectedModel.modelDigest();
        JSONObject model=selectedModel==null?(context==null?null:context.optJSONObject("model")):selectedModel.model();
        if(model==null&&context!=null&&context.has("reviewedCanonicalRecord")){
            // A saved reviewed continuation carries the exact canonical
            // record identity, not another copy of its retained language model.
            nativeCognition.validateReviewedContextPin(context,project,conversation);
            JSONObject canonical=nativeCognition.reviewedContext(project,conversation);
            if(canonical!=null&&context.optString("modelRevision").equals(canonical.opt("modelRevision")))model=canonical.optJSONObject("model");
        }
        JSONArray priorProjectPins=context==null?null:context.optJSONArray("reviewedProjectClaimPins");
        if(model==null&&(useSavedContext||priorProjectPins!=null)){
            // Resolve the actual local bootstrap revision, rather than
            // assuming project claims were interpreted by the selected model.
            model=cognitiveQuantum(new JSONObject().put("operation","cognition.language.bootstrap")).getJSONObject("model");
        }
        final JSONObject activeModel=model;
        final String projectModelRevision=model==null?"":model.getString("revision");
        JSONArray adoptedPins=new JSONArray();
        if(useSavedContext||priorProjectPins!=null){
            if(priorProjectPins!=null&&!projectModelRevision.equals(context.opt("reviewedProjectClaimModelRevision")))
                throw new SecurityException("reviewed_project_knowledge_model_changed");
            if(priorProjectPins==null&&context!=null&&projectModelRevision.equals(context.opt("modelRevision")))
                priorProjectPins=context.optJSONArray("projectKnowledgePins");
            if(useSavedContext||priorProjectPins!=null){
                // History-off can reuse only pins from the already-live
                // context. It may not discover any newly saved project source.
                JSONObject snapshot=cognition.scopedProjectKnowledgeMetadata(project,projectModelRevision,priorProjectPins,useSavedContext);
                ControlProjectKnowledge.Admission knowledge=useSavedContext?
                    ControlProjectKnowledge.prepareReviewed(snapshot,project,projectModelRevision,ControlNativeCognition.languageSources(model),
                        priorProjectPins,modelTaskId,modelResultDigest,modelDigest):
                    ControlProjectKnowledge.priorReviewed(snapshot,project,projectModelRevision,ControlNativeCognition.languageSources(model),
                        priorProjectPins,modelTaskId,modelResultDigest,modelDigest);
                adoptedPins=knowledge.pins();
                JSONArray combined=new JSONArray();java.util.HashSet<String> roots=new java.util.HashSet<>();
                for(JSONArray lane:new JSONArray[]{reviewedBase,knowledge.evidence()})for(int i=0;lane!=null&&i<lane.length();i++){
                    JSONObject evidence=lane.getJSONObject(i);
                    if(roots.add(evidence.getString("sourceRoot")))combined.put(evidence);
                }
                request.put("reviewedSources",combined);
            }
        }
        final JSONArray projectPins=adoptedPins;
        final List<ReviewedRoleProjectionLease> currentRoleProjections=attachReviewedRolePriors(request,project,conversation,pinnedContext,current);
        long reservation=resourceReservation(request);
        if(activeModel!=null)reservation=Math.max(reservation,Math.multiplyExact((long)activeModel.toString().getBytes(StandardCharsets.UTF_8).length,64L));
        request.put("memory_bytes",reservation);
        final JSONObject projectIntent=useSavedContext?tasks.projectIntentContinuity(project,conversation,request.optString("text","")):null;
        final java.util.concurrent.atomic.AtomicReference<JSONObject> reviewedLearnedDialogue=new java.util.concurrent.atomic.AtomicReference<>();
        ControlNativeCognition.Kernel reviewedQuantum=quantum->{
            validateReviewedRoleProjections(currentRoleProjections,project,conversation,false);
            if(!current.getAsBoolean()||!transitionAdmission.current()||(selectedModel!=null&&!selectedModel.current()))throw new SecurityException("reviewed_source_revision_revoked");
            nativeCognition.validateReviewedContextPin(pinnedContext,project,conversation);
            ControlProjectKnowledge.validateReviewedPins(cognition.scopedProjectKnowledgeMetadata(project,projectModelRevision,projectPins,false),projectPins,project,projectModelRevision,modelTaskId,modelResultDigest,modelDigest);
            JSONObject admittedQuantum=quantum;
            if(projectIntent!=null&&ControlNativeCognition.initialHostInteraction(quantum))admittedQuantum=new JSONObject(quantum.toString()).put("projectIntentContinuity",projectIntent);
            JSONObject result=executeReviewedDialogueQuantum(admittedQuantum,project,conversation,true,reviewedLearnedDialogue,null);
            if(!current.getAsBoolean()||!transitionAdmission.current()||(selectedModel!=null&&!selectedModel.current()))throw new SecurityException("reviewed_source_revision_revoked");
            nativeCognition.validateReviewedContextPin(pinnedContext,project,conversation);
            ControlProjectKnowledge.validateReviewedPins(cognition.scopedProjectKnowledgeMetadata(project,projectModelRevision,projectPins,false),projectPins,project,projectModelRevision,modelTaskId,modelResultDigest,modelDigest);
            // Only native provisional source evidence from the exact ongoing
            // read-only semantic phase is displayed; it is not retained as a
            // completed answer, spoken, or used to authorize an action.
            JSONObject partial=result.optJSONObject("answers");
            if(provisionalSourceAnswer!=null&&!cancelled.getAsBoolean()&&"suspended".equals(result.optString("state"))&&
                "document-semantic-pending".equals(result.optString("phase"))&&partial!=null&&
                "source-passages-found-semantic-reading-in-progress".equals(partial.optString("status"))&&
                Boolean.FALSE.equals(partial.opt("externalEffectsAuthorized"))){
                String preview=result.optString("answer","");if(!preview.isBlank())try{provisionalSourceAnswer.accept(preview);}catch(RuntimeException presentationUnavailable){}
            }
            return result;
        };
        JSONObject answer=transientInteraction(request,context,cancelled,reviewedQuantum,activeModel);
        validateReviewedRoleProjections(currentRoleProjections,project,conversation,true);
        JSONArray localAdmissions=new JSONArray();java.util.HashSet<String> attemptedAdmissions=new java.util.HashSet<>();
        while(!cancelled.getAsBoolean()){
            JSONObject prerequisite=ControlCognitivePresentation.nativeLocalCapabilityPrerequisite(answer);
            if(prerequisite==null||!ControlNativeCognition.transientSourceIdentity(request).equals(prerequisite.opt("utteranceSource"))||
                !attemptedAdmissions.add(ControlCognitiveTasks.requestSha256(prerequisite.getJSONObject("atom"))))break;
            if(!current.getAsBoolean()||!transitionAdmission.current()||(selectedModel!=null&&!selectedModel.current()))
                throw new SecurityException("reviewed_source_revision_revoked");
            JSONObject observed=admitLocalPlanningCondition(project,request,prerequisite,transitionAdmission.pins());
            if(observed==null)break;
            String objective=ControlCognitiveTasks.requestSha256(new JSONObject().put("atoms",prerequisite.getJSONArray("originalGoal")));
            request.put("memory_bytes",Math.max(request.getLong("memory_bytes"),resourceReservation(request)));
            JSONObject replay=transientInteraction(request,context,cancelled,reviewedQuantum,activeModel,
                answer,observed.getJSONObject("checkpointObservation"));
            JSONObject meaning=replay.optJSONObject("meaning");
            if(!"suspended".equals(replay.opt("state"))&&(meaning==null||!objective.equals(ControlCognitiveTasks.requestSha256(new JSONObject().put("atoms",meaning.getJSONArray("atoms"))))))
                throw new SecurityException("local_capability_retry_changed_original_objective");
            observed.remove("checkpointObservation");localAdmissions.put(observed);answer=replay;
        }
        if(localAdmissions.length()>0)answer.put("reviewedLocalCapabilityAdmissions",localAdmissions);
        if(!current.getAsBoolean()||!transitionAdmission.current()||(selectedModel!=null&&!selectedModel.current()))throw new SecurityException("reviewed_source_revision_revoked");
        nativeCognition.validateReviewedContextPin(pinnedContext,project,conversation);
        ControlProjectKnowledge.validateReviewedPins(cognition.scopedProjectKnowledgeMetadata(project,projectModelRevision,projectPins,false),projectPins,project,projectModelRevision,modelTaskId,modelResultDigest,modelDigest);
        // The volatile native runner returns its input context on suspension,
        // not a committed new discourse. It can be the exact same mutable
        // object as the caller's last accepted context. Do not write current
        // transition, model, research or project pins into that predecessor.
        // The actual partial native result still reaches presentation; no new
        // local-work offer, external action or memory publication is possible.
        if("suspended".equals(answer.opt("state"))){
            reviewedGoalOffers.remove(goalScope,pendingGoal);
            return retireSuspendedReviewedContext(answer);
        }
        // A reviewed source cannot invoke a provider. The exact direct owner
        // utterance can, however, request a live read-only catalog or a signed
        // proposal for separate owner review. Recheck all leases around the
        // local inspection; no provider action is submitted by this route.
        ControlObjectiveOutcome.HostFrame reviewedOutcome=ControlObjectiveOutcome.beforeHostResolution(answer);
        answer=ControlNativeActions.finishReviewedProposal(app,cognition,request,answer,inspection->{
            if(!current.getAsBoolean()||!transitionAdmission.current()||(selectedModel!=null&&!selectedModel.current()))throw new SecurityException("reviewed_source_revision_revoked");
            nativeCognition.validateReviewedContextPin(pinnedContext,project,conversation);
            ControlProjectKnowledge.validateReviewedPins(cognition.scopedProjectKnowledgeMetadata(project,projectModelRevision,projectPins,false),projectPins,project,projectModelRevision,modelTaskId,modelResultDigest,modelDigest);
            String operation=inspection.optString("operation");
            if(!java.util.Set.of("ecosystem.discover","ecosystem.capabilities","control.capabilities.read").contains(operation)&&
                !("evolution.inspect".equals(operation)&&ControlRetainedSkill.permitsInspection(cognition,project,conversation,inspection)))
                throw new SecurityException("reviewed_capability_inspection_only");
            JSONObject observed=execute(inspection);
            if(!current.getAsBoolean()||!transitionAdmission.current()||(selectedModel!=null&&!selectedModel.current()))throw new SecurityException("reviewed_source_revision_revoked");
            nativeCognition.validateReviewedContextPin(pinnedContext,project,conversation);
            ControlProjectKnowledge.validateReviewedPins(cognition.scopedProjectKnowledgeMetadata(project,projectModelRevision,projectPins,false),projectPins,project,projectModelRevision,modelTaskId,modelResultDigest,modelDigest);
            return observed;
        });
        answer=ControlObjectiveOutcome.afterHostResolution(reviewedOutcome,answer,reviewedOutcome!=null&&ControlCognitivePresentation.verifiedHostPresentation(answer));
        if(!current.getAsBoolean()||!transitionAdmission.current()||(selectedModel!=null&&!selectedModel.current()))throw new SecurityException("reviewed_source_revision_revoked");
        nativeCognition.validateReviewedContextPin(pinnedContext,project,conversation);
        ControlProjectKnowledge.validateReviewedPins(cognition.scopedProjectKnowledgeMetadata(project,projectModelRevision,projectPins,false),projectPins,project,projectModelRevision,modelTaskId,modelResultDigest,modelDigest);
        if(transitionAdmission.pins().length()>0&&answer.optJSONObject("context")!=null){
            JSONObject retained=answer.getJSONObject("context");JSONArray dependencies=retained.optJSONArray("sourceDependencies");
            boolean all=true;for(int i=0;i<transitionAdmission.pins().length();i++){
                String root=transitionAdmission.pins().getJSONObject(i).getString("sourceRoot");boolean found=false;
                for(int j=0;dependencies!=null&&j<dependencies.length();j++)if(root.equals(dependencies.opt(j)))found=true;
                all&=found;
            }
            if(all)retained.put("reviewedTransitionPins",transitionAdmission.pins());
        }
        if(projectPins.length()>0&&answer.optJSONObject("context")!=null){
            answer.getJSONObject("context").put("reviewedProjectClaimPins",projectPins).put("reviewedProjectClaimModelRevision",projectModelRevision);
            answer.put("reviewedProjectClaimCount",projectPins.length());
        }
        if(pinnedContext!=null&&answer.optJSONObject("context")!=null)
            for(String field:new String[]{"reviewedCanonicalRecord","reviewedCanonicalDigest"})
                if(pinnedContext.has(field))answer.getJSONObject("context").put(field,pinnedContext.get(field));
        // Carry the exact previous model only in the transient reviewed
        // context; it is not installed from any source response.
        if(activeModel!=null&&answer.optJSONObject("context")!=null){
            if(!activeModel.getString("revision").equals(answer.getJSONObject("context").opt("modelRevision"))){
                if("suspended".equals(answer.opt("state")))answer.remove("context");
                else throw new SecurityException("reviewed_native_model_revision_changed");
            }else answer.getJSONObject("context").put("model",activeModel);
        }
        if(selectedModel!=null){
            answer.put("reviewedNativeModelRevision",selectedModel.revision()).put("canonicalModelActivationAuthorized",false);
            JSONObject nextContext=answer.optJSONObject("context");
            if(nextContext!=null)nextContext.put("reviewedNativeModelTaskId",modelTaskId).put("reviewedNativeModelResultDigest",modelResultDigest);
        }
        answer.put("retention","reviewed-evidence-turn-scoped").put("externalEffectsAuthorized",false);
        JSONObject focus=ControlReviewedContinuation.entryFocusFromResult(answer);
        if(focus!=null&&answer.optJSONObject("context")!=null)answer.getJSONObject("context").put("reviewedEntryFocus",focus);

        JSONObject planned=ControlCognitivePresentation.plannedLocalWorkGoal(answer);
        if(planned!=null&&ControlNativeCognition.transientSourceIdentity(request).equals(planned.opt("sourceRoot"))&&
            reviewedPlannedRepositoryCurrent(project,answer.getJSONObject("context"),planned)&&
            current.getAsBoolean()&&transitionAdmission.current()&&(selectedModel==null||selectedModel.current()))
            answer.put("reviewedPlannedLocalWork",planned);
        JSONObject goal=ControlCognitivePresentation.nativeMechanismAcquisitionGoal(answer);
        if(goal==null)goal=ControlCognitivePresentation.nativeLocalWorkGoal(answer);
        if(answer.optJSONObject("context")!=null&&goal!=null)
            reviewedGoalOffers.replace(goalScope,pendingGoal,new ReviewedGoalOffer(pendingGoal.invocation(),
                ControlCognitiveTasks.requestSha256(answer.getJSONObject("context")),goal));
        else reviewedGoalOffers.remove(goalScope,pendingGoal);
        return answer;
    }
    private JSONObject admitLocalPlanningCondition(String project,JSONObject request,JSONObject prerequisite,JSONArray transitionPins)throws Exception{
        // A regressed precondition must come from an actual selected learned
        // transition, not an arbitrary atom asserted by a source document.
        java.util.HashSet<String> requiredTransitionRoots=new java.util.HashSet<>();
        JSONArray transitionSources=prerequisite.getJSONArray("transitionSources");
        for(int i=0;i<transitionSources.length();i++)requiredTransitionRoots.add(transitionSources.getString(i));
        boolean reviewedTransition=false;
        for(int i=0;i<transitionPins.length();i++)reviewedTransition|=requiredTransitionRoots.contains(transitionPins.getJSONObject(i).getString("sourceRoot"));
        if(!reviewedTransition)return null;
        String snapshot=prerequisite.getString("snapshotDigest");JSONObject plan=prerequisite.getJSONObject("plan");
        JSONArray choices=reviewedRepositoryChoices(project),supplied=new JSONArray(request.getJSONArray("reviewedSources").toString());
        java.util.HashMap<String,JSONObject> byRoot=new java.util.HashMap<>();
        for(int i=0;i<supplied.length();i++){JSONObject source=supplied.getJSONObject(i);byRoot.put(source.getString("sourceRoot"),source);}
        for(int i=0;i<choices.length();i++){
            JSONObject choice=choices.getJSONObject(i);
            if(!snapshot.equals(choice.opt("snapshotDigest")))continue;
            try{
                var reviewed=reviewedRepository(project,choice.getString("taskId"),snapshot);
                boolean exact=true;JSONArray rows=reviewed.evidence();
                for(int j=0;j<rows.length();j++){
                    JSONObject canonical=rows.getJSONObject(j),selected=byRoot.get(canonical.getString("sourceRoot"));
                    if(selected==null){exact=false;break;}
                    for(String field:new String[]{"sourceRevision","sourceSha256","kind","text"})
                        exact&=java.util.Objects.equals(canonical.opt(field),selected.opt(field));
                }
                if(!exact||!reviewed.lease().current())continue;
                JSONObject observed=ControlRepositoryEvidence.capabilityObservation(reviewed,plan,prerequisite.getString("typedInputsJson"));
                if(observed==null)continue;
                JSONObject fact=observed.getJSONObject("fact");
                if(!ControlCognitiveTasks.requestSha256(fact.getJSONObject("atom")).equals(ControlCognitiveTasks.requestSha256(prerequisite.getJSONObject("atom"))))
                    throw new SecurityException("local_capability_observation_changed");
                JSONObject target=byRoot.get(observed.getString("sourceRoot"));if(target==null)continue;
                JSONArray facts=target.getJSONArray("facts");boolean existing=false;
                for(int k=0;k<facts.length();k++)existing|=fact.getString("id").equals(facts.getJSONObject(k).opt("id"));
                if(existing)return null;
                if(!reviewed.lease().current())throw new SecurityException("reviewed_repository_revoked");
                facts.put(fact);request.put("reviewedSources",supplied);
                JSONObject checkpointObservation=new JSONObject().put("sourceRoot",observed.getString("sourceRoot"))
                    .put("sourceRevision",target.getString("sourceRevision")).put("sourceSha256",target.getString("sourceSha256")).put("fact",fact);
                return new JSONObject().put("sourceRoot",observed.getString("sourceRoot")).put("snapshotDigest",snapshot)
                    .put("checkpointObservation",checkpointObservation).put("atom",fact.getJSONObject("atom"))
                    .put("specialistPreparedRequest",true).put("workQueued",false).put("externalEffectsAuthorized",false);
            }catch(IllegalArgumentException unavailable){/* Typed entry or capability is not currently applicable. */}
        }
        return null;
    }
    /** Preserve every original reviewed repository condition used in the
     * reasoning context without granting execution over any other repository.
     * Only the exact first step is the new local Work target. */
    private void bindPlannedRepositoryContext(JSONObject request,JSONObject context,JSONObject objective)throws Exception{
        String project=request.getString("project"),target=request.getString("indexedFromTaskId");
        java.util.TreeSet<String> expected=new java.util.TreeSet<>(),reference=new java.util.TreeSet<>(),covered=new java.util.TreeSet<>(),dependencies=new java.util.TreeSet<>();
        JSONArray roots=context.getJSONArray("sourceDependencies"),selected=objective.getJSONArray("referenceSourceRoots"),original=request.getJSONArray("sourceDependencies");
        for(int i=0;i<roots.length();i++){String root=roots.getString(i);if(root.startsWith("reviewed-repository:"))expected.add(root);}
        for(int i=0;i<selected.length();i++)reference.add(selected.getString(i));
        for(int i=0;i<original.length();i++)dependencies.add(original.getString(i));
        JSONArray choices=reviewedRepositoryChoices(project),pins=new JSONArray();java.util.HashSet<String> digests=new java.util.HashSet<>();
        // Prefer the actual owner-reviewed target index, not an equivalent
        // independently submitted duplicate index.
        java.util.ArrayList<JSONObject> ordered=new java.util.ArrayList<>();
        for(int i=0;i<choices.length();i++)ordered.add(choices.getJSONObject(i));
        ordered.sort(java.util.Comparator.comparing((JSONObject row)->!target.equals(row.opt("taskId"))).thenComparing(row->row.optString("taskId")));
        boolean targetFound=false;
        for(JSONObject choice:ordered){
            String id=choice.getString("taskId"),digest=choice.getString("snapshotDigest");
            if(digests.contains(digest))continue;
            JSONObject index;try{index=tasks.task(id);}catch(IllegalArgumentException removed){continue;}
            JSONArray refs=index.getJSONObject("request").getJSONArray("repositoryReferences");
            java.util.TreeSet<String> sourceRoots=new java.util.TreeSet<>();
            for(int i=0;i<refs.length();i++){
                JSONObject ref=refs.getJSONObject(i);
                sourceRoots.add("reviewed-repository:"+ControlCognitiveTasks.requestSha256(new JSONObject().put("index",digest).put("source",ref.getString("sourceId")).put("path",ref.getString("path"))));
            }
            if(sourceRoots.isEmpty()||!expected.containsAll(sourceRoots))continue;
            boolean selectedReference=!java.util.Collections.disjoint(sourceRoots,reference);
            var admitted=reviewedRepository(project,id,digest);
            if(!admitted.lease().current())throw new SecurityException("planned_repository_context_revoked");
            for(int i=0;i<refs.length();i++)dependencies.add(refs.getJSONObject(i).getString("sourceId"));
            pins.put(new JSONObject().put("taskId",id).put("snapshotDigest",digest).put("name",choice.getString("name"))
                .put("selectedReference",selectedReference));
            covered.addAll(sourceRoots);digests.add(digest);
            targetFound|=target.equals(id)&&request.getString("retainedIndexDigest").equals(digest);
        }
        if(!targetFound||!covered.equals(expected))throw new SecurityException("planned_repository_context_not_reproducible");
        request.put("reviewedPlannedRepositoryPins",pins).put("sourceDependencies",new JSONArray(dependencies));
        validatePlannedRepositoryContext(request);
    }
    void validatePlannedRepositoryContext(JSONObject request)throws Exception{
        JSONArray pins=request.optJSONArray("reviewedPlannedRepositoryPins");if(pins==null)return;
        String project=request.getString("project");java.util.HashSet<String> ids=new java.util.HashSet<>(),dependencies=new java.util.HashSet<>();
        JSONArray sources=request.getJSONArray("sourceDependencies");for(int i=0;i<sources.length();i++)dependencies.add(sources.getString(i));
        boolean targetFound=false;
        for(int i=0;i<pins.length();i++){
            JSONObject pin=pins.getJSONObject(i);String id=pin.getString("taskId"),digest=pin.getString("snapshotDigest");
            if(pin.length()!=4||!(pin.opt("selectedReference") instanceof Boolean)||!ids.add(id))throw new SecurityException("planned_repository_pin_changed");
            JSONObject index=tasks.task(id),choice=ControlRepositoryEvidence.selection(index,project);
            if(choice==null||!digest.equals(choice.opt("snapshotDigest"))||!choice.getString("name").equals(pin.opt("name")))
                throw new SecurityException("planned_repository_context_revoked");
            JSONObject indexRequest=index.getJSONObject("request");
            var lease=new ControlRepositoryEvidence.Lease(tasks,cognition,id,digest,project,indexRequest);
            if(!lease.current())throw new SecurityException("planned_repository_context_revoked");
            JSONArray refs=indexRequest.getJSONArray("repositoryReferences");
            for(int j=0;j<refs.length();j++)if(!dependencies.contains(refs.getJSONObject(j).getString("sourceId")))
                throw new SecurityException("planned_repository_context_backing_changed");
            targetFound|=id.equals(request.opt("indexedFromTaskId"))&&digest.equals(request.opt("retainedIndexDigest"));
        }
        if(!targetFound)throw new SecurityException("planned_repository_target_not_retained");
    }
    private boolean reviewedPlannedRepositoryCurrent(String project,JSONObject context,JSONObject objective)throws Exception{
        String snapshot=objective.getString("snapshotDigest");JSONObject plan=objective.getJSONObject("plan");
        java.util.HashSet<String> dependencies=new java.util.HashSet<>(),admissionRoots=new java.util.HashSet<>();
        JSONArray roots=context.getJSONArray("sourceDependencies"),expected=objective.getJSONArray("admissionRoots");
        for(int i=0;i<roots.length();i++)dependencies.add(roots.getString(i));
        for(int i=0;i<expected.length();i++)admissionRoots.add(expected.getString(i));
        JSONArray choices=reviewedRepositoryChoices(project);
        for(int i=0;i<choices.length();i++){
            JSONObject choice=choices.getJSONObject(i);if(!snapshot.equals(choice.opt("snapshotDigest")))continue;
            try{
                var reviewed=reviewedRepository(project,choice.getString("taskId"),snapshot);
                boolean full=true;JSONArray rows=reviewed.evidence();
                for(int j=0;j<rows.length();j++)full&=dependencies.contains(rows.getJSONObject(j).getString("sourceRoot"));
                JSONObject observed=ControlRepositoryEvidence.capabilityObservation(reviewed,plan,plan.getJSONObject("inputs").toString());
                if(full&&observed!=null&&admissionRoots.contains(observed.getString("sourceRoot"))&&reviewed.lease().current())return true;
            }catch(IllegalArgumentException|SecurityException unavailable){/* No stale snapshot is adopted. */}
        }
        return false;
    }
    boolean reviewedResearchContextCurrent(String project,String conversation,JSONObject context)throws Exception{
        if(context==null)return false;
        nativeCognition.validateReviewedContextPin(context,project,conversation);
        if(!reviewedTransitions(project,conversation,new JSONArray(),context).current())return false;
        String modelId="",resultDigest="",modelDigest="",revision=context.optString("modelRevision","");
        if(context.has("reviewedNativeModelTaskId")){
            ControlLanguageTrial.ReviewedModel model=reviewedNativeModel(project,conversation,context.getString("reviewedNativeModelTaskId"),
                context.getString("reviewedNativeModelResultDigest"),revision);
            if(!model.current()||context.optJSONObject("model")!=null&&!model.modelDigest().equals(ControlCognitiveTasks.requestSha256(context.getJSONObject("model"))))return false;
            modelId=model.lease().id();resultDigest=model.lease().digest();modelDigest=model.modelDigest();
        }
        ControlProjectKnowledge.validateReviewedPins(cognition.scopedProjectKnowledgeMetadata(project,revision,context.optJSONArray("reviewedProjectClaimPins"),false),context.optJSONArray("reviewedProjectClaimPins"),project,revision,modelId,resultDigest,modelDigest);
        return true;
    }
    // Transient screen observations never enter a durable task or grant actions.
    JSONObject screenTemporalJob(JSONObject request,java.util.function.BooleanSupplier stopped)throws Exception{
        if(request==null||stopped==null||!"cognition.vision.temporal.observe".equals(request.optString("operation")))throw new SecurityException("screen_temporal");
        if(stopped.getAsBoolean()||Thread.currentThread().isInterrupted())throw new InterruptedException("screen_temporal_retired");
        JSONObject result=cognitiveQuantum(request);
        if(stopped.getAsBoolean()||Thread.currentThread().isInterrupted())throw new InterruptedException("screen_temporal_retired");
        return result;
    }
    // Text jobs have no selected conversation or action grant. Use the same
    // local calculation and resource admission, without calling the host's
    // action resolver, looking up personal memory or retaining the prompt.
    JSONObject answerTextJob(JSONObject original,java.util.function.BooleanSupplier cancelled)throws Exception{
        return transientInteraction(original,null,cancelled,this::cognitiveQuantum);
    }
    /** A volatile dialogue grounded in the explicitly frozen visual lease.
     * Only the lease-produced source receipts and prior turn identities can
     * enter the shared cognition engine; no other conversation or action grant. */
    /** Exact continuity between already reviewed same-lease pair endpoints.
     * A retired predecessor is not reconstructed: only a retained suffix can
     * be joined, and a chain beginning after retirement stays explicitly open. */
    private static void validateElysiumPreviewEndpointContinuity(JSONArray sources,String originalRoot,java.util.List<ControlSourceVisualObjectiveEvidence.PairBinding> bindings)throws Exception{
        java.util.Map<String,JSONObject> clocks=new java.util.HashMap<>();
        java.util.Map<String,ControlSourceVisualObjectiveEvidence.PairBinding> pins=new java.util.HashMap<>();for(var p:bindings)pins.put(p.root(),p);
        Long frozen=null,generation=null;Integer width=null,height=null,sampleW=null,sampleH=null;long earliestLater=Long.MAX_VALUE;
        for(int i=1;i<sources.length();i++){JSONObject source=sources.getJSONObject(i);String root=source.optString("sourceRoot");if(!root.startsWith("reviewed-preview:"))continue;JSONArray facts=source.getJSONArray("facts");for(int k=0;k<facts.length();k++){JSONObject f=facts.getJSONObject(k),atom=f.getJSONObject("atom");if(!"preview_original_same_lease_clock_receipt".equals(atom.optString("predicate")))continue;JSONObject clock=atom.getJSONArray("arguments").getJSONObject(1);
            if(!clock.has("actualEarlierEndpointAuthority"))continue; // Earlier frozen-only legacy receipt.
            long start=clock.getLong("actualEarlierPreviewElapsedMs"),end=clock.getLong("actualLaterPreviewElapsedMs"),anchor=clock.getLong("actualFrozenPreviewElapsedMs"),gen=clock.getLong("actualCaptureGeneration");int w=clock.getInt("actualNativeWidth"),h=clock.getInt("actualNativeHeight"),sw=clock.getInt("actualSampledPreviewWidth"),sh=clock.getInt("actualSampledPreviewHeight");String a=clock.getString("actualEarlierSampledRgbSha256"),b=clock.getString("actualLaterSampledRgbSha256");
            if(!originalRoot.equals(clock.optString("reviewedFrozenOriginalRasterRoot"))||anchor<0||anchor>start||start>=end||gen<0||w<1||h<1||sw<1||sh<1||sw>320||sh>320||!a.matches("[a-f0-9]{64}")||!b.matches("[a-f0-9]{64}")||!Boolean.TRUE.equals(clock.opt("noUnrequestedNewCaptureOrDurableHistoryAuthorized"))||clocks.put(root,clock)!=null)throw new SecurityException("elysium_reviewed_preview_endpoint_scope");
            if(frozen!=null&&(frozen!=anchor||generation!=gen||width!=w||height!=h||sampleW!=sw||sampleH!=sh))throw new SecurityException("elysium_reviewed_preview_endpoint_lease_changed");
            frozen=anchor;generation=gen;width=w;height=h;sampleW=sw;sampleH=sh;earliestLater=Math.min(earliestLater,end);
            var pair=pins.get(root);if(pair!=null&&pair.first()!=null&&(!a.equals(pair.first())||!b.equals(pair.second())))throw new SecurityException("elysium_reviewed_preview_endpoint_semantic_pin_changed");
        }}
        for(var e:clocks.entrySet()){JSONObject clock=e.getValue();String authority=clock.getString("actualEarlierEndpointAuthority");long start=clock.getLong("actualEarlierPreviewElapsedMs");
            if("frozen-original-reviewed-preview".equals(authority)){if(start!=clock.getLong("actualFrozenPreviewElapsedMs")||!clock.isNull("actualPriorReviewedPreviewPairRoot")||!clock.isNull("actualPriorReviewedEndpointSampledRgbSha256"))throw new SecurityException("elysium_frozen_endpoint_authority_changed");continue;}
            if(!"previous-explicitly-reviewed-pair-endpoint".equals(authority)||start<=clock.getLong("actualFrozenPreviewElapsedMs"))throw new SecurityException("elysium_previous_endpoint_authority_changed");
            String predecessor=clock.getString("actualPriorReviewedPreviewPairRoot"),priorPin=clock.getString("actualPriorReviewedEndpointSampledRgbSha256");
            if(predecessor.equals(e.getKey())||!predecessor.matches("reviewed-preview:[a-f0-9]{64}")||!priorPin.equals(clock.getString("actualEarlierSampledRgbSha256")))throw new SecurityException("elysium_previous_endpoint_identity_changed");
            JSONObject previous=clocks.get(predecessor);if(previous!=null){if(previous.getLong("actualLaterPreviewElapsedMs")!=start||!priorPin.equals(previous.getString("actualLaterSampledRgbSha256")))throw new SecurityException("elysium_previous_endpoint_continuity_changed");}
            else if(start>=earliestLater)throw new SecurityException("elysium_missing_retained_endpoint_predecessor");
        }
    }
    private static boolean anchoredElysiumVoiceValid(JSONObject source,String anchorRoot,long opened,java.util.Map<String,JSONObject> attachments,java.util.Set<String> priorTurns,String current,String text)throws Exception{
        JSONObject body=new JSONObject(source.getString("text"));String schema=body.optString("schema");
        if(!"local-voice-measurement".equals(source.optString("kind"))||!anchorRoot.equals(body.optString("actualForegroundConversationSourceRoot"))||body.optLong("actualForegroundConversationOpenedElapsedMs",-1)!=opened)return false;
        if("asterion.control.elysium-reviewed-foreground-voice-source/2".equals(schema))return ElysiumReviewedVoiceSource.valid(source,anchorRoot,priorTurns,current,text);
        if(!"asterion.control.elysium-reviewed-attached-voice-source/3".equals(schema))return false;
        JSONObject attachment=attachments.get(body.optString("actualReviewedVisualAttachmentSourceRoot"));if(attachment==null)return false;
        String raster=attachment.getString("actualReviewedFrozenOriginalRasterRoot");
        if(!raster.equals(body.optString("reviewedFrozenOriginalRasterRoot")))return false;
        for(String key:new String[]{"actualFrozenPreviewElapsedMs","actualCaptureGeneration","actualNativeWidth","actualNativeHeight"})if(body.optLong(key,-1)!=attachment.optLong(key,-2))return false;
        return ElysiumReviewedVoiceSource.valid(source,raster,priorTurns,current,text);
    }
    private static void validateElysiumVoiceVisualClockScope(JSONArray sources,String originalRoot,String activeAttachment)throws Exception{
        Long frozen=null,generation=null;Integer width=null,height=null;java.util.HashSet<String> voiceTurns=new java.util.HashSet<>();java.util.Map<String,JSONObject> pcmSources=new java.util.HashMap<>();java.util.List<JSONObject> pairedEndpoints=new java.util.ArrayList<>();
        for(int i=1;i<sources.length();i++){JSONObject source=sources.getJSONObject(i);String root=source.optString("sourceRoot");JSONObject clock=null;
            if(root.startsWith("reviewed-elysium-voice:")){clock=new JSONObject(source.getString("text"));if(activeAttachment!=null&&!activeAttachment.equals(clock.optString("actualReviewedVisualAttachmentSourceRoot")))continue;JSONObject recognition=clock.getJSONObject("actualNativeSpeechRecognitionCandidateReceipt");if(!voiceTurns.add(recognition.getString("actualNativeUtteranceSource"))||clock.getJSONObject("actualForegroundPcmCaptureReceipt").getLong("actualCaptureClosedElapsedMs")>android.os.SystemClock.elapsedRealtime())throw new SecurityException("elysium_voice_turn_source_scope");JSONObject pcm=clock.getJSONObject("actualForegroundPcmCaptureReceipt");String pcmIdentity=pcm.getString("actualPcm16LittleEndianSha256")+":"+pcm.getLong("actualNativeVoiceTurnEpoch");if(pcmSources.putIfAbsent(pcmIdentity,pcm)!=null)throw new SecurityException("duplicate accepted acoustic source identity");}
            else if(root.startsWith("reviewed-preview:")){JSONArray facts=source.getJSONArray("facts");for(int k=0;k<facts.length();k++){JSONObject atom=facts.getJSONObject(k).getJSONObject("atom");if("preview_original_same_lease_clock_receipt".equals(atom.optString("predicate"))){JSONObject exact=atom.getJSONArray("arguments").getJSONObject(1);if(exact.has("actualFrozenPreviewElapsedMs"))clock=exact;}}}
            if(clock==null)continue;if(clock.has("actualAcceptedVoiceWindowEndpointBinding"))pairedEndpoints.add(clock);long t=clock.getLong("actualFrozenPreviewElapsedMs"),g=clock.getLong("actualCaptureGeneration");int w=clock.getInt("actualNativeWidth"),h=clock.getInt("actualNativeHeight");
            if(!originalRoot.equals(clock.getString("reviewedFrozenOriginalRasterRoot"))||frozen!=null&&(frozen!=t||generation!=g||width!=w||height!=h))throw new SecurityException("elysium_voice_visual_same_lease_clock_changed");frozen=t;generation=g;width=w;height=h;
        }
        for(JSONObject clock:pairedEndpoints){JSONObject b=clock.getJSONObject("actualAcceptedVoiceWindowEndpointBinding");long opened=b.getLong("actualAcceptedCaptureOpenedElapsedMs"),closed=b.getLong("actualAcceptedCaptureClosedElapsedMs"),sample=b.getLong("actualObservedExistingPreviewElapsedMs"),epoch=b.getLong("actualAcceptedNativeVoiceEpoch");String hash=b.getString("actualAcceptedPcmSha256");
            if(!"asterion.control.same-lease-accepted-voice-preview-endpoint/1".equals(b.optString("schema"))||!hash.matches("[a-f0-9]{64}")||epoch<=0||opened<0||closed<opened||sample<opened||sample>closed||sample!=clock.getLong("actualLaterPreviewElapsedMs")||!Boolean.TRUE.equals(b.opt("actualExistingPreviewCapturedWithinAcceptedHostEnvelope"))||!Boolean.FALSE.equals(b.opt("wordOrPhysicalEventIdentityEstablished"))||!Boolean.FALSE.equals(b.opt("newCaptureOrExternalExecutionAuthorized")))throw new SecurityException("elysium_accepted_voice_window_endpoint_scope");
            // An independently retained visual endpoint remains valid after
            // its old acoustic source retires. It cannot then establish a
            // cross-modal association; the native reader reopens the exact
            // currently available PCM receipt before comparing it.
            JSONObject pcm=pcmSources.get(hash+":"+epoch);if(pcm!=null&&(pcm.getLong("actualCaptureOpenedElapsedMs")!=opened||pcm.getLong("actualCaptureClosedElapsedMs")!=closed))throw new SecurityException("elysium_accepted_voice_window_clock_changed");
        }
    }
    /** Exact owner-retained pure project competence, never canonical
     * conversation facts, source-work methods or connector authority. Only
     * the existing live selected project/history permission can reopen it. */
    private record ElysiumPureCompetence(JSONObject catalog,java.util.Set<String> priorRoots,java.util.Set<String> currentRoots){}
    private static java.util.Set<String> pureCompetenceRoots(JSONObject catalog)throws Exception{
        java.util.LinkedHashSet<String> roots=new java.util.LinkedHashSet<>();JSONArray values=catalog==null?null:catalog.getJSONArray("sourceDependencies");
        for(int i=0;values!=null&&i<values.length();i++)roots.add(values.getString(i));return java.util.Set.copyOf(roots);
    }
    private static java.util.Set<String> pureCompetencePins(JSONObject catalog)throws Exception{
        java.util.HashSet<String> pins=new java.util.HashSet<>();JSONArray values=catalog==null?null:catalog.getJSONArray("capsulePins");
        for(int i=0;values!=null&&i<values.length();i++)pins.add(ControlCognitiveTasks.requestSha256(values.getJSONObject(i)));return pins;
    }
    private static boolean pureElysiumScopeCurrent(JSONObject original,ScreenLanguageScope scope,java.util.function.BooleanSupplier cancelled)throws Exception{
        return !cancelled.getAsBoolean()&&scope!=null&&scope.project()!=null&&!scope.project().isBlank()&&scope.conversation()!=null&&!scope.conversation().isBlank()&&scope.reuseAllowed().getAsBoolean()&&original.has("sourcePacketLease")&&ElysiumScreenUnderstanding.sourcePacketLeaseCurrent(original.getString("conversation_id"),original.getString("sourcePacketLease"));
    }
    private ElysiumPureCompetence reopenElysiumPureCompetence(JSONObject original,JSONObject context,ScreenLanguageScope scope,boolean anchored,
                                                            ControlNativeCognition.EphemeralProgress resume,java.util.function.BooleanSupplier cancelled)throws Exception{
        JSONObject priorPin=context==null?null:context.optJSONObject("screenPureCompetencePin");
        if(resume!=null&&(!resume.resumable()||!resume.matches(original)))throw new SecurityException("elysium_pure_competence_exact_resume_required");
        JSONObject checkpoint=resume==null?null:resume.result().getJSONObject("checkpoint").getJSONObject("value").optJSONObject("projectCompetenceCatalog");
        if(!anchored||!pureElysiumScopeCurrent(original,scope,cancelled)){
            if(priorPin!=null||checkpoint!=null)throw new SecurityException("elysium_pure_competence_scope_revoked");
            return new ElysiumPureCompetence(null,java.util.Set.of(),java.util.Set.of());
        }
        String project=scope.project(),conversation=scope.conversation(),lease=original.getString("sourcePacketLease");
        ControlNativeCognition.Kernel scopedQuantum=q->{
            if(!pureElysiumScopeCurrent(original,scope,cancelled))throw new InterruptedException("elysium_pure_competence_scope_revoked");
            JSONObject value=cognitiveQuantum(q);if(!pureElysiumScopeCurrent(original,scope,cancelled))throw new InterruptedException("elysium_pure_competence_scope_revoked");return value;
        };
        JSONObject prior=null;
        if(priorPin!=null){
            JSONObject body=priorPin.optJSONObject("body");if(body==null||!"asterion.control.elysium-pure-project-competence-pin/1".equals(body.optString("schema"))||
                !project.equals(body.optString("project"))||!conversation.equals(body.optString("conversation"))||!original.getString("conversation_id").equals(body.optString("foregroundConversation"))||
                !lease.equals(body.optString("sourcePacketLease"))||!Boolean.FALSE.equals(body.opt("externalEffectsAuthorized"))||
                !ControlCognitiveTasks.requestSha256(body).equals(priorPin.optString("digest")))throw new SecurityException("elysium_pure_competence_prior_pin_changed");
            prior=ControlProjectCompetence.reopenPinnedNativeCatalog(tasks,cognition,project,body.getJSONArray("capsulePins"),scopedQuantum);
            ControlProjectCompetence.requirePureNativeCatalog(project,prior);
            if(!pureCompetenceRoots(prior).equals(pureCompetenceRoots(body))||!pureCompetencePins(prior).equals(pureCompetencePins(body)))throw new SecurityException("elysium_pure_competence_prior_dependencies_changed");
        }
        JSONObject catalog;
        if(resume!=null){
            // A paused objective resumes exactly its previous capability
            // inventory, never newer, broader or unrelated candidates.
            catalog=checkpoint;
            if(catalog!=null){ControlProjectCompetence.requirePureNativeCatalog(project,catalog);ControlProjectCompetence.validateCatalog(tasks,cognition,project,catalog,scopedQuantum);}
            if(prior!=null&&(catalog==null||!pureCompetencePins(catalog).containsAll(pureCompetencePins(prior))||!pureCompetenceRoots(catalog).containsAll(pureCompetenceRoots(prior))))throw new SecurityException("elysium_pure_competence_checkpoint_dependency_changed");
        }else{
            // The same ordinary catalog retrieval orders actual owner
            // retained pure artifacts by current objective and admitted
            // bytes. Previous exact dependencies are revalidated first.
            long priorBytes=prior==null?0:prior.toString().getBytes(StandardCharsets.UTF_8).length;
            long allowance=Math.max(0,ProjectSourceText.availableHeap()/64-priorBytes);
            JSONObject fresh=allowance==0?null:ControlProjectCompetence.pureNativeCatalog(tasks,cognition,project,original.getString("text"),allowance,scopedQuantum);
            catalog=prior==null?fresh:ControlProjectCompetence.combinePureNativeCatalog(project,prior,fresh);
            if(catalog!=null&&fresh==null)catalog=new JSONObject(catalog.toString()).put("actualProjectCompetenceResourceAdmission",new JSONObject().put("actualFreshPureCatalogDiscoveryDeferredByResource",true).put("actualAllRetainedRecordsExposed",false).put("actualInertIntentRoleRankingNotInvocationAuthority",true));
            if(catalog!=null&&catalog.getJSONObject("capsules").length()==0)catalog=null;
            if(catalog!=null)ControlProjectCompetence.requirePureNativeCatalog(project,catalog);
        }
        if(!pureElysiumScopeCurrent(original,scope,cancelled))throw new InterruptedException("elysium_pure_competence_scope_revoked");
        return new ElysiumPureCompetence(catalog,pureCompetenceRoots(prior),pureCompetenceRoots(catalog));
    }
    private static JSONObject retainedElysiumPureCompetencePin(JSONObject original,ScreenLanguageScope scope,JSONObject catalog,JSONObject next)throws Exception{
        if(catalog==null||next==null)return null;
        java.util.HashSet<String> actual=new java.util.HashSet<>();JSONArray used=next.getJSONArray("sourceDependencies");for(int i=0;i<used.length();i++)actual.add(used.getString(i));
        JSONArray selected=new JSONArray(),pins=catalog.getJSONArray("capsulePins");java.util.LinkedHashSet<String> roots=new java.util.LinkedHashSet<>();
        for(int i=0;i<pins.length();i++){JSONObject p=pins.getJSONObject(i);JSONArray deps=p.getJSONArray("sourceDependencies");boolean needed=false;
            for(int j=0;j<deps.length();j++)if(actual.contains(deps.getString(j))){needed=true;break;}
            if(!needed)continue;selected.put(new JSONObject(p.toString()));for(int j=0;j<deps.length();j++)roots.add(deps.getString(j));}
        if(selected.length()==0)return null;
        JSONObject body=new JSONObject().put("schema","asterion.control.elysium-pure-project-competence-pin/1").put("project",scope.project()).put("conversation",scope.conversation())
            .put("foregroundConversation",original.getString("conversation_id")).put("sourcePacketLease",original.getString("sourcePacketLease"))
            .put("capsulePins",selected).put("sourceDependencies",new JSONArray(roots)).put("externalEffectsAuthorized",false);
        return new JSONObject().put("body",body).put("digest",ControlCognitiveTasks.requestSha256(body));
    }
    private boolean cameraPhotoCurrent(JSONObject original,ElysiumCameraSource.Pin expected){
        return expected==ElysiumScreenUnderstanding.cameraPhotoPin(original.optString("conversation_id"))&&ElysiumCameraSource.permission(app)&&ElysiumScreenUnderstanding.sourcePacketLeaseCurrent(original.optString("conversation_id"),original.optString("sourcePacketLease"));
    }
    JSONObject answerElysiumVisualJob(JSONObject original,JSONObject context,java.util.Set<String> priorTurns,java.util.function.BooleanSupplier cancelled)throws Exception{
        return answerElysiumVisualJob(original,context,priorTurns,cancelled,null);
    }
    JSONObject answerElysiumVisualJob(JSONObject original,JSONObject context,java.util.Set<String> priorTurns,java.util.function.BooleanSupplier cancelled,ScreenLanguageScope languageScope)throws Exception{
        return answerElysiumVisualJob(original,context,priorTurns,cancelled,languageScope,null,null);
    }
    JSONObject answerElysiumVisualJob(JSONObject original,JSONObject context,java.util.Set<String> priorTurns,java.util.function.BooleanSupplier cancelled,ScreenLanguageScope languageScope,
                                      ControlNativeCognition.EphemeralProgress resume,java.util.function.Consumer<ControlNativeCognition.EphemeralProgress> progress)throws Exception{
        if(original==null||priorTurns==null||cancelled==null||!"cognition.interact".equals(original.opt("operation"))||!"Control".equals(original.opt("project"))||!original.optString("conversation_id").matches("elysium-screen:[0-9a-f-]{36}"))throw new SecurityException("elysium_visual_dialogue_scope");
        if(original.has("projectCompetenceCatalog")||original.has("screenPureCompetencePin"))throw new SecurityException("elysium_pure_competence_host_admission_required");
        if(original.has("sourcePacketLease")&&!ElysiumScreenUnderstanding.sourcePacketLeaseCurrent(original.getString("conversation_id"),original.getString("sourcePacketLease")))throw new SecurityException("elysium_ephemeral_source_lease_changed");
        JSONArray sources=original.getJSONArray("reviewedSources");java.util.HashSet<String> roots=new java.util.HashSet<>(),matchedProjections=new java.util.HashSet<>();boolean image=false;
        final ElysiumCanonicalHistory.Pin canonicalOwner=ElysiumScreenUnderstanding.canonicalOwnerHistoryPin(original.getString("conversation_id"));
        final boolean ownerHistory=canonicalOwner!=null&&!canonicalOwner.sourceDigests().isEmpty();
        if(ownerHistory&&!canonicalOwnerHistoryCurrent(original,languageScope,canonicalOwner))throw new SecurityException("elysium_canonical_owner_history_revoked");
        if(sources.length()==0)throw new SecurityException("elysium_visual_original_source_missing");
        final boolean cameraOnly=original.optBoolean("actualForegroundCameraPhotoOnly",false);
        final ElysiumCameraSource.Pin camera=ElysiumScreenUnderstanding.cameraPhotoPin(original.getString("conversation_id"));
        if(cameraOnly!=(camera!=null)||cameraOnly&&(!ElysiumCameraSource.permission(app)||!camera.attachment().equals(original.optString("actualActiveCameraPhotoSourceRoot"))||!original.optBoolean("actualAnchoredForegroundConversation")||original.optBoolean("actualForegroundConversationWithoutVisualCapture")))throw new SecurityException("elysium_camera_photo_scope_changed");
        boolean noScreen=original.optBoolean("actualForegroundConversationWithoutVisualCapture",false)||cameraOnly,anchored=original.optBoolean("actualAnchoredForegroundConversation",false)||noScreen;
        JSONObject foreground=anchored?sources.getJSONObject(0):null;String anchorRoot=anchored?foreground.getString("sourceRoot"):"";long foregroundOpened=-1;
        java.util.Map<String,JSONObject> attachments=new java.util.HashMap<>();
        String activeAttachment=anchored&&!noScreen?original.optString("actualActiveVisualAttachmentSourceRoot"):null;
        if(anchored){
            if(!original.has("sourcePacketLease")||noScreen&&(original.optBoolean("actualLiveObservationScopeRequested")||!ElysiumScreenUnderstanding.noActiveVisualAttachment(original.getString("conversation_id")))||!ElysiumScreenUnderstanding.foregroundConversationCurrent(original.getString("conversation_id"),foreground))throw new SecurityException("elysium_foreground_conversation_source_scope");
            foregroundOpened=new JSONObject(foreground.getString("text")).getLong("actualForegroundConversationOpenedElapsedMs");
            for(int i=1;i<sources.length();i++){JSONObject source=sources.getJSONObject(i);if(!source.optString("sourceRoot").startsWith("reviewed-elysium-presence:"))continue;JSONObject body=new JSONObject(source.getString("text"));if(!"asterion.control.elysium-foreground-visual-attachment/1".equals(body.optString("schema")))continue;
                String root=source.getString("sourceRoot");if(!ElysiumScreenUnderstanding.visualAttachmentCurrent(original.getString("conversation_id"),source,root.equals(activeAttachment))||body.getLong("actualFrozenPreviewElapsedMs")<foregroundOpened||attachments.put(root,body)!=null)throw new SecurityException("elysium_exact_visual_attachment_changed");
            }
        }
        int rasterIndex=anchored&&!noScreen?1:0;if(rasterIndex>=sources.length())throw new SecurityException("elysium_visual_original_source_missing");
        JSONObject originalRaster=sources.getJSONObject(rasterIndex);String originalRoot=originalRaster.getString("sourceRoot"),originalRevision=originalRaster.getString("sourceRevision");
        if(!noScreen&&(!"local-image-measurement".equals(originalRaster.getString("kind"))||!originalRoot.equals("reviewed-image:"+originalRevision)))throw new SecurityException("elysium_visual_original_source_scope");
        if(anchored&&!noScreen){JSONObject selected=attachments.get(activeAttachment);if(selected==null||!originalRoot.equals(selected.optString("actualReviewedFrozenOriginalRasterRoot")))throw new SecurityException("elysium_current_visual_attachment_missing");}
        if(!noScreen&&!ElysiumScreenUnderstanding.nativeScreenDetailCurrent(original.getString("conversation_id"),originalRaster))throw new SecurityException("elysium_exact_native_screen_detail_scope");
        ControlSourceVisualObjectiveEvidence.Binding binding=noScreen?null:ControlSourceVisualObjectiveEvidence.screenBinding(originalRaster);
        java.util.ArrayList<ControlSourceVisualObjectiveEvidence.PairBinding> pairBindings=new java.util.ArrayList<>();java.util.HashSet<String> expectedPairProjections=new java.util.HashSet<>(),matchedPairProjections=new java.util.HashSet<>();
        for(int i=1;i<sources.length();i++){JSONObject source=sources.getJSONObject(i);if(!"local-preview-temporal-measurement".equals(source.optString("kind"))||!source.optString("sourceRoot").equals("reviewed-preview:"+source.optString("sourceRevision")))continue;
            if(noScreen)throw new SecurityException("elysium_foreground_no_visual_capture_scope");
            var p=ControlSourceVisualObjectiveEvidence.previewPairBinding(source);for(String r:p.projectionRoots()){if(binding.projectionRoots().contains(r)||!expectedPairProjections.add(r))throw new SecurityException("elysium_duplicate_semantic_preview_scope");}pairBindings.add(p);}
        for(int i=0;i<sources.length();i++){
            JSONObject source=sources.getJSONObject(i);String root=source.getString("sourceRoot"),revision=source.getString("sourceRevision"),kind=source.getString("kind");
            boolean anchor=anchored&&i==0&&root.equals(anchorRoot),raster=!noScreen&&i==rasterIndex&&root.equals(originalRoot),attachment=anchored&&attachments.containsKey(root),pair=!noScreen&&"local-preview-temporal-measurement".equals(kind)&&root.equals("reviewed-preview:"+revision),tracker=!noScreen&&"local-preview-temporal-measurement".equals(kind)&&root.startsWith("reviewed-screen-tracker:")&&ControlScreenTrackingEvidence.valid(source,originalRoot),
                nativeProjection=!noScreen&&i>0&&ControlSourceVisualObjectiveEvidence.verifyBoundScreenProjection(source,binding),pairProjection=false,voice=i>0&&root.startsWith("reviewed-elysium-voice:")&&(anchored?anchoredElysiumVoiceValid(source,anchorRoot,foregroundOpened,attachments,priorTurns,ControlNativeCognition.transientSourceIdentity(original),original.getString("text")):ElysiumReviewedVoiceSource.valid(source,originalRoot,priorTurns,ControlNativeCognition.transientSourceIdentity(original),original.getString("text")));
            boolean untranscribedAcoustic=anchored&&i>0&&root.startsWith("reviewed-elysium-acoustic:")&&ElysiumScreenUnderstanding.untranscribedAcousticObservationCurrent(original.getString("conversation_id"),root)&&ElysiumReviewedVoiceSource.validUntranscribed(source,anchorRoot,foregroundOpened);
            boolean reviewedVoiceText=false;
            if(anchored&&i>0&&root.startsWith(ElysiumVoiceTextCorrection.PREFIX)&&ElysiumScreenUnderstanding.voiceTextCorrectionSourceCurrent(original.getString("conversation_id"),root)){
                JSONObject review=new JSONObject(source.getString("text"));String audioRoot=review.optString("actualOriginalUntranscribedAcousticSourceRoot");JSONObject audio=null;
                for(int n=1;n<sources.length();n++){JSONObject candidate=sources.getJSONObject(n);if(audioRoot.equals(candidate.optString("sourceRoot"))){if(audio!=null)throw new SecurityException("duplicate original untranscribed source");audio=candidate;}}
                reviewedVoiceText=audio!=null&&ElysiumScreenUnderstanding.untranscribedAcousticObservationCurrent(original.getString("conversation_id"),audioRoot)&&ElysiumReviewedVoiceSource.validUntranscribed(audio,anchorRoot,foregroundOpened)&&
                    ElysiumVoiceTextCorrection.valid(source,original.getString("conversation_id"),anchorRoot,audio,priorTurns,ControlNativeCognition.transientSourceIdentity(original),original.getString("text"));
            }
            if(i>0&&expectedPairProjections.contains(root))for(var p:pairBindings)if(ControlSourceVisualObjectiveEvidence.verifyBoundPreviewProjection(source,p)){pairProjection=true;break;}
            boolean character=i>0&&"document".equals(kind)&&root.equals("reviewed-elysium-character:"+revision)&&revision.equals(source.opt("sourceSha256"))&&
                "Elysium owner-reviewed character Knowledge description".equals(source.opt("label"))&&ElysiumScreenUnderstanding.characterKnowledgeCurrent(original.getString("conversation_id"),root)&&
                source.getJSONArray("facts").length()==0&&source.getJSONArray("rules").length()==0;
            boolean characterRepresentation=i>0&&root.startsWith("reviewed-elysium-character-representation:")&&ElysiumScreenUnderstanding.characterRepresentationCurrent(original.getString("conversation_id"),source);
            boolean initiativeDisplay=i>0&&root.startsWith("reviewed-elysium-presence:")&&ElysiumScreenUnderstanding.initiativeDisplayCurrent(original.getString("conversation_id"),source,priorTurns);
            boolean initiativePreference=i>0&&root.startsWith("reviewed-elysium-initiative-preference:")&&ElysiumScreenUnderstanding.initiativePreferenceCurrent(original.getString("conversation_id"),source);
            boolean historicalOwner=i>0&&ownerHistory&&canonicalOwner.matches(source);
            boolean cameraSource=i>0&&cameraOnly&&camera.matches(source);
            if((!anchor&&!raster&&!attachment&&!pair&&!tracker&&!nativeProjection&&!pairProjection&&!voice&&!untranscribedAcoustic&&!reviewedVoiceText&&!character&&!characterRepresentation&&!initiativeDisplay&&!initiativePreference&&!historicalOwner&&!cameraSource)||!revision.matches("[0-9a-f]{64}")||!roots.add(root)||!NexusLibraryProtocol.hash(source.getString("text").getBytes(java.nio.charset.StandardCharsets.UTF_8)).equals(source.opt("sourceSha256")))throw new SecurityException("elysium_visual_original_source_changed");
            if(pair){JSONArray pairFacts=source.getJSONArray("facts");for(int k=0;k<pairFacts.length();k++){JSONObject fact=pairFacts.getJSONObject(k),atom=fact.getJSONObject("atom");if(!"preview_original_same_lease_clock_receipt".equals(atom.optString("predicate")))continue;JSONArray args=atom.getJSONArray("arguments");JSONObject timing=args.getJSONObject(1);if(args.length()!=2||!root.equals(args.optString(0))||!originalRoot.equals(timing.optString("reviewedFrozenOriginalRasterRoot"))||timing.optLong("actualEarlierPreviewElapsedMs",-1)<0||timing.optLong("actualLaterPreviewElapsedMs",-1)<=timing.optLong("actualEarlierPreviewElapsedMs",-1)||timing.optLong("actualCaptureGeneration",-1)<0||timing.optInt("actualNativeWidth",0)<1||timing.optInt("actualNativeHeight",0)<1||!Boolean.TRUE.equals(timing.opt("bothPreviewRastersMapEntireSameNativeSourceViewport"))||!"observed".equals(fact.optString("epistemic")))throw new SecurityException("elysium_preview_pair_source_clock_changed");}}
            if(raster){if(image)throw new SecurityException("elysium_visual_mixed_capture_scope");image=true;}
            if(nativeProjection)matchedProjections.add(root);if(pairProjection)matchedPairProjections.add(root);
        }
        for(int i=1;i<sources.length();i++){JSONObject source=sources.getJSONObject(i);if(source.getString("sourceRoot").startsWith("reviewed-elysium-character-representation:")){
            JSONObject body=new JSONObject(source.getString("text"));if(!roots.contains(body.getString("exactOwnerReviewedCharacterDocumentSource")))throw new SecurityException("elysium_character_representation_document_scope_changed");
        }}
        for(int i=1;i<sources.length();i++){JSONObject source=sources.getJSONObject(i);if(!source.getString("sourceRoot").startsWith("reviewed-elysium-presence:")||attachments.containsKey(source.getString("sourceRoot")))continue;JSONObject body=new JSONObject(source.getString("text"));JSONArray deps=body.getJSONArray("actualSourceRoots");if(deps.length()==0)throw new SecurityException("empty native initiative display scope");String exactCurrentText=ControlNativeCognition.transientSourceIdentity(original);boolean typedInterruption="asterion.control.elysium-native-owner-interruption/1".equals(body.optString("schema"))&&exactCurrentText.equals(body.optString("actualTargetOrdinaryTextSource"))&&NexusLibraryProtocol.hash(original.getString("text").getBytes(java.nio.charset.StandardCharsets.UTF_8)).equals(body.optString("actualTargetOrdinaryTextSha256"));for(int j=0;j<deps.length();j++)if(!roots.contains(deps.getString(j))&&!priorTurns.contains(deps.getString(j))&&!(typedInterruption&&exactCurrentText.equals(deps.getString(j))))throw new SecurityException("native initiative display dependency retired");}
        if(cameraOnly&&(!camera.anchor().equals(anchorRoot)||!roots.containsAll(camera.sourceDigests().keySet())||!cameraPhotoCurrent(original,camera)))throw new SecurityException("elysium_camera_photo_source_set_changed");
        if(ownerHistory&&(!anchored||!roots.containsAll(canonicalOwner.sourceDigests().keySet())))throw new SecurityException("elysium_canonical_owner_history_source_set_changed");
        if(anchored){
            java.util.HashSet<String> voiceTurns=new java.util.HashSet<>(),pcmIdentities=new java.util.HashSet<>();
            for(int i=1;i<sources.length();i++){JSONObject source=sources.getJSONObject(i);String root=source.optString("sourceRoot");boolean voiceRoot=root.startsWith("reviewed-elysium-voice:");if(!voiceRoot&&!root.startsWith("reviewed-elysium-acoustic:"))continue;
                JSONObject body=new JSONObject(source.getString("text")),pcm=body.getJSONObject("actualForegroundPcmCaptureReceipt");
                if(voiceRoot&&!voiceTurns.add(body.getJSONObject("actualNativeSpeechRecognitionCandidateReceipt").getString("actualNativeUtteranceSource"))||!pcmIdentities.add(pcm.getString("actualPcm16LittleEndianSha256")+":"+pcm.getLong("actualNativeVoiceTurnEpoch"))||pcm.getLong("actualCaptureClosedElapsedMs")>android.os.SystemClock.elapsedRealtime())throw new SecurityException("elysium_foreground_voice_source_scope");
            }
        }
        if(!noScreen){
            validateElysiumPreviewEndpointContinuity(sources,originalRoot,pairBindings);validateElysiumVoiceVisualClockScope(sources,originalRoot,activeAttachment);
            if(!image||!matchedProjections.equals(binding.projectionRoots())||!matchedPairProjections.equals(expectedPairProjections))throw new SecurityException("elysium_visual_native_review_scope_changed");
        }else if(image)throw new SecurityException("elysium_foreground_no_visual_capture_scope");
        if(cancelled.getAsBoolean())throw new InterruptedException("elysium_visual_dialogue_retired");
        JSONObject priorPin=context==null?null:context.optJSONObject("screenLanguagePin"),selected=null;
        if(languageScope!=null&&languageScope.reuseAllowed().getAsBoolean()&&(context==null||priorPin!=null)){
            // Share the actual current Control language competence with Elysium;
            // Canonical owner history uses the distinct exact reviewed-source
            // route above. Never copy canonical discourse or action context.
            JSONObject canonical=nativeCognition.reviewedContext(languageScope.project(),languageScope.conversation());
            if(canonical!=null)selected=canonical.optJSONObject("model");
        }
        final JSONObject model=selected,pin=model==null?null:new JSONObject().put("project",languageScope.project()).put("conversation",languageScope.conversation())
            .put("revision",model.getString("revision")).put("modelDigest",ControlCognitiveTasks.requestSha256(model));
        if(priorPin!=null&&(pin==null||!ControlCognitiveTasks.requestSha256(pin).equals(ControlCognitiveTasks.requestSha256(priorPin))))throw new SecurityException("elysium_visual_language_scope_revoked");
        java.util.HashSet<String> priorRoots=new java.util.HashSet<>(roots);
        JSONArray retired=original.optJSONArray("retiredElysiumSourceRoots");
        if(retired!=null&&retired.length()>0){
            JSONArray oldDeps=context==null?null:context.optJSONArray("sourceDependencies");java.util.HashSet<String> known=new java.util.HashSet<>();
            for(int i=0;oldDeps!=null&&i<oldDeps.length();i++)known.add(oldDeps.getString(i));
            java.util.HashSet<String> retiredSet=new java.util.HashSet<>();
            for(int i=0;i<retired.length();i++){String r=retired.getString(i);if(!r.startsWith("reviewed-")||roots.contains(r)||!known.contains(r)||!retiredSet.add(r))throw new SecurityException("elysium_exact_retired_source_identity_required");priorRoots.add(r);}
            // Remove only previously admitted and now unavailable original
            // source dependencies within this still-live volatile lease.
            original.put("removeSources",new JSONArray(retiredSet));
        }
        final ElysiumPureCompetence competence=reopenElysiumPureCompetence(original,context,languageScope,anchored,resume,cancelled);
        final JSONArray learnedPins=context==null||context.optJSONArray("screenLearnedDialoguePins")==null?new JSONArray():new JSONArray(context.getJSONArray("screenLearnedDialoguePins").toString());
        java.util.HashSet<String> priorCompetenceRoots=new java.util.HashSet<>(competence.priorRoots());priorCompetenceRoots.addAll(sharedDialogueRoots(learnedPins,languageScope));
        if(!validElysiumVisualContext(context,priorRoots,priorTurns,priorPin,priorPin==null?null:model,priorCompetenceRoots))throw new SecurityException("elysium_visual_context_changed");
        long sourceExtent=original.toString().getBytes(StandardCharsets.UTF_8).length;
        if(context!=null)sourceExtent=Math.addExact(sourceExtent,context.toString().getBytes(StandardCharsets.UTF_8).length);
        if(model!=null&&context==null)sourceExtent=Math.addExact(sourceExtent,model.toString().getBytes(StandardCharsets.UTF_8).length);
        long competenceExtent=competence.catalog()==null?0:competence.catalog().toString().getBytes(StandardCharsets.UTF_8).length;
        sourceExtent=Math.addExact(sourceExtent,competenceExtent);
        // Original native catalog admission counts its encoded extent at
        // eight times in the native memory grant. Reserve accordingly rather
        // than repeatedly failing the same foreground checkpoint.
        long reservation=Math.addExact(Math.addExact(32L<<20,Math.multiplyExact(sourceExtent,20L)),Math.multiplyExact(competenceExtent,16L));
        if(languageScope!=null&&languageScope.reuseAllowed().getAsBoolean())reservation=sharedDialogueReservation(reservation,languageScope.project(),languageScope.conversation());original.put("memory_bytes",reservation);
        java.util.function.BooleanSupplier stop=()->cancelled.getAsBoolean()||cameraOnly&&!cameraPhotoCurrent(original,camera)||(pin!=null||competence.catalog()!=null||learnedPins.length()>0)&&!languageScope.reuseAllowed().getAsBoolean();
        if(resume!=null&&(!resume.matches(original)||!(model==null?"":ControlCognitiveTasks.requestSha256(model)).equals(resume.reviewedModelDigest())))throw new SecurityException("elysium_resume_original_source_or_model_revoked");
        JSONObject result;
        final java.util.concurrent.atomic.AtomicReference<JSONObject> selectedLearned=new java.util.concurrent.atomic.AtomicReference<>();
        if(resume!=null){JSONObject checkpoint=resume.result().optJSONObject("checkpoint"),value=checkpoint==null?null:checkpoint.optJSONObject("value"),learner=value==null?null:value.optJSONObject("learnedDialogue");
            if(learner!=null&&learner.has("actualReviewedDialogueTaskId")){if(languageScope==null||!languageScope.reuseAllowed().getAsBoolean())throw new SecurityException("elysium_shared_native_dialogue_scope_revoked");checkedSharedDialogueSelection(learner,languageScope.project(),languageScope.conversation());selectedLearned.set(learner);}}
        conversationalCancellation.set(stop);
        try{
            // The foreground embodiment must not wait silently with a
            // closed microphone for an indefinitely unavailable grant.
            // Retain the exact source checkpoint for an explicit later
            // resume; only an actually admitted grant renews automatically.
            ControlNativeCognition.VolatileAdmission foregroundAdmission=(grant,bytes,blocker)->{
                if(stop.getAsBoolean())throw new InterruptedException("elysium_visual_dialogue_retired");
                if(!hostActive.get())return null;updateDeviceHealth();JSONObject decision=tasks.transientRenewal(grant,bytes,blocker);
                return "renew".equals(decision.optString("state"))?decision.getJSONObject("renewal"):null;
            };
            ControlNativeCognition.Kernel exactKernel=quantum->{
                if(cameraOnly&&!cameraPhotoCurrent(original,camera))throw new InterruptedException("elysium_camera_photo_revoked");
                if(ownerHistory&&!canonicalOwnerHistoryCurrent(original,languageScope,canonicalOwner))throw new InterruptedException("elysium_canonical_owner_history_revoked");
                if(competence.catalog()!=null){
                    if(!pureElysiumScopeCurrent(original,languageScope,stop))throw new InterruptedException("elysium_pure_competence_scope_revoked");
                    ControlProjectCompetence.validateCatalog(tasks,cognition,languageScope.project(),competence.catalog(),this::cognitiveQuantum);
                }
                JSONObject computed=executeReviewedDialogueQuantum(quantum,languageScope==null?"Control":languageScope.project(),languageScope==null?original.optString("conversation_id"):languageScope.conversation(),
                    languageScope!=null&&languageScope.reuseAllowed().getAsBoolean(),selectedLearned,learnedPins);
                if(competence.catalog()!=null){
                    if(!pureElysiumScopeCurrent(original,languageScope,stop))throw new InterruptedException("elysium_pure_competence_scope_revoked");
                    ControlProjectCompetence.validateCatalog(tasks,cognition,languageScope.project(),competence.catalog(),this::cognitiveQuantum);
                }
                if(cameraOnly&&!cameraPhotoCurrent(original,camera))throw new InterruptedException("elysium_camera_photo_revoked");
                if(ownerHistory&&!canonicalOwnerHistoryCurrent(original,languageScope,canonicalOwner))throw new InterruptedException("elysium_canonical_owner_history_revoked");
                return computed;
            };
            result=ControlNativeCognition.runTransient(original,context,exactKernel,stop,model,foregroundAdmission,resume,progress,competence.catalog());
        }finally{conversationalCancellation.remove();}
        if(stop.getAsBoolean())throw new InterruptedException("elysium_visual_dialogue_retired");
        if(cameraOnly&&!cameraPhotoCurrent(original,camera))throw new InterruptedException("elysium_camera_photo_revoked");
                if(ownerHistory&&!canonicalOwnerHistoryCurrent(original,languageScope,canonicalOwner))throw new InterruptedException("elysium_canonical_owner_history_revoked");
        if(ownerHistory)result.put("actualElysiumCanonicalOwnerHistory",new JSONObject().put("actualOriginalSourceCount",canonicalOwner.sourceDigests().size()).put("actualSelectedConversationOnly",true).put("actualPartialSourceCoverage",canonicalOwner.partial()).put("canonicalActionOrSensorContextImported",false).put("externalEffectsAuthorized",false));
        if("suspended".equals(result.optString("state"))){
            // A live checkpoint is not a committed discourse update. Do
            // not reimport retired sources or attach a new model to the old
            // settled context simply because processing paused.
            if(pin!=null){JSONObject current=nativeCognition.reviewedContext(languageScope.project(),languageScope.conversation()),m=current==null?null:current.optJSONObject("model");if(m==null||!pin.getString("modelDigest").equals(ControlCognitiveTasks.requestSha256(m)))throw new SecurityException("elysium_visual_language_scope_revoked");}
            return result;
        }
        // The same native intelligence can answer an exact local operational
        // self inquiry in its volatile Elysium embodiment. This specific
        // read-only descriptor path does not enter the action resolver,
        // capture a sensor, fetch a remote catalog or import conversation data.
        JSONObject meaning=result.optJSONObject("meaning"),plan=result.optJSONObject("plan");
        if("awaiting-action".equals(result.opt("state"))&&meaning!=null&&plan!=null&&"current-operational-self-evidence/1".equals(meaning.opt("composition"))&&"catalog".equals(plan.opt("kind"))&&"capabilities".equals(plan.opt("resource"))&&original.getString("text").equals(plan.opt("originalOperationalQuestion"))&&Boolean.FALSE.equals(plan.opt("hostAuthorityGranted"))){
            ControlObjectiveOutcome.HostFrame hostFrame=ControlObjectiveOutcome.beforeHostResolution(result);
            result=ControlCapabilityReadout.resolve(original,result,this::execute);
            result=ControlObjectiveOutcome.afterHostResolution(hostFrame,result,hostFrame!=null&&ControlCognitivePresentation.verifiedHostPresentation(result));
            if(stop.getAsBoolean())throw new InterruptedException("elysium_visual_dialogue_retired");
        }
        JSONObject next=result.optJSONObject("context");
        if(pin!=null&&next!=null){
            JSONObject current=nativeCognition.reviewedContext(languageScope.project(),languageScope.conversation()),currentModel=current==null?null:current.optJSONObject("model");
            if(currentModel==null||!pin.getString("revision").equals(next.opt("modelRevision"))||!pin.getString("modelDigest").equals(ControlCognitiveTasks.requestSha256(currentModel)))throw new SecurityException("elysium_visual_language_scope_revoked");
            next.put("screenLanguagePin",pin).put("model",model);
        }
        if(competence.catalog()!=null&&next!=null){
            if(!pureElysiumScopeCurrent(original,languageScope,stop))throw new InterruptedException("elysium_pure_competence_scope_revoked");
            ControlProjectCompetence.validateCatalog(tasks,cognition,languageScope.project(),competence.catalog(),this::cognitiveQuantum);
            JSONObject retainedCompetence=retainedElysiumPureCompetencePin(original,languageScope,competence.catalog(),next);
            if(retainedCompetence==null)next.remove("screenPureCompetencePin");else next.put("screenPureCompetencePin",retainedCompetence);
        }
        java.util.HashSet<String> currentTurns=new java.util.HashSet<>(priorTurns);currentTurns.add(ControlNativeCognition.transientSourceIdentity(original));
        java.util.HashSet<String> currentCompetenceRoots=new java.util.HashSet<>(competence.currentRoots());currentCompetenceRoots.addAll(sharedDialogueRoots(learnedPins,languageScope));
        retainSharedDialogueContext(next,learnedPins);
        if(!validElysiumVisualContext(next,roots,currentTurns,pin,model,currentCompetenceRoots))throw new SecurityException("elysium_visual_return_source_changed");
        return result;
    }
    private boolean canonicalOwnerHistoryCurrent(JSONObject original,ScreenLanguageScope scope,ElysiumCanonicalHistory.Pin pin)throws Exception{
        return scope!=null&&scope.reuseAllowed().getAsBoolean()&&scope.project().equals(pin.project())&&scope.conversation().equals(pin.conversation())&&
            ElysiumScreenUnderstanding.canonicalOwnerHistoryPin(original.getString("conversation_id"))==pin&&pin.current(app);
    }
    private static boolean validElysiumVisualContext(JSONObject context,java.util.Set<String> roots,java.util.Set<String> turns,JSONObject pin,JSONObject model,java.util.Set<String> competenceRoots){
        if(context==null)return true;
        for(String k:new String[]{"reviewedCanonicalRecord","reviewedProjectClaimPins","projectKnowledgePins","reviewedNativeModelTaskId","reviewedSourcePins"})if(context.has(k))return false;
        java.util.Set<String> grammarRoots=java.util.Set.of();
        try{
            if(pin==null||model==null){if(context.has("screenLanguagePin")||context.has("model"))return false;}
            else if(context.optJSONObject("screenLanguagePin")==null||context.optJSONObject("model")==null||
                !ControlCognitiveTasks.requestSha256(pin).equals(ControlCognitiveTasks.requestSha256(context.getJSONObject("screenLanguagePin")))||
                !pin.getString("modelDigest").equals(ControlCognitiveTasks.requestSha256(context.getJSONObject("model")))||
                !pin.getString("revision").equals(context.opt("modelRevision")))return false;
            else grammarRoots=ControlNativeCognition.languageSources(model);
        }catch(Exception changed){return false;}
        JSONArray deps=context.optJSONArray("sourceDependencies");if(deps==null)return false;
        for(int i=0;i<deps.length();i++){Object value=deps.opt(i);if(!(value instanceof String id)||id.startsWith("reviewed-")&&!roots.contains(id)&&!grammarRoots.contains(id)&&!competenceRoots.contains(id)||id.startsWith("transient:")&&!turns.contains(id)&&!grammarRoots.contains(id)&&!competenceRoots.contains(id))return false;}
        return context.optJSONObject("knowledge")!=null&&context.optJSONObject("selfModel")!=null;
    }
    /** Continuation of one explicitly selected accessible screen sample.
     * Never enter the saved conversation or host action resolver. */
    record ScreenLanguageScope(String project,String conversation,java.util.function.BooleanSupplier reuseAllowed){}
    JSONObject answerScreenTextJob(JSONObject original,JSONObject context,java.util.function.BooleanSupplier cancelled)throws Exception{
        return answerScreenTextJob(original,context,cancelled,null);
    }
    JSONObject answerScreenTextJob(JSONObject original,JSONObject context,java.util.function.BooleanSupplier cancelled,ScreenLanguageScope scope)throws Exception{
        JSONArray reviewed=original.optJSONArray("reviewedSources");
        JSONObject source=reviewed==null||reviewed.length()!=1?null:reviewed.optJSONObject(0);
        final JSONArray learnedPins=context==null||context.optJSONArray("screenLearnedDialoguePins")==null?new JSONArray():new JSONArray(context.getJSONArray("screenLearnedDialoguePins").toString());
        java.util.Set<String> priorLearnedRoots=sharedDialogueRoots(learnedPins,scope);
        if(source==null||!"Control".equals(original.opt("project"))||!original.optString("conversation_id").startsWith("screen-dialogue:")||
            !("document".equals(source.opt("kind"))||"transient-screen-layout".equals(source.opt("kind")))||
            !source.optString("sourceRoot").matches("reviewed-screen:[0-9a-f]{64}")||
            !source.optString("sourceRoot").equals("reviewed-screen:"+source.optString("sourceSha256"))||
            !source.optString("sourceRevision").equals(source.optString("sourceSha256"))||
            !ControlNativeCognition.validScreenDialogueContext(context,source.optString("sourceRoot"),priorLearnedRoots))
            throw new SecurityException("screen_dialogue_scope");
        if(cancelled.getAsBoolean())throw new InterruptedException("screen_dialogue_retired");
        JSONObject priorPin=context==null?null:context.optJSONObject("screenLanguagePin"),model=null;
        if(scope!=null&&scope.reuseAllowed().getAsBoolean()&&(context==null||priorPin!=null)){
            // Read only the current authenticated language model. Never pass
            // the owner's canonical knowledge, utterances, discourse or
            // selected action context into this private screen dialogue.
            JSONObject canonical=nativeCognition.reviewedContext(scope.project(),scope.conversation());
            if(canonical!=null)model=canonical.optJSONObject("model");
        }
        if(priorPin!=null&&(scope==null||!scope.reuseAllowed().getAsBoolean()||model==null||
            !scope.project().equals(priorPin.opt("project"))||!scope.conversation().equals(priorPin.opt("conversation"))||
            !model.getString("revision").equals(priorPin.opt("revision"))||
            !ControlCognitiveTasks.requestSha256(model).equals(priorPin.opt("modelDigest"))))
            throw new SecurityException("screen_dialogue_language_model_revoked");
        final JSONObject selected=model;
        final JSONObject pin=selected==null?null:new JSONObject().put("project",scope.project()).put("conversation",scope.conversation())
            .put("revision",selected.getString("revision")).put("modelDigest",ControlCognitiveTasks.requestSha256(selected));
        java.util.function.BooleanSupplier stop=()->cancelled.getAsBoolean()||(pin!=null||learnedPins.length()>0)&&!scope.reuseAllowed().getAsBoolean();
        if(scope!=null&&scope.reuseAllowed().getAsBoolean()){long reservation=sharedDialogueReservation(original.optLong("memory_bytes",32L<<20),scope.project(),scope.conversation());original.put("memory_bytes",reservation);}
        final java.util.concurrent.atomic.AtomicReference<JSONObject> learner=new java.util.concurrent.atomic.AtomicReference<>();
        JSONObject result=transientInteraction(original,context,stop,quantum->executeReviewedDialogueQuantum(quantum,scope==null?"Control":scope.project(),scope==null?original.optString("conversation_id"):scope.conversation(),scope!=null&&scope.reuseAllowed().getAsBoolean(),learner,learnedPins),selected);
        if(stop.getAsBoolean())throw new InterruptedException("screen_dialogue_retired");
        JSONObject next=result.optJSONObject("context");
        if(pin!=null&&next!=null){
            JSONObject current=nativeCognition.reviewedContext(scope.project(),scope.conversation());
            JSONObject currentModel=current==null?null:current.optJSONObject("model");
            if(currentModel==null||!pin.getString("revision").equals(next.opt("modelRevision"))||
                !pin.getString("modelDigest").equals(ControlCognitiveTasks.requestSha256(currentModel)))
                throw new SecurityException("screen_dialogue_language_model_revoked");
            next.put("screenLanguagePin",pin).put("model",selected);
        }
        retainSharedDialogueContext(next,learnedPins);
        if(!ControlNativeCognition.validScreenDialogueContext(next,source.getString("sourceRoot"),sharedDialogueRoots(learnedPins,scope)))throw new SecurityException("screen_learned_dialogue_return_source_changed");
        return result;
    }

    private JSONObject transientInteraction(JSONObject original,JSONObject context,java.util.function.BooleanSupplier cancelled,
                                           ControlNativeCognition.Kernel kernel)throws Exception{
        return transientInteraction(original,context,cancelled,kernel,null);
    }
    private JSONObject transientInteraction(JSONObject original,JSONObject context,java.util.function.BooleanSupplier cancelled,
                                           ControlNativeCognition.Kernel kernel,JSONObject reviewedModel)throws Exception{
        return transientInteraction(original,context,cancelled,kernel,reviewedModel,null,null);
    }
    private JSONObject transientInteraction(JSONObject original,JSONObject context,java.util.function.BooleanSupplier cancelled,
                                           ControlNativeCognition.Kernel kernel,JSONObject reviewedModel,JSONObject previous,JSONObject observation)throws Exception{
        conversationalCancellation.set(cancelled);
        try{
            ControlNativeCognition.VolatileAdmission admission=(grant,reservation,blocker)->{
                while(true){
                    if(cancelled.getAsBoolean())throw new InterruptedException("conversation_cancelled");
                    if(hostActive.get())updateDeviceHealth();
                    JSONObject decision=tasks.transientRenewal(grant,reservation,blocker);
                    if("renew".equals(decision.opt("state"))&&hostActive.get())return decision.getJSONObject("renewal");
                    if(!pendingAdmission(decision)&&!"renew".equals(decision.opt("state")))return null;
                    Thread.sleep(500);
                }
            };
            return previous==null?ControlNativeCognition.runTransient(original,context,kernel,cancelled,reviewedModel,admission):
                ControlNativeCognition.continueReviewedPlanning(original,context,previous,observation,kernel,cancelled,admission);
        }finally{conversationalCancellation.remove();}
    }
    JSONObject analyzeSelectedSource(String project,String sourceId,String original,String language,String invocation,
                                     java.util.function.BooleanSupplier cancelled)throws Exception{
        String digest=sha256(original);
        if(!ControlAssistantMemory.projectSourceRevisionCurrent(app,project,sourceId,digest))
            throw new SecurityException("selected_source_revision_revoked");
        JSONObject request=new JSONObject().put("operation","reasoning.analyze_source").put("requestId",invocation)
            .put("files",new JSONArray().put(new JSONObject().put("path","selected-source").put("language",language)
                .put("source",original).put("revision",digest)));
        request.put("memory_bytes",resourceReservation(request));
        conversationalCancellation.set(cancelled);
        try{
            JSONObject result=cognitiveQuantum(request);
            if(cancelled.getAsBoolean())throw new InterruptedException("source_analysis_cancelled");
            if(!ControlAssistantMemory.projectSourceRevisionCurrent(app,project,sourceId,digest))
                throw new SecurityException("selected_source_revision_revoked");
            return result;
        }finally{conversationalCancellation.remove();}
    }
    JSONObject answerSelectedDocument(String project,String sourceId,String original,String question,String invocation,
                                      java.util.function.BooleanSupplier cancelled)throws Exception{
        String digest=sha256(original);
        JSONObject request=new JSONObject().put("operation","cognition.language.document.question")
            .put("sourceRoot",sourceId).put("sourceRevision",digest).put("sourceSha256",digest).put("sourceText",original)
            .put("question",question).put("questionSource","question:"+invocation).put("requestId",invocation);
        request.put("memory_bytes",resourceReservation(request));
        conversationalCancellation.set(cancelled);
        try{return ControlNativeCognition.runTransientDocument(request,quantum->{
            if(!ControlAssistantMemory.projectSourceRevisionCurrent(app,project,sourceId,digest))
                throw new SecurityException("selected_document_revision_revoked");
            JSONObject result=cognitiveQuantum(quantum);
            if(!ControlAssistantMemory.projectSourceRevisionCurrent(app,project,sourceId,digest))
                throw new SecurityException("selected_document_revision_revoked");
            return result;
        },cancelled,(grant,reservation,blocker)->{
            while(true){
                if(cancelled.getAsBoolean())throw new InterruptedException("document_question_cancelled");
                if(!ControlAssistantMemory.projectSourceRevisionCurrent(app,project,sourceId,digest))
                    throw new SecurityException("selected_document_revision_revoked");
                if(hostActive.get())updateDeviceHealth();
                JSONObject decision=tasks.transientRenewal(grant,reservation,blocker);
                if("renew".equals(decision.opt("state"))&&hostActive.get())return decision.getJSONObject("renewal");
                if(!pendingAdmission(decision)&&!"renew".equals(decision.opt("state")))return null;
                Thread.sleep(500);
            }
        });}finally{conversationalCancellation.remove();}
    }
    /** Natural text owns a durable task. UI detachment does not discard its cursor. */
    public JSONObject converse(JSONObject original,java.util.function.BooleanSupplier cancelled)throws Exception{
        JSONObject request=new JSONObject(original.toString()).put("operation",ControlNativeCognition.OPERATION);
        String id=request.optString("objectiveId","conversation-work:"+UUID.randomUUID());request.put("objectiveId",id);
        submit(new JSONObject().put("id",id).put("objective",request.getString("text")).put("foreground",true).put("request",request));
        return awaitConversation(id,request.getString("conversation_id"),cancelled);
    }
    // A lost input can stop the objective before it ever gets a worker.
    // Only the scheduler's final dependency states have no result to await.
    private static boolean finalDependencyStop(JSONObject task){
        if(!Boolean.FALSE.equals(task.opt("workerActive"))||!Boolean.FALSE.equals(task.opt("objectiveComplete"))
            ||task.has("continuationPending")||task.has("cognitiveContinuationPending")||task.has("deletionPending")
            ||!task.optString("requestedControl").isEmpty())return false;
        if("dependency_input_deleted".equals(task.opt("reason")))
            return "dependency_input_deleted".equals(task.opt("blockKind"));
        if(!"dependency_unsatisfied".equals(task.opt("reason"))||task.has("blockKind")
            ||!(task.opt("blockedBy") instanceof String parent)||parent.isBlank())return false;
        JSONArray dependencies=task.optJSONArray("dependencies");
        if(dependencies!=null)for(int i=0;i<dependencies.length();i++)if(parent.equals(dependencies.opt(i)))return true;
        return false;
    }
    private boolean pendingAdmission(JSONObject decision){
        if(decision==null||decision.optJSONObject("renewal")==null||
            !java.util.Set.of("waiting-physical","waiting-telemetry").contains(decision.optString("state")))return false;
        long total=health.optLong("total_memory_bytes",0);
        return total<=0||decision.optJSONObject("renewal").optLong("memoryBytes",0)<=total;
    }
    /** Resolve the retained Work's original owner conversation, without
     * granting new task authority or copying a second conversation/task store. */
    record WorkConversationScope(String conversation,String project){}
    WorkConversationScope workConversationScope(String taskId)throws Exception{
        JSONObject task=tasks.task(taskId),request=task.optJSONObject("request");
        if(request==null||task.optBoolean("deletionPending"))throw new SecurityException("work_conversation_unavailable");
        String conversation=request.optString("conversation_id",""),project=request.optString("project","");
        if(!conversation.matches("[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}")||project.isBlank())
            throw new SecurityException("work_has_no_saved_chat_scope");
        JSONArray origins=task.optJSONArray("conversationSources");boolean associated=false;
        for(int i=0;origins!=null&&i<origins.length();i++)if(conversation.equals(origins.optString(i)))associated=true;
        if(!associated)throw new SecurityException("work_conversation_scope_changed");
        return new WorkConversationScope(conversation,project);
    }
    /** Reattach only to the same original ordinary request. The stored task
     * is the source of truth, not a reconstruction from the displayed reply. */
    static boolean retainedConversationRequestMatches(JSONObject task,String id,String conversation,String project,String original){
        if(task==null||id==null||conversation==null||project==null||original==null||original.isBlank()||
            !id.equals(task.opt("id"))||task.optBoolean("deletionPending"))return false;
        JSONObject request=task.optJSONObject("request");
        if(request==null||!ControlNativeCognition.OPERATION.equals(request.opt("operation"))||
            !id.equals(request.opt("objectiveId"))||!conversation.equals(request.opt("conversation_id"))||
            !project.equals(request.opt("project"))||!original.equals(request.opt("text")))return false;
        JSONArray provenance=task.optJSONArray("conversationSources");
        for(int i=0;provenance!=null&&i<provenance.length();i++)if(conversation.equals(provenance.opt(i)))return true;
        return false;
    }
    void verifyRetainedConversationRequest(String id,String conversation,String project,String original)throws Exception{
        if(!retainedConversationRequestMatches(tasks.task(id),id,conversation,project,original))
            throw new SecurityException("conversation_task_scope_changed");
    }
    /** Read a settled original ordinary result without awaiting, replaying or
     * resuming it. The exact delivery and live evidence pins must both remain. */
    JSONObject reopenRetainedGeneratedSource(JSONObject receipt,String id,String conversation,String project,String original)throws Exception{
        JSONObject task=tasks.task(id),result=task.optJSONObject("result");
        if(receipt==null||!id.equals(receipt.opt("task"))||!conversation.equals(receipt.opt("conversation"))||!project.equals(receipt.opt("project"))||
            !retainedConversationRequestMatches(task,id,conversation,project,original)||result==null||
            !tasks.reviewedResultCurrent(id,ControlCognitiveTasks.requestSha256(result),project,conversation))
            throw new SecurityException("original_generated_source_unavailable");
        JSONObject delivered=new JSONObject(result.toString()).put("taskId",id).put("taskState",task.optString("status"));
        JSONObject proposal=ControlCognitivePresentation.wholeProjectProposal(delivered,original);
        if(!AssistantRetainedGeneratedSource.exactPortfolio(receipt,delivered,proposal))
            throw new SecurityException("original_generated_portfolio_changed");
        return proposal;
    }
    public JSONObject awaitConversation(String id,String conversation,java.util.function.BooleanSupplier cancelled)throws Exception{
        // A state change can arrive after the snapshot but before we park.
        // Keep one signal until consumed; the timeout still checks cancellation.
        class Change implements Runnable{
            private boolean pending;
            @Override public synchronized void run(){pending=true;notifyAll();}
            synchronized void await()throws InterruptedException{if(!pending)wait(500);pending=false;}
        }
        Change changed=new Change();
        addObserver(changed);
        try{
            boolean stopSent=false;
            while(true){
                // A task waiting for device admission cannot reach a native
                // quantum to refresh its own telemetry. Sampling is throttled.
                if(hostActive.get())updateDeviceHealth();
                JSONObject task=tasks.task(id);JSONArray provenance=task.optJSONArray("conversationSources");boolean associated=false;
                if(provenance!=null)for(int i=0;i<provenance.length();i++)if(conversation.equals(provenance.getString(i)))associated=true;
                if(!associated)throw new SecurityException("conversation_task_scope_changed");
                if(cancelled.getAsBoolean()&&!stopSent){taskAction(id,"cancel");stopSent=true;continue;}
                String state=task.optString("status");
                if("paused".equals(state)&&"host_suspended".equals(task.opt("reason"))&&hostActive.get()){
                    recoverWorkAdmission();continue;
                }
                // Stay subscribed while physical conditions can still release
                // this saved turn. A detached UI can reattach by objective ID.
                if("blocked".equals(state)&&"resource-admission".equals(task.opt("blockKind"))&&
                    hostActive.get()&&pendingAdmission(task.optJSONObject("automaticResources"))){
                    changed.await();continue;
                }
                if("completed".equals(state)||("blocked".equals(state)&&(task.has("result")||finalDependencyStop(task)))
                    ||"paused".equals(state)||"cancelled".equals(state)){
                    JSONObject result=task.optJSONObject("result");if(result==null)result=new JSONObject().put("state",state)
                        .put("objectiveComplete",false).put("blocked",true).put("blockKind",task.optString("blockKind",task.optString("reason")));
                    return result.put("taskId",id).put("taskState",state);
                }
                if("failed".equals(state))throw new IllegalStateException("native_cognitive_task_failed:"+task.optString("error"));
                changed.await();
            }
        }finally{removeObserver(changed);}
    }
    public JSONObject executeCancellable(JSONObject request,java.util.function.BooleanSupplier cancelled)throws Exception{
        conversationalCancellation.set(cancelled);
        try{
            if("cognition.engineering.edit".equals(operation(request)))
                return ControlNativeActions.editSelectedSource(cognition,request,this::execute);
            return execute(request);
        }finally{conversationalCancellation.remove();}
    }
    void cancelInvocation(String id){signalNative(id);}
    private JSONObject nativeCall(JSONObject request)throws Exception{
        return nativeCall(request,false);
    }
    private JSONObject nativeCall(JSONObject request,boolean authenticatedContinuation)throws Exception{
        // A live canonical accepted microphone receipt is projected only
        // into the actual authenticated native quantum, never its Work or
        // history record, and cannot be revived by checkpoint replay.
        if(authenticatedContinuation){JSONObject acoustic=NativeConversationAcousticSource.current(request);if(acoustic!=null){JSONObject live=new JSONObject();for(java.util.Iterator<String> it=request.keys();it.hasNext();){String key=it.next();live.put(key,request.get(key));}request=live.put("nativeLiveAcousticSource",acoustic);}}
        java.util.function.BooleanSupplier stopped=conversationalCancellation.get();
        if(stopped!=null&&stopped.getAsBoolean())throw new InterruptedException("conversation_cancelled");
        if("cognition.language.authorized_original_dictionary_lookup".equals(operation(request))){
            ControlCognitiveTasks.Execution task=currentExecution.get();if(task!=null)task.checkCancelled();
            JSONObject value=NativeDictionaryAssets.lookup(app,request,()->(stopped!=null&&stopped.getAsBoolean())||Thread.currentThread().isInterrupted());
            if(task!=null)task.checkCancelled();return value;
        }
        String id=request.optString("requestId","");if(id.isEmpty())return authenticatedContinuation?NativeControlKernel.callAuthenticatedContinuation(request):NativeControlKernel.call(request);
        NativeControlKernel.call(new JSONObject().put("operation","foundation.prepare").put("requestId",id));
        try{ControlCognitiveTasks.Execution execution=currentExecution.get();if(execution!=null)execution.checkCancelled();
            java.util.function.BooleanSupplier cancelled=conversationalCancellation.get();if(cancelled!=null&&cancelled.getAsBoolean())throw new InterruptedException("conversation_cancelled");
            return authenticatedContinuation?NativeControlKernel.callAuthenticatedContinuation(request):NativeControlKernel.call(request);}
        finally{try{NativeControlKernel.call(new JSONObject().put("operation","foundation.release").put("requestId",id));}catch(Exception activeOwnsItsSignal){}}
    }
    void recordChatObservation(String taskId,String conversation,AssistantActionRecord observation)throws Exception{
        JSONObject data=observation.data.isEmpty()?null:new JSONObject(observation.data);
        tasks.recordChatObservation(taskId,conversation,observation.appPackage,observation.action,
            observation.requestId,observation.observation,data,observation.evidence());
    }
    private JSONObject executePartnerTask(JSONObject request,ControlCognitiveTasks.Execution execution)throws Exception{
        JSONObject checkpoint=execution.checkpoint(),proposal=request.getJSONObject("proposal");String id=checkpoint.optString("partner_request_id","");
        String pkg=proposal.getString("package"),action=proposal.getString("action");
        JSONObject immediate=null;
        // A crash between saving the conflict and settling the task must not
        // turn a later convenient provider status into proof of its outcome.
        if(!id.isEmpty()&&"conflicting_partner_observations".equals(checkpoint.opt("stage")))
            return conflictingPartnerObservations(pkg,id);
        if(id.isEmpty()){
            id="cognitive-"+execution.taskId();proposal.put("request_id",id);
            execution.checkpoint(checkpoint.put("partner_request_id",id).put("stage","partner_dispatch_started"));
            immediate=AssistantPartnerEvidence.durable(pkg,action,id,execute(request));
            checkpoint.put("submission",immediate);execution.checkpoint(checkpoint);
        }else{
            // The old schema retained raw provider envelopes. Compact any
            // existing private receipt before the next checkpoint, never invoke again.
            for(String key:java.util.List.of("submission","observation")){
                JSONObject old=checkpoint.optJSONObject(key);
                if(old!=null&&!old.has("receipt_bound"))checkpoint.put(key,AssistantPartnerEvidence.durable(pkg,action,id,old));
            }
        }
        for(;;){execution.checkCancelled();
            // Some approved providers complete a read inline and do not implement
            // status afterwards. Its exact invocation receipt is the observation;
            // it is not an independent postcondition for an external action.
            // After a restart a saved receipt never authorizes fresh access.
            JSONObject seen;
            boolean inlineTerminal=immediate!=null&&Boolean.TRUE.equals(immediate.opt("receipt_bound"))&&
                PartnerDispatchPolicy.terminal(immediate.optString("status"));
            if(inlineTerminal&&(!"completed".equals(immediate.opt("status"))||immediate.has("metadata"))){
                seen=immediate;
            }else{
                try{
                    JSONObject checked=AppBridge.operation(app,pkg,id,false);
                    if("receipt_authority_changed".equals(checked.opt("status")))throw new SecurityException();
                    seen=AssistantPartnerEvidence.durable(pkg,action,id,checked);
                    // A read may return its output only via status. If it does
                    // not, preserve the known inline completion, not a local
                    // transport error as a new provider fact.
                    if(inlineTerminal&&("stale_or_conflicting_partner_observation".equals(checked.opt("reason"))||
                            (Boolean.TRUE.equals(seen.opt("receipt_bound"))&&!"completed".equals(seen.opt("status"))&&
                             (Boolean.TRUE.equals(seen.opt("ok"))||PartnerDispatchPolicy.terminal(seen.optString("status")))))){
                        checkpoint.put("stage","conflicting_partner_observations");execution.checkpoint(checkpoint);
                        return conflictingPartnerObservations(pkg,id);
                    }
                    if(inlineTerminal&&(!Boolean.TRUE.equals(seen.opt("receipt_bound"))||!Boolean.TRUE.equals(seen.opt("ok"))))
                        seen=immediate;
                }
                catch(SecurityException changed){
                    return new JSONObject().put("request_id",id).put("package",pkg)
                        .put("objectiveComplete",false).put("blocked",true).put("ok",false)
                        .put("blockKind","awaiting_partner_authority").put("postconditions_independently_verified",false)
                        .put("error","The original partner authorization cannot be verified. No operation was repeated.");
                }
            }
            immediate=null;
            checkpoint.put("observation",seen).put("stage","awaiting_partner_completion");execution.checkpoint(checkpoint);
            String state=seen.getString("status");
            boolean verified=Boolean.TRUE.equals(seen.opt("receipt_bound"));
            boolean finished=verified&&"completed".equals(state)&&Boolean.TRUE.equals(seen.opt("ok"));
            boolean answered=finished&&seen.optJSONObject("metadata")!=null;
            JSONObject report=new JSONObject().put("request_id",id).put("package",pkg).put("observation",seen)
                .put("provider_completed",finished).put("postconditions_independently_verified",false)
                .put("scope",answered?"signed_provider_metadata":"provider_report_only")
                .put("objectiveComplete",answered).put("blocked",!answered);
            if(answered)return report.put("ok",true);
            if(finished)return report.put("ok",true).put("blockKind","awaiting_postcondition_evidence")
                .put("error","The provider finished. A useful output or independently verified postcondition is still missing.");
            if(verified&&PartnerDispatchPolicy.terminal(state))return report.put("ok",false).put("error","The provider reported "+state+".");
            if(!verified||!Boolean.TRUE.equals(seen.opt("ok"))||!java.util.Set.of(
                    "accepted","running","in_progress","queued","paused","cancel_requested").contains(state))
                return report.put("ok",true).put("blockKind","awaiting_provider_observation")
                    .put("error","The original request needs reconciliation; it will not be replayed automatically.");
            Thread.sleep(1000);
        }
    }
    private static JSONObject conflictingPartnerObservations(String pkg,String id)throws Exception{
        return new JSONObject().put("request_id",id).put("package",pkg)
            .put("objectiveComplete",false).put("blocked",true).put("ok",false).put("provider_completed",false)
            .put("blockKind","conflicting_partner_observations").put("postconditions_independently_verified",false)
            .put("error","The partner returned conflicting reports. Review the original operation before taking another action.");
    }
    /** Explicitly reviewed owner statement/correction becomes a reusable
     * attributed project source, not a copied private conversation context.
     * The shared native document-acquisition path derives its claims; new
     * project chats (including canonical Elysium dialogue) can use them
     * together with prior retained project sources. */
    JSONObject retainOriginalProjectStatement(String project,String conversation,String messageId,String expectedSha)throws Exception{
        if(project==null||project.isBlank()||conversation==null||conversation.isBlank()||messageId==null||messageId.isBlank()||!NexusLibraryProtocol.sha(expectedSha))
            throw new SecurityException("Exact original project statement selection required.");
        AssistantConversation original=ControlAssistantMemory.loadConversation(app,conversation);
        if(!project.equals(original.project))throw new SecurityException("Original statement project changed.");
        AssistantConversation.Message selected=null;
        for(AssistantConversation.Message m:original.messages)if(messageId.equals(m.id)){if(selected!=null)throw new SecurityException("Ambiguous original statement identity.");selected=m;}
        if(selected==null||!"user".equals(selected.role)||selected.text==null||selected.text.isBlank()||selected.text.length()>8192||
            !selected.sourceId.isEmpty()||selected.reviewedSources!=null||selected.visual||!sha256(selected.text).equals(expectedSha))
            throw new SecurityException("Exact original plain-text owner statement changed.");
        String uri="asterion-owner-project://statement/"+java.net.URLEncoder.encode(conversation,StandardCharsets.UTF_8.name())+"/"+java.net.URLEncoder.encode(messageId,StandardCharsets.UTF_8.name());
        JSONObject request=new JSONObject().put("operation","source.acquire").put("project",project).put("retention","project")
            .put("title","Owner project statement").put("uri",uri).put("revision",expectedSha).put("sha256",expectedSha).put("language","auto")
            .put("content",selected.text).put("analyze_source",true);
        return acquireSource(request).put("originalOwnerStatementExplicitlySharedInProject",true)
            .put("rawOtherConversationContextCopied",false).put("actualNativeMeaningRequiresSourceAcquisition",true)
            .put("olderConflictingClaimsNotSilentlyDeleted",true).put("externalEffectsAuthorized",false);
    }
    /** Reopen the exact settled owner-selected Work material, not a
     * surrounding conversation, another project or a mutable draft. The
     * caller still validates the generated source manifest and eligibility. */
    JSONObject reviewGeneratedWorkSnapshot(String taskId,String digest,String project,String conversation)throws Exception{
        if(!generatedWorkSnapshotCurrent(taskId,digest,project,conversation))throw new SecurityException("Original generated Work result changed");
        JSONObject row=tasks.task(taskId),request=row.getJSONObject("request"),result=row.getJSONObject("result");
        if(!project.equals(request.optString("project","General"))||!conversation.equals(request.optString("conversation_id",""))||
            !digest.equals(ControlCognitiveTasks.requestSha256(result))||!generatedWorkSnapshotCurrent(taskId,digest,project,conversation))
            throw new SecurityException("Original generated Work scope changed");
        return result;
    }
    boolean generatedWorkSnapshotCurrent(String taskId,String digest,String project,String conversation){
        return taskId!=null&&!taskId.isBlank()&&NexusLibraryProtocol.sha(digest)&&project!=null&&!project.isBlank()&&!"*".equals(project)&&
            conversation!=null&&tasks.reviewedResultCurrent(taskId,digest,project,conversation);
    }
    JSONObject retainRepositoryFile(String project,String repository,String revision,String path,String original,String digest)throws Exception{
        if(project==null||project.isBlank()||repository==null||repository.isBlank()||revision==null||revision.isBlank()||path==null||path.isBlank()||original==null||digest==null||!digest.matches("[a-f0-9]{64}"))
            throw new IllegalArgumentException("Exact repository source identity required");
        String uri="asterion-repository://snapshot/"+java.net.URLEncoder.encode(repository,StandardCharsets.UTF_8.name())+"/"+java.net.URLEncoder.encode(revision,StandardCharsets.UTF_8.name())+"/"+java.net.URLEncoder.encode(path,StandardCharsets.UTF_8.name());
        return acquireSource(new JSONObject().put("operation","source.acquire").put("project",project).put("retention","project")
            .put("title",path).put("uri",uri).put("revision",revision).put("sha256",digest)
            .put("content",original).put("analyze_source",false),true);
    }
    private JSONObject acquireSource(JSONObject request)throws Exception{return acquireSource(request,false);}
    private JSONObject acquireSource(JSONObject request,boolean exactRepositoryFile)throws Exception{
        String content=request.optString("content",request.optString("text",""));if(content.isEmpty()&&!exactRepositoryFile)throw new IllegalArgumentException("source_content_required");
        String digest=sha256(content),expected=request.optString("sha256","");if(!expected.isEmpty()&&!expected.equals(digest))throw new SecurityException("source_digest_changed");
        String project=request.optString("project","General"),retention=request.optString("retention","conversation");boolean independent=retention.equals("project");
        String conversation=request.optString("conversation_id",request.optString("conversationId","workspace"));
        String id="acquired:"+sha256(canonical(new JSONArray().put(project).put(independent?"":conversation)
            .put(request.optString("uri","")).put(request.optString("revision",digest)).put(digest)));
        if(cognition.evidenceMetadata().getJSONObject("tombstones").has("source:"+sha256(id)))id="acquired:"+UUID.randomUUID();
        String scope=independent?"project:"+project:"conversation:"+conversation;
        JSONObject source=new JSONObject().put("id",id).put("kind",independent?"project":"conversation").put("project",project).put("conversation_id",independent?"":conversation)
            .put("text",content).put("sha256",digest).put("uri",request.optString("uri","")).put("revision",request.optString("revision",digest));
        JSONObject receipt=cognition.apply("source.put",source,scope);
        if(!content.isEmpty())cognition.apply("memory.put",new JSONObject().put("project",project).put("subject",request.optString("title","Imported source")).put("predicate","source_passage")
            .put("sourceSpan",new JSONObject().put("source_id",id).put("start",0).put("end",content.length())).put("epistemic","observation")
            .put("source_ids",new JSONArray().put(id)).put("importance",.65),scope);
        JSONObject result=new JSONObject().put("source_id",id).put("sha256",digest).put("retention",retention).put("receipt",receipt)
            .put("understanding","exact source retained; inferred semantics require separate evidence");
        String language=request.optString("language","text");
        if("text".equals(language)||language.isEmpty()){
            String detected=SourceStructureLookup.language(request.optString("title",""));
            if(!detected.isEmpty())language=detected;
        }
        if(ControlCorpusAcquisition.resemblesCorpus(content)){
            result.put("analysis_status","owner_corpus_retained").put("understanding","Exact annotated corpus retained; select fit and independent selection sources explicitly in Native work.");
        }else if(NativeControlKernel.available()&&request.optBoolean("analyze_source",true)&&
            ("text".equals(language)||"auto".equals(language)||language.matches("[a-z]{2,3}"))&&
            !java.util.Set.of("cpp","c").contains(language)){
            try{
                JSONObject acquisition=ControlDocumentAcquisition.request(id,project,independent?"":conversation,
                    source.getString("revision"),digest,content.getBytes(StandardCharsets.UTF_8).length,language);
                String task=queueDocumentAcquisition(acquisition);
                result.put("analysis_status","native_document_acquisition").put("analysis_task_id",task);
            }catch(InterruptedException stopped){throw stopped;}
            catch(Exception unavailable){
                String reason=unavailable.getMessage();
                result.put("analysis_status","native_document_acquisition_unavailable")
                    .put("analysis_reason",reason!=null&&reason.matches("[a-z_]{1,100}")?reason:unavailable.getClass().getSimpleName());
            }
        }else if(NativeControlKernel.available()&&request.optBoolean("analyze_source",true)){
            JSONObject analysisRequest=new JSONObject().put("operation","reasoning.analyze_source").put("files",new JSONArray().put(new JSONObject().put("source",content)
                .put("language",language).put("path",request.optString("title","source")).put("revision",request.optString("revision",digest))));
            if(request.has("requestId"))analysisRequest.put("requestId",request.getString("requestId"));if(request.has("memory_bytes"))analysisRequest.put("memory_bytes",request.getLong("memory_bytes"));
            try{JSONObject analysis=nativeCall(analysisRequest);result.put("analysis",analysis);
                cognition.apply("memory.put",new JSONObject().put("project",project).put("subject",id).put("predicate","source_structure").put("value",analysis).put("text",analysis.toString())
                    .put("epistemic","inference").put("source_ids",new JSONArray().put(id)).put("importance",.7),scope);
            }catch(InterruptedException stopped){throw stopped;}catch(Exception unavailable){result.put("analysis_status","unavailable_for_this_source");}
        }
        changed();return result;
    }
    private synchronized String queueDocumentAcquisition(JSONObject request)throws Exception{
        String id="document-acquire:"+sha256(canonical(new JSONArray().put(request.getString("sourceRoot"))
            .put(request.getString("sourceSha256")).put(request.optString("language","auto"))));
        JSONObject existing=null;
        try{existing=tasks.task(id);}catch(IllegalArgumentException absent){
            if(!"unknown_task".equals(absent.getMessage())&&!"task_not_found".equals(absent.getMessage()))throw absent;
        }
        if(existing!=null){
            JSONObject saved=existing.getJSONObject("request");
            if(!ControlDocumentAcquisition.retained(saved)||!request.getString("sourceRoot").equals(saved.opt("sourceRoot"))||
                !request.getString("sourceRevision").equals(saved.opt("sourceRevision"))||
                !request.getString("sourceSha256").equals(saved.opt("sourceSha256"))||
                !request.getString("project").equals(saved.opt("project"))||
                request.getLong("sourceBytes")!=saved.optLong("sourceBytes",-1)||
                !request.optString("language","auto").equals(saved.optString("language","auto"))||
                !request.optString("conversation_id","").equals(saved.optString("conversation_id","")))
                throw new SecurityException("document_acquisition_identity_conflict");
            return id;
        }
        return submit(new JSONObject().put("id",id).put("objective","Interpret selected source as conditional evidence")
            .put("foreground",false).put("request",request));
    }
    private JSONObject observeScreen()throws Exception{
        // A sample is returned only to this immediate interaction. Neither the
        // hierarchy nor the pixels are durable Knowledge or a worker receipt.
        JSONObject observed=ControlScreenContext.observe();
        java.util.function.BooleanSupplier cancelled=conversationalCancellation.get();
        if(cancelled!=null&&cancelled.getAsBoolean())throw new InterruptedException("conversation_cancelled");
        return observed;
    }
    private JSONObject observePresence(JSONObject request)throws Exception{
        JSONObject value=new JSONObject();for(String field:new String[]{"gesture","horizontal","vertical","scale","quiet","visible"})if(request.has(field))value.put(field,request.get(field));
        String sourceId="control:local-presence-host";
        cognition.apply("source.put",new JSONObject().put("id",sourceId).put("kind","device").put("project","Control")
            .put("text","Local Control touch and visibility observations; no sensor or action authority is transferred."),"device:control");
        JSONObject all=cognition.evidenceMetadata().getJSONObject("records");JSONArray supersedes=new JSONArray();
        for(java.util.Iterator<String> it=all.keys();it.hasNext();){JSONObject row=all.getJSONObject(it.next());
            if(row.optString("subject").equals("Elysium")&&row.optString("predicate").equals("embodiment_state")&&row.optBoolean("active",true))supersedes.put(row.getString("id"));}
        JSONObject receipt=cognition.apply("world.observe",new JSONObject().put("subject","Elysium").put("predicate","embodiment_state").put("project","Control")
            .put("value",value).put("epistemic","observation").put("supersedes",supersedes).put("source_ids",new JSONArray().put(sourceId)),"device:control");changed();return receipt;
    }

    JSONObject selectPresenceInitiative(JSONObject request)throws Exception{
        if(!"cognition.presence.initiative".equals(request.optString("operation")))throw new SecurityException("exact_local_presence_deliberation_required");
        return nativeCall(request);
    }
    JSONObject selectPresenceReflection(JSONObject request)throws Exception{
        if(!"cognition.presence.reflect".equals(request.optString("operation")))throw new SecurityException("exact_local_presence_reflection_required");
        return nativeCall(request);
    }
    /** An explicit review/dismiss gesture, linked to the exact original
     * computation experience. No retained feedback without surviving
     * backing, and no mood or owner satisfaction inferred from the gesture. */
    synchronized void recordInitiativeFeedback(ElysiumInitiative.Proposal proposal,boolean opened)throws Exception{
        JSONObject work=tasks.snapshot();
        if(proposal==null||!proposal.current(work))throw new SecurityException("withdrawn_presence_proposal");
        JSONObject task=work.getJSONArray("tasks").getJSONObject(proposal.index()),result=task.getJSONObject("result");
        JSONObject request=task.optJSONObject("request");if(request==null)return;
        String operation=task.getString("operation"),project=ElysiumInitiative.project(task);
        String conversation=request.optString("conversation_id",request.optString("conversationId",""));
        String actualDigest=sha256(result.toString());
        String originalSource="task-result:"+sha256(project)+":"+operation+":"+actualDigest+(conversation.isEmpty()?"":":"+conversation);
        String event="experience:"+sha256(originalSource),scope=conversation.isEmpty()?"task:"+originalSource:"conversation:"+conversation;
        JSONObject records=cognition.evidenceMetadata().getJSONObject("records"),backing=records.optJSONObject(event);
        if(backing==null||!backing.optBoolean("active",true)||!"experience".equals(backing.optString("category"))||
            !"computation_executed".equals(backing.optString("predicate"))||!operation.equals(backing.optString("value"))||
            !project.equals(backing.optString("project"))||!scope.equals(backing.optString("scope")))return;
        String id="presence-review:"+sha256(proposal.id()+"\n"+proposal.digest());
        if(records.has(id))return; // exact result has only one initial review observation
        JSONObject value=new JSONObject().put("taskId",proposal.id()).put("resultDigest",proposal.digest()).put("project",project)
            .put("operation",operation).put("status",task.getString("status")).put("opened",opened);
        cognition.apply("world.observe",new JSONObject().put("id",id).put("subject","Elysium").put("predicate","initiative_review_feedback")
            .put("project",project).put("value",value).put("epistemic","observation").put("record_ids",new JSONArray().put(event)),scope);
        changed();
    }
    private String skillKey(JSONObject request)throws Exception{return sha256(canonical(new JSONArray().put(request.optString("project","General")).put(request.optString("skill_id","primary"))));}
    private File skillWorkspace(JSONObject request)throws Exception{
        String conversation=request.optString("conversation_id","");
        File parent=new File(evolutionRoot,conversation.isEmpty()?"independent":"conversation-"+sha256(conversation));
        File selected=new File(new File(parent,skillKey(request)),sha256(request.optString("source_generation","initial")));
        if(!selected.isDirectory()&&!selected.mkdirs())throw new java.io.IOException("skill_workspace_unavailable");return selected;
    }
    private JSONObject constructCompetence(JSONObject request,ControlCognitiveTasks.Execution execution)throws Exception{
        JSONObject checkpoint=execution.checkpoint(),synthesis=checkpoint.optJSONObject("synthesis");
        if(synthesis==null){execution.checkCancelled();synthesis=nativeCall(new JSONObject(request.toString()).put("operation","reasoning.synthesize"));
            checkpoint.put("stage","constructed").put("synthesis",synthesis);execution.checkpoint(checkpoint);}
        JSONObject verification=synthesis.optJSONObject("verification");
        if(verification==null||!verification.optBoolean("validation_passed",false))return new JSONObject().put("status","qualification_blocked").put("synthesis",synthesis)
            .put("reason","Independent validation must pass before retaining an operational competence").put("competence_acquired",false);
        JSONObject evolution=checkpoint.optJSONObject("evolution");
        if(evolution==null&&synthesis.optBoolean("evolution_compatible",false)){
            execution.checkCancelled();JSONObject candidate=checkpoint.optJSONObject("evolution_request");
            if(candidate==null){String generationId=sha256(synthesis.getString("source_sha256")+"\n"+canonical(request.getJSONObject("domain")));
                checkpoint.put("source_generation",generationId);
                JSONObject generation=new JSONObject(request.toString()).put("source_generation",generationId);
                JSONObject inspect=NativeControlKernel.call(new JSONObject().put("operation","evolution.inspect").put("workspace",skillWorkspace(generation).getCanonicalPath()));
                candidate=new JSONObject().put("operation",inspect.optString("current","").isEmpty()?"evolution.optimize":"evolution.verify_current")
                    .put("workspace",skillWorkspace(generation).getCanonicalPath()).put("expression",synthesis.getJSONObject("expression"))
                    .put("domain",request.getJSONObject("domain")).put("expectedCurrent",inspect.optString("current",""));checkpoint.put("evolution_request",candidate);execution.checkpoint(checkpoint);}
            candidate.put("requestId",request.getString("requestId")).put("memory_bytes",request.optLong("memory_bytes"));evolution=nativeCall(candidate);
            checkpoint.put("stage","experiment_completed").put("evolution",evolution);execution.checkpoint(checkpoint);
        }
        String project=request.optString("project","General"),source=synthesis.getString("source"),conversation=request.optString("conversation_id","");
        String id="constructed:"+sha256(project)+":"+synthesis.getString("source_sha256"),scope=conversation.isEmpty()?"task:"+execution.taskId():"conversation:"+conversation;
        JSONObject retained=new JSONObject().put("id",id+(conversation.isEmpty()?"":":"+conversation)).put("project",project).put("text",source)
            .put("kind",conversation.isEmpty()?"knowledge":"conversation").put("revision",synthesis.getString("package_revision"));
        if(conversation.isEmpty())retained.put("independently_retained",true).put("retention_authority","explicit-native-construction-task:"+execution.taskId());else retained.put("conversation_id",conversation);
        JSONObject prior=cognition.sourceSnapshot(retained.getString("id"));
        if(prior!=null){
            if(!source.equals(prior.optString("text"))||!project.equals(prior.optString("project")))throw new SecurityException("constructed_source_identity_changed");
            retained=prior;
        }
        JSONObject receipt=cognition.apply("source.put",retained,scope);
        cognition.apply("memory.put",new JSONObject().put("project",project).put("subject",request.optString("skill_id","Constructed mechanism")).put("predicate","native_executable_source")
            .put("sourceSpan",new JSONObject().put("source_id",retained.getString("id")).put("start",0).put("end",source.length())).put("epistemic","observation").put("source_ids",new JSONArray().put(retained.getString("id"))),scope);
        JSONObject invocation=null;
        String executable=qualifiedExecutableRevision(evolution,request.optJSONObject("domain"));
        if(!executable.isEmpty()){
            invocation=new JSONObject().put("operation","evolution.invoke").put("skill_id",request.optString("skill_id","primary"))
                .put("project",project).put("source_generation",checkpoint.getString("source_generation")).put("domain",request.getJSONObject("domain"))
                .put("expectedRevision",executable).put("qualificationSchema",ControlNativeCognition.EXECUTABLE_QUALIFICATION)
                .put("variables",request.optJSONArray("variables"));
            if(!conversation.isEmpty())invocation.put("conversation_id",conversation);
            cognition.apply("memory.put",new JSONObject().put("project",project).put("subject",request.optString("skill_id","Constructed mechanism"))
                .put("predicate",ControlNativeCognition.RETAINED_EXECUTABLE).put("value",invocation).put("epistemic","observation")
                .put("source_ids",new JSONArray().put(retained.getString("id"))),scope);
        }
        return new JSONObject().put("status",invocation!=null?"validated_scoped_mechanism":
                evolution==null?"validated_source_only":"retained_evolution_unqualified")
            .put("competence_acquired",invocation!=null).put("synthesis",synthesis)
            .put("evolution",evolution==null?JSONObject.NULL:evolution).put("knowledge_receipt",receipt).put("invocation",invocation==null?JSONObject.NULL:invocation)
            .put("scope","Example-constrained integer expression; passed withheld observations. General language, engineering and generalization remain unqualified.");
    }
    private static String qualifiedExecutableRevision(JSONObject receipt,JSONObject domain)throws Exception{
        if(receipt==null||domain==null||Boolean.FALSE.equals(receipt.opt("ok")))return "";
        JSONObject artifact=receipt.optJSONObject("artifact");
        Object current=receipt.opt("current");
        if(!(current instanceof String revision)||!revision.matches("[0-9a-f]{64}")||artifact==null
            ||!"asterion-native-executable".equals(artifact.opt("kind"))||!"ControlCandidate/apply".equals(artifact.opt("entrypoint"))
            ||!revision.equals(artifact.opt("revision"))||!(artifact.opt("sha256") instanceof String digest)||!digest.matches("[0-9a-f]{64}")
            ||artifact.optJSONObject("domain")==null||!canonical(domain).equals(canonical(artifact.getJSONObject("domain"))))return "";
        if(Boolean.TRUE.equals(receipt.opt("reused"))){
            return Boolean.TRUE.equals(receipt.opt("verified"))&&Boolean.TRUE.equals(receipt.opt("equivalent"))
                &&Boolean.TRUE.equals(receipt.opt("exactDomainVerified"))&&Boolean.TRUE.equals(receipt.opt("packageIntegrityVerified"))
                &&revision.equals(receipt.opt("verifiedRevision"))&&receipt.optLong("checkedInputs",0)>0?revision:"";
        }
        JSONObject checks=receipt.optJSONObject("independentChecks");
        return checks!=null&&Boolean.TRUE.equals(checks.opt("exactProgramEquivalence"))
            &&Boolean.TRUE.equals(checks.opt("safeIntermediateDomain"))&&checks.optLong("retainedAndBoundaryCases",0)>0?revision:"";
    }
    /** A history-enabled delivered selected goal is an actual new shared
     * experience only when its original local Work result witnesses remain
     * current. Repeated display of the same observations does not reinforce
     * affect, and no prompt/document body is duplicated. */
    synchronized String recordReviewedSelectedGoalExperience(String project,String conversation,String reply,JSONObject result,JSONObject history,long elapsed)throws Exception{
        if(!ControlCognitivePresentation.verifiedObservedSelectedGoal(result)||history==null)return "";
        String receiptDigest=history.getString("digest");
        JSONObject retained=ControlReviewedContinuation.validate(history,project,conversation,reply);
        if(retained==null||!ControlAssistantMemory.reviewedContinuationCurrent(app,project,conversation,reply,receiptDigest))return "";
        JSONObject actualContext=new JSONObject(result.getJSONObject("context").toString());actualContext.remove("model");
        if(!ControlCognitiveTasks.requestSha256(actualContext).equals(ControlCognitiveTasks.requestSha256(retained.getJSONObject("context"))))
            throw new SecurityException("reviewed_goal_experience_context_changed");
        JSONArray pins=retained.getJSONObject("pins").getJSONArray("work"),observations=result.getJSONObject("answers").getJSONArray("observations");
        java.util.HashMap<String,JSONObject> byRoot=new java.util.HashMap<>();
        for(int i=0;i<pins.length();i++){
            JSONObject pin=pins.getJSONObject(i);String root=verifiedGoalWorkRoot(pin,project,conversation);
            if(byRoot.put(root,pin)!=null)throw new SecurityException("duplicate_reviewed_goal_experience_witness");
        }
        java.util.TreeSet<String> exactRoots=new java.util.TreeSet<>();JSONArray originalPins=new JSONArray();
        java.util.HashSet<String> admittedRoots=new java.util.HashSet<>();
        for(int i=0;i<observations.length();i++){
            JSONObject observed=observations.getJSONObject(i),atom=observed.getJSONObject("atom");
            // This appraisal lane concerns actual local Work outcomes.
            // Other modalities retain their own specialist observation proof.
            if(!"local_work_reported_state".equals(atom.opt("predicate"))||!Boolean.FALSE.equals(atom.opt("negative")))return "";
            JSONArray roots=observed.getJSONArray("sourceRoots");
            for(int j=0;j<roots.length();j++){
                String root=roots.getString(j);JSONObject pin=byRoot.get(root);if(pin==null)return "";
                var witness=reviewedWork(project,conversation,pin.getString("taskId"),pin.getString("resultDigest"));
                if(!"reviewed-local-work-result".equals(witness.evidence().opt("kind"))||!witness.lease().current())return "";
                boolean exact=false;JSONArray facts=witness.evidence().getJSONArray("facts");
                for(int k=0;k<facts.length();k++){
                    JSONObject fact=facts.getJSONObject(k);
                    if("observed".equals(fact.opt("epistemic"))&&ControlCognitiveTasks.requestSha256(atom).equals(ControlCognitiveTasks.requestSha256(fact.getJSONObject("atom"))))exact=true;
                }
                if(!exact)return "";
                exactRoots.add(root);if(admittedRoots.add(root))originalPins.put(pin);
            }
        }
        if(exactRoots.isEmpty())return "";
        JSONObject backing=reviewedGoalWorkBacking(project,conversation,originalPins);
        JSONArray sourceIds=backing.getJSONArray("source_ids"),recordIds=backing.getJSONArray("record_ids");
        if(sourceIds.length()==0&&recordIds.length()==0)return "";
        if(!ControlAssistantMemory.reviewedContinuationCurrent(app,project,conversation,reply,receiptDigest))return "";
        String event="reviewed-goal-experience:"+sha256(conversation+"\n"+ControlCognitiveTasks.requestSha256(new JSONObject()
            .put("goal",result.getJSONObject("meaning").getJSONArray("atoms")).put("workRoots",new JSONArray(exactRoots))));
        JSONObject records=cognition.evidenceMetadata().getJSONObject("records");
        if(records.has(event))return event;
        JSONObject verified=new JSONObject(result.toString()).put("reviewedGoalObservationVerified",true);
        ControlAffect.EventAppraisal appraisal=ControlAffect.appraise(ControlNativeCognition.OPERATION,verified,records,elapsed,true);
        cognition.apply("experience",new JSONObject().put("id",event).put("project",project).put("subject","Control")
            .put("predicate","selected_goal_observed").put("value","reviewed-local-work-outcome").put("source_ids",sourceIds).put("record_ids",recordIds)
            .put("epistemic","observation").put("elapsed_ms",elapsed).put("completion_observed",true).put("objective_completion_observed",true)
            .put("overall_project_completion_established",false).put("topic",appraisal.topic()).put("appraisal",appraisal.dimensions()),"conversation:"+conversation);
        changed();return event;
    }
    private void recordExperience(String operation,JSONObject result,JSONObject request,long elapsed,boolean completed){
        try{String project=request.optString("project","General"),conversation=request.optString("conversation_id",request.optString("conversationId",""));
            if(!conversation.isEmpty()&&!ControlAssistantPreferences.reuseHistory(app))return;
            ControlCognitiveTasks.Execution running=currentExecution.get();
            String originalRequestPin=running==null?ControlCognitiveTasks.requestSha256(request):running.requestSha256();
            String digest=sha256(result.toString()),id="task-result:"+sha256(project)+":"+operation+":"+digest+":"+originalRequestPin+(conversation.isEmpty()?"":":"+conversation),event="experience:"+sha256(id);
            if(cognition.evidenceMetadata().getJSONObject("records").has(event))return;
            String scope=conversation.isEmpty()?"task:"+id:"conversation:"+conversation;
            JSONArray evidence=new JSONArray(),recordEvidence=new JSONArray();String nativeContext="";
            if(operation.equals(ControlNativeCognition.OPERATION)){
                JSONObject context=result.optJSONObject("context");
                if(context!=null){evidence=new JSONArray(context.getJSONArray("sourceDependencies").toString());nativeContext=result.optString("contextRecordId","");
                    JSONObject discourse=context.optJSONObject("discourse");
                    if(discourse!=null&&discourse.optJSONArray("record_ids")!=null)recordEvidence=new JSONArray(discourse.getJSONArray("record_ids").toString());
                    JSONArray projectRecords=ControlProjectKnowledge.recordIds(context.optJSONArray("projectKnowledgePins"));
                    for(int i=0;i<projectRecords.length();i++)recordEvidence.put(projectRecords.getString(i));}
                else{String utterance=ControlNativeCognition.sourceIdentity(request);if(cognition.sourceSnapshot(utterance)!=null)evidence.put(utterance);}
            }else if(operation.startsWith("cognition.")||grounded(operation)){
                JSONObject provenance=ControlNativeCognition.evidenceDependencies(cognition.evidenceMetadata(),request,result,running==null?null:running.checkpoint());
                evidence=provenance.getJSONArray("source_ids");recordEvidence=provenance.getJSONArray("record_ids");
            }
            if(evidence.length()==0){
                JSONObject source=new JSONObject().put("id",id).put("kind",conversation.isEmpty()?"task":"conversation").put("project",project)
                    .put("text","Executed "+operation+"; output SHA-256 "+digest+"; returned successfully: "+completed);
                if(!conversation.isEmpty())source.put("conversation_id",conversation);cognition.apply("source.put",source,scope);evidence.put(id);
            }
            // Appraise actual typed outcomes, not a generic successful return.
            // The one shared, source-revocable experience store supplies all
            // Elysium manifestations, including native Work and Chat.
            ControlObjectiveOutcome.View outcome=ControlObjectiveOutcome.inspect(result);
            boolean objectiveComplete=completed&&(outcome.present()?outcome.valid()&&outcome.objectiveComplete():Boolean.TRUE.equals(result.opt("objectiveComplete")));
            String blockKind=result.optString("blockKind","");
            JSONObject interaction=ControlObjectiveOutcome.interaction(result),typed=interaction==null?null:interaction.optJSONObject("objectiveOutcome");
            JSONObject gap=typed==null?null:typed.optJSONObject("actualCapabilityGap");
            JSONObject dimensions=gap==null?null:gap.optJSONObject("actualObservedFinalObjectiveDimensions");
            boolean deferred=outcome.valid()&&(outcome.suspended()||outcome.awaitingAction())||
                dimensions!=null&&Boolean.TRUE.equals(dimensions.opt("actualMechanismOutcomeFeedbackDeferred"))||
                Set.of("reasoning_resource","resource-admission","native-profile").contains(blockKind);
            String observation=deferred?"deferred-computation-or-review":objectiveComplete?"verified-objective-completion":
                completed?"returned-without-objective-completion":"native-invocation-failed";
            // Store only the original task/result identity and a bounded
            // observed diagnosis. Full source and repair evidence remains
            // in the source-revocable original task, not duplicated here.
            JSONObject diagnostic=new JSONObject().put("schema","asterion.control.observed-task-experience/1")
                .put("originalRequestSha256",originalRequestPin).put("originalResultSha256",digest)
                .put("originalTaskId",running==null?JSONObject.NULL:running.taskId())
                .put("observation",observation).put("blockKind",blockKind)
                .put("originalOutcomeSha256",typed==null?JSONObject.NULL:ControlCognitiveTasks.requestSha256(typed))
                .put("actualNativeReturnObserved",completed).put("actualCompetenceFailureEstablished",false)
                .put("actualObjectiveOutcomeObserved",!deferred).put("externalEffectsAuthorized",false);
            ControlAffect.EventAppraisal appraisal=ControlAffect.appraise(operation,result,cognition.evidenceMetadata().getJSONObject("records"),elapsed,completed);
            cognition.apply("experience",new JSONObject().put("id",event).put("project",project).put("subject","Control").put("predicate","computation_executed").put("value",operation)
                .put("source_ids",evidence).put("record_ids",recordEvidence).put("epistemic","observation").put("elapsed_ms",elapsed).put("completion_observed",completed&&!deferred).put("objective_completion_observed",objectiveComplete)
                .put("actual_observed_task_experience",diagnostic)
                .put("meaningful_answer_observed",outcome.present()&&outcome.valid()&&outcome.meaningful())
                .put("objective_fulfillment_state",outcome.present()&&outcome.valid()?outcome.fulfillment():objectiveComplete?"complete":"unresolved")
                .put("verified_external_effect_observed",outcome.present()&&outcome.valid()&&outcome.verifiedExternalEffect())
                .put("independently_demonstrated_competence_observed",outcome.present()&&outcome.valid()&&outcome.independentCompetence())
                .put("successful_transfer_observed",outcome.present()&&outcome.valid()&&outcome.transfer())
                .put("native_origin",ControlNativeCognition.SCHEMA).put("native_context_record",nativeContext).put("native_evidence_records",recordEvidence)
                .put("topic",appraisal.topic()).put("appraisal",appraisal.dimensions()),scope);
        }catch(Exception unavailable){persistenceIssue="A computational result could not be linked to durable experience";}
    }
    synchronized JSONObject forgetConversation(String id)throws Exception{
        if(id==null||id.isBlank())throw new IllegalArgumentException("conversation_id_required");
        reviewedGoalOffers.keySet().removeIf(scope->id.equals(scope.conversation()));
        android.content.SharedPreferences journal=app.getSharedPreferences("native_cognition_lifecycle",Context.MODE_PRIVATE);
        String intent="delete:"+id,key="delete-conversation-evidence:"+id,recoveryRoot="conversation:"+sha256(id);
        Set<String> ids=new LinkedHashSet<>(),deleted=new LinkedHashSet<>(),awaiting=new LinkedHashSet<>();
        addEvidenceIdentities(ids,new JSONArray(journal.getString(key,"[]")));retainDeletionEvidence(journal,intent,key,ids);
        JSONObject workReceipt=tasks.discardConversation(id);addEvidenceIdentities(deleted,workReceipt.getJSONArray("deletedTasks"));
        addEvidenceIdentities(awaiting,workReceipt.getJSONArray("awaitingWorkers"));
        for(String task:awaiting){String invocation=nativeCalls.get(task);if(invocation!=null)signalNative(invocation);}
        final JSONObject[] evidenceWork={discardTaskEvidence(ids,recoveryRoot,deleted)};
        JSONObject receipt=cognition.deleteConversation(id,(removedSources,removedRecords)->{
            addEvidenceIdentities(ids,removedSources);addEvidenceIdentities(ids,removedRecords);
            retainDeletionEvidence(journal,intent,key,ids);evidenceWork[0]=discardTaskEvidence(ids,recoveryRoot,deleted);
        });
        addEvidenceIdentities(awaiting,evidenceWork[0].getJSONArray("awaitingWorkers"));
        revokeReviewedHistory(ids,deleted,awaiting);
        workReceipt.put("deletedTasks",new JSONArray(deleted)).put("awaitingWorkers",new JSONArray(awaiting))
            .put("complete",awaiting.isEmpty()).put("evidence_deletion",evidenceWork[0]);
        if(awaiting.isEmpty())erasePrivateTree(new File(evolutionRoot,"conversation-"+sha256(id)));
        changed();return receipt.put("task_deletion",workReceipt);
    }
    private static void addEvidenceIdentities(Set<String> identities,JSONArray values)throws Exception{
        for(int i=0;i<values.length();i++){String id=values.getString(i);
            if(id.isBlank())throw new IllegalArgumentException("deletion_requires_exact_id");identities.add(id);}
    }
    private static Set<String> deletionEvidence(android.content.SharedPreferences journal,String key,String root)throws Exception{
        if(root==null||root.isBlank())throw new IllegalArgumentException("deletion_requires_exact_id");
        Set<String> ids=new LinkedHashSet<>();ids.add(root);
        addEvidenceIdentities(ids,new JSONArray(journal.getString(key,"[]")));return ids;
    }
    private static void retainDeletionEvidence(android.content.SharedPreferences journal,String intent,String key,Set<String> ids)throws Exception{
        if(!journal.edit().putBoolean(intent,true).putString(key,new JSONArray(ids).toString()).commit())
            throw new java.io.IOException("evidence_deletion_intent_not_durable");
    }
    private JSONObject discardTaskEvidence(Set<String> ids,String root,Set<String> deleted)throws Exception{
        Set<String> awaiting=new LinkedHashSet<>();
        for(String id:ids){JSONObject receipt=tasks.discardSource(id,root);
            addEvidenceIdentities(deleted,receipt.getJSONArray("deletedTasks"));addEvidenceIdentities(awaiting,receipt.getJSONArray("awaitingWorkers"));}
        for(String id:awaiting){String invocation=nativeCalls.get(id);if(invocation!=null)signalNative(invocation);}
        return new JSONObject().put("ok",true).put("sourceId",root).put("evidenceIds",new JSONArray(ids))
            .put("deletedTasks",new JSONArray(deleted)).put("awaitingWorkers",new JSONArray(awaiting)).put("complete",awaiting.isEmpty());
    }
    private void revokeReviewedHistory(Set<String> ids,Set<String> tasks,Set<String> awaiting)throws Exception{
        Set<String> all=new LinkedHashSet<>(ids);all.addAll(tasks);all.addAll(awaiting);
        if(!all.isEmpty())ControlAssistantMemory.revokeReviewedContinuations(app,all);
    }
    private synchronized JSONObject forgetSource(String id)throws Exception{
        android.content.SharedPreferences journal=app.getSharedPreferences("native_cognition_lifecycle",Context.MODE_PRIVATE);
        String intent="delete-source:"+id,key="delete-source-evidence:"+id;
        Set<String> ids=deletionEvidence(journal,key,id),deleted=new LinkedHashSet<>();retainDeletionEvidence(journal,intent,key,ids);
        final JSONObject[] work={discardTaskEvidence(ids,id,deleted)};
        JSONObject result=cognition.deleteSource(id,(removedSources,removedRecords)->{
            // The Store supplies its actual least-grounded removal set while
            // ancestry still exists. Independent support paths are preserved.
            addEvidenceIdentities(ids,removedSources);addEvidenceIdentities(ids,removedRecords);retainDeletionEvidence(journal,intent,key,ids);
            work[0]=discardTaskEvidence(ids,id,deleted);
        }).put("task_deletion",work[0]);
        Set<String> awaiting=new LinkedHashSet<>();addEvidenceIdentities(awaiting,work[0].getJSONArray("awaitingWorkers"));
        revokeReviewedHistory(ids,deleted,awaiting);changed();
        if(!work[0].optBoolean("complete",false))throw new java.io.IOException("source_deletion_waiting_for_active_workers");
        if(!journal.edit().remove(intent).remove(key).commit())throw new java.io.IOException("source_deletion_receipt_not_durable");
        return result;
    }
    private synchronized JSONObject forgetMemory(String id)throws Exception{
        android.content.SharedPreferences journal=app.getSharedPreferences("native_cognition_lifecycle",Context.MODE_PRIVATE);
        String intent="delete-memory:"+id,key="delete-memory-evidence:"+id,targetsKey="delete-memory-records:"+id;
        Set<String> ids=deletionEvidence(journal,key,id),targets=deletionEvidence(journal,targetsKey,id),deleted=new LinkedHashSet<>();
        addEvidenceIdentities(targets,ControlNativeCognition.dependentRecords(cognition.evidenceMetadata(),id));ids.addAll(targets);
        if(!journal.edit().putBoolean(intent,true).putString(key,new JSONArray(ids).toString()).putString(targetsKey,new JSONArray(targets).toString()).commit())
            throw new java.io.IOException("evidence_deletion_intent_not_durable");
        final JSONObject[] work={discardTaskEvidence(ids,id,deleted)};
        JSONArray affected=new JSONArray(targets),receipts=new JSONArray();
        // Saved identities survive loss of store ancestry across process restart.
        for(int i=affected.length()-1;i>=0;i--){String target=affected.getString(i);
            JSONObject receipt=cognition.forgetMemory(target,(removedSources,removedRecords)->{
                addEvidenceIdentities(ids,removedSources);addEvidenceIdentities(ids,removedRecords);retainDeletionEvidence(journal,intent,key,ids);
                work[0]=discardTaskEvidence(ids,id,deleted);
            });receipts.put(receipt.put("recordId",target).put("task_deletion",work[0]));}
        Set<String> awaiting=new LinkedHashSet<>();addEvidenceIdentities(awaiting,work[0].getJSONArray("awaitingWorkers"));
        revokeReviewedHistory(ids,deleted,awaiting);changed();if(!work[0].optBoolean("complete",false))throw new java.io.IOException("memory_deletion_waiting_for_active_workers");
        if(!journal.edit().remove(intent).remove(key).remove(targetsKey).commit())throw new java.io.IOException("memory_deletion_receipt_not_durable");
        return new JSONObject().put("ok",true).put("recordId",id).put("affected",receipts).put("task_deletion",work[0]);
    }
    private static void erasePrivateTree(File file)throws Exception{
        if(!file.exists())return;if(java.nio.file.Files.isSymbolicLink(file.toPath()))throw new SecurityException("unexpected_private_evolution_link");
        File[] children=file.isDirectory()?file.listFiles():null;if(file.isDirectory()&&children==null)throw new java.io.IOException("private_revision_cleanup_unavailable");
        if(children!=null)for(File child:children)erasePrivateTree(child);if(!file.delete())throw new java.io.IOException("private_revision_cleanup_failed");
    }
    static JSONObject deleteConversation(Context context,String id)throws Exception{
        android.content.SharedPreferences journal=context.getSharedPreferences("native_cognition_lifecycle",Context.MODE_PRIVATE);
        if(!journal.edit().putBoolean("delete:"+id,true).commit())throw new java.io.IOException("deletion_intent_not_durable");
        JSONObject receipt=get(context).forgetConversation(id);ControlAssistantMemory.deleteConversation(context,id);JSONObject work=receipt.optJSONObject("task_deletion");
        if(work!=null&&!work.optBoolean("complete",false))throw new java.io.IOException("conversation_deletion_waiting_for_active_workers");
        if(!journal.edit().remove("delete:"+id).remove("delete-conversation-evidence:"+id).commit())throw new java.io.IOException("deletion_receipt_not_durable");
        return receipt;
    }
    public void recoverPendingDeletions()throws Exception{
        android.content.SharedPreferences journal=app.getSharedPreferences("native_cognition_lifecycle",Context.MODE_PRIVATE);
        for(String name:journal.getAll().keySet()){
            if(name.startsWith("delete:"))deleteConversation(app,name.substring(7));
            if(name.startsWith("delete-source:"))forgetSource(name.substring(14));}
        for(String name:journal.getAll().keySet())if(name.startsWith("delete-memory:"))forgetMemory(name.substring(14));
        for(String name:journal.getAll().keySet())if(name.startsWith("reviewed-project-revoke:")){
            JSONObject pin=new JSONObject(journal.getString(name,""));String root=verifiedProjectLeaseRoot(pin);
            if(!name.equals("reviewed-project-revoke:"+root))throw new SecurityException("specialist_source_deletion_intent_changed");
            if(!ControlAssistantMemory.projectSourceRevisionCurrent(app,pin.getString("project"),pin.getString("id"),pin.getString("sha256")))
                forgetSource(root);
            if(!journal.edit().remove(name).commit())throw new java.io.IOException("specialist_source_deletion_receipt_not_durable");
        }
    }
    private synchronized void recoverWorkAdmission()throws Exception{
        // Recovery and foreground admission share the same physical sample
        // gate; recovery cannot bypass a resource wait or resume a retired host.
        if(instance!=this)return;
        JSONObject observed=null;
        synchronized(resourceGate){
            recoverPendingDeletions();
            boolean available=hostActive.get()&&hostOwnerPresent();
            if(available)observed=sampleDeviceHealthLocked(false);
            tasks.setExecutionAvailable(available);
            if(persistenceIssue.startsWith("Deletion is checkpointed")||persistenceIssue.startsWith("Work is waiting"))persistenceIssue="";
        }
        if(observed!=null)publishNativeResourceSignals(observed);
    }
    private void scheduleStorageRecovery(){
        if(instance!=this||!hostActive.get()||!tasks.transientWritePending()
            ||!recoveryScheduled.compareAndSet(false,true))return;
        try{
            // Only transient failures are eligible. Back off while the volume
            // remains unavailable, then recover the sealed cursor in place.
            long delay=Math.min(60_000L,100L<<Math.min(10,writeAttempts.get()));
            maintenance.schedule(this::recoverStorage,delay,java.util.concurrent.TimeUnit.MILLISECONDS);
        }catch(java.util.concurrent.RejectedExecutionException closed){recoveryScheduled.set(false);}
    }
    private void recoverStorage(){
        try{
            if(instance!=this||!hostActive.get()||!tasks.transientWritePending())return;
            writeAttempts.updateAndGet(n->n==Integer.MAX_VALUE?n:n+1);
            // The queue verifies its prior seal, drains holders and leaves
            // dispatch closed until the deletion journal is reconciled.
            if(tasks.recoverTransientWrite()){writeAttempts.set(0);recoverWorkAdmission();}
        }catch(Exception unavailable){persistenceIssue="Work is waiting for private state and deletion recovery";}
        finally{
            recoveryScheduled.set(false);
            if(instance==this){scheduleStorageRecovery();changed();}
        }
    }
    private void scheduleDeletionRecovery(){
        if(instance!=this)return;
        if(tasks.storageBlocked()){scheduleStorageRecovery();return;}
        if(!recoveringDeletions.compareAndSet(false,true))return;
        maintenance.execute(()->{try{recoverWorkAdmission();}
            catch(Exception pending){persistenceIssue="Deletion is checkpointed and waiting for active work or storage recovery";}
            finally{recoveringDeletions.set(false);}});
    }
    // Local Work recovery only. Exact future snapshots were explicitly
    // selected in Chat, and the task store atomically consumes each settled
    // parent. No source text can authorize a new repository, model or effect.
    private void scheduleReviewedGoalRecovery(){
        if(instance!=this||!hostActive.get())return;
        goalScanPending.set(true);
        if(!goalScanRunning.compareAndSet(false,true))return;
        try{maintenance.execute(()->{
            try{
                while(goalScanPending.getAndSet(false)&&hostActive.get()&&!tasks.storageBlocked()){
                    try{recoverReviewedGoalContinuations();}catch(Exception unavailable){/* independent workflow learning may still proceed */}
                    try{recoverApprovedWorkflowLearning();}catch(Exception unavailable){/* independent draft work may still proceed */}
                    recoverApprovedDraftContinuations();
                }
            }catch(Exception unavailable){/* Durable queues remain in Work for the next recovery. */}
            finally{
                goalScanRunning.set(false);
                if(goalScanPending.get()&&hostActive.get())scheduleReviewedGoalRecovery();
            }
        });}catch(java.util.concurrent.RejectedExecutionException closed){goalScanRunning.set(false);}
    }
    /** Continue only the exact owner-approved local assessment pipeline. A
     * complete positive repair can produce one assembly, and a compatible
     * assessed assembly one immutable draft index. Nothing is published. */
    private void recoverApprovedDraftContinuations()throws Exception{
        JSONArray candidates=tasks.reviewedDraftContinuationCandidates();
        for(int i=0;i<candidates.length()&&hostActive.get();i++){
            JSONObject row=candidates.getJSONObject(i);String id=row.getString("id"),digest=row.getString("digest");
            try{
                JSONObject task=tasks.task(id),request=task.getJSONObject("request"),result=task.getJSONObject("result");
                if(ControlRepositoryAcquisition.MAINTENANCE_OPERATION.equals(request.opt("operation"))&&
                    "maintenance-assessment-completed".equals(result.opt("state"))&&result.optInt("assessedRevisionProposals",0)>0)
                    submitRepositoryAssembly(id,digest);
                else if(ControlRepositoryAcquisition.ASSEMBLY_OPERATION.equals(request.opt("operation"))&&
                    "draft-contracts-assessed".equals(result.opt("state"))&&Boolean.TRUE.equals(result.opt("compatibilityChecksPassed")))
                    submitAssessedDraftIndex(id,digest);
                else tasks.markReviewedDraftContinuationStopped(id,digest,"no_compatible_assessed_candidate");
            }catch(SecurityException|IllegalArgumentException unavailable){/* A withdrawn or changed original cannot be replaced. */}
        }
    }
    private void recoverReviewedGoalContinuations()throws Exception{
        JSONArray candidates=tasks.reviewedGoalContinuationCandidates();
        for(int i=0;i<candidates.length()&&hostActive.get();i++){
            JSONObject candidate=candidates.getJSONObject(i);
            String id=candidate.getString("id"),digest=candidate.getString("digest");
            JSONObject prior;Set<String> studied;
            try{prior=tasks.task(id);studied=ControlRepositoryAcquisition.reviewedGoalSnapshots(tasks,cognition,id,digest);}
            catch(SecurityException|IllegalArgumentException unavailable){continue;}
            if(prior.has("reviewedGoalContinuationChild"))continue;
            JSONArray queue=prior.getJSONObject("request").getJSONArray("reviewedGoalApprovedRepositories");
            JSONArray current=reviewedRepositoryChoices(prior.getJSONObject("request").getString("project"));
            java.util.HashSet<String> available=new java.util.HashSet<>();
            for(int j=0;j<current.length();j++){
                JSONObject row=current.getJSONObject(j);available.add(row.getString("taskId")+"\n"+row.getString("snapshotDigest"));
            }
            boolean started=false;
            for(int j=0;j<queue.length();j++){
                JSONObject row=queue.getJSONObject(j);String index=row.getString("taskId"),next=row.getString("snapshotDigest");
                if(studied.contains(next)||!available.contains(index+"\n"+next))continue;
                try{submitReviewedGoalContinuation(id,digest,index,next);started=true;break;}
                catch(SecurityException|IllegalArgumentException changed){/* Exact stale sources are not substituted. */}
            }
            if(!started)tasks.markReviewedGoalQueueExhausted(id,digest);
        }
    }
    /** Same shared Elysium state, projected before crossing into Chat UI.
     * No conversational text, native result, source file, scheduler action or
     * private Work payload is returned to the foreground representation. */
    ElysiumPresenceView.Frame chatPresenceFrame(boolean reuseHistory)throws Exception{
        return ElysiumPresenceView.project(new JSONObject().put("affect",cognition.presenceAffect(reuseHistory)).put("tasks",tasks.presenceStatusRows()));
    }
    public JSONObject snapshot(){
        try{JSONObject state=cognition.snapshot(),work=tasks.snapshot();JSONArray world=state.optJSONArray("world");if(world==null)world=new JSONArray();
            work.put("persistenceRetryCount",writeAttempts.get()).put("persistenceRetryPending",recoveryScheduled.get());
            // Keep the canonical conversation and task stores unchanged while
            // exposing current, exact shared semantic impact to Work/Elysium.
            try{state.put("semanticTaskImpact",ControlSemanticTaskImpact.project(state,work.optJSONArray("tasks")));}
            catch(Exception unavailable){state.put("semanticTaskImpact",new JSONObject().put("state","source-reassessment-projection-unavailable"));}

            return state.put("world",new JSONObject().put("records",world)).put("tasks",work.optJSONArray("tasks")).put("work",work).put("health",health)
                .put("native",nativeState).put("capabilities",capabilities(state,work)).put("evolution",evolutionResults(work)).put("persistence_issue",persistenceIssue).put("observed_at_ms",System.currentTimeMillis());
        }catch(Exception failure){try{return new JSONObject().put("error","Cognitive state unavailable").put("tasks",new JSONArray()).put("memory",new JSONArray()).put("capabilities",new JSONArray()).put("native",nativeState);}
            catch(Exception impossible){throw new IllegalStateException(impossible);}}
    }
    /** The conversational capability inventory reports only operation
     * metadata and receipts from the requesting conversation's exact scope.
     * It never returns other task text, results, skill records or sources. */
    /** Work learning is a consequence of the owner's exact selected Work
     * batch, not a calendar trigger. Reopen all current source receipts,
     * retain an independent held result, and atomically claim one candidate. */
    private synchronized void recoverApprovedWorkflowLearning()throws Exception{
        JSONArray rows=tasks.snapshot().optJSONArray("tasks");
        for(int i=0;rows!=null&&i<rows.length()&&hostActive.get();i++){
            JSONObject anchor=rows.optJSONObject(i),request=anchor==null?null:anchor.optJSONObject("request");
            JSONArray scope=request==null?null:request.optJSONArray("reviewedWorkflowLearningScope");
            JSONObject goal=request==null?null:request.optJSONObject("reviewedLocalWorkObjective");
            if(scope==null||scope.length()<3||goal==null||!Boolean.TRUE.equals(request.opt("reviewedWorkflowLearningAuthorized"))||
                anchor.has("reviewedWorkflowLearningChild")||anchor.has("reviewedWorkflowLearningBlocked")||anchor.optBoolean("workerActive",false)||
                !anchor.getString("id").equals(scope.getJSONObject(0).getString("taskId")))continue;
            String project=request.getString("project"),conversation=request.getString("conversation_id"),root=goal.getString("sourceRoot");
            JSONArray choices=new JSONArray();String anchorDigest="";boolean ready=true;
            for(int j=0;j<scope.length();j++){
                JSONObject expected=scope.getJSONObject(j),task;
                try{task=tasks.task(expected.getString("taskId"));}catch(IllegalArgumentException absent){ready=false;break;}
                JSONObject original=task.getJSONObject("request");
                JSONArray same=original.optJSONArray("reviewedWorkflowLearningScope");
                JSONObject originalGoal=original.optJSONObject("reviewedLocalWorkObjective");
                if(same==null||originalGoal==null||!Boolean.TRUE.equals(original.opt("reviewedWorkflowLearningAuthorized"))||
                    !expected.getString("snapshotDigest").equals(original.opt("retainedIndexDigest"))||
                    !root.equals(originalGoal.opt("sourceRoot"))||
                    !ControlCognitiveTasks.requestSha256(new JSONObject().put("scope",scope)).equals(ControlCognitiveTasks.requestSha256(new JSONObject().put("scope",same)))){
                    ready=false;break;
                }
                JSONObject selected=ControlWorkEvidence.selection(task,project,conversation);
                if(selected==null||!tasks.reviewedResultCurrent(task.getString("id"),selected.getString("resultDigest"),project,conversation)){ready=false;break;}
                String digest=selected.getString("resultDigest");
                if(j==0)anchorDigest=digest;
                choices.put(new JSONObject().put("taskId",task.getString("id")).put("resultDigest",digest));
            }
            if(!ready||choices.length()!=scope.length())continue;
            JSONObject learning;
            try{learning=ControlReviewedWorkflowLearning.request(tasks,cognition,project,conversation,root,choices);}
            catch(SecurityException unavailable){
                if("reviewed_workflow_original_sources_not_disjoint".equals(unavailable.getMessage()))
                    tasks.markReviewedWorkflowNotApplicable(anchor.getString("id"),anchorDigest);
                continue;
            }catch(IllegalArgumentException unavailable){continue;}
            String id="reviewed-workflow:"+ControlCognitiveTasks.requestSha256(learning);
            JSONObject existing=null;try{existing=tasks.task(id);}catch(IllegalArgumentException absent){}
            if(existing!=null){
                try{ControlReviewedWorkflowLearning.validateCurrent(tasks,cognition,existing.getJSONObject("request"));
                    tasks.claimExistingReviewedWorkflowCandidate(anchor.getString("id"),anchorDigest,id);}
                catch(SecurityException|IllegalArgumentException unavailable){/* original receipt changed */}
                continue;
            }
            learning.put("reviewedWorkflowAnchorTaskId",anchor.getString("id")).put("reviewedWorkflowAnchorResultDigest",anchorDigest);
            try{submit(new JSONObject().put("id",id).put("objective","Acquire reusable engineering transition from approved independent Work receipts").put("request",learning),false,false,true);}
            catch(SecurityException|IllegalArgumentException unavailable){/* exact parent/receipt claim changed; never substitute */}
        }
    }
    private JSONObject readCapabilities(JSONObject request)throws Exception{
        String conversation=request.optString("conversation_id",""),project=request.optString("project","General");
        if(conversation.isBlank())throw new SecurityException("capability_conversation_scope_required");
        JSONArray scoped=new JSONArray(),all=tasks.snapshot().optJSONArray("tasks");
        if(all!=null)for(int i=0;i<all.length();i++){
            JSONObject task=all.optJSONObject(i),owner=task==null?null:task.optJSONObject("request");
            if(owner!=null&&conversation.equals(owner.optString("conversation_id"))&&
                project.equals(owner.optString("project","General")))scoped.put(task);
        }
        JSONObject inventory=new JSONObject().put("schema","asterion.control.capability-inventory/1")
            .put("runtimeLoaded",NativeControlKernel.available())
            .put("observedAtMs",System.currentTimeMillis())
            .put("capabilities",capabilities(new JSONObject(),new JSONObject().put("tasks",scoped)))
            .put("localWorkCapabilities",ControlReviewedLocalWork.descriptors())
            .put("independentlyQualified",false).put("externalEffectsAuthorized",false);
        try{inventory.put("operationalObservation",ControlOperationalSnapshot.capture(app,inventory,health,scoped,project,conversation,this::execute,request.optBoolean("localOnly",false)&&conversation.startsWith("elysium-screen:")));}catch(Exception unavailable){inventory.put("operationalObservation",JSONObject.NULL);}
        return inventory;
    }
    private JSONArray capabilities(JSONObject state,JSONObject work)throws Exception{
        JSONArray out=new JSONArray();for(String[] row:new String[][]{{"reasoning.solve_linear","Exact linear constraints"},{"reasoning.deduce","Evidence and proof checking"},
            {"cognition.interact","Acquired language and semantic interaction"},{"cognition.program.run","Resumable native programs"},
            {"cognition.language.learn","Language acquisition from original evidence"},{"cognition.language.acquire_corpus_readings","Documented Japanese lexeme reading candidates"},{"cognition.language.translate","Translation within acquired knowledge"},
            {"cognition.language.document.acquire","Source-attributed document claims"},{"cognition.language.document.question","Question over document evidence"},
            {"cognition.language.investigate","Investigate missing lexical meaning"},{"cognition.language.ground","Ground lexical meaning in executed behavior"},
            {"cognition.induction.start","Construct behavior from original source productions"},
            {"cognition.induction.protocol_infer","Infer event protocols from original observations"},{"cognition.induction.protocol_probe","Form original behavioral questions"},
            {"cognition.induction.protocol_refine","Refine observed state protocols"},{"cognition.induction.protocol_apply","Replay an inferred protocol locally"},
            {"cognition.induction.protocol_project","Generate local source from an inferred protocol"},{"cognition.induction.protocol_project_revise","Revise generated source from observed render evidence"},
            {"cognition.semantic.exact_factor_map","Exact resumable finite-constraint reasoning"},{"cognition.semantic.compositional_entailment","Explicit conditional, count and temporal reasoning"},{"cognition.vision.joint_region_graph","Coherent supplied-region visual relation hypotheses"},{"cognition.acquire.start","Acquire and independently assess operational knowledge"},
            {"cognition.plan.search","Planning with acquired transitions"},{"cognition.engineering.construct","Source-guided program construction"},
            {"cognition.plan.regress","Prerequisites for unresolved goals"},
            {"cognition.science.start","Hypotheses and experimental discrimination"},
            {"reasoning.counterfactual","Counterfactual investigation"},{"reasoning.synthesize","Example-guided program construction"},{"reasoning.discriminate","Hypothesis experiments"},
            {"reasoning.analyze_source","Source structure analysis"},{"evolution.optimize","Verified component evolution"},{"foundation.program.execute","Asterion native computation"}})
            out.put(new JSONObject().put("id",row[0]).put("title",row[1]).put("status",NativeControlKernel.available()?"available":"source").put("qualified",false));
        out.put(new JSONObject().put("id","memory.recall").put("title","Scoped persistent memory").put("status","available").put("qualified",false));
        out.put(new JSONObject().put("id","native.language.general").put("title","General conversational language").put("status","not_acquired").put("qualified",false));
        out.put(new JSONObject().put("id","native.voice").put("title","Native conversational voice").put("status","not_acquired").put("qualified",false));
        JSONArray memory=state.optJSONArray("memory");
        if(memory!=null)for(int i=0;i<memory.length();i++){
            JSONObject row=memory.optJSONObject(i);if(row==null)continue;
            JSONObject invocation=ControlNativeCognition.qualifiedRetainedInvocation(row);if(invocation==null)continue;
            out.put(new JSONObject().put("id","knowledge:"+row.getString("id")).put("title",row.optString("subject","Retained mechanism"))
                .put("status","retained").put("runtime_available",NativeControlKernel.available()).put("invocation",new JSONObject(invocation.toString()))
                .put("scope","bounded native executable; exact retained source and declared input domain").put("qualified",false));
        }
        JSONArray history=work.optJSONArray("tasks");
        for(int i=0;i<out.length();i++){
            JSONObject capability=out.getJSONObject(i);int executed=0,failed=0;long last=0;
            if(history!=null)for(int j=0;j<history.length();j++){
                JSONObject task=history.optJSONObject(j);if(task==null||!capability.getString("id").equals(task.optString("operation")))continue;
                if(task.optJSONObject("result")!=null)executed++;if(task.optString("status").equals("failed"))failed++;
                last=Math.max(last,task.optLong("updatedAt"));
            }
            capability.put("executed_task_receipts",executed).put("failed_invocations",failed).put("last_task_observed_at_ms",last);
        }
        return out;
    }
    private JSONArray evolutionResults(JSONObject work)throws Exception{
        JSONArray out=new JSONArray(),all=work.optJSONArray("tasks");if(all==null)return out;
        for(int i=0;i<all.length();i++){JSONObject task=all.optJSONObject(i);if(task==null)continue;JSONObject req=task.optJSONObject("request");
            if(req!=null&&(operation(req).startsWith("evolution.")||operation(req).equals("competence.construct")))out.put(task);}return out;
    }
    private static String sha256(String text)throws Exception{
        StringBuilder out=new StringBuilder();for(byte b:MessageDigest.getInstance("SHA-256").digest(text.getBytes(StandardCharsets.UTF_8)))out.append(String.format(java.util.Locale.ROOT,"%02x",b&255));return out.toString();
    }
    private static String canonical(Object value)throws Exception{
        if(value instanceof JSONObject){JSONObject object=(JSONObject)value;java.util.TreeSet<String> keys=new java.util.TreeSet<>();
            for(java.util.Iterator<String> it=object.keys();it.hasNext();)keys.add(it.next());StringBuilder out=new StringBuilder("{");
            for(String key:keys){if(out.length()>1)out.append(',');out.append(JSONObject.quote(key)).append(':').append(canonical(object.get(key)));}return out.append('}').toString();}
        if(value instanceof JSONArray){JSONArray array=(JSONArray)value;StringBuilder out=new StringBuilder("[");
            for(int i=0;i<array.length();i++){if(i>0)out.append(',');out.append(canonical(array.get(i)));}return out.append(']').toString();}
        return value instanceof String?JSONObject.quote((String)value):String.valueOf(value);
    }
}
