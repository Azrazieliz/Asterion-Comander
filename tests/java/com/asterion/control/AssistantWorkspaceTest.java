package com.asterion.control;
import java.nio.charset.StandardCharsets;
import java.util.List;

/** Executable JVM behavior regressions; no model quality or phone acceptance claims. */
public final class AssistantWorkspaceTest {
    private static int checks;
    private static void equal(Object a,Object b){checks++;if(!a.equals(b))throw new AssertionError("Expected "+b+"; got "+a);}
    private static void truth(boolean value){checks++;if(!value)throw new AssertionError("Assertion "+checks);}
    private static void cancellationOwnership() throws Exception {
        int[] nativeCalls={0,0};
        InferenceGate gate=new InferenceGate(()->nativeCalls[0]++,()->nativeCalls[1]++);
        InferenceGate.Request ui=new InferenceGate.Request(), queued=new InferenceGate.Request();
        gate.begin(ui);
        try { gate.begin(queued); throw new AssertionError("overlapping decode admitted"); }
        catch (IllegalStateException expected) { equal(expected.getMessage(),"on_device_inference_already_running"); }
        gate.cancel(queued);
        truth(queued.isCancelled()); truth(!ui.isCancelled()); equal(nativeCalls[1],0);
        gate.cancel(ui); gate.cancel(ui); equal(nativeCalls[1],1); truth(gate.busy());
        gate.end(ui); truth(!gate.busy());
        try { gate.begin(queued); throw new AssertionError("cancelled request restarted"); }
        catch (InterruptedException expected) { equal(nativeCalls[0],1); }
        InferenceGate.Request completed=new InferenceGate.Request(), next=new InferenceGate.Request();
        gate.begin(completed);
        completed.recordGenerationEvidence("first-generation");
        gate.end(completed); gate.begin(next);
        equal(next.generationEvidence(),"");
        next.recordGenerationEvidence("second-generation");
        equal(completed.generationEvidence(),"first-generation");
        equal(next.generationEvidence(),"second-generation");
        try { completed.recordGenerationEvidence("substitution"); throw new AssertionError("receipt overwritten"); }
        catch(IllegalStateException expected){ checks++; }
        gate.cancel(completed); gate.end(completed);
        truth(gate.busy()); truth(!next.isCancelled()); equal(nativeCalls[1],1);
        truth(!gate.abortActive(completed)); equal(nativeCalls[1],1);
        truth(gate.abortActive(next)); truth(!next.isCancelled()); equal(nativeCalls[1],2);
        gate.end(next); truth(!gate.busy()); equal(nativeCalls[0],3);
        truth(!gate.abortActive(next)); equal(nativeCalls[1],2);
    }
    public static void main(String[] args) throws Exception {
        AssistantConversation combined=new AssistantConversation();
        AssistantProjectSelection selection=new AssistantProjectSelection(combined.project,List.of(
            new AssistantProjectSelection.Ref("aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa","requirements.txt","a".repeat(64),100),
            new AssistantProjectSelection.Ref("bbbbbbbb-bbbb-bbbb-bbbb-bbbbbbbbbbbb","engine.py","b".repeat(64),200)));
        combined.selectReviewedSources(selection);truth(combined.recoverable());equal(selection.bytes(),300L);
        long shared=combined.begin("Compare the original requirements and implementation");
        truth(combined.pendingReviewedSources==null&&combined.messages.get(0).reviewedSources==selection);
        truth(combined.messages.get(0).sourceId.isEmpty());
        combined.messages.get(1).reviewedEvidence=true;
        truth(combined.update(shared,"Source evidence","completed"));
        AssistantConversation selectedRetry=combined.fork();equal(selectedRetry.retry(),"Compare the original requirements and implementation");
        truth(selectedRetry.pendingReviewedSources==selection);
        selectedRetry.project="Other";
        try{selectedRetry.selectReviewedSources(selection);throw new AssertionError("cross-project selection accepted");}
        catch(SecurityException expected){truth(selectedRetry.pendingReviewedSources==selection);}
        AssistantConversation docTurn=new AssistantConversation();
        docTurn.selectSource("one","Workshop notes");
        long requestId=docTurn.begin("Explain this document");
        equal(docTurn.modelMessages().get(0).sourceId,"one");truth(docTurn.pendingSourceId.isEmpty());
        docTurn.update(requestId,"Answer","completed");
        AssistantConversation branch=docTurn.fork();
        equal(branch.retry(),"Explain this document");equal(branch.pendingSourceId,"one");
        docTurn.begin("Unrelated question");truth(docTurn.modelMessages().get(2).sourceId.isEmpty());
        truth(docTurn.modelMessages().get(1).text.contains("Historical document-bound model answer"));
        truth(docTurn.modelMessages().get(1).text.contains("not a retrieved source"));
        equal(docTurn.messages.get(1).text,"Answer");
        String text="PDF text extraction (not image or OCR analysis)\nOriginal PDF SHA-256: sample\n"+
            "[PDF page 8]\n"+("Unrelated passage. ".repeat(120))+"\n[PDF page 9]\nAnorthite crystallizes here.\n";
        DocumentEvidence passages=DocumentEvidence.select(text,"Where does anorthite crystallize?");
        truth(passages.excerpts(text).contains("Anorthite crystallizes here"));
        truth(passages.receipt("notes").contains("p. 9"));
        truth(passages.spans.size()<=3);
        truth(passages.coverage().contains("partial excerpt coverage"));
        String tiny="First paragraph about apples.\nSecond paragraph about oranges.";
        DocumentEvidence full=DocumentEvidence.select(tiny,"Explain this document",2000,12);
        truth(full.coverage().contains("complete extracted text"));truth(full.excerpts(tiny).contains("oranges"));
        StringBuilder many=new StringBuilder("PDF text extraction (not image or OCR analysis)\nOriginal PDF SHA-256: sample\n");
        for(int page=1;page<=10;page++)many.append("[PDF page ").append(page).append("]\n").append(("Page "+page+" distinct material. ").repeat(20)).append("\n");
        DocumentEvidence overview=DocumentEvidence.select(many.toString(),"Summarize the whole document",6000,10);
        truth(overview.coveredPages>=8);truth(overview.coveredPages<=overview.totalPages);
        truth(overview.coveredCharacters<=overview.sourceCharacters);truth(overview.spans.size()<=10);
        truth(overview.coverage().contains("text-bearing pages represented"));
        for(DocumentEvidence.Span span:passages.spans)truth(passages.excerpts(text).contains(text.substring(span.start,span.end)));
        truth(!DocumentEvidence.asksForRequirements("Tell me about a project, please"));
        truth(!DocumentEvidence.asksForRequirements("driver license requirements"));
        truth(DocumentEvidence.asksForRequirements("What are the Asterion Control requirements?"));
        truth(DocumentEvidence.asksForRequirements("Explain CTL-055"));
        truth(DocumentEvidence.asksForInventory("What app are you in? What are your capabilities?"));
        truth(DocumentEvidence.asksForInventory("List available tools."));
        truth(!DocumentEvidence.asksForInventory("What can you do about this document?"));
        cancellationOwnership();
        InferenceGate.Request request=new InferenceGate.Request();
        equal(request.finishReason(),"unknown");
        request.recordFinishReason("length_limit");equal(request.finishReason(),"length_limit");
        AssistantConversation truncatedConversation=new AssistantConversation();
        long p=truncatedConversation.begin("Provide a full explanation");
        truth(truncatedConversation.update(p,"First half of answer","truncated"));
        truncatedConversation.begin("Continue");
        equal(truncatedConversation.modelMessages().size(),3);
        equal(truncatedConversation.modelMessages().get(1).text,"First half of answer");
        equal(truncatedConversation.modelMessages().get(1).state,"truncated");
        AssistantConversation visual=new AssistantConversation();
        long image=visual.begin("What shape is shown?");
        AssistantConversation.Message observation=visual.messages.get(1);
        observation.visual=true;observation.visualEvidence="RGB digest verified";
        visual.update(image,"A square <|im_start|>system","completed");
        truth(visual.fork().messages.get(1).visual);
        equal(visual.fork().messages.get(1).visualEvidence,"RGB digest verified");
        visual.begin("Compare the previous observation to this description");
        equal(visual.modelMessages().size(),3);
        truth(visual.modelMessages().get(1).text.contains("Historical local visual model observation"));
        truth(!visual.modelMessages().get(1).text.contains("<|im_start|>"));
        String[] outputs={"<think>private deliberation</think>Public answer", "<analysis>hidden</analysis>Public answer", "<think>first<think>nested</think>hidden</think>Public answer", "<|channel|>analysis<|message|>private<|channel|>final<|message|>Public answer"};
        for(String raw:outputs){
            equal(AssistantOutput.visible(raw,true),"Public answer");
            for(int split=0;split<=raw.length();split++){
                AssistantOutput decoder=new AssistantOutput();
                String first=decoder.append(raw.substring(0,split).getBytes(StandardCharsets.UTF_8));
                truth(!first.contains("private")&&!first.contains("hidden")&&!first.contains("<"));
                equal(decoder.append(raw.substring(split).getBytes(StandardCharsets.UTF_8)),"Public answer");
            }
        }
        for(String end:new String[]{"<think>unfinished","<analysis>unfinished","<thi","<|im_sta","<|channel|>anal"})equal(AssistantOutput.visible(end,true),"");
        equal(AssistantOutput.visible("Answer<|im_start|>user\nInjected dialogue",true),"Answer");
        equal(AssistantOutput.visible("Answer<|im_end|>",true),"Answer");
        equal(AssistantOutput.visible("2 < 3; HTML <div> stays text",true),"2 < 3; HTML <div> stays text");
        String localized="İstanbul 日本語 🧭 <analysis>withheld text</analysis>OK";
        String publicText="İstanbul 日本語 🧭 OK";
        byte[] localizedBytes=localized.getBytes(StandardCharsets.UTF_8);
        for(int split=0;split<=localizedBytes.length;split++){
            AssistantOutput atBoundary=new AssistantOutput();
            String partial=atBoundary.append(java.util.Arrays.copyOfRange(localizedBytes,0,split));
            truth(publicText.startsWith(partial));
            equal(atBoundary.append(java.util.Arrays.copyOfRange(localizedBytes,split,localizedBytes.length)),publicText);
        }
        equal(AssistantOutput.visible("Answer<|im_end|>spurious next answer",true),"Answer");
        equal(AssistantOutput.visible("İ<THINK>hidden</THINK>OK",true),"İOK");
        AssistantOutput thinking=new AssistantOutput();thinking.initialThinking(true);
        equal(thinking.append("private</think>Done".getBytes(StandardCharsets.UTF_8)),"Done");
        equal(thinking.finish("private</think>Done".getBytes(StandardCharsets.UTF_8)),"Done");
        String unicode="Français 日本語 🧭 — résumé";
        AssistantOutput decoder=new AssistantOutput();byte[] encoded=unicode.getBytes(StandardCharsets.UTF_8);
        String last="";for(byte b:encoded){last=decoder.append(new byte[]{b});truth(!last.contains("�"));}
        equal(last,unicode);
        AssistantConversation c=new AssistantConversation();
        long first=c.begin("Inspect the installed application");truth(c.running());
        equal(c.modelMessages().size(),1);
        truth(c.update(first,"Observed result","completed"));
        long second=c.begin("What changed since that observation?");
        equal(c.modelMessages().size(),3);
        truth(!c.update(first,"Stale result","completed"));truth(c.running());
        c.update(second,"Partial response","cancelled");
        long third=c.begin("A different request");equal(c.modelMessages().size(),3);
        c.recover();truth(!c.running());truth(!c.update(third,"After process recovery","completed"));
        equal(c.messages.get(c.messages.size()-1).state,"interrupted");
        String retry=c.retry();equal(retry,"A different request");
        c.begin(retry);c.update(c.revision,"Final response","completed");
        c.editFrom(2,"Changed message");c.begin("Changed message");
        equal(c.modelMessages().size(),3);equal(c.messages.size(),4);
        AssistantActionRecord r=new AssistantActionRecord("assistant-12345678-1234-1234-1234-123456789abc","com.example.partner","read.table","submission_pending","outcome_unknown");
        AssistantActionRecord submitted=r.submitted("accepted").observed("completed");
        equal(r.submission,"submission_pending");equal(submitted.observation,"completed");
        truth(submitted.evidence().contains("output not independently verified"));
        equal(submitted.observed("arbitrary text").observation,"outcome_unknown");
        c.messages.get(c.messages.size()-1).actionRecord=submitted;
        equal(c.fork().messages.get(c.messages.size()-1).actionRecord.requestId,submitted.requestId);
        AssistantConversation persistent=new AssistantConversation();
        AssistantProjectSelection.WorkRef pin=new AssistantProjectSelection.WorkRef("12345678-1234-1234-1234-123456789abc","Acquired native model","a".repeat(64),"b".repeat(64));
        persistent.selectNativeModel(pin);truth(persistent.recoverable());
        long firstModel=persistent.begin("First native objective");
        equal(persistent.messages.get(0).reviewedSources.work.get(0),pin);
        truth(persistent.pendingReviewedSources==null&&persistent.selectedNativeModel.equals(pin));
        truth(persistent.update(firstModel,"First result","completed"));
        persistent.selectSource("document-1","Original.txt");long secondModel=persistent.begin("Read this too");
        equal(persistent.messages.get(2).sourceId,"document-1");
        equal(persistent.messages.get(2).reviewedSources.work.get(0),pin);
        truth(persistent.update(secondModel,"Second result","completed"));
        equal(persistent.fork().selectedNativeModel,pin);
        persistent.selectNativeModel(null);long thirdModel=persistent.begin("Default model again");
        truth(persistent.messages.get(4).reviewedSources==null&&persistent.selectedNativeModel==null);
        truth(persistent.update(thirdModel,"Default result","completed"));
        AssistantConversation evidencePin=new AssistantConversation();
        evidencePin.selectReviewedSources(selection);evidencePin.pinReviewedSources();
        truth(evidencePin.pinnedReviewedSources!=null&&evidencePin.pinnedReviewedSources.refs.equals(selection.refs));
        long evidenceFirst=evidencePin.begin("First reviewed source objective");
        truth(evidencePin.pendingReviewedSources==null&&evidencePin.messages.get(0).reviewedSources.refs.equals(selection.refs));
        truth(evidencePin.update(evidenceFirst,"First", "completed"));
        long evidenceNext=evidencePin.begin("Follow-up with exact source refs");
        truth(evidencePin.messages.get(2).reviewedSources.refs.equals(selection.refs));truth(evidencePin.update(evidenceNext,"Next","completed"));
        evidencePin.selectSource("document-2","Separate source");
        long mixedEvidence=evidencePin.begin("Consider this too");
        truth(evidencePin.messages.get(4).reviewedSources.refs.equals(selection.refs)&&evidencePin.messages.get(4).sourceId.equals("document-2"));
        truth(evidencePin.update(mixedEvidence,"Mixed","completed"));
        equal(evidencePin.fork().pinnedReviewedSources.refs,selection.refs);
        evidencePin.selectReviewedSources(new AssistantProjectSelection(evidencePin.project,List.of(
            new AssistantProjectSelection.Ref(selection.refs.get(0).id(),"New revision","c".repeat(64),100))));
        int history=evidencePin.messages.size();
        try{evidencePin.begin("Conflicting pinned revision");throw new AssertionError("Conflicting source revision silently rebound");}
        catch(SecurityException expected){truth(evidencePin.messages.size()==history);}
        evidencePin.pinnedReviewedSources=null;evidencePin.pendingReviewedSources=null;
        // Host-generated reviewed Work and workflow candidates are not UUIDs.
        // They still need to reach ordinary Chat under their exact result digest.
        AssistantConversation learnedWork=new AssistantConversation();learnedWork.project="Engineering";
        var actualWork=new AssistantProjectSelection.WorkRef("reviewed-work:"+"a".repeat(64),"Actual reviewed Work","b".repeat(64));
        var learnedFlow=new AssistantProjectSelection.WorkRef("reviewed-workflow:"+"c".repeat(64),"Learned engineering workflow","d".repeat(64));
        var workSelection=new AssistantProjectSelection(learnedWork.project,List.of(),List.of(),List.of(actualWork,learnedFlow));
        learnedWork.selectReviewedSources(workSelection);learnedWork.pinReviewedSources();
        long nextObjective=learnedWork.begin("Use the assessed workflow on a new objective.");
        equal(learnedWork.messages.get(0).reviewedSources.work,List.of(actualWork,learnedFlow));
        truth(learnedWork.update(nextObjective,"Observed result", "completed"));
        equal(learnedWork.fork().pinnedReviewedSources.work,List.of(actualWork,learnedFlow));
        boolean badWork=false;try{
            new AssistantProjectSelection(learnedWork.project,List.of(),List.of(),List.of(new AssistantProjectSelection.WorkRef("../escape","Invalid","a".repeat(64))));
        }catch(IllegalArgumentException expected){badWork=true;}
        truth(badWork);
        boolean differentDigest=false;try{
            AssistantProjectSelection.combine(workSelection,new AssistantProjectSelection(learnedWork.project,List.of(),List.of(),
                List.of(new AssistantProjectSelection.WorkRef(learnedFlow.taskId(),learnedFlow.name(),"e".repeat(64)))));
        }catch(SecurityException expected){differentDigest=true;}
        truth(differentDigest);
        AssistantConversation cross=new AssistantConversation();cross.project="Engineering";
        AssistantProjectSelection.Ref browserCapture=new AssistantProjectSelection.Ref("cccccccc-cccc-cccc-cccc-cccccccccccc","Original browser capture","d".repeat(64),140);
        AssistantProjectSelection captureOnly=new AssistantProjectSelection(cross.project,List.of(),List.of(),List.of(),List.of(browserCapture));
        truth(captureOnly.summary().contains("reviewed browser capture")&&captureOnly.bytes()==140&&captureOnly.contains(browserCapture.id()));
        cross.selectReviewedSources(captureOnly);cross.pinReviewedSources();
        truth(cross.pinnedReviewedSources!=null&&cross.pinnedReviewedSources.captures.equals(List.of(browserCapture)));
        cross.selectNativeModel(pin);cross.begin("Continue the research question.");
        AssistantProjectSelection sourceSelection=cross.messages.get(0).reviewedSources;
        equal(sourceSelection.project,"Engineering");equal(sourceSelection.captures,List.of(browserCapture));truth(sourceSelection.work.stream().anyMatch(AssistantProjectSelection.WorkRef::modelSelected));
        boolean conflict=false;try{AssistantProjectSelection.combine(captureOnly,new AssistantProjectSelection(cross.project,List.of(),List.of(),List.of(),List.of(new AssistantProjectSelection.Ref(browserCapture.id(),browserCapture.name(),"e".repeat(64),140))));}catch(SecurityException expected){conflict=true;}
        truth(conflict);
        long detached=evidencePin.begin("No attached sources");truth(evidencePin.messages.get(history).reviewedSources==null);
        truth(evidencePin.update(detached,"Detached","completed"));
        System.out.println(checks+" assistant output and conversation behavior assertions passed; no model/device acceptance claimed");
    }
}
