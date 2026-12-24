package com.asterion.control;
import org.json.*;
import java.nio.file.*;
import java.util.Arrays;
public final class ControlVisualNarrativeJniTest{
 static int checks=0;
 static void check(boolean yes,String message){checks++;if(!yes)throw new AssertionError(message);}
 public static void main(String[] args)throws Exception{
  JSONArray data=new JSONArray(Files.readString(Path.of(args[0])));
  for(int i=0;i<data.length();i++){
   JSONObject c=data.getJSONObject(i);JSONArray raw=c.getJSONArray("rgb96");byte[] rgb=new byte[raw.length()];
   for(int j=0;j<rgb.length;j++)rgb[j]=(byte)raw.getInt(j);
   check(Arrays.equals(rgb,ControlVisualNarrativeEvidence.raster(96,96,rgb,()->false)),"exact source raster extent changed");
   JSONObject analogue=ControlVisualNarrativeEvidence.inspect(96,96,rgb,c.optString("objective","Describe the relevant visual relationships and meaning"),()->false);
   check(analogue.getInt("allPrototypeCount")==2048&&analogue.getJSONArray("sourceAnalogueCandidates").getJSONObject(0).getString("sourceImageId").equals(c.getString("expectedAnalogueSourceId")),"Actual Java visual path did not retrieve the source analogue");
   check(analogue.getBoolean("objectiveComparedSeparately")&&!analogue.getBoolean("visualDescriptionVerified")&&!analogue.getBoolean("generalVisualQualified"),"Analogue evidence was treated as verified scene truth");
   JSONObject concepts=analogue.getJSONObject("currentImageConceptHypotheses");JSONArray ranked=concepts.getJSONArray("conceptHypotheses"),expected=c.getJSONArray("expectedConceptLogits");
   check(concepts.getInt("allSourceConceptCount")==expected.length()&&ranked.length()==expected.length(),"Current-image head concealed original admitted concept candidates");
   check(concepts.getBoolean("objectiveComparedSeparately")&&!concepts.getBoolean("verifiedSceneTruthEstablished")&&!concepts.getBoolean("objectLocalizationEstablished"),"Concept score was represented as verified scene understanding");
   int last=-1;java.util.HashSet<Integer> seen=new java.util.HashSet<>();
   for(int k=0;k<ranked.length();k++){JSONObject row=ranked.getJSONObject(k);int index=row.getInt("classIndex"),layer=row.getInt("jointParetoLayer");check(seen.add(index)&&layer>=last&&Math.abs(row.getDouble("visualLogit")-expected.getDouble(index))<0.003&&row.has("objectiveTextSimilarity")&&!row.getBoolean("currentSceneTruthEstablished"),"Actual JNI concept scores, identity or relevance ordering changed");last=layer;}
   JSONArray mentionExpected=c.optJSONArray("expectedMentionLogits");
   if(mentionExpected!=null){JSONArray order=concepts.getJSONArray("objectiveMentionRanking");check(order.length()==ranked.length(),"Learned objective ranking omitted admitted concepts");java.util.Map<Integer,Double> values=new java.util.HashMap<>();
     for(int k=0;k<ranked.length();k++){JSONObject row=ranked.getJSONObject(k);int index=row.getInt("classIndex");double score=row.getDouble("objectiveMentionLogit");check(Math.abs(score-mentionExpected.getDouble(index))<0.003,"Actual native original mention score differed");values.put(index,score);}
     double previous=Double.POSITIVE_INFINITY;for(int k=0;k<order.length();k++){double score=values.get(order.getInt(k));check(score<=previous,"learned mention ranking order changed");previous=score;}
   }
   check(ControlVisualNarrativeEvidence.summary(analogue).contains("not confirmed object identities"),"Visual concept presentation lost qualification");

   JSONObject result=NativeControlKernel.call(new JSONObject().put("operation","cognition.vision.narrative_rank").put("rgb96",raw).put("narrativeCandidates",c.getJSONArray("candidates")).put("grant",new JSONObject().put("memoryBytes",64L<<20)));
   check(result.getJSONArray("rankedNarratives").getJSONObject(0).getInt("candidateIndex")==c.getInt("expectedTopNarrativeIndex"),"Actual JNI supplied narrative ranking differs from original source-trained model");
   check(!result.getBoolean("externalModel")&&!result.getBoolean("visualDescriptionVerified"),"Visual qualification scope lost");
  }
  byte[] letterboxed=ControlVisualNarrativeEvidence.raster(2,1,new byte[]{0,0,0,(byte)255,(byte)255,(byte)255},()->false);
  check((letterboxed[0]&255)==128&&(letterboxed[(24*96)*3]&255)==0,"neutral original raster padding not preserved");
  boolean stopped=false;try{ControlVisualNarrativeEvidence.raster(1,1,new byte[]{1,2,3},()->true);}catch(InterruptedException expected){stopped=true;}check(stopped,"cancellation ignored");
  System.out.println(new JSONObject().put("checks",checks).put("exactOriginalHeldPhotos",data.length()).put("actualNativeKernel",true).put("androidDeviceExecuted",false).put("generalVisualQualified",false).put("ok",true));
 }
}
