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
    static boolean hasModel(JSONObject request){return retained(request)&&!request.optString("documentModelTaskId","").isEmpty();}
    static JSONObject modelRequest(ControlCognitiveTasks tasks,ControlCognitiveStore store,String sourceId,String modelTaskId,String revision)throws Exception{
        JSONObject task=ControlLanguageTrial.candidate(tasks,modelTaskId,revision),parent=task.getJSONObject("request"),result=task.getJSONObject("result"),model=result.getJSONObject("model");
        if(!ControlLanguageTrial.supportedModelResult(result)||!parent.optString("conversation_id","").isEmpty())throw new SecurityException("Select independently supported project-retained model evidence");
        ControlRepositoryAcquisition.validateGroundingCurrent(tasks,store,parent);
        String project=parent.optString("project","General");JSONObject source=store.sourceSnapshot(sourceId);
        if(source==null||!"project".equals(source.opt("kind"))||!project.equals(source.opt("project"))||!source.optString("conversation_id","").isEmpty())
            throw new SecurityException("Select an exact retained original document in this project");
        String text=source.getString("text");JSONObject metadata=store.evidenceMetadata();
        JSONObject provenance=ControlNativeCognition.evidenceDependencies(metadata,parent,model);
        JSONArray sourceIds=provenance.getJSONArray("source_ids"),recordIds=provenance.getJSONArray("record_ids");
        validateProjectModelSources(metadata,project,sourceIds,recordIds);
        java.util.TreeSet<String> joined=new java.util.TreeSet<>();joined.add(sourceId);
        for(int i=0;i<sourceIds.length();i++)joined.add(sourceIds.getString(i));
        JSONObject request=request(sourceId,project,"",source.getString("revision"),source.getString("sha256"),text.getBytes(StandardCharsets.UTF_8).length,"auto");
        return request.put("ownerDocumentModelPermission",true).put("documentModelTaskId",modelTaskId).put("documentModelRevision",revision)
            .put("documentModelResultDigest",ControlCognitiveTasks.requestSha256(result)).put("documentModelDigest",ControlCognitiveTasks.requestSha256(model))
            .put("documentModelBytes",model.toString().getBytes(StandardCharsets.UTF_8).length).put("documentModelSourceIds",sourceIds)
            .put("documentModelRecordIds",recordIds).put("sourceDependencies",new JSONArray(joined)).put("record_ids",recordIds);
    }
    private static void validateProjectModelSources(JSONObject metadata,String project,JSONArray ids,JSONArray records)throws Exception{
        for(int i=0;i<ids.length();i++){
            JSONObject row=metadata.getJSONObject("sources").optJSONObject(ids.getString(i));
            if(row==null||!(("project".equals(row.opt("kind"))&&project.equals(row.opt("project"))&&row.optString("conversation_id","").isEmpty())||
                ("device".equals(row.opt("kind"))&&"Control".equals(row.opt("project")))))throw new SecurityException("Model depends on evidence outside retained project scope");
        }
        for(int i=0;i<records.length();i++){
            JSONObject row=metadata.getJSONObject("records").optJSONObject(records.getString(i));
            if(row==null||!row.optBoolean("active",true)||(!(project.equals(row.opt("project"))&&("project:"+project).equals(row.opt("scope")))&&
                !("Control".equals(row.opt("project"))&&"device:control".equals(row.opt("scope")))))throw new SecurityException("Model record is outside retained project scope");
        }
    }
    static JSONObject hydrateModel(ControlCognitiveTasks tasks,ControlCognitiveStore store,JSONObject request)throws Exception{
        if(!hasModel(request)||!Boolean.TRUE.equals(request.opt("ownerDocumentModelPermission")))throw new SecurityException("Owner-admitted project model required");
        JSONObject task=ControlLanguageTrial.candidate(tasks,request.getString("documentModelTaskId"),request.getString("documentModelRevision")),
            parent=task.getJSONObject("request"),result=task.getJSONObject("result"),model=result.getJSONObject("model");
        if(!ControlLanguageTrial.supportedModelResult(result)||!request.getString("project").equals(parent.opt("project"))||
            !request.getString("documentModelResultDigest").equals(ControlCognitiveTasks.requestSha256(result))||
            !request.getString("documentModelDigest").equals(ControlCognitiveTasks.requestSha256(model))||
            request.getLong("documentModelBytes")!=model.toString().getBytes(StandardCharsets.UTF_8).length)
            throw new SecurityException("Selected document interpretation model changed");
        ControlRepositoryAcquisition.validateGroundingCurrent(tasks,store,parent);
        JSONObject metadata=store.evidenceMetadata();JSONObject actual=ControlNativeCognition.evidenceDependencies(metadata,parent,model);
        JSONArray ids=request.getJSONArray("documentModelSourceIds"),records=request.getJSONArray("documentModelRecordIds");
        validateProjectModelSources(metadata,request.getString("project"),ids,records);
        if(!ControlCognitiveTasks.requestSha256(actual).equals(ControlCognitiveTasks.requestSha256(new JSONObject().put("source_ids",ids).put("record_ids",records))))
            throw new SecurityException("Selected document interpretation model evidence changed");
        java.util.TreeSet<String> joined=new java.util.TreeSet<>();joined.add(request.getString("sourceRoot"));for(int i=0;i<ids.length();i++)joined.add(ids.getString(i));
        if(!ControlCognitiveTasks.requestSha256(new JSONObject().put("sources",new JSONArray(joined))).equals(ControlCognitiveTasks.requestSha256(new JSONObject().put("sources",request.getJSONArray("sourceDependencies")))))
            throw new SecurityException("Selected document interpretation source closure changed");
        validateCurrent(store,request);return model;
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
        String root=request.getString("sourceRoot");JSONObject source=store.sourceMetadataFor(java.util.List.of(root)).optJSONObject(root);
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
        if(model.isBlank()||hasModel(request)&&!model.equals(request.opt("documentModelRevision"))||facts==null||rules==null||records==null||progress==null||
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
        if(hasModel(request))evidence.put("modelTaskId",request.getString("documentModelTaskId")).put("modelResultDigest",request.getString("documentModelResultDigest"))
            .put("modelDigest",request.getString("documentModelDigest"));
        String id="document-claims:"+rawDigest(root+"\n"+model+"\n"+ControlCognitiveTasks.requestSha256(evidence));
        JSONObject record=new JSONObject().put("id",id).put("project",request.getString("project")).put("subject",root)
            .put("native_origin",ControlProjectKnowledge.SCHEMA).put("predicate",ControlProjectKnowledge.PREDICATE).put("epistemic","hypothesis").put("value",evidence)
            .put("text","Native conditional source claims: "+facts.length()+" assertions, "+rules.length()+" rules, "+
                progress.getInt("unresolvedSegments")+" unresolved passages. Source truth not independently verified.")
            .put("source_ids",hasModel(request)?request.getJSONArray("sourceDependencies"):new JSONArray().put(root)).put("importance",.65);
        if(hasModel(request))record.put("record_ids",request.getJSONArray("documentModelRecordIds"));
        return record;
    }
}
