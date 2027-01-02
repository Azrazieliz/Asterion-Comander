package com.asterion.control;

import org.json.JSONArray;
import org.json.JSONObject;
import java.util.Set;

/** Exact owner-selected, settled work evidence. A measured computation or
 * assessment is a fact about that work, not permission to act in the world. */
final class ControlWorkEvidence {
    private ControlWorkEvidence(){}
    record Lease(ControlCognitiveTasks tasks,ControlCognitiveStore store,String id,String digest,String project,String conversation,JSONObject request){
        boolean current(){
            try{
                if(!tasks.reviewedResultCurrent(id,digest,project,conversation))return false;
                if(ControlLanguageTrial.Integration.retained(request))ControlLanguageTrial.validateModelLineage(tasks,store,request);
                if(ControlRepositoryAcquisition.retained(request)){
                    ControlRepositoryAcquisition.validateCurrent(store,request);
                    ControlRepositoryAcquisition.validateGroundingCurrent(tasks,store,request);
                    ControlRepositoryAcquisition.validateContractCurrent(tasks,store,request);
                }
                if(ControlDocumentAcquisition.retained(request)){ControlDocumentAcquisition.validateCurrent(store,request);
                    if(ControlDocumentAcquisition.hasModel(request))ControlDocumentAcquisition.hydrateModel(tasks,store,request);}
                if(ControlCorpusAcquisition.retained(request))ControlCorpusAcquisition.validateCurrent(store,request);
                if(ControlLanguageTrial.retained(request))ControlLanguageTrial.validateCurrent(tasks,store,request);
                if(ControlLanguageTrial.TransitionTrial.retained(request))ControlLanguageTrial.TransitionTrial.current(tasks,store,request);
                if(ControlReviewedWorkflowLearning.retained(request))ControlReviewedWorkflowLearning.validateCurrent(tasks,store,request);
                return tasks.reviewedResultCurrent(id,digest,project,conversation);
            }catch(Exception unavailable){return false;}
        }
    }
    record Admission(Lease lease,JSONObject evidence){}
    /** Exact transitively witnessed Work identities carried by a selected
     * learned transition. Its original observations were already reviewed;
     * they are dependency evidence, not newly selected execution targets. */
    static java.util.Set<String> dependencyIdentities(Lease lease)throws Exception{
        java.util.TreeSet<String> identities=new java.util.TreeSet<>();
        collectDependencyIdentities(lease,identities,new java.util.HashMap<>(),new java.util.HashSet<>());
        return identities;
    }
    private static void collectDependencyIdentities(Lease lease,java.util.Set<String> identities,
            java.util.Map<String,String> seen,java.util.Set<String> active)throws Exception{
        if(!active.add(lease.id()))throw new SecurityException("cyclic_reviewed_work_lineage");
        try{
            String prior=seen.putIfAbsent(lease.id(),lease.digest());
            if(prior!=null){if(!prior.equals(lease.digest()))throw new SecurityException("reviewed_work_lineage_revision_changed");return;}
            if(!lease.current())throw new SecurityException("reviewed_work_lineage_revoked");
            String root="reviewed-work:"+ControlCognitiveTasks.requestSha256(new JSONObject().put("id",lease.id()).put("digest",lease.digest()));
            identities.add(lease.id());identities.add(root);
            JSONObject request=lease.request();
            for(String field:new String[]{"reviewedWorkflowWorkPins","reviewedGoalWorkPins"}){
                if("reviewedWorkflowWorkPins".equals(field)&&!ControlReviewedWorkflowLearning.retained(request))continue;
                JSONArray pins=request.optJSONArray(field);
                for(int i=0;pins!=null&&i<pins.length();i++){
                    JSONObject pin=pins.getJSONObject(i);
                    CheckedReceipt original=checkedReceipt(lease.tasks(),lease.store(),lease.project(),lease.conversation(),pin.getString("taskId"),pin.getString("resultDigest"));
                    if(!pin.getString("sourceRoot").equals(original.root()))
                        throw new SecurityException("reviewed_work_lineage_pin_changed");
                    collectDependencyIdentities(original.lease(),identities,seen,active);
                }
            }
            if(!lease.current())throw new SecurityException("reviewed_work_lineage_revoked");
        }finally{active.remove(lease.id());}
    }
    /** A validated relational hypothesis is still not an executed action.
     * Unlike ordinary computation receipts, this operation declares its
     * boundary as hostAuthorityGranted rather than externalEffectsAuthorized. */
    private static boolean transitionCandidate(JSONObject request,JSONObject result){
        JSONObject operator=result.optJSONObject("operator");
        return "cognition.plan.learn".equals(request.opt("operation"))&&operator!=null&&
            "generalized-and-validated-on-supplied-evidence".equals(result.opt("state"))&&
            Boolean.TRUE.equals(result.opt("complete"))&&Boolean.TRUE.equals(result.opt("allMatchingBindingsChecked"))&&
            Boolean.TRUE.equals(result.opt("nativeConstructed"))&&Boolean.FALSE.equals(result.opt("hostAuthorityGranted"))&&
            Boolean.FALSE.equals(result.opt("canonicalWrite"))&&Boolean.FALSE.equals(result.opt("causalNecessityEstablished"))&&
            Boolean.FALSE.equals(operator.opt("independently_qualified"));
    }
    private static JSONObject localGoal(JSONObject request)throws Exception{
        JSONObject goal=request.optJSONObject("reviewedLocalWorkObjective");
        if(goal==null||!"asterion.control.reviewed-local-work/1".equals(goal.opt("schema"))||
            !Boolean.FALSE.equals(goal.opt("externalEffectsAuthorized"))||
            !(goal.opt("sourceRoot") instanceof String source)||!source.matches("transient:[0-9a-f]{64}")||
            !request.optString("retainedIndexDigest").matches("[a-f0-9]{64}"))return null;
        JSONObject plan=goal.optJSONObject("plan");
        ControlReviewedLocalWork.Capability capability=ControlReviewedLocalWork.capability(plan);
        if(capability==null||!capability.operation().equals(request.opt("operation")))return null;
        JSONObject inputs=plan.getJSONObject("inputs");
        if(inputs.has("entry")&&(!request.has("entry")||!ControlCognitiveTasks.requestSha256(inputs.getJSONObject("entry")).equals(ControlCognitiveTasks.requestSha256(request.getJSONObject("entry")))))return null;
        if(inputs.has("input")&&(!request.has("input")||!ControlCognitiveTasks.requestSha256(new JSONObject().put("value",inputs.get("input"))).equals(ControlCognitiveTasks.requestSha256(new JSONObject().put("value",request.get("input"))))))return null;
        return goal;
    }
    static boolean groundedWorkOperation(Object operation){
        return "reasoning.deduce".equals(operation)||"reasoning.counterfactual".equals(operation);
    }
    private static boolean proofPin(Object value){return value instanceof String text&&text.matches("[0-9a-f]{64}");}
    /** A settled pure proof computation is an immutable report of a logical
     * investigation. It does not authenticate its premises or enact a branch. */
    private static boolean settledProof(JSONObject task,JSONObject request,JSONObject result){
        if(!groundedWorkOperation(request.opt("operation"))||!"completed".equals(task.opt("status"))||
            !"asterion.control.grounded-reasoning/1".equals(result.opt("schema"))||!"complete".equals(result.opt("status"))||
            !Boolean.TRUE.equals(result.opt("objectiveComplete"))||result.opt("checkpoint")!=JSONObject.NULL||
            result.has("externalEffectsAuthorized")&&!Boolean.FALSE.equals(result.opt("externalEffectsAuthorized")))return false;
        JSONObject verification=result.optJSONObject("verification"),slice=result.optJSONObject("work_slice");
        if(verification==null||slice==null||!Boolean.TRUE.equals(verification.opt("proof_replayed"))||
            !proofPin(verification.opt("input_digest"))||!proofPin(verification.opt("query_digest"))||
            !"fixed_point".equals(slice.opt("stop"))||!Boolean.FALSE.equals(slice.opt("round_incomplete"))||
            result.optJSONArray("queries")==null||result.optJSONArray("derivations")==null)return false;
        JSONObject delta=result.optJSONObject("counterfactual");
        return "reasoning.counterfactual".equals(request.opt("operation"))?
            proofPin(verification.opt("branch_digest"))&&delta!=null&&Boolean.TRUE.equals(delta.opt("isolated"))&&Boolean.FALSE.equals(delta.opt("base_modified")):
            !verification.has("branch_digest")&&!result.has("counterfactual");
    }
    private static boolean selectable(JSONObject task,String project,String conversation)throws Exception{
        JSONObject request=task==null?null:task.optJSONObject("request"),result=task==null?null:task.optJSONObject("result");
        if(request==null||result==null||!request.optString("operation").startsWith("cognition.")&&!groundedWorkOperation(request.opt("operation"))||
            !project.equals(request.optString("project","General"))||
            !request.optString("conversation_id","").isEmpty()&&!conversation.equals(request.opt("conversation_id"))||
            !Set.of("completed","blocked").contains(task.optString("status"))||
            task.optBoolean("workerActive",false)||task.optBoolean("deletionPending",false)||!task.optString("requestedControl","").isEmpty()||
            !Boolean.TRUE.equals(result.opt("ok"))||result.has("hostRejectedResult")&&!Boolean.FALSE.equals(result.opt("hostRejectedResult"))||
            Boolean.TRUE.equals(result.opt("worldEffectsExecuted"))||Boolean.TRUE.equals(result.opt("authorizationPending"))||
            Boolean.TRUE.equals(result.opt("providerCompleted")))return false;
        JSONObject grounding=result.optJSONObject("grounding");
        boolean bounded=settledProof(task,request,result)||Boolean.FALSE.equals(result.opt("externalEffectsAuthorized"))||
            Boolean.FALSE.equals(result.opt("publicationAuthorized"))||
            grounding!=null&&Boolean.FALSE.equals(grounding.opt("worldEffectsExecuted"))||transitionCandidate(request,result);
        if(!bounded||Boolean.TRUE.equals(result.opt("ambientCodeExecuted"))||groundedWorkOperation(request.opt("operation"))&&!settledProof(task,request,result))return false;
        return true;
    }
    static JSONObject selection(JSONObject task,String project,String conversation)throws Exception{
        if(!selectable(task,project,conversation))return null;
        JSONObject result=task.getJSONObject("result");
        return new JSONObject().put("taskId",task.getString("id")).put("name",task.optString("objective","Native work"))
            .put("resultDigest",ControlCognitiveTasks.requestSha256(result)).put("state",result.optString("state",result.optString("status","settled")));
    }
    /** Automatic recall is reference-only. Do not select transition
     * hypotheses, candidate model/workflow succession, original-goal
     * continuation receipts, ordinary Chat records or specialist indexes
     * whose exact source ownership is different. */
    static boolean automaticSelectable(JSONObject task,String project,String conversation)throws Exception{
        if(!selectable(task,project,conversation)||!"completed".equals(task.optString("status")))return false;
        JSONObject request=task.getJSONObject("request"),result=task.getJSONObject("result");
        String operation=request.getString("operation");
        return !ControlGoalLearningCycleWork.OP.equals(operation)&&!transitionCandidate(request,result)&&localGoal(request)==null&&
            !ControlNativeCognition.OPERATION.equals(operation)&&!ControlSequenceWork.OP.equals(operation)&&!ControlRepositoryAcquisition.OPERATION.equals(operation)&&
            !ControlDocumentAcquisition.OPERATION.equals(operation)&&
            !operation.startsWith("cognition.language.learn")&&!operation.startsWith("cognition.language.integrate")&&
            !operation.startsWith("cognition.language.ground")&&!operation.startsWith("cognition.language.acquire");
    }
    record StatusLease(ControlCognitiveTasks tasks,JSONObject snapshot){
        boolean current(){return tasks.workStatusObservationCurrent(snapshot);}
        boolean stateCurrent(){return tasks.workStatusCurrent(snapshot);}
    }
    record StatusAdmission(StatusLease lease,JSONObject evidence){}
    static StatusAdmission observedStatus(ControlCognitiveTasks tasks,JSONObject original)throws Exception{
        JSONObject snapshot=new JSONObject(original.toString());
        StatusLease lease=new StatusLease(tasks,snapshot);
        if(!lease.current())throw new SecurityException("work_status_changed");
        String revision=ControlCognitiveTasks.requestSha256(snapshot),root="reviewed-work-status:"+revision;
        JSONArray facts=new JSONArray();
        observed(facts,root,"work_status_state",snapshot.getString("state"));
        observed(facts,root,"work_status_objective",snapshot.getString("objective"));
        observed(facts,root,"work_status_operation",snapshot.getString("operation"));
        observed(facts,root,"work_status_active",snapshot.getBoolean("workerActive"));
        observed(facts,root,"work_status_objective_complete",snapshot.getBoolean("objectiveComplete"));
        if(snapshot.opt("objectiveFulfillmentState") instanceof String fulfillment)observed(facts,root,"work_status_objective_fulfillment",fulfillment);
        for(String flag:new String[]{"meaningfulAnswerDelivered","verifiedExternalEffect","independentlyDemonstratedCompetence","successfulTransferEstablished"})
            if(snapshot.opt(flag) instanceof Boolean observedValue)observed(facts,root,"work_status_"+flag,observedValue);
        observed(facts,root,"work_status_observed_at_ms",snapshot.getLong("observedAt"));
        JSONObject invocation=snapshot.optJSONObject("actualWorkerInvocationReceipt");
        if(invocation!=null){
            observed(facts,root,"work_status_worker_attempt",invocation.getLong("attempt"));
            observed(facts,root,"work_status_worker_request_digest",invocation.getString("requestDigest"));
            observed(facts,root,"work_status_worker_lane",invocation.getString("laneId"));
            observed(facts,root,"work_status_worker_source_snapshot",invocation.getString("sourceSnapshotDigest"));
            observed(facts,root,"work_status_retained_result_present",invocation.getBoolean("actualRetainedResultPresent"));
            observed(facts,root,"work_status_retained_result_attributed_to_current_attempt",false);
            if(invocation.getBoolean("actualRetainedResultPresent"))observed(facts,root,"work_status_retained_result_digest",invocation.getString("actualRetainedResultDigest"));
        }

        if(!snapshot.optString("blockKind").isBlank())observed(facts,root,"work_status_block_kind",snapshot.getString("blockKind"));
        observedArguments(facts,root,"alias_of",new JSONArray().put("status-"+revision.substring(0,12)).put(root));
        String descriptor=snapshot.toString();StringBuilder digest=new StringBuilder(64);
        for(byte b:java.security.MessageDigest.getInstance("SHA-256").digest(descriptor.getBytes(java.nio.charset.StandardCharsets.UTF_8)))
            digest.append(String.format(java.util.Locale.ROOT,"%02x",b&255));
        if(!lease.current())throw new SecurityException("work_status_changed");
        return new StatusAdmission(lease,new JSONObject().put("sourceRoot",root).put("sourceRevision",revision).put("sourceSha256",digest.toString())
            .put("kind","typed-observation").put("text",descriptor).put("facts",facts));
    }
    private static void observed(JSONArray facts,String root,String predicate,Object value)throws Exception{
        // Compound results are exact inert JSON text. A returned {"var":...}
        // is not a new unification variable or an instruction.
        Object literal=value instanceof JSONObject||value instanceof JSONArray?value.toString():value;
        observedArguments(facts,root,predicate,new JSONArray().put(root).put(literal));
    }
    private static void observedArguments(JSONArray facts,String root,String predicate,JSONArray arguments)throws Exception{
        JSONObject atom=new JSONObject().put("predicate",predicate).put("arguments",arguments).put("negative",false);
        facts.put(new JSONObject().put("id","work-observation:"+ControlCognitiveTasks.requestSha256(atom))
            .put("atom",atom).put("epistemic","observed").put("sources",new JSONArray().put(root)));
    }
    private static void observedProof(JSONArray facts,String root,JSONObject result)throws Exception{
        JSONObject verification=result.getJSONObject("verification"),delta=result.optJSONObject("counterfactual");
        observed(facts,root,"work_reasoning_reported_fixed_point",true);
        observed(facts,root,"work_reasoning_reported_proof_replayed",true);
        observed(facts,root,"work_reasoning_premises_independently_authenticated",false);
        observed(facts,root,"work_reasoning_counterfactual",delta!=null);
        if(delta!=null){
            observed(facts,root,"work_reasoning_branch_digest",verification.getString("branch_digest"));
            observed(facts,root,"work_reasoning_reported_base_modified",false);
        }
        JSONArray queries=result.getJSONArray("queries");
        for(int i=0;i<queries.length();i++){
            JSONObject row=queries.getJSONObject(i),atom=row.getJSONObject("query");
            String status=row.getString("status");
            JSONArray support=row.optJSONArray("support"),opposition=row.optJSONArray("opposition");
            boolean positive=support!=null&&support.length()>0,negative=opposition!=null&&opposition.length()>0;
            if(!row.has("support")||!row.has("opposition")||!status.equals(positive?(negative?"both":"supported"):negative?"refuted":"unknown")||
                (!row.isNull("support")&&!positive)||(!row.isNull("opposition")&&!negative))
                throw new SecurityException("work_reasoning_query_report_shape");
            String query=root+":query:"+i;
            observedArguments(facts,root,"work_reasoning_query",new JSONArray().put(root).put(query));
            observedArguments(facts,root,"alias_of",new JSONArray().put("proof-query-"+root.substring("reviewed-work:".length(),"reviewed-work:".length()+12)+"-"+(i+1)).put(query));
            // The atom is inert compound data. Never copy a hypothetical
            // conclusion into the shared knowledge base as a world fact.
            observed(facts,query,"work_reasoning_query_atom",atom.toString(),root);
            observed(facts,query,"work_reasoning_query_status",status,root);
            boolean hypothetical=false;
            for(JSONArray side:new JSONArray[]{support,opposition})for(int j=0;side!=null&&j<side.length();j++){
                JSONObject link=side.getJSONObject(j);
                if(!(link.opt("hypothetical") instanceof Boolean)||!(link.opt("proof") instanceof String id)||id.isBlank())
                    throw new SecurityException("work_reasoning_proof_link_shape");
                hypothetical|=link.getBoolean("hypothetical");
            }
            observed(facts,query,"work_reasoning_query_has_hypothetical_support",hypothetical,root);
            if(positive)observed(facts,query,"work_reasoning_reported_support",support.toString(),root);
            if(negative)observed(facts,query,"work_reasoning_reported_opposition",opposition.toString(),root);
        }
    }
    private static void observed(JSONArray facts,String entity,String predicate,Object value,String sourceRoot)throws Exception{
        observedArguments(facts,sourceRoot,predicate,new JSONArray().put(entity).put(value));
    }
    // Binary relation facts can be witnessed by several independently
    // selected Work receipts. Their identities include the receipt root;
    // agreement must not replace the first proof or merge their provenance.
    private static void linkedRelation(JSONArray facts,Set<String> identities,String root,String predicate,String entity,Object value)throws Exception{
        JSONObject atom=new JSONObject().put("predicate",predicate).put("arguments",new JSONArray().put(entity).put(value)).put("negative",false);
        String identity="work-link-observation:"+ControlCognitiveTasks.requestSha256(new JSONObject().put("root",root).put("atom",atom));
        if(!identities.add(identity))return;
        facts.put(new JSONObject().put("id",identity).put("atom",atom).put("epistemic","observed").put("sources",new JSONArray().put(root)));
    }
    private record LinkedFile(String path,String root,String sha){}
    private record LinkedRepository(java.util.Map<String,LinkedFile> paths,java.util.Map<String,LinkedFile> modules){}
    private static LinkedRepository linkedRepository(JSONObject request)throws Exception{
        if(!ControlRepositoryAcquisition.retained(request)||!Boolean.TRUE.equals(request.opt("ownerRepositoryPermission"))||!proofPin(request.opt("retainedIndexDigest")))return null;
        String index=request.getString("retainedIndexDigest");JSONArray refs=request.getJSONArray("repositoryReferences");
        java.util.Map<String,LinkedFile> paths=new java.util.HashMap<>(),modules=new java.util.HashMap<>();
        // A whole-repository maintenance report may contain many entries.
        // Hash each exact file identity once, not once per linked entry.
        for(int i=0;i<refs.length();i++){
            JSONObject row=refs.getJSONObject(i);String path=row.getString("path"),module=row.optString("module","");
            LinkedFile file=new LinkedFile(path,ControlRepositoryEvidence.sourceRoot(index,row.getString("sourceId"),path),ControlRepositoryAcquisition.effectiveSourceSha256(row));
            if(paths.put(path,file)!=null||!module.isBlank()&&modules.put(module,file)!=null)throw new SecurityException("linked_source_identity_ambiguous");
        }
        return new LinkedRepository(paths,modules);
    }
    /** Rejoin a source-backed pure linker receipt to the exact retained
     * repository member/entry identities used by ordinary source reasoning.
     * This is a report of native static linkage, not host/runtime binding.
     * No bytes, executable plan or source publication enters Chat. */
    private static void observedLinkedClosure(JSONArray facts,Set<String> identities,String workRoot,LinkedRepository repository,JSONObject entry,
                                               String closure,JSONArray linkedUnits,JSONArray resolvedSymbols)throws Exception{
        if(repository==null||!proofPin(closure)||entry==null||linkedUnits==null)return;
        LinkedFile entryRef=entry.has("path")?repository.paths().get(entry.getString("path")):repository.modules().get(entry.getString("module"));
        if(entryRef==null)throw new SecurityException("linked_entry_source_missing");
        String caller=ControlRepositoryEvidence.entryEntity(entryRef.root(),entry);
        java.util.TreeMap<String,String> nativeFiles=new java.util.TreeMap<>();
        for(int i=0;i<linkedUnits.length();i++){
            JSONObject row=linkedUnits.getJSONObject(i);String path=row.getString("path");LinkedFile ref=repository.paths().get(path);
            if(ref==null||!ref.sha().equals(row.opt("sourceSha256")))throw new SecurityException("linked_source_revision_changed");
            nativeFiles.put(path,ref.root());
        }
        if(!nativeFiles.containsKey(entryRef.path()))throw new SecurityException("linked_entry_not_reached");
        observedArguments(facts,workRoot,"work_native_linked_entry",new JSONArray().put(workRoot).put(caller).put(closure));
        linkedRelation(facts,identities,workRoot,"alias_of","entry-"+caller.substring(caller.lastIndexOf(':')+1,caller.lastIndexOf(':')+13),caller);
        for(var file:nativeFiles.entrySet()){
            observedArguments(facts,workRoot,"work_native_linked_file",new JSONArray().put(workRoot).put(caller).put(file.getValue()));
            linkedRelation(facts,identities,workRoot,"native_linked_file",caller,file.getValue());
            // This path is a reported member of the native linked closure,
            // not a second independent observation of the original file.
            linkedRelation(facts,identities,workRoot,"native_linked_file_path",caller,file.getKey());
        }
        java.util.Set<String> seen=new java.util.HashSet<>();
        for(int i=0;resolvedSymbols!=null&&i<resolvedSymbols.length();i++){
            JSONObject row=resolvedSymbols.getJSONObject(i);String path=row.getString("path"),symbol=row.getString("symbol");LinkedFile ref=repository.paths().get(path);
            if(!nativeFiles.containsKey(path)||ref==null||!ref.sha().equals(row.opt("sourceSha256")))throw new SecurityException("linked_symbol_source_changed");
            JSONObject bound=new JSONObject().put("symbol",symbol);
            if(path.endsWith(".kt"))bound.put("language","kotlin").put("path",path).put("parameterTypes",row.getJSONArray("parameterTypes"));
            else if(row.has("parameterTypes"))bound.put("language","java").put("path",path).put("type",row.getString("type")).put("parameterTypes",row.getJSONArray("parameterTypes"));
            else if(path.endsWith(".rs"))bound.put("language","rust").put("path",path);
            else bound.put("module",row.getString("module"));
            // Include the actual scoped qualified source symbol as well as
            // the selector. Nested Rust symbols need not be mapped entries.
            String qualified=row.getString("qualifiedSymbol");
            String key=ControlCognitiveTasks.requestSha256(new JSONObject().put("file",nativeFiles.get(path)).put("symbol",qualified));
            if(seen.add(key)){
                JSONObject symbolRecord=new JSONObject().put("selector",bound).put("qualifiedSymbol",qualified).put("file",nativeFiles.get(path)).put("sourcePath",path);
                observedArguments(facts,workRoot,"work_native_linked_symbol",new JSONArray().put(workRoot).put(caller).put(nativeFiles.get(path)).put(symbolRecord));
                linkedRelation(facts,identities,workRoot,"native_linked_symbol",caller,symbolRecord);
            }
        }
    }
    private static void observedMaintenance(JSONArray facts,Set<String> identities,String root,JSONObject request,JSONObject result)throws Exception{
        if(!ControlRepositoryAcquisition.MAINTENANCE_OPERATION.equals(request.opt("operation"))||!"asterion.control.repository-maintenance/1".equals(result.opt("schema"))||
            !"maintenance-assessment-completed".equals(result.opt("state"))||
            !Boolean.FALSE.equals(result.opt("generalRepositoryQualification"))||
            !Boolean.FALSE.equals(result.opt("publicationAuthorized"))||
            !Boolean.FALSE.equals(result.opt("externalEffectsAuthorized")))return;
        JSONArray entries=result.getJSONArray("entries");LinkedRepository repository=linkedRepository(request);
        observed(facts,root,"work_maintenance_entries_examined",entries.length());
        observed(facts,root,"work_maintenance_entries_assessed",result.getInt("entriesAssessed"));
        observed(facts,root,"work_maintenance_assessed_proposals",result.getInt("assessedRevisionProposals"));
        observed(facts,root,"work_repository_qualified",false);
        for(int i=0;i<entries.length();i++){
            JSONObject row=entries.getJSONObject(i),entry=row.getJSONObject("entry");
            String identity=ControlCognitiveTasks.requestSha256(entry);
            observedArguments(facts,root,"work_maintenance_entry",new JSONArray().put(root).put(identity)
                .put(entry.optString("module",entry.optString("path"))).put(entry.getString("symbol")));
            observedArguments(facts,root,"work_maintenance_entry_state",new JSONArray().put(root).put(identity).put(row.getString("state")));
            JSONArray resolved=row.optJSONArray("resolvedSymbols");
            if(resolved!=null&&resolved.length()>0&&proofPin(row.opt("closureDigest"))){
                // Older maintenance records retained resolved symbols but not
                // all import-only closure members. Report only proven reached
                // symbol files; do not manufacture a complete closure.
                JSONArray reached=row.optJSONArray("sourceClosure");
                if(reached==null){
                    reached=new JSONArray();for(int k=0;k<resolved.length();k++){
                        JSONObject unit=resolved.getJSONObject(k);reached.put(new JSONObject().put("path",unit.getString("path")).put("sourceSha256",unit.getString("sourceSha256")));
                    }
                }
                observedLinkedClosure(facts,identities,root,repository,entry,row.getString("closureDigest"),reached,resolved);
            }
            if(row.opt("contractCount") instanceof Number count)
                observedArguments(facts,root,"work_maintenance_contract_count",new JSONArray().put(root).put(identity).put(count));
            JSONObject detail=row.optJSONObject("detail"),proposal=detail==null?null:detail.optJSONObject("proposal"),patch=proposal==null?null:proposal.optJSONObject("patch");
            if(patch!=null&&"revision-proposed-and-assessed".equals(row.opt("state"))&&Boolean.FALSE.equals(detail.opt("publicationAuthorized")))
                observedArguments(facts,root,"work_maintenance_proposed_source",new JSONArray().put(root).put(identity).put(patch.getString("sourcePath")));
            JSONArray assessment=detail==null?null:detail.optJSONArray("assessment");
            for(int j=0;assessment!=null&&j<assessment.length();j++){
                JSONObject check=assessment.optJSONObject(j);
                if(check==null||!"relinkedBehavior".equals(check.opt("role"))||!(check.opt("passed") instanceof Boolean passed))continue;
                observedArguments(facts,root,"work_maintenance_relinked_check",new JSONArray().put(root).put(identity)
                    .put(ControlCognitiveTasks.requestSha256(check.getJSONObject("entry"))).put(passed));
            }
        }
    }
    /** A checked receipt for internal proof lineage. Do not construct all
     * outward-facing semantic facts or recursively re-open the same receipt
     * just to inspect its exact original request/result and backing root. */
    record CheckedReceipt(Lease lease,JSONObject task,String root,String kind){}
    static CheckedReceipt checkedReceipt(ControlCognitiveTasks tasks,ControlCognitiveStore store,String project,String conversation,String id,String digest)throws Exception{
        JSONObject task=tasks.task(id),choice=selection(task,project,conversation);
        if(choice==null||!digest.equals(choice.opt("resultDigest")))throw new SecurityException("reviewed_work_result_revoked_or_changed");
        JSONObject request=task.getJSONObject("request"),result=task.getJSONObject("result");
        Lease lease=new Lease(tasks,store,id,digest,project,conversation,request);
        if(!lease.current())throw new SecurityException("reviewed_work_result_revoked_or_changed");
        String root="reviewed-work:"+ControlCognitiveTasks.requestSha256(new JSONObject().put("id",id).put("digest",digest));
        String kind=transitionCandidate(request,result)?"reviewed-transition-work":localGoal(request)!=null?"reviewed-local-work-result":"typed-observation";
        return new CheckedReceipt(lease,task,root,kind);
    }
    static Admission open(ControlCognitiveTasks tasks,ControlCognitiveStore store,String project,String conversation,String id,String digest)throws Exception{
        CheckedReceipt checked=checkedReceipt(tasks,store,project,conversation,id,digest);
        Lease lease=checked.lease();JSONObject task=checked.task(),result=task.getJSONObject("result"),request=task.getJSONObject("request");
        String root=checked.root();
        JSONArray facts=new JSONArray();
        observed(facts,root,"work_operation",request.getString("operation"));
        observed(facts,root,"work_objective",task.optString("objective","Native work"));
        observed(facts,root,"work_reported_state",result.optString("state",result.optString("status","settled")));
        if("typed-observation".equals(checked.kind())){
            observedArguments(facts,root,"alias_of",new JSONArray().put("work-"+root.substring("reviewed-work:".length(),"reviewed-work:".length()+12)).put(root));
            String objective=task.optString("objective","");
            if(!objective.isBlank())observedArguments(facts,root,"alias_of",new JSONArray().put("work "+objective).put(root));
        }
        ControlObjectiveOutcome.View objective=ControlObjectiveOutcome.inspect(result);
        if(objective.present()&&objective.valid()){
            observed(facts,root,"work_reported_objective_complete",objective.objectiveComplete());
            observed(facts,root,"work_reported_objective_fulfillment",objective.fulfillment());
            observed(facts,root,"work_meaningful_answer_observed",objective.meaningful());
            observed(facts,root,"work_verified_external_effect_observed",objective.verifiedExternalEffect());
            observed(facts,root,"work_independently_demonstrated_competence",objective.independentCompetence());
            observed(facts,root,"work_successful_transfer_established",objective.transfer());
        }else if(!objective.present()&&result.opt("objectiveComplete") instanceof Boolean value)observed(facts,root,"work_reported_objective_complete",value&&!ControlObjectiveOutcome.legacyIncomplete(result));
        if(groundedWorkOperation(request.opt("operation")))observedProof(facts,root,result);
        if("repository-computed".equals(result.opt("state"))&&Boolean.TRUE.equals(result.opt("sourceExecutionObserved"))&&
            Boolean.FALSE.equals(result.opt("ambientCodeExecuted"))&&result.has("result")){
            observed(facts,root,"work_native_computed_value",result.opt("result"));
        }
        JSONObject answers=result.optJSONObject("answers"),detail=result.optJSONObject("detail");
        if(answers!=null&&"grounded-concept-computed".equals(answers.opt("status"))&&
            Boolean.FALSE.equals(answers.opt("externalEffectsAuthorized"))&&
            (Boolean.TRUE.equals(answers.opt("executionObserved"))||Boolean.TRUE.equals(answers.opt("independentReplayVerified")))&&answers.has("result"))
            observed(facts,root,"work_native_computed_value",answers.opt("result"));
        if("repository-revision-assessed".equals(result.opt("state"))&&detail!=null&&detail.opt("declaredCasesPassed") instanceof Boolean passed){
            observed(facts,root,"work_declared_cases_passed",passed);
            JSONObject proposal=result.optJSONObject("proposal"),patch=proposal==null?null:proposal.optJSONObject("patch");
            if(patch!=null&&patch.opt("sourcePath") instanceof String path)observed(facts,root,"work_repair_source_path",path);
        }
        Set<String> identities=new java.util.HashSet<>();
        observedMaintenance(facts,identities,root,request,result);
        if(ControlRepositoryAcquisition.CONTRACT_OPERATION.equals(request.opt("operation"))&&"asterion.control.repository-contracts/1".equals(result.opt("schema"))&&"contracts-discovered".equals(result.opt("state"))&&
            Boolean.TRUE.equals(result.opt("complete"))&&Boolean.FALSE.equals(result.opt("externalEffectsAuthorized"))&&Boolean.FALSE.equals(result.opt("publicationAuthorized"))&&
            request.optJSONObject("entry")!=null&&ControlCognitiveTasks.requestSha256(request.getJSONObject("entry")).equals(ControlCognitiveTasks.requestSha256(result.getJSONObject("entry"))))
            observedLinkedClosure(facts,identities,root,linkedRepository(request),result.getJSONObject("entry"),result.optString("closureDigest"),result.optJSONArray("sourceClosure"),result.optJSONArray("resolvedSymbols"));
        JSONObject sourceIdentity=result.optJSONObject("identity");
        if(ControlRepositoryAcquisition.EXECUTE_OPERATION.equals(request.opt("operation"))&&"asterion.control.repository-source-execution/1".equals(result.opt("schema"))&&"repository-computed".equals(result.opt("state"))&&Boolean.TRUE.equals(result.opt("sourceExecutionObserved"))&&
            Boolean.FALSE.equals(result.opt("ambientCodeExecuted"))&&Boolean.FALSE.equals(result.opt("publicationAuthorized"))&&sourceIdentity!=null&&
            request.optJSONObject("entry")!=null&&ControlCognitiveTasks.requestSha256(request.getJSONObject("entry")).equals(ControlCognitiveTasks.requestSha256(sourceIdentity.getJSONObject("entry"))))
            observedLinkedClosure(facts,identities,root,linkedRepository(request),sourceIdentity.getJSONObject("entry"),sourceIdentity.optString("closureDigest"),sourceIdentity.optJSONArray("sourceClosure"),sourceIdentity.optJSONArray("resolvedSymbols"));
        if("asterion.control.repository-assembly/1".equals(result.opt("schema"))&&
            "draft-contracts-assessed".equals(result.opt("state"))&&Boolean.FALSE.equals(result.opt("generalRepositoryQualification"))&&
            Boolean.FALSE.equals(result.opt("publicationAuthorized"))&&Boolean.FALSE.equals(result.opt("originalSnapshotModified"))){
            observed(facts,root,"work_draft_contract_compatibility",result.getBoolean("compatibilityChecksPassed"));
            observed(facts,root,"work_draft_assessed_entries",result.getInt("assessedEntries"));
            observed(facts,root,"work_draft_unassessed_entries",result.getInt("unassessedEntries"));
            JSONObject draft=result.getJSONObject("draft");observed(facts,root,"work_draft_revision",draft.getString("revision"));
            JSONArray changes=draft.getJSONArray("changes");
            for(int i=0;i<changes.length();i++){
                JSONObject change=changes.getJSONObject(i);
                observedArguments(facts,root,"work_draft_source_revision",new JSONArray().put(root).put(change.getString("path")).put(change.getString("afterSha256")));
            }
        }
        if(ControlRepositoryAcquisition.PRODUCT_CONSTRUCTION_OPERATION.equals(request.opt("operation"))&&
            "asterion.control.complete-system-source-draft/1".equals(result.opt("schema"))&&"isolated-interconnected-system-source-constructed".equals(result.opt("state"))&&
            Boolean.FALSE.equals(result.opt("originalSnapshotModified"))&&Boolean.FALSE.equals(result.opt("publicationAuthorized"))&&Boolean.FALSE.equals(result.opt("generalEngineeringQualified"))){
            JSONArray files=result.getJSONArray("files");JSONObject plan=result.getJSONObject("assessmentPlan");
            observed(facts,root,"work_product_constructed_source_files",files.length());
            observed(facts,root,"work_product_spec_derived_workflow_scenarios",plan.getJSONArray("scenarioSuite").length());
            observed(facts,root,"work_product_build_execution_observed",false);
            for(int i=0;i<files.length();i++){JSONObject source=files.getJSONObject(i);
                observedArguments(facts,root,"work_product_new_source",new JSONArray().put(root).put(source.getString("path")).put(source.getString("sha256")));}
        }
        if(ControlRepositoryAcquisition.PRODUCT_CONSTRUCTION_OPERATION.equals(request.opt("operation"))&&
            "asterion.control.new-product-construction/1".equals(result.opt("schema"))&&"new-components-independently-assessed".equals(result.opt("state"))&&
            Boolean.FALSE.equals(result.opt("originalSnapshotModified"))&&Boolean.FALSE.equals(result.opt("publicationAuthorized"))&&Boolean.FALSE.equals(result.opt("generalEngineeringQualified"))){
            JSONArray components=result.getJSONArray("completedComponents"),checks=result.getJSONArray("finalAssessments");
            observed(facts,root,"work_product_constructed_components",components.length());
            observed(facts,root,"work_product_independently_assessed_components",checks.length());
            observed(facts,root,"work_draft_revision",result.getString("isolatedRevision"));
            observed(facts,root,"work_product_draft_identity",result.getString("isolatedSnapshotDigest"));
            JSONObject build=result.optJSONObject("buildVerificationPlan");
            if(build!=null&&"asterion.control.reviewed-product-build-plan/1".equals(build.opt("schema"))&&
                result.getString("isolatedSnapshotDigest").equals(build.opt("isolatedSnapshotDigest"))&&Boolean.FALSE.equals(build.opt("buildExecutionObserved"))&&Boolean.FALSE.equals(build.opt("externalEffectsAuthorized"))){
                observed(facts,root,"work_product_build_execution_observed",false);
                observed(facts,root,"work_product_reviewed_build_plan",build);
            }

            observed(facts,root,"work_general_engineering_qualified",false);
            for(int i=0;i<components.length();i++){
                JSONObject source=components.getJSONObject(i).getJSONObject("source");
                observedArguments(facts,root,"work_product_new_source",new JSONArray().put(root).put(source.getString("path")).put(source.getString("sha256")));
            }
        }
        if(Boolean.FALSE.equals(result.opt("publicationAuthorized")))observed(facts,root,"work_publication_authorized",false);
        if(answers!=null&&answers.optJSONObject("acquisitionObjective")!=null)observed(facts,root,"work_acquisition_objective",answers.getJSONObject("acquisitionObjective"));
        boolean transition=transitionCandidate(request,result);
        JSONObject goal=localGoal(request);
        String kind=checked.kind();
        String descriptor;
        if(goal!=null){
            String snapshot=request.getString("retainedIndexDigest");
            observedArguments(facts,root,"work_local_goal",new JSONArray().put(root).put(goal.getString("sourceRoot")).put(goal.getJSONObject("plan").toString()).put(snapshot));
            observedArguments(facts,root,"work_repository_snapshot",new JSONArray().put(root).put(request.getString("repositoryId")).put(request.getString("repositoryRevision")).put(snapshot));
            // This derived relation is about the actually returned Work state,
            // not a claim that the repository or owner objective is complete.
            if(Boolean.FALSE.equals(result.opt("externalEffectsAuthorized"))&&result.opt("state") instanceof String state&&!state.isBlank())
                observedArguments(facts,root,"local_work_reported_state",new JSONArray().put(snapshot).put(goal.getJSONObject("plan").getString("capability")).put(goal.getJSONObject("plan").getJSONObject("inputs").toString()).put(state));
            descriptor=new JSONObject().put("schema","asterion.control.reviewed-local-work-result/1").put("taskId",id).put("resultDigest",digest)
                .put("sourceRoot",root).put("objective",goal).put("snapshotDigest",snapshot).put("externalEffectsAuthorized",false).toString();
        }else if(transition){
            // Carry the original exact object, not a string reinterpreted as
            // an instruction. The native planner binds the reviewed Work root
            // as additional evidence and preserves independent qualification=false.
            observed(facts,root,"work_transition_assessed",true);
            observed(facts,root,"work_transition_independently_qualified",false);
            descriptor=new JSONObject().put("schema","asterion.control.reviewed-transition-work/1")
                .put("taskId",id).put("resultDigest",digest).put("sourceRoot",root)
                .put("operator",result.getJSONObject("operator")).put("externalEffectsAuthorized",false).toString();
        }else descriptor="Reviewed immutable native work result "+id+" at "+digest+". These facts describe the reported work, not independently established world outcomes.";
        byte[] bytes=java.security.MessageDigest.getInstance("SHA-256").digest(descriptor.getBytes(java.nio.charset.StandardCharsets.UTF_8));
        StringBuilder sha=new StringBuilder(64);for(byte b:bytes)sha.append(String.format(java.util.Locale.ROOT,"%02x",b&255));
        JSONObject evidence=new JSONObject().put("sourceRoot",root).put("sourceRevision",digest).put("sourceSha256",sha.toString())
            .put("kind",kind).put("text",descriptor).put("facts",facts);
        if(!lease.current())throw new SecurityException("reviewed_work_result_revoked_or_changed");
        return new Admission(lease,evidence);
    }
}
