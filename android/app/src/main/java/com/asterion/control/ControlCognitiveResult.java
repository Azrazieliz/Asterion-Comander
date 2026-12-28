package com.asterion.control;
import org.json.JSONArray;
import org.json.JSONObject;

/** Human view of actual typed computation; the complete receipt remains inspectable. */
public final class ControlCognitiveResult {
    private static final java.util.regex.Pattern SIMPLE_LABEL=java.util.regex.Pattern.compile("[\\p{L}\\p{M}\\p{N} _.-]+");
    private ControlCognitiveResult(){}
    public static String render(String operation,JSONObject result)throws Exception{
        return reply(operation,result).text();
    }
    static ControlCognitivePresentation.Reply reply(String operation,JSONObject result)throws Exception{
        if(operation.equals("cognition.converse")||operation.equals("cognition.interact"))
            return ControlCognitivePresentation.interaction(result);
        ControlObjectiveOutcome.View outcome=ControlObjectiveOutcome.inspect(result);
        if(outcome.present())return new ControlCognitivePresentation.Reply(other(operation,result),outcome.deliveryState(),outcome,false);
        // Legacy explicit typed results still display their own evidence.
        // A generic successful computation is not a completed objective.
        boolean complete=Boolean.TRUE.equals(result.opt("objectiveComplete"))||
            !result.has("objectiveComplete")&&(operation.equals("foundation.evaluate")||operation.equals("foundation.program.execute")||operation.equals("memory.recall"));
        boolean suspended=java.util.Set.of("suspended","paused").contains(result.optString("state"));
        return new ControlCognitivePresentation.Reply(other(operation,result),
            complete?"completed":suspended?"suspended":"unresolved");
    }
    private static String other(String operation,JSONObject result)throws Exception{
        String presentation=ControlCognitivePresentation.render(result);if(presentation!=null)return presentation;
        if(operation.equals("foundation.evaluate")||operation.equals("foundation.program.execute"))
            return "Native computation\n\n"+String.valueOf(result.opt("result"))+"\n\nExact execution evidence is available in Native work.";
        if(operation.equals("memory.recall")){
            JSONArray rows=result.optJSONArray("records");StringBuilder out=new StringBuilder();
            if(rows!=null)for(int i=0;i<rows.length();i++){JSONObject row=rows.optJSONObject(i);if(row==null)continue;
                // Query terms or the result limit can leave the other entry outside this receipt.
                JSONArray conflicts=row.optJSONArray("conflicts");
                if(conflicts!=null&&conflicts.length()>0)out.append("Conflicting evidence: another retained entry has a different value.\n");
                String text=row.optString("text",row.optString("subject","Memory"));
                out.append(scalarContext(row,text)).append(text).append('\n').append(row.optString("epistemic","unknown"))
                    .append(" · ").append(row.optString("project","General")).append("\n\n");}
            return out.length()==0?"No retained evidence matches this request.":out.toString();
        }
        return result.toString(2);
    }
    // Relevance order alone cannot identify which property a bare true, false or number describes.
    private static String scalarContext(JSONObject row,String text){
        Object value=row.opt("value");
        if(!"world".equals(row.opt("category"))||row.has("sourceSpan")
            ||!(value instanceof Boolean||value instanceof Number)||!text.equals(value.toString())
            ||!(row.opt("predicate") instanceof String predicate)||predicate.isBlank())return "";
        if(!(row.opt("subject") instanceof String subject)||subject.isBlank()
            ||subject.startsWith("note:")||subject.startsWith("source:")||subject.startsWith("acquired:"))
            return "content".equals(predicate)?"":label(predicate)+": ";
        return label(subject)+" · "+label(predicate)+": ";
    }
    private static String label(String text){
        if(text.equals(text.strip())&&SIMPLE_LABEL.matcher(text).matches())return text;
        return JSONObject.quote(text).replace("\u0085","\\u0085").replace("\u2028","\\u2028").replace("\u2029","\\u2029");
    }
}
