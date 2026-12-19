package com.asterion.control;

import android.content.Context;
import org.json.JSONArray;
import org.json.JSONObject;

/** Host authority for native call meanings. A plan supplies arguments only.
 * Workspace paths, executable revisions and provider identities come from live
 * host records. Partner effects still use the existing single-use review. */
final class ControlNativeActions {
    private ControlNativeActions(){}
    static JSONObject finish(Context app,ControlCognitiveStore store,JSONObject owner,JSONObject result,
                             ControlNativeCognition.Kernel invoke)throws Exception{
        if(!"awaiting-action".equals(result.optString("state")))return result;
        JSONObject meaning=result.optJSONObject("meaning"),plan=result.optJSONObject("plan");
        if(meaning==null||!"invoke".equals(meaning.opt("act"))||plan==null)return result;
        switch(plan.getString("kind")){
            case "signed-action":return proposal(app,plan,result);
            case "retained-skill":return skill(store,owner,plan,result,invoke);
            default:return result;
        }
    }
    private static JSONObject unresolved(JSONObject result,String why)throws Exception{
        return result.put("state","unresolved").put("phase","blocked").put("blocked",true)
            .put("objectiveComplete",false).put("blockKind","invocation")
            .put("blocker",new JSONObject().put("kind","invocation").put("detail",why));
    }
    private static JSONObject delivered(JSONObject result,String status,String text)throws Exception{
        return result.put("state","answered").put("phase","done").put("blocked",false)
            .put("blockKind",JSONObject.NULL).put("objectiveComplete",true)
            .put("answers",new JSONObject().put("status",status)).put("answer",text);
    }
    private static JSONObject skill(ControlCognitiveStore store,JSONObject owner,JSONObject plan,
                                    JSONObject result,ControlNativeCognition.Kernel invoke)throws Exception{
        String name=plan.getString("skill_id"),project=owner.optString("project","General");
        String conversation=owner.getString("conversation_id");
        JSONObject rows=store.metadataSnapshot().getJSONObject("records");
        JSONObject descriptor=null;
        String recordId="";int best=0;boolean ambiguous=false;
        for(java.util.Iterator<String> it=rows.keys();it.hasNext();){
            String id=it.next();JSONObject row=rows.getJSONObject(id);
            JSONObject candidate=ControlNativeCognition.qualifiedRetainedInvocation(row);
            if(candidate==null||!"memory".equals(row.optString("category"))||
               !project.equals(row.opt("project"))||!project.equals(candidate.opt("project"))||
               !name.equalsIgnoreCase(candidate.optString("skill_id")))continue;
            String scope=row.optString("scope");
            int rank=conversation.equals(candidate.opt("conversation_id"))&&scope.equals("conversation:"+conversation)?2:
                !candidate.has("conversation_id")&&scope.startsWith("task:")?1:0;
            if(rank==0||rank<best)continue;
            if(!plan.isNull("expectedRevision")&&!plan.getString("expectedRevision").equals(candidate.opt("expectedRevision")))continue;
            if(best==rank){ambiguous=true;continue;}
            best=rank;descriptor=candidate;recordId=id;ambiguous=false;
        }
        if(descriptor==null)return unresolved(result,"No qualified revision of "+name+" is available in this scope.");
        if(ambiguous)return unresolved(result,"Several qualified revisions of "+name+" match. Select a revision in Native work.");
        JSONObject domain=descriptor.getJSONObject("domain"),inputs=plan.getJSONObject("inputs");
        JSONArray args=plan.getJSONArray("positional");
        if(args.length()!=0){
            JSONArray order=descriptor.optJSONArray("variables");
            if(order==null&&domain.length()==1)order=domain.names();
            if(order==null||args.length()!=order.length())return unresolved(result,"Supply named inputs for "+name+" "+domain.toString());
            for(int i=0;i<args.length();i++)inputs.put(order.getString(i),args.get(i));
        }
        if(inputs.length()!=domain.length())return unresolved(result,"Required inputs for "+name+" "+domain.toString());
        for(java.util.Iterator<String> it=domain.keys();it.hasNext();){
            String key=it.next();JSONArray bounds=domain.getJSONArray(key);
            Object value=inputs.opt(key);
            if(!(value instanceof Integer||value instanceof Long)||inputs.getLong(key)<bounds.getLong(0)||inputs.getLong(key)>bounds.getLong(1))
                return unresolved(result,"Expected "+key+" in "+bounds.toString());
        }
        JSONObject request=new JSONObject(descriptor.toString()).put("inputs",inputs)
            .put("requestId",owner.getString("requestId")).put("memory_bytes",owner.optLong("memory_bytes",32L<<20));
        JSONObject output=invoke.call(request),receipt=output.optJSONObject("receipt");
        if(!Boolean.TRUE.equals(output.opt("verified"))||!descriptor.getString("expectedRevision").equals(output.opt("revision"))
            ||receipt==null||!(receipt.opt("result") instanceof Integer||receipt.opt("result") instanceof Long))
            return unresolved(result,"Execution did not produce a verified integer for "+name+".");
        JSONObject live=store.metadataSnapshot().getJSONObject("records").optJSONObject(recordId);
        if(live==null||ControlNativeCognition.qualifiedRetainedInvocation(live)==null)
            return unresolved(result,"The retained mechanism is no longer active.");
        JSONObject context=result.getJSONObject("context"),discourse=context.optJSONObject("discourse");
        if(discourse==null)discourse=new JSONObject();
        JSONArray dependencies=discourse.optJSONArray("record_ids");
        if(dependencies==null)dependencies=new JSONArray();
        boolean included=false;for(int i=0;i<dependencies.length();i++)if(recordId.equals(dependencies.opt(i)))included=true;
        if(!included)dependencies.put(recordId);
        JSONObject observed=new JSONObject().put("skill_id",descriptor.getString("skill_id")).put("inputs",inputs)
            .put("revision",output.getString("revision")).put("result",receipt.get("result"));
        context.put("discourse",discourse.put("lastInvocation",observed).put("record_ids",dependencies));
        result.put("verified",true).put("invocation",observed).put("receipt",receipt);
        return delivered(result,"verified-execution",descriptor.getString("skill_id")+" = "+receipt.get("result"));
    }
    private static JSONObject proposal(Context app,JSONObject plan,JSONObject result)throws Exception{
        String partner=plan.getString("partner"),action=plan.getString("action");
        JSONArray apps=AppBridge.list(app).getJSONArray("apps");
        String selected=null;
        for(int i=0;i<apps.length();i++){
            JSONObject row=apps.getJSONObject(i);
            if(!row.optBoolean("approved")||!(partner.equalsIgnoreCase(row.optString("package"))||
                partner.equalsIgnoreCase(row.optString("name"))))continue;
            if(selected!=null)return unresolved(result,"The plugin name is ambiguous. Use its package name.");
            selected=row.getString("package");
        }
        if(selected==null)return unresolved(result,"No approved plugin matches "+partner+".");
        JSONObject proposal=new JSONObject().put("package",selected).put("action",action).put("payload",plan.getJSONObject("payload"));
        try{AssistantCapabilities.validate(app,new JSONObject(proposal.toString()));}
        catch(SecurityException unavailable){return unresolved(result,"The requested action is not currently advertised by "+selected+".");}
        String text="Review "+action+" for "+selected+". No action has run.\n\n```asterion_action\n"+proposal+"\n```";
        if(AssistantCapabilities.proposal(text)==null)return unresolved(result,"The action cannot be reviewed as one complete proposal.");
        result.put("authorizationPending",true).put("providerCompleted",false);
        return result.put("answer",text).put("answers",new JSONObject().put("status","reviewable-proposal"));
    }
}
