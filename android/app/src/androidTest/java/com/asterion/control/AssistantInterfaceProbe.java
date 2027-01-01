package com.asterion.control;

import android.app.Activity;
import android.app.Instrumentation;
import android.content.Context;
import android.os.Bundle;
import android.view.View;
import android.view.ViewGroup;
import android.widget.Button;
import android.widget.TextView;
import org.json.JSONObject;

/** Runs only in the isolated Android emulator. */
public final class AssistantInterfaceProbe extends Instrumentation {
    private static final String DOCUMENT = """
        {"version":1,"title":"Transfer forecast",
         "state":{"files":{"min":1,"max":20,"initial":3}},
         "layout":{"type":"column","children":[
           {"type":"row","children":[
             {"type":"value","label":"Total","formula":"$files * 18","unit":"MB"},
             {"type":"value","label":"Time","formula":"$files * 18 / 12","unit":"s"}]},
           {"type":"when","formula":"$files * 18 - 100","children":[{"type":"text","label":"Large batch"}]},
           {"type":"chart","label":"Transfer sizes","bars":[{"label":"Current","formula":"$files * 18"},{"label":"Capacity","formula":"180"}]},
           {"type":"set","label":"Use 8 files","field":"files","formula":"8"},
           {"type":"review","label":"Review queue","package":"com.asterion.nexus","action":"queue.test",
            "payload":{"files":{"formula":"$files"}}}
         ]}}
        """;

    @Override public void onCreate(Bundle arguments) {
        super.onCreate(arguments);
        start();
    }

    @Override public void onStart() {
        Bundle result = new Bundle();
        try {
            Context context=getTargetContext();
            // The production paths run file preparation and computation off the UI
            // thread. Mirror that contract; emulator disk I/O must not starve
            // Android's main looper during a cold boot.
            android.util.Log.i("ControlInterfaceProbe","adaptive admission");
            verifyAdaptiveAdmission(context);
            android.util.Log.i("ControlInterfaceProbe","symbolic computation");
            verifySymbolicComputation(context);
            android.util.Log.i("ControlInterfaceProbe","phone export");
            verifyPhoneExport(context);
            TransferIdentityProbe.run(context);
            result.putString("transfer_identity","durable_identity_passed");
            TransferBatchReceiptProbe.run();
            result.putString("transfer_batch_receipt","bounded_batch_receipt_passed");
            FolderBundleProbe.run(context);
            result.putString("folder_bundle","verified_folder_roundtrip_passed");
            FolderOperationProbe.run(context);
            result.putString("folder_operation","durable_folder_operation_passed");
            ObservationIsolationProbe.run(context);
            result.putString("observation_isolation","session_isolation_passed");
            ReminderScheduleProbe.run(context);
            result.putString("reminder_lifecycle","durable_reminder_passed");
            ConditionalScheduleProbe.run(context);
            result.putString("conditional_schedule","durable_condition_dependency_passed");
            WorkflowRunnerProbe.run();
            result.putString("workflow_runner","exact_approval_receipt_passed");
            verifyDraftAttachmentBinding();
            verifyPrivateArtifactExportBinding();
            verifyPrivateSourceIntakeBinding();
            verifyEncryptedDraftRecovery(context);
            verifyGuardedConversationManagement(context);
            VoiceSessionTraceProbe.run();
            VoiceSessionTraceProbe.verifyDispatchClaims(context);
            VoiceSessionTraceProbe.verifyExactOwnerReview(context);
            result.putString("voice_audio_trace","exchange_bound_trace_passed");
            verifyIncidentSnapshot(context);
            verifyCaptureFreshness();
            VpnObserverReceiptProbe.verify();
            ManagedRegionalLeaseProbe.verify();
            result.putString("vpn_observer_receipts","isolated_receipt_contract_passed");
            result.putString("browser_effectiveness",BrowserEffectivenessProbe.run(this,context).toString());
            android.util.Log.i("ControlInterfaceProbe","native interface");
            runOnMainSync(() -> {
                try {
                    verify();
                    result.putString("stream", "native_interface_passed");
                } catch (Exception | AssertionError | LinkageError failure) {
                    android.util.Log.e("ControlInterfaceProbe","Native interface assertion",failure);
                    result.putString("stream", failure.getClass().getSimpleName() + ": " + failure.getMessage());
                }
            });
            if("native_interface_passed".equals(result.getString("stream"))){
                android.util.Log.i("ControlInterfaceProbe","indexed project memory");
                result.putString("memory_scale",verifyIndexedProjectMemory(context).toString());
            }
        } catch(Exception | AssertionError | LinkageError failure){
            android.util.Log.e("ControlInterfaceProbe","Integration assertion",failure);
            result.putString("stream",failure.getClass().getSimpleName()+": "+failure.getMessage());
        }
        finish("native_interface_passed".equals(result.getString("stream")) ? Activity.RESULT_OK : Activity.RESULT_CANCELED, result);
    }
    private static void verifyDraftAttachmentBinding()throws Exception{
        AssistantTextAttachment attachment=new AssistantTextAttachment();
        AssistantConversation original=new AssistantConversation(),replacement=new AssistantConversation();
        int request=attachment.open(original,original.revision,original.project);
        AssistantTextAttachment.Ticket ticket=attachment.selection(request,original,original.revision,original.project,false);
        require(ticket!=null,"original text picker admitted");
        String exact="Asterion attachment — français";
        byte[] source=exact.getBytes(java.nio.charset.StandardCharsets.UTF_8);
        String read=AssistantTextAttachment.read(new java.io.ByteArrayInputStream(source));
        require(read.equals(exact),"literal UTF-8 draft attachment");
        require(attachment.complete(ticket,replacement,replacement.revision,replacement.project,false)==
            AssistantTextAttachment.Finish.DISCARDED,"changed conversation cannot receive completed attachment");
        require(attachment.complete(ticket,original,original.revision,original.project,false)==
            AssistantTextAttachment.Finish.STALE,"late result cannot append after returning to original conversation");
    }

    private static void verifyPrivateArtifactExportBinding(){
        AssistantConversation original=new AssistantConversation(),different=new AssistantConversation();
        AssistantConversation.Message answer=new AssistantConversation.Message("artifact-source","assistant","Private result","completed");
        original.messages.add(answer);
        AssistantArtifact artifact=AssistantArtifact.create("text","Private bytes");
        AssistantArtifactExport export=new AssistantArtifactExport();
        AssistantArtifactExport.Attempt abandoned=export.open(original,answer,artifact);
        require(export.abandonPickerIfMoved(different)&&!export.active(),"switching conversations retires unaccepted picker scope");
        AssistantArtifactExport.Attempt replacement=export.open(original,answer,artifact);
        require(export.pendingPicker(abandoned.requestCode)==null&&export.pendingPicker(replacement.requestCode)==replacement,
            "stale Android picker cannot consume replacement artifact");
        require(!export.confirmOutcome(replacement,AssistantArtifactExport.Outcome.VERIFIED),"cannot certify before opening owner destination");
        require(!export.selectDestination(replacement,original,false)&&!export.active(),"unverified document grant cannot start writing");
        AssistantArtifactExport.Attempt admitted=export.open(original,answer,artifact);
        require(export.selectDestination(admitted,original,true)&&export.writing(),"exact source and owner document can proceed once");
        require(!export.selectDestination(admitted,original,true)&&!export.abandonPickerIfMoved(different),
            "grant is single use and an admitted transfer is not silently cancelled by navigation");
        require(!artifact.verified(new byte[artifact.size()])&&artifact.verified(artifact.data()),"readback is exact, not size-only");
        require(export.confirmOutcome(admitted,AssistantArtifactExport.Outcome.VERIFIED)&&!export.active()&&
            export.receiptFor(different).isEmpty()&&export.receiptFor(original).contains("read-back verified"),
            "verified result is visible only in its owning conversation");
    }

    private static void verifyPrivateSourceIntakeBinding(){
        AssistantConversation original=new AssistantConversation(),sameProject=new AssistantConversation();
        AssistantSourceIntake intake=new AssistantSourceIntake();
        AssistantSourceIntake.Attempt text=intake.open(original,AssistantSourceIntake.Kind.TEXT);
        require(intake.pendingPicker(text.requestCode)==text&&!text.takeAdmission(AssistantSourceIntake.Kind.TEXT,original),
            "file picker receipt alone cannot start importing");
        require(!intake.enterReview(text,sameProject,true),"same project is not the selected conversation");
        AssistantSourceIntake.Attempt pdf=intake.open(original,AssistantSourceIntake.Kind.PDF);
        require(intake.pendingPicker(text.requestCode)==null,"late Android text picker cannot select a newer PDF");
        require(intake.enterReview(pdf,original,true)&&!intake.admit(pdf,original,false),"revoked document grant prevents approval");
        AssistantSourceIntake.Attempt image=intake.open(original,AssistantSourceIntake.Kind.IMAGE);
        require(intake.enterReview(image,original,true),"exact current image is reviewable");
        original.replaceDraft("new draft after the picker returned");
        require(!intake.admit(image,original,true)&&original.draft().equals("new draft after the picker returned"),
            "image review cannot consume a changed draft");
        AssistantSourceIntake.Attempt admitted=intake.open(original,AssistantSourceIntake.Kind.TEXT);
        require(intake.enterReview(admitted,original,true)&&intake.admit(admitted,original,true),"explicit current review admits exact source");
        require(!admitted.takeAdmission(AssistantSourceIntake.Kind.PDF,original)&&
            admitted.takeAdmission(AssistantSourceIntake.Kind.TEXT,original)&&
            !admitted.takeAdmission(AssistantSourceIntake.Kind.TEXT,original),"approved source kind can be used once");
    }

    private static void verifyEncryptedDraftRecovery(Context context)throws Exception{
        AssistantConversation notebook=new AssistantConversation();
        String draft="  Private pending text — français 日本語  ";
        try{
            notebook.replaceDraft(draft);
            ControlAssistantMemory.saveConversation(context,notebook);
            AssistantConversation reopened=ControlAssistantMemory.loadConversation(context,notebook.id);
            require(reopened.messages.isEmpty()&&reopened.draft().equals(draft),"recover encrypted draft-only conversation");
            reopened.beginDraft(draft);
            ControlAssistantMemory.saveConversation(context,reopened);
            AssistantConversation interrupted=ControlAssistantMemory.loadConversation(context,notebook.id);
            require(interrupted.draft().isEmpty()&&interrupted.messages.get(0).text.equals(draft.trim()),
                "accepted prompt and cleared draft recover from one record");
            require(interrupted.messages.get(1).state.equals("interrupted"),"recover without replaying unfinished answer");
        }finally{ControlAssistantMemory.deleteConversation(context,notebook.id);}
    }

    private void verifyGuardedConversationManagement(Context context)throws Exception{
        AssistantSession scoped=new AssistantSession();
        AssistantConversation original=scoped.conversation,neighbor=new AssistantConversation();
        String project="Private Management "+java.util.UUID.randomUUID();
        String body="Private source not removed with conversation history.";
        ProjectSourceText source=new ProjectSourceText("reviewed.txt",body.getBytes(java.nio.charset.StandardCharsets.UTF_8));
        String sourceId=ControlAssistantMemory.importProjectSource(context,project,source);
        try{
            AssistantConversation.Review beforeDraft=original.review();
            original.replaceDraft("Private unsent text");
            require(!scoped.updateConversationMetadata(context,beforeDraft,"wrong title",null)&&
                !scoped.deleteReviewedConversation(context,beforeDraft),"stale draft review cannot change or remove local history");
            require(!scoped.updateConversationMetadata(context,neighbor.review(),"wrong conversation",null),
                "different conversation in the same project cannot use a review");
            require(scoped.updateConversationMetadata(context,original.review(),"Owner chosen title",project),
                "owner title and project can be stored before first send");
            original.selectSource(sourceId,"reviewed.txt");
            require(scoped.updateConversationMetadata(context,original.review(),null,"Other private project"),
                "reviewed project move should save");
            AssistantConversation loaded=ControlAssistantMemory.loadConversation(context,original.id);
            require(loaded.title.equals("Owner chosen title")&&loaded.project.equals("Other private project")&&
                loaded.draft().equals("Private unsent text")&&loaded.pendingSourceId.isEmpty(),
                "reopen exact private title, project and draft without moving the pending source");
            loaded.begin("First question");
            require(loaded.title.equals("Owner chosen title"),"first send preserves explicit title");
            neighbor.replaceDraft("Neighbor is retained");
            ControlAssistantMemory.saveConversation(context,neighbor);
            require(!ControlAssistantMemory.deleteProjectSource(context,project,sourceId,"0".repeat(64)),
                "wrong reviewed digest cannot delete matching source id");
            java.util.concurrent.CountDownLatch completed=new java.util.concurrent.CountDownLatch(1);
            scoped.listeners.add(()->{if(!scoped.deletingConversation())completed.countDown();});
            boolean[] admitted={false},repeated={false};
            runOnMainSync(()->{
                AssistantConversation.Review exact=original.review();
                admitted[0]=scoped.deleteReviewedConversation(context,exact);
                repeated[0]=scoped.deleteReviewedConversation(context,exact);
                scoped.save(context); // A pause/rotation during deletion must not recreate the row.
            });
            require(admitted[0]&&!repeated[0]&&completed.await(10,java.util.concurrent.TimeUnit.SECONDS),
                "one exact removal completes asynchronously even if the view detaches");
            require(scoped.conversation!=original&&scoped.status.equals("Conversation removed."),
                "switch away only after durable removal");
            try{ControlAssistantMemory.loadConversation(context,original.id);throw new AssertionError("deleted row survives");}
            catch(IllegalArgumentException expected){require("conversation_missing".equals(expected.getMessage()),"exact absence verified");}
            require(ControlAssistantMemory.loadConversation(context,neighbor.id).draft().equals("Neighbor is retained")&&
                ControlAssistantMemory.readProjectSource(context,project,sourceId).equals(body),
                "removal leaves other conversations and independently imported files untouched");
            require(ControlAssistantMemory.deleteProjectSource(context,project,sourceId,source.digest),"exact reviewed source digest allows removal");
        }finally{
            scoped.work.shutdownNow();scoped.artifactExportWork.shutdownNow();
            ControlAssistantMemory.deleteConversation(context,original.id);
            ControlAssistantMemory.deleteConversation(context,neighbor.id);
            ControlAssistantMemory.deleteProjectSource(context,project,sourceId);
        }
    }

    private static void verifyIncidentSnapshot(Context context)throws Exception{
        long before=ControlEventJournal.snapshot(context,1).getLong("retained_count");
        ControlEventJournal.write(context,"probe_event","isolated_test","failed","fixture_failure",23);
        ControlEventJournal.write(context,"probe_event","isolated_test","completed","fixture_success",42);
        JSONObject snap=ControlEventJournal.snapshot(context,2);
        org.json.JSONArray rows=snap.getJSONArray("events");
        require(rows.length()==2&&snap.getLong("retained_count")>=2,"bounded retained count");
        require(rows.getJSONObject(0).getLong("seq")>rows.getJSONObject(1).getLong("seq"),"newest first evidence");
        require(rows.getJSONObject(0).getLong("utc_ms")>0,"recorded timestamp");
        require("completed".equals(rows.getJSONObject(0).getString("state"))&&"fixture_failure".equals(rows.getJSONObject(1).getString("reason_code")),"observed state and reason");
        if(before<4900)require(snap.getLong("retained_count")==before+2,"retained count is not sequence");
    }

    private static void verifyCaptureFreshness(){
        // This is a timestamp/availability test, not a MediaProjection grant.
        CaptureService.Frame frame=new CaptureService.Frame(new byte[]{1,2,3},100000L,2000L,900,1950);
        require(frame.fresh(2000L,5000L),"new frame available");
        require(frame.fresh(6999L,5000L),"frame just before expiry");
        require(!frame.fresh(7000L,5000L),"expired frame unavailable");
        require(!frame.fresh(1999L,5000L),"future elapsed time rejected");
        require(frame.ageMs(3000L)==1000L,"freshness independent of wall clock");
        require(frame.width==900&&frame.height==1950,"dimensions attached to frame");
        require(!new CaptureService.Frame(new byte[0],100000L,2000L,900,1950)
            .fresh(2000L,5000L),"empty pixels not available");
    }

    private void verify() throws Exception {
        Context context = getTargetContext();
        AssistantConversation conversation = new AssistantConversation();
        long revision = conversation.begin("Estimate a transfer");
        conversation.update(revision, "```asterion_ui\n" + DOCUMENT + "```", "completed");
        AssistantConversation.Message message = conversation.messages.get(1);
        AssistantInterface spec = AssistantInterface.parse(DOCUMENT);
        JSONObject[] reviewed = {null};
        AssistantInterfaceView.Host host = new AssistantInterfaceView.Host() {
            public AssistantInterfaceState snapshot() { return message.interfaceState; }
            public boolean commit(AssistantInterfaceState expected, AssistantInterfaceState next) {
                if(!java.util.Objects.equals(message.interfaceState,expected))return false;
                message.interfaceState = next;
                try { ControlAssistantMemory.saveConversation(context, conversation); }
                catch (Exception error) { throw new AssertionError(error); }
                return true;
            }
            public boolean submit(AssistantInterfaceState expected,String event) { throw new AssertionError("unexpected assistant submission"); }
            public boolean review(AssistantInterfaceState expected,JSONObject proposal) {
                if(!java.util.Objects.equals(message.interfaceState,expected))return false;
                reviewed[0] = proposal;return true;
            }
        };
        View view = AssistantInterfaceView.render(context, spec, 0xffeeeeee, 0xff999999, 0xff223344, host);
        View stale = AssistantInterfaceView.render(context, spec, 0xffeeeeee, 0xff999999, 0xff223344, host);
        require(AssistantInterfaceView.horizontalFits(400,2,140,10)&&!AssistantInterfaceView.horizontalFits(280,2,140,10),"responsive native row admission");
        require(find(view, "54 MB") != null && find(view, "4.5 s") != null, "initial native bindings");
        require(find(view, "Current  ·  54") != null && find(view, "Capacity  ·  180") != null, "initial native chart");
        require(find(view, "Large batch") == null && reviewed[0] == null, "initial condition and review isolation");
        ((Button)find(view, "Use 8 files")).performClick();
        require(find(view, "144 MB") != null && find(view, "12 s") != null, "recomputed native bindings");
        require(find(view, "Current  ·  144") != null && find(view, "Current  ·  54") == null, "chart recomputed after state change");
        require(find(view, "Large batch") != null && reviewed[0] == null, "updated condition without tool submission");
        ((Button)find(stale, "Use 8 files")).performClick();
        ((Button)find(stale, "Review queue")).performClick();
        require(reviewed[0]==null&&find(stale,"54 MB")!=null,"stale widget neither overwrote state nor reviewed outdated values");
        AssistantConversation recovered = ControlAssistantMemory.loadConversation(context, conversation.id);
        require(spec.restore(recovered.messages.get(1).interfaceState).get("files") == 8, "encrypted state restoration");
        ((Button)find(view, "Review queue")).performClick();
        require(reviewed[0] != null && reviewed[0].getJSONObject("payload").getInt("files") == 8,
            "explicit review receives current values");
    }

    private static JSONObject tier(String file,String sha,long bytes,String precision)throws Exception{
        return new JSONObject().put("file",file).put("bytes",bytes).put("sha256",sha)
            .put("source","Synthetic signed-profile parser fixture only")
            .put("foundation_revision","a".repeat(40)).put("qualification_evidence_sha256","b".repeat(64))
            .put("distribution","owner_import").put("weight_precision",precision)
            .put("max_input_chars",24000).put("max_new_tokens",768).put("context_tokens",4096)
            .put("system_text","Same cognitive identity").put("allow_smaller_context",true)
            .put("memory_budget",new JSONObject().put("resident_weight_bytes",bytes)
                .put("workspace_bytes",256L<<20).put("kv_bytes_per_token",128L<<10))
            .put("adapter",new JSONObject().put("file","fixture-adapter.gguf")
                .put("bytes",1L<<20).put("sha256","c".repeat(64)).put("base_sha256",sha));
    }
    private static int admit(OnDeviceModelProfile p,long available,boolean warm){
        return ModelMemoryPolicy.context(available,128L<<20,false,false,p.residentBytes,
            p.adapterBytes,p.workspaceBytes,p.kvBytesPerToken,p.contextTokens,p.outputTokens,
            p.allowSmallerContext,warm);
    }
    private static void verifyAdaptiveAdmission(Context context)throws Exception{
        JSONObject high=tier("fixture-q4.gguf","d".repeat(64),3032091584L,"Q4_K_M");
        JSONObject compact=tier("fixture-iq2.gguf","e".repeat(64),1953751008L,"IQ2_M");
        high.put("fallback_profiles",new org.json.JSONArray().put(compact));
        java.util.List<OnDeviceModelProfile> profiles=OnDeviceModelProfile.parseProfiles(high);
        require(profiles.size()==2&&profiles.get(0).adapterSha256.equals(profiles.get(1).adapterSha256),
            "signed tiers share one learned adapter");
        OnDeviceModelProfile q4=profiles.get(0),iq2=profiles.get(1);
        try{admit(q4,3_000_000_000L,false);throw new AssertionError("Q4 admitted without memory");}
        catch(IllegalStateException expected){require(expected.getMessage().contains("memory_budget"),"Q4 low-memory failure");}
        try{admit(iq2,2_000_000_000L,false);throw new AssertionError("compact admitted without reserve");}
        catch(IllegalStateException expected){require(expected.getMessage().contains("memory_budget"),"compact low-memory failure");}
        require(admit(iq2,3_000_000_000L,false)>=1024,"3GB compact context");
        require(admit(q4,4_000_000_000L,false)>=1024,"4GB admitted Q4");
        require(admit(q4,5_000_000_000L,false)==4096,"5GB full Q4 context");
        require(admit(q4,2_000_000_000L,true)==4096,"warm resident is not double counted");
        long cold=ModelMemoryPolicy.minimumCold(q4.residentBytes,q4.adapterBytes,q4.workspaceBytes,
            q4.kvBytesPerToken,q4.contextTokens,q4.outputTokens,q4.allowSmallerContext);
        require(!ModelMemoryPolicy.considerUpgrade(3_000_000_000L,128L<<20,iq2.residentBytes,cold,1),
            "upgrade cooldown");
        require(ModelMemoryPolicy.considerUpgrade(3_000_000_000L,128L<<20,iq2.residentBytes,cold,30000),
            "reclaim estimate warrants fresh sample");
        require(!ModelMemoryPolicy.considerUpgrade(3_000_000_000L,128L<<20,0,cold,30000),
            "fresh sample still denies cold upgrade");
        require(ModelMemoryPolicy.considerUpgrade(5_000_000_000L,128L<<20,0,cold,30000),
            "fresh high-memory sample permits upgrade");
        try{ModelMemoryPolicy.context(5_000_000_000L,128L<<20,true,false,q4.residentBytes,
            q4.adapterBytes,q4.workspaceBytes,q4.kvBytesPerToken,4096,768,true,false);
            throw new AssertionError("low-memory flag ignored");}
        catch(IllegalStateException expected){require("android_memory_pressure".equals(expected.getMessage()),"low memory gate");}
        compact.put("foundation_revision","f".repeat(40));
        try{OnDeviceModelProfile.parseProfiles(high);throw new AssertionError("unrelated foundation accepted");}
        catch(IllegalArgumentException expected){require("incompatible_adaptive_profile".equals(expected.getMessage()),"foundation binding");}
        compact.put("foundation_revision","a".repeat(40)).remove("qualification_evidence_sha256");
        try{OnDeviceModelProfile.parseProfiles(high);throw new AssertionError("unqualified fallback accepted");}
        catch(IllegalArgumentException expected){require("incompatible_adaptive_profile".equals(expected.getMessage()),"qualification gate");}
        require(OnDeviceModelProfile.readProfiles(context).size()==1,"existing signed legacy profile unchanged");
    }


    private static String computeBlock(String body){
        String fence=String.valueOf((char)96).repeat(3);
        return fence+AssistantCompute.FENCE+"\n"+body+"\n"+fence;
    }
    private static AssistantCompute.Receipt compute(String body){
        AssistantCompute.Receipt receipt=AssistantCompute.direct(computeBlock(body));
        require(receipt!=null&&receipt.ok(),"valid computation: "+body+(receipt==null?"":": "+receipt.error));
        return receipt;
    }
    private static void rejectCompute(String body){
        AssistantCompute.Receipt receipt=AssistantCompute.direct(computeBlock(body));
        require(receipt!=null&&!receipt.ok(),"invalid input not rejected");
    }
    private static void verifySymbolicComputation(Context context)throws Exception{
        require(compute("linear|x|y\neq|2|3|7\neq|4|-1|5").result.contains("x = 11/7, y = 9/7"),
            "exact rational linear solution");
        require(compute("linear|x\neq|0.25|1/3").result.contains("x = 4/3"),"decimal and fractional coefficients");
        require(compute("linear|x|y\neq|1|1|3").result.contains("Free variable y: x = -1, y = 1"),
            "parametric nullspace");
        require(compute("linear|x\neq|1|2\neq|1|3").result.contains("0 = 1"),"inconsistency certificate");
        require(compute("linear|x\neq|0|0").result.contains("Infinitely many solutions"),"zero rank");
        require(compute("linear|x|y\neq|0|1|2\neq|1|0|3\neq|1|1|5").result.contains("x = 3, y = 2"),
            "row swap and overdetermined system");
        require(compute("schedule\ntask|Build|3|\ntask|Test|5|Build\ntask|Docs|2|Build\ntask|Release|1|Test,Docs")
            .result.contains("Minimum completion time: 9 time units"),"minimum dependency makespan");
        require(compute("schedule\ntask|Build|3|\ntask|Test|5|Build\ntask|Docs|2|Build\ntask|Release|1|Test,Docs")
            .result.contains("Docs | 3 | 5 | 6 | 3"),"schedule slack");
        require(compute("schedule\ntask|A|1|B\ntask|B|2|A").result.contains("cycle A -> B -> A"),"cycle witness");
        require(compute("schedule\ntask|A|3|\ntask|B|8|").result.contains("A | 0 | 3 | 5 | 5"),"independent branches");
        require(compute("path|A|D\nedge|A|B|4\nedge|B|D|4\nedge|A|C|2\nedge|C|B|1\nedge|C|D|9")
            .result.contains("A -> C -> B -> D.\nTotal cost: 7"),"optimal path, not greedy destination");
        require(compute("path|A|B\nedge|B|A|1").result.contains("No directed path"),"unreachable path");
        require(compute("path|A|A\nedge|A|B|0").result.contains("Total cost: 0"),"zero length route");
        require(compute("path|A|C\nedge|A|B|0\nedge|B|A|0\nedge|B|C|0").result.contains("Total cost: 0"),
            "zero cost cycle handled");
        rejectCompute("linear|x|x\neq|1|2|3");
        rejectCompute("linear|x\neq|1/0|2");
        rejectCompute("linear|x\neq|System.exit(0)|2");
        rejectCompute("schedule\ntask|A|2|Unknown");
        rejectCompute("schedule\ntask|A|1|\ntask|A|3|");
        rejectCompute("path|A|B\nedge|A|B|-1");
        rejectCompute("path|A|B\nedge|A|B|2\nedge|A|B|1");
        require(!AssistantCompute.direct(computeBlock("linear|x\neq|1|2")+"\nignored").ok(),"trailing data rejected");
        require(AssistantCompute.direct(computeBlock("linear|x\neq|1|2").replace("\n","\r\n")).ok(),"CRLF supported");
        // Seeded independent exact integer solutions, with nonzero diagonal
        // coefficients and a guaranteed full-rank triangular coefficient matrix.
        java.util.Random random=new java.util.Random(20261201L);
        for(int sample=0;sample<32;sample++){
            long[] x={random.nextInt(31)-15,random.nextInt(31)-15,random.nextInt(31)-15};
            StringBuilder rows=new StringBuilder("linear|x|y|z");
            for(int i=0;i<3;i++){
                long rhs=0;long[] coefficients=new long[3];
                for(int j=i;j<3;j++){
                    coefficients[j]=j==i?random.nextInt(7)+1:random.nextInt(15)-7;
                    rhs+=coefficients[j]*x[j];
                }
                rows.append("\neq|").append(coefficients[0]).append("|").append(coefficients[1])
                    .append("|").append(coefficients[2]).append("|").append(rhs);
            }
            require(compute(rows.toString()).result.contains("x = "+x[0]+", y = "+x[1]+", z = "+x[2]),
                "generated independent exact solution "+sample);
        }
        // Real Android assistant generation entry point, not just a direct
        // solver call. The native symbolic branch must succeed without model
        // weights; its telemetry must explicitly report no neural inference.
        InferenceGate.Request request=new InferenceGate.Request();
        String answer=OnDeviceLlm.generate(context,computeBlock("linear|x\neq|3|7"),request);
        require(answer.contains("x = 7/3")&&"end_of_generation".equals(request.finishReason()),
            "integrated direct assistant computation");
        JSONObject metrics=OnDeviceLlm.status(context).getJSONObject("last_completed_generation");
        require("native_symbolic".equals(metrics.getString("engine"))&&!metrics.getBoolean("model_used")
            &&metrics.getBoolean("local_compute_verified"),"truthful model-free telemetry");
        InferenceGate.Request arithmetic=new InferenceGate.Request();
        String calculated=OnDeviceLlm.generate(context,
            "What's √64/0.125+1.11 and is it bigger than 65.9?",arithmetic);
        require(calculated.contains("No. 65.11 < 65.9")&&"end_of_generation".equals(arithmetic.finishReason()),
            "owner audit arithmetic end-to-end regression");
        JSONObject calculationMetrics=OnDeviceLlm.status(context).getJSONObject("last_completed_generation");
        require("native_calculator".equals(calculationMetrics.getString("engine"))&&
            !calculationMetrics.getBoolean("model_used")&&calculationMetrics.getBoolean("local_compute_verified"),
            "verified deterministic calculation without model inference");
    }


    private static void verifyPhoneExport(Context context)throws Exception{
        // Actual Android document provider, private staging and random-access
        // read, on the disposable emulator only. Never touch an owner device.
        byte[] source=new byte[PhoneExportStore.CHUNK_MAX*2+37];
        new java.util.Random(6511).nextBytes(source);
        android.content.ContentValues values=new android.content.ContentValues();
        values.put(android.provider.MediaStore.MediaColumns.DISPLAY_NAME,"control-export-fixture.bin");
        values.put(android.provider.MediaStore.MediaColumns.MIME_TYPE,"application/octet-stream");
        values.put(android.provider.MediaStore.MediaColumns.RELATIVE_PATH,"Download/Asterion Control Test");
        values.put(android.provider.MediaStore.MediaColumns.IS_PENDING,1);
        android.content.ContentResolver resolver=context.getContentResolver();
        android.net.Uri uri=resolver.insert(android.provider.MediaStore.Downloads.EXTERNAL_CONTENT_URI,values);
        require(uri!=null,"emulator fixture creation");
        try{
            try(java.io.OutputStream out=resolver.openOutputStream(uri)){out.write(source);}
            android.content.ContentValues published=new android.content.ContentValues();
            published.put(android.provider.MediaStore.MediaColumns.IS_PENDING,0);
            resolver.update(uri,published,null,null);
            require(PhoneExportStore.list(context).getJSONArray("exports").length()==0,"no implicit phone export");
            JSONObject export=PhoneExportStore.prepare(context,uri);
            String id=export.getString("id");
            String sha=java.util.HexFormat.of().formatHex(java.security.MessageDigest.getInstance("SHA-256").digest(source));
            require(sha.equals(export.getString("sha256"))&&export.getLong("size")==source.length,"actual Android snapshot SHA-256");
            require(PhoneExportStore.list(context).getJSONArray("exports").getJSONObject(0).getString("id").equals(id),"durable export identity");
            java.io.ByteArrayOutputStream combined=new java.io.ByteArrayOutputStream();
            for(int offset=0;offset<source.length;){
                int length=Math.min(PhoneExportStore.CHUNK_MAX,source.length-offset);
                JSONObject args=new JSONObject().put("export_id",id).put("offset",offset).put("length",length);
                JSONObject row=PhoneExportStore.chunk(context,args);
                byte[] raw=java.util.Base64.getDecoder().decode(row.getString("data"));
                require(java.util.Arrays.equals(raw,java.util.Arrays.copyOfRange(source,offset,offset+length)),"exact exported range");
                require(row.getString("data").equals(PhoneExportStore.chunk(context,args).getString("data")),"idempotent export retry");
                combined.write(raw);offset+=length;
            }
            require(java.util.Arrays.equals(source,combined.toByteArray()),"Android multichunk reconstruction");
            for(JSONObject invalid:new JSONObject[]{
                new JSONObject().put("export_id","../private").put("offset",0).put("length",1),
                new JSONObject().put("export_id",id).put("offset",source.length).put("length",1),
                new JSONObject().put("export_id",id).put("offset",0).put("length",1).put("path","/sdcard")
            }){
                try{PhoneExportStore.chunk(context,invalid);throw new AssertionError("unapproved export range accepted");}
                catch(IllegalArgumentException expected){}
            }
            // Simulate an existing 0.9.41 prepared receipt, then add a second file.
            java.io.File folder=new java.io.File(context.getNoBackupFilesDir(),"native-phone-export-v1");
            require(new java.io.File(folder,id+".json").renameTo(new java.io.File(folder,"active.json")),"retained legacy receipt");
            JSONObject second=PhoneExportStore.prepare(context,uri);
            require(!id.equals(second.getString("id"))&&PhoneExportStore.list(context).getJSONArray("exports").length()==2,"independent prepared files");
            // A damaged independent record cannot prevent listing/reading
            // the valid sibling, or cause automatic deletion of its bytes.
            String broken="a".repeat(32);
            // Use Android-supported stream I/O, not Java SE Files.writeString.
            // Deliberately retain invalid JSON to exercise damaged-receipt isolation.
            try (java.io.FileOutputStream invalid = new java.io.FileOutputStream(new java.io.File(folder, broken + ".json"))) {
                invalid.write("{invalid".getBytes(java.nio.charset.StandardCharsets.UTF_8));
                invalid.getFD().sync();
            }
            JSONObject inventory=PhoneExportStore.list(context);
            require(inventory.getInt("unavailable_count")==1&&inventory.getJSONArray("exports").length()==2,"damaged receipt isolated");
            require(PhoneExportStore.chunk(context,new JSONObject().put("export_id",second.getString("id")).put("offset",0).put("length",1)).getString("sha256").equals(sha),"valid sibling remains readable");
            PhoneExportStore.revoke(context,second.getString("id"));
            require(PhoneExportStore.chunk(context,new JSONObject().put("export_id",id).put("offset",0).put("length",1)).getString("sha256").equals(sha),"revoking sibling preserves original");
            PhoneExportStore.revoke(context);
            require(PhoneExportStore.list(context).getJSONArray("exports").length()==0,"revocation removes export");
            try{PhoneExportStore.chunk(context,new JSONObject().put("export_id",id).put("offset",0).put("length",1));throw new AssertionError("revoked export still readable");}
            catch(IllegalArgumentException expected){}
            try(java.io.InputStream in=resolver.openInputStream(uri)){
                require(java.util.Arrays.equals(source,in.readAllBytes()),"original document unchanged by revocation");
            }
        }finally{
            PhoneExportStore.revoke(context);resolver.delete(uri,null,null);
        }
    }

    private static long metric(String report,String label){
        java.util.regex.Matcher m=java.util.regex.Pattern.compile(java.util.regex.Pattern.quote(label)+": ([0-9]+)").matcher(report);
        require(m.find(),"missing memory metric "+label);return Long.parseLong(m.group(1));
    }

    private static JSONObject verifyIndexedProjectMemory(Context context)throws Exception{
        // Exercise the identical Unicode term and overlapping-window semantics,
        // including a term truncated at an excerpt boundary. No probabilistic
        // prefilter may remove a hit from the original exact ranker.
        String unicode=" ".repeat(1595)+"abcdefghijkl ＡＳＴＥＲＩＯＮ mémoire 日本語検索 "+
            "漢字かなカナ 한글 💫 "+("ordinary evidence ").repeat(700)+"tailidentifier";
        ProjectSourceText sample=new ProjectSourceText("MetadataKeyword",unicode.getBytes(java.nio.charset.StandardCharsets.UTF_8));
        java.util.List<ProjectSourceText.Passage> spans=sample.passages();
        ProjectSourceIndex decoded=ProjectSourceIndex.decode(ProjectSourceIndex.build(spans,unicode.length()).encode(),unicode.length());
        for(String term:new String[]{"abcde","abcdefghijkl","asterion","mémoire","日本語","語検","한글","tailidentifier","MetadataKeyword","missingword"}){
            AssistantMemorySearch baseline=new AssistantMemorySearch(term),filtered=new AssistantMemorySearch(term);
            for(int i=0;i<spans.size();i++){
                ProjectSourceText.Passage p=spans.get(i);
                require(decoded.matches(i,p.start,p.end),"exact indexed span");
                String id="passage-"+i;
                baseline.add(id,"Index fixture",sample.name,p.text,1,true);
                if(decoded.mightMatch(i,filtered)||filtered.matchesMetadata(sample.name))
                    filtered.add(id,"Index fixture",sample.name,p.text,1,true);
            }
            require(baseline.render().equals(filtered.render()),"index changed exact search result for "+term);
        }
        // Real v3 -> v4 database migration on this disposable emulator.
        // Only the derived index table is removed. Original encrypted data,
        // IDs, history and the original AndroidKeyStore key remain untouched.
        String migrationProject="Index Migration Fixture",legacyText="Legacyquartz exact archived decision.";
        String legacyId=ControlAssistantMemory.importProjectSource(context,migrationProject,
            new ProjectSourceText("legacy-source.txt",legacyText.getBytes(java.nio.charset.StandardCharsets.UTF_8)));
        java.io.File database=context.getDatabasePath("asterion_control_ai_memories_v1.db");
        try(android.database.sqlite.SQLiteDatabase db=android.database.sqlite.SQLiteDatabase.openDatabase(
                database.getAbsolutePath(),null,android.database.sqlite.SQLiteDatabase.OPEN_READWRITE)){
            db.execSQL("DROP TABLE project_source_index");db.setVersion(3);
        }
        require(ControlAssistantMemory.readProjectSource(context,migrationProject,legacyId).equals(legacyText),"migration preserves exact original");
        String migrated=ControlAssistantMemory.projectSourceContext(context,migrationProject,"Legacyquartz",new InferenceGate.Request());
        require(migrated.contains(legacyText)&&metric(migrated,"derived indexes repaired")==1,"legacy source reindexed after exact digest");
        String indexed=ControlAssistantMemory.projectSourceContext(context,migrationProject,"Legacyquartz",new InferenceGate.Request());
        require(indexed.contains(legacyText)&&metric(indexed,"indexed documents")==1,"persistent index reopened");
        // Authenticated index corruption must fall back to exact originals, not
        // silently hide them, and must never rewrite the source passages.
        try(android.database.sqlite.SQLiteDatabase db=android.database.sqlite.SQLiteDatabase.openDatabase(
                database.getAbsolutePath(),null,android.database.sqlite.SQLiteDatabase.OPEN_READWRITE)){
            android.content.ContentValues row=new android.content.ContentValues();
            row.put("payload",new byte[32]);db.update("project_source_index",row,"source_id=?",new String[]{legacyId});
        }
        String repaired=ControlAssistantMemory.projectSourceContext(context,migrationProject,"Legacyquartz",new InferenceGate.Request());
        require(repaired.contains(legacyText)&&metric(repaired,"invalid indexes")==1&&metric(repaired,"derived indexes repaired")==1,
            "damaged index recovered from exact authenticated data");
        require(ControlAssistantMemory.deleteProjectSource(context,migrationProject,legacyId),"delete original and index");
        try(android.database.sqlite.SQLiteDatabase db=android.database.sqlite.SQLiteDatabase.openDatabase(
                database.getAbsolutePath(),null,android.database.sqlite.SQLiteDatabase.OPEN_READONLY);
                android.database.Cursor rows=db.rawQuery("SELECT COUNT(*) FROM project_source_index WHERE source_id=?",new String[]{legacyId})){
            require(rows.moveToFirst()&&rows.getInt(0)==0,"deleted source left no derived index");
        }

        // Real Android storage corpus, larger than the previous 32 MiB scan
        // ceiling. The wanted original is older than every distractor. Test
        // data contains only synthetic non-owner content.
        String project="Large Index Fixture",marker="stellarcinnabarvault";
        String sentence="calibration transmission catalogue stability verified numerical workspace archival reference measured component deterministic output.\n";
        int repeats=1_800_000/sentence.length();
        String body=sentence.repeat(repeats);
        java.util.List<String> ids=new java.util.ArrayList<>();
        long bytes=0,newerBytes=0,words=0,started=android.os.SystemClock.elapsedRealtime();
        String oldest=null,oldText=null;
        for(int i=0;i<20;i++){
            String text="Synthetic batch "+i+"\n"+(i==0?marker+" retained original requirement.\n":"")+body;
            byte[] raw=text.getBytes(java.nio.charset.StandardCharsets.UTF_8);
            String id=ControlAssistantMemory.importProjectSource(context,project,new ProjectSourceText("corpus-"+i+".txt",raw));
            ids.add(id);bytes+=raw.length;words+=(long)repeats*13;
            if(i==0){oldest=id;oldText=text;}else newerBytes+=raw.length;
        }
        long importMs=android.os.SystemClock.elapsedRealtime()-started;
        require(newerBytes>32L*1024*1024&&words>1_000_000,"scale fixture exceeds old scan ceiling");
        String isolatedId=ControlAssistantMemory.importProjectSource(context,"Different Index Fixture",
            new ProjectSourceText("unrelated.txt",(marker+" foreign project only").getBytes(java.nio.charset.StandardCharsets.UTF_8)));
        long before=android.os.SystemClock.elapsedRealtime();
        String result=ControlAssistantMemory.projectSourceContext(context,project,marker,new InferenceGate.Request());
        long queryMs=android.os.SystemClock.elapsedRealtime()-before;
        require(result.contains("coverage: all project passages"),"complete indexed lexical coverage: "+result.substring(0,Math.min(600,result.length())));
        require(result.contains(oldest+"/0")&&result.contains(marker+" retained original requirement.")&&!result.contains(isolatedId),
            "old exact passage and project isolation");
        long considered=metric(result,"Considered passages"),decrypted=metric(result,"decrypted passages"),
            skipped=metric(result,"conservative lexical prefilter skipped");
        require(metric(result,"indexed documents")==20&&considered>4000&&decrypted<16&&considered==decrypted+skipped,
            "large corpus was not selectively retrieved");
        require(ControlAssistantMemory.readProjectSource(context,project,oldest).equals(oldText),"complete old original still recoverable");
        for(String id:ids)require(ControlAssistantMemory.deleteProjectSource(context,project,id),"fixture deletion");
        require(ControlAssistantMemory.deleteProjectSource(context,"Different Index Fixture",isolatedId),"cross-project fixture deletion");
        return new JSONObject().put("source_bytes",bytes).put("newer_source_bytes",newerBytes)
            .put("synthetic_word_occurrences_lower_bound",words).put("documents",20)
            .put("considered_passages",considered).put("decrypted_passages",decrypted).put("prefiltered_passages",skipped)
            .put("import_ms",importMs).put("retrieval_ms",queryMs)
            .put("legacy_migration",true).put("authenticated_index_recovery",true)
            .put("exact_old_source_readback",true).put("project_isolation",true)
            .put("lexical_coverage_complete",true).put("physical_samsung_verified",false);
    }

    private static View find(View view, String value) {
        if (view instanceof TextView text && value.contentEquals(text.getText())) return view;
        if (view instanceof ViewGroup group)
            for (int i = 0; i < group.getChildCount(); i++) {
                View found = find(group.getChildAt(i), value);
                if (found != null) return found;
            }
        return null;
    }
    private static void require(boolean condition, String message) {
        if (!condition) throw new AssertionError(message);
    }
}
