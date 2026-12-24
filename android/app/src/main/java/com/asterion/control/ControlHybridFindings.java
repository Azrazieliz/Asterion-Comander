package com.asterion.control;
import org.json.JSONArray;
import org.json.JSONObject;

/** Present exact admitted native findings rather than cluttering Chat or
 * Elysium with raw workflow receipt JSON. Full evidence remains retained. */
final class ControlHybridFindings {
    private ControlHybridFindings(){}
    static String render(JSONObject outputs)throws Exception{
        StringBuilder text=new StringBuilder();
        for(java.util.Iterator<String> it=outputs.keys();it.hasNext();){
            String key=it.next();JSONObject value=outputs.optJSONObject(key);if(value==null)continue;
            if("asterion.control.hybrid-research-comparison/1".equals(value.opt("schema"))&&"completed".equals(value.opt("state"))){
                if(!Boolean.TRUE.equals(value.opt("sameNativeDocumentInterpreter"))||!Boolean.FALSE.equals(value.opt("sourceTruthIndependentlyEstablished"))||!Boolean.FALSE.equals(value.opt("externalEffectsAuthorized")))throw new SecurityException("exact_native_research_findings_required");
                JSONArray sources=value.getJSONArray("sourceRows"),agreements=value.getJSONArray("agreements"),oppositions=value.getJSONArray("oppositions"),failed=value.getJSONArray("failures");
                if(text.length()>0)text.append("\n\n");text.append("Compared ").append(sources.length()).append(" captured sources; ").append(agreements.length()).append(" agreement groups and ").append(oppositions.length()).append(" opposing claim groups.");
                appendFindings(text,agreements,"Agreement",new String[]{"witnesses"});appendFindings(text,oppositions,"Opposition",new String[]{"affirmedBy","deniedBy"});
                if(failed.length()>0){text.append("\nUnavailable sources: ").append(failed.length()).append('.');for(int i=0;i<Math.min(3,failed.length());i++){JSONObject source=failed.getJSONObject(i);text.append("\n").append(source.optString("url","Unknown source")).append(": ").append(shorten(source.optString("reason","unavailable"),160));}}
                text.append("\nThese are attributed source claims, not independently established truth. Full source and receipt evidence remains in the workflow.");
            }else if("asterion.control.hybrid-foreach-execution/1".equals(value.opt("schema"))&&"completed".equals(value.opt("state"))){
                if(!Boolean.TRUE.equals(value.opt("actualEveryItemExecuted"))||!Boolean.FALSE.equals(value.opt("externalEffectsAuthorized")))throw new SecurityException("exact_collection_execution_required");
                JSONArray records=value.getJSONArray("records");if(records.length()!=value.getInt("itemCount"))throw new SecurityException("collection_result_extent_changed");
                if(text.length()>0)text.append("\n\n");text.append("Executed the native computation for all ").append(records.length()).append(" actual source items. ");
                for(int i=0;i<Math.min(5,records.length());i++){JSONObject record=records.getJSONObject(i);if(!Boolean.TRUE.equals(record.getJSONObject("execution").opt("executionEstablished")))throw new SecurityException("actual_item_execution_required");text.append("\nItem ").append(i+1).append(": ").append(shorten(record.getJSONObject("results").toString(),400));}
                if(records.length()>5)text.append("\nRemaining item results and every exact execution receipt are retained.");
            }
        }
        return text.length()==0?null:text.toString();
    }
    private static void appendFindings(StringBuilder text,JSONArray findings,String label,String[] groups)throws Exception{
        for(int i=0;i<Math.min(3,findings.length());i++){
            JSONObject row=findings.getJSONObject(i);text.append("\n").append(label).append(":");
            for(String group:groups){JSONArray witnesses=row.getJSONArray(group);for(int j=0;j<Math.min(3,witnesses.length());j++){JSONObject witness=witnesses.getJSONObject(j);text.append("\n• ").append(shorten(witness.getString("originalSpan"),240)).append(" (").append(witness.getString("url")).append(")");}}
        }
        if(findings.length()>3)text.append("\nAdditional exact ").append(label.toLowerCase(java.util.Locale.ROOT)).append(" findings retained.");
    }
    private static String shorten(String text,int max){return text.length()<=max?text:text.substring(0,max)+"…";}
}
