package com.asterion.control;

import org.json.JSONArray;
import org.json.JSONObject;

/** A reference to the exact delivered ordinary source portfolio, not another
 * copy of source code and not authority to execute or publish. */
final class AssistantRetainedGeneratedSource {
    private static final String SCHEMA="asterion.control.retained-chat-generated-source/1";
    record Digests(String result,String portfolio){}
    private static boolean sha(String value){return value!=null&&value.matches("[0-9a-f]{64}");}
    static boolean generated(JSONObject proposal){
        JSONArray choices=proposal==null?null:proposal.optJSONArray("reviewedGeneratedSourceAlternatives");
        return choices!=null&&choices.length()>0;
    }
    static Digests digests(JSONObject result,JSONObject proposal,String taskId){
        if(!generated(proposal)||result==null||taskId==null||taskId.isBlank()||!taskId.equals(result.opt("taskId")))return null;
        try{return new Digests(ControlCognitiveTasks.requestSha256(result),ControlCognitiveTasks.requestSha256(proposal));}
        catch(Exception unavailable){return null;}
    }
    static JSONObject bind(AssistantConversation owner,AssistantConversation.Message question,AssistantConversation.Message reply,Digests pins){
        if(pins==null||!sha(pins.result())||!sha(pins.portfolio()))return null;
        try{
            JSONObject receipt=new JSONObject().put("schema",SCHEMA).put("project",owner.project).put("conversation",owner.id)
                .put("question",question.id).put("reply",reply.id).put("task",reply.nativeTaskId)
                .put("questionSha256",AssistantConversation.exactLanguageTextSha(question.text))
                .put("replySha256",AssistantConversation.exactLanguageTextSha(reply.text))
                .put("resultSha256",pins.result()).put("portfolioSha256",pins.portfolio());
            return current(receipt,owner,question,reply)?receipt:null;
        }catch(Exception unavailable){return null;}
    }
    static boolean current(JSONObject receipt,AssistantConversation owner,AssistantConversation.Message question,AssistantConversation.Message reply){
        try{
            if(receipt==null||owner.privateWindows()||owner.project.isBlank()||"*".equals(owner.project))return false;
            int index=owner.messages.indexOf(reply);
            return index>0&&owner.messages.get(index-1)==question&&"user".equals(question.role)&&"assistant".equals(reply.role)&&
                java.util.Set.of("completed","unresolved").contains(reply.state)&&!question.text.isBlank()&&question.sourceId.isEmpty()&&question.reviewedSources==null&&
                !reply.visual&&!reply.reviewedEvidence&&!reply.captureComparison&&!reply.nativeTaskId.isBlank()&&
                SCHEMA.equals(receipt.opt("schema"))&&owner.project.equals(receipt.opt("project"))&&owner.id.equals(receipt.opt("conversation"))&&
                question.id.equals(receipt.opt("question"))&&reply.id.equals(receipt.opt("reply"))&&reply.nativeTaskId.equals(receipt.opt("task"))&&
                AssistantConversation.exactLanguageTextSha(question.text).equals(receipt.opt("questionSha256"))&&
                AssistantConversation.exactLanguageTextSha(reply.text).equals(receipt.opt("replySha256"))&&
                sha(receipt.optString("resultSha256"))&&sha(receipt.optString("portfolioSha256"));
        }catch(Exception unavailable){return false;}
    }
    static boolean exactPortfolio(JSONObject receipt,JSONObject result,JSONObject proposal){
        if(receipt==null)return false;
        Digests actual=digests(result,proposal,receipt.optString("task"));
        return actual!=null&&actual.result().equals(receipt.opt("resultSha256"))&&actual.portfolio().equals(receipt.opt("portfolioSha256"));
    }
}
