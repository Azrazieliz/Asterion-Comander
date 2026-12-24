package com.asterion.control;
import org.json.*;
import java.util.*;
import java.nio.file.*;
public final class ControlConversationAntecedentsJniTest{
 static int checks=0;static void check(boolean yes,String message){checks++;if(!yes)throw new AssertionError(message);}
 public static void main(String[] args)throws Exception{
  var messages=List.of(new AssistantConversation.Message("u1","user","Where is Alpha","completed"),new AssistantConversation.Message("a1","assistant","Alpha is in Paris","completed"),new AssistantConversation.Message("u2","user","What about it?","completed"),new AssistantConversation.Message("a2","assistant","","running"));
  check(ControlConversationAntecedents.history(messages,"u2").equals(List.of("","","Where is Alpha","Alpha is in Paris")),"actual exact previous conversation history scope changed");
  List<String> rows=Files.readAllLines(Path.of(args[0]));int shown=0;
  for(int at:new int[]{137,1029,2307,4001,5570}){
   JSONObject row=new JSONObject(rows.get(at));JSONArray raw=row.getJSONArray("history");List<String> history=new ArrayList<>();for(int i=0;i<raw.length();i++)history.add(raw.getString(i));
   String result=ControlConversationAntecedents.possibleReferences(history,row.getString("question"),"en",()->false);
   if(row.getJSONArray("selectedTerms").length()>0){check(result.contains("not a confirmed interpretation"),"actual ordinary chat reference note lost epistemic scope");shown++;}
   else check(result.isEmpty(),"actual chat reference note invented an antecedent");
  }
  check(shown>0,"source held examples did not exercise the ordinary chat note");
  int correlated=0;
  for(int at=0;at<rows.size();at+=Math.max(1,rows.size()/32)){
   JSONObject row=new JSONObject(rows.get(at));JSONArray raw=row.getJSONArray("history");List<String> history=new ArrayList<>();for(int i=0;i<raw.length();i++)history.add(raw.getString(i));
   String result=ControlConversationAntecedents.possibleReferences(history,row.getString("question"),"en",()->false);
   if(result.contains("Possible earlier-context edit")){check(result.contains("not applied")&&result.contains("not a confirmed interpretation"),"actual copy edit was represented as settled understanding");correlated++;}
  }
  check(correlated>0,"deterministic held sample did not exercise an independently corroborated source edit");

  check(ControlConversationAntecedents.possibleReferences(List.of("",""),"What did they mean?","en",()->false).isEmpty(),"empty original history must not invent a reference");
  boolean stopped=false;try{ControlConversationAntecedents.possibleReferences(List.of("","","a","b"),"What?","en",()->true);}catch(InterruptedException expected){stopped=true;}check(stopped,"owner cancellation ignored");
  System.out.println(new JSONObject().put("checks",checks).put("actualNativeKernel",true).put("ordinaryConversationHypothesesShown",shown).put("corroboratedUnappliedCopyEdits",correlated).put("hostConversationRecordStub",true).put("androidDeviceExecuted",false).put("ok",true));
 }
}
