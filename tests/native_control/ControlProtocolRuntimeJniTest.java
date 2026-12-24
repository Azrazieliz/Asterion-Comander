package com.asterion.control;
import android.content.Context;
import org.json.*;
import java.nio.file.Files;
import java.security.Security;
import java.util.concurrent.TimeUnit;
import java.util.HashSet;

/** Actual Control's durable worker and JNI, with host KeyStore/services only
 * doubled. No real network or external task effect is requested. */
public final class ControlProtocolRuntimeJniTest{
 static int checks=0;
 static void check(boolean yes,String message){checks++;if(!yes)throw new AssertionError(message);}
 static JSONObject trace(String id,String...pairs)throws Exception{
  JSONArray steps=new JSONArray();for(int i=0;i<pairs.length;i+=2)steps.put(new JSONObject().put("event",pairs[i]).put("output",pairs[i+1]));
  return new JSONObject().put("id",id).put("partition","fit").put("steps",steps);
 }
 static JSONObject await(ControlCognitionRuntime runtime,String id,String status)throws Exception{
  long until=System.nanoTime()+TimeUnit.SECONDS.toNanos(35);
  while(System.nanoTime()<until){
   JSONArray rows=runtime.snapshot().getJSONArray("tasks");
   for(int i=0;i<rows.length();i++){
    JSONObject row=rows.getJSONObject(i);if(!id.equals(row.optString("id")))continue;
    String actual=row.optString("status");
    if(status.equals(actual))return row;
    if("failed".equals(actual)||"completed".equals(actual)||"blocked".equals(actual))throw new AssertionError("Unexpected settled state: "+row);
   }
   Thread.sleep(10);
  }throw new AssertionError("Actual native protocol task did not settle: "+id);
 }
 static JSONObject request(String operation)throws Exception{
  return new JSONObject().put("operation",operation).put("project","Protocol original evidence").put("conversation_id","protocol-runtime-original")
   .put("grant",new JSONObject().put("steps",1).put("memoryBytes",64L<<20));
 }
 static String submit(ControlCognitionRuntime runtime,String id,JSONObject request)throws Exception{
  return runtime.submit(new JSONObject().put("id",id).put("objective","Observe native protocol behavior").put("request",request));
 }
 public static void main(String[] args)throws Exception{
  Security.addProvider(new ControlRuntimeNativeJniTest.TestProvider());
  check(NativeControlKernel.available(),"Actual JNI library missing");
  ControlCognitionRuntime runtime=ControlCognitionRuntime.get(new Context(Files.createTempDirectory("control-protocol-runtime-jni-").toFile()));runtime.attach();
  JSONArray original=new JSONArray().put(trace("a","start","run","start","busy","stop","idle","start","run")).put(trace("b","stop","idle","start","run","stop","idle"));
  String inference=submit(runtime,"protocol-infer-actual",request("cognition.induction.protocol_infer").put("traces",original));
  JSONObject inferred=await(runtime,inference,"blocked"),candidate=inferred.getJSONObject("result"),model=candidate.getJSONObject("candidate");
  check("candidate".equals(candidate.optString("state"))&&model.getInt("inferredStates")==2,"Original source protocol not inferred");
  check(!candidate.getBoolean("objectiveComplete")&&!candidate.getBoolean("independentAssessmentEstablished")&&!candidate.getBoolean("externalEffectsAuthorized"),"Candidate not falsely qualified");
  check(inferred.getLong("attempts")>1,"Tiny physical scheduling grants did not exercise durable continuation");
  String pin=model.getString("modelDigest");JSONObject stateModel=model.getJSONObject("model");
  String probes=submit(runtime,"protocol-probes-actual",request("cognition.induction.protocol_probe").put("model",stateModel).put("modelDigest",pin).put("eventSequenceDepth",2));
  JSONObject probeTask=await(runtime,probes,"completed"),questions=probeTask.getJSONObject("result");
  check("generated".equals(questions.optString("state"))&&questions.getBoolean("objectiveComplete"),"Behavior question computation did not complete");
  JSONArray all=questions.getJSONArray("probes");
  check(all.length()==8&&questions.getInt("retainedProbeCount")==8&&questions.getInt("retainedProbePages")==8,"Original generated pages were lost: "+questions);
  check(probeTask.getLong("attempts")>1,"Host did not retain pages across quanta");
  HashSet<String> ids=new HashSet<>();
  for(int i=0;i<all.length();i++){JSONObject q=all.getJSONObject(i);check(ids.add(q.getString("id"))&&q.getBoolean("originalObservationRequired")&&!q.has("expected"),"Question was duplicated or mislabeled as evidence");}
  String replay=submit(runtime,"protocol-replay-actual",request("cognition.induction.protocol_apply").put("model",stateModel).put("modelDigest",pin).put("protocolState",0).put("event","start"));
  JSONObject observed=await(runtime,replay,"completed").getJSONObject("result");
  check(observed.getBoolean("known")&&"run".equals(observed.optString("output"))&&observed.getBoolean("objectiveComplete")&&!observed.getBoolean("externalEffectsAuthorized"),"Native pure model replay is wrong");
  String unknown=submit(runtime,"protocol-unknown-actual",request("cognition.induction.protocol_apply").put("model",stateModel).put("modelDigest",pin).put("protocolState",observed.getInt("protocolState")).put("event","unseen"));
  JSONObject unresolved=await(runtime,unknown,"blocked").getJSONObject("result");
  check(!unresolved.getBoolean("known")&&unresolved.getInt("protocolState")==observed.getInt("protocolState")&&!unresolved.getBoolean("externalEffectsAuthorized"),"Unknown event unexpectedly changed state");
  JSONObject snapshot=runtime.snapshot();ElysiumInitiative.Proposal proposal=ElysiumInitiative.select(snapshot,new JSONObject(),false);
  check(proposal!=null&&inference.equals(proposal.id())&&proposal.current(snapshot),"Elysium did not recognize retained actual candidate");
  check(ElysiumInitiative.select(snapshot,new JSONObject(),true)==null,"Quiet Elysium unexpectedly initiated review");
  String projectTask=submit(runtime,"protocol-project-actual",request("cognition.induction.protocol_project").put("candidate",candidate).put("title","Observed task app").put("originalObjective","Local observed task transition workspace."));
  JSONObject project=await(runtime,projectTask,"blocked").getJSONObject("result");
  JSONArray export=ControlCognitivePresentation.protocolProjectFiles(project);
  check(export!=null&&export.length()==11&&ControlCognitivePresentation.learnedProtocolPreview(project).contains("Android and browser source"),"Actual retained source is not exportable through existing Work review");
  String factorTask=submit(runtime,"protocol-factor-actual",request("cognition.semantic.exact_factor_map").put("domainCardinalities",new JSONArray().put(2).put(3))
      .put("factors",new JSONArray().put(new JSONObject().put("variables",new JSONArray().put(0)).put("logScores",new JSONArray().put(0).put(1)))
      .put(new JSONObject().put("variables",new JSONArray().put(0).put(1)).put("logScores",new JSONArray().put(1).put(JSONObject.NULL).put(3).put(2).put(4).put(0)))));
  JSONObject fact=await(runtime,factorTask,"completed"),factor=fact.getJSONObject("result");
  check(factor.getDouble("logScore")==5.0&&factor.getBoolean("globalMaximumEstablishedForSuppliedFactors")&&fact.getLong("attempts")>1,
      "Actual durable native exact factor task did not resume and resolve");
  check(ControlCognitivePresentation.learnedProtocolPreview(factor).contains("Exact optimum"),"Exact factor result did not have a user-readable preview");
  String logical=submit(runtime,"compositional-actual",request("cognition.semantic.compositional_entailment")
      .put("premises",new JSONArray().put("If (at least 5 workers are available) then (the queue is serviceable).").put("Exactly 7 workers are available."))
      .put("hypothesis","The queue is serviceable."));
  JSONObject deduction=await(runtime,logical,"completed").getJSONObject("result");
  check("entailed".equals(deduction.optString("relation"))&&deduction.getJSONObject("models").isNull("premisesAndNegatedHypothesis")&&!deduction.getBoolean("worldTruthEstablished"),"Actual native Work conditional inference not established: "+deduction);
  check(ControlCognitivePresentation.learnedProtocolPreview(deduction).contains("conclusion follows"),"Work deduction was not presented");
  JSONObject chat=runtime.converse(new JSONObject().put("operation",ControlNativeCognition.OPERATION).put("project","Protocol original evidence")
      .put("conversation_id","compositional-native-chat").put("objectiveId","actual-natural-conditional").put("requestId","actual-natural-conditional").put("language","en")
      .put("text","Given that checkpoint restoration before worker startup; worker startup before publication, does it follow that checkpoint restoration before publication?"),()->false);
  check(chat.getBoolean("objectiveComplete")&&"entailed".equals(chat.getJSONObject("answers").getJSONObject("formalEntailment").optString("relation"))&&
      !chat.getJSONObject("answers").getBoolean("worldFactsAsserted"),"Actual ordinary conversation conditional result not established: "+chat.opt("answers")+" / "+chat.opt("blocker"));
  check(ControlCognitivePresentation.interaction(chat).text().contains("conclusion follows"),"Ordinary Chat did not present scope of deduction");
  System.out.println(new JSONObject().put("checks",checks).put("actualNativeKernel",true).put("durableInferenceQuanta",inferred.getLong("attempts")).put("durableProbeQuanta",probeTask.getLong("attempts")).put("allOriginalQuestionPages",all.length()).put("actualElysiumReviewCandidate",true).put("actualProjectSourceExportEligible",true).put("actualDurableFactorQuanta",fact.getLong("attempts")).put("androidDeviceExecuted",false).put("ok",true));
 }
}
