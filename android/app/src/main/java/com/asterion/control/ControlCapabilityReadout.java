package com.asterion.control;

import org.json.JSONArray;
import org.json.JSONObject;

/** Presentation of live host inventory; a returned task receipt is not a
 * successful evaluation, and loaded source is not general competence. */
final class ControlCapabilityReadout {
    private ControlCapabilityReadout(){}
    static JSONObject resolve(JSONObject owner,JSONObject result,ControlNativeCognition.Kernel invoke)throws Exception{
        JSONObject meaning=result.optJSONObject("meaning"),plan=result.optJSONObject("plan");
        if(!"awaiting-action".equals(result.opt("state"))||meaning==null||!"invoke".equals(meaning.opt("act"))||
            plan==null||!"catalog".equals(plan.opt("kind"))||!"capabilities".equals(plan.opt("resource")))
            throw new SecurityException("native_capability_plan_required");
        JSONObject inventory=invoke.call(new JSONObject().put("operation","control.capabilities.read")
            .put("project",owner.optString("project","General")).put("conversation_id",owner.getString("conversation_id")).put("localOnly",owner.getString("conversation_id").startsWith("elysium-screen:")));
        JSONObject snapshot=inventory.optJSONObject("operationalObservation"),nativeAnswer=null;
        if(snapshot!=null){JSONObject candidate=invoke.call(new JSONObject().put("operation","cognition.operational_self.query").put("objective",owner.optString("text",plan.optString("originalOperationalQuestion","What are my current capabilities?"))).put("snapshot",snapshot).put("grant",owner.optJSONObject("grant")==null?new JSONObject().put("memoryBytes",Math.max(1,owner.optLong("memory_bytes",128L<<20)/2)).put("work",20000):owner.getJSONObject("grant")));
            if(!"asterion.control.operational-self-answer/1".equals(candidate.opt("schema"))||!"answered-from-observed-operational-evidence".equals(candidate.opt("state"))||!Boolean.FALSE.equals(candidate.opt("sensorCaptured"))||!Boolean.FALSE.equals(candidate.opt("externalEffectsAuthorized"))||!Boolean.FALSE.equals(candidate.opt("generalIntelligenceQualificationEstablished")))throw new SecurityException("exact_native_operational_answer_required");
            JSONObject model=candidate.getJSONObject("model");if(!snapshot.getString("scopeDigest").equals(model.optString("scopeDigest"))||!model.optString("snapshotDigest").matches("[a-f0-9]{64}"))throw new SecurityException("exact_operational_observation_scope_required");nativeAnswer=candidate;
            JSONObject context=result.optJSONObject("context"),discourse=context==null?null:context.optJSONObject("discourse");if(discourse!=null)discourse.put("lastOperationalSelfObservation",new JSONObject().put("sourceRoot",meaning.getString("utteranceSource")).put("snapshotDigest",model.getString("snapshotDigest")).put("observedAtMs",model.getLong("observedAtMs")));
        }
        String answer=nativeAnswer==null?render(inventory):nativeAnswer.getString("answer");
        if(answer==null)return result.put("state","unresolved").put("phase","blocked").put("blocked",true)
            .put("objectiveComplete",false).put("blockKind","invocation")
            .put("blocker",new JSONObject().put("kind","invocation").put("detail","Live capability inventory unavailable"));
        return result.put("state","answered").put("phase","done").put("blocked",false)
            .put("blockKind",JSONObject.NULL).put("objectiveComplete",true)
             .put("answers",new JSONObject().put("status","capability-inventory").put("observedAtMs",inventory.getLong("observedAtMs"))
                .put("localWorkCapabilities",inventory.optJSONArray("localWorkCapabilities")==null?new JSONArray():inventory.getJSONArray("localWorkCapabilities"))
                .put("independentlyQualified",false).put("externalEffectsAuthorized",false).put("operationalSelfEvidence",nativeAnswer==null?JSONObject.NULL:nativeAnswer)).put("answer",answer);
    }
    static String render(JSONObject inventory){
        if(inventory==null||!"asterion.control.capability-inventory/1".equals(inventory.opt("schema"))||
            !(inventory.opt("runtimeLoaded") instanceof Boolean)||!(inventory.opt("observedAtMs") instanceof Number)||
            !Boolean.FALSE.equals(inventory.opt("independentlyQualified"))||
            !Boolean.FALSE.equals(inventory.opt("externalEffectsAuthorized")))return null;
        JSONArray capabilities=inventory.optJSONArray("capabilities");
        if(capabilities==null||capabilities.length()==0)return null;
        boolean loaded=inventory.optBoolean("runtimeLoaded");
        StringBuilder available=new StringBuilder(),unavailable=new StringBuilder();
        for(int i=0;i<capabilities.length();i++){
            JSONObject row=capabilities.optJSONObject(i);
            if(row==null||!Boolean.FALSE.equals(row.opt("qualified")))return null;
            String title=row.optString("title"),status=row.optString("status");
            if(title.isBlank()||title.length()>160||title.contains("\n")||title.contains("\r"))return null;
            StringBuilder output="available".equals(status)?available:unavailable;
            if(!java.util.Set.of("available","source","not_acquired").contains(status))return null;
            output.append("\n• ").append(title);
            if("source".equals(status))output.append(" (native runtime not loaded)");
            else if("not_acquired".equals(status))output.append(" (not acquired)");
            int receipts=row.optInt("executed_task_receipts"),failed=row.optInt("failed_invocations");
            if(receipts<0||failed<0)return null;
            if(receipts>0||failed>0)output.append(" · ").append(receipts).append(" task returns, ")
                .append(failed).append(" failed invocations in this conversation");
        }
        StringBuilder text=new StringBuilder(loaded?"The phone-native runtime is loaded.":"The phone-native runtime is not loaded.");
        if(available.length()>0)text.append("\n\nAvailable mechanisms (not general qualification):").append(available);
        if(unavailable.length()>0)text.append("\n\nUnavailable or incomplete:").append(unavailable);
        JSONArray local=inventory.optJSONArray("localWorkCapabilities");
        if(local!=null&&local.length()>0){
            text.append("\n\nReviewed local engineering Work (exact repository snapshot required):");
            for(int i=0;i<local.length();i++){JSONObject capability=local.optJSONObject(i);if(capability==null||!Boolean.FALSE.equals(capability.opt("publicationAuthorized")))return null;
                text.append("\n• ").append(capability.optString("title")).append(" · ").append(capability.optString("id"));}
        }
        return text.append("\n\nAsterion's broad reasoning, language and voice competence must be established by independent evaluation. This inventory does not authorize actions.").toString();
    }
}
