package com.asterion.control;

import org.json.JSONArray;
import org.json.JSONObject;

/** Present only returned facts; never turn an inference into a personal score. */
final class NexusPreferencePresentation {
    private NexusPreferencePresentation(){}
    static String describe(String capability,JSONObject result){
        String name=capability.substring(capability.lastIndexOf('.')+1);
        StringBuilder text=new StringBuilder("Nexus returned "+name.replace('_',' ')+" from its authoritative Knowledge.");
        if(result.has("revision"))text.append(" Revision ").append(result.optLong("revision")).append('.');
        if(result.has("objectiveStateRevision"))text.append(" Objective revision ").append(result.optLong("objectiveStateRevision")).append('.');
        for(String key:new String[]{"conclusions","evidence","works","objectives","candidates","proposals","issues","reports"}){
            JSONArray rows=result.optJSONArray(key);if(rows==null)continue;
            text.append("\n").append(rows.length()).append(' ').append(key).append(" in this returned page.");
            // Avoid an unbounded spoken reply; the signed evidence receipt retains the entire page.
            for(int i=0;i<Math.min(5,rows.length());i++){
                JSONObject row=rows.optJSONObject(i);if(row==null)continue;
                JSONObject facet=row.optJSONObject("facet");if(facet==null)facet=row;
                String label=facet.optString("value",row.optString("title",row.optString("definition",row.optString("prompt",row.optString("id","")))));
                if(!label.isBlank())text.append("\n• ").append(label);
                if(row.has("score")&&!row.isNull("score"))text.append("; reported evidence score ").append(row.opt("score"));
                if(row.has("strength"))text.append("; inferred strength ").append(row.opt("strength"));
                if(row.has("confidence"))text.append("; confidence ").append(row.opt("confidence"));
                if(row.has("effectiveRating")&&!row.isNull("effectiveRating"))text.append("; ").append(row.optString("effectiveRatingKind","effective rating")).append(' ').append(row.opt("effectiveRating"));
                if(row.has("phase"))text.append("; ").append(row.optString("phase"));
            }
        }
        if(result.has("next")&&!result.isNull("next"))text.append(" Further results are available from the source.");
        return text.toString();
    }
}
