package com.asterion.control;

import org.json.JSONArray;
import org.json.JSONObject;
import java.nio.charset.StandardCharsets;
import java.util.HashSet;
import java.util.Set;

/** Exact source-only invention scope. User selects original repository
 * documents, not callable names, generated programs or a persistence port.
 * The independently sourced assessment document remains distinct from the
 * objective and the acquired source mechanisms. Nothing is installed. */
final class ControlSourceSystemInvention {
    static final String OP="cognition.integration.source_system_invention.work",
        NATIVE="cognition.engineering.project.invent_source_system",
        AUTH="asterion.control.owner-reviewed-source-system-invention/1";
    static JSONArray choices(ControlCognitiveStore store,String project)throws Exception{
        return ControlDocumentObjectiveWork.choices(store,project);
    }
    private static JSONObject budget()throws Exception{
        return new JSONObject().put("memoryBytes",192L<<20).put("steps",4000000).put("primitiveWork",150000000)
            .put("maxAssignments",18000).put("maxObservationClasses",3000).put("maxCompositionDepth",3);
    }
    static JSONObject review(ControlCognitiveStore store,String project,String objective,JSONArray selected,JSONObject independent)throws Exception{
        return reviewCompositeSelections(store,project,objective,selected,independent);
    }
    /** Existing retained-document picker supports prior source-system results without a new mode.
     * All original repository and acceptance documents must also be explicitly selected. */
    private static JSONObject reviewCompositeSelections(ControlCognitiveStore store,String project,String objective,JSONArray selected,JSONObject independent)throws Exception{
        if(selected==null||selected.length()==0||selected.length()>8)throw new SecurityException("Choose one to eight retained original source documents.");
        java.util.LinkedHashMap<String,JSONObject> docs=new java.util.LinkedHashMap<>();java.util.Map<String,JSONObject> artifacts=new java.util.LinkedHashMap<>();
        Set<String> hashes=new HashSet<>();
        for(int i=0;i<selected.length();i++){JSONObject doc=ControlDocumentObjectiveWork.scope(store,selected.getJSONObject(i),project);
            if(docs.put(doc.getString("sourceRoot"),doc)!=null||!hashes.add(doc.getString("sourceSha256")))throw new SecurityException("Distinct selected evidence required.");
            String text=load(store,doc);try{JSONObject value=new JSONObject(text);if("asterion.control.invented-source-system/1".equals(value.opt("schema")))artifacts.put(doc.getString("sourceRoot"),value);}catch(org.json.JSONException notJson){} }
        if(artifacts.isEmpty())return reviewInternal(store,project,objective,selected,independent,false);
        if(artifacts.size()>2)throw new SecurityException("Choose at most two prior composite systems.");
        JSONArray compositeScopes=new JSONArray();Set<String> priorAcceptanceRoots=new HashSet<>();
        for(var entry:artifacts.entrySet()){
            JSONObject artifact=entry.getValue();if(!"native-independent-source-system-package-proposed".equals(artifact.opt("state"))||!Boolean.FALSE.equals(artifact.opt("productionActivationAuthorized"))||!Boolean.FALSE.equals(artifact.opt("publicationAuthorized"))||!Boolean.FALSE.equals(artifact.opt("externalEffectsAuthorized")))throw new SecurityException("Prior independently assessed source system required.");
            JSONArray nested=artifact.optJSONArray("reviewedCompositeAbstractions"),algorithms=artifact.optJSONArray("reviewedInventedAlgorithms");if(nested!=null&&nested.length()>0||algorithms!=null&&algorithms.length()>0)throw new SecurityException("Prior source system requires flattened exact original repository evidence.");
            ControlPriorSourceCompositeClosure.Scope closure=ControlPriorSourceCompositeClosure.inspect(artifact);
            JSONArray originals=new JSONArray();Set<String> used=closure.repositoryRoots();
            for(String root:used){JSONObject doc=docs.get(root);if(doc==null||artifacts.containsKey(root))throw new SecurityException("Select every prior original repository together with the prior composite artifact.");originals.put(doc);}
            JSONArray held=artifact.getJSONArray("independentFrozenObjectiveEvaluation");if(held.length()<2)throw new SecurityException("Prior independent original assessment is missing.");String sha=held.getJSONObject(0).getString("sourceSha256");JSONObject acceptance=null;
            for(JSONObject doc:docs.values())if(sha.equals(doc.getString("sourceSha256")))acceptance=doc;
            if(acceptance==null||used.contains(acceptance.getString("sourceRoot"))||artifacts.containsKey(acceptance.getString("sourceRoot")))throw new SecurityException("Select the prior independently authored assessment document together with its source system.");
            for(int j=0;j<held.length();j++)if(!sha.equals(held.getJSONObject(j).opt("sourceSha256")))throw new SecurityException("Prior assessment document changed.");
            priorAcceptanceRoots.add(acceptance.getString("sourceRoot"));JSONArray available=artifact.getJSONArray("derivedCompositeSourceAbstractions");if(available.length()==0)throw new SecurityException("Prior system has no recovered reusable multi-stage abstraction.");JSONObject abstraction=available.getJSONObject(0);String pin=abstraction.getString("programDigest");if(!NexusLibraryProtocol.sha(pin))throw new SecurityException("Prior abstraction identity missing.");
            JSONObject compositeScope=new JSONObject().put("artifactDocument",docs.get(entry.getKey())).put("originalRepositoryDocuments",originals).put("independentEvaluationDocument",acceptance).put("abstractionProgramDigest",pin);
            if(closure.requiredNativePins().length()>0)compositeScope.put("requiredNativeProjectCompetencePins",closure.requiredNativePins());
            compositeScopes.put(compositeScope);
        }
        JSONArray repositories=new JSONArray();for(var entry:docs.entrySet())if(!artifacts.containsKey(entry.getKey())&&!priorAcceptanceRoots.contains(entry.getKey()))repositories.put(entry.getValue());
        if(independent!=null&&docs.containsKey(independent.getString("sourceRoot")))throw new SecurityException("Current assessment must be distinct from all prior construction documents.");
        JSONObject r=reviewInternal(store,project,objective,repositories,independent,true);r.remove("reviewDigest");return r.put("selectedCompositeSourceDocuments",selected).put("reviewedCompositeAbstractionDocuments",compositeScopes).put("reviewDigest",ControlCognitiveTasks.requestSha256(r));
    }
    private static JSONObject reviewInternal(ControlCognitiveStore store,String project,String objective,JSONArray selected,JSONObject independent,boolean allowNoRepositories)throws Exception{
        if(project==null||project.isBlank()||objective==null||objective.isBlank()||objective.length()>32768||selected==null||(!allowNoRepositories&&selected.length()==0)||selected.length()>8)
            throw new SecurityException("Original objective and one to eight independently reviewed source repositories required.");
        Set<String> roots=new HashSet<>(),hashes=new HashSet<>();JSONArray docs=new JSONArray();
        for(int i=0;i<selected.length();i++){JSONObject doc=ControlDocumentObjectiveWork.scope(store,selected.getJSONObject(i),project);
            if(!roots.add(doc.getString("sourceRoot"))||!hashes.add(doc.getString("sourceSha256")))throw new SecurityException("Distinct original repository documents required.");docs.put(doc);}
        JSONObject accepted=null;
        if(independent!=null){accepted=ControlDocumentObjectiveWork.scope(store,independent,project);
            if(!roots.add(accepted.getString("sourceRoot"))||!hashes.add(accepted.getString("sourceSha256"))||
                NexusLibraryProtocol.hash(objective.getBytes(StandardCharsets.UTF_8)).equals(accepted.getString("sourceSha256")))
                throw new SecurityException("Independent acceptance original must differ from construction sources.");}
        JSONObject r=new JSONObject().put("schema",AUTH).put("project",project).put("objective",objective)
            .put("reviewedSourceRepositoryDocuments",docs).put("independentEvaluationDocument",accepted==null?JSONObject.NULL:accepted)
            .put("localBudget",budget()).put("productionActivationAuthorized",false).put("publicationAuthorized",false).put("externalEffectsAuthorized",false);
        return r.put("reviewDigest",ControlCognitiveTasks.requestSha256(r));
    }
    static JSONObject reviewWithEffects(ControlCognitiveStore store,String project,String objective,JSONArray selected,JSONObject independent,JSONObject service,JSONObject workflow)throws Exception{
        return reviewWithEffectsInternal(store,project,objective,selected,independent,service,workflow,false);
    }
    private static JSONObject reviewWithEffectsInternal(ControlCognitiveStore store,String project,String objective,JSONArray selected,JSONObject independent,JSONObject service,JSONObject workflow,boolean allowNoRepositories)throws Exception{
        JSONObject r=reviewInternal(store,project,objective,selected,independent,allowNoRepositories);if(service==null&&workflow==null)return r;
        if(service==null||workflow==null)throw new SecurityException("Exact original service contract and independent source effect workflow must both be reviewed.");
        JSONObject contract=ControlDocumentObjectiveWork.scope(store,service,project),scenarios=ControlDocumentObjectiveWork.scope(store,workflow,project);
        Set<String> roots=new HashSet<>(),hashes=new HashSet<>();JSONArray docs=r.getJSONArray("reviewedSourceRepositoryDocuments");for(int i=0;i<docs.length();i++){roots.add(docs.getJSONObject(i).getString("sourceRoot"));hashes.add(docs.getJSONObject(i).getString("sourceSha256"));}
        JSONObject acceptance=r.optJSONObject("independentEvaluationDocument");if(acceptance!=null){roots.add(acceptance.getString("sourceRoot"));hashes.add(acceptance.getString("sourceSha256"));}
        for(JSONObject doc:new JSONObject[]{contract,scenarios})if(!roots.add(doc.getString("sourceRoot"))||!hashes.add(doc.getString("sourceSha256")))throw new SecurityException("Service contract and independent effect workflow must be separately reviewed originals.");
        r.remove("reviewDigest");return r.put("reviewedServiceContractDocument",contract).put("independentEffectWorkflowDocument",scenarios).put("reviewDigest",ControlCognitiveTasks.requestSha256(r));
    }
    /** All sources are retained owner-reviewed documents; callers cannot
     * inject programs, state selectors, operation dispatch wiring or grants. */
    static JSONObject reviewWithAlgorithms(ControlCognitiveStore store,String project,String objective,JSONArray selected,JSONObject independent,JSONObject service,JSONObject effects,JSONArray algorithms,JSONObject stateWorkflow)throws Exception{
        if(algorithms==null)algorithms=new JSONArray();if(selected==null||selected.length()+algorithms.length()<1||selected.length()+algorithms.length()>8||algorithms.length()>4)
            throw new SecurityException("One to eight original source or independently invented algorithm components required.");
        JSONObject r=reviewWithEffectsInternal(store,project,objective,selected,independent,service,effects,algorithms.length()>0);
        Set<String> roots=new HashSet<>(),hashes=new HashSet<>();JSONArray docs=r.getJSONArray("reviewedSourceRepositoryDocuments");
        for(int i=0;i<docs.length();i++){JSONObject doc=docs.getJSONObject(i);roots.add(doc.getString("sourceRoot"));hashes.add(doc.getString("sourceSha256"));}
        for(String key:new String[]{"independentEvaluationDocument","reviewedServiceContractDocument","independentEffectWorkflowDocument"}){
            JSONObject doc=r.optJSONObject(key);if(doc!=null){roots.add(doc.getString("sourceRoot"));hashes.add(doc.getString("sourceSha256"));}}
        JSONArray admitted=new JSONArray();
        for(int i=0;i<algorithms.length();i++){JSONObject selection=algorithms.getJSONObject(i),row=new JSONObject();
            for(String key:new String[]{"artifactDocument","originalObjectiveDocument","independentEvaluationDocument"}){
                JSONObject doc=ControlDocumentObjectiveWork.scope(store,selection.getJSONObject(key),project);
                if(!roots.add(doc.getString("sourceRoot"))||!hashes.add(doc.getString("sourceSha256")))throw new SecurityException("Distinct reviewed invented algorithm documents required.");
                row.put(key,doc);}
            JSONObject artifact=new JSONObject(load(store,row.getJSONObject("artifactDocument")));
            if(!("asterion.control.independent-sequence-algorithm/1".equals(artifact.opt("schema"))||"asterion.control.independent-relational-algorithm/1".equals(artifact.opt("schema")))||!Boolean.FALSE.equals(artifact.opt("productionActivationAuthorized"))||!Boolean.FALSE.equals(artifact.opt("externalEffectsAuthorized")))
                throw new SecurityException("Isolated independently assessed algorithm artifact required.");
            if(!load(store,row.getJSONObject("originalObjectiveDocument")).equals(artifact.opt("originalObjective")))throw new SecurityException("Retained original algorithm objective changed.");
            admitted.put(row);
        }
        JSONObject workflow=stateWorkflow==null?null:ControlDocumentObjectiveWork.scope(store,stateWorkflow,project);
        if(workflow!=null&&(!roots.add(workflow.getString("sourceRoot"))||!hashes.add(workflow.getString("sourceSha256"))))throw new SecurityException("Independent original state workflow must be a separate reviewed document.");
        r.remove("reviewDigest");return r.put("reviewedInventedAlgorithmDocuments",admitted).put("independentStateWorkflowDocument",workflow==null?JSONObject.NULL:workflow).put("reviewDigest",ControlCognitiveTasks.requestSha256(r));
    }
    static JSONObject admit(ControlCognitiveStore store,JSONObject granted)throws Exception{
        JSONObject fresh=granted.has("selectedCompositeSourceDocuments")?reviewCompositeSelections(store,granted.getString("project"),granted.getString("objective"),granted.getJSONArray("selectedCompositeSourceDocuments"),granted.optJSONObject("independentEvaluationDocument")):granted.has("reviewedInventedAlgorithmDocuments")
            ?reviewWithAlgorithms(store,granted.getString("project"),granted.getString("objective"),granted.getJSONArray("reviewedSourceRepositoryDocuments"),granted.optJSONObject("independentEvaluationDocument"),granted.optJSONObject("reviewedServiceContractDocument"),granted.optJSONObject("independentEffectWorkflowDocument"),granted.getJSONArray("reviewedInventedAlgorithmDocuments"),granted.optJSONObject("independentStateWorkflowDocument"))
            :reviewWithEffects(store,granted.getString("project"),granted.getString("objective"),granted.getJSONArray("reviewedSourceRepositoryDocuments"),granted.optJSONObject("independentEvaluationDocument"),granted.optJSONObject("reviewedServiceContractDocument"),granted.optJSONObject("independentEffectWorkflowDocument"));
        if(!ControlCognitiveTasks.requestSha256(fresh).equals(ControlCognitiveTasks.requestSha256(granted)))
            throw new SecurityException("Original reviewed source invention scope changed.");
        JSONArray docs=fresh.getJSONArray("reviewedSourceRepositoryDocuments"),deps=new JSONArray();for(int i=0;i<docs.length();i++)deps.put(docs.getJSONObject(i).getString("sourceRoot"));
        JSONObject independent=fresh.optJSONObject("independentEvaluationDocument");if(independent!=null)deps.put(independent.getString("sourceRoot"));for(String key:new String[]{"reviewedServiceContractDocument","independentEffectWorkflowDocument"}){JSONObject doc=fresh.optJSONObject(key);if(doc!=null)deps.put(doc.getString("sourceRoot"));}
        JSONArray algorithms=fresh.optJSONArray("reviewedInventedAlgorithmDocuments");if(algorithms!=null)for(int i=0;i<algorithms.length();i++){JSONObject row=algorithms.getJSONObject(i);for(String key:new String[]{"artifactDocument","originalObjectiveDocument","independentEvaluationDocument"})deps.put(row.getJSONObject(key).getString("sourceRoot"));}
        JSONArray compositeDocs=fresh.optJSONArray("selectedCompositeSourceDocuments");if(compositeDocs!=null)for(int i=0;i<compositeDocs.length();i++){String root=compositeDocs.getJSONObject(i).getString("sourceRoot");boolean exists=false;for(int j=0;j<deps.length();j++)exists|=root.equals(deps.optString(j));if(!exists)deps.put(root);}
        JSONObject state=fresh.optJSONObject("independentStateWorkflowDocument");if(state!=null)deps.put(state.getString("sourceRoot"));
        return new JSONObject().put("operation",OP).put("hostSourceSystemInventionAuthority",AUTH).put("reviewedSystemInvention",fresh).put("project",fresh.getString("project")).put("sourceDependencies",deps)
            .put("memory_bytes",Math.multiplyExact(fresh.getJSONObject("localBudget").getLong("memoryBytes"),4L));
    }
    private static String load(ControlCognitiveStore store,JSONObject selected)throws Exception{
        if(!ControlDocumentObjectiveWork.current(store,selected))throw new SecurityException("Original source document revoked.");
        JSONObject doc=store.sourceSnapshot(selected.getString("sourceRoot"));String text=doc.getString("text");byte[] bytes=text.getBytes(StandardCharsets.UTF_8);
        if(bytes.length>1024*1024||!NexusLibraryProtocol.hash(bytes).equals(selected.opt("sourceSha256"))||!selected.getString("sourceRevision").equals(doc.opt("revision")))
            throw new SecurityException("Original reviewed source document changed.");
        return text;
    }
    static void validateFiles(JSONObject result)throws Exception{
        JSONArray files=result.optJSONArray("generatedFiles");if(files==null)return;
        boolean complete=result.optBoolean("completeTargetSourcePackage",true);
        if(files.length()>32||complete&&files.length()<5||!NexusLibraryProtocol.sha(result.optString("frozenProgramDigest")))throw new SecurityException("Unexpected source package extent.");
        Set<String> paths=new HashSet<>();
        for(int i=0;i<files.length();i++){JSONObject f=files.getJSONObject(i);String path=f.getString("path"),source=f.getString("source");
            if(path.isBlank()||path.startsWith("/")||path.contains("\\")||path.contains("..")||!paths.add(path)||
                !NexusLibraryProtocol.hash(source.getBytes(StandardCharsets.UTF_8)).equals(f.opt("sha256")))
                throw new SecurityException("Generated source package bytes or path changed.");}
        if(complete){
            JSONObject selection=result.optJSONObject("targetLanguageSelection");String language=selection==null?"rust":selection.optString("selectedLanguage");
            boolean valid=switch(language){case "rust"->paths.contains("Cargo.toml")&&paths.contains("src/lib.rs")&&paths.contains("src/main.rs");
                case "python"->paths.contains("pyproject.toml")&&paths.contains("system.py")&&paths.contains("cli.py");
                case "javascript"->paths.contains("package.json")&&paths.contains("system.js")&&paths.contains("cli.js");
                case "polyglot-local"->paths.contains("boundary_manifest.json")&&paths.contains("pyproject.toml")&&paths.contains("engine.py")&&paths.contains("system.py")&&paths.contains("cli.py")&&paths.stream().anyMatch(x->x.startsWith("workers/")&&x.endsWith("/cli.py"))&&paths.stream().anyMatch(x->x.startsWith("workers/")&&x.endsWith("/cli.js"));
                case "android-kotlin","android-java"->paths.contains("settings.gradle")&&paths.contains("app/build.gradle")&&paths.contains("app/src/main/AndroidManifest.xml")&&paths.contains("app/src/main/assets/interface-plan.json")&&paths.stream().anyMatch(x->x.endsWith("/MainActivity.java"))&&paths.stream().anyMatch(x->x.endsWith("/MechanismEngine.java")||x.endsWith("/MechanismEngine.kt"));default->false;};
            if(!valid)throw new SecurityException("Generated target language package entry points missing.");
        }
    }
    /** The scheduler admits memory for the actual native quantum. The exact
     * source review supplies a ceiling, not a way to bypass available capacity. */
    static JSONObject admittedBudget(JSONObject scope,JSONObject request)throws Exception{
        JSONObject reviewed=new JSONObject(scope.getJSONObject("localBudget").toString()),host=request.optJSONObject("grant");
        if(host==null||host.optLong("memoryBytes")<=0)throw new SecurityException("Native source-system memory admission missing.");
        for(String key:new String[]{"memoryBytes","steps","primitiveWork"}){
            long limit=reviewed.optLong(key),admitted=host.optLong(key,limit);
            if(limit>0&&admitted>0)reviewed.put(key,Math.min(limit,admitted));
        }
        return reviewed;
    }
    private static void addPortablePin(JSONArray rows,java.util.Set<String> seen,JSONObject doc,String use)throws Exception{
        if(seen.add(doc.getString("sourceRoot")))rows.put(new JSONObject().put("sourceId",doc.getString("sourceRoot")).put("sourceSha256",doc.getString("sourceSha256")).put("sourceScopeDigest",doc.getString("scopeDigest")).put("supportKind",use));
    }
    private static void addRetainedNativeOperatorPins(JSONArray target,JSONObject result,JSONObject catalog)throws Exception{
        JSONArray selected=result.optJSONArray("actualSelectedNativeExperienceSourceMechanisms");if(selected==null)return;
        Set<String> seen=new HashSet<>();for(int i=0;i<target.length();i++){JSONObject row=target.getJSONObject(i);seen.add(row.getString("sourceId")+"\n"+row.getString("sourceSha256")+"\n"+row.getString("sourceScopeDigest"));}
        JSONObject caps=catalog.getJSONObject("capsules");JSONArray pins=catalog.getJSONArray("capsulePins");
        for(int i=0;i<selected.length();i++){JSONObject row=selected.getJSONObject(i),cap=null,identity=null;for(var it=caps.keys();it.hasNext();){JSONObject x=caps.getJSONObject(it.next());if(x.getString("digest").equals(row.optString("actualRetainedCapsuleDigest"))){cap=x;break;}}
            if(cap==null)throw new SecurityException("Selected native source mechanism not in the exact reviewed project corpus.");
            for(int j=0;j<pins.length();j++){JSONObject pin=pins.getJSONObject(j);if(pin.getString("artifactDigest").equals(cap.getString("digest"))&&pin.getString("originResultPin").equals(row.optString("actualReviewedProjectOriginResultPin"))){identity=pin;break;}}
            JSONArray stages=cap.getJSONObject("body").getJSONArray("stages");JSONObject stage=null;for(int j=0;j<stages.length();j++){JSONObject x=stages.getJSONObject(j);if(x.getString("id").equals(row.optString("actualOriginalStage"))){stage=x;break;}}
            if(identity==null||stage==null||!identity.getString("originResultPin").equals(row.optString("actualReviewedProjectOriginResultPin"))||!stage.getString("programDigest").equals(row.optString("actualOriginalProgramDigest"))||!("retained-native-experience:"+cap.getString("digest")+":"+stage.getString("id")).equals(row.opt("actualSelectedSourceRoot")))throw new SecurityException("Exact selected acquired source mechanism changed.");
            JSONArray support=stage.optJSONArray("originalEvidenceSources");for(int j=0;support!=null&&j<support.length();j++){
                JSONObject original=support.getJSONObject(j),p=new JSONObject().put("sourceId",original.getString("sourceId")).put("sourceSha256",original.getString("sourceSha256")).put("sourceScopeDigest",original.getString("sourceScopeDigest")).put("supportKind","source-operator");JSONArray upstream=original.optJSONArray("originalIndependentWitnessSha256s");if(upstream!=null)p.put("originalIndependentWitnessSha256s",upstream);
                if(seen.add(p.getString("sourceId")+"\n"+p.getString("sourceSha256")+"\n"+p.getString("sourceScopeDigest")))target.put(p);
            }
        }
    }
    static JSONObject quantum(ControlCognitiveTasks tasks,ControlCognitiveStore store,JSONObject request,ControlNativeCognition.Kernel call)throws Exception{
        if(!OP.equals(request.opt("operation"))||!AUTH.equals(request.opt("hostSourceSystemInventionAuthority")))throw new SecurityException("Reviewed original source invention required.");
        for(String k:new String[]{"program","operators","stateField","reviewedSourceRepositories","reviewedInventedAlgorithms","reviewedCompositeAbstractions","independentStateWorkflowDocument","independentEvaluationDocument","reviewedServiceContractDocument","independentEffectWorkflowDocument","portableSkillOriginalEvidenceSources","checkpoint"})if(request.has(k))throw new SecurityException("Caller-directed source machinery not admitted.");
        JSONObject scope=request.getJSONObject("reviewedSystemInvention"),checked=admit(store,scope),retained=ControlSourceConstructionCompetence.reopen(tasks,store,request,checked,call);
        if(!checked.getString("project").equals(request.opt("project")))throw new SecurityException("Original project scope changed.");
        JSONArray docs=scope.getJSONArray("reviewedSourceRepositoryDocuments"),sources=new JSONArray();
        for(int i=0;i<docs.length();i++){JSONObject doc=docs.getJSONObject(i),snapshot=new JSONObject(load(store,doc));sources.put(new JSONObject().put("sourceRoot",doc.getString("sourceRoot")).put("snapshot",snapshot));}
        String root="owner-objective:"+scope.getString("reviewDigest");
        JSONObject q=new JSONObject().put("operation",NATIVE).put("objective",scope.getString("objective")).put("sourceRoot",root).put("reviewedSourceRepositories",sources).put("liveProjectCompetenceCatalog",retained).put("grant",admittedBudget(scope,request));
        JSONObject independent=scope.optJSONObject("independentEvaluationDocument");if(independent!=null)q.put("independentEvaluationDocument",new JSONObject().put("sourceRoot",independent.getString("sourceRoot")).put("sha256",independent.getString("sourceSha256")).put("text",load(store,independent)));
        for(String key:new String[]{"reviewedServiceContractDocument","independentEffectWorkflowDocument"}){JSONObject doc=scope.optJSONObject(key);if(doc!=null)q.put(key,new JSONObject().put("sourceRoot",doc.getString("sourceRoot")).put("sha256",doc.getString("sourceSha256")).put("text",load(store,doc)));}
        JSONArray algorithms=scope.optJSONArray("reviewedInventedAlgorithmDocuments");if(algorithms!=null){JSONArray components=new JSONArray();for(int i=0;i<algorithms.length();i++){JSONObject row=algorithms.getJSONObject(i);JSONObject component=new JSONObject().put("artifact",new JSONObject(load(store,row.getJSONObject("artifactDocument"))));
            for(String key:new String[]{"originalObjectiveDocument","independentEvaluationDocument"}){JSONObject doc=row.getJSONObject(key);component.put(key,new JSONObject().put("sourceRoot",doc.getString("sourceRoot")).put("sha256",doc.getString("sourceSha256")).put("text",load(store,doc)));}components.put(component);}
            q.put("reviewedInventedAlgorithms",components);}
        JSONArray compositeScopes=scope.optJSONArray("reviewedCompositeAbstractionDocuments");if(compositeScopes!=null){JSONArray components=new JSONArray();for(int i=0;i<compositeScopes.length();i++){JSONObject row=compositeScopes.getJSONObject(i),assessment=row.getJSONObject("independentEvaluationDocument");JSONArray originals=row.getJSONArray("originalRepositoryDocuments"),originalSources=new JSONArray();for(int j=0;j<originals.length();j++){JSONObject doc=originals.getJSONObject(j);originalSources.put(new JSONObject().put("sourceRoot",doc.getString("sourceRoot")).put("snapshot",new JSONObject(load(store,doc))));}
            JSONObject priorArtifact=new JSONObject(load(store,row.getJSONObject("artifactDocument")));ControlPriorSourceCompositeClosure.verifyLive(priorArtifact,retained);
            components.put(new JSONObject().put("priorSystemArtifact",priorArtifact).put("reviewedOriginalSourceRepositories",originalSources).put("originalIndependentEvaluationDocument",new JSONObject().put("sourceRoot",assessment.getString("sourceRoot")).put("sha256",assessment.getString("sourceSha256")).put("text",load(store,assessment))).put("abstractionProgramDigest",row.getString("abstractionProgramDigest")));}q.put("reviewedCompositeAbstractions",components);}
        JSONObject state=scope.optJSONObject("independentStateWorkflowDocument");if(state!=null)q.put("independentStateWorkflowDocument",new JSONObject().put("sourceRoot",state.getString("sourceRoot")).put("sha256",state.getString("sourceSha256")).put("text",load(store,state)));
        // Preserve the exact already selected repository and independent
        // acceptance scopes in any portable pure native skill export.
        JSONArray portablePins=new JSONArray();java.util.HashSet<String> seenPortable=new java.util.HashSet<>();
        for(int i=0;i<docs.length();i++)addPortablePin(portablePins,seenPortable,docs.getJSONObject(i),"construction");
        if(independent!=null)addPortablePin(portablePins,seenPortable,independent,"independent-assessment");
        if(algorithms!=null)for(int i=0;i<algorithms.length();i++)for(String key:new String[]{"artifactDocument","originalObjectiveDocument","independentEvaluationDocument"})addPortablePin(portablePins,seenPortable,algorithms.getJSONObject(i).getJSONObject(key),"source-operator");
        JSONArray priorDocs=scope.optJSONArray("selectedCompositeSourceDocuments");if(priorDocs!=null)for(int i=0;i<priorDocs.length();i++)addPortablePin(portablePins,seenPortable,priorDocs.getJSONObject(i),"source-operator");
        q.put("portableSkillOriginalEvidenceSources",portablePins);
        JSONObject r=call.call(q);ControlSourceConstructionCompetence.validateAfter(tasks,store,retained,request,admit(store,scope),call);
        if(!"asterion.control.invented-source-system/1".equals(r.opt("schema"))||!root.equals(r.opt("sourceRoot"))||!scope.getString("objective").equals(r.opt("originalObjective"))||
            !Boolean.FALSE.equals(r.opt("productionActivationAuthorized"))||!Boolean.FALSE.equals(r.opt("publicationAuthorized"))||
            !Boolean.FALSE.equals(r.opt("externalEffectsAuthorized"))||!Boolean.FALSE.equals(r.opt("actualTargetPackageCompilationEstablished")))throw new SecurityException("Unexpected native source package authority.");
        validateFiles(r);
        JSONObject portable=r.optJSONObject("portableNativeSystemSkill"),qualification=r.optJSONObject("portableNativeSystemSkillQualification");
        if(portable!=null||qualification!=null){
            addRetainedNativeOperatorPins(portablePins,r,retained);
            JSONObject body=qualification==null?null:qualification.optJSONObject("body");JSONArray stages=portable==null?null:portable.getJSONObject("body").optJSONArray("stages"),held=r.optJSONArray("independentFrozenObjectiveEvaluation");
            if(body==null||stages==null||stages.length()!=1||held==null||held.length()<2||independent==null||!ControlCognitiveTasks.requestSha256(new JSONObject().put("pins",portablePins)).equals(ControlCognitiveTasks.requestSha256(new JSONObject().put("pins",body.getJSONArray("sourceEvidencePins"))))||!r.getString("frozenProgramDigest").equals(stages.getJSONObject(0).optString("programDigest"))||!r.getString("frozenProgramDigest").equals(body.optString("originalSourceSystemDigest"))||!portable.getString("digest").equals(body.optString("capsuleDigest"))||body.optInt("actualIndependentOutcomeCount")!=held.length()||!independent.getString("sourceRoot").equals(body.optString("actualIndependentEvaluationSourceRoot"))||!independent.getString("sourceSha256").equals(body.optString("actualIndependentEvaluationSourceSha256"))||!Boolean.TRUE.equals(body.opt("actualNativeInterpretedProgramQualified"))||!Boolean.FALSE.equals(body.opt("externalEffectsAuthorized"))||!Boolean.FALSE.equals(body.opt("actualGeneratedPackageCompiled")))throw new SecurityException("Portable source-system qualification does not match exact original evaluated mechanism.");
            JSONArray inherited=body.optJSONArray("actualInheritedOriginalSourceContentPins"),capsuleInherited=portable.getJSONObject("body").optJSONArray("originalSourceContentPins");
            if(inherited!=null){if(capsuleInherited==null||!inherited.toString().equals(capsuleInherited.toString()))throw new SecurityException("Original acquired source content lineage changed.");for(int i=0;i<inherited.length();i++)if(independent.getString("sourceSha256").equals(inherited.getString(i)))throw new SecurityException("Previous acquired source cannot supply independent current outcome.");}
            for(int i=0;i<held.length();i++){JSONObject h=held.getJSONObject(i);if(!Boolean.TRUE.equals(h.opt("matched"))||!independent.getString("sourceSha256").equals(h.opt("sourceSha256"))||!ControlCognitiveTasks.requestSha256(new JSONObject().put("value",h.get("actual"))).equals(ControlCognitiveTasks.requestSha256(new JSONObject().put("value",h.get("expected")))))throw new SecurityException("Original independently authored source system evaluation changed.");}
            r.put("hostOriginalCompetenceSourcesRevalidated",true);
        }
        return r.put("exactReviewedOriginalSourcesStillLive",true).put("complete",true).put("objectiveComplete",false);
    }
}
