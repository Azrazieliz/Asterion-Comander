package com.asterion.control;
import org.json.*;
import java.util.*;

/** Resolves only actual, settled project Work and live reviewed bytes. An answer
 * to a native question is a public observation, never a private source edit. */
final class ControlSourceQuestions {
 static final String P="cognition.engineering.self.source_algorithm.", ANSWER=P+"repair_after_observation",COMPARE=P+"evaluate_open_public_question";
 static boolean op(String s){return ANSWER.equals(s)||COMPARE.equals(s);}
 static void validate(JSONObject q)throws Exception {
  for(String k:List.of("hostPublicObservations","hostPendingQuestion","actualPriorDiagnosis","questionChain","repairReceipt","referenceEntry"))if(q.has(k))throw new SecurityException("public_question_evidence_resolved_only_by_host");
  if(op(q.optString("operation"))){
   String id=q.getString("diagnosisTaskId"),pin=q.getString("diagnosisDigest");if(id.isBlank()||!pin.matches("[0-9a-f]{64}"))throw new SecurityException("exact_original_diagnosis_required");
   if(COMPARE.equals(q.opt("operation"))){q.getJSONObject("referenceSnapshot");if(q.has("observedResult")||!Boolean.TRUE.equals(q.opt("useReviewedPublicReference")))throw new SecurityException("reviewed_reference_only_for_source_answer");}
   else if(!q.has("observedResult")||q.has("referenceSnapshot")||!Boolean.TRUE.equals(q.opt("confirmPublicObservation")))throw new SecurityException("owner_reviewed_public_answer_required");
  }
 }
 static JSONObject settled(ControlSourceCompetence.WorkReceipt w,String project,String id)throws Exception{
  JSONObject t=w.task(id),q=t.getJSONObject("request"),r=t.getJSONObject("result");String op=q.getString("operation");
  if(!project.equals(q.opt("project"))||!q.optString("conversation_id","").isEmpty()||!Boolean.TRUE.equals(q.opt("sourceCompetenceOwnerAdmitted"))||!Set.of("completed","blocked").contains(t.optString("status"))||t.optBoolean("workerActive")||t.optBoolean("deletionPending")||!t.optString("requestedControl","").isEmpty()||t.optString("operation").startsWith("revoked")||!(op(op)||ControlSourceCompetence.LAW_REPAIR.equals(op)||ControlSourceCompetence.LAW_DIAGNOSE.equals(op))||!Boolean.FALSE.equals(r.opt("publicationAuthorized"))||!Boolean.FALSE.equals(r.opt("productionActivationAuthorized")))throw new SecurityException("live_owner_reviewed_native_public_diagnosis_required");
  return r;
 }
 static JSONObject diagnosis(JSONObject r)throws Exception {if("asterion.control.owner-reviewed-project-repair/1".equals(r.opt("schema")))r=r.getJSONObject("actualSourceGroundedResult");if(!"asterion.control.source-evidence-minimal-executable-repair/1".equals(r.opt("schema")))throw new SecurityException("not_a_native_executable_public_diagnosis");return r;}
 static void prepare(ControlCognitiveStore store,ControlSourceCompetence.WorkReceipt work,String project,JSONObject q,String lawPin,TreeMap<String,JSONObject> taskPins,TreeSet<String> needed)throws Exception{
  JSONObject snapshot=q.getJSONObject("snapshot");String source=ControlSourceCompetence.identity(snapshot);String id=q.getString("diagnosisTaskId"),expected=q.getString("diagnosisDigest");Set<String> seen=new HashSet<>();Set<String> sources=new TreeSet<>();JSONObject prior=null;
  while(true){if(!seen.add(id)||seen.size()>32)throw new SecurityException("public_diagnosis_ancestry_extent");JSONObject t=work.task(id),old=t.getJSONObject("request"),r=settled(work,project,id);if(!expected.equals(ControlSourceCompetence.identity(r))||!source.equals(ControlSourceCompetence.identity(old.getJSONObject("snapshot")))||!lawPin.equals(r.opt("workingSourceLawDigest")))throw new SecurityException("public_diagnosis_original_snapshot_law_or_receipt_changed");
   if(prior==null)prior=diagnosis(r);taskPins.put(id,new JSONObject().put("id",id).put("kind","publicQuestion").put("resultDigest",expected));JSONArray pins=old.getJSONArray("workingLawSourcePins");TreeMap<String,JSONObject> m=new TreeMap<>();for(int i=0;i<pins.length();i++){JSONObject p=pins.getJSONObject(i);m.put(p.getString("id"),p);sources.add(p.getString("sha256"));}ControlSourceCompetence.verifySourcePins(store,project,m,null);
   if(!op(old.optString("operation")))break;id=old.getString("diagnosisTaskId");expected=old.getString("diagnosisDigest");
  }
  JSONArray pending=prior.getJSONArray("nativeDerivedPublicCounterfactualsAcrossAllFittingPrograms");JSONObject choice=null;long score=-1;for(int i=0;i<pending.length();i++){JSONObject row=pending.getJSONObject(i);JSONArray outcomes=row.getJSONArray("possibleVisibleResultsAcrossAllRequirementsConsistentRepairs");if(outcomes.length()<2||!row.getBoolean("expectedResultNotAssertedByControl"))continue;long sum=0,max=0;for(int j=0;j<outcomes.length();j++){long n=outcomes.getJSONObject(j).getLong("numberOfFittingPrograms");sum=Math.addExact(sum,n);max=Math.max(max,n);}if(sum-max>score){choice=row;score=sum-max;}}
  if(choice==null)throw new SecurityException("no_open_discriminating_public_question");q.put("hostPendingQuestion",choice);JSONArray rows=prior.optJSONArray("resolvedPublicObservations");q.put("hostPublicObservations",rows==null?new JSONArray():new JSONArray(rows.toString()));
  if(COMPARE.equals(q.opt("operation"))){TreeSet<String> hashes=new TreeSet<>();ControlSourceCompetence.sourceFileHashes(q.getJSONObject("referenceSnapshot"),hashes);if(!Collections.disjoint(sources,hashes))throw new SecurityException("repeated_original_or_reference_bytes_in_diagnosis_ancestry");needed.addAll(hashes);}
 }
 static void verify(ControlCognitiveStore store,ControlSourceCompetence.WorkReceipt work,String project,JSONObject pin)throws Exception{
  String id=pin.getString("id");if(!ControlSourceCompetence.identity(settled(work,project,id)).equals(pin.getString("resultDigest")))throw new SecurityException("public_question_ancestor_changed");JSONArray rows=work.task(id).getJSONObject("request").getJSONArray("workingLawSourcePins");TreeMap<String,JSONObject> m=new TreeMap<>();for(int i=0;i<rows.length();i++){JSONObject p=rows.getJSONObject(i);m.put(p.getString("id"),p);}ControlSourceCompetence.verifySourcePins(store,project,m,null);
  JSONObject r=settled(work,project,id),law=store.scopedHostPropertyRecords(project,ControlSourceCompetence.LAW_PREDICATE).getJSONObject(r.getString("workingSourceLawRecordId"));if(!law.optBoolean("active",true)||!ControlSourceCompetence.LAW_SCHEMA.equals(law.opt("native_origin")))throw new SecurityException("withdrawn_original_source_laws");
  JSONObject lv=law.getJSONObject("value");if(!r.getString("workingSourceLawDigest").equals(lv.getJSONObject("retainedWorkingSourceLaws").getString("digest")))throw new SecurityException("reviewed_original_law_changed");rows=lv.getJSONArray("sourcePins");m.clear();for(int i=0;i<rows.length();i++){JSONObject p=rows.getJSONObject(i);m.put(p.getString("id"),p);}ControlSourceCompetence.verifySourcePins(store,project,m,null);
 }
}
