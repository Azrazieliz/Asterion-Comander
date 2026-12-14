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
    private static final String ACCEPTED_INVOKE="cognition.accepted.invoke";
    private static final String SCREEN_SAMPLE="perception.screen.sample";
    private static final String SCREEN_INTERPRET="perception.screen.interpret";
    private static volatile ControlCognitionRuntime instance;
    private final Context app;
    private final ControlCognitiveStore cognition;
    private final ControlCognitiveTasks tasks;
    private final ControlNativeCognition nativeCognition;
    private final File evolutionRoot;
    private final Handler main=new Handler(Looper.getMainLooper());
    private final CopyOnWriteArrayList<Runnable> observers=new CopyOnWriteArrayList<>();
    private final AtomicInteger visibleOwners=new AtomicInteger();
    private final java.util.concurrent.ConcurrentHashMap<String,String> nativeCalls=new java.util.concurrent.ConcurrentHashMap<>();
    private final ThreadLocal<ControlCognitiveTasks.Execution> currentExecution=new ThreadLocal<>();
    private final ThreadLocal<java.util.function.BooleanSupplier> conversationalCancellation=new ThreadLocal<>();
    private final java.util.concurrent.ScheduledExecutorService maintenance=java.util.concurrent.Executors.newSingleThreadScheduledExecutor(work->{
        Thread thread=new Thread(work,"control-cognition-recovery");thread.setDaemon(true);return thread;
    });
    private final java.util.concurrent.atomic.AtomicBoolean recoveringDeletions=new java.util.concurrent.atomic.AtomicBoolean();
    private final java.util.concurrent.atomic.AtomicBoolean recoveryScheduled=new java.util.concurrent.atomic.AtomicBoolean();
    private final java.util.concurrent.atomic.AtomicBoolean hostActive=new java.util.concurrent.atomic.AtomicBoolean();
    private static final int WRITE_RETRY_LIMIT=2;
    private final AtomicInteger writeAttempts=new AtomicInteger();
    private volatile boolean serviceAvailable;
    private volatile String persistenceIssue="";
    private volatile long lastHealthSample;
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
        cognition=new ControlCognitiveStore(new File(directory,"cognition"),key("asterion_control_native_memory_v1"),true);
        nativeCognition=new ControlNativeCognition(cognition);
        final SecretKey taskKey=key("asterion_control_native_work_v1");
        tasks=new ControlCognitiveTasks(new File(directory,"work"),(request,execution)->runTask(request,execution),new ControlCognitiveTasks.Codec(){
            public byte[] seal(byte[] bytes)throws Exception{return encrypt(taskKey,bytes);}
            public byte[] open(byte[] bytes)throws Exception{return decrypt(taskKey,bytes);}
        });
        nativeState=NativeControlKernel.availability();
        try{
            tasks.setObserver(()->{changed();scheduleDeletionRecovery();});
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
        String invocation="work:"+execution.taskId()+":"+execution.attempt();
        long began=android.os.SystemClock.elapsedRealtime();
        request.put("requestId",invocation);nativeCalls.put(execution.taskId(),invocation);currentExecution.set(execution);
        try{
            execution.checkpoint(execution.checkpoint().put("operation",operation).put("last_started_at_ms",System.currentTimeMillis()));
            JSONObject result=operation.equals("competence.construct")?constructCompetence(request,execution):
                operation.equals(ControlNativeCognition.OPERATION)?nativeCognition.run(request,execution,this::cognitiveQuantum):
                operation.equals(ACCEPTED_INVOKE)?runAcceptedMechanism(request,execution):
                operation.equals(ControlLawSearch.OP)?ControlNativeCognition.runComputation(request,execution,
                    slice->ControlLawSearch.run(slice,execution::cancelled,this::cognitiveQuantum)):
                nativeComputation(operation)?ControlNativeCognition.runComputation(request,execution,this::cognitiveQuantum):
                operation.equals("ecosystem.invoke")?executePartnerTask(request,execution):execute(request);
            execution.checkCancelled();
            if(operation.equals(ControlNativeCognition.OPERATION))supplementMeasurement(request,result,execution);
            if(operation.equals("competence.construct")&&!result.optBoolean("competence_acquired",false))
                result.put("objectiveComplete",false).put("blocked",true).put("blockKind","independent_evidence");
            // A slice (including a terminally blocked one) is not completion.
            if(!execution.nativeYieldRequested()&&(!grounded(operation)||!Boolean.FALSE.equals(result.opt("objectiveComplete"))))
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
    static void serviceAvailability(Context context,boolean available){
        ControlCognitionRuntime current=available?get(context):instance;
        if(current!=null)synchronized(current){current.serviceAvailable=available;current.availabilityChanged();}
    }
    private void availabilityChanged(){
        boolean available=serviceAvailable||visibleOwners.get()>0;
        // A second view, observer wake or successful intermediate seal is
        // not a new session and cannot replenish a failing write loop.
        if(!hostActive.getAndSet(available)&&available)writeAttempts.set(0);
        try{recoverPendingDeletions();tasks.setExecutionAvailable(serviceAvailable||visibleOwners.get()>0);signalSuspendedWork();updateDeviceHealth();}
        catch(Exception failure){
            try{tasks.setExecutionAvailable(false);signalSuspendedWork();}catch(Exception unavailable){}
            persistenceIssue="Work is waiting for private state and deletion recovery";
        }
        scheduleStorageRecovery();changed();
    }
    public void updateDeviceHealth(){
        long now=android.os.SystemClock.elapsedRealtime();if(now-lastHealthSample<3000)return;lastHealthSample=now;
        try{
            ActivityManager.MemoryInfo memory=new ActivityManager.MemoryInfo();
            ((ActivityManager)app.getSystemService(Context.ACTIVITY_SERVICE)).getMemoryInfo(memory);
            BatteryManager battery=(BatteryManager)app.getSystemService(Context.BATTERY_SERVICE);
            PowerManager power=(PowerManager)app.getSystemService(Context.POWER_SERVICE);
            JSONObject observed=new JSONObject().put("observed_at_ms",System.currentTimeMillis())
                .put("available_memory_bytes",memory.availMem).put("total_memory_bytes",memory.totalMem).put("reserve_memory_bytes",memory.threshold)
                .put("memory_pressure",memory.lowMemory).put("thermal_status",power.getCurrentThermalStatus())
                .put("battery_percent",battery.getIntProperty(BatteryManager.BATTERY_PROPERTY_CAPACITY)).put("charging",battery.isCharging())
                .put("foreground",visibleOwners.get()>0).put("execution_available",serviceAvailable||visibleOwners.get()>0)
                .put("available_processors",Runtime.getRuntime().availableProcessors());
            health=observed;tasks.updateHealth(observed);signalSuspendedWork();
            if(NativeControlKernel.available()&&nativeThermal!=power.getCurrentThermalStatus()){
                NativeControlKernel.call(new JSONObject().put("operation","foundation.thermal").put("status",power.getCurrentThermalStatus()));nativeThermal=power.getCurrentThermalStatus();}
            if(NativeControlKernel.available()&&memory.lowMemory)NativeControlKernel.call(new JSONObject().put("operation","foundation.trim"));
        }catch(Exception unavailable){persistenceIssue="Device resource observation unavailable";}
    }
    private void observeImplementation()throws Exception{
        String identity="control:wp09:0fdb60ae13975f1c1f4b2d9d5e711a82123082fe";
        cognition.apply("source.put",new JSONObject().put("id",identity).put("kind","device").put("project","Control")
            .put("revision","0fdb60ae13975f1c1f4b2d9d5e711a82123082fe")
            .put("text","Control host code binds the exact embedded WP09 source; runtime loading and competence are measured separately."),"device:control");
        JSONObject all=cognition.metadataSnapshot().getJSONObject("records");JSONArray supersedes=new JSONArray();boolean seen=false;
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
        if(SCREEN_INTERPRET.equals(operation))throw new SecurityException("screen_interpret_requires_transient_owner_interaction");
    }
    private static boolean pure(String operation){
        return operation.startsWith("cognition.")||operation.startsWith("reasoning.")||operation.equals("foundation.inspect")||operation.equals("foundation.program.execute")||operation.equals("foundation.evaluate")||
            operation.equals("memory.recall")||operation.equals("ecosystem.discover")||operation.equals("ecosystem.capabilities")||operation.equals("architecture.sources")||operation.equals("architecture.source")||
            operation.equals("evolution.invoke")||operation.equals("evolution.inspect")||operation.equals("evolution.verify_current")||operation.equals("evolution.optimize")||operation.equals("competence.construct");
    }
    private static boolean nativeComputation(String operation){
        return operation.startsWith("cognition.")||operation.equals("reasoning.analyze_binary");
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
    private static void validateCognitiveGrants(JSONObject supplied,JSONObject admitted)throws Exception{
        if(!nativeComputation(operation(admitted)))return;
        if(supplied.has("memory_bytes")){long value=physicalInteger(supplied.get("memory_bytes"));
            if(value<=0||value!=physicalInteger(admitted.opt("memory_bytes")))throw new IllegalArgumentException("positive_exact_physical_grant_required:memory_bytes");}
        if(supplied.has("grant")){JSONObject original=supplied.getJSONObject("grant"),copy=admitted.getJSONObject("grant");
            for(java.util.Iterator<String> it=original.keys();it.hasNext();){String field=it.next();long value=physicalInteger(original.get(field));
                if(value<=0||value!=physicalInteger(copy.opt(field)))throw new IllegalArgumentException("positive_exact_physical_grant_required:"+field);}}
    }
    public String submit(JSONObject specification)throws Exception{
        JSONObject spec=new JSONObject(specification.toString()),request=spec.getJSONObject("request");normalizeConversation(request);
        validateCognitiveGrants(specification.getJSONObject("request"),request);
        String operation=operation(request);requireDurableOperation(operation);
        if(nativeComputation(operation))request.put("operation",operation);
        if(ControlLawSearch.OP.equals(operation)){
            if(request.has("checkpoint")||request.has("retainedLaw")||request.has("frozenMeasurement")||request.has("repositoryCursor")||request.has("model"))
                throw new SecurityException("host_owned_investigation_state");
            if(request.has("reuseTask")){
                String parent=request.getString("reuseTask");JSONObject task=tasks.task(parent);
                JSONObject source=task.getJSONObject("request"),result=task.getJSONObject("result");
                if(!ControlLawSearch.OP.equals(task.opt("operation"))||!"completed".equals(task.opt("status"))||
                    !source.getString("project").equals(request.getString("project"))||
                    !source.optString("conversation_id","").equals(request.optString("conversation_id",""))||
                    !Boolean.TRUE.equals(result.opt("reusableForDevelopment"))||
                    !result.getString("candidateRevision").equals(request.getString("reuseRevision"))||
                    !result.getString("candidateRevision").equals(ControlAcceptedMechanisms.pin(ControlCognitiveStore.acceptedValue(result.get("candidate")))))
                    throw new SecurityException("incompatible_development_dependency");
                request.put("retainedLaw",result.getJSONObject("candidate"));
                JSONObject diagnosis=result.optJSONObject("diagnosis");
                if(diagnosis!=null&&diagnosis.has("proposedMeasurement"))
                    request.put("frozenMeasurement",diagnosis.getJSONObject("proposedMeasurement"));
                JSONArray dependencies=spec.optJSONArray("dependencies");if(dependencies==null)dependencies=new JSONArray();
                boolean present=false;for(int i=0;i<dependencies.length();i++)present|=parent.equals(dependencies.getString(i));
                if(!present)dependencies.put(parent);spec.put("dependencies",dependencies);
            }
        }
        if(ACCEPTED_INVOKE.equals(operation)){
            // Only the admitted task receives a binding; no public checkpoint
            // or historical pin is accepted, even when its digest is valid.
            for(String field:new String[]{"acceptedBinding","checkpoint","generationCheckpoint","rebaseContext","mechanism"})
                if(request.has(field))throw new SecurityException("caller_cannot_supply_accepted_binding");
            if(!request.optString("conversation_id","").isEmpty())
                throw new SecurityException("accepted_invocation_requires_explicit_project_work");
            JSONObject binding=resolveAccepted(request,null);
            request.put("acceptedBinding",new JSONObject().put("id",binding.getString("id"))
                .put("sourceRoots",binding.getJSONArray("sourceRoots")));
        }
        // This closure is host-authored, including for generic computations
        // whose input already contains copied values from retained records.
        request.remove("hostEvidenceDependencies");
        if(nativeComputation(operation)&&!operation.equals(ControlNativeCognition.OPERATION))
            request.put("hostEvidenceDependencies",ControlNativeCognition.evidenceDependencies(cognition.metadataSnapshot(),request));
        spec.put("replaySafe",pure(operation));
        if(operation.equals(ControlNativeCognition.OPERATION)){
            pinMeasurement(request);
            if(!request.has("objectiveId"))request.put("objectiveId",spec.optString("id",UUID.randomUUID().toString()));
            request.put("sourceDependencies",new JSONArray().put(ControlNativeCognition.sourceIdentity(request)));
            JSONArray resources=spec.optJSONArray("resources");if(resources==null)resources=new JSONArray();
            resources.put("control:conversation:"+sha256(request.getString("conversation_id")));spec.put("resources",resources);}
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
        JSONObject task=tasks.submit(spec);changed();return task.getString("id");
    }
    public void taskAction(String id,String action)throws Exception{
        if("pause".equals(action))tasks.pause(id);else if("resume".equals(action))tasks.resume(id);else if("cancel".equals(action))tasks.cancel(id);
        else throw new IllegalArgumentException("unsupported_work_action");
        String invocation=nativeCalls.get(id);if(invocation!=null&&(action.equals("pause")||action.equals("cancel")))signalNative(invocation);changed();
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
    private void signalSuspendedWork()throws Exception{
        JSONArray all=tasks.snapshot().optJSONArray("tasks");if(all==null)return;
        for(int i=0;i<all.length();i++){JSONObject row=all.getJSONObject(i);
            if("suspend".equals(row.optString("requestedControl"))){String id=nativeCalls.get(row.getString("id"));if(id!=null)signalNative(id);}}
    }
    private long resourceReservation(JSONObject request){
        String operation=operation(request);long bytes=request.toString().getBytes(StandardCharsets.UTF_8).length;
        if(operation.startsWith("memory.")||operation.startsWith("world.")||operation.startsWith("presence.")||operation.equals("preferences")||
           operation.equals("experience")||operation.startsWith("source.")||operation.startsWith("architecture.")||operation.startsWith("ecosystem.")||operation.equals("conversation.delete"))return Math.max(8L<<20,bytes*8L);
        if(!(operation.startsWith("cognition.")||operation.startsWith("reasoning.")||operation.startsWith("foundation.")||operation.startsWith("evolution.")||operation.equals("competence.construct")||operation.equals(SCREEN_SAMPLE)))return -1;
        long working=Math.max(32L<<20,Math.min(Long.MAX_VALUE/64,bytes)*64);JSONArray matrix=request.optJSONArray("matrix");
        if(nativeComputation(operation)){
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
        java.util.function.BooleanSupplier cancelled=conversationalCancellation.get();
        if(cancelled!=null&&cancelled.getAsBoolean())throw new InterruptedException("conversation_cancelled");
        ControlCognitiveTasks.Execution execution=currentExecution.get();if(execution!=null)execution.checkCancelled();
        if(!request.has("memory_bytes")){long reservation=resourceReservation(request);if(reservation>=0)request.put("memory_bytes",reservation);}
        switch(operation){
            case ControlLawSearch.OP:throw new SecurityException("investigations_require_durable_work");
            case ACCEPTED_INVOKE:throw new SecurityException("accepted_mechanism_requires_admitted_durable_work");
            case "memory.recall":return new JSONObject().put("records",cognition.recall(request.optString("query",""),request.optString("project","General"),request.optInt("limit",30)));
            case "work.resources.renew":return renewTaskResources(request.getString("id"),request.getJSONObject("renewal"));
            case "work.acquire.advance":{
                JSONObject evidence=request.getJSONObject("advance");
                return tasks.advanceAcquisition(request.getString("id"),evidence,ControlNativeCognition.evidenceDependencies(cognition.metadataSnapshot(),evidence));}
            case "work.development.advance":{
                JSONObject evidence=request.getJSONObject("advance");
                return tasks.advanceDevelopment(request.getString("id"),evidence,ControlNativeCognition.evidenceDependencies(cognition.metadataSnapshot(),evidence));}
            case "conversation.delete":return deleteConversation(app,request.getString("conversation_id"));
            case "source.delete":return forgetSource(request.getString("id"));
            case "memory.forget":return forgetMemory(request.getString("id"));
            case "source.acquire":return acquireSource(request);
            case SCREEN_SAMPLE:return observeScreen();
            case SCREEN_INTERPRET:return interpretScreen(request);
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
        // Current counterfactual evaluation rebuilds the branch from scratch.
        // Reissuing the same call would only repeat its first slice.
        if("reasoning.counterfactual".equals(operation))
            return reasoningBlock(result,"reasoning_resume_unsupported","counterfactual_resume_unsupported");
        if(checkpoint.has("branch_digest"))return invalidProof(result);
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
    /** Qualification binds the actual loaded native input digest, build trees,
     * ABI and host architecture. Runtime replacement requires requalification. */
    static String acceptedRuntimeIdentity()throws Exception{
        JSONObject kernel=NativeControlKernel.call(new JSONObject().put("operation","foundation.inspect"));
        JSONObject inputs=kernel.getJSONObject("controlNativeInputs");
        if(!inputs.getString("sha256").matches("[0-9a-f]{64}")||inputs.getLong("files")<=0)
            throw new SecurityException("accepted_runtime_identity_unavailable");
        JSONObject identity=new JSONObject().put("nativeAbi",kernel.get("nativeAbi")).put("nativeInputs",inputs.getString("sha256"))
            .put("controlSourceRevision",kernel.getString("controlSourceRevision")).put("controlSourceTree",kernel.getString("controlSourceTree"))
            .put("controlSharedTree",kernel.getString("controlSharedTree")).put("wp09Revision",kernel.getString("wp09Revision"))
            .put("wp09Tree",kernel.getString("wp09Tree")).put("host",kernel.getJSONObject("host"));
        for(String field:new String[]{"controlSourceRevision","controlSourceTree","controlSharedTree","wp09Revision","wp09Tree"})
            if(!identity.getString(field).matches("[0-9a-f]{40,64}"))throw new SecurityException("accepted_runtime_identity_unavailable:"+field);
        return ControlAcceptedMechanisms.pin(ControlCognitiveStore.acceptedValue(identity));
    }
    /** Called only by separately trusted owner/evaluator provisioning code.
     * No production key is generated, imported or accepted by public requests. */
    JSONObject activateAcceptedMechanism(ControlAcceptedMechanisms.Authority authority,JSONObject qualification,byte[] qualificationSignature,
            JSONObject decision,byte[] decisionSignature)throws Exception{
        if(authority==null||!acceptedRuntimeIdentity().equals(authority.runtime))throw new SecurityException("accepted_authority_runtime_changed");
        JSONObject receipt=cognition.acceptedActivate(authority,qualification,qualificationSignature,decision,decisionSignature,mechanism->{
            JSONObject exact=ControlCognitiveStore.acceptedObject(mechanism);
            JSONObject grant=qualification.getJSONObject("resourcePolicy");
            JSONObject preparation=new JSONObject(exact.toString()).put("operation","cognition.development.mechanism.prepare")
                .put("grant",new JSONObject().put("memoryBytes",grant.getLong("memoryBytes")));
            if("asterion.control.numerical-mechanism/1".equals(exact.optString("schema")))
                preparation=new JSONObject().put("operation","cognition.development.numerical.package")
                    .put("mechanism",exact).put("grant",grant);
            JSONObject result=NativeControlKernel.call(preparation);
            if(!"prepared".equals(result.optString("state"))||
                !ControlAcceptedMechanisms.pin(mechanism).equals(ControlAcceptedMechanisms.pin(ControlCognitiveStore.acceptedValue(result.getJSONObject("mechanism")))))
                throw new SecurityException("accepted_native_preparation_changed");
        });changed();return receipt;
    }
    JSONObject decideAcceptedMechanism(ControlAcceptedMechanisms.Authority authority,JSONObject decision,byte[] signature)throws Exception{
        if(authority==null||!acceptedRuntimeIdentity().equals(authority.runtime))throw new SecurityException("accepted_authority_runtime_changed");
        JSONObject receipt=cognition.acceptedDecision(authority,decision,signature);changed();return receipt;
    }
    // A unit and meaning match on both sides is mandatory. The binding is
    // created at submission, before queuing. A resumed turn may never pick
    // a newer model in the same slot. Unavailable capability leaves the
    // original language/semantic answer intact.
    private static final String ESTIMATE="conversation.measurement/1";
    private static final java.util.regex.Pattern MEASUREMENT=java.util.regex.Pattern.compile(
        "^(Estimate|Estime|estimate|estime) ([\\p{L}_-]+) (?:in|en) ([\\p{L}/]+) (?:for|pour) ([\\p{L}_-]+) (?:of |de |= )?(-?[0-9]+(?:[.,][0-9]+)?) ([\\p{L}/]+)[.?]?$");
    static JSONObject measurement(JSONObject question)throws Exception{
        java.util.regex.Matcher m=MEASUREMENT.matcher(question.optString("text","").trim());
        if(!m.matches())return null;
        java.math.BigDecimal exact=new java.math.BigDecimal(m.group(5).replace(',','.'));
        double number=exact.doubleValue();
        if(!Double.isFinite(number)||java.math.BigDecimal.valueOf(number).compareTo(exact)!=0)return null;
        return new JSONObject().put("project",question.optString("project","General")).put("consumer",ESTIMATE)
            .put("capability",m.group(2)).put("meaning",m.group(4)).put("unit",m.group(6)).put("outputUnit",m.group(3))
            .put("input",new JSONArray().put(number)).put("french",m.group(1).equalsIgnoreCase("estime"))
            .put("grant",new JSONObject().put("steps",1).put("primitiveWork",1000000).put("memoryBytes",8L<<20));
    }
    static void validateMeasurement(JSONObject query,JSONObject mechanism)throws Exception{
        JSONObject contract=mechanism.getJSONObject("contract");
        if(!"asterion.control.numerical-mechanism/1".equals(mechanism.opt("schema"))||
           !mechanism.getJSONObject("program").isNull("consumer")||
           !"ordered-finite-binary64/1".equals(contract.opt("representation")))throw new SecurityException("measurement_family_changed");
        JSONArray inputs=contract.getJSONArray("numericInputPorts"),outputs=contract.getJSONArray("numericOutputPorts");
        if(inputs.length()!=1||outputs.length()!=1||!query.getString("meaning").equals(inputs.getJSONObject(0).opt("meaning"))||
           !query.getString("unit").equals(inputs.getJSONObject(0).opt("unit"))||
           !query.getString("capability").equals(outputs.getJSONObject(0).opt("meaning"))||
           !query.getString("outputUnit").equals(outputs.getJSONObject(0).opt("unit")))throw new SecurityException("measurement_contract_changed");
    }
    private void pinMeasurement(JSONObject request)throws Exception{
        if(request.has("measurementBinding"))throw new SecurityException("caller_cannot_supply_measurement_binding");
        JSONObject query=measurement(request);if(query==null)return;
        try{
            JSONObject binding=resolveAccepted(query,null);validateMeasurement(query,binding.getJSONObject("mechanism"));
            request.put("measurementBinding",new JSONObject().put("id",binding.getString("id"))
                .put("sourceRoots",binding.getJSONArray("sourceRoots")));
        }catch(SecurityException|org.json.JSONException unavailable){/* retain the ordinary route without a usable signed binding */}
    }
    private void supplementMeasurement(JSONObject original,JSONObject result,ControlCognitiveTasks.Execution execution)throws Exception{
        JSONObject pin=original.optJSONObject("measurementBinding"),blocker=result.optJSONObject("blocker");
        if(pin==null||!"unresolved".equals(result.opt("state"))||blocker==null||
            !"linguistic-or-formal-evidence".equals(blocker.opt("kind"))||!result.isNull("meaning")||
            result.optJSONArray("interpretations")!=null&&result.getJSONArray("interpretations").length()>0)return;
        JSONObject query=measurement(original);if(query==null)return;
        String id=pin.getString("id");execution.checkCancelled();
        JSONObject binding=resolveAccepted(query,id),body=binding.getJSONObject("mechanism");
        validateMeasurement(query,body);
        JSONObject request=new JSONObject().put("operation","cognition.development.mechanism.execute")
            .put("requestId",original.getString("requestId")).put("memory_bytes",original.getLong("memory_bytes"))
            .put("mechanism",body).put("input",query.get("input")).put("grant",query.get("grant"));
        JSONObject observed=cognitiveQuantum(request);
        execution.checkCancelled();resolveAccepted(query,id);
        JSONObject receipt=observed.getJSONObject("receipt");
        if(!body.getString("revision").equals(observed.opt("mechanismRevision"))||
            !"completed".equals(observed.opt("state"))||!Boolean.TRUE.equals(observed.opt("outputTypeSatisfied"))||
            receipt.getLong("nativeStepsTotal")!=1||receipt.getLong("primitiveWorkTotal")<=0||
            receipt.getLong("primitiveWorkTotal")>query.getJSONObject("grant").getLong("primitiveWork")||
            observed.getJSONArray("result").length()!=1)throw new SecurityException("measurement_receipt_changed");
        double value=observed.getJSONArray("result").getDouble(0);
        if(!Double.isFinite(value))throw new SecurityException("invalid_measurement_result");
        result.put("originalBlocker",blocker).put("acceptedRevision",id).put("receipt",receipt)
            .put("sourceRoots",binding.getJSONArray("sourceRoots")).put("state","answered").put("phase","done")
            .put("answers",new JSONObject().put("status","scoped-estimate").put("evidenceDigest",binding.getString("evidenceDigest"))
                .put("observedFact",false).put("consumer",ESTIMATE).put("closureComplete",true))
            .put("objectiveComplete",true).put("blocked",false).put("answer",query.getString("capability")+" ≈ "+value+
                " "+query.getString("outputUnit")+(query.getBoolean("french")?" (estimation du modèle)":" (model estimate)"));
        result.remove("blocker");result.remove("blockKind");
    }
    private JSONObject resolveAccepted(JSONObject request,String pinned)throws Exception{
        return cognition.acceptedResolve(request.getString("project"),request.getString("capability"),request.getString("consumer"),
            acceptedRuntimeIdentity(),pinned,request.get("input"),request.getJSONObject("grant"));
    }
    private JSONObject runAcceptedMechanism(JSONObject request,ControlCognitiveTasks.Execution execution)throws Exception{
        String pinned=request.getJSONObject("acceptedBinding").getString("id");
        JSONObject binding=resolveAccepted(request,pinned),mechanism=binding.getJSONObject("mechanism"),policy=binding.getJSONObject("resourcePolicy");
        JSONObject nativeRequest=new JSONObject().put("operation","cognition.development.mechanism.execute").put("mechanism",mechanism)
            .put("input",request.get("input")).put("grant",request.getJSONObject("grant")).put("requestId",request.getString("requestId"))
            .put("memory_bytes",request.getLong("memory_bytes")).put("hostEvidenceDependencies",request.getJSONObject("hostEvidenceDependencies"));
        JSONObject result=ControlNativeCognition.runComputation(nativeRequest,execution,slice->{
            execution.checkCancelled();resolveAccepted(request,pinned);
            JSONObject cursor=slice.optJSONObject("checkpoint");long steps=0,work=0;
            if(cursor!=null){
                JSONObject state=cursor.getJSONObject("state");
                if(!mechanism.getString("revision").equals(state.getJSONObject("mechanism").getString("revision"))||
                    !ControlAcceptedMechanisms.pin(ControlCognitiveStore.acceptedValue(request.get("input"))).equals(
                        ControlAcceptedMechanisms.pin(ControlCognitiveStore.acceptedValue(state.get("input")))))
                    throw new SecurityException("accepted_continuation_changed");
                steps=state.getLong("transitions");work=state.getLong("primitiveWork");
            }
            long remainingSteps=policy.getLong("steps")-steps,remainingWork=policy.getLong("primitiveWork")-work;
            if(steps<0||work<0||remainingSteps<=0||remainingWork<=0){
                return new JSONObject().put("state","suspended").put("complete",false).put("objectiveComplete",false)
                    .put("checkpoint",cursor==null?JSONObject.NULL:cursor).put("progress",new JSONObject().put("zeroProgress",true))
                    .put("blockKind","accepted-resource-policy").put("blocker",new JSONObject().put("kind","accepted-policy-exhausted"));
            }
            JSONObject grant=slice.getJSONObject("grant");
            grant.put("steps",Math.min(grant.getLong("steps"),remainingSteps)).put("primitiveWork",Math.min(grant.getLong("primitiveWork"),remainingWork))
                .put("memoryBytes",Math.min(grant.getLong("memoryBytes"),policy.getLong("memoryBytes")));
            JSONObject observed=cognitiveQuantum(slice);execution.checkCancelled();resolveAccepted(request,pinned);
            JSONObject receipt=observed.getJSONObject("receipt");
            if(receipt.getLong("nativeStepsTotal")>policy.getLong("steps")||receipt.getLong("primitiveWorkTotal")>policy.getLong("primitiveWork")||
                !mechanism.getString("revision").equals(observed.getString("mechanismRevision")))
                throw new SecurityException("accepted_execution_receipt_changed");
            return observed;
        });
        execution.checkCancelled();resolveAccepted(request,pinned);
        if("completed".equals(result.optString("state"))&&Boolean.TRUE.equals(result.opt("outputTypeSatisfied"))){
            result.put("objectiveComplete",true).put("blocked",false);result.remove("blockKind");
        }
        return result.put("acceptedRevision",pinned).put("qualifiedScope",new JSONObject().put("project",request.getString("project"))
            .put("capability",request.getString("capability")).put("consumer",request.getString("consumer"))
            .put("evidenceDigest",binding.getString("evidenceDigest")).put("authority",binding.getString("authority")))
            .put("generalIntelligenceQualified",false);
    }
    private JSONObject cognitiveQuantum(JSONObject request)throws Exception{
        updateDeviceHealth();return nativeCall(request,true);
    }
    JSONObject converseTransient(JSONObject original,JSONObject context,java.util.function.BooleanSupplier cancelled)throws Exception{
        conversationalCancellation.set(cancelled);
        try{return ControlNativeCognition.runTransient(original,context,this::cognitiveQuantum,cancelled);}
        finally{conversationalCancellation.remove();}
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
                JSONObject task=tasks.task(id);JSONArray provenance=task.optJSONArray("conversationSources");boolean associated=false;
                if(provenance!=null)for(int i=0;i<provenance.length();i++)if(conversation.equals(provenance.getString(i)))associated=true;
                if(!associated)throw new SecurityException("conversation_task_scope_changed");
                if(cancelled.getAsBoolean()&&!stopSent){taskAction(id,"cancel");stopSent=true;continue;}
                String state=task.optString("status");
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
        conversationalCancellation.set(cancelled);try{return execute(request);}finally{conversationalCancellation.remove();}
    }
    void cancelInvocation(String id){signalNative(id);}
    private JSONObject nativeCall(JSONObject request)throws Exception{
        return nativeCall(request,false);
    }
    private JSONObject nativeCall(JSONObject request,boolean authenticatedContinuation)throws Exception{
        java.util.function.BooleanSupplier stopped=conversationalCancellation.get();
        if(stopped!=null&&stopped.getAsBoolean())throw new InterruptedException("conversation_cancelled");
        String id=request.optString("requestId","");if(id.isEmpty())return authenticatedContinuation?NativeControlKernel.callAuthenticatedContinuation(request):NativeControlKernel.call(request);
        NativeControlKernel.call(new JSONObject().put("operation","foundation.prepare").put("requestId",id));
        try{ControlCognitiveTasks.Execution execution=currentExecution.get();if(execution!=null)execution.checkCancelled();
            java.util.function.BooleanSupplier cancelled=conversationalCancellation.get();if(cancelled!=null&&cancelled.getAsBoolean())throw new InterruptedException("conversation_cancelled");
            return authenticatedContinuation?NativeControlKernel.callAuthenticatedContinuation(request):NativeControlKernel.call(request);}
        finally{try{NativeControlKernel.call(new JSONObject().put("operation","foundation.release").put("requestId",id));}catch(Exception activeOwnsItsSignal){}}
    }
    private JSONObject executePartnerTask(JSONObject request,ControlCognitiveTasks.Execution execution)throws Exception{
        JSONObject checkpoint=execution.checkpoint(),proposal=request.getJSONObject("proposal");String id=checkpoint.optString("partner_request_id","");
        if(id.isEmpty()){
            id="cognitive-"+execution.taskId();proposal.put("request_id",id);
            execution.checkpoint(checkpoint.put("partner_request_id",id).put("stage","partner_dispatch_started"));
            checkpoint.put("submission",execute(request));execution.checkpoint(checkpoint);}
        String pkg=proposal.getString("package");
        for(;;){execution.checkCancelled();JSONObject observed=AppBridge.operation(app,pkg,id,false);
            checkpoint.put("observation",observed).put("stage","awaiting_partner_completion");execution.checkpoint(checkpoint);
            String status=observed.optString("status","outcome_unknown");
            if(status.equals("completed")){
                boolean metadata=java.util.Set.of("status","diagnostics.summary","capabilities","rounder.inventory.meta","rounder.inventory.page").contains(proposal.optString("action"));
                return new JSONObject().put("ok",metadata&&observed.optBoolean("ok",false)).put("request_id",id).put("package",pkg).put("observation",observed)
                    .put("provider_completed",true).put("postconditions_independently_verified",false).put("scope",metadata?"signed_provider_metadata":"provider_report_only")
                    .put("error",metadata?"":"The provider finished; independent artifact postconditions still require verification");}
            if(!(status.equals("accepted")||status.equals("running")||status.equals("queued")||status.equals("pending")))return new JSONObject().put("ok",false).put("request_id",id)
                .put("package",pkg).put("observation",observed).put("error","Signed operation needs reconciliation; it will not be replayed automatically");
            Thread.sleep(1000);
        }
    }
    private JSONObject acquireSource(JSONObject request)throws Exception{
        String content=request.optString("content",request.optString("text",""));if(content.isEmpty())throw new IllegalArgumentException("source_content_required");
        String digest=sha256(content),expected=request.optString("sha256","");if(!expected.isEmpty()&&!expected.equals(digest))throw new SecurityException("source_digest_changed");
        String project=request.optString("project","General"),retention=request.optString("retention","conversation");boolean independent=retention.equals("project");
        String conversation=request.optString("conversation_id",request.optString("conversationId","workspace"));
        String id="acquired:"+sha256(canonical(new JSONArray().put(project).put(independent?"":conversation)
            .put(request.optString("uri","")).put(request.optString("revision",digest)).put(digest)));
        if(cognition.metadataSnapshot().getJSONObject("tombstones").has("source:"+sha256(id)))id="acquired:"+UUID.randomUUID();
        String scope=independent?"project:"+project:"conversation:"+conversation;
        JSONObject source=new JSONObject().put("id",id).put("kind",independent?"project":"conversation").put("project",project).put("conversation_id",independent?"":conversation)
            .put("text",content).put("sha256",digest).put("uri",request.optString("uri","")).put("revision",request.optString("revision",digest));
        JSONObject receipt=cognition.apply("source.put",source,scope);
        cognition.apply("memory.put",new JSONObject().put("project",project).put("subject",request.optString("title","Imported source")).put("predicate","source_passage")
            .put("sourceSpan",new JSONObject().put("source_id",id).put("start",0).put("end",content.length())).put("epistemic","observation")
            .put("source_ids",new JSONArray().put(id)).put("importance",.65),scope);
        JSONObject result=new JSONObject().put("source_id",id).put("sha256",digest).put("retention",retention).put("receipt",receipt)
            .put("understanding","exact source retained; inferred semantics require separate evidence");
        if(NativeControlKernel.available()&&request.optBoolean("analyze_source",true)){
            JSONObject analysisRequest=new JSONObject().put("operation","reasoning.analyze_source").put("files",new JSONArray().put(new JSONObject().put("source",content)
                .put("language",request.optString("language","text")).put("path",request.optString("title","source")).put("revision",request.optString("revision",digest))));
            if(request.has("requestId"))analysisRequest.put("requestId",request.getString("requestId"));if(request.has("memory_bytes"))analysisRequest.put("memory_bytes",request.getLong("memory_bytes"));
            try{JSONObject analysis=nativeCall(analysisRequest);result.put("analysis",analysis);
                cognition.apply("memory.put",new JSONObject().put("project",project).put("subject",id).put("predicate","source_structure").put("value",analysis).put("text",analysis.toString())
                    .put("epistemic","inference").put("source_ids",new JSONArray().put(id)).put("importance",.7),scope);
            }catch(InterruptedException stopped){throw stopped;}catch(Exception unavailable){result.put("analysis_status","unavailable_for_this_source");}
        }
        changed();return result;
    }
    private JSONObject observeScreen()throws Exception{
        // A sample is returned only to this immediate interaction. Neither the
        // hierarchy nor the pixels are durable Knowledge or a worker receipt.
        JSONObject observed=ControlScreenContext.observe();
        java.util.function.BooleanSupplier cancelled=conversationalCancellation.get();
        if(cancelled!=null&&cancelled.getAsBoolean())throw new InterruptedException("conversation_cancelled");
        return observed;
    }
    private JSONObject interpretScreen(JSONObject request)throws Exception{
        if(currentExecution.get()!=null)throw new SecurityException("screen_interpret_requires_transient_owner_interaction");
        return ControlVisualObservation.interpret(request,conversationalCancellation.get(),NativeControlKernel::call);
    }
    private JSONObject observePresence(JSONObject request)throws Exception{
        JSONObject value=new JSONObject();for(String field:new String[]{"gesture","horizontal","vertical","scale","quiet","visible"})if(request.has(field))value.put(field,request.get(field));
        String sourceId="control:local-presence-host";
        cognition.apply("source.put",new JSONObject().put("id",sourceId).put("kind","device").put("project","Control")
            .put("text","Local Control touch and visibility observations; no sensor or action authority is transferred."),"device:control");
        JSONObject all=cognition.metadataSnapshot().getJSONObject("records");JSONArray supersedes=new JSONArray();
        for(java.util.Iterator<String> it=all.keys();it.hasNext();){JSONObject row=all.getJSONObject(it.next());
            if(row.optString("subject").equals("Elysium")&&row.optString("predicate").equals("embodiment_state")&&row.optBoolean("active",true))supersedes.put(row.getString("id"));}
        JSONObject receipt=cognition.apply("world.observe",new JSONObject().put("subject","Elysium").put("predicate","embodiment_state").put("project","Control")
            .put("value",value).put("epistemic","observation").put("supersedes",supersedes).put("source_ids",new JSONArray().put(sourceId)),"device:control");changed();return receipt;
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
        if(evolution!=null){
            invocation=new JSONObject().put("operation","evolution.invoke").put("skill_id",request.optString("skill_id","primary"))
                .put("project",project).put("source_generation",checkpoint.getString("source_generation")).put("domain",request.getJSONObject("domain"));
            if(!conversation.isEmpty())invocation.put("conversation_id",conversation);
            cognition.apply("memory.put",new JSONObject().put("project",project).put("subject",request.optString("skill_id","Constructed mechanism"))
                .put("predicate","native_executable_invocation").put("value",invocation).put("epistemic","observation")
                .put("source_ids",new JSONArray().put(retained.getString("id"))),scope);
        }
        return new JSONObject().put("status",evolution==null?"validated_source_only":"validated_scoped_mechanism").put("competence_acquired",evolution!=null).put("synthesis",synthesis)
            .put("evolution",evolution==null?JSONObject.NULL:evolution).put("knowledge_receipt",receipt).put("invocation",invocation==null?JSONObject.NULL:invocation)
            .put("scope","Example-constrained integer expression; passed withheld observations. General language, engineering and generalization remain unqualified.");
    }
    private void recordExperience(String operation,JSONObject result,JSONObject request,long elapsed,boolean completed){
        try{String project=request.optString("project","General"),conversation=request.optString("conversation_id",request.optString("conversationId",""));
            String digest=sha256(result.toString()),id="task-result:"+sha256(project)+":"+operation+":"+digest+(conversation.isEmpty()?"":":"+conversation),event="experience:"+sha256(id);
            if(cognition.metadataSnapshot().getJSONObject("records").has(event))return;
            String scope=conversation.isEmpty()?"task:"+id:"conversation:"+conversation;
            JSONArray evidence=new JSONArray(),recordEvidence=new JSONArray();String nativeContext="";
            if(operation.equals(ControlNativeCognition.OPERATION)){
                JSONObject context=result.optJSONObject("context");
                if(context!=null){evidence=new JSONArray(context.getJSONArray("sourceDependencies").toString());nativeContext=result.optString("contextRecordId","");
                    JSONArray roots=result.optJSONArray("sourceRoots");
                    if(roots!=null)for(int i=0;i<roots.length();i++)evidence.put(roots.getString(i));}
                else{String utterance=ControlNativeCognition.sourceIdentity(request);if(cognition.sourceSnapshot(utterance)!=null)evidence.put(utterance);}
            }else if(operation.startsWith("cognition.")){
                ControlCognitiveTasks.Execution running=currentExecution.get();
                JSONObject provenance=ControlNativeCognition.evidenceDependencies(cognition.metadataSnapshot(),request,result,running==null?null:running.checkpoint());
                evidence=provenance.getJSONArray("source_ids");recordEvidence=provenance.getJSONArray("record_ids");
            }
            if(evidence.length()==0){
                JSONObject source=new JSONObject().put("id",id).put("kind",conversation.isEmpty()?"task":"conversation").put("project",project)
                    .put("text","Executed "+operation+"; output SHA-256 "+digest+"; returned successfully: "+completed);
                if(!conversation.isEmpty())source.put("conversation_id",conversation);cognition.apply("source.put",source,scope);evidence.put(id);
            }
            boolean verified=result.optBoolean("verified",false)||result.optBoolean("proof_verified",false);
            // Cognitive operations must explicitly establish objective completion.
            // Retain legacy execution appraisal for non-cognitive operations;
            // grounded reasoning has already established a replayed fixed point.
            boolean objectiveComplete=completed&&result.optBoolean("objectiveComplete",!operation.startsWith("cognition."));
            cognition.apply("experience",new JSONObject().put("id",event).put("project",project).put("subject","Control").put("predicate","computation_executed").put("value",operation)
                .put("source_ids",evidence).put("epistemic","observation").put("elapsed_ms",elapsed).put("completion_observed",completed).put("objective_completion_observed",objectiveComplete)
                .put("native_origin",ControlNativeCognition.SCHEMA).put("native_context_record",nativeContext).put("native_evidence_records",recordEvidence)
                .put("appraisal",new JSONObject().put("progress",objectiveComplete?1:completed?0:-1).put("uncertainty",verified?0:1)
                    .put("effort",Math.min(1,Math.log1p(Math.max(0,elapsed))/Math.log1p(3600000))).put("agency",1)),scope);
        }catch(Exception unavailable){persistenceIssue="A computational result could not be linked to durable experience";}
    }
    synchronized JSONObject forgetConversation(String id)throws Exception{
        if(id==null||id.isBlank())throw new IllegalArgumentException("conversation_id_required");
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
        }).put("task_deletion",work[0]);changed();
        if(!work[0].optBoolean("complete",false))throw new java.io.IOException("source_deletion_waiting_for_active_workers");
        if(!journal.edit().remove(intent).remove(key).commit())throw new java.io.IOException("source_deletion_receipt_not_durable");
        return result;
    }
    private synchronized JSONObject forgetMemory(String id)throws Exception{
        android.content.SharedPreferences journal=app.getSharedPreferences("native_cognition_lifecycle",Context.MODE_PRIVATE);
        String intent="delete-memory:"+id,key="delete-memory-evidence:"+id,targetsKey="delete-memory-records:"+id;
        Set<String> ids=deletionEvidence(journal,key,id),targets=deletionEvidence(journal,targetsKey,id),deleted=new LinkedHashSet<>();
        addEvidenceIdentities(targets,ControlNativeCognition.dependentRecords(cognition.metadataSnapshot(),id));ids.addAll(targets);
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
        changed();if(!work[0].optBoolean("complete",false))throw new java.io.IOException("memory_deletion_waiting_for_active_workers");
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
    }
    private synchronized void recoverWorkAdmission()throws Exception{
        // Recovery and foreground admission share the same monitor.
        if(instance!=this)return;
        recoverPendingDeletions();
        tasks.setExecutionAvailable(serviceAvailable||visibleOwners.get()>0);
        if(persistenceIssue.startsWith("Deletion is checkpointed")||persistenceIssue.startsWith("Work is waiting"))persistenceIssue="";
    }
    private void scheduleStorageRecovery(){
        if(instance!=this||!hostActive.get()||writeAttempts.get()>=WRITE_RETRY_LIMIT||!tasks.transientWritePending()
            ||!recoveryScheduled.compareAndSet(false,true))return;
        try{
            maintenance.schedule(this::recoverStorage,writeAttempts.get()==0?100:500,java.util.concurrent.TimeUnit.MILLISECONDS);
        }catch(java.util.concurrent.RejectedExecutionException closed){recoveryScheduled.set(false);}
    }
    private void recoverStorage(){
        try{
            if(instance!=this||!hostActive.get()||writeAttempts.get()>=WRITE_RETRY_LIMIT||!tasks.transientWritePending())return;
            writeAttempts.incrementAndGet();
            // The queue verifies its prior seal, drains holders and leaves
            // dispatch closed until the deletion journal is reconciled.
            if(tasks.recoverTransientWrite())recoverWorkAdmission();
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
    public JSONObject snapshot(){
        try{JSONObject state=cognition.snapshot(),work=tasks.snapshot();JSONArray world=state.optJSONArray("world");if(world==null)world=new JSONArray();
            work.put("persistenceRetryCount",writeAttempts.get()).put("persistenceRetryLimit",WRITE_RETRY_LIMIT);
            return state.put("world",new JSONObject().put("records",world)).put("tasks",work.optJSONArray("tasks")).put("work",work).put("health",health)
                .put("native",nativeState).put("capabilities",capabilities(state,work)).put("evolution",evolutionResults(work)).put("persistence_issue",persistenceIssue).put("observed_at_ms",System.currentTimeMillis());
        }catch(Exception failure){try{return new JSONObject().put("error","Cognitive state unavailable").put("tasks",new JSONArray()).put("memory",new JSONArray()).put("capabilities",new JSONArray()).put("native",nativeState);}
            catch(Exception impossible){throw new IllegalStateException(impossible);}}
    }
    private JSONArray capabilities(JSONObject state,JSONObject work)throws Exception{
        JSONArray out=new JSONArray();for(String[] row:new String[][]{{"reasoning.solve_linear","Exact linear constraints"},{"reasoning.deduce","Evidence and proof checking"},
            {"cognition.interact","Acquired language and semantic interaction"},{"cognition.program.run","Resumable native programs"},
            {"cognition.language.learn","Language acquisition from original evidence"},{"cognition.language.translate","Translation within acquired knowledge"},
            {"cognition.language.interpret","Source-bound discourse and reference interpretation"},
            {"cognition.language.document.acquire","Source-pinned ordinary document interpretation and conditional semantic evidence"},{"cognition.language.analyze_form","Productive morphological analysis"},
            {"cognition.language.document.question","Acquire source text, interpret a natural-language question, derive, replay and query conditional evidence"},
            {"cognition.language.learn_paraphrase","Acquire lexical meaning from ordinary paraphrases"},{"cognition.language.learn_correction","Retain evidenced linguistic corrections"},
            {"cognition.language.investigate","Investigate missing lexical meaning"},{"cognition.language.ground","Ground lexical meaning in executed behavior"},
            {"cognition.induction.start","Construct behavior from original source productions"},{"cognition.acquire.start","Acquire and independently assess operational knowledge"},
            {"cognition.plan.search","Planning with acquired transitions"},{"cognition.engineering.construct","Source-guided program construction"},
            {"cognition.plan.regress","Prerequisites for unresolved goals"},
            {"cognition.plan.replan","Replan from observed outcomes without replaying completed actions"},
            {"cognition.engineering.repository.graph","Source-pinned dependencies, change impact and defect hypotheses"},
            {"cognition.engineering.repair.investigate","Source-pinned repair search and frozen developmental regression comparison"},
            {"cognition.engineering.compare","Compare implementations against independent cases and retained baselines"},
            {ControlLawSearch.OP,"Investigate measured relationships and verify the resulting numerical model"},
            {"cognition.development.discover","Discover and reuse executable mechanisms"},
            {"cognition.development.mechanism.execute","Inspect actual computational dependencies"},
            {"cognition.development.architecture.transform","Construct preservation-aware executable architectures"},
            {"cognition.development.representation.deficiency","Investigate missing observable distinctions"},
            {"cognition.development.compare","Compare actual output quality and downstream usefulness"},
            {"cognition.development.interaction.compare","Measure producer and consumer interactions"},
            {"cognition.development.review.prepare","Prepare an evidence-bound successor review"},
            {"cognition.development.numerical.expand","Construct trainable matrix, recurrent and interaction modules"},
            {"cognition.development.numerical.connect","Compose trained stages through checked measurement and unit bindings"},
            {"cognition.development.numerical.compact","Remove unreachable computation while retaining live parameters and source history"},
            {"cognition.development.numerical.package","Prepare a typed numerical or hybrid candidate for independent review"},
            {"cognition.development.numerical.sequence.prepare","Prepare compact typed variable-length recurrent computation"},
            {"cognition.development.numerical.sequence.package","Package sequence readout for existing qualified consumer"},
            {"cognition.development.numerical.sequence.fit","Train selected recurrent parameters with retained window state and Adam history"},
            {"cognition.development.numerical.sequence.grow","Extend typed sequence with a neutral trainable residual"},
            {"cognition.development.numerical.sequence.migrate","Preserve numerical values while explicitly pruning neutral suffixes and migrating parameter history"},
            {"cognition.development.numerical.sequence.compare","Compare frozen recurrent revisions on disjoint evaluation and retention sequences"},
            {"cognition.development.numerical.fit","Fit native numerical candidates with retained optimizer state"},
            {"cognition.development.numerical.grow","Investigate residuals and construct zero-gated numerical successors"},
            {"cognition.development.numerical.compare","Measure numerical candidates on disjoint evidence"},
            {"cognition.development.numerical.compose","Execute numerical results through compatible WP09 consumers"},
            {"reasoning.analyze_binary","Byte-grounded binary symbols, relocations and dependencies"},
            {"cognition.science.start","Hypotheses and experimental discrimination"},
            {"cognition.science.revise","Revise scientific evidence and reuse exact model predictions"},
            {"cognition.visual.learn","Acquire source-bound visual symbols"},{"cognition.visual.recognize","Interpret acquired visual features"},
            {"cognition.visual.track","Compare native visual regions through time"},
            {"reasoning.counterfactual","Counterfactual investigation"},{"reasoning.synthesize","Example-guided program construction"},{"reasoning.discriminate","Hypothesis experiments"},
            {"reasoning.analyze_source","Source structure analysis"},{"evolution.optimize","Verified component evolution"},{"foundation.program.execute","Asterion native computation"}})
            out.put(new JSONObject().put("id",row[0]).put("title",row[1]).put("status",NativeControlKernel.available()?"available":"source").put("qualified",false));
        out.put(new JSONObject().put("id","memory.recall").put("title","Scoped persistent memory").put("status","available").put("qualified",false));
        out.put(new JSONObject().put("id",SCREEN_INTERPRET).put("title","Interpret current screen with an explicitly chosen acquired visual model")
            .put("status",NativeControlKernel.available()?"available":"source").put("transientOnly",true).put("requiresExplicitModel",true).put("qualified",false));
        out.put(new JSONObject().put("id","native.language.general").put("title","General conversational language").put("status","not_acquired").put("qualified",false));
        out.put(new JSONObject().put("id","native.voice").put("title","Native conversational voice").put("status","not_acquired").put("qualified",false));
        JSONArray memory=state.optJSONArray("memory");
        if(memory!=null)for(int i=0;i<memory.length();i++){
            JSONObject row=memory.optJSONObject(i);if(row==null||!row.optBoolean("active",true)||!row.optString("predicate").equals("native_executable_invocation"))continue;
            JSONObject invocation=row.optJSONObject("value");if(invocation==null)continue;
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
            if(req!=null&&(operation(req).startsWith("evolution.")||operation(req).startsWith("cognition.development.")||operation(req).equals("competence.construct")))out.put(task);}return out;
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
