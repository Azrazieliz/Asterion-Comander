package com.asterion.control;

import android.content.Context;
import org.json.JSONObject;
import org.json.JSONArray;

/**
 * Phone-owned, opt-in continuation checkpoint ledger.
 * No model/API calls, chat credentials, or self-learning code lives in Control.
 * Never report a sent UI action as an accepted/answered ChatGPT turn.
 */
final class ContinuationLedger {
  private static final String FILE = "continuation-state.json";
  private static final int MAX_PROMPT = 3800;
  // Only the already owner-configured internal cycle may add its canonical
  // handoff and bounded spoken answer to the externally limited input.
  private static final int MAX_CYCLE_PROMPT = 9000;
  // Every new automated turn requires an actual observed response receipt.
  private static final long COOLDOWN_MS = 3500L;
  private static volatile ContinuationLedger singleton;
  static synchronized ContinuationLedger get(Context context) {
    if (singleton == null) singleton = new ContinuationLedger(context.getApplicationContext());
    return singleton;
  }
  private final ContinuationJournal journal;
  private final Context app;
  private JSONObject state;
  private boolean storageUnavailable;
  private ContinuationLedger(Context context) {
    app=context;
    ContinuationJournal opened=null;
    try{opened=ContinuationJournal.open(context,fresh());state=opened.read();}
    catch(Exception failure){storageUnavailable=true;state=unavailable();}
    journal=opened;
  }
  private JSONObject unavailable(){
    try{return fresh().put("state","requires_manual_review").put("last_error","Continuation journal unavailable; original records preserved").put("storage_available",false);}
    catch(Exception impossible){return fresh();}
  }
  private void requireStorage(){
    if(storageUnavailable||journal==null)throw new IllegalStateException("Continuation journal unavailable; no replay or reset");
  }
  private JSONObject fresh() {
    JSONObject j = new JSONObject();
    try {
      j.put("enabled", false).put("state", "idle").put("sequence", 0)
       .put("last_submit_ms", 0).put("last_error", "");
    } catch (Exception ignored) {}
    return j;
  }
  private void persist()throws Exception{persist(null);}
  private void persist(String fingerprint)throws Exception{
    requireStorage();
    try{journal.save(state,fingerprint);}
    catch(Exception failure){storageUnavailable=true;state=unavailable();throw failure;}
  }
  synchronized JSONObject status()throws Exception{
    if(storageUnavailable||journal==null)return unavailable();
    JSONObject result=new JSONObject(state.toString());
    // The local state machine owns the pending message; status does not
    // disclose its contents to remote observers.
    JSONObject pending=result.optJSONObject("pending");if(pending!=null)pending.remove("message");
    return result.put("history",journal.preview()).put("history_total",journal.count())
      .put("history_is_preview",true).put("storage_available",true);
  }
  synchronized JSONObject configure(boolean enabled) throws Exception {
    requireStorage();
    String current=state.optString("state","idle");
    if(!enabled && !"paused".equals(current)){
      state.put("paused_previous_state",current).put("state","paused");
    }else if(enabled && "paused".equals(current)){
      state.put("state",state.optString("paused_previous_state","idle"));
      state.remove("paused_previous_state");
    }
    state.put("enabled",enabled);
    persist();
    return status();
  }
  synchronized JSONObject queue(JSONObject body) throws Exception {
    return queueBounded(body,MAX_PROMPT);
  }
  synchronized JSONObject queueCycle(JSONObject body,String prior,long sequence,String phase) throws Exception {
    if(!CycleRecoveryPolicy.unchangedBeforeQueue(prior,sequence,phase,
        state.optString("last_checkpoint",""),state.optLong("sequence",0),state.optString("state","idle")))
      throw new IllegalStateException("Continuation ledger changed before durable queue");
    return queueBounded(body,MAX_CYCLE_PROMPT);
  }
  private JSONObject queueBounded(JSONObject body,int maxPrompt) throws Exception {
    requireStorage();
    if (!state.optBoolean("enabled")) throw new IllegalStateException("Owner has not enabled ChatGPT continuation on this Android phone");
    String project = body.optString("project", "").trim();
    String checkpoint = body.optString("checkpoint_id", "").trim();
    String tier = body.optString("priority_tier", "").trim();
    String text = body.optString("message", "").trim();
    String spec = body.optString("spec_reference", "").trim();
    if (!project.matches("[A-Za-z0-9_.-]{3,70}") || !checkpoint.matches("[A-Za-z0-9_.-]{3,100}"))
      throw new IllegalArgumentException("Invalid project or checkpoint identifier");
    if (!(tier.equals("5*") || tier.equals("6*") || tier.equals("7*")))
      throw new IllegalArgumentException("Priority tier must be 5*, 6* or 7*");
    if (spec.length() < 3 || spec.length() > 250 || text.isEmpty() || text.length() > maxPrompt)
      throw new IllegalArgumentException("Invalid spec reference or continuation message");
    String fingerprint=ContinuationJournal.sha(new JSONArray().put(project).put(checkpoint).put(tier).put(spec).put(text).toString());
    JSONObject prior=journal.find(checkpoint);
    if(prior!=null){
      if(!prior.optBoolean("legacy_identity_only")&&!fingerprint.equals(prior.optString("request_sha256")))
        throw new IllegalStateException("Checkpoint identity already used for a different request");
      return new JSONObject().put("ok",true).put("duplicate",true).put("checkpoint_id",checkpoint)
        .put("request_identity_verified",!prior.optBoolean("legacy_identity_only")).put("state",state.optString("state"));
    }
    String before=state.optString("state","idle");
    if(!("idle".equals(before)||"acknowledged".equals(before)||
         "cancelled".equals(before)||"failed".equals(before)))
      throw new IllegalStateException("Prior checkpoint has not been acknowledged or cancelled");
    // Deterministic cross-chat recovery envelope, not a second AI agent.
    // All identifiers come from the actual authoring operator and are stored
    // with the message, so context does not depend on this conversation memory.
    String envelope="ASTERION CONTROL — CONTINUATION CHECKPOINT\n"
        +"Project: "+project+"\nCheckpoint ID: "+checkpoint
        +"\nSpecification level: "+tier+"\nCanonical reference: "+spec
        +"\nResume instructions: Inspect the canonical files and latest source/progress in GitHub."
        +" Distinguish committed, built, installed and device-verified.\n"
        +"Use real tools to implement work before claiming progress.\n"
        +"At the END of your reply, write exactly one marker by joining a prefix and the"
        +" checkpoint ID above with no space: prefix ASTERION-CYCLE-ACK: when verified"
        +" work remains, or ASTERION-CYCLE-DONE: ONLY after all required work is"
        +" implemented and acceptance-verified. Do not quote a fully assembled marker"
        +" in the user prompt or issue both markers. This final marker is needed for"
        +" the native phone's exact-response check, not for the task itself.\n"
        +"Next work: "+text;
    JSONObject item = new JSONObject().put("project", project).put("checkpoint_id", checkpoint)
      .put("priority_tier", tier).put("spec_reference", spec).put("message", envelope)
      .put("queued_at_ms", System.currentTimeMillis());
    state.put("pending",item).put("state","queued").put("last_checkpoint",checkpoint)
      .put("sequence",Math.addExact(state.getLong("sequence"),1L)).put("last_error","")
      .put("attempt_count",0).put("last_attempt_ms",0).put("uncertain_send",false);
    state.remove("response_receipt");state.remove("response_observed_ms");
    persist(fingerprint);
    return new JSONObject().put("ok", true).put("state", "queued").put("checkpoint_id", checkpoint);
  }
  synchronized JSONObject dispatch() throws Exception {
    requireStorage();
    if (!state.optBoolean("enabled")) throw new IllegalStateException("Continuation disabled on phone");
    if (!"queued".equals(state.optString("state")) || !state.has("pending"))
      throw new IllegalStateException("No queued checkpoint");
    String checkpoint=state.optString("last_checkpoint","");
    if(!ContinuationCycle.get(app).allowAutomaticDispatch(checkpoint))
      throw new IllegalStateException("Cycle dispatch authority withdrawn");
    if (System.currentTimeMillis() - state.optLong("last_submit_ms", 0) < COOLDOWN_MS)
      throw new IllegalStateException("Continuation cooldown is active");
    if(System.currentTimeMillis() - state.optLong("last_attempt_ms",0) < 3500L)
      throw new IllegalStateException("Retry cooldown active");
    int attempts=state.optInt("attempt_count",0);
    if(attempts>=4){
      state.put("state","requires_manual_review")
        .put("last_error","Four ChatGPT UI submission attempts did not succeed");
      persist();
      throw new IllegalStateException("Too many attempts; owner inspection required");
    }
    ControlAccessibilityService service = ControlAccessibilityService.active;
    if (service == null) throw new IllegalStateException("Android accessibility unavailable");
    // The owner specified a real visible ChatGPT keyboard. Do not burn a
    // dispatch attempt while the reply is still generating or keyboard is hidden.
    JSONObject composer = service.prepareChatKeyboard();
    if (!composer.optBoolean("ready",false)) {
      return new JSONObject().put("ok",false).put("state","queued")
        .put("reason",composer.optString("reason","Waiting for native ChatGPT keyboard"));
    }
    if(!ContinuationCycle.get(app).allowAutomaticDispatch(checkpoint))
      throw new IllegalStateException("Cycle dispatch authority changed before admission");
    String message = state.getJSONObject("pending").getString("message");
    // Save dispatching BEFORE touching another app: a crash cannot cause replay.
    state.put("state", "dispatching").put("uncertain_send",true)
         .put("attempt_count", attempts+1)
         .put("last_attempt_ms",System.currentTimeMillis());
    persist();
    if(!ContinuationCycle.get(app).allowAutomaticDispatch(checkpoint)){
      state.put("state","requires_manual_review").put("uncertain_send",false)
        .put("last_error","Dispatch withdrawn before Send");
      persist();
      return new JSONObject().put("ok",false).put("state","requires_manual_review");
    }
    JSONObject outcome = service.sendChatMessage(message);
    if (outcome.optBoolean("sent")) {
      state.put("state", "submitted_unverified").put("uncertain_send",false)
        .put("last_submit_ms", System.currentTimeMillis()).put("last_error", "");
      state.remove("pending");
    } else if(outcome.optBoolean("uncertain")) {
      state.put("state","requires_manual_review")
        .put("last_error",outcome.optString("reason","Uncertain ChatGPT send"));
    } else {
      String reason=outcome.optString("reason","UI send was not confirmed");
      // Transient composer/UI delays can be retried by a new ChatGPT window
      // event. A conflicting user draft is never overwritten or retried.
      boolean conflict=reason.contains("user text")||reason.contains("refusing to overwrite");
      state.put("state", conflict?"requires_manual_review":"queued").put("uncertain_send",false)
        .put("last_error",reason);
    }
    persist();
    return new JSONObject().put("ok", outcome.optBoolean("sent"))
      .put("state", state.optString("state")).put("reason", outcome.optString("reason"));
  }
  /**
   * Only the external operator observing a real ChatGPT reply can acknowledge
   * the transport. The phone cannot infer model processing from UI clicks.
   */
  synchronized JSONObject acknowledge(String checkpoint,String receipt) throws Exception {
    requireStorage();
    String current=state.optString("state");
    if(!("submitted_unverified".equals(current)||
         ("paused".equals(current)&&"submitted_unverified".equals(state.optString("paused_previous_state")))) ||
       !checkpoint.equals(state.optString("last_checkpoint")))
      throw new IllegalStateException("No matching unacknowledged checkpoint");
    if(receipt==null||receipt.length()<8||receipt.length()>512)
      throw new IllegalArgumentException("Response evidence marker required (8-512 characters)");
    state.put("state",state.optBoolean("enabled")?"acknowledged":"paused")
         .put("paused_previous_state",state.optBoolean("enabled")?"":"acknowledged")
         .put("uncertain_send",false)
         .put("response_observed_ms",System.currentTimeMillis())
         .put("response_receipt",receipt);
    persist();
    return new JSONObject().put("ok",true).put("state","acknowledged")
      .put("checkpoint_id",checkpoint);
  }
  /**
   * Recover an UNKNOWN ChatGPT UI Send ONLY when the actual assistant reply
   * contains this checkpoint's unique final marker. No duplicate Send, no
   * arbitrary caller-provided receipt, and no override of a different turn.
   *
   * The owner-approved cycle observes a stable reply for 12 seconds before
   * invoking this. A fresh independent Accessibility observation is also
   * performed here so a remote method cannot declare itself acknowledged.
   */
  synchronized JSONObject reconcileObservedReply(String checkpoint) throws Exception {
    requireStorage();
    String current=state.optString("state","");
    if(!("requires_manual_review".equals(current)||
         "dispatching".equals(current)))
      throw new IllegalStateException("No uncertain ChatGPT submission to reconcile");
    if(checkpoint==null||!checkpoint.equals(state.optString("last_checkpoint",""))||
       !checkpoint.matches("[A-Za-z0-9_.-]{3,100}"))
      throw new IllegalArgumentException("Checkpoint does not match uncertain submission");
    ControlAccessibilityService observer=ControlAccessibilityService.active;
    if(observer==null)
      throw new IllegalStateException("ChatGPT reply observation unavailable");
    JSONObject proof=observer.observeCycleResponse(checkpoint);
    if(!proof.optBoolean("visible",false)||proof.optBoolean("generating",true))
      throw new IllegalStateException("Matching finished ChatGPT reply not visible");
    // A verified response proves this checkpoint was submitted; the original
    // UI Send may have succeeded even though its acknowledgment was lost.
    long now=System.currentTimeMillis();
    state.put("state",state.optBoolean("enabled")?"acknowledged":"paused")
      .put("paused_previous_state",state.optBoolean("enabled")?"":"acknowledged")
      .put("uncertain_send",false)
      .put("response_observed_ms",now)
      .put("response_receipt","accessibility-uncertain-send-reconciled-"+checkpoint+"-"+now)
      .put("last_error","");
    state.remove("pending");
    persist();
    return new JSONObject().put("ok",true).put("state","acknowledged")
      .put("checkpoint_id",checkpoint).put("recovered_uncertain_submission",true)
      .put("finished",proof.optBoolean("finished",false));
  }

  synchronized void cancelQueuedExact(String checkpoint)throws Exception{
    requireStorage();
    if(checkpoint.equals(state.optString("last_checkpoint",""))&&
      ("queued".equals(state.optString("state"))||
        ("paused".equals(state.optString("state"))&&"queued".equals(state.optString("paused_previous_state")))))cancel();
  }
  synchronized JSONObject cancel() throws Exception {
    requireStorage();
    String current=state.optString("state");
    String effective="paused".equals(current)?state.optString("paused_previous_state"):current;
    if("dispatching".equals(effective)||"submitted_unverified".equals(effective)||
       ("requires_manual_review".equals(effective)&&state.optBoolean("uncertain_send",true)))
      throw new IllegalStateException("A send may already have happened; inspect before cancelling");
    if("queued".equals(current)||"failed".equals(current)||"requires_manual_review".equals(current)||
       ("paused".equals(current)&&"queued".equals(state.optString("paused_previous_state")))){
      state.remove("pending");
      state.put("state",state.optBoolean("enabled")?"cancelled":"paused");
      if(!state.optBoolean("enabled"))state.put("paused_previous_state","cancelled");
      persist();
    }
    return new JSONObject().put("ok",true).put("state",state.optString("state"));
  }
  synchronized JSONObject recover() throws Exception {
    requireStorage();
    // A previous dispatch might have sent the message before a crash; NEVER replay it.
    if ("dispatching".equals(state.optString("state"))) {
      state.put("state", "requires_manual_review").put("uncertain_send",true);
      persist();
    }
    return status();
  }
}
