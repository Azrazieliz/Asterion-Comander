package com.asterion.control;
import org.json.*;import java.nio.charset.StandardCharsets;
/** A personally approved replay of a locally invented skill; no catalog,
 * paired worker, network, export or promotion to the active intelligence.
 * The activated task never contains the capsule itself or blind table bytes. */
final class ControlPrivateLabSkill{
 static final String OPERATION="cognition.integration.private_lab_skill.work",AUTHORITY="asterion.control.owner-reviewed-private-lab-skill/1";
 private ControlPrivateLabSkill(){}
 static final String HISTORY_KIND="frozen-interaction-mechanism";
 private static final String HISTORY_SCHEMA="asterion.control.frozen-hidden-interaction-assessment/1";
 private record Origin(JSONObject choice,String raw,JSONObject original){}
 static boolean interaction(JSONObject choice){return HISTORY_KIND.equals(choice.opt("skillKind"));}
 private static boolean same(JSONObject a,JSONObject b)throws Exception{return a!=null&&b!=null&&ControlCognitiveTasks.requestSha256(a).equals(ControlCognitiveTasks.requestSha256(b));}
 private static boolean currentOriginals(JSONObject original,JSONObject v)throws Exception{
  return ControlCognitiveTasks.requestSha256(new JSONObject().put("originals",new JSONArray().put(original.getJSONObject("construction")).put(original.getJSONObject("blind")))).equals(ControlCognitiveTasks.requestSha256(new JSONObject().put("originals",v.getJSONArray("exactOriginals"))));
 }
 /** Reuse the program Control itself froze before seeing blind outcomes. Do
  * not turn the recorded outputs into a prediction table or retrain on them. */
 private static Origin historyOrigin(String id,String project,JSONObject original,JSONObject v)throws Exception{
  if(!HISTORY_SCHEMA.equals(v.opt("schema"))||!Boolean.FALSE.equals(v.opt("blindOutcomesUsedToSelectOrFitMechanism"))||!Boolean.TRUE.equals(v.opt("actualProgramInvocationsIndependentOfBlindOutputs"))||!Boolean.FALSE.equals(v.opt("automaticSkillAdmission")))throw new SecurityException("Independent frozen interaction experiment required");
  JSONObject program=v.getJSONObject("frozenProgram"),architecture=v.getJSONObject("inferredArchitecture");String programPin=v.getString("programDigest");
  if(!"asterion.program/1".equals(program.opt("schema"))||!NexusLibraryProtocol.sha(programPin))throw new SecurityException("Exact frozen native program required");
  JSONArray perHistory=v.getJSONArray("perHistory");String executionPin=null;long matches=0,mismatches=0;
  if(perHistory.length()==0||perHistory.length()!=v.getInt("blindHistoryCount"))throw new SecurityException("Missing blind execution receipts");
  for(int i=0;i<perHistory.length();i++){
   JSONObject row=perHistory.getJSONObject(i),receipt=row.getJSONObject("nativeReceipt");String pin=receipt.getString("sourceProgramDigest");
   JSONArray observed=row.getJSONArray("observations"),predicted=row.getJSONArray("predicted");if(observed.length()!=predicted.length()||row.getInt("agreements")<0||row.getInt("disagreements")<0||row.getInt("agreements")+row.getInt("disagreements")!=observed.length()||!NexusLibraryProtocol.sha(pin)||!NexusLibraryProtocol.sha(receipt.optString("inputDigest"))||receipt.optInt("remainingFrames",-1)!=0||executionPin!=null&&!executionPin.equals(pin))throw new SecurityException("Inconsistent original native execution receipts");
   executionPin=pin;matches+=row.getInt("agreements");mismatches+=row.getInt("disagreements");
  }
  if(matches!=v.getLong("agreements")||mismatches!=v.getLong("disagreements"))throw new SecurityException("Original blind result changed");
  JSONObject c=new JSONObject().put("skillKind",HISTORY_KIND).put("project",project).put("labTaskId",id).put("labResultSha256",ControlCognitiveTasks.requestSha256(v)).put("labScopeDigest",original.getString("reviewDigest")).put("skillDigest",programPin).put("artifactSha256",ControlCognitiveTasks.requestSha256(program)).put("executionProgramDigest",executionPin).put("title",original.getString("objective")).put("inferredArchitecture",architecture).put("blindRows",perHistory.length()).put("priorMatches",matches).put("priorMismatches",mismatches);
  return new Origin(c,program.toString(),original);
 }
 static void interactionInputs(JSONObject input)throws Exception{
  JSONArray events=input.optJSONArray("events");if(input.length()!=1||events==null||events.length()==0)throw new IllegalArgumentException("A nonempty array of new event objects is required");
  for(int i=0;i<events.length();i++)if(events.optJSONObject(i)==null)throw new IllegalArgumentException("Each new event must be an object");
 }
 /** Native execution cursors carry the actual program/input, not just status
  * labels. Bind them to this frozen result and exact new user-provided data. */
 static void verifyHistoryCursor(JSONObject checkpoint,JSONObject receipt,JSONObject program,JSONObject input,String executionPin)throws Exception{
  JSONObject state=checkpoint.getJSONObject("state");String inputPin=state.getString("inputDigest");
  if(!same(program,state.optJSONObject("program"))||!same(input,state.optJSONObject("input"))||!executionPin.equals(state.opt("programDigest"))||!NexusLibraryProtocol.sha(inputPin)||receipt!=null&&(!executionPin.equals(receipt.opt("sourceProgramDigest"))||!inputPin.equals(receipt.opt("inputDigest"))))throw new SecurityException("Exact frozen program or new input changed");
 }

 private static Origin origin(ControlCognitiveTasks tasks,ControlCognitiveStore store,String project,String id)throws Exception{
  JSONObject t=tasks.task(id),r=t.getJSONObject("request"),v=t.getJSONObject("result");if(t.optBoolean("workerActive")||t.optBoolean("deletionPending")||!java.util.Set.of("completed","blocked").contains(t.optString("status"))||!Boolean.TRUE.equals(v.opt("complete"))||!ControlMeasurementLabWork.OPERATION.equals(r.opt("operation"))||!ControlMeasurementLabWork.AUTHORITY.equals(r.opt("hostMeasurementLabAuthority"))||!project.equals(r.opt("project"))||!project.equals(v.opt("project"))||!java.util.Set.of("completed-local-blind-experiment","completed-hidden-interaction-experiment").contains(v.optString("state"))||!Boolean.FALSE.equals(v.opt("publicationAuthorized"))||!Boolean.FALSE.equals(v.opt("automaticSkillAdmission"))||!Boolean.FALSE.equals(v.opt("externalEffectsAuthorized"))||t.optBoolean("revoked")||t.optBoolean("hidden")||t.optBoolean("withheld")||t.optBoolean("deleted"))throw new SecurityException("an exact completed local laboratory result is required");
  JSONObject original=r.getJSONObject("reviewedLab");ControlMeasurementLabWork.current(store,original);if(!original.getString("objective").equals(v.opt("originalObjective"))||!currentOriginals(original,v))throw new SecurityException("laboratory original provenance changed");
  if("completed-hidden-interaction-experiment".equals(v.opt("state")))return historyOrigin(id,project,original,v);
  String raw=v.getString("frozenCapsuleJson");JSONObject cap=new JSONObject(raw),body=cap.getJSONObject("body");String sha=NexusLibraryProtocol.hash(raw.getBytes(StandardCharsets.UTF_8));if(!sha.equals(v.opt("frozenSha256"))||!cap.getString("digest").equals(v.opt("skillDigest"))||!Boolean.TRUE.equals(body.opt("portableStandaloneExecution"))||!Boolean.FALSE.equals(body.opt("externalEffectsAuthorized"))||!Boolean.FALSE.equals(body.opt("ambientCapabilitiesAllowed"))||!Boolean.FALSE.equals(body.opt("publicationAuthorized")))throw new SecurityException("frozen local skill changed or requires unreviewed external capabilities");
  JSONObject c=new JSONObject().put("project",project).put("labTaskId",id).put("labResultSha256",ControlCognitiveTasks.requestSha256(v)).put("labScopeDigest",original.getString("reviewDigest")).put("artifactSha256",sha).put("skillDigest",cap.getString("digest")).put("title",original.getString("objective")).put("externalInputShape",body.getJSONObject("externalInputShape")).put("types",v.getJSONObject("types")).put("predictorUnits",v.optJSONArray("predictorUnits")).put("responseUnit",v.optJSONObject("responseUnit")).put("observedConstructionRanges",v.optJSONArray("observedConstructionRanges")).put("blindRows",v.getInt("blindRows")).put("measuredRMSE",v.getDouble("rootMeanSquareError"));return new Origin(c,raw,original);
 }
 /** A portable capsule is a native-generated file, not the Work report
  * containing it. Export its original UTF-8 bytes; reserializing the parsed
  * capsule changes numerical token identity and can invalidate its digest. */
 static boolean portableExportSupported(JSONObject result){return result!=null&&"asterion.control.frozen-skill-blind-measured-assessment/1".equals(result.opt("schema"))&&"completed-local-blind-experiment".equals(result.opt("state"))&&Boolean.FALSE.equals(result.opt("publicationAuthorized"))&&Boolean.FALSE.equals(result.opt("externalEffectsAuthorized"))&&Boolean.FALSE.equals(result.opt("automaticSkillAdmission"))&&result.opt("frozenCapsuleJson") instanceof String raw&&!raw.isEmpty()&&NexusLibraryProtocol.sha(result.optString("frozenSha256"));}
 static byte[] portableBytes(String raw,String expectedSha)throws Exception{
  if(raw==null||raw.isEmpty()||!NexusLibraryProtocol.sha(expectedSha))throw new SecurityException("Exact portable capsule identity required");
  byte[] bytes=raw.getBytes(StandardCharsets.UTF_8);if(!expectedSha.equals(NexusLibraryProtocol.hash(bytes))){java.util.Arrays.fill(bytes,(byte)0);throw new SecurityException("Portable capsule bytes changed");}return bytes;
 }
 private static Origin portableOrigin(ControlCognitiveTasks tasks,ControlCognitiveStore store,String id,String resultPin,String artifactPin)throws Exception{
  JSONObject task=tasks.task(id),result=task.getJSONObject("result"),request=task.getJSONObject("request");
  if(!portableExportSupported(result)||!task.optString("requestedControl").isEmpty()||!resultPin.equals(ControlCognitiveTasks.requestSha256(result)))throw new SecurityException("The selected completed portable Lab result is no longer available");
  Origin o=origin(tasks,store,request.getString("project"),id);
  if(interaction(o.choice)||!resultPin.equals(o.choice.opt("labResultSha256"))||artifactPin!=null&&!artifactPin.equals(o.choice.opt("artifactSha256")))throw new SecurityException("The exact selected native capsule or original sources changed");return o;
 }
 static JSONObject portableExport(ControlCognitiveTasks tasks,ControlCognitiveStore store,String id,String resultPin,ControlNativeCognition.Kernel call)throws Exception{
  Origin o=portableOrigin(tasks,store,id,resultPin,null);String artifact=o.choice.getString("artifactSha256"),skill=o.choice.getString("skillDigest");
  // Inspect the exact native JSON carrier, not Android's re-encoded numbers.
  JSONObject inspected=call.call(new JSONObject().put("operation","cognition.integration.native_skill.exact_transport").put("mode","inspect").put("skillDigest",skill).put("capsuleJson",o.raw).put("artifactSha256",artifact));
  if(!"valid-portable-native-computation-skill".equals(inspected.opt("state"))||!skill.equals(inspected.opt("skillDigest"))||!Boolean.FALSE.equals(inspected.opt("externalEffectsAuthorized")))throw new SecurityException("Exact portable capsule native inspection unavailable");
  Origin current=portableOrigin(tasks,store,id,resultPin,artifact);
  return new JSONObject().put("schema","asterion.control.private-portable-skill-export/1").put("rawCapsuleJson",current.raw).put("artifactSha256",artifact).put("skillDigest",skill).put("title",current.choice.getString("title")).put("filename","Control-skill-"+skill.substring(0,12)+".json").put("nativeCapsuleInspectionEstablished",true).put("publicationAuthorized",false).put("externalEffectsAuthorized",false);
 }
 static void verifyPortableOrigin(ControlCognitiveTasks tasks,ControlCognitiveStore store,String id,String resultPin,String artifactPin)throws Exception{portableOrigin(tasks,store,id,resultPin,artifactPin);}
 /** This export is local-only, not a transfer to a cloud SAF provider.
  * The picker also requests LOCAL_ONLY; these known system document
  * providers are the independently identifiable device-storage destinations. */
 static boolean portableLocalDestination(String scheme,String authority){return "content".equals(scheme)&&( "com.android.externalstorage.documents".equals(authority)||"com.android.providers.downloads.documents".equals(authority));}
 static JSONArray choices(ControlCognitiveTasks tasks,ControlCognitiveStore store,String project)throws Exception{
  JSONArray rows=tasks.snapshot().getJSONArray("tasks"),out=new JSONArray();for(int i=0;i<rows.length();i++){JSONObject t=rows.getJSONObject(i),r=t.optJSONObject("request");if(r==null||!project.equals(r.opt("project"))||!ControlMeasurementLabWork.OPERATION.equals(r.opt("operation"))||!t.has("result"))continue;try{out.put(origin(tasks,store,project,t.getString("id")).choice);}catch(SecurityException|JSONException changed){/* revoked/deleted or incomplete origin */}}return out;
 }
 static JSONObject prepare(ControlCognitiveTasks tasks,ControlCognitiveStore store,String project,JSONObject selected,JSONObject inputs)throws Exception{
  Origin o=origin(tasks,store,project,selected.getString("labTaskId"));if(!ControlCognitiveTasks.requestSha256(o.choice).equals(ControlCognitiveTasks.requestSha256(selected)))throw new SecurityException("selected local skill or original changed");
  if(interaction(o.choice))interactionInputs(inputs);else ControlLocalSkillTypes.typed(inputs,o.choice.getJSONObject("externalInputShape"),0);JSONObject s=new JSONObject().put("schema","asterion.control.reviewed-private-measurement-skill/1").put("project",project).put("selected",o.choice).put("inputs",inputs).put("inputSha256",ControlCognitiveTasks.requestSha256(inputs)).put("externalEffectsAuthorized",false).put("publicationAuthorized",false);return s.put("scopeDigest",ControlCognitiveTasks.requestSha256(s));
 }
 static JSONObject admit(ControlCognitiveTasks tasks,ControlCognitiveStore store,JSONObject s)throws Exception{JSONObject expected=prepare(tasks,store,s.getString("project"),s.getJSONObject("selected"),s.getJSONObject("inputs"));if(!ControlCognitiveTasks.requestSha256(expected).equals(ControlCognitiveTasks.requestSha256(s)))throw new SecurityException("exact local skill review changed");JSONObject origin=tasks.task(s.getJSONObject("selected").getString("labTaskId")).getJSONObject("request");return new JSONObject().put("operation",OPERATION).put("hostPrivateLabSkillAuthority",AUTHORITY).put("project",s.getString("project")).put("reviewedPrivateLabSkill",s).put("sourceDependencies",origin.getJSONArray("sourceDependencies")).put("hostEvidenceTaskDependencies",new JSONArray().put(s.getJSONObject("selected").getString("labTaskId")));}
 private static JSONObject historyQuantum(ControlCognitiveTasks tasks,ControlCognitiveStore store,JSONObject s,JSONObject req,ControlNativeCognition.Kernel call)throws Exception{
  JSONObject c=s.getJSONObject("selected"),input=s.getJSONObject("inputs");Origin origin=origin(tasks,store,s.getString("project"),c.getString("labTaskId"));JSONObject program=new JSONObject(origin.raw);String pin=c.getString("executionProgramDigest");
  if(!c.getString("artifactSha256").equals(ControlCognitiveTasks.requestSha256(program)))throw new SecurityException("Original frozen program artifact changed");
  JSONObject prior=req.optJSONObject("checkpoint"),grant=req.optJSONObject("grant"),q=new JSONObject().put("grant",grant==null?new JSONObject():grant);
  if(prior==null)q.put("operation","cognition.program.run").put("program",program).put("input",input);
  else{if(!"asterion.control.private-interaction-skill-host-cursor/1".equals(prior.opt("schema"))||!s.getString("scopeDigest").equals(prior.opt("scopeDigest")))throw new SecurityException("Original local interaction cursor changed");JSONObject state=prior.getJSONObject("nativeCheckpoint");verifyHistoryCursor(state,null,program,input,pin);q.put("operation","cognition.program.resume").put("checkpoint",state);}
  JSONObject result=call.call(q);admit(tasks,store,s);JSONObject checkpoint=result.getJSONObject("checkpoint"),receipt=result.getJSONObject("receipt");verifyHistoryCursor(checkpoint,receipt,program,input,pin);
  JSONObject out=new JSONObject().put("schema","asterion.control.private-laboratory-skill-result/1").put("skillKind",HISTORY_KIND).put("skillDigest",c.getString("skillDigest")).put("labTaskId",c.getString("labTaskId")).put("inputSha256",s.getString("inputSha256")).put("priorMatches",c.getLong("priorMatches")).put("priorMismatches",c.getLong("priorMismatches")).put("worldMeasurementPerformed",false).put("publicationAuthorized",false).put("externalEffectsAuthorized",false).put("objectiveComplete",false).put("nativeReceipt",receipt);
  if("suspended".equals(result.opt("state")))return out.put("state","suspended").put("complete",false).put("checkpoint",new JSONObject().put("schema","asterion.control.private-interaction-skill-host-cursor/1").put("scopeDigest",s.getString("scopeDigest")).put("nativeCheckpoint",checkpoint)).put("blocker",result.opt("blocker"));
  if("blocked".equals(result.opt("state")))return out.put("state","private-interaction-skill-unresolved").put("complete",true).put("actualNativeExecutionEstablished",false).put("blocker",result.opt("blocker"));
  JSONArray predicted=result.optJSONArray("result");JSONObject slot=checkpoint.getJSONObject("state").getJSONObject("result");
  if(!"completed".equals(result.opt("state"))||!Boolean.TRUE.equals(result.opt("computationComplete"))||receipt.optInt("remainingFrames",-1)!=0||predicted==null||predicted.length()!=input.getJSONArray("events").length()||!"value".equals(slot.opt("state"))||!same(new JSONObject().put("value",predicted),new JSONObject().put("value",slot.getJSONArray("value"))))throw new SecurityException("No exact finished local interaction computation");
  return out.put("state","completed-private-interaction-skill").put("complete",true).put("actualNativeExecutionEstablished",true).put("predictedEvents",predicted).put("newObservationEstablished",false);
 }
 static JSONObject quantum(ControlCognitiveTasks tasks,ControlCognitiveStore store,JSONObject req,ControlNativeCognition.Kernel call)throws Exception{
  JSONObject s=req.getJSONObject("reviewedPrivateLabSkill"),c=s.getJSONObject("selected");if(!OPERATION.equals(req.opt("operation"))||!AUTHORITY.equals(req.opt("hostPrivateLabSkillAuthority"))||!s.getString("project").equals(req.opt("project")))throw new SecurityException("local skill owner input review required");admit(tasks,store,s);if(interaction(c))return historyQuantum(tasks,store,s,req,call);String id="private:"+s.getString("scopeDigest");JSONObject cp=req.optJSONObject("checkpoint");JSONObject q=new JSONObject().put("operation","cognition.integration.native_skill.exact_transport").put("requestId",id).put("skillDigest",c.getString("skillDigest")).put("inputs",s.getJSONObject("inputs")).put("grant",req.optJSONObject("grant")==null?new JSONObject():req.getJSONObject("grant"));
  if(cp==null){Origin o=origin(tasks,store,s.getString("project"),c.getString("labTaskId"));q.put("mode","start").put("capsuleJson",o.raw).put("artifactSha256",c.getString("artifactSha256"));}else{if(!s.getString("scopeDigest").equals(cp.opt("scopeDigest"))||!"asterion.control.private-lab-skill-host-cursor/1".equals(cp.opt("schema")))throw new SecurityException("resumed local skill scope changed");q.put("mode","resume").put("checkpoint",cp.getJSONObject("nativeCheckpoint"));}
  JSONObject r=call.call(q);admit(tasks,store,s);JSONObject out=new JSONObject().put("schema","asterion.control.private-laboratory-skill-result/1").put("skillDigest",c.getString("skillDigest")).put("labTaskId",c.getString("labTaskId")).put("inputSha256",s.getString("inputSha256")).put("worldMeasurementPerformed",false).put("publicationAuthorized",false).put("externalEffectsAuthorized",false).put("objectiveComplete",false);
  if("suspended".equals(r.opt("state")))return out.put("state","suspended").put("complete",false).put("checkpoint",new JSONObject().put("schema","asterion.control.private-lab-skill-host-cursor/1").put("scopeDigest",s.getString("scopeDigest")).put("nativeCheckpoint",r.getJSONObject("checkpoint"))).put("blocker",r.opt("blocker"));
  if(!"completed".equals(r.opt("state"))||!Boolean.TRUE.equals(r.opt("executionEstablished"))||!id.equals(r.opt("requestId"))||!c.getString("skillDigest").equals(r.opt("skillDigest"))||!Boolean.FALSE.equals(r.opt("externalEffectsAuthorized"))||!Boolean.FALSE.equals(r.opt("publicationAuthorized")))throw new SecurityException("No verified local execution result");JSONObject unit=c.optJSONObject("responseUnit");Double inOriginal=null;if(unit!=null){double scale=unit.getDouble("numericScaleToNative"),offset=unit.getDouble("affineOffsetToNative"),predicted=r.getJSONObject("results").getDouble("step1");if(Double.isFinite(scale)&&scale>0&&Double.isFinite(offset)&&Double.isFinite(predicted)){double y=(predicted-offset)/scale;if(Double.isFinite(y))inOriginal=y;}}return out.put("responseOriginalUnits",unit==null?null:unit.optString("declaredUnit")).put("predictionInOriginalUnits",inOriginal).put("state","completed-private-laboratory-skill").put("complete",true).put("results",r.getJSONObject("results")).put("stageReceipts",r.getJSONArray("stageReceipts")).put("priorBlindError",c.getDouble("measuredRMSE"));
 }
}
