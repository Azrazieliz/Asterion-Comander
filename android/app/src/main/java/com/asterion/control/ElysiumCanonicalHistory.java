package com.asterion.control;

import android.content.Context;
import java.util.ArrayList;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;
import java.util.function.BooleanSupplier;
import org.json.JSONObject;

/** A revocable, read-only projection of the owner's selected canonical chat.
 * The native historical-owner document contract supplies provenance; no raw
 * sensor body, previous action, assistant claim or permission is transferred.
 * Only opaque digests are retained by the cross-runtime source registry. */
final class ElysiumCanonicalHistory {
    private ElysiumCanonicalHistory(){}
    record Pin(String project,String conversation,String rowPin,Map<String,String> sourceDigests,boolean partial){
        Pin{sourceDigests=Map.copyOf(sourceDigests);}
        boolean current(Context app)throws Exception{return ControlAssistantMemory.canonicalOwnerHistoryCurrent(app,project,conversation,rowPin);}
        boolean matches(JSONObject source)throws Exception{
            String root=source.getString("sourceRoot");return root.startsWith("reviewed-project:")&&"document".equals(source.opt("kind"))&&
                ControlCognitiveTasks.requestSha256(source).equals(sourceDigests.get(root));
        }
    }
    record Admission(Pin pin,List<JSONObject> sources){Admission{sources=List.copyOf(sources);}}
    static Admission open(Context app,String project,String conversation,String question,BooleanSupplier cancelled)throws Exception{
        if(cancelled.getAsBoolean()||!ControlAssistantPreferences.reuseHistory(app))return null;
        var history=ControlAssistantMemory.canonicalOwnerHistory(app,project,conversation,question,cancelled);if(history==null)return null;
        ControlReviewedEvidence exact=new ControlReviewedEvidence(app);
        exact.historicalOwnerPassages(project,new ControlAssistantMemory.HistoricalOwnerSearch(history.passages(),history.partial()),cancelled);
        List<JSONObject> sources=new ArrayList<>();Map<String,String> digests=new LinkedHashMap<>();
        for(int i=0;i<exact.sources().length();i++){
            JSONObject row=exact.sources().getJSONObject(i);String root=row.getString("sourceRoot");
            if(!root.startsWith("reviewed-project:")||!"document".equals(row.opt("kind"))||digests.put(root,ControlCognitiveTasks.requestSha256(row))!=null)throw new SecurityException("elysium_canonical_owner_source_changed");
            sources.add(row);
        }
        Pin pin=new Pin(project,conversation,history.rowPin(),digests,history.partial());
        if(cancelled.getAsBoolean()||!pin.current(app))throw new InterruptedException("elysium_canonical_owner_history_revoked");
        return new Admission(pin,sources);
    }
}
