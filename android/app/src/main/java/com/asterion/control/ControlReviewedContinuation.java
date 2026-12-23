package com.asterion.control;

import org.json.JSONArray;
import org.json.JSONObject;

/** Exact source-grounded Chat context, stored only by the encrypted history
 * owner after a delivered history-enabled turn. The original model and
 * specialist source bodies are not duplicated. Temporary image permissions
 * cannot be revived by a saved context. */
final class ControlReviewedContinuation {
    private static final String SCHEMA="asterion.control.reviewed-continuation/1";
    private ControlReviewedContinuation(){}
    private static boolean covered(JSONObject context,JSONObject pins){
        JSONArray dependencies=context.optJSONArray("sourceDependencies");
        if(dependencies==null||pins.length()!=4||pins.optJSONArray("backing")==null)return false;
        java.util.HashSet<String> roots=new java.util.HashSet<>();
        for(String field:new String[]{"project","work","repositories"}){
            JSONArray rows=pins.optJSONArray(field);if(rows==null)return false;
            for(int i=0;i<rows.length();i++){
                JSONObject row=rows.optJSONObject(i);if(row==null)return false;
                if("repositories".equals(field)){
                    JSONArray repoRoots=row.optJSONArray("sourceRoots");if(repoRoots==null)return false;
                    for(int j=0;j<repoRoots.length();j++)if(repoRoots.opt(j) instanceof String root)roots.add(root);else return false;
                }else if(row.opt("sourceRoot") instanceof String root)roots.add(root);else return false;
            }
        }
        // These backing roots are recomputed by the original selected Work
        // owner on restore, never interpreted as extra selected source content.
        JSONArray backing=pins.optJSONArray("backing");
        for(int i=0;i<backing.length();i++){
            if(!(backing.opt(i) instanceof String root)||root.isBlank())return false;
            if(root.startsWith("reviewed-work:")&&pins.optJSONArray("work").length()>0)roots.add(root);
        }
        for(int i=0;i<dependencies.length();i++){
            if(!(dependencies.opt(i) instanceof String source)||source.isBlank())return false;
            // Captured image facts remain live only for the existing volatile
            // turn. There is no durable original-frame permission to reopen.
            if(source.startsWith("reviewed-image:")||source.startsWith("reviewed-work-status:")||source.startsWith("reviewed-connection-status:"))return false;
            if((source.startsWith("reviewed-project:")||source.startsWith("reviewed-repository:")||source.startsWith("reviewed-work:"))&&!roots.contains(source))return false;
        }
        return true;
    }
    static JSONObject create(String project,String conversation,String reply,JSONObject context,JSONObject pins)throws Exception{
        return create(project,conversation,reply,context,pins,null);
    }
    /** The optional search proposal is a verified native consequence of the
     * exact delivered context, not a parsed quotation or execution grant. */
    static JSONObject create(String project,String conversation,String reply,JSONObject context,JSONObject pins,JSONObject nativeResult)throws Exception{
        if(context==null||pins==null||project==null||project.isBlank()||conversation==null||conversation.isBlank()||reply==null||reply.isBlank()||
            context.optJSONObject("knowledge")==null||context.optJSONObject("selfModel")==null||context.optString("modelRevision").isBlank()||!covered(context,pins))return null;
        JSONObject retained=new JSONObject(context.toString());
        // Retained model and Work references are resolved by the original owner.
        retained.remove("model");
        JSONObject body=new JSONObject().put("schema",SCHEMA).put("project",project).put("conversation",conversation).put("replyId",reply)
            .put("context",retained).put("pins",new JSONObject(pins.toString()));
        if(nativeResult!=null){
            String research=ControlCognitivePresentation.nativeResearchQuery(nativeResult);
            JSONObject actual=nativeResult.optJSONObject("context");
            if(research!=null&&actual!=null&&ControlCognitiveTasks.requestSha256(context).equals(ControlCognitiveTasks.requestSha256(actual))){
                body.put("researchQuery",AssistantResearchPlan.query(research));
                String question=ControlCognitivePresentation.nativeResearchQuestionSha256(nativeResult);
                if(!question.isEmpty())body.put("researchQuestionSha256",question);
            }
        }
        return new JSONObject().put("body",body).put("digest",ControlCognitiveTasks.requestSha256(body));
    }
    /** The encrypted context's reverse-dependency index uses only opaque
     * hashes of actual immutable source/task/record identities. */
    static java.util.Set<String> dependencies(JSONObject record)throws Exception{
        JSONObject body=record.getJSONObject("body"),context=body.getJSONObject("context"),pins=body.getJSONObject("pins");
        java.util.TreeSet<String> ids=new java.util.TreeSet<>();
        JSONArray sources=context.getJSONArray("sourceDependencies");
        for(int i=0;i<sources.length();i++)ids.add(sources.getString(i));
        for(String field:new String[]{"reviewedCanonicalRecord","reviewedNativeModelTaskId","retainedLanguageModelSource"}){
            String id=context.optString(field,"");if(!id.isBlank())ids.add(id);
        }
        for(String field:new String[]{"reviewedProjectClaimPins","projectKnowledgePins"}){
            JSONArray claims=context.optJSONArray(field);
            for(int i=0;claims!=null&&i<claims.length();i++){
                JSONObject claim=claims.getJSONObject(i);
                for(String key:new String[]{"recordId","sourceRoot","sourceId"}){String id=claim.optString(key,"");if(!id.isBlank())ids.add(id);}
            }
        }
        JSONObject discourse=context.optJSONObject("discourse");JSONArray records=discourse==null?null:discourse.optJSONArray("record_ids");
        for(int i=0;records!=null&&i<records.length();i++)ids.add(records.getString(i));
        for(String field:new String[]{"project","work","repositories"}){
            JSONArray rows=pins.getJSONArray(field);
            for(int i=0;i<rows.length();i++){
                JSONObject row=rows.getJSONObject(i);
                for(String key:new String[]{"taskId","sourceRoot","originalRoot"}){String id=row.optString(key,"");if(!id.isBlank())ids.add(id);}
                JSONArray roots=row.optJSONArray("sourceRoots");for(int j=0;roots!=null&&j<roots.length();j++)ids.add(roots.getString(j));
            }
        }
        JSONArray backing=pins.getJSONArray("backing");for(int i=0;i<backing.length();i++)ids.add(backing.getString(i));
        return ids;
    }
    static JSONObject validate(JSONObject record,String project,String conversation,String reply)throws Exception{
        if(record==null||record.length()!=2)return null;
        JSONObject body=record.optJSONObject("body");
        if(body==null||body.length()!=6+(body.has("researchQuery")?1:0)+(body.has("researchQuestionSha256")?1:0)||
            body.has("researchQuestionSha256")&&(!body.has("researchQuery")||!body.optString("researchQuestionSha256").matches("[0-9a-f]{64}"))||
            !SCHEMA.equals(body.opt("schema"))||!project.equals(body.opt("project"))||
            !conversation.equals(body.opt("conversation"))||!reply.equals(body.opt("replyId"))||
            !(record.opt("digest") instanceof String digest)||!digest.equals(ControlCognitiveTasks.requestSha256(body)))return null;
        if(body.has("researchQuery"))try{
            if(!(body.opt("researchQuery") instanceof String search)||!search.equals(AssistantResearchPlan.query(search)))return null;
        }catch(IllegalArgumentException invalid){return null;}
        JSONObject context=body.optJSONObject("context"),pins=body.optJSONObject("pins");
        if(context==null||context.has("model")||pins==null||context.optJSONObject("knowledge")==null||
            context.optJSONObject("selfModel")==null||context.optString("modelRevision").isBlank()||!covered(context,pins))return null;
        return new JSONObject(body.toString());
    }
}
