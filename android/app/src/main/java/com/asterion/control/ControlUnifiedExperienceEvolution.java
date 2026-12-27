package com.asterion.control;
import org.json.*;
import java.util.*;
import java.nio.charset.StandardCharsets;
/** Exact existing canonical cognition experience becomes source Work basis.
 * Read only the original selected conversation publication and checked source
 * pins. Hypothetical search states are never admitted as observations. */
final class ControlUnifiedExperienceEvolution {
    private static final String SCHEMA="asterion.control.actual-native-unfulfilled-competence-observation/1";
    private ControlUnifiedExperienceEvolution(){}
    private static String pin(JSONObject x)throws Exception{return ControlCognitiveTasks.requestSha256(x);}
    private static String sha(String x)throws Exception{return NexusLibraryProtocol.hash(x.getBytes(StandardCharsets.UTF_8));}
    static JSONObject current(ControlCognitiveStore store,String project,String conversation,JSONObject originalFailure,JSONObject selected)throws Exception{
        JSONObject failure=originalFailure.getJSONObject("body");String objective=sha(failure.getString("originalObjective"));
        String exact=selected==null?null:selected.getString("contextRecordId");
        JSONObject context=store.scopedConversationContextMetadata(project,conversation,exact),records=context.getJSONObject("records"),sources=context.getJSONObject("sources");JSONArray candidates=new JSONArray();
        for(var it=records.keys();it.hasNext();){String id=it.next();JSONObject record=records.optJSONObject(id),value=record==null?null:record.optJSONObject("value");if(value==null||!id.startsWith("native-context:")||!"native_semantic_context".equals(record.optString("predicate"))||!project.equals(record.optString("project"))||!conversation.equals(record.optString("subject"))||!("conversation:"+conversation).equals(record.optString("scope"))||exact!=null&&!id.equals(exact))continue;
            String contextPin=pin(value);if(selected!=null&&!contextPin.equals(selected.getString("contextValuePin")))throw new SecurityException("Original selected experience context changed.");
            JSONObject discourse=value.optJSONObject("discourse");JSONArray ledger=discourse==null?null:discourse.optJSONArray("sourceRelationalPrincipleCredibility");
            for(int i=0;ledger!=null&&i<ledger.length();i++){JSONObject gap=ledger.optJSONObject(i),b=gap==null?null:gap.optJSONObject("body");if(b==null||!SCHEMA.equals(b.optString("schema"))||!objective.equals(b.optString("originalObjectiveDigest"))||!Boolean.TRUE.equals(b.opt("stateWasHypotheticalSearchState"))||!Boolean.FALSE.equals(b.opt("actualWorldOutcomeEstablished"))||!Boolean.FALSE.equals(b.opt("historicalValuesRetained"))||!Boolean.FALSE.equals(b.opt("externalEffectsAuthorized"))||!pin(b).equals(gap.optString("digest")))continue;
                if(selected!=null&&!selected.getString("gapDigest").equals(gap.getString("digest")))continue;
                JSONArray roles=b.optJSONArray("actualUnfulfilledTypedRoles"),roots=b.optJSONArray("sourceDependencies"),originalPins=b.optJSONArray("originalIndependentSourcePins");
                if(roles==null||roles.length()==0||roles.length()>64||roots==null||roots.length()==0||originalPins==null||originalPins.length()==0)continue;
                JSONObject exactSources=new JSONObject();boolean objectivePinned=false,live=true;for(int j=0;j<roots.length();j++){String root=roots.getString(j);JSONObject metadata=sources.optJSONObject(root);
                    if(metadata==null||metadata.optLong("expiry_ms",Long.MAX_VALUE)<=System.currentTimeMillis()&&metadata.optLong("expiry_ms",0)>0||!NexusLibraryProtocol.sha(metadata.optString("sha256"))){live=false;break;}
                    exactSources.put(root,new JSONObject().put("sha256",metadata.getString("sha256")).put("revision",metadata.optString("revision")).put("project",metadata.optString("project")).put("scope",metadata.optString("scope")));if(objective.equals(metadata.getString("sha256")))objectivePinned=true;
                }
                if(!live||!objectivePinned)continue;JSONObject ref=new JSONObject().put("contextRecordId",id).put("contextValuePin",contextPin).put("gapDigest",gap.getString("digest")).put("sourceIdentityPins",exactSources);
                if(selected!=null&&!pin(ref).equals(pin(selected)))throw new SecurityException("Original experience gap source identities changed.");
                candidates.put(new JSONObject().put("review",ref).put("gapRecord",gap).put("sourceDependencies",roots).put("originalConstructionContentPins",originalPins));
            }
        }
        // Ambiguous repeated objectives must not silently choose another
        // earlier failure, even in the same original conversation.
        if(candidates.length()!=1){if(selected!=null)throw new SecurityException("Exact retained experience deficiency is unavailable or ambiguous.");return null;}
        return candidates.getJSONObject(0);
    }
}
