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
        static int opens;
        static ControlCognitionRuntime get(Context app){opens++;return new ControlCognitionRuntime();}
        void recoverPendingDeletions(){}
        JSONObject converse(JSONObject args,BooleanSupplier cancel){throw new AssertionError("Unexpected inference");}
        JSONObject converseTransient(JSONObject args,JSONObject history,BooleanSupplier cancel,List<AssistantActionRecord> receipts){throw new AssertionError();}
        JSONObject executeCancellable(JSONObject args,BooleanSupplier cancel){throw new AssertionError();}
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
    public static void main(String[] args){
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
               "AssistantInterfaceState", "AssistantResearchSelection", "BrowserResearchText", "InferenceGate", "ControlImageMeasurements")]
    subprocess.run([java, "-m", "jdk.compiler/com.sun.tools.javac.Main", "-encoding", "UTF-8", "-cp", jar,
                    "-d", tmp_path, uri, host, *classes], check=True, timeout=30)
    subprocess.run([java, "-cp", os.pathsep.join((str(tmp_path), jar)), "com.asterion.control.DraftSend"],
                   check=True, timeout=15)
