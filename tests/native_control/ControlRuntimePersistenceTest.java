package com.asterion.control;

import android.content.Context;
import android.content.SharedPreferences;
import org.json.JSONArray;
import org.json.JSONObject;
import java.io.SyncFailedException;
import java.lang.reflect.Field;
import java.nio.charset.StandardCharsets;
import java.nio.file.AccessDeniedException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.security.KeyStore;
import java.security.MessageDigest;
import java.security.Security;
import java.util.Arrays;
import java.util.concurrent.TimeUnit;
import java.util.concurrent.atomic.AtomicInteger;
import javax.crypto.spec.SecretKeySpec;

import static com.asterion.control.ControlRuntimeIntegrationTest.*;

/** Real host runtime, encrypted scheduler and JVM restarts. Android services,
 * keystore and Horn responses are synthetic. No external actions or device. */
public final class ControlRuntimePersistenceTest {
    private static final String ID="host-durable-clock",PRIVATE="fixture-pending-removal";
    private static int checks;
    private static void check(boolean ok,String message){
        checks++;if(!ok)throw new AssertionError(message);
    }
    private interface Condition{boolean ready()throws Exception;}
    private static void waitFor(Condition done,String message)throws Exception{
        long end=System.nanoTime()+TimeUnit.SECONDS.toNanos(7);
        while(System.nanoTime()<end){if(done.ready())return;Thread.sleep(10);}
        throw new AssertionError(message);
    }
    private static JSONObject work(ControlCognitionRuntime runtime)throws Exception{return runtime.snapshot().getJSONObject("work");}
    private static JSONObject row(byte[] bytes)throws Exception{
        JSONObject wrapper=new JSONObject(new String(bytes,StandardCharsets.UTF_8));
        JSONArray rows=new JSONObject(wrapper.getString("content")).getJSONArray("tasks");
        for(int i=0;i<rows.length();i++)if(ID.equals(rows.getJSONObject(i).opt("id")))return rows.getJSONObject(i);
        return new JSONObject();
    }
    private static final class Fault implements ControlCognitiveTasks.Codec{
        final ControlCognitiveTasks.Codec real;
        final Path file;
        final SharedPreferences journal;
        final String mode;
        final AtomicInteger faults=new AtomicInteger();
        final java.util.List<Long> faultTimes=new java.util.concurrent.CopyOnWriteArrayList<>();
        volatile byte[] prior;
        volatile boolean restored;
        Fault(ControlCognitiveTasks.Codec real,Path file,SharedPreferences journal,String mode){
            this.real=real;this.file=file;this.journal=journal;this.mode=mode;
        }
        public byte[] open(byte[] bytes)throws Exception{return real.open(bytes);}
        public byte[] seal(byte[] bytes)throws Exception{
            if(restored)return real.seal(bytes);
            JSONObject task=row(bytes);
            boolean initial=faults.get()==0;
            boolean selected=(mode.equals("pause")||mode.equals("cancel"))?mode.equals(task.opt("requestedControl")):
                mode.equals("submit")?"ready".equals(task.opt("reason")):
                mode.equals("uncertain")?"completed".equals(task.opt("status")):"reasoning_checkpointed".equals(task.opt("reason"));
            if((initial&&!selected)||(!initial&&!mode.equals("exhaust")&&!mode.equals("halt")))return real.seal(bytes);
            if(initial){
                prior=Files.exists(file)?Files.readAllBytes(file):null;
                if(mode.equals("journal"))journal.edit().putBoolean("delete:"+PRIVATE,true).commit();
                if(mode.equals("changed")){
                    // Only the fresh synthetic fixture directory is writable.
                    prior[prior.length-1]^=1;Files.write(file,prior);
                }
            }
            faultTimes.add(System.nanoTime());faults.incrementAndGet();
            if(mode.equals("denied"))throw new AccessDeniedException("fixture");
            if(mode.equals("unknown"))throw new java.io.IOException("unclassified_fixture");
            throw new SyncFailedException("simulated_temporary_device_sync");
        }
    }
    private static void fakeKeys()throws Exception{
        TestProvider provider=new TestProvider();Security.addProvider(provider);
        KeyStore keys=KeyStore.getInstance("AndroidKeyStore",provider);keys.load(null);
        for(String alias:new String[]{"asterion_control_native_memory_v1","asterion_control_native_work_v1"}){
            byte[] raw=MessageDigest.getInstance("SHA-256").digest(("host-write-test:"+alias).getBytes(StandardCharsets.UTF_8));
            keys.setKeyEntry(alias,new SecretKeySpec(raw,"AES"),null,null);
        }
    }
    private static void run(String mode,Path directory)throws Exception{
        check(Files.isRegularFile(directory.resolve(".synthetic-host-test")),"Missing isolated host fixture");
        fakeKeys();
        Context context=new Context(directory.toFile());
        SharedPreferences journal=context.getSharedPreferences("native_cognition_lifecycle",Context.MODE_PRIVATE);
        ControlCognitionRuntime runtime=ControlCognitionRuntime.get(context);
        Field queueField=ControlCognitionRuntime.class.getDeclaredField("tasks");queueField.setAccessible(true);
        ControlCognitiveTasks queue=(ControlCognitiveTasks)queueField.get(runtime);
        Field codec=ControlCognitiveTasks.class.getDeclaredField("codec");codec.setAccessible(true);
        Path file=directory.resolve("native-cognition-v1/work/cognitive-tasks.sealed");
        Fault fault=new Fault((ControlCognitiveTasks.Codec)codec.get(queue),file,journal,mode);
        codec.set(queue,fault);
        Slices probe=new Slices();NativeControlKernel.reasoning=probe;
        boolean reopening=mode.equals("recover"),control=mode.equals("pause")||mode.equals("cancel");
        boolean pendingStop=mode.equals("pending-stop");
        java.util.concurrent.CountDownLatch entered=new java.util.concurrent.CountDownLatch(1),release=new java.util.concurrent.CountDownLatch(1);
        if(control)NativeControlKernel.reasoning=request->{
            entered.countDown();
            if(!release.await(10,TimeUnit.SECONDS))throw new AssertionError("Owner control fixture did not release");
            return probe.slice(request);
        };
        if(reopening){
            fault.restored=true;
            JSONObject saved=task(runtime,ID);
            check(saved.getLong("attempts")==1&&saved.getJSONObject("checkpoint").getJSONObject("continuation").getInt("completedWork")==1,
                "Fresh JVM did not recover the precise sealed prefix");
        }
        runtime.attach();
        if(pendingStop){
            Field maintenance=ControlCognitionRuntime.class.getDeclaredField("maintenance");maintenance.setAccessible(true);
            ((java.util.concurrent.ExecutorService)maintenance.get(runtime)).execute(()->{
                entered.countDown();
                try{release.await(10,TimeUnit.SECONDS);}catch(InterruptedException stopped){Thread.currentThread().interrupt();}
            });
            check(entered.await(7,TimeUnit.SECONDS),"No pending-recovery barrier");
        }
        if(!reopening){
            JSONObject spec=reasoning(ID);
            if(mode.equals("journal"))spec.getJSONObject("request").put("conversationId",PRIVATE);
            if(mode.equals("uncertain")){
                spec=specification(ID,"source.acquire");
                spec.getJSONObject("request").put("content","synthetic local observation").put("analyze_source",false);
            }
            boolean refused=false;try{runtime.submit(spec);}catch(SyncFailedException expected){refused=true;}
            check(refused==mode.equals("submit"),"A synchronous unsuccessful admission was acknowledged");
            if(control){
                check(entered.await(7,TimeUnit.SECONDS),"No native control barrier");
                boolean failed=false;try{runtime.taskAction(ID,mode);}catch(SyncFailedException expected){failed=true;}
                finally{release.countDown();}
                check(failed,"Unsealed owner control was acknowledged");
            }
            waitFor(()->fault.faults.get()>0&&work(runtime).getInt("running")==0,"Fault not observed");
            if(pendingStop){
                boolean failed=false;try{runtime.taskAction(ID,"cancel");}catch(java.io.IOException expected){failed=true;}
                finally{release.countDown();}
                check(failed,"Stop during an outage was falsely acknowledged");
            }
            if(mode.equals("submit")){
                waitFor(()->work(runtime).optString("persistenceProblem").isEmpty(),"Synchronous transient write never recovered");
                check(task(runtime,ID)==null&&probe.calls.isEmpty(),"A rejected submission executed by itself");
                runtime.submit(reasoning(ID));
            }else if(!control&&!mode.equals("uncertain")&&!mode.equals("changed")){
                JSONObject sealed=row(fault.real.open(fault.prior));
                check(sealed.getLong("attempts")==1&&sealed.getJSONObject("checkpoint").getJSONObject("continuation").getInt("completedWork")==1,
                    "Store did not have a one-step committed checkpoint before the outage");
            }
        }
        if(control||pendingStop||mode.equals("denied")||mode.equals("unknown")||mode.equals("changed")){
            if(mode.equals("changed"))waitFor(()->"task_seal_changed".equals(work(runtime).opt("persistenceProblem")),
                "A replaced ciphertext was not detected");
            runtime.detach();runtime.attach();runtime.updateDeviceHealth();
            // A health wake and lifecycle change must not arm a retry for an unsafe fault.
            Thread.sleep(800);
            check(fault.faults.get()==1&&probe.calls.size()==1&&!work(runtime).optString("persistenceProblem").isEmpty(),
                "A failed owner stop, denied, changed or unclassified write was retried: "+mode);
            if(control||pendingStop)check("task_stop_not_durable".equals(work(runtime).opt("persistenceProblem"))
                &&!task(runtime,ID).has("completedAt")&&successCount(runtime,ID)==0,
                "Failed owner stop was followed by a successful appraisal");
            check(!work(runtime).getBoolean("persistenceRetryable")&&Arrays.equals(fault.prior,Files.readAllBytes(file)),
                "An unauthorized recovery rewrote prior evidence");
        }else if(mode.equals("journal")){
            waitFor(()->task(runtime,ID)==null&&journal.getAll().isEmpty(),"Pending deletion was not reconciled after storage recovery");
            check(probe.calls.size()==1&&successCount(runtime,ID)==0,"Deleted work resumed before journal recovery");
        }else if(mode.equals("uncertain")){
            waitFor(()->"reconciliation_required".equals(task(runtime,ID).opt("reason")),"Unknown effect was not quarantined");
            runtime.taskAction(ID,"pause");runtime.taskAction(ID,"resume");runtime.detach();runtime.attach();
            JSONObject quarantined=task(runtime,ID);
            check(quarantined.getInt("attempts")==1&&!quarantined.has("completedAt")&&!quarantined.has("result")
                &&!quarantined.getBoolean("replaySafe"),"An uncertain observation was rerun or fabricated as complete");
        }else{
            if(mode.equals("exhaust")||mode.equals("halt")){
                waitFor(()->fault.faults.get()>=3,"No bounded retries for a transient write");
                runtime.attach();runtime.detach();runtime.updateDeviceHealth();
                // The verified runtime retries eligible transient failures with bounded
                // exponential backoff; observing the job must not reset that backoff.
                waitFor(()->fault.faults.get()>=4,"Persistent transient I/O failure was abandoned");
                for(int i=1;i<4;i++)check(fault.faultTimes.get(i)-fault.faultTimes.get(i-1)
                    >=TimeUnit.MILLISECONDS.toNanos(100L<<(i-1)),"Observer bypassed transient recovery backoff");
                check(work(runtime).getInt("persistenceRetryCount")>=3&&probe.calls.size()==1&&successCount(runtime,ID)==0,
                    "Retry replayed the worker or acknowledged an uncommitted outcome");
                check(Arrays.equals(fault.prior,Files.readAllBytes(file)),"Repeated failure replaced the last committed seal");
                if(mode.equals("halt")){
                    System.out.println("CONTROL_PERSISTENCE_HALTED checks="+checks);System.out.flush();
                    Runtime.getRuntime().halt(0);
                }
                fault.restored=true;runtime.detach();runtime.attach();
            }
            waitFor(()->"completed".equals(task(runtime,ID).opt("status")),"Transient outage left a verified prefix stranded: "+mode);
            JSONObject done=task(runtime,ID);
            check(done.getLong("attempts")==3&&successCount(runtime,ID)==1&&done.getJSONObject("result").getJSONArray("derivations").length()==2,
                "Durable proof was not closed exactly once");
            check(probe.calls.size()==(reopening?2:3)&&work(runtime).getString("persistenceProblem").isEmpty(),
                "Proof replayed an extra slice or left an outage marker");
            int prefix=reopening?1:0;
            for(JSONObject call:probe.calls){
                JSONObject prior=call.optJSONObject("checkpoint");
                check((prior==null?0:prior.getJSONArray("derivations").length())==prefix++,"Wrong proof prefix after recovery");
            }
        }
        runtime.detach();queue.close();
        System.out.println("CONTROL_PERSISTENCE_PASS mode="+mode+" checks="+checks+" faults="+fault.faults.get());
    }
    public static void main(String[] args)throws Exception{
        if(args.length==2){run(args[0],Path.of(args[1]));return;}
        Path root=Files.createTempDirectory("control-host-write-regression-");
        for(String mode:new String[]{"transient","submit","exhaust","denied","unknown","changed","pause","cancel","pending-stop","journal","uncertain","halt","recover"}){
            Path directory=root.resolve(mode.equals("recover")?"halt":mode);
            if(!mode.equals("recover")){Files.createDirectory(directory);Files.createFile(directory.resolve(".synthetic-host-test"));}
            Path log=directory.resolve(mode+".log");
            Process run=new ProcessBuilder(Path.of(System.getProperty("java.home"),"bin","java").toString(),
                "-XX:-UsePerfData","-cp",System.getProperty("java.class.path"),ControlRuntimePersistenceTest.class.getName(),
                mode,directory.toString()).redirectErrorStream(true).redirectOutput(log.toFile()).start();
            if(!run.waitFor(18,TimeUnit.SECONDS)){run.destroyForcibly();throw new AssertionError("Fixture child timed out: "+mode);}
            String text=Files.readString(log);
            check(run.exitValue()==0&&text.contains(mode.equals("halt")?"CONTROL_PERSISTENCE_HALTED":"CONTROL_PERSISTENCE_PASS"),
                "Host persistence fixture failed: "+mode+"\n"+text);
            System.out.print(text);
        }
        System.out.println("CONTROL_PERSISTENCE_ALL_PASS children="+checks+" real_device=false");
    }
}
