"""One context review keeps category selections, exact prior refs and model scope."""
from pathlib import Path
import shutil,subprocess
import pytest
JAVA=Path(__file__).resolve().parents[2]/"android/app/src/main/java/com/asterion/control"

def test_single_chat_context_review(tmp_path):
    javac,java=shutil.which("javac"),shutil.which("java")
    if not javac or not java:pytest.skip("JDK required")
    js=tmp_path/"org/json";js.mkdir(parents=True)
    (js/"JSONObject.java").write_text('''package org.json;
public class JSONObject extends java.util.HashMap<String,Object>{
 public Object opt(String k){return get(k);}
 public String getString(String k){return (String)get(k);}
 public JSONObject getJSONObject(String k){return (JSONObject)get(k);}
}''')
    h=tmp_path/"ContextReviewHost.java";h.write_text('''package com.asterion.control;
import java.util.*;
class ContextReviewHost{
 static void check(boolean b){if(!b)throw new AssertionError();}
 static AssistantContextReview.Choice c(AssistantContextReview.Kind k,Object ref,boolean selected,boolean live){return new AssistantContextReview.Choice(k,k.name(),ref,selected,live);}
 public static void main(String[] args){
   String p="Owner project",a="a".repeat(64),b="b".repeat(64);
   var doc=new AssistantProjectSelection.Ref("11111111-1111-1111-1111-111111111111","doc",a,3);
   var gone=new AssistantProjectSelection.Ref("22222222-2222-2222-2222-222222222222","prior",b,7);
   var cap=new AssistantProjectSelection.Ref("33333333-3333-3333-3333-333333333333","browser",b,8);
   var repo=new AssistantProjectSelection.RepositoryRef("repo","index",a);
   var work=new AssistantProjectSelection.WorkRef("work","result",b);
   var model=new AssistantProjectSelection.WorkRef("model","candidate",a,b);
   var oldModel=new AssistantProjectSelection.WorkRef("older-model","prior candidate",b,a);
   var view=new AssistantContextReview(List.of(c(AssistantContextReview.Kind.DOCUMENT,doc,true,true),c(AssistantContextReview.Kind.DOCUMENT,gone,true,false),c(AssistantContextReview.Kind.REPOSITORY,repo,false,true),c(AssistantContextReview.Kind.WORK,work,true,true),c(AssistantContextReview.Kind.CAPTURE,cap,true,false),c(AssistantContextReview.Kind.DEFAULT_MODEL,null,false,true),c(AssistantContextReview.Kind.MODEL,model,false,true),c(AssistantContextReview.Kind.MODEL,oldModel,true,false),c(AssistantContextReview.Kind.NOTE,null,false,false)));
   check(view.visible(AssistantContextReview.Kind.DOCUMENT).equals(List.of(0,1))&&view.visible(AssistantContextReview.Kind.MODEL).equals(List.of(5,6,7)));
   check(view.selection(p).context().refs.equals(List.of(doc,gone))&&view.selection(p).context().captures.equals(List.of(cap))&&view.selection(p).model().equals(oldModel));
   view.toggle(2);view.visible(AssistantContextReview.Kind.REPOSITORY);view.visible(AssistantContextReview.Kind.MODEL);view.toggle(6);
   var attached=view.selection(p);check(attached.context().refs.equals(List.of(doc,gone))&&attached.context().repositories.equals(List.of(repo))&&attached.context().work.containsAll(List.of(work,model))&&attached.model().equals(model)&&!view.checked(7));
   view.toggle(1);check(!view.checked(1));view.toggle(1);check(!view.checked(1));view.toggle(4);view.toggle(4);check(!view.checked(4));
   view.toggle(7);check(view.selection(p).model().equals(model));view.toggle(5);check(view.selection(p).model()==null);
   check(view.selection(p).context().refs.equals(List.of(doc))&&view.selection(p).context().work.equals(List.of(work))&&view.selection(p).context().captures.isEmpty());
   var old=new AssistantProjectSelection(p,List.of(gone,doc),List.of(repo),List.of(work));
   var same=new AssistantProjectSelection(p,List.of(doc,gone),List.of(repo),List.of(work));check(AssistantContextReview.sameContext(old,same));check(!AssistantContextReview.sameContext(old,view.selection(p).context()));
   System.out.println("Category switching preserves exact prior refs and choices; unavailable refs can only be detached; model is exclusive; unchanged context remains equal");
 }
}''')
    subprocess.run([javac,"-d",str(tmp_path),str(h),str(JAVA/"AssistantContextReview.java"),str(JAVA/"AssistantProjectSelection.java"),str(JAVA/"ControlTaskIdentity.java"),*map(str,js.glob("*.java"))],check=True)
    subprocess.run([java,"-cp",str(tmp_path),"com.asterion.control.ContextReviewHost"],check=True)
    activity=(JAVA/"AssistantActivity.java").read_text();menu=activity[activity.index('    private void showProjectAttachmentChoices('):activity.index('    private void attachTextOrProject(')]
    assert '"Review and choose context","Manage imported sources"' in menu
    for obsolete in ('showReviewedProjectSelection(', 'showReviewedRepositorySelection(', 'showReviewedWorkSelection(', 'showReviewedModelSelection('):assert obsolete not in activity
    flow=activity[activity.index('    private void showUnifiedObjectiveContext('):activity.index('    private void showProjectSources(')]
    assert 'AssistantProjectSelection.combine(pinned,selected)' in flow and 'owner.savedReviewedContinuation=oldContext' in flow
    assert 'owner.selectedNativeModel=beforeModel' in flow and 'originalIndividualAvailable' in flow
    assert 'sameOrdinaryContext&&java.util.Objects.equals(beforeModel,model)' in flow and 'session.clearReviewedAction(owner)' in flow
    assert 'contextRead(()->ControlAssistantMemory.projectSources(this,scope))' in flow and 'contextRead(()->runtime.reviewedWorkChoices(scope,owner.id))' in flow
