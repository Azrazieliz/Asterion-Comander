package com.asterion.control;

import android.content.Context;
import org.json.*;
import java.util.LinkedHashSet;
import java.util.Set;
import java.util.ArrayList;
import java.util.Comparator;
import java.util.Collections;
import java.util.Locale;
import java.util.TreeMap;

/** Durable project-scope learning registry. A retained entry points to exact
 * qualified original Work, not another copy of source examples or authority.
 * Hydrate executable capsules only after live original source and Work
 * revalidation; ordinary conversation receives a transient catalog. */
final class ControlProjectCompetence {
    static final String PREDICATE="native_project_acquired_competence";
    static final String SCHEMA="asterion.control.project-retained-acquired-competence/1";
    static final String AUTH="asterion.control.owner-reviewed-project-competence-retention/1";
    static final String OP="cognition.integration.project_competence.retain_work";
    private ControlProjectCompetence(){}
    private static String pin(JSONObject x)throws Exception{return ControlCognitiveTasks.requestSha256(x);}
    private static boolean sha(String p){return p!=null&&p.matches("[a-f0-9]{64}");}
    private static boolean alias(String x){return x!=null&&x.matches("[a-z0-9][a-z0-9_-]{0,62}");}
    private record Origin(String task,String resultPin,String conversation,JSONObject artifact,String kind,String qualificationPin,
                          JSONArray sources,JSONArray workDependencies,JSONObject descriptor,String replacedBaselineDigest){}
    private static JSONArray unique(JSONArray a)throws Exception{
        LinkedHashSet<String> ids=new LinkedHashSet<>();
        if(a!=null)for(int i=0;i<a.length();i++){String x=a.getString(i);if(x.isBlank())throw new SecurityException("Exact original source identity required.");ids.add(x);}
        return new JSONArray(ids);
    }
    private static JSONArray dependencies(JSONObject req,JSONObject result,String name)throws Exception{
        LinkedHashSet<String> out=new LinkedHashSet<>();
        for(JSONObject row:new JSONObject[]{req,result}){
            JSONArray a=row.optJSONArray(name);if(a!=null)for(int i=0;i<a.length();i++)out.add(a.getString(i));
        }
        return new JSONArray(out);
    }
    private static void sourceCurrent(ControlCognitiveStore store,String project,JSONArray roots)throws Exception{
        LinkedHashSet<String> ids=new LinkedHashSet<>();for(int i=0;i<roots.length();i++)ids.add(roots.getString(i));
        JSONObject metadata=store.sourceMetadataFor(ids);
        for(String id:ids){
            JSONObject source=metadata.optJSONObject(id);
            if(source==null||!project.equals(source.optString("project"))||!source.optString("conversation_id","").isEmpty()||
                !java.util.Set.of("project","owner_decision").contains(source.optString("kind")))
                throw new SecurityException("Project competence needs current project-scope original source evidence; private conversation source content is not transferred.");
        }
    }
    /** A component may be independently established before a whole goal
     * resolves. Keep that actual qualification distinct: only an exact
     * source-disjoint component receipt from the original authenticated
     * study may be chosen, never a partial frontier or producer claim. */
    /** All original cohort members were frozen before actual VM execution. */
    private static LinkedHashSet<String> mappingRoots(JSONObject mapping,boolean evaluation)throws Exception{
        String singular=evaluation?"evaluationTable":"fitTable",plural=evaluation?"evaluationTables":"fitTables";
        JSONObject first=mapping.getJSONObject(singular);JSONArray tables=mapping.optJSONArray(plural);LinkedHashSet<String> roots=new LinkedHashSet<>();
        if(tables==null){roots.add(first.getString("sourceId"));return roots;}
        if(tables.length()==0||tables.length()>16||!Boolean.TRUE.equals(mapping.opt("exactCommonInterfaceMultipleOriginalSources"))||
            !Boolean.TRUE.equals(mapping.opt("sourceTableCohortFrozenBeforeOutcomeEvaluation"))||!pin(first).equals(pin(tables.getJSONObject(0))))
            throw new SecurityException("Exact frozen original source cohort changed.");
        for(int i=0;i<tables.length();i++){JSONObject table=tables.getJSONObject(i);String root=table.getString("sourceId");
            if(root.isBlank()||!sha(table.optString("sourceSha256"))||!sha(table.optString("scopeDigest"))||
                !((evaluation?"evaluation":"fit").equals(table.opt("partition")))||!roots.add(root))throw new SecurityException("Original source cohort member changed.");}
        return roots;
    }
    /** New ordinary portable goals retain source-disjoint protected evaluator
     * type evidence even when the observed contract did not widen. Original
     * held values stay in the reviewed Work, not the retained capsule. */
    private static boolean actualObservedGoalInterface(JSONObject acquisition,JSONObject body,JSONObject assessment,JSONObject mapping,JSONArray outcomes,Set<String> evaluationRoots)throws Exception{
        JSONArray stages=body.getJSONArray("stages");if(stages.length()!=1){for(int i=0;i<stages.length();i++)if(stages.getJSONObject(i).optJSONObject("actualIndependentObservedInterfaceExpansion")!=null)return false;return true;}JSONObject stage=stages.getJSONObject(0),expansion=stage.optJSONObject("actualIndependentObservedInterfaceExpansion");
        if(expansion==null)return true; // Older exact qualified Work remains valid.
        JSONObject proof=expansion.getJSONObject("body");JSONArray witnesses=proof.getJSONArray("actualIndependentRowWitnesses"),sourcePins=proof.getJSONArray("originalIndependentSourcePins");
        String role=Boolean.TRUE.equals(acquisition.opt("singleStateTransitionCompetence"))?"state":mapping.getString("fieldRole");
        if(!"asterion.control.independently-observed-goal-skill-interface/1".equals(proof.opt("schema"))||!sha(expansion.optString("digest"))||
            !stage.getString("programDigest").equals(proof.optString("actualFrozenWrappedProgramDigest"))||!assessment.getString("programDigest").equals(proof.optString("actualEvaluatedOriginalProgramDigest"))||!role.equals(proof.optString("actualOutputRecordRole"))||
            !assessment.getString("evidenceDigest").equals(proof.optString("actualIndependentEvidenceDigest"))||!assessment.getString("resultDigest").equals(proof.optString("actualIndependentAssessmentResultDigest"))||!assessment.getJSONObject("checkpoint").getString("digest").equals(proof.optString("actualIndependentEvaluatorCheckpointDigest"))||
            !(proof.opt("actualObservedInterfaceExpanded") instanceof Boolean)||!Boolean.FALSE.equals(proof.opt("heldLabelsUsedToConstructProgram"))||!Boolean.FALSE.equals(proof.opt("historicalHeldValuesRetained"))||!Boolean.FALSE.equals(proof.opt("externalEffectsAuthorized"))||witnesses.length()!=outcomes.length()||sourcePins.length()==0)return false;
        java.util.Map<String,JSONObject> tables=new java.util.LinkedHashMap<>();JSONArray cohort=mapping.optJSONArray("evaluationTables");if(cohort==null)cohort=new JSONArray().put(mapping.getJSONObject("evaluationTable"));
        for(int i=0;i<cohort.length();i++){JSONObject table=cohort.getJSONObject(i);if(tables.put(table.getString("sourceId"),table)!=null)return false;}
        Set<String> represented=new LinkedHashSet<>(),scopePins=new LinkedHashSet<>();JSONArray support=stage.getJSONArray("originalEvidenceSources");
        for(int i=0;i<sourcePins.length();i++){JSONObject source=sourcePins.getJSONObject(i);String root=source.getString("sourceId");JSONObject table=tables.get(root);
            if(table==null||!"independent-assessment".equals(source.opt("supportKind"))||!Boolean.TRUE.equals(source.opt("sourceSupportRequiresHostRevalidation"))||!table.getString("sourceSha256").equals(source.optString("sourceSha256"))||!table.getString("scopeDigest").equals(source.optString("sourceScopeDigest"))||!scopePins.add(pin(source)))return false;
            Set<String> declared=sourceWitnessPins(source.optJSONArray("originalIndependentWitnessSha256s")),original=sourceWitnessPins(table.optJSONArray("originalIndependentWitnessSha256s"));if(!declared.equals(original))return false;
            boolean found=false;for(int j=0;j<support.length();j++)if(pin(source).equals(pin(support.getJSONObject(j))))found=true;if(!found)return false;represented.add(root);
        }
        if(!represented.equals(evaluationRoots))return false;
        Set<String> inputs=new LinkedHashSet<>();for(int i=0;i<outcomes.length();i++){JSONObject result=outcomes.getJSONObject(i),row=witnesses.getJSONObject(i);
            if(!result.getString("observation").equals(row.optString("originalObservationId"))||!result.getString("sourceRoot").equals(row.optString("originalSourceId"))||!sha(row.optString("actualIndependentInputDigest"))||!sha(row.optString("actualIndependentOutputDigest"))||!sha(row.optString("actualOriginalNativeReceiptDigest"))||!inputs.add(row.getString("actualIndependentInputDigest")))return false;
        }
        return true;
    }
    private static Set<String> sourceWitnessPins(JSONArray rows)throws Exception{Set<String> pins=new LinkedHashSet<>();for(int i=0;rows!=null&&i<rows.length();i++){String p=rows.getString(i);if(!sha(p))throw new SecurityException("Original independently observed goal source witness changed.");pins.add(p);}return pins;}
    /** Cross-project study observes the same frozen origin graph on actual
     * independent destination cases. The new capsule stores only value-free
     * typed role and whole-input witnesses. Verify the exact original Work
     * rows, source scope and each stage receipt before durable retention. */
    private static boolean actualObservedTransferGraph(JSONObject result,JSONObject capsule)throws Exception{
        if(capsule==null)return false;JSONObject body=capsule.getJSONObject("body"),graph=body.optJSONObject("actualIndependentObservedGraphQualification");
        if(!Boolean.TRUE.equals(result.opt("actualIndependentlyObservedDestinationGraphContractEstablished")))return graph==null;
        if(graph==null||result.optJSONObject("actualIndependentObservedGraphQualification")==null||!pin(graph).equals(pin(result.getJSONObject("actualIndependentObservedGraphQualification"))))return false;
        JSONObject proof=graph.getJSONObject("body");JSONArray stages=body.getJSONArray("stages"),fit=result.getJSONArray("actualFreshDestinationStageReplays"),held=result.getJSONArray("actualIndependentOriginalOutcomeComparisons"),fitPins=proof.getJSONArray("originalDestinationFitExternalInputDigests"),heldPins=proof.getJSONArray("actualIndependentWholeExternalInputDigests"),sources=proof.getJSONArray("originalIndependentSourcePins");
        if(!"asterion.control.independently-observed-native-transfer-graph/1".equals(proof.opt("schema"))||!sha(graph.optString("digest"))||!sha(proof.optString("actualFrozenProgramGraphDigest"))||!sha(proof.optString("actualIndependentGraphOutcomeReceiptDigest"))||!result.getString("originArtifactDigest").equals(proof.optString("actualOriginCapabilityDigest"))||!result.getString("actualFrozenDestinationPreAssessmentCapsuleDigest").equals(proof.optString("actualFrozenDestinationPreAssessmentCapsuleDigest"))||
            !Boolean.TRUE.equals(proof.opt("actualWholeGraphOriginalOutcomeMatched"))||!Boolean.FALSE.equals(proof.opt("historicalSourceExampleValuesRetained"))||!Boolean.FALSE.equals(proof.opt("heldLabelsUsedToConstructProgram"))||!Boolean.FALSE.equals(proof.opt("externalEffectsAuthorized"))||fit.length()<2||held.length()<2||fit.length()!=fitPins.length()||held.length()!=heldPins.length())return false;
        Set<String> fitInputIds=sourceWitnessPins(fitPins),heldInputIds=sourceWitnessPins(heldPins),actualFit=new LinkedHashSet<>(),actualHeld=new LinkedHashSet<>();
        if(fitInputIds.size()!=fit.length()||heldInputIds.size()!=held.length()||!Collections.disjoint(fitInputIds,heldInputIds))return false;
        for(int i=0;i<fit.length();i++){JSONObject execution=fit.getJSONObject(i).getJSONObject("actualExecution");if(!"completed".equals(execution.opt("state"))||!result.getString("originArtifactDigest").equals(execution.optString("skillDigest"))||!actualFit.add(execution.getString("externalInputDigest")))return false;}
        if(!actualFit.equals(fitInputIds))return false;
        java.util.Map<String,JSONObject> selected=new java.util.LinkedHashMap<>();JSONArray selectedSources=result.getJSONArray("selectedDestinationOriginalSources");
        for(int i=0;i<selectedSources.length();i++){JSONObject source=selectedSources.getJSONObject(i);if("independent-assessment".equals(source.opt("partition"))&&selected.put(transferSourceKey(source),source)!=null)return false;}
        Set<String> declared=new LinkedHashSet<>(),observedScopes=new LinkedHashSet<>();for(int i=0;i<sources.length();i++){JSONObject source=sources.getJSONObject(i),original=selected.get(transferSourceKey(source));if(original==null||!"independent-assessment".equals(source.opt("supportKind"))||!Boolean.TRUE.equals(source.opt("sourceSupportRequiresHostRevalidation"))||!sourceWitnessPins(source.optJSONArray("originalIndependentWitnessSha256s")).equals(sourceWitnessPins(original.optJSONArray("originalIndependentWitnessSha256s")))||!declared.add(transferSourceKey(source)))return false;}
        if(!declared.equals(selected.keySet()))return false;
        for(int i=0;i<held.length();i++){JSONObject row=held.getJSONObject(i),original=row.getJSONObject("originalInputWitness");String input=row.getString("actualCompleteOriginalExternalInputDigest");String scope=transferSourceKey(original);
            if(!Boolean.TRUE.equals(row.opt("actualOriginalOutcomeMatched"))||!row.getString("actualOutputDigest").equals(row.optString("independentExpectedOutcomeDigest"))||!heldPins.getString(i).equals(input)||!actualHeld.add(input)||!declared.contains(scope))return false;observedScopes.add(scope);
            JSONArray stageReceipts=row.getJSONArray("actualNativeStageReceipts"),types=row.getJSONArray("actualIndependentObservedStageTypes");if(stageReceipts.length()!=stages.length()||types.length()!=stages.length())return false;
            for(int j=0;j<stages.length();j++){JSONObject stage=stages.getJSONObject(j),stageReceipt=stageReceipts.getJSONObject(j),type=types.getJSONObject(j),stageProof=stage.getJSONObject("actualIndependentObservedInterfaceExpansion").getJSONObject("body");
                JSONArray witnesses=stageProof.getJSONArray("actualIndependentRowWitnesses");if(!"asterion.control.independently-observed-transfer-skill-interface/1".equals(stageProof.opt("schema"))||!graph.getString("digest").equals(stageProof.optString("actualObservedGraphQualificationDigest"))||!proof.getString("actualIndependentGraphOutcomeReceiptDigest").equals(stageProof.optString("actualIndependentGraphOutcomeReceiptDigest"))||witnesses.length()!=held.length()||
                    !stage.getString("id").equals(stageProof.optString("actualOriginalStageId"))||!stage.getString("programDigest").equals(stageProof.optString("actualFrozenStageProgramDigest"))||!Boolean.FALSE.equals(stageProof.opt("individualStageIndependentlyQualified"))||!Boolean.TRUE.equals(stageProof.opt("wholeGraphOriginalOutcomeMatched"))||!Boolean.FALSE.equals(stageProof.opt("historicalHeldValuesRetained"))||!Boolean.FALSE.equals(stageProof.opt("heldLabelsUsedToConstructProgram")))return false;
                JSONObject witness=witnesses.getJSONObject(i);
                if(!stage.getString("id").equals(stageReceipt.optString("stageId"))||!stage.getString("programDigest").equals(stageReceipt.optString("programDigest"))||!stageReceipt.getString("inputDigest").equals(type.optString("actualIndependentInputDigest"))||!stageReceipt.getString("outputDigest").equals(type.optString("actualIndependentOutputDigest"))||!input.equals(witness.optString("actualCompleteOriginalExternalInputDigest"))||!original.getString("sourceId").equals(witness.optString("originalSourceId")))return false;
                JSONObject exact=new JSONObject(witness.toString());exact.remove("actualCompleteOriginalExternalInputDigest");exact.remove("originalSourceId");if(!pin(exact).equals(pin(type)))return false;
            }
        }
        return actualHeld.equals(heldInputIds)&&observedScopes.equals(declared);
    }
    private static String transferSourceKey(JSONObject source)throws Exception{return pin(new JSONObject().put("sourceId",source.getString("sourceId")).put("sourceSha256",source.getString("sourceSha256")).put("sourceScopeDigest",source.getString("sourceScopeDigest")));}
    private static boolean actualQualifiedAcquisition(JSONObject a)throws Exception{
        if(a==null)return false;
        JSONObject cap=a.getJSONObject("capsule"),body=cap.getJSONObject("body"),assessment=a.getJSONObject("independentAssessment"),construction=a.getJSONObject("constructionCandidate");
        if(!"acquired-source-derived-workflow-competence".equals(a.opt("state"))||!Boolean.TRUE.equals(a.opt("sourceDisjointEvaluationPassed"))||
            !Boolean.TRUE.equals(a.opt("requiresHostOriginalSourceAuthenticationBeforeRetention"))||!Boolean.FALSE.equals(a.opt("historicalEvaluationLabelsFedIntoConstruction"))||
            !Boolean.FALSE.equals(a.opt("externalEffectsAuthorized"))||!Boolean.FALSE.equals(a.opt("activationAuthorized"))||!Boolean.FALSE.equals(a.opt("publicationAuthorized"))||
            !"asterion.control.native-computation-skill/1".equals(body.opt("schema"))||!sha(cap.optString("digest"))||
            !sha(assessment.optString("evidenceDigest"))||!sha(assessment.optString("resultDigest"))||
            !"evaluated".equals(assessment.opt("state"))||!Boolean.TRUE.equals(assessment.opt("passed"))||!construction.getString("programDigest").equals(assessment.opt("programDigest")))return false;
        JSONArray outcomes=assessment.getJSONArray("results");if(outcomes.length()<2)return false;
        JSONObject mapping=a.getJSONObject("selectedMapping");LinkedHashSet<String> fitRoots=mappingRoots(mapping,false),evaluationRoots=mappingRoots(mapping,true);
        if(!Collections.disjoint(fitRoots,evaluationRoots))return false;LinkedHashSet<String> ids=new LinkedHashSet<>(),actualRoots=new LinkedHashSet<>();
        for(int j=0;j<outcomes.length();j++){JSONObject outcome=outcomes.getJSONObject(j);if(!Boolean.TRUE.equals(outcome.opt("passed"))||!"evaluation".equals(outcome.opt("partition"))||!evaluationRoots.contains(outcome.optString("sourceRoot"))||!ids.add(outcome.getString("observation")))return false;actualRoots.add(outcome.getString("sourceRoot"));}
        return actualRoots.equals(evaluationRoots)&&actualObservedGoalInterface(a,body,assessment,mapping,outcomes,evaluationRoots);
    }
    private static JSONArray qualifiedStudyComponents(JSONObject full,JSONObject result){
        JSONArray selected=new JSONArray(),primary=result.optJSONArray("actualSourceDerivedCompetenceAcquisitions"),auxiliary=result.optJSONArray("actualSourceDerivedTransitionCompetenceAcquisitions");
        if(primary==null||primary.length()>3||auxiliary!=null&&auxiliary.length()>3||!Boolean.TRUE.equals(full.opt("hostWholeGoalLearningStudySourcePartitionsRevalidated"))||
            !Boolean.TRUE.equals(full.opt("hostOriginalCompetenceSourcesRevalidated"))||!Boolean.TRUE.equals(full.opt("complete"))||
            !Boolean.FALSE.equals(full.opt("externalEffectsAuthorized"))||!Boolean.FALSE.equals(result.opt("activationAuthorized")))return selected;
        try{
            LinkedHashSet<String> seen=new LinkedHashSet<>();
            for(JSONArray rows:new JSONArray[]{primary,auxiliary})for(int i=0;rows!=null&&i<rows.length();i++){
                JSONObject row=rows.getJSONObject(i),a=row.getJSONObject("actualAcquisition");String digest=a.getJSONObject("capsule").getString("digest");
                if(!actualQualifiedAcquisition(a)||!Boolean.FALSE.equals(row.opt("activationAuthorized"))||!("transient-study:"+digest).equals(row.opt("transientSkillId"))||
                    !sha(row.optString("originalPreAcquisitionGoalDigest"))||!seen.add(digest)||rows==auxiliary&&!Boolean.TRUE.equals(a.opt("singleStateTransitionCompetence")))return new JSONArray();
                selected.put(row);
            }
        }catch(Exception changed){return new JSONArray();}
        return selected;
    }
    private static JSONObject standaloneLocalTransition(JSONObject full,JSONObject result){
        if(!Boolean.TRUE.equals(full.opt("hostOriginalCompetenceSourcesRevalidated"))||!Boolean.TRUE.equals(full.opt("complete"))||
            !Boolean.FALSE.equals(full.opt("externalEffectsAuthorized")))return null;
        JSONObject local=result.optJSONObject("actualIndependentlyQualifiedTransitionCompetence");
        try{return local!=null&&Boolean.TRUE.equals(local.opt("singleStateTransitionCompetence"))&&actualQualifiedAcquisition(result)&&actualQualifiedAcquisition(local)?local:null;}
        catch(Exception changed){return null;}
    }
    private static JSONObject choice(JSONObject cap,boolean component)throws Exception{
        return new JSONObject().put("artifactDigest",cap.getString("digest")).put("name",cap.getJSONObject("body").optString("originalObjective","Independently assessed capability")).put("componentOnly",component);
    }
    /** Whole native goal qualification is independent of whether the
     * work had to invent a new transient component. Validate the selected
     * executable and every exact original outcome comparison. */
    private static boolean wholeReceipts(JSONArray rows)throws Exception{
        if(rows==null||rows.length()<2)return false;LinkedHashSet<String> inputs=new LinkedHashSet<>();
        for(int i=0;i<rows.length();i++){JSONObject r=rows.getJSONObject(i);String input=r.optString("observedInputSha256"),expected=r.optString("expectedOutcomeSha256");
            JSONArray execution=r.optJSONArray("actualExecutionReceipts");
            if(!sha(input)||!inputs.add(input)||!sha(expected)||!expected.equals(r.optString("actualOutputSha256"))||
                !Boolean.TRUE.equals(r.opt("matchedIndependentOriginalOutcome"))||execution==null||execution.length()==0)return false;
            for(int j=0;j<execution.length();j++){JSONObject stage=execution.getJSONObject(j);
                if(!sha(stage.optString("programDigest"))||!sha(stage.optString("inputDigest"))||!sha(stage.optString("outputDigest"))||stage.optJSONObject("actualNativeExecutionReceipt")==null)return false;}
        }return true;
    }
    private static boolean qualifiedWholeStudy(JSONObject full,JSONObject result){
        try{
            if(!"unified-goal-learning-study-qualified".equals(result.opt("state"))||
                !Boolean.TRUE.equals(full.opt("hostWholeGoalLearningStudySourcePartitionsRevalidated"))||
                !Boolean.TRUE.equals(full.opt("hostOriginalCompetenceSourcesRevalidated"))||
                !Boolean.TRUE.equals(full.opt("complete"))||!Boolean.FALSE.equals(full.opt("externalEffectsAuthorized"))||
                !Boolean.FALSE.equals(result.opt("activationAuthorized"))||!Boolean.FALSE.equals(result.opt("externalEffectsAuthorized"))||
                !Boolean.TRUE.equals(result.opt("wholeGoalSourceDisjointAssessmentPassed"))||!Boolean.TRUE.equals(result.opt("actualOriginalGoalExecutionEstablished"))||
                !sha(result.optString("actualSelectedOriginalGoalResultDigest"))||!result.has("actualSelectedOriginalGoalResult"))return false;
            JSONObject whole=result.getJSONObject("wholeGoalIndependentAssessment"),cap=result.getJSONObject("portableGoalCapsule"),body=cap.getJSONObject("body"),mapping=whole.getJSONObject("selectedOriginalAssessment");
            if(!"composite-skill-independent-assessment-passed".equals(whole.opt("state"))||!Boolean.TRUE.equals(whole.opt("sourceDisjointEvaluationPassed"))||
                !Boolean.FALSE.equals(whole.opt("externalEffectsAuthorized"))||!Boolean.FALSE.equals(whole.opt("activationAuthorized"))||
                !sha(cap.optString("digest"))||!cap.getString("digest").equals(whole.getJSONObject("capsule").optString("digest"))||
                !sha(mapping.optString("sourceSha256"))||!sha(mapping.optString("sourceScopeDigest"))||!sha(mapping.optString("mappingDigest"))||
                !"completed".equals(result.getJSONObject("actualOriginalGoalExecution").opt("state"))||
                !wholeReceipts(whole.optJSONArray("originalOutcomeComparisonReceipts")))return false;
            JSONObject support=body.getJSONObject("wholeGraphIndependentAssessmentSource");
            if(!"independent-assessment".equals(support.opt("supportKind"))||!mapping.getString("sourceId").equals(support.opt("sourceId"))||
                !mapping.getString("sourceSha256").equals(support.opt("sourceSha256"))||!mapping.getString("sourceScopeDigest").equals(support.opt("sourceScopeDigest")))return false;
            if(!Boolean.TRUE.equals(result.opt("actualSelectedHarvestedPortableMechanism")))return true;
            JSONObject harvest=whole.getJSONObject("actualIndependentlyQualifiedHarvestedTerminalMechanism"),current=result.getJSONObject("actualHarvestedCurrentOriginalExecution");
            JSONObject predecessor=harvest.getJSONObject("actualOriginalWholeGraphRecoverablePredecessor"),previous=whole.getJSONObject("actualOriginalComposedGraphCapsule");
            JSONArray old=whole.getJSONArray("actualOriginalWholeGraphAssessmentReceipts"),selected=whole.getJSONArray("originalOutcomeComparisonReceipts"),comparisons=harvest.getJSONArray("actualCompleteOriginalIndependentComparisons");
            if(!"asterion.control.independently-qualified-harvested-terminal-mechanism/1".equals(harvest.opt("schema"))||
                !Boolean.TRUE.equals(harvest.opt("actualAllOriginalTerminalBehaviorsPreserved"))||!Boolean.FALSE.equals(harvest.opt("activationAuthorized"))||
                !Boolean.FALSE.equals(harvest.opt("externalEffectsAuthorized"))||!Boolean.FALSE.equals(harvest.opt("actualHistoricalOutcomeValuesEmbeddedInProgram"))||
                !cap.getString("digest").equals(harvest.getJSONObject("capsule").optString("digest"))||
                body.getJSONObject("outputShape").getJSONObject("fields").getJSONObject("step1").getJSONObject("fields").optJSONObject(harvest.getString("actualSelectedOriginalOutputRole"))==null||
                !sha(predecessor.optString("digest"))||!pin(predecessor).equals(pin(previous))||
                !wholeReceipts(old)||old.length()!=comparisons.length()||selected.length()!=comparisons.length()||
                !Boolean.TRUE.equals(current.opt("matchedActualOriginalGoalResult"))||!Boolean.FALSE.equals(current.opt("externalEffectsAuthorized"))||
                !cap.getString("digest").equals(current.opt("actualIndependentHarvestedCapsuleDigest"))||
                !result.getString("actualSelectedOriginalGoalResultDigest").equals(current.opt("actualOriginalResultDigest"))||
                !"completed".equals(current.getJSONObject("actualNewTerminalExecution").opt("state"))||
                !cap.getString("digest").equals(current.getJSONObject("actualNewTerminalExecution").opt("skillDigest")))return false;
            long oldSteps=0,newSteps=0;boolean nonRegression=true;LinkedHashSet<String> used=new LinkedHashSet<>();
            for(int i=0;i<comparisons.length();i++){JSONObject c=comparisons.getJSONObject(i),a=old.getJSONObject(i),b=selected.getJSONObject(i);
                if(!Boolean.TRUE.equals(c.opt("matchedIndependentOriginalOutcome"))||
                    !a.getString("observedInputSha256").equals(c.opt("actualOriginalIndependentInputSha256"))||
                    !b.getString("observedInputSha256").equals(c.opt("actualProjectedSemanticInputSha256"))||
                    !a.getString("expectedOutcomeSha256").equals(c.opt("expectedOutcomeSha256"))||
                    !a.getString("actualOutputSha256").equals(c.opt("actualIncumbentOutputSha256"))||
                    !b.getString("actualOutputSha256").equals(c.opt("actualHarvestedOutputSha256"))||
                    !a.getString("actualOutputSha256").equals(b.opt("actualOutputSha256"))||
                    !used.add(b.getString("observedInputSha256"))||
                    !c.getJSONArray("actualExecutionReceipts").toString().equals(b.getJSONArray("actualExecutionReceipts").toString()))return false;
                long x=c.getLong("actualIncumbentNativeSteps"),y=c.getLong("actualHarvestedNativeSteps");if(x<0||y<0)return false;
                oldSteps=Math.addExact(oldSteps,x);newSteps=Math.addExact(newSteps,y);nonRegression&=y<=x;
            }
            boolean structure=harvest.getInt("actualRetainedTerminalDependencyStageCount")<harvest.getInt("actualOriginalStageCount")&&harvest.getInt("actualHarvestedRequiredInputRoleCount")<harvest.getInt("actualOriginalRequiredInputRoleCount");
            boolean measured=nonRegression&&newSteps<oldSteps;
            return oldSteps==harvest.getLong("actualMeasuredIncumbentNativeSteps")&&newSteps==harvest.getLong("actualMeasuredHarvestedNativeSteps")&&
                structure==harvest.getBoolean("actualReducedTerminalDependencyAndInputScope")&&measured==harvest.getBoolean("actualMeasuredNativeExecutionBenefit")&&(structure||measured);
        }catch(Exception changed){return false;}
    }
    private static void validateWholeStudyScope(JSONObject request,JSONObject full,JSONObject result)throws Exception{
        if(!ControlGoalLearningCycleWork.OP.equals(request.optString("operation"))||!qualifiedWholeStudy(full,result))throw new SecurityException("Exact independently assessed original whole-goal Work required.");
        ControlGoalLearningCycleWork.requireAdmitted(request);
        JSONObject scope=request.getJSONObject("reviewedGoalLearningCycle"),mapping=result.getJSONObject("wholeGoalIndependentAssessment").getJSONObject("selectedOriginalAssessment");
        if(!scope.getString("reviewDigest").equals(full.opt("reviewedUnifiedGoalStudyScopeDigest"))||
            !scope.getString("sourceAndSkillBasisDigest").equals(full.opt("sourceAndSkillBasisDigest"))||
            !contains(scope.getJSONObject("studyPartitions").getJSONArray("wholeGoalEvaluationSourceIds"),mapping.getString("sourceId")))throw new SecurityException("Original independently assessed whole-goal source partition changed.");
    }
    static JSONArray retentionStudyChoices(JSONObject full)throws Exception{
        JSONObject result=full.optJSONObject("nativeContinuationResult");if(result==null)result=full;
        JSONArray components=qualifiedStudyComponents(full,result),choices=new JSONArray();
        JSONArray sourceSystems=ControlSourceSystemQualification.wholeProjectCandidates(full,result);
        for(int i=0;i<sourceSystems.length();i++)choices.put(choice(sourceSystems.getJSONObject(i).getJSONObject("capsule"),true));
        if(sourceSystems.length()>0)return choices;
        JSONObject standalone=standaloneLocalTransition(full,result);
        if(standalone!=null){choices.put(choice(result.getJSONObject("capsule"),false));choices.put(choice(standalone.getJSONObject("capsule"),true));return choices;}
        if(qualifiedWholeStudy(full,result)){
            JSONObject whole=result.getJSONObject("portableGoalCapsule");boolean harvested=result.optBoolean("actualSelectedHarvestedPortableMechanism");
            choices.put(new JSONObject().put("artifactDigest",whole.getString("digest")).put("name",harvested?"Qualified reusable original terminal mechanism":"Complete independently assessed goal").put("componentOnly",false));
            if(harvested){JSONObject predecessor=result.getJSONObject("wholeGoalIndependentAssessment").getJSONObject("actualOriginalComposedGraphCapsule");
                choices.put(new JSONObject().put("artifactDigest",predecessor.getString("digest")).put("name","Recoverable independently assessed original whole graph").put("componentOnly",false));}
        }
        LinkedHashSet<String> selected=new LinkedHashSet<>();for(int i=0;i<choices.length();i++)selected.add(choices.getJSONObject(i).getString("artifactDigest"));
        for(int i=0;i<components.length();i++){JSONObject cap=components.getJSONObject(i).getJSONObject("actualAcquisition").getJSONObject("capsule");if(selected.add(cap.getString("digest")))choices.put(choice(cap,true));}
        return choices;
    }
    private static boolean contains(JSONArray a,String value)throws Exception{for(int i=0;i<a.length();i++)if(value.equals(a.getString(i)))return true;return false;}
    private static void validateComponentScope(JSONObject request,JSONObject full,JSONObject row)throws Exception{
        if(!ControlGoalLearningCycleWork.OP.equals(request.optString("operation")))throw new SecurityException("Exact original unified component Work required.");
        ControlGoalLearningCycleWork.requireAdmitted(request);
        JSONObject scope=request.getJSONObject("reviewedGoalLearningCycle"),selected=row.getJSONObject("actualAcquisition").getJSONObject("selectedMapping"),parts=scope.getJSONObject("studyPartitions");
        LinkedHashSet<String> fit=mappingRoots(selected,false),evaluation=mappingRoots(selected,true);
        if(!scope.getString("reviewDigest").equals(full.opt("reviewedUnifiedGoalStudyScopeDigest"))||!scope.getString("sourceAndSkillBasisDigest").equals(full.opt("sourceAndSkillBasisDigest"))||
            !Collections.disjoint(fit,evaluation))throw new SecurityException("Original independently assessed component source partitions changed.");
        for(String root:fit)if(!contains(parts.getJSONArray("fitSourceIds"),root))throw new SecurityException("Original component fit cohort changed.");
        for(String root:evaluation)if(!contains(parts.getJSONArray("competenceEvaluationSourceIds"),root))throw new SecurityException("Original component assessment cohort changed.");
    }
    private static void validateStandaloneTransitionScope(JSONObject request,JSONObject full,JSONObject local)throws Exception{
        if(!ControlCompetenceAcquisitionWork.OP.equals(request.optString("operation")))throw new SecurityException("Exact original local transition acquisition Work required.");
        ControlCompetenceAcquisitionWork.requireAdmitted(request);
        JSONObject scope=request.getJSONObject("reviewedCompetenceAcquisition"),m=local.getJSONObject("selectedMapping");
        LinkedHashSet<String> fit=mappingRoots(m,false),evaluation=mappingRoots(m,true);
        if(!scope.getString("reviewDigest").equals(full.opt("reviewedCompetenceAcquisitionScopeDigest"))||!Collections.disjoint(fit,evaluation))throw new SecurityException("Original separately assessed local transition scope changed.");
        for(String root:fit)if(!contains(scope.getJSONArray("fitSourceIds"),root))throw new SecurityException("Original transition fit cohort changed.");
        for(String root:evaluation)if(!contains(scope.getJSONArray("evaluationSourceIds"),root))throw new SecurityException("Original transition assessment cohort changed.");
    }
    /** A replacement/reuse decision must point to an actual same-source
     * independent comparison of the frozen incumbent, not a catalog score. */
    private static JSONObject actualIncumbentDecision(JSONObject acquisition)throws Exception{
        if(acquisition==null)return null;JSONObject comparison=acquisition.optJSONObject("actualIndependentIncumbentCompetition");
        if(comparison==null)return null;
        JSONObject current=acquisition.getJSONObject("independentAssessment");
        String recommendation=comparison.optString("recommendedRetention"),prior="reuse-existing-equally-qualified-incumbent".equals(recommendation)?
            comparison.optString("preferredExistingCompetenceDigest"):"replace-exact-incumbent-after-owner-review".equals(recommendation)?comparison.optString("exactImprovedIncumbentCapsuleDigest"):"";
        if(prior.isEmpty()||"null".equals(prior))return null;
        if(!sha(prior)||!"asterion.control.actual-fresh-executable-competence-competition/1".equals(comparison.opt("schema"))||
            !Boolean.TRUE.equals(comparison.opt("candidatePassedAllFreshOriginalCases"))||!Boolean.FALSE.equals(comparison.opt("historicalLabelsUsedToConstructAlternateCandidate"))||
            !Boolean.FALSE.equals(comparison.opt("activationAuthorized"))||!Boolean.FALSE.equals(comparison.opt("externalEffectsAuthorized"))||
            !current.getString("programDigest").equals(comparison.opt("candidateProgramDigest"))||!current.getString("resultDigest").equals(comparison.opt("candidateIndependentResultDigest"))||
            !current.getString("evidenceDigest").equals(comparison.opt("freshIndependentEvidenceDigest")))throw new SecurityException("Exact original independent incumbent competition changed.");
        JSONArray rows=comparison.getJSONArray("actualSameFreshSourceCompetitorComparisons");
        boolean measuredInventory=comparison.has("actualFrozenCompetitorCount")&&comparison.has("actualCompatibleIncumbentInventoryCount");
        if(rows.length()==0||measuredInventory&&(!Boolean.TRUE.equals(comparison.opt("actualCompleteCompatibleIncumbentComparison"))||rows.length()!=comparison.optLong("actualFrozenCompetitorCount",-1)||rows.length()!=comparison.optLong("actualCompatibleIncumbentInventoryCount",-1))||!measuredInventory&&rows.length()>2)
            throw new SecurityException("Original incumbent comparison extent changed.");
        JSONObject selected=null;for(int i=0;i<rows.length();i++){JSONObject row=rows.getJSONObject(i);if(prior.equals(row.opt("retainedCapsuleDigest"))){if(selected!=null)throw new SecurityException("Ambiguous original incumbent comparison.");selected=row;}}
        if(selected==null||!Boolean.TRUE.equals(selected.opt("exactSameExternalRoleContract"))||!Boolean.TRUE.equals(selected.opt("actualOriginalFitAllMatched"))||
            !Boolean.TRUE.equals(selected.opt("freshIndependentAssessmentConsumedForIncumbent"))||!Boolean.TRUE.equals(selected.opt("candidatePassedAllFreshOriginalCases"))||
            !current.getString("evidenceDigest").equals(selected.opt("actualIndependentEvidenceDigest"))||!sha(selected.optString("actualIndependentResultDigest")))throw new SecurityException("Fresh exact original incumbent comparison unavailable.");
        if("reuse-existing-equally-qualified-incumbent".equals(recommendation)){
            if(!Boolean.TRUE.equals(selected.opt("actualIndependentAssessmentPassed")))throw new SecurityException("Original equally qualified incumbent did not pass.");
        }else{
            boolean behavioral=Boolean.FALSE.equals(selected.opt("actualIndependentAssessmentPassed"))&&selected.optInt("actualIndependentFailureCount",0)>0;
            long oldSteps=selected.optLong("actualIndependentNativeSteps",-1),newSteps=comparison.optLong("candidateActualIndependentNativeSteps",-1),oldWork=selected.optLong("actualIndependentNativeWork",-1),newWork=comparison.optLong("candidateActualIndependentNativeWork",-1);
            boolean measured=Boolean.TRUE.equals(selected.opt("actualIndependentAssessmentPassed"))&&Boolean.TRUE.equals(selected.opt("comparableDirectNativeProgram"))&&oldSteps>0&&newSteps>=0&&oldWork>0&&newWork>=0&&
                java.math.BigInteger.valueOf(newSteps).multiply(java.math.BigInteger.valueOf(5)).compareTo(java.math.BigInteger.valueOf(oldSteps).multiply(java.math.BigInteger.valueOf(4)))<0&&
                java.math.BigInteger.valueOf(newWork).multiply(java.math.BigInteger.valueOf(5)).compareTo(java.math.BigInteger.valueOf(oldWork).multiply(java.math.BigInteger.valueOf(4)))<0;
            if(!Boolean.TRUE.equals(comparison.opt("newIndependentBehavioralOrMeasuredExecutionBenefitEstablished"))||!behavioral&&!measured)throw new SecurityException("Actual original improvement over incumbent not established.");
            JSONObject historical=comparison.optJSONObject("actualHistoricalRegressionReceipt"),basis=historical==null?null:historical.optJSONObject("body"),coverage=comparison.optJSONObject("actualCumulativeHistoricalNonregressionBasis");
            // Legacy already-retained artifacts remain readable; the new
            // replacement review below requires this complete proof.
            if(historical!=null){if(basis==null||coverage==null||!"historical-original-regression-evaluated".equals(historical.opt("state"))||
                !Boolean.TRUE.equals(historical.opt("actualHistoricalReplayComplete"))||!Boolean.TRUE.equals(coverage.opt("actualCompletePreviouslyQualifiedBehaviorPreserved"))||
                !Boolean.TRUE.equals(coverage.opt("actualCurrentIndependentGainIsSeparateFromPriorSourceScopes"))||!Boolean.TRUE.equals(coverage.opt("actualOriginalPriorStageProofScopeRepresented"))||
                !prior.equals(basis.opt("actualHistoricalIncumbentArtifact"))||!current.getString("programDigest").equals(basis.opt("actualFrozenCandidateProgramDigest"))||
                !current.getString("resultDigest").equals(basis.opt("actualFreshIndependentResultDigest"))||!Boolean.FALSE.equals(basis.opt("historicalRegressionIsNewIndependentGain"))||
                !Boolean.FALSE.equals(basis.opt("historicalLabelsUsedToConstructAlternateCandidate"))||!Boolean.FALSE.equals(basis.opt("externalEffectsAuthorized"))||
                !sha(historical.optString("actualHistoricalRegressionResultDigest")))throw new SecurityException("Original previously qualified behavior has not been cumulatively replayed on the frozen replacement candidate.");
            java.util.TreeSet<String> required=new java.util.TreeSet<>(),passedCases=new java.util.TreeSet<>(),references=new java.util.TreeSet<>();
            JSONArray wanted=basis.getJSONArray("actualKnownPriorSuccessCasePins"),passed=historical.getJSONArray("actualHistoricallyPreservedCasePins"),refs=basis.getJSONArray("actualHistoricalOriginalWorkCaseReferences");
            for(int i=0;i<wanted.length();i++)required.add(wanted.getString(i));for(int i=0;i<passed.length();i++)passedCases.add(passed.getString(i));
            for(int i=0;i<refs.length();i++){JSONObject ref=refs.getJSONObject(i);if(!sha(ref.optString("actualOriginalHistoricalCasePin"))||!sha(ref.optString("resultDigest"))||!sha(ref.optString("nativeOutcomeDigest"))||ref.optString("taskId").isBlank())throw new SecurityException("Original historical source replay witness identity changed.");references.add(ref.getString("actualOriginalHistoricalCasePin"));}
            if(required.isEmpty()||!required.equals(passedCases)||!required.equals(references)||historical.getJSONArray("actualHistoricalRegressionFailureCasePins").length()!=0||coverage.getJSONArray("actualPreviouslySuccessfulCasesNotYetVerifiedOnFrozenCandidate").length()!=0)throw new SecurityException("Original cumulative historical case coverage incomplete.");}
            // Older retained records stay readable. New owner replacement
            // reviews require the separately bound mechanism inventory, not
            // only a favourable aggregate incumbent result.
            if(comparison.has("actualIndependentlyBoundHistoricalMechanismPreservation")){
                JSONObject mechanism=comparison.getJSONObject("actualIndependentlyBoundHistoricalMechanismPreservation"),m=mechanism.getJSONObject("body"),cap=acquisition.getJSONObject("capsule");
                if(!pin(m).equals(mechanism.opt("digest"))||!"asterion.control.independently-bound-mechanism-nonregression/1".equals(m.opt("schema"))||
                    !prior.equals(m.opt("actualOriginalIncumbentCapsuleDigest"))||!cap.getString("digest").equals(m.opt("actualIndependentlyAssessedCandidateCapsuleDigest"))||
                    !current.getString("programDigest").equals(m.opt("actualFrozenCandidateProgramDigest"))||!current.getString("resultDigest").equals(m.opt("actualFreshIndependentResultDigest"))||
                    !Boolean.TRUE.equals(m.opt("actualCompleteHistoricallyQualifiedMechanismPreservation"))||!Boolean.TRUE.equals(m.opt("wholeOutcomeAggregateIsNotMechanismQualification"))||
                    !Boolean.FALSE.equals(m.opt("activationAuthorized"))||!Boolean.FALSE.equals(m.opt("externalEffectsAuthorized"))||
                    m.getJSONArray("actualMissingOriginalMechanismObligationIds").length()!=0||coverage==null||!Boolean.TRUE.equals(coverage.opt("actualIndependentlyBoundHistoricalMechanismsPreserved")))
                    throw new SecurityException("The exact historically qualified mechanism preservation proof is incomplete.");
                JSONArray proofRows=m.getJSONArray("actualProtectedMechanismPreservationRows");java.util.HashSet<String> ids=new java.util.HashSet<>();
                if(proofRows.length()!=m.getLong("actualProtectedOriginalMechanismCount"))throw new SecurityException("Original mechanism inventory extent changed.");
                for(int i=0;i<proofRows.length();i++){JSONObject row=proofRows.getJSONObject(i),old=row.getJSONObject("actualProtectedOriginalMechanism"),next=row.getJSONObject("actualCorrespondingQualifiedCandidateMechanism");
                    if(!sha(old.optString("actualMechanismObligationId"))||!ids.add(old.getString("actualMechanismObligationId"))||!sha(old.optString("actualOriginalMechanismQualificationDigest"))||
                        !sha(next.optString("actualOriginalMechanismQualificationDigest"))||!old.getString("actualReusableMechanismIdentity").equals(next.opt("actualReusableMechanismIdentity"))||
                        !Boolean.TRUE.equals(row.opt("actualMechanismPreserved"))||!Boolean.TRUE.equals(row.opt("actualUnchangedOriginalQualificationPreserved"))&&(!Boolean.TRUE.equals(row.opt("actualOriginalRareRoleCaseCoverageComplete"))||row.optLong("actualOriginalMechanismRoleWitnessCount",0)<=0||row.getLong("actualOriginalMechanismRoleWitnessCount")!=row.getLong("actualPreservedOriginalRoleWitnessCount")))
                        throw new SecurityException("An independently bound original mechanism was not preserved.");
                }
            }
        }
        return comparison;
    }
    private static Origin origin(ControlCognitiveTasks tasks,ControlCognitiveStore store,String project,String originalConversation,String id,
                                 String resultPin,ControlNativeCognition.Kernel call,boolean validateNative)throws Exception{
        return origin(tasks,store,project,originalConversation,id,resultPin,"",call,validateNative);
    }
    private static Origin origin(ControlCognitiveTasks tasks,ControlCognitiveStore store,String project,String originalConversation,String id,
                                 String resultPin,String requestedArtifactDigest,ControlNativeCognition.Kernel call,boolean validateNative)throws Exception{
        if(!tasks.reviewedResultCurrent(id,resultPin,project,originalConversation))throw new SecurityException("Original independently assessed competence Work changed.");
        JSONObject row=tasks.task(id),request=row.getJSONObject("request"),full=row.getJSONObject("result");
        if(!resultPin.equals(pin(full))||!Boolean.FALSE.equals(full.opt("externalEffectsAuthorized")))
            throw new SecurityException("Original competence result changed.");
        JSONObject result=full.optJSONObject("nativeContinuationResult");if(result==null)result=full;
        String state=result.optString("state"),kind="",baseline="";JSONObject artifact=null,assessment=null;
        if(full.optJSONObject("crossProjectOriginLease")!=null){
            if(!Boolean.TRUE.equals(full.opt("hostCrossProjectOriginRevalidated")))throw new SecurityException("Original cross-project method lease was not revalidated.");
            ControlCrossProjectLearningWork.currentOrigin(tasks,store,full.getJSONObject("crossProjectOriginLease"),call);
        }
        JSONObject chosenComponent=null,chosenLocal=null,selectedAcquisition=null;JSONArray components=qualifiedStudyComponents(full,result);
        JSONObject standalone=standaloneLocalTransition(full,result);
        if(standalone!=null&&requestedArtifactDigest!=null&&requestedArtifactDigest.equals(standalone.getJSONObject("capsule").getString("digest")))chosenLocal=standalone;
        if(components.length()>0){
            String requested=requestedArtifactDigest==null?"":requestedArtifactDigest;
            if(!requested.isBlank()){for(int i=0;i<components.length();i++){JSONObject rowComponent=components.getJSONObject(i);if(requested.equals(rowComponent.getJSONObject("actualAcquisition").getJSONObject("capsule").getString("digest")))chosenComponent=rowComponent;}}
            else if(!"unified-goal-learning-study-qualified".equals(state)){if(components.length()==1)chosenComponent=components.getJSONObject(0);else throw new SecurityException("Select the exact independently assessed component to retain.");}
        }
        JSONObject chosenSourceSystem=null;JSONArray sourceSystems=ControlSourceSystemQualification.wholeProjectCandidates(full,result);
        if(sourceSystems.length()>0){String requested=requestedArtifactDigest==null?"":requestedArtifactDigest;
            if(requested.isBlank()){if(sourceSystems.length()!=1)throw new SecurityException("Select the exact independently assessed source computation to retain.");chosenSourceSystem=sourceSystems.getJSONObject(0);}
            else for(int i=0;i<sourceSystems.length();i++){JSONObject source=sourceSystems.getJSONObject(i);if(requested.equals(source.getJSONObject("capsule").getString("digest")))chosenSourceSystem=source;}
        }
        if(chosenSourceSystem!=null){
            if(!ControlWholeProjectGoal.OP.equals(request.optString("operation")))throw new SecurityException("Exact original whole-project source computation Work required.");
            JSONObject admitted=ControlWholeProjectGoal.admit(store,request.getJSONObject("reviewedWholeProjectGoal"));
            if(!project.equals(admitted.getString("project")))throw new SecurityException("Original independently assessed source computation project changed.");
            JSONObject nested=chosenSourceSystem.getJSONObject("result"),qualified=nested.getJSONObject("portableNativeSystemSkillQualification");artifact=chosenSourceSystem.getJSONObject("capsule");kind="native-computation";
            assessment=new JSONObject().put("actualNativeSystemQualification",qualified).put("actualIndependentOriginalOutcomeComparisons",ControlSourceSystemQualification.nativeIndependentComparisons(nested)).put("exactOriginalSourceComputationRoute",chosenSourceSystem.getJSONObject("origin")).put("componentOnly",true).put("wholeOriginalGoalQualified",false);
        }else if(chosenComponent!=null){
            validateComponentScope(request,full,chosenComponent);JSONObject a=chosenComponent.getJSONObject("actualAcquisition");
            selectedAcquisition=a;artifact=a.getJSONObject("capsule");kind="native-computation";
            assessment=new JSONObject().put("actualComponentIndependentAssessment",a.getJSONObject("independentAssessment"))
                .put("actualTransientComponentSkillId",chosenComponent.getString("transientSkillId"))
                .put("originalPreAcquisitionGoalDigest",chosenComponent.getString("originalPreAcquisitionGoalDigest")).put("componentOnly",true);
        }else if(chosenLocal!=null){
            validateStandaloneTransitionScope(request,full,chosenLocal);selectedAcquisition=chosenLocal;artifact=chosenLocal.getJSONObject("capsule");kind="native-computation";
            assessment=new JSONObject().put("actualComponentIndependentAssessment",chosenLocal.getJSONObject("independentAssessment")).put("singleStateTransitionCompetence",true).put("componentOnly",true);
        }else if("acquired-source-derived-workflow-competence".equals(state)&&Boolean.TRUE.equals(result.opt("sourceDisjointEvaluationPassed"))){
            if(!actualQualifiedAcquisition(result))throw new SecurityException("Original independently assessed executable cohort changed.");
            validateStandaloneTransitionScope(request,full,result);
            if(!request.getJSONObject("reviewedCompetenceAcquisition").getString("mappingDigest").equals(result.getJSONObject("selectedMapping").optString("mappingDigest")))throw new SecurityException("Selected original executable mapping changed.");
            selectedAcquisition=result;artifact=result.optJSONObject("capsule");assessment=result.optJSONObject("independentAssessment");kind="native-computation";
        }else if(ControlSourceSystemQualification.nativeQualifiedState(result)&&ControlSourceSystemInvention.OP.equals(request.optString("operation"))&&Boolean.TRUE.equals(full.opt("hostOriginalCompetenceSourcesRevalidated"))){
            // Exact original source Work was independently evaluated by the
            // native interpreter. Generated package compilation is separate.
            ControlSourceSystemInvention.admit(store,request.getJSONObject("reviewedSystemInvention"));
            artifact=result.optJSONObject("portableNativeSystemSkill");JSONObject qualification=result.optJSONObject("portableNativeSystemSkillQualification");
            JSONObject body=qualification==null?null:qualification.optJSONObject("body");JSONArray independent=ControlSourceSystemQualification.nativeIndependentComparisons(result);
            if(artifact!=null&&body!=null&&independent!=null&&independent.length()>=2&&artifact.getString("digest").equals(body.optString("capsuleDigest"))&&result.getString("frozenProgramDigest").equals(body.optString("originalSourceSystemDigest"))&&Boolean.TRUE.equals(body.opt("actualNativeInterpretedProgramQualified"))&&Boolean.FALSE.equals(body.opt("externalEffectsAuthorized"))&&Boolean.FALSE.equals(body.opt("actualGeneratedPackageCompiled"))){
                assessment=new JSONObject().put("actualNativeSystemQualification",qualification).put("actualIndependentOriginalOutcomeComparisons",independent);if(!"native-independent-source-system-package-proposed".equals(state))assessment.put("actualGeneratedPackageExecutionEstablished",false).put("nativeComputationOnly",true);kind="native-computation";
            }
        }else if("cross-project-native-competence-independently-requalified".equals(state)&&Boolean.TRUE.equals(result.opt("sourceDisjointEvaluationPassed"))&&
            Boolean.TRUE.equals(full.opt("hostCrossProjectOriginRevalidated"))){
            artifact=result.optJSONObject("destinationCapsule");JSONArray receipts=result.optJSONArray("actualIndependentOriginalOutcomeComparisons");
            if(receipts!=null&&receipts.length()>=2&&Boolean.FALSE.equals(result.opt("historicalSourceExampleValuesRetained"))&&actualObservedTransferGraph(result,artifact)){
                assessment=new JSONObject().put("actualDestinationIndependentOutcomes",receipts).put("originLeaseDigest",result.getString("originLeaseDigest"));
                if(Boolean.TRUE.equals(result.opt("actualIndependentlyObservedDestinationGraphContractEstablished")))assessment.put("actualIndependentObservedGraphQualification",result.getJSONObject("actualIndependentObservedGraphQualification"));
            }
            kind="native-computation";
        }else if("unified-goal-learning-study-qualified".equals(state)){
            validateWholeStudyScope(request,full,result);artifact=result.getJSONObject("portableGoalCapsule");JSONObject whole=result.getJSONObject("wholeGoalIndependentAssessment");
            JSONArray receipts=whole.getJSONArray("originalOutcomeComparisonReceipts");boolean harvested=result.optBoolean("actualSelectedHarvestedPortableMechanism");
            JSONObject qualification=harvested?whole.getJSONObject("actualIndependentlyQualifiedHarvestedTerminalMechanism"):null;
            String predecessorDigest=harvested?whole.getJSONObject("actualOriginalComposedGraphCapsule").getString("digest"):"";
            boolean choosePredecessor=harvested&&predecessorDigest.equals(requestedArtifactDigest);
            if(choosePredecessor){artifact=whole.getJSONObject("actualOriginalComposedGraphCapsule");receipts=whole.getJSONArray("actualOriginalWholeGraphAssessmentReceipts");}
            assessment=new JSONObject().put("actualOriginalOutcomeComparisons",receipts).put("actualOriginalGoalExecutionDigest",result.getString("actualSelectedOriginalGoalResultDigest")).put("sourceDisjointWholeGoalAssessmentPassed",true);
            if(harvested&&!choosePredecessor){baseline=predecessorDigest;assessment.put("actualHarvestedTerminalQualificationPin",pin(qualification)).put("actualCurrentOriginalHarvestExecutionPin",pin(result.getJSONObject("actualHarvestedCurrentOriginalExecution"))).put("exactOriginalWholeGraphRecoverableArtifactDigest",predecessorDigest);}
            if(choosePredecessor)assessment.put("actualOriginalWholeGraphPredecessorSelected",true);
            kind="native-computation";
        }else if("composite-skill-independent-assessment-passed".equals(state)&&Boolean.TRUE.equals(result.opt("sourceDisjointEvaluationPassed"))){
            artifact=result.optJSONObject("capsule");
            JSONArray receipts=result.optJSONArray("originalOutcomeComparisonReceipts");
            if(receipts!=null&&receipts.length()>=2)assessment=new JSONObject().put("actualOriginalOutcomeComparisons",receipts);
            kind="native-computation";
        }else if("whole-workflow-differential-improvement-qualified".equals(state)&&Boolean.TRUE.equals(result.opt("actualWholeWorkflowImprovementEstablished"))&&
            result.optInt("originallyCorrectBehaviorRegressions",-1)==0&&result.optInt("remainingCandidateFailures",-1)==0){
            artifact=result.optJSONObject("candidateCapsule");JSONObject old=result.optJSONObject("baselineCapsule");
            JSONObject autonomous=result.optJSONObject("actualAutonomousStageSourceEvolution");
            if(autonomous!=null&&!Boolean.TRUE.equals(full.opt("hostAutonomousWorkflowFitAndIndependentSourcesRevalidated")))
                throw new SecurityException("Original independently selected native source evolution fit and assessment scopes were not host-revalidated.");
            // A fresh qualified repair is retainable, but missing prior
            // independently validated cases cannot authorize replacement of
            // the active incumbent. Retain the challenger separately.
            if(old!=null&&(autonomous==null||autonomous.optBoolean("actualCanReplaceIncumbentWithoutLosingKnownIndependentCoverage")&&autonomous.optBoolean("actualKnownPriorIndependentScopeReplayed")))
                baseline=old.optString("digest");
            JSONArray receipts=result.optJSONArray("actualFullGraphDifferentialReceipts");
            if(receipts!=null&&receipts.length()>=2){
                assessment=new JSONObject().put("actualOriginalOutcomeComparisons",receipts);
                if(autonomous!=null)assessment.put("actualAutonomousStageSourceEvolution",autonomous)
                    .put("historicalRegressionRequiredBeforeReplacingIncumbent",result.optBoolean("historicalRegressionRequiredBeforeReplacingIncumbent"));
            }
            kind="native-computation";
        }else if(Boolean.TRUE.equals(full.opt("editableDocumentTextReadbackVerified"))&&Boolean.TRUE.equals(full.opt("originalObservationsReplayed"))){
            artifact=full.optJSONObject("sourceWorkSkill");if(artifact!=null)assessment=new JSONObject().put("originalObservationsReplayed",true)
                .put("editableDocumentTextReadbackVerified",true).put("originalWorkResultPin",resultPin);
            kind="source-work-method";
        }else{
            JSONObject body=result.optJSONObject("body");
            if(body!=null&&"asterion.control.cross-project-original-source-method-requalification/1".equals(body.optString("schema"))&&
                "cross-project-source-method-freshly-supported".equals(state)&&Boolean.TRUE.equals(full.opt("hostCrossProjectOriginRevalidated"))&&Boolean.TRUE.equals(result.opt("freshSourceRoleSupportEstablished"))){
                artifact=body.optJSONObject("portableMethodCandidate");kind="conditional-source-synthesis-method";
                if(artifact!=null)assessment=new JSONObject().put("actualDestinationSourceRoleSupport",body.getJSONObject("freshRoleSchemaSupport"))
                    .put("originLeaseDigest",result.getString("originLeaseDigest")).put("methodNotOutcomeQualification",true);
            }else if(body!=null&&"asterion.control.original-source-research-synthesis/1".equals(body.optString("schema"))&&
                "source-synthesis-original-evidence-reviewed".equals(state)&&Boolean.TRUE.equals(full.opt("hostSourceSynthesisMethodInputsRevalidated"))){
                artifact=body.optJSONObject("portableMethodCandidate");kind="conditional-source-synthesis-method";
                if(artifact!=null&&artifact.getJSONObject("body").getJSONArray("actualObservedRoleSchemas").length()>0)
                    assessment=new JSONObject().put("originalSynthesisDigest",result.getString("digest"))
                        .put("actualOriginalSourceWitnessesEstablished",true).put("methodNotOutcomeQualification",true).put("sourceTruthIndependentlyEstablished",false);
            }else if(body!=null&&"asterion.control.explanatory-research-agenda/1".equals(body.optString("schema"))){
                artifact=body.optJSONObject("reusableResearchSkill");kind="conditional-research-method";
                if(artifact!=null)assessment=new JSONObject().put("originalAgendaDigest",result.optString("digest"))
                    .put("sourceTruthIndependentlyEstablished",false).put("methodNotOutcomeQualification",true);
            }else if(body!=null&&"asterion.control.knowledge-competence-revision/1".equals(body.optString("schema"))){
                artifact=body.optJSONObject("selectedReusableAbstraction");JSONObject transfer=body.optJSONObject("freshRelationRoleTransfer");
                if(artifact!=null&&transfer!=null&&Boolean.TRUE.equals(transfer.opt("freshIndependentSupportEstablished"))){
                    assessment=transfer;kind="conditional-relation-abstraction";
                }
            }
        }
        if(artifact==null||assessment==null||!sha(artifact.optString("digest"))||kind.isBlank())
            throw new SecurityException("Select actual independently evaluated computation or source-backed reusable research method, not a producer claim.");
        if(requestedArtifactDigest!=null&&!requestedArtifactDigest.isBlank()&&!requestedArtifactDigest.equals(artifact.getString("digest")))throw new SecurityException("Exact owner-selected acquired component changed.");
        JSONObject competition=actualIncumbentDecision(selectedAcquisition);
        if(competition!=null){
            if("replace-exact-incumbent-after-owner-review".equals(competition.opt("recommendedRetention")))baseline=competition.getString("exactImprovedIncumbentCapsuleDigest");
            assessment=new JSONObject().put("selectedCandidateAssessment",assessment).put("actualFreshIncumbentCompetition",competition);
        }
        // Only actual host-owned source result receipts may be retained.
        if(!Boolean.TRUE.equals(full.opt("hostSelectedOriginalSourcesRevalidated"))&&
            !Boolean.TRUE.equals(full.opt("hostOriginalBaselineAndIndependentWorkflowSourcesRevalidated"))&&
            !Boolean.TRUE.equals(full.opt("hostOriginalCompetenceSourcesRevalidated"))&&
            !Boolean.TRUE.equals(full.opt("originalObservationsReplayed")))
            throw new SecurityException("Original competence Work evidence was not host-revalidated.");
        JSONArray sources=dependencies(request,full,"sourceDependencies"),work=dependencies(request,full,"hostEvidenceTaskDependencies");
        if(competition!=null&&"replace-exact-incumbent-after-owner-review".equals(competition.opt("recommendedRetention"))&&competition.optJSONObject("actualHistoricalRegressionReceipt")!=null){
            JSONArray refs=competition.getJSONObject("actualHistoricalRegressionReceipt").getJSONObject("body").getJSONArray("actualHistoricalOriginalWorkCaseReferences");java.util.HashSet<String> seen=new java.util.HashSet<>();
            for(int i=0;i<refs.length();i++){JSONObject ref=refs.getJSONObject(i);String t=ref.getString("taskId"),digest=ref.getString("resultDigest");if(seen.add(t+":"+digest)){if(!tasks.reviewedResultCurrent(t,digest,project,originalConversation))throw new SecurityException("Original previously validated historical Work source changed.");work.put(t);}}
            work=unique(work);
        }
        sourceCurrent(store,project,sources);
        JSONObject descriptor=new JSONObject().put("artifactKind",kind).put("artifactDigest",artifact.getString("digest"));
        if("native-computation".equals(kind)){
            if(validateNative){
                JSONObject check=call.call(new JSONObject().put("operation","cognition.integration.native_skill.inspect").put("capsule",artifact));
                if(!"valid-portable-native-computation-skill".equals(check.optString("state"))||
                    !artifact.getString("digest").equals(check.optString("skillDigest")))
                    throw new SecurityException("Exact original executable competence capsule changed.");
            }
            JSONObject body=artifact.getJSONObject("body");
            descriptor.put("originalObjective",body.getString("originalObjective")).put("externalInputShape",body.getJSONObject("externalInputShape"))
                .put("outputShape",body.getJSONObject("outputShape")).put("portablePureExecution",true);
            if(chosenComponent!=null||chosenLocal!=null||chosenSourceSystem!=null||ControlSourceSystemInvention.OP.equals(request.optString("operation"))&&ControlSourceSystemQualification.nativeQualifiedState(result)&&!"native-independent-source-system-package-proposed".equals(state))descriptor.put("componentOnly",true).put("wholeOriginalGoalQualificationImplied",false);
            if(selectedAcquisition!=null){
                JSONObject unified=selectedAcquisition.optJSONObject("actualUnifiedExperienceOutcome"),ub=unified==null?null:unified.optJSONObject("body");
                if(ub!=null&&"asterion.control.unified-native-experience-outcome/1".equals(ub.opt("schema"))&&artifact.getString("digest").equals(ub.opt("mechanismArtifactDigest"))
                    &&Boolean.TRUE.equals(ub.opt("actualEvaluationEstablished"))&&Boolean.TRUE.equals(ub.opt("independentActualBehaviorPassed"))&&Boolean.FALSE.equals(ub.opt("historicalValuesRetained"))&&Boolean.FALSE.equals(ub.opt("externalEffectsAuthorized"))&&NexusLibraryProtocol.sha(unified.optString("digest")))
                    descriptor.put("unifiedExperienceOutcome",unified);
            }
            if(selectedAcquisition!=null&&Boolean.TRUE.equals(selectedAcquisition.opt("singleStateTransitionCompetence")))descriptor.put("singleStateTransitionCompetence",true);
            if("unified-goal-learning-study-qualified".equals(state)&&result.optBoolean("actualSelectedHarvestedPortableMechanism")&&artifact.getString("digest").equals(result.getJSONObject("portableGoalCapsule").getString("digest"))){
                JSONObject h=result.getJSONObject("wholeGoalIndependentAssessment").getJSONObject("actualIndependentlyQualifiedHarvestedTerminalMechanism");
                descriptor.put("actualIndependentlyQualifiedTerminalHarvest",true).put("actualExactOriginalTerminalOutputRole",h.getString("actualSelectedOriginalOutputRole"))
                    .put("recoverableOriginalWholeGraphArtifactDigest",baseline).put("actualHarvestedExactPredecessorFromSameWorkOnly",true)
                    .put("actualFreshIndependentPredecessorImprovement",true).put("actualCumulativeHistoricalNonregressionVerified",true);
            }
            JSONObject evolved=result.optJSONObject("actualAutonomousStageSourceEvolution");
            if(evolved!=null){
                descriptor.put("actualAutonomouslyDerivedWholeWorkflowRepair",true)
                    .put("actualFreshWholeObjectiveDifferentialImprovement",result.optBoolean("actualWholeWorkflowImprovementEstablished"))
                    .put("actualHistoricalCoveragePending",evolved.optBoolean("actualKnownPriorIndependentScopeRequiresHistoricalReplay")&&!evolved.optBoolean("actualKnownPriorIndependentScopeReplayed"))
                    .put("qualifiedChallengerMayNotReplaceIncumbentWithoutOriginalHistoricalReplay",true);
                JSONObject diagnostic=evolved.optJSONObject("actualOriginalNativeCausalDiagnosis");
                JSONObject profile=diagnostic==null?null:diagnostic.optJSONObject("actualValueFreeTransferableCausalProfile");
                JSONObject pb=profile==null?null:profile.optJSONObject("body");
                if(Boolean.TRUE.equals(full.opt("hostAutonomousWorkflowFitAndIndependentSourcesRevalidated"))&&pb!=null
                        &&"asterion.control.value-free-native-workflow-causal-transfer/1".equals(pb.optString("schema"))
                        &&pin(pb).equals(profile.optString("digest"))
                        &&Boolean.FALSE.equals(pb.opt("historicalValuesRetained"))&&Boolean.FALSE.equals(pb.opt("externalEffectsAuthorized"))
                        &&Boolean.FALSE.equals(pb.opt("actualCounterfactualPeerValuesRetained"))
                        &&Boolean.TRUE.equals(pb.opt("actualCurrentOriginalDiagnosisNotIndependentCandidateQualification")))
                    descriptor.put("actualValueFreeWorkflowCausalDiagnosisProfile",profile)
                        .put("causalDiagnosisProfileSearchPriorOnly",true);
            }
            if(competition!=null){descriptor.put("freshIncumbentCompetitionDisposition",competition.getString("recommendedRetention"));
                if("reuse-existing-equally-qualified-incumbent".equals(competition.opt("recommendedRetention")))descriptor.put("preferredExistingCompetenceDigest",competition.getString("preferredExistingCompetenceDigest"));
                else if("replace-exact-incumbent-after-owner-review".equals(competition.opt("recommendedRetention")))descriptor.put("exactImprovedIncumbentCapsuleDigest",competition.getString("exactImprovedIncumbentCapsuleDigest"))
                    .put("actualFreshIncumbentCompetitionReceiptPin",pin(competition)).put("actualFreshIndependentPredecessorImprovement",true);
                if(competition.optJSONObject("actualHistoricalRegressionReceipt")!=null&&"replace-exact-incumbent-after-owner-review".equals(competition.opt("recommendedRetention")))descriptor.put("actualCumulativeHistoricalNonregressionVerified",true);
                JSONObject mechanism=competition.optJSONObject("actualIndependentlyBoundHistoricalMechanismPreservation");
                if(mechanism!=null&&"replace-exact-incumbent-after-owner-review".equals(competition.opt("recommendedRetention")))descriptor.put("actualIndependentlyBoundHistoricalMechanismsVerified",true).put("actualHistoricalMechanismPreservationReceiptDigest",mechanism.getString("digest"));}

        }else{
            JSONObject body=artifact.getJSONObject("body");
            descriptor.put("originalObjective",body.optString("originalObjective",row.optString("objective")))
                .put("historicalSourceTruthQualified",false).put("requiresFreshOriginalSourceBindings",true);
        }
        return new Origin(id,resultPin,originalConversation,artifact,kind,pin(assessment),sources,work,descriptor,baseline);
    }
    private static JSONObject active(ControlCognitiveStore store,String project,String name)throws Exception{
        JSONObject rows=store.scopedHostPropertyRecords(project,PREDICATE);JSONObject found=null;
        for(var it=rows.keys();it.hasNext();){
            JSONObject r=rows.getJSONObject(it.next());
            if(!name.equals(r.optString("subject"))||!r.optBoolean("active",true))continue;
            if(!SCHEMA.equals(r.optString("native_origin"))||found!=null)throw new SecurityException("Ambiguous retained project competence.");
            found=r;
        }
        return found;
    }
    static boolean supportsRetention(JSONObject full){
        JSONObject r=full.optJSONObject("nativeContinuationResult");if(r==null)r=full;
        String state=r.optString("state");JSONObject body=r.optJSONObject("body");
        return ControlSourceSystemQualification.wholeProjectCandidates(full,r).length()>0||qualifiedStudyComponents(full,r).length()>0||qualifiedWholeStudy(full,r)||java.util.Set.of("acquired-source-derived-workflow-competence","composite-skill-independent-assessment-passed","whole-workflow-differential-improvement-qualified","cross-project-native-competence-independently-requalified","cross-project-source-method-freshly-supported","cross-project-relational-abstraction-fresh-source-supported").contains(state)
            ||ControlSourceSystemQualification.nativeQualifiedState(r)&&r.optJSONObject("portableNativeSystemSkill")!=null&&full.optBoolean("hostOriginalCompetenceSourcesRevalidated")
            ||full.optJSONObject("sourceWorkSkill")!=null&&full.optBoolean("originalObservationsReplayed")
            ||body!=null&&("asterion.control.original-source-research-synthesis/1".equals(body.opt("schema"))&&body.optJSONObject("portableMethodCandidate")!=null&&full.optBoolean("hostSourceSynthesisMethodInputsRevalidated")
            ||"asterion.control.explanatory-research-agenda/1".equals(body.opt("schema"))&&body.optJSONObject("reusableResearchSkill")!=null
            ||"asterion.control.knowledge-competence-revision/1".equals(body.opt("schema"))&&body.optJSONObject("selectedReusableAbstraction")!=null);
    }
    static JSONObject reviewFromWork(ControlCognitiveTasks tasks,ControlCognitiveStore store,String task,String resultPin,String name,ControlNativeCognition.Kernel call)throws Exception{
        return reviewFromWork(tasks,store,task,resultPin,name,"",call);
    }
    static JSONObject reviewFromWork(ControlCognitiveTasks tasks,ControlCognitiveStore store,String task,String resultPin,String name,String artifactDigest,ControlNativeCognition.Kernel call)throws Exception{
        JSONObject row=tasks.task(task),request=row.getJSONObject("request");
        String project=request.optString("project","General"),conversation=request.optString("conversation_id","");
        if(conversation.isBlank())conversation="project-origin-work:"+task;
        JSONObject previous=active(store,project,name);
        return review(tasks,store,project,conversation,name,task,resultPin,previous==null?"":previous.getString("id"),artifactDigest,call);
    }
    static JSONObject reviewRollbackFromWork(ControlCognitiveTasks tasks,ControlCognitiveStore store,String task,String resultPin,ControlNativeCognition.Kernel call)throws Exception{
        JSONObject row=tasks.task(task),request=row.getJSONObject("request"),result=row.getJSONObject("result"),scope=request.getJSONObject("reviewedProjectCompetence");
        String project=scope.getString("project"),name=scope.getString("alias"),record=result.getString("recordId");
        if(!OP.equals(request.opt("operation"))||!tasks.reviewedResultCurrent(task,resultPin,project,"")||!SCHEMA.equals(result.opt("schema")))throw new SecurityException("Exact original retained competence Work changed.");
        JSONObject current=active(store,project,name);
        if(current==null||!record.equals(current.getString("id")))throw new SecurityException("The selected competence is not the current retained revision.");
        return reviewRollback(tasks,store,project,name,record,current.getJSONObject("value").getString("predecessorRecord"),call);
    }
    static JSONObject review(ControlCognitiveTasks tasks,ControlCognitiveStore store,String project,String originalConversation,String name,
                             String task,String resultPin,String expectedPriorRecord,ControlNativeCognition.Kernel call)throws Exception{
        return review(tasks,store,project,originalConversation,name,task,resultPin,expectedPriorRecord,"",call);
    }
    static JSONObject review(ControlCognitiveTasks tasks,ControlCognitiveStore store,String project,String originalConversation,String name,
                             String task,String resultPin,String expectedPriorRecord,String requestedArtifactDigest,ControlNativeCognition.Kernel call)throws Exception{
        if(project.isBlank()||originalConversation.isBlank()||!alias(name))throw new SecurityException("Choose exact original project skill identity.");
        Origin original=origin(tasks,store,project,originalConversation,task,resultPin,requestedArtifactDigest,call,true);
        String preferred=original.descriptor.optString("preferredExistingCompetenceDigest","");
        if(sha(preferred)){JSONObject retained=store.scopedHostPropertyRecords(project,PREDICATE);
            for(var it=retained.keys();it.hasNext();){JSONObject r=retained.getJSONObject(it.next()),v=r.optJSONObject("value");
                if(r.optBoolean("active",true)&&v!=null&&preferred.equals(v.opt("artifactDigest"))){
                    try{live(tasks,store,project,r,call);}catch(Exception withdrawn){continue;}
                    throw new SecurityException("The same external capability already passes these fresh original cases as retained project competence "+r.optString("subject")+". Reuse that incumbent instead of retaining a redundant active copy.");
                }}
        }
        JSONObject prior=active(store,project,name);
        String previous=prior==null?"":prior.getString("id");
        if(!previous.equals(expectedPriorRecord==null?"":expectedPriorRecord))throw new SecurityException("Existing project competence revision changed; select exact predecessor.");
        if(prior!=null){
            String old=prior.getJSONObject("value").getString("artifactDigest");
            if(old.equals(original.artifact.getString("digest")))throw new SecurityException("Exact competence is already retained.");
            if(original.descriptor.optBoolean("actualHarvestedExactPredecessorFromSameWorkOnly")){
                JSONObject pv=prior.getJSONObject("value");
                if(!original.task.equals(pv.optString("originTaskId"))||!original.resultPin.equals(pv.optString("originResultPin"))||!pv.optString("predecessorRecord","").isEmpty())
                    throw new SecurityException("The terminal harvest may replace only its exact same-Work original graph with no unreviewed earlier historical coverage.");
            }
            if(!"native-computation".equals(original.kind)||!old.equals(original.replacedBaselineDigest)||!original.descriptor.optBoolean("actualCumulativeHistoricalNonregressionVerified"))
                throw new SecurityException("A fresh independently assessed differential improvement of the exact incumbent capability is required to replace an active project competence.");
            if(original.descriptor.has("actualFreshIncumbentCompetitionReceiptPin")&&!original.descriptor.optBoolean("actualIndependentlyBoundHistoricalMechanismsVerified"))
                throw new SecurityException("Keep the independently assessed new contender separately until previously qualified reusable mechanisms have exact preservation evidence.");
        }
        JSONObject scope=new JSONObject().put("schema",AUTH).put("project",project).put("originalConversation",originalConversation)
            .put("retentionAction",prior==null?"retain":"replace").put("alias",name).put("originTaskId",task).put("originResultPin",resultPin)
            .put("artifactKind",original.kind).put("artifactDigest",original.artifact.getString("digest"))
            .put("qualificationReceiptPin",original.qualificationPin).put("descriptor",original.descriptor)
            .put("sourceDependencies",original.sources).put("hostEvidenceTaskDependencies",new JSONArray().put(task))
            .put("expectedPriorRecord",previous).put("expectedPriorRecordPin",prior==null?"":pin(prior))
            .put("historicalSourceValuesCopiedIntoRegistry",false).put("externalEffectsAuthorized",false);
        for(int i=0;i<original.workDependencies.length();i++)scope.getJSONArray("hostEvidenceTaskDependencies").put(original.workDependencies.getString(i));
        scope.put("hostEvidenceTaskDependencies",unique(scope.getJSONArray("hostEvidenceTaskDependencies")));
        return scope.put("reviewDigest",pin(scope));
    }
    static JSONObject reviewRollback(ControlCognitiveTasks tasks,ControlCognitiveStore store,String project,String name,String activeId,String restoredId,
                                     ControlNativeCognition.Kernel call)throws Exception{
        JSONObject current=active(store,project,name);
        if(current==null||!activeId.equals(current.getString("id"))||
            !restoredId.equals(current.getJSONObject("value").optString("predecessorRecord")))
            throw new SecurityException("Select the exact retained rollback predecessor of the current competence.");
        JSONObject prior=store.scopedHostPropertyRecords(project,PREDICATE).optJSONObject(restoredId);
        if(prior==null||prior.optBoolean("active",true)||!SCHEMA.equals(prior.optString("native_origin"))||!name.equals(prior.optString("subject")))
            throw new SecurityException("Original independently qualified rollback competence is unavailable.");
        JSONObject old=prior.getJSONObject("value");decisionCurrent(store,project,old);
        Origin original=origin(tasks,store,project,old.getString("originConversation"),old.getString("originTaskId"),old.getString("originResultPin"),old.getString("artifactDigest"),call,true);
        if(!old.getString("artifactDigest").equals(original.artifact.getString("digest"))||
            !old.getString("qualificationReceiptPin").equals(original.qualificationPin))
            throw new SecurityException("Original rollback competence source assessment was revoked.");
        JSONObject scope=new JSONObject().put("schema",AUTH).put("project",project).put("originalConversation",original.conversation)
            .put("retentionAction","rollback").put("alias",name).put("originTaskId",original.task).put("originResultPin",original.resultPin)
            .put("artifactKind",original.kind).put("artifactDigest",original.artifact.getString("digest")).put("qualificationReceiptPin",original.qualificationPin)
            .put("descriptor",original.descriptor).put("sourceDependencies",original.sources)
            .put("hostEvidenceTaskDependencies",new JSONArray().put(original.task))
            .put("expectedPriorRecord",activeId).put("expectedPriorRecordPin",pin(current)).put("rollbackTargetRecord",restoredId).put("rollbackTargetRecordPin",pin(prior))
            .put("historicalSourceValuesCopiedIntoRegistry",false).put("externalEffectsAuthorized",false);
        for(int i=0;i<original.workDependencies.length();i++)scope.getJSONArray("hostEvidenceTaskDependencies").put(original.workDependencies.getString(i));
        scope.put("hostEvidenceTaskDependencies",unique(scope.getJSONArray("hostEvidenceTaskDependencies")));
        return scope.put("reviewDigest",pin(scope));
    }
    static JSONObject admit(ControlCognitiveTasks tasks,ControlCognitiveStore store,JSONObject scope,ControlNativeCognition.Kernel call)throws Exception{
        JSONObject fresh="rollback".equals(scope.optString("retentionAction"))?
            reviewRollback(tasks,store,scope.getString("project"),scope.getString("alias"),scope.getString("expectedPriorRecord"),scope.getString("rollbackTargetRecord"),call):
            review(tasks,store,scope.getString("project"),scope.getString("originalConversation"),scope.getString("alias"),
                scope.getString("originTaskId"),scope.getString("originResultPin"),scope.getString("expectedPriorRecord"),scope.getString("artifactDigest"),call);
        if(!pin(fresh).equals(pin(scope)))throw new SecurityException("Original project competence retention review changed.");
        return new JSONObject().put("operation",OP).put("hostProjectCompetenceAuthority",AUTH).put("reviewedProjectCompetence",fresh)
            .put("project",fresh.getString("project")).put("sourceDependencies",fresh.getJSONArray("sourceDependencies"))
            .put("hostEvidenceTaskDependencies",fresh.getJSONArray("hostEvidenceTaskDependencies")).put("memory_bytes",128L<<20);
    }
    private static JSONObject value(JSONObject scope)throws Exception{
        return new JSONObject().put("schema",SCHEMA).put("project",scope.getString("project")).put("alias",scope.getString("alias"))
            .put("originConversation",scope.getString("originalConversation")).put("originTaskId",scope.getString("originTaskId"))
            .put("originResultPin",scope.getString("originResultPin")).put("artifactKind",scope.getString("artifactKind")).put("artifactDigest",scope.getString("artifactDigest"))
            .put("qualificationReceiptPin",scope.getString("qualificationReceiptPin")).put("descriptor",scope.getJSONObject("descriptor"))
            .put("sourceDependencies",scope.getJSONArray("sourceDependencies")).put("hostEvidenceTaskDependencies",scope.getJSONArray("hostEvidenceTaskDependencies"))
            .put("predecessorRecord",scope.getString("expectedPriorRecord")).put("retentionAction",scope.getString("retentionAction"))
            .put("rollbackRestoredRecord",scope.optString("rollbackTargetRecord",""))
            .put("ownerRetentionDecisionSource","project-competence-approval:"+scope.getString("reviewDigest"))
            .put("historicalSourceValuesCopiedIntoRegistry",false)
            .put("externalEffectsAuthorized",false);
    }
    static JSONObject quantum(ControlCognitiveTasks tasks,ControlCognitiveStore store,JSONObject request,ControlNativeCognition.Kernel call)throws Exception{
        if(!OP.equals(request.optString("operation"))||!AUTH.equals(request.optString("hostProjectCompetenceAuthority")))
            throw new SecurityException("Exact approved project competence retention required.");
        JSONObject scope=request.getJSONObject("reviewedProjectCompetence");
        String project=scope.getString("project"),name=scope.getString("alias");
        JSONObject retained=value(scope);String id="project-competence:"+pin(retained);
        JSONObject already=store.scopedHostPropertyRecords(project,PREDICATE).optJSONObject(id);
        if(already!=null&&already.optBoolean("active",true)&&pin(already.getJSONObject("value")).equals(pin(retained))){
            // Exact idempotent Work recovery must still validate original source.
            live(tasks,store,project,already,call);
            return result(id,retained);
        }
        JSONObject expected=admit(tasks,store,scope,call),stable=new JSONObject(request.toString());
        for(String k:new String[]{"requestId","grant","memoryBytes"})stable.remove(k);
        if(!pin(expected).equals(pin(stable)))throw new SecurityException("Exact approved project competence request changed.");
        // Original Work receipt may itself be the only qualified source
        // (e.g. a blind local experiment). Store the actual owner-reviewed
        // retention decision as an evidence anchor, not copied source data.
        String decisionId=retained.getString("ownerRetentionDecisionSource");
        JSONObject decision=new JSONObject().put("schema","asterion.control.project-competence-owner-retention-decision/1")
            .put("reviewDigest",scope.getString("reviewDigest")).put("originTaskId",scope.getString("originTaskId"))
            .put("originResultPin",scope.getString("originResultPin")).put("artifactDigest",scope.getString("artifactDigest"))
            .put("qualificationReceiptPin",scope.getString("qualificationReceiptPin")).put("retentionAction",scope.getString("retentionAction"))
            .put("originalProjectScopeApproved",true).put("rawHistoricalSourceValuesRetained",false).put("externalEffectsAuthorized",false);
        store.apply("source.put",new JSONObject().put("id",decisionId).put("kind","owner_decision").put("project",project)
            .put("title","Owner reviewed reusable project competence").put("revision",decisionId).put("text",decision.toString())
            .put("retention","project").put("sourceRoots",scope.getJSONArray("sourceDependencies")),"project:"+project);
        JSONArray supports=new JSONArray(scope.getJSONArray("sourceDependencies").toString()).put(decisionId);
        JSONArray previous=new JSONArray();String p=scope.getString("expectedPriorRecord");if(!p.isEmpty())previous.put(p);
        JSONObject record=new JSONObject().put("id",id).put("project",project).put("subject",name).put("predicate",PREDICATE)
            .put("native_origin",SCHEMA).put("value",retained).put("epistemic","inference").put("source_ids",supports)
            .put("supersedes",previous);
        store.apply("native.context.publish",new JSONObject().put("context",record),"project:"+project);
        JSONObject current=active(store,project,name);
        if(current==null||!id.equals(current.optString("id"))||!pin(current.getJSONObject("value")).equals(pin(retained)))
            throw new SecurityException("Project competence retention did not establish exact active registry record.");
        return result(id,retained);
    }
    private static JSONObject result(String id,JSONObject retained)throws Exception{
        return new JSONObject().put("schema",SCHEMA).put("state","project-competence-retained").put("recordId",id).put("project",retained.getString("project")).put("alias",retained.getString("alias")).put("predecessorRecord",retained.getString("predecessorRecord")).put("descriptor",retained.getJSONObject("descriptor"))
            .put("sourceDependencies",new JSONArray(retained.getJSONArray("sourceDependencies").toString()).put(retained.getString("ownerRetentionDecisionSource")))
            .put("hostEvidenceTaskDependencies",retained.getJSONArray("hostEvidenceTaskDependencies"))
            .put("actualProjectCompetencePointerRetained",true).put("actualPreviouslyQualifiedCompetenceRestored","rollback".equals(retained.optString("retentionAction")))
            .put("historicalSourceValuesCopiedIntoRegistry",false)
            .put("externalEffectsAuthorized",false).put("complete",true).put("objectiveComplete",false);
    }
    private static Origin live(ControlCognitiveTasks tasks,ControlCognitiveStore store,String project,JSONObject record,ControlNativeCognition.Kernel call)throws Exception{
        JSONObject v=record.getJSONObject("value");
        if(!record.optBoolean("active",true)||!SCHEMA.equals(record.optString("native_origin"))||!SCHEMA.equals(v.optString("schema"))||
            !("project-competence:"+pin(v)).equals(record.optString("id"))||!project.equals(v.optString("project")))
            throw new SecurityException("Original retained project competence record changed.");
        decisionCurrent(store,project,v);
        Origin original=origin(tasks,store,project,v.getString("originConversation"),v.getString("originTaskId"),v.getString("originResultPin"),v.getString("artifactDigest"),call,false);
        if(!original.artifact.getString("digest").equals(v.getString("artifactDigest"))||!original.qualificationPin.equals(v.getString("qualificationReceiptPin"))||
            !pin(original.descriptor).equals(pin(v.getJSONObject("descriptor"))))
            throw new SecurityException("Original retained competence assessment changed.");
        return original;
    }
    private static void decisionCurrent(ControlCognitiveStore store,String project,JSONObject v)throws Exception{
        String decisionId=v.getString("ownerRetentionDecisionSource");
        JSONObject decision=store.sourceSnapshot(decisionId);
        if(decision==null||!"owner_decision".equals(decision.optString("kind"))||!project.equals(decision.optString("project")))
            throw new SecurityException("Original project competence retention decision withdrawn.");
        JSONObject basis=new JSONObject(decision.getString("text"));
        if(!v.getString("artifactDigest").equals(basis.optString("artifactDigest"))||
            !v.getString("originResultPin").equals(basis.optString("originResultPin"))||!basis.optBoolean("originalProjectScopeApproved"))
            throw new SecurityException("Original project competence retention basis changed.");
    }
    /** Exact source-content provenance for a retained method's transfer to
     * fresh originals. This projects only source SHA identities; no archived
     * original bodies or past result values are imported into chat. */
    private static JSONArray methodOriginalContentPins(ControlCognitiveTasks tasks,ControlCognitiveStore store,Origin original)throws Exception{
        LinkedHashSet<String> pins=new LinkedHashSet<>(),roots=new LinkedHashSet<>();
        for(int i=0;i<original.sources.length();i++)roots.add(original.sources.getString(i));
        JSONObject metadata=store.sourceMetadataFor(roots);
        for(String root:roots){JSONObject row=metadata.optJSONObject(root);if(row!=null&&sha(row.optString("sha256")))pins.add(row.getString("sha256"));}
        JSONObject artifactBody=original.artifact.getJSONObject("body");JSONArray inherited=artifactBody.optJSONArray("originalSourceContentPins");
        if(inherited!=null)for(int i=0;i<inherited.length();i++){String p=inherited.getString(i);if(sha(p))pins.add(p);}
        JSONObject full=tasks.task(original.task).getJSONObject("result"),result=full.optJSONObject("nativeContinuationResult");if(result==null)result=full;
        JSONObject body=result.optJSONObject("body");if(body!=null){
            JSONObject inventory=body.optJSONObject("sourceInventory");if(inventory!=null)for(var it=inventory.keys();it.hasNext();){JSONObject x=inventory.optJSONObject(it.next());if(x!=null&&sha(x.optString("sourceSha256")))pins.add(x.getString("sourceSha256"));if(x!=null){JSONArray upstream=x.optJSONArray("originalIndependentWitnessSha256s");for(int j=0;upstream!=null&&j<upstream.length();j++)if(sha(upstream.getString(j)))pins.add(upstream.getString(j));}}
            for(String key:new String[]{"actualTypedFieldWitnesses","exactOriginalPassages"}){JSONArray rows=body.optJSONArray(key);if(rows!=null)for(int i=0;i<rows.length();i++){JSONObject source=rows.getJSONObject(i).optJSONObject("source");if(source!=null&&sha(source.optString("sourceSha256")))pins.add(source.getString("sourceSha256"));if(source!=null){JSONArray upstream=source.optJSONArray("originalIndependentWitnessSha256s");for(int j=0;upstream!=null&&j<upstream.length();j++)if(sha(upstream.getString(j)))pins.add(upstream.getString(j));}}}
        }
        JSONObject lease=full.optJSONObject("crossProjectOriginLease");JSONArray old=lease==null?null:lease.optJSONArray("originOriginalContentPins");
        if(old!=null)for(int i=0;i<old.length();i++){String p=old.getString(i);if(sha(p))pins.add(p);}
        return new JSONArray(pins);
    }
    private record RankedRecord(JSONObject record,int relevance,String contract){}
    private static LinkedHashSet<String> terms(String text){
        LinkedHashSet<String> out=new LinkedHashSet<>();
        for(String word:text.toLowerCase(Locale.ROOT).split("[^\\p{L}\\p{N}]+"))if(!word.isBlank())out.add(word);
        return out;
    }
    private static void roleNames(Object value,LinkedHashSet<String> out){
        if(value instanceof JSONObject object){for(var it=object.keys();it.hasNext();){String key=it.next();Object x=object.opt(key);
            if("fields".equals(key)||"properties".equals(key)||"roles".equals(key)){if(x instanceof JSONObject fields)for(var names=fields.keys();names.hasNext();)out.addAll(terms(names.next()));}
            if(("logicalRole".equals(key)||"role".equals(key)||"name".equals(key)||"actualExactOriginalTerminalOutputRole".equals(key))&&x instanceof String v)out.addAll(terms(v));
            if(x instanceof JSONObject||x instanceof JSONArray)roleNames(x,out);
        }}else if(value instanceof JSONArray array){for(int i=0;i<array.length();i++)roleNames(array.opt(i),out);}
    }
    /** Inert metadata orders retrieval; it is never an invocation or a
     * qualification. Every admitted candidate reopens its exact live Work. */
    private static int relevance(JSONObject descriptor,String alias,String objective){
        String lower=objective.toLowerCase(Locale.ROOT),name=alias.toLowerCase(Locale.ROOT);
        LinkedHashSet<String> requested=terms(objective),description=terms(descriptor.optString("originalObjective")),roles=new LinkedHashSet<>();
        roleNames(descriptor.optJSONObject("externalInputShape"),roles);roleNames(descriptor.optJSONObject("outputShape"),roles);
        for(String field:new String[]{"actualExactOriginalTerminalOutputRole","requiredLogicalRole","logicalRole"})roles.addAll(terms(descriptor.optString(field)));
        int score=lower.contains(name)?1000:0;
        for(String w:requested){if(terms(name).contains(w))score+=30;if(roles.contains(w))score+=20;if(description.contains(w))score+=3;}
        return score;
    }
    private static String retrievalContract(JSONObject descriptor)throws Exception{
        return pin(new JSONObject().put("kind",descriptor.optString("artifactKind")).put("input",descriptor.opt("externalInputShape")).put("output",descriptor.opt("outputShape"))
            .put("terminal",descriptor.opt("actualExactOriginalTerminalOutputRole")).put("methodRole",descriptor.opt("requiredLogicalRole")));
    }
    private static long utf8(Object value){return String.valueOf(value).getBytes(java.nio.charset.StandardCharsets.UTF_8).length;}
    static JSONObject catalog(ControlCognitiveTasks tasks,ControlCognitiveStore store,String project,String objective,int limit,ControlNativeCognition.Kernel call)throws Exception{
        return catalog(tasks,store,project,objective,limit,6L*1024*1024,call);
    }
    static JSONObject catalog(ControlCognitiveTasks tasks,ControlCognitiveStore store,String project,String objective,int limit,long maximumCapsuleBytes,ControlNativeCognition.Kernel call)throws Exception{
        return catalog(tasks,store,project,objective,limit,maximumCapsuleBytes,false,call);
    }
    /** A foreground read-only embodiment may reuse only owner-retained
     * pure native computations in the already selected project. Do not
     * reopen source-work methods or their underlying documents/services. */
    static JSONObject pureNativeCatalog(ControlCognitiveTasks tasks,ControlCognitiveStore store,String project,String objective,long maximumCapsuleBytes,ControlNativeCognition.Kernel call)throws Exception{
        return catalog(tasks,store,project,objective,0,maximumCapsuleBytes,true,call);
    }
    private static JSONObject catalog(ControlCognitiveTasks tasks,ControlCognitiveStore store,String project,String objective,int limit,long maximumCapsuleBytes,boolean nativeOnly,ControlNativeCognition.Kernel call)throws Exception{
        JSONObject rows=store.scopedHostPropertyRecords(project,PREDICATE);
        ArrayList<RankedRecord> candidates=new ArrayList<>();int stale=0;
        for(var it=rows.keys();it.hasNext();){
            JSONObject r=rows.getJSONObject(it.next());if(!r.optBoolean("active",true))continue;
            JSONObject v=r.optJSONObject("value"),descriptor=v==null?null:v.optJSONObject("descriptor");
            if(descriptor==null||!project.equals(v.optString("project"))||!SCHEMA.equals(v.optString("schema"))){stale++;continue;}
            if(nativeOnly&&!"native-computation".equals(descriptor.optString("artifactKind")))continue;
            candidates.add(new RankedRecord(r,relevance(descriptor,r.getString("subject"),objective),retrievalContract(descriptor)));
        }
        candidates.sort(Comparator.comparingInt(RankedRecord::relevance).reversed().thenComparing(x->x.record.optString("subject")));
        // Round-robin structural contracts among the same relevance cohort.
        // Ranking is not a cutoff: every candidate can compete for actual bytes.
        TreeMap<Integer,java.util.LinkedHashMap<String,java.util.ArrayDeque<RankedRecord>>> cohorts=new TreeMap<>(Collections.reverseOrder());
        for(RankedRecord item:candidates)cohorts.computeIfAbsent(item.relevance(),ignored->new java.util.LinkedHashMap<>()).computeIfAbsent(item.contract(),ignored->new java.util.ArrayDeque<>()).add(item);
        ArrayList<RankedRecord> ordered=new ArrayList<>();
        for(var group:cohorts.values()){boolean progress;do{progress=false;for(var queue:group.values())if(!queue.isEmpty()){ordered.add(queue.removeFirst());progress=true;}}while(progress);}
        JSONObject capsules=new JSONObject(),methods=new JSONObject();JSONArray descriptors=new JSONArray(),pins=new JSONArray(),methodPins=new JSONArray();long bytes=0;
        LinkedHashSet<String> roots=new LinkedHashSet<>();int deferred=0;long allowance=Math.max(0,maximumCapsuleBytes);
        for(RankedRecord item:ordered){
            if(Thread.currentThread().isInterrupted())throw new InterruptedException("Retained competence retrieval cancelled.");
            if(bytes>=allowance){deferred++;continue;}
            JSONObject record=item.record();String name=record.getString("subject");Origin original;
            try{original=live(tasks,store,project,record,call);}catch(InterruptedException stopped){throw stopped;}catch(Exception withdrawn){stale++;continue;}
            if(nativeOnly&&!"native-computation".equals(original.kind)){stale++;continue;}
            JSONArray sourcePins=new JSONArray(original.sources.toString()).put(record.getJSONObject("value").getString("ownerRetentionDecisionSource"));
            JSONObject identity=new JSONObject().put("recordId",record.getString("id")).put("recordPin",pin(record))
                .put("originTaskId",original.task).put("originResultPin",original.resultPin).put("artifactDigest",original.artifact.getString("digest"))
                .put("sourceDependencies",sourcePins);
            String predecessor=record.getJSONObject("value").optString("predecessorRecord","");
            if(!predecessor.isBlank())identity.put("recoverablePredecessorRecord",predecessor);
            if(!"native-computation".equals(original.kind))identity.put("originalSourceContentPins",methodOriginalContentPins(tasks,store,original));
            JSONObject descriptor=new JSONObject(original.descriptor.toString()).put("alias",name).put("sourceWorkIdentity",identity)
                .put("currentProjectScoped",true).put("actualInvocationArtifactAdmitted",true).put("externalEffectsAuthorized",false);
            long charge=utf8(original.artifact)+utf8(descriptor)+utf8(identity)+utf8(sourcePins)+utf8(name)+128;
            if(charge>allowance-bytes){deferred++;continue;}
            descriptors.put(descriptor);
            if("native-computation".equals(original.kind)){capsules.put("project:"+name,original.artifact);pins.put(identity);}
            else{methods.put("project:"+name,original.artifact);methodPins.put(identity);}
            bytes+=charge;for(int j=0;j<sourcePins.length();j++)roots.add(sourcePins.getString(j));
        }
        return new JSONObject().put("schema","asterion.control.transient-qualified-project-competence-catalog/1").put("project",project)
            .put("capsules",capsules).put("descriptors",descriptors).put("capsulePins",pins).put("methods",methods).put("methodPins",methodPins)
            .put("sourceDependencies",new JSONArray(roots)).put("actualProjectCompetenceResourceAdmission",new JSONObject()
                .put("actualOriginalRetainedRecordsConsidered",candidates.size()).put("actualWholeArtifactPlusProvenanceBytes",bytes)
                .put("actualResourceReservationBytes",allowance).put("actualDeferredRecordCount",deferred).put("actualWithdrawnOrInvalidRecordCount",stale)
                .put("actualAllRetainedRecordsExposed",deferred==0&&stale==0).put("actualInertIntentRoleRankingNotInvocationAuthority",true))
            .put("historicalValuesAreNotInvocationDefaults",true).put("externalEffectsAuthorized",false);
    }
    static void requirePureNativeCatalog(String project,JSONObject value)throws Exception{
        if(value==null||!project.equals(value.optString("project"))||!"asterion.control.transient-qualified-project-competence-catalog/1".equals(value.optString("schema"))||
            !Boolean.FALSE.equals(value.opt("externalEffectsAuthorized"))||!Boolean.TRUE.equals(value.opt("historicalValuesAreNotInvocationDefaults"))||
            value.optJSONObject("capsules")==null||value.optJSONArray("capsulePins")==null||value.getJSONObject("capsules").length()!=value.getJSONArray("capsulePins").length()||
            value.optJSONObject("methods")==null||value.getJSONObject("methods").length()!=0||value.optJSONArray("methodPins")==null||value.getJSONArray("methodPins").length()!=0)throw new SecurityException("Exact pure project computation scope required.");
        JSONArray descriptors=value.getJSONArray("descriptors");if(descriptors.length()!=value.getJSONArray("capsulePins").length())throw new SecurityException("Pure retained computation descriptor correspondence changed.");
        for(int i=0;i<descriptors.length();i++)if(!"native-computation".equals(descriptors.getJSONObject(i).optString("artifactKind"))||!Boolean.TRUE.equals(descriptors.getJSONObject(i).opt("portablePureExecution")))throw new SecurityException("Non-computation method in a pure foreground catalog.");
    }
    static JSONObject combinePureNativeCatalog(String project,JSONObject prior,JSONObject fresh)throws Exception{
        if(prior==null){requirePureNativeCatalog(project,fresh);return fresh;}
        if(fresh==null){requirePureNativeCatalog(project,prior);return prior;}
        requirePureNativeCatalog(project,prior);requirePureNativeCatalog(project,fresh);
        JSONObject capsules=new JSONObject();JSONArray pins=new JSONArray(),descriptors=new JSONArray();LinkedHashSet<String> roots=new LinkedHashSet<>();java.util.Map<String,JSONObject> known=new java.util.LinkedHashMap<>();
        for(JSONObject catalog:new JSONObject[]{prior,fresh}){
            JSONArray ds=catalog.getJSONArray("descriptors");
            for(int i=0;i<ds.length();i++){
                JSONObject d=ds.getJSONObject(i),p=d.getJSONObject("sourceWorkIdentity"),cap=catalog.getJSONObject("capsules").getJSONObject("project:"+d.getString("alias"));
                String alias="project:"+d.getString("alias");JSONObject old=known.putIfAbsent(alias,p);
                if(old!=null){if(!pin(old).equals(pin(p))||!pin(capsules.getJSONObject(alias)).equals(pin(cap)))throw new SecurityException("Previously admitted pure competence changed within the live foreground scope.");continue;}
                capsules.put(alias,cap);pins.put(p);descriptors.put(d);JSONArray source=p.getJSONArray("sourceDependencies");for(int j=0;j<source.length();j++)roots.add(source.getString(j));
            }
        }
        JSONObject admission=fresh.optJSONObject("actualProjectCompetenceResourceAdmission");admission=admission==null?new JSONObject():new JSONObject(admission.toString());
        admission.put("actualPriorExactPinnedNativeCapsulesReused",prior.getJSONArray("capsulePins").length()).put("actualInertIntentRoleRankingNotInvocationAuthority",true).put("actualPureForegroundCatalogOnly",true);
        return new JSONObject().put("schema","asterion.control.transient-qualified-project-competence-catalog/1").put("project",project)
            .put("capsules",capsules).put("capsulePins",pins).put("descriptors",descriptors).put("methods",new JSONObject()).put("methodPins",new JSONArray())
            .put("sourceDependencies",new JSONArray(roots)).put("actualProjectCompetenceResourceAdmission",admission).put("historicalValuesAreNotInvocationDefaults",true).put("externalEffectsAuthorized",false);
    }
    /** Construction-only migration of the exact one recoverable predecessor.
     * A successor does not erase its predecessor's original qualification,
     * but neither does this lease restore its invocation alias or authority.
     * The old program is only an original source candidate in new native
     * synthesis; fresh source-disjoint assessment remains mandatory. */
    private static final String PREDECESSOR_SOURCE_SCHEMA="asterion.control.project-recoverable-predecessor-synthesis-sources/1";
    private record PredecessorChoice(JSONObject successor,JSONObject previous,int relevance,String contract){}
    private record PredecessorSource(JSONObject identity,JSONObject artifact,JSONArray sourceRoots,JSONArray workDependencies){}
    private static String executableRoleGraphPin(JSONObject capsule)throws Exception{
        JSONObject body=capsule.getJSONObject("body");JSONArray stages=body.getJSONArray("stages"),code=new JSONArray();
        for(int i=0;i<stages.length();i++){JSONObject stage=stages.getJSONObject(i);
            code.put(new JSONObject().put("id",stage.getString("id")).put("programDigest",stage.getString("programDigest"))
                .put("inputShape",stage.getJSONObject("inputShape")).put("outputShape",stage.getJSONObject("outputShape")));}
        return pin(new JSONObject().put("stages",code).put("links",body.getJSONArray("links"))
            .put("externalInputShape",body.getJSONObject("externalInputShape")).put("outputShape",body.getJSONObject("outputShape")));
    }
    private static Origin recoverableOriginal(ControlCognitiveTasks tasks,ControlCognitiveStore store,String project,JSONObject r,ControlNativeCognition.Kernel call)throws Exception{
        JSONObject v=r.getJSONObject("value");
        if(r.optBoolean("active",true)||!SCHEMA.equals(r.optString("native_origin"))||!SCHEMA.equals(v.optString("schema"))||
            !project.equals(v.optString("project"))||!("project-competence:"+pin(v)).equals(r.optString("id"))||
            !r.getString("subject").equals(v.getString("alias"))||!"native-computation".equals(v.getString("artifactKind")))
            throw new SecurityException("Exact inactive recoverable native predecessor required.");
        decisionCurrent(store,project,v);
        Origin old=origin(tasks,store,project,v.getString("originConversation"),v.getString("originTaskId"),v.getString("originResultPin"),v.getString("artifactDigest"),call,false);
        if(!"native-computation".equals(old.kind)||!v.getString("artifactDigest").equals(old.artifact.getString("digest"))||
            !v.getString("qualificationReceiptPin").equals(old.qualificationPin)||!pin(v.getJSONObject("descriptor")).equals(pin(old.descriptor))||
            !Boolean.TRUE.equals(old.descriptor.opt("portablePureExecution")))
            throw new SecurityException("Original recoverable predecessor qualification changed.");
        return old;
    }
    private static PredecessorSource predecessorSource(ControlCognitiveTasks tasks,ControlCognitiveStore store,String project,
            JSONObject successor,JSONObject previous,ControlNativeCognition.Kernel call)throws Exception{
        if(!successor.optBoolean("active",true)||!successor.getString("subject").equals(previous.getString("subject"))||
            !previous.getString("id").equals(successor.getJSONObject("value").optString("predecessorRecord")))
            throw new SecurityException("Original reviewed successor and direct predecessor changed.");
        Origin current=live(tasks,store,project,successor,call),old=recoverableOriginal(tasks,store,project,previous,call);
        if(!"native-computation".equals(current.kind)||!Boolean.TRUE.equals(current.descriptor.opt("portablePureExecution")))
            throw new SecurityException("Original successor is not a pure retained native mechanism.");
        String oldGraph=executableRoleGraphPin(old.artifact),currentGraph=executableRoleGraphPin(current.artifact);
        if(old.artifact.getString("digest").equals(current.artifact.getString("digest"))||oldGraph.equals(currentGraph))return null;
        String oldId=previous.getString("id"),alias="source-predecessor:"+oldId.substring("project-competence:".length());
        LinkedHashSet<String> originalRoots=new LinkedHashSet<>(),successorRoots=new LinkedHashSet<>(),work=new LinkedHashSet<>();
        for(int i=0;i<old.sources.length();i++)originalRoots.add(old.sources.getString(i));
        for(int i=0;i<current.sources.length();i++)successorRoots.add(current.sources.getString(i));
        originalRoots.add(previous.getJSONObject("value").getString("ownerRetentionDecisionSource"));
        successorRoots.add(successor.getJSONObject("value").getString("ownerRetentionDecisionSource"));
        for(Origin o:new Origin[]{old,current}){work.add(o.task);for(int i=0;i<o.workDependencies.length();i++)work.add(o.workDependencies.getString(i));}
        LinkedHashSet<String> roots=new LinkedHashSet<>(originalRoots);roots.addAll(successorRoots);
        // Some native original sources are exact virtual Work evidence
        // identities rather than separately stored project source rows.
        // Bind both without confusing executable evidence identities with
        // host retention/revocation roots.
        LinkedHashSet<String> executableEvidence=new LinkedHashSet<>();boolean independentlySupported=false;JSONObject oldBody=old.artifact.getJSONObject("body");JSONArray oldStages=oldBody.getJSONArray("stages");
        for(int i=0;i<oldStages.length();i++){JSONArray support=oldStages.getJSONObject(i).optJSONArray("originalEvidenceSources");for(int j=0;support!=null&&j<support.length();j++){JSONObject evidence=support.getJSONObject(j);executableEvidence.add(evidence.getString("sourceId"));independentlySupported|="independent-assessment".equals(evidence.optString("supportKind"));}}
        JSONObject whole=oldBody.optJSONObject("wholeGraphIndependentAssessmentSource");if(whole!=null){executableEvidence.add(whole.getString("sourceId"));independentlySupported|="independent-assessment".equals(whole.optString("supportKind"));}
        if(!independentlySupported||executableEvidence.isEmpty())return null;
        JSONObject identity=new JSONObject().put("nativeSourceAlias",alias).put("originalOwnerProject",project)
            .put("actualCurrentActiveSuccessorRecordId",successor.getString("id")).put("actualCurrentActiveSuccessorRecordPin",pin(successor))
            .put("actualCurrentActiveSuccessorArtifactDigest",current.artifact.getString("digest")).put("actualCurrentActiveSuccessorRoleGraphPin",currentGraph)
            .put("actualExactRecoverablePredecessorRecordId",oldId).put("actualExactRecoverablePredecessorRecordPin",pin(previous))
            .put("actualOriginalPredecessorRoleGraphPin",oldGraph).put("artifactDigest",old.artifact.getString("digest"))
            .put("originTaskId",old.task).put("originResultPin",old.resultPin).put("qualificationReceiptPin",old.qualificationPin)
            .put("actualOriginalOwnerPredecessorDecisionSource",previous.getJSONObject("value").getString("ownerRetentionDecisionSource"))
            .put("actualCurrentOwnerSuccessorDecisionSource",successor.getJSONObject("value").getString("ownerRetentionDecisionSource"))
            .put("actualPriorIndependentNativeQualificationReopened",true).put("actualDistinctOriginalExecutableRoleGraph",true)
            .put("actualPredecessorRemainsInactive",true).put("actualSourceOperatorOnly",true)
            .put("actualOriginalPredecessorExecutableEvidenceSourceIds",new JSONArray(executableEvidence))
            .put("actualOriginalPredecessorConstructionSourceDependencies",new JSONArray(originalRoots))
            .put("actualCurrentSuccessorRetentionLeaseDependencies",new JSONArray(successorRoots))
            .put("actualCurrentSuccessorLeaseIsNotPredecessorComputationalEvidence",true)
            .put("sourceDependencies",new JSONArray(roots)).put("hostEvidenceTaskDependencies",new JSONArray(work))
            .put("directInvocationAuthorized",false).put("activationAuthorized",false).put("externalEffectsAuthorized",false);
        return new PredecessorSource(identity,old.artifact,new JSONArray(roots),new JSONArray(work));
    }
    private static JSONObject predecessorCatalog(String project,String objective,JSONArray identities,JSONObject capsules,
            LinkedHashSet<String> roots,LinkedHashSet<String> tasks,int deferred,int stale,int duplicate)throws Exception{
        JSONObject body=new JSONObject().put("schema",PREDECESSOR_SOURCE_SCHEMA).put("project",project)
            .put("originalObjectiveSha256",NexusLibraryProtocol.hash(objective.getBytes(java.nio.charset.StandardCharsets.UTF_8)))
            .put("actualReopenedRecoverableSourceDonors",identities).put("sourceDependencies",new JSONArray(roots))
            .put("hostEvidenceTaskDependencies",new JSONArray(tasks)).put("actualResourceDeferredOriginalPredecessorCount",deferred)
            .put("actualUnreopenedOriginalPredecessorCount",stale).put("actualRedundantOriginalProgramCount",duplicate)
            .put("actualAcquisitionOnlyOwnerLineageRevalidated",true).put("historicalValuesAreNotInvocationDefaults",true)
            .put("actualFreshIndependentDestinationQualificationRequired",true).put("directInvocationAuthorized",false)
            .put("activationAuthorized",false).put("externalEffectsAuthorized",false);
        return new JSONObject().put("body",body).put("digest",pin(body)).put("capsules",capsules);
    }
    static JSONObject recoverablePredecessorSources(ControlCognitiveTasks tasks,ControlCognitiveStore store,String project,String objective,
            JSONObject activeCapsules,long byteGrant,ControlNativeCognition.Kernel call)throws Exception{
        JSONObject rows=store.scopedHostPropertyRecords(project,PREDICATE);
        ArrayList<PredecessorChoice> candidates=new ArrayList<>();int stale=0,duplicate=0,deferred=0;
        for(var it=rows.keys();it.hasNext();){JSONObject current=rows.getJSONObject(it.next());if(!current.optBoolean("active",true))continue;
            JSONObject v=current.optJSONObject("value");if(v==null||!project.equals(v.optString("project"))||!SCHEMA.equals(v.optString("schema")))continue;
            JSONObject previous=rows.optJSONObject(v.optString("predecessorRecord",""));if(previous==null)continue;
            JSONObject old=previous.optJSONObject("value"),descriptor=old==null?null:old.optJSONObject("descriptor");
            if(descriptor==null||previous.optBoolean("active",true)||!project.equals(old.optString("project"))||!"native-computation".equals(old.optString("artifactKind"))){stale++;continue;}
            candidates.add(new PredecessorChoice(current,previous,relevance(descriptor,previous.getString("subject"),objective),retrievalContract(descriptor)));
        }
        candidates.sort(Comparator.comparingInt(PredecessorChoice::relevance).reversed().thenComparing(PredecessorChoice::contract).thenComparing(r->r.previous().optString("id")));
        LinkedHashSet<String> roots=new LinkedHashSet<>(),work=new LinkedHashSet<>(),knownDigests=new LinkedHashSet<>(),knownGraphs=new LinkedHashSet<>();
        for(var it=activeCapsules.keys();it.hasNext();){JSONObject cap=activeCapsules.optJSONObject(it.next());if(cap!=null){knownDigests.add(cap.optString("digest"));knownGraphs.add(executableRoleGraphPin(cap));}}
        JSONObject capsules=new JSONObject();JSONArray identities=new JSONArray();long bytes=0;
        for(PredecessorChoice choice:candidates){
            if(Thread.currentThread().isInterrupted())throw new InterruptedException("Recoverable predecessor source migration cancelled.");
            if(bytes>=byteGrant){deferred++;continue;}
            PredecessorSource source;try{source=predecessorSource(tasks,store,project,choice.successor(),choice.previous(),call);}
            catch(InterruptedException stopped){throw stopped;}catch(Exception withdrawn){stale++;continue;}
            if(source==null||knownDigests.contains(source.identity().getString("artifactDigest"))||knownGraphs.contains(source.identity().getString("actualOriginalPredecessorRoleGraphPin"))){duplicate++;continue;}
            long charge=utf8(source.artifact())+utf8(source.identity());
            if(charge>byteGrant-bytes){deferred++;continue;}
            bytes+=charge;knownDigests.add(source.identity().getString("artifactDigest"));knownGraphs.add(source.identity().getString("actualOriginalPredecessorRoleGraphPin"));identities.put(source.identity());capsules.put(source.identity().getString("nativeSourceAlias"),source.artifact());
            for(int i=0;i<source.sourceRoots().length();i++)roots.add(source.sourceRoots().getString(i));for(int i=0;i<source.workDependencies().length();i++)work.add(source.workDependencies().getString(i));
        }
        return predecessorCatalog(project,objective,identities,capsules,roots,work,deferred,stale,duplicate);
    }
    /** Exact previously selected predecessor scope can resume without
     * reranking against newly acquired unrelated mechanisms. */
    static JSONObject reopenRecoverablePredecessorSources(ControlCognitiveTasks tasks,ControlCognitiveStore store,String project,String objective,
            JSONObject reviewed,ControlNativeCognition.Kernel call)throws Exception{
        JSONObject body=reviewed.getJSONObject("body");
        if(!PREDECESSOR_SOURCE_SCHEMA.equals(body.optString("schema"))||!project.equals(body.optString("project"))||
            !pin(body).equals(reviewed.optString("digest"))||!NexusLibraryProtocol.hash(objective.getBytes(java.nio.charset.StandardCharsets.UTF_8)).equals(body.optString("originalObjectiveSha256"))||
            !Boolean.TRUE.equals(body.opt("actualAcquisitionOnlyOwnerLineageRevalidated"))||!Boolean.FALSE.equals(body.opt("activationAuthorized"))||
            !Boolean.FALSE.equals(body.opt("externalEffectsAuthorized"))||!Boolean.FALSE.equals(body.opt("directInvocationAuthorized")))
            throw new SecurityException("Original recoverable predecessor construction-only scope changed.");
        JSONObject rows=store.scopedHostPropertyRecords(project,PREDICATE),capsules=new JSONObject();JSONArray ids=body.getJSONArray("actualReopenedRecoverableSourceDonors");
        LinkedHashSet<String> roots=new LinkedHashSet<>(),work=new LinkedHashSet<>(),aliases=new LinkedHashSet<>();
        for(int i=0;i<ids.length();i++){
            if(Thread.currentThread().isInterrupted())throw new InterruptedException("Recoverable predecessor source revalidation cancelled.");
            JSONObject p=ids.getJSONObject(i),current=rows.optJSONObject(p.getString("actualCurrentActiveSuccessorRecordId")),previous=rows.optJSONObject(p.getString("actualExactRecoverablePredecessorRecordId"));
            if(current==null||previous==null||!pin(current).equals(p.getString("actualCurrentActiveSuccessorRecordPin"))||
                !pin(previous).equals(p.getString("actualExactRecoverablePredecessorRecordPin"))||!aliases.add(p.getString("nativeSourceAlias")))
                throw new SecurityException("Original exact recoverable predecessor or active successor source lease changed.");
            PredecessorSource fresh=predecessorSource(tasks,store,project,current,previous,call);
            if(fresh==null||!pin(fresh.identity()).equals(pin(p)))throw new SecurityException("Original predecessor synthesis qualification changed.");
            capsules.put(p.getString("nativeSourceAlias"),fresh.artifact());for(int j=0;j<fresh.sourceRoots().length();j++)roots.add(fresh.sourceRoots().getString(j));for(int j=0;j<fresh.workDependencies().length();j++)work.add(fresh.workDependencies().getString(j));
        }
        JSONObject reopened=predecessorCatalog(project,objective,ids,capsules,roots,work,body.getInt("actualResourceDeferredOriginalPredecessorCount"),body.getInt("actualUnreopenedOriginalPredecessorCount"),body.getInt("actualRedundantOriginalProgramCount"));
        if(!reopened.getString("digest").equals(reviewed.getString("digest")))throw new SecurityException("Original predecessor source dependency scope changed.");
        return reopened;
    }
    /** Reopen exactly the owner-retained executable records already bound
     * to an admitted source-construction Work. Unrelated new acquisitions
     * never change its candidate inventory, and withdrawn originals remain
     * unavailable. Only compact record/source pins were saved in the Work. */
    static JSONObject reopenPinnedNativeCatalog(ControlCognitiveTasks tasks,ControlCognitiveStore store,String project,JSONArray selected,ControlNativeCognition.Kernel call)throws Exception{
        JSONObject rows=store.scopedHostPropertyRecords(project,PREDICATE),capsules=new JSONObject();JSONArray pins=new JSONArray(),descriptors=new JSONArray();LinkedHashSet<String> roots=new LinkedHashSet<>(),seen=new LinkedHashSet<>();
        // Exact pinned Work scope, not an arbitrary acquired-capability count. The caller retains its reviewed memory reservation.
        for(int i=0;i<selected.length();i++){JSONObject p=selected.getJSONObject(i),r=rows.optJSONObject(p.getString("recordId"));
            if(r==null||!r.optBoolean("active",true)||!seen.add(p.getString("recordId"))||!pin(r).equals(p.getString("recordPin")))throw new SecurityException("Exact prior retained native source competence withdrawn or changed.");
            Origin o=live(tasks,store,project,r,call);if(p.has("nativeCatalogAlias")&&!p.getString("nativeCatalogAlias").equals("project:"+r.getString("subject"))||!"native-computation".equals(o.kind)||!o.task.equals(p.getString("originTaskId"))||!o.resultPin.equals(p.getString("originResultPin"))||!o.artifact.getString("digest").equals(p.getString("artifactDigest")))throw new SecurityException("Original retained source execution qualification changed.");
            JSONArray support=new JSONArray(o.sources.toString()).put(r.getJSONObject("value").getString("ownerRetentionDecisionSource"));
            if(!support.toString().equals(p.getJSONArray("sourceDependencies").toString()))throw new SecurityException("Original retained native source dependency scope changed.");
            for(int j=0;j<support.length();j++)roots.add(support.getString(j));capsules.put("project:"+r.getString("subject"),o.artifact);pins.put(new JSONObject(p.toString()));descriptors.put(new JSONObject(o.descriptor.toString()).put("alias",r.getString("subject")).put("sourceWorkIdentity",p).put("currentProjectScoped",true).put("externalEffectsAuthorized",false));
        }
        return new JSONObject().put("schema","asterion.control.transient-qualified-project-competence-catalog/1").put("project",project)
            .put("capsules",capsules).put("capsulePins",pins).put("methods",new JSONObject()).put("methodPins",new JSONArray()).put("descriptors",descriptors)
            .put("sourceDependencies",new JSONArray(roots)).put("historicalValuesAreNotInvocationDefaults",true).put("externalEffectsAuthorized",false);
    }
    static void validateCatalog(ControlCognitiveTasks tasks,ControlCognitiveStore store,String project,JSONObject catalog,ControlNativeCognition.Kernel call)throws Exception{
        if(!project.equals(catalog.optString("project"))||!"asterion.control.transient-qualified-project-competence-catalog/1".equals(catalog.optString("schema"))||
            !Boolean.FALSE.equals(catalog.opt("externalEffectsAuthorized")))throw new SecurityException("Original project competence catalog scope changed.");
        JSONObject rows=store.scopedHostPropertyRecords(project,PREDICATE),caps=catalog.getJSONObject("capsules"),methods=catalog.optJSONObject("methods");
        JSONArray pins=catalog.getJSONArray("capsulePins"),methodPins=catalog.optJSONArray("methodPins");
        if(methods==null)methods=new JSONObject();if(methodPins==null)methodPins=new JSONArray();
        if(caps.length()!=pins.length()||methods.length()!=methodPins.length())throw new SecurityException("Original project competence catalog pins missing.");
        JSONArray allPins=new JSONArray(pins.toString());for(int i=0;i<methodPins.length();i++)allPins.put(methodPins.getJSONObject(i));
        LinkedHashSet<String> roots=new LinkedHashSet<>();
        for(int i=0;i<allPins.length();i++){
            JSONObject p=allPins.getJSONObject(i),r=rows.optJSONObject(p.getString("recordId"));
            if(r==null||!pin(r).equals(p.getString("recordPin")))throw new SecurityException("Retained project competence was withdrawn or revised.");
            Origin o=live(tasks,store,project,r,call);JSONObject cap=("native-computation".equals(o.kind)?caps:methods).optJSONObject("project:"+r.getString("subject"));
            JSONArray support=new JSONArray(o.sources.toString()).put(r.getJSONObject("value").getString("ownerRetentionDecisionSource"));
            JSONObject actualDescriptor=null;JSONArray descriptorRows=catalog.getJSONArray("descriptors");
            for(int j=0;j<descriptorRows.length();j++){JSONObject d=descriptorRows.getJSONObject(j);
                if(!r.getString("subject").equals(d.optString("alias"))||!p.getString("artifactDigest").equals(d.optString("artifactDigest"))||
                    d.optJSONObject("sourceWorkIdentity")==null||!pin(p).equals(pin(d.getJSONObject("sourceWorkIdentity"))))continue;
                if(actualDescriptor!=null||!d.optBoolean("currentProjectScoped")||!Boolean.FALSE.equals(d.opt("externalEffectsAuthorized")))
                    throw new SecurityException("Original qualified project descriptor scope changed.");
                actualDescriptor=new JSONObject(d.toString());
                for(String injected:new String[]{"alias","sourceWorkIdentity","currentProjectScoped","externalEffectsAuthorized","actualInvocationArtifactAdmitted"})
                    if(!o.descriptor.has(injected))actualDescriptor.remove(injected);
            }
            if(actualDescriptor==null||!pin(actualDescriptor).equals(pin(o.descriptor))||
                cap==null||!pin(cap).equals(pin(o.artifact))||!o.resultPin.equals(p.getString("originResultPin"))||
                !support.toString().equals(p.getJSONArray("sourceDependencies").toString())||
                (!"native-computation".equals(o.kind)&&p.has("originalSourceContentPins")&&!methodOriginalContentPins(tasks,store,o).toString().equals(p.getJSONArray("originalSourceContentPins").toString())))
                throw new SecurityException("Original exact project competence capsule changed.");
            for(int j=0;j<support.length();j++)roots.add(support.getString(j));
        }
        LinkedHashSet<String> declared=new LinkedHashSet<>();JSONArray originalRoots=catalog.getJSONArray("sourceDependencies");
        for(int i=0;i<originalRoots.length();i++)declared.add(originalRoots.getString(i));
        if(!roots.equals(declared))
            throw new SecurityException("Original project competence source support changed.");
    }
    /** Exact active origin computation or inert method export for a
     * separately reviewed destination Work. The public lease has metadata
     * and source digests, never archived source example bodies. */
    static JSONObject portableOrigin(ControlCognitiveTasks tasks,ControlCognitiveStore store,String project,String name,String recordId,ControlNativeCognition.Kernel call)throws Exception{
        JSONObject r=active(store,project,name);
        if(r==null||!recordId.equals(r.getString("id")))throw new SecurityException("Select the exact current retained origin project competence.");
        Origin o=live(tasks,store,project,r,call);
        LinkedHashSet<String> roots=new LinkedHashSet<>(),content=new LinkedHashSet<>();
        for(int i=0;i<o.sources.length();i++)roots.add(o.sources.getString(i));
        JSONObject body=o.artifact.getJSONObject("body");JSONArray stages=body.optJSONArray("stages");
        if(stages!=null)for(int i=0;i<stages.length();i++){JSONObject stage=stages.getJSONObject(i);
            String root=stage.optString("sourceRoot");if(!root.isBlank())roots.add(root);
            JSONArray evidence=stage.optJSONArray("originalEvidenceSources");if(evidence!=null)for(int j=0;j<evidence.length();j++){
                JSONObject e=evidence.getJSONObject(j);roots.add(e.getString("sourceId"));if(sha(e.optString("sourceSha256")))content.add(e.getString("sourceSha256"));JSONArray upstream=e.optJSONArray("originalIndependentWitnessSha256s");if(upstream!=null)for(int k=0;k<upstream.length();k++){String p=upstream.getString(k);if(!sha(p))throw new SecurityException("Original source witness pin changed.");content.add(p);}}
        }
        JSONArray known=body.optJSONArray("originalSourceContentPins");if(known!=null)for(int i=0;i<known.length();i++){String p=known.getString(i);if(sha(p))content.add(p);}
        for(String root:roots)try{JSONObject snapshot=store.sourceSnapshot(root);String p=snapshot.optString("sha256");if(sha(p))content.add(p);
            else if(snapshot.has("text"))content.add(NexusLibraryProtocol.hash(snapshot.getString("text").getBytes(java.nio.charset.StandardCharsets.UTF_8)));}catch(Exception virtualSource){}
        JSONObject lease=new JSONObject().put("originProject",project).put("originAlias",name).put("originRecordId",recordId).put("originRecordPin",pin(r))
            .put("originTaskId",o.task).put("originResultPin",o.resultPin).put("artifactKind",o.kind).put("artifactDigest",o.artifact.getString("digest"))
            .put("originSourceIds",new JSONArray(roots)).put("originOriginalContentPins",new JSONArray(content)).put("externalEffectsAuthorized",false);
        return new JSONObject().put("lease",lease).put("description",o.descriptor).put("artifact",o.artifact);
    }
    static JSONObject recipe(ControlCognitiveTasks tasks,ControlCognitiveStore store,String project,String name,String recordId,ControlNativeCognition.Kernel call)throws Exception{
        JSONObject r=active(store,project,name);
        if(r==null||!recordId.equals(r.getString("id")))throw new SecurityException("Select exact current reusable project research/work method.");
        Origin o=live(tasks,store,project,r,call);
        if("native-computation".equals(o.kind))throw new SecurityException("Use executable native competence rather than research recipe.");
        return new JSONObject().put("artifactKind",o.kind).put("artifact",o.artifact).put("originTaskId",o.task).put("originResultPin",o.resultPin)
            .put("requiresFreshOriginalSourceBindings",true).put("historicalSourceTruthQualified",false).put("externalEffectsAuthorized",false);
    }
}
