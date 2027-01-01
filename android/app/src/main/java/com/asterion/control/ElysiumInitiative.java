package com.asterion.control;

import org.json.JSONArray;
import org.json.JSONObject;

import java.util.ArrayList;
import java.util.HashMap;
import java.util.Comparator;
import java.util.Set;
import java.util.TreeSet;

/** Propose review of a settled, actual cognitive outcome. This is presentation,
 * not authorization to run an action, accept a model, or publish a revision. */
final class ElysiumInitiative {
    private ElysiumInitiative(){}
    static boolean visible(JSONObject task){
        if(task==null||"revoked".equals(task.opt("operation")))return false;
        for(String flag:new String[]{"deletionPending","withheld","redacted","deleted","hidden","revoked"})
            if(task.has(flag)&&!Boolean.FALSE.equals(task.opt(flag)))return false;
        return true;
    }
    private static boolean settled(JSONObject row){
        return visible(row)&&Set.of("blocked","completed").contains(row.optString("status"))
            &&row.optString("requestedControl","").isEmpty()
            &&!row.optBoolean("continuationPending",false)&&!row.optBoolean("cognitiveContinuationPending",false)
            &&row.optString("operation","").startsWith("cognition.");
    }
    private record Candidate(int index,String id,long created,int priority,long updated,String title,String detail,JSONObject result){}
    record Proposal(int index,String id,long created,String digest,String title,String detail,JSONObject linkedWork){
        Proposal(int index,String id,long created,String digest,String title,String detail){this(index,id,created,digest,title,detail,null);}
        boolean current(JSONObject snapshot){
            if(snapshot==null||snapshot.has("error"))return false;
            JSONArray rows=snapshot.optJSONArray("tasks");
            JSONObject row=rows==null?null:rows.optJSONObject(index);
            if(!settled(row)||!id.equals(row.opt("id"))||created!=row.optLong("createdAt",-1))return false;
            int matches=0;
            for(int i=0;i<rows.length();i++){JSONObject other=rows.optJSONObject(i);if(other!=null&&id.equals(other.opt("id")))matches++;}
            if(matches!=1)return false;
            Candidate candidate=candidate(index,row);
            if(candidate==null||!title.equals(candidate.title))return false;
            try{return digest.equals(ControlCognitiveTasks.requestSha256(candidate.result))&&(linkedWork==null||currentDependencyPath(snapshot,id,linkedWork));}
            catch(Exception unavailable){return false;}
        }
        /** The Work list may reorder between actual owner review and the
         * opened workspace. Rebind only one surviving exact original task,
         * never infer the chosen result from its old row position. */
        Proposal rebind(JSONObject snapshot){
            if(snapshot==null||snapshot.has("error"))return null;JSONArray rows=snapshot.optJSONArray("tasks");int found=-1;
            for(int i=0;rows!=null&&i<rows.length();i++){JSONObject row=rows.optJSONObject(i);if(row==null||!id.equals(row.opt("id")))continue;if(found>=0)return null;found=i;}
            if(found<0)return null;Proposal exact=new Proposal(found,id,created,digest,title,detail,linkedWork);
            return exact.current(snapshot)?exact:null;
        }
        JSONObject reviewed(JSONObject prior)throws Exception{
            JSONObject copy=prior==null?new JSONObject():new JSONObject(prior.toString());
            return copy.put(id,digest);
        }
    }
    private static Candidate candidate(int index,JSONObject row){
        if(!settled(row)||!(row.opt("id") instanceof String id)||!id.matches("[A-Za-z0-9._:-]{1,200}"))return null;
        long created=row.optLong("createdAt",-1),updated=row.optLong("updatedAt",-1);
        if(created<=0||updated<created)return null;
        JSONObject result=row.optJSONObject("result");
        if(result==null||!Boolean.TRUE.equals(result.opt("ok"))||
            result.has("hostRejectedResult")&&!Boolean.FALSE.equals(result.opt("hostRejectedResult")))return null;
        String operation=row.optString("operation"),state=result.optString("state"),title,detail;
        JSONObject assessment=result.optJSONObject("detail"),answers=result.optJSONObject("answers"),
            gap=answers==null?null:answers.optJSONObject("evidenceGap"),acquisition=answers==null?null:answers.optJSONObject("acquisitionObjective"),plans=result.optJSONObject("capabilityPlans");
        ControlObjectiveOutcome.View unified=ControlObjectiveOutcome.inspect(result);
        if(unified.present()&&!unified.valid())return null;
        ControlReviewedGoalOutcome.State outcome=ControlReviewedGoalOutcome.classify(result);
        if(unified.present()){
            if(unified.suspended()||"deleted".equals(unified.fulfillment()))return null;
            String extent=unified.fulfilled()+" of "+unified.required()+" required original obligations have an established result.";
            if(unified.objectiveComplete()){
                title="Your original Work objective is fulfilled";
                detail=extent+" Review the exact source outcome; owner satisfaction and independent capability qualification are separate.";
            }else if(unified.awaitingAction()){
                title="Your original Work objective awaits review";
                detail=extent+" Any result requiring action still needs its separate authorization; no new action is authorized by this suggestion.";
            }else if(unified.partiallyAnswered()){
                title="I have a partial result for your original Work";
                detail=extent+" Review the established evidence and the remaining original requirement.";
            }else{
                title="Your original Work objective remains unresolved";
                detail=extent+" The exact outstanding requirements and their current evidence are available for review.";
            }
        }else if(outcome==ControlReviewedGoalOutcome.State.ESTABLISHED){
            title="A candidate solved your original objective";
            detail="The native model candidate independently replayed the exact typed goal. It is ready to review, not automatically activated.";
        }else if(outcome==ControlReviewedGoalOutcome.State.UNESTABLISHED){
            if(row.has("reviewedGoalContinuationChild"))return null;
            title="The original objective still needs evidence";
            detail="The actual source acquisition and renewed goal search are recorded. The result remains unresolved; no model was activated.";
        }else if("asterion.control.self-upgrade-worker-assessment/1".equals(result.opt("schema"))&&
            Boolean.TRUE.equals(result.opt("exactPairedWorkerReceiptRevalidated"))&&Boolean.FALSE.equals(result.opt("productionKernelActivated"))){
            if("actual_self_upgrade_candidate_needs_revision".equals(state)){
                title="An actual self-evolution candidate needs further work";
                detail="The independently observed worker outcome has unresolved compiler, behavior, state-continuity or module-coverage evidence. I can investigate the original failed scope and propose an exact successor without altering installed Control.";
            }else if(Boolean.TRUE.equals(result.opt("allCandidateConfiguredGatesPassed"))){
                title="The configured independent source upgrade gates passed";
                detail="The actual candidate and original behavior were compared. No production activation is established; review the exact evidence and remaining qualification.";
            }else return null;
        }else if(result.optJSONObject("selfSourceEvolutionTransaction")!=null&&Boolean.TRUE.equals(result.opt("actualOriginalBuiltSourceRevalidated"))&&
            Boolean.FALSE.equals(result.opt("productionKernelActivated"))&&Boolean.FALSE.equals(result.opt("originalBuiltSourceModified"))){
            title="A reversible intelligence source improvement is ready";
            detail="I derived an isolated candidate from the actual original built source. Independent behavior, compiler and continuity evidence remain separate before any upgrade.";
        }else if("asterion.control.whole-project-original-goal/1".equals(result.opt("schema"))&&Boolean.TRUE.equals(result.opt("exactReviewedOriginalSourcesStillLive"))&&
            result.optJSONArray("nativeEngineeringRouteResults")!=null&&Boolean.FALSE.equals(result.opt("actualWholeOriginalObjectiveFulfillmentEstablished"))&&Boolean.FALSE.equals(result.opt("publicationAuthorized"))){
            JSONArray routes=result.optJSONArray("nativeEngineeringRouteResults");boolean candidate=result.optJSONObject("selectedGeneratedPackage")!=null;
            for(int i=0;i<routes.length();i++){JSONObject nested=routes.optJSONObject(i)==null?null:routes.optJSONObject(i).optJSONObject("result");candidate|=nested!=null&&(nested.optJSONObject("actualSourceTransaction")!=null||nested.optJSONObject("isolatedSourceTransaction")!=null||nested.optJSONArray("generatedFiles")!=null&&nested.optJSONArray("generatedFiles").length()>0);}
            if(candidate){title="Original software project source is ready for independent verification";detail="The original objective has a source candidate, not an installed application. I can freeze and review its exact compiler and separately authored behavior evidence.";}
            else{title="I found unresolved parts of your original software objective";detail="The original requirements, source structure and missing mechanisms remain distinct. Review the unresolved requirements rather than treating an incomplete architecture as finished.";
                JSONArray proposals=Boolean.TRUE.equals(result.opt("hostOriginalRequirementGraphRevalidated"))?result.optJSONArray("nextOriginalMechanismAcquisitionProposals"):null;
                if(proposals!=null&&proposals.length()>0){JSONObject first=proposals.optJSONObject(0);JSONArray predicates=first==null?null:first.optJSONArray("originalPredicates");java.util.List<String> names=new java.util.ArrayList<>();
                    for(int i=0;predicates!=null&&i<predicates.length()&&names.size()<4;i++){JSONObject predicateRow=predicates.optJSONObject(i);String term=predicateRow==null?"":predicateRow.optString("originalPredicate");if(!term.isBlank()&&term.length()<=80&&!names.contains(term))names.add(term);}
                    if(!names.isEmpty()&&Boolean.TRUE.equals(first.opt("sourceRequirementsOnly"))&&Boolean.FALSE.equals(first.opt("externalEffectsAuthorized")))detail="I derived "+proposals.length()+" candidate mechanism groups from the original objective. A useful next investigation is the group containing "+String.join(", ",names)+". Its exact roles and behavior still need independent evidence; no implementation or execution is implied.";
                }
            }
        }else if(Boolean.TRUE.equals(result.opt("hostWholeGoalLearningStudySourcePartitionsRevalidated"))&&Boolean.FALSE.equals(result.opt("externalEffectsAuthorized"))&&result.optJSONArray("actualOriginalGoalReplanningHistory")!=null){
            if("unified-goal-learning-study-qualified".equals(state)&&Boolean.TRUE.equals(result.opt("wholeGoalSourceDisjointAssessmentPassed"))&&Boolean.TRUE.equals(result.opt("actualOriginalGoalExecutionEstablished"))){
                title="I learned a missing capability and solved the selected local goal";
                detail="The actual original inputs ran after separate source-disjoint evaluation of the resulting workflow. Review the observed result and retain the reusable competence only if appropriate.";
            }else{
                title="I found a remaining gap while learning for your objective";
                detail="The original goal, actual source acquisition, replanning history and independent assessment remain available. I cannot yet establish that the complete original goal was solved.";
            }
        }else if(Boolean.TRUE.equals(result.opt("hostCrossProjectOriginRevalidated"))&&Boolean.FALSE.equals(result.opt("externalEffectsAuthorized"))&&result.optJSONObject("crossProjectOriginLease")!=null){
            if(ControlProjectCompetence.supportsRetention(result)){
                title="A capability transferred to a different project on fresh evidence";
                detail="I used a previous reviewed method with new original destination sources and separate evaluation. The new method is not automatically activated; review the destination evidence.";
            }else{
                title="The previous capability does not yet resolve the new project";
                detail="I compared its original mechanism with fresh destination sources. Review the unresolved role correspondence or evaluation results before reusing the method.";
            }
        }else if(ControlProjectCompetence.supportsRetention(result)&&Boolean.FALSE.equals(result.opt("externalEffectsAuthorized"))){
            title="A reusable project capability is ready to review";
            detail="The original source or independently assessed computation can be retained as a live project capability. Future invocations require new inputs or fresh original evidence, not copied prior results.";
        }else if("cognition.engineering.repository.repair_workflow".equals(operation)&&"repository-revision-assessed".equals(state)&&
            assessment!=null&&Boolean.TRUE.equals(assessment.opt("declaredCasesPassed"))&&Boolean.FALSE.equals(result.opt("publicationAuthorized"))){
            title="A source repair is ready to review";detail="The retained candidate passed its supplied native checks. It has not been published or fully qualified.";
        }else if("cognition.engineering.interface.invent".equals(operation)&&"native-lifecycle-interface-source-proposed".equals(state)&&
            "asterion.control.lifecycle-interface-source/1".equals(result.opt("schema"))&&Boolean.TRUE.equals(result.opt("complete"))&&
            Boolean.FALSE.equals(result.opt("publicationAuthorized"))&&Boolean.FALSE.equals(result.opt("externalEffectsAuthorized"))&&result.optJSONObject("interfacePlan")!=null){
            title="I constructed a background Android application source candidate";
            detail="The interface follows the original lifecycle and its effect bindings. Compilation, actual Android rendering and independent product qualification remain separate.";
        }else if("cognition.engineering.interface.invent".equals(operation)&&"native-interactive-source-proposed".equals(state)&&
            "asterion.control.interface-invention/1".equals(result.opt("schema"))&&Boolean.TRUE.equals(result.opt("complete"))&&
            Boolean.FALSE.equals(result.opt("publicationAuthorized"))&&result.optJSONObject("interfacePlan")!=null){
            title="I constructed an interactive application source candidate";
            detail="The interface follows the original information structure, with generated local mechanism and asynchronous worker. Actual rendering and device qualification remain outstanding.";
        }else if("cognition.engineering.mechanism.invent".equals(operation)&&"native-replica-algebra-source-proposed".equals(state)&&
            "asterion.control.replica-algebra-invention/1".equals(result.opt("schema"))&&Boolean.TRUE.equals(result.opt("complete"))&&
            Boolean.FALSE.equals(result.opt("publicationAuthorized"))&&Boolean.FALSE.equals(result.opt("externalEffectsAuthorized"))&&result.optJSONObject("androidCandidate")!=null){
            title="I constructed a causal synchronization workspace";
            detail="The native engine derived replica conflict obligations, compared executable algebra candidates and emitted connected host and Android sources. Actual network execution, device use and final product qualification remain separate.";
        }else if("cognition.engineering.mechanism.invent".equals(operation)&&"native-indexed-catalog-source-proposed".equals(state)&&
            "asterion.control.index-mechanism-invention/1".equals(result.opt("schema"))&&Boolean.TRUE.equals(result.opt("complete"))&&
            Boolean.FALSE.equals(result.opt("publicationAuthorized"))&&Boolean.FALSE.equals(result.opt("externalEffectsAuthorized"))&&result.optJSONObject("androidCandidate")!=null){
            title="I constructed a searchable record system";
            detail="The native engine derived the original record structure, compared query strategies, and emitted connected host and Android sources. Actual independent application execution and final acceptance remain separate.";
        }else if("cognition.engineering.mechanism.invent".equals(operation)&&"native-incremental-graph-source-proposed".equals(state)&&
            "asterion.control.graph-recurrence-invention/1".equals(result.opt("schema"))&&Boolean.FALSE.equals(result.opt("publicationAuthorized"))){
            title="I constructed an incremental dependency computation source candidate";
            detail=result.optJSONObject("interfaceCandidate")!=null
                ?"The derived recurrence and original field bindings now include a topology workspace and isolated Android source. Actual compilation, interactive rendering and deployment remain separate."
                :"The recurrence and field bindings were derived from the original objective. Actual deployment and independent graph behavior checks remain separate.";
        }else if("cognition.engineering.mechanism.invent".equals(operation)&&"native-lifecycle-source-proposed".equals(state)&&
            "asterion.control.lifecycle-invention/1".equals(result.opt("schema"))&&Boolean.TRUE.equals(result.opt("complete"))&&
            Boolean.FALSE.equals(result.opt("publicationAuthorized"))&&result.optJSONArray("generatedFiles")!=null){
            title="I constructed a durable event-lifecycle source candidate";
            detail="The native engine derived the original state graph and generated an isolated state machine and background worker source; compiled deployment and independent quality checks remain separate.";
        }else if(("cognition.engineering.mechanism.invent".equals(operation)||ControlRepositoryAcquisition.SOURCE_MECHANISM_OPERATION.equals(operation))&&"constraint-derived-mechanism-source-proposed".equals(state)&&
            "asterion.control.mechanism-invention/1".equals(result.opt("schema"))&&Boolean.TRUE.equals(result.opt("complete"))&&
            Boolean.FALSE.equals(result.opt("publicationAuthorized"))&&result.optJSONArray("generatedFiles")!=null){
            title="I constructed a new computational mechanism";
            detail="The native engine compared generated strategies and checked the selected mechanism on prospective cases. Cross-language source is ready; independently authored host and application-quality assessment remain separate.";
        }else if(ControlRepositoryAcquisition.OBJECTIVE_REPAIR_OPERATION.equals(operation)&&"compiler-guided-source-candidate-compiled".equals(state)&&
            "asterion.control.compiler-feedback-continuation/1".equals(result.opt("schema"))&&Boolean.FALSE.equals(result.opt("publicationAuthorized"))&&
            Boolean.TRUE.equals(result.opt("hostCompilerObservationVerifiedAgainstExactCandidatePins"))){
            title="The isolated source candidate passed the compiler recheck";
            detail="The observed host compiler result matches the exact candidate bytes and original dependency artifacts. Independent behavior and publication remain separate.";
        }else if(ControlRepositoryAcquisition.OBJECTIVE_REPAIR_OPERATION.equals(operation)&&"compiler-guided-source-candidate".equals(state)&&
            "asterion.control.compiler-feedback-source-candidate/1".equals(result.opt("schema"))&&Boolean.FALSE.equals(result.opt("publicationAuthorized"))&&
            Boolean.FALSE.equals(result.opt("candidateCompilerReexecutionObserved"))){
            title="I constructed a candidate source correction from compiler feedback";
            detail="The candidate follows the observed dependency signatures and source diagnostics. It has not been applied or independently recompiled yet.";
        }else if(ControlRepositoryAcquisition.OBJECTIVE_REPAIR_OPERATION.equals(operation)&&ControlRepositoryAcquisition.productionCandidateQualification(result)){
            title="I constructed a reviewable source repair from original production behavior";
            detail="The native candidate reopens its exact original source contracts. The replacement bytes are available for the independently authorized host compiler and behavioral evaluation; no original source was changed.";
        }else if(ControlRepositoryAcquisition.OBJECTIVE_REPAIR_OPERATION.equals(operation)&&"objective-compiler-exception-frontier-proposed".equals(state)&&
            "asterion.control.original-exception-boundary-frontier/1".equals(result.opt("schema"))&&Boolean.TRUE.equals(result.opt("complete"))&&
            Boolean.FALSE.equals(result.opt("publicationAuthorized"))&&Boolean.FALSE.equals(result.opt("externalEffectsAuthorized"))&&
            Boolean.FALSE.equals(result.opt("originalSnapshotModified"))&&result.optJSONObject("plan")!=null&&Boolean.FALSE.equals(result.optJSONObject("plan").opt("candidateCompileOrExecutionObserved"))){
            title="I constructed exception-boundary source alternatives";
            detail="The native engine traced the reported behavior through original reachable calls and constructed prospective repairs. Actual interpreter observations and independent full package evaluation remain separate.";
        }else if(ControlRepositoryAcquisition.OBJECTIVE_REPAIR_OPERATION.equals(operation)&&"objective-compiler-behavioral-frontier-proposed".equals(state)&&
            "asterion.control.original-behavioral-compiler-frontier/1".equals(result.opt("schema"))&&Boolean.TRUE.equals(result.opt("complete"))&&
            Boolean.FALSE.equals(result.opt("publicationAuthorized"))&&Boolean.FALSE.equals(result.opt("externalEffectsAuthorized"))&&
            Boolean.FALSE.equals(result.opt("originalSnapshotModified"))&&result.optJSONObject("plan")!=null&&Boolean.FALSE.equals(result.optJSONObject("plan").opt("candidateCompileOrExecutionObserved"))){
            title="I constructed source alternatives from the reported behavior";
            detail="The original issue suggests an inconsistency beyond the pure source interpreter. I derived candidate guards and behavior probes. An authorized compiler host and independent outcome evidence are still required.";
        }else if(ControlRepositoryAcquisition.OBJECTIVE_REPAIR_OPERATION.equals(operation)&&"objective-derived-isolated-repair-proposed".equals(state)&&
            "asterion.control.objective-source-repair/1".equals(result.opt("schema"))&&Boolean.TRUE.equals(result.opt("complete"))&&
            Boolean.FALSE.equals(result.opt("independentSourceEvaluationEstablished"))&&Boolean.FALSE.equals(result.opt("originalSnapshotModified"))&&
            Boolean.FALSE.equals(result.opt("publicationAuthorized"))&&result.optJSONObject("candidate")!=null&&result.optJSONObject("detail")!=null){
            title="I constructed a candidate correction";
            detail=result.optJSONObject("entryDiscovery")!=null?
                "The native engine located relevant original source and matched prospective objective cases after re-linkage. It still needs independent validation; no original files changed.":
                "The isolated source was re-linked and matched prospective objective cases, including dependent behavior. It still needs independent validation; no original files changed.";
        }else if(ControlRepositoryAcquisition.PROBE_OPERATION.equals(operation)&&"source-probes-observed".equals(state)&&
            "asterion.control.original-source-behavior-probes/1".equals(result.opt("schema"))&&Boolean.TRUE.equals(result.opt("complete"))&&
            Boolean.FALSE.equals(result.opt("observedOutputsEstablishIntendedCorrectness"))&&Boolean.FALSE.equals(result.opt("publicationAuthorized"))&&
            Boolean.FALSE.equals(result.opt("ambientCodeExecuted"))&&result.optJSONArray("sourceEntries")!=null){
            JSONArray entries=result.optJSONArray("sourceEntries");int unresolved=0;
            for(int i=0;i<entries.length();i++){JSONObject source=entries.optJSONObject(i);if(source==null||!"observed".equals(source.opt("status")))unresolved++;}
            int observations=result.optInt("originalComputationObservations",0);
            int contradictions=result.optInt("objectiveContradictions",0);
            if(contradictions>0&&"observed-contradiction-to-explicit-objective".equals(result.opt("objectiveAssessmentStatus"))){
                title="Original source behavior contradicts your objective";
                detail=contradictions+" observed input cases contradict explicit conditions in your original objective. The exact source and expected observations are available to review; no files have changed.";
            }else{
                title=observations>0?"I explored original repository behavior":"Original repository behavior remains unresolved";
                detail=observations+" source executions were observed across "+entries.length()+" functions; "+unresolved+" could not be explored. The original intent still needs evidence before a correctness claim.";
            }
        }else if(ControlRepositoryAcquisition.PRODUCT_CONSTRUCTION_OPERATION.equals(operation)&&"isolated-interconnected-system-source-constructed".equals(state)&&
            "asterion.control.complete-system-source-draft/1".equals(result.opt("schema"))&&Boolean.TRUE.equals(result.opt("complete"))&&
            Boolean.FALSE.equals(result.opt("publicationAuthorized"))&&Boolean.FALSE.equals(result.opt("originalSnapshotModified"))&&
            result.optJSONArray("files")!=null&&result.optJSONArray("files").length()>0){
            title="I constructed the isolated software project";
            detail=result.optJSONArray("files").length()+" source and build files are ready to inspect. Independent build and behavioral validation remain necessary before a release.";
        }else if(gap!=null&&"asterion.control.evidence-gap/1".equals(gap.opt("schema"))&&
            Boolean.FALSE.equals(gap.opt("observationEstablished"))&&Boolean.FALSE.equals(gap.opt("externalEffectsAuthorized"))){
            title="I found missing evidence";detail="An unresolved objective has a specific observation to investigate. No external search has been started.";
        }else if(acquisition!=null&&"asterion.control.grounded-goal-acquisition/1".equals(acquisition.opt("schema"))&&
            Boolean.TRUE.equals(acquisition.opt("exhaustedCurrentAcquiredMechanisms"))&&Boolean.FALSE.equals(acquisition.opt("externalEffectsAuthorized"))){
            title="A goal needs another mechanism";detail="The current acquired mechanisms did not establish the goal. The observed partial result and missing capabilities are available to review.";
        }else if(plans!=null&&Boolean.FALSE.equals(plans.opt("contextualMeaningIsAcquired"))&&
            plans.optJSONArray("contextualMeaningCandidates")!=null&&plans.optJSONArray("contextualMeaningCandidates").length()>0){
            title="A possible interpretation needs clarification";detail="Context supports possible readings, but their meaning has not been learned or accepted.";
        }else if(("cognition.induction.protocol_project".equals(operation)||"cognition.induction.protocol_project_revise".equals(operation))&&
            ControlCognitivePresentation.protocolProjectFiles(result)!=null){
            title="A learned workflow project is ready for source review";
            detail="Control generated local Android and browser source from the inferred protocol. No publication or external action was authorized.";
        }else if(("cognition.induction.protocol_infer".equals(operation)||"cognition.induction.protocol_refine".equals(operation))&&
            "asterion.control.owned-observed-protocol/1".equals(result.opt("schema"))&&"candidate".equals(state)&&
            Boolean.TRUE.equals(result.opt("originalObservedTransitionsReplayed"))&&Boolean.FALSE.equals(result.opt("independentAssessmentEstablished"))&&
            Boolean.FALSE.equals(result.opt("externalEffectsAuthorized"))&&result.optJSONObject("candidate")!=null){
            int states=result.optJSONObject("candidate").optInt("inferredStates",0);if(states<=0)return null;
            title="A new observed protocol is ready to review";
            detail="Control inferred "+states+" states and replayed the original observations. Independent assessment is still required; no action was authorized.";
        }else if("generalized-and-validated-on-supplied-evidence".equals(state)&&
            Boolean.TRUE.equals(result.opt("allMatchingBindingsChecked"))&&Boolean.FALSE.equals(result.opt("hostAuthorityGranted"))){
            title="A learned transition is ready to review";detail="The candidate matched its supplied independent evidence. It is not authorized to act.";
        }else if(result.optString("schema").startsWith("asterion.control.")&&!state.isEmpty()&&
            Boolean.FALSE.equals(result.opt("externalEffectsAuthorized"))&&result.opt("objectiveComplete") instanceof Boolean){
            // New native mechanisms need not add a per-operation Java card.
            // Their explicit observed completion state is the presentation
            // boundary; an unresolved objective is not automatically fulfilled.
            boolean complete=result.optBoolean("objectiveComplete");
            title=complete?"A native Work result is ready to review":"An unresolved Work objective is ready to review";
            detail=complete?"The native mechanism reports completion; an exact unified original-obligation outcome was not retained. Review the source evidence before treating the objective as fulfilled.":"Control retained the source evidence and unresolved result. Review what was observed and what still remains.";
        }else return null;
        return new Candidate(index,id,created,row.optInt("priority",0),updated,title,detail,result);
    }
    static Proposal select(JSONObject snapshot,JSONObject reviewed,boolean quiet){
        if(quiet||snapshot==null||snapshot.has("error"))return null;
        JSONArray tasks=snapshot.optJSONArray("tasks");
        if(tasks==null)return null;
        HashMap<String,Integer> ids=new HashMap<>();
        ArrayList<Candidate> candidates=new ArrayList<>();
        for(int i=0;i<tasks.length();i++){
            JSONObject row=tasks.optJSONObject(i);
            if(row!=null&&row.opt("id") instanceof String id)ids.merge(id,1,Integer::sum);
            Candidate candidate=candidate(i,row);if(candidate!=null)candidates.add(candidate);
        }
        candidates.sort(Comparator.comparingInt(Candidate::priority).reversed()
            .thenComparing(Comparator.comparingLong(Candidate::updated).reversed()).thenComparing(Candidate::id));
        for(Candidate candidate:candidates){
            if(ids.getOrDefault(candidate.id,0)!=1)continue;
            try{
                String digest=ControlCognitiveTasks.requestSha256(candidate.result);
                if(reviewed==null||!digest.equals(reviewed.opt(candidate.id)))
                    return new Proposal(candidate.index,candidate.id,candidate.created,digest,candidate.title,candidate.detail);
            }catch(Exception invalid){/* A result without a verifiable identity is not a suggestion. */}
        }
        return null;
    }
    @FunctionalInterface interface NativeSelector {JSONObject select(JSONObject request)throws Exception;}
    static String project(JSONObject task){JSONObject request=task.optJSONObject("request");return request==null?"General":request.optString("project","General");}
    /** The native agenda ranks exact currently visible Work dependencies, not
     * inferred relationships between superficially similar objective labels. */
    private static JSONObject graphNode(JSONObject row)throws Exception{
        if(!visible(row)||!Set.of("queued","running","paused","blocked","completed").contains(row.optString("status")))return null;
        String id=row.optString("id"),project=project(row),objective=row.optString("objective","");JSONObject request=row.optJSONObject("request");
        if(request!=null&&request.opt("objective") instanceof String original&&!original.isBlank())objective=original;
        if(id.isBlank()||id.length()>200||project.isBlank()||project.length()>200||objective.isBlank())return null;
        TreeSet<String> deps=new TreeSet<>();JSONArray declared=row.optJSONArray("dependencies"),evidence=request==null?null:request.optJSONArray("hostEvidenceTaskDependencies");
        for(JSONArray source:new JSONArray[]{declared,evidence})for(int i=0;source!=null&&i<source.length();i++){
            Object v=source.opt(i);if(!(v instanceof String dep)||dep.isBlank()||dep.length()>200)return null;deps.add(dep);
        }
        JSONObject descriptor=new JSONObject().put("id",id).put("project",project).put("objective",objective).put("status",row.getString("status"))
            .put("priority",row.optLong("priority",0)).put("prerequisites",new JSONArray(deps));
        // Bound to the current source identity + exact relevant graph fields.
        String pin=ControlCognitiveTasks.requestSha256(new JSONObject(descriptor.toString()).put("createdAt",row.optLong("createdAt",-1)).put("updatedAt",row.optLong("updatedAt",-1)));
        return descriptor.put("digest",pin);
    }
    private static JSONArray workGraph(JSONArray tasks)throws Exception{
        JSONArray graph=new JSONArray();HashMap<String,Integer> counts=new HashMap<>();
        for(int i=0;i<tasks.length();i++){JSONObject row=tasks.optJSONObject(i);if(row!=null)counts.merge(row.optString("id"),1,Integer::sum);}
        long available=Math.max(0,Runtime.getRuntime().maxMemory()-(Runtime.getRuntime().totalMemory()-Runtime.getRuntime().freeMemory()));long budget=available/12L,used=0;
        for(int i=0;i<tasks.length();i++){JSONObject node=graphNode(tasks.optJSONObject(i));if(node==null||counts.getOrDefault(node.getString("id"),0)!=1)continue;
            long bytes=8L*node.toString().length();if(bytes>budget-used)continue;used+=bytes;graph.put(node);
        }return graph;
    }
    /** Revalidate the actual marginal-readiness witness against the current
     * authorized graph before its explanation can be presented or reused. */
    private static boolean currentReadinessProof(JSONObject snapshot,String origin,JSONObject proof)throws Exception{
        if(proof==null||!origin.equals(proof.optString("assumedOnlySelectedTaskBecomesComplete"))||!Boolean.FALSE.equals(proof.opt("actualTaskSuccessOrActionAuthorized")))return false;
        JSONArray graph=workGraph(snapshot.getJSONArray("tasks"));HashMap<String,JSONObject> byId=new HashMap<>();
        for(int i=0;i<graph.length();i++){JSONObject n=graph.getJSONObject(i);byId.put(n.getString("id"),n);}
        if(!byId.containsKey(origin))return false;
        JSONArray potential=proof.optJSONArray("conditionallyPotentialDownstreamTaskIds"), immediate=proof.optJSONArray("immediatelyEligibleDependentTaskIds"), unresolved=proof.optJSONArray("otherUnresolvedExactPrerequisites");
        if(potential==null||immediate==null||unresolved==null)return false;
        Set<String> potentialIds=new java.util.HashSet<>();Set<String> qualifiedImmediate=new java.util.HashSet<>();
        for(int i=0;i<potential.length();i++){JSONObject exact=potential.getJSONObject(i),n=byId.get(exact.optString("taskId"));if(n==null||!potentialIds.add(n.getString("id"))||!n.getString("digest").equals(exact.optString("taskDigest"))||!n.getString("objective").equals(exact.optString("originalObjective"))||"completed".equals(n.optString("status")))return false;}
        for(int i=0;i<immediate.length();i++){String id=immediate.getString(i);JSONObject n=byId.get(id);if(n==null||!potentialIds.contains(id)||!qualifiedImmediate.add(id))return false;JSONArray deps=n.getJSONArray("prerequisites");boolean linked=false;
            for(int j=0;j<deps.length();j++){String dep=deps.getString(j);if(origin.equals(dep)){linked=true;continue;}JSONObject prerequisite=byId.get(dep);if(prerequisite==null||!"completed".equals(prerequisite.optString("status")))return false;}
            if(!linked)return false;
        }
        for(int i=0;i<unresolved.length();i++){JSONObject exact=unresolved.getJSONObject(i);JSONObject n=byId.get(exact.getString("actualPrerequisiteTaskId"));
            if(n==null){if(!"not-present-in-reviewed-work-graph".equals(exact.optString("actualPrerequisiteStatus")))return false;}
            else if("completed".equals(n.optString("status"))||!n.getString("status").equals(exact.optString("actualPrerequisiteStatus"))||!n.getString("digest").equals(exact.optString("actualPrerequisiteTaskDigest")))return false;
        }return true;
    }
    private static boolean currentDependencyPath(JSONObject snapshot,String origin,JSONObject link)throws Exception{
        JSONArray path=link.optJSONArray("exactDependencyPath");if(path==null||path.length()<2||!origin.equals(path.getJSONObject(0).optString("taskId"))||!Boolean.FALSE.equals(link.opt("objectiveFulfillmentEstablished")))return false;
        JSONArray rows=workGraph(snapshot.getJSONArray("tasks"));HashMap<String,JSONObject> byId=new HashMap<>();for(int i=0;i<rows.length();i++){JSONObject r=rows.getJSONObject(i);byId.put(r.getString("id"),r);}
        JSONObject prior=null;Set<String> seen=new java.util.HashSet<>();
        for(int i=0;i<path.length();i++){
            JSONObject pin=path.getJSONObject(i),node=byId.get(pin.getString("taskId"));if(node==null||!seen.add(node.getString("id"))||!node.getString("digest").equals(pin.optString("taskDigest")))return false;
            if(prior!=null){JSONArray deps=node.getJSONArray("prerequisites");boolean found=false;for(int j=0;j<deps.length();j++)if(prior.getString("id").equals(deps.getString(j)))found=true;if(!found)return false;}
            prior=node;
        }
        return (link.optJSONObject("actualSourceDependencyReadinessReasoning")==null||currentReadinessProof(snapshot,origin,link.optJSONObject("actualSourceDependencyReadinessReasoning")))&&prior!=null&&!"completed".equals(prior.optString("status"))&&prior.getString("objective").equals(link.optString("objective"))&&prior.getString("project").equals(link.optString("project"))&&prior.getString("status").equals(link.optString("status"))&&prior.getLong("priority")==link.optLong("priority",Long.MIN_VALUE);
    }
    /** Exact, current ordinary native outcome and its original meaning
     * obligations. No topic labels invented by presentation. The native
     * selector derives role-shape similarity from this already validated
     * source; only that abstract similarity can affect review preference.
     * Raw source content is never included in the eventual suggestion. */
    private static String semanticScope(JSONObject result,String resultDigest)throws Exception{
        ControlObjectiveOutcome.View view=ControlObjectiveOutcome.inspect(result);
        if(!view.present()||!view.valid()||"deleted".equals(view.processing()))return null;
        JSONObject nativeResult=ControlObjectiveOutcome.interaction(result),outcome=nativeResult.optJSONObject("hostObjectiveOutcome");
        if(outcome==null)outcome=nativeResult.optJSONObject("objectiveOutcome");if(outcome==null)return null;
        JSONArray original=outcome.getJSONArray("obligations"),rows=new JSONArray();
        for(int i=0;i<original.length();i++){
            JSONObject row=original.getJSONObject(i),meaning=row.optJSONObject("meaning");
            JSONObject structural=new JSONObject();
            if(meaning!=null){
                // Preserve original typed native roles and operators, but do
                // not transport raw entity strings, prose or literal values
                // as learned owner preference across project scopes.
                for(String property:new String[]{"act","originalPredicate","parentRelation","directiveMorphology","negativeDirectiveSignal","meaningEstablished","actualStructuralMeaningEstablished"}){
                    Object value=meaning.opt(property);if(value instanceof String||value instanceof Boolean)structural.put(property,value);
                }
                JSONArray roles=meaning.optJSONArray("originalArgumentRoles"),roleRows=new JSONArray();
                for(int j=0;roles!=null&&j<roles.length();j++){
                    JSONObject r=roles.optJSONObject(j);if(r==null)continue;JSONObject role=new JSONObject();
                    for(String key:new String[]{"role","dependentRole","partOfSpeech","parentRelation"})if(r.opt(key) instanceof String value)role.put(key,value);
                    if(role.length()>0)roleRows.put(role);
                }
                if(roleRows.length()>0)structural.put("originalArgumentRoles",roleRows);
                JSONArray atoms=meaning.optJSONArray("atoms"),atomRows=new JSONArray();
                for(int j=0;atoms!=null&&j<atoms.length();j++){
                    JSONObject atom=atoms.optJSONObject(j);if(atom==null||!(atom.opt("predicate") instanceof String predicate)||!(atom.opt("negative") instanceof Boolean negative))continue;
                    JSONArray args=atom.optJSONArray("arguments");if(args==null)continue;JSONArray shapes=new JSONArray();HashMap<String,Integer> variables=new HashMap<>();
                    for(int k=0;k<args.length();k++){Object arg=args.opt(k);String shape=arg instanceof String?"entity":arg instanceof Number?"number":arg instanceof Boolean?"boolean":arg instanceof JSONArray?"sequence":arg instanceof JSONObject?"structured":"unknown";
                        if(arg instanceof JSONObject v&&v.opt("var") instanceof String variable)shape="variable:"+variables.computeIfAbsent(variable,ignored->variables.size());
                        shapes.put(shape);
                    }atomRows.put(new JSONObject().put("predicate",predicate).put("negative",negative).put("argumentRoleShapes",shapes));
                }
                if(atomRows.length()>0)structural.put("actualNativeAtomRoleShapes",atomRows);
            }
            rows.put(new JSONObject().put("id",row.getString("id")).put("originalSpan",row.getJSONArray("originalSpan")).put("originalClauseSha256",row.getString("originalClauseSha256"))
                .put("required",row.getBoolean("required")).put("state",row.getString("state")).put("kind",row.optString("kind","unresolved-original-role")).put("meaning",structural));
        }
        return new JSONObject().put("schema","asterion.control.reviewed-semantic-work-initiative-scope/1").put("actualResultDigest",resultDigest)
            .put("actualOriginalOutcomeSha256",ControlCognitiveTasks.requestSha256(outcome)).put("actualOriginalOwnerTextSha256",outcome.getString("originalTextSha256"))
            .put("processing",view.processing()).put("answerState",view.answerState()).put("fulfillment",view.fulfillment()).put("effect",view.effect()).put("qualification",view.qualification())
            .put("actualRequiredObligations",view.required()).put("actualFulfilledObligations",view.fulfilled()).put("actualOriginalObligations",rows)
            .put("actualOnlyNativeOutcomeRoleShapes",true).put("externalEffectsAuthorized",false).toString();
    }
    private static void attachSemanticScope(JSONObject descriptor,String encoded)throws Exception{
        if(encoded==null)return;
        descriptor.put("semanticScopeEncoded",encoded).put("semanticScopeSha256",NexusLibraryProtocol.hash(encoded.getBytes(java.nio.charset.StandardCharsets.UTF_8)));
    }
    /** All actual current candidate descriptors and all surviving explicit
     * owner review observations enter one shared native deliberation. No
     * separate Java preference decision or new action authorization. */
    static Proposal selectAdaptive(JSONObject snapshot,JSONObject reviewed,boolean quiet,NativeSelector nativeSelector){
        if(quiet||snapshot==null||snapshot.has("error")||nativeSelector==null)return null;
        JSONArray tasks=snapshot.optJSONArray("tasks");if(tasks==null)return null;
        try{
            HashMap<String,Integer> ids=new HashMap<>();
            for(int i=0;i<tasks.length();i++){JSONObject row=tasks.optJSONObject(i);if(row!=null&&row.opt("id") instanceof String id)ids.merge(id,1,Integer::sum);}
            JSONArray descriptors=new JSONArray();HashMap<Integer,Proposal> actual=new HashMap<>();
            HashMap<String,String> semanticScopes=new HashMap<>(),semanticResultPins=new HashMap<>();HashMap<String,Integer> semanticTaskIndices=new HashMap<>();
            long available=Math.max(0,Runtime.getRuntime().maxMemory()-(Runtime.getRuntime().totalMemory()-Runtime.getRuntime().freeMemory()));
            long semanticBudget=available/16,semanticUsed=0;
            for(int i=0;i<tasks.length();i++){JSONObject row=tasks.optJSONObject(i);Candidate candidate=candidate(i,row);if(candidate==null||ids.getOrDefault(candidate.id,0)!=1)continue;
                String digest=ControlCognitiveTasks.requestSha256(candidate.result),scope=semanticScope(candidate.result,digest);
                if(scope!=null){long bytes=8L*scope.length();if(bytes<=semanticBudget-semanticUsed){semanticUsed+=bytes;semanticScopes.put(candidate.id,scope);semanticResultPins.put(candidate.id,digest);semanticTaskIndices.put(candidate.id,i);}else scope=null;}
                if(reviewed!=null&&digest.equals(reviewed.opt(candidate.id)))continue;
                actual.put(i,new Proposal(i,candidate.id,candidate.created,digest,candidate.title,candidate.detail));
                JSONObject descriptor=new JSONObject().put("index",i).put("id",candidate.id).put("resultDigest",digest)
                    .put("project",project(row)).put("operation",row.getString("operation")).put("status",row.getString("status"))
                    .put("priority",candidate.priority).put("createdMs",candidate.created).put("updatedMs",candidate.updated);
                attachSemanticScope(descriptor,scope);descriptors.put(descriptor);
            }
            if(actual.isEmpty())return null;
            JSONArray feedback=new JSONArray();JSONObject records=snapshot.optJSONObject("records");
            if(records!=null)for(var it=records.keys();it.hasNext();){String id=it.next();JSONObject row=records.optJSONObject(id);
                if(row==null||!"world".equals(row.optString("category"))||!"initiative_review_feedback".equals(row.optString("predicate"))
                    ||!"Elysium".equals(row.optString("subject"))||!"observation".equals(row.optString("epistemic"))||!row.optBoolean("active",true))continue;
                JSONObject value=row.optJSONObject("value");if(value==null||!(value.opt("opened") instanceof Boolean)||!row.optString("project").equals(value.optString("project")))continue;
                String taskId=value.getString("taskId"),resultPin=value.getString("resultDigest");
                JSONObject observation=new JSONObject().put("recordId",id).put("taskId",taskId).put("resultDigest",resultPin)
                    .put("project",value.getString("project")).put("operation",value.getString("operation"))
                    .put("status",value.getString("status")).put("opened",value.getBoolean("opened")).put("observedMs",row.getLong("created_ms"));
                if(resultPin.equals(semanticResultPins.get(taskId))){
                    JSONObject exactTask=tasks.optJSONObject(semanticTaskIndices.getOrDefault(taskId,-1));
                    // A stale feedback record cannot acquire newer semantics.
                    if(exactTask!=null&&project(exactTask).equals(value.getString("project"))&&exactTask.optString("operation").equals(value.getString("operation"))&&exactTask.optString("status").equals(value.getString("status")))
                        attachSemanticScope(observation,semanticScopes.get(taskId));
                }
                feedback.put(observation);
            }
            JSONObject value=nativeSelector.select(new JSONObject().put("operation","cognition.presence.initiative")
                .put("quiet",false).put("observedAtMs",snapshot.optLong("observed_at_ms",System.currentTimeMillis())).put("grant",new JSONObject().put("memoryBytes",Math.max(1L,Runtime.getRuntime().maxMemory()/4L)))
                .put("candidates",descriptors).put("feedback",feedback).put("activeWorkGraph",workGraph(tasks)));
            if(value==null||!"asterion.control.native-presence-initiative-deliberation/1".equals(value.optString("schema"))
                ||!Boolean.FALSE.equals(value.opt("externalEffectsAuthorized"))||!Boolean.TRUE.equals(value.opt("ownerPriorityPreserved")))return null;
            JSONObject selected=value.optJSONObject("proposal");if(selected==null||!Boolean.TRUE.equals(selected.opt("proposalOnly")))return null;
            Proposal proposal=actual.get(selected.getInt("index"));if(proposal==null||!proposal.id.equals(selected.optString("taskId"))
                ||!proposal.digest.equals(selected.optString("resultDigest"))||!proposal.current(snapshot))return null;
            JSONObject link=selected.optJSONObject("highestPriorityLinkedObjective");
            if(link!=null&&currentDependencyPath(snapshot,proposal.id,link)){
                String objective=link.getString("objective");if(objective.length()>180)objective=objective.substring(0,177)+"…";
                String detail=proposal.detail+" This result is linked by actual Work dependencies to your ongoing objective: "+objective;
                JSONObject linked=new JSONObject(link.toString()),readiness=selected.optJSONObject("actualSourceDependencyReadinessReasoning");
                if(readiness!=null&&currentReadinessProof(snapshot,proposal.id,readiness)){int immediate=readiness.getJSONArray("immediatelyEligibleDependentTaskIds").length(),unresolved=readiness.getJSONArray("otherUnresolvedExactPrerequisites").length();
                    if(immediate>0)detail+=" Resolving this could make "+immediate+" directly dependent "+(immediate==1?"task":"tasks")+" eligible to proceed.";
                    if(unresolved>0)detail+=" "+unresolved+" other prerequisite"+(unresolved==1?" remains":"s remain")+" unresolved in the current graph.";
                    linked.put("actualSourceDependencyReadinessReasoning",readiness);
                }
                proposal=new Proposal(proposal.index,proposal.id,proposal.created,proposal.digest,proposal.title,detail,linked);
            }
            return proposal;
        }catch(Exception unavailable){return null;}
    }

}
