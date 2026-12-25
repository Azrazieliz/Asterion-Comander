package com.asterion.control;
import org.json.*;
/** Private, two-original laboratory. During construction only the selected
 * construction text reaches the native child. The blind original can reach
 * it only after the frozen executable has been committed to a durable cursor. */
final class ControlMeasurementLabWork {
 static final String OPERATION="cognition.integration.original_measurement_lab.work",AUTHORITY="asterion.control.owner-reviewed-measurement-lab/1";
 private ControlMeasurementLabWork(){}
 static JSONObject prepare(ControlCognitiveStore store,String project,JSONObject train,JSONObject blind,String objective,boolean declared)throws Exception{
  if(project==null||project.isBlank()||objective==null||objective.isBlank()||objective.length()>16384||!declared)throw new IllegalArgumentException("Need an original objective and explicit independent-source declaration");
  JSONObject a=ControlDocumentObjectiveWork.scope(store,train,project),b=ControlDocumentObjectiveWork.scope(store,blind,project);
  if(a.getString("sourceRoot").equals(b.opt("sourceRoot"))||a.getString("sourceSha256").equals(b.opt("sourceSha256")))throw new SecurityException("Select distinct construction and blind assessment originals");
  JSONObject s=new JSONObject().put("schema","asterion.control.original-measurement-study/1").put("project",project).put("objective",objective).put("construction",a).put("blind",b).put("rowIndependenceDeclaredByOwner",true).put("additionalReadsAuthorized",false).put("externalEffectsAuthorized",false).put("publicationAuthorized",false);return s.put("reviewDigest",ControlCognitiveTasks.requestSha256(s));
 }
 static void current(ControlCognitiveStore store,JSONObject s)throws Exception{JSONObject expected=prepare(store,s.getString("project"),s.getJSONObject("construction"),s.getJSONObject("blind"),s.getString("objective"),Boolean.TRUE.equals(s.opt("rowIndependenceDeclaredByOwner")));if(!ControlCognitiveTasks.requestSha256(expected).equals(ControlCognitiveTasks.requestSha256(s)))throw new SecurityException("Exact local laboratory scope revoked or changed");}
 static JSONObject admit(ControlCognitiveStore store,JSONObject s)throws Exception{current(store,s);return new JSONObject().put("operation",OPERATION).put("hostMeasurementLabAuthority",AUTHORITY).put("project",s.getString("project")).put("reviewedLab",s).put("sourceDependencies",new JSONArray().put(s.getJSONObject("construction").getString("sourceRoot")).put(s.getJSONObject("blind").getString("sourceRoot")));}
 static JSONObject quantum(ControlCognitiveStore store,JSONObject req,ControlNativeCognition.Kernel call)throws Exception{
  JSONObject s=req.getJSONObject("reviewedLab");if(!OPERATION.equals(req.opt("operation"))||!AUTHORITY.equals(req.opt("hostMeasurementLabAuthority"))||!s.getString("project").equals(req.opt("project")))throw new SecurityException("Owner-reviewed local experiment required");current(store,s);
  JSONObject saved=req.optJSONObject("checkpoint"),q=new JSONObject().put("operation","cognition.integration.local_lab.step").put("reviewedLab",s);String role="construction";
  if(saved!=null){if(!"asterion.control.original-experiment-host-cursor/1".equals(saved.opt("schema"))||!s.getString("reviewDigest").equals(saved.opt("reviewDigest")))throw new SecurityException("Original experiment cursor changed");role=saved.getString("nextOriginal");if(!"blind".equals(role)&&!"none".equals(role))throw new SecurityException("Cannot reopen training material during blind assessment");q.put("checkpoint",saved.getJSONObject("nativeCheckpoint"));}
  if(!"none".equals(role)){JSONObject scope=s.getJSONObject(role),source=store.sourceSnapshot(scope.getString("sourceRoot"));String text=source.getString("text");if(!scope.getString("sourceRevision").equals(source.opt("revision"))||!scope.getString("sourceSha256").equals(NexusLibraryProtocol.hash(text.getBytes(java.nio.charset.StandardCharsets.UTF_8))))throw new SecurityException("Original experimental table changed");q.put("sourceRole",role).put("original",new JSONObject().put("sourceRoot",scope.getString("sourceRoot")).put("sourceRevision",scope.getString("sourceRevision")).put("text",text));}
  JSONObject grant=req.optJSONObject("grant");if(grant==null)grant=new JSONObject();JSONObject result=call.call(q.put("grant",grant));current(store,s);
  if(!Boolean.FALSE.equals(result.opt("externalEffectsAuthorized")))throw new SecurityException("Unexpected lab result");
  if("suspended".equals(result.opt("state"))){String next=result.getString("nextOriginal");if((saved==null&&!"blind".equals(next))||(saved!=null&&!"none".equals(next)))throw new SecurityException("Unexpected laboratory data request");return new JSONObject().put("state","suspended").put("complete",false).put("checkpoint",new JSONObject().put("schema","asterion.control.original-experiment-host-cursor/1").put("reviewDigest",s.getString("reviewDigest")).put("nextOriginal",next).put("nativeCheckpoint",result.getJSONObject("checkpoint"))).put("externalEffectsAuthorized",false);}
  if("laboratory-unresolved".equals(result.opt("state")))return result.put("complete",true).put("objectiveComplete",false);
  if(!"completed-local-blind-experiment".equals(result.opt("state"))||!s.getString("objective").equals(result.opt("originalObjective"))||result.optBoolean("automaticSkillAdmission",true)||result.optBoolean("publicationAuthorized",true))throw new SecurityException("Unverified original experiment result");return result.put("complete",true).put("objectiveComplete",false);
 }
}
