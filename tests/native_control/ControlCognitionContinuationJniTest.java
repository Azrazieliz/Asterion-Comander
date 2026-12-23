package com.asterion.control;

import android.content.Context;
import org.json.JSONArray;
import org.json.JSONObject;
import java.nio.file.Files;
import java.security.Security;
import java.util.concurrent.TimeUnit;
import java.util.concurrent.CountDownLatch;
import java.util.concurrent.atomic.AtomicInteger;
import java.util.concurrent.atomic.AtomicReference;
import javax.crypto.Cipher;
import javax.crypto.spec.GCMParameterSpec;
import javax.crypto.spec.SecretKeySpec;

/** Actual JNI, production adapter, encrypted stores and workers; platform services are doubles. */
public final class ControlCognitionContinuationJniTest {
    private static int checks;
    private static void check(boolean value,String reason){checks++;if(!value)throw new AssertionError(reason);}
    private static JSONObject request(String text,String conversation)throws Exception{return new JSONObject()
        .put("text",text).put("conversation_id",conversation).put("project","Cognitive integration").put("language","en")
        .put("requestId","integration:"+java.util.UUID.randomUUID());}
    private static ControlCognitiveTasks tasks(ControlCognitionRuntime runtime)throws Exception{
        java.lang.reflect.Field field=ControlCognitionRuntime.class.getDeclaredField("tasks");field.setAccessible(true);return (ControlCognitiveTasks)field.get(runtime);
    }
    private static String experienceFor(ControlCognitionRuntime runtime,String context)throws Exception{
        JSONObject rows=runtime.snapshot().getJSONObject("records");for(java.util.Iterator<String> it=rows.keys();it.hasNext();){String id=it.next();JSONObject row=rows.getJSONObject(id);
            if("experience".equals(row.optString("category"))&&context.equals(row.optString("native_context_record")))return id;}
        throw new AssertionError("Native result was not linked to its grounded experiential evidence");
    }
    private static JSONObject terminal(ControlCognitiveTasks tasks,String id)throws Exception{
        long end=System.nanoTime()+TimeUnit.SECONDS.toNanos(60);
        while(System.nanoTime()<end){JSONObject task=tasks.task(id);String state=task.optString("status");
            if(java.util.Set.of("completed","failed","paused","cancelled").contains(state)||("blocked".equals(state)&&task.has("result")))return task;
            Thread.sleep(5);}
        throw new AssertionError("Host verification timeout: "+tasks.task(id));
    }
    private static ControlCognitiveTasks.Codec codec(SecretKeySpec key){return new ControlCognitiveTasks.Codec(){
        public byte[] seal(byte[] bytes)throws Exception{Cipher c=Cipher.getInstance("AES/GCM/NoPadding");c.init(Cipher.ENCRYPT_MODE,key);
            byte[] iv=c.getIV(),body=c.doFinal(bytes),out=new byte[iv.length+body.length];System.arraycopy(iv,0,out,0,iv.length);System.arraycopy(body,0,out,iv.length,body.length);return out;}
        public byte[] open(byte[] bytes)throws Exception{Cipher c=Cipher.getInstance("AES/GCM/NoPadding");c.init(Cipher.DECRYPT_MODE,key,new GCMParameterSpec(128,bytes,0,12));return c.doFinal(bytes,12,bytes.length-12);}
    };}
    private static void host(ControlCognitiveTasks tasks)throws Exception{tasks.updateHealth(new JSONObject().put("observed_at_ms",System.currentTimeMillis())
        .put("battery_percent",80).put("charging",true).put("thermal_status",0).put("available_memory_bytes",1L<<30));tasks.setExecutionAvailable(true);tasks.start();}
    private static void durableQuantum()throws Exception{
        java.io.File root=Files.createTempDirectory("native-cognitive-cursor-").toFile();SecretKeySpec key=new SecretKeySpec(new byte[32],"AES");
        ControlCognitiveStore store=new ControlCognitiveStore(new java.io.File(root,"memory"),key);ControlNativeCognition adapter=new ControlNativeCognition(store);
        CountDownLatch returned=new CountDownLatch(1),release=new CountDownLatch(1);AtomicInteger calls=new AtomicInteger();AtomicReference<String> resumedFrom=new AtomicReference<>();
        ControlCognitiveTasks.Handler handler=(input,execution)->adapter.run(new JSONObject(input.toString()).put("requestId","quantum:"+execution.attempt()),execution,q->{
            if(q.optString("operation").equals("cognition.interact")&&"quantum".equals(execution.taskId())&&execution.attempt()>1&&resumedFrom.get()==null)resumedFrom.set(q.getJSONObject("checkpoint").getString("digest"));
            JSONObject result=NativeControlKernel.callAuthenticatedContinuation(q);
            if(q.optString("operation").equals("cognition.interact")&&calls.incrementAndGet()==1){returned.countDown();if(!release.await(10,TimeUnit.SECONDS))throw new AssertionError("pause barrier timed out");}
            return result;
        }).put("ok",true);
        String checkpointDigest;
        try(ControlCognitiveTasks first=new ControlCognitiveTasks(new java.io.File(root,"work"),handler,codec(key))){
            JSONObject q=request("Control uses Knowledge.","durable-quantum").put("operation",ControlNativeCognition.OPERATION)
                .put("objectiveId","quantum-objective").put("memory_bytes",64L<<20).put("grant",new JSONObject().put("work",64).put("transitions",2));
            first.submit(new JSONObject().put("id","quantum").put("objective","Retain exact acquired parsing state").put("request",q)
                .put("replaySafe",true).put("memoryBytes",64L<<20));host(first);
            check(returned.await(20,TimeUnit.SECONDS),"Actual JNI quantum did not execute");first.pause("quantum");release.countDown();
            JSONObject stopped=terminal(first,"quantum");check(stopped.getString("status").equals("paused"),"Owner pause was ignored");
            JSONObject nativeState=stopped.getJSONObject("checkpoint").getJSONObject("nativeCognition");
            checkpointDigest=nativeState.getJSONObject("nativeRequest").getJSONObject("checkpoint").getString("digest");
            check(nativeState.getJSONObject("presentation").getJSONObject("progress").getLong("workTotal")>0,"Completed quantum was lost while acknowledging pause");
            JSONObject intervening=request("Control reads source.","durable-quantum").put("operation",ControlNativeCognition.OPERATION)
                .put("objectiveId","intervening-objective").put("memory_bytes",64L<<20);
            first.submit(new JSONObject().put("id","intervening").put("objective","Learn independent evidence while earlier work is paused")
                .put("request",intervening).put("replaySafe",true).put("memoryBytes",64L<<20));
            check(terminal(first,"intervening").getString("status").equals("completed"),"Intervening semantic evidence was not retained");
        }
        try(ControlCognitiveTasks reopened=new ControlCognitiveTasks(new java.io.File(root,"work"),handler,codec(key))){
            host(reopened);reopened.resume("quantum");JSONObject task=terminal(reopened,"quantum");
            check(task.getString("status").equals("completed"),"Retained native work did not finish: "+task.optString("error"));
            check(checkpointDigest.equals(resumedFrom.get()),"Process reconstruction replayed completed parsing from the beginning");
            check(task.getJSONObject("result").getString("answer").equals("Control uses Knowledge."),"Resumed meaning changed");
            check(task.getJSONObject("result").getJSONObject("context").getJSONObject("knowledge").getJSONArray("bases").length()==2,"Paused work discarded intervening knowledge instead of rebasing");
        }
    }
    private static void awaitRemoved(ControlCognitiveTasks tasks,String id)throws Exception{
        long end=System.nanoTime()+TimeUnit.SECONDS.toNanos(30);
        while(System.nanoTime()<end){try{tasks.task(id);}catch(IllegalArgumentException removed){return;}Thread.sleep(5);}
        throw new AssertionError("Revoked native worker did not acknowledge deletion");
    }
    /** Exercise evidence acquired after submission, with real JNI and durable revocation. */
    private static void rebaseDeletionFence()throws Exception{
        java.io.File root=Files.createTempDirectory("native-cognitive-rebase-deletion-").toFile();SecretKeySpec key=new SecretKeySpec(new byte[32],"AES");
        ControlCognitiveStore store=new ControlCognitiveStore(new java.io.File(root,"memory"),key);ControlNativeCognition adapter=new ControlNativeCognition(store);
        AtomicReference<ControlCognitiveTasks> live=new AtomicReference<>();AtomicReference<String> revokedSource=new AtomicReference<>();
        AtomicReference<JSONObject> deletionReceipt=new AtomicReference<>();
        java.util.Map<String,String> beforeRejectedWrite=new java.util.concurrent.ConcurrentHashMap<>();
        java.util.concurrent.atomic.AtomicBoolean first=new java.util.concurrent.atomic.AtomicBoolean(true),deleted=new java.util.concurrent.atomic.AtomicBoolean();
        CountDownLatch returned=new CountDownLatch(1),release=new CountDownLatch(1);
        ControlCognitiveTasks.Handler handler=(input,execution)->{
            String late=input.optString("reviewLateCheckpoint","");
            if(!late.isEmpty()){
                beforeRejectedWrite.put(execution.taskId(),ControlCognitiveTasks.requestSha256(execution.checkpoint()));
                JSONObject forbidden=new JSONObject().put("sourceDependencies",new JSONArray().put(revokedSource.get())).put("retainedPrivateValue","Nexus reads source.");
                if("ordinary".equals(late))execution.checkpoint(forbidden);else execution.checkpointCompletedQuantum(forbidden);
                return new JSONObject().put("ok",true).put("objectiveComplete",true);
            }
            return adapter.run(new JSONObject(input.toString()).put("requestId","deletion:"+execution.taskId()+":"+execution.attempt()),execution,q->{
                if(q.has("rebaseContext")&&deleted.compareAndSet(false,true)){
                    deletionReceipt.set(live.get().discardSource(revokedSource.get()));store.deleteSource(revokedSource.get());
                }
                JSONObject result=NativeControlKernel.callAuthenticatedContinuation(q);
                if("rebase-a".equals(execution.taskId())&&"cognition.interact".equals(q.optString("operation"))&&first.compareAndSet(true,false)){
                    returned.countDown();if(!release.await(10,TimeUnit.SECONDS))throw new AssertionError("deletion pause barrier timed out");
                }return result;
            }).put("ok",true);
        };
        try(ControlCognitiveTasks work=new ControlCognitiveTasks(new java.io.File(root,"work"),handler,codec(key))){
            live.set(work);host(work);
            JSONObject original=request("Control uses Knowledge.","rebase-deletion").put("operation",ControlNativeCognition.OPERATION)
                .put("objectiveId","rebase-a").put("memory_bytes",64L<<20).put("grant",new JSONObject().put("work",64).put("transitions",2));
            work.submit(new JSONObject().put("id","rebase-a").put("objective","Preserve an acquired parse while context changes")
                .put("request",original).put("replaySafe",true).put("memoryBytes",64L<<20));
            check(returned.await(20,TimeUnit.SECONDS),"Deletion regression did not execute its initial native quantum");work.pause("rebase-a");release.countDown();
            check("paused".equals(terminal(work,"rebase-a").optString("status")),"Deletion regression lost its retained parse");
            JSONObject later=request("Nexus reads source.","rebase-deletion").put("operation",ControlNativeCognition.OPERATION).put("objectiveId","rebase-b").put("memory_bytes",64L<<20);
            work.submit(new JSONObject().put("id","rebase-b").put("objective","Retain later context before resuming earlier work")
                .put("request",later).put("replaySafe",true).put("memoryBytes",64L<<20));
            JSONObject laterTask=terminal(work,"rebase-b");check("completed".equals(laterTask.optString("status")),"Later native context was not established");
            revokedSource.set(laterTask.getJSONObject("result").getJSONObject("grounding").getString("utteranceSource"));work.resume("rebase-a");awaitRemoved(work,"rebase-a");
            JSONObject receipt=deletionReceipt.get();check(deleted.get()&&receipt!=null,"Deletion did not intercept the actual native rebase");
            boolean awaiting=false;JSONArray workers=receipt.getJSONArray("awaitingWorkers");for(int i=0;i<workers.length();i++)awaiting|="rebase-a".equals(workers.getString(i));
            check(!receipt.getBoolean("complete")&&awaiting,"Deletion falsely completed before the newly dependent worker acknowledged revocation");
            check(store.sourceSnapshot(revokedSource.get())==null,"Revoked context source remains in memory");
            check(!work.snapshot().toString().contains("Nexus reads source."),"An interrupted checkpoint retained deleted private text");
        }
        try(ControlCognitiveTasks reopened=new ControlCognitiveTasks(new java.io.File(root,"work"),handler,codec(key))){
            live.set(reopened);host(reopened);check(!reopened.snapshot().toString().contains("Nexus reads source."),"Encrypted task reconstruction revived deleted private text");
            boolean rejected=false;try{reopened.submit(new JSONObject().put("id","late-source-reader").put("objective","Reject a revoked evidence dependency")
                .put("request",new JSONObject().put("operation","cognition.inspect").put("sourceDependencies",new JSONArray().put(revokedSource.get())))
                .put("replaySafe",true).put("memoryBytes",32L<<20));}catch(SecurityException|IllegalArgumentException expected){rejected=true;}
            check(rejected,"Reopening lost the durable source tombstone before a new task was admitted");
            for(String mode:new String[]{"ordinary","completed-quantum"}){
                String id="late-checkpoint-"+mode;reopened.submit(new JSONObject().put("id",id).put("objective","Reject a late private checkpoint")
                    .put("request",new JSONObject().put("operation","cognition.inspect").put("reviewLateCheckpoint",mode)).put("replaySafe",true).put("memoryBytes",32L<<20));
                JSONObject task=terminal(reopened,id),finalCursor=task.getJSONObject("checkpoint");
                check("failed".equals(task.optString("status"))&&"SecurityException".equals(task.optString("error"))&&
                    ControlCognitiveTasks.requestSha256(finalCursor).equals(beforeRejectedWrite.get(id))&&
                    !finalCursor.has("retainedPrivateValue")&&!finalCursor.toString().contains(revokedSource.get()),
                    "A "+mode+" checkpoint bypassed persisted source revocation");
            }
            check(!reopened.snapshot().toString().contains("Nexus reads source."),"Rejected late writers retained revoked private data");
        }
    }
    private static String smallCorpus(String id,String subject,String lemma,String verb,String verbLemma){
        return "# sent_id = "+id+"\n# text = "+subject+" "+verb+".\n"+
            "1\t"+subject+"\t"+lemma+"\tNOUN\t_\tNumber=Plur\t2\tnsubj\t_\t_\n"+
            "2\t"+verb+"\t"+verbLemma+"\tVERB\t_\tVerbForm=Fin\t0\troot\t_\tSpaceAfter=No\n"+
            "3\t.\t.\tPUNCT\t_\t_\t2\tpunct\t_\t_\n\n";
    }
    private static String retainCorpus(ControlCognitionRuntime runtime,String name,String text)throws Exception{
        JSONObject receipt=runtime.execute(new JSONObject().put("operation","source.acquire").put("content",text)
            .put("title",name+".conllu").put("uri","owner-fixture:"+name+".conllu").put("retention","project"));
        check("owner_corpus_retained".equals(receipt.opt("analysis_status"))&&!receipt.has("analysis_task_id"),"Annotated corpus was mistaken for ordinary prose");
        return receipt.getString("source_id");
    }
    private static void retainedCorpusLearning(ControlCognitionRuntime runtime)throws Exception{
        // Host mechanism fixtures; not a licensed multilingual competence cohort.
        String fitA=retainCorpus(runtime,"fit-a",smallCorpus("fit-a","Cats","cat","sleep","sleep"));
        String fitB=retainCorpus(runtime,"fit-b",smallCorpus("fit-b","Dogs","dog","nap","nap"));
        String evaluation=retainCorpus(runtime,"selection",smallCorpus("selection","Cats","cat","nap","nap"));
        boolean refused=false;try{runtime.submitRetainedCorpus("General","en",java.util.List.of(fitA,fitB),java.util.List.of(fitA));}
        catch(SecurityException expected){refused=true;}check(refused,"Corpus selection reused fitting source");
        String taskId=runtime.submitRetainedCorpus("General","en",java.util.List.of(fitA,fitB),java.util.List.of(evaluation));
        JSONObject task=terminal(tasks(runtime),taskId);
        JSONObject request=task.getJSONObject("request");
        check(request.getBoolean("retainedCorpus")&&!request.has("documents")&&request.getJSONArray("sourceDependencies").length()==3,
            "Durable corpus task duplicated original text or lost provenance");
        check(request.getJSONObject("grant").getBoolean("checkpointAfterSources"),"Retained corpus lost its source-stage fence");
        refused=false;try{runtime.submit(new JSONObject().put("id","forged-corpus-task").put("objective","Unauthorized host scope").put("request",request));}
        catch(SecurityException expected){refused=true;}check(refused,"A generic task forged owner corpus admission");
        JSONObject checkpoint=task.getJSONObject("checkpoint").optJSONObject("nativeComputation");
        JSONObject result=task.optJSONObject("result");
        check(checkpoint!=null&&!checkpoint.has("documents"),"Durable corpus cursor retained raw document copies");
        check(result!=null&&Boolean.FALSE.equals(result.opt("generalLanguageQualified"))&&Boolean.FALSE.equals(result.opt("worldFactsAsserted")),
            "Native corpus result promoted unqualified source evidence");
        check(ControlCognitivePresentation.render(result).contains("No general-language qualification"),"Corpus presentation claimed an unrestricted language model");
        runtime.execute(new JSONObject().put("operation","source.delete").put("id",fitA));
        refused=false;try{tasks(runtime).task(taskId);}catch(IllegalArgumentException expected){refused=true;}
        check(refused,"Revoked corpus source left its dependent learning cursor accessible");
    }
    private static void retainedReadings(ControlCognitionRuntime runtime)throws Exception{
        String raw="# sent_id = reading-fit\n# text = 日本語\n1\t日本語\t日本語\tNOUN\t_\t_\t0\troot\t_\tUnidicInfo=ニホンゴ,日本語,日本語,日本語,ニホンゴ\n\n";
        String id=retainCorpus(runtime,"japanese-reading-fit",raw);
        String work=runtime.submitRetainedReadings("General",java.util.List.of(id));
        JSONObject task=terminal(tasks(runtime),work),result=task.getJSONObject("result"),request=task.getJSONObject("request");
        check(request.getBoolean("retainedCorpus")&&!request.has("documents")&&request.getJSONArray("corpusReferences").length()==1,
            "Reading candidate did not bind the exact owner fit source");
        check(result.getLong("readingObservationCount")==1&&result.getLong("uniqueReadingSurfaceCount")==1&&
            Boolean.FALSE.equals(result.opt("activationAuthorized")),"Native source candidate was not retained or was promoted");
        check(ControlCognitivePresentation.render(result).contains("Unaccepted Japanese lexeme reading candidate"),"Reading candidate lost its unqualified presentation");
        String revision=result.getJSONObject("readingModel").getString("revision");
        ControlCognitionRuntime.ReadingPin pin=runtime.selectReadbackReadingCandidate(work,revision);
        ControlCognitionRuntime.ReadingLease lease=runtime.readingLease(pin);
        JSONObject projection=lease.project("日本語");
        check(revision.equals(projection.opt("parentRevision"))&&projection.getJSONObject("entries").length()==1,
            "Reading readback did not bind the exact bounded utterance projection");
        lease.validate();

        boolean refused=false;try{runtime.submit(new JSONObject().put("id","forged-reading-source").put("objective","Unauthorized source scope").put("request",request));}
        catch(SecurityException expected){refused=true;}check(refused,"Generic task forged reading source admission");
        runtime.execute(new JSONObject().put("operation","source.delete").put("id",id));
        refused=false;try{tasks(runtime).task(work);}catch(IllegalArgumentException expected){refused=true;}
        check(refused,"Deleted original reading source left a candidate accessible");
        refused=false;try{lease.validate();}catch(SecurityException expected){refused=true;}
        check(refused,"Reading playback lease survives original-source deletion");

    }
    private static void scheduledNativeAnswer(ControlCognitionRuntime runtime)throws Exception{
        String schedule="12345678-1234-1234-1234-123456789abc";
        String occurrence="schedule-"+schedule+"-1700000000000";
        String prompt="Calculate 2 + 3";
        check(occurrence.equals(runtime.submitScheduledText(schedule,occurrence,prompt)),"Schedule did not bind the exact durable task ID");
        check("completed".equals(terminal(tasks(runtime),occurrence).optString("status")),"Scheduled native computation did not settle");
        JSONObject result=runtime.scheduledTextStatus(schedule,occurrence,prompt);
        check("5".equals(result.optString("text"))&&Boolean.FALSE.equals(result.opt("worldEffectsExecuted"))&&
            result.getString("checkpointSha256").matches("[a-f0-9]{64}"),"Scheduled reply lost actual native receipt");
        boolean rejected=false;try{runtime.scheduledTextStatus(schedule,occurrence,"Calculate 2 + 4");}
        catch(SecurityException expected){rejected=true;}check(rejected,"A changed prompt reused another scheduled result");
        String impostor="schedule-"+schedule+"-1700000000001";
        runtime.submit(new JSONObject().put("id",impostor).put("objective","Non-schedule source injection fixture")
            .put("request",new JSONObject().put("operation","cognition.interact").put("text",prompt).put("language","auto")
                .put("sourceId","scheduled-utterance:"+impostor).put("objectiveId",impostor)
                .put("conversation_id","native-schedule:"+schedule).put("project","Native scheduled answers")
                .put("scheduledOccurrence",impostor).put("facts",new JSONArray())));
        rejected=false;try{runtime.scheduledTextStatus(schedule,impostor,prompt);}catch(SecurityException expected){rejected=true;}
        check(rejected,"A matching ID with unapproved evidence was admitted as a schedule");
        terminal(tasks(runtime),impostor);
        runtime.deleteScheduledText(schedule);
        rejected=false;try{runtime.scheduledTextStatus(schedule,occurrence,prompt);}catch(IllegalArgumentException expected){rejected=true;}
        check(rejected,"Deleted schedule retained its private work input");
    }
    private static void conversation(ControlCognitionRuntime runtime,Context context)throws Exception{
        retainedCorpusLearning(runtime);retainedReadings(runtime);scheduledNativeAnswer(runtime);
        JSONObject statement=runtime.converse(request("Control uses Knowledge.","conversation-a"),()->false);
        check(statement.getBoolean("objectiveComplete"),"Source-attributed assertion was not processed");
        check(statement.getString("answer").equals("Control uses Knowledge."),"Assertion realization changed meaning");
        String statementExperience=experienceFor(runtime,statement.getString("contextRecordId"));
        JSONObject reply=runtime.converse(request("What does Control use?","conversation-a"),()->false);
        check(reply.getString("answer").equals("Control uses Knowledge."),"Ordinary query did not use shared retained semantic evidence");
        check(!reply.getJSONObject("grounding").getBoolean("worldEffectsExecuted"),"Statement was misreported as a world effect");
        for(String operation:new String[]{"memory.put","world.observe","experience"}){
            boolean rejected=false;try{runtime.execute(new JSONObject().put("operation",operation).put("conversation_id","conversation-a")
                .put("payload",new JSONObject().put("predicate","native_semantic_context").put("subject","conversation-a")
                    .put("project","Cognitive integration").put("native_origin",ControlNativeCognition.SCHEMA).put("value",reply.getJSONObject("context"))));}
            catch(SecurityException expected){rejected=true;}check(rejected,"Public mutation forged a protected native context via "+operation);}
        JSONObject french=runtime.converse(request("Astra conserve memory.","conversation-b").put("language","auto"),()->false);
        check(french.getBoolean("objectiveComplete"),"French acquisition was disconnected from normal chat");
        JSONObject frenchReply=runtime.converse(request("Quels objets conserve Astra ?","conversation-b").put("language","auto"),()->false);
        check(frenchReply.getString("answer").equals("Astra conserve memory."),"French semantic roles or retained context changed");
        JSONObject translation=runtime.converse(request("Translate \"Nexus uses memory.\" into French.","translation-only"),()->false);
        check(translation.getBoolean("objectiveComplete")&&"Nexus utilise memory.".equals(translation.opt("answer"))&&
            "fr".equals(translation.opt("responseLanguage")),"Normal Chat failed actual acquired native translation");
        check("completed".equals(ControlCognitiveResult.reply("cognition.converse",translation).state())&&
            ControlCognitiveResult.reply("cognition.converse",translation).text().equals(translation.getString("answer")),
            "The actual translated receipt was not displayed by the production conversation renderer");
        check(translation.getJSONObject("context").getJSONObject("knowledge").getJSONArray("bases").length()==0&&
            !translation.getJSONObject("grounding").getBoolean("worldEffectsExecuted"),"Translation asserted source content or executed an effect");
        JSONObject system=runtime.converse(request("Solve 2x+y=11; x-y=1","linear-system-chat"),()->false);
        var systemReply=ControlCognitiveResult.reply("cognition.converse",system);
        check(system.getBoolean("objectiveComplete")&&"completed".equals(systemReply.state())&&
            systemReply.text().contains("x = 4")&&systemReply.text().contains("y = 3")&&
            systemReply.text().contains("certificate"),"Actual Chat exact linear result or certificate was lost");
        JSONObject family=runtime.converse(request("Solve x+y=3","linear-family-chat"),()->false);
        check(family.getBoolean("objectiveComplete")&&ControlCognitiveResult.reply("cognition.converse",family).text().contains("solution directions"),"Actual Chat lost exact nullspace");
        JSONObject impossible=runtime.converse(request("Solve x=1; x=2","linear-conflict-chat"),()->false);
        check(impossible.getBoolean("objectiveComplete")&&ControlCognitiveResult.reply("cognition.converse",impossible).text().contains("Contradiction: 0 ="),"Actual Chat lost exact inconsistency witness");
        JSONObject nonlinear=runtime.converse(request("Solve x*x=4","linear-rejected-chat"),()->false);
        check(!nonlinear.getBoolean("objectiveComplete")&&ControlCognitiveResult.reply("cognition.converse",nonlinear).text().contains("nonlinear"),"Unqualified nonlinear request was misreported");
        JSONObject duration=runtime.converse(request("Convert 2 hours to minutes","dimensional-chat"),()->false);
        check(duration.getBoolean("objectiveComplete")&&"120 min".equals(duration.opt("answer"))&&
            ControlCognitiveResult.reply("cognition.converse",duration).text().equals("120 min"),"Actual Chat dimensional conversion lost unit");
        JSONObject seconds=runtime.converse(request("Convert it to seconds","dimensional-chat"),()->false);
        check(seconds.getBoolean("objectiveComplete")&&"7200 s".equals(seconds.opt("answer")),"Retained dimensional source was not reused");
        JSONObject otherQuantity=runtime.converse(request("Convert it to seconds","empty-dimensional-chat"),()->false);
        check(!otherQuantity.optBoolean("objectiveComplete"),"Quantity crossed conversation scope");
        runtime.execute(new JSONObject().put("operation","source.delete").put("id",duration.getJSONObject("grounding").getString("utteranceSource")));
        JSONObject deletedQuantity=runtime.converse(request("Convert it to seconds","dimensional-chat"),()->false);
        check(!deletedQuantity.optBoolean("objectiveComplete"),"Revoked quantity resurfaced");
        JSONObject inventory=runtime.execute(new JSONObject().put("operation","control.capabilities.read")
            .put("project","Cognitive integration").put("conversation_id","conversation-a"));
        check(inventory.getBoolean("runtimeLoaded")&&!inventory.getBoolean("independentlyQualified"),
            "Live capability inventory overstated native availability");
        String capabilityText=ControlCapabilityReadout.render(inventory);
        check(capabilityText!=null&&capabilityText.contains("Exact linear constraints")&&
            capabilityText.contains("Native conversational voice (not acquired)")&&
            !capabilityText.contains("Astra conserve memory"),"Capability readout lost limits or exposed unrelated text");
        JSONObject capabilityReply=runtime.converse(request("What can you do?","conversation-a"),()->false);
        check(capabilityReply.getBoolean("objectiveComplete")&&"capability-inventory".equals(capabilityReply.getJSONObject("answers").opt("status"))&&
            capabilityReply.getString("answer").contains("Native conversational voice (not acquired)"),"Native Chat did not deliver the live capability inventory");
        check("completed".equals(ControlCognitiveResult.reply("cognition.converse",capabilityReply).state())&&
            ControlCognitiveResult.reply("cognition.converse",capabilityReply).text().equals(capabilityReply.getString("answer")),
            "The actual capability receipt was not displayed by the production conversation renderer");
        check(!capabilityReply.getJSONObject("answers").getBoolean("independentlyQualified")&&
            !capabilityReply.getJSONObject("grounding").getBoolean("worldEffectsExecuted"),"Capability inquiry granted unearned qualification or effect");
        JSONObject empty=runtime.execute(new JSONObject().put("operation","control.capabilities.read")
            .put("project","Cognitive integration").put("conversation_id","empty-capability-scope"));
        for(int i=0;i<empty.getJSONArray("capabilities").length();i++)
            check(empty.getJSONArray("capabilities").getJSONObject(i).getInt("executed_task_receipts")==0,
                "Unrelated task receipts crossed the catalog scope");
        int records=runtime.snapshot().getJSONObject("records").length();
        JSONObject readOnly=request("17 * 19","bridge-job-fixture").put("objectiveId","local-pure-question");
        JSONObject job=runtime.answerTextJob(readOnly,()->false);
        check(job.getBoolean("objectiveComplete")&&"323".equals(job.getString("answer")),"Native text job failed exact multiplication");
        check(!job.getJSONObject("grounding").getBoolean("worldEffectsExecuted")&&
            job.getJSONObject("grounding").getString("utteranceSource").equals("transient:"+ControlNativeCognition.sourceIdentity(readOnly).substring("utterance:".length())),
            "Text job did not retain the exact volatile calculation boundary");
        check(runtime.snapshot().getJSONObject("records").length()==records,"Text job retained conversation data");
        JSONObject ephemeral=request("Nexus preserves source.","history-disabled").put("objectiveId","volatile-query");
        JSONObject volatileResult=runtime.converseTransient(ephemeral,null,()->false);
        check(volatileResult.getBoolean("objectiveComplete"),"History-off native computation failed");
        check(runtime.snapshot().getJSONObject("records").length()==records&&!runtime.snapshot().toString().contains("history-disabled"),"History-off conversation silently persisted");
        JSONObject unknown=runtime.converse(request("Does Nexus use source?","conversation-a"),()->false);
        check(!unknown.getBoolean("objectiveComplete"),"Lack of evidence became a completed factual answer");
        String revoked=statement.getJSONObject("grounding").getString("utteranceSource");
        runtime.execute(new JSONObject().put("operation","source.delete").put("id",revoked));
        check(!runtime.snapshot().toString().contains("Control uses Knowledge."),"Source deletion left raw or derived task state");
        check(!runtime.snapshot().getJSONObject("records").has(statementExperience),"Source deletion retained derived affect and personality experience");
        JSONObject after=runtime.converse(request("What does Control use?","conversation-a"),()->false);
        check(!after.getBoolean("objectiveComplete"),"Deleted fact was revived from a retained cursor or prior context");
        JSONObject privateMemory=runtime.converse(request("Nexus reads source.","memory-forget"),()->false);
        String privateExperience=experienceFor(runtime,privateMemory.getString("contextRecordId"));
        runtime.converse(request("What does Nexus read?","memory-forget"),()->false);
        runtime.execute(new JSONObject().put("operation","memory.forget").put("id",privateMemory.getString("contextRecordId")));
        check(!runtime.snapshot().getJSONObject("records").has(privateExperience),"Forgetting native context retained its derived affect and personality experience");
        JSONObject forgotten=runtime.converse(request("What does Nexus read?","memory-forget"),()->false);
        check(!forgotten.getBoolean("objectiveComplete"),"Forgotten native memory was silently revived through a successor context");
        tasks(runtime).close();java.lang.reflect.Field singleton=ControlCognitionRuntime.class.getDeclaredField("instance");singleton.setAccessible(true);singleton.set(null,null);
        ControlCognitionRuntime reopened=ControlCognitionRuntime.get(context);reopened.attach();
        JSONObject restored=reopened.converse(request("Quels objets conserve Astra ?","conversation-b").put("language","auto"),()->false);
        check(restored.getString("answer").equals("Astra conserve memory."),"Native memory did not recover from actual encrypted storage");
        reopened.forgetConversation("conversation-b");check(!reopened.snapshot().toString().contains("Astra conserve memory."),"Conversation deletion retained native context");
        reopened.detach();tasks(reopened).close();
    }
    private static void transitiveSourceDeletion(ControlCognitionRuntime runtime)throws Exception{
        for(String removal:new String[]{"source.delete","memory.forget","conversation.delete"}){
            String suffix=removal.replace('.','-'),conversation="transitive-"+suffix,privateValue="private-original-observation-"+suffix;
            String source=runtime.execute(new JSONObject().put("operation","source.acquire").put("content",privateValue)
                .put("conversation_id",conversation).put("project","Cognitive integration").put("analyze_source",false)).getString("source_id");
            String rootRecord="review-root-"+suffix,derivedRecord="review-derived-"+suffix;
            runtime.execute(new JSONObject().put("operation","memory.put").put("conversation_id",conversation)
                .put("payload",new JSONObject().put("id",rootRecord).put("project","Cognitive integration").put("subject","Original observation")
                    .put("predicate","quoted_observation").put("value",privateValue).put("source_ids",new JSONArray().put(source))));
            runtime.execute(new JSONObject().put("operation","memory.put").put("conversation_id",conversation)
                .put("payload",new JSONObject().put("id",derivedRecord).put("project","Cognitive integration").put("subject","Derived observation")
                    .put("predicate","derived_observation").put("value",privateValue).put("epistemic","inference").put("record_ids",new JSONArray().put(rootRecord))));
            JSONObject program=new JSONObject().put("schema","asterion.program/1").put("numericPolicy","strict-reference-v1")
                .put("body",new JSONObject().put("op","const").put("value",privateValue));
            JSONObject request=new JSONObject().put("operation","cognition.program.run").put("project","Cognitive integration")
                .put("program",program).put("record_ids",new JSONArray().put(derivedRecord));
            String fresh="transitive-fresh-"+suffix,legacy="transitive-legacy-"+suffix;
            runtime.submit(new JSONObject().put("id",fresh).put("objective","Use registered transitive evidence")
                .put("request",new JSONObject(request.toString()).put("hostEvidenceDependencies",new JSONObject().put("source_ids",new JSONArray().put("candidate-invented-authority")))));
            JSONObject freshTask=terminal(tasks(runtime),fresh);
            check("completed".equals(freshTask.optString("status")),"Transitive evidence computation did not execute");
            JSONObject admitted=freshTask.getJSONObject("request").getJSONObject("hostEvidenceDependencies");
            check(admitted.getJSONArray("source_ids").toString().contains(JSONObject.quote(source))&&
                admitted.getJSONArray("record_ids").toString().contains(JSONObject.quote(derivedRecord))&&
                !admitted.toString().contains("candidate-invented-authority"),"Generic admission did not bind independently resolved evidence");
            // Simulate a pre-upgrade persisted task, which has exact record IDs
            // but no new host-expanded source closure in its original request.
            tasks(runtime).submit(new JSONObject().put("id",legacy).put("objective","Retain an earlier record-only continuation")
                .put("request",request).put("replaySafe",true).put("memoryBytes",32L<<20));
            check("completed".equals(terminal(tasks(runtime),legacy).optString("status")),"Legacy record-only computation did not execute");
            if("conversation.delete".equals(removal))runtime.execute(new JSONObject().put("operation",removal).put("conversation_id",conversation));
            else runtime.execute(new JSONObject().put("operation",removal).put("id","source.delete".equals(removal)?source:rootRecord));
            for(String id:new String[]{fresh,legacy}){
                boolean removed=false;try{tasks(runtime).task(id);}catch(IllegalArgumentException absent){removed=true;}
                check(removed,"Deleting transitive evidence retained private task data: "+id);
            }
            check(!runtime.snapshot().getJSONObject("records").has(derivedRecord),"Deleting transitive evidence retained its dependent record");
        }
    }
    private static void independentlySupportedRecord(ControlCognitionRuntime runtime)throws Exception{
        for(String removal:new String[]{"source.delete","conversation.delete"}){
        String suffix=removal.replace('.','-'),conversation="independent-first-"+suffix;
        String value="independently-observed-retained-value-"+suffix,record="review-independent-record-"+suffix;
        String removedSource=runtime.execute(new JSONObject().put("operation","source.acquire").put("content",value)
            .put("conversation_id",conversation).put("project","Cognitive integration").put("analyze_source",false)).getString("source_id");
        String retainedSource=runtime.execute(new JSONObject().put("operation","source.acquire").put("content",value)
            .put("retention","project").put("project","Cognitive integration").put("analyze_source",false)).getString("source_id");
        JSONArray alternatives=new JSONArray().put(new JSONObject().put("source_ids",new JSONArray().put(removedSource)).put("record_ids",new JSONArray()))
            .put(new JSONObject().put("source_ids",new JSONArray().put(retainedSource)).put("record_ids",new JSONArray()));
        runtime.execute(new JSONObject().put("operation","memory.put").put("scope","project:Cognitive integration")
            .put("payload",new JSONObject().put("id",record).put("project","Cognitive integration").put("subject","Independent repeated observation")
                .put("predicate","supported_value").put("value",value).put("supports",alternatives)));
        if("conversation.delete".equals(removal))runtime.execute(new JSONObject().put("operation",removal).put("conversation_id",conversation));
        else runtime.execute(new JSONObject().put("operation",removal).put("id",removedSource));
        JSONObject survivor=runtime.snapshot().getJSONObject("records").optJSONObject(record);
        check(survivor!=null&&survivor.getJSONArray("supports").length()==1&&survivor.getJSONArray("supports").toString().contains(JSONObject.quote(retainedSource)),
            "Deleting one alternative source destroyed independently supported memory");
        JSONObject request=new JSONObject().put("operation","cognition.program.run").put("project","Cognitive integration").put("record_ids",new JSONArray().put(record))
            .put("program",new JSONObject().put("schema","asterion.program/1").put("numericPolicy","strict-reference-v1")
                .put("body",new JSONObject().put("op","const").put("value",value)));
        runtime.submit(new JSONObject().put("id","independent-future-work-"+suffix).put("objective","Use surviving independently grounded evidence").put("request",request));
        JSONObject task=terminal(tasks(runtime),"independent-future-work-"+suffix);
        check("completed".equals(task.optString("status"))&&value.equals(task.getJSONObject("result").optString("result")),
            "Revocation incorrectly blocked future work on an independently supported record");
        JSONObject evidence=task.getJSONObject("request").getJSONObject("hostEvidenceDependencies");
        check(evidence.toString().contains(JSONObject.quote(retainedSource))&&!evidence.toString().contains(JSONObject.quote(removedSource)),
            "Future admission retained a revoked source instead of surviving support");
        }
    }
    private static void turnContinuity(ControlCognitionRuntime runtime)throws Exception{
        String id="exact-chat";
        JSONObject first=runtime.converse(request("Combien font 2,5 × 4 ?",id).put("language","auto"),()->false);
        check("10".equals(first.optString("answer")),"Decimal comma did not reach the native evaluator");
        JSONObject fraction=runtime.converse(request("Divise le résultat par 3.",id).put("language","fr"),()->false);
        check("10/3".equals(fraction.optString("answer")),"Retained French calculation lost precision");
        JSONObject changed=runtime.converse(request("Increase it by 20%.",id),()->false);
        check("4".equals(changed.optString("answer")),"Cross-language result did not survive the Android store");
        String source=first.getJSONObject("grounding").getString("utteranceSource");
        check(changed.getJSONObject("context").getJSONArray("sourceDependencies").toString().contains(source),
            "The original operand was lost during context publication");
        JSONObject other=runtime.converse(request("Double it.","different-chat"),()->false);
        check(!other.optBoolean("objectiveComplete"),"A scalar crossed conversation boundaries");
        runtime.execute(new JSONObject().put("operation","source.delete").put("id",source));
        check(!runtime.snapshot().getJSONObject("records").has(changed.getString("contextRecordId")),
            "The dependent result survived removal of its root");
        JSONObject deleted=runtime.converse(request("Double it.",id),()->false);
        check(!deleted.optBoolean("objectiveComplete"),"An erased operand resurfaced in a follow-up");
        String name="excluded-chat";
        runtime.converse(request("Lin keeps paper and blue ink and clay.",name),()->false);
        runtime.converse(request("I meant not blue ink but green ink.",name),()->false);
        JSONObject answer=runtime.converse(request("What else does Lin keep besides clay?",name),()->false);
        String text=answer.optString("answer","");
        check(text.contains("paper")&&text.contains("green ink")&&!text.contains("blue ink")&&!text.contains("clay"),
            "A filtered correction was lost between Android Chat turns");
        JSONObject count=runtime.converse(request("How many of them?",name),()->false);
        check(count.getJSONObject("answers").getJSONObject("aggregate").getInt("count")==2,
            "The stored follow-up lost its exclusion");
    }
    private static void generalComputation(ControlCognitionRuntime runtime)throws Exception{
        for(Object invalid:new Object[]{1.5,new java.math.BigInteger("1208925819614629174706176")}){
            boolean rejected=false;try{runtime.submit(new JSONObject().put("objective","Invalid physical request must not be rounded")
                .put("request",new JSONObject().put("operation","cognition.inspect").put("grant",new JSONObject().put("memoryBytes",invalid))));}
            catch(IllegalArgumentException expected){rejected=true;}check(rejected,"An inexact or overflowing physical grant was silently changed");}
        JSONArray input=new JSONArray();long expected=0;for(int i=0;i<257;i++){int v=(i*17)%83-41;input.put(v);expected+=v;}
        String evidence=runtime.execute(new JSONObject().put("operation","source.acquire").put("content",input.toString())
            .put("conversation_id","numeric-evidence").put("analyze_source",false)).getString("source_id");
        JSONObject program=new JSONObject("{\"schema\":\"asterion.program/1\",\"numericPolicy\":\"strict-reference-v1\",\"body\":{\"op\":\"fold\",\"value\":{\"op\":\"input\"},\"initial\":{\"op\":\"const\",\"value\":0},\"body\":{\"op\":\"integer\",\"operator\":\"add\",\"args\":[{\"op\":\"var\",\"name\":\"acc\"},{\"op\":\"var\",\"name\":\"item\"}]}}}");
        runtime.submit(new JSONObject().put("id","native-wide-fold").put("objective","Fold observed values under repeated physical grants")
            .put("request",new JSONObject().put("operation","cognition.program.run").put("program",program).put("input",input)
                .put("sourceDependencies",new JSONArray().put(evidence)).put("grant",new JSONObject().put("steps",31))));
        JSONObject task=terminal(tasks(runtime),"native-wide-fold");check(task.getString("status").equals("completed"),"Host stopped an unfinished native program");
        JSONObject result=task.getJSONObject("result");check(result.getLong("result")==expected,"Native fold differs from independent Java accumulation");
        check(result.getJSONObject("receipt").getLong("totalSteps")>31,"Host treated one grant as the lifetime allowance");
        JSONObject forged=new JSONObject().put("operation","cognition.program.resume").put("checkpoint",task.getJSONObject("checkpoint").getJSONObject("nativeComputation").getJSONObject("checkpoint"));
        boolean denied=false;try{runtime.execute(forged);}catch(IllegalStateException expectedFailure){denied=expectedFailure.getMessage().contains("E_PERMISSION");}
        check(denied,"Caller supplied a recomputable checkpoint as authenticated native authority");
        runtime.submit(new JSONObject().put("id","unqualified-inspection").put("objective","Establish general intelligence from registry metadata")
            .put("request",new JSONObject().put("operation","cognition.inspect")));
        JSONObject metadata=terminal(tasks(runtime),"unqualified-inspection");
        check(metadata.optString("status").equals("blocked")&&!metadata.getJSONObject("result").getBoolean("objectiveComplete"),"A returned mechanism result manufactured objective completion");
        java.util.ArrayList<String> experiential=new java.util.ArrayList<>();JSONObject rows=runtime.snapshot().getJSONObject("records");
        for(java.util.Iterator<String> it=rows.keys();it.hasNext();){String id=it.next();JSONObject row=rows.getJSONObject(id);
            if("experience".equals(row.optString("category"))&&row.getJSONArray("supports").toString().contains(evidence))experiential.add(id);}
        check(!experiential.isEmpty(),"Generic native execution did not ground its experience in the actual source");
        runtime.execute(new JSONObject().put("operation","source.delete").put("id",evidence));rows=runtime.snapshot().getJSONObject("records");
        for(String id:experiential)check(!rows.has(id),"Source deletion retained generic native affect or personality evidence");
    }
    private static void retainedDocumentAcquisition(ControlCognitionRuntime runtime)throws Exception{
        JSONObject original=new JSONObject().put("operation","source.acquire").put("project","Native document acquisition")
            .put("retention","project").put("title","notes.txt").put("language","en")
            .put("content","Nexus uses memory. Unknown qzx.");
        JSONObject imported=runtime.execute(original);
        check("native_document_acquisition".equals(imported.opt("analysis_status")),
            "Ordinary retained text did not enter the actual native acquisition queue: "+imported.optString("analysis_reason"));
        String root=imported.getString("source_id"),work=imported.getString("analysis_task_id");
        JSONObject task=terminal(tasks(runtime),work);
        check(root.equals(task.getJSONObject("request").getString("sourceRoot"))&&!task.getJSONObject("request").has("sourceText"),
            "The durable queue duplicated or substituted the original source");
        JSONObject result=task.getJSONObject("result");
        check(result.getBoolean("conditionalClaimsRetained")&&!result.getBoolean("objectiveComplete")&&
            !result.getBoolean("sourceTruthIndependentlyEstablished"),"Native document acquisition invented qualification or failed to retain evidence");
        String recordId=result.getString("conditionalRecordId");
        JSONObject record=runtime.snapshot().getJSONObject("records").getJSONObject(recordId);
        check("hypothesis".equals(record.opt("epistemic"))&&"native_document_claims".equals(record.opt("predicate"))&&
            record.getJSONObject("value").getJSONArray("facts").length()>0,"Conditional native claims were not stored as hypotheses");
        check(work.equals(runtime.execute(original).getString("analysis_task_id")),"Duplicate import spawned an unrelated task");
        runtime.execute(new JSONObject().put("operation","source.delete").put("id",root));
        check(!runtime.snapshot().getJSONObject("records").has(recordId),"Revoked native document claims survived deletion");
    }
    private static void sourcePatternGeneralization(ControlCognitionRuntime runtime)throws Exception{
        String conversation="source-pattern-generalization",project="Isolated source pattern";
        JSONObject first=runtime.converse(request("Nexus uses Knowledge.",conversation).put("project",project),()->false);
        JSONObject second=runtime.converse(request("Astra uses Knowledge.",conversation).put("project",project),()->false);
        JSONObject third=runtime.converse(request("Elysium uses Knowledge.",conversation).put("project",project),()->false);
        check(first.getBoolean("objectiveComplete")&&second.getBoolean("objectiveComplete")&&third.getBoolean("objectiveComplete"),"Original source correspondences did not enter authorized memory");
        JSONObject result=runtime.converse(request("What does Control use?",conversation).put("project",project),()->false);
        JSONObject hypothesis=result.getJSONObject("answers").getJSONObject("analogicalHypothesis");
        check(!result.getBoolean("objectiveComplete")&&!hypothesis.getBoolean("established")&&hypothesis.getBoolean("sourceDisjoint"),"An independently checked pattern became an established new fact");
        check("knowledge".equals(hypothesis.getJSONObject("proposal").getJSONArray("arguments").getString(1)),"Native retained-source projection chose the wrong structural output");
        String shown=ControlCognitivePresentation.render(result);
        check(shown!=null&&shown.contains("One possible answer")&&shown.contains("does not establish this answer"),"The ordinary Chat presentation lost the conditional source-backed suggestion: "+shown);
        runtime.execute(new JSONObject().put("operation","source.delete").put("id",third.getJSONObject("grounding").getString("utteranceSource")));
        JSONObject revoked=runtime.converse(request("What does Control use?",conversation).put("project",project),()->false);
        check(revoked.getJSONObject("answers").isNull("analogicalHypothesis")&&!revoked.getBoolean("objectiveComplete"),"Removing one original source retained the now unvalidated suggestion");
        runtime.execute(new JSONObject().put("operation","conversation.delete").put("conversation_id",conversation));
    }
    public static void main(String[] args)throws Exception{
        check(NativeControlKernel.available(),"Actual Rust JNI library is unavailable");
        Security.addProvider(new ControlRuntimeNativeJniTest.TestProvider());
        durableQuantum();rebaseDeletionFence();Context context=new Context(Files.createTempDirectory("native-cognitive-runtime-").toFile());
        ControlCognitionRuntime runtime=ControlCognitionRuntime.get(context);runtime.attach();sourcePatternGeneralization(runtime);turnContinuity(runtime);generalComputation(runtime);transitiveSourceDeletion(runtime);independentlySupportedRecord(runtime);retainedDocumentAcquisition(runtime);conversation(runtime,context);
        System.out.println(new JSONObject().put("ok",true).put("checks",checks).put("actualNativeKernel",true).put("encryptedTaskReconstruction",true)
            .put("platformServices","explicit Android service and KeyStore doubles").put("androidDeviceExecuted",false).put("generalIntelligenceQualified",false));
    }
}
