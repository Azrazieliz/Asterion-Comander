package com.asterion.control;

import android.content.Context;
import org.json.*;

/** Contextual, live, explicitly selected provider result. Pack declarations are
 * not permissions, provider claims are not independent outcome evidence. */
final class ControlTypedToolEvidence {
    private ControlTypedToolEvidence(){}
    private static final String PROJECT="cognition.integration.typed_partner.project_outcome";
    private static JSONObject current(Context app,String project,String conversation,String pkg,String requestId)throws Exception{
        if(project.isBlank()||conversation.isBlank()||pkg.isBlank()||requestId.isBlank())
            throw new SecurityException("Exact current conversation and original operation receipt required.");
        AssistantConversation chat=ControlAssistantMemory.loadConversation(app,conversation);
        if(!project.equals(chat.project))throw new SecurityException("Conversation project changed.");
        AssistantActionRecord found=null;
        for(AssistantConversation.Message m:chat.messages){
            AssistantActionRecord r=m.actionRecord;
            if(r==null||!requestId.equals(r.requestId))continue;
            if(!pkg.equals(r.appPackage)||(found!=null&&!found.action.equals(r.action)))
                throw new SecurityException("Conflicting original operation receipt.");
            found=r;
        }
        if(found==null)throw new SecurityException("Select an original operation in this conversation.");
        JSONObject status=AppBridge.operation(app,pkg,requestId,false);
        JSONObject result=status.optJSONObject("typed_outcome");
        if(result==null||!pkg.equals(result.optString("package"))||!requestId.equals(result.optString("requestId"))
            ||!found.action.equals(result.optString("action")))
            throw new SecurityException("Current original typed outcome unavailable.");
        return result;
    }
    static JSONObject preview(JSONObject outcome,ControlNativeCognition.Kernel call)throws Exception{
        return call.call(new JSONObject().put("operation",PROJECT).put("typedOutcome",outcome));
    }
    private static JSONObject projection(JSONObject outcome,JSONObject selection,ControlNativeCognition.Kernel call)throws Exception{
        JSONArray pins=selection.getJSONArray("fieldDigests");
        if(pins.length()==0)throw new SecurityException("Select exact original outcome fields.");
        JSONObject result=call.call(new JSONObject().put("operation",PROJECT).put("typedOutcome",outcome)
            .put("scopeDigest",selection.getString("scopeDigest")).put("selectedFieldDigests",pins));
        if(!"selected-typed-partner-outcome-projection".equals(result.optString("state"))
            ||result.optBoolean("externalEffectsAuthorized",true)||result.optBoolean("newRetentionAuthorityGranted",true))
            throw new SecurityException("Original selected outcome projection was not established.");
        return result;
    }
    static JSONObject review(Context app,String project,String conversation,String pkg,String id,ControlNativeCognition.Kernel call)throws Exception{
        return preview(current(app,project,conversation,pkg,id),call);
    }
    static JSONObject select(Context app,String project,String conversation,JSONObject selection,ControlNativeCognition.Kernel call)throws Exception{
        return projection(current(app,project,conversation,selection.getString("package"),selection.getString("requestId")),selection,call);
    }
    static JSONObject followUp(Context app,String project,String conversation,JSONObject selection,ControlNativeCognition.Kernel call)throws Exception{
        String pkg=selection.getString("package");
        JSONObject outcome=current(app,project,conversation,pkg,selection.getString("requestId"));
        JSONObject selected=projection(outcome,selection,call);
        JSONObject pack=AppBridge.capabilities(app,pkg);
        String revision=pack.getString("authority_revision");
        if(!pack.optBoolean("ok")||!pack.optBoolean("owner_approved")||!pack.optBoolean("capabilities_available")
            ||!revision.equals(outcome.getString("authorityRevision")))
            throw new SecurityException("Original partner declaration or approval changed.");
        JSONArray actions=pack.getJSONArray("actions"),unique=new JSONArray();
        for(int i=0;i<actions.length();i++){
            JSONObject row=actions.getJSONObject(i);
            if(AppBridge.uniqueAction(actions,row.getString("name")))unique.put(row);
        }
        JSONObject catalog=call.call(new JSONObject().put("operation","cognition.integration.catalog.compose").put("worker",JSONObject.NULL)
            .put("partners",new JSONArray().put(new JSONObject().put("package",pkg).put("name",pkg)
                .put("ownerApproved",true).put("authorityRevision",revision).put("actions",unique))));
        String action=outcome.getJSONObject("typedContract").getString("follow_up_action");
        JSONObject descriptor=null;
        JSONArray descriptors=catalog.getJSONArray("descriptors");
        for(int i=0;i<descriptors.length();i++){
            JSONObject row=descriptors.getJSONObject(i);
            if(pkg.equals(row.optString("partner"))&&action.equals(row.optString("action"))){
                if(descriptor!=null)throw new SecurityException("Ambiguous follow-up declaration.");
                descriptor=row;
            }
        }
        if(descriptor==null)throw new SecurityException("Original declared follow-up is unavailable.");
        JSONArray witnesses=selected.getJSONArray("selectedFieldWitnesses"),pointers=new JSONArray();
        for(int i=0;i<witnesses.length();i++)pointers.put(witnesses.getJSONObject(i).getString("originalPointer"));
        JSONObject proposal=call.call(new JSONObject().put("operation","cognition.integration.typed_partner.follow_up")
            .put("typedOutcome",outcome).put("followUpDescriptor",descriptor).put("selectedOriginalPointers",pointers));
        return proposal.put("originalSelectionDigest",selected.getString("projectionDigest"));
    }
}
