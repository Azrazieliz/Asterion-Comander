package com.asterion.control;
import org.json.*;
import java.util.*;
import java.nio.file.*;
/** Exact independently computed frozen model selections through real JNI. */
public final class ControlContextCopyEditJniTest{
 static int checks=0;static void check(boolean yes,String message){checks++;if(!yes)throw new AssertionError(message);}
 public static void main(String[] args)throws Exception{
  String path=System.getenv("CONTROL_JNI_CONTEXT_COPY_PARITY");if(path==null)throw new IllegalArgumentException("exact original source parity path required");
  List<String> rows=Files.readAllLines(Path.of(path));int compared=0,sourceSpans=0;
  for(int at=0;at<rows.size();at+=Math.max(1,rows.size()/24)){
   JSONObject row=new JSONObject(rows.get(at));JSONObject result=NativeControlKernel.call(new JSONObject().put("operation","cognition.language.context_copy_edit")
    .put("history",row.getJSONArray("history")).put("question",row.getString("question")).put("grant",new JSONObject().put("memoryBytes",64L<<20)));
   check("asterion.control.original-source-copy-edit-hypothesis/1".equals(result.optString("schema")),"native copy model unavailable");
   check(result.getJSONArray("normalizedHypothesisTokens").toString().equals(row.getJSONArray("expected").toString()),"actual JNI frozen source prediction differed");
   check(!result.getBoolean("confirmedMeaning")&&!result.getBoolean("autoApplyAuthorized")&&result.getBoolean("exactSourceCopyOnly")&&!result.getBoolean("externalModel"),"source hypothesis authority changed");
   JSONObject edit=result.optJSONObject("questionEdit"),span=edit==null?null:edit.optJSONObject("sourceSpan");
   if(span!=null){check(span.getInt("historyIndex")>=2&&span.getInt("historyIndex")<row.getJSONArray("history").length()&&span.getInt("tokenEnd")>span.getInt("tokenStart"),"source span not bound to prior exact utterance");sourceSpans++;}
   compared++;
  }
  check(sourceSpans>0,"actual frozen original source sample did not exercise a copy span");
  System.out.println(new JSONObject().put("actualNativeKernel",true).put("checks",checks).put("exactOriginalFrozenPredictions",compared).put("sourceSpanProposals",sourceSpans).put("androidDeviceExecuted",false).put("ok",true));
 }
}
