package com.asterion.control;

import org.json.JSONArray;
import org.json.JSONObject;
import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;
import java.util.ArrayList;
import java.util.Iterator;
import java.util.List;
import java.util.Map;
import java.util.TreeMap;
import java.util.TreeSet;

/** Host-owned durable native source competence. Every original and independent
 * reference source file is pinned to live owner-reviewed project bytes; an
 * observation's own repair receipt is loaded from an actual settled Work task,
 * never supplied as a caller's fabricated native success. Native learning and
 * candidate verification remain in the Rust kernel. The existing encrypted
 * cognitive store owns publication, exact head supersession, and revocation. */
final class ControlSourceCompetence {
    static final String PREDICATE="native_source_competence_repertoire";
    static final String SCHEMA="asterion.control.host-source-competence/1";
    private static final String PREFIX="cognition.engineering.transfer.repertoire.";
    static final String OBSERVE=PREFIX+"observe",SOLVE=PREFIX+"solve",INSPECT=PREFIX+"inspect";
    @FunctionalInterface interface WorkReceipt {JSONObject task(String id)throws Exception;}
    record Admission(String project,String operation,String taskId,String priorId,String priorDigest,
                     JSONArray sourcePins,JSONArray repairTaskPins,JSONObject descriptor){}
    static boolean operation(String op){return OBSERVE.equals(op)||SOLVE.equals(op)||INSPECT.equals(op);}
    private static String text(JSONObject value,String name){String s=value.optString(name,"");if(s.isBlank())throw new SecurityException("source_competence_"+name+"_required");return s;}
    private static String hash(String value)throws Exception{
        byte[] digest=MessageDigest.getInstance("SHA-256").digest(value.getBytes(StandardCharsets.UTF_8));StringBuilder out=new StringBuilder();for(byte b:digest)out.append(String.format(java.util.Locale.ROOT,"%02x",b&255));return out.toString();
    }
    private static String canonical(Object v)throws Exception{
        if(v==null||v==JSONObject.NULL)return "null";
        if(v instanceof JSONObject o){TreeSet<String> keys=new TreeSet<>();Iterator<String> it=o.keys();while(it.hasNext())keys.add(it.next());StringBuilder s=new StringBuilder("{");for(String k:keys){if(s.length()>1)s.append(',');s.append(JSONObject.quote(k)).append(':').append(canonical(o.get(k)));}return s.append('}').toString();}
        if(v instanceof JSONArray a){StringBuilder s=new StringBuilder("[");for(int i=0;i<a.length();i++){if(i>0)s.append(',');s.append(canonical(a.get(i)));}return s.append(']').toString();}
        if(v instanceof String s)return JSONObject.quote(s);if(v instanceof Boolean b)return b.toString();if(v instanceof Number n)return JSONObject.numberToString(n);throw new SecurityException("source_competence_non_json_value");
    }
    static String identity(Object value)throws Exception{return hash(canonical(value));}
    private static boolean same(Object a,Object b)throws Exception{return canonical(a).equals(canonical(b));}
    private static JSONObject copy(JSONObject v)throws Exception{return new JSONObject(v.toString());}
    private static JSONArray sortedValues(Map<String,JSONObject> entries){JSONArray a=new JSONArray();for(JSONObject row:entries.values())a.put(row);return a;}
    private static TreeMap<String,JSONObject> pins(JSONArray rows)throws Exception{TreeMap<String,JSONObject> out=new TreeMap<>();if(rows==null)return out;for(int i=0;i<rows.length();i++){JSONObject row=rows.getJSONObject(i);String id=text(row,"id");if(out.put(id,copy(row))!=null)throw new SecurityException("duplicate_source_competence_pin");}return out;}
    private static JSONObject selectedScope(ControlCognitiveStore store,String project)throws Exception{
        // Metadata only; keep the exact project record visible even when the
        // previous head was superseded by an already committed task replay.
        JSONObject records=store.scopedHostPropertyRecords(project,PREDICATE),out=new JSONObject();
        Iterator<String> ids=records.keys();while(ids.hasNext()){String id=ids.next();JSONObject row=records.getJSONObject(id);
            if(PREDICATE.equals(row.opt("predicate"))&&project.equals(row.opt("project"))&&("project:"+project).equals(row.opt("scope"))){
                if(!SCHEMA.equals(row.opt("native_origin"))||!project.equals(row.opt("subject"))||!"memory".equals(row.opt("category")))throw new SecurityException("untrusted_source_competence_record");out.put(id,row);}}
        return out;
    }
    private static JSONObject head(JSONObject records)throws Exception{JSONObject selected=null;Iterator<String> ids=records.keys();while(ids.hasNext()){JSONObject row=records.getJSONObject(ids.next());if(row.optBoolean("active",true)){if(selected!=null)throw new SecurityException("ambiguous_source_competence_head");selected=row;}}return selected;}
    private static JSONObject priorPublication(JSONObject records,String taskId)throws Exception{JSONObject selected=null;Iterator<String> ids=records.keys();while(ids.hasNext()){JSONObject row=records.getJSONObject(ids.next()),value=row.optJSONObject("value");if(value!=null&&taskId.equals(value.opt("lastTaskId"))){if(selected!=null)throw new SecurityException("ambiguous_source_competence_task_publication");selected=row;}}return selected;}
    private static JSONObject value(JSONObject record)throws Exception{if(record==null)return new JSONObject();JSONObject v=record.getJSONObject("value");if(!SCHEMA.equals(v.opt("schema"))||!record.optString("project").equals(v.opt("project"))||!validRepertoire(v.optJSONObject("repertoire")))throw new SecurityException("source_competence_checkpoint_changed");return v;}
    private static boolean validRepertoire(JSONObject r){return r!=null&&r.optString("digest").matches("[0-9a-f]{64}")&&r.optJSONObject("body")!=null&&"asterion.control.retained-source-competence/1".equals(r.optJSONObject("body").opt("schema"));}
    static void sourceFileHashes(JSONObject snapshot,TreeSet<String> hashes)throws Exception{
        JSONArray files=snapshot.getJSONArray("files");if(files.length()==0)throw new SecurityException("source_competence_original_files_required");
        for(int i=0;i<files.length();i++){JSONObject file=files.getJSONObject(i);String text=file.getString("source");String sha=hash(text);if(file.has("sha256")&&!sha.equals(file.getString("sha256")))throw new SecurityException("source_competence_snapshot_bytes_changed");hashes.add(sha);}
    }
    static void verifySourcePins(ControlCognitiveStore store,String project,TreeMap<String,JSONObject> pins,TreeSet<String> needed)throws Exception{
        JSONObject live=store.sourceMetadataFor(pins.keySet());TreeSet<String> covered=new TreeSet<>();for(var item:pins.entrySet()){JSONObject pin=item.getValue(),row=live.optJSONObject(item.getKey());String sha=text(pin,"sha256");
            if(row==null||!sha.matches("[0-9a-f]{64}")||!sha.equals(row.opt("sha256"))||!project.equals(row.opt("project"))||!row.optString("conversation_id","").isBlank()||
                !row.optString("scope","").isBlank()&&!("project:"+project).equals(row.optString("scope"))&&!row.optString("scope").startsWith("task:")||!same(pin.opt("revision"),row.opt("revision")))throw new SecurityException("reviewed_source_competence_pin_changed");covered.add(sha);}
        if(needed!=null&&!covered.equals(needed))throw new SecurityException("source_competence_requires_exact_owner_reviewed_original_and_reference_bytes");
    }
    static JSONObject settledReceipt(WorkReceipt work,String project,String id)throws Exception{JSONObject task=work.task(id),request=task.optJSONObject("request"),result=task.optJSONObject("result");
        if(request==null||result==null||!project.equals(request.opt("project"))||request.has("conversation_id")&&!request.optString("conversation_id").isBlank()||
            !("completed".equals(task.opt("status"))||"blocked".equals(task.opt("status")))||task.optBoolean("workerActive",false)||task.optBoolean("deletionPending",false)||!task.optString("requestedControl","").isEmpty()||task.optString("operation").startsWith("revoked"))throw new SecurityException("source_competence_requires_live_settled_original_repair_work");
        String op=request.optString("operation");if("cognition.engineering.self.source_repair".equals(op)&&"asterion.control.native-self-source-admission-diagnosis/1".equals(result.opt("schema"))&&"native-self-source-repair-proposed".equals(result.opt("state"))){result=result.getJSONObject("isolatedNativeSourceRepair");op="cognition.engineering.repository.objective_repair";}boolean objective="cognition.engineering.repository.objective_repair".equals(op)&&"asterion.control.objective-source-repair/1".equals(result.opt("schema"))&&"objective-derived-isolated-repair-proposed".equals(result.opt("state"));
        boolean invented="cognition.engineering.transfer.invent_callable".equals(op)&&"asterion.control.invented-source-callable/1".equals(result.opt("schema"))&&"learned-invented-callable-source-proposed".equals(result.opt("state"));
        boolean retained=SOLVE.equals(op)&&"asterion.control.retained-repertoire-source-solution/1".equals(result.opt("schema"))&&"retained-source-competence-proposed".equals(result.opt("state"));
        if(!(objective||invented||retained)||!Boolean.FALSE.equals(result.opt("originalSnapshotModified"))||!Boolean.FALSE.equals(result.opt("publicationAuthorized")))throw new SecurityException("source_competence_requires_actual_native_source_proposal_receipt");return result;
    }
    private static void verifyTaskPins(WorkReceipt work,String project,TreeMap<String,JSONObject> pins)throws Exception{for(var p:pins.entrySet()){JSONObject receipt=settledReceipt(work,project,p.getKey());if(!identity(receipt).equals(p.getValue().opt("resultDigest")))throw new SecurityException("source_competence_prior_repair_task_changed");}}
    /** Public request admission never accepts raw checkpoints, native repair
     * receipts or asserted source-reference observations from the caller. */
    static void validateOwnerRequest(JSONObject request)throws Exception{
        String op=text(request,"operation");if(!operation(op)||request.has("repertoire")||request.has("repertoireAdmission")||request.has("nativeLearning")||request.has("checkpoint"))throw new SecurityException("owner_source_competence_checkpoint_is_host_owned");text(request,"project");
        if(request.has("conversation_id")&&!request.optString("conversation_id").isBlank())throw new SecurityException("source_competence_is_exact_project_scope_not_conversation");
        if(OBSERVE.equals(op)){JSONArray rows=request.getJSONArray("examples");if(rows.length()==0||rows.length()>32)throw new SecurityException("source_competence_examples_required");for(int i=0;i<rows.length();i++){JSONObject row=rows.getJSONObject(i);if(row.has("repairReceipt")||row.has("referenceEvidence")||row.has("cases"))throw new SecurityException("source_competence_prior_work_and_reference_must_be_host_validated");text(row,"repairTaskId");row.getJSONObject("snapshot");if(row.optBoolean("useRepositoryAuthoredEvidence",false)){if(row.has("referenceSnapshot")||row.has("referenceEntry"))throw new SecurityException("choose_original_authored_tests_or_reference_source");}else{row.getJSONObject("referenceSnapshot");row.getJSONObject("referenceEntry");}}}
        else if(SOLVE.equals(op)){request.getJSONObject("snapshot");if(request.optBoolean("useRepositoryAuthoredEvidence",false)){if(request.has("referenceSnapshot")||request.has("referenceEntry"))throw new SecurityException("choose_original_authored_tests_or_reference_source");}else{request.getJSONObject("referenceSnapshot");request.getJSONObject("referenceEntry");}}
    }
    /** Build the exact native request, pinning the prior head across restart
     * and refusing a different project or concurrent head replacement. */
    static Admission prepare(ControlCognitiveStore store,JSONObject request,WorkReceipt work,String taskId,JSONObject checkpoint)throws Exception{
        validateOwnerRequest(request);String project=text(request,"project"),op=text(request,"operation");JSONObject records=selectedScope(store,project),current=head(records),published=priorPublication(records,taskId);JSONObject prior=current;JSONObject previous=checkpoint.optJSONObject("sourceCompetenceAdmission");
        if(previous!=null){if(!SCHEMA.equals(previous.opt("schema"))||!taskId.equals(previous.opt("taskId"))||!project.equals(previous.opt("project"))||!op.equals(previous.opt("operation")))throw new SecurityException("source_competence_admission_changed");String expected=previous.optString("priorRecordId","");prior=expected.isEmpty()?null:records.optJSONObject(expected);if(!expected.isEmpty()&&prior==null)throw new SecurityException("source_competence_prior_head_revoked");String currentId=current==null?"":current.getString("id");if(!expected.equals(currentId)&&published==null)throw new SecurityException("source_competence_head_changed");}
        JSONObject priorValue=value(prior);String priorId=prior==null?"":prior.getString("id"),priorDigest=prior==null?"":priorValue.getJSONObject("repertoire").getString("digest");TreeMap<String,JSONObject> sourcePins=pins(priorValue.optJSONArray("sourcePins")),taskPins=pins(priorValue.optJSONArray("repairTaskPins"));
        verifySourcePins(store,project,sourcePins,null);verifyTaskPins(work,project,taskPins);
        TreeSet<String> needed=new TreeSet<>();TreeMap<String,JSONObject> requested=pins(request.optJSONArray("repertoireSourcePins"));
        if(OBSERVE.equals(op)){JSONArray examples=request.getJSONArray("examples");for(int i=0;i<examples.length();i++){JSONObject row=examples.getJSONObject(i);sourceFileHashes(row.getJSONObject("snapshot"),needed);if(!row.optBoolean("useRepositoryAuthoredEvidence",false))sourceFileHashes(row.getJSONObject("referenceSnapshot"),needed);String repair=text(row,"repairTaskId");JSONObject receipt=settledReceipt(work,project,repair);JSONObject p=new JSONObject().put("id",repair).put("resultDigest",identity(receipt));JSONObject prev=taskPins.put(repair,p);if(prev!=null&&!same(prev,p))throw new SecurityException("source_competence_prior_repair_task_changed");row.put("repairReceipt",receipt);}}
        else if(SOLVE.equals(op)){sourceFileHashes(request.getJSONObject("snapshot"),needed);if(!request.optBoolean("useRepositoryAuthoredEvidence",false))sourceFileHashes(request.getJSONObject("referenceSnapshot"),needed);}
        verifySourcePins(store,project,requested,needed);for(var p:requested.entrySet()){JSONObject old=sourcePins.put(p.getKey(),p.getValue());if(old!=null&&!same(old,p.getValue()))throw new SecurityException("source_competence_pin_revision_changed");}
        JSONArray sources=sortedValues(sourcePins),repairs=sortedValues(taskPins);JSONObject descriptor=new JSONObject().put("schema",SCHEMA).put("taskId",taskId).put("project",project).put("operation",op).put("priorRecordId",priorId).put("priorDigest",priorDigest).put("sourcePins",sources).put("repairTaskPins",repairs);
        if(previous!=null&&!same(previous,descriptor))throw new SecurityException("source_competence_replayed_admission_changed");
        request.put("repertoire",prior==null?JSONObject.NULL:priorValue.getJSONObject("repertoire"));request.remove("repertoireSourcePins");checkpoint.put("sourceCompetenceAdmission",descriptor);
        return new Admission(project,op,taskId,priorId,priorDigest,sources,repairs,descriptor);
    }
    /** Publish only an actual native returned retained state. The existing
     * CAS transaction rejects any concurrently superseded head. A replay
     * can acknowledge its exact earlier publication but cannot resurrect it. */
    private static JSONObject publishedView(JSONObject result,String id,String digest,String project)throws Exception{result.remove("retainedRepertoire");return result.put("hostPersistentRepertoire",true).put("hostDurableStorageSatisfied",true).put("sourceCompetenceRecordId",id).put("sourceCompetenceDigest",digest).put("sourceCompetenceProject",project);}
    static JSONObject publish(ControlCognitiveStore store,Admission admitted,WorkReceipt work,JSONObject result)throws Exception{
        if(INSPECT.equals(admitted.operation()))return result.put("hostPersistentRepertoire",true).put("hostDurableStorageSatisfied",true).put("sourceCompetenceProject",admitted.project());
        JSONObject repertoire=result.optJSONObject("retainedRepertoire");if(repertoire==null)return result;
        if(!validRepertoire(repertoire)||!Boolean.FALSE.equals(result.opt("activationAuthorized"))||!Boolean.FALSE.equals(result.opt("publicationAuthorized")))throw new SecurityException("unqualified_native_source_competence_return");
        TreeMap<String,JSONObject> sourcePins=pins(admitted.sourcePins()),taskPins=pins(admitted.repairTaskPins());verifySourcePins(store,admitted.project(),sourcePins,null);verifyTaskPins(work,admitted.project(),taskPins);
        JSONObject records=selectedScope(store,admitted.project()),published=priorPublication(records,admitted.taskId());String digest=repertoire.getString("digest");
        if(published!=null){JSONObject v=value(published);if(!same(v.getJSONObject("repertoire"),repertoire)||!same(v.getJSONArray("sourcePins"),admitted.sourcePins())||!same(v.getJSONArray("repairTaskPins"),admitted.repairTaskPins()))throw new SecurityException("source_competence_replayed_publication_changed");return publishedView(result,published.getString("id"),digest,admitted.project());}
        JSONObject current=head(records);String currentId=current==null?"":current.getString("id");if(!currentId.equals(admitted.priorId()))throw new SecurityException("source_competence_head_changed");
        if(digest.equals(admitted.priorDigest()))return publishedView(result,admitted.priorId(),digest,admitted.project());
        if(admitted.sourcePins().length()==0)throw new SecurityException("source_competence_requires_live_source_dependencies");JSONArray sourceIds=new JSONArray();for(String id:sourcePins.keySet())sourceIds.put(id);
        String id="native-source-competence:"+hash(admitted.project()+"\n"+admitted.taskId()+"\n"+digest);JSONObject v=new JSONObject().put("schema",SCHEMA).put("project",admitted.project()).put("lastTaskId",admitted.taskId()).put("repertoire",repertoire).put("sourcePins",admitted.sourcePins()).put("repairTaskPins",admitted.repairTaskPins());
        JSONObject record=new JSONObject().put("id",id).put("project",admitted.project()).put("subject",admitted.project()).put("predicate",PREDICATE).put("native_origin",SCHEMA).put("value",v).put("epistemic","inference").put("source_ids",sourceIds).put("supersedes",admitted.priorId().isEmpty()?new JSONArray():new JSONArray().put(admitted.priorId()));
        store.apply("native.context.publish",new JSONObject().put("context",record),"project:"+admitted.project());
        return publishedView(result,id,digest,admitted.project());
    }
}
