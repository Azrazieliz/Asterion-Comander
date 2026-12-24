package com.asterion.control;
import org.json.*;import java.nio.file.*;
/** Actual native result through production Java presentation, not composed
 * UI text. A changed source witness cannot be presented as complete. */
public class VisualEvidencePresentationHarness{
 public static void main(String[] args)throws Exception{
  for(String arg:args){
   JSONObject result=new JSONObject(Files.readString(Path.of(arg)));String status=result.getJSONObject("answers").optString("status");
   var r=ControlCognitivePresentation.interaction(result);
   if(!"completed".equals(r.state())||r.text().isBlank())throw new AssertionError(r);
   JSONObject bad=new JSONObject(result.toString());
   if(status.equals("visual-table-structure-answered")){
    JSONArray rows=bad.getJSONObject("answers").getJSONObject("grid").getJSONArray("rows");boolean replaced=false;
    for(int i=0;i<rows.length()&&!replaced;i++){JSONArray cells=rows.getJSONObject(i).getJSONArray("cells");for(int j=0;j<cells.length();j++){JSONObject c=cells.optJSONObject(j);if(c!=null){c.put("witness","wrong-image:ocr-line:1");replaced=true;break;}}}
   }else if(status.equals("visual-context-evidence-answered")){
    bad.getJSONObject("answers").getJSONArray("matchedRegions").getJSONObject(0).getJSONObject("node").put("source","wrong-image");
   }else throw new AssertionError(status);
   var denied=ControlCognitivePresentation.interaction(bad);if("completed".equals(denied.state()))throw new AssertionError("tampered source presented complete: "+denied);
   System.out.println(status+" actual native answer presented; altered source witness rejected.");
  }
 }
}
