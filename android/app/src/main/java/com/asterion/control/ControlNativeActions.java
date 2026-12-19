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
                             ControlNativeCognition.Kernel invoke,java.util.List<AssistantActionRecord> live)throws Exception{
        if(!"awaiting-action".equals(result.optString("state")))return result;
        JSONObject meaning=result.optJSONObject("meaning"),plan=result.optJSONObject("plan");
        if(meaning==null||!"invoke".equals(meaning.opt("act"))||plan==null)return result;
        switch(plan.getString("kind")){
            case "signed-action":return proposal(app,plan,result,invoke);
            case "partner-observation":return observed(app,owner,plan,result,invoke,live);
            case "catalog":return catalog(store,owner,plan,result,invoke);
            case "retained-skill":return skill(store,owner,plan,result,invoke,false);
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
    static JSONObject editSelectedSource(ControlCognitiveStore store,JSONObject owner,ControlNativeCognition.Kernel invoke)throws Exception{
        if(owner.has("resolvedProjectSkill"))throw new SecurityException("host_selected_skill_required");
        JSONObject inspected=invoke.call(owner);
        if(!"requires-skill".equals(inspected.opt("state")))return inspected;
        if(!owner.getString("baseRevision").equals(inspected.opt("baseRevision")))throw new SecurityException("project_revision_changed");
        JSONObject plan=inspected.getJSONObject("plan");
        JSONObject binding=skill(store,owner,plan,new JSONObject(),invoke,true);
        if(binding.optJSONObject("expression")==null){
            JSONObject blocker=binding.optJSONObject("blocker");
            return new JSONObject().put("state","unresolved").put("objectiveComplete",false)
                .put("detail",blocker==null?"Skill source unavailable":blocker.optString("detail"));
        }
        return invoke.call(new JSONObject(owner.toString()).put("resolvedProjectSkill",binding));
    }
    private static JSONObject skill(ControlCognitiveStore store,JSONObject owner,JSONObject plan,
                                    JSONObject result,ControlNativeCognition.Kernel invoke,boolean forSource)throws Exception{
        String name=plan.getString("skill_id"),project=owner.optString("project","General");
        String conversation=owner.getString("conversation_id");
        JSONObject rows=store.metadataSnapshot().getJSONObject("records");
        JSONObject descriptor=null;
        JSONObject context=forSource?null:result.getJSONObject("context");
        JSONObject discourse=context==null?null:context.optJSONObject("discourse");
        if(context!=null&&discourse==null)context.put("discourse",discourse=new JSONObject());
        // Resolve authority from the live store on
        // every turn; a saved signature is not permission to execute a skill.
        JSONObject pending=discourse==null?null:discourse.optJSONObject("pendingSkillInputs");
        boolean continuing=Boolean.TRUE.equals(plan.opt("completePendingInputs"));
        if(discourse!=null&&!continuing)discourse.remove("pendingSkillInputs");
        if(continuing&&(pending==null||!name.equals(pending.opt("skill_id"))||
                !project.equals(pending.opt("project"))||!conversation.equals(pending.opt("conversation_id"))))
            return unresolved(result,"The requested skill inputs are no longer pending.");
        String recordId="";int best=0;boolean ambiguous=false;
        for(java.util.Iterator<String> it=rows.keys();it.hasNext();){
            String id=it.next();JSONObject row=rows.getJSONObject(id);
            JSONObject candidate=ControlNativeCognition.qualifiedRetainedInvocation(row);
            int rank=rank(row,candidate,project,conversation);
            if(candidate==null||!name.equalsIgnoreCase(candidate.optString("skill_id")))continue;
            if(rank==0||rank<best)continue;
            if(continuing&&(!id.equals(pending.opt("recordId"))||
                !candidate.getString("expectedRevision").equals(pending.opt("revision"))||
                !candidate.getString("source_generation").equals(pending.opt("sourceGeneration"))))continue;
            if(!plan.isNull("expectedRevision")&&!plan.getString("expectedRevision").equals(candidate.opt("expectedRevision")))continue;
            if(best==rank){ambiguous=true;continue;}
            best=rank;descriptor=candidate;recordId=id;ambiguous=false;
        }
        if(descriptor==null){
            if(continuing)discourse.remove("pendingSkillInputs");
            return unresolved(result,"No qualified revision of "+name+" is available in this scope.");
        }
        if(ambiguous)return unresolved(result,"Several qualified revisions of "+name+" match. Select a revision in Native work.");
        JSONObject domain=descriptor.getJSONObject("domain");
        if(forSource){
            JSONArray parameters=plan.getJSONArray("parameters");
            if(parameters.length()!=domain.length())return unresolved(result,"The selected signature differs from "+domain);
            JSONObject sample=new JSONObject();
            for(int i=0;i<parameters.length();i++){
                String key=parameters.getString(i);
                if(!domain.has(key))return unresolved(result,"The selected parameters must match "+domain);
                sample.put(key,domain.getJSONArray(key).getLong(0));
            }
            plan.put("inputs",sample).put("positional",new JSONArray());
        }
        JSONObject given=plan.getJSONObject("inputs");
        JSONObject previous=continuing?pending.getJSONObject("inputs"):plan.optJSONObject("previousInputs");
        JSONObject inputs=previous==null?new JSONObject():new JSONObject(previous.toString());
        java.util.Set<String> assigned=new java.util.HashSet<>();
        for(java.util.Iterator<String> it=given.keys();it.hasNext();){
            String supplied=it.next(),key=domain.has(supplied)?supplied:null;
            if(key==null)for(java.util.Iterator<String> dt=domain.keys();dt.hasNext();){
                String candidate=dt.next();
                if(!candidate.equalsIgnoreCase(supplied))continue;
                if(key!=null)return unresolved(result,"Use the exact case of "+supplied+" in "+domain);
                key=candidate;
            }
            if(key==null||!assigned.add(key))return unresolved(result,"Check the name and uniqueness of "+supplied+" in "+domain);
            inputs.put(key,given.get(supplied));
        }
        JSONArray args=plan.getJSONArray("positional");
        if(args.length()!=0){
            JSONArray order=descriptor.optJSONArray("variables");
            if(order==null&&domain.length()==1)order=domain.names();
            if(order==null||args.length()!=order.length())return unresolved(result,"Supply named inputs for "+name+" "+domain.toString());
            for(int i=0;i<args.length();i++)inputs.put(order.getString(i),args.get(i));
        }
        java.util.SortedSet<String> missing=new java.util.TreeSet<>();
        for(java.util.Iterator<String> it=domain.keys();it.hasNext();){
            String key=it.next();JSONArray bounds=domain.getJSONArray(key);
            if(!inputs.has(key)){missing.add(key);continue;}
            Object value=inputs.opt(key);
            if(!(value instanceof Integer||value instanceof Long)||inputs.getLong(key)<bounds.getLong(0)||inputs.getLong(key)>bounds.getLong(1))
                return unresolved(result,"Expected "+key+" in "+bounds.toString());
        }
        if(!missing.isEmpty()&&!forSource){
            String detail="To run "+descriptor.getString("skill_id")+", supply "+String.join(", ",missing)+
                ". Reply in the form: with "+missing.first()+"=<value>.";
            JSONObject waiting=new JSONObject().put("skill_id",descriptor.getString("skill_id"))
                .put("project",project).put("conversation_id",conversation).put("recordId",recordId)
                .put("sourceGeneration",descriptor.getString("source_generation")).put("revision",descriptor.getString("expectedRevision"))
                .put("inputs",inputs).put("missing",new JSONArray(missing));
            discourse.put("pendingSkillInputs",waiting);
            linkSkillEvidence(discourse,recordId);
            return unresolved(result,detail).put("answer",detail).put("answers",new JSONObject().put("status","needs-input"));
        }
        if(inputs.length()!=domain.length())return unresolved(result,"Required inputs for "+name+" "+domain);
        JSONObject request=new JSONObject(descriptor.toString()).put("inputs",inputs)
            .put("requestId",owner.getString("requestId")).put("memory_bytes",owner.optLong("memory_bytes",32L<<20));
        if(forSource)request.put("includeSourceExpression",true);
        JSONObject output=invoke.call(request),receipt=output.optJSONObject("receipt");
        if(!Boolean.TRUE.equals(output.opt("verified"))||!descriptor.getString("expectedRevision").equals(output.opt("revision"))
            ||receipt==null||!(receipt.opt("result") instanceof Integer||receipt.opt("result") instanceof Long))
            return unresolved(result,"Execution did not produce a verified integer for "+name+".");
        JSONObject live=store.metadataSnapshot().getJSONObject("records").optJSONObject(recordId);
        JSONObject current=live==null?null:ControlNativeCognition.qualifiedRetainedInvocation(live);
        if(current==null||rank(live,current,project,conversation)!=best||
           !descriptor.getString("expectedRevision").equals(current.opt("expectedRevision"))||
           !descriptor.getString("source_generation").equals(current.opt("source_generation")))
            return unresolved(result,"The retained mechanism is no longer active.");
        if(forSource)return new JSONObject().put("skill_id",name).put("domain",domain)
            .put("revision",output.getString("revision")).put("expression",output.getJSONObject("sourceExpression"))
            .put("inputs",inputs).put("result",receipt.get("result"));
        discourse.remove("pendingSkillInputs");
        linkSkillEvidence(discourse,recordId);
        JSONObject observed=new JSONObject().put("skill_id",descriptor.getString("skill_id")).put("inputs",inputs)
            .put("revision",output.getString("revision")).put("result",receipt.get("result"));
        context.put("discourse",discourse.put("lastInvocation",observed).put("lastValue",receipt.get("result")));
        result.put("verified",true).put("invocation",observed).put("receipt",receipt);
        return delivered(result,"verified-execution",descriptor.getString("skill_id")+" = "+receipt.get("result"));
    }
    private static void linkSkillEvidence(JSONObject discourse,String recordId)throws Exception{
        JSONArray ids=discourse.optJSONArray("record_ids");
        if(ids==null)discourse.put("record_ids",ids=new JSONArray());
        for(int i=0;i<ids.length();i++)if(recordId.equals(ids.opt(i)))return;
        ids.put(recordId);
    }
    private static JSONObject observed(Context app,JSONObject owner,JSONObject plan,JSONObject result,
                                       ControlNativeCognition.Kernel invoke,java.util.List<AssistantActionRecord> live)throws Exception{
        String id=plan.optString("request_id","");
        if(plan.isNull("request_id"))id="";
        AssistantActionRecord found=null;
        if(live==null){
            AssistantConversation chat=ControlAssistantMemory.loadConversation(app,owner.getString("conversation_id"));
            if(!chat.project.equals(owner.optString("project","General")))return unresolved(result,"Conversation project changed.");
            for(AssistantConversation.Message m:chat.messages){
                if(m.actionRecord!=null&&(id.isEmpty()||id.equals(m.actionRecord.requestId)))found=m.actionRecord;
            }
        }else for(AssistantActionRecord record:live)if(id.isEmpty()||id.equals(record.requestId))found=record;
        if(found==null)return unresolved(result,"No matching plugin receipt in this conversation.");
        if(plan.optBoolean("refresh",false)){
            JSONObject latest=invoke.call(new JSONObject().put("operation","ecosystem.observe")
                .put("request_id",found.requestId).put("package",found.appPackage));
            if(!found.requestId.equals(latest.opt("request_id"))||!found.appPackage.equals(latest.opt("package")))
                return unresolved(result,"The observed operation did not match the saved receipt.");
            found=found.observed(latest.optString("status","outcome_unknown")).withData(AssistantPartnerEvidence.capture(found,latest));
        }
        StringBuilder text=new StringBuilder(found.appPackage).append(" / ").append(found.action)
            .append("\nSubmission ").append(found.submission).append(" · last observation ").append(found.observation);
        if(!found.data.isEmpty()){
            JSONObject data=new JSONObject(found.data);
            if("provider_reported_metadata_only".equals(data.opt("scope"))){
                text.append("\nReported values at ").append(java.time.Instant.ofEpochMilli(data.getLong("observed_at_ms")));
                appendObservations(text,"",data.getJSONObject("values"));
            }
        }
        boolean pending=java.util.Set.of("accepted","running","queued","pending").contains(found.observation);
        if(pending)text.append("\nThe operation is still pending. Check its receipt again without resubmitting.");
        else if("completed".equals(found.observation))text.append("\nThe provider reports completion. Output verification is separate.");
        else text.append("\nCompletion is unconfirmed. Check the original operation before retrying.");
        result.put("providerRequestId",found.requestId).put("providerObservation",found.observation)
            .put("worldEffectsExecuted",false).put("outputVerified",false);
        return delivered(result,"provider-observation",text.toString());
    }
    private static void appendObservations(StringBuilder out,String prefix,JSONObject values)throws Exception{
        for(java.util.Iterator<String> it=values.keys();it.hasNext();){
            String key=it.next();Object value=values.get(key);
            if(!key.matches("[A-Za-z0-9_]+"))continue;
            String label=prefix+key.replace('_',' ');
            if(value instanceof JSONObject nested)appendObservations(out,label+" / ",nested);
            else if(value instanceof Number||value instanceof Boolean)out.append("\n").append(label).append(" = ").append(value);
        }
    }
    private static int rank(JSONObject row,JSONObject candidate,String project,String conversation){
        if(candidate==null||!"memory".equals(row.optString("category"))||!project.equals(row.opt("project"))||
           !project.equals(candidate.opt("project")))return 0;
        String scope=row.optString("scope");
        return conversation.equals(candidate.opt("conversation_id"))&&scope.equals("conversation:"+conversation)?2:
            !candidate.has("conversation_id")&&scope.startsWith("task:")?1:0;
    }
    private static JSONObject catalog(ControlCognitiveStore store,JSONObject owner,JSONObject plan,
                                      JSONObject result,ControlNativeCognition.Kernel invoke)throws Exception{
        java.util.SortedSet<String> lines=new java.util.TreeSet<>();
        if("skills".equals(plan.opt("resource"))){
            JSONObject rows=store.metadataSnapshot().getJSONObject("records");
            for(java.util.Iterator<String> it=rows.keys();it.hasNext();){
                JSONObject row=rows.getJSONObject(it.next()),descriptor=ControlNativeCognition.qualifiedRetainedInvocation(row);
                if(rank(row,descriptor,owner.optString("project","General"),owner.getString("conversation_id"))>0)
                    lines.add(descriptor.getString("skill_id")+" · "+descriptor.getJSONObject("domain"));
            }
        }else{
            JSONArray apps=invoke.call(new JSONObject().put("operation","ecosystem.discover")).getJSONArray("apps");
            for(int i=0;i<apps.length();i++){
                JSONObject row=apps.getJSONObject(i);
                if(!row.optBoolean("approved"))continue;
                String pkg=row.getString("package");
                try{
                    JSONObject pack=invoke.call(new JSONObject().put("operation","ecosystem.capabilities").put("package",pkg));
                    if(!pack.optBoolean("ok")||!pack.optBoolean("owner_approved")||!pack.optBoolean("capabilities_available"))continue;
                    JSONArray actions=pack.getJSONArray("actions");
                    for(int j=0;j<actions.length();j++){
                        String name=actions.getJSONObject(j).getString("name");
                        if(name.matches("[a-z][a-z0-9_.-]*")&&AppBridge.uniqueAction(actions,name))lines.add(pkg+" · "+name);
                    }
                }catch(InterruptedException stopped){throw stopped;}
                catch(Exception unavailable){lines.add(pkg+" · capabilities unavailable");}
            }
        }
        return delivered(result,"catalog",lines.isEmpty()?"No matching entries in the current scope.":String.join("\n",lines));
    }
    private static JSONObject proposal(Context app,JSONObject plan,JSONObject result,ControlNativeCognition.Kernel invoke)throws Exception{
        String partner=plan.getString("partner"),action=plan.getString("action");
        JSONArray apps=invoke.call(new JSONObject().put("operation","ecosystem.discover")).getJSONArray("apps");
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
        result.put("authorizationPending",true).put("providerCompleted",false)
            .put("partnerPackage",selected).put("partnerAction",action);
        return result.put("answer",text).put("answers",new JSONObject().put("status","reviewable-proposal"));
    }
}
