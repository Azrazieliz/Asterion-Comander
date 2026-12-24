package com.asterion.control;
import org.json.*;
import java.nio.file.*;
public final class ControlJointVisualJniTest {
 static int checks=0;
 static void check(boolean yes,String message){checks++;if(!yes)throw new AssertionError(message);}
 public static void main(String[] args)throws Exception{
  JSONArray data=new JSONArray(Files.readString(Path.of(args[0])));
  for(int i=0;i<data.length();i++){
   JSONObject c=data.getJSONObject(i),r=NativeControlKernel.call(c.getJSONObject("query"));
   check("asterion.control.owned-joint-region-relationship-hypotheses/1".equals(r.opt("schema")),"native visual operation schema");
   check(r.getInt("classPairsScored")==225&&r.getInt("tripleCandidatesScored")==5850,"complete enrolled combination extent");
   check(!r.getBoolean("relationshipExistsEstablished")&&!r.getBoolean("objectDetectionEstablished")&&!r.getBoolean("verifiedSceneTruthEstablished")&&r.getBoolean("regionRasterSuppliedNotDetected"),"native JNI visual epistemic scope changed");
   check(r.getJSONObject("subjectRegionEvidence").getString("rasterSha256").equals(c.getString("subjectRasterSha256"))&&r.getJSONObject("objectRegionEvidence").getString("rasterSha256").equals(c.getString("objectRasterSha256")),"actual held crop raster identity");
   JSONArray ranked=r.getJSONArray("rankedTripleHypotheses"),expected=c.getJSONArray("jointTop10");check(ranked.length()==expected.length(),"native ranking extent");
   for(int j=0;j<ranked.length();j++){
    JSONObject row=ranked.getJSONObject(j);JSONArray t=expected.getJSONArray(j);
    check(t.getString(0).equals(row.getString("subjectSourceClass"))&&t.getString(1).equals(row.getString("objectSourceClass"))&&t.getString(2).equals(row.getString("relation")),"actual JNI and CLI triple ranking differ");
   }
  }
  System.out.println(new JSONObject().put("checks",checks).put("originalHeldSourceProbes",data.length()).put("actualNativeJni",true).put("hostOnly",true).put("androidDeviceExecuted",false).put("ok",true));
 }
}
