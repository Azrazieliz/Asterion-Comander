package com.asterion.control;

import java.nio.charset.StandardCharsets;
import org.json.JSONArray;
import org.json.JSONObject;

/** Host authority for native conditional acquisition of one retained document.
 * The queue contains a source reference, not a second copy of the plaintext.
 * The resulting memory is explicitly a hypothesis, never an observed fact. */
final class ControlDocumentAcquisition {
    private ControlDocumentAcquisition(){}
    private static String rawDigest(String text)throws Exception{
        StringBuilder out=new StringBuilder();for(byte b:java.security.MessageDigest.getInstance("SHA-256").digest(text.getBytes(StandardCharsets.UTF_8)))
            out.append(String.format(java.util.Locale.ROOT,"%02x",b&255));return out.toString();
    }
    static final String OPERATION="cognition.language.document.acquire";
    static boolean retained(JSONObject request){
        return OPERATION.equals(request.opt("operation"))&&Boolean.TRUE.equals(request.opt("retainedDocument"));
    }
    static JSONObject request(String root,String project,String conversation,String revision,String digest,long bytes,String language)throws Exception{
        JSONObject request=new JSONObject().put("operation",OPERATION).put("retainedDocument",true)
            .put("sourceRoot",root).put("sourceRevision",revision).put("sourceSha256",digest).put("sourceBytes",bytes)
            .put("project",project).put("sourceDependencies",new JSONArray().put(root));
        if(!conversation.isEmpty())request.put("conversation_id",conversation);
        if(!language.isEmpty()&&!language.equals("auto")&&!language.equals("text"))request.put("language",language);
        return request;
    }
    private static void validate(JSONObject request,JSONObject source)throws Exception{
        if(!retained(request)||source==null||!request.getString("sourceRoot").equals(source.opt("id"))||
            !request.getString("sourceSha256").equals(source.opt("sha256"))||
            !request.getString("sourceRevision").equals(source.opt("revision"))||
            !request.getString("project").equals(source.opt("project")))throw new SecurityException("retained_document_revision_revoked");
        String conversation=request.optString("conversation_id","");
        if(conversation.isEmpty()){
            if(!"project".equals(source.opt("kind"))||!source.optString("conversation_id","").isEmpty())
                throw new SecurityException("retained_document_scope_changed");
        }else if(!"conversation".equals(source.opt("kind"))||!conversation.equals(source.opt("conversation_id")))
            throw new SecurityException("retained_document_scope_changed");
    }
    static void validateCurrent(ControlCognitiveStore store,JSONObject request)throws Exception{
        JSONObject source=store.metadataSnapshot().getJSONObject("sources").optJSONObject(request.getString("sourceRoot"));
        validate(request,source);
    }
    static String hydrate(ControlCognitiveStore store,JSONObject request)throws Exception{
        JSONObject source=store.sourceSnapshot(request.getString("sourceRoot"));validate(request,source);
        String content=source.getString("text");
        long bytes=content.getBytes(StandardCharsets.UTF_8).length;
        Object extent=request.opt("sourceBytes");
        if(!(extent instanceof Integer||extent instanceof Long)||bytes!=((Number)extent).longValue()||!rawDigest(content).equals(request.getString("sourceSha256")))
            throw new SecurityException("retained_document_extent_or_digest_changed");
        return content;
    }
    private static boolean sourceClaim(JSONObject row,String root){
        if(row==null||!"hypothesis".equals(row.opt("epistemic")))return false;
        JSONArray sources=row.optJSONArray("sources");
        for(int i=0;sources!=null&&i<sources.length();i++)if(root.equals(sources.opt(i)))return true;
        return false;
    }
    static JSONObject conditionalRecord(JSONObject request,JSONObject result)throws Exception{
        if(!retained(request)||result==null||!"completed".equals(result.opt("state"))||
            !Boolean.TRUE.equals(result.opt("complete"))||!Boolean.FALSE.equals(result.opt("sourceTruthIndependentlyEstablished"))||
            !Boolean.FALSE.equals(result.opt("externalEffectsAuthorized"))||
            !request.getString("sourceRoot").equals(result.opt("sourceRoot"))||
            !request.getString("sourceRevision").equals(result.opt("sourceRevision"))||
            !request.getString("sourceSha256").equals(result.opt("sourceSha256")))return null;
        String root=request.getString("sourceRoot"),model=result.optString("modelRevision");
        JSONArray facts=result.optJSONArray("facts"),rules=result.optJSONArray("rules"),records=result.optJSONArray("records");
        JSONObject progress=result.optJSONObject("progress");
        if(model.isBlank()||facts==null||rules==null||records==null||progress==null||
            progress.optInt("segmentsTotal",-1)!=records.length()||
            progress.optInt("segmentsCompleted",-1)!=records.length()||
            progress.optInt("unresolvedSegments",-1)<0||progress.optInt("unresolvedSegments",-1)>records.length())return null;
        for(int i=0;i<facts.length();i++)if(!sourceClaim(facts.optJSONObject(i),root))return null;
        for(int i=0;i<rules.length();i++)if(!sourceClaim(rules.optJSONObject(i),root))return null;
        JSONArray spans=new JSONArray();long last=0;
        for(int i=0;i<records.length();i++){
            JSONObject row=records.optJSONObject(i);
            if(row==null||!root.equals(row.opt("sourceRoot"))||!request.getString("sourceSha256").equals(row.opt("sourceSha256"))||
                !request.getString("sourceRevision").equals(row.opt("sourceRevision")))return null;
            long a=row.optLong("byteStart",-1),b=row.optLong("byteEnd",-1);
            if(a<last||b<=a||b>request.getLong("sourceBytes"))return null;
            last=b;
            JSONObject span=new JSONObject().put("id",row.getString("id")).put("byteStart",a).put("byteEnd",b).put("state",row.getString("state"));
            if(row.has("factIds"))span.put("factIds",row.getJSONArray("factIds"));
            if(row.has("ruleIds"))span.put("ruleIds",row.getJSONArray("ruleIds"));
            spans.put(span);
        }
        JSONObject evidence=new JSONObject().put("schema","asterion.control.retained-conditional-document/1")
            .put("sourceRoot",root).put("sourceRevision",request.getString("sourceRevision")).put("sourceSha256",request.getString("sourceSha256"))
            .put("modelRevision",model).put("facts",facts).put("rules",rules).put("spans",spans)
            .put("unresolvedSegments",progress.getInt("unresolvedSegments"))
            .put("sourceTruthIndependentlyEstablished",false).put("externalEffectsAuthorized",false);
        String id="document-claims:"+rawDigest(root+"\n"+model+"\n"+ControlCognitiveTasks.requestSha256(evidence));
        return new JSONObject().put("id",id).put("project",request.getString("project")).put("subject",root)
            .put("native_origin",ControlProjectKnowledge.SCHEMA).put("predicate",ControlProjectKnowledge.PREDICATE).put("epistemic","hypothesis").put("value",evidence)
            .put("text","Native conditional source claims: "+facts.length()+" assertions, "+rules.length()+" rules, "+
                progress.getInt("unresolvedSegments")+" unresolved passages. Source truth not independently verified.")
            .put("source_ids",new JSONArray().put(root)).put("importance",.65);
    }
}
