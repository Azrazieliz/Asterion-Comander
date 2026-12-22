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
    record Selection(String sourceId,String sourceRevision,String sourceSha256,String path,String module){}
    private ControlRepositoryAcquisition(){}
    static boolean retained(JSONObject request){return (OPERATION.equals(request.opt("operation"))||REPAIR_OPERATION.equals(request.opt("operation"))||EXECUTE_OPERATION.equals(request.opt("operation")))&&Boolean.TRUE.equals(request.opt("retainedRepository"));}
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
        validateEntry(entry,modules,rustPaths);
        for(int i=0;i<references.length();i++)validateEntry(references.getJSONObject(i),modules,rustPaths);
        boolean target=false;
        for(int i=0;i<checks.length();i++){
            JSONObject row=checks.getJSONObject(i),selected=row.getJSONObject("entry");validateEntry(selected,modules,rustPaths);
            if(ControlCognitiveTasks.requestSha256(selected).equals(ControlCognitiveTasks.requestSha256(entry)))target=true;
            if(row.getJSONArray("cases").length()==0)throw new IllegalArgumentException("Every selected assessment entry needs independent cases");
        }
        if(!target)throw new IllegalArgumentException("Include independent assessment cases for the target function");
        JSONObject repair=new JSONObject();
        for(String field:new String[]{"retainedRepository","ownerRepositoryPermission","project","repositoryId","repositoryRevision","repositoryReferences","repositoryBytes","largestRepositorySourceBytes","sourceDependencies"})
            repair.put(field,request.get(field));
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
    static JSONObject executionRequest(ControlCognitiveTasks tasks,ControlCognitiveStore store,String indexTaskId,String indexDigest,JSONObject entry,Object input)throws Exception{
        JSONObject parent=requireIndex(tasks,store,indexTaskId,indexDigest),request=parent.getJSONObject("request");
        if(entry==null)throw new IllegalArgumentException("Select an original function");
        Set<String> modules=new HashSet<>(),rustPaths=new HashSet<>();JSONArray originalRefs=request.getJSONArray("repositoryReferences");
        for(int i=0;i<originalRefs.length();i++){
            JSONObject ref=originalRefs.getJSONObject(i);String module=ref.optString("module",""),path=ref.getString("path");
            if(!module.isEmpty())modules.add(module);if(path.endsWith(".rs"))rustPaths.add(path);
        }
        validateEntry(entry,modules,rustPaths);
        JSONObject execution=new JSONObject();
        for(String field:new String[]{"retainedRepository","ownerRepositoryPermission","project","repositoryId","repositoryRevision","repositoryReferences","repositoryBytes","largestRepositorySourceBytes","sourceDependencies"})
            execution.put(field,request.get(field));
        return new JSONObject(execution.toString()).put("operation",EXECUTE_OPERATION).put("indexedFromTaskId",indexTaskId).put("retainedIndexDigest",indexDigest)
            .put("entry",new JSONObject(entry.toString())).put("input",input==null?JSONObject.NULL:input);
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
            String path=unit.optString("path"),module=unit.optString("module");boolean rust="rust".equals(unit.opt("language"));
            if(rust?!rustPaths.contains(path):!modules.contains(module))continue;
            JSONObject file=unit.optJSONObject("file");JSONArray symbols=file==null?null:file.optJSONArray("symbols");
            for(int j=0;symbols!=null&&j<symbols.length();j++){
                JSONObject symbol=symbols.optJSONObject(j);if(symbol==null||!"function".equals(symbol.opt("kind")))continue;
                if(rust&&(!symbol.isNull("parent")||!Boolean.TRUE.equals(symbol.opt("has_body"))))continue;
                JSONObject entry=new JSONObject().put("symbol",symbol.optString("name"));
                if(rust)entry.put("language","rust").put("path",path);else entry.put("module",module);
                try{validateEntry(entry,modules,rustPaths);}catch(IllegalArgumentException invalid){continue;}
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
        JSONObject metadata=store.metadataSnapshot().getJSONObject("sources");
        JSONArray refs=request.getJSONArray("repositoryReferences");
        if(refs.length()==0)throw new SecurityException("retained_repository_source_selection_empty");
        String project=request.getString("project");Set<String> ids=new HashSet<>(),paths=new HashSet<>(),modules=new HashSet<>();
        long bytes=0,largest=0;
        for(int i=0;i<refs.length();i++){
            JSONObject row=refs.getJSONObject(i);String id=row.getString("sourceId"),path=row.getString("path");
            if(!ids.add(id)||!canonicalPath(path)||!paths.add(path))throw new SecurityException("retained_repository_source_identity_changed");
            if(row.has("module")&&(!moduleName(row.getString("module"))||!modules.add(row.getString("module"))))
                throw new SecurityException("retained_repository_module_identity_changed");
            long extent=row.getLong("sourceBytes");if(extent<0)throw new SecurityException("retained_repository_extent_invalid");
            bytes=Math.addExact(bytes,extent);largest=Math.max(largest,extent);
            validate(row,metadata.optJSONObject(id),project);
        }
        if(bytes!=request.getLong("repositoryBytes")||largest!=request.getLong("largestRepositorySourceBytes"))
            throw new SecurityException("retained_repository_extent_changed");
    }
    static JSONObject hydrate(ControlCognitiveStore store,JSONObject request)throws Exception{
        validateCurrent(store,request);JSONArray rows=new JSONArray(),refs=request.getJSONArray("repositoryReferences");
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
