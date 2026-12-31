package com.asterion.control;

import org.json.JSONArray;
import org.json.JSONObject;
import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;
import java.util.HashSet;
import java.util.List;
import java.util.Locale;
import java.util.Set;

/** Owner-admitted repository indexing over exact retained project source
 * revisions. The specialist source store owns original bytes. Durable work
 * retains identities and a native structural cursor, not duplicated files. */
final class ControlRepositoryAcquisition {
    static final String OPERATION="cognition.engineering.repository.index";
    static final String REPAIR_OPERATION="cognition.engineering.repository.repair_workflow";
    static final String EXECUTE_OPERATION="cognition.engineering.repository.execute_workflow";
    static final String GROUND_OPERATION="cognition.language.ground_repository";
    static final String BULK_GROUND_OPERATION="cognition.language.acquire_repository";
    static final String OBJECTIVE_REPAIR_OPERATION="cognition.engineering.repository.objective_repair";
    static final String SOURCE_MECHANISM_OPERATION="cognition.engineering.mechanism.invent_from_source";
    static final String PROBE_OPERATION="cognition.engineering.repository.probe_behavior";
    static final String CONTRACT_OPERATION="cognition.engineering.repository.contracts";
    static final String MAINTENANCE_OPERATION="cognition.engineering.repository.maintain";
    static final String ASSEMBLY_OPERATION="cognition.engineering.repository.assemble";
    static final String PRODUCT_DESIGN_OPERATION="cognition.engineering.product.workshop_design";
    static final String PRODUCT_CONSTRUCTION_OPERATION="cognition.engineering.product.construct";
    record Selection(String sourceId,String sourceRevision,String sourceSha256,String path,String module){}
    private ControlRepositoryAcquisition(){}
    static boolean retained(JSONObject request){return (OPERATION.equals(request.opt("operation"))||REPAIR_OPERATION.equals(request.opt("operation"))||EXECUTE_OPERATION.equals(request.opt("operation"))||groundingOperation(request)||OBJECTIVE_REPAIR_OPERATION.equals(request.opt("operation"))||PROBE_OPERATION.equals(request.opt("operation"))||SOURCE_MECHANISM_OPERATION.equals(request.opt("operation"))||CONTRACT_OPERATION.equals(request.opt("operation"))||MAINTENANCE_OPERATION.equals(request.opt("operation"))||ASSEMBLY_OPERATION.equals(request.opt("operation"))||PRODUCT_DESIGN_OPERATION.equals(request.opt("operation"))||PRODUCT_CONSTRUCTION_OPERATION.equals(request.opt("operation")))&&Boolean.TRUE.equals(request.opt("retainedRepository"));}
    private static String hash(String content)throws Exception{
        StringBuilder out=new StringBuilder(64);
        for(byte b:MessageDigest.getInstance("SHA-256").digest(content.getBytes(StandardCharsets.UTF_8)))
            out.append(String.format(Locale.ROOT,"%02x",b&255));
        return out.toString();
    }
    private static boolean canonicalPath(String path){
        if(path==null||path.isBlank()||path.startsWith("/")||path.contains("\\")||path.codePoints().anyMatch(Character::isISOControl))return false;
        for(String part:path.split("/",-1))if(part.isEmpty()||part.equals(".")||part.equals(".."))return false;
        return true;
    }
    private static boolean moduleName(String module){
        if(module==null||module.isBlank())return false;
        for(String part:module.split("\\.",-1)){
            if(part.isEmpty())return false;
            int first=part.codePointAt(0);
            if(first!='_'&&!Character.isLetter(first))return false;
            if(part.codePoints().anyMatch(c->c!='_'&&!Character.isLetterOrDigit(c)))return false;
        }
        return true;
    }
    private static void validate(JSONObject reference,JSONObject metadata,String project)throws Exception{
        if(metadata==null||!"project".equals(metadata.opt("kind"))||!project.equals(metadata.opt("project"))||
            !metadata.optString("conversation_id","").isEmpty()||!reference.getString("sourceId").equals(metadata.opt("id"))||
            !reference.getString("sourceRevision").equals(metadata.opt("revision"))||
            !reference.getString("sourceSha256").equals(metadata.opt("sha256")))
            throw new SecurityException("retained_repository_revision_revoked");
    }
    static JSONObject request(ControlCognitiveStore store,String project,String repositoryId,String revision,List<Selection> selected)throws Exception{
        if(project==null||project.isBlank()||repositoryId==null||repositoryId.isBlank()||revision==null||revision.isBlank()||selected==null||selected.isEmpty())
            throw new IllegalArgumentException("Select retained project source units and name the repository revision");
        Set<String> ids=new HashSet<>(),paths=new HashSet<>(),modules=new HashSet<>();
        JSONArray refs=new JSONArray(),dependencies=new JSONArray();long bytes=0,largest=0;
        for(Selection choice:selected){
            if(choice==null||choice.sourceId()==null||choice.sourceId().isBlank()||!ids.add(choice.sourceId())||
                choice.sourceRevision()==null||choice.sourceRevision().isBlank()||choice.sourceSha256()==null||!choice.sourceSha256().matches("[0-9a-f]{64}")||
                !canonicalPath(choice.path())||!paths.add(choice.path()))
                throw new IllegalArgumentException("Select distinct source records and canonical repository-relative paths");
            JSONObject reference=new JSONObject().put("sourceId",choice.sourceId()).put("sourceRevision",choice.sourceRevision())
                .put("sourceSha256",choice.sourceSha256()).put("path",choice.path());
            if(choice.module()!=null&&!choice.module().isBlank()){
                if(!moduleName(choice.module())||!modules.add(choice.module()))throw new IllegalArgumentException("Explicit Python module identities must be distinct");
                reference.put("module",choice.module());
            }
            JSONObject source=store.sourceSnapshot(choice.sourceId());validate(reference,source,project);
            String original=source.getString("text");long extent=original.getBytes(StandardCharsets.UTF_8).length;
            if(!hash(original).equals(choice.sourceSha256()))throw new SecurityException("retained_repository_original_bytes_changed");
            reference.put("sourceBytes",extent);bytes=Math.addExact(bytes,extent);largest=Math.max(largest,extent);
            refs.put(reference);dependencies.put(choice.sourceId());
        }
        return new JSONObject().put("operation",OPERATION).put("retainedRepository",true)
            .put("ownerRepositoryPermission",true).put("project",project).put("repositoryId",repositoryId).put("repositoryRevision",revision)
            .put("repositoryReferences",refs).put("repositoryBytes",bytes).put("largestRepositorySourceBytes",largest)
            .put("sourceDependencies",dependencies);
    }
    /** Reuse the owner's exact retained source selection from a finished index.
     * Fit and independent checks are separately provided by the owner; never
     * accept source bytes, forged pins, or a candidate publication command. */
    static JSONObject repairRequest(ControlCognitiveTasks tasks,ControlCognitiveStore store,String indexTaskId,String indexDigest,
                                    JSONObject entry,JSONArray references,JSONArray observations,JSONArray checks)throws Exception{
        return repairRequest(tasks,store,indexTaskId,indexDigest,entry,references,observations,checks,references!=null&&references.length()==0);
    }
    static JSONObject repairRequest(ControlCognitiveTasks tasks,ControlCognitiveStore store,String indexTaskId,String indexDigest,
                                    JSONObject entry,JSONArray references,JSONArray observations,JSONArray checks,boolean discover)throws Exception{
        JSONObject parent=requireIndex(tasks,store,indexTaskId,indexDigest),request=parent.getJSONObject("request"),result=parent.getJSONObject("result");
        if(entry==null||references==null||observations==null||observations.length()==0||checks==null||checks.length()==0)
            throw new IllegalArgumentException("Select an entry and provide fit observations and independent checks");
        Set<String> modules=new HashSet<>(),rustPaths=new HashSet<>();JSONArray originalRefs=request.getJSONArray("repositoryReferences");
        for(int i=0;i<originalRefs.length();i++){
            JSONObject ref=originalRefs.getJSONObject(i);String module=ref.optString("module",""),path=ref.getString("path");
            if(!module.isEmpty())modules.add(module);if(path.endsWith(".rs"))rustPaths.add(path);
        }
        validateIndexedEntry(entry,result,modules,rustPaths);
        for(int i=0;i<references.length();i++)validateIndexedEntry(references.getJSONObject(i),result,modules,rustPaths);
        boolean target=false;
        for(int i=0;i<checks.length();i++){
            JSONObject row=checks.getJSONObject(i),selected=row.getJSONObject("entry");validateIndexedEntry(selected,result,modules,rustPaths);
            if(ControlCognitiveTasks.requestSha256(selected).equals(ControlCognitiveTasks.requestSha256(entry)))target=true;
            if(row.getJSONArray("cases").length()==0)throw new IllegalArgumentException("Every selected assessment entry needs independent cases");
        }
        if(!target)throw new IllegalArgumentException("Include independent assessment cases for the target function");
        JSONObject repair=new JSONObject();
        for(String field:new String[]{"retainedRepository","ownerRepositoryPermission","project","repositoryId","repositoryRevision","repositoryReferences","repositoryBytes","largestRepositorySourceBytes","sourceDependencies"})
            repair.put(field,request.get(field));
        copyDraftPins(request,repair);
        JSONObject prepared=new JSONObject(repair.toString()).put("operation",REPAIR_OPERATION).put("indexedFromTaskId",indexTaskId).put("retainedIndexDigest",indexDigest)
            .put("entry",new JSONObject(entry.toString())).put("referenceEntries",new JSONArray(references.toString()))
            .put("observations",new JSONArray(observations.toString())).put("checks",new JSONArray(checks.toString()));
        if(discover)prepared.put("automaticReferenceEntries",discoverReferences(result,entry,modules,rustPaths));
        return prepared;

    }
    private static JSONObject requireIndex(ControlCognitiveTasks tasks,ControlCognitiveStore store,String indexTaskId,String indexDigest)throws Exception{
        JSONObject parent=tasks.task(indexTaskId),request=parent.getJSONObject("request"),result=parent.optJSONObject("result");
        if(!OPERATION.equals(request.opt("operation"))||!retained(request)||result==null||!"indexed".equals(result.opt("state"))||
            !Boolean.TRUE.equals(result.opt("complete"))||indexDigest==null||!indexDigest.matches("[0-9a-f]{64}")||!indexDigest.equals(result.opt("snapshotDigest"))||
            parent.optBoolean("workerActive",false)||parent.optBoolean("deletionPending",false)||!parent.optString("requestedControl","").isEmpty()||
            !("completed".equals(parent.opt("status"))||"blocked".equals(parent.opt("status"))))
            throw new SecurityException("The selected repository index is no longer available");
        validateCurrent(store,request);
        return parent;
    }
    /** Native declaration discovery does not require the complete structural
     * graph. A suspended original index already pins the complete manifest,
     * but must still be a current, owner-admitted, settled retained task.
     * This is not permission to supply a new snapshot or select a different
     * repository, and the general requireIndex fence remains unchanged. */
    private static JSONObject requireObjectiveSourceSelection(ControlCognitiveTasks tasks,ControlCognitiveStore store,String indexTaskId,String indexDigest,boolean followingPartial)throws Exception{
        JSONObject parent=tasks.task(indexTaskId),request=parent.getJSONObject("request"),result=parent.optJSONObject("result");
        if(result!=null&&"indexed".equals(result.opt("state"))&&Boolean.TRUE.equals(result.opt("complete")))return requireIndex(tasks,store,indexTaskId,indexDigest);
        if(!OPERATION.equals(request.opt("operation"))||!retained(request)||result==null||!"suspended".equals(result.opt("state"))||
            !Boolean.FALSE.equals(result.opt("complete"))||!Boolean.TRUE.equals(result.opt("continuationInTaskCheckpoint"))||
            !"resource-admission".equals(result.opt("blockKind"))||indexDigest==null||!indexDigest.matches("[0-9a-f]{64}")||!indexDigest.equals(result.opt("snapshotDigest"))||
            (!followingPartial&&parent.optBoolean("workerActive",false))||parent.optBoolean("deletionPending",false)||!parent.optString("requestedControl","").isEmpty()||
            !("blocked".equals(parent.opt("status"))||followingPartial&&"running".equals(parent.opt("status")))||!request.getString("repositoryId").equals(result.opt("repositoryId"))||
            !request.getString("repositoryRevision").equals(result.opt("revision")))
            throw new SecurityException("The selected blocked original source index is not current");
        validateCurrent(store,request);
        validateObjectiveManifest(result.getJSONArray("sourceManifest"),request.getJSONArray("repositoryReferences"));
        return parent;
    }
    private static void validateObjectiveManifest(JSONArray manifest,JSONArray refs)throws Exception{
        if(manifest.length()!=refs.length())throw new SecurityException("The blocked original index does not pin the entire retained source selection");
        java.util.HashMap<String,JSONObject> byPath=new java.util.HashMap<>();
        for(int i=0;i<refs.length();i++){JSONObject ref=refs.getJSONObject(i);if(byPath.put(ref.getString("path"),ref)!=null)throw new SecurityException("Duplicate retained source path");}
        for(int i=0;i<manifest.length();i++){
            JSONObject row=manifest.getJSONObject(i),ref=byPath.remove(row.getString("path"));
            if(ref==null||!effectiveSourceSha256(ref).equals(row.opt("sourceSha256"))||effectiveSourceBytes(ref)!=row.optLong("bytes",-1)||
                !ref.optString("module","").equals(row.isNull("module")?"":row.optString("module","")))throw new SecurityException("The blocked original manifest changed");
        }
        if(!byPath.isEmpty())throw new SecurityException("The blocked original manifest is incomplete");
    }
    /** Resource renewal of the original index can legitimately withdraw its
     * previous suspended result while leaving the exact original selection
     * intact. Validate the host-retained previous-result receipt and the
     * immutable child source manifest rather than requiring the parent to
     * remain blocked throughout the independent compact computation. */
    private static JSONObject validatePartialObjectiveParent(ControlCognitiveTasks tasks,ControlCognitiveStore store,JSONObject child)throws Exception{
        JSONObject parent=tasks.task(child.getString("indexedFromTaskId")),request=parent.getJSONObject("request"),result=parent.optJSONObject("result");
        if(!OPERATION.equals(request.opt("operation"))||!retained(request)||parent.optBoolean("deletionPending",false)||!ElysiumInitiative.visible(parent)
            ||!parent.optString("requestedControl","").isEmpty()||!java.util.Set.of("blocked","queued","running","completed").contains(parent.optString("status")))
            throw new SecurityException("The selected original index is no longer available");
        validateCurrent(store,request);
        if(result==null){
            JSONObject renewal=parent.optJSONObject("resourceRenewal");
            if(renewal==null||!Boolean.TRUE.equals(renewal.opt("computationInputsUnchanged")))throw new SecurityException("The original index result disappeared without an exact resource renewal");
            result=renewal.optJSONObject("previousResult");
        }
        if(result==null||!child.getString("retainedIndexDigest").equals(result.opt("snapshotDigest"))||
            !request.getString("repositoryId").equals(result.opt("repositoryId"))||!request.getString("repositoryRevision").equals(result.opt("revision"))||
            !ControlCognitiveTasks.requestSha256(new JSONObject().put("value",result.getJSONArray("sourceManifest"))).equals(ControlCognitiveTasks.requestSha256(new JSONObject().put("value",child.getJSONArray("nativeDiscoverySourceManifest")))))
            throw new SecurityException("The compact source selection's original index identity changed");
        validateObjectiveManifest(child.getJSONArray("nativeDiscoverySourceManifest"),request.getJSONArray("repositoryReferences"));
        return request;
    }
    static JSONObject hydrateProductSourceIndex(ControlCognitiveTasks tasks,ControlCognitiveStore store,JSONObject request)throws Exception{
        if(!PRODUCT_DESIGN_OPERATION.equals(request.opt("operation")))throw new SecurityException("invalid_product_source_index_operation");
        return requireIndex(tasks,store,request.getString("indexedFromTaskId"),request.getString("retainedIndexDigest")).getJSONObject("result");
    }
    static JSONObject productWorkshopRequest(ControlCognitiveTasks tasks,ControlCognitiveStore store,String indexId,String digest,String objective,String workshopDigest)throws Exception{
        if(!workshopDigest.matches("[0-9a-f]{64}")||objective.isBlank())throw new SecurityException("invalid_product_workshop_identity");
        JSONObject prior=requireIndex(tasks,store,indexId,digest).getJSONObject("request"),request=new JSONObject();
        for(String field:new String[]{"retainedRepository","ownerRepositoryPermission","project","repositoryId","repositoryRevision","repositoryReferences","repositoryBytes","largestRepositorySourceBytes","sourceDependencies"})
            request.put(field,prior.get(field));
        copyDraftPins(prior,request);
        return request.put("operation",PRODUCT_DESIGN_OPERATION).put("indexedFromTaskId",indexId).put("retainedIndexDigest",digest)
            .put("workshopDigest",workshopDigest).put("originalWorkshopObjective",objective);
    }
    private static JSONObject checkedProductDesign(ControlCognitiveTasks tasks,ControlCognitiveStore store,String designId,String digest)throws Exception{
        JSONObject task=tasks.task(designId),request=task.optJSONObject("request"),result=task.optJSONObject("result");
        if(request==null||result==null||!PRODUCT_DESIGN_OPERATION.equals(request.opt("operation"))||!retained(request)||
            !("completed".equals(task.opt("status"))||"blocked".equals(task.opt("status")))||task.optBoolean("workerActive",false)||
            task.optBoolean("deletionPending",false)||!task.optString("requestedControl","").isEmpty()||
            !"workshop-design-proposed".equals(result.opt("state"))||!Boolean.TRUE.equals(result.opt("complete"))||
            !Boolean.FALSE.equals(result.opt("publicationAuthorized"))||!Boolean.FALSE.equals(result.opt("externalEffectsAuthorized"))||
            !request.getString("retainedIndexDigest").equals(result.opt("sourceIndexDigest"))||
            !request.getString("workshopDigest").equals(result.opt("originalWorkshopDigest"))||
            !digest.equals(ControlCognitiveTasks.requestSha256(result)))throw new SecurityException("The selected product architecture changed or is no longer available");
        requireIndex(tasks,store,request.getString("indexedFromTaskId"),request.getString("retainedIndexDigest"));
        validateCurrent(store,request);return task;
    }
    static JSONObject productConstructionRequest(ControlCognitiveTasks tasks,ControlCognitiveStore store,String designId,String resultDigest)throws Exception{
        JSONObject parent=checkedProductDesign(tasks,store,designId,resultDigest),prior=parent.getJSONObject("request"),result=parent.getJSONObject("result");
        JSONObject request=new JSONObject(prior.toString()),design=result.getJSONObject("designRequest"),architecture=result.getJSONObject("architecture");
        if(!"architecture-proposed".equals(architecture.opt("state"))||!Boolean.FALSE.equals(architecture.opt("externalEffectsAuthorized"))||
            !architecture.getString("designDigest").matches("[0-9a-f]{64}")||design.has("snapshot")||
            !prior.getString("originalWorkshopObjective").equals(design.opt("originalObjective")))throw new SecurityException("reviewed_product_architecture_invalid");
        for(String field:new String[]{"originalObjective","requirements","components"})request.put(field,design.get(field));
        if(design.optJSONObject("systemDesign")!=null){
            JSONObject system=design.getJSONObject("systemDesign");
            if(!Boolean.TRUE.equals(architecture.opt("systemContract"))||!architecture.getString("designDigest").equals(system.opt("designDigest"))||
                !Boolean.TRUE.equals(system.getJSONObject("body").opt("contractComplete")))throw new SecurityException("reviewed_complete_system_design_invalid");
            request.put("systemDesign",new JSONObject(system.toString()));
        }
        return request.put("operation",PRODUCT_CONSTRUCTION_OPERATION).put("productDesignTaskId",designId).put("productDesignResultDigest",resultDigest)
            .put("designDigest",architecture.getString("designDigest")).put("ownerApprovedDesign",true);
    }
    static void validateProductConstructionCurrent(ControlCognitiveTasks tasks,ControlCognitiveStore store,JSONObject request)throws Exception{
        if(!PRODUCT_CONSTRUCTION_OPERATION.equals(request.opt("operation")))return;
        if(!Boolean.TRUE.equals(request.opt("ownerApprovedDesign"))||!request.has("productDesignTaskId"))throw new SecurityException("reviewed_product_architecture_approval_required");
        JSONObject original=productConstructionRequest(tasks,store,request.getString("productDesignTaskId"),request.getString("productDesignResultDigest"));
        for(String field:new String[]{"project","repositoryId","repositoryRevision","repositoryReferences","retainedIndexDigest","workshopDigest","workshop","originalObjective","requirements","components","designDigest","ownerApprovedDesign"})
            if(!ControlCognitiveTasks.requestSha256(new JSONObject().put("value",original.get(field))).equals(ControlCognitiveTasks.requestSha256(new JSONObject().put("value",request.get(field)))))
                throw new SecurityException("reviewed_product_construction_scope_changed");
        if(original.has("systemDesign")!=request.has("systemDesign")||original.has("systemDesign")&&
            !ControlCognitiveTasks.requestSha256(original.getJSONObject("systemDesign")).equals(ControlCognitiveTasks.requestSha256(request.getJSONObject("systemDesign"))))
            throw new SecurityException("reviewed_complete_system_construction_scope_changed");
    }
    static JSONObject executionRequest(ControlCognitiveTasks tasks,ControlCognitiveStore store,String indexTaskId,String indexDigest,JSONObject entry,Object input)throws Exception{
        JSONObject parent=requireIndex(tasks,store,indexTaskId,indexDigest),request=parent.getJSONObject("request");
        if(entry==null)throw new IllegalArgumentException("Select an original function");
        Set<String> modules=new HashSet<>(),rustPaths=new HashSet<>();JSONArray originalRefs=request.getJSONArray("repositoryReferences");
        for(int i=0;i<originalRefs.length();i++){
            JSONObject ref=originalRefs.getJSONObject(i);String module=ref.optString("module",""),path=ref.getString("path");
            if(!module.isEmpty())modules.add(module);if(path.endsWith(".rs"))rustPaths.add(path);
        }
        validateIndexedEntry(entry,parent.getJSONObject("result"),modules,rustPaths);
        JSONObject execution=new JSONObject();
        for(String field:new String[]{"retainedRepository","ownerRepositoryPermission","project","repositoryId","repositoryRevision","repositoryReferences","repositoryBytes","largestRepositorySourceBytes","sourceDependencies"})
            execution.put(field,request.get(field));
        copyDraftPins(request,execution);
        return new JSONObject(execution.toString()).put("operation",EXECUTE_OPERATION).put("indexedFromTaskId",indexTaskId).put("retainedIndexDigest",indexDigest)
            .put("entry",new JSONObject(entry.toString())).put("input",input==null?JSONObject.NULL:input);
    }
    static JSONObject maintenanceRequest(ControlCognitiveTasks tasks,ControlCognitiveStore store,String indexId,String digest)throws Exception{return maintenanceRequest(tasks,store,indexId,digest,true);}
    private static JSONObject focusedLegacyProbeRequest(ControlCognitiveTasks tasks,ControlCognitiveStore store,String indexId,String digest,String objective)throws Exception{
        JSONObject request=objective.isBlank()?maintenanceRequest(tasks,store,indexId,digest):maintenanceFocusRequest(tasks,store,indexId,digest,objective);
        request.remove("referenceEntries");return request.put("operation",PROBE_OPERATION).put("probeObjective",objective);
    }
    /** The native repository engine, rather than a host lexical shortlist,
     * owns natural-role discovery across the complete authorized original
     * source manifest. A read-only observation also gains source-derived
     * inputs and original authored test evidence without requiring the owner
     * to supply function names or behavioral examples. */
    static JSONObject probeRequest(ControlCognitiveTasks tasks,ControlCognitiveStore store,String indexId,String digest,String objective)throws Exception{
        if(objective==null||objective.isBlank())return focusedLegacyProbeRequest(tasks,store,indexId,digest,objective==null?"":objective);
        return nativeObjectiveRequest(tasks,store,indexId,digest,objective,PROBE_OPERATION)
            .put("diagnoseOnly",true).put("observeSourceBehavior",true)
            .put("sourceDerivedStructuralProbes",true).put("includeRepositoryAuthoredEvidence",true)
            .put("targetedObjectiveProbes",true);
    }
    static JSONObject objectiveRepairRequest(ControlCognitiveTasks tasks,ControlCognitiveStore store,String indexId,String digest,String objective)throws Exception{
        if(objective==null||objective.isBlank())throw new IllegalArgumentException("Describe the original expected behavior before preparing a conditional source correction");
        return nativeObjectiveRequest(tasks,store,indexId,digest,objective,OBJECTIVE_REPAIR_OPERATION);
    }
    private static JSONObject checkedAuthoredProbe(ControlCognitiveTasks tasks,ControlCognitiveStore store,String id,String digest)throws Exception{
        JSONObject task=tasks.task(id),request=task.getJSONObject("request"),result=task.getJSONObject("result");
        if(!retained(request)||!PROBE_OPERATION.equals(request.opt("operation"))||!Boolean.TRUE.equals(request.opt("diagnoseOnly"))||
            !Boolean.TRUE.equals(request.opt("includeRepositoryAuthoredEvidence"))||!Boolean.TRUE.equals(request.opt("observeSourceBehavior"))||
            !("completed".equals(task.opt("status"))||"blocked".equals(task.opt("status")))||task.optBoolean("workerActive",false)||task.optBoolean("deletionPending",false)||
            !task.optString("requestedControl","").isEmpty()||!ElysiumInitiative.visible(task)||digest==null||!digest.equals(ControlCognitiveTasks.requestSha256(result))||
            !"asterion.control.original-source-behavior-probes/1".equals(result.opt("schema"))||!"source-probes-observed".equals(result.opt("state"))||
            !Boolean.TRUE.equals(result.opt("complete"))||!Boolean.FALSE.equals(result.opt("ownerSuppliedEntryPoints"))||
            !Boolean.FALSE.equals(result.opt("publicationAuthorized"))||!Boolean.FALSE.equals(result.opt("externalEffectsAuthorized"))||
            !Boolean.FALSE.equals(result.opt("originalSnapshotModified"))||result.optInt("repositoryAuthoredEvidenceContradictions",0)<=0)
            throw new SecurityException("The selected original source-authored contradiction evidence changed or was withdrawn");
        validateCurrent(store,request);validateProbeCurrent(tasks,store,request);return request;
    }
    /** A reviewed original test contradiction is an independent expected
     * behavioral source, not a substitute for original repository permission
     * or a grant to execute external tests. Keep the exact original selection. */
    static JSONObject authoredRepairRequest(ControlCognitiveTasks tasks,ControlCognitiveStore store,String probeId,String resultDigest)throws Exception{
        JSONObject prior=checkedAuthoredProbe(tasks,store,probeId,resultDigest),request=new JSONObject();
        for(String field:new String[]{"retainedRepository","ownerRepositoryPermission","project","repositoryId","repositoryRevision","repositoryReferences","repositoryBytes","largestRepositorySourceBytes","sourceDependencies","indexedFromTaskId","retainedIndexDigest","probeObjective"})request.put(field,prior.get(field));
        copyDraftPins(prior,request);
        if(Boolean.TRUE.equals(prior.opt("nativeDiscoveryFromPartialIndex")))request.put("nativeDiscoveryFromPartialIndex",true).put("nativeDiscoverySourceManifest",prior.getJSONArray("nativeDiscoverySourceManifest"));
        request.put("operation",OBJECTIVE_REPAIR_OPERATION).put("repairFromOriginalAuthoredEvidence",true).put("authoredRepairParentTaskId",probeId).put("authoredRepairParentResultDigest",resultDigest);
        validateProbeCurrent(tasks,store,request);return request;
    }
    private static boolean admittedNativeDeclarationPath(String path){
        String lower=path.toLowerCase(java.util.Locale.ROOT);
        return lower.endsWith(".java")||lower.endsWith(".kt")||lower.endsWith(".kts")||lower.endsWith(".py")||lower.endsWith(".rs")||lower.endsWith(".ts")||lower.endsWith(".mts")||lower.endsWith(".c")||lower.endsWith(".cpp")||lower.endsWith(".cc")||lower.endsWith(".cxx");
    }
    private static JSONObject nativeObjectiveRequest(ControlCognitiveTasks tasks,ControlCognitiveStore store,String indexId,String digest,String objective,String operation)throws Exception{
        JSONObject parent=requireObjectiveSourceSelection(tasks,store,indexId,digest,false),prior=parent.getJSONObject("request");
        boolean partial=!"indexed".equals(parent.getJSONObject("result").opt("state"));
        JSONArray refs=prior.getJSONArray("repositoryReferences");boolean source=false;
        for(int i=0;i<refs.length();i++)if(admittedNativeDeclarationPath(refs.getJSONObject(i).getString("path")))source=true;
        if(!source)throw new IllegalArgumentException("Native original-source declaration discovery currently requires retained Java, Kotlin, Python, Rust, TypeScript, C or C++ source");
        JSONObject request=new JSONObject();
        for(String field:new String[]{"retainedRepository","ownerRepositoryPermission","project","repositoryId","repositoryRevision","repositoryReferences","repositoryBytes","largestRepositorySourceBytes","sourceDependencies"})request.put(field,prior.get(field));
        copyDraftPins(prior,request);
        request.put("operation",operation).put("indexedFromTaskId",indexId).put("retainedIndexDigest",digest).put("probeObjective",objective);
        // No entries, source shortlist, model-supplied snapshot or explicit
        // entry guess is manufactured by the Android host.
        if(partial)request.put("nativeDiscoveryFromPartialIndex",true).put("nativeDiscoverySourceManifest",new JSONArray(parent.getJSONObject("result").getJSONArray("sourceManifest").toString()));
        return request;
    }
    /** Materialize the exact reviewed native result and original source pins
     * for the trusted host's isolated compiler/test gate. This is not a host
     * execution permission, a test command, a publication action or a
     * candidate-controlled shell request. The existing authorization
     * broker must attach the separate approved host qualification grant. */
    /** A candidate with untested source behavior changes may enter the
     * independent host qualification gate only when every exact original
     * authored assertion was replayed after freezing with zero known failures.
     * This is a reviewable qualification object, never a successful-test claim. */
    static boolean authoredNeedsEvidenceQualification(JSONObject result){
        try{
            if(result==null||!"objective-derived-isolated-repair-needs-evidence".equals(result.opt("state"))||!Boolean.TRUE.equals(result.opt("repairFromOriginalAuthoredEvidence")))return false;
            JSONObject summary=result.getJSONObject("originalAuthoredRepairEvidence"),detail=result.getJSONObject("detail"),original=result.getJSONObject("originalObjectiveEvidence");
            int count=summary.optInt("qualifiedOriginalAuthoredAssertions",-1),unknown=detail.optInt("unresolvedDownstreamBehaviorChanges",-1);
            if(count<=0||unknown<=0||detail.optInt("explicitOrPreservationFailures",-1)!=0||detail.optInt("unexploredOriginalEntries",-1)!=0||!Boolean.TRUE.equals(detail.opt("candidateFrozenBeforeFinalReplay"))||
                summary.optInt("candidateOriginalAuthoredAssertionsReplayed",-1)!=count||summary.optInt("candidateOriginalAuthoredFailures",-1)!=0||
                !Boolean.TRUE.equals(summary.opt("originalAuthoredEvidenceUsedForCandidateSelection"))||!Boolean.FALSE.equals(summary.opt("independentHeldOutTestQualificationEstablished")))return false;
            java.util.Map<String,String> expectations=new java.util.HashMap<>();JSONArray sourceEntries=original.getJSONArray("sourceEntries");int contradictions=0;
            for(int i=0;i<sourceEntries.length();i++){JSONArray rows=sourceEntries.getJSONObject(i).getJSONArray("cases");for(int j=0;j<rows.length();j++){
                JSONObject row=rows.getJSONObject(j),evidence=row.optJSONObject("repositoryAuthoredEvidence"),assessment=row.optJSONObject("repositoryAuthoredAssessment");
                if(evidence==null||assessment==null||!(assessment.opt("matched") instanceof Boolean matched))continue;
                JSONObject expected=evidence.optJSONObject("expected");if(!"observed-completion".equals(row.opt("state"))||expected==null||!"return-literal".equals(expected.opt("kind")))continue;
                if(!Boolean.TRUE.equals(evidence.opt("originalRepositoryAuthoredEvidence"))||!Boolean.TRUE.equals(evidence.opt("independentOfCurrentNativeObjectiveGeneration"))||!Boolean.FALSE.equals(evidence.opt("actualOriginalHostTestExecutedByNativeInference"))||!expected.has("value"))return false;
                String id=row.getString("id"),pin=ControlCognitiveTasks.requestSha256(new JSONObject().put("value",expected.get("value")));if(expectations.put(id,pin)!=null)return false;if(!matched)contradictions++;
            }}
            if(expectations.size()!=count||contradictions<=0||summary.optInt("originalAuthoredContradictions",-1)!=contradictions)return false;
            JSONArray replay=detail.getJSONArray("prospectiveCases");Set<String> seen=new HashSet<>();int observedUnknown=0;
            for(int i=0;i<replay.length();i++){JSONObject row=replay.getJSONObject(i);if(!"final".equals(row.opt("phase")))continue;if(Boolean.FALSE.equals(row.opt("matched"))&&Boolean.FALSE.equals(row.opt("required")))observedUnknown++;
                if(!Boolean.TRUE.equals(row.opt("originalRepositoryAuthoredExpectation")))continue;String id=row.getString("originalProbeId");
                if(!seen.add(id)||!expectations.containsKey(id)||!Boolean.TRUE.equals(row.opt("matched"))||!Boolean.TRUE.equals(row.opt("required"))||!row.has("expected")||!expectations.get(id).equals(ControlCognitiveTasks.requestSha256(new JSONObject().put("value",row.get("expected")))))return false;
            }return seen.size()==count&&observedUnknown==unknown;
        }catch(Exception invalid){return false;}
    }
    /** Actual native source-derived candidate admission. A state label
     * alone is insufficient: the frozen source proposal, original manifest,
     * every reopened source contract, and original replacement hashes must
     * agree. Independent host compilation/behavior remains unestablished. */
    static boolean productionCandidateQualification(JSONObject result){
        try{
            if(result==null||!"asterion.control.original-source-production-contract-repair/1".equals(result.opt("schema"))||
                !Set.of("native-frozen-source-derived-repository-repair-candidate","native-frozen-joint-original-source-derived-repository-repair-candidate").contains(result.optString("state"))||
                !Boolean.TRUE.equals(result.opt("complete"))||!Boolean.FALSE.equals(result.opt("objectiveComplete"))||
                !Boolean.FALSE.equals(result.opt("actualUnresolvedContradictedSourcePort"))||!Boolean.FALSE.equals(result.opt("actualHostCompilationEstablished"))||
                !Boolean.FALSE.equals(result.opt("actualIndependentWholeObjectiveFulfillmentEstablished"))||!Boolean.FALSE.equals(result.opt("externalEffectsAuthorized"))||
                !Boolean.FALSE.equals(result.opt("publicationAuthorized"))||!Boolean.FALSE.equals(result.opt("originalSnapshotModified")))return false;
            JSONObject proposal=result.getJSONObject("sourceProposal"),artifact=result.getJSONObject("editableCandidateArtifact"),joint=result.getJSONObject("actualJointSourceContractRequalification");
            String pin=proposal.getString("candidateDigest");
            if(!"asterion.control.interprocedural-source-set/1".equals(proposal.opt("schema"))||!Boolean.TRUE.equals(proposal.opt("nativeAuthoredSource"))||
                !Boolean.FALSE.equals(proposal.opt("publicationAuthorized"))||!Boolean.FALSE.equals(proposal.opt("originalSnapshotModified"))||
                !pin.matches("[a-f0-9]{64}")||!pin.equals(result.opt("frozenSourceCandidateDigest"))||!pin.equals(joint.opt("actualCanonicalSourceProposalDigest"))||
                !pin.equals(artifact.opt("candidateDigest"))||!"asterion.control.editable-repository-source-candidate/1".equals(artifact.opt("schema"))||
                !result.optString("originalObjective").equals(artifact.opt("originalObjective"))||
                !Boolean.TRUE.equals(artifact.opt("actualReplacementBytesRetainedInCanonicalSourceProposal"))||!Boolean.FALSE.equals(artifact.opt("externalHostExecutionAuthorized"))||
                !Boolean.FALSE.equals(artifact.opt("publicationAuthorized"))||!Boolean.FALSE.equals(artifact.opt("originalSnapshotModified"))||
                !artifact.optString("actualJointSourceContractReplayDigest").matches("[a-f0-9]{64}")||
                !artifact.optString("actualJointSourceContractReplayDigest").equals(joint.opt("actualJointSourceContractReplayDigest")))return false;
            JSONArray scopes=joint.getJSONArray("actualJointReopenedOriginalContractScopes");boolean changed=false;
            if(scopes.length()==0||joint.optInt("actualJointSourceTransactionCoveredPorts",-1)!=scopes.length())return false;
            for(int i=0;i<scopes.length();i++){JSONObject scope=scopes.getJSONObject(i);if(!scope.optString("actualJointCandidateReopenedProgramDigest").matches("[a-f0-9]{64}"))return false;
                changed|=scope.optBoolean("sourceEditRequired",false);
                if(scope.optBoolean("actualSourceIdentityReplacesRedundantProspectiveExecutions",false)){
                    JSONArray identities=scope.optJSONArray("actualReopenedExactSourceComputationIdentities");
                    if(identities==null||identities.length()==0||!Boolean.TRUE.equals(scope.opt("actualUnexecutedSourceInputsNotCountedAsPassed")))return false;
                    for(int j=0;j<identities.length();j++){JSONObject proof=identities.getJSONObject(j);
                        if(!Boolean.TRUE.equals(proof.opt("actualExactPureProgramIdentity"))||!proof.optString("exactCanonicalProgramDigest").matches("[a-f0-9]{64}")||
                            !Boolean.FALSE.equals(proof.opt("actualIndependentWholeObjectiveFulfillmentEstablished")))return false;}
                }
                JSONArray observations=scope.getJSONArray("actualJointSourceContractObservations");if(observations.length()==0)return false;
                for(int j=0;j<observations.length();j++){JSONObject row=observations.getJSONObject(j);if(!Boolean.TRUE.equals(row.opt("matched"))||!row.has("actualJointCandidateOutput")||
                    !row.has("actualOriginalSourceContract")||row.optJSONObject("actualJointCandidateExecutionReceipt")==null)return false;}
            }
            if(!changed)return false;
            JSONArray edits=artifact.getJSONArray("sourceEdits"),nativeEdits=proposal.getJSONArray("sourceEdits");JSONObject manifest=artifact.getJSONObject("originalSourceManifest");Set<String> seen=new HashSet<>();
            if(edits.length()==0||edits.length()!=nativeEdits.length()||manifest.length()==0)return false;
            for(int i=0;i<edits.length();i++){JSONObject edit=edits.getJSONObject(i),origin=nativeEdits.getJSONObject(i);String path=edit.getString("path"),before=edit.getString("beforeSha256"),after=edit.getString("afterSha256");
                if(!canonicalPath(path)||!seen.add(path)||!before.matches("[a-f0-9]{64}")||!after.matches("[a-f0-9]{64}")||before.equals(after)||!before.equals(manifest.opt(path))||
                    !path.equals(origin.opt("path"))||!before.equals(origin.opt("beforeSha256"))||!after.equals(origin.opt("afterSha256"))||
                    !after.equals(hash(origin.getString("replacementSource")))||!Boolean.TRUE.equals(edit.opt("actualReplacementBytesRetainedInSourceProposal")))return false;
            }
            return true;
        }catch(Exception invalid){return false;}
    }
    /** Exact reversible source artifact from the ordinary documented objective
     * path. It is not a host build grant, source publication, or a claim that
     * uncertain original intent has been established. */
    static JSONObject reviewedDocumentedCandidateArtifact(ControlCognitiveTasks tasks,ControlCognitiveStore store,String nativeTaskId,String resultDigest)throws Exception{
        JSONObject task=tasks.task(nativeTaskId),request=task.getJSONObject("request"),result=task.getJSONObject("result");
        String state=result.optString("state");boolean production=productionCandidateQualification(result);
        boolean documented="asterion.control.documented-repository-objective-repair/1".equals(result.opt("schema"))&&
            ("native-documentary-repository-source-repair-proposed".equals(state)||"native-documentary-repository-source-candidate-needs-independent-objective-evidence".equals(state))&&
            Boolean.TRUE.equals(result.opt("allExplicitContractAndAuthoredChecksMatched"));
        if(!retained(request)||!OBJECTIVE_REPAIR_OPERATION.equals(request.opt("operation"))||
            !("completed".equals(task.opt("status"))||"blocked".equals(task.opt("status")))||task.optBoolean("workerActive",false)||
            task.optBoolean("deletionPending",false)||!task.optString("requestedControl","").isEmpty()||
            !ControlCognitiveTasks.requestSha256(result).equals(resultDigest)||
            !(documented||production)||
            !Boolean.TRUE.equals(result.opt("complete"))||!Boolean.FALSE.equals(result.opt("publicationAuthorized"))||
            !Boolean.FALSE.equals(result.opt("externalEffectsAuthorized"))||!Boolean.FALSE.equals(result.opt("originalSnapshotModified")))throw new SecurityException("Original native source candidate evidence changed or is incomplete.");
        validateCurrent(store,request);validateProbeCurrent(tasks,store,request);
        JSONObject artifact=result.getJSONObject("editableCandidateArtifact");
        if(!"asterion.control.editable-repository-source-candidate/1".equals(artifact.opt("schema"))||
            !request.getString("probeObjective").equals(artifact.opt("originalObjective"))||
            !artifact.optString("candidateDigest").matches("[a-f0-9]{64}")||!artifact.getString("candidateDigest").equals(result.opt("frozenSourceCandidateDigest"))||
            !Boolean.FALSE.equals(artifact.opt("externalHostExecutionAuthorized"))||!Boolean.FALSE.equals(artifact.opt("originalSnapshotModified"))||
            !Boolean.FALSE.equals(artifact.opt("publicationAuthorized")))throw new SecurityException("Source artifact authority exceeds the reviewed proposal.");
        JSONObject manifest=new JSONObject();JSONArray sources=request.getJSONArray("repositoryReferences");
        for(int i=0;i<sources.length();i++){JSONObject ref=sources.getJSONObject(i);String path=ref.getString("path");if(!canonicalPath(path)||manifest.has(path))throw new SecurityException("Invalid retained source manifest.");manifest.put(path,effectiveSourceSha256(ref));}
        if(!ControlCognitiveTasks.requestSha256(manifest).equals(ControlCognitiveTasks.requestSha256(artifact.getJSONObject("originalSourceManifest"))))
            throw new SecurityException("Source artifact original manifest changed.");
        JSONArray edits=artifact.getJSONArray("sourceEdits"),nativeEdits=result.getJSONObject(production?"sourceProposal":"actualSourceTransaction").getJSONArray("sourceEdits"),exportEdits=new JSONArray();Set<String> seen=new HashSet<>();
        if(edits.length()==0||edits.length()!=nativeEdits.length())throw new SecurityException("Candidate source transaction extent changed.");
        for(int i=0;i<edits.length();i++){JSONObject edit=edits.getJSONObject(i),origin=nativeEdits.getJSONObject(i);String path=edit.getString("path"),before=edit.getString("beforeSha256"),after=edit.getString("afterSha256");
            String replacement=production?origin.getString("replacementSource"):edit.getString("replacementSource");
            if(!canonicalPath(path)||!seen.add(path)||!before.equals(manifest.opt(path))||before.equals(after)||!after.equals(hash(replacement))||
                !path.equals(origin.opt("path"))||!before.equals(origin.opt("beforeSha256"))||!after.equals(origin.opt("afterSha256"))||
                !replacement.equals(origin.opt(production?"replacementSource":"afterSource")))throw new SecurityException("Native candidate source preimage or exact replacement changed.");
            JSONObject exported=new JSONObject(edit.toString()).put("replacementSource",replacement);
            exportEdits.put(exported);
        }
        if(production){
            // The authorized isolated host must receive exactly the generated
            // candidate tree, not extra unreviewed files hidden alongside a
            // valid edit. Every unchanged body is pinned against the original
            // repository and every changed body against the native proposal.
            JSONObject snapshot=result.getJSONObject("candidateSnapshot");JSONArray files=snapshot.getJSONArray("files");
            if(files.length()!=manifest.length()||!snapshot.optString("revision").equals("isolated-joint-original-source-repair:"+artifact.getString("candidateDigest")))
                throw new SecurityException("Frozen candidate source inventory changed.");
            java.util.Map<String,String> changed=new java.util.HashMap<>();
            for(int i=0;i<exportEdits.length();i++){JSONObject edit=exportEdits.getJSONObject(i);changed.put(edit.getString("path"),edit.getString("afterSha256"));}
            Set<String> candidatePaths=new HashSet<>();
            for(int i=0;i<files.length();i++){JSONObject file=files.getJSONObject(i);String path=file.getString("path"),actual=hash(file.getString("source"));
                if(!canonicalPath(path)||!candidatePaths.add(path)||!manifest.has(path)||!actual.equals(changed.getOrDefault(path,manifest.getString(path)))||
                    file.has("sha256")&&!actual.equals(file.opt("sha256")))throw new SecurityException("Exact isolated candidate file differs from its reviewed source transaction.");
            }
        }
        if(!ControlCognitiveTasks.requestSha256(tasks.task(nativeTaskId).getJSONObject("result")).equals(resultDigest))throw new SecurityException("Candidate changed during review.");
        return new JSONObject(artifact.toString()).put("sourceEdits",exportEdits).put("reviewedTaskId",nativeTaskId).put("reviewedResultDigest",resultDigest).put("ownerNeedsFurtherEvidence",production||!"native-documentary-repository-source-repair-proposed".equals(state)).put("hostExecutionAuthorized",false);
    }
    static JSONObject reviewedNativeCandidateEnvelope(ControlCognitiveTasks tasks,ControlCognitiveStore store,String nativeTaskId,String resultDigest,String baseline,JSONArray reviewedPaths,String hostTaskId)throws Exception{
        if(baseline==null||!baseline.matches("[a-f0-9]{40}")||hostTaskId==null||!hostTaskId.matches("[a-z][a-z0-9_-]{3,79}")||reviewedPaths==null||reviewedPaths.length()==0)
            throw new IllegalArgumentException("The exact reviewed Git baseline, host qualification profile and candidate source scope are required");
        JSONObject task=tasks.task(nativeTaskId),request=task.getJSONObject("request"),result=task.getJSONObject("result");
        boolean authoredNeedsQualification=authoredNeedsEvidenceQualification(result);
        if(!retained(request)||!OBJECTIVE_REPAIR_OPERATION.equals(request.opt("operation"))||
            !("completed".equals(task.opt("status"))||"blocked".equals(task.opt("status")))||task.optBoolean("workerActive",false)||
            task.optBoolean("deletionPending",false)||!task.optString("requestedControl","").isEmpty()||
            !ControlCognitiveTasks.requestSha256(result).equals(resultDigest)||
            !"asterion.control.objective-source-repair/1".equals(result.opt("schema"))||
            (!"objective-derived-isolated-repair-proposed".equals(result.opt("state"))&&!authoredNeedsQualification)||!Boolean.TRUE.equals(result.opt("complete"))||
            !Boolean.FALSE.equals(result.opt("originalSnapshotModified"))||!Boolean.FALSE.equals(result.opt("publicationAuthorized"))||
            !Boolean.FALSE.equals(result.opt("externalEffectsAuthorized")))throw new SecurityException("The original isolated native source candidate is no longer available");
        validateCurrent(store,request);validateProbeCurrent(tasks,store,request);
        String revision=request.getString("repositoryRevision");if(revision.matches("[a-f0-9]{40}")&&!revision.equals(baseline))throw new SecurityException("Reviewed repository revision differs from the original Git baseline");
        JSONObject discovery=result.getJSONObject("entryDiscovery"),candidate=result.getJSONObject("candidate"),detail=result.getJSONObject("detail");
        String indexDigest=discovery.getString("sourceIndexDigest");
        if(!indexDigest.matches("[a-f0-9]{64}")||!indexDigest.equals(request.opt("retainedIndexDigest"))||
            !Boolean.FALSE.equals(discovery.opt("ownerSuppliedEntryPoints"))||!Boolean.TRUE.equals(candidate.opt("nativeAuthoredSource"))||
            !Boolean.FALSE.equals(candidate.opt("publicationAuthorized"))||!Boolean.FALSE.equals(candidate.opt("originalSnapshotModified"))||
            !(Boolean.TRUE.equals(candidate.opt("actualCallerRelinkExactProgramDigest"))||Boolean.TRUE.equals(candidate.opt("actualCallerRelinkAlphaEquivalent")))||
            !candidate.optString("actualCallerRelinkedProgramDigest").matches("[a-f0-9]{64}")||
            detail.optInt("explicitOrPreservationFailures",-1)!=0||(detail.optInt("unresolvedDownstreamBehaviorChanges",-1)!=0&&!authoredNeedsQualification))
            throw new SecurityException("The native candidate's original-source re-link evidence is incomplete");
        JSONObject manifest=new JSONObject();JSONArray sources=request.getJSONArray("repositoryReferences");
        for(int i=0;i<sources.length();i++){JSONObject ref=sources.getJSONObject(i);String path=ref.getString("path");if(!canonicalPath(path)||manifest.has(path))throw new SecurityException("Invalid retained original source manifest");manifest.put(path,effectiveSourceSha256(ref));}
        Set<String> approved=new HashSet<>();for(int i=0;i<reviewedPaths.length();i++){String path=reviewedPaths.getString(i);if(!canonicalPath(path)||!manifest.has(path)||!approved.add(path))throw new SecurityException("Reviewed source candidate scope changed");}
        JSONArray edits=candidate.optJSONArray("sourceEdits");
        if(edits==null){edits=new JSONArray().put(new JSONObject().put("path",candidate.getString("sourcePath")).put("beforeSha256",candidate.getString("beforeSha256")).put("afterSha256",candidate.getString("afterSha256")).put("replacementSource",candidate.getString("replacementSource")));}
        Set<String> changed=new HashSet<>();for(int i=0;i<edits.length();i++){JSONObject edit=edits.getJSONObject(i);String path=edit.getString("path"),before=edit.getString("beforeSha256"),after=edit.getString("afterSha256");
            if(!approved.contains(path)||!changed.add(path)||!before.equals(manifest.opt(path))||!after.matches("[a-f0-9]{64}")||before.equals(after)||!after.equals(hash(edit.getString("replacementSource"))))throw new SecurityException("Native candidate bytes or reviewed source scope changed");}
        if(!changed.equals(approved))throw new SecurityException("Reviewed isolation scope must match exact native candidate source edits");
        String raw=result.toString();JSONObject hostTask=new JSONObject().put("task_id",hostTaskId).put("target_paths",new JSONArray(reviewedPaths.toString()))
            .put("reviewed_snapshot_revision",baseline).put("native_source_index_digest",indexDigest).put("source_manifest",manifest)
            .put("native_candidate_result_sha256",hash(raw)).put("native_source_authorized",false);
        if(authoredNeedsQualification)hostTask.put("native_source_unknown_behavior_changes",detail.getInt("unresolvedDownstreamBehaviorChanges"));
        if(!ControlCognitiveTasks.requestSha256(tasks.task(nativeTaskId).getJSONObject("result")).equals(resultDigest))throw new SecurityException("Native source candidate changed during host envelope preparation");
        return new JSONObject().put("schema","asterion.control.reviewed-native-candidate-execution/1").put("nativeTaskId",nativeTaskId)
            .put("retainedResultDigest",resultDigest).put("candidateResultJson",raw).put("reviewedTask",hostTask)
            .put("existingHostExecutionAuthorizationRequired",true).put("executionAuthorized",false).put("publicationAuthorized",false);
    }
    static JSONObject compilerRepairRequest(ControlCognitiveTasks tasks,ControlCognitiveStore store,String indexId,String digest,String objective,JSONObject observation,JSONArray signatures)throws Exception{
        if(objective==null||objective.isBlank()||observation==null||signatures==null||signatures.length()==0||
            !"javac".equals(observation.opt("compiler"))||observation.optInt("exitCode",0)==0||
            !hash(observation.getString("diagnosticText")).equals(observation.opt("diagnosticSha256")))
            throw new IllegalArgumentException("Exact failed compiler evidence and dependency signature observations are required");
        JSONObject prior=requireIndex(tasks,store,indexId,digest).getJSONObject("request"),pins=observation.getJSONObject("sourcePins");
        JSONArray refs=prior.getJSONArray("repositoryReferences");if(refs.length()!=pins.length())throw new SecurityException("compiler source extent changed");
        for(int i=0;i<refs.length();i++){JSONObject ref=refs.getJSONObject(i);if(!effectiveSourceSha256(ref).equals(pins.opt(ref.getString("path"))))throw new SecurityException("compiler source revision changed");}
        for(int i=0;i<signatures.length();i++){JSONObject sig=signatures.getJSONObject(i);if(!hash(sig.getString("javap")).equals(sig.opt("signatureSha256"))||!sig.optString("artifactSha256").matches("[a-f0-9]{64}"))throw new SecurityException("compiler dependency signature changed");}
        JSONObject request=new JSONObject();for(String field:new String[]{"retainedRepository","ownerRepositoryPermission","project","repositoryId","repositoryRevision","repositoryReferences","repositoryBytes","largestRepositorySourceBytes","sourceDependencies"})request.put(field,prior.get(field));
        copyDraftPins(prior,request);
        return request.put("operation",OBJECTIVE_REPAIR_OPERATION).put("indexedFromTaskId",indexId).put("retainedIndexDigest",digest)
            .put("entries",new JSONArray()).put("probeObjective",objective).put("compilerObservation",new JSONObject(observation.toString())).put("dependencySignatures",new JSONArray(signatures.toString()));
    }
    static JSONObject compilerContinuationRequest(ControlCognitiveTasks tasks,ControlCognitiveStore store,String priorId,String resultDigest,JSONObject observation)throws Exception{
        JSONObject task=tasks.task(priorId),old=task.getJSONObject("request"),result=task.getJSONObject("result");
        if(!retained(old)||!OBJECTIVE_REPAIR_OPERATION.equals(old.opt("operation"))||!"compiler-guided-source-candidate".equals(result.opt("state"))||
            !Boolean.FALSE.equals(result.opt("originalSnapshotModified"))||!Boolean.FALSE.equals(result.opt("publicationAuthorized"))||
            task.optBoolean("workerActive",false)||task.optBoolean("deletionPending",false)||
            !java.util.Set.of("completed","blocked").contains(task.optString("status"))||!ControlCognitiveTasks.requestSha256(result).equals(resultDigest))
            throw new SecurityException("prior compiler candidate changed or revoked");
        requireIndex(tasks,store,old.getString("indexedFromTaskId"),old.getString("retainedIndexDigest"));validateCurrent(store,old);
        if(observation==null||!"javac".equals(observation.opt("compiler"))||!observation.has("exitCode")||
            !hash(observation.getString("diagnosticText")).equals(observation.opt("diagnosticSha256"))||
            !observation.optString("compilerArtifactSha256").matches("[a-f0-9]{64}"))throw new IllegalArgumentException("Exact candidate compiler observation required");
        JSONObject pins=observation.getJSONObject("sourcePins"),expected=new JSONObject();JSONArray refs=old.getJSONArray("repositoryReferences");
        for(int i=0;i<refs.length();i++){JSONObject ref=refs.getJSONObject(i);expected.put(ref.getString("path"),effectiveSourceSha256(ref));}
        JSONArray changed=result.getJSONArray("candidateFiles");java.util.Set<String> seen=new java.util.HashSet<>();
        for(int i=0;i<changed.length();i++){JSONObject f=changed.getJSONObject(i);String path=f.getString("path");if(!seen.add(path)||!expected.has(path)||!expected.getString(path).equals(f.getString("beforeSha256"))||!hash(f.getString("source")).equals(f.getString("sha256")))throw new SecurityException("isolated candidate source changed");expected.put(path,f.getString("sha256"));}
        if(!ControlCognitiveTasks.requestSha256(expected).equals(ControlCognitiveTasks.requestSha256(pins)))throw new SecurityException("candidate compiler observation source changed");
        JSONObject next=new JSONObject(old.toString());
        if(!next.has("priorCompilerObservation"))next.put("priorCompilerObservation",new JSONObject(old.getJSONObject("compilerObservation").toString()));
        next.put("compilerObservation",new JSONObject(observation.toString())).put("compilerContinuationParentTaskId",priorId).put("compilerContinuationParentResultDigest",resultDigest);
        return next;
    }
    static JSONObject hydrateCompilerCandidate(ControlCognitiveTasks tasks,ControlCognitiveStore store,JSONObject request)throws Exception{
        if(!request.has("compilerContinuationParentTaskId"))throw new SecurityException("compiler continuation parent missing");
        String id=request.getString("compilerContinuationParentTaskId"),digest=request.getString("compilerContinuationParentResultDigest");
        JSONObject task=tasks.task(id),old=task.getJSONObject("request"),result=task.getJSONObject("result");
        if(!retained(old)||!OBJECTIVE_REPAIR_OPERATION.equals(old.opt("operation"))||!"compiler-guided-source-candidate".equals(result.opt("state"))||
            !Boolean.FALSE.equals(result.opt("publicationAuthorized"))||task.optBoolean("workerActive",false)||task.optBoolean("deletionPending",false)||
            !ControlCognitiveTasks.requestSha256(result).equals(digest))throw new SecurityException("retained compiler candidate changed");
        for(String field:new String[]{"project","repositoryId","repositoryRevision","repositoryReferences","indexedFromTaskId","retainedIndexDigest"})
            if(!ControlCognitiveTasks.requestSha256(new JSONObject().put("value",old.get(field))).equals(ControlCognitiveTasks.requestSha256(new JSONObject().put("value",request.get(field)))))throw new SecurityException("compiler continuation scope changed");
        validateCurrent(store,old);return new JSONObject(result.toString());
    }
    static JSONObject sourceMechanismRequest(ControlCognitiveTasks tasks,ControlCognitiveStore store,String indexId,String digest,String objective)throws Exception{
        if(objective==null||objective.isBlank())throw new IllegalArgumentException("Describe the original computational objective");
        return focusedLegacyProbeRequest(tasks,store,indexId,digest,objective).put("operation",SOURCE_MECHANISM_OPERATION).put("objective",objective)
            .put("sourceRoot","owner-original-objective:"+hash(objective));
    }
    private static void validateProbeCurrent(ControlCognitiveTasks tasks,ControlCognitiveStore store,JSONObject request)throws Exception{
        if(!PROBE_OPERATION.equals(request.opt("operation"))&&!OBJECTIVE_REPAIR_OPERATION.equals(request.opt("operation"))&&!SOURCE_MECHANISM_OPERATION.equals(request.opt("operation")))return;
        boolean partial=Boolean.TRUE.equals(request.opt("nativeDiscoveryFromPartialIndex"));
        boolean broad=Boolean.TRUE.equals(request.opt("observeSourceBehavior"));
        boolean authored=Boolean.TRUE.equals(request.opt("repairFromOriginalAuthoredEvidence"));
        if(authored){
            if(!OBJECTIVE_REPAIR_OPERATION.equals(request.opt("operation"))||broad||request.has("entries")||request.has("compilerObservation")||request.has("repositoryObjectiveFocus")||request.has("diagnoseOnly"))throw new SecurityException("Original authored repair may not alter source selection or action scope");
            JSONObject original=checkedAuthoredProbe(tasks,store,request.getString("authoredRepairParentTaskId"),request.getString("authoredRepairParentResultDigest"));
            for(String field:new String[]{"project","repositoryId","repositoryRevision","repositoryReferences","sourceDependencies","indexedFromTaskId","retainedIndexDigest","probeObjective"})
                if(!ControlCognitiveTasks.requestSha256(new JSONObject().put("value",original.get(field))).equals(ControlCognitiveTasks.requestSha256(new JSONObject().put("value",request.get(field)))))throw new SecurityException("Original authored repair source identity changed");
        }else if(request.has("authoredRepairParentTaskId")||request.has("authoredRepairParentResultDigest"))throw new SecurityException("Unbound original authored repair authority");

        if(broad&&(!PROBE_OPERATION.equals(request.opt("operation"))||!Boolean.TRUE.equals(request.opt("diagnoseOnly"))||
                !Boolean.TRUE.equals(request.opt("sourceDerivedStructuralProbes"))||!Boolean.TRUE.equals(request.opt("includeRepositoryAuthoredEvidence"))||
                request.has("entries")||request.has("compilerObservation")||request.has("repositoryObjectiveFocus")||
                request.getString("probeObjective").isBlank()))throw new SecurityException("Broad original source observation must remain read-only and preserve the complete retained source scope");
        if(partial&&(!(OBJECTIVE_REPAIR_OPERATION.equals(request.opt("operation"))||broad)||request.has("entries")||request.has("compilerObservation")||request.has("repositoryObjectiveFocus")))throw new SecurityException("The compact original source task cannot change its discovery scope");
        JSONObject parent=partial?validatePartialObjectiveParent(tasks,store,request):requireIndex(tasks,store,request.getString("indexedFromTaskId"),request.getString("retainedIndexDigest")).getJSONObject("request");
        for(String field:new String[]{"project","repositoryId","repositoryRevision","repositoryReferences"})
            if(!ControlCognitiveTasks.requestSha256(new JSONObject().put("value",parent.get(field))).equals(ControlCognitiveTasks.requestSha256(new JSONObject().put("value",request.get(field)))))throw new SecurityException("source_probe_index_scope_changed");
    }
    static JSONObject maintenanceFocusRequest(ControlCognitiveTasks tasks,ControlCognitiveStore store,String indexId,String digest,String objective)throws Exception{
        JSONObject parent=requireIndex(tasks,store,indexId,digest);JSONObject index=parent.getJSONObject("result");
        ControlRepositoryFocus.Result focus=ControlRepositoryFocus.select(index,objective,focusSourceReader(tasks,store,parent.getJSONObject("request")));
        validateCurrent(store,parent.getJSONObject("request"));
        JSONObject request=maintenanceRequest(tasks,store,indexId,digest);
        Set<String> admitted=new HashSet<>();JSONArray original=request.getJSONArray("entries");for(int i=0;i<original.length();i++)admitted.add(ControlCognitiveTasks.requestSha256(original.getJSONObject(i)));
        JSONArray selected=focus.entries();for(int i=0;i<selected.length();i++)if(!admitted.contains(ControlCognitiveTasks.requestSha256(selected.getJSONObject(i))))throw new SecurityException("focused_entry_not_in_exact_repository");
        return request.put("entries",new JSONArray(selected.toString())).put("repositoryObjectiveFocus",focus.report())
            .put("repositoryFocusDigest",ControlCognitiveTasks.requestSha256(focus.report()));
    }
    /** Read one exact original or admitted draft source unit on demand.
     * Do not duplicate the whole decrypted repository merely to select an
     * objective, and do not read a live filesystem or a different revision. */
    private static ControlRepositoryFocus.SourceReader focusSourceReader(ControlCognitiveTasks tasks,ControlCognitiveStore store,JSONObject request)throws Exception{
        validateCurrent(store,request);
        java.util.HashMap<String,JSONObject> byPath=new java.util.HashMap<>();JSONArray refs=request.getJSONArray("repositoryReferences");
        for(int i=0;i<refs.length();i++){JSONObject ref=refs.getJSONObject(i);if(byPath.put(ref.getString("path"),ref)!=null)throw new SecurityException("focused_duplicate_original_source");}
        ControlRepositoryFocus.SourceReader predecessor=null;java.util.HashMap<String,JSONObject> changed=new java.util.HashMap<>();
        if(request.has("draftAssemblyTaskId")){
            JSONObject task=checkedAssemblyResult(tasks,store,request.getString("draftAssemblyTaskId"),request.getString("draftAssemblyResultDigest"));
            JSONObject parent=task.getJSONObject("request");
            if(!request.getString("draftBaseRepositoryRevision").equals(parent.opt("repositoryRevision")))throw new SecurityException("focused_draft_predecessor_changed");
            predecessor=focusSourceReader(tasks,store,parent);
            JSONArray changes=task.getJSONObject("result").getJSONObject("draft").getJSONArray("changes");
            for(int i=0;i<changes.length();i++){JSONObject change=changes.getJSONObject(i);if(changed.put(change.getString("path"),change)!=null)throw new SecurityException("focused_duplicate_draft_change");}
        }
        ControlRepositoryFocus.SourceReader earlier=predecessor;String project=request.getString("project");
        return (path,expected)->{
            JSONObject ref=byPath.get(path);if(ref==null||!effectiveSourceSha256(ref).equals(expected))throw new SecurityException("focused_source_not_in_reviewed_revision");
            long available=Runtime.getRuntime().maxMemory()-(Runtime.getRuntime().totalMemory()-Runtime.getRuntime().freeMemory());
            if(effectiveSourceBytes(ref)>available/4)throw new IllegalArgumentException("Insufficient current memory for pinned original source investigation");
            byte[] bytes;
            if(earlier==null){
                JSONObject source=store.sourceSnapshot(ref.getString("sourceId"));validate(ref,source,project);
                String original=source.getString("text");bytes=original.getBytes(StandardCharsets.UTF_8);
                if(bytes.length!=ref.getLong("sourceBytes")||!hash(original).equals(ref.getString("sourceSha256")))throw new SecurityException("focused_original_bytes_changed");
            }else{
                JSONObject change=changed.get(path);
                if(change==null)bytes=earlier.read(path,expected);
                else{
                    // The preceding source is verified before using the
                    // independently assessed replacement.
                    earlier.read(path,change.getString("beforeSha256"));
                    String replacement=change.getString("replacementSource");bytes=replacement.getBytes(StandardCharsets.UTF_8);
                    if(!expected.equals(change.getString("afterSha256"))||!expected.equals(hash(replacement)))throw new SecurityException("focused_draft_bytes_changed");
                }
            }
            if(bytes.length!=effectiveSourceBytes(ref))throw new SecurityException("focused_source_extent_changed");
            return bytes;
        };
    }
    /** Assess/repair one exact mapped entry using original source-authored
     * contracts while retaining the entire selected repository's reference
     * context. This is the same maintenance engine, not a second repair path. */
    static JSONObject maintenanceEntryRequest(ControlCognitiveTasks tasks,ControlCognitiveStore store,String indexId,String digest,JSONObject selected)throws Exception{
        if(selected==null)throw new IllegalArgumentException("Select an exact mapped source entry");
        JSONObject maintenance=maintenanceRequest(tasks,store,indexId,digest);
        JSONArray entries=maintenance.getJSONArray("entries");
        String wanted=ControlCognitiveTasks.requestSha256(selected);
        for(int i=0;i<entries.length();i++){
            JSONObject entry=entries.getJSONObject(i);
            if(wanted.equals(ControlCognitiveTasks.requestSha256(entry)))
                return maintenance.put("entries",new JSONArray().put(new JSONObject(entry.toString())));
        }
        throw new IllegalArgumentException("The selected entry is not mapped in this exact current repository");
    }
    /** The specialist-owned exact entry selector projection is shared by
     * request preparation and native source evidence. Mapped syntax is not
     * a successful execution or any permission to change source. */
    static JSONArray mappedEntriesForUnit(JSONObject unit,boolean includeJava)throws Exception{
        JSONArray entries=new JSONArray();Set<String> seen=new HashSet<>();
        if(unit==null||!"indexed".equals(unit.opt("status")))return entries;
        boolean rust="rust".equals(unit.opt("language")),python="python".equals(unit.opt("language")),javaValue=includeJava&&"java".equals(unit.opt("language")),kotlinValue=includeJava&&"kotlin".equals(unit.opt("language"));
        if(!rust&&!python&&!javaValue&&!kotlinValue)return entries;
        String module=unit.optString("module",""),path=unit.optString("path","");
        if(python&&module.isBlank())return entries;
        JSONObject file=unit.optJSONObject("file");JSONArray symbols=file==null?null:file.optJSONArray("symbols");
        for(int j=0;symbols!=null&&j<symbols.length();j++){
            JSONObject symbol=symbols.getJSONObject(j);
            if(!"function".equals(symbol.opt("kind"))||symbol.optString("name","").isBlank()||!javaValue&&!symbol.isNull("parent"))continue;
            if((rust||javaValue||kotlinValue)&&!Boolean.TRUE.equals(symbol.opt("has_body")))continue;
            JSONObject entry=new JSONObject().put("symbol",symbol.getString("name"));
            if(javaValue){JSONObject sig=symbol.optJSONObject("javaValueSignature");if(sig==null)continue;entry.put("language","java").put("path",path).put("type",sig.getString("owner")).put("parameterTypes",new JSONArray(sig.getJSONArray("parameterTypes").toString()));}
            else if(kotlinValue){JSONObject sig=symbol.optJSONObject("kotlinValueSignature");if(sig==null||!Boolean.TRUE.equals(sig.opt("topLevel")))continue;entry.put("language","kotlin").put("path",path).put("parameterTypes",new JSONArray(sig.getJSONArray("parameterTypes").toString()));}
            else if(rust)entry.put("language","rust").put("path",path);else entry.put("module",module);
            if(seen.add(ControlCognitiveTasks.requestSha256(entry)))entries.put(entry);
        }
        return entries;
    }
    static JSONArray typedEntryParameters(JSONObject index,JSONObject entry)throws Exception{
        String language=entry.optString("language");if(!java.util.Set.of("java","kotlin").contains(language))return null;
        JSONArray units=index.getJSONArray("units");JSONArray found=null;
        for(int i=0;i<units.length();i++){
            JSONObject unit=units.getJSONObject(i);if(!language.equals(unit.opt("language"))||!"indexed".equals(unit.opt("status"))||!entry.getString("path").equals(unit.opt("path")))continue;
            JSONArray symbols=unit.getJSONObject("file").optJSONArray("symbols");for(int j=0;symbols!=null&&j<symbols.length();j++){
                JSONObject symbol=symbols.getJSONObject(j),sig=symbol.optJSONObject(language+"ValueSignature");
                if(sig==null||!entry.getString("symbol").equals(symbol.opt("name"))||!entry.getJSONArray("parameterTypes").toString().equals(sig.getJSONArray("parameterTypes").toString())||
                    "java".equals(language)&&!entry.getString("type").equals(sig.opt("owner")))continue;
                if(found!=null)throw new SecurityException("typed_entry_parameters_ambiguous");found=new JSONArray(sig.getJSONArray("parameters").toString());
            }
        }return found;
    }
    private static JSONObject maintenanceRequest(ControlCognitiveTasks tasks,ControlCognitiveStore store,String indexId,String digest,boolean includeJava)throws Exception{
        JSONObject parent=requireIndex(tasks,store,indexId,digest),prior=parent.getJSONObject("request"),index=parent.getJSONObject("result");
        JSONArray units=index.getJSONArray("units"),entries=new JSONArray();Set<String> seen=new HashSet<>();
        for(int i=0;i<units.length();i++){
            JSONArray mapped=mappedEntriesForUnit(units.getJSONObject(i),includeJava);
            for(int j=0;j<mapped.length();j++){
                JSONObject entry=mapped.getJSONObject(j);
                if(seen.add(ControlCognitiveTasks.requestSha256(entry)))entries.put(entry);
            }
        }
        if(entries.length()==0)throw new IllegalArgumentException("The exact source index has no mapped owned function entries");
        JSONObject maintenance=new JSONObject();
        for(String field:new String[]{"retainedRepository","ownerRepositoryPermission","project","repositoryId","repositoryRevision","repositoryReferences","repositoryBytes","largestRepositorySourceBytes","sourceDependencies"})
            maintenance.put(field,prior.get(field));
        copyDraftPins(prior,maintenance);
        return maintenance.put("operation",MAINTENANCE_OPERATION).put("indexedFromTaskId",indexId).put("retainedIndexDigest",digest)
            .put("entries",entries).put("referenceEntries",new JSONArray(entries.toString()));
    }
    private static JSONObject checkedMaintenanceTask(ControlCognitiveTasks tasks,ControlCognitiveStore store,String id,String digest)throws Exception{
        JSONObject task=tasks.task(id),request=task.optJSONObject("request"),result=task.optJSONObject("result");
        if(request==null||result==null||!MAINTENANCE_OPERATION.equals(request.opt("operation"))||!retained(request)||
            !("completed".equals(task.opt("status"))||"blocked".equals(task.opt("status")))||task.optBoolean("workerActive",false)||
            task.optBoolean("deletionPending",false)||!task.optString("requestedControl","").isEmpty()||
            !"maintenance-assessment-completed".equals(result.opt("state"))||!Boolean.TRUE.equals(result.opt("complete"))||
            !Boolean.FALSE.equals(result.opt("publicationAuthorized"))||!Boolean.FALSE.equals(result.opt("externalEffectsAuthorized"))||
            result.optInt("assessedRevisionProposals",0)<1||digest==null||!digest.equals(ControlCognitiveTasks.requestSha256(result)))
            throw new SecurityException("The selected assessed original source proposals changed or were withdrawn");
        validateCurrent(store,request);return task;
    }
    private static final String[] DRAFT_PINS={"draftAssemblyTaskId","draftAssemblyResultDigest","draftBaseRepositoryRevision","draftRepositoryBytes","largestDraftRepositorySourceBytes","draftLineageResultBytes"};
    static String effectiveSourceSha256(JSONObject reference){return reference.optString("draftSourceSha256",reference.optString("sourceSha256"));}
    private static long effectiveSourceBytes(JSONObject reference){return reference.optLong("draftSourceBytes",reference.optLong("sourceBytes",-1));}
    private static void copyDraftPins(JSONObject parent,JSONObject next)throws Exception{
        for(String field:DRAFT_PINS)if(parent.has(field))next.put(field,parent.get(field));
    }
    private static final ThreadLocal<Set<String>> validatingDraft=new ThreadLocal<>();
    private static JSONObject checkedAssemblyResult(ControlCognitiveTasks tasks,ControlCognitiveStore store,String id,String digest)throws Exception{
        JSONObject task=tasks.task(id),request=task.optJSONObject("request"),result=task.optJSONObject("result");
        if(request==null||result==null||!ASSEMBLY_OPERATION.equals(request.opt("operation"))||!retained(request)||
            !Set.of("completed","blocked").contains(task.optString("status"))||task.optBoolean("workerActive",false)||
            task.optBoolean("deletionPending",false)||!task.optString("requestedControl","").isEmpty()||
            !"asterion.control.repository-assembly/1".equals(result.opt("schema"))||!"draft-contracts-assessed".equals(result.opt("state"))||
            !Boolean.TRUE.equals(result.opt("complete"))||!Boolean.TRUE.equals(result.opt("compatibilityChecksPassed"))||
            !Boolean.FALSE.equals(result.opt("publicationAuthorized"))||!Boolean.FALSE.equals(result.opt("externalEffectsAuthorized"))||
            !Boolean.FALSE.equals(result.opt("originalSnapshotModified"))||!Boolean.FALSE.equals(result.opt("generalRepositoryQualification"))||
            digest==null||!digest.equals(ControlCognitiveTasks.requestSha256(result)))
            throw new SecurityException("The selected assessed source draft changed or was withdrawn");
        validateCurrent(store,request);hydrateAssembly(tasks,store,request);
        if(!tasks.reviewedResultCurrent(id,digest,request.getString("project"),request.optString("conversation_id","")))
            throw new SecurityException("Assessed source draft revoked");
        return task;
    }
    /** The new index owns only immutable overlay pins. Actual candidate source
     * bytes come from the already assessed Work result, and unchanged bytes
     * remain with their original repository source owner. No source copy or
     * publication authority is created by indexing this isolated revision. */
    static JSONObject draftIndexRequest(ControlCognitiveTasks tasks,ControlCognitiveStore store,String id,String digest)throws Exception{
        Set<String> active=validatingDraft.get();boolean outer=active==null;
        if(outer){active=new HashSet<>();validatingDraft.set(active);}
        if(!active.add(id))throw new SecurityException("cyclic_assessed_source_draft_lineage");
        try{
            JSONObject task=checkedAssemblyResult(tasks,store,id,digest),parent=task.getJSONObject("request"),report=task.getJSONObject("result"),draft=report.getJSONObject("draft");
            String revision=draft.getString("revision");
            if(!revision.matches("draft:[0-9a-f]{64}")||revision.equals(parent.opt("repositoryRevision")))throw new SecurityException("assessed_draft_revision_identity_changed");
            JSONArray refs=new JSONArray(parent.getJSONArray("repositoryReferences").toString()),changes=draft.getJSONArray("changes");
            java.util.HashMap<String,JSONObject> paths=new java.util.HashMap<>();
            for(int i=0;i<refs.length();i++){JSONObject ref=refs.getJSONObject(i);if(paths.put(ref.getString("path"),ref)!=null)throw new SecurityException("assessed_draft_duplicate_path");}
            Set<String> touched=new HashSet<>();
            for(int i=0;i<changes.length();i++){
                JSONObject change=changes.getJSONObject(i);String path=change.getString("path"),replacement=change.getString("replacementSource"),after=change.getString("afterSha256");
                JSONObject ref=paths.get(path);
                if(ref==null||!touched.add(path)||!canonicalPath(path)||!effectiveSourceSha256(ref).equals(change.opt("beforeSha256"))||
                    !after.matches("[0-9a-f]{64}")||!after.equals(hash(replacement)))throw new SecurityException("assessed_draft_source_bytes_changed");
                ref.put("draftSourceSha256",after).put("draftSourceBytes",replacement.getBytes(StandardCharsets.UTF_8).length);
            }
            if(touched.isEmpty())throw new SecurityException("assessed_draft_no_source_changes");
            long bytes=0,largest=0;
            for(int i=0;i<refs.length();i++){long extent=effectiveSourceBytes(refs.getJSONObject(i));if(extent<0)throw new SecurityException("assessed_draft_extent_changed");bytes=Math.addExact(bytes,extent);largest=Math.max(largest,extent);}
            JSONObject next=new JSONObject();
            for(String field:new String[]{"retainedRepository","ownerRepositoryPermission","project","repositoryId","repositoryBytes","largestRepositorySourceBytes","sourceDependencies"})next.put(field,parent.get(field));
            return next.put("operation",OPERATION).put("repositoryRevision",revision).put("repositoryReferences",refs)
                .put("draftAssemblyTaskId",id).put("draftAssemblyResultDigest",digest).put("draftBaseRepositoryRevision",parent.getString("repositoryRevision"))
                .put("draftRepositoryBytes",bytes).put("largestDraftRepositorySourceBytes",largest)
                .put("draftLineageResultBytes",Math.addExact(parent.optLong("draftLineageResultBytes",0),report.toString().getBytes(StandardCharsets.UTF_8).length));
        }finally{active.remove(id);if(outer)validatingDraft.remove();}
    }
    static void validateDraftIndexLineage(ControlCognitiveTasks tasks,ControlCognitiveStore store,JSONObject request)throws Exception{
        if(!request.has("draftAssemblyTaskId"))return;
        JSONObject expected=draftIndexRequest(tasks,store,request.getString("draftAssemblyTaskId"),request.getString("draftAssemblyResultDigest"));
        for(String field:new String[]{"project","repositoryId","repositoryRevision","repositoryReferences","repositoryBytes","largestRepositorySourceBytes"})
            if(!ControlCognitiveTasks.requestSha256(new JSONObject().put("v",expected.get(field))).equals(ControlCognitiveTasks.requestSha256(new JSONObject().put("v",request.get(field)))))
                throw new SecurityException("assessed_draft_snapshot_changed");
        for(String field:DRAFT_PINS)if(!ControlCognitiveTasks.requestSha256(new JSONObject().put("v",expected.get(field))).equals(ControlCognitiveTasks.requestSha256(new JSONObject().put("v",request.get(field)))))
            throw new SecurityException("assessed_draft_lineage_changed");
        Set<String> dependencies=new HashSet<>();JSONArray actual=request.getJSONArray("sourceDependencies"),prior=expected.getJSONArray("sourceDependencies");
        for(int i=0;i<actual.length();i++)dependencies.add(actual.getString(i));
        for(int i=0;i<prior.length();i++)if(!dependencies.contains(prior.getString(i)))throw new SecurityException("assessed_draft_original_dependency_missing");
    }
    static JSONObject assemblyRequest(ControlCognitiveTasks tasks,ControlCognitiveStore store,String id,String digest)throws Exception{
        JSONObject task=checkedMaintenanceTask(tasks,store,id,digest),parent=task.getJSONObject("request"),report=task.getJSONObject("result");
        JSONObject next=new JSONObject();
        for(String field:new String[]{"retainedRepository","ownerRepositoryPermission","project","repositoryId","repositoryRevision","repositoryReferences","repositoryBytes","largestRepositorySourceBytes","sourceDependencies","indexedFromTaskId","retainedIndexDigest"})
            next.put(field,parent.get(field));
        copyDraftPins(parent,next);
        return next.put("operation",ASSEMBLY_OPERATION).put("maintenanceTaskId",id).put("maintenanceResultDigest",digest)
            .put("maintenanceResultBytes",report.toString().getBytes(StandardCharsets.UTF_8).length);
    }
    static JSONObject hydrateAssembly(ControlCognitiveTasks tasks,ControlCognitiveStore store,JSONObject request)throws Exception{
        JSONObject parent=checkedMaintenanceTask(tasks,store,request.getString("maintenanceTaskId"),request.getString("maintenanceResultDigest")),
            original=parent.getJSONObject("request"),report=parent.getJSONObject("result");
        for(String field:new String[]{"project","repositoryId","repositoryRevision","repositoryReferences","sourceDependencies","indexedFromTaskId","retainedIndexDigest"}){
            String a=ControlCognitiveTasks.requestSha256(new JSONObject().put("value",request.get(field)));
            String b=ControlCognitiveTasks.requestSha256(new JSONObject().put("value",original.get(field)));
            if(!a.equals(b))throw new SecurityException("Combined draft original repository scope changed");
        }
        if(request.getLong("maintenanceResultBytes")!=report.toString().getBytes(StandardCharsets.UTF_8).length||
            request.has("maintenance")&&!request.getString("maintenanceResultDigest").equals(ControlCognitiveTasks.requestSha256(request.getJSONObject("maintenance"))))
            throw new SecurityException("Combined draft original assessment bytes changed");
        return report;
    }
    static JSONObject contractsRequest(ControlCognitiveTasks tasks,ControlCognitiveStore store,String indexId,String digest,JSONObject entry)throws Exception{
        JSONObject request=executionRequest(tasks,store,indexId,digest,entry,new JSONObject());
        request.remove("input");return request.put("operation",CONTRACT_OPERATION);
    }
    private static JSONObject checkedContractTask(ControlCognitiveTasks tasks,ControlCognitiveStore store,String id,String digest)throws Exception{
        JSONObject task=tasks.task(id),request=task.optJSONObject("request"),result=task.optJSONObject("result");
        if(request==null||result==null||!CONTRACT_OPERATION.equals(request.opt("operation"))||
            !("completed".equals(task.opt("status"))||"blocked".equals(task.opt("status")))||task.optBoolean("workerActive",false)||
            task.optBoolean("deletionPending",false)||!task.optString("requestedControl","").isEmpty()||
            !"contracts-discovered".equals(result.opt("state"))||!Boolean.TRUE.equals(result.opt("complete"))||
            !Boolean.FALSE.equals(result.opt("externalEffectsAuthorized"))||digest==null||!digest.equals(ControlCognitiveTasks.requestSha256(result)))
            throw new SecurityException("Original source-authored contract discovery changed or was withdrawn");
        validateCurrent(store,request);return task;
    }
    private static JSONObject contractCases(JSONObject report,String fitRoot)throws Exception{
        JSONArray fit=new JSONArray(),held=new JSONArray(),rows=report.getJSONArray("contracts");Set<String> ids=new HashSet<>();
        if(fitRoot==null||!fitRoot.matches("sha256:[0-9a-f]{64}"))throw new IllegalArgumentException("Select an exact original fitting contract source");
        for(int i=0;i<rows.length();i++){
            JSONObject row=rows.getJSONObject(i);String root=row.getString("sourceRoot"),id=row.getString("id");
            if(!ids.add(id)||!root.equals("sha256:"+row.getString("sourceSha256"))||!Boolean.FALSE.equals(row.opt("observedPass")))
                throw new SecurityException("Original declared contract source identity changed");
            boolean fitting=fitRoot.equals(root);
            JSONObject observation=new JSONObject().put("id",id).put("sourceRoot",root).put("input",row.get("input")).put("output",row.get("output"))
                .put("partition",fitting?"fit":"evaluation");
            (fitting?fit:held).put(observation);
        }
        if(fit.length()==0||held.length()==0)throw new IllegalArgumentException("Repair requires declared expectations from separate fitting and held original test files");
        return new JSONObject().put("observations",fit).put("checks",new JSONArray().put(new JSONObject().put("entry",report.getJSONObject("entry")).put("cases",held)));
    }
    static JSONObject contractRepairRequest(ControlCognitiveTasks tasks,ControlCognitiveStore store,String contractId,String digest,String fitRoot)throws Exception{
        JSONObject prior=checkedContractTask(tasks,store,contractId,digest),parent=prior.getJSONObject("request"),report=prior.getJSONObject("result");
        JSONObject cases=contractCases(report,fitRoot);
        return repairRequest(tasks,store,parent.getString("indexedFromTaskId"),parent.getString("retainedIndexDigest"),parent.getJSONObject("entry"),
            new JSONArray(),cases.getJSONArray("observations"),cases.getJSONArray("checks"),true)
            .put("contractTaskId",contractId).put("contractResultDigest",digest).put("contractFitSourceRoot",fitRoot);
    }
    static void validateContractCurrent(ControlCognitiveTasks tasks,ControlCognitiveStore store,JSONObject request)throws Exception{
        validateProductConstructionCurrent(tasks,store,request);validateProbeCurrent(tasks,store,request);if(request.has("compilerContinuationParentTaskId"))hydrateCompilerCandidate(tasks,store,request);
        if(PRODUCT_DESIGN_OPERATION.equals(request.opt("operation")))hydrateProductSourceIndex(tasks,store,request);
        if(ASSEMBLY_OPERATION.equals(request.opt("operation"))){hydrateAssembly(tasks,store,request);return;}
        if(!request.has("contractTaskId"))return;
        if(!REPAIR_OPERATION.equals(request.opt("operation")))throw new SecurityException("Invalid contract-derived objective");
        JSONObject prior=checkedContractTask(tasks,store,request.getString("contractTaskId"),request.getString("contractResultDigest")),
            parent=prior.getJSONObject("request"),expected=contractCases(prior.getJSONObject("result"),request.getString("contractFitSourceRoot"));
        if(!request.getString("project").equals(parent.getString("project"))||
            !request.getString("indexedFromTaskId").equals(parent.getString("indexedFromTaskId"))||
            !request.getString("retainedIndexDigest").equals(parent.getString("retainedIndexDigest"))||
            !ControlCognitiveTasks.requestSha256(request.getJSONObject("entry")).equals(ControlCognitiveTasks.requestSha256(parent.getJSONObject("entry")))||
            !ControlCognitiveTasks.requestSha256(expected).equals(ControlCognitiveTasks.requestSha256(new JSONObject().put("observations",request.getJSONArray("observations")).put("checks",request.getJSONArray("checks")))))
            throw new SecurityException("Original contract-derived repair evidence changed");
        validateCurrent(store,request);
    }
    private static JSONObject checkedExecution(ControlCognitiveTasks tasks,ControlCognitiveStore store,String id,String digest)throws Exception{
        JSONObject task=tasks.task(id),request=task.optJSONObject("request"),result=task.optJSONObject("result");
        if(request==null||result==null||!EXECUTE_OPERATION.equals(request.opt("operation"))||
            !"completed".equals(task.opt("status"))||task.optBoolean("workerActive",false)||task.optBoolean("deletionPending",false)||
            !task.optString("requestedControl","").isEmpty()||!"repository-computed".equals(result.opt("state"))||
            !Boolean.TRUE.equals(result.opt("sourceExecutionObserved"))||!Boolean.FALSE.equals(result.opt("ambientCodeExecuted"))||
            !Boolean.FALSE.equals(result.opt("publicationAuthorized"))||digest==null||!digest.equals(ControlCognitiveTasks.requestSha256(result)))
            throw new SecurityException("original_source_computation_revoked_or_changed");
        validateCurrent(store,request);return task;
    }
    static JSONObject groundingRequest(ControlCognitiveTasks tasks,ControlCognitiveStore store,String executionId,String digest,
                                       String name,String language,JSONArray evaluation)throws Exception{
        return groundingRequest(tasks,store,executionId,digest,name,language,evaluation,"","");
    }
    static boolean groundingOperation(JSONObject request){return GROUND_OPERATION.equals(request.opt("operation"))||BULK_GROUND_OPERATION.equals(request.opt("operation"));}
    static boolean hasGroundingBase(JSONObject request){return groundingOperation(request)&&request.optString("baseModelTaskId","").length()>0;}
    private static JSONObject baseCandidate(ControlCognitiveTasks tasks,ControlCognitiveStore store,JSONObject request)throws Exception{
        JSONObject task=ControlLanguageTrial.candidate(tasks,request.getString("baseModelTaskId"),request.getString("baseModelRevision"));
        JSONObject parent=task.getJSONObject("request"),result=task.getJSONObject("result"),model=result.getJSONObject("model");
        if(!ControlLanguageTrial.supportedModelResult(result)||
            !request.getString("project").equals(parent.optString("project","General"))||
            !request.getString("baseModelDigest").equals(ControlCognitiveTasks.requestSha256(model))||
            request.getLong("baseModelBytes")!=model.toString().getBytes(StandardCharsets.UTF_8).length)
            throw new SecurityException("Prior acquired mechanism model changed or is not independently supported");
        JSONObject metadata=store.evidenceMetadata();
        for(String field:new String[]{"baseModelSourceIds","baseModelRecordIds"}){
            JSONArray ids=request.getJSONArray(field);JSONObject current=metadata.getJSONObject(field.equals("baseModelSourceIds")?"sources":"records");
            for(int i=0;i<ids.length();i++)if(!current.has(ids.getString(i)))throw new SecurityException("Prior acquired model evidence revoked");
        }
        JSONObject evidence=ControlNativeCognition.evidenceDependencies(metadata,parent,model);
        if(!ControlCognitiveTasks.requestSha256(evidence).equals(ControlCognitiveTasks.requestSha256(new JSONObject()
            .put("source_ids",request.getJSONArray("baseModelSourceIds")).put("record_ids",request.getJSONArray("baseModelRecordIds")))))
            throw new SecurityException("Prior acquired model source dependencies changed");
        return task;
    }
    static JSONObject hydrateGroundingBase(ControlCognitiveTasks tasks,ControlCognitiveStore store,JSONObject request)throws Exception{
        validateGroundingCurrent(tasks,store,request);
        return baseCandidate(tasks,store,request).getJSONObject("result").getJSONObject("model");
    }
    static JSONArray groundingBases(ControlCognitiveTasks tasks,ControlCognitiveStore store,String project)throws Exception{
        JSONArray choices=new JSONArray(),rows=tasks.snapshot().getJSONArray("tasks");
        for(int i=0;i<rows.length();i++){
            JSONObject row=rows.getJSONObject(i),request=row.optJSONObject("request"),result=row.optJSONObject("result");
            if(request==null||result==null||!project.equals(request.optString("project","General"))||!ControlLanguageTrial.supportedModelResult(result))continue;
            JSONObject model=result.optJSONObject("model");if(model==null||!model.optString("revision","").matches("[a-f0-9]{64}"))continue;
            try{
                ControlLanguageTrial.candidate(tasks,row.getString("id"),model.getString("revision"));
                validateGroundingCurrent(tasks,store,request);
                choices.put(new JSONObject().put("taskId",row.getString("id")).put("revision",model.getString("revision")).put("name",row.optString("objective","Acquired native model")));
            }catch(SecurityException|IllegalArgumentException unavailable){/* Withdrawn candidates cannot be selected. */}
        }
        return choices;
    }
    static JSONObject groundingRequest(ControlCognitiveTasks tasks,ControlCognitiveStore store,String executionId,String digest,
                                       String name,String language,JSONArray evaluation,String baseTaskId,String baseRevision)throws Exception{
        if(name==null||name.isBlank()||language==null||!language.matches("[a-z]{2,3}")||evaluation==null||evaluation.length()==0)
            throw new IllegalArgumentException("Name the reusable mechanism and provide separate independent observations");
        JSONObject task=checkedExecution(tasks,store,executionId,digest),prior=task.getJSONObject("request"),result=task.getJSONObject("result");
        JSONObject entry=prior.getJSONObject("entry");
        JSONObject next=executionRequest(tasks,store,prior.getString("indexedFromTaskId"),prior.getString("retainedIndexDigest"),entry,prior.get("input"));
        next.remove("input");
        JSONObject fit=new JSONObject().put("id","observed-original:"+digest).put("sourceRoot","execution:"+executionId+":"+digest)
            .put("partition","fit").put("input",prior.get("input")).put("output",result.get("result"));
        next.put("operation",GROUND_OPERATION).put("groundedFromExecutionTaskId",executionId).put("groundedFromExecutionDigest",digest).put("expectedSourceIdentity",result.getJSONObject("identity"))
            .put("lexicalEvidence",groundingLabel(entry,result.getJSONObject("identity").getString("snapshotDigest"),name,language)).put("observations",new JSONArray().put(fit)).put("evaluation",new JSONArray(evaluation.toString()));
        return attachGroundingBase(tasks,store,next,baseTaskId,baseRevision);
    }
    private static JSONArray groundingLabel(JSONObject entry,String snapshotDigest,String name,String language)throws Exception{
        if(name==null||name.isBlank()||language==null||!language.matches("[a-z]{2,3}"))throw new IllegalArgumentException("Name the reusable mechanism and select a language");
        String labelRoot="owner-repository-concept:"+java.util.UUID.randomUUID();
        String lexeme="repository-concept:"+ControlCognitiveTasks.requestSha256(new JSONObject().put("entry",entry).put("snapshotDigest",snapshotDigest).put("name",name).put("language",language));
        JSONObject label=new JSONObject().put("sourceWork",labelRoot).put("sourceRoots",new JSONArray().put(labelRoot)).put("text",name)
            .put("lexicalSpan",new JSONArray().put(0).put(name.codePointCount(0,name.length()))).put("lexeme",lexeme)
            .put("lemma",name.toLowerCase(Locale.ROOT)).put("language",language).put("category","utterance").put("features",new JSONObject().put("language",language));
        return new JSONArray().put(label);
    }
    private static JSONObject attachGroundingBase(ControlCognitiveTasks tasks,ControlCognitiveStore store,JSONObject next,String baseTaskId,String baseRevision)throws Exception{
        if(baseTaskId!=null&&!baseTaskId.isBlank()){
            JSONObject predecessor=ControlLanguageTrial.candidate(tasks,baseTaskId,baseRevision),parent=predecessor.getJSONObject("request"),base=predecessor.getJSONObject("result").getJSONObject("model");
            if(!next.getString("project").equals(parent.optString("project","General"))||!ControlLanguageTrial.supportedModelResult(predecessor.getJSONObject("result")))
                throw new SecurityException("Select an independently supported model in this project");
            validateGroundingCurrent(tasks,store,parent);
            JSONObject evidence=ControlNativeCognition.evidenceDependencies(store.evidenceMetadata(),parent,base);
            JSONArray sources=evidence.getJSONArray("source_ids"),records=evidence.getJSONArray("record_ids");
            next.put("baseModelTaskId",baseTaskId).put("baseModelRevision",baseRevision).put("baseModelDigest",ControlCognitiveTasks.requestSha256(base))
                .put("baseModelBytes",base.toString().getBytes(StandardCharsets.UTF_8).length).put("baseModelSourceIds",sources).put("baseModelRecordIds",records).put("record_ids",records);
            java.util.TreeSet<String> joined=new java.util.TreeSet<>();JSONArray original=next.getJSONArray("sourceDependencies");
            for(int i=0;i<original.length();i++)joined.add(original.getString(i));for(int i=0;i<sources.length();i++)joined.add(sources.getString(i));
            next.put("sourceDependencies",new JSONArray(joined));baseCandidate(tasks,store,next);
        }
        return next;
    }
    static JSONObject bulkGroundingRequest(ControlCognitiveTasks tasks,ControlCognitiveStore store,String indexId,String digest,String language,String baseTaskId,String baseRevision)throws Exception{
        if(language==null||!language.matches("[a-z]{2,3}"))throw new IllegalArgumentException("Select the source identifier language, or und");
        JSONObject request=maintenanceRequest(tasks,store,indexId,digest,true);request.remove("referenceEntries");
        request.put("operation",BULK_GROUND_OPERATION).put("language",language).put("sourceCatalogProfile",2);
        return attachGroundingBase(tasks,store,request,baseTaskId,baseRevision);
    }
    private record GoalPredecessor(JSONObject task,JSONObject request,JSONObject result){}
    private static GoalPredecessor goalPredecessor(ControlCognitiveTasks tasks,ControlCognitiveStore store,String id,String digest)throws Exception{
        JSONObject task=tasks.task(id),request=task.optJSONObject("request"),result=task.optJSONObject("result");
        if(request==null||result==null||!retained(request)||!BULK_GROUND_OPERATION.equals(request.opt("operation"))||
            !java.util.Set.of("completed","blocked").contains(task.optString("status"))||task.optBoolean("workerActive",false)||
            task.optBoolean("deletionPending",false)||!task.optString("requestedControl","").isEmpty()||
            !ControlCognitiveTasks.requestSha256(result).equals(digest)||
            ControlReviewedGoalOutcome.classify(result)!=ControlReviewedGoalOutcome.State.UNESTABLISHED)
            throw new SecurityException("exact_unresolved_repository_goal_result_required");
        JSONObject goal=request.optJSONObject("reviewedGoal"),replay=result.getJSONObject("reviewedGoalReplay");
        if(goal==null||!"asterion.control.reviewed-goal-replay-request/1".equals(goal.opt("schema"))||
            !goal.getString("sourceRoot").equals(replay.opt("sourceRoot"))||
            !goal.getString("predecessorRevision").equals(result.opt("predecessorRevision"))||
            !ControlCognitiveTasks.requestSha256(goal.getJSONObject("objective")).equals(ControlCognitiveTasks.requestSha256(replay.getJSONObject("objective"))))
            throw new SecurityException("original_reviewed_goal_identity_changed");
        validateBulkSource(tasks,store,request);
        return new GoalPredecessor(task,request,result);
    }
    private static String continuationBaseId(GoalPredecessor prior)throws Exception{
        if(ControlLanguageTrial.supportedModelResult(prior.result()))return prior.task().getString("id");
        // No independently supported successor was acquired. Reuse the
        // exact previous base, not an unqualified new model or a fresh default.
        if(!prior.result().getJSONObject("model").getString("revision").equals(prior.result().getString("predecessorRevision")))
            throw new SecurityException("unqualified_successor_cannot_be_continued");
        return prior.request().optString("baseModelTaskId","");
    }
    private static Set<String> reviewedGoalHistory(ControlCognitiveTasks tasks,ControlCognitiveStore store,JSONObject current)throws Exception{
        Set<String> tasksSeen=new HashSet<>(),snapshots=new HashSet<>();
        snapshots.add(current.getString("retainedIndexDigest"));
        while(current.has("reviewedGoalContinuationTaskId")){
            String id=current.getString("reviewedGoalContinuationTaskId");
            if(!tasksSeen.add(id))throw new SecurityException("cyclic_reviewed_goal_continuation");
            GoalPredecessor prior=goalPredecessor(tasks,store,id,current.getString("reviewedGoalContinuationResultDigest"));
            JSONObject earlier=prior.request(),goal=current.getJSONObject("reviewedGoal"),earlierGoal=earlier.getJSONObject("reviewedGoal");
            String expectedBase=continuationBaseId(prior),revision=prior.result().getJSONObject("model").getString("revision");
            if(!snapshots.add(earlier.getString("retainedIndexDigest"))||!current.getString("project").equals(earlier.opt("project"))||
                !current.optString("conversation_id","").equals(earlier.optString("conversation_id",""))||
                !goal.getString("sourceRoot").equals(earlierGoal.opt("sourceRoot"))||!revision.equals(goal.opt("predecessorRevision"))||
                !expectedBase.equals(current.optString("baseModelTaskId",""))||
                !ControlCognitiveTasks.requestSha256(goal.getJSONObject("objective")).equals(ControlCognitiveTasks.requestSha256(earlierGoal.getJSONObject("objective")))||
                !ControlCognitiveTasks.requestSha256(new JSONObject().put("queue",current.opt("reviewedGoalApprovedRepositories")))
                    .equals(ControlCognitiveTasks.requestSha256(new JSONObject().put("queue",earlier.opt("reviewedGoalApprovedRepositories"))))||
                !ControlCognitiveTasks.requestSha256(new JSONObject().put("pins",current.opt("reviewedGoalProjectPins")))
                    .equals(ControlCognitiveTasks.requestSha256(new JSONObject().put("pins",earlier.opt("reviewedGoalProjectPins"))))||
                !ControlCognitiveTasks.requestSha256(new JSONObject().put("pins",current.opt("reviewedGoalWorkPins")).put("backing",current.opt("reviewedGoalWorkBacking")))
                    .equals(ControlCognitiveTasks.requestSha256(new JSONObject().put("pins",earlier.opt("reviewedGoalWorkPins")).put("backing",earlier.opt("reviewedGoalWorkBacking")))))
                throw new SecurityException("reviewed_goal_continuation_scope_changed");
            if(!expectedBase.isEmpty()&&!revision.equals(current.opt("baseModelRevision")))
                throw new SecurityException("reviewed_goal_continuation_model_changed");
            current=earlier;
        }
        return snapshots;
    }
    static Set<String> reviewedGoalSnapshots(ControlCognitiveTasks tasks,ControlCognitiveStore store,String id,String digest)throws Exception{
        GoalPredecessor prior=goalPredecessor(tasks,store,id,digest);
        validateGroundingCurrent(tasks,store,prior.request());
        return reviewedGoalHistory(tasks,store,prior.request());
    }
    static JSONObject continueReviewedGoal(ControlCognitiveTasks tasks,ControlCognitiveStore store,String priorId,String priorDigest,
                                          String indexId,String digest)throws Exception{
        GoalPredecessor prior=goalPredecessor(tasks,store,priorId,priorDigest);
        validateGroundingCurrent(tasks,store,prior.request());
        if(reviewedGoalHistory(tasks,store,prior.request()).contains(digest))
            throw new SecurityException("exact_repository_snapshot_already_reviewed_for_goal");
        JSONObject old=prior.request();String project=old.getString("project"),conversation=old.getString("conversation_id");
        ControlRepositoryEvidence.Admission repository=ControlRepositoryEvidence.open(tasks,store,project,indexId,digest);
        if(!repository.lease().current())throw new SecurityException("reviewed_repository_revoked");
        String base=continuationBaseId(prior),revision=prior.result().getJSONObject("model").getString("revision");
        JSONObject next=bulkGroundingRequest(tasks,store,indexId,digest,"und",base,base.isEmpty()?"":revision);
        JSONObject goal=new JSONObject(old.getJSONObject("reviewedGoal").toString()).put("predecessorRevision",revision);
        next.put("conversation_id",conversation).put("reviewedGoal",goal)
            .put("reviewedGoalContinuationTaskId",priorId).put("reviewedGoalContinuationResultDigest",priorDigest);
        if(old.optJSONArray("reviewedGoalApprovedRepositories")!=null)
            next.put("reviewedGoalApprovedRepositories",new JSONArray(old.getJSONArray("reviewedGoalApprovedRepositories").toString()));
        if(old.optJSONArray("reviewedGoalProjectPins")!=null)
            next.put("reviewedGoalProjectPins",new JSONArray(old.getJSONArray("reviewedGoalProjectPins").toString()));
        if(old.optJSONArray("reviewedGoalWorkPins")!=null)
            next.put("reviewedGoalWorkPins",new JSONArray(old.getJSONArray("reviewedGoalWorkPins").toString()))
                .put("reviewedGoalWorkBacking",new JSONObject(old.getJSONObject("reviewedGoalWorkBacking").toString()));
        // Keep every original scope in the durable deletion/evidence fence,
        // even when a prior attempt did not produce a new model.
        java.util.LinkedHashSet<String> sources=new java.util.LinkedHashSet<>();
        for(JSONArray lane:new JSONArray[]{old.getJSONArray("sourceDependencies"),next.getJSONArray("sourceDependencies")})
            for(int i=0;i<lane.length();i++)sources.add(lane.getString(i));
        next.put("sourceDependencies",new JSONArray(sources));
        if(!repository.lease().current())throw new SecurityException("reviewed_repository_revoked");
        reviewedGoalHistory(tasks,store,next);return next;
    }
    private static void validateBulkSource(ControlCognitiveTasks tasks,ControlCognitiveStore store,JSONObject request)throws Exception{
        int profile=request.optInt("sourceCatalogProfile",1);if(profile!=1&&profile!=2)throw new SecurityException("Unknown original repository mechanism catalog profile");
        JSONObject index=maintenanceRequest(tasks,store,request.getString("indexedFromTaskId"),request.getString("retainedIndexDigest"),profile==2);
        for(String field:new String[]{"project","repositoryId","repositoryRevision","repositoryReferences","entries"}){
            String a=ControlCognitiveTasks.requestSha256(new JSONObject().put("value",request.get(field)));
            String b=ControlCognitiveTasks.requestSha256(new JSONObject().put("value",index.get(field)));
            if(!a.equals(b))throw new SecurityException("Original repository mechanism catalog changed");
        }
        validateCurrent(store,request);
    }
    private static JSONObject predecessorBulkGrounding(ControlCognitiveTasks tasks,ControlCognitiveStore store,JSONObject request)throws Exception{
        validateBulkSource(tasks,store,request);
        if(request.has("reviewedGoalContinuationTaskId"))reviewedGoalHistory(tasks,store,request);
        return hasGroundingBase(request)?baseCandidate(tasks,store,request).getJSONObject("request"):null;
    }
    private static JSONObject contractSourceIdentity(JSONObject report)throws Exception{
        JSONObject identity=new JSONObject().put("entry",report.getJSONObject("entry"));
        for(String key:new String[]{"snapshotDigest","closureDigest","programDigest"}){
            String digest=report.optString(key,"");
            if(!digest.matches("[a-f0-9]{64}"))throw new SecurityException("Original source closure identity must be recovered again");
            identity.put(key,digest);
        }
        return identity;
    }
    static JSONObject contractGroundingRequest(ControlCognitiveTasks tasks,ControlCognitiveStore store,String contractId,String digest,String fitRoot,
                                               String name,String language,String baseTaskId,String baseRevision)throws Exception{
        JSONObject task=checkedContractTask(tasks,store,contractId,digest),prior=task.getJSONObject("request"),report=task.getJSONObject("result");
        JSONObject entry=prior.getJSONObject("entry"),cases=contractCases(report,fitRoot),identity=contractSourceIdentity(report);
        JSONObject request=executionRequest(tasks,store,prior.getString("indexedFromTaskId"),prior.getString("retainedIndexDigest"),entry,new JSONObject());
        request.remove("input");
        request.put("operation",GROUND_OPERATION).put("groundedFromContractsTaskId",contractId).put("groundedFromContractsDigest",digest).put("contractFitSourceRoot",fitRoot)
            .put("expectedSourceIdentity",identity).put("lexicalEvidence",groundingLabel(entry,identity.getString("snapshotDigest"),name,language))
            .put("observations",cases.getJSONArray("observations")).put("evaluation",cases.getJSONArray("checks").getJSONObject(0).getJSONArray("cases"));
        return attachGroundingBase(tasks,store,request,baseTaskId,baseRevision);
    }
    private static JSONObject predecessorContractGrounding(ControlCognitiveTasks tasks,ControlCognitiveStore store,JSONObject request)throws Exception{
        JSONObject task=checkedContractTask(tasks,store,request.getString("groundedFromContractsTaskId"),request.getString("groundedFromContractsDigest")),
            prior=task.getJSONObject("request"),report=task.getJSONObject("result"),cases=contractCases(report,request.getString("contractFitSourceRoot"));
        if(!request.getString("project").equals(prior.getString("project"))||
            !request.getString("indexedFromTaskId").equals(prior.getString("indexedFromTaskId"))||
            !request.getString("retainedIndexDigest").equals(prior.getString("retainedIndexDigest"))||
            !request.getString("repositoryRevision").equals(prior.getString("repositoryRevision"))||
            !ControlCognitiveTasks.requestSha256(request.getJSONObject("entry")).equals(ControlCognitiveTasks.requestSha256(prior.getJSONObject("entry")))||
            !ControlCognitiveTasks.requestSha256(request.getJSONObject("expectedSourceIdentity")).equals(ControlCognitiveTasks.requestSha256(contractSourceIdentity(report)))||
            !ControlCognitiveTasks.requestSha256(new JSONObject().put("observations",request.getJSONArray("observations")).put("evaluation",request.getJSONArray("evaluation")))
            .equals(ControlCognitiveTasks.requestSha256(new JSONObject().put("observations",cases.getJSONArray("observations")).put("evaluation",cases.getJSONArray("checks").getJSONObject(0).getJSONArray("cases")))))
            throw new SecurityException("Original source-authored mechanism evidence changed");
        validateCurrent(store,request);
        return hasGroundingBase(request)?baseCandidate(tasks,store,request).getJSONObject("request"):null;
    }
    static void validateGroundingCurrent(ControlCognitiveTasks tasks,ControlCognitiveStore store,JSONObject request)throws Exception{
        ControlLanguageTrial.validateModelLineage(tasks,store,request);
    }
    static JSONObject predecessorGroundingStep(ControlCognitiveTasks tasks,ControlCognitiveStore store,JSONObject request)throws Exception{
        if(!groundingOperation(request))return null;
        if(BULK_GROUND_OPERATION.equals(request.opt("operation")))return predecessorBulkGrounding(tasks,store,request);
        if(request.has("groundedFromContractsTaskId"))return predecessorContractGrounding(tasks,store,request);
        JSONObject task=checkedExecution(tasks,store,request.getString("groundedFromExecutionTaskId"),request.getString("groundedFromExecutionDigest"));
        JSONObject prior=task.getJSONObject("request"),result=task.getJSONObject("result"),fit=request.getJSONArray("observations").getJSONObject(0);
        if(!request.getString("project").equals(prior.getString("project"))||
            !request.getString("indexedFromTaskId").equals(prior.getString("indexedFromTaskId"))||
            !request.getString("retainedIndexDigest").equals(prior.getString("retainedIndexDigest"))||
            !ControlCognitiveTasks.requestSha256(request.getJSONObject("entry")).equals(ControlCognitiveTasks.requestSha256(prior.getJSONObject("entry")))||
            !request.getString("repositoryRevision").equals(prior.getString("repositoryRevision"))||
            request.getJSONArray("observations").length()!=1||!"fit".equals(fit.opt("partition"))||
            !("execution:"+request.getString("groundedFromExecutionTaskId")+":"+request.getString("groundedFromExecutionDigest")).equals(fit.opt("sourceRoot"))||
            !ControlCognitiveTasks.requestSha256(request.getJSONObject("expectedSourceIdentity")).equals(ControlCognitiveTasks.requestSha256(result.getJSONObject("identity")))||
            !ControlCognitiveTasks.requestSha256(new JSONObject().put("input",fit.get("input")).put("output",fit.get("output")))
            .equals(ControlCognitiveTasks.requestSha256(new JSONObject().put("input",prior.get("input")).put("output",result.get("result")))))
            throw new SecurityException("repository_grounding_original_observation_changed");
        validateCurrent(store,request);
        return hasGroundingBase(request)?baseCandidate(tasks,store,request).getJSONObject("request"):null;
    }
    /** Select possible mechanisms from the actual original index. These are
     * only candidates; native linkage independently admits each pure closure. */
    private static JSONArray discoverReferences(JSONObject index,JSONObject target,Set<String> modules,Set<String> rustPaths)throws Exception{
        record Reference(JSONObject entry,int proximity,String key){}
        java.util.ArrayList<Reference> candidates=new java.util.ArrayList<>();
        Set<String> seen=new HashSet<>();seen.add(ControlCognitiveTasks.requestSha256(target));
        JSONArray units=index.optJSONArray("units");
        String targetPath=target.optString("path"),targetModule=target.optString("module");
        for(int i=0;units!=null&&i<units.length();i++){
            JSONObject unit=units.optJSONObject(i);if(unit==null||!"indexed".equals(unit.opt("status")))continue;
            String path=unit.optString("path"),module=unit.optString("module");boolean rust="rust".equals(unit.opt("language")),javaValue="java".equals(unit.opt("language"))&&"java".equals(target.opt("language")),kotlinValue="kotlin".equals(unit.opt("language"))&&"kotlin".equals(target.opt("language"));
            if(!javaValue&&!kotlinValue&&(rust?!rustPaths.contains(path):!modules.contains(module)))continue;
            JSONObject file=unit.optJSONObject("file");JSONArray symbols=file==null?null:file.optJSONArray("symbols");
            for(int j=0;symbols!=null&&j<symbols.length();j++){
                JSONObject symbol=symbols.optJSONObject(j);if(symbol==null||!"function".equals(symbol.opt("kind")))continue;
                if(rust&&(!symbol.isNull("parent")||!Boolean.TRUE.equals(symbol.opt("has_body"))))continue;
                JSONObject entry=new JSONObject().put("symbol",symbol.optString("name"));
                if(javaValue){JSONObject signature=symbol.optJSONObject("javaValueSignature");if(signature==null||!Boolean.TRUE.equals(symbol.opt("has_body")))continue;
                    entry.put("language","java").put("path",path).put("type",signature.getString("owner")).put("parameterTypes",new JSONArray(signature.getJSONArray("parameterTypes").toString()));
                }else if(kotlinValue){JSONObject signature=symbol.optJSONObject("kotlinValueSignature");if(signature==null||!Boolean.TRUE.equals(signature.opt("topLevel")))continue;entry.put("language","kotlin").put("path",path).put("parameterTypes",new JSONArray(signature.getJSONArray("parameterTypes").toString()));}
                else if(rust)entry.put("language","rust").put("path",path);else entry.put("module",module);
                try{validateIndexedEntry(entry,index,modules,rustPaths);}catch(IllegalArgumentException invalid){continue;}
                String key=ControlCognitiveTasks.requestSha256(entry);
                if(!seen.add(key))continue;
                int proximity=path.equals(targetPath)||!module.isEmpty()&&module.equals(targetModule)?0:
                    rust=="rust".equals(target.opt("language"))?1:2;
                candidates.add(new Reference(entry,proximity,path+":"+symbol.optString("name")));
            }
        }
        candidates.sort(java.util.Comparator.comparingInt(Reference::proximity).thenComparing(Reference::key));
        JSONArray out=new JSONArray();for(Reference candidate:candidates)out.put(candidate.entry());return out;
    }
    private static void validateIndexedEntry(JSONObject entry,JSONObject index,Set<String> modules,Set<String> rustPaths)throws Exception{
        if("kotlin".equals(entry.opt("language"))){
            if(entry.length()!=4||!canonicalPath(entry.getString("path"))||!entry.getString("path").endsWith(".kt")||!moduleName(entry.getString("symbol"))||entry.getString("symbol").contains("."))throw new IllegalArgumentException("Choose an exact original Kotlin value function");
            String key=ControlCognitiveTasks.requestSha256(entry);int matches=0;JSONArray units=index.getJSONArray("units");
            for(int i=0;i<units.length();i++){
                JSONObject unit=units.getJSONObject(i);if(!"kotlin".equals(unit.opt("language"))||!entry.getString("path").equals(unit.opt("path")))continue;
                JSONArray mapped=mappedEntriesForUnit(unit,true);for(int j=0;j<mapped.length();j++)if(key.equals(ControlCognitiveTasks.requestSha256(mapped.getJSONObject(j))))matches++;
            }
            if(matches!=1)throw new IllegalArgumentException("Exact Kotlin function signature no longer uniquely mapped");return;
        }
        if(!"java".equals(entry.opt("language"))){validateEntry(entry,modules,rustPaths);return;}
            // Java execution selects the exact retained source-owned signature,
            // not a string guessed from a file path or a runtime method handle.
            if(entry.length()!=5||!moduleName(entry.getString("symbol"))||entry.getString("symbol").contains(".")||!moduleName(entry.getString("type")))
                throw new IllegalArgumentException("Choose a named retained Java value method");
            boolean found=false;JSONArray units=index.getJSONArray("units");
            for(int i=0;i<units.length();i++){
                JSONObject unit=units.getJSONObject(i);if(!"java".equals(unit.opt("language"))||!"indexed".equals(unit.opt("status"))||!entry.getString("path").equals(unit.opt("path")))continue;
                JSONArray symbols=unit.getJSONObject("file").optJSONArray("symbols");for(int k=0;symbols!=null&&k<symbols.length();k++){
                    JSONObject symbol=symbols.getJSONObject(k),signature=symbol.optJSONObject("javaValueSignature");
                    if(signature!=null&&entry.getString("symbol").equals(symbol.opt("name"))&&entry.getString("type").equals(signature.opt("owner"))&&
                        entry.getJSONArray("parameterTypes").toString().equals(signature.getJSONArray("parameterTypes").toString()))found=true;
                }
            }
            if(!found)throw new IllegalArgumentException("The exact Java value signature is no longer available in this repository index");
    }
    private static void validateEntry(JSONObject entry,Set<String> modules,Set<String> rustPaths)throws Exception{
        String symbol=entry.getString("symbol");
        if(!moduleName(symbol)||symbol.contains("."))throw new IllegalArgumentException("Choose a named original function");
        if("rust".equals(entry.opt("language"))){
            if(entry.length()!=3||!rustPaths.contains(entry.getString("path")))throw new IllegalArgumentException("Choose a function in an exact retained Rust source unit");
        }else if(entry.length()!=2||!modules.contains(entry.getString("module")))
            throw new IllegalArgumentException("Choose a named function in an explicitly mapped original Python module");
    }
    static void validateCurrent(ControlCognitiveStore store,JSONObject request)throws Exception{
        if(!retained(request)||!Boolean.TRUE.equals(request.opt("ownerRepositoryPermission")))
            throw new SecurityException("Owner-admitted repository source selection required");
        if(request.has("repositoryObjectiveFocus")||request.has("repositoryFocusDigest")){
            JSONObject focus=request.getJSONObject("repositoryObjectiveFocus");
            if(!"asterion.control.repository-objective-focus/1".equals(focus.opt("schema"))||!request.getString("retainedIndexDigest").equals(focus.opt("snapshotDigest"))||
                !Boolean.FALSE.equals(focus.opt("publicationAuthorized"))||!ControlCognitiveTasks.requestSha256(focus).equals(request.opt("repositoryFocusDigest")))
                throw new SecurityException("focused_repository_objective_changed");
            JSONArray selected=request.getJSONArray("entries"),witnesses=focus.getJSONArray("witnesses");
            if(selected.length()!=witnesses.length()||selected.length()!=focus.getInt("affectedEntryCount"))throw new SecurityException("focused_repository_entries_changed");
            for(int i=0;i<selected.length();i++)if(!ControlCognitiveTasks.requestSha256(selected.getJSONObject(i)).equals(ControlCognitiveTasks.requestSha256(witnesses.getJSONObject(i).getJSONObject("entry"))))
                throw new SecurityException("focused_repository_entry_identity_changed");
        }
        JSONArray refs=request.getJSONArray("repositoryReferences");
        java.util.ArrayList<String> requested=new java.util.ArrayList<>();for(int i=0;i<refs.length();i++)requested.add(refs.getJSONObject(i).getString("sourceId"));
        JSONObject metadata=store.sourceMetadataFor(requested);
        if(refs.length()==0)throw new SecurityException("retained_repository_source_selection_empty");
        String project=request.getString("project");Set<String> ids=new HashSet<>(),paths=new HashSet<>(),modules=new HashSet<>();
        boolean draft=request.has("draftAssemblyTaskId");
        for(String field:DRAFT_PINS)if(request.has(field)!=draft)throw new SecurityException("assessed_draft_incomplete_pin");
        long bytes=0,largest=0,draftBytes=0,draftLargest=0;
        for(int i=0;i<refs.length();i++){
            JSONObject row=refs.getJSONObject(i);String id=row.getString("sourceId"),path=row.getString("path");
            if(!ids.add(id)||!canonicalPath(path)||!paths.add(path))throw new SecurityException("retained_repository_source_identity_changed");
            if(row.has("module")&&(!moduleName(row.getString("module"))||!modules.add(row.getString("module"))))
                throw new SecurityException("retained_repository_module_identity_changed");
            long extent=row.getLong("sourceBytes");if(extent<0)throw new SecurityException("retained_repository_extent_invalid");
            bytes=Math.addExact(bytes,extent);largest=Math.max(largest,extent);
            validate(row,metadata.optJSONObject(id),project);
            if(row.has("draftSourceSha256")!=row.has("draftSourceBytes")||row.has("draftSourceSha256")&&!draft||
                !effectiveSourceSha256(row).matches("[0-9a-f]{64}")||effectiveSourceBytes(row)<0)throw new SecurityException("assessed_draft_source_pin_invalid");
            draftBytes=Math.addExact(draftBytes,effectiveSourceBytes(row));draftLargest=Math.max(draftLargest,effectiveSourceBytes(row));
        }
        if(draft&&(draftBytes!=request.getLong("draftRepositoryBytes")||draftLargest!=request.getLong("largestDraftRepositorySourceBytes")))
            throw new SecurityException("assessed_draft_extent_changed");
        if(bytes!=request.getLong("repositoryBytes")||largest!=request.getLong("largestRepositorySourceBytes"))
            throw new SecurityException("retained_repository_extent_changed");
        if(draft||request.has("reviewedGoalProjectPins")||request.has("reviewedGoalWorkPins")||request.has("reviewedPlannedRepositoryPins")){
            store.validateReviewedGoalDependencies(request);
        }
    }
    static JSONObject hydrate(ControlCognitiveTasks tasks,ControlCognitiveStore store,JSONObject request)throws Exception{
        validateCurrent(store,request);
        if(request.has("draftAssemblyTaskId")){
            JSONObject task=checkedAssemblyResult(tasks,store,request.getString("draftAssemblyTaskId"),request.getString("draftAssemblyResultDigest"));
            JSONObject parent=task.getJSONObject("request"),draft=task.getJSONObject("result").getJSONObject("draft");
            JSONObject snapshot=hydrate(tasks,store,parent);
            if(!request.getString("draftBaseRepositoryRevision").equals(snapshot.opt("revision")))throw new SecurityException("assessed_draft_original_revision_changed");
            java.util.HashMap<String,JSONObject> files=new java.util.HashMap<>();JSONArray rows=snapshot.getJSONArray("files");
            for(int i=0;i<rows.length();i++){JSONObject row=rows.getJSONObject(i);if(files.put(row.getString("path"),row)!=null)throw new SecurityException("assessed_draft_duplicate_original");}
            JSONArray changes=draft.getJSONArray("changes");
            for(int i=0;i<changes.length();i++){
                JSONObject change=changes.getJSONObject(i),file=files.get(change.getString("path"));String replacement=change.getString("replacementSource");
                if(file==null||!change.getString("beforeSha256").equals(hash(file.getString("source")))||!change.getString("afterSha256").equals(hash(replacement)))
                    throw new SecurityException("assessed_draft_original_bytes_changed");
                file.put("source",replacement).put("sha256",change.getString("afterSha256"));
            }
            JSONArray refs=request.getJSONArray("repositoryReferences");
            if(refs.length()!=files.size())throw new SecurityException("assessed_draft_file_extent_changed");
            for(int i=0;i<refs.length();i++){
                JSONObject ref=refs.getJSONObject(i),file=files.get(ref.getString("path"));
                if(file==null||!effectiveSourceSha256(ref).equals(hash(file.getString("source")))||effectiveSourceBytes(ref)!=file.getString("source").getBytes(StandardCharsets.UTF_8).length)
                    throw new SecurityException("assessed_draft_hydrated_source_changed");
            }
            validateCurrent(store,request);return snapshot.put("revision",request.getString("repositoryRevision"));
        }
        JSONArray rows=new JSONArray(),refs=request.getJSONArray("repositoryReferences");
        String project=request.getString("project");
        for(int i=0;i<refs.length();i++){
            JSONObject ref=refs.getJSONObject(i),source=store.sourceSnapshot(ref.getString("sourceId"));validate(ref,source,project);
            String original=source.getString("text");
            if(original.getBytes(StandardCharsets.UTF_8).length!=ref.getLong("sourceBytes")||!hash(original).equals(ref.getString("sourceSha256")))
                throw new SecurityException("retained_repository_original_bytes_changed");
            JSONObject row=new JSONObject().put("path",ref.getString("path")).put("source",original).put("sha256",ref.getString("sourceSha256"));
            if(ref.has("module"))row.put("module",ref.getString("module"));
            rows.put(row);
        }
        return new JSONObject().put("repositoryId",request.getString("repositoryId")).put("revision",request.getString("repositoryRevision")).put("files",rows);
    }
}
