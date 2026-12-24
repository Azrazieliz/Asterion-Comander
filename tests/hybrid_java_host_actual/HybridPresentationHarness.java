package com.asterion.control;
import org.json.*;
import java.nio.file.*;
public final class HybridPresentationHarness{
 public static void main(String[] args)throws Exception{
  JSONObject fixture=new JSONObject(Files.readString(Path.of(args[0]))),complete=fixture.getJSONObject("actualFinalHostResult"),suspended=fixture.getJSONObject("actualSuspendedHostResult");
  var done=ControlCognitivePresentation.interaction(complete);var paused=ControlCognitivePresentation.interaction(suspended);
  if(!"completed".equals(done.state())||!done.text().contains("Executed hybrid workflow budget through 3 actual read/native nodes"))throw new AssertionError("actual completion presentation: "+done);
  if(!"unresolved".equals(paused.state())||!paused.text().contains("Resume hybrid workflow budget"))throw new AssertionError("actual suspended presentation: "+paused);
  JSONObject tampered=new JSONObject(complete.toString());tampered.getJSONObject("answers").getJSONObject("execution").getJSONArray("receipts").getJSONObject(0).getJSONObject("receipt").getJSONObject("observation").put("revision","wrong");
  var denied=ControlCognitivePresentation.interaction(tampered);
  if("completed".equals(denied.state())||denied.text().contains("Executed hybrid workflow"))throw new AssertionError("tampered workflow completion presented "+denied);
  System.out.println("actual hybrid completion/suspension presentation and tampered receipt rejection verified");
 }
}
