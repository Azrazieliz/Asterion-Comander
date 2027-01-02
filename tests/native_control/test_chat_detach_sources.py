"""Run Chat's source chip and confirmation callbacks against the production conversation."""
import os
from pathlib import Path
import shutil
import subprocess

import pytest


def test_detach_preserves_draft_and_scope_and_rejects_stale_clicks(tmp_path):
    java = shutil.which("java")
    jar = os.environ.get("CONTROL_JSON_JAR") or os.environ.get("ASTERION_JSON_JAR")
    if not (java and jar):
        pytest.skip("JDK and CONTROL_JSON_JAR required")
    src = Path(__file__).resolve().parents[2] / "android/app/src/main/java/com/asterion/control"
    activity = (src / "AssistantActivity.java").read_text()
    create = activity[activity.index('        selectedDocument=control('):activity.index('        box.addView(selectedDocument);')]
    create = create.split('\n        selectedDocument.setSingleLine')[0]+'\n'
    methods = activity[activity.index('    private boolean managementCurrent('):activity.index('    private void rename()')]
    start = activity.index('        bindDraftSource(c);')
    # This fixture drives the production source-binding callback, not the
    # unrelated native runtime status label in the surrounding render method.
    render = activity[start:activity.index('\n', start)]
    if '    private void bindDraftSource(' in activity:
        methods += activity[activity.index('    private void bindDraftSource('):activity.index('    private void changeProject()')]
    source = tmp_path / "DetachHost.java"
    source.write_text(r"""
package com.asterion.control;
import java.util.*;

final class DetachHost {
    static class View {
        static final int GONE=8,VISIBLE=0;
        int visibility;
        String text,desc;
        java.util.function.Consumer<View> click;
        void setText(String s){text=s;}
        void setContentDescription(String s){desc=s;}
        void setVisibility(int value){visibility=value;}
        void setOnClickListener(java.util.function.Consumer<View> callback){click=callback;}
        Runnable capture(){var handler=click;return ()->handler.accept(this);}
    }
    static class TurnAction {
        final String label;final Runnable run;
        TurnAction(String label,Runnable run){this.label=label;this.run=run;}
    }
    static class SourceIntake { boolean active(){return false;} }
    final SourceIntake sourceIntake=new SourceIntake();
    void showUnifiedObjectiveContext(String scope){}
    void reviewSelectedResearch(AssistantConversation owner){}
    static class AlertDialog {
        static class Builder {
            DetachHost host;
            Builder(DetachHost owner){host=owner;}
            Builder setTitle(String value){return this;}
            Builder setMessage(String value){return this;}
            Builder setNegativeButton(String value,Runnable unused){return this;}
            Builder setItems(String[] labels,java.util.function.BiConsumer<Object,Integer> action){
                host.menu=new LinkedHashMap<>();
                for(int i=0;i<labels.length;i++){int index=i;host.menu.put(labels[i],()->action.accept(null,index));}
                return this;
            }
            Builder setNeutralButton(String label,java.util.function.BiConsumer<Object,Integer> action){
                host.pin=()->action.accept(null,1);return this;
            }
            Builder setPositiveButton(String label,java.util.function.BiConsumer<Object,Integer> action){
                host.confirm=()->action.accept(null,1);return this;
            }
            void show(){}
        }
    }
    final DetachHost session=this;
    AssistantConversation conversation=new AssistantConversation();
    boolean alive=true,busy,fail,editing;
    String status="",persistenceIssue="",notice="";
    int saves,changed;
    View selectedDocument;
    Runnable confirm,pin;
    Map<String,Runnable> menu=new LinkedHashMap<>();
    void choose(String prefix){
        Runnable action=menu.entrySet().stream().filter(e->e.getKey().startsWith(prefix)).map(Map.Entry::getValue).findFirst().orElseThrow();
        menu.clear();action.run();
    }
    void detach(Runnable tap,boolean browser){
        tap.run();choose(browser?"Detach browser captures":"Detach project context");
        check(confirm!=null,"Missing explicit detach confirmation");confirm.run();confirm=null;
    }
    boolean idle(){return !busy;}
    boolean canLeaveFileEdit(){return !editing;}
    void notice(String value){notice=value;}
    void save(DetachHost owner){saves++;persistenceIssue=fail?"Not saved.":"";}
    void changed(){changed++;render();}
    void clearReviewedContext(AssistantConversation owner){/* explicit host double; no native inference */}
    View control(String name,Runnable action){View v=new View();v.setOnClickListener(w->action.run());return v;}
    DetachHost(){
""" + create + r"""
    }
    void render(){
        var c=conversation;
""" + render + r"""
    }
""" + methods + r"""
    static void check(boolean ok,String detail){if(!ok)throw new AssertionError(detail);}
    static AssistantResearchSelection captures(){
        return new AssistantResearchSelection("notes",List.of(UUID.randomUUID().toString(),
            UUID.randomUUID().toString()),List.of("a".repeat(64),"b".repeat(64)));
    }
    void exercise(boolean research){
        var owner=conversation;
        var selection=research?captures():null;
        owner.project=research?BrowserResearchText.PROJECT:"Current project";
        String project=owner.project;
        if(research)owner.researchSelection=selection;
        else owner.selectSource("document-1","Local.txt");
        render();
        check(selectedDocument.visibility==View.VISIBLE,"No way to detach "+(research?"research captures":"document"));
        check(selectedDocument.desc.contains(research?"2":"Local.txt"),"Missing accessible source identity");
        Runnable tap=selectedDocument.capture();
        String draft="  Keep my draft 🙂.\n";
        owner.replaceDraft(draft);
        var review=owner.review();
        busy=true;tap.run();busy=false;
        check(saves==0&&confirm==null,"Busy source changed");
        alive=false;tap.run();alive=true;
        check(saves==0&&confirm==null,"Destroyed Activity detached a source");
        tap.run();check(confirm==null&&saves==0,"Context review itself must not detach sources");
        choose(research?"Detach browser captures":"Detach project context");
        check(confirm!=null&&saves==0,"Detachment should require confirmation");
        var prior=confirm;confirm=null;
        owner.replaceDraft("changed");prior.run();owner.replaceDraft(draft);
        check(saves==0&&owner.researchSelection==selection,"Stale confirmation removed reviewed captures");
        review=owner.review();
        fail=true;detach(tap,research);
        check(saves==1&&review.matches(owner)&&owner.researchSelection==selection&&
            (research||owner.pendingSourceId.equals("document-1")&&owner.pendingSourceName.equals("Local.txt"))&&
            owner.draft().equals(draft),"Save failure lost source, draft or edit identity");
        fail=false;detach(tap,research);
        check(saves==2&&owner.researchSelection==null&&owner.pendingSourceId.isEmpty()&&owner.pendingSourceName.isEmpty()&&
            owner.draft().equals(draft)&&owner.draftVersion()==review.draftVersion()&&owner.project.equals(project)&&
            owner.revision==review.revision()+1&&owner.messages.isEmpty()&&selectedDocument.visibility==View.GONE,
            "Detachment must only remove the source; never send, switch projects or edit the draft");
        owner.selectSource("document-2","Next.txt");
        tap.run();check(saves==2&&owner.pendingSourceId.equals("document-2")&&confirm==null,"Old click detached a newer source");
        render();var old=selectedDocument.capture();
        conversation=new AssistantConversation();conversation.selectSource("document-2","Next.txt");
        old.run();check(saves==2&&conversation.pendingSourceId.equals("document-2"),"Old click crossed conversations");
    }
    public static void main(String[] args){
        new DetachHost().exercise(true);new DetachHost().exercise(false);
        DetachHost h=new DetachHost();var owner=h.conversation;
        var pin=new AssistantProjectSelection.WorkRef(UUID.randomUUID().toString(),"Reviewed acquired model","a".repeat(64),"b".repeat(64));
        owner.selectNativeModel(pin);var previousContext=new org.json.JSONObject();owner.savedReviewedContinuation=previousContext;h.render();
        check(h.selectedDocument.visibility==View.VISIBLE&&h.selectedDocument.desc.toLowerCase(java.util.Locale.ROOT).contains("reviewed"),"Persistent model choice is not visible or detachable");
        var tap=h.selectedDocument.capture();h.fail=true;h.detach(tap,false);
        check(owner.selectedNativeModel.equals(pin)&&owner.savedReviewedContinuation==previousContext,"Failed save lost persistent model pin or its saved continuation");
        h.fail=false;h.detach(tap,false);
        check(owner.selectedNativeModel==null&&owner.savedReviewedContinuation==null&&h.selectedDocument.visibility==View.GONE,"Detach did not clear reviewed model identity and history continuation");
        DetachHost sources=new DetachHost();var pinnedOwner=sources.conversation;
        var selection=new AssistantProjectSelection(pinnedOwner.project,List.of(
            new AssistantProjectSelection.Ref(UUID.randomUUID().toString(),"Project original","a".repeat(64),22)));
        pinnedOwner.selectReviewedSources(selection);sources.render();
        sources.selectedDocument.capture().run();check(sources.menu.keySet().stream().anyMatch(x->x.startsWith("Keep reviewed sources"))&&sources.menu.keySet().stream().anyMatch(x->x.startsWith("Detach project context")),"Missing explicit pin or detach option");
        sources.fail=true;sources.choose("Keep reviewed sources");sources.confirm.run();sources.confirm=null;
        check(pinnedOwner.pinnedReviewedSources==null,"Failed history save installed a persistent source pin");
        sources.fail=false;sources.selectedDocument.capture().run();sources.choose("Keep reviewed sources");sources.confirm.run();sources.confirm=null;
        check(pinnedOwner.pinnedReviewedSources!=null&&pinnedOwner.pinnedReviewedSources.refs.equals(selection.refs),"Exact reviewed source pin not saved");
        pinnedOwner.pendingReviewedSources=null;sources.render();
        check(sources.selectedDocument.desc.contains("Pinned:"),"Pinned reviewed source identity not visible");
        sources.detach(sources.selectedDocument.capture(),false);
        check(pinnedOwner.pinnedReviewedSources==null&&sources.selectedDocument.visibility==View.GONE,"Detach did not remove persistent reviewed evidence pin");
        // Native research records carry only the original wording digest.
        // Capture return must prepare the actual earlier owner question,
        // never the subsequent short clarification.
        try{
            AssistantConversation research=new AssistantConversation();
            String original="Quels objets observe Control ?";
            String digest=java.util.HexFormat.of().formatHex(java.security.MessageDigest.getInstance("SHA-256").digest(original.getBytes(java.nio.charset.StandardCharsets.UTF_8)));
            research.messages.add(new AssistantConversation.Message("original","user",original,"completed"));
            research.messages.add(new AssistantConversation.Message("clarifier","assistant","Which relationship?","unresolved"));
            research.messages.add(new AssistantConversation.Message("selection","user","Option 1","completed"));
            research.messages.add(new AssistantConversation.Message("proposal","assistant","Review search","unresolved"));
            check(original.equals(research.researchOriginalQuestion("proposal",digest)),"Capture preparation replaced the original objective with an option label");
            check("Option 1".equals(research.researchOriginalQuestion("proposal","")),"Legacy adjacent direct question was not preserved");
            check(research.researchOriginalQuestion("different",digest)==null,"Stale reply could resume a different research target");
            var proposal=research.messages.get(3);proposal.reviewedEvidence=true;proposal.reviewedResearchQuery="Control observed objects";proposal.reviewedResearchQuestionSha256=digest;
            check(!research.prepareResearchDraft("different",digest)&&research.draft().isEmpty(),"Stale proposal installed a replay draft");
            check(research.prepareResearchDraft("proposal",digest)&&research.preparedResearchMessage()==proposal&&original.equals(research.draft()),"Exact research reply and original objective were not bound to the prepared draft");
            proposal.reviewedResearchQuery="";
            check(research.preparedResearchMessage()==null&&!research.preparedResearchReply.isEmpty(),"Revoked source anchor became an ordinary draft");
            proposal.reviewedResearchQuery="Control observed objects";
            research.replaceDraft("A different question");
            check(research.preparedResearchReply.isEmpty()&&research.preparedResearchMessage()==null,"Deliberately edited draft retained old research authority");
            research.replaceDraft("");
            check(research.prepareResearchDraft("proposal",digest),"Unable to prepare exact objective again");
            research.messages.remove(0);
            check(research.preparedResearchMessage()==null&&!research.preparedResearchReply.isEmpty(),"Deleted original objective lost its fail-closed replay anchor");
            check(research.researchOriginalQuestion("proposal",digest)==null,"Deleted original question was silently replaced");
            AssistantConversation direct=new AssistantConversation();
            String question="What changed in the documentation?";
            direct.messages.add(new AssistantConversation.Message("direct-user","user",question,"completed"));
            var directReply=new AssistantConversation.Message("direct-reply","assistant","Search proposed.\n```asterion_research\nquery|documentation changes\n```","unresolved");
            direct.messages.add(directReply);
            check(directResearchReply(direct,directReply)&&direct.prepareResearchDraft(directReply.id,"")&&direct.preparedResearchMessage()==directReply&&question.equals(direct.draft()),"Direct research proposal could not prepare the original owner question");
            directReply.reviewedEvidence=true;
            check(!directResearchReply(direct,directReply)&&direct.preparedResearchMessage()==null,"Revoked reviewed source prose acquired a direct research fallback");
            directReply.reviewedEvidence=false;direct.messages.get(0).sourceId="a source";
            check(!directResearchReply(direct,directReply),"Document source output acquired direct research fallback");
            String originalGoal="transient:"+"a".repeat(64),baseId=UUID.randomUUID().toString(),
                candidateId="draft-index:"+"b".repeat(64),assemblyId="draft-assembly:"+"c".repeat(64);
            org.json.JSONObject assessed=new org.json.JSONObject().put("schema","asterion.control.reviewed-draft-progress/1")
                .put("reviewable",true).put("publicationAuthorized",false).put("originalGoalRoot",originalGoal).put("assemblyTaskId",assemblyId)
                .put("base",new org.json.JSONObject().put("taskId",baseId).put("name","Original").put("snapshotDigest","d".repeat(64)))
                .put("candidate",new org.json.JSONObject().put("taskId",candidateId).put("name","Isolated candidate").put("snapshotDigest","e".repeat(64)))
                .put("assembly",new org.json.JSONObject().put("taskId",assemblyId).put("name","Assessed changes").put("resultDigest","f".repeat(64)));
            AssistantProjectSelection exact=AssistantProjectSelection.isolatedDraft(research.project,originalGoal,assessed);
            check(exact.repositories.size()==2&&exact.repositories.get(0).taskId().equals(baseId)&&exact.repositories.get(1).taskId().equals(candidateId)&&
                exact.work.get(0).taskId().equals(assemblyId),"Candidate selection replaced original or lost its assessed revision receipt");
            boolean refused=false;
            try{AssistantProjectSelection.isolatedDraft(research.project,"different",assessed);}catch(SecurityException expected){refused=true;}
            check(refused,"Stale engineering objective accepted another candidate");
            assessed.put("publicationAuthorized",true);refused=false;
            try{AssistantProjectSelection.isolatedDraft(research.project,originalGoal,assessed);}catch(SecurityException expected){refused=true;}
            check(refused,"Candidate source review incorrectly admitted a publication action");
        }catch(Exception invalid){throw new AssertionError(invalid);}
    }
}
""", encoding="utf-8")
    session=(src / "AssistantSession.java").read_text()
    direct=session[session.index("    static boolean directResearchReply("):session.index("    boolean attachBrowserCaptures(")]
    source.write_text(source.read_text().replace("final class DetachHost {", "final class DetachHost {\n"+direct),encoding="utf-8")
    classes = [src / f"{name}.java" for name in ("AssistantConversation", "AssistantActionRecord",
                "AssistantInterfaceState", "AssistantProjectSelection", "ControlTaskIdentity", "AssistantResearchSelection", "BrowserResearchText", "InferenceGate", "AssistantResearchPlan", "AssistantStructured")]
    subprocess.run([java, "-m", "jdk.compiler/com.sun.tools.javac.Main", "-encoding", "UTF-8", "-cp", jar,
                    "-d", tmp_path, source, *classes], check=True, timeout=30)
    subprocess.run([java, "-cp", os.pathsep.join((str(tmp_path), jar)), "com.asterion.control.DetachHost"],
                   check=True, timeout=15)
