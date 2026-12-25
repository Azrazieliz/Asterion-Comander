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
    static final String ARCHITECTURE_PREDICATE="native_source_architecture_competence", ARCHITECTURE_SCHEMA="asterion.control.host-source-architecture-competence/1";
    static final String ARCHITECTURE_ACQUIRE="cognition.engineering.self.architecture.acquire", ARCHITECTURE_SOLVE="cognition.engineering.self.architecture.orchestrate", ARCHITECTURE_PLAN="cognition.engineering.self.architecture.plan";
    static final String LAW_PREDICATE="native_working_source_semantic_laws", LAW_SCHEMA="asterion.control.host-working-source-semantic-laws/1";
    private static final String LAW_PREFIX="cognition.engineering.self.source_algorithm.";
    static final String LAW_ACQUIRE=LAW_PREFIX+"acquire_working_laws", LAW_SOLVE=LAW_PREFIX+"transfer_working_laws", LAW_JOINT=LAW_PREFIX+"joint_missing_components", LAW_REPAIR=LAW_PREFIX+"repair_reviewed_project", LAW_DIAGNOSE=LAW_PREFIX+"diagnose_working_components";
    static boolean law(String op){return ControlSourceQuestions.op(op)||LAW_ACQUIRE.equals(op)||LAW_SOLVE.equals(op)||LAW_JOINT.equals(op)||LAW_REPAIR.equals(op)||LAW_DIAGNOSE.equals(op);}
    private static final String PREFIX="cognition.engineering.transfer.repertoire.";
    static final String OBSERVE=PREFIX+"observe",SOLVE=PREFIX+"solve",INSPECT=PREFIX+"inspect";
    @FunctionalInterface interface WorkReceipt {JSONObject task(String id)throws Exception;}
    record Admission(String project,String operation,String taskId,String priorId,String priorDigest,
                     JSONArray sourcePins,JSONArray repairTaskPins,JSONObject descriptor){}
    static boolean architecture(String op){return ARCHITECTURE_ACQUIRE.equals(op)||ARCHITECTURE_SOLVE.equals(op)||ARCHITECTURE_PLAN.equals(op);}
    static boolean operation(String op){return OBSERVE.equals(op)||SOLVE.equals(op)||INSPECT.equals(op)||architecture(op)||law(op);}
    private static String predicate(String op){return law(op)?LAW_PREDICATE:architecture(op)?ARCHITECTURE_PREDICATE:PREDICATE;}
    private static String schema(String op){return law(op)?LAW_SCHEMA:architecture(op)?ARCHITECTURE_SCHEMA:SCHEMA;}
    private static String recordKey(String op){return law(op)?"retainedWorkingSourceLaws":architecture(op)?"architectureCompetence":"repertoire";}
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
    private static JSONObject selectedScope(ControlCognitiveStore store,String project,String op)throws Exception{
        // Metadata only; keep the exact project record visible even when the
        // previous head was superseded by an already committed task replay.
        String predicate=predicate(op),schema=schema(op);JSONObject records=store.scopedHostPropertyRecords(project,predicate),out=new JSONObject();
        Iterator<String> ids=records.keys();while(ids.hasNext()){String id=ids.next();JSONObject row=records.getJSONObject(id);
            if(predicate.equals(row.opt("predicate"))&&project.equals(row.opt("project"))&&("project:"+project).equals(row.opt("scope"))){
                if(!schema.equals(row.opt("native_origin"))||!project.equals(row.opt("subject"))||!"memory".equals(row.opt("category")))throw new SecurityException("untrusted_source_competence_record");out.put(id,row);}}
        return out;
    }
    private static JSONObject head(JSONObject records)throws Exception{JSONObject selected=null;Iterator<String> ids=records.keys();while(ids.hasNext()){JSONObject row=records.getJSONObject(ids.next());if(row.optBoolean("active",true)){if(selected!=null)throw new SecurityException("ambiguous_source_competence_head");selected=row;}}return selected;}
    private static JSONObject priorPublication(JSONObject records,String taskId)throws Exception{JSONObject selected=null;Iterator<String> ids=records.keys();while(ids.hasNext()){JSONObject row=records.getJSONObject(ids.next()),value=row.optJSONObject("value");if(value!=null&&taskId.equals(value.opt("lastTaskId"))){if(selected!=null)throw new SecurityException("ambiguous_source_competence_task_publication");selected=row;}}return selected;}
    private static JSONObject value(JSONObject record,String op)throws Exception{if(record==null)return new JSONObject();JSONObject v=record.getJSONObject("value");if(!schema(op).equals(v.opt("schema"))||!record.optString("project").equals(v.opt("project"))||!validLedger(v.optJSONObject(recordKey(op)),op))throw new SecurityException("source_competence_checkpoint_changed");return v;}
    private static boolean validRepertoire(JSONObject r){return r!=null&&r.optString("digest").matches("[0-9a-f]{64}")&&r.optJSONObject("body")!=null&&"asterion.control.retained-source-competence/1".equals(r.optJSONObject("body").opt("schema"));}
    private static boolean validLedger(JSONObject r,String op){if(law(op)){if(r==null||!r.optString("digest").matches("[0-9a-f]{64}"))return false;JSONObject b=r.optJSONObject("body");return b!=null&&"asterion.control.reviewed-working-source-semantic-laws/1".equals(b.opt("schema"))&&Boolean.FALSE.equals(b.opt("sourceAuthorityGranted"))&&Boolean.FALSE.equals(b.opt("productionActivationAuthorized"))&&Boolean.FALSE.equals(b.opt("sourceTextStoredInThisLawLedger"))&&b.optJSONArray("families")!=null&&b.optJSONArray("families").length()>0;}if(!architecture(op))return validRepertoire(r);return r!=null&&r.optString("digest").matches("[0-9a-f]{64}")&&r.optJSONObject("body")!=null&&"asterion.control.native-source-architecture-competence/1".equals(r.optJSONObject("body").opt("schema"))&&Boolean.FALSE.equals(r.optJSONObject("body").opt("productionActivationAuthorized"));}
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
    static JSONObject settledArchitectureReceipt(WorkReceipt work,String project,String id)throws Exception{
        JSONObject task=work.task(id),request=task.optJSONObject("request"),result=task.optJSONObject("result");
        if(request==null||result==null||!project.equals(request.opt("project"))||request.has("conversation_id")&&!request.optString("conversation_id").isBlank()||!("completed".equals(task.opt("status"))||"blocked".equals(task.opt("status")))||task.optBoolean("workerActive",false)||task.optBoolean("deletionPending",false)||!task.optString("requestedControl","").isEmpty()||task.optString("operation").startsWith("revoked"))throw new SecurityException("architecture_competence_requires_live_settled_original_source_work");
        String op=request.optString("operation");if(ARCHITECTURE_SOLVE.equals(op)&&"native-autonomously-selected-qualified-source-architecture".equals(result.opt("state")))result=result.getJSONObject("actualSelectedSourceConstruction");else if(!java.util.Set.of("cognition.engineering.self.source_abstraction","cognition.engineering.self.source_abstraction.generalize","cognition.engineering.self.source_abstraction.cross_module").contains(op))throw new SecurityException("architecture_competence_original_source_work_operation");
        JSONObject linkage=result.optJSONObject("sourceLinkage");
        if(!"asterion.control.discovered-source-abstraction/1".equals(result.opt("schema"))||!"native-discovered-rust-shared-abstraction-source-proposed".equals(result.opt("state"))||linkage==null||!Boolean.FALSE.equals(linkage.opt("originalSnapshotModified"))||!Boolean.FALSE.equals(result.opt("publicationAuthorized")))throw new SecurityException("architecture_competence_actual_native_source_invention_required");return result;
    }
    private static void verifyTaskPins(WorkReceipt work,String project,TreeMap<String,JSONObject> pins,String op)throws Exception{for(var p:pins.entrySet()){JSONObject receipt=architecture(op)?settledArchitectureReceipt(work,project,p.getKey()):settledReceipt(work,project,p.getKey());if(!identity(receipt).equals(p.getValue().opt("resultDigest")))throw new SecurityException(architecture(op)?"architecture_competence_prior_refactoring_task_changed":"source_competence_prior_repair_task_changed");}}
    /** Public request admission never accepts raw checkpoints, native repair
     * receipts or asserted source-reference observations from the caller. */
    static void validateOwnerRequest(JSONObject request)throws Exception{
        String op=text(request,"operation");ControlSourceQuestions.validate(request);if(!operation(op)||request.has("repertoire")||request.has("repertoireAdmission")||request.has("nativeLearning")||request.has("architectureCompetence")||request.has("actualNativeRefactoringReceipt")||request.has("retainedWorkingSourceLaws")||request.has("workingSourceLawCandidate")||request.has("checkpoint"))throw new SecurityException("owner_source_competence_checkpoint_is_host_owned");text(request,"project");
        if(request.has("conversation_id")&&!request.optString("conversation_id").isBlank())throw new SecurityException("source_competence_is_exact_project_scope_not_conversation");
        if(law(op)){request.getJSONArray("workingLawSourcePins");if(LAW_ACQUIRE.equals(op)){if(request.has("snapshot"))throw new SecurityException("working_law_acquisition_has_donors_only");JSONArray corp=request.getJSONArray("reviewedExampleRepositories");if(corp.length()<2||corp.length()>8)throw new SecurityException("two_to_eight_reviewed_working_repositories_required");for(int i=0;i<corp.length();i++){JSONObject source=corp.getJSONObject(i);text(source,"repositoryId");source.getJSONArray("files");}}else{if(request.has("reviewedExampleRepositories"))throw new SecurityException("working_law_repair_donors_must_come_from_live_project_ledger");request.getJSONObject("snapshot");}return;}
        if(architecture(op)){request.getJSONObject("snapshot");request.getJSONArray("architectureSourcePins");if(ARCHITECTURE_ACQUIRE.equals(op)){text(request,"architectureRefactoringTaskId");request.getJSONObject("discoveryEntry");}return;}
        if(OBSERVE.equals(op)){JSONArray rows=request.getJSONArray("examples");if(rows.length()==0||rows.length()>32)throw new SecurityException("source_competence_examples_required");for(int i=0;i<rows.length();i++){JSONObject row=rows.getJSONObject(i);if(row.has("repairReceipt")||row.has("referenceEvidence")||row.has("cases"))throw new SecurityException("source_competence_prior_work_and_reference_must_be_host_validated");text(row,"repairTaskId");row.getJSONObject("snapshot");if(row.optBoolean("useRepositoryAuthoredEvidence",false)){if(row.has("referenceSnapshot")||row.has("referenceEntry"))throw new SecurityException("choose_original_authored_tests_or_reference_source");}else{row.getJSONObject("referenceSnapshot");row.getJSONObject("referenceEntry");}}}
        else if(SOLVE.equals(op)){request.getJSONObject("snapshot");if(request.optBoolean("useRepositoryAuthoredEvidence",false)){if(request.has("referenceSnapshot")||request.has("referenceEntry"))throw new SecurityException("choose_original_authored_tests_or_reference_source");}else{request.getJSONObject("referenceSnapshot");request.getJSONObject("referenceEntry");}}
    }
    /** Build the exact native request, pinning the prior head across restart
     * and refusing a different project or concurrent head replacement. */
    static Admission prepare(ControlCognitiveStore store,JSONObject request,WorkReceipt work,String taskId,JSONObject checkpoint)throws Exception{
        validateOwnerRequest(request);String project=text(request,"project"),op=text(request,"operation");JSONObject records=selectedScope(store,project,op),current=head(records),published=priorPublication(records,taskId);JSONObject prior=current;JSONObject previous=checkpoint.optJSONObject("sourceCompetenceAdmission");
        if(previous!=null){if(!schema(op).equals(previous.opt("schema"))||!taskId.equals(previous.opt("taskId"))||!project.equals(previous.opt("project"))||!op.equals(previous.opt("operation")))throw new SecurityException("source_competence_admission_changed");String expected=previous.optString("priorRecordId","");prior=expected.isEmpty()?null:records.optJSONObject(expected);if(!expected.isEmpty()&&prior==null)throw new SecurityException("source_competence_prior_head_revoked");String currentId=current==null?"":current.getString("id");if(!expected.equals(currentId)&&published==null)throw new SecurityException("source_competence_head_changed");}
        JSONObject priorValue=value(prior,op);String priorId=prior==null?"":prior.getString("id"),priorDigest=prior==null?"":priorValue.getJSONObject(recordKey(op)).getString("digest");TreeMap<String,JSONObject> sourcePins=pins(priorValue.optJSONArray("sourcePins")),taskPins=pins(priorValue.optJSONArray("repairTaskPins"));
        verifySourcePins(store,project,sourcePins,null);verifyTaskPins(work,project,taskPins,op);
        TreeSet<String> needed=new TreeSet<>();TreeMap<String,JSONObject> requested=pins(request.optJSONArray(law(op)?"workingLawSourcePins":architecture(op)?"architectureSourcePins":"repertoireSourcePins"));
        if(law(op)){if(LAW_ACQUIRE.equals(op)){JSONArray corp=request.getJSONArray("reviewedExampleRepositories");for(int i=0;i<corp.length();i++)sourceFileHashes(corp.getJSONObject(i),needed);}else{if(prior==null)throw new SecurityException("no_live_reviewed_working_source_laws_for_project");sourceFileHashes(request.getJSONObject("snapshot"),needed);if(ControlSourceQuestions.op(op))ControlSourceQuestions.prepare(store,work,project,request,priorDigest,taskPins,needed);}}
        else if(architecture(op)){sourceFileHashes(request.getJSONObject("snapshot"),needed);if(ARCHITECTURE_ACQUIRE.equals(op)){String refactoring=text(request,"architectureRefactoringTaskId");JSONObject receipt=settledArchitectureReceipt(work,project,refactoring);JSONObject pin=new JSONObject().put("id",refactoring).put("resultDigest",identity(receipt));JSONObject previousTask=taskPins.put(refactoring,pin);if(previousTask!=null&&!same(previousTask,pin))throw new SecurityException("architecture_competence_prior_refactoring_task_changed");request.put("actualNativeRefactoringReceipt",receipt);}}
        else if(OBSERVE.equals(op)){JSONArray examples=request.getJSONArray("examples");for(int i=0;i<examples.length();i++){JSONObject row=examples.getJSONObject(i);sourceFileHashes(row.getJSONObject("snapshot"),needed);if(!row.optBoolean("useRepositoryAuthoredEvidence",false))sourceFileHashes(row.getJSONObject("referenceSnapshot"),needed);String repair=text(row,"repairTaskId");JSONObject receipt=settledReceipt(work,project,repair);JSONObject p=new JSONObject().put("id",repair).put("resultDigest",identity(receipt));JSONObject prev=taskPins.put(repair,p);if(prev!=null&&!same(prev,p))throw new SecurityException("source_competence_prior_repair_task_changed");row.put("repairReceipt",receipt);}}
        else if(SOLVE.equals(op)){sourceFileHashes(request.getJSONObject("snapshot"),needed);if(!request.optBoolean("useRepositoryAuthoredEvidence",false))sourceFileHashes(request.getJSONObject("referenceSnapshot"),needed);}
        verifySourcePins(store,project,requested,needed);for(var p:requested.entrySet()){JSONObject old=sourcePins.put(p.getKey(),p.getValue());if(old!=null&&!same(old,p.getValue()))throw new SecurityException("source_competence_pin_revision_changed");}
        JSONArray sources=sortedValues(sourcePins),repairs=sortedValues(taskPins);JSONObject descriptor=new JSONObject().put("schema",schema(op)).put("taskId",taskId).put("project",project).put("operation",op).put("priorRecordId",priorId).put("priorDigest",priorDigest).put("sourcePins",sources).put("repairTaskPins",repairs);
        if(previous!=null&&!same(previous,descriptor))throw new SecurityException("source_competence_replayed_admission_changed");
        request.put(recordKey(op),prior==null?JSONObject.NULL:priorValue.getJSONObject(recordKey(op)));request.remove(law(op)?"workingLawSourcePins":architecture(op)?"architectureSourcePins":"repertoireSourcePins");checkpoint.put("sourceCompetenceAdmission",descriptor);
        return new Admission(project,op,taskId,priorId,priorDigest,sources,repairs,descriptor);
    }
    /** Publish only an actual native returned retained state. The existing
     * CAS transaction rejects any concurrently superseded head. A replay
     * can acknowledge its exact earlier publication but cannot resurrect it. */
    private static JSONObject publishedView(JSONObject result,String id,String digest,String project,String op)throws Exception{if(law(op)){result.remove("workingSourceLawCandidate");return result.put("hostPersistentWorkingSourceLaws",true).put("hostDurableStorageSatisfied",true).put("workingSourceLawRecordId",id).put("workingSourceLawDigest",digest).put("workingSourceLawProject",project);}if(architecture(op)){result.remove("architectureCompetenceCandidate");return result.put("hostPersistentArchitectureCompetence",true).put("hostDurableStorageSatisfied",true).put("architectureCompetenceRecordId",id).put("architectureCompetenceDigest",digest).put("architectureCompetenceProject",project);}result.remove("retainedRepertoire");return result.put("hostPersistentRepertoire",true).put("hostDurableStorageSatisfied",true).put("sourceCompetenceRecordId",id).put("sourceCompetenceDigest",digest).put("sourceCompetenceProject",project);}
    static JSONObject publish(ControlCognitiveStore store,Admission admitted,WorkReceipt work,JSONObject result)throws Exception{
        String op=admitted.operation();if(INSPECT.equals(op))return result.put("hostPersistentRepertoire",true).put("hostDurableStorageSatisfied",true).put("sourceCompetenceProject",admitted.project());
        if(law(op)&&!LAW_ACQUIRE.equals(op)){
            verifySourcePins(store,admitted.project(),pins(admitted.sourcePins()),null);for(JSONObject pin:pins(admitted.repairTaskPins()).values())if("publicQuestion".equals(pin.opt("kind")))ControlSourceQuestions.verify(store,work,admitted.project(),pin);
            JSONObject active=head(selectedScope(store,admitted.project(),op));if(active==null||!admitted.priorId().equals(active.optString("id"))||!admitted.priorDigest().equals(value(active,op).getJSONObject(recordKey(op)).opt("digest")))throw new SecurityException("source_law_head_changed_before_repair_receipt");
            boolean expected=LAW_REPAIR.equals(op)?"asterion.control.owner-reviewed-project-repair/1".equals(result.opt("schema")):(LAW_DIAGNOSE.equals(op)||ControlSourceQuestions.op(op))?"asterion.control.source-evidence-minimal-executable-repair/1".equals(result.opt("schema")):LAW_JOINT.equals(op)?"asterion.control.joint-working-source-law-abduction/1".equals(result.opt("schema"))||"native-joint-law-completion-needs-two-supported-missing-components".equals(result.opt("state")):"asterion.control.independently-acquired-working-source-semantic-laws/1".equals(result.opt("schema"));
            if(!expected||(!Boolean.FALSE.equals(result.opt(LAW_SOLVE.equals(op)?"activationAuthorized":"productionActivationAuthorized"))||Boolean.TRUE.equals(result.opt("productionActivationAuthorized"))||Boolean.TRUE.equals(result.opt("activationAuthorized")))||!Boolean.FALSE.equals(result.opt("publicationAuthorized")))throw new SecurityException("source_law_repair_not_an_inert_native_proposal");
            return result.put("usedHostRetainedWorkingSourceLaws",true).put("workingSourceLawRecordId",admitted.priorId()).put("workingSourceLawDigest",admitted.priorDigest()).put("workingSourceLawProject",admitted.project());
        }
        JSONObject repertoire=result.optJSONObject(law(op)?"workingSourceLawCandidate":architecture(op)?"architectureCompetenceCandidate":"retainedRepertoire");if(repertoire==null)return result;
        if(!validLedger(repertoire,op)||!Boolean.FALSE.equals(result.opt(architecture(op)||law(op)?"productionActivationAuthorized":"activationAuthorized"))||!Boolean.FALSE.equals(result.opt(architecture(op)&&!ARCHITECTURE_ACQUIRE.equals(op)?"sourcePublicationAuthorized":"publicationAuthorized")))throw new SecurityException("unqualified_native_source_competence_return");if(architecture(op)&&!java.util.Set.of("native-architecture-experience-acquired","native-autonomously-selected-qualified-source-architecture","native-autonomous-source-architecture-no-qualified-candidate","native-independently-qualified-reversible-source-architecture-plan","native-no-qualified-reversible-source-architecture-plan").contains(result.optString("state")))throw new SecurityException("unqualified_native_source_architecture_result");
        if(law(op)&&(!LAW_ACQUIRE.equals(op)||!"native-independent-working-source-laws-acquired".equals(result.opt("state"))||!Boolean.FALSE.equals(result.opt("sourcePublicationAuthorized"))))throw new SecurityException("unqualified_native_working_source_acquisition");
        TreeMap<String,JSONObject> sourcePins=pins(admitted.sourcePins()),taskPins=pins(admitted.repairTaskPins());verifySourcePins(store,admitted.project(),sourcePins,null);verifyTaskPins(work,admitted.project(),taskPins,op);
        JSONObject records=selectedScope(store,admitted.project(),op),published=priorPublication(records,admitted.taskId());String digest=repertoire.getString("digest");
        if(published!=null){JSONObject v=value(published,op);if(!same(v.getJSONObject(recordKey(op)),repertoire)||!same(v.getJSONArray("sourcePins"),admitted.sourcePins())||!same(v.getJSONArray("repairTaskPins"),admitted.repairTaskPins()))throw new SecurityException("source_competence_replayed_publication_changed");return publishedView(result,published.getString("id"),digest,admitted.project(),op);}
        JSONObject current=head(records);String currentId=current==null?"":current.getString("id");if(!currentId.equals(admitted.priorId()))throw new SecurityException("source_competence_head_changed");
        if(digest.equals(admitted.priorDigest()))return publishedView(result,admitted.priorId(),digest,admitted.project(),op);
        if(admitted.sourcePins().length()==0)throw new SecurityException("source_competence_requires_live_source_dependencies");JSONArray sourceIds=new JSONArray();for(String id:sourcePins.keySet())sourceIds.put(id);
        String id=(law(op)?"native-working-source-laws:":architecture(op)?"native-source-architecture-competence:":"native-source-competence:")+hash(admitted.project()+"\n"+admitted.taskId()+"\n"+digest);JSONObject v=new JSONObject().put("schema",schema(op)).put("project",admitted.project()).put("lastTaskId",admitted.taskId()).put(recordKey(op),repertoire).put("sourcePins",admitted.sourcePins()).put("repairTaskPins",admitted.repairTaskPins());
        JSONObject record=new JSONObject().put("id",id).put("project",admitted.project()).put("subject",admitted.project()).put("predicate",predicate(op)).put("native_origin",schema(op)).put("value",v).put("epistemic","inference").put("source_ids",sourceIds).put("supersedes",admitted.priorId().isEmpty()?new JSONArray():new JSONArray().put(admitted.priorId()));
        store.apply("native.context.publish",new JSONObject().put("context",record),"project:"+admitted.project());
        return publishedView(result,id,digest,admitted.project(),op);
    }
}
