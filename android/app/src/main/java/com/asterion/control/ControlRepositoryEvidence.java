package com.asterion.control;

import org.json.JSONArray;
import org.json.JSONObject;
import java.util.HashMap;
import java.util.HashSet;
import java.util.Set;

/** Reviewed native index evidence, without copying original repository bytes
 * or granting repository execution, mutation or publication authority. */
final class ControlRepositoryEvidence {
    private ControlRepositoryEvidence(){}
    record Lease(ControlCognitiveTasks tasks,ControlCognitiveStore store,String taskId,String digest,String project,JSONObject request){
        boolean current(){
            try{
                if(!tasks.repositoryIndexCurrent(taskId,digest,project))return false;
                ControlRepositoryAcquisition.validateCurrent(store,request);return tasks.repositoryIndexCurrent(taskId,digest,project);
            }catch(Exception revoked){return false;}
        }
    }
    record Admission(Lease lease,JSONArray evidence){}
    static JSONObject selection(JSONObject task,String project)throws Exception{
        JSONObject request=task==null?null:task.optJSONObject("request"),result=task==null?null:task.optJSONObject("result");
        if(request==null||result==null||!ControlRepositoryAcquisition.OPERATION.equals(request.opt("operation"))||
            !ControlRepositoryAcquisition.retained(request)||!Boolean.TRUE.equals(request.opt("ownerRepositoryPermission"))||
            !project.equals(request.opt("project"))||!Set.of("blocked","completed").contains(task.optString("status"))||
            !Boolean.TRUE.equals(result.opt("complete"))||!"indexed".equals(result.opt("state"))||
            task.optBoolean("workerActive",false)||task.optBoolean("deletionPending",false)||!task.optString("requestedControl","").isEmpty()||
            !result.optString("snapshotDigest").matches("[0-9a-f]{64}"))return null;
        return new JSONObject().put("taskId",task.getString("id")).put("snapshotDigest",result.getString("snapshotDigest"))
            .put("name",request.getString("repositoryId")+" @ "+request.getString("repositoryRevision"));
    }
    private static void fact(JSONArray facts,Set<String> seen,String root,String predicate,String epistemic,Object... arguments)throws Exception{
        JSONArray list=new JSONArray().put(root);for(Object argument:arguments)list.put(argument);
        factArguments(facts,seen,root,predicate,epistemic,list);
    }
    private static void factArguments(JSONArray facts,Set<String> seen,String root,String predicate,String epistemic,JSONArray list)throws Exception{
        JSONObject atom=new JSONObject().put("predicate",predicate).put("arguments",list).put("negative",false);
        String id="repository-observation:"+ControlCognitiveTasks.requestSha256(new JSONObject().put("atom",atom).put("epistemic",epistemic));
        if(seen.add(id))facts.put(new JSONObject().put("id",id).put("atom",atom).put("epistemic",epistemic).put("sources",new JSONArray().put(root)));
    }
    static String sourceRoot(String digest,String source,String path)throws Exception{
        return "reviewed-repository:"+ControlCognitiveTasks.requestSha256(new JSONObject().put("index",digest).put("source",source).put("path",path));
    }
    static String entryEntity(String root,JSONObject selector)throws Exception{
        return root+":entry:"+ControlCognitiveTasks.requestSha256(new JSONObject().put("file",root).put("selector",selector));
    }
    private static void binary(JSONArray facts,Set<String> seen,String source,String predicate,Object left,Object right)throws Exception{
        factArguments(facts,seen,source,predicate,"observed",new JSONArray().put(left).put(right));
    }
    static Admission open(ControlCognitiveTasks tasks,ControlCognitiveStore store,String project,String id,String digest)throws Exception{
        JSONObject task=tasks.task(id),choice=selection(task,project);
        if(choice==null||!digest.equals(choice.opt("snapshotDigest")))throw new SecurityException("reviewed_repository_index_revoked");
        JSONObject request=task.getJSONObject("request"),result=task.getJSONObject("result");
        Lease lease=new Lease(tasks,store,id,digest,project,request);
        if(!lease.current())throw new SecurityException("reviewed_repository_index_revoked");
        String snapshot="repository-snapshot:"+digest,baseDigest="",baseSnapshot="";
        HashMap<String,JSONObject> baseRefs=new HashMap<>();
        boolean draft=request.has("draftAssemblyTaskId");
        if(draft){
            ControlRepositoryAcquisition.validateDraftIndexLineage(tasks,store,request);
            JSONObject assembly=tasks.task(request.getString("draftAssemblyTaskId")).getJSONObject("request");
            baseDigest=assembly.getString("retainedIndexDigest");
            if(!baseDigest.matches("[0-9a-f]{64}"))throw new SecurityException("draft_base_index_identity_changed");
            baseSnapshot="repository-snapshot:"+baseDigest;
            JSONArray original=assembly.getJSONArray("repositoryReferences");
            for(int i=0;i<original.length();i++){JSONObject ref=original.getJSONObject(i);if(baseRefs.put(ref.getString("path"),ref)!=null)throw new SecurityException("draft_base_duplicate_path");}
        }
        JSONArray references=request.getJSONArray("repositoryReferences"),manifest=result.getJSONArray("sourceManifest"),units=result.getJSONArray("units");
        if(references.length()!=manifest.length()||references.length()!=units.length())throw new SecurityException("reviewed_repository_index_extent_changed");
        HashMap<String,JSONObject> byPath=new HashMap<>(),pins=new HashMap<>();
        for(int i=0;i<references.length();i++){JSONObject ref=references.getJSONObject(i);if(byPath.put(ref.getString("path"),ref)!=null)throw new SecurityException("repository_duplicate_path");}
        for(int i=0;i<manifest.length();i++){JSONObject pin=manifest.getJSONObject(i);if(pins.put(pin.getString("path"),pin)!=null)throw new SecurityException("repository_duplicate_manifest_path");}
        JSONArray evidence=new JSONArray();HashSet<String> seenUnits=new HashSet<>();
        HashMap<String,JSONArray> pathFacts=new HashMap<>();HashMap<String,HashSet<String>> pathSeen=new HashMap<>();HashMap<String,String> roots=new HashMap<>();
        for(int i=0;i<units.length();i++){
            JSONObject unit=units.getJSONObject(i);String path=unit.getString("path");JSONObject ref=byPath.get(path),pin=pins.get(path);
            if(!seenUnits.add(path)||ref==null||pin==null||!ControlRepositoryAcquisition.effectiveSourceSha256(ref).equals(pin.opt("sourceSha256"))||
                !ControlRepositoryAcquisition.effectiveSourceSha256(ref).equals(unit.opt("sourceSha256"))||
                !pin.optString("language").equals(unit.optString("language")))throw new SecurityException("reviewed_repository_index_source_identity_changed");
            String root=sourceRoot(digest,ref.getString("sourceId"),path);
            JSONArray facts=new JSONArray();HashSet<String> seen=new HashSet<>();pathFacts.put(path,facts);pathSeen.put(path,seen);roots.put(path,root);
            fact(facts,seen,root,"repository_source","observed",request.getString("repositoryId"),request.getString("repositoryRevision"),path);
            String effective=ControlRepositoryAcquisition.effectiveSourceSha256(ref);
            fact(facts,seen,root,"source_digest","observed",path,effective);
            binary(facts,seen,root,"snapshot_file",snapshot,root);
            binary(facts,seen,root,"file_path",root,path);
            // Explicit file-qualified references avoid silently treating a
            // literal comparison path as a file entity. Equal names across
            // selected snapshots remain ambiguous; the digest alias is exact.
            binary(facts,seen,root,"alias_of","file "+path,root);
            binary(facts,seen,root,"alias_of","file-"+root.substring("reviewed-repository:".length(),"reviewed-repository:".length()+12),root);
            binary(facts,seen,root,"has_digest",root,effective);
            if(i==0){
                binary(facts,seen,root,"snapshot_digest",snapshot,digest);
                binary(facts,seen,root,"snapshot_file_count",snapshot,references.length());
                binary(facts,seen,root,"snapshot_repository",snapshot,request.getString("repositoryId"));
                binary(facts,seen,root,"snapshot_revision",snapshot,request.getString("repositoryRevision"));
                binary(facts,seen,root,"snapshot_kind",snapshot,draft?"isolated-draft":"original-retained");
                binary(facts,seen,root,"alias_of","snapshot-"+digest.substring(0,12),snapshot);
                binary(facts,seen,root,"alias_of",draft?"candidate":"original",snapshot);
                if(draft)binary(facts,seen,root,"draft_of",snapshot,baseSnapshot);
            }
            if(draft){
                JSONObject before=baseRefs.get(path);
                if(before==null||!ref.getString("sourceId").equals(before.opt("sourceId")))throw new SecurityException("draft_base_file_identity_changed");
                String beforeHash=ControlRepositoryAcquisition.effectiveSourceSha256(before),beforeRoot=sourceRoot(baseDigest,before.getString("sourceId"),path);
                fact(facts,seen,root,"isolated_draft_of","observed",request.getString("repositoryId"),request.getString("draftBaseRepositoryRevision"),request.getString("repositoryRevision"));
                if(!beforeHash.equals(effective)){
                    fact(facts,seen,root,"draft_replaces_source_digest","observed",path,beforeHash,effective);
                    binary(facts,seen,root,"draft_replaces",root,beforeRoot);
                }else{
                    fact(facts,seen,root,"draft_unchanged_source","observed",path,beforeHash);
                    binary(facts,seen,root,"draft_shares_source",root,beforeRoot);
                }
            }
            fact(facts,seen,root,"source_language","observed",pin.optString("language"));
            fact(facts,seen,root,"source_index_status","observed",unit.optString("status"));
            if(!"indexed".equals(unit.opt("status")))continue;
            JSONObject file=unit.getJSONObject("file");
            if(!ControlRepositoryAcquisition.effectiveSourceSha256(ref).equals(file.opt("source_sha256"))||!path.equals(file.opt("path")))throw new SecurityException("reviewed_repository_file_receipt_changed");
            JSONObject namespace=file.optJSONObject("javaNamespace");
            boolean unresolvedJava=namespace!=null&&!"lexical".equals(namespace.opt("state"));
            if(namespace!=null&&"lexical".equals(namespace.opt("state"))&&Boolean.FALSE.equals(namespace.opt("compilerBindingEstablished"))){
                String pkg=namespace.optString("package");if(!pkg.isBlank())fact(facts,seen,root,"declares_package","observed",pkg);
                JSONArray types=namespace.optJSONArray("types");for(int j=0;types!=null&&j<types.length();j++){
                    String qualified=types.getJSONObject(j).optString("name");if(!qualified.isBlank())fact(facts,seen,root,"declares_qualified_type","observed",qualified);
                }
            }
            JSONObject kotlinNamespace=file.optJSONObject("kotlinNamespace"),gradle=file.optJSONObject("gradleStructure");
            if(kotlinNamespace!=null&&Boolean.FALSE.equals(kotlinNamespace.opt("compilerBindingEstablished"))){
                String pkg=kotlinNamespace.optString("package");if(!pkg.isBlank())fact(facts,seen,root,"declares_package","observed",pkg);
            }
            if(gradle!=null&&Boolean.FALSE.equals(gradle.opt("buildExecutionObserved"))){
                JSONArray declarations=gradle.optJSONArray("declarations");for(int j=0;declarations!=null&&j<declarations.length();j++){
                    JSONObject d=declarations.getJSONObject(j);if(!Boolean.TRUE.equals(d.opt("sourceDeclared"))||!Boolean.FALSE.equals(d.opt("buildExecutionObserved")))continue;
                    String kind=d.optString("kind");JSONObject observed=new JSONObject(d.toString());observed.remove("path");
                    binary(facts,seen,root,"gradle_declaration",root,observed);
                    if("android-setting".equals(kind))binary(facts,seen,root,"gradle_android_setting",root,observed);
                    else if("included-project".equals(kind))binary(facts,seen,root,"gradle_includes_module",root,d.getString("module"));
                    else if("dependency".equals(kind)){JSONObject dep=d.getJSONObject("dependency");if("project".equals(dep.opt("kind")))binary(facts,seen,root,"gradle_project_dependency",root,dep.getString("module"));else binary(facts,seen,root,"gradle_dependency",root,dep);}
                    else if("plugin".equals(kind))binary(facts,seen,root,"gradle_plugin",root,d.getJSONObject("plugin"));
                }
            }
            JSONObject androidXml=file.optJSONObject("androidXml");
            if(androidXml!=null&&Boolean.FALSE.equals(androidXml.opt("manifestMergeObserved"))){
                JSONArray declarations=androidXml.optJSONArray("declarations");
                for(int j=0;declarations!=null&&j<declarations.length();j++){
                    JSONObject declaration=declarations.getJSONObject(j);binary(facts,seen,root,"android_source_declaration",root,declaration);
                }
            }
            JSONArray symbols=file.optJSONArray("symbols"),dependencies=unit.optJSONArray("dependencies"),calls=unit.optJSONArray("calls");
            for(int j=0;symbols!=null&&j<symbols.length();j++){
                JSONObject row=symbols.getJSONObject(j);String name=row.optString("name"),kind=row.optString("kind");
                boolean lexicalKotlin="lexical-unconfirmed".equals(row.opt("kotlinDeclarationEvidence"));
                if(!name.isBlank()&&!kind.isBlank())fact(facts,seen,root,unresolvedJava||lexicalKotlin?"raw_candidate_declaration":"declares",unresolvedJava||lexicalKotlin?"hypothesis":"observed",name,kind);
                String owner=row.optString("javaOwner");if(!name.isBlank()&&!owner.isBlank())fact(facts,seen,root,"declares_owned_method","observed",owner,name);
                if(kotlinNamespace!=null&&!lexicalKotlin&&row.opt("id") instanceof String declaration&&!declaration.isBlank()){
                    String entity=root+":declaration:"+declaration;binary(facts,seen,root,"file_declaration",root,entity);binary(facts,seen,root,"declaration_name",entity,name);
                    if(row.opt("parent") instanceof String parent&&!parent.isBlank())binary(facts,seen,root,"declaration_owner",entity,root+":declaration:"+parent);
                    JSONObject header=row.optJSONObject("kotlinDeclaredTypeHeader");
                    if(header!=null&&Boolean.FALSE.equals(header.opt("compilerBindingEstablished"))){
                        binary(facts,seen,root,"kotlin_declared_type_header",entity,header);
                        for(String key:new String[]{"parameters","primaryConstructorParameters"}){JSONArray declared=header.optJSONArray(key);for(int k=0;declared!=null&&k<declared.length();k++){
                            JSONObject parameter=declared.getJSONObject(k);binary(facts,seen,root,"kotlin_declared_parameter_type",entity,parameter);
                        }}
                        for(String field:new String[]{"returnType","receiverType","type","aliasedType"}){JSONObject type=header.optJSONObject(field);if(type!=null)binary(facts,seen,root,"kotlin_declared_type",entity,new JSONObject().put("role",field).put("type",type));}
                    }
                    for(String field:new String[]{"kotlinAnnotations","kotlinSupertypes"}){
                        JSONArray labels=row.optJSONArray(field);for(int k=0;labels!=null&&k<labels.length();k++){
                            JSONObject item=labels.getJSONObject(k);if(!Boolean.FALSE.equals(item.opt("runtimeBindingEstablished")))continue;
                            String qualified=item.optString("qualifiedName","");String predicate=field.equals("kotlinAnnotations")?"kotlin_declared_annotation":"kotlin_declared_supertype";
                            binary(facts,seen,root,qualified.isBlank()?predicate+"_unresolved":predicate,entity,qualified.isBlank()?item.getString("writtenName"):qualified);
                        }
                    }
                }
            }
            JSONArray mapped=ControlRepositoryAcquisition.mappedEntriesForUnit(unit,true);
            for(int j=0;j<mapped.length();j++){
                JSONObject selector=mapped.getJSONObject(j);
                String entry=entryEntity(root,selector),identity=entry.substring(entry.lastIndexOf(':')+1);
                binary(facts,seen,root,"snapshot_entry",snapshot,entry);
                binary(facts,seen,root,"file_entry",root,entry);
                binary(facts,seen,root,"entry_symbol",entry,selector.getString("symbol"));
                binary(facts,seen,root,"entry_language",entry,unit.getString("language"));
                // Object is exact host-built selector data, not a request,
                // unification variable, independently qualified executable
                // or authorization. The specialist revalidates it on use.
                binary(facts,seen,root,"entry_selector",entry,selector);
                binary(facts,seen,root,"entry_mapping_status",entry,"mapped-index-entry");
                binary(facts,seen,root,"alias_of","entry-"+identity.substring(0,12),entry);
                binary(facts,seen,root,"alias_of",entry,entry);
                binary(facts,seen,root,"alias_of","entry "+path+" "+selector.getString("symbol"),entry);
            }
            for(int j=0;dependencies!=null&&j<dependencies.length();j++){
                String name=dependencies.getJSONObject(j).optString("target");if(!name.isBlank())fact(facts,seen,root,"imports","observed",name);
            }
            for(int j=0;calls!=null&&j<calls.length();j++){
                JSONObject row=calls.getJSONObject(j);String target=row.optString("target");
                if(!target.isBlank()&&row.optLong("line",-1)>0)fact(facts,seen,root,unresolvedJava?"raw_candidate_call_site":"contains_call_site",unresolvedJava?"hypothesis":"observed",target,row.getLong("line"));
                if(kotlinNamespace!=null&&!target.isBlank()&&row.opt("caller") instanceof String caller&&!caller.isBlank())
                    binary(facts,seen,root,"kotlin_declared_invocation",root+":declaration:"+caller,new JSONObject().put("target",target).put("qualifier",row.opt("qualifier")).put("line",row.optLong("line")).put("runtimeBindingEstablished",false));
            }
        }
        JSONArray links=result.optJSONArray("links");
        for(int i=0;links!=null&&i<links.length();i++){
            JSONObject link=links.getJSONObject(i);String path=link.optString("path"),target=link.optString("target"),root=roots.get(path);
            if(root==null||target.isBlank()||!Boolean.FALSE.equals(link.opt("runtimeBindingEstablished")))continue;
            if("import".equals(link.opt("kind"))){
                JSONArray candidates=link.optJSONArray("candidateSourcePaths");for(int j=0;candidates!=null&&j<candidates.length();j++){
                    String candidate=candidates.optString(j),other=roots.get(candidate);if(other!=null)fact(pathFacts.get(path),pathSeen.get(path),root,"candidate_import_source","hypothesis",target,other);
                }continue;
            }
            if("gradle-project-link".equals(link.opt("kind"))&&Boolean.FALSE.equals(link.opt("buildExecutionObserved"))&&Boolean.FALSE.equals(link.opt("dependencyResolutionObserved"))){
                String settings=roots.get(link.optString("settingsSourcePath"));
                if(settings!=null)fact(pathFacts.get(path),pathSeen.get(path),root,"gradle_project_settings_source","observed",target,settings);
                JSONArray candidates=link.optJSONArray("candidateSourcePaths");for(int j=0;candidates!=null&&j<candidates.length();j++){
                    String other=roots.get(candidates.optString(j));if(other!=null)fact(pathFacts.get(path),pathSeen.get(path),root,"candidate_gradle_project_build","hypothesis",target,other);
                }continue;
            }
            if("gradle-source-owner".equals(link.opt("kind"))&&Boolean.FALSE.equals(link.opt("buildExecutionObserved"))&&Boolean.FALSE.equals(link.opt("dependencyResolutionObserved"))){
                JSONArray owners=link.optJSONArray("ownerCandidates");for(int j=0;owners!=null&&j<owners.length();j++){
                    JSONObject owner=owners.getJSONObject(j);String module=owner.getString("module"),settings=roots.get(owner.optString("settingsSourcePath"));
                    if(settings!=null)fact(pathFacts.get(path),pathSeen.get(path),root,"candidate_gradle_source_module","hypothesis",module,settings,owner.getString("directory"));
                    if(owner.opt("conventionalSourceSet") instanceof String set&&!set.isBlank()&&Boolean.FALSE.equals(owner.opt("sourceSetResolvedByBuild")))fact(pathFacts.get(path),pathSeen.get(path),root,"candidate_gradle_source_set","hypothesis",module,set);
                    JSONArray builds=owner.optJSONArray("candidateBuildPaths");for(int k=0;builds!=null&&k<builds.length();k++){String build=roots.get(builds.optString(k));if(build!=null)fact(pathFacts.get(path),pathSeen.get(path),root,"candidate_gradle_source_build","hypothesis",module,build);}
                }continue;
            }
            if(java.util.Set.of("android-component-class","android-resource-reference").contains(link.optString("kind"))){
                binary(pathFacts.get(path),pathSeen.get(path),root,"android_source_reference",root,new JSONObject().put("kind",link.getString("kind")).put("target",target));
                JSONArray candidates=link.optJSONArray("candidateSymbols");for(int j=0;candidates!=null&&j<candidates.length();j++){
                    JSONObject candidate=candidates.getJSONObject(j);String other=roots.get(candidate.optString("path"));
                    if(other!=null&&candidate.opt("symbol") instanceof String symbol&&!symbol.isBlank())fact(pathFacts.get(path),pathSeen.get(path),root,"candidate_android_source_reference","hypothesis",target,other,symbol);
                }continue;
            }
            if("kotlin-type-reference".equals(link.opt("kind"))){
                String owner=root+":declaration:"+link.optString("owner");binary(pathFacts.get(path),pathSeen.get(path),root,"kotlin_declared_type_reference",owner,new JSONObject().put("name",target).put("qualifiedName",link.opt("qualifiedName")).put("role",link.opt("role")).put("nullable",link.opt("nullable")));
                JSONArray candidates=link.optJSONArray("candidateSymbols");for(int j=0;candidates!=null&&j<candidates.length();j++){
                    JSONObject candidate=candidates.getJSONObject(j);String other=roots.get(candidate.optString("path"));if(other!=null&&candidate.opt("symbol") instanceof String symbol&&!symbol.isBlank())
                        fact(pathFacts.get(path),pathSeen.get(path),root,"candidate_kotlin_type_source","hypothesis",target,other,symbol);
                }continue;
            }
            if(!"call-site".equals(link.opt("kind")))continue;
            JSONArray candidates=link.optJSONArray("candidateSymbols");
            for(int j=0;candidates!=null&&j<candidates.length();j++){
                JSONObject candidate=candidates.getJSONObject(j);String other=roots.get(candidate.optString("path"));
                if(other!=null&&candidate.opt("symbol") instanceof String symbol&&!symbol.isBlank())
                    fact(pathFacts.get(path),pathSeen.get(path),root,"candidate_source_reference","hypothesis",target,other,symbol);
            }
            JSONObject scope=link.optJSONObject("javaLexicalScope");
            if(scope!=null&&Boolean.FALSE.equals(scope.opt("runtimeBindingEstablished"))){
                JSONArray scoped=scope.optJSONArray("candidateSymbols");for(int j=0;scoped!=null&&j<scoped.length();j++){
                    JSONObject candidate=scoped.getJSONObject(j);String other=roots.get(candidate.optString("path")),owner=candidate.optString("declaringType"),symbol=candidate.optString("symbol");
                    if(other!=null&&!owner.isBlank()&&!symbol.isBlank())fact(pathFacts.get(path),pathSeen.get(path),root,"lexical_source_candidate","hypothesis",target,owner,other,symbol);
                }
            }
        }
        // A selected exact repository index is a source-backed planner input.
        // Admission establishes that the specialist can prepare the pure Work
        // request; it is not owner's approval to run it or publish any code.
        if(units.length()>0){
            String path=units.getJSONObject(0).getString("path"),root=roots.get(path);
            JSONArray facts=pathFacts.get(path);Set<String> seen=pathSeen.get(path);
            factArguments(facts,seen,root,"reviewed_repository_indexed","observed",new JSONArray().put(digest));
            // The typed capability precondition is acquired on demand from
            // the actual registered specialist, not tied to one fixed task.
        }
        for(int i=0;i<units.length();i++){
            String path=units.getJSONObject(i).getString("path"),root=roots.get(path);JSONObject ref=byPath.get(path);
            String text="Native source index "+digest+" for "+path+"; exact "+(request.has("draftAssemblyTaskId")?"isolated assessed draft":"original")+" source SHA-256 "+ControlRepositoryAcquisition.effectiveSourceSha256(ref)+". Syntax observations only, no runtime binding qualification.";
            String sha=sha(text);
            evidence.put(new JSONObject().put("sourceRoot",root).put( "sourceRevision",request.has("draftAssemblyTaskId")?request.getString("repositoryRevision"):ref.getString("sourceRevision"))
                .put("sourceSha256",sha).put("kind","typed-observation").put("text",text).put("facts",pathFacts.get(path)));
        }
        if(!lease.current())throw new SecurityException("reviewed_repository_index_revoked");
        return new Admission(lease,evidence);
    }
    /** Establish applicability of a typed local operation using the owning
     * source engine. No Work task is submitted and no code is executed. */
    static JSONObject capabilityObservation(Admission admission,JSONObject plan,String encoded)throws Exception{
        Lease lease=admission.lease();ControlReviewedLocalWork.Capability capability=ControlReviewedLocalWork.capability(plan);
        if(capability==null||!lease.current()||!ControlCognitiveTasks.requestSha256(new JSONObject(encoded)).equals(
            ControlCognitiveTasks.requestSha256(plan.getJSONObject("inputs"))))return null;
        JSONObject admitted=ControlReviewedLocalWork.request(plan,lease.tasks(),lease.store(),lease.taskId(),lease.digest());
        if(!lease.digest().equals(admitted.opt("retainedIndexDigest"))||!lease.taskId().equals(admitted.opt("indexedFromTaskId"))||
            !capability.operation().equals(admitted.opt("operation"))||!lease.current())return null;
        JSONArray source=admission.evidence();
        for(int i=0;i<source.length();i++){
            JSONObject row=source.getJSONObject(i);JSONArray facts=row.getJSONArray("facts");
            for(int j=0;j<facts.length();j++){
                JSONObject atom=facts.getJSONObject(j).getJSONObject("atom");
                if(!"reviewed_repository_indexed".equals(atom.opt("predicate"))||!Boolean.FALSE.equals(atom.opt("negative"))||
                    !lease.digest().equals(atom.getJSONArray("arguments").opt(0)))continue;
                JSONArray observed=new JSONArray();String root=row.getString("sourceRoot");
                factArguments(observed,new HashSet<>(),root,"local_work_capability_admitted","observed",
                    new JSONArray().put(lease.digest()).put(capability.id()).put(encoded));
                return new JSONObject().put("sourceRoot",root).put("fact",observed.getJSONObject(0));
            }
        }
        return null;
    }
    // Avoid coupling host-only repository evidence to Android view classes.
    private static String sha(String text)throws Exception{
            byte[] digest=java.security.MessageDigest.getInstance("SHA-256").digest(text.getBytes(java.nio.charset.StandardCharsets.UTF_8));
            StringBuilder out=new StringBuilder(64);for(byte b:digest)out.append(String.format(java.util.Locale.ROOT,"%02x",b&255));return out.toString();
    }
}
