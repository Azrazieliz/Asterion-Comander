package com.asterion.control;
import org.json.JSONArray;
import org.json.JSONObject;

/** Human view of actual typed computation; the complete receipt remains inspectable. */
public final class ControlCognitiveResult {
    private ControlCognitiveResult(){}
    public static String render(String operation,JSONObject result)throws Exception{
        String presentation=ControlCognitivePresentation.render(result);if(presentation!=null)return presentation;
        if(operation.equals("foundation.evaluate")||operation.equals("foundation.program.execute"))
            return "Native computation\n\n"+String.valueOf(result.opt("result"))+"\n\nExact execution evidence is available in Native work.";
        if(operation.equals("memory.recall")){
            JSONArray rows=result.optJSONArray("records");StringBuilder out=new StringBuilder();
            if(rows!=null)for(int i=0;i<rows.length();i++){JSONObject row=rows.optJSONObject(i);if(row==null)continue;
                // Query terms or the result limit can leave the other entry outside this receipt.
                JSONArray conflicts=row.optJSONArray("conflicts");
                if(conflicts!=null&&conflicts.length()>0)out.append("Conflicting evidence: another retained entry has a different value.\n");
                out.append(row.optString("text",row.optString("subject","Memory"))).append('\n').append(row.optString("epistemic","unknown"))
                    .append(" · ").append(row.optString("project","General")).append("\n\n");}
            return out.length()==0?"No retained evidence matches this request.":out.toString();
        }
        return result.toString(2);
    }
}
