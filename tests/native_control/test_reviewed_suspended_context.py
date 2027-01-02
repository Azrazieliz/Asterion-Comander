"""Actual previous reviewed anchor and suspended-context boundary, inert data fixture."""
from pathlib import Path
import shutil, subprocess
import pytest


def test_previous_reviewed_context_survives_suspended_turn(tmp_path):
    root=Path(__file__).resolve().parents[2]
    java=root/'android/app/src/main/java/com/asterion/control'
    conversation=(java/'AssistantConversation.java').read_text(encoding='utf-8')
    runtime=(java/'ControlCognitionRuntime.java').read_text(encoding='utf-8')
    session=(java/'AssistantSession.java').read_text(encoding='utf-8')
    javac,jvm=shutil.which('javac'),shutil.which('java')
    if not javac or not jvm:pytest.skip('JDK unavailable')
    def region(s,a,b):return s[s.index(a):s.index(b,s.index(a))]
    anchor=region(conversation,'    JSONObject reviewedContinuation(){','    void selectNativeModel(')
    retire=region(runtime,'    static JSONObject retireSuspendedReviewedContext(','    JSONObject converseReviewedEvidence(')
    review=region(runtime,'        // The volatile native runner returns its input context on suspension,','    private JSONObject admitLocalPlanningCondition(')
    assert review.index('return retireSuspendedReviewedContext(answer);')<review.index('ControlNativeActions.finishReviewedProposal(')
    assert review.index('return retireSuspendedReviewedContext(answer);')<review.index('retained.put("reviewedTransitionPins"')
    assert 'reviewedGoalOffers.remove(goalScope,pendingGoal);' in review
    assert 'JSONObject nextContext=nativeSuspended?null:result.optJSONObject("context");' in session
    assert 'if(!nativeSuspended&&!"suspended".equals(deliveryState)&&nextContext!=null' in session
    assert 'if(retain&&nativeReturned&&!request.isCancelled()&&nextContext!=null&&!nativeSuspended&&validation.current())' in session
    json=tmp_path/'org/json';json.mkdir(parents=True)
    (json/'JSONObject.java').write_text('''package org.json;import java.util.*;
public class JSONObject extends LinkedHashMap<String,Object>{
 public JSONObject put(String k,Object v){super.put(k,v);return this;}
 public Object opt(String k){return get(k);} public boolean has(String k){return containsKey(k);}
 public JSONObject optJSONObject(String k){return get(k) instanceof JSONObject j?j:null;}
}''',encoding='utf-8')
    source=tmp_path/'Host.java'
    source.write_text('''package com.asterion.control;
import java.util.*;import org.json.*;
class AssistantConversation{
 String project="Project",id="Conversation";JSONObject savedReviewedContinuation;
 List<Message> messages=new ArrayList<>();
 static class Message{String id,role,state;boolean reviewedEvidence;Message(String id,String role,String state,boolean reviewed){this.id=id;this.role=role;this.state=state;reviewedEvidence=reviewed;}}
'''+anchor+'''
}
class ControlCognitionRuntime{
'''+retire+'''
}
public class Host{
 static void check(boolean yes){if(!yes)throw new AssertionError();}
 static AssistantConversation.Message assistant(String id,String state,boolean reviewed){return new AssistantConversation.Message(id,"assistant",state,reviewed);}
 public static void main(String[] args)throws Exception{
    AssistantConversation chat=new AssistantConversation();JSONObject exact=new JSONObject().put("body",new JSONObject().put("project","Project").put("conversation","Conversation").put("replyId","settled-original"));
    chat.savedReviewedContinuation=exact;chat.messages.add(assistant("settled-original","completed",true));
    for(String state:new String[]{"running","suspended","interrupted","failed","cancelled"}){
      chat.messages.add(assistant("unfinished-"+state,state,true));check(chat.reviewedContinuation()==exact);
    }
    chat.messages.add(assistant("settled-later","unresolved",true));check(chat.reviewedContinuation()==null);chat.messages.remove(chat.messages.size()-1);
    chat.messages.add(assistant("new-nonreviewed","completed",false));check(chat.reviewedContinuation()==null);chat.messages.remove(chat.messages.size()-1);
    chat.project="Other";check(chat.reviewedContinuation()==null);chat.project="Project";chat.id="Another";check(chat.reviewedContinuation()==null);chat.id="Conversation";
    chat.savedReviewedContinuation=null;check(chat.reviewedContinuation()==null);chat.savedReviewedContinuation=exact;
    JSONObject oldContext=new JSONObject().put("knowledge",new JSONObject().put("original","owner corrected premise")).put("reviewedProjectClaimPins","prior-pins");
    JSONObject existingCheckpoint=new JSONObject().put("digest","exact original pending cursor");
    JSONObject suspended=new JSONObject().put("state","suspended").put("context",oldContext).put("checkpoint",existingCheckpoint).put("answer","Actual native partial text").put("objectiveComplete",false);
    JSONObject returned=ControlCognitionRuntime.retireSuspendedReviewedContext(suspended);
    check(returned==suspended&&!returned.has("context")&&returned.opt("checkpoint")==existingCheckpoint&&"Actual native partial text".equals(returned.opt("answer"))&&Boolean.FALSE.equals(returned.opt("objectiveComplete")));
    check("prior-pins".equals(oldContext.opt("reviewedProjectClaimPins"))&&"owner corrected premise".equals(oldContext.optJSONObject("knowledge").opt("original"))&&chat.reviewedContinuation()==exact);
    JSONObject settled=new JSONObject().put("state","answered").put("context",oldContext);try{ControlCognitionRuntime.retireSuspendedReviewedContext(settled);throw new AssertionError("settled context lost");}catch(SecurityException expected){check(settled.opt("context")==oldContext);}
    System.out.println("Actual previous reviewed conversation anchor, suspended result alias removal, exact partial result and scope/detach invalidation passed");
 }
}
''',encoding='utf-8')
    subprocess.run([javac,'-source','17','-target','17','-d',str(tmp_path),str(json/'JSONObject.java'),str(source)],check=True)
    subprocess.run([jvm,'-cp',str(tmp_path),'com.asterion.control.Host'],check=True)
