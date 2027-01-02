package com.asterion.control;
import org.json.JSONArray;
import org.json.JSONObject;
import java.nio.charset.StandardCharsets;
import java.util.HashSet;
import java.util.Set;

/** One original whole-project objective with optional exact source repositories
 * and original independent workflow evidence. The kernel selects an applicable
 * source construction path; caller cannot inject programs or wiring. */
final class ControlWholeProjectGoal {
    static final String OP="cognition.integration.whole_project_original_goal.work",NATIVE="cognition.engineering.project.solve_original_goal",AUTH="asterion.control.owner-reviewed-whole-project-goal/1";
    private static final String[] OPTIONAL={"originalRepository","independentEvaluationDocument","reviewedServiceContractDocument","independentEffectWorkflowDocument","independentStateWorkflowDocument","independentMultiResourceWorkflowDocument","reviewedDataContractDocument"};
    private static JSONObject budget()throws Exception{return new JSONObject().put("memoryBytes",224L<<20).put("steps",12000000).put("primitiveWork",450000000).put("maxSourceIndexWork",4096).put("maxRelevantSourceRoles",24).put("maxAssignments",18000).put("maxObservationClasses",3000).put("maxCompositionDepth",3);}
    /** An exact source artifact from the ordinary native model is a
     * candidate for reviewed compiler Work, not an already qualified product.
     * Preserve the bytes instead of asking the structured generator to
     * recreate them. No compiler or external operation is admitted here. */
    static JSONObject exactLearnedSourceArtifact(JSONObject candidate,String objective)throws Exception{
        if(candidate==null||!"asterion.control.isolated-original-project-source-preview/1".equals(candidate.opt("schema"))||!objective.equals(candidate.opt("originalObjective"))||!NexusLibraryProtocol.hash(objective.getBytes(StandardCharsets.UTF_8)).equals(candidate.opt("originalObjectiveSha256"))||!Boolean.TRUE.equals(candidate.opt("actualOriginalSourceOriginatedByNativeGeneration"))||!Boolean.TRUE.equals(candidate.opt("actualNativeProjectPreviewOnly"))||!Boolean.FALSE.equals(candidate.opt("complete"))||!Boolean.FALSE.equals(candidate.opt("actualIndependentWholeObjectiveFulfillmentEstablished"))||!Boolean.FALSE.equals(candidate.opt("productionActivationAuthorized"))||!Boolean.FALSE.equals(candidate.opt("externalEffectsAuthorized"))||!Boolean.FALSE.equals(candidate.opt("publicationAuthorized"))||!NexusLibraryProtocol.sha(candidate.optString("actualNativeModelCheckpointSha256"))||!NexusLibraryProtocol.sha(candidate.optString("actualNativeLearnedProposalSourceSha256"))||!NexusLibraryProtocol.sha(candidate.optString("actualSourceArtifactDigest")))throw new SecurityException("Exact unqualified native source artifact required.");
        JSONArray files=candidate.getJSONArray("generatedFiles");if(files.length()==0)throw new SecurityException("Original model source artifact is empty.");validateSourceFiles(candidate);return new JSONObject(candidate.toString());
    }
    static JSONObject review(ControlCognitiveStore store,String project,String objective,JSONArray sources,JSONObject selected)throws Exception{
        if(project==null||project.isBlank()||objective==null||objective.isBlank()||objective.length()>65536||sources==null||sources.length()>8)throw new SecurityException("Exact original whole-project objective and bounded reviewed source scope required.");
        JSONObject docs=new JSONObject();JSONObject learned=selected==null?null:selected.optJSONObject("reviewedLearnedSourceArtifact");if(learned!=null)docs.put("reviewedLearnedSourceArtifact",exactLearnedSourceArtifact(learned,objective));JSONArray repos=new JSONArray();Set<String> roots=new HashSet<>(),hashes=new HashSet<>();
        for(int i=0;i<sources.length();i++){JSONObject pin=ControlDocumentObjectiveWork.scope(store,sources.getJSONObject(i),project);if(!roots.add(pin.getString("sourceRoot"))||!hashes.add(pin.getString("sourceSha256")))throw new SecurityException("Distinct reviewed original source repositories required.");repos.put(pin);}
        for(String key:OPTIONAL){JSONObject item=selected==null?null:selected.optJSONObject(key);JSONObject pin=item==null?null:ControlDocumentObjectiveWork.scope(store,item,project);if(pin!=null&&(!roots.add(pin.getString("sourceRoot"))||!hashes.add(pin.getString("sourceSha256"))||NexusLibraryProtocol.hash(objective.getBytes(StandardCharsets.UTF_8)).equals(pin.getString("sourceSha256"))))throw new SecurityException("Original construction sources and independently authored assessment documents must be distinct.");if(pin!=null||!key.equals("independentMultiResourceWorkflowDocument")&&!key.equals("reviewedDataContractDocument"))docs.put(key,pin==null?JSONObject.NULL:pin);}
        JSONArray selectedServices=selected==null?null:selected.optJSONArray("reviewedServiceContractDocuments"),services=new JSONArray();
        if(selectedServices!=null){if(selectedServices.length()<2||selectedServices.length()>8)throw new SecurityException("Two to eight distinct original resource contracts required.");
            for(int i=0;i<selectedServices.length();i++){JSONObject pin=ControlDocumentObjectiveWork.scope(store,selectedServices.getJSONObject(i),project);
                if(!roots.add(pin.getString("sourceRoot"))||!hashes.add(pin.getString("sourceSha256"))||NexusLibraryProtocol.hash(objective.getBytes(StandardCharsets.UTF_8)).equals(pin.getString("sourceSha256")))throw new SecurityException("Distinct reviewed original resource sources required.");
                services.put(pin);}}
        if(services.length()>0&&(docs.optJSONObject("reviewedServiceContractDocument")!=null||docs.optJSONObject("independentEffectWorkflowDocument")!=null))throw new SecurityException("Select either original single-resource or multi-resource source evidence.");
        if(services.length()==0&&docs.optJSONObject("independentMultiResourceWorkflowDocument")!=null)throw new SecurityException("Original independently authored multi-resource assessment requires reviewed resource contracts.");
        if(services.length()>0)docs.put("reviewedServiceContractDocuments",services);
        if((docs.optJSONObject("reviewedServiceContractDocument")==null)!=(docs.optJSONObject("independentEffectWorkflowDocument")==null))throw new SecurityException("Exact original service contract and original independent source-effect workflow evidence must be separately reviewed.");
        JSONObject r=new JSONObject().put("schema",AUTH).put("project",project).put("objective",objective).put("reviewedSourceRepositoryDocuments",repos).put("reviewedDocuments",docs).put("localBudget",budget())
            .put("productionActivationAuthorized",false).put("externalEffectsAuthorized",false).put("publicationAuthorized",false);
        return r.put("reviewDigest",ControlCognitiveTasks.requestSha256(r));
    }
    static JSONObject admit(ControlCognitiveStore store,JSONObject granted)throws Exception{
        JSONObject fresh=review(store,granted.getString("project"),granted.getString("objective"),granted.getJSONArray("reviewedSourceRepositoryDocuments"),granted.getJSONObject("reviewedDocuments"));
        if(!ControlCognitiveTasks.requestSha256(fresh).equals(ControlCognitiveTasks.requestSha256(granted)))throw new SecurityException("Original whole-project objective review changed.");
        JSONArray deps=new JSONArray(),repos=fresh.getJSONArray("reviewedSourceRepositoryDocuments");for(int i=0;i<repos.length();i++)deps.put(repos.getJSONObject(i).getString("sourceRoot"));
        for(String key:OPTIONAL){JSONObject pin=fresh.getJSONObject("reviewedDocuments").optJSONObject(key);if(pin!=null)deps.put(pin.getString("sourceRoot"));}
        JSONArray services=fresh.getJSONObject("reviewedDocuments").optJSONArray("reviewedServiceContractDocuments");if(services!=null)for(int i=0;i<services.length();i++)deps.put(services.getJSONObject(i).getString("sourceRoot"));
        return new JSONObject().put("operation",OP).put("hostWholeProjectGoalAuthority",AUTH).put("reviewedWholeProjectGoal",fresh).put("project",fresh.getString("project")).put("sourceDependencies",deps).put("memory_bytes",Math.multiplyExact(fresh.getJSONObject("localBudget").getLong("memoryBytes"),4L));
    }
    private static String load(ControlCognitiveStore store,JSONObject pin)throws Exception{
        if(!ControlDocumentObjectiveWork.current(store,pin))throw new SecurityException("Original source evidence revoked.");JSONObject data=store.sourceSnapshot(pin.getString("sourceRoot"));String text=data.getString("text");byte[] bytes=text.getBytes(StandardCharsets.UTF_8);
        if(bytes.length>1024*1024||!NexusLibraryProtocol.hash(bytes).equals(pin.opt("sourceSha256"))||!pin.getString("sourceRevision").equals(data.opt("revision")))throw new SecurityException("Original reviewed source bytes changed.");return text;
    }
    private static JSONObject document(ControlCognitiveStore store,JSONObject pin)throws Exception{return new JSONObject().put("sourceRoot",pin.getString("sourceRoot")).put("sha256",pin.getString("sourceSha256")).put("text",load(store,pin));}
    static void validateSourceFiles(JSONObject result)throws Exception{
        JSONArray files=result.optJSONArray("generatedFiles");
        if(files!=null&&files.length()>0)ControlGeneratedSourcePortfolio.artifactDigest(files);
        if(Boolean.TRUE.equals(result.opt("productionActivationAuthorized"))||Boolean.TRUE.equals(result.opt("externalEffectsAuthorized"))||
            Boolean.TRUE.equals(result.opt("publicationAuthorized")))throw new SecurityException("Unexpected whole-project construction authority.");
    }
    static JSONObject assessmentInput(ControlCognitiveStore store,JSONObject request)throws Exception{
        JSONObject scope=request.getJSONObject("reviewedWholeProjectGoal");admit(store,scope);
        JSONObject docs=scope.getJSONObject("reviewedDocuments"),repo=docs.optJSONObject("originalRepository");
        String root=repo==null?"owner-original-whole-project-goal:"+scope.getString("reviewDigest"):repo.getString("sourceRoot");
        JSONArray originalSources=scope.getJSONArray("reviewedSourceRepositoryDocuments"),sources=new JSONArray();
        for(int i=0;i<originalSources.length();i++){JSONObject ref=originalSources.getJSONObject(i);sources.put(new JSONObject().put("sourceRoot",ref.getString("sourceRoot")).put("snapshot",new JSONObject(load(store,ref))));}
        JSONObject q=new JSONObject().put("operation",NATIVE).put("sourceRoot",root).put("objective",scope.getString("objective")).put("reviewedSourceRepositories",sources);
        if(repo!=null)q.put("snapshot",new JSONObject(load(store,repo)));JSONObject learned=docs.optJSONObject("reviewedLearnedSourceArtifact");if(learned!=null)q.put("reviewedLearnedSourceArtifact",exactLearnedSourceArtifact(learned,scope.getString("objective")));
        // A service definition is original input, but no independently
        // authored output/effect/workflow acceptance is disclosed.
        JSONObject contract=docs.optJSONObject("reviewedServiceContractDocument");if(contract!=null)q.put("reviewedServiceContractDocument",document(store,contract));
        JSONArray services=docs.optJSONArray("reviewedServiceContractDocuments");if(services!=null){JSONArray originalContracts=new JSONArray();for(int i=0;i<services.length();i++)originalContracts.put(document(store,services.getJSONObject(i)));q.put("reviewedServiceContractDocuments",originalContracts);}
        return q;
    }
    static JSONObject quantum(ControlCognitiveTasks tasks,ControlCognitiveStore store,JSONObject request,ControlNativeCognition.Kernel call)throws Exception{
        if(!OP.equals(request.opt("operation"))||!AUTH.equals(request.opt("hostWholeProjectGoalAuthority")))throw new SecurityException("Reviewed original whole-project source construction required.");
        for(String key:new String[]{"snapshot","reviewedSourceRepositories","program","independentEvaluationDocument","reviewedServiceContractDocument","independentEffectWorkflowDocument","independentStateWorkflowDocument","independentMultiResourceWorkflowDocument","reviewedDataContractDocument","reviewedServiceContractDocuments","sourceWiring","reviewedLearnedSourceArtifact"})if(request.has(key))throw new SecurityException("Caller-directed source machinery not admitted.");
        JSONObject scope=request.getJSONObject("reviewedWholeProjectGoal"),check=admit(store,scope),retained=ControlSourceConstructionCompetence.reopen(tasks,store,request,check,call);if(!check.getString("project").equals(request.opt("project")))throw new SecurityException("Original project scope changed.");
        JSONObject docs=scope.getJSONObject("reviewedDocuments"),repo=docs.optJSONObject("originalRepository");
        String root=repo==null?"owner-original-whole-project-goal:"+scope.getString("reviewDigest"):repo.getString("sourceRoot");
        JSONArray originalSources=scope.getJSONArray("reviewedSourceRepositoryDocuments"),sources=new JSONArray();for(int i=0;i<originalSources.length();i++){JSONObject pin=originalSources.getJSONObject(i);sources.put(new JSONObject().put("sourceRoot",pin.getString("sourceRoot")).put("snapshot",new JSONObject(load(store,pin))));}
        JSONObject q=new JSONObject().put("operation",NATIVE).put("sourceRoot",root).put("objective",scope.getString("objective")).put("reviewedSourceRepositories",sources).put("liveProjectCompetenceCatalog",retained).put("grant",ControlSourceSystemInvention.admittedBudget(scope,request));
        if(repo!=null)q.put("snapshot",new JSONObject(load(store,repo)));JSONObject learned=docs.optJSONObject("reviewedLearnedSourceArtifact");if(learned!=null)q.put("reviewedLearnedSourceArtifact",exactLearnedSourceArtifact(learned,scope.getString("objective")));
        if(request.has("checkpoint"))q.put("checkpoint",request.getJSONObject("checkpoint"));
        for(String key:OPTIONAL)if(!key.equals("originalRepository")){JSONObject doc=docs.optJSONObject(key);if(doc!=null)q.put(key,document(store,doc));}
        JSONArray services=docs.optJSONArray("reviewedServiceContractDocuments");if(services!=null){JSONArray originalContracts=new JSONArray();for(int i=0;i<services.length();i++)originalContracts.put(document(store,services.getJSONObject(i)));q.put("reviewedServiceContractDocuments",originalContracts);}
        JSONArray portablePins=ControlSourceSystemQualification.wholeProjectOriginalPins(scope);q.put("portableSkillOriginalEvidenceSources",portablePins);
        JSONObject r=call.call(q);ControlSourceConstructionCompetence.validateAfter(tasks,store,retained,request,admit(store,scope),call);
        JSONObject finalized=finalizeResult(r,root,scope.getString("objective"));if(Boolean.TRUE.equals(finalized.opt("complete")))ControlSourceSystemQualification.attachWholeProject(finalized,scope,portablePins,retained);return finalized;
    }
    static JSONObject finalizeResult(JSONObject r,String root,String objective)throws Exception{
        if(!"asterion.control.whole-project-original-goal/1".equals(r.opt("schema"))||!root.equals(r.opt("sourceRoot"))||!objective.equals(r.opt("originalObjective"))||!Boolean.FALSE.equals(r.opt("productionActivationAuthorized"))||!Boolean.FALSE.equals(r.opt("externalEffectsAuthorized"))||!Boolean.FALSE.equals(r.opt("publicationAuthorized")))throw new SecurityException("Unexpected original whole-project result.");
        if("suspended".equals(r.opt("state"))){
            if(r.optJSONObject("checkpoint")==null)throw new SecurityException("Original project continuation missing.");
            return r.put("exactReviewedOriginalSourcesStillLive",true).put("complete",false).put("objectiveComplete",false);
        }
        // Preserve the actual original semantic acquisition agenda even
        // when no implementation family yet fits. Validate exact source
        // identity and predicate spans before projecting suggestions to Elysium.
        JSONObject graph=r.optJSONObject("originalRequirementIntelligenceGraph"),graphBody=graph==null?null:graph.optJSONObject("body");
        if(graphBody!=null){
            byte[] original=objective.getBytes(StandardCharsets.UTF_8);
            if(!"asterion.control.original-requirement-intelligence-graph/1".equals(graphBody.opt("schema"))||
                !NexusLibraryProtocol.hash(original).equals(graphBody.opt("originalObjectiveSha256"))||
                !ControlCognitiveTasks.requestSha256(graphBody).equals(graph.opt("digest"))||
                !Boolean.FALSE.equals(graphBody.opt("externalEffectsAuthorized"))||
                !Boolean.FALSE.equals(graphBody.opt("actualIndependentBehaviorFulfillmentEstablished")))throw new SecurityException("Original source requirement intelligence graph changed.");
            java.util.Map<Long,JSONObject> byId=new java.util.HashMap<>();JSONArray nodes=graphBody.getJSONArray("originalRequirementNodes");
            for(int i=0;i<nodes.length();i++){JSONObject node=nodes.getJSONObject(i);long id=node.getLong("sourceClauseId");JSONArray span=node.getJSONArray("predicateSpan");int a=span.getInt(0),z=span.getInt(1);
                if(a<0||z<=a||z>original.length||!new String(java.util.Arrays.copyOfRange(original,a,z),StandardCharsets.UTF_8).equals(node.optString("originalPredicate"))||byId.put(id,node)!=null)throw new SecurityException("Exact original requirement predicate changed.");}
            java.util.List<JSONObject> agendas=new java.util.ArrayList<>();JSONArray groups=graphBody.getJSONArray("missingOrAvailableMechanismAcquisitionGroups");
            for(int i=0;i<groups.length();i++){
                JSONObject group=groups.getJSONObject(i);JSONArray requirements=group.getJSONArray("actualOriginalRequirementClauses"),predicates=new JSONArray();java.util.Set<Long> distinct=new java.util.HashSet<>();
                for(int j=0;j<requirements.length();j++){JSONObject requirement=requirements.getJSONObject(j);long id=requirement.getLong("sourceClauseId");JSONObject node=byId.get(id);
                    if(node==null||!distinct.add(id)||!requirement.optString("originalPredicate").equals(node.optString("originalPredicate")))throw new SecurityException("Original acquisition requirement scope changed.");
                    predicates.put(new JSONObject().put("sourceClauseId",id).put("originalPredicate",node.getString("originalPredicate")).put("predicateSpan",node.getJSONArray("predicateSpan")).put("originalNegativeDirectiveSignal",node.optBoolean("negativeDirectiveSignal"))); }
                if(predicates.length()>0)agendas.add(new JSONObject().put("componentHypothesisId",group.getString("componentHypothesisId")).put("originalPredicates",predicates).put("candidateSharedEntityRoles",group.getJSONArray("candidateSharedEntityRoles")).put("sourceRequirementsOnly",true).put("missingMechanismOutcomeEstablished",false).put("externalEffectsAuthorized",false));
            }
            agendas.sort(java.util.Comparator.<JSONObject>comparingInt(a->a.optJSONArray("originalPredicates").length()).reversed());
            r.put("hostOriginalRequirementGraphRevalidated",true).put("originalRequirementGraphDigest",graph.getString("digest")).put("nextOriginalMechanismAcquisitionProposals",new JSONArray(agendas));
        }
        // Authority remains a whole-route integrity gate. Portable source
        // admission is instead evaluated per candidate by the same portfolio
        // reviewer used by ordinary Chat; an unavailable alternative cannot
        // discard another verified package or change its original bytes.
        var assessment=ControlGeneratedSourcePortfolio.assessWork(r);
        java.util.List<ControlGeneratedSourcePortfolio.Choice> packages=assessment.choices();
        r.remove("selectedGeneratedPackage");
        r.put("unavailableGeneratedSourceAlternatives",assessment.unavailable()).put("generatedSourceReviewNotice",assessment.notice());
        if(packages.size()==1&&assessment.unavailable()==0){var chosen=packages.get(0);r.put("selectedGeneratedPackage",new JSONObject().put("route",chosen.route())
            .put("candidatePin",chosen.pin()).put("generatedFiles",chosen.files()).put("actualTargetCompilationEstablished",false));}
        r.put("reviewableGeneratedSourceAlternatives",packages.size());
        return r.put("exactReviewedOriginalSourcesStillLive",true).put("complete",true).put("objectiveComplete",false);
    }
}
