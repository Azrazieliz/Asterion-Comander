package com.asterion.control;
import org.json.*;
import java.util.*;
import java.nio.file.*;
public final class ControlContextReferenceJniTest {
 static int checks=0;
 static void check(boolean yes,String message){checks++;if(!yes)throw new AssertionError(message);}
 public static void main(String[] args)throws Exception{
  boolean ordinary=args.length>1&&Boolean.parseBoolean(args[1]);List<String> rows=Files.readAllLines(Path.of(args[0]));int[] exact={0,137,1029,2307,4001,5570};
  for(int at:exact){
   JSONObject row=new JSONObject(rows.get(at));JSONObject result=NativeControlKernel.call(new JSONObject().put("operation","cognition.language.context_reference").put("history",row.getJSONArray("history")).put("question",row.getString("question")).put("grant",new JSONObject().put("memoryBytes",64L<<20)));
   Set<String> wanted=new TreeSet<>(),actual=new TreeSet<>();JSONArray terms=row.getJSONArray("selectedTerms");for(int i=0;i<terms.length();i++)wanted.add(terms.getString(i));
   JSONArray candidates=result.getJSONArray("candidateAntecedentTerms");for(int i=0;i<candidates.length();i++)actual.add(candidates.getJSONObject(i).getString("term"));
   check(wanted.equals(actual),"actual original source native contextual selection changed");
   check(result.getInt("allCandidateTermCount")==row.getJSONObject("expectedScores").length(),"actual candidate term count changed");
   check(result.getBoolean("ordinaryConversationProfile")==ordinary,"native profile did not follow actual original context role");
   check(result.getBoolean("originalSourceTermsOnly")&&!result.getBoolean("exactQuestionRewriteEstablished")&&!result.getBoolean("generalComprehensionQualified")&&!result.getBoolean("externalModel"),"contextual hypotheses misrepresented as confirmed interpretation");
  }
  System.out.println(new JSONObject().put("checks",checks).put("exactOriginalHeldQuestions",exact.length).put("actualNativeKernel",true).put("androidDeviceExecuted",false).put("ok",true));
 }
}
