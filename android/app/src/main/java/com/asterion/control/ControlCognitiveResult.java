package com.asterion.control;
import org.json.JSONArray;
import org.json.JSONObject;

/** Human view of actual typed computation; the complete receipt remains inspectable. */
public final class ControlCognitiveResult {
    private ControlCognitiveResult(){}
    public static String render(String operation,JSONObject result)throws Exception{
        if(operation.equals("cognition.converse")||operation.equals("cognition.interact")){
            if(!result.isNull("answer")&&!result.optString("answer","").isBlank())return result.getString("answer");
            if(result.optString("retention").equals("volatile-history-disabled"))return "No completed answer was established. History is disabled; this interaction has not been saved.";
            String state=result.optString("state","");JSONObject blocker=result.optJSONObject("blocker");
            String kind=blocker==null?result.optString("blockKind",""):blocker.optString("kind","");
            if(result.optString("blockKind").equals("native-profile"))return "No completed answer was established. The acquired language structures do not cover this request yet.";
            if(result.optString("blockKind").equals("resource-admission"))return "Computation is suspended. Its exact continuation is retained in Native work.";
            if(state.equals("awaiting-action"))return "A plan was constructed. Its actions and their outcomes still require authorized execution and observation.";
            if(kind.equals("linguistic-evidence"))return "No native answer was produced: the acquired language evidence does not resolve this request.";
            if(kind.equals("expressive-knowledge"))return "A semantic result was retained, but its wording cannot yet be produced by the acquired language knowledge.";
            if(kind.equals("resource-admission")||state.equals("paused"))return "Computation is suspended. Its exact continuation is retained in Native work.";
            if(state.equals("cancelled"))return "Computation stopped at the owner's request.";
            return "No completed answer was established. The retained work identifies the missing evidence or competence.";
        }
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
