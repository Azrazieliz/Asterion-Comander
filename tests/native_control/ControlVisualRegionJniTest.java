package com.asterion.control;
import org.json.*;
import java.nio.file.*;
public final class ControlVisualRegionJniTest{
 static int checks=0;static void check(boolean yes,String message){checks++;if(!yes)throw new AssertionError(message);}
 public static void main(String[] args)throws Exception{
  JSONArray data=new JSONArray(Files.readString(Path.of(args[0])));
  for(int i=0;i<data.length();i++){
   JSONObject c=data.getJSONObject(i);
   JSONObject r=NativeControlKernel.call(new JSONObject().put("operation","cognition.vision.region_hypotheses").put("rgb96",c.getJSONArray("rgb96")).put("grant",new JSONObject().put("memoryBytes",64L<<20)));
   check("asterion.control.owned-supplied-region-concept-hypotheses/1".equals(r.opt("schema"))&&r.getBoolean("regionRasterSuppliedNotDetected")&&!r.getBoolean("objectDetectionEstablished")&&!r.getBoolean("verifiedSceneTruthEstablished"),"actual region inference lost supplied-region truth scope");
   JSONArray ranked=r.getJSONArray("rankedRegionHypotheses"),expected=c.getJSONArray("expectedLogits");check(ranked.length()==expected.length(),"original region class extent changed");
   double previous=Double.POSITIVE_INFINITY;for(int j=0;j<ranked.length();j++){JSONObject row=ranked.getJSONObject(j);double score=row.getDouble("visualLogit");check(Math.abs(score-expected.getDouble(row.getInt("classIndex")))<0.003&&score<=previous,"actual source region score and ranking changed");previous=score;}
  }
  System.out.println(new JSONObject().put("checks",checks).put("actualNativeKernel",true).put("originalHeldAnnotatedRegionProbes",data.length()).put("objectDetectionEstablished",false).put("androidDeviceExecuted",false).put("ok",true));
 }
}
