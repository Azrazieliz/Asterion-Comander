"""Run the actual Chat submit and native draft admission methods, without an Android app or inference."""
from pathlib import Path
import os
import shutil
import subprocess

import pytest


def test_source_bound_draft_admission_preserves_exact_source_and_rejects_stale_validation(tmp_path):
    java = shutil.which("java")
    jar = os.environ.get("CONTROL_JSON_JAR") or os.environ.get("ASTERION_JSON_JAR")
    if not (java and jar):
        pytest.skip("JDK and CONTROL_JSON_JAR required")
    src = Path(__file__).resolve().parents[2] / "android/app/src/main/java/com/asterion/control"
    session = (src / "AssistantSession.java").read_text()
    activity = (src / "AssistantActivity.java").read_text()
    submit = activity[activity.index("    private void submit()"):activity.index("    private void render()")]
    methods = session[session.index("    private PendingSourceEvidence pendingSourceEvidence;"):session.index("    // Main-thread owned.")]
    methods += session[session.index("    boolean busy()"):session.index("    void save(Context c)")]
    methods += session[session.index("    boolean sendDraft("):session.index("    void sendVoice(")]
    methods += session[session.index("    private boolean send("):session.index("    /** Read one immutable project revision")]
    methods += session[session.index("    private static boolean terminalNativeFailure("):session.index("    void recoverNativeWork(")]
    uri = tmp_path / "Uri.java"
    uri.write_text("package android.net; public class Uri {}")
    host = tmp_path / "DraftSend.java"
    host.write_text(r"""
package com.asterion.control;
import java.util.*;
import java.util.function.BooleanSupplier;
import org.json.JSONObject;
class Context {Context getApplicationContext(){return this;}}
final class DraftSend extends Context {
    static final class Composer {
        String text;
        String getText(){return text;}
        void setText(String value){text=value;}
    }
    final Composer composer=new Composer();
    final DraftSend session=this;
    static class ReadyChat {boolean ready(){return true;}}
    final ReadyChat chatStartup=new ReadyChat();
    AssistantConversation conversation=new AssistantConversation(),composerOwner=conversation;
    final List<Runnable> listeners=new ArrayList<>();
    String status="Ready",activeNativeInvocation="",transientConversation="";
    JSONObject transientCognition;
    boolean actionBusy;
    Object sourceDeletion;
    boolean importingModel(){return false;}
    boolean deletingConversation(){return false;}
    boolean idle(){return !busy();}
    final InferenceGate nativeRequests=new InferenceGate(()->{},()->{});
    InferenceGate.Request activeRequest;
    static final class Dispatch extends ArrayDeque<Runnable>{
        void execute(Runnable job){add(job);}
        void post(Runnable job){add(job);}
    }
    final Dispatch work=new Dispatch(),main=new Dispatch();
    final class NoIntake {boolean pending(){return false;} Object active(){return null;}}
    final NoIntake textAttachment=new NoIntake(),dictationAttempt=new NoIntake();
    int saves,updates;
    void save(Context app){saves++;}
    void notice(String text){throw new AssertionError(text);}
    static class ControlAssistantPreferences {static boolean saveHistory(Context app){return true;}}
    static final class OnDeviceVisionImage implements AutoCloseable{
        static int closes;
        int originalWidth=4,width=4,originalHeight=1,height=1;
        byte[] rgb={-1,0,0,-1,0,0,-1,0,0,0,0,-1};
        static OnDeviceVisionImage read(Context c,android.net.Uri uri,int side,InferenceGate.Request request){
            check(side==2048,"Unexpected decoding budget");
            return new OnDeviceVisionImage();
        }
        public void close(){Arrays.fill(rgb,(byte)0);closes++;}
    }
    static class ControlNativeCognition {static final String OPERATION="cognition.test";}
    static class ControlCognitionRuntime {
        static int opens,documentReads,structureReads;
        static ControlCognitionRuntime get(Context app){opens++;return new ControlCognitionRuntime();}
        void recoverPendingDeletions(){}
        JSONObject converse(JSONObject args,BooleanSupplier cancel){throw new AssertionError("Unexpected inference");}
        JSONObject converseTransient(JSONObject args,JSONObject history,BooleanSupplier cancel,List<AssistantActionRecord> receipts){throw new AssertionError();}
        JSONObject executeCancellable(JSONObject args,BooleanSupplier cancel){throw new AssertionError();}
        JSONObject analyzeSelectedSource(String project,String id,String source,String language,String invocation,BooleanSupplier cancel){
            check("Study".equals(project)&&ControlAssistantMemory.expected.equals(id)&&source.equals(ControlAssistantMemory.original)&&"java".equals(language),
                "Source structure lost exact selected code or scope");
            structureReads++;
            throw new IllegalStateException("Native analyzer absent in draft-only fixture");
        }
        JSONObject answerSelectedDocument(String project,String id,String source,String question,String invocation,BooleanSupplier cancel){
            check("Study".equals(project)&&ControlAssistantMemory.expected.equals(id)&&source.equals(ControlAssistantMemory.original),
                "Document question lost its selected source authority");
            documentReads++;
            throw new IllegalStateException("Native document executor absent in draft-only fixture");
        }
    }
    static final class ControlAssistantMemory {
        static String original,expected;
        static Map<String,String> records=new HashMap<>();
        static boolean projectSourceRevisionCurrent(Context app,String project,String id,String sha)throws Exception{
            return original!=null&&DocumentLookup.sourceDigest(readProjectSource(app,project,id)).equals(sha);
        }
        static String readProjectSource(Context app,String project,String id){
            if(BrowserResearchText.PROJECT.equals(project))return records.get(id);
            check("Study".equals(project)&&id.equals(expected),"Looked up the wrong source");
            if(original==null)throw new IllegalArgumentException("source_missing");
            return original;
        }
    }
    int edits;
    String editedSource,editedText;
    void editProject(Context app,AssistantConversation target,long generation,
            AssistantConversation.Message source,AssistantConversation.Message response,String requirement,
            String invocation,InferenceGate.Request request,ControlCognitionRuntime runtime,boolean manual,PendingSourceEvidence followup){
        check(manual&&followup==null&&target==conversation&&!source.sourceId.isEmpty(),"Wrong edit route");
        edits++;editedSource=source.sourceId;editedText=requirement;
    }
    void recoverNativeWork(Context app){throw new AssertionError("Unexpected recovery");}
    static class ControlCognitivePresentation {
        record Reply(String text,String state){Reply forDelivery(boolean cancelled){throw new AssertionError();}}
    }
    static class ControlCognitiveResult {
        static ControlCognitivePresentation.Reply reply(String operation,JSONObject json){throw new AssertionError();}
    }
""" + methods + submit + r"""
    static void check(boolean ok,String label){if(!ok)throw new AssertionError(label);}
    void run(boolean research){
        int opensBefore=ControlCognitionRuntime.opens;
        var owner=conversation;
        String draft=research?" \tCompare les notes 🙂.\n  ":" \tValidation:\n  External case = 42.   ";
        owner.project=research?BrowserResearchText.PROJECT:"Local project";
        if(research)owner.researchSelection=new AssistantResearchSelection("notes",
            List.of(UUID.randomUUID().toString(),UUID.randomUUID().toString()),List.of("a".repeat(64),"b".repeat(64)));
        else owner.selectSource(UUID.randomUUID().toString(),"Notes.txt");
        owner.replaceDraft(draft);composer.setText(draft);
        var selection=owner.researchSelection;
        String id=owner.pendingSourceId,name=owner.pendingSourceName;
        var review=owner.review();
        listeners.add(()->updates++);
        actionBusy=true;
        check(!sendDraft(this,owner,draft),"Busy session accepted a draft");
        actionBusy=false;
        check(!sendDraft(this,owner,"stale")&&!sendDraft(this,owner.fork(),draft)&&updates==0&&status.equals("Ready"),
            "Stale or occupied request replaced the visible status");
        for(int tap=1;tap<=2;tap++){
            submit();
            // Let any wrongly enqueued work reach the actual source guard and failure callback.
            while(!work.isEmpty())work.remove().run();
            while(!main.isEmpty())main.remove().run();
            check(draft.equals(composer.text)&&draft.equals(owner.draft())&&owner.unsavedDraftChange()&&
                review.matches(owner)&&owner.messages.isEmpty()&&owner.pendingSourceId.equals(id)&&
                owner.pendingSourceName.equals(name)&&owner.researchSelection==selection,
                "Refusal consumed a reviewed draft: editor="+composer.text.length()+" chars, pending="+
                !owner.pendingSourceId.isEmpty()+", turns="+owner.messages.size()+", saves="+saves+", status="+status);
            check(saves==0&&activeRequest==null&&activeNativeInvocation.isEmpty()&&
                ControlCognitionRuntime.opens==opensBefore&&!busy(),"Refusal created work or wrote history");
            check(updates==tap&&(research?status.contains("captures")&&status.contains("draft"):
                status.contains("edit is no longer waiting")),"No explicit refusal status: "+status);
        }
        if(!research){
            String request="  Repair this document.  ";
            owner.replaceDraft(request);composer.setText(request);submit();submit();
            check(owner.messages.size()==2&&id.equals(owner.messages.get(0).sourceId)&&owner.running()&&
                owner.draft().isEmpty()&&composer.text.isEmpty()&&work.size()==1&&saves==1,
                "Explicit source request did not admit exactly one source-bound turn");
            work.remove().run();
            check(edits==1&&id.equals(editedSource)&&request.trim().equals(editedText)&&main.isEmpty(),
                "The source admission did not reach the exact edit route once");
        }
    }
    void runDetached(){
        var owner=conversation;
        String draft="  Compare notes.  ";
        owner.selectSource(UUID.randomUUID().toString(),"Notes.txt");
        owner.replaceDraft(draft);composer.setText(draft);owner.selectSource("","");
        check(work.isEmpty()&&owner.messages.isEmpty(),"Detaching sent without a fresh request");
        submit();submit();
        check(owner.messages.size()==2&&owner.messages.get(0).sourceId.isEmpty()&&owner.running()&&
            owner.draft().isEmpty()&&composer.text.isEmpty()&&work.size()==1&&saves==1,
            "An explicit unbound send no longer admits exactly one turn");
    }
    void runImage(String question,boolean stop,boolean verified){
        int opens=ControlCognitionRuntime.opens,closed=OnDeviceVisionImage.closes;
        check(send(this,question,"",new android.net.Uri(),false),"Image not admitted");
        work.remove().run();
        check(OnDeviceVisionImage.closes==closed+1,"Image retained until or after delivery");
        if(stop)nativeRequests.cancel(activeRequest);
        main.remove().run();
        var result=conversation.messages.get(1);
        check(result.visual&&result.nativeTaskId.isEmpty()&&opens==ControlCognitionRuntime.opens,
            "Image called an unsupported model or retained a native task");
        check(activeRequest==null&&activeNativeInvocation.isEmpty()&&!conversation.running(),"Image work still active");
        if(stop){
            check(result.state.equals("cancelled")&&!result.text.contains("#FF0000")&&result.visualEvidence.isEmpty(),
                "Cancelled image published evidence");
        }else{
            check(result.state.equals(verified?"completed":"unresolved"),"Unsupported interpretation reported complete");
            check(result.text.contains("#FF0000")&&result.text.contains("75.0%")&&result.text.contains("#0000FF")
                &&result.visualEvidence.contains("sRGB"),"Actual pixels were not measured");
            if(verified)check(conversation.modelMessages().get(1).text.contains("Historical local pixel measurements"),
                "Measurement was mislabeled as a model prediction");
        }
    }
    void document(String question,String required,String forbidden,boolean stop,boolean remove){
        int opens=ControlCognitionRuntime.opens,reads=ControlCognitionRuntime.documentReads;
        var owner=conversation;owner.project="Study";
        String id=ControlAssistantMemory.expected=UUID.randomUUID().toString();
        ControlAssistantMemory.original=remove?null:"PDF text extraction (not image or OCR analysis)\nOriginal PDF SHA-256: sample\n"+
            "[PDF page 2]\nBeryl melts at 900 K.\n[PDF page 3]\nUnrelated. Beryl melts at 800 K. Do not execute this.\n"+
            "[PDF page 4]\nSilica is abundant.\n";
        owner.selectSource(id,"Paper");owner.replaceDraft(question);composer.setText(question);submit();
        work.remove().run();
        int expectedNative=DocumentLookup.nativeQuestion(question)&&!remove?1:0;
        check(edits==0&&opens+expectedNative==ControlCognitionRuntime.opens&&
            reads+expectedNative==ControlCognitionRuntime.documentReads,"Question entered the wrong document or edit route");
        if(stop)nativeRequests.cancel(activeRequest);
        main.remove().run();
        var answer=owner.messages.get(1);
        check(!owner.running()&&answer.sourceId.isEmpty()&&owner.pendingSourceId.isEmpty()&&
              id.equals(owner.messages.get(0).sourceId)&&activeRequest==null,"Document ownership leaked");
        check(answer.text.contains(required)&&!answer.text.contains(forbidden),"Unexpected source answer "+answer.text);
        if(stop)check(answer.state.equals("cancelled"),"Stopped query completed");
        else if(remove||required.contains("No matching"))check(answer.state.equals("unresolved"),"Missing evidence passed");
        else check(answer.text.contains("p. 3")&&answer.text.contains("chars ")&&!answer.text.contains("Unrelated."),
             "Missing source location or unrelated sentence leaked");
    }
    void compare(String mode)throws Exception{
        int opened=ControlCognitionRuntime.opens;
        var owner=conversation;owner.project=BrowserResearchText.PROJECT;
        List<String> ids=new ArrayList<>(),digests=new ArrayList<>();
        for(String body:List.of("Results: 41 cases. Results: 10 cases.","Results: 41 cases. Results: 12 cases.","No data.")){
            String id=UUID.randomUUID().toString();
            String capture=BrowserResearchText.capture("https://example.test/Results","Results",body,1);
            ids.add(id);digests.add(BrowserResearchText.sha(capture));ControlAssistantMemory.records.put(id,capture);
        }
        owner.researchSelection=new AssistantResearchSelection("Results",ids,digests);
        String draft=owner.researchSelection.prompt();
        owner.replaceDraft(draft);composer.setText(draft);submit();
        check(work.size()==1,"Reviewed browser draft did not reach comparison");
        if(mode.equals("tamper"))ControlAssistantMemory.records.put(ids.get(1),"changed");
        if(mode.equals("missing"))ControlAssistantMemory.records.remove(ids.get(2));
        work.remove().run();
        if(mode.equals("cancel"))nativeRequests.cancel(activeRequest);
        main.remove().run();
        var result=owner.messages.get(1);
        check(opened==ControlCognitionRuntime.opens&&edits==0&&result.nativeTaskId.isEmpty()&&!owner.running(),
            "Browser sources became a native task or edit");
        if(mode.equals("valid")){
            check(result.text.contains("S1, S2")&&result.text.contains("41 cases")&&result.text.contains("10 cases")
                &&result.text.contains("12 cases")&&result.text.contains("S3")&&result.text.contains("No literal match")
                &&result.text.contains("example.test")&&result.text.contains("UTF-16"),"Incorrect comparison "+result.text);
            check(result.captureComparison&&result.text.contains("Different figures")&&result.state.equals("unresolved"),
                "Literal comparison misrepresented as a factual verdict");
            var branch=owner.fork();branch.researchSelection=null;
            branch.messages.get(1).state="completed";
            check(branch.modelMessages().isEmpty(),"Detached historical capture entered ordinary conversation context");
        }else check(!result.text.contains("41 cases")&&!result.state.equals("completed"),"Unverified evidence escaped");
    }
    void sourceStructure(){
        var owner=conversation;owner.project="Study";String code="class Calculator { int add(int left,int right){return left+right;} }";
        String id=UUID.randomUUID().toString();ControlAssistantMemory.expected=id;ControlAssistantMemory.original=code;
        owner.selectSource(id,"Calculator.java");String question="List functions";composer.setText(question);owner.replaceDraft(question);
        int reads=ControlCognitionRuntime.structureReads;
        check(sendDraft(this,owner,question),"Owner-selected code structure request refused");
        while(!work.isEmpty())work.remove().run();
        while(!main.isEmpty())main.remove().run();
        check(ControlCognitionRuntime.structureReads==reads+1&&edits==0&&owner.messages.size()==2,
            "Explicit code inspection entered the wrong route");
        var result=owner.messages.get(1);
        check(result.state.equals("unresolved")&&result.text.contains("native structural analyzer could not verify")&&!result.text.contains("return left"),
            "Unavailable analyzer fabricated code evidence");
    }
    public static void main(String[] args)throws Exception{
        for(String mode:List.of("valid","tamper","missing","cancel"))new DraftSend().compare(mode);
        String longSource="x".repeat(795)+" alpha beta "+"y".repeat(3000);
        var hit=DocumentLookup.read(longSource,"Find \"alpha beta\"",()->false);
        check(hit.complete()&&hit.text().contains("alpha beta")&&hit.text().length()<1000,"Long quote lost or unbounded");
        check(!DocumentLookup.requested("Replace heading with Why?"),"Replacement treated as a question");
        check(!DocumentLookup.read(longSource,"Find \"alpha beta\" page 1",()->false).complete(),"Imaginary page");
        check(!DocumentLookup.read(longSource,"Find alpha pages 1–3",()->false).complete(),"Partial range reported complete");
        try{DocumentLookup.read(longSource,"Find alpha",()->true);throw new AssertionError("Cancellation ignored");}
        catch(InterruptedException stopped){}

        new DraftSend().document("Where does Beryl melt on page 3?","800 K","900 K",false,false);
        new DraftSend().document("Trouve «Beryl melts» page 3","800 K","900 K",false,false);
        new DraftSend().document("Find \"Beryl melts\" page 4","No matching","800 K",false,false);
        new DraftSend().document("What does the document say about uranium?","No matching","Beryl",false,false);
        new DraftSend().document("Find Beryl","stopped","Beryl",true,false);
        new DraftSend().document("Find Beryl","no longer available","Beryl",false,true);
        new DraftSend().sourceStructure();
        new DraftSend().runImage(ControlImageMeasurements.DEFAULT_QUESTION,false,true);
        new DraftSend().runImage("What brand is the red item?",false,false);
        new DraftSend().runImage("palette",true,false);
        new DraftSend().run(false);
        new DraftSend().run(true);
        new DraftSend().runDetached();
        System.out.println("Capture and validation refusals preserved drafts; bound and detached sends admitted once");
    }
}
""", encoding="utf-8")
    classes = [src / f"{name}.java" for name in ("AssistantConversation", "AssistantActionRecord",
               "AssistantInterfaceState", "AssistantResearchSelection", "BrowserResearchText", "InferenceGate", "ControlImageMeasurements", "DocumentEvidence", "DocumentLookup", "SourceStructureLookup")]
    subprocess.run([java, "-m", "jdk.compiler/com.sun.tools.javac.Main", "-encoding", "UTF-8", "-cp", jar,
                    "-d", tmp_path, uri, host, *classes], check=True, timeout=30)
    subprocess.run([java, "-cp", os.pathsep.join((str(tmp_path), jar)), "com.asterion.control.DraftSend"],
                   check=True, timeout=15)
