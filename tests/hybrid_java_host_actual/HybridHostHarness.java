package com.asterion.control;
import org.json.*;
import java.nio.file.*;
import java.io.*;
public final class HybridHostHarness {
 static final JSONObject GRANT=new JSONObject().put("memoryBytes",768L<<20).put("work",50000).put("transitions",20).put("steps",50000);
 static Process nativeProcess;static BufferedReader nativeRead;static BufferedWriter nativeWrite;
 static void restart()throws Exception{
  if(nativeProcess!=null){nativeWrite.close();nativeProcess.waitFor();}
  nativeProcess=new ProcessBuilder(System.getProperty("control.kernel"),"--host-continuation").start();
  nativeRead=new BufferedReader(new InputStreamReader(nativeProcess.getInputStream()));nativeWrite=new BufferedWriter(new OutputStreamWriter(nativeProcess.getOutputStream()));
 }
 static JSONObject call(JSONObject request)throws Exception{
  nativeWrite.write(request.toString());nativeWrite.newLine();nativeWrite.flush();JSONObject reply=new JSONObject(nativeRead.readLine());
  if(!reply.getBoolean("ok"))throw new IllegalStateException(reply.toString());return reply.getJSONObject("result");
 }
 static JSONObject resumePlan(JSONObject context,int n)throws Exception{
  JSONObject q=new JSONObject().put("operation","cognition.interact").put("text","Resume hybrid workflow budget").put("sourceId","utterance:fixture-resume-"+n)
   .put("language","en").put("objectiveAnalysisAuthorized",true).put("grant",GRANT);
  for(String field:new String[]{"knowledge","discourse","nativeLearning","selfModel"})if(context.has(field))q.put(field,context.get(field));
  for(int i=0;i<100;i++){JSONObject result=call(q);if(!"suspended".equals(result.optString("state"))&&!"in_progress".equals(result.optString("state")))return result;q=new JSONObject().put("operation","cognition.interact").put("checkpoint",result.getJSONObject("checkpoint")).put("grant",GRANT);}
  throw new IllegalStateException("resume plan not settled");
 }
 public static void main(String[] args)throws Exception{
  JSONObject fixture=new JSONObject(Files.readString(Path.of(args[0]))),owner=fixture.getJSONObject("owner"),result=fixture.getJSONObject("actualNativeRunResult");
  restart();boolean denied=false;
  try{ControlHybridWorkflow.run(new android.content.Context(),new JSONObject(owner.toString()).put("text","Run hybrid workflow wrong"),new JSONObject(result.toString()),HybridHostHarness::call);throw new AssertionError("incorrect owner request admitted");}
  catch(SecurityException expected){denied=true;}
  JSONObject state=ControlHybridWorkflow.run(new android.content.Context(),owner,result,HybridHostHarness::call);
  int resumes=0;boolean actuallySuspended=false;JSONObject firstSuspended=null;
  while("hybrid-workflow-suspended".equals(state.getJSONObject("answers").opt("status"))){
   actuallySuspended=true;if(firstSuspended==null)firstSuspended=new JSONObject(state.toString());restart();JSONObject resumed=resumePlan(state.getJSONObject("context"),++resumes);
   if(!"awaiting-action".equals(resumed.opt("state")))throw new AssertionError("actual native resume plan unavailable");
   state=ControlHybridWorkflow.run(new android.content.Context(),new JSONObject(owner.toString()).put("text","Resume hybrid workflow budget"),resumed,HybridHostHarness::call);
   if(resumes>20)throw new AssertionError("native flow did not finish");
  }
  JSONObject execution=state.getJSONObject("answers").getJSONObject("execution"),outputs=execution.getJSONObject("outputs");
  if(!"hybrid-workflow-executed".equals(state.getJSONObject("answers").opt("status"))||!state.getBoolean("objectiveComplete")||outputs.getJSONObject("list-budget").getJSONArray("items").length()!=22||!actuallySuspended||!denied||ControlIntegrationServices.reads!=2)
    throw new AssertionError("actual Java host flow "+state.optString("answer"));
  JSONObject report=new JSONObject().put("actualProductionJavaActionHostUsed",true).put("actualNativeRunAndResumePlans",true).put("actualPairedWorkerServiceFixture",true)
   .put("actualReadCount",ControlIntegrationServices.reads).put("wrongOwnerRequestRejected",denied).put("actualSuspendedAndResumed",actuallySuspended)
   .put("freshNativeProcessResumeCount",resumes).put("execution",execution).put("actualFinalHostResult",state).put("actualSuspendedHostResult",firstSuspended).put("externalEffectsAuthorized",false).put("physicalAndroidExecution",false);
  Files.writeString(Path.of(args[1]),report.toString(2));nativeWrite.close();nativeProcess.waitFor();ControlIntegrationServices.close();System.out.println("actual ControlHybridWorkflow Java host invoked exact native run/resume and two real isolated worker reads");
 }
}
