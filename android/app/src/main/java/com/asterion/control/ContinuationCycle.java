package com.asterion.control;

import android.content.Context;
import android.util.AtomicFile;
import org.json.JSONObject;
import java.io.File;
import java.io.FileInputStream;
import java.io.FileOutputStream;
import java.nio.charset.StandardCharsets;

/**
 * Deterministic, phone-owned checkpoint cycle executor. ChatGPT remains the
 * external reasoning engine; Control never synthesizes model replies.
 *
 * A new turn is allowed ONLY after the previous checkpoint has a real
 * operator-issued response acknowledgment. A UI Send click is not an ack.
 * Durable stable IDs and ledger history prevent replay on Android restarts.
 */
final class ContinuationCycle {
  // Conversation rollover is independent of the unlimited development cycle.
  private static final int CHAT_ROLLOVER_MESSAGES=20; // 10 user prompts + 10 assistant replies
  private static volatile ContinuationCycle singleton;
  private final AtomicFile disk;
  private final ContinuationLedger ledger;
  private final Context app;
  private JSONObject state;
  private boolean storageUnavailable;
  // Immutable published authority avoids a cycle->ledger / ledger->cycle lock inversion.
  private record DispatchAuthority(boolean healthy,String cycle,String checkpoint,boolean permitted){}
  private volatile DispatchAuthority authority=new DispatchAuthority(false,"","",false);
  private void publishAuthority(){
    String phase=state.optString("state","");
    authority=new DispatchAuthority(!storageUnavailable,state.optString("cycle_id",""),
      state.optString("checkpoint",""),state.optBoolean("active",false)&&
      ("queued".equals(phase)||"waiting_ack".equals(phase)));
  }
  private void requireStorage(){
    if(storageUnavailable)throw new IllegalStateException("Cycle checkpoint storage requires recovery; original preserved");
  }
  static synchronized ContinuationCycle get(Context context) {
    if(singleton==null)singleton=new ContinuationCycle(context.getApplicationContext());
    return singleton;
  }
  private ContinuationCycle(Context context) {
    app=context;
    disk=new AtomicFile(new File(context.getNoBackupFilesDir(),"continuation-cycle.json"));
    ledger=ContinuationLedger.get(context);
    try(FileInputStream in=disk.openRead()) {
      state=new JSONObject(new String(in.readAllBytes(),StandardCharsets.UTF_8));
      if(state.length()==0||!(state.opt("active") instanceof Boolean)||!state.has("cycle_id")||
         !state.has("state")||!state.has("index"))
        throw new IllegalStateException("Invalid cycle checkpoint");
    }catch(java.io.FileNotFoundException missing){
      if(disk.getBaseFile().exists()||new File(disk.getBaseFile()+".bak").exists()||new File(disk.getBaseFile()+".new").exists())
        storageUnavailable=true;
      state=new JSONObject();
    }catch(Exception damaged){storageUnavailable=true;state=new JSONObject();}
    publishAuthority();
  }
  private void save()throws Exception {
    requireStorage();
    authority=new DispatchAuthority(false,"","",false);
    FileOutputStream out=null;
    try {
      byte[] expected=state.toString().getBytes(StandardCharsets.UTF_8);
      out=disk.startWrite();out.write(expected);out.flush();
      out.getFD().sync();disk.finishWrite(out);out=null;
      if(!java.util.Arrays.equals(expected,disk.readFully()))
        throw new IllegalStateException("Cycle checkpoint readback mismatch");
      publishAuthority();
    }catch(Exception e){
      if(out!=null)disk.failWrite(out);
      storageUnavailable=true;throw e;
    }
  }
  synchronized JSONObject status()throws Exception {
    if(storageUnavailable)return new JSONObject().put("active",false).put("state","needs_review")
      .put("storage_available",false).put("last_error","Cycle checkpoint unavailable; no reset or replay");
    JSONObject result=new JSONObject(state.toString());
    result.remove("instruction");
    result.remove("queue_body");
    result.remove("voice_answer");
    result.remove("voice_question");
    result.remove("observed_voice_question");
    return result.put("continuation_enabled",ledger.status().optBoolean("enabled",false))
      .put("overnight_unbounded",state.optInt("max_cycles",0)==0)
      .put("target_turn_minutes",30)
      .put("minimum_substantial_turn_minutes",25)
      .put("per_action_deadline_ms",10000)
      .put("simple_action_target_ms",1000)
      .put("chat_rollover_messages",CHAT_ROLLOVER_MESSAGES)
      .put("turns_in_chat",state.optInt("turns_in_chat",0))
      .put("messages_in_chat",state.optInt("turns_in_chat",0)*2)
      .put("rollover_count",state.optInt("rollover_count",0));
  }
  synchronized JSONObject start(JSONObject input)throws Exception {
    requireStorage();
    if(!ledger.status().optBoolean("enabled",false))
      throw new IllegalStateException("Owner must enable checkpoint continuation before cycles");
    if(state.optBoolean("active",false))
      throw new IllegalStateException("A Control cycle is already active");
    String id=input.optString("cycle_id","").trim();
    String project=input.optString("project","").trim();
    String spec=input.optString("spec_reference","").trim();
    String tier=input.optString("priority_tier","").trim();
    String instruction=input.optString("message","").trim();
    String conversation=input.optString("conversation","same");
    String voiceLocale=VoiceReplyPolicy.canonicalLocale(input.optString("voice_locale",VoiceLanguageSettings.locale(app)));
    int maximum=input.optInt("max_cycles",0);
    // Zero is intentionally unbounded: an overnight development cycle continues
    // until the project is complete, the owner stops it, or a safety-critical
    // uncertainty needs review. Chat rollover is NOT a total-cycle limit.
    // Positive values are optional explicit owner-requested stops.
    if(!id.matches("[A-Za-z][A-Za-z0-9_.-]{2,65}")||
       !project.matches("[A-Za-z0-9_.-]{3,70}")||
       spec.length()<3||spec.length()>250||
       instruction.length()<1||instruction.length()>3000||
       !(tier.equals("5*")||tier.equals("6*")||tier.equals("7*"))||
       !("same".equals(conversation)||"new".equals(conversation))||
       maximum<0||maximum>1000000)
      throw new IllegalArgumentException("Invalid canonical Control cycle parameters");
    if(id.equals(state.optString("cycle_id","")))
      throw new IllegalStateException("Reusing a prior cycle ID could replay checkpoint history");
    JSONObject current=ledger.status();
    String previous=current.optString("state","idle");
    if(!("idle".equals(previous)||"acknowledged".equals(previous)||
         "cancelled".equals(previous)||"failed".equals(previous)))
      throw new IllegalStateException("A prior ChatGPT checkpoint is still pending");
    // 'new' is permitted only when an external operator verifies navigation;
    // never silently assume a New chat click changes the current conversation.
    state=new JSONObject().put("active",true).put("state","ready")
      .put("cycle_id",id).put("project",project)
      .put("priority_tier",tier).put("spec_reference",spec)
      .put("instruction",instruction).put("conversation",conversation)
      .put("voice_locale",voiceLocale).put("max_cycles",maximum).put("index",1).put("ack_count",0)
      .put("target_turn_minutes",30).put("minimum_substantial_turn_minutes",25)
      .put("per_action_deadline_ms",10000).put("simple_action_target_ms",1000)
      .put("overnight_unbounded",maximum==0)
      .put("turns_in_chat",0).put("rollover_count",0)
      .put("chat_rollover_messages",CHAT_ROLLOVER_MESSAGES)
      .put("last_error","").put("started_at_ms",System.currentTimeMillis());
    save();
    return status();
  }
  synchronized JSONObject pause()throws Exception {
    if(state.optBoolean("active",false)&&!"paused".equals(state.optString("state"))) {
      state.put("paused_previous_state",state.optString("state","ready"));
      state.put("state","paused");
      save();
    }
    return status();
  }
  synchronized JSONObject resume()throws Exception {
    if(!state.optBoolean("active",false))throw new IllegalStateException("No active cycle to resume");
    if(!"paused".equals(state.optString("state")) &&
       !"needs_review".equals(state.optString("state")))
      return status();
    String current=ledger.status().optString("state");
    String previous=state.optString("paused_previous_state","ready");
    if("dispatching".equals(current)||"requires_manual_review".equals(current))
      throw new IllegalStateException("Previous ChatGPT send is uncertain; review required");
    if("submitted_unverified".equals(current)){
      if(!"waiting_ack".equals(previous)&&!"queued".equals(previous))
        throw new IllegalStateException("A potentially sent checkpoint cannot be requeued");
      previous="waiting_ack";
    }
    if(!("ready".equals(previous)||"queued".equals(previous)||
         "waiting_ack".equals(previous)||"awaiting_new_chat".equals(previous)))
      throw new IllegalStateException("Cycle recovery requires an operator review");
    state.put("state",previous).put("last_error","");
    state.remove("paused_previous_state");
    save();return status();
  }
  synchronized JSONObject stop()throws Exception {
    requireStorage();
    String checkpoint=state.optString("checkpoint","");
    // Durable revocation precedes any attempt to acquire the executor lock.
    // The published snapshot is closed even during the checkpoint write.
    state.put("active",false).put("state","stopped")
      .put("stopped_at_ms",System.currentTimeMillis());
    save();
    if(!checkpoint.isEmpty())ledger.cancelQueuedExact(checkpoint);
    // An already admitted Send cannot be revoked retroactively.
    return status();
  }
  synchronized JSONObject tick()throws Exception {
    requireStorage();
    if(!state.optBoolean("active",false)||"paused".equals(state.optString("state")))
      return status();
    if(!ledger.status().optBoolean("enabled",false))return status();
    if("needs_review".equals(state.optString("state"))) {
      // Only a genuinely visible, stable assistant reply can recover an
      // uncertain ChatGPT submission. Never retry the UI Send just because
      // a previous dispatch or acknowledgment timed out.
      JSONObject uncertain=ledger.status();
      String checkpointId=state.optString("checkpoint","");
      if(!checkpointId.equals(uncertain.optString("last_checkpoint",""))||
         !("requires_manual_review".equals(uncertain.optString("state",""))||
           "dispatching".equals(uncertain.optString("state",""))))
        return status();
      ControlAccessibilityService view=ControlAccessibilityService.active;
      if(view==null)return status();
      if(!"com.openai.chatgpt".equals(view.currentPackage())) {
        long now=System.currentTimeMillis();
        if(now-state.optLong("last_foreground_request_ms",0L)>14000L) {
          JSONObject foreground=view.requestChatForeground();
          state.put("last_foreground_request_ms",now)
            .put("last_foreground_request",
              foreground.optString("reason","existing ChatGPT task requested"));
          save();
        }
        return status();
      }
      JSONObject proof=view.observeCycleResponse(checkpointId);
      long now=System.currentTimeMillis();
      boolean stable=proof.optBoolean("visible",false)&&
          !proof.optBoolean("generating",true)&&
          proof.optString("voice_question","").isEmpty();
      long first=state.optLong("recovery_marker_first_seen_ms",0L);
      boolean finished=proof.optBoolean("finished",false);
      if(!stable) {
        if(first>0L) {
          state.put("recovery_marker_first_seen_ms",0L);
          save();
        }
        return status();
      }
      if(first==0L||state.optBoolean("recovery_marker_finished",false)!=finished) {
        state.put("recovery_marker_first_seen_ms",now)
          .put("recovery_marker_finished",finished);
        save();
        return status();
      }
      if(now-first<12000L)return status();
      JSONObject confirmation=ledger.reconcileObservedReply(checkpointId);
      state.put("response_completed_work",confirmation.optBoolean("finished",false))
        .put("state","waiting_ack").put("last_error","")
        .put("recovery_marker_first_seen_ms",0L);
      save();
      return tick();
    }
    String phase=state.optString("state","ready");
    if("queueing".equals(phase))return reconcileQueue();
    int index=state.optInt("index",1);
    int maximum=state.optInt("max_cycles",0);
    if(maximum>0&&index>maximum) {
      state.put("active",false).put("state","finished");
      save();return status();
    }
    if("awaiting_voice_answer".equals(phase)) {
      VoiceDialogueService speaker=VoiceDialogueService.active;
      if(speaker==null) {
        state.put("state","needs_review")
          .put("last_error","Voice service stopped before the spoken answer arrived");
        save();return status();
      }
      JSONObject speech=speaker.report();
      String expectedVoice=state.optString("voice_id","");
      if(!expectedVoice.equals(speech.optString("question_id",""))) {
        state.put("state","needs_review")
          .put("last_error","Speech response did not match the current checkpoint");
        save();return status();
      }
      String speechPhase=speech.optString("phase","");
      if("answered".equals(speechPhase)) {
        String answer=speech.optString("transcript","").trim();
        if(answer.isEmpty()||answer.length()>1500) {
          state.put("state","needs_review")
            .put("last_error","Voice transcription is empty or too long");
          save();return status();
        }
        state.put("voice_answer",answer).put("state","voice_answer_recorded");
        save();
        return tick();
      }
      if("failed".equals(speechPhase)||"stopped".equals(speechPhase)||
         "unavailable".equals(speechPhase)) {
        state.put("state","needs_review")
          .put("last_error","Voice exchange failed; inspect speaker/microphone status");
        save();return status();
      }
      return status();
    }
    if("voice_answer_recorded".equals(phase)) {
      String checkpointId=state.optString("checkpoint","");
      JSONObject recorded=ledger.status();
      if(!checkpointId.equals(recorded.optString("last_checkpoint",""))) {
        state.put("state","needs_review")
          .put("last_error","Spoken answer checkpoint was replaced");
        save();return status();
      }
      String current=recorded.optString("state","");
      if("submitted_unverified".equals(current)) {
        ledger.acknowledge(checkpointId,
          "voice-answer-received-"+checkpointId+"-"+System.currentTimeMillis());
      }else if(!"acknowledged".equals(current)) {
        state.put("state","needs_review")
          .put("last_error","Spoken answer could not be attached to a confirmed ChatGPT submission");
        save();return status();
      }
      VoiceDialogueService speaker=VoiceDialogueService.active;
      if(speaker!=null) {
        try{speaker.acknowledge(state.optString("voice_id",""));}catch(Exception ignored){}
      }
      state.put("state","waiting_ack");
      save();
      return status();
    }
    if("voice_requesting".equals(phase)) {
      // A previous process may have already spoken the question.
      state.put("state","needs_review").put("last_error",
        "Speech request interrupted; no duplicate question will be issued");
      save();return status();
    }
    if("waiting_ack".equals(phase)||"queued".equals(phase)) {
      JSONObject checkpoint=ledger.status();
      String expected=state.optString("checkpoint","");
      String current=checkpoint.optString("state","");
      if(!expected.equals(checkpoint.optString("last_checkpoint",""))) {
        state.put("state","needs_review")
          .put("last_error","External checkpoint replaced the cycle checkpoint");
        save();return status();
      }
      if("acknowledged".equals(current)) {
        long submittedAt=checkpoint.optLong("last_submit_ms",0L);
        long observedAt=checkpoint.optLong("response_observed_ms",0L);
        if(submittedAt>0L&&observedAt>=submittedAt){
          // A wall-clock response interval, NOT proof of how much useful work
          // ChatGPT completed. Use source/test/device receipts for that.
          long elapsed=observedAt-submittedAt;
          state.put("last_turn_response_elapsed_ms",elapsed)
            .put("last_turn_below_25_min",elapsed<25L*60L*1000L);
        }
        if(state.optBoolean("response_completed_work",false)) {
          state.put("ack_count",state.optInt("ack_count",0)+1)
            .put("state","finished").put("active",false)
            .put("last_acknowledged",expected).put("last_error","");
          save();return status();
        }
        state.put("ack_count",state.optInt("ack_count",0)+1)
          .put("turns_in_chat",state.optInt("turns_in_chat",0)+1)
          .put("index",index+1).put("state","ready")
          .put("last_acknowledged",expected)
          .put("response_completed_work",false)
          .put("marker_first_seen_ms",0L);
        save();
        return tick();
      }
      if("requires_manual_review".equals(current)||"cancelled".equals(current)||
         "failed".equals(current)) {
        state.put("state","needs_review")
          .put("last_error","Prior ChatGPT submission needs an operator review");
        save();return status();
      }
      if("queued".equals(current)&&"queued".equals(phase)) {
        // The actual phone keyboard is the only submission mechanism.
        // Recover foreground if Android SystemUI or another app interrupted it.
        ControlAccessibilityService access=ControlAccessibilityService.active;
        if(access!=null){
          String foreground=access.currentPackage();
          if("com.openai.chatgpt".equals(foreground)){
            try{ledger.dispatch();}catch(Exception e){
              state.put("last_error","Keyboard handoff deferred: "+e.getClass().getSimpleName());
              save();
            }
          }else{
            long now=System.currentTimeMillis();
            if(now-state.optLong("last_foreground_request_ms",0L)>14000L){
              JSONObject launch=access.requestChatForeground();
              state.put("last_foreground_request_ms",now)
                .put("last_foreground_request",launch.optString("reason","requested"));
              save();
            }
          }
        }
      }
      if("submitted_unverified".equals(current)&&"queued".equals(phase)) {
        state.put("state","waiting_ack");save();
      }
      if("submitted_unverified".equals(current)) {
        // A native Accessibility click does not mean the model replied.
        // Await a unique final response marker, then a stable quiet interval.
        ControlAccessibilityService view=ControlAccessibilityService.active;
        long now=System.currentTimeMillis();
        long sent=checkpoint.optLong("last_submit_ms",0);
        if(view!=null&&now-sent>=8000L) {
          JSONObject evidence=view.observeCycleResponse(expected);
          boolean visible=evidence.optBoolean("visible",false);
          boolean producing=evidence.optBoolean("generating",true);
          long began=state.optLong("marker_first_seen_ms",0L);
          if(visible&&!producing) {
            String spokenQuestion=evidence.optString("voice_question","").trim();
            if(began==0) {
              state.put("marker_first_seen_ms",now)
                .put("response_completed_work",evidence.optBoolean("finished",false))
                .put("observed_voice_question",spokenQuestion);
              save();
            }else if(!spokenQuestion.equals(state.optString("observed_voice_question",""))||
                evidence.optBoolean("finished",false)!=state.optBoolean("response_completed_work",false)){
              // The marker kind or question changed: start a new stability interval.
              state.put("marker_first_seen_ms",now)
                .put("response_completed_work",evidence.optBoolean("finished",false))
                .put("observed_voice_question",spokenQuestion);
              save();
            }else if(now-began>=12000L){
              if(!spokenQuestion.isEmpty() &&
                 spokenQuestion.equals(state.optString("observed_voice_question",""))) {
                VoiceDialogueService voice=VoiceDialogueService.active;
                if(voice==null){
                  state.put("state","needs_review").put("last_error",
                    "A spoken reply was requested but microphone service is not owner-enabled");
                  save();return status();
                }
                String speechId="voice-"+expected;
                state.put("voice_question",spokenQuestion)
                  .put("voice_id",speechId).put("state","voice_requesting")
                  .put("marker_first_seen_ms",0L);
                save();
                try{
                  voice.ask(spokenQuestion,state.optString("voice_locale","en-US"),speechId);
                  state.put("state","awaiting_voice_answer");
                }catch(Exception e){
                  state.put("state","needs_review").put("last_error",
                    "Spoken question unavailable: "+e.getClass().getSimpleName());
                }
                save();return status();
              }
              // A bounded on-screen assistant answer is not an Accessibility
              // click or proof of a new reply from any other checkpoint.
              String receipt="accessibility-reply-observed-"+expected+"-"+now;
              ledger.acknowledge(expected,receipt);
              state.put("response_completed_work",
                evidence.optBoolean("finished",false));
              state.put("marker_first_seen_ms",0L);
              save();
            }
          }else if(began>0) {
            state.put("marker_first_seen_ms",0L)
              .put("response_completed_work",false);
            save();
          }
        }
      }
      return status();
    }
    if("awaiting_new_chat".equals(phase)) {
      // The full development cycle never stops at this boundary. Navigate
      // exactly once, then verify an actual EMPTY new-chat landing screen.
      // Never treat a mere click or an empty old-chat composer as proof.
      ControlAccessibilityService view=ControlAccessibilityService.active;
      if(view==null)return status();
      if(!"com.openai.chatgpt".equals(view.currentPackage())){
        long now=System.currentTimeMillis();
        if(now-state.optLong("last_foreground_request_ms",0L)>12000L){
          JSONObject launch=view.requestChatForeground();
          state.put("last_foreground_request_ms",now)
            .put("last_foreground_request",launch.optString("reason","requested"));
          save();
        }
        return status();
      }
      if(!state.optBoolean("new_chat_requested",false)){
        JSONObject nav=view.requestNewChat();
        if(nav.optBoolean("requested",false)){
          state.put("new_chat_requested",true)
            .put("new_chat_request_ms",System.currentTimeMillis());
          save();
        }else{
          state.put("last_error",nav.optString("reason","New chat control not ready"));
          save();
        }
        return status();
      }
      JSONObject verified=view.verifyNewChatLanding(state.optString("last_acknowledged",""));
      if(verified.optBoolean("verified",false)){
        // Safe to continue without waking the owner: the *visible* ChatGPT UI
        // proves this is a fresh chat, not merely a navigation acknowledgment.
        confirmNewChat("native-new-chat-verified-"+state.optInt("index",1));
      }else if(!verified.optString("reason","").isEmpty()){
        state.put("last_error",verified.optString("reason"));
        save();
      }
      return status();
    }
    if(!"ready".equals(phase))return status();
    // At the 20th confirmed turn boundary, roll into a new ChatGPT
    // conversation with canonical handoff; NEVER end the overall cycle.
    boolean initialNew="new".equals(state.optString("conversation")) &&
       state.optInt("new_chat_verified_index",0)==0;
    boolean rollover=state.optInt("turns_in_chat",0)*2>=CHAT_ROLLOVER_MESSAGES;
    if(initialNew||rollover){
      state.put("state","awaiting_new_chat").put("new_chat_requested",false)
        .put("rollover_pending",rollover)
        .put("last_error","Waiting for verified ChatGPT new-chat landing before continuing");
      save();return status();
    }
    String checkpointId=state.getString("cycle_id")+"-"+index;
    String spokenInput=state.optString("voice_answer","").trim();
    String previousQuestion=state.optString("voice_question","").trim();
    String voiceContext=spokenInput.isEmpty()?"":(
      "\nThe owner answered your previous spoken question via Asterion Control."+
      "\nYour question: "+previousQuestion+
      "\nOwner's speech-to-text answer: "+spokenInput);
    String rolloverContext=state.optBoolean("new_conversation_handoff",false)?(
      "\nCONVERSATION ROLLOVER: this is a VERIFIED fresh ChatGPT conversation. "+
      "The overall development cycle has NOT restarted. The last verified "+
      "checkpoint is "+state.optString("last_acknowledged","unknown")+". "+
      "FIRST read the canonical project repository, progress report, recorded "+
      "handoff and committed decisions. Continue from exact existing work; "+
      "do not recreate systems, discard historical requirements, or claim "+
      "new work until source/test receipts prove it. This reply MUST be "+
      "another substantial development turn. "):"";
    String closingHandoff=state.optInt("turns_in_chat",0)*2==CHAT_ROLLOVER_MESSAGES-2?(
      "\nBEFORE ACK: the next message will roll into a new ChatGPT conversation. "+
      "Update the canonical repository progress/handoff with exact branch, "+
      "latest commit, completed and incomplete work, test/build status, "+
      "outstanding defects and the next substantial tasks. No empty handoff. "):"";
    String instructions=state.getString("instruction")+voiceContext+
      rolloverContext+closingHandoff+
      "\nCycle: "+index+". Continue from the same canonical specification and "+
      "the latest verified project progress. Carry out approximately 30 minutes "+
      "of substantial project implementation/testing per ChatGPT turn; turns "+
      "under 25 minutes with no meaningful verified changes are inadequate. "+
      "Do not submit filler, summaries instead of implementation, or a premature "+
      "continuation. This work-turn target does NOT slow individual tool/UI actions: "+
      "every separate observation, reasoning, API, input and verification action "+
      "should complete end-to-end within 10 seconds; simple navigation aims "+
      "for about 1 second, including assistant decision time. "+
      "The development cycle must continue across many turns, including overnight, "+
      "unless the verified scope is truly complete or the owner stops it. "+
      "A transient failure must be diagnosed and recovered without asking the "+
      "sleeping owner to restart the cycle, while uncertain ChatGPT sends MUST "+
      "never be blindly replayed. On the LAST visible line of your answer, join the exact "+
      "uppercase prefix ASTERION-CYCLE-ACK: immediately with the checkpoint "+
      "ID supplied above. If the defined work is fully complete and further "+
      "cycles are unnecessary, instead join ASTERION-CYCLE-DONE: with the same "+
      "checkpoint ID. Never print both. Do not print either marker earlier. "+
      "If you need the owner's input before continuing, instead join "+
      "ASTERION-VOICE-ASK: with the checkpoint ID, a vertical bar and your "+
      "single concise question (no more than 700 characters). Only do so "+
      "when the speaker/microphone session was enabled by the owner. "+
      "Asterion Control speaks your question first, then listens once for "+
      "the owner's spoken answer and carries the transcription to the next cycle. "+
      "The Control app verifies the actual visible response and stable "+
      "speech input before proceeding; do not duplicate or reset work.";
    JSONObject body=new JSONObject()
      .put("project",state.getString("project"))
      .put("checkpoint_id",checkpointId)
      .put("priority_tier",state.getString("priority_tier"))
      .put("spec_reference",state.getString("spec_reference"))
      .put("message",instructions);
    // Store the deterministic ID BEFORE queue: if killed, the next tick can
    // reconcile the ledger history rather than creating a second message.
    JSONObject prior=ledger.status();
    state.put("state","queueing").put("checkpoint",checkpointId)
      .put("queue_body",body)
      .put("queue_prior_checkpoint",prior.optString("last_checkpoint",""))
      .put("queue_prior_sequence",prior.optLong("sequence",0))
      .put("queue_prior_state",prior.optString("state","idle"));
    save();
    return reconcileQueue();
  }
  private JSONObject reconcileQueue()throws Exception{
    if(!ledger.status().optBoolean("enabled",false))return status();
    String checkpoint=state.optString("checkpoint","");
    JSONObject other=ledger.status();
    try{
      if(!checkpoint.equals(other.optString("last_checkpoint",""))){
        JSONObject body=state.optJSONObject("queue_body");
        // Only retry a durable local queue transaction when the exact ledger
        // snapshot still proves it never happened. No Send or new checkpoint.
        if(body==null||!checkpoint.equals(body.optString("checkpoint_id"))||
           !CycleRecoveryPolicy.unchangedBeforeQueue(
             state.optString("queue_prior_checkpoint",""),
             state.optLong("queue_prior_sequence",-1),
             state.optString("queue_prior_state",""),
             other.optString("last_checkpoint",""),other.optLong("sequence",0),
             other.optString("state","idle")))
          throw new IllegalStateException("Queue identity or prior ledger changed");
        ledger.queueCycle(body,state.optString("queue_prior_checkpoint",""),
            state.optLong("queue_prior_sequence",-1),state.optString("queue_prior_state",""));
        other=ledger.status();
      }
      if(!checkpoint.equals(other.optString("last_checkpoint","")))
        throw new IllegalStateException("Checkpoint queue not confirmed");
      String next=CycleRecoveryPolicy.phaseAfterQueue(other.optString("state",""));
      state.put("state",next).put("new_conversation_handoff",false);
      if(!"needs_review".equals(next)){
        state.remove("voice_answer");state.remove("voice_question");
        state.remove("observed_voice_question");
      }else state.put("last_error","Original checkpoint outcome needs review; no replay");
      state.remove("queue_body");
      save();
    }catch(Exception e){
      state.put("state","needs_review").put("last_error",
        "Could not reconcile unique cycle checkpoint: "+e.getClass().getSimpleName());
      save();
    }
    return status();
  }
  boolean allowAutomaticDispatch(String checkpoint){
    DispatchAuthority current=authority;
    if(!current.healthy())return false;
    if(current.cycle().isEmpty()||!checkpoint.startsWith(current.cycle()+"-"))return true;
    return current.permitted()&&checkpoint.equals(current.checkpoint());
  }
  synchronized JSONObject confirmNewChat(String verification)throws Exception {
    if(!state.optBoolean("active",false)||
       !"awaiting_new_chat".equals(state.optString("state")))
      throw new IllegalStateException("No pending New chat verification");
    if(verification==null||verification.length()<8||verification.length()>512)
      throw new IllegalArgumentException("Observed new-chat verification required");
    if(!state.optBoolean("new_chat_requested",false))
      throw new IllegalStateException("New chat control has not been requested yet");
    // A caller-provided string alone cannot authorize an automatic rollover.
    ControlAccessibilityService observer=ControlAccessibilityService.active;
    JSONObject proof=observer==null?new JSONObject():
      observer.verifyNewChatLanding(state.optString("last_acknowledged",""));
    if(!proof.optBoolean("verified",false))
      throw new IllegalStateException("A fresh ChatGPT conversation is not independently verified");
    boolean rollover=state.optBoolean("rollover_pending",false);
    state.put("new_chat_verified_index",state.optInt("index",1))
      .put("new_chat_receipt",verification)
      .put("state","ready").put("turns_in_chat",0)
      .put("rollover_count",state.optInt("rollover_count",0)+(rollover?1:0))
      .put("new_conversation_handoff",true)
      .put("rollover_pending",false)
      .put("last_error","");
    save();return status();
  }
  synchronized JSONObject recover()throws Exception {
    requireStorage();
    if("stopped".equals(state.optString("state"))&&!state.optString("checkpoint","").isEmpty())
      ledger.cancelQueuedExact(state.optString("checkpoint",""));
    // A process restart must start a fresh observation interval, not take
    // an older timestamp as proof of a completed assistant response.
    if(state.optLong("marker_first_seen_ms",0L)>0) {
      state.put("marker_first_seen_ms",0L);
      save();
    }
    // Prior Accessibility observations are not proof after a process restart.
    if(state.optLong("recovery_marker_first_seen_ms",0L)>0L) {
      state.put("recovery_marker_first_seen_ms",0L);
      save();
    }
    if("voice_requesting".equals(state.optString("state"))) {
      state.put("state","needs_review").put("last_error",
        "Voice request interrupted on app restart; do not repeat it");
      save();
    }
    if("queueing".equals(state.optString("state")))return reconcileQueue();
    return status();
  }
}
