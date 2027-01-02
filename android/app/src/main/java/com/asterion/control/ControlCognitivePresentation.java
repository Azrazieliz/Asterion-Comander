package com.asterion.control;
import java.text.Normalizer;
import java.util.HashSet;
import java.util.regex.Pattern;
import org.json.JSONArray;
import org.json.JSONObject;

/** Human presentation of typed native results. Does not infer execution, proof or competence absent from a receipt. */
public final class ControlCognitivePresentation {
    private static final String MORE="… Open or export complete evidence for omitted results.";
    private static final String GROUNDED="asterion.control.grounded-reasoning/1";
    private static final String INVALID_PROOF="reasoning_checkpoint_invalid";
    private ControlCognitivePresentation(){}
    public static String render(Object value){return render(value,50000);}
    private static String readingCandidatePreview(JSONObject result,int budget){
        JSONObject candidate=result.optJSONObject("readingModel");
        if(candidate==null||!"asterion.control.japanese-lexeme-readings/1".equals(candidate.opt("schema")))return null;
        long observations=result.optLong("readingObservationCount",-1),unique=result.optLong("uniqueReadingSurfaceCount",-1),
            ambiguous=result.optLong("ambiguousReadingSurfaceCount",-1);
        String lead="Unaccepted Japanese lexeme reading candidate.";
        String detail=lead+(observations>=0&&unique>=0&&ambiguous>=0?
            " "+observations+" exact original fit observations; "+unique+" surfaces with one observed reading and "+ambiguous+" with conflicting readings.":"")+
            " Base-form readings only; no inferred pronunciation, independent speech qualification or automatic activation.";
        if(detail.length()<=budget)return detail;
        return lead.length()<=budget?lead:budget==0?"":"…";
    }
    static String repositoryLearningPreview(JSONObject result,int budget){
        if(result==null||!"asterion.control.repository-concept-acquisition/1".equals(result.opt("schema")))return null;
        int count=result.optInt("acquiredConcepts");
        JSONArray entries=result.optJSONArray("entries");int total=entries==null?0:entries.length();
        String label=count+" reusable original source mechanisms acquired from "+total+" mapped entries. One source-separated contract partition was assigned before execution. The candidate is not activated; unrestricted language or engineering competence remains unqualified.";
        ControlReviewedGoalOutcome.State outcome=ControlReviewedGoalOutcome.classify(result);
        if(outcome==ControlReviewedGoalOutcome.State.ESTABLISHED)
            label="The original typed objective was independently replayed successfully within the candidate model. "+label;
        else if(outcome==ControlReviewedGoalOutcome.State.UNESTABLISHED)
            label="The original typed objective was replayed but remains unestablished. "+label;
        return limitText(label,budget);
    }
    static String repositoryAssemblyPreview(JSONObject result,int budget){
        if(result==null||!"asterion.control.repository-assembly/1".equals(result.opt("schema")))return null;
        if("overlapping-proposals".equals(result.opt("state")))return limitText("The assessed proposals overlap in the same original source. No combined draft was created.",budget);
        JSONObject draft=result.optJSONObject("draft");
        if(draft==null)return limitText("No combined source draft was established.",budget);
        StringBuilder text=new StringBuilder("draft-contracts-assessed".equals(result.opt("state"))?
            "Isolated combined source draft passed available original contract replay.":"Combined source draft failed or lacks sufficient original contract evidence.");
        text.append(" ").append(result.optInt("assessedEntries")).append(" entries passed; ").append(result.optInt("failedEntries")).append(" failed; ")
            .append(result.optInt("unassessedEntries")).append(" remain unassessed. Original source was not modified or published.");
        JSONArray changes=draft.optJSONArray("changes");
        for(int i=0;changes!=null&&i<changes.length();i++){
            JSONObject row=changes.optJSONObject(i);if(row==null)continue;
            String line="\n\n"+row.optString("path")+" · proposed source revision";
            if(text.length()+line.length()>budget)break;text.append(line);
        }
        return limitText(text.toString(),budget);
    }
    static String repositoryMaintenancePreview(JSONObject result,int budget){
        if(result==null||!"asterion.control.repository-maintenance/1".equals(result.opt("schema")))return null;
        String text="Examined "+result.optInt("entriesExamined",0)+" mapped entries. "+result.optInt("entriesAssessed",0)
            +" passed supplied source-contract checks; "+result.optInt("assessedRevisionProposals",0)+" assessed revision proposals. Other entries retain their evidence gaps or failures. Original files remain unchanged.";
        if(text.length()>=budget)return limitText(text,budget);
        StringBuilder report=new StringBuilder(text);
        JSONArray entries=result.optJSONArray("entries");
        for(int i=0;entries!=null&&i<entries.length();i++){
            JSONObject row=entries.optJSONObject(i),entry=row==null?null:row.optJSONObject("entry");
            if(entry==null)continue;
            String name=entry.optString("module",entry.optString("path"))+" · "+entry.optString("symbol");
            String status=switch(row.optString("state")){
                case "revision-proposed-and-assessed" -> "Assessed repair proposal";
                case "original-contracts-assessed" -> "Original behavior passed available checks";
                case "repository-revision-rejected" -> "Proposed change failed a held check";
                case "original-held-contracts-rejected" -> "Original behavior failed a held check";
                case "independent-contract-evidence-required" -> "Separate original test evidence needed";
                case "source-profile-unresolved" -> "Source semantics not yet supported";
                default -> "Further source investigation needed";
            };
            StringBuilder line=new StringBuilder("\n\n").append(name).append("\n").append(status);
            JSONArray callers=row.optJSONArray("callerEvidence");
            if(callers!=null&&callers.length()>0){
                int independent=0,gaps=0,overlap=0;
                for(int j=0;j<callers.length();j++){
                    JSONObject caller=callers.optJSONObject(j);if(caller==null)continue;
                    independent+=caller.optInt("independentCases");overlap+=caller.optInt("fitOrSelectionCasesExcluded");
                    if(caller.optInt("independentCases")==0)gaps++;
                }
                line.append(" · ").append(independent).append(" separately reserved downstream checks");
                if(gaps>0)line.append(", ").append(gaps).append(" linked callers lack independent tests");
                if(overlap>0)line.append(", ").append(overlap).append(" overlapping checks not independently assessed");
            }
            if(report.length()+line.length()>budget){
                if(report.length()+MORE.length()+2<=budget)report.append("\n\n").append(MORE);
                break;
            }
            report.append(line);
        }
        return report.toString();
    }
    static String repositoryContractPreview(JSONObject result,int budget){
        if(result==null||!"asterion.control.repository-contracts/1".equals(result.opt("schema")))return null;
        JSONArray contracts=result.optJSONArray("contracts");
        int count=contracts==null?0:contracts.length();
        String text="Recovered "+count+" source-authored behavioral "+(count==1?"contract":"contracts")+". The original assertions were inspected, not executed.";
        return limitText(text,budget);
    }
    static String repositoryRepairPreview(JSONObject result,int budget){
        if(result==null)return null;
        if(ControlRepositoryAcquisition.productionCandidateQualification(result)){
            JSONObject proof=result.optJSONObject("actualJointSourceContractRequalification");JSONArray scopes=proof==null?null:proof.optJSONArray("actualJointReopenedOriginalContractScopes");int cases=0;
            if(scopes!=null)for(int i=0;i<scopes.length();i++){JSONObject row=scopes.optJSONObject(i);JSONArray observed=row==null?null:row.optJSONArray("actualJointSourceContractObservations");if(observed!=null)cases+=observed.length();}
            JSONArray edits=result.optJSONObject("sourceProposal").optJSONArray("sourceEdits");
            return limitText("Constructed "+edits.length()+" isolated source file correction"+(edits.length()==1?"":"s")+" and matched "+cases+" native replayed original production-contract observations. The exact source candidate is available for review/export. Independent host compilation and full objective behavior remain unverified; the original repository has not changed.",budget);
        }
        if("asterion.control.original-exception-boundary-frontier/1".equals(result.opt("schema"))&&
            "objective-compiler-exception-frontier-proposed".equals(result.opt("state"))&&Boolean.FALSE.equals(result.opt("publicationAuthorized"))&&
            Boolean.FALSE.equals(result.opt("originalSnapshotModified"))&&Boolean.FALSE.equals(result.opt("externalEffectsAuthorized"))){
            JSONObject plan=result.optJSONObject("plan");
            if(plan==null||!Boolean.FALSE.equals(plan.opt("candidateCompileOrExecutionObserved")))return null;
            JSONArray edits=plan.optJSONArray("candidateEdits"),probes=plan.optJSONArray("probes");
            return limitText("I traced the reported exception mismatch through reachable original source and constructed "+(edits==null?0:edits.length())+
                " isolated exception-boundary alternatives and "+(probes==null?0:probes.length())+" prospective probes. An authorized interpreter host must execute them before selection. No original source changed.",budget);
        }
        if("asterion.control.original-behavioral-compiler-frontier/1".equals(result.opt("schema"))&&
            "objective-compiler-behavioral-frontier-proposed".equals(result.opt("state"))&&Boolean.FALSE.equals(result.opt("publicationAuthorized"))&&
            Boolean.FALSE.equals(result.opt("originalSnapshotModified"))&&Boolean.FALSE.equals(result.opt("externalEffectsAuthorized"))){
            JSONObject plan=result.optJSONObject("plan");
            if(plan==null||!Boolean.FALSE.equals(plan.opt("candidateCompileOrExecutionObserved")))return null;
            JSONArray edits=plan.optJSONArray("candidateEdits"),probes=plan.optJSONArray("probes");JSONObject entry=plan.optJSONObject("entry");
            String text="The original issue suggests a source behavior inconsistency in "+(entry==null?"the candidate source":entry.optString("path","the candidate source"))+
                ". I constructed "+(edits==null?0:edits.length())+" isolated source alternatives and "+(probes==null?0:probes.length())+
                " derived behavior probes. An authorized compiler host must execute them before selection. No original source changed; the inferred expectation and independent behavior are not yet established.";
            return limitText(text,budget);
        }
        if(("asterion.control.objective-source-repair/1".equals(result.opt("schema"))||"asterion.control.source-autodiscovered-repair/1".equals(result.opt("schema")))&&Boolean.FALSE.equals(result.opt("publicationAuthorized"))){
            JSONObject discovery=result.optJSONObject("entryDiscovery"),candidate=result.optJSONObject("candidate");
            String state=result.optString("state"),lead;
            if(ControlExactCompilerSource.staticCandidateAvailable(result))
                lead="Constructed "+result.optJSONObject("sourceProposal").optJSONArray("sourceEdits").length()+" exact static source correction(s) for review. The original source candidate can enter separate compiler-only diagnosis or independent behavior verification; the native interpreter did not qualify it.";
            else if("objective-derived-isolated-repair-proposed".equals(state)&&candidate!=null&&Boolean.FALSE.equals(result.opt("originalSnapshotModified")))
                lead="Proposed isolated source correction: "+candidate.optString("sourcePath","original source")+". The generated objective cases are not independent validation.";
            else if("source-entry-discovery-unresolved".equals(state))lead="The original objective did not establish an unambiguous source function. No source was changed.";
            else if("objective-repair-not-supported".equals(state))lead="No contradiction was observed in the covered explicit original conditions. Complete intended behavior has not been established.";
            else lead="No independently established source repair is available yet.";
            if(discovery!=null){JSONArray entries=discovery.optJSONArray("selectedEntries");lead+=" Native source discovery examined "+discovery.optInt("admittedTypedEntries")+" typed entries and selected "+(entries==null?0:entries.length())+" from the original objective.";}
            if("objective-derived-isolated-repair-proposed".equals(state)&&candidate!=null&&Boolean.FALSE.equals(result.opt("originalSnapshotModified"))
                    &&Boolean.TRUE.equals(candidate.opt("minimalSourceTokenEdits"))&&Boolean.TRUE.equals(candidate.opt("minimalSourceRelinkAlphaEquivalent"))){
                JSONArray changes=candidate.optJSONArray("sourceTokenPatches");
                if(changes!=null&&changes.length()>0){
                    lead+=" Localized source edits: "+changes.length()+". Original bytes outside the proposed token edits are preserved.";
                    if(Boolean.TRUE.equals(candidate.opt("minimalSourceRelinkExactProgramDigest")))lead+=" Relinking reproduced the intended native program exactly.";
                    else lead+=" Relinking reproduced the intended native program after "+candidate.optInt("minimalSourceIdentityRelocations")+" source declaration location shift(s).";
                    java.util.LinkedHashMap<String,Integer> pairs=new java.util.LinkedHashMap<>();
                    for(int i=0;i<changes.length();i++){JSONObject change=changes.optJSONObject(i);if(change==null)continue;
                        String before=change.optString("before"),after=change.optString("after");
                        if(!before.isEmpty()&&!after.isEmpty())pairs.merge(before+" → "+after,1,Integer::sum);
                    }
                    int shown=0;for(var pair:pairs.entrySet()){if(shown++>=3)break;lead+="\n• "+pair.getKey()+(pair.getValue()>1?" × "+pair.getValue():"");}
                    if(pairs.size()>3)lead+="\n• "+(pairs.size()-3)+" further distinct edits in the candidate.";
                }
            }
            return limitText(lead+" No original files were published.",budget);
        }
        if(!"asterion.control.repository-repair-workflow/1".equals(result.opt("schema")))return null;
        String state=result.optString("state"),lead;
        JSONObject detail=result.optJSONObject("detail"),proposal=result.optJSONObject("proposal"),patch=proposal==null?null:proposal.optJSONObject("patch");
        if("repository-revision-assessed".equals(state)&&detail!=null&&Boolean.TRUE.equals(detail.opt("declaredCasesPassed")))
            lead="Native source repair passed the supplied independent checks.";
        else if("repository-revision-rejected".equals(state))lead="Native source repair failed one or more independent checks.";
        else if("original-satisfies-fit".equals(state))lead="The original function already matches the supplied observations. No repair was supported.";
        else if("repository-repair-unresolved".equals(state))lead="No supported repair was found. More source mechanisms or evidence may be needed.";
        else lead="Repository repair is not established.";
        JSONArray discovery=result.optJSONArray("referenceDiscovery");int acquired=0,skipped=0;
        for(int i=0;discovery!=null&&i<discovery.length();i++){JSONObject row=discovery.optJSONObject(i);if(row==null||!"discovered".equals(row.opt("role")))continue;
            if("linked".equals(row.opt("state")))acquired++;else if("not-linked".equals(row.opt("state")))skipped++;}
        JSONArray selectionRejections=result.optJSONArray("candidateSelectionRejections");
        JSONObject selected=result.optJSONObject("selectionAssessment");
        String selection=selected!=null&&Boolean.TRUE.equals(selected.opt("passed"))
            ?" The candidate passed separate selection before final evaluation."
            :selectionRejections!=null&&selectionRejections.length()>0?" Candidate selection did not identify a qualified repair.":"";
        String description=lead+selection+(patch==null?"":" Target: "+patch.optString("sourcePath","original module")+".")+
            (acquired+skipped==0?"":" Automatically discovered references: "+acquired+" linked, "+skipped+" not linkable.")+
            " Original files remain unchanged. No publication or general engineering qualification.";
        return description.length()<=budget?description:lead.length()<=budget?lead:budget==0?"":"…";
    }
    static String repositoryExecutionPreview(JSONObject result,int budget){
        if(result==null||!"asterion.control.repository-source-execution/1".equals(result.opt("schema")))return null;
        if(!"repository-computed".equals(result.opt("state"))||!Boolean.TRUE.equals(result.opt("sourceExecutionObserved"))||
            !Boolean.FALSE.equals(result.opt("ambientCodeExecuted"))||!Boolean.FALSE.equals(result.opt("publicationAuthorized")))
            return ControlCognitivePresentation.limitText("The original function could not be computed within the admitted native source mechanisms.",budget);
        String output=String.valueOf(result.opt("result"));
        String lead="Original source computation";
        String note="Original files unchanged. Exact native execution, not host-language equivalence.";
        if(budget<=lead.length())return ControlCognitivePresentation.limitText(lead,budget);
        int room=Math.max(0,budget-lead.length()-note.length()-6);
        String shown=output.length()<=room?output:ControlCognitivePresentation.limitText(output,room);
        return ControlCognitivePresentation.limitText(lead+"\n\n"+shown+"\n\n"+note,budget);
    }
    private static String limitText(String value,int budget){
        if(budget<=0)return "";if(value.length()<=budget)return value;if(budget==1)return "…";
        int end=budget-1;if(Character.isHighSurrogate(value.charAt(end-1)))end--;return value.substring(0,end)+"…";
    }
    /** Returns null when the caller's general structured presentation is needed. */
    /** Describe the actual local result rather than displaying a proof
     * object as a wall of JSON or treating conditional support as truth. */
    private static String localStudyPreview(JSONObject result,int budget){
        if(result==null||!"asterion.control.private-original-study-result/1".equals(result.opt("schema")))return null;
        JSONObject research=result.optJSONObject("research");if(!"completed-private-original-comparison".equals(result.opt("state"))||!Boolean.TRUE.equals(result.opt("originalResultRevalidated"))||!Boolean.FALSE.equals(result.opt("publicationAuthorized"))||!Boolean.FALSE.equals(result.opt("additionalFetchAuthorized"))||research==null||!"project-private".equals(research.opt("visibility"))||!Boolean.FALSE.equals(research.opt("sourceTruthIndependentlyEstablished")))return limitText("This local evidence study has not produced a verified comparison.",budget);
        JSONObject synthesis=research.optJSONObject("crossSourceSynthesis");JSONArray findings=synthesis==null?null:synthesis.optJSONArray("findings");StringBuilder out=new StringBuilder("Local comparison: ").append(research.optString("originalObjective"));
        JSONObject qa=result.optJSONObject("originalQuestionAnswer");if(qa!=null&&"asterion.control.original-scoped-research-answer/1".equals(qa.opt("schema"))&&Boolean.FALSE.equals(qa.opt("worldTruthEstablished"))){out.append("\n\n").append(qa.optString("originalQuestion"));String st=qa.optString("status");out.append("\n").append(switch(st){case "opposing-source-evidence","inconsistent"->"The selected records give opposing evidence.";case "conditional"->"The selected records conditionally support the interpreted question.";case "contrary-source-only"->"For this question I found only contrary source evidence.";case "unknown"->"The selected records do not establish an answer.";case "unresolved-question"->"I could not ground this question in the selected material.";default->"See the source evidence below.";});JSONArray rows=qa.optJSONArray("verifiedBeliefOriginals");java.util.LinkedHashSet<String> citations=new java.util.LinkedHashSet<>();for(int i=0;rows!=null&&i<rows.length()&&citations.size()<5;i++){JSONObject row=rows.optJSONObject(i);JSONArray support=row==null?null:row.optJSONArray("originalSupports");for(int j=0;support!=null&&j<support.length()&&citations.size()<5;j++)studyCitation(citations,support.optJSONObject(j));}for(String line:citations)out.append("\n").append(line);}
int shown=0;
        for(int i=0;findings!=null&&i<findings.length()&&shown<4;i++){JSONObject f=findings.optJSONObject(i),sig=f==null?null:f.optJSONObject("signature");if(sig==null)continue;String kind=f.optString("status");out.append("\n\n").append(switch(kind){case "direct-source-opposes-conditional-derivation"->"A direct statement conflicts with a conditional inference";case "conditional-derivations-oppose-one-another"->"The sources support opposing conditional inferences";case "direct-source-and-derivation-agree-in-polarity"->"A direct statement agrees with a conditional inference";default->"Conditional inference";}).append(": ").append(sig.optString("predicate")).append(" ").append(sig.optJSONArray("arguments")).append(".");java.util.LinkedHashSet<String> seen=new java.util.LinkedHashSet<>();JSONArray direct=f.optJSONArray("actualDirectStatements");for(int n=0;direct!=null&&n<direct.length()&&seen.size()<4;n++)studyCitation(seen,direct.optJSONObject(n));JSONArray proofs=f.optJSONArray("actualConditionalProofs");for(int n=0;proofs!=null&&n<proofs.length()&&seen.size()<8;n++){JSONObject pr=proofs.optJSONObject(n);JSONArray supports=pr==null?null:pr.optJSONArray("originalSupports");for(int k=0;supports!=null&&k<supports.length()&&seen.size()<8;k++)studyCitation(seen,supports.optJSONObject(k));}for(String line:seen)out.append("\n").append(line);shown++;}
        if(shown==0)out.append("\nNo verified cross-source inference was found in the selected material.");out.append("\n\nThese are readings of the selected sources, not independent proof of what happened. No further public requests were made.");return limitText(out.toString(),budget);
    }
    /** Public research is delivered from the native objective assessment and
     * exact retained claims, not a generic recursive JSON preview. Both
     * polarities of an opposing cluster are indivisible in the preview. */
    private static String publicStudyPreview(JSONObject result,int budget){
        if(result==null||!"asterion.control.public-discovery-work-task/1".equals(result.opt("schema")))return null;
        if(!Boolean.TRUE.equals(result.opt("complete"))||!Boolean.FALSE.equals(result.opt("objectiveComplete"))||!Boolean.FALSE.equals(result.opt("externalEffectsAuthorized")))return limitText("This public research has not produced settled source evidence.",budget);
        JSONObject discovery=result.optJSONObject("discovery");JSONArray reads=discovery==null?null:discovery.optJSONArray("actualCompletedObservations");
        if(discovery==null||reads==null||!"frontier-exhausted".equals(discovery.opt("state"))||!Boolean.FALSE.equals(discovery.opt("sourceTruthIndependentlyEstablished")))return limitText("The original public research scope could not be established.",budget);
        String objective=discovery.optString("originalObjective");if(objective.isBlank())return limitText("Original public research objective unavailable.",budget);
        if("completed-with-unavailable-sources".equals(result.opt("state")))
            return limitText("Public research: "+objective+"\n\nNo source body could be captured within the reviewed scope ("+reads.length()+" attempted sources). The requested answer could not be established. Open Exact evidence for the original failure receipts.",budget);
        JSONObject research=result.optJSONObject("research"),evaluation=research==null?null:research.optJSONObject("objectiveEvaluation");
        if(!"completed-source-comparison".equals(result.opt("state"))||research==null||!"asterion.control.hybrid-research-comparison/1".equals(research.opt("schema"))||!"completed".equals(research.opt("state"))||!objective.equals(research.opt("originalObjective"))||!Boolean.FALSE.equals(result.opt("crossOriginFetchAuthorized"))||!Boolean.FALSE.equals(research.opt("sourceTruthIndependentlyEstablished"))||!Boolean.FALSE.equals(research.opt("externalEffectsAuthorized")))return limitText("The retained public source comparison is not established.",budget);
        if(evaluation==null||!"asterion.control.objective-grounded-research-claim-graph/1".equals(evaluation.opt("schema"))||!objective.equals(evaluation.opt("originalObjective"))||!Boolean.FALSE.equals(evaluation.opt("objectiveTruthEstablished"))||!Boolean.FALSE.equals(evaluation.opt("fullObjectiveCoverageEstablished")))return limitText("Public research: "+objective+"\n\nOriginal source comparison retained, but no objective-specific conclusion has been established. Open Exact evidence.",budget);
        JSONArray clusters=evaluation.optJSONArray("rankedClaimClusters"),claims=research.optJSONArray("claims");
        if(clusters==null||claims==null)return limitText("Public research: exact claim evidence unavailable.",budget);
        String summary=switch(evaluation.optString("state")){
            case "relevant-source-opposition-retained" -> "The captured sources make opposing relevant claims.";
            case "relevant-source-claims-retained" -> "The captured sources contain relevant claims.";
            default -> "No direct relevant source claim was established.";
        };
        StringBuilder out=new StringBuilder("Public research: ").append(summary)
            .append(" ").append(reads.length()).append(" source reads; ").append(evaluation.optInt("actualFailedSourceCount")).append(" failed. ")
            .append(evaluation.optInt("actualUnresolvedSourceSegmentCount")).append(" unresolved source segments. Full answer and independent source truth are not established.");
        String evidenceNote="\n\nOpen Exact evidence for the retained original claims, full citations, and source failures.";
        if(out.length()+evidenceNote.length()>budget)return limitText(out.toString(),budget);
        for(int i=0;i<clusters.length();i++){
            JSONObject cluster=clusters.optJSONObject(i);if(cluster==null||cluster.optLong("objectiveDirectEvidenceScore")<=0||!Boolean.FALSE.equals(cluster.opt("sourceTruthEstablished"))||!Boolean.FALSE.equals(cluster.opt("sourceIndependenceEstablished")))continue;
            String positive=publicClaimQuote(claims,cluster.optJSONArray("affirmedWitnesses"),false),negative=publicClaimQuote(claims,cluster.optJSONArray("deniedWitnesses"),true);
            boolean opposed="opposed-source-claims".equals(cluster.opt("sourceAgreementStatus"));
            String finding;
            if(opposed){if(positive==null||negative==null)continue;finding="\n\nOpposing source claims:\n"+positive+"\n"+negative;}
            else if(positive!=null)finding="\n\nSource claim:\n"+positive;
            else if(negative!=null)finding="\n\nSource claim:\n"+negative;
            else continue;
            // Do not truncate an original or display only one side of an
            // opposition when it does not fit. The full evidence is reachable.
            if(out.length()+finding.length()+evidenceNote.length()>budget)continue;
            out.append(finding);
        }
        return out.append(evidenceNote).toString();
    }
    private static String publicClaimQuote(JSONArray claims,JSONArray witnesses,boolean negative){
        if(witnesses==null)return null;
        for(int j=0;j<witnesses.length();j++){
            JSONObject witness=witnesses.optJSONObject(j);if(witness==null)continue;
            for(int i=0;i<claims.length();i++){
                JSONObject claim=claims.optJSONObject(i);if(claim==null||claim.optJSONObject("atom")==null||!Boolean.valueOf(negative).equals(claim.optJSONObject("atom").opt("negative")))continue;
                if(!claim.optString("factId").equals(witness.optString("factId"))||!claim.optString("sourceRoot").equals(witness.optString("sourceRoot"))||!claim.optString("sourceReceiptSha256").equals(witness.optString("sourceReceiptSha256"))||!claim.optString("url").equals(witness.optString("url"))||claim.optJSONArray("sourceSpan")==null||witness.optJSONArray("sourceSpan")==null||!claim.optJSONArray("sourceSpan").toString().equals(witness.optJSONArray("sourceSpan").toString()))continue;
                String original=claim.optString("originalSpan"),preview=witness.optString("originalSpan"),url=claim.optString("url");
                if(original.isBlank()||preview.isBlank()||!url.startsWith("https://")||claim.optString("sourceReceiptSha256").isBlank())continue;
                if(Boolean.TRUE.equals(witness.opt("originalSpanPreviewTruncated"))?!original.startsWith(preview):!original.equals(preview))continue;
                return url+" reports: “"+original+"”";
            }
        }
        return null;
    }
    private static String labFollowUp(JSONObject lab){JSONObject follow=lab.optJSONObject("nextExperimentSuggestion");if(follow==null||!Boolean.FALSE.equals(follow.opt("externalEffectsAuthorized"))||!Boolean.FALSE.equals(follow.opt("actualNewMeasurement")))return "";if("independent-repeat-at-unexpected-blind-input".equals(follow.opt("kind")))return "\n\nSuggested next check (not executed): independently repeat the settings for "+follow.optString("originalMeasurementSource")+". Of "+lab.optInt("blindRows")+" blind measurements, "+follow.optInt("blindRowsAtOrAboveThreeSuppliedDeviations")+" differed from prediction by at least three reported standard deviations.";if("compare-still-plausible-construction-hypotheses".equals(follow.opt("kind")))return "\n\nThe study also identified new settings where its candidate models might disagree; no measurement was made.";return "";}
    private static void studyCitation(java.util.Set<String> seen,JSONObject row){if(row==null||row.optString("originalSpan").isBlank()||row.optString("url").isBlank())return;String text=row.optString("originalSpan");seen.add("• "+row.optString("url")+": “"+(text.length()>360?text.substring(0,360)+"…":text)+"”");}
    public static String render(Object value,int maxChars){
        if(!(value instanceof JSONObject))return null;JSONObject result=(JSONObject)value;
        int budget=Math.max(0,maxChars);
        JSONObject nested=result.optJSONObject("result");
        boolean incomplete=Boolean.FALSE.equals(result.opt("objectiveComplete"));
        // A replay can be internally valid but belong to a different query or
        // proof prefix. Keep the receipt intact without presenting its verdicts.
        if(rejectedProof(result)||((incomplete||Boolean.TRUE.equals(result.opt("ok")))&&rejectedProof(nested))){
            String lead="Reasoning result rejected.";
            String detail=lead+" The evidence could not be verified for this request. It cannot establish an answer.";
            if(detail.length()<=budget)return detail;
            if(lead.length()<=budget)return lead;
            return budget==0?"":"…";
        }
        JSONObject skillWork="asterion.control.reviewed-native-skill-work-result/1".equals(result.opt("schema"))?result:nested;
        if(skillWork!=null&&"asterion.control.reviewed-native-skill-work-result/1".equals(skillWork.opt("schema"))&&Boolean.FALSE.equals(skillWork.opt("externalEffectsAuthorized"))&&Boolean.FALSE.equals(skillWork.opt("objectiveComplete"))){
            String state=skillWork.optString("state"),id=skillWork.optString("skillId");JSONObject executed=skillWork.optJSONObject("nativeResult");boolean imported="imported-candidate-isolated-trial".equals(skillWork.opt("executionMode"));
            if(imported&&(!Boolean.FALSE.equals(skillWork.opt("candidateActivationAuthorized"))||!Boolean.FALSE.equals(skillWork.opt("independentQualificationEstablished"))||!Boolean.FALSE.equals(skillWork.opt("publicationAuthorized"))))return limitText("The imported native candidate trial contains an invalid authorization or qualification receipt.",budget);
            String identity=imported?"inactive imported candidate "+id:"approved skill "+id;
            if((imported?"imported-candidate-trial-executed":"approved-skill-executed").equals(state)&&Boolean.TRUE.equals(skillWork.opt("actualNativeExecutionEstablished"))&&executed!=null&&"completed".equals(executed.opt("state"))&&Boolean.TRUE.equals(executed.opt("executionEstablished"))&&Boolean.FALSE.equals(executed.opt("externalEffectsAuthorized"))&&Boolean.FALSE.equals(executed.opt("publicationAuthorized"))&&skillWork.optString("skillDigest").equals(executed.opt("skillDigest"))&&executed.optJSONObject("results")!=null&&executed.optJSONArray("stageReceipts")!=null)
                return limitText("Actual native result from "+identity+":\n"+executed.optJSONObject("results")+"\n"+executed.optJSONArray("stageReceipts").length()+" native stage receipts. "+(imported?"This was an isolated trial; the candidate remains inactive and its provenance and competence independently unverified.":"This establishes execution of the selected computation, not independent fulfillment of a broader objective."),budget);
            if((imported?"imported-candidate-trial-unresolved":"approved-skill-unresolved").equals(state))return limitText("The "+identity+" returned without an established complete native result.",budget);
            if("suspended".equals(state))return limitText("The "+identity+" is unfinished. Its exact continuation is retained; no completed result is claimed.",budget);
        }
        JSONObject learnedInteraction="asterion.control.private-laboratory-skill-result/1".equals(result.opt("schema"))?result:nested;
        if(learnedInteraction!=null&&"asterion.control.private-laboratory-skill-result/1".equals(learnedInteraction.opt("schema"))&&"frozen-interaction-mechanism".equals(learnedInteraction.opt("skillKind"))&&Boolean.FALSE.equals(learnedInteraction.opt("externalEffectsAuthorized"))&&Boolean.FALSE.equals(learnedInteraction.opt("worldMeasurementPerformed"))){
            String prior=" Previous blind event results: "+learnedInteraction.optLong("priorMatches")+" matched, "+learnedInteraction.optLong("priorMismatches")+" differed.";
            if("completed-private-interaction-skill".equals(learnedInteraction.opt("state"))&&Boolean.TRUE.equals(learnedInteraction.opt("actualNativeExecutionEstablished"))&&Boolean.FALSE.equals(learnedInteraction.opt("newObservationEstablished"))&&learnedInteraction.optJSONArray("predictedEvents")!=null)return limitText("Predicted outputs in event order (frozen learned program):\n"+learnedInteraction.optJSONArray("predictedEvents")+"\nThese are native predictions, not observed outcomes."+prior,budget);
            if("private-interaction-skill-unresolved".equals(learnedInteraction.opt("state")))return limitText("The frozen interaction program could not complete these new events. No prediction was established."+prior,budget);
        }
        JSONObject computed="asterion.control.private-laboratory-skill-result/1".equals(result.opt("schema"))?result:nested;if(computed!=null&&"asterion.control.private-laboratory-skill-result/1".equals(computed.opt("schema"))&&"completed-private-laboratory-skill".equals(computed.opt("state"))&&Boolean.FALSE.equals(computed.opt("worldMeasurementPerformed"))&&computed.optJSONObject("results")!=null)return limitText("Local prediction: "+(computed.has("predictionInOriginalUnits")?computed.optString("predictionInOriginalUnits")+" "+computed.optString("responseOriginalUnits"):computed.optJSONObject("results").optString("step1")+" (native response units)")+". This is an execution of your frozen skill, not a new instrument reading. Previous blind root-mean-square error: "+computed.optString("priorBlindError")+".",budget);
        JSONObject history="asterion.control.frozen-hidden-interaction-assessment/1".equals(result.opt("schema"))?result:nested;if(history!=null&&"completed-hidden-interaction-experiment".equals(history.opt("state"))&&Boolean.FALSE.equals(history.opt("blindOutcomesUsedToSelectOrFitMechanism")))return limitText("Control inferred how the selected interactions use memory, then froze its program before reading the other original. On that original, "+history.optInt("agreements")+" event results matched and "+history.optInt("disagreements")+" differed. No disagreement was used to retrain it. This is a private experiment, not an installed skill.",budget);
        JSONObject typedLab="asterion.control.frozen-typed-relational-experiment/1".equals(result.opt("schema"))?result:nested;
        if(typedLab!=null&&"completed-typed-relational-experiment".equals(typedLab.opt("state"))&&Boolean.FALSE.equals(typedLab.opt("blindOutcomesUsedToSelectOrFitMechanism"))&&Boolean.FALSE.equals(typedLab.opt("automaticSkillAdmission"))){
            int qualified=typedLab.optInt("qualifiedDistinctRelationCount"),passed=0,failed=0;JSONArray studies=typedLab.optJSONArray("actualIndependentRelationalMechanismStudies");
            for(int i=0;studies!=null&&i<studies.length();i++){JSONObject study=studies.optJSONObject(i),report=study==null?null:study.optJSONObject("nativeIndependentRelationalAssessment");JSONArray assessment=report==null?null:report.optJSONArray("independentAssessment");for(int j=0;assessment!=null&&j<assessment.length();j++){JSONObject a=assessment.optJSONObject(j);if(a!=null&&a.optBoolean("allIndependentlyObservedHeldOutcomesMatched"))passed++;else failed++;}}
            return limitText("Original typed scientific experiment: "+typedLab.optString("originalObjective")+"\n\nControl froze competing conditional explanations before opening the separate blind originals. "+passed+" candidates matched all their held observations; "+failed+" did not. "+qualified+" distinct relation targets retained at least one source-supported conditional mechanism. The remaining explanations may disagree in unobserved conditions; no causal claim, world truth or skill activation follows automatically.",budget);
        }
        JSONObject lab="asterion.control.frozen-skill-blind-measured-assessment/1".equals(result.opt("schema"))?result:nested;if(lab!=null&&"asterion.control.frozen-skill-blind-measured-assessment/1".equals(lab.opt("schema"))&&"completed-local-blind-experiment".equals(lab.opt("state"))&&Boolean.FALSE.equals(lab.opt("automaticSkillAdmission"))&&Boolean.FALSE.equals(lab.opt("blindOutcomesUsedToSelectOrFitMechanism")))return limitText("Local measurement experiment: "+lab.optString("originalObjective")+"\n\nControl created and froze a skill from "+lab.optInt("constructionRows")+" source measurements, then ran it on "+lab.optInt("blindRows")+" separately supplied measurements. Mean absolute error: "+lab.optString("meanAbsoluteError")+"; root-mean-square error: "+lab.optString("rootMeanSquareError")+" (native response units). Error acceptability and source independence are not independently established. The skill is not registered or published."+labFollowUp(lab),budget);
        JSONObject projectData="asterion.control.independent-project-observation-assessment/1".equals(result.opt("schema"))?result:nested;if(projectData!=null&&"completed-original-dataset-comparison".equals(projectData.opt("state"))&&Boolean.FALSE.equals(projectData.opt("mechanismChanged"))&&Boolean.FALSE.equals(projectData.opt("externalEffectsAuthorized")))return "Compared "+projectData.optInt("distinctInputs")+" distinct inputs: "+projectData.optInt("matchesOnInputsNotInConstructionExamples")+" new inputs matched, "+projectData.optInt("disagreedInputs")+" differed, and "+projectData.optInt("internallyInconsistentObservedInputs")+" had conflicting original observations. No source was changed.";
        String publicStudy=publicStudyPreview(result,budget);if(publicStudy==null)publicStudy=publicStudyPreview(nested,budget);if(publicStudy!=null)return publicStudy;
        String privateStudy=localStudyPreview(result,budget);if(privateStudy==null)privateStudy=localStudyPreview(nested,budget);if(privateStudy!=null)return privateStudy;
        if(INTERACTION.equals(result.opt("schema"))||nested!=null&&INTERACTION.equals(nested.opt("schema"))){
            Reply reply=interaction(result);
            // Never trim a clause into a different answer. In particular, do
            // not fall through to a recursive dump of conversation context.
            if(reply.text().length()<=budget)return reply.text();
            String hint="completed".equals(reply.state())?"Open Exact evidence for the full answer.":"No complete answer.";
            return hint.length()<=budget?hint:budget==0?"":"…";
        }
        JSONObject hybridWork="asterion.control.hybrid-work-task/1".equals(result.opt("schema"))?result:nested!=null&&"asterion.control.hybrid-work-task/1".equals(nested.opt("schema"))?nested:null;
        if(hybridWork!=null){
            JSONObject actual=hybridWork.optJSONObject("execution");
            if("completed".equals(hybridWork.opt("state"))&&Boolean.TRUE.equals(hybridWork.opt("objectiveComplete"))&&actual!=null&&"completed".equals(actual.opt("state"))&&hybridWork.optString("workflowDigest").equals(actual.optString("workflowDigest"))&&hybridWork.optString("workflowRequestId").equals(actual.optString("requestId"))&&Boolean.FALSE.equals(actual.opt("externalEffectsAuthorized"))&&actual.optJSONArray("receipts")!=null){
                String detail="Hybrid Work completed "+actual.optJSONArray("receipts").length()+" actual source/native nodes.";
                if(hybridWork.optJSONObject("candidate")!=null)detail+=" Editable document and evidence artifacts are retained for review/export; nothing was published.";
                if(hybridWork.optJSONObject("reviewDraft")!=null&&Boolean.TRUE.equals(hybridWork.opt("ownerPayloadApprovalRequired"))&&Boolean.FALSE.equals(hybridWork.opt("providerInvoked"))){
                    try{JSONObject exact=ControlHybridDrafts.extracted(actual);if(exact!=null&&ControlCognitiveTasks.requestSha256(exact).equals(ControlCognitiveTasks.requestSha256(hybridWork.getJSONObject("reviewDraft"))))detail+=" Exact evidence-derived action draft retained for owner inspection. No provider was invoked; separate owner review remains required.";}catch(Exception invalid){return limitText("Hybrid Work action draft receipt could not be verified. No action completion is claimed.",budget);}
                }
                return limitText(detail,budget);
            }
            return limitText("Hybrid Work remains incomplete. The exact native cursor and any admitted source receipts are retained; no completed result is claimed.",budget);
        }
        String execution=repositoryExecutionPreview(result,budget);if(execution!=null)return execution;
        String repositoryLearning=repositoryLearningPreview(result,budget);if(repositoryLearning!=null)return repositoryLearning;
        String assembly=repositoryAssemblyPreview(result,budget);if(assembly!=null)return assembly;
        String maintenance=repositoryMaintenancePreview(result,budget);if(maintenance!=null)return maintenance;
        String contracts=repositoryContractPreview(result,budget);if(contracts!=null)return contracts;
        String repair=repositoryRepairPreview(result,budget);
        if(repair==null&&nested!=null)repair=repositoryRepairPreview(nested,budget);
        if(repair!=null)return repair;
        String reading=readingCandidatePreview(result,budget);
        if(reading==null&&nested!=null)reading=readingCandidatePreview(nested,budget);
        if(reading!=null)return reading;
        String learning=corpusLearningPreview(result,budget);
        if(learning==null&&nested!=null)learning=corpusLearningPreview(nested,budget);
        if(learning!=null)return learning;
        if(nested!=null&&GROUNDED.equals(nested.opt("schema"))&&
            (incomplete||Boolean.TRUE.equals(result.opt("ok"))&&"checkpointed".equals(nested.opt("status")))){
            // The outer task outcome can stay unfinished even when the last
            // computation returned. Render its evidence with that qualification.
            return reasoning(nested,budget,result);
        }
        // A task can return successfully while its objective remains blocked.
        // Do not unwrap a partial payload ahead of the task's own receipt.
        if(Boolean.TRUE.equals(result.opt("ok"))&&!Boolean.TRUE.equals(result.opt("blocked"))&&
            result.optJSONObject("result")!=null)result=result.optJSONObject("result");
        String schema=result.optString("schema");
        boolean objective=Boolean.TRUE.equals(result.opt("blocked"))&&Boolean.FALSE.equals(result.opt("objectiveComplete"))&&
            Boolean.FALSE.equals(result.opt("competence_acquired"))&&"independent_evidence".equals(result.opt("blockKind"));
        if(objective||resourceBlocked(result))return blocked(result,objective,budget);
        if(schema.equals("asterion.control.exact-linear-result/1"))return linear(result,budget);
        if(schema.equals(GROUNDED))return reasoning(result,budget,result);
        if(schema.equals("asterion.control.source-structure/1"))return source(result,budget);return null;
    }
    /** Null when the storage and dependent-work receipts do not confirm this source. */
    static String sourceDeletionMessage(String id,JSONObject receipt){
        if(id==null||id.isBlank()||receipt==null||!Boolean.TRUE.equals(receipt.opt("ok"))
                ||!Boolean.TRUE.equals(receipt.opt("committed"))||!"source.delete".equals(receipt.opt("kind"))
                ||!(receipt.opt("existed") instanceof Boolean existed))return null;
        Object count=receipt.opt("removed_sources");
        if(!(count instanceof Integer||count instanceof Long)||((Number)count).longValue()!=(existed?1:0))return null;
        JSONObject work=receipt.optJSONObject("task_deletion");
        JSONArray awaiting=work==null?null:work.optJSONArray("awaitingWorkers");
        if(work==null||!id.equals(work.opt("sourceId"))||!Boolean.TRUE.equals(work.opt("ok"))
                ||!Boolean.TRUE.equals(work.opt("complete"))||awaiting==null||awaiting.length()!=0)return null;
        return existed?"Source deleted.":"Source was already absent.";
    }

    private static final String INTERACTION="asterion.control.interaction-result/1";
    record Reply(String text,String state,ControlObjectiveOutcome.View outcome,boolean exactActionProposal){
        Reply(String text,String state){this(text,state,null,false);}
        // A stop can race the UI post after the calculation has returned.
        // Suppress delivery without asserting that the calculation was undone.
        Reply forDelivery(boolean stopped){
            return stopped&&!"cancelled".equals(state)?new Reply("Reply stopped.","cancelled"):this;
        }
        boolean meaningful(){return outcome!=null&&outcome.present()?outcome.speakUseful():"completed".equals(state)&&!text.isBlank();}
        boolean communicative(){
            if("cancelled".equals(state)||exactActionProposal||text.isBlank())return false;
            if(outcome==null||!outcome.present())return meaningful();
            return outcome.valid()&&ControlObjectiveOutcome.communicativeSurface(outcome.processing(),outcome.answerState(),outcome.fulfillment(),outcome.effect(),outcome.meaningful());
        }
        boolean objectiveComplete(){return outcome!=null&&outcome.present()?outcome.valid()&&outcome.objectiveComplete():"completed".equals(state);}
        boolean partial(){return outcome!=null&&outcome.partiallyAnswered();}
        String completionLabel(){return outcome==null?"":outcome.label();}
        String settledLabel(String whenComplete,String whenIncomplete){
            if("cancelled".equals(state))return "Stopped";
            String label=completionLabel();return label.isBlank()?objectiveComplete()?whenComplete:whenIncomplete:label;
        }
    }

    private static boolean fixedProfile(JSONObject value){
        JSONObject boundary=value==null?null:value.optJSONObject("policyBoundary");
        return boundary!=null&&Boolean.FALSE.equals(boundary.opt("renewableByPrimitiveGrant"));
    }
    /** Display the exact observed fit/selection outcome without treating a
     * lexical or dependency model as acquired general conversational AI. */
    private static String corpusLearningPreview(JSONObject result,int budget){
        JSONArray documents=result.optJSONArray("sourceDocuments"),selection=result.optJSONArray("semanticSelection");
        if(documents==null||selection==null||result.optJSONObject("inductionBoundary")==null||
            !Boolean.FALSE.equals(result.opt("generalLanguageQualified"))||
            !Boolean.FALSE.equals(result.opt("worldFactsAsserted"))||
            !Boolean.FALSE.equals(result.opt("selectionParametersUpdated")))return null;
        long fit=0,held=0,rejected=0;int fitFiles=0,heldFiles=0,exact=0;
        for(int i=0;i<documents.length();i++){
            JSONObject row=documents.optJSONObject(i);
            if(row==null||row.optLong("acceptedSentences",-1)<0||row.optLong("rejectedSentences",-1)<0)
                return "Corpus source accounting unavailable. Open Exact evidence.";
            long accepted=row.optLong("acceptedSentences"),gaps=row.optLong("rejectedSentences");
            if("fit".equals(row.opt("partition"))){fit+=accepted;fitFiles++;}
            else if("selection".equals(row.opt("partition"))){held+=accepted;heldFiles++;}
            else return "Corpus partition accounting unavailable. Open Exact evidence.";
            rejected+=gaps;
        }
        for(int i=0;i<selection.length();i++){
            JSONObject row=selection.optJSONObject(i);if(row!=null&&Boolean.TRUE.equals(row.opt("exact")))exact++;
        }
        String title=switch(result.optString("state")){
            case "fitted"->"Candidate fitted to the evaluated source evidence.";
            case "suspended"->"Native acquisition has not finished.";
            case "unresolved"->"Candidate did not establish all required selection outcomes.";
            default->"Native language acquisition evidence.";
        };
        StringBuilder text=new StringBuilder(title).append("\n\nFitting: ").append(fit).append(" aligned sentences from ").append(fitFiles)
            .append(" source(s).\nSelection: ").append(held).append(" aligned sentences from ").append(heldFiles)
            .append(" separate source(s).\nOriginal alignment gaps: ").append(rejected)
            .append(".\nExact independently evaluated selection: ").append(exact).append(" / ").append(selection.length()).append('.');
        JSONObject progress=result.optJSONObject("progress");
        if(progress!=null&&progress.opt("committedInductionSteps") instanceof Number work)
            text.append("\nCommitted native induction steps: ").append(work).append('.');
        text.append("\n\nNo general-language qualification, world-fact assertion or automatic model activation.");
        if(text.length()<=budget)return text.toString();
        String shortResult=title+" Open Exact evidence for details.";
        return shortResult.length()<=budget?shortResult:budget==0?"":"…";
    }
    private static boolean saveAllowed(JSONObject value){
        return (!value.has("continuationSaved")||Boolean.TRUE.equals(value.opt("continuationSaved")))
            &&(!value.has("ok")||Boolean.TRUE.equals(value.opt("ok")));
    }

    private static boolean allowsAnswer(JSONObject value){
        return (!value.has("ok")||Boolean.TRUE.equals(value.opt("ok")))
            &&(!value.has("blocked")||Boolean.FALSE.equals(value.opt("blocked")))
            &&(!value.has("objectiveComplete")||Boolean.TRUE.equals(value.opt("objectiveComplete")))
            &&(!value.has("taskState")||"completed".equals(value.opt("taskState")))
            &&(!value.has("status")||"completed".equals(value.opt("status")))
            &&(!value.has("state")||"answered".equals(value.opt("state"))||"completed".equals(value.opt("state")));
    }
    private static boolean taskState(JSONObject value,String state){
        return state.equals(value.opt("taskState"))||state.equals(value.opt("state"))||state.equals(value.opt("status"));
    }

    /** The workspace accumulates answer clauses as it realizes them. An
     * unfinished receipt can therefore contain convincing but partial text.
     * Chat, recovered turns and Native work must share the same decision. */
    static JSONObject wholeProjectProposal(JSONObject envelope,String exactObjective){
        if(envelope==null)return null;
        try{
            JSONObject r=INTERACTION.equals(envelope.opt("schema"))?envelope:envelope.optJSONObject("result");
            if(r==null||!INTERACTION.equals(r.opt("schema"))||!"answered".equals(r.opt("state")))return null;
            JSONObject answers=r.getJSONObject("answers"),meaning=r.getJSONObject("meaning"),grounding=r.getJSONObject("grounding"),p=answers.getJSONObject("wholeProjectIntent");
            String objective=p.getString("originalObjective"),source=p.getString("sourceRoot"),pin=p.getString("originalObjectiveSha256");
            JSONObject learned=null;boolean ordinaryIntent="original-whole-project-intent-review".equals(answers.opt("status"))&&"construct-original-whole-project".equals(meaning.opt("act"));
            var assessment=ControlGeneratedSourcePortfolio.assessInteraction(r,objective,source);
            java.util.List<ControlGeneratedSourcePortfolio.Choice> candidates=assessment.choices();
            if(assessment.unavailable()==0&&candidates.size()==1&&Boolean.TRUE.equals(candidates.get(0).preview().opt("actualOriginalSourceOriginatedByNativeGeneration")))
                learned=ControlWholeProjectGoal.exactLearnedSourceArtifact(candidates.get(0).preview(),objective);
            boolean unreviewableConstruction=assessment.unavailable()>0&&"original-native-construction-unresolved".equals(answers.opt("status"))&&"construct-original-native-mechanism".equals(meaning.opt("act"));
            if(!ordinaryIntent&&candidates.isEmpty()&&!unreviewableConstruction||
               !"asterion.control.ordinary-whole-project-intent-proposal/1".equals(p.opt("schema"))||!source.equals(meaning.opt("utteranceSource"))||!source.equals(grounding.opt("utteranceSource"))||
               !NexusLibraryProtocol.hash(objective.getBytes(java.nio.charset.StandardCharsets.UTF_8)).equals(pin)||!pin.equals(meaning.opt("originalObjectiveSha256"))||
               exactObjective!=null&&!objective.equals(exactObjective)&&!objective.equals(exactObjective.strip())||
               !Boolean.FALSE.equals(p.opt("actualSourceCandidateConstructed"))||!Boolean.TRUE.equals(p.opt("projectWorkerReviewRequired"))||
               !Boolean.FALSE.equals(p.opt("externalEffectsAuthorized"))||!Boolean.FALSE.equals(p.opt("publicationAuthorized"))||
               !Boolean.FALSE.equals(p.opt("productionActivationAuthorized"))||!Boolean.FALSE.equals(grounding.opt("worldEffectsExecuted")))return null;
            JSONObject proposal=new JSONObject().put("sourceRoot",source).put("originalObjectiveSha256",pin).put("reviewRequired",true);
            if(learned!=null)proposal.put("reviewedLearnedSourceArtifact",learned);
            if(!candidates.isEmpty())proposal.put("reviewedGeneratedSourceAlternatives",ControlGeneratedSourcePortfolio.savedPreviews(candidates));
            if(assessment.unavailable()>0)proposal.put("unavailableGeneratedSourceAlternatives",assessment.unavailable()).put("generatedSourceReviewNotice",assessment.notice());
            return proposal;
        }catch(Exception invalid){return null;}
    }
    static Reply interaction(JSONObject envelope){
        if("asterion.control.original-temporal-visual-evidence/1".equals(envelope.opt("schema"))){
            JSONArray hashes=envelope.optJSONArray("sourceFrameHashes"),pairs=envelope.optJSONArray("pairComparisons");
            boolean verified=Boolean.FALSE.equals(envelope.opt("externalEffectsAuthorized"))&&Boolean.FALSE.equals(envelope.opt("semanticWorldEventEstablished"))&&Boolean.TRUE.equals(envelope.opt("comparedConsentBoundPreviews"))&&hashes!=null&&hashes.length()==2&&pairs!=null&&pairs.length()==1;
            if(verified){JSONObject p=pairs.optJSONObject(0);verified=p!=null&&hashes.optString(0).matches("[a-f0-9]{64}")&&hashes.optString(1).matches("[a-f0-9]{64}")&&hashes.optString(0).equals(p.optString("firstRasterSha256"))&&hashes.optString(1).equals(p.optString("secondRasterSha256"))&&Boolean.FALSE.equals(p.opt("physicalObjectIdentityEstablished"));}
            if(verified&&envelope.opt("answer") instanceof String text&&!text.isBlank())return new Reply(inertAnswer(text),"compared".equals(envelope.opt("state"))&&Boolean.TRUE.equals(envelope.opt("allFramePairsCompared"))?"completed":"unresolved");
            return new Reply("The exact temporal preview evidence could not be verified.","unresolved");
        }
        Reply reply=applyObjectiveOutcome(envelope,interactionCore(envelope));
        // The user receives exactly the native candidate rather than a
        // diagnostic inventory or an extra unrelated paraphrase prompt.
        JSONObject nativeResult=ControlObjectiveOutcome.interaction(envelope);
        if(nativeResult!=null&&verifiedLearnedDialogue(nativeResult)!=null)return reply;

        JSONObject nested=envelope.optJSONObject("result"),result=!INTERACTION.equals(envelope.opt("schema"))&&nested!=null&&INTERACTION.equals(nested.opt("schema"))?nested:envelope;
        JSONObject offer=result.optJSONObject("paraphraseFeedbackOffer"),grounding=result.optJSONObject("grounding");
        // A structural diagnostic remains in the Work evidence. It is not
        // another user-facing answer or instruction appended to Chat.
        if(reply.exactActionProposal()||offer==null||grounding==null||!"asterion.control.paraphrase-feedback-offer/1".equals(offer.opt("schema"))||
            !Boolean.FALSE.equals(offer.opt("confirmedEquivalent"))||!grounding.optString("utteranceSource").equals(offer.opt("utteranceSource"))||
            "volatile-history-disabled".equals(result.opt("retention"))||"volatile-history-disabled".equals(envelope.opt("retention"))||
            !saveAllowed(result)||!saveAllowed(envelope)||result.optString("contextRecordId").isBlank()||result.optJSONObject("contextCorrectionOffer")!=null||
            !offer.optString("utteranceSource").matches("utterance:[a-fA-F0-9]{64}")||!offer.optString("earlierSource").matches("utterance:[a-fA-F0-9]{64}")||
            offer.optString("utteranceSource").equals(offer.optString("earlierSource")))return reply;
        String earlier=offer.optString("earlierText"),verified=offer.optString("verifiedText");
        if(earlier.isBlank()||verified.isBlank()||earlier.codePoints().anyMatch(c->Character.isISOControl(c)||Character.getType(c)==Character.FORMAT)||
            verified.codePoints().anyMatch(c->Character.isISOControl(c)||Character.getType(c)==Character.FORMAT)||earlier.contains("`")||verified.contains("`")||earlier.contains("](")||verified.contains("](")||earlier.contains("**")||verified.contains("**"))return reply;
        return new Reply(inertAnswer(reply.text()+"\n\nDid your earlier wording ‘"+earlier+"’ mean the same thing as ‘"+verified+"’? If so, reply ‘remember equivalent wording’ to keep it as a learning example."),reply.state(),reply.outcome(),reply.exactActionProposal());
    }
    // Host continuations may return observations through existing exact
    // validators. This never consults objectiveOutcome recursively or grants
    // authority: the caller has already entered its separately admitted
    // host route. A useful typed observation remains distinct from fulfillment.
    static boolean verifiedHostPresentation(JSONObject result){
        Reply observed=interactionCore(result);
        if("completed".equals(observed.state())&&!observed.text().isBlank())return true;
        if(!ControlIntegrationServices.verifiedOriginalReassessmentText(result).isBlank())return true;
        String answer=result.optString("answer","");JSONObject answers=result.optJSONObject("answers");
        return reviewableProposal(result,answers)!=null||!answer.isBlank()&&
            (observed.text().equals(inertAnswer(answer))||observed.text().equals(answer));
    }
    /** The actual native generated surface is a conversational proposal,
     * not an independent fact or qualified objective completion. */
    private static String verifiedLearnedDialogue(JSONObject result){
        try{
            JSONObject answers=result.optJSONObject("answers"),grounding=result.optJSONObject("grounding");
            if(answers==null||grounding==null||!"native-learned-conversation-candidate".equals(answers.opt("status"))||
                !Boolean.FALSE.equals(grounding.opt("worldEffectsExecuted"))||!Boolean.FALSE.equals(answers.opt("externalEffectsAuthorized"))||
                !("answered".equals(result.opt("state"))||"unresolved".equals(result.opt("state"))))return null;
            JSONObject receipt=answers.getJSONObject("actualNativeLearnedDialogueResponse"),decode=receipt.getJSONObject("actualCandidateDecoding");
            String text=result.getString("answer");
            if(text.isBlank()||!"asterion.control.ordinary-native-learned-language-response/1".equals(receipt.opt("schema"))||
                !grounding.optString("utteranceSource").equals(receipt.opt("originalSource"))||
                !Boolean.FALSE.equals(receipt.opt("actualIndependentTruthOrCompetenceEstablished"))||
                !Boolean.FALSE.equals(receipt.opt("actualExternalEffectExecuted"))||!Boolean.FALSE.equals(receipt.opt("externalEffectsAuthorized"))||
                !receipt.optString("actualModelCheckpointSha256").matches("[a-f0-9]{64}")||
                !receipt.optString("actualModelCheckpointSha256").equals(decode.opt("frozenCheckpointSha256"))||
                !Boolean.TRUE.equals(decode.opt("candidateDecodingComplete"))||
                !NexusLibraryProtocol.hash(text.getBytes(java.nio.charset.StandardCharsets.UTF_8)).equals(receipt.opt("actualExactCandidateTextSha256")))return null;
            JSONArray alternatives=decode.getJSONArray("actualCandidateAlternatives");boolean found=false;
            for(int i=0;i<alternatives.length();i++){JSONObject row=alternatives.getJSONObject(i);if(text.equals(row.opt("candidateText"))&&Boolean.FALSE.equals(row.opt("meaningOrFactualTruthEstablished")))found=true;}
            return found?text:null;
        }catch(Exception invalid){return null;}
    }
    private static Reply applyObjectiveOutcome(JSONObject envelope,Reply rendered){
        JSONObject result=ControlObjectiveOutcome.interaction(envelope);
        ControlObjectiveOutcome.View outcome=ControlObjectiveOutcome.inspect(envelope);
        if(result==null||"cancelled".equals(rendered.state()))return rendered;
        boolean proposal=reviewableProposal(result,result.optJSONObject("answers"))!=null;
        if(!outcome.present()){
            // Older native kernels may have no common ledger. Preserve the
            // result of their exact existing protocol validators, but never
            // transform an explicitly unfinished computation/proposal into
            // completed objective work merely because it has display text.
            if(proposal)return new Reply(rendered.text(),"unresolved",null,true);
            if((Boolean.FALSE.equals(result.opt("objectiveComplete"))||ControlObjectiveOutcome.legacyIncomplete(result))&&"completed".equals(rendered.state()))
                return new Reply(rendered.text(),"unresolved",null,false);
            if("completed".equals(rendered.state())&&INTERACTION.equals(result.opt("schema"))&&
                !Boolean.TRUE.equals(result.opt("objectiveComplete")))
                return new Reply(rendered.text(),"unresolved");
            return rendered;
        }
        if(!outcome.valid())return new Reply("The returned native completion evidence did not match the original objective. No completed result or action is established.","unresolved",outcome,false);
        String learned=verifiedLearnedDialogue(result);
        if(learned!=null&&!outcome.objectiveComplete()&&!outcome.suspended()&&"none".equals(outcome.effect()))
            return new Reply(inertAnswer(learned),"unresolved",outcome,false);

        JSONObject objectiveAnswers=result.optJSONObject("answers");if(objectiveAnswers!=null&&"source-qualified-adaptive-concept-inference".equals(objectiveAnswers.opt("status"))&&verifiedAdaptiveContextInference(result,objectiveAnswers)==null)return new Reply("The current conditional source inference could not be verified.","unresolved");
        if(objectiveAnswers!=null&&"source-qualified-conditional-native-process-inference".equals(objectiveAnswers.opt("status"))&&verifiedSourceProcessInference(result,objectiveAnswers)==null)return new Reply("The current conditional process inference could not be verified.","unresolved");
        boolean exactProposal=proposal&&outcome.awaitingAction();
        String text=rendered.text();
        String reassessed=ControlIntegrationServices.verifiedOriginalReassessmentText(result);
        if(!reassessed.isBlank()&&!text.contains(reassessed)&&result.opt("answer") instanceof String exactAnswer&&exactAnswer.endsWith(reassessed))text=inertAnswer(exactAnswer);
        // A native answer that has independently bound its own original
        // obligations need not use one of the historical presentation status
        // names. Ordinary new meanings can reach both Chat and Elysium as
        // inert answer text, not an executable fence or external claim.
        if((outcome.meaningful()||"partial".equals(outcome.answerState())&&!outcome.suspended())&&result.opt("answer") instanceof String answer&&!answer.isBlank()&&
                !exactProposal&&"none".equals(outcome.effect())&&!"completed".equals(rendered.state())&&
                !result.has("hostObjectiveOutcome"))text=inertAnswer(answer);
        JSONObject combinedAnswers=result.optJSONObject("answers");
        // New native communicative programs bind the actual complete or
        // partial source scope to the emitted answer. Preserve that answer
        // even if a legacy presentation already labelled a shorter generic
        // surface completed; objective delivery state remains authoritative.
        JSONObject nativeMeaning=combinedAnswers==null?null:combinedAnswers.optJSONObject("actualMeaningCommunicativeProgram");
        boolean exactNativeScope=combinedAnswers!=null&&combinedAnswers.optString("actualScopePresentationResponseSha256").matches("[a-f0-9]{64}");
        boolean exactNativeMeaning=nativeMeaning!=null&&nativeMeaning.optString("actualExactNativeResponseSha256").matches("[a-f0-9]{64}");
        JSONObject nativeReport=combinedAnswers==null?null:combinedAnswers.optJSONObject("actualNativeReportDeliveryContract");
        boolean exactNativeReport=nativeReport!=null&&"asterion.control.native-source-report-delivery/1".equals(nativeReport.opt("schema"))&&nativeReport.optString("actualExactNativeReportResponseSha256").matches("[a-f0-9]{64}");
        if((exactNativeScope||exactNativeMeaning||exactNativeReport)&&!exactProposal&&!outcome.suspended()&&"none".equals(outcome.effect())&&
                (outcome.meaningful()||"partial".equals(outcome.answerState()))&&!result.has("hostObjectiveOutcome")&&
                result.opt("answer") instanceof String exactNativeAnswer&&!exactNativeAnswer.isBlank())
            text=inertAnswer(exactNativeAnswer);
        if(outcome.objectiveComplete()&&!exactProposal&&"none".equals(outcome.effect())&&combinedAnswers!=null&&combinedAnswers.optJSONObject("actualCombinedOriginalScopeAnswerProof")!=null&&result.opt("answer") instanceof String full&&!full.isBlank())
            text=inertAnswer(full);
        if(outcome.partiallyAnswered()&&!exactProposal&&outcome.required()>0&&outcome.fulfilled()<outcome.required()&&
                !outcome.suspended()&&!text.isBlank())
            text+="\n\n"+outcome.fulfilled()+" of "+outcome.required()+" required parts established; the original objective is incomplete.";
        return new Reply(text,outcome.deliveryState(),outcome,exactProposal);
    }
    /** Display the exact conditional native representation inference without
     * presenting historical qualification as observed current world truth.
     * Validate the original request, current source, masked peer computation
     * and actual independently retained mechanism before returning its prose. */
    private static String verifiedAdaptiveContextInference(JSONObject result,JSONObject answers){
        try{
            if(result==null||answers==null||!"source-qualified-adaptive-concept-inference".equals(answers.opt("status"))||!"answered".equals(result.opt("state"))||!"done".equals(result.opt("phase")))return null;
            JSONObject receipt=answers.optJSONObject("actualConditionalSourceInferenceReceipt"),body=receipt==null?null:receipt.optJSONObject("body"),inference=answers.optJSONObject("actualCurrentInference"),q=inference==null?null:inference.optJSONObject("qualification"),p=inference==null?null:inference.optJSONObject("currentInference"),meaning=result.optJSONObject("meaning"),grounding=result.optJSONObject("grounding");
            if(body==null||p==null||q==null||meaning==null||grounding==null||!"asterion.control.native-context-conditional-inference/1".equals(body.opt("schema"))||!receipt.optString("digest").equals(ControlCognitiveTasks.requestSha256(body))||!body.optString("actualCurrentInferenceDigest").equals(ControlCognitiveTasks.requestSha256(inference))||!body.optString("actualIndependentRepresentationQualificationDigest").equals(ControlCognitiveTasks.requestSha256(q)))return null;
            if(!"native-adapted-concept-source-inference".equals(meaning.opt("act"))||!body.optString("originalObjectiveSource").equals(meaning.opt("utteranceSource"))||!body.optString("originalObjectiveSource").equals(grounding.opt("utteranceSource"))||!body.optString("originalObjectiveSha256").matches("[a-f0-9]{64}")||!Boolean.FALSE.equals(grounding.opt("worldEffectsExecuted")))return null;
            JSONObject owner=result.optJSONObject("actualOriginalOwnerSourceIdentity");if(owner!=null&&(!body.optString("originalObjectiveSource").equals(owner.opt("actualOriginalOwnerSource"))||!body.optString("originalObjectiveSha256").equals(owner.opt("actualOriginalOwnerTextSha256"))))return null;
            for(String flag:new String[]{"directOutcomeObserved","worldTruthEstablished","activationAuthorized","workflowInputAuthorized","externalEffectsAuthorized"})if(!Boolean.FALSE.equals(body.opt(flag)))return null;
            if(!Boolean.TRUE.equals(body.opt("actualCurrentSourceExcludedFromPriorQualification"))||!Boolean.TRUE.equals(body.opt("actualCurrentScopeConditionalBehaviorSupported"))||!Boolean.TRUE.equals(inference.opt("actualCurrentScopeConditionalBehaviorSupported"))||!Boolean.FALSE.equals(p.opt("directOutcomeObserved"))||!Boolean.FALSE.equals(answers.opt("historicalValuesReused"))||!Boolean.FALSE.equals(answers.opt("worldTruthEstablished"))||!Boolean.FALSE.equals(answers.opt("workflowInputAuthorized"))||!Boolean.FALSE.equals(answers.opt("externalEffectsAuthorized")))return null;
            if(!Boolean.TRUE.equals(q.opt("fitEligible"))||!Boolean.TRUE.equals(q.opt("qualified"))||!Boolean.FALSE.equals(q.opt("historicalValuesRetained"))||!Boolean.FALSE.equals(q.opt("activationAuthorized"))||!Boolean.FALSE.equals(q.opt("externalEffectsAuthorized"))||!q.optString("candidateDigest").matches("[a-f0-9]{64}")||!q.optString("recoverablePredecessorRuleDigest").matches("[a-f0-9]{64}"))return null;
            JSONArray fit=q.optJSONArray("fitOutcomeWitnessDigests"),held=q.optJSONArray("independentHeldOutcomeWitnessDigests");if(fit==null||held==null||fit.length()==0||held.length()==0)return null;java.util.HashSet<String> evidencePins=new java.util.HashSet<>();for(JSONArray list:new JSONArray[]{fit,held})for(int i=0;i<list.length();i++){String d=list.getString(i);if(!d.matches("[a-f0-9]{64}")||!evidencePins.add(d))return null;}
            String root=body.optString("actualCurrentOriginalSourceId"),scope=body.optString("actualCurrentSourceScopeDigest");if(root.isBlank()||!root.equals(inference.opt("currentSourceId"))||!scope.matches("[a-f0-9]{64}")||!scope.equals(inference.opt("currentSourceScopeDigest"))||!body.optString("actualCurrentCollectionPointer").equals(inference.optString("currentSourceCollectionPointer")))return null;
            JSONArray pins=body.optJSONArray("actualCurrentOriginalSourcePins");if(pins==null||pins.length()==0||!sameNativeValue(pins,inference.opt("originalCurrentSourcePins")))return null;java.util.Set<String> currentPins=new java.util.HashSet<>();for(int i=0;i<pins.length();i++){String d=pins.getString(i);if(!d.matches("[a-f0-9]{64}"))return null;currentPins.add(d);}
            JSONObject reviewed=result.optJSONObject("reviewedEvidence");JSONArray sourceReceipts=reviewed==null?null:reviewed.optJSONArray("sourceReceipts");boolean sourceMatched=false;
            for(int i=0;sourceReceipts!=null&&i<sourceReceipts.length();i++){JSONObject source=sourceReceipts.getJSONObject(i);if(root.equals(source.opt("sourceRoot"))&&currentPins.contains(source.optString("sourceSha256"))&&!source.optString("kind").equals("typed-observation"))sourceMatched=true;}
            if(!sourceMatched)return null;JSONArray operands=meaning.optJSONArray("operandSources"),priorRoots=q.optJSONArray("sourceDependencies");if(operands==null||priorRoots==null||priorRoots.length()==0)return null;java.util.Set<String> allRoots=new java.util.HashSet<>();for(int i=0;i<operands.length();i++)allRoots.add(operands.getString(i));if(!allRoots.contains(root)||!allRoots.contains(body.optString("originalObjectiveSource")))return null;for(int i=0;i<priorRoots.length();i++){String prior=priorRoots.getString(i);if(prior.equals(root)||!allRoots.contains(prior))return null;}
            String comparison=body.optString("actualCurrentMaskedOutcomeComparisonDigest");if(!comparison.matches("[a-f0-9]{64}")||!comparison.equals(inference.opt("actualCurrentMaskedOutcomeComparisonDigest"))||body.optLong("actualCurrentComparedRows",-1)<4||body.optLong("actualCurrentComparedRows",-1)!=inference.optLong("actualCurrentComparedRows",-2)||body.optLong("actualCurrentRegressedRows",-1)!=0||inference.optLong("actualCurrentRegressedRows",-1)!=0||body.optLong("actualCurrentUnresolvedRows",-1)!=0||inference.optLong("actualCurrentUnresolvedRows",-1)!=0)return null;
            long target=body.optLong("actualTargetOriginalRowOrdinal",-1);if(target<0||target!=p.optLong("targetOriginalRowOrdinal",-2))return null;JSONArray peers=body.optJSONArray("actualObservedPeerRows"),roles=body.optJSONArray("actualCurrentRolePointers"),values=p.optJSONArray("currentContextValues");if(peers==null||peers.length()<2||roles==null||roles.length()<3||values==null||values.length()!=roles.length()||!sameNativeValue(peers,p.opt("actualIndependentCurrentPeerRows"))||!sameNativeValue(roles,p.opt("currentContextRolePointers")))return null;
            java.util.Set<Long> distinctPeers=new java.util.HashSet<>();for(int i=0;i<peers.length();i++){if(!(peers.opt(i) instanceof Number number)||number.longValue()<0||number.longValue()==target||!distinctPeers.add(number.longValue()))return null;}
            String outcome=body.optString("actualConditionalOutcomeRolePointer");if(!outcome.startsWith("/")||!outcome.equals(p.opt("inferredMissingOutcomeRolePointer"))||!sameNativeValue(body.opt("actualConditionalOutcomeValue"),p.opt("conditionalInferredOutcomeValue")))return null;java.util.Set<String> distinctRoles=new java.util.HashSet<>();for(int i=0;i<roles.length();i++){String role=roles.getString(i);if(!role.startsWith("/")||role.equals(outcome)||role.startsWith(outcome+"/")||outcome.startsWith(role+"/")||!distinctRoles.add(role)||values.isNull(i))return null;}
            JSONObject carrier=p.optJSONObject("actualLosslessCurrentSourceCarrierReceipt"),carried=body.optJSONObject("actualLosslessCurrentSourceCarrierReceipt");
            if(carrier!=null||carried!=null){
                if(carrier==null||carried==null||!sameNativeValue(carrier,carried)||!verifiedLosslessCarrier(carrier,body,root,scope,currentPins,target,distinctPeers,roles,values,outcome))return null;
                if(p.has("actualOwnerReferencedOriginalAxisKey")||body.has("actualOwnerReferencedOriginalAxisKey")){
                    if(!(p.opt("actualOwnerReferencedOriginalAxisKey") instanceof String key)||!key.equals(body.opt("actualOwnerReferencedOriginalAxisKey")))return null;
                }
            }else if(p.has("actualLosslessCurrentSourceCarrierReceipt")||body.has("actualLosslessCurrentSourceCarrierReceipt"))return null;
            return result.opt("answer") instanceof String text&&!text.isBlank()?inertAnswer(text):null;
        }catch(Exception invalid){return null;}
    }
    /** The native mechanism may operate over a reversible relational view
     * rather than an original array. Verify the exact original structural
     * axis, target and peer keys and their role pointer transport. Derived
     * row ordinals alone cannot establish original source identity. */
    private static boolean verifiedLosslessCarrier(JSONObject receipt,JSONObject conditional,String root,String scope,java.util.Set<String> pins,long target,java.util.Set<Long> peers,JSONArray roles,JSONArray values,String outcome)throws Exception{
        JSONObject b=receipt.optJSONObject("body"),axis=b==null?null:b.optJSONObject("actualNativeCarrierAxis");
        if(b==null||axis==null||!"asterion.control.lossless-current-source-carrier/1".equals(b.opt("schema"))||!receipt.optString("digest").equals(ControlCognitiveTasks.requestSha256(b))||!b.optString("actualNativeCarrierAxisDigest").equals(ControlCognitiveTasks.requestSha256(axis)))return false;
        String collection=b.optString("actualOriginalCollectionPointer");if(!root.equals(b.opt("actualOriginalSourceId"))||!scope.equals(b.opt("actualOriginalSourceScopeDigest"))||!pins.contains(b.optString("actualOriginalSourceSha256"))||!collection.equals(conditional.opt("actualCurrentCollectionPointer"))||!collection.isEmpty()&&!collection.startsWith("/"))return false;
        for(String flag:new String[]{"actualOriginalPointersReopenedAgainstExactCurrentSourceBytes","actualOriginalOrderOrKeyIdentityPreserved","actualOutcomeLabelsNotUsedToChooseCarrierAxes","actualCurrentCarrierNotIndependentQualification"})if(!Boolean.TRUE.equals(b.opt(flag)))return false;
        if(!Boolean.FALSE.equals(b.opt("externalEffectsAuthorized")))return false;
        String mode=axis.optString("mode");boolean column="keyed-column-axis".equals(mode);if(!column&&!"keyed-record-axis".equals(mode))return false;
        JSONArray keys=axis.optJSONArray("keys"),columns=axis.optJSONArray("columns"),rows=b.optJSONArray("actualExactOriginalRowsAndCellWitnesses");
        if(keys==null||keys.length()==0||rows==null||rows.length()!=peers.size()+1||target>=keys.length()||column&&(columns==null||columns.length()<2)||!column&&columns!=null&&columns.length()!=0)return false;
        java.util.Set<String> originalKeys=new java.util.HashSet<>(),originalColumns=new java.util.HashSet<>();String prior=null;
        for(int i=0;i<keys.length();i++){if(!(keys.opt(i) instanceof String key)||!originalKeys.add(key)||prior!=null&&compareScalarOrder(prior,key)>=0)return false;prior=key;}
        prior=null;for(int i=0;columns!=null&&i<columns.length();i++){if(!(columns.opt(i) instanceof String key)||!originalColumns.add(key)||prior!=null&&compareScalarOrder(prior,key)>=0)return false;prior=key;}
        java.util.Set<Long> observed=new java.util.HashSet<>();java.util.Set<String> originalPointers=new java.util.HashSet<>();
        for(int i=0;i<rows.length();i++){
            JSONObject row=rows.optJSONObject(i);if(row==null||!(row.opt("actualCurrentNormalizedRowOrdinal") instanceof Number number))return false;
            long ordinal=number.longValue();boolean isTarget=ordinal==target;if(ordinal<0||ordinal>=keys.length()||!observed.add(ordinal)||!isTarget&&!peers.contains(ordinal)||!Boolean.valueOf(isTarget).equals(row.opt("actualCurrentTargetRow")))return false;
            String key=keys.getString((int)ordinal);if(!key.equals(row.opt("actualExactOriginalAxisKey"))||isTarget&&conditional.has("actualOwnerReferencedOriginalAxisKey")&&!key.equals(conditional.opt("actualOwnerReferencedOriginalAxisKey")))return false;
            JSONArray cells=row.optJSONArray("actualOriginalCellWitnesses");if(cells==null||cells.length()!=roles.length()+1)return false;
            for(int j=0;j<cells.length();j++){
                JSONObject cell=cells.optJSONObject(j);boolean isOutcome=j==roles.length();String role=isOutcome?outcome:roles.getString(j);
                if(cell==null||!role.equals(cell.opt("actualNormalizedRolePointer")))return false;
                String expected=carrierPointer(collection,key,role,column,originalColumns);
                if(expected==null||!expected.equals(cell.opt("actualOriginalCellPointer"))||!originalPointers.add(expected))return false;
                boolean missing=isTarget&&isOutcome;
                if(!Boolean.valueOf(!missing).equals(cell.opt("actualOriginalValueObserved")))return false;
                if(missing){if(!cell.isNull("actualOriginalValueSha256"))return false;}
                else{
                    String digest=cell.optString("actualOriginalValueSha256");if(!digest.matches("[a-f0-9]{64}"))return false;
                    Object value=isOutcome?conditional.opt("actualConditionalOutcomeValue"):isTarget?values.opt(j):null;
                    if(value!=null&&!digest.equals(ControlCognitiveTasks.requestSha256(new JSONObject().put("value",value))))return false;
                }
            }
        }
        return observed.contains(target)&&observed.containsAll(peers);
    }
    private static int compareScalarOrder(String a,String b){
        int i=0,j=0;while(i<a.length()&&j<b.length()){int x=a.codePointAt(i),y=b.codePointAt(j);if(x!=y)return Integer.compare(x,y);i+=Character.charCount(x);j+=Character.charCount(y);}
        return Integer.compare(a.length()-i,b.length()-j);
    }
    private static String carrierEscape(String value){return value.replace("~","~0").replace("/","~1");}
    private static String carrierPointer(String collection,String key,String role,boolean column,java.util.Set<String> columns){
        if(!role.startsWith("/"))return null;
        if(!column)return collection+"/"+carrierEscape(key)+role;
        int split=role.indexOf('/',1);String head=split<0?role.substring(1):role.substring(1,split),name=head.replace("~1","/").replace("~0","~");
        if(!columns.contains(name)||!carrierEscape(name).equals(head))return null;
        return collection+"/"+head+"/"+carrierEscape(key)+(split<0?"":role.substring(split));
    }
    /** Reopen exact independently acquired process lineage and current
     * source-calibrated transition evidence before rendering a conditional
     * prediction. No native program result constitutes a new causal
     * observation or fulfilled external objective. */
    private static String verifiedSourceProcessInference(JSONObject result,JSONObject answers){
        try{
            if(result==null||answers==null||!"source-qualified-conditional-native-process-inference".equals(answers.opt("status"))||!"done".equals(result.opt("phase"))||!"answered".equals(result.opt("state")))return null;
            JSONObject receipt=answers.optJSONObject("actualConditionalSourceProcessInferenceReceipt"),b=receipt==null?null:receipt.optJSONObject("body"),study=answers.optJSONObject("actualCurrentSourceProcessTransferStudy"),meaning=result.optJSONObject("meaning"),grounding=result.optJSONObject("grounding");
            if(b==null||study==null||meaning==null||grounding==null||!"asterion.control.ordinary-source-process-inference-receipt/1".equals(b.opt("schema"))||!receipt.optString("digest").equals(ControlCognitiveTasks.requestSha256(b))||!b.optString("actualCurrentCompleteSourceProcessStudyDigest").equals(ControlCognitiveTasks.requestSha256(study)))return null;
            String objective=b.optString("actualOriginalObjectiveSource"),ownerHash=b.optString("actualOriginalObjectiveSha256");if(objective.isBlank()||!ownerHash.matches("[a-f0-9]{64}")||!objective.equals(meaning.opt("utteranceSource"))||!objective.equals(grounding.opt("utteranceSource"))||!Boolean.FALSE.equals(grounding.opt("worldEffectsExecuted"))||!"native-source-relational-inference".equals(meaning.opt("act")))return null;
            JSONObject owner=result.optJSONObject("actualOriginalOwnerSourceIdentity");if(owner!=null&&(!objective.equals(owner.opt("actualOriginalOwnerSource"))||!ownerHash.equals(owner.opt("actualOriginalOwnerTextSha256"))))return null;
            for(String flag:new String[]{"actualDirectRequestedStateObserved","actualIndependentDestinationQualificationEstablished","actualWorldCausalEffectEstablished","externalEffectsAuthorized"})if(!Boolean.FALSE.equals(b.opt(flag)))return null;
            for(String flag:new String[]{"actualObjectiveFulfillmentEstablished","closureComplete","worldTruthEstablished","historicalValuesReused","workflowInputAuthorized","externalEffectsAuthorized"})if(!Boolean.FALSE.equals(answers.opt(flag)))return null;
            if(!Boolean.TRUE.equals(study.opt("actualCurrentProcessSearchComplete"))||!Boolean.TRUE.equals(study.opt("actualNoCompetingCurrentTargetOrOutcomeDiscarded"))||!Boolean.FALSE.equals(study.opt("actualNewIndependentQualificationEstablished"))||!Boolean.FALSE.equals(study.opt("externalEffectsAuthorized")))return null;
            JSONObject binding=answers.optJSONObject("projectCompetenceBinding");JSONArray selected=b.optJSONArray("actualSelectedOriginalProcessCapabilityPins"),dependencies=b.optJSONArray("actualOriginalSourceDependencies"),operands=meaning.optJSONArray("operandSources"),alternatives=study.optJSONArray("actualCurrentSourceProcessProofAlternatives");
            if(binding==null||selected==null||selected.length()==0||dependencies==null||operands==null||alternatives==null||alternatives.length()==0||!sameNativeValue(selected,binding.opt("selectedProjectCapsulePins"))||!sameNativeValue(dependencies,binding.opt("sourceDependencies"))||!sameNativeValue(dependencies,operands)||!Boolean.FALSE.equals(binding.opt("historicalValuesReused"))||!Boolean.FALSE.equals(binding.opt("externalEffectsAuthorized")))return null;
            java.util.Set<String> sourceRoots=new java.util.HashSet<>();for(int i=0;i<dependencies.length();i++)if(!sourceRoots.add(dependencies.getString(i)))return null;if(!sourceRoots.contains(objective))return null;
            java.util.Map<String,JSONObject> donorPins=new java.util.HashMap<>();for(int i=0;i<selected.length();i++){JSONObject p=selected.getJSONObject(i);String cap=p.optString("artifactDigest");if(!cap.matches("[a-f0-9]{64}")||!p.optString("recordPin").matches("[a-f0-9]{64}")||!p.optString("originResultPin").matches("[a-f0-9]{64}")||donorPins.put(cap,p)!=null)return null;}
            JSONObject reviewed=result.optJSONObject("reviewedEvidence");JSONArray sourceReceipts=reviewed==null?null:reviewed.optJSONArray("sourceReceipts");
            java.util.Map<String,java.util.Set<String>> outcomes=new java.util.HashMap<>();java.util.Set<String> usedDonors=new java.util.HashSet<>();
            for(int i=0;i<alternatives.length();i++){
                JSONObject row=alternatives.getJSONObject(i),p=row.optJSONObject("body");if(p==null||!"asterion.control.ordinary-current-native-process-transfer/1".equals(p.opt("schema"))||!row.optString("digest").equals(ControlCognitiveTasks.requestSha256(p))||!objective.equals(p.opt("actualOriginalObjectiveSource"))||!ownerHash.equals(p.opt("actualOriginalObjectiveSha256")))return null;
                for(String flag:new String[]{"actualCurrentPredictionsUsingEarlierOrCurrentInputOnly","actualCurrentSourceExcludedFromDonorAcquisition","actualCurrentScopeConditionalApplicabilityEstablished"})if(!Boolean.TRUE.equals(p.opt(flag)))return null;
                for(String flag:new String[]{"actualNewIndependentQualificationEstablished","actualWorldCausalEffectEstablished","historicalValuesReused","externalEffectsAuthorized"})if(!Boolean.FALSE.equals(p.opt(flag)))return null;
                String cap=p.optString("actualOriginalDonorCapsuleDigest");JSONObject originalPin=donorPins.get(cap),iface=p.optJSONObject("actualOriginalIndependentlyObservedTransitionInterface"),ib=iface==null?null:iface.optJSONObject("body");
                if(originalPin==null||!sameNativeValue(originalPin,p.opt("actualExactHostRevalidatedOriginalProcessCapabilityPin"))||ib==null||!"asterion.control.original-observed-transition-interface/1".equals(ib.opt("schema"))||!iface.optString("digest").matches("[a-f0-9]{64}")||!ib.optString("stageProgramDigest").matches("[a-f0-9]{64}")||!ib.optString("actualIndependentLocalEvidenceDigest").matches("[a-f0-9]{64}")||!ib.optString("actualIndependentLocalResultDigest").matches("[a-f0-9]{64}")||!Boolean.TRUE.equals(ib.opt("actualIndependentOriginalTransitionsPassed"))||!Boolean.FALSE.equals(ib.opt("freshDestinationSequenceOutcomeEstablished"))||!Boolean.FALSE.equals(ib.opt("externalEffectsAuthorized")))return null;
                usedDonors.add(cap);String source=p.optString("actualCurrentOriginalSourceId"),sourcePin=p.optString("actualCurrentOriginalSourceSha256"),scope=p.optString("actualCurrentOriginalSourceScopeDigest"),collection=p.optString("actualCurrentCollectionPointer");
                if(source.isBlank()||!sourcePin.matches("[a-f0-9]{64}")||!scope.matches("[a-f0-9]{64}")||!sourceRoots.contains(source)||!collection.isEmpty()&&!collection.startsWith("/"))return null;
                boolean sourceMatched=false;for(int j=0;sourceReceipts!=null&&j<sourceReceipts.length();j++){JSONObject sr=sourceReceipts.getJSONObject(j);if(source.equals(sr.opt("sourceRoot"))&&sourcePin.equals(sr.opt("sourceSha256"))&&!"typed-observation".equals(sr.opt("kind")))sourceMatched=true;}if(!sourceMatched)return null;
                JSONArray current=p.optJSONArray("actualCurrentUpstreamOriginalSourcePins"),historical=p.optJSONArray("actualOriginalDonorSourceContentPins"),origins=originalPin.optJSONArray("sourceDependencies"),proofSources=p.optJSONArray("actualOriginalSourceDependencies");
                if(current==null||historical==null||origins==null||proofSources==null||current.length()==0||historical.length()==0||origins.length()==0)return null;
                java.util.Set<String> currentContent=new java.util.HashSet<>();for(int j=0;j<current.length();j++){String x=current.getString(j);if(!x.matches("[a-f0-9]{64}")||!currentContent.add(x))return null;}if(!currentContent.contains(sourcePin))return null;
                for(int j=0;j<historical.length();j++){String x=historical.getString(j);if(!x.matches("[a-f0-9]{64}")||currentContent.contains(x))return null;}
                java.util.Set<String> scoped=new java.util.HashSet<>();for(int j=0;j<proofSources.length();j++){String x=proofSources.getString(j);if(!sourceRoots.contains(x)||!scoped.add(x))return null;}if(!scoped.contains(source))return null;for(int j=0;j<origins.length();j++){String x=origins.getString(j);if(source.equals(x)||!scoped.contains(x))return null;}
                JSONObject map=p.optJSONObject("actualCurrentTransitionRoleMapping"),target=p.optJSONObject("actualCurrentConditionalMissingOutcome");JSONArray adjacency=p.optJSONArray("actualCurrentOriginalOrderedStateContinuityWitnesses"),steps=p.optJSONArray("actualActualNativeProcessSteps"),compared=p.optJSONArray("actualCurrentObservedTransitionComparisons");
                if(map==null||target==null||adjacency==null||steps==null||compared==null||compared.length()<2||!Boolean.FALSE.equals(target.opt("actualDirectRequestedStateObserved")))return null;
                String before=map.optString("before"),event=map.optString("event"),after=map.optString("after");String context=map.isNull("context")?"":map.optString("context");java.util.List<String> paths=new java.util.ArrayList<>(java.util.List.of(before,event,after));if(!context.isEmpty())paths.add(context);
                for(int j=0;j<paths.size();j++){String x=paths.get(j);if(!x.startsWith("/"))return null;for(int k=j+1;k<paths.size();k++){String y=paths.get(k);if(x.equals(y)||x.startsWith(y+"/")||y.startsWith(x+"/"))return null;}}
                boolean chain=Boolean.TRUE.equals(map.opt("chain"));java.util.Set<String> continuityStates=new java.util.HashSet<>();for(int j=0;j<adjacency.length();j++){JSONObject a=adjacency.getJSONObject(j);long earlier=a.optLong("actualOriginalPriorRowOrdinal",-1),later=a.optLong("actualOriginalLaterRowOrdinal",-1);String x=a.optString("actualOriginalSharedStateDigest");if(earlier<0||later!=earlier+1||!x.matches("[a-f0-9]{64}"))return null;continuityStates.add(x);}if(chain&&(adjacency.length()<2||continuityStates.size()<2)||!chain&&adjacency.length()!=0)return null;
                java.util.Map<Long,JSONObject> actualSteps=new java.util.HashMap<>();long prior=-1;
                for(int j=0;j<steps.length();j++){JSONObject st=steps.getJSONObject(j);long n=st.optLong("actualOriginalRowOrdinal",-1);if(n<0||n<=prior||chain&&n!=prior+1||actualSteps.put(n,st)!=null||st.optJSONObject("actualNativePureTransitionExecutionReceipt")==null)return null;prior=n;for(String field:new String[]{"actualCurrentStateInputDigest","actualCurrentOriginalEventDigest","actualCurrentProcessInputDigest","actualNativePredictedStateDigest"})if(!st.optString(field).matches("[a-f0-9]{64}"))return null;if(chain&&n>0&&!st.optString("actualCurrentStateInputDigest").equals(actualSteps.get(n-1).opt("actualNativePredictedStateDigest")))return null;}
                java.util.Set<String> inputs=new java.util.HashSet<>(),values=new java.util.HashSet<>();java.util.Set<Long> observedRows=new java.util.HashSet<>();
                for(int j=0;j<compared.length();j++){JSONObject q=compared.getJSONObject(j);long n=q.optLong("actualOriginalRowOrdinal",-1);JSONObject st=actualSteps.get(n);String input=q.optString("actualOriginalInputDigest"),actual=q.optString("actualOriginalObservedStateDigest");if(st==null||!observedRows.add(n)||!Boolean.TRUE.equals(q.opt("actualOriginalObservedOutputMatched"))||!input.equals(st.opt("actualCurrentProcessInputDigest"))||!actual.equals(st.opt("actualNativePredictedStateDigest"))||!actual.equals(q.opt("actualNativePredictedStateDigest"))||!Boolean.TRUE.equals(st.opt("actualCurrentOutcomeStateObserved")))return null;inputs.add(input);values.add(actual);}
                if(inputs.size()<2||values.size()<2||inputs.size()!=p.optInt("actualDistinctCurrentCalibrationInputCount",-1)||values.size()!=p.optInt("actualDistinctCurrentObservedOutputCount",-1))return null;
                long n=target.optLong("actualTargetOriginalRowOrdinal",-1);JSONObject st=actualSteps.get(n);String absent=target.optString("actualOriginalMissingStateRolePointer");if(st==null||!absent.equals(after)&&!absent.startsWith(after+"/")||!target.optString("actualCurrentTargetComputationInputDigest").equals(st.opt("actualCurrentProcessInputDigest"))||!(collection+"/"+n+event).equals(target.opt("actualCurrentOriginalEventPointer"))||!target.has("conditionalInferredStateValue")||target.isNull("conditionalInferredStateValue"))return null;
                boolean derived=Boolean.TRUE.equals(target.opt("actualCurrentBeforeStateDerivedFromPreviousNativeTransition"));if(derived?(!chain||!target.isNull("actualCurrentBeforeStatePointer")||n==0||!actualSteps.containsKey(n-1)):!(collection+"/"+n+before).equals(target.opt("actualCurrentBeforeStatePointer")))return null;
                String requestedValuePin=ControlCognitiveTasks.requestSha256(new JSONObject().put("value",target.opt("conditionalInferredStateValue")));JSONObject componentPins=st.optJSONObject("actualRequestedStateComponentHashes");
                if(componentPins==null||!requestedValuePin.equals(target.opt("actualConditionalInferredStateValueSha256"))||!requestedValuePin.equals(componentPins.opt(absent.substring(after.length())))||absent.equals(after)&&observedRows.contains(n))return null;
                String targetKey=ControlCognitiveTasks.requestSha256(new JSONObject().put("source",source).put("sourcePin",sourcePin).put("collection",collection).put("row",n).put("role",absent));String value=ControlCognitiveTasks.requestSha256(new JSONObject().put("value",target.opt("conditionalInferredStateValue")));outcomes.computeIfAbsent(targetKey,k->new java.util.HashSet<>()).add(value);
            }
            int distinct=outcomes.values().stream().mapToInt(java.util.Set::size).sum();boolean unique=outcomes.size()==1&&distinct==1;
            if(!usedDonors.equals(donorPins.keySet())||outcomes.size()!=study.optInt("actualCurrentProcessOutcomeTargetCount",-1)||distinct!=study.optInt("actualCurrentProcessDistinctOutcomeCount",-1)||!Boolean.valueOf(unique).equals(b.opt("actualConditionalProcessOutcomeUnique"))||!(unique?"unique-conditional-outcome":"competing-conditional-outcomes").equals(study.opt("state")))return null;
            return result.opt("answer") instanceof String text&&!text.isBlank()?inertAnswer(text):null;
        }catch(Exception invalid){return null;}
    }
    private static boolean sameNativeValue(Object a,Object b)throws Exception{return ControlCognitiveTasks.requestSha256(new JSONObject().put("value",a==null?JSONObject.NULL:a)).equals(ControlCognitiveTasks.requestSha256(new JSONObject().put("value",b==null?JSONObject.NULL:b)));}
    private static Reply interactionCore(JSONObject envelope){
        JSONObject nested=envelope.optJSONObject("result");
        JSONObject result=!INTERACTION.equals(envelope.opt("schema"))&&nested!=null&&
            INTERACTION.equals(nested.opt("schema"))?nested:envelope;
        JSONObject answers=result.optJSONObject("answers"),blocker=result.optJSONObject("blocker");
        String status=answers==null?"":answers.optString("status","");
        String kind=blocker==null?"":blocker.optString("kind","");
        String block=result.optString("blockKind","");
        boolean historyOff="volatile-history-disabled".equals(result.opt("retention"))||
            "volatile-history-disabled".equals(envelope.opt("retention"));
        JSONArray conflicts=answers==null?null:answers.optJSONArray("conflicts");
        boolean conflict="inconsistent".equals(status)||conflicts!=null&&conflicts.length()>0;
        JSONObject currentLearning=currentExplicitLearning(result,historyOff);
        boolean profile="native-profile".equals(block)||fixedProfile(result)||fixedProfile(blocker);
        boolean paused=taskState(result,"paused")||taskState(envelope,"paused");
        boolean waiting=taskState(result,"suspended")||taskState(envelope,"suspended")||
            "resource-admission".equals(block)||"resource-admission".equals(kind);
        String state="unresolved",message;
        if(taskState(envelope,"cancelled")||taskState(result,"cancelled")){
            state="cancelled";message="Work was cancelled.";
        }else if("native-objective-proposal".equals(status)&&answers!=null&&Boolean.FALSE.equals(answers.opt("externalEffectsAuthorized"))&&answers.optJSONArray("options")!=null){
            StringBuilder proposed=new StringBuilder("I can formulate this as a reviewed work objective. Which approach should I take?");JSONArray options=answers.optJSONArray("options");
            for(int i=0;i<options.length();i++){JSONObject item=options.optJSONObject(i);if(item!=null&&item.optInt("option")==i+1&&!item.optString("label").isBlank())proposed.append("\n").append(i+1).append(". ").append(item.optString("label"));}
            proposed.append("\nReply with the option number. Your entire original objective, including its constraints, is retained. Nothing has been changed or published.");message=inertAnswer(proposed.toString());
        }else if("paraphrase-goal-confirmation".equals(status)&&answers!=null&&Boolean.FALSE.equals(answers.opt("externalEffectsAuthorized"))&&answers.opt("proposedGoal") instanceof String goal&&!goal.isBlank()){
            message=inertAnswer("I may have understood the objective: "+goal+(historyOff||!saveAllowed(result)||!saveAllowed(envelope)||result.optString("contextRecordId").isBlank()?". Please restate the intended objective.":". Reply ‘confirm learned meaning’ if that is what you intended.")+" No action has been taken.");
        }else if(result.optJSONObject("paraphraseFeedback")!=null){
            JSONObject feedback=result.optJSONObject("paraphraseFeedback"),grounding=result.optJSONObject("grounding");
            boolean valid=grounding!=null&&"asterion.control.paraphrase-feedback/1".equals(feedback.opt("schema"))&&grounding.optString("utteranceSource").equals(feedback.opt("feedbackSource"))&&Boolean.FALSE.equals(feedback.opt("candidateActivationAuthorized"));
            if(!valid||historyOff)message="I couldn’t retain the wording feedback in this conversation.";
            else if("training".equals(feedback.opt("state"))){message="I’m assessing the retained wording. No model has been activated.";state="suspended";}
            else if(!saveAllowed(result)||!saveAllowed(envelope)||result.optString("contextRecordId").isBlank())message="I couldn’t verify that the wording feedback was saved.";
            else message=switch(feedback.optString("state")){
                case "candidate-assessed" -> "The new wording passed a separate assessment. The candidate is retained, not activated.";
                case "candidate-rejected" -> "The possible update didn’t pass its independent assessment. What I already use hasn’t changed.";
                case "awaiting-independent-evidence" -> "I retained the wording. Separate learning, selection and retention evidence is still needed.";
                default -> "There is no current wording comparison to confirm.";
            };
        }else if(result.optJSONObject("contextLearning")!=null){
            Reply feedback=contextualLearning(envelope,result,historyOff);
            state=feedback.state();message=feedback.text();
        }else if(result.optJSONObject("contextInterpretation")!=null){
            // The learner proposed a meaning, not a confirmed reading. Do not
            // pass it into completed-turn actions or quote unaudited prose.
            boolean continuing=paused||waiting;
            state=continuing?"suspended":"unresolved";
            message=contextualQuery(envelope,result,answers,continuing,historyOff);
        }else if(paused||waiting||profile){
            state="suspended";
            String established=groundedPreview(envelope,result,answers,true);
            if(paused)message="Work is paused.";
            else if(profile)message=established==null?"The acquired language structures do not cover this request yet.":
                "The available language can’t yet express the full reply.";
            else if("resource-admission".equals(block)||"resource-admission".equals(kind))
                message="Work is waiting for resources.";
            else message="The answer is not complete yet.";
            if(!historyOff&&saveAllowed(result)&&saveAllowed(envelope)&&Boolean.TRUE.equals(result.opt("continuationInTaskCheckpoint")))
                message+=" Progress is saved in Native work.";
            if(established!=null)message+="\n"+established;
        }else if(INTERACTION.equals(result.opt("schema"))&&"answered".equals(result.opt("state"))&&"done".equals(result.opt("phase"))&&
                answers!=null&&java.util.Set.of("source-social-act-answered","visual-topology-hypothesis","source-chart-estimate","attributed-event-comparison","visual-trajectory-comparison","visual-scene-hypotheses-presented","visual-interface-feedback","visual-table-structure-answered","visual-context-evidence-answered","visual-page-translation-completed-pass","screen-layout-reading").contains(status)){
            JSONObject meaning=result.optJSONObject("meaning"),grounding=result.optJSONObject("grounding");
            boolean noEffects=meaning!=null&&grounding!=null&&Boolean.FALSE.equals(grounding.opt("worldEffectsExecuted"))&&Boolean.FALSE.equals(answers.opt("externalEffectsAuthorized"));
            boolean verified=false;
            if(noEffects&&"source-social-act-answered".equals(status)){
                JSONObject speech=answers.optJSONObject("socialAct");
                verified=speech!=null&&"source-social-act".equals(meaning.opt("act"))&&
                    "asterion.control.source-backed-social-act/1".equals(speech.opt("schema"))&&
                    meaning.optString("speechAct").equals(speech.optString("speechAct"))&&speech.optJSONObject("sourceEvidence")!=null&&
                    Boolean.FALSE.equals(speech.opt("worldFactsAsserted"))&&Boolean.FALSE.equals(speech.opt("externalEffectsAuthorized"));
            }else if(noEffects&&"visual-page-translation-completed-pass".equals(status)){
                JSONArray operands=meaning.optJSONArray("operandSources"),rows=answers.optJSONArray("lineResults");String source=answers.optString("sourceRoot");boolean matched=false,all=true;
                if(operands!=null)for(int i=0;i<operands.length();i++)matched|=source.equals(operands.optString(i));
                verified=matched&&source.startsWith("reviewed-image:")&&"translate-visible-page".equals(meaning.opt("act"))&&
                    "asterion.control.visual-page-translation/1".equals(answers.opt("schema"))&&rows!=null&&rows.length()>0&&Boolean.FALSE.equals(answers.opt("sourceAssertionsEstablished"));
                if(verified)for(int i=0;i<rows.length();i++){JSONObject row=rows.optJSONObject(i),line=row==null?null:row.optJSONObject("source");JSONArray ids=line==null?null:line.optJSONArray("sourceFactIds");
                    verified&=line!=null&&source.equals(line.optString("sourceRoot"))&&ids!=null&&ids.length()==3&&line.optJSONArray("bounds")!=null&&!line.optString("originalText").isBlank();
                    if(row==null||!Boolean.TRUE.equals(row.opt("semanticTransfer")))all=false;else verified&="translated".equals(row.opt("status"))&&!row.optString("translation").isBlank()&&Boolean.TRUE.equals(line.opt("fullyAdmitted"));
                }
                verified&=Boolean.valueOf(all).equals(answers.opt("fullPageTranslationEstablished"));
            }else if(noEffects&&historyOff&&"screen-layout-reading".equals(status)){
                JSONObject layout=answers.optJSONObject("layout"),evidence=result.optJSONObject("reviewedEvidence");
                JSONArray receipts=evidence==null?null:evidence.optJSONArray("sourceReceipts");
                JSONObject sample=receipts==null||receipts.length()!=1?null:receipts.optJSONObject(0);
                verified=layout!=null&&sample!=null&&"screen-layout-query".equals(meaning.opt("act"))&&
                    "transient-screen-layout".equals(sample.opt("kind"))&&
                    ("reviewed-screen:"+sample.optString("sourceSha256")).equals(layout.opt("sourceRoot"))&&
                    layout.optString("sourceRoot").equals(sample.opt("sourceRoot"))&&
                    layout.optString("sourceRoot").equals(meaning.opt("sourceRoot"))&&
                    layout.optString("operation").equals(meaning.opt("operation"))&&
                    layout.optJSONArray("matches")!=null&&Boolean.FALSE.equals(layout.opt("pixelAlignmentVerified"));
            }else if(noEffects&&"visual-topology-hypothesis".equals(status)){
                JSONObject graph=answers.optJSONObject("visualTopology");
                verified=graph!=null&&"source-visual-topology-query".equals(meaning.opt("act"))&&
                    "asterion.control.visual-topology-question/1".equals(graph.opt("schema"))&&
                    meaning.optString("imageSource").equals(graph.optString("sourceRoot"))&&meaning.optString("operation").equals(graph.optString("operation"))&&
                    graph.optJSONArray("witnesses")!=null&&Boolean.TRUE.equals(graph.opt("hypothetical"))&&
                    Boolean.FALSE.equals(graph.opt("visualSceneTruthEstablished"))&&Boolean.FALSE.equals(graph.opt("externalEffectsAuthorized"));
            }else if(noEffects&&"attributed-event-comparison".equals(status)){
                JSONArray events=answers.optJSONArray("events"),operands=meaning.optJSONArray("operandSources");
                verified="attributed-event-comparison".equals(meaning.opt("act"))&&"shared-event-role-comparison/1".equals(meaning.opt("composition"))&&
                    "asterion.control.attributed-event-comparison/1".equals(answers.opt("schema"))&&meaning.optString("operation").equals(answers.optString("operation"))&&events!=null&&events.length()>=2&&operands!=null&&Boolean.FALSE.equals(answers.opt("sourceTruthIndependentlyEstablished"));
                if(events!=null&&operands!=null)for(int i=0;i<events.length();i++){JSONObject event=events.optJSONObject(i);boolean matched=false;
                    if(event!=null)for(int j=0;j<operands.length();j++)matched|=event.optString("source").equals(operands.optString(j));
                    verified&=event!=null&&matched&&!event.optString("statement").isBlank()&&event.optJSONArray("factIds")!=null;}
            }else if(noEffects&&"visual-scene-hypotheses-presented".equals(status)){
                JSONArray operands=meaning.optJSONArray("operandSources");String source=answers.optString("sourceRoot");boolean matched=false;
                if(operands!=null)for(int i=0;i<operands.length();i++)matched|=source.equals(operands.optString(i));
                verified="visual-scene-hypothesis-query".equals(meaning.opt("act"))&&"automatic-consistent-source-scene/1".equals(meaning.opt("composition"))&&"asterion.control.visual-scene-hypothesis-query/1".equals(answers.opt("schema"))&&matched&&source.startsWith("reviewed-image:")&&answers.optString("sourceGraphWitness").startsWith(source+":")&&answers.optJSONArray("relationHypotheses")!=null&&Boolean.FALSE.equals(answers.opt("verifiedSceneTruthEstablished"));
            }else if(noEffects&&"visual-context-evidence-answered".equals(status)){
                JSONArray operands=meaning.optJSONArray("operandSources"),roots=answers.optJSONArray("sourceRoots"),regions=answers.optJSONArray("matchedRegions");
                verified="visual-context-evidence-query".equals(meaning.opt("act"))&&"unified-source-visual-evidence-graph/1".equals(meaning.opt("composition"))&&"asterion.control.visual-context-evidence-query/1".equals(answers.opt("schema"))&&operands!=null&&roots!=null&&roots.length()>0&&regions!=null&&regions.length()>0&&operands.toString().equals(roots.toString())&&Boolean.FALSE.equals(answers.opt("worldTruthEstablished"));
                if(verified)for(int i=0;i<regions.length();i++){JSONObject row=regions.optJSONObject(i),node=row==null?null:row.optJSONObject("node");boolean matching=false;if(node!=null)for(int j=0;j<roots.length();j++)matching|=roots.optString(j).equals(node.optString("source"));verified&=matching&&(node.optString("source").startsWith("reviewed-image:")||node.optString("source").startsWith("reviewed-recording:"))&&row.optJSONArray("evidencePath")!=null&&Boolean.TRUE.equals(row.opt("candidateMeaningNotWorldTruth"));}
            }else if(noEffects&&"visual-table-structure-answered".equals(status)){
                JSONArray operands=meaning.optJSONArray("operandSources");String source=answers.optString("sourceRoot");boolean matched=false;
                if(operands!=null)for(int i=0;i<operands.length();i++)matched|=source.equals(operands.optString(i));
                JSONObject grid=answers.optJSONObject("grid"),interpretation=answers.optJSONObject("interpretation");
                verified="visual-table-query".equals(meaning.opt("act"))&&"original-image-ocr-document-grid/1".equals(meaning.opt("composition"))&&"asterion.control.visual-table-dialogue/1".equals(answers.opt("schema"))&&matched&&source.startsWith("reviewed-image:")&&grid!=null&&interpretation!=null&&"reconstructed".equals(grid.opt("state"))&&Boolean.TRUE.equals(grid.opt("cellValuesAreConditionalOcrCandidates"))&&Boolean.FALSE.equals(grid.opt("documentTruthEstablished"))&&Boolean.FALSE.equals(answers.opt("sourceAssertionsEstablished"));
                if(verified){JSONArray rows=grid.optJSONArray("rows");verified=rows!=null;for(int i=0;verified&&i<rows.length();i++){JSONObject sourceRow=rows.optJSONObject(i);JSONArray cells=sourceRow==null?null:sourceRow.optJSONArray("cells");verified=cells!=null;for(int j=0;verified&&j<cells.length();j++){JSONObject cell=cells.optJSONObject(j);if(cell!=null)verified=cell.optString("witness").startsWith(source+":ocr-line:");}}}
            }else if(noEffects&&"visual-interface-feedback".equals(status)){
                JSONArray operands=meaning.optJSONArray("operandSources"),roots=answers.optJSONArray("sourceRoots"),audits=answers.optJSONArray("sourceAudits");
                verified="visual-interface-feedback".equals(meaning.opt("act"))&&"exact-raster-interface-review/1".equals(meaning.opt("composition"))&&"asterion.control.visual-interface-feedback/1".equals(answers.opt("schema"))&&
                    operands!=null&&roots!=null&&audits!=null&&roots.length()==audits.length()&&roots.length()==operands.length()&&Boolean.TRUE.equals(answers.opt("actualRasterEvidenceObserved"))&&Boolean.FALSE.equals(answers.opt("verifiedDomLayout"))&&Boolean.FALSE.equals(answers.opt("touchTargetEstablished"))&&Boolean.FALSE.equals(answers.opt("userFacingQualityEstablished"))&&Boolean.FALSE.equals(answers.opt("actualRevisedRenderObserved"))&&answers.optJSONArray("comparisonCandidates")!=null;
                if(roots!=null&&audits!=null&&operands!=null)for(int i=0;i<roots.length();i++){String root=roots.optString(i);JSONObject audit=audits.optJSONObject(i);boolean matched=false;for(int j=0;j<operands.length();j++)matched|=root.equals(operands.optString(j));
                    verified&=root.startsWith("reviewed-image:")&&matched&&audit!=null&&root.equals(audit.optString("sourceRoot"))&&audit.optJSONArray("candidates")!=null;
                }
            }else if(noEffects&&"visual-trajectory-comparison".equals(status)){
                JSONArray operands=meaning.optJSONArray("operandSources"),series=answers.optJSONArray("series");String source=answers.optString("sourceRoot");boolean matched=false;
                if(operands!=null)for(int i=0;i<operands.length();i++)matched|=source.equals(operands.optString(i));
                verified="visual-trajectory-comparison".equals(meaning.opt("act"))&&"original-image-multiseries-traces/1".equals(meaning.opt("composition"))&&"asterion.control.visual-trajectory-comparison/1".equals(answers.opt("schema"))&&
                    matched&&source.startsWith("reviewed-image:")&&series!=null&&series.length()>=1&&answers.optJSONArray("orderReversals")!=null&&Boolean.FALSE.equals(answers.opt("worldTruthEstablished"))&&Boolean.FALSE.equals(answers.opt("exactIntersectionsEstablished"));
                if(series!=null)for(int i=0;i<series.length();i++){JSONObject row=series.optJSONObject(i);verified&=row!=null&&row.optString("observedSeries").startsWith(source+":")&&row.optJSONArray("samples")!=null;}
            }else if(noEffects&&"source-chart-estimate".equals(status)){
                JSONArray operands=meaning.optJSONArray("operandSources"),marks=answers.optJSONArray("marks");JSONObject axis=answers.optJSONObject("axisCalibration");
                String source=answers.optString("sourceRoot");boolean sourceMatched=false;
                if(operands!=null)for(int i=0;i<operands.length();i++)sourceMatched|=source.equals(operands.optString(i));
                verified="visual-chart-query".equals(meaning.opt("act"))&&"original-image-chart-interpretation/1".equals(meaning.opt("composition"))&&
                    source.startsWith("reviewed-image:")&&sourceMatched&&answers.optString("panel").startsWith(source+":")&&answers.optString("series").startsWith(source+":")&&
                    marks!=null&&marks.length()>=3&&Boolean.FALSE.equals(answers.opt("worldTruthEstablished"));
                if(axis!=null){JSONArray ticks=axis.optJSONArray("sourceTickWitnesses");verified&=ticks!=null&&ticks.length()>=3&&axis.optDouble("estimatedValueUncertainty",-1)>=0;
                    if(ticks!=null)for(int i=0;i<ticks.length();i++){JSONObject tick=ticks.optJSONObject(i);verified&=tick!=null&&tick.optString("sourceOcrLine").startsWith(source+":");}}
            }
            if(verified&&result.opt("answer") instanceof String reply&&!reply.isBlank())return new Reply(inertAnswer(reply),"completed");
            message="I couldn't match the source evidence for this response.";
        }else if("open-dialogue-clarification".equals(status)&&"open-dialogue-clarification".equals(kind)&&
                INTERACTION.equals(result.opt("schema"))&&"unresolved".equals(result.opt("state"))&&answers!=null&&
                Boolean.FALSE.equals(answers.opt("meaningEstablished"))&&Boolean.FALSE.equals(answers.opt("externalEffectsAuthorized"))){
            JSONObject context=result.optJSONObject("context"),discourse=context==null?null:context.optJSONObject("discourse"),
                record=discourse==null?null:discourse.optJSONObject("pendingOpenDialogueFrame"),body=record==null?null:record.optJSONObject("body"),grounding=result.optJSONObject("grounding");
            JSONArray options=answers.optJSONArray("options"),choices=body==null?null:body.optJSONArray("choices");
            boolean matched=!historyOff&&body!=null&&"asterion.control.open-dialogue-frame/1".equals(body.opt("schema"))&&
                options!=null&&choices!=null&&options.length()>0&&options.length()==choices.length()&&grounding!=null&&Boolean.FALSE.equals(grounding.opt("worldEffectsExecuted"));
            for(int i=0;matched&&i<options.length();i++){JSONObject choice=choices.optJSONObject(i);matched=choice!=null&&options.optString(i).equals(choice.optString("label"));}
            if(matched&&result.opt("answer") instanceof String reply&&!reply.isBlank())return new Reply(inertAnswer(reply),"unresolved");
            message="I found a possible interpretation. Please rephrase the relationship you mean.";
        }else if(INTERACTION.equals(result.opt("schema"))&&"answered".equals(result.opt("state"))&&"done".equals(result.opt("phase"))&&
                answers!=null&&java.util.Set.of("compound-answered","compound-comprehension-partial","compound-interpretation-ready").contains(status)&&
                (!result.has("ok")||Boolean.TRUE.equals(result.opt("ok")))&&(!envelope.has("ok")||Boolean.TRUE.equals(envelope.opt("ok")))&&
                (!result.has("blocked")||Boolean.FALSE.equals(result.opt("blocked")))){
            JSONObject meaning=result.optJSONObject("meaning"),grounding=result.optJSONObject("grounding");
            JSONObject receipt=meaning==null?null:meaning.optJSONObject("receipt");JSONArray clauses=receipt==null?null:receipt.optJSONArray("clauses");
            boolean verified=meaning!=null&&"compound-comprehension".equals(meaning.opt("act"))&&receipt!=null&&
                "asterion.control.compound-language/1".equals(receipt.opt("schema"))&&clauses!=null&&clauses.length()>1&&
                Boolean.TRUE.equals(receipt.opt("complete"))&&Boolean.FALSE.equals(receipt.opt("externalEffectsAuthorized"))&&
                Boolean.FALSE.equals(answers.opt("externalEffectsAuthorized"))&&grounding!=null&&Boolean.FALSE.equals(grounding.opt("worldEffectsExecuted"));
            boolean complete="compound-answered".equals(status)&&Boolean.TRUE.equals(answers.opt("allAnswered"));
            if("compound-answered".equals(status)){
                JSONArray returned=answers.optJSONArray("clauses");verified&=returned!=null&&returned.length()==(clauses==null?0:clauses.length());
                for(int i=0;verified&&returned!=null&&i<returned.length();i++){
                    JSONObject clause=returned.optJSONObject(i),proof=clause==null?null:clause.optJSONObject("clause");
                    verified=proof!=null&&Boolean.TRUE.equals(proof.opt("verifiedSingleMeaning"))&&Boolean.FALSE.equals(clause.opt("externalEffectsAuthorized"));
                    if(complete)verified&=Boolean.TRUE.equals(clause.opt("answered"));
                }
            }else verified&=Boolean.FALSE.equals(result.opt("objectiveComplete"));
            if(verified&&complete==Boolean.TRUE.equals(result.opt("objectiveComplete"))&&result.opt("answer") instanceof String reply&&!reply.isBlank())
                return new Reply(inertAnswer(reply).replaceAll("(?im)(^|\\R)(\\h*)```(?:asterion_action|asterion_research|asterion_schedule)(?=\\s|$)","$1$2```text"),complete?"completed":"unresolved");
            message="I couldn't match the complete independent clause evidence. No action was performed.";
        }else if("provider-observation-unconfirmed".equals(status)&&"invocation".equals(kind)
                &&INTERACTION.equals(result.opt("schema"))&&"unresolved".equals(result.opt("state"))
                &&Boolean.FALSE.equals(result.opt("objectiveComplete"))
                &&Boolean.FALSE.equals(result.opt("providerObservationRefreshed"))
                &&Boolean.FALSE.equals(result.opt("worldEffectsExecuted"))
                &&Boolean.FALSE.equals(result.opt("outputVerified"))
                &&result.opt("providerRequestId") instanceof String requestId&&!requestId.isBlank()
                &&result.opt("answer") instanceof String lastObservation&&!lastObservation.isBlank()){
            // A failed refresh still has the last matched receipt and the safe next
            // action. Show it as last known, without completing the refresh.
            message=lastObservation;
        }else if("needs-source-selection".equals(status)){
            message=unboundSourceEdit(result,kind)?
                "No file was changed. Tap +, choose Manage imported project sources, then select the revision and tap Use for next answer. "+
                "If the file isn’t listed, import it first. Then send your edit request again with the revision attached.":
                "I couldn’t confirm which source you wanted to edit.";
        }else if("invocation".equals(kind)&&blocker.opt("detail") instanceof String detail){
            String next="needs-input".equals(status)?pendingSkillPrompt(result,historyOff):null;
            message=next!=null?next:detail;
        }else if(taskState(result,"awaiting-action")&&"provider-observation".equals(status)
                &&result.opt("answer") instanceof String observation&&!observation.isBlank()){
            message=observation;
        }else if(taskState(result,"awaiting-action")&&"reviewable-proposal".equals(status)){
            String proposal=reviewableProposal(result,answers);
            if(proposal!=null)return new Reply(proposal,"completed");
            message="I couldn’t match the proposed details to the signed action. Nothing was submitted. Ask for the action again.";
        }else if("observed-relational-query-result".equals(status)){
            JSONObject meaning=result.optJSONObject("meaning"),grounding=result.optJSONObject("grounding");JSONArray operands=meaning==null?null:meaning.optJSONArray("operandSources"),witnesses=answers==null?null:answers.optJSONArray("observationWitnesses");
            String source=answers==null?"":answers.optString("sourceRoot");boolean matched=false;if(operands!=null)for(int i=0;i<operands.length();i++)matched|=source.equals(operands.optString(i));
            boolean verified=meaning!=null&&grounding!=null&&answers!=null&&matched&&!source.isBlank()&&"observed-relational-query".equals(meaning.opt("act"))&&"actual-tool-observation-relational-reasoning/1".equals(meaning.opt("composition"))&&"asterion.control.observed-relational-query/1".equals(answers.opt("schema"))&&
                answers.optString("originalReceiptSha256").matches("[0-9a-f]{64}")&&!answers.optString("requestId").isBlank()&&answers.optJSONObject("derivedQuery")!=null&&witnesses!=null&&witnesses.length()>0&&Boolean.FALSE.equals(answers.opt("sourceTruthIndependentlyEstablished"))&&Boolean.FALSE.equals(answers.opt("additionalToolInvocation"))&&Boolean.FALSE.equals(answers.opt("externalEffectsAuthorized"))&&Boolean.FALSE.equals(grounding.opt("worldEffectsExecuted"));
            if(verified)for(int i=0;i<witnesses.length();i++){JSONObject witness=witnesses.optJSONObject(i);JSONArray roots=witness==null?null:witness.optJSONArray("sourceRoots");boolean rootMatched=false;if(roots!=null)for(int j=0;j<roots.length();j++)rootMatched|=source.equals(roots.optString(j));verified&=witness!=null&&rootMatched&&!witness.optString("factId").isBlank()&&witness.has("observedValue")&&witness.has("path");}
            if(verified&&"answered".equals(result.opt("state"))&&result.opt("answer") instanceof String text&&!text.isBlank())return new Reply(inertAnswer(text),"completed");
            message="The exact observed tool facts supporting that calculation could not be verified.";
        }else if("research-claim-comparison-completed".equals(status)){
            JSONObject meaning=result.optJSONObject("meaning"),grounding=result.optJSONObject("grounding");JSONArray rows=answers==null?null:answers.optJSONArray("sourceRows"),coverage=answers==null?null:answers.optJSONArray("coverage"),operands=meaning==null?null:meaning.optJSONArray("operandSources");
            boolean verified=meaning!=null&&grounding!=null&&"native-research-claim-comparison".equals(meaning.opt("act"))&&"original-crawler-document-comparison/1".equals(meaning.opt("composition"))&&
                "asterion.control.research-claim-comparison/1".equals(answers.opt("schema"))&&rows!=null&&rows.length()>=2&&coverage!=null&&coverage.length()==rows.length()&&operands!=null&&operands.length()==rows.length()&&
                answers.optJSONArray("claims")!=null&&answers.optJSONArray("agreements")!=null&&answers.optJSONArray("oppositions")!=null&&Boolean.FALSE.equals(answers.opt("externalEffectsAuthorized"))&&Boolean.FALSE.equals(answers.opt("sourceTruthIndependentlyEstablished"))&&Boolean.FALSE.equals(grounding.opt("worldEffectsExecuted"));
            if(verified)for(int i=0;i<rows.length();i++){JSONObject row=rows.optJSONObject(i),c=coverage.optJSONObject(i);verified&=row!=null&&c!=null&&operands.optString(i).equals(row.optString("sourceRoot"))&&c.optString("sourceRoot").equals(row.optString("sourceRoot"));}
            if(verified&&"answered".equals(result.opt("state"))&&result.opt("answer") instanceof String text&&!text.isBlank())return new Reply(inertAnswer(text),"completed");
            message="The exact research source comparison could not be verified.";
        }else if("hybrid-workflow-work-queued".equals(status)){
            JSONObject meaning=result.optJSONObject("meaning"),plan=result.optJSONObject("plan");
            if(meaning!=null&&plan!=null&&answers!=null&&"invoke".equals(meaning.opt("act"))&&"owner-source-hybrid-workflow/1".equals(meaning.opt("composition"))&&"hybrid-workflow-background".equals(plan.opt("kind"))&&
                answers.optString("queuedTaskId").equals(result.optString("workTaskId"))&&!result.optString("workTaskId").isBlank()&&Boolean.FALSE.equals(answers.opt("externalEffectsAuthorized"))&&!result.optBoolean("objectiveComplete")&&result.opt("answer") instanceof String text&&!text.isBlank())return new Reply(inertAnswer(text),"unresolved");
            message="The exact owner-admitted Work submission could not be verified.";
        }else if(java.util.Set.of("hybrid-workflow-constructed","hybrid-workflow-unresolved","hybrid-workflow-executed","hybrid-workflow-suspended","hybrid-workflow-blocked").contains(status)){
            JSONObject meaning=result.optJSONObject("meaning"),grounding=result.optJSONObject("grounding"),plan=result.optJSONObject("plan");
            boolean verified=meaning!=null&&grounding!=null&&answers!=null&&"owner-source-hybrid-workflow/1".equals(meaning.opt("composition"))&&Boolean.FALSE.equals(grounding.opt("worldEffectsExecuted"))&&Boolean.FALSE.equals(answers.opt("externalEffectsAuthorized"));
            if(verified&&java.util.Set.of("hybrid-workflow-constructed","hybrid-workflow-unresolved").contains(status)){
                JSONObject candidate=answers.optJSONObject("candidate");boolean completed="hybrid-workflow-constructed".equals(status);
                verified="construct-hybrid-native-workflow".equals(meaning.opt("act"))&&candidate!=null&&Boolean.FALSE.equals(candidate.opt("externalEffectsAuthorized"));
                if(verified&&completed){JSONObject definition=candidate.optJSONObject("definition"),body=definition==null?null:definition.optJSONObject("body");verified=definition!=null&&body!=null&&"hybrid-workflow-constructed".equals(candidate.opt("state"))&&Boolean.TRUE.equals(candidate.opt("noConnectorExecuted"))&&"asterion.control.hybrid-native-workflow/1".equals(body.opt("schema"))&&body.optJSONArray("nodes")!=null&&definition.optString("digest").matches("[0-9a-f]{64}");}
                if(verified&&result.opt("answer") instanceof String text&&!text.isBlank())return new Reply(inertAnswer(text),completed?"completed":"unresolved");
            }else if(verified){
                JSONObject args=meaning.optJSONObject("arguments"),definition=plan==null?null:plan.optJSONObject("definition"),execution=answers.optJSONObject("execution");
                String digest=definition==null?"":definition.optString("digest"),request=plan==null?"":plan.optString("request_id");
                verified="invoke".equals(meaning.opt("act"))&&plan!=null&&args!=null&&definition!=null&&execution!=null&&"hybrid-workflow-run".equals(plan.opt("kind"))&&plan.optString("name").equals(args.optString("name"))&&digest.matches("[0-9a-f]{64}")&&digest.equals(answers.optString("workflowDigest"))&&request.equals(args.optString("request_id"))&&Boolean.FALSE.equals(execution.opt("externalEffectsAuthorized"));
                if(verified&&"hybrid-workflow-executed".equals(status)){
                    JSONObject definitionBody=definition.optJSONObject("body");JSONArray nodes=definitionBody==null?null:definitionBody.optJSONArray("nodes"),receipts=execution.optJSONArray("receipts");JSONObject outputs=execution.optJSONObject("outputs");
                    verified="completed".equals(execution.opt("state"))&&digest.equals(execution.optString("workflowDigest"))&&request.equals(execution.optString("requestId"))&&nodes!=null&&receipts!=null&&outputs!=null&&receipts.length()==nodes.length()&&outputs.length()==nodes.length()&&result.optBoolean("objectiveComplete");
                    if(verified)for(int i=0;i<nodes.length();i++){
                        JSONObject node=nodes.optJSONObject(i),row=receipts.optJSONObject(i),receipt=row==null?null:row.optJSONObject("receipt");String id=node==null?"":node.optString("id"),nodeKind=node==null?"":node.optString("kind");
                        verified&=node!=null&&row!=null&&receipt!=null&&id.equals(row.optString("node"))&&nodeKind.equals(row.optString("kind"))&&outputs.has(id);
                        if(verified&&"read".equals(nodeKind)){JSONObject actual=receipt.optJSONObject("observation"),descriptor=node.optJSONObject("descriptor");verified&=actual!=null&&descriptor!=null&&descriptor.optString("id").equals(actual.optString("capability"))&&descriptor.optString("revision").equals(actual.optString("revision"))&&Boolean.TRUE.equals(actual.opt("observedOnly"))&&Boolean.FALSE.equals(actual.opt("externalEffectsAuthorized"));}
                        else if(verified&&"native".equals(nodeKind)){JSONObject capsule=node.optJSONObject("capsule");verified&=capsule!=null&&capsule.optString("digest").equals(receipt.optString("skillDigest"))&&"completed".equals(receipt.opt("state"))&&Boolean.TRUE.equals(receipt.opt("executionEstablished"))&&Boolean.FALSE.equals(receipt.opt("externalEffectsAuthorized"));}
                        else if(verified&&"conditional-read".equals(nodeKind)){JSONObject condition=receipt.optJSONObject("decisionEvidence"),actual=receipt.optJSONObject("observation"),branches=node.optJSONObject("branches");String selected=condition==null?"":condition.optString("selectedBranch");JSONObject branch=branches==null?null:branches.optJSONObject(selected),descriptor=branch==null?null:branch.optJSONObject("descriptor");verified&=condition!=null&&actual!=null&&descriptor!=null&&java.util.Set.of("then","otherwise").contains(selected)&&Boolean.TRUE.equals(condition.opt("conditionEstablishedFromObservedOutputs"))&&descriptor.optString("id").equals(condition.optString("selectedCapability"))&&descriptor.optString("id").equals(actual.optString("capability"))&&descriptor.optString("revision").equals(actual.optString("revision"))&&Boolean.TRUE.equals(actual.opt("observedOnly"))&&Boolean.FALSE.equals(actual.opt("externalEffectsAuthorized"));}
                        else if(verified&&"report".equals(nodeKind)){JSONObject document=outputs.optJSONObject(id);JSONArray sourceNodes=node.optJSONArray("sourceNodes"),pins=receipt.optJSONArray("actualArtifactPins");verified&=document!=null&&sourceNodes!=null&&pins!=null&&pins.length()>0&&"asterion.control.source-evidence-document/1".equals(document.opt("schema"))&&"native-document-created".equals(receipt.opt("state"))&&Boolean.TRUE.equals(receipt.opt("actualConventionalDocumentEncoded"))&&Boolean.FALSE.equals(receipt.opt("publicationAuthorized"))&&Boolean.FALSE.equals(receipt.opt("externalEffectsAuthorized"))&&document.optJSONArray("sourceReceiptDigests")!=null&&sourceNodes.toString().equals(receipt.optJSONArray("sourceNodes")==null?"":receipt.optJSONArray("sourceNodes").toString());}
                        else if(verified&&java.util.Set.of("research-analysis","foreach").contains(nodeKind)){try{verified=ControlHybridFindings.verifyNode(node,receipt,outputs,receipts);}catch(Exception invalid){verified=false;}}
                        else if(verified&&"reviewed-proposal".equals(nodeKind)){try{JSONObject draft=ControlHybridDrafts.extracted(execution),advertised=node.getJSONObject("descriptor"),body=draft==null?null:draft.optJSONObject("body"),action=body==null?null:body.optJSONObject("signedAction");verified=draft!=null&&action!=null&&draft.getString("digest").equals(receipt.optString("draftDigest"))&&advertised.optString("revision").equals(body.optString("sourceCapabilityRevision"))&&advertised.optString("authorityRevision").equals(action.optString("expected_authority_revision"))&&advertised.optString("partner").equals(action.optString("partner"))&&advertised.optString("action").equals(action.optString("action"))&&answers.optJSONObject("reviewDraft")!=null&&ControlCognitiveTasks.requestSha256(draft).equals(ControlCognitiveTasks.requestSha256(answers.getJSONObject("reviewDraft")));}catch(Exception invalid){verified=false;}}
                        else verified=false;
                    }
                    if(verified&&result.opt("answer") instanceof String text&&!text.isBlank())return new Reply(inertAnswer(text),"completed");
                }else if(verified&&"hybrid-workflow-suspended".equals(status)){
                    JSONObject checkpoint=execution.optJSONObject("checkpoint"),body=checkpoint==null?null:checkpoint.optJSONObject("body"),saved=body==null?null:body.optJSONObject("definition");
                    verified=java.util.Set.of("suspended","awaiting-read","awaiting-reads").contains(execution.optString("state"))&&saved!=null&&digest.equals(saved.optString("digest"))&&request.equals(body.optString("run"))&&!result.optBoolean("objectiveComplete");
                    if(verified&&result.opt("answer") instanceof String text&&!text.isBlank())return new Reply(inertAnswer(text),"unresolved");
                }else if(verified&&"hybrid-workflow-blocked".equals(status)&&"blocked".equals(execution.opt("state")))return new Reply("The hybrid workflow stopped before completion; its actual partial receipts are retained.","unresolved");
            }
            message="The exact hybrid workflow plan or execution receipt could not be verified.";
        }else if(java.util.Set.of("native-computation-skill-registered-draft","registered-native-skill-executed","registered-native-skill-suspended","registered-native-skill-blocked").contains(status)){
            JSONObject meaning=result.optJSONObject("meaning"),plan=result.optJSONObject("plan"),args=meaning==null?null:meaning.optJSONObject("arguments");
            String id=plan==null?"":plan.optString("skill_id");boolean verified=meaning!=null&&plan!=null&&args!=null&&!id.isBlank()&&id.equals(args.optString("skill_id"))&&"portable-native-skill-registry/1".equals(meaning.opt("composition"))&&Boolean.FALSE.equals(answers.opt("externalEffectsAuthorized"));
            if(verified&&"native-computation-skill-registered-draft".equals(status)){
                JSONObject draft=answers.optJSONObject("draft"),capsule=plan.optJSONObject("capsule");verified=draft!=null&&capsule!=null&&id.equals(draft.optString("id"))&&"draft".equals(draft.opt("state"))&&Boolean.TRUE.equals(draft.opt("owner_approval_required"))&&Boolean.FALSE.equals(draft.opt("nativeProgramExecutedByWorker"))&&capsule.optString("digest").equals(draft.optString("nativeCapsuleDigest"));
                if(verified&&result.opt("answer") instanceof String text&&!text.isBlank())return new Reply(inertAnswer(text),"completed");
            }else if(verified){JSONObject approval=answers.optJSONObject("approvalReceipt"),execution=answers.optJSONObject("execution");boolean completed="registered-native-skill-executed".equals(status),suspended="registered-native-skill-suspended".equals(status);
                verified=approval!=null&&execution!=null&&id.equals(approval.optString("skillId"))&&"approved".equals(approval.opt("state"))&&Boolean.TRUE.equals(approval.opt("exactApprovedPortableDefinitionObserved"))&&Boolean.FALSE.equals(approval.opt("nativeProgramExecutedByWorker"))&&approval.optString("nativeCapsuleDigest").equals(execution.optString("skillDigest"))&&plan.optString("request_id").equals(execution.optString("requestId"))&&Boolean.FALSE.equals(execution.opt("externalEffectsAuthorized"));
                if(verified&&completed&&"completed".equals(execution.opt("state"))&&Boolean.TRUE.equals(execution.opt("executionEstablished"))&&result.opt("answer") instanceof String text&&!text.isBlank())return new Reply(inertAnswer(text),"completed");
                if(verified&&suspended&&"suspended".equals(execution.opt("state")))return new Reply(inertAnswer("The approved native skill is paused after its current compute grant. To continue, say: Resume registered native skill "+id+"."),"unresolved");
                if(verified&&"blocked".equals(execution.opt("state")))return new Reply("The approved native skill did not complete; its blocker is retained.","unresolved");
            }
            message="The exact Skill Studio registration or execution receipt could not be verified.";
        }else if("native-computation-skill-executed".equals(status)||"native-computation-skill-blocked".equals(status)){
            JSONObject meaning=result.optJSONObject("meaning"),execution=answers==null?null:answers.optJSONObject("execution"),grounding=result.optJSONObject("grounding");boolean complete="native-computation-skill-executed".equals(status);
            if(meaning!=null&&execution!=null&&grounding!=null&&"run-native-computation-skill".equals(meaning.opt("act"))&&"portable-native-skill-execution/1".equals(meaning.opt("composition"))&&
                meaning.optString("skillDigest").equals(execution.optString("skillDigest"))&&meaning.optString("skillDigest").equals(answers.optString("skillDigest"))&&Boolean.FALSE.equals(execution.opt("externalEffectsAuthorized"))&&Boolean.FALSE.equals(grounding.opt("worldEffectsExecuted"))&&Boolean.valueOf(complete).equals(execution.opt("executionEstablished"))&&
                (!complete||execution.optJSONArray("stageReceipts")!=null&&execution.optJSONObject("results")!=null)&&"answered".equals(result.opt("state"))&&result.opt("answer") instanceof String text&&!text.isBlank())return new Reply(inertAnswer(text),"completed");
            message="The exact native skill execution receipt could not be verified.";
        }else if("owned-program-executed".equals(status)||"owned-program-execution-unresolved".equals(status)){
            JSONObject meaning=result.optJSONObject("meaning"),receipt=answers==null?null:answers.optJSONObject("nativeExecutionReceipt"),grounding=result.optJSONObject("grounding");
            boolean complete="owned-program-executed".equals(status);
            if(meaning!=null&&receipt!=null&&grounding!=null&&"run-owned-native-program".equals(meaning.opt("act"))&&"exact-retained-program-execution/1".equals(meaning.opt("composition"))&&
                "asterion.control.owned-program-execution/1".equals(answers.opt("schema"))&&meaning.optString("originalProgramSource").equals(answers.optString("programSource"))&&
                meaning.optString("programDigest").equals(answers.optString("programDigest"))&&meaning.optString("inputDigest").equals(answers.optString("inputDigest"))&&Boolean.FALSE.equals(answers.opt("externalEffectsAuthorized"))&&
                Boolean.FALSE.equals(answers.opt("publicationAuthorized"))&&Boolean.FALSE.equals(grounding.opt("worldEffectsExecuted"))&&Boolean.valueOf(complete).equals(answers.opt("actualExecutionEstablished"))&&
                "answered".equals(result.opt("state"))&&(!complete||answers.has("actualResult"))&&result.opt("answer") instanceof String text&&!text.isBlank())return new Reply(inertAnswer(text),"completed");
            message="The exact native project execution receipt could not be verified.";
        }else if("original-whole-project-intent-review".equals(status)){
            if(wholeProjectProposal(envelope,null)!=null&&result.opt("answer") instanceof String text&&!text.isBlank())return new Reply(inertAnswer(text),"completed");
            message="The original software objective requires review.";
        }else if("original-native-source-constructed".equals(status)||"original-native-construction-unresolved".equals(status)){
            JSONObject meaning=result.optJSONObject("meaning"),candidate=answers==null?null:answers.optJSONObject("candidate");
            if(meaning!=null&&"construct-original-native-mechanism".equals(meaning.opt("act"))&&
                Boolean.FALSE.equals(answers.opt("publicationAuthorized"))&&Boolean.FALSE.equals(answers.opt("externalEffectsAuthorized"))&&
                "answered".equals(result.opt("state"))&&("original-native-construction-unresolved".equals(status)||
                    candidate!=null&&Boolean.TRUE.equals(candidate.opt("complete"))&&meaning.optString("utteranceSource").equals(candidate.optString("sourceRoot"))&&
                    Boolean.FALSE.equals(candidate.opt("publicationAuthorized"))&&Boolean.FALSE.equals(candidate.opt("externalEffectsAuthorized")))&&
                result.opt("answer") instanceof String text&&!text.isBlank())return new Reply(text,Boolean.TRUE.equals(result.opt("objectiveComplete"))?"completed":"unresolved");
            message="The original source construction receipt could not be verified.";
        }else if("reviewed-local-work-results".equals(status)){
            String reviewed=reviewedLocalWorkResults(result,answers);
            if(reviewed!=null)return new Reply(reviewed,"completed");
            message="The exact local Work observations could not be matched. No new Work was queued.";
        }else if(taskState(result,"awaiting-action")&&"reviewable-local-work".equals(status)&&nativeLocalWorkGoal(result)!=null){
            ControlReviewedLocalWork.Capability capability=ControlReviewedLocalWork.capability(result.optJSONObject("plan"));
            message=capability.title()+". Select the exact reviewed repository work to start. No source has been modified or published.";
        }else if(taskState(result,"awaiting-action")){
            String draft=verifiedPlanProposal(result,answers);
            message=draft==null?"A plan is ready. It still needs authorized execution and an observed outcome.":draft;
        }else if(conflict){
            message="The available evidence conflicts. I can’t give a reliable answer.";
        }else if("source-qualified-conditional-native-process-inference".equals(status)){
            String exact=verifiedSourceProcessInference(result,answers);if(exact!=null)return new Reply(exact,"unresolved");
            message="The current conditional process inference could not be verified.";
        }else if("source-qualified-adaptive-concept-inference".equals(status)){
            String exact=verifiedAdaptiveContextInference(result,answers);if(exact!=null)return new Reply(exact,"unresolved");
            message="The current conditional source inference could not be verified.";
        }else if("conditional".equals(status)&&answers!=null&&answers.optJSONObject("reviewedSourceQuery")!=null){
            String findings=reviewedConditionalQuery(envelope,result,answers);
            message=findings==null?"I couldn’t establish a reliable source-based answer.":findings;
        }else if("unknown".equals(status)){
            String findings=partialGroundedConditions(envelope,result,answers);
            message=findings==null?"There isn’t enough evidence to answer this.":
                "I could verify part of that, but not the whole request:\n"+findings;
            String analogy=verifiedAnalogicalHypothesis(result,answers);
            if(analogy!=null)message=inertAnswer(message)+"\n"+analogy;
            String research=verifiedResearchGap(result,answers);
            if(research!=null)message=inertAnswer(message)+"\nI identified a missing observation to investigate. No search has run yet.\n```asterion_research\nquery|"+research+"\n```";
        }else if(INTERACTION.equals(result.opt("schema"))&&"answered".equals(result.opt("state"))&&
            "done".equals(result.opt("phase"))&&Boolean.TRUE.equals(result.opt("objectiveComplete"))&&
            allowsAnswer(result)&&allowsAnswer(envelope)&&answers!=null&&
            (!answers.has("closureComplete")||Boolean.TRUE.equals(answers.opt("closureComplete")))&&
            (result==envelope||Boolean.TRUE.equals(envelope.opt("ok"))||"completed".equals(envelope.opt("status")))){
            if("attributed-rule-retained".equals(status))
                return new Reply("This rule is attributed to its source, not independently verified.","completed");
            JSONObject meaning=result.optJSONObject("meaning");
            String answer=result.opt("answer") instanceof String text&&!text.isBlank()?text:null;
            if(meaning!=null&&"query".equals(meaning.opt("act"))&&!Boolean.TRUE.equals(meaning.opt("explain"))){
                // Native formulation may flatten and deduplicate each atom in
                // a join. Use the original proved tuples when that prose can
                // no longer say which values passed the conditions together.
                boolean needTuples=needsJoinedRows(answers);
                if(needTuples||answer==null){
                    String exact=groundedOutcome(envelope,result,answers,needTuples&&answer!=null);
                    if(exact!=null)return completedQueryReply(envelope,result,answers,exact,historyOff);
                }
            }
            JSONObject grounding=result.optJSONObject("grounding"),plan=result.optJSONObject("plan");
            boolean noEffects=grounding!=null&&Boolean.FALSE.equals(grounding.opt("worldEffectsExecuted"));
            if("linear-solved".equals(status)&&meaning!=null&&"formal-computation".equals(meaning.opt("act"))&&
                "linear-equations".equals(meaning.opt("composition"))&&noEffects){
                JSONObject exact=answers.optJSONObject("result"),certificate=exact==null?null:exact.optJSONObject("verification");
                if(exact!=null&&"asterion.control.exact-linear-result/1".equals(exact.opt("schema"))&&
                   certificate!=null&&Boolean.TRUE.equals(certificate.opt("certificate_recomputed")))
                    return new Reply(linear(exact,4000,"fr".equals(result.opt("responseLanguage"))),"completed");
            }
            if("observed-selected-goal".equals(status)&&noEffects){
                String witnessed=observedSelectedGoal(result,answers);
                if(witnessed!=null)return new Reply(witnessed,"completed");
            }
            if("grounded-concept-computed".equals(status)&&answer!=null&&meaning!=null&&"apply-concept".equals(meaning.opt("act"))&&
                noEffects&&Boolean.TRUE.equals(answers.opt("executionObserved"))&&Boolean.FALSE.equals(answers.opt("externalEffectsAuthorized"))&&
                answers.opt("programDigest") instanceof String program&&!program.isBlank()&&program.equals(meaning.opt("programDigest"))&&
                answers.opt("evidenceDigest") instanceof String evidence&&!evidence.isBlank()&&evidence.equals(meaning.opt("evidenceDigest")))
                return new Reply(inertAnswer(answer),"completed");
            if("grounded-concept-computed".equals(status)&&answer!=null&&meaning!=null&&"discover-composition".equals(meaning.opt("act"))&&
                noEffects&&Boolean.TRUE.equals(answers.opt("resultEstablished"))&&Boolean.TRUE.equals(answers.opt("independentReplayVerified"))&&
                Boolean.FALSE.equals(answers.opt("externalEffectsAuthorized"))&&answers.optJSONArray("discoveredComposition")!=null&&
                answers.optJSONObject("replayEvidence")!=null&&answers.optJSONArray("sourceEvidence")!=null)
                return new Reply(inertAnswer(answer),"completed");
            if("grounded-concept-computed".equals(status)&&answer!=null&&meaning!=null&&"compose-concepts".equals(meaning.opt("act"))&&
                noEffects&&Boolean.TRUE.equals(answers.opt("executionObserved"))&&Boolean.FALSE.equals(answers.opt("externalEffectsAuthorized"))&&
                answers.opt("compositionDigest") instanceof String composition&&!composition.isBlank()&&composition.equals(meaning.opt("compositionDigest"))&&
                answers.optJSONArray("receipts")!=null&&answers.optJSONArray("receipts").length()>0)
                return new Reply(answer,"completed");
            if("translated".equals(status)&&answer!=null&&meaning!=null&&"translate".equals(meaning.opt("act"))&&
                noEffects&&Boolean.TRUE.equals(answers.opt("semanticTransfer"))&&Boolean.FALSE.equals(answers.opt("worldFactsAsserted"))&&
                Boolean.FALSE.equals(answers.opt("generalTranslationQualified"))&&answers.opt("targetLanguage") instanceof String target&&
                target.equals(result.opt("responseLanguage"))&&target.equals(meaning.opt("targetLanguage")))
                return new Reply(answer,"completed");
            if("capability-inventory".equals(status)&&answer!=null&&meaning!=null&&"invoke".equals(meaning.opt("act"))&&
                plan!=null&&"catalog".equals(plan.opt("kind"))&&"capabilities".equals(plan.opt("resource"))&&noEffects&&
                Boolean.FALSE.equals(answers.opt("externalEffectsAuthorized"))&&Boolean.FALSE.equals(answers.opt("independentlyQualified"))&&
                answers.opt("observedAtMs") instanceof Number){
                JSONObject current=answers.optJSONObject("operationalSelfEvidence");
                if(current==null)return new Reply(answer,"completed");
                JSONObject model=current.optJSONObject("model");
                if("asterion.control.operational-self-answer/1".equals(current.opt("schema"))&&
                    "answered-from-observed-operational-evidence".equals(current.opt("state"))&&model!=null&&
                    "asterion.control.operational-self-model/1".equals(model.opt("schema"))&&model.optString("snapshotDigest").matches("[a-f0-9]{64}")&&
                    Boolean.FALSE.equals(current.opt("sensorCaptured"))&&Boolean.FALSE.equals(current.opt("externalEffectsAuthorized"))&&
                    Boolean.FALSE.equals(current.opt("generalIntelligenceQualificationEstablished"))&&answer.equals(current.optString("answer")))
                    return new Reply(answer,"completed");
                return new Reply("The current operational evidence could not be verified.","unresolved");
            }
            if(("supported".equals(status)||"refuted".equals(status)||"formal-computed".equals(status)||"learning-updated".equals(status)||"provider-observation".equals(status)||"catalog".equals(status)||("verified-execution".equals(status)&&Boolean.TRUE.equals(result.opt("verified"))))&&
                answer!=null)return completedQueryReply(envelope,result,answers,answer,historyOff);
            message="No complete answer was established.";
        }else if("translation-evidence".equals(kind)&&INTERACTION.equals(result.opt("schema"))&&
                "unresolved".equals(result.opt("state"))&&Boolean.FALSE.equals(result.opt("objectiveComplete"))){
            message="I couldn’t verify a complete translation with the acquired language knowledge.";
        }else if("linear-equation-syntax".equals(kind)&&INTERACTION.equals(result.opt("schema"))&&
                "unresolved".equals(result.opt("state"))&&Boolean.FALSE.equals(result.opt("objectiveComplete"))){
            JSONObject detail=blocker.optJSONObject("detail");
            message=detail==null?"I could not parse that exact linear system.":detail.optString("reason","I could not parse that exact linear system.");
        }else if("undefined-division".equals(kind)&&INTERACTION.equals(result.opt("schema"))
                &&"unresolved".equals(result.opt("state"))&&Boolean.FALSE.equals(result.opt("objectiveComplete"))){
            message="Division by zero is undefined. Check the divisor and try again.";
        }else if("missing-predicate".equals(kind)&&blocker.optJSONObject("detail")!=null){
            message="What action does “"+blocker.optJSONObject("detail").optString("form")+"” mean here?";
        }else if("learning-assessment".equals(kind)){
            if(currentLearning!=null&&"retained-prior".equals(currentLearning.opt("state"))
                    &&Boolean.TRUE.equals(currentLearning.opt("awaitingMoreEvidence"))){
                message="I kept that example for this conversation, but haven’t changed what I use yet. "
                    +"If you can, give a different form of the same word and confirm that it means the same thing.";
            }else message="The correction didn’t pass the learning checks. The previous learning is still active.";
        }else if("no-learning-predecessor".equals(kind)){
            message="There is no earlier learning revision in this conversation.";
        }else if("reference-source-deleted".equals(kind)){
            message="A source used to identify that reference was deleted. Please ask again with the intended names.";
        }else if("reference-resolution".equals(kind)){
            JSONObject detail=blocker.optJSONObject("detail");
            boolean correction=detail!=null&&"correction-target".equals(detail.opt("kind"));
            String focus=correction?"Which earlier value should I correct?":
                "Who or what did you mean?";
            String choices=pendingReferenceChoices(result,historyOff,detail);
            if(choices!=null&&"named-reference".equals(detail.opt("kind"))&&detail.opt("surface") instanceof String name
                    &&detail.opt("slot") instanceof Integer slot&&(slot==0||slot==1)
                    &&detail.opt("part") instanceof Integer part&&part>0){
                String where=part==1?"":" in part "+part;
                focus="Which "+term(name)+" is the "+(slot==0?"subject":"object")+where+"?";
            }
            JSONObject aq=detail==null?null:detail.optJSONObject("activeEvidenceQuestion");
            JSONObject decision=aq==null?null:aq.optJSONObject("plan");
            boolean evidenceTurn=choices!=null&&decision!=null&&"asterion.control.active-contrastive-inquiry/1".equals(decision.optString("schema"))&&
                    decision.optBoolean("sourceSilenceIsNotNegative")&&!decision.optBoolean("externalEffectsAuthorized",true)&&
                    aq.opt("question") instanceof String&&aq.optString("question").length()<1024;
            message=evidenceTurn?aq.optString("question")+"\nYou can answer yes or no, or choose by name.":choices!=null?focus+" "+choices+"\nReply with the choice or its number, for example “option 2”. You don’t need to retype the original request.":
                focus+" Please restate the request with that reference made explicit.";
        }else if(("product-architecture-proposed".equals(status)||"product-architecture-direction-recorded".equals(status)||"product-behavior-example-recorded".equals(status)||"product-example-needs-component".equals(status)||"product-example-conflict".equals(status)||"product-example-repeated".equals(status))&&
            INTERACTION.equals(result.opt("schema"))&&answers!=null&&Boolean.FALSE.equals(answers.opt("architectureEstablished"))&&
            Boolean.FALSE.equals(answers.opt("externalEffectsAuthorized"))&&result.opt("answer") instanceof String design&&!design.isBlank()){
            return new Reply(inertAnswer(design),"unresolved");
        }else if("source-semantic-hypothesis".equals(status)&&"source-semantic-clarification".equals(kind)&&
                INTERACTION.equals(result.opt("schema"))&&"unresolved".equals(result.opt("state"))&&Boolean.FALSE.equals(result.opt("objectiveComplete"))&&
                answers!=null&&Boolean.FALSE.equals(answers.opt("meaningEstablished"))&&Boolean.FALSE.equals(answers.opt("externalEffectsAuthorized"))){
            JSONArray options=answers.optJSONArray("options");JSONObject plans=result.optJSONObject("capabilityPlans"),grounding=result.optJSONObject("grounding");
            JSONArray retained=plans==null?null:plans.optJSONArray("pendingSemanticChoices");
            if(options!=null&&options.length()>0&&retained!=null&&options.toString().equals(retained.toString())&&grounding!=null&&
                Boolean.FALSE.equals(grounding.opt("worldEffectsExecuted"))&&result.opt("answer") instanceof String reply&&!reply.isBlank())
                return new Reply(inertAnswer(reply),"unresolved");
            message="I found a possible reading, but couldn't verify the retained question. Please rephrase.";
        }else if("acquired-meaning-ambiguous".equals(status)&&"acquired-meaning-clarification".equals(kind)&&
                INTERACTION.equals(result.opt("schema"))&&"unresolved".equals(result.opt("state"))&&Boolean.FALSE.equals(result.opt("objectiveComplete"))&&
                answers!=null&&Boolean.FALSE.equals(answers.opt("externalEffectsAuthorized"))){
            JSONArray options=answers.optJSONArray("options");JSONObject plans=result.optJSONObject("capabilityPlans"),grounding=result.optJSONObject("grounding");
            JSONArray retained=plans==null?null:plans.optJSONArray("pendingSemanticChoices");
            if(options!=null&&options.length()>1&&retained!=null&&options.toString().equals(retained.toString())&&grounding!=null&&
                Boolean.FALSE.equals(grounding.opt("worldEffectsExecuted"))&&result.opt("answer") instanceof String reply&&!reply.isBlank())
                return new Reply(inertAnswer(historyOff?reply.replace("You can reply with the option number or restate the request.","Please restate the request with the intended meaning; this conversation is not retained."):reply).replaceAll("(?im)(^|\\R)(\\h*)```(?:asterion_action|asterion_research|asterion_schedule)(?=\\s|$)","$1$2```text"),"unresolved");
            message="I found multiple possible meanings, but couldn't match the retained choices. Please rephrase the request.";
        }else if("linguistic-ambiguity".equals(kind)&&blocker.optJSONObject("detail")!=null
                &&"argument-role-ambiguity".equals(blocker.optJSONObject("detail").opt("kind"))){
            message="I couldn’t tell which part of the relationship you’re asking about. Please name who or what you mean, and what you want to find out.";
        }else if(("counterfactual-evaluated".equals(status)||"causal-model-evaluated".equals(status))&&INTERACTION.equals(result.opt("schema"))&&
            Boolean.TRUE.equals(answers.opt("hypotheticalComputationComplete"))&&Boolean.FALSE.equals(answers.opt("causalIdentificationEstablished"))&&
            Boolean.FALSE.equals(answers.opt("externalEffectsAuthorized"))&&result.opt("answer") instanceof String hypothetical&&!hypothetical.isBlank()){
            message=hypothetical;
        }else if("transition-evidence".equals(kind)&&verifiedPlanningGap(result,answers)){
            JSONObject gap=answers.optJSONObject("evidenceGap"),candidate=gap.optJSONObject("candidateObservation"),scope=gap.optJSONObject("candidateObservationScope");
            StringBuilder missing=new StringBuilder(term(candidate.optString("predicate").replace('_',' '))).append(" (");
            JSONArray args=candidate.optJSONArray("arguments");for(int i=0;i<args.length();i++){if(i>0)missing.append(", ");missing.append(term(String.valueOf(args.opt(i))));}missing.append(')');
            if(candidate.optBoolean("negative"))missing.insert(0,"not ");
            String requirement=scope.optString("requirementKind");
            message="I could not establish a valid route to the goal. "+("state-change-or-reconciliation".equals(requirement)?"The current evidence conflicts with this required condition: ":"The next condition to investigate is ")+missing+
                ". This is a requirement, not an observed fact.";
            if(verifiedResearchGap(result,answers)!=null)message+=" I can research it with your review, then revisit the original goal.";
        }else if("typed-concept-input".equals(kind)||"typed-concept-input-ambiguous".equals(kind)){
            JSONObject detail=blocker.optJSONObject("detail"),shape=detail==null?null:detail.optJSONObject("sourceInputShape");
            message="typed-concept-input-ambiguous".equals(kind)?
                "Those values fit more than one argument assignment. Tell me which value belongs to which field.":
                "Those values do not match all required inputs. Nothing was run.";
            JSONObject fields=shape==null?null:shape.optJSONObject("fields");
            if(fields!=null&&fields.length()>0){java.util.ArrayList<String> names=new java.util.ArrayList<>();java.util.Iterator<String> keys=fields.keys();while(keys.hasNext())names.add(term(keys.next()));message+=" Inputs: "+String.join(", ",names)+".";}
        }else if("goal-input-model-changed".equals(kind)||"goal-input-no-pending".equals(kind)){
            message="I no longer have an applicable original objective for that value. Please state the goal again.";
        }else if("operational-goal-evidence".equals(kind)&&answers!=null&&answers.optJSONObject("acquisitionObjective")!=null){
            JSONObject need=answers.optJSONObject("acquisitionObjective"),partial=need.optJSONObject("bestObservedPrefix");
            message=Boolean.TRUE.equals(answers.opt("goalInputMismatch"))?
                "That value does not match a missing source argument, or is already available. The original goal is still retained.":
                "I exhausted the currently acquired mechanisms without establishing this goal. I need additional source-grounded mechanisms or evidence.";
            if(partial!=null&&Boolean.FALSE.equals(partial.opt("candidateSatisfiesGoal"))){
                int prefix=partial.optInt("satisfiedPrefixCount",-1);
                JSONObject failed=partial.optJSONObject("actualCriterionObservation");
                if(prefix>=0&&failed!=null){
                    message+=" The best recorded partial candidate satisfied "+prefix+(prefix==1?" earlier criterion":" earlier criteria")+
                        (Boolean.TRUE.equals(failed.opt("computed"))?", but failed the next checked criterion.":", but the next criterion could not be computed.");
                }
            }
            JSONArray observed=need.optJSONArray("observedOutputIndices"),missing=need.optJSONArray("unresolvedOutputIndices");
            if(observed!=null&&missing!=null&&observed.length()>0&&missing.length()>0)message+=" I found candidates for "+observed.length()+" of "+(observed.length()+missing.length())+" requested outputs, but haven’t established the full set.";
            JSONArray typed=need.optJSONArray("typedArgumentNeeds");java.util.LinkedHashSet<String> required=new java.util.LinkedHashSet<>();
            for(int i=0;typed!=null&&i<typed.length()&&required.size()<3;i++){
                JSONObject row=typed.optJSONObject(i),shape=row==null?null:row.optJSONObject("sourceInputShape");if(shape==null||!Boolean.FALSE.equals(row.opt("observationEstablished")))continue;
                String name=row.optString("parameterPath"),type=switch(shape.optString("kind")) {case "string"->"text";case "boolean"->"true-or-false value";case "integer","unsignedInteger","number"->"number";case "record","array"->"structured value";default->"matching source value";};
                if(!name.isBlank())required.add(type+" for "+term(name));
            }
            if(!required.isEmpty())message+=" Retained source mechanisms still lack "+String.join(", ",required)+
                ". Reply with a matching value (true or false, a number, or quoted text) to continue the same goal.";
            message+=" This does not establish that the goal is impossible. No external action was performed.";
        }else if("linguistic-acquisition-required".equals(kind)){
            JSONObject plan=result.optJSONObject("capabilityPlans");JSONArray objectives=plan==null?null:plan.optJSONArray("learningObjectives");
            java.util.LinkedHashSet<String> surfaces=new java.util.LinkedHashSet<>();
            if(objectives!=null)for(int i=0;i<objectives.length()&&surfaces.size()<3;i++){
                JSONObject row=objectives.optJSONObject(i);if(row==null)continue;String value=row.optString("surface","").strip();
                if(!value.isEmpty()&&value.length()<=80)surfaces.add("“"+value+"”");
            }
            message=surfaces.isEmpty()?"I could not establish the meaning of this request from the language knowledge I have. Please give me more context.":
                "I found a possible sentence structure, but I need evidence about what "+String.join(", ",surfaces)+" means here.";
            JSONArray candidates=plan==null?null:plan.optJSONArray("knownReferenceCandidates");
            if(candidates!=null&&candidates.length()>0)message+=" I found possible references in the available knowledge, but haven't established which meaning is intended.";
            JSONArray contextual=plan==null?null:plan.optJSONArray("contextualMeaningCandidates");
            java.util.LinkedHashSet<String> readings=new java.util.LinkedHashSet<>();
            for(int i=0;contextual!=null&&i<contextual.length()&&readings.size()<3;i++){
                JSONObject row=contextual.optJSONObject(i);if(row==null||!Boolean.TRUE.equals(row.opt("structuralCompatibilityOnly"))||!Boolean.FALSE.equals(row.opt("actualMeaningKnown"))||Boolean.TRUE.equals(row.opt("conflictingContext")))continue;
                JSONArray refs=row.optJSONArray("referenceCandidates");
                for(int j=0;refs!=null&&j<refs.length()&&readings.size()<3;j++){
                    JSONObject reference=refs.optJSONObject(j);if(reference==null||!Boolean.FALSE.equals(reference.opt("actualMeaningKnown")))continue;
                    String surface=reference.optString("surface","");Object value=reference.opt("candidateMeaning");
                    if(!surface.isBlank()&&surface.length()<=80&&!surface.contains("```")&&!surface.codePoints().anyMatch(Character::isISOControl)&&value instanceof String label&&label.length()<=80&&!label.contains("```")&&!label.codePoints().anyMatch(Character::isISOControl))readings.add("“"+surface+"” → “"+label+"”");
                }
            }
            JSONArray choices=plan==null?null:plan.optJSONArray("pendingReferenceChoices");
            java.util.ArrayList<String> selectionLabels=new java.util.ArrayList<>();
            for(int i=0;choices!=null&&i<choices.length();i++){
                JSONObject choice=choices.optJSONObject(i);String label=choice==null?"":choice.optString("label");
                boolean relation=false;JSONArray refs=choice==null?null:choice.optJSONArray("references");
                java.util.StringJoiner readable=new java.util.StringJoiner("; ");
                boolean mapped=false;
                for(int j=0;refs!=null&&j<refs.length();j++){
                    JSONObject ref=refs.optJSONObject(j);relation|=ref!=null&&"predicate".equals(ref.opt("semanticRole"));
                    if(ref==null)continue;String value=ref.optString("candidateMeaning"),surface=ref.optString("surface");
                    String path=reviewedFilePath(result,value);if(path==null)path=reviewedWorkLabel(result,value);
                    mapped|=path!=null;
                    readable.add(surface+": "+(path==null?value:path));
                }
                if(mapped)label=readable.toString();
                if(choice!=null&&Boolean.FALSE.equals(choice.opt("externalEffectsAuthorized"))&&!label.isBlank()&&
                    !label.codePoints().anyMatch(Character::isISOControl))selectionLabels.add("Option "+choice.optInt("option")+": "+term(label).replace("```","\\u0060\\u0060\\u0060")+
                        ("goal".equals(choice.opt("kind"))?" (goal)":Boolean.TRUE.equals(choice.opt("conditionalReadOnly"))?" (source-conditional, read-only)":relation?" (relationship)":""));
            }
            if(!selectionLabels.isEmpty())message+="\nWhich reference did you mean? Reply with the displayed option number (for example, Option 1) to continue your original request.\n"+String.join("\n",selectionLabels);
            else if(!readings.isEmpty())message+="\nSource-compatible possibilities (not acquired meanings): "+String.join("; ",readings)+". Which did you mean?";
        }else if("linguistic-evidence".equals(kind)||"linguistic-or-formal-evidence".equals(kind)){
            JSONObject detail=blocker.optJSONObject("detail");
            JSONObject linguistic=detail==null?null:detail.optJSONObject("linguistic");
            if(linguistic!=null)detail=linguistic.optJSONObject("detail");
            if(detail!=null&&"ambiguous".equals(detail.opt("state"))){
                String readings=distinctReadings(result,detail);
                message=readings==null?"I found more than one interpretation. Please rephrase the request.":
                    "I found different readings. Restate the request using the relationship and names you mean.\n"+readings;
            }else message="I couldn’t interpret that request. Please rephrase it.";
        }else if("expressive-knowledge".equals(kind)){
            String established=groundedPreview(envelope,result,answers,false);
            message=established==null?"I couldn’t put the result into a complete answer.":
                established+"\nI couldn’t express the full reply.";
        }else message="No complete answer was established.";
        if("unresolved".equals(state)&&currentLearning!=null&&"activated".equals(currentLearning.opt("state"))){
            JSONObject meaning=result.optJSONObject("meaning");
            JSONObject correction=meaning==null?null:meaning.optJSONObject("lexicalCorrection");
            if(correction!=null&&currentLearning.opt("candidateRevision") instanceof String revision
                    &&!revision.isBlank()&&revision.equals(correction.opt("revision")))
                message="I learned that correction, but the original question still isn’t resolved. "+message;
        }
        if(historyOff)message+=" History is off. This interaction was not saved.";
        return new Reply(message,state);
    }
    // This is a verified handoff, not an executable plan or a filename
    // inferred from text. The next send must carry an explicitly selected
    // immutable project revision through the existing attachment path.
    private static boolean unboundSourceEdit(JSONObject result,String kind){
        JSONObject intent=result.optJSONObject("meaning"),grounding=result.optJSONObject("grounding");
        return INTERACTION.equals(result.opt("schema"))&&"unresolved".equals(result.opt("state"))&&
            "blocked".equals(result.opt("phase"))&&Boolean.FALSE.equals(result.opt("objectiveComplete"))&&
            "invocation".equals(kind)&&intent!=null&&grounding!=null&&
            "asterion.control.source-edit-intent/1".equals(intent.opt("schema"))&&"request-source-edit".equals(intent.opt("act"))&&
            intent.opt("utteranceSource") instanceof String source&&!source.isBlank()&&source.equals(grounding.opt("utteranceSource"))&&
            Boolean.FALSE.equals(intent.opt("sourceSelected"))&&Boolean.FALSE.equals(intent.opt("editProposed"))&&
            Boolean.FALSE.equals(intent.opt("effectsAuthorized"));
    }
    private static Reply completedQueryReply(JSONObject envelope,JSONObject result,JSONObject answers,
                                             String answer,boolean historyOff){
        JSONObject teaching=result.optJSONObject("contextTeachingOffer"),
            correction=result.optJSONObject("contextCorrectionOffer"),meaning=result.optJSONObject("meaning"),
            grounding=result.optJSONObject("grounding");
        String shown=inertAnswer(answer);
        if(historyOff||(teaching==null&&correction==null)||meaning==null||grounding==null||
                !saveAllowed(result)||!saveAllowed(envelope)||result.optString("contextRecordId").isBlank()||
                !(grounding.opt("utteranceSource") instanceof String source)||source.isBlank()||
                !"query".equals(meaning.opt("act"))||Boolean.TRUE.equals(meaning.opt("explain"))||
                meaning.optJSONObject("contextModel")!=null||result.optJSONObject("contextInterpretation")!=null)
            return new Reply(shown,"completed");
        JSONArray atoms=meaning.optJSONArray("atoms");
        if(atoms==null||atoms.length()==0)return new Reply(shown,"completed");
        String earlier=earlierPhrasing(correction,source);
        boolean teach=teaching!=null&&"asterion.control.context-teaching-offer/1".equals(teaching.opt("schema"))&&
            "owner-confirmable-symbolic-interpretation".equals(teaching.opt("basis"))&&
            source.equals(teaching.opt("utteranceSource"))&&
            "relational-discourse/1".equals(meaning.opt("composition"))&&
            (atoms.length()>1||stockOrderedTwoRoleOffer(result,atoms,source));
        if(earlier==null&&!teach)return new Reply(shown,"completed");
        InterpretedQuestion reading=interpretedQuestion(meaning);
        if(reading==null||groundedOutcome(envelope,result,answers,false,reading)==null)
            return new Reply(shown,"completed");
        if(!shown.contains(reading.text()))shown+="\n\n"+reading.text();
        if(earlier!=null){
            // The native offer already pins the two source turns. Ask the
            // owner whether they meant the same thing; the proof cannot say.
            shown+="\n\nYour earlier wording: “"+earlier+"”";
            shown+="\nIf you meant the same thing then, reply “remember the earlier phrasing” to add it as a learning example.";
        }else shown+="\nIf that’s what you meant, reply “remember this interpretation” to add it as a learning example.";
        return new Reply(inertAnswer(shown),"completed");
    }
    // The independently composed English single-relation question can bind
    // both roles. Do not blanket-enable single-condition teaching: the native
    // reading must expressly attest to that topology for this utterance.
    private static boolean stockOrderedTwoRoleOffer(JSONObject result,JSONArray atoms,String source){
        JSONArray interpretations=result.optJSONArray("interpretations");
        if(atoms.length()!=1||interpretations==null||interpretations.length()!=1)return false;
        JSONObject reading=interpretations.optJSONObject(0),atom=atoms.optJSONObject(0);
        if(reading==null||atom==null||!"english-ordered-wh-roles/1".equals(reading.opt("independentComposition"))||
                !Boolean.FALSE.equals(reading.opt("surfaceReplayed"))||!source.equals(reading.opt("utteranceSource")))return false;
        JSONObject meaning=reading.optJSONObject("meaning");
        JSONArray interpreted=meaning==null?null:meaning.optJSONArray("atoms"),args=queryArguments(atom);
        if(meaning==null||!"query".equals(meaning.opt("act"))||!"relational-discourse/1".equals(meaning.opt("composition"))||
                interpreted==null||interpreted.length()!=1||args==null||args.length()!=2||
                !matchesInterpretedAtom(atom,interpreted.optJSONObject(0),null))return false;
        String subject=queryVariable(args.opt(0)),object=queryVariable(args.opt(1));
        return "answer".equals(subject)&&"answer2".equals(object)||"answer2".equals(subject)&&"answer".equals(object);
    }
    private static String earlierPhrasing(JSONObject correction,String source){
        if(correction==null||!"asterion.control.context-correction-offer/1".equals(correction.opt("schema"))||
                !"owner-confirmable-phrasing-correction".equals(correction.opt("basis"))||
                !source.equals(correction.opt("utteranceSource"))||!source.matches("utterance:[a-fA-F0-9]{64}")||
                !(correction.opt("earlierSource") instanceof String earlier)||earlier.equals(source)||
                !earlier.matches("utterance:[a-fA-F0-9]{64}")||
                !(correction.opt("earlierPhrasing") instanceof String wording)||wording.isBlank())return null;
        // Don't make a quoted earlier turn into a live Markdown control,
        // alter the exact wording, or hide only part of what is being offered.
        return wording.codePoints().anyMatch(c->Character.isISOControl(c)||Character.getType(c)==Character.FORMAT||
                c==0x2028||c==0x2029)||wording.indexOf('`')>=0||wording.contains("](")||wording.contains("**")?null:wording;
    }
    private static Reply contextualLearning(JSONObject envelope,JSONObject result,boolean historyOff){
        JSONObject receipt=result.optJSONObject("contextLearning"),grounding=result.optJSONObject("grounding");
        if(!INTERACTION.equals(result.opt("schema"))||receipt==null||grounding==null
                ||!"asterion.control.context-learning/1".equals(receipt.opt("schema"))
                ||!(receipt.opt("feedbackSource") instanceof String source)||source.isBlank()
                ||!source.equals(grounding.opt("utteranceSource")))
            return new Reply("I couldn’t confirm what happened to that feedback.","unresolved");
        if(historyOff)return new Reply("This feedback can’t change what I use while history is off.","unresolved");
        boolean stored=saveAllowed(result)&&saveAllowed(envelope);
        boolean published=stored&&!result.optString("contextRecordId").isBlank();
        boolean done="done".equals(result.opt("phase"))&&allowsAnswer(envelope)&&allowsAnswer(result)
            &&Boolean.TRUE.equals(result.opt("objectiveComplete"));
        String active=receipt.opt("activeRevision") instanceof String pin?pin:"";
        Object candidate=receipt.opt("candidateRevision");
        switch(receipt.optString("state")){
            case "activated":
                if(done&&published&&!active.isBlank()&&active.equals(candidate))
                    return new Reply("The checked update is active for this conversation.","completed");
                return new Reply("An update passed its checks, but I couldn’t confirm that it’s active.","unresolved");
            case "rolled-back":
                if(done&&published&&"rollback-context".equals(receipt.opt("feedbackAction")))
                    return new Reply("I restored the previous update for this conversation.","completed");
                return new Reply("I couldn’t confirm that the previous update was restored.","unresolved");
            case "training":
                boolean saved=stored&&Boolean.TRUE.equals(result.opt("continuationInTaskCheckpoint"));
                return new Reply("I’m checking a possible update. It isn’t active yet."+
                    (saved?" Progress is saved.":""),"suspended");
            case "awaiting-independent-evidence":
                return new Reply(published&&"owner-confirmed-phrasing-correction".equals(receipt.opt("labelBasis"))?
                    "I kept the earlier phrasing as an example. I need separate evidence before it changes what I use.":
                    published&&"owner-confirmed-symbolic-interpretation".equals(receipt.opt("labelBasis"))?
                    "I kept that interpretation example. I need separate evidence before it changes what I use.":
                    "This example isn’t enough on its own. I need separate evidence before I can change what I use.","unresolved");
            case "retained-prior":
                // The latest candidate can fail after an earlier one was
                // qualified in the same drain. Only name a retained update
                // when the application actually published that exact pin.
                if(published&&"done".equals(result.opt("phase"))&&Boolean.FALSE.equals(result.opt("objectiveComplete"))
                        &&Boolean.TRUE.equals(receipt.opt("earlierActivationRetained"))
                        &&active.matches("[a-f0-9]{64}")&&active.equals(receipt.opt("activatedRevisionDuringDrain")))
                    return new Reply("An earlier checked update is active. The later candidate didn’t pass its checks.","unresolved");
                return new Reply("The possible update didn’t pass its checks. What I already use hasn’t changed.","unresolved");
            case "requires-retained-conversation":
                return new Reply("This feedback needs history enabled in the current conversation.","unresolved");
            case "no-independent-example":
                return new Reply("I don’t have a recent, independently checked question to learn from.","unresolved");
            case "example-changed":
                return new Reply("The example changed. Ask the question again before saving its interpretation.","unresolved");
            case "correction-not-groundable":
                return new Reply("I couldn’t match the important parts of the earlier wording to this interpretation. What I use hasn’t changed.","unresolved");
            case "no-change":
                return new Reply("rollback-context".equals(receipt.opt("feedbackAction"))?
                    "There’s no earlier update to restore.":"That feedback didn’t change what I use.",done?"completed":"unresolved");
            default:
                return new Reply("I couldn’t confirm an update from that feedback.","unresolved");
        }
    }
    private static String contextualQuery(JSONObject envelope,JSONObject result,JSONObject answers,
                                          boolean continuing,boolean historyOff){
        JSONObject marker=result.optJSONObject("contextInterpretation"),grounding=result.optJSONObject("grounding"),
            meaning=result.optJSONObject("meaning");
        if(!INTERACTION.equals(result.opt("schema"))||marker==null||grounding==null||meaning==null
                ||!"asterion.control.context-interpretation/1".equals(marker.opt("schema"))
                ||!"inferred-read-only".equals(marker.opt("state"))
                ||!(marker.opt("utteranceSource") instanceof String source)||source.isBlank()
                ||!source.equals(grounding.opt("utteranceSource"))||!"query".equals(meaning.opt("act")))
            return "I couldn’t establish an interpretation of this request.";
        boolean recalled="owner-confirmed-contextual-alias".equals(marker.opt("basis"));
        boolean ownerSelected=recalled||"owner-selected-contextual-reference".equals(marker.opt("basis"));
        StringBuilder text=new StringBuilder(recalled?"I reused the reference you clarified in this conversation. The language model has not changed.":
            ownerSelected?"I used your selected reference to recheck the original question. This does not install a new learned meaning.":
            "exact-source-reference".equals(marker.opt("basis"))?
            "I matched the unfamiliar written reference to actual source evidence, but the interpretation is still conditional.":
            "explicit-source-alias".equals(marker.opt("basis"))?
            "I matched the reference using an explicitly attested source alias, but the interpretation is still conditional.":
            "assessed-local-paraphrase".equals(marker.opt("basis"))?"I found a possible reading using the independently assessed wording candidate. It is not a confirmed interpretation.":
            "independently-learned-source-frame".equals(marker.opt("basis"))?"I recognized this using a previously learned and independently checked language construction. The reading is still an inference.":"I’m not certain I understood the question.");
        InterpretedQuestion interpreted=interpretedQuestion(meaning);
        if(interpreted!=null)text.append("\n").append(interpreted.text());
        String outcome=interpreted!=null&&Boolean.TRUE.equals(marker.opt("symbolicallyVerified"))?
            groundedOutcome(envelope,result,answers,false,interpreted):null;
        if(outcome!=null)text.append(ownerSelected?"\n\nUnder your selected reference, ":"\n\nIf that’s what you meant, ").append(outcome);
        else if(ownerSelected&&answers!=null&&"conditional".equals(answers.opt("status"))){
            String claims=reviewedConditionalQuery(envelope,result,answers);
            if(claims!=null)text.append("\n\nUnder your selected reading, ").append(claims);
            else text.append("\nI don’t have a verified source-based answer to show for that reading.");
        }
        else if(continuing)text.append("\nI haven’t verified an answer yet.");
        else if(answers!=null&&"inconsistent".equals(answers.opt("status")))
            text.append("\nThe evidence conflicts under that reading.");
        else text.append("\nI don’t have a verified answer to show for that reading.");
        if(continuing&&!historyOff&&saveAllowed(result)&&saveAllowed(envelope)
                &&Boolean.TRUE.equals(result.opt("continuationInTaskCheckpoint")))
            text.append(" Progress is saved.");
        if(!continuing){
            if(verifiedResearchGap(result,answers)!=null)text.append("\nI can investigate that exact question if you review the proposed search.");
            text.append("\nIf I misread it, rephrase the part I got wrong.");
        }
        return inertAnswer(text.toString());
    }
    private record InterpretedQuestion(String text,java.util.LinkedHashMap<String,Integer> values,java.util.Set<String> excluded){}
    private static JSONArray queryArguments(JSONObject atom){
        JSONArray args=atom.optJSONArray("arguments");
        return args==null?atom.optJSONArray("args"):args;
    }
    /** Use only an independently replayed complete native interpretation
     * as a search hint. Query variables are not literals; source retrieval
     * does not authorize an action or establish an answer. */
    static JSONObject verifiedRetrievalMeaning(JSONObject parsed,String modelRevision){
        if(parsed==null||modelRevision==null||modelRevision.isBlank()||!modelRevision.equals(parsed.opt("modelRevision"))||
            !"understood".equals(parsed.opt("state"))||!Boolean.TRUE.equals(parsed.opt("completeSearch"))||
            !Boolean.FALSE.equals(parsed.opt("worldFactsAsserted")))return null;
        JSONArray readings=parsed.optJSONArray("interpretations");
        if(readings==null||readings.length()!=1)return null;
        JSONObject reading=readings.optJSONObject(0),meaning=reading==null?null:reading.optJSONObject("meaning");
        return reading!=null&&Boolean.TRUE.equals(reading.opt("surfaceReplayed"))&&meaning!=null&&!meaning.optString("act").isBlank()?meaning:null;
    }
    static String semanticRetrievalQuery(JSONObject parsed,String modelRevision){
        JSONObject meaning=verifiedRetrievalMeaning(parsed,modelRevision);
        if(meaning==null||!"query".equals(meaning.opt("act"))||interpretedQuestion(meaning)==null)return "";
        JSONArray atoms=meaning.optJSONArray("atoms");
        java.util.LinkedHashSet<String> terms=new java.util.LinkedHashSet<>();
        for(int i=0;atoms!=null&&i<atoms.length();i++){
            JSONObject atom=atoms.optJSONObject(i);if(atom==null)return "";
            terms.add(atom.optString("predicate"));
            JSONArray args=queryArguments(atom);if(args==null)return "";
            java.util.ArrayDeque<Object> pending=new java.util.ArrayDeque<>();
            for(int j=0;j<args.length();j++)if(args.opt(j)!=null)pending.add(args.opt(j));
            while(!pending.isEmpty()){
                Object value=pending.removeFirst();
                if(queryVariable(value)!=null)continue;
                if(value instanceof String literal&&!literal.isBlank())terms.add(literal);
                else if(value instanceof Number number)terms.add(number.toString());
                else if(value instanceof JSONArray array){for(int j=0;j<array.length();j++)if(array.opt(j)!=null)pending.add(array.opt(j));}
                else if(value instanceof JSONObject object){for(java.util.Iterator<String> keys=object.keys();keys.hasNext();){Object child=object.opt(keys.next());if(child!=null)pending.add(child);}}
            }
        }
        terms.remove("");
        return String.join(" ",terms);
    }
    private static String queryVariable(Object value){
        return value instanceof JSONObject variable&&variable.length()==1&&
            variable.opt("var") instanceof String name&&!name.isBlank()?name:null;
    }
    /** Native structured values are data, not commands. Traverse the actual
     * JSON term graph without interpreting arbitrary object keys as actions. */
    private static boolean collectQueryVariables(Object value,java.util.LinkedHashMap<String,Integer> variables){
        java.util.ArrayDeque<Object> pending=new java.util.ArrayDeque<>();
        if(value==null)return false;pending.push(value);
        java.util.Set<Object> containers=java.util.Collections.newSetFromMap(new java.util.IdentityHashMap<>());
        while(!pending.isEmpty()){
            Object term=pending.pop();String variable=queryVariable(term);
            if(variable!=null){variables.putIfAbsent(variable,variables.size()+1);continue;}
            if(term instanceof JSONObject object){
                if(object.length()==1&&object.has("var")||!containers.add(object))return false;
                java.util.ArrayList<String> keys=new java.util.ArrayList<>();object.keys().forEachRemaining(keys::add);keys.sort(java.util.Collections.reverseOrder());
                for(String key:keys){Object child=object.opt(key);if(child==null)return false;pending.push(child);}
            }else if(term instanceof JSONArray array){
                if(!containers.add(array))return false;
                for(int i=array.length()-1;i>=0;i--){Object child=array.opt(i);if(child==null)return false;pending.push(child);}
            }else if(term!=JSONObject.NULL&&!(term instanceof String||term instanceof Boolean||term instanceof Number))return false;
        }
        return true;
    }
    private static boolean queryLiteral(Object value){
        java.util.LinkedHashMap<String,Integer> variables=new java.util.LinkedHashMap<>();
        return collectQueryVariables(value,variables)&&variables.isEmpty();
    }
    private record TermPair(Object expected,Object actual){}
    private static boolean matchesQueryTerm(Object wanted,Object found,JSONObject binding,boolean allowVariables){
        java.util.ArrayDeque<TermPair> pending=new java.util.ArrayDeque<>();pending.push(new TermPair(wanted,found));
        while(!pending.isEmpty()){
            TermPair pair=pending.pop();Object term=pair.expected(),actual=pair.actual();
            if(term==null||actual==null)return false;
            String var=allowVariables?queryVariable(term):null;
            if(var!=null){
                if(binding==null){if(!var.equals(queryVariable(actual)))return false;}
                else{
                    Object value=binding.opt(var);
                    if(!queryLiteral(value)||!matchesQueryTerm(value,actual,null,false))return false;
                }
            }else if(term instanceof JSONObject object){
                if(object.length()==1&&object.has("var")||!(actual instanceof JSONObject observed)||object.length()!=observed.length())return false;
                for(java.util.Iterator<String> keys=object.keys();keys.hasNext();){String key=keys.next();if(!observed.has(key))return false;pending.push(new TermPair(object.opt(key),observed.opt(key)));}
            }else if(term instanceof JSONArray array){
                if(!(actual instanceof JSONArray observed)||array.length()!=observed.length())return false;
                for(int i=0;i<array.length();i++)pending.push(new TermPair(array.opt(i),observed.opt(i)));
            }else if(term==JSONObject.NULL){if(actual!=JSONObject.NULL)return false;}
            else if(!(term instanceof String||term instanceof Boolean||term instanceof Number)||!term.equals(actual))return false;
        }
        return true;
    }
    private record QueryRender(Object value,boolean literal){}
    private static String queryTermText(Object value,java.util.LinkedHashMap<String,Integer> labels){
        java.util.ArrayDeque<QueryRender> pending=new java.util.ArrayDeque<>();
        pending.push(new QueryRender(value,false));StringBuilder text=new StringBuilder();
        while(!pending.isEmpty()){
            QueryRender part=pending.pop();Object term=part.value();
            if(part.literal()){text.append(term);continue;}
            String variable=queryVariable(term);
            if(variable!=null){text.append(labels.size()==1?"the value":valueLabel(labels.get(variable)));continue;}
            if(term instanceof JSONArray array){
                text.append('[');pending.push(new QueryRender("]",true));
                for(int i=array.length()-1;i>=0;i--){
                    pending.push(new QueryRender(array.opt(i),false));if(i>0)pending.push(new QueryRender(", ",true));
                }
            }else if(term instanceof JSONObject object){
                text.append('{');pending.push(new QueryRender("}",true));
                java.util.ArrayList<String> keys=new java.util.ArrayList<>();object.keys().forEachRemaining(keys::add);java.util.Collections.sort(keys);
                for(int i=keys.size()-1;i>=0;i--){String key=keys.get(i);
                    pending.push(new QueryRender(object.opt(key),false));pending.push(new QueryRender(": ",true));
                    pending.push(new QueryRender(quoted(key),true));if(i>0)pending.push(new QueryRender(", ",true));
                }
            }else text.append(term instanceof String literal?"“"+term(literal)+"”":String.valueOf(term));
        }
        return text.toString();
    }
    private static String valueLabel(int number){return "value "+number;}
    private static InterpretedQuestion interpretedQuestion(JSONObject meaning){
        JSONArray atoms=meaning.optJSONArray("atoms");
        if(atoms==null||atoms.length()==0)return null;
        java.util.LinkedHashMap<String,Integer> values=new java.util.LinkedHashMap<>();
        for(int i=0;i<atoms.length();i++){
            JSONObject atom=atoms.optJSONObject(i);
            if(atom==null||!(atom.opt("predicate") instanceof String relation)||relation.isBlank()||
                !(atom.opt("negative") instanceof Boolean))return null;
            JSONArray args=queryArguments(atom);
            if(args==null)return null;
            for(int j=0;j<args.length();j++){
                Object value=args.opt(j);
                if(!collectQueryVariables(value,values))return null;
            }
        }
        StringBuilder text=new StringBuilder(values.isEmpty()?
            "I read it as asking whether these conditions hold:":
            values.size()==1?"I read it as looking for one value that meets these conditions:":
            "I read it as looking for values that meet these conditions together:");
        for(int i=0;i<atoms.length();i++){
            JSONObject atom=atoms.optJSONObject(i);
            JSONArray args=queryArguments(atom);
            java.util.StringJoiner parties=new java.util.StringJoiner(", ");
            for(int j=0;j<args.length();j++){
                Object value=args.opt(j);
                parties.add(queryTermText(value,values));
            }
            text.append("\n• “").append(term(atom.optString("predicate"))).append("”")
                .append(atom.optBoolean("negative")?" does not hold":" holds");
            if(parties.length()>0)text.append(" for ").append(parties);
            text.append('.');
        }
        java.util.LinkedHashSet<String> excluded=new java.util.LinkedHashSet<>();
        if(meaning.has("excludedBinding")){
            Object raw=meaning.opt("excludedBinding");
            if(raw instanceof String name&&!name.isBlank())excluded.add(name);
            else if(raw instanceof JSONArray terms&&terms.length()>0){
                for(int i=0;i<terms.length();i++)if(!(terms.opt(i) instanceof String name)||name.isBlank()||!excluded.add(name))return null;
            }else return null;
            if(values.size()!=1||atoms.length()!=1)return null;
            java.util.StringJoiner omitted=new java.util.StringJoiner(", ");
            for(String value:excluded)omitted.add("“"+term(value)+"”");
            text.append("\nExcluding ").append(omitted).append('.');
        }
        return new InterpretedQuestion(text.toString(),values,java.util.Set.copyOf(excluded));
    }
    // A native candidate can only show a conditional result for the same
    // directed conditions and shared values the reader sees above.
    private static boolean matchesInterpretedAtom(JSONObject shown,JSONObject actual,JSONObject binding){
        if(shown==null||actual==null||!java.util.Objects.equals(shown.opt("predicate"),actual.opt("predicate"))||
                !java.util.Objects.equals(shown.opt("negative"),actual.opt("negative")))return false;
        JSONArray wanted=queryArguments(shown),found=queryArguments(actual);
        if(wanted==null||found==null||wanted.length()!=found.length())return false;
        for(int i=0;i<wanted.length();i++){
            if(!matchesQueryTerm(wanted.opt(i),found.opt(i),binding,true))return false;
        }
        return true;
    }
    /** A source-disjoint pattern is a suggestion, not a grounded answer. */
    private static String verifiedAnalogicalHypothesis(JSONObject result,JSONObject answers){
        if(!INTERACTION.equals(result.opt("schema"))||!Boolean.FALSE.equals(result.opt("objectiveComplete"))||
                !"unknown".equals(answers.opt("status"))||!Boolean.FALSE.equals(answers.opt("hypothesesAreFacts")))return null;
        JSONObject h=answers.optJSONObject("analogicalHypothesis"),grounding=result.optJSONObject("grounding"),meaning=result.optJSONObject("meaning");
        if(h==null||grounding==null||meaning==null||!"query".equals(meaning.opt("act"))||
                !"asterion.control.analogical-hypothesis/1".equals(h.opt("schema"))||!Boolean.TRUE.equals(h.opt("nativeConstructed"))||
                !Boolean.TRUE.equals(h.opt("sourceDisjoint"))||!Boolean.TRUE.equals(h.opt("heldInputDisjoint"))||
                !Boolean.FALSE.equals(h.opt("established"))||!Boolean.FALSE.equals(h.opt("canonicalWrite"))||
                !Boolean.FALSE.equals(h.opt("externalEffectsAuthorized"))||h.optInt("fitComponents")<2||h.optInt("validationComponents")<1||
                h.optString("utteranceSource").isBlank()||!h.optString("utteranceSource").equals(grounding.optString("utteranceSource")))return null;
        JSONArray original=meaning.optJSONArray("atoms"),fit=h.optJSONArray("fitSourceRoots"),held=h.optJSONArray("validationSourceRoots"),review=h.optJSONArray("validation"),replay=h.optJSONArray("fitReplay");
        JSONObject bindings=h.optJSONObject("bindings"),query=h.optJSONObject("query"),proposal=h.optJSONObject("proposal");
        if(original==null||original.length()!=1||bindings==null||bindings.length()==0||fit==null||fit.length()==0||held==null||held.length()==0||
                review==null||review.length()==0||replay==null||replay.length()<2||
                !matchesInterpretedAtom(original.optJSONObject(0),query,null)||!matchesInterpretedAtom(query,proposal,bindings))return null;
        java.util.HashSet<String> roots=new java.util.HashSet<>();
        for(int i=0;i<fit.length();i++){String root=fit.optString(i);if(root.isBlank()||!roots.add(root))return null;}
        for(int i=0;i<held.length();i++){String root=held.optString(i);if(root.isBlank()||!roots.add(root))return null;}
        for(JSONArray checks:new JSONArray[]{replay,review})for(int i=0;i<checks.length();i++){
            JSONObject row=checks.optJSONObject(i);if(row==null||!Boolean.TRUE.equals(row.opt("passed"))||!Boolean.TRUE.equals(row.opt("determinate")))return null;
        }
        java.util.StringJoiner values=new java.util.StringJoiner(", ");
        for(java.util.Iterator<String> it=bindings.keys();it.hasNext();){Object value=bindings.opt(it.next());if(!queryLiteral(value))return null;values.add(value instanceof String literal?"“"+term(literal)+"”":value.toString());}
        return inertAnswer("One possible answer is "+values+". A pattern derived from separate source examples also matched "+review.length()+" other source observations, but it does not establish this answer.");
    }
    /** A typed native evidence-gap receipt, never a marker parsed from document or image text. */
    static String nativeResearchQuery(JSONObject result){
        if(result==null)return null;String existing=verifiedResearchGap(result,result.optJSONObject("answers"));if(existing!=null)return existing;
        JSONObject b=verifiedConceptualInvestigation(result);if(b==null)return null;JSONArray rows=b.optJSONArray("actualUnansweredTypedInquiries");if(rows==null||rows.length()==0)return null;
        JSONObject first=rows.optJSONObject(0);if(first==null||!Boolean.FALSE.equals(first.opt("answerEstablished"))||!Boolean.FALSE.equals(first.opt("publicDisclosureAuthorized")))return null;
        try{return AssistantResearchPlan.query(first.optString("proposedOriginalResearchQuestion"));}catch(IllegalArgumentException invalid){return null;}
    }
    private static JSONObject verifiedConceptualInvestigation(JSONObject result){
        if(result==null||!INTERACTION.equals(result.opt("schema"))||!Boolean.FALSE.equals(result.opt("objectiveComplete")))return null;
        JSONObject answers=result.optJSONObject("answers"),grounding=result.optJSONObject("grounding"),p=answers==null?null:answers.optJSONObject("actualSharedConceptualInvestigation"),b=p==null?null:p.optJSONObject("body");
        if(b==null||grounding==null||!"asterion.control.source-bound-native-conceptual-investigation/1".equals(b.opt("schema"))||
            !b.optString("originalObjectiveDigest").matches("[a-f0-9]{64}")||!b.optString("actualAcceptedMeaningProjectionDigest").matches("[a-f0-9]{64}")||
            !grounding.optString("utteranceSource").equals(b.optString("originalOwnerSource"))||!Boolean.FALSE.equals(b.opt("sourceTruthEstablished"))||!Boolean.FALSE.equals(b.opt("externalEffectsAuthorized"))||
            !Boolean.FALSE.equals(grounding.opt("worldEffectsExecuted")))return null;
        if(!java.util.Set.of("unknown","planning-evidence-required","ordinary-original-source-goal-discovery").contains(answers.optString("status"))&&!"unresolved".equals(result.opt("state")))return null;
        try{return ControlCognitiveTasks.requestSha256(b).equals(p.optString("digest"))?b:null;}catch(Exception invalid){return null;}
    }
    /** Native, exactly verified unestablished read-only question. This may
     * request existing local project evidence, not execution or external fetch. */
    static String nativeLocalEvidenceGapQuery(JSONObject result){
        JSONObject meaning=result==null?null:result.optJSONObject("meaning"),answers=result==null?null:result.optJSONObject("answers");
        if(meaning==null||answers==null||!"query".equals(meaning.opt("act"))||
            !"unknown".equals(answers.opt("status"))||!Boolean.FALSE.equals(result.opt("externalEffectsAuthorized")))return null;
        return verifiedResearchGap(result,answers);
    }
    static String nativeResearchQuestionSha256(JSONObject result){
        if(nativeResearchQuery(result)==null)return "";
        JSONObject answers=result.optJSONObject("answers"),gap=answers==null?null:answers.optJSONObject("evidenceGap");
        JSONObject scope=gap==null?null:gap.optJSONObject("candidateObservationScope"),interpretation=scope==null?null:scope.optJSONObject("contextualInterpretation");
        if(interpretation!=null)return interpretation.optString("originalQuestionTextSha256","");
        JSONObject investigation=verifiedConceptualInvestigation(result);return investigation==null?"":investigation.optString("originalObjectiveDigest","");
    }
    private static boolean ownerContinuedGoal(JSONObject result,String original,Object current){
        JSONObject meaning=result.optJSONObject("meaning"),receipt=meaning==null?null:meaning.optJSONObject("goalInputContinuation");
        if(receipt==null||!"asterion.control.owner-goal-input/1".equals(receipt.opt("schema"))||
            !original.equals(receipt.opt("originalSource"))||!java.util.Objects.equals(current,receipt.opt("ownerValueSource"))||
            !Boolean.TRUE.equals(receipt.opt("observationEstablished"))||!Boolean.FALSE.equals(receipt.opt("externalEffectsAuthorized")))return false;
        JSONArray roots=receipt.optJSONArray("sourceDependencies");boolean earlier=false,latest=false;
        for(int i=0;roots!=null&&i<roots.length();i++){earlier|=original.equals(roots.opt(i));latest|=java.util.Objects.equals(current,roots.opt(i));}
        return earlier&&latest;
    }
    private static String reviewedLocalWorkResults(JSONObject result,JSONObject answers){
        if(!INTERACTION.equals(result.opt("schema"))||!"answered".equals(result.opt("state"))||
            !Boolean.FALSE.equals(result.opt("objectiveComplete"))||answers==null||
            !Boolean.FALSE.equals(answers.opt("originalGoalEstablished"))||!Boolean.FALSE.equals(answers.opt("publicationAuthorized"))||
            !Boolean.FALSE.equals(answers.opt("externalEffectsAuthorized"))||!Boolean.FALSE.equals(answers.opt("newWorkAuthorized")))return null;
        JSONArray groups=answers.optJSONArray("objectives"),evidence=answers.optJSONArray("sourceEvidence");
        if(groups==null||groups.length()==0||evidence==null)return null;
        java.util.HashSet<String> roots=new java.util.HashSet<>();for(int i=0;i<evidence.length();i++)if(evidence.opt(i) instanceof String root)roots.add(root);else return null;
        java.util.HashSet<String> seen=new java.util.HashSet<>();
        StringBuilder text=new StringBuilder("Observed local engineering Work (not a production release):");
        for(int i=0;i<groups.length();i++){
            JSONObject group=groups.optJSONObject(i);JSONArray receipts=group==null?null:group.optJSONArray("receipts");
            if(group==null||group.optString("originalGoalSource").isBlank()||receipts==null||receipts.length()==0)return null;
            for(int j=0;j<receipts.length();j++){
                JSONObject receipt=receipts.optJSONObject(j);if(receipt==null)return null;
                String root=receipt.optString("sourceRoot"),snapshot=receipt.optString("snapshotDigest");
                JSONArray rows=receipt.optJSONArray("observations");
                if(!roots.contains(root)||!seen.add(root)||!snapshot.matches("[a-f0-9]{64}")||rows==null)return null;
                String title="Snapshot "+snapshot.substring(0,8),state="";java.util.ArrayList<String> details=new java.util.ArrayList<>();
                for(int k=0;k<rows.length();k++){
                    JSONObject row=rows.optJSONObject(k),atom=row==null?null:row.optJSONObject("atom");JSONArray args=atom==null?null:atom.optJSONArray("arguments");
                    if(row==null||!root.equals(row.opt("sourceRoot"))||!"observed".equals(row.opt("epistemic"))||atom==null||
                        !Boolean.FALSE.equals(atom.opt("negative"))||args==null||args.length()<2||!root.equals(args.opt(0))||!atom.optString("predicate").startsWith("work_"))return null;
                    String predicate=atom.optString("predicate");
                    if("work_repository_snapshot".equals(predicate)&&args.length()==4&&snapshot.equals(args.opt(3)))title=term(String.valueOf(args.opt(1)))+" @ "+term(String.valueOf(args.opt(2)));
                    else if("work_reported_state".equals(predicate)&&args.opt(1) instanceof String value)state=term(value.replace('-',' '));
                    else if("work_maintenance_entries_assessed".equals(predicate)&&args.opt(1) instanceof Number count)details.add(count+" entries assessed");
                    else if("work_maintenance_assessed_proposals".equals(predicate)&&args.opt(1) instanceof Number count)details.add(count+" assessed repair proposals");
                    else if("work_declared_cases_passed".equals(predicate)&&args.opt(1) instanceof Boolean passed)details.add(passed?"declared cases passed":"declared cases did not pass");
                    else if("work_native_computed_value".equals(predicate))details.add("computed value: "+render(args.opt(1),1000));
                    else if("work_publication_authorized".equals(predicate)&&!Boolean.FALSE.equals(args.opt(1)))return null;
                }
                if(state.isBlank())return null;
                text.append("\n• ").append(title).append(": ").append(state);
                if(!details.isEmpty())text.append("; ").append(String.join(", ",details));
            }
        }
        if(!seen.equals(roots))return null;
        return inertAnswer(text.append("\nNo new Work was queued, no source publication was authorized, and overall project completion remains unestablished.").toString());
    }
    static boolean verifiedObservedSelectedGoal(JSONObject result){
        if(result==null||!INTERACTION.equals(result.opt("schema"))||!"answered".equals(result.opt("state"))||
            !Boolean.TRUE.equals(result.opt("objectiveComplete")))return false;
        JSONObject grounding=result.optJSONObject("grounding"),answers=result.optJSONObject("answers");
        return grounding!=null&&Boolean.FALSE.equals(grounding.opt("worldEffectsExecuted"))&&answers!=null&&
            "observed-selected-goal".equals(answers.opt("status"))&&observedSelectedGoal(result,answers)!=null;
    }
    private static String observedSelectedGoal(JSONObject result,JSONObject answers){
        JSONObject meaning=result.optJSONObject("meaning"),context=result.optJSONObject("context");
        if(meaning==null||context==null||!"goal".equals(meaning.opt("act"))||meaning.optJSONObject("selectionReceipt")==null||
            !Boolean.TRUE.equals(answers.opt("selectedGoalOnly"))||!Boolean.TRUE.equals(answers.opt("closureComplete"))||
            !Boolean.FALSE.equals(answers.opt("newWorkAuthorized"))||!Boolean.FALSE.equals(answers.opt("externalEffectsAuthorized"))||
            !Boolean.FALSE.equals(answers.opt("overallProjectCompletionEstablished")))return null;
        try{
            JSONArray goals=meaning.getJSONArray("atoms"),rows=answers.getJSONArray("observations"),dependencies=context.getJSONArray("sourceDependencies");
            java.util.HashSet<String> roots=new java.util.HashSet<>(),expected=new java.util.HashSet<>(),seen=new java.util.HashSet<>();
            for(int i=0;i<dependencies.length();i++)roots.add(dependencies.getString(i));
            for(int i=0;i<goals.length();i++)expected.add(ControlCognitiveTasks.requestSha256(goals.getJSONObject(i)));
            StringBuilder message=new StringBuilder("Current reviewed results establish the selected objective:");
            for(int i=0;i<rows.length();i++){
                JSONObject row=rows.getJSONObject(i),atom=row.getJSONObject("atom");JSONArray sources=row.getJSONArray("sourceRoots");
                if(!"observed".equals(row.opt("epistemic"))||sources.length()==0||!seen.add(ControlCognitiveTasks.requestSha256(atom)))return null;
                for(int j=0;j<sources.length();j++)if(!roots.contains(sources.getString(j)))return null;
                String predicate=atom.getString("predicate");JSONArray args=atom.getJSONArray("arguments");
                if(Boolean.FALSE.equals(atom.opt("negative"))&&"local_work_reported_state".equals(predicate)&&args.length()==4&&args.opt(0) instanceof String snapshot&&snapshot.matches("[0-9a-f]{64}")){
                    JSONObject plan=new JSONObject().put("kind","local-work").put("capability",args.getString(1)).put("inputs",new JSONObject(args.getString(2)));
                    ControlReviewedLocalWork.Capability capability=ControlReviewedLocalWork.capability(plan);
                    if(capability==null)return null;
                    message.append("\n• ").append(capability.title()).append(" on snapshot ").append(snapshot.substring(0,8))
                        .append(": ").append(term(args.getString(3).replace('-',' ')));
                }else message.append("\n• ").append(Boolean.TRUE.equals(atom.opt("negative"))?"Not ":"").append(term(predicate.replace('_',' '))).append(": ").append(render(args,1000));
            }
            if(expected.isEmpty()||!expected.equals(seen))return null;
            return inertAnswer(message.append("\nNo new Work was queued, and overall project completion remains unestablished.").toString());
        }catch(Exception invalid){return null;}
    }
    /** Reuse one independently replayed native transition only as a review
     * proposal. Its selected repository and acquired Work witness stay fixed;
     * conditional source premises and empty plans cannot authorize Work. */
    static JSONObject plannedLocalWorkGoal(JSONObject result){
        if(result==null||!"awaiting-action".equals(result.opt("state"))||
            !Boolean.FALSE.equals(result.opt("externalEffectsAuthorized")))return null;
        JSONObject answers=result.optJSONObject("answers"),meaning=result.optJSONObject("meaning"),
            grounding=result.optJSONObject("grounding"),context=result.optJSONObject("context");
        if(verifiedPlanProposal(result,answers)==null||!"observed".equals(answers.opt("planningProjection"))||
            meaning==null||!"goal".equals(meaning.opt("act"))||grounding==null||context==null||
            !(grounding.opt("utteranceSource") instanceof String source)||!source.equals(meaning.opt("utteranceSource"))||
            !Boolean.FALSE.equals(grounding.opt("worldEffectsExecuted"))||
            !(context.opt("modelRevision") instanceof String revision)||revision.isBlank())return null;
        try{
            JSONObject nativePlan=result.getJSONObject("plan");
            JSONArray steps=nativePlan.getJSONArray("plan");if(steps.length()==0)return null;
            JSONObject step=steps.getJSONObject(0),action=step.optJSONObject("action");
            if(action==null||action.length()!=4||!"local-work".equals(action.opt("kind"))||
                !(action.opt("snapshotDigest") instanceof String snapshot)||!snapshot.matches("[0-9a-f]{64}")||
                !(action.opt("typedInputsJson") instanceof String encoded)||!(action.opt("capability") instanceof String capability))return null;
            JSONObject localPlan=new JSONObject().put("kind","local-work").put("capability",capability).put("inputs",new JSONObject(encoded));
            if(ControlReviewedLocalWork.capability(localPlan)==null)return null;
            java.util.HashSet<String> stepRoots=new java.util.HashSet<>(),dependencies=new java.util.HashSet<>();
            JSONArray roots=step.getJSONArray("sources"),contextRoots=context.getJSONArray("sourceDependencies"),pins=context.optJSONArray("reviewedTransitionPins");
            for(int i=0;i<roots.length();i++)stepRoots.add(roots.getString(i));
            for(int i=0;i<contextRoots.length();i++)dependencies.add(contextRoots.getString(i));
            boolean learned=false;for(int i=0;pins!=null&&i<pins.length();i++){
                String root=pins.getJSONObject(i).getString("sourceRoot");
                learned|=root.startsWith("reviewed-work:")&&stepRoots.contains(root)&&dependencies.contains(root);
            }
            if(!learned)return null;
            JSONArray premises=answers.getJSONObject("initialEvidence").getJSONArray("premisesConsidered");
            java.util.TreeSet<String> admissionRoots=new java.util.TreeSet<>();
            for(int i=0;i<premises.length();i++){
                JSONObject premise=premises.getJSONObject(i),atom=premise.getJSONObject("atom");
                JSONArray args=atom.getJSONArray("arguments");
                if(!Boolean.FALSE.equals(premise.opt("conditional"))||!Boolean.FALSE.equals(atom.opt("negative"))||
                    !"local_work_capability_admitted".equals(atom.opt("predicate"))||args.length()!=3||
                    !snapshot.equals(args.opt(0))||!capability.equals(args.opt(1))||!encoded.equals(args.opt(2)))continue;
                JSONArray sources=premise.getJSONArray("sources");for(int j=0;j<sources.length();j++){
                    String root=sources.getString(j);if(root.startsWith("reviewed-repository:")&&dependencies.contains(root))admissionRoots.add(root);
                }
            }
            if(admissionRoots.isEmpty())return null;
            java.util.TreeSet<String> referenceRoots=new java.util.TreeSet<>();
            JSONObject selection=meaning.optJSONObject("selectionReceipt");JSONArray bindings=selection==null?null:selection.optJSONArray("bindings");
            for(int i=0;bindings!=null&&i<bindings.length();i++){
                JSONArray selected=bindings.getJSONObject(i).getJSONArray("sources");
                for(int j=0;j<selected.length();j++){
                    String root=selected.getString(j);if(!dependencies.contains(root))return null;
                    referenceRoots.add(root);
                }
            }
            JSONObject objective=new JSONObject().put("schema","asterion.control.reviewed-local-work/1").put("plan",localPlan)
                .put("sourceRoot",source).put("modelRevision",revision).put("externalEffectsAuthorized",false)
                .put("snapshotDigest",snapshot).put("admissionRoots",new JSONArray(admissionRoots))
                .put("referenceSourceRoots",new JSONArray(referenceRoots)).put("originalGoalAtoms",new JSONArray(meaning.getJSONArray("atoms").toString()))
                .put("nativePlanDigest",ControlCognitiveTasks.requestSha256(nativePlan));
            JSONObject modelPin=null;
            if(context.opt("reviewedNativeModelTaskId") instanceof String task&&context.opt("reviewedNativeModelResultDigest") instanceof String digest&&
                ControlTaskIdentity.valid(task)&&digest.matches("[0-9a-f]{64}")){
                modelPin=new JSONObject().put("taskId",task).put("resultDigest",digest).put("revision",revision);
                objective.put("reviewedModelPin",modelPin);
            }
            JSONObject continuation=meaning.optJSONObject("originalGoalContinuation");
            if(continuation!=null&&Boolean.FALSE.equals(continuation.opt("externalEffectsAuthorized"))&&revision.equals(continuation.opt("modelRevision"))&&
                continuation.opt("originalGoalSource") instanceof String origin&&origin.matches("transient:[0-9a-f]{64}")&&
                ControlCognitiveTasks.requestSha256(new JSONObject().put("atoms",continuation.getJSONArray("originalGoalAtoms"))).equals(
                    ControlCognitiveTasks.requestSha256(new JSONObject().put("atoms",meaning.getJSONArray("atoms"))))&&
                ControlCognitiveTasks.requestSha256(new JSONObject().put("roots",continuation.getJSONArray("referenceSourceRoots"))).equals(
                    ControlCognitiveTasks.requestSha256(new JSONObject().put("roots",new JSONArray(referenceRoots))))&&
                ControlCognitiveTasks.requestSha256(new JSONObject().put("pin",continuation.opt("reviewedModelPin"))).equals(
                    ControlCognitiveTasks.requestSha256(new JSONObject().put("pin",modelPin==null?JSONObject.NULL:modelPin)))){
                JSONArray workRoots=continuation.getJSONArray("reviewedWorkSourceRoots");boolean backed=workRoots.length()>0;
                for(int i=0;i<workRoots.length();i++){
                    String root=workRoots.getString(i);backed&=root.startsWith("reviewed-work:")&&dependencies.contains(root);
                }
                if(backed)objective.put("originalGoalSource",origin);
            }
            return objective;
        }catch(Exception invalid){return null;}
    }
    /** Recheck the exact native entry-binding witnesses before offering
     * an engineering request. The source root remains a current lease, and
     * the resolved selector cannot silently target an equivalent other repo. */
    private static JSONObject checkedEntrySelectorBinding(JSONObject meaning,JSONObject context,JSONObject plan)throws Exception{
        JSONObject binding=meaning.optJSONObject("entrySelectorBinding");if(binding==null)return null;
        String root=binding.optString("sourceRoot"),snapshot=binding.optString("snapshotDigest"),entity=binding.optString("entryEntity");
        JSONObject selector=binding.optJSONObject("selector"),inputs=plan.optJSONObject("inputs");
        if(!"asterion.control.entry-selector-binding/1".equals(binding.opt("schema"))||
            !Boolean.FALSE.equals(binding.opt("worldEffectsAuthorized"))||!root.matches("reviewed-repository:[0-9a-f]{64}")||
            !snapshot.matches("[0-9a-f]{64}")||!entity.startsWith(root+":entry:")||selector==null||inputs==null||
            !(binding.opt("originalLabel") instanceof String label)||label.isBlank()||
            !ControlCognitiveTasks.requestSha256(selector).equals(ControlCognitiveTasks.requestSha256(inputs.getJSONObject("entry"))))
            throw new SecurityException("native_entry_selector_binding");
        JSONArray dependencies=context.getJSONArray("sourceDependencies");boolean admitted=false;
        for(int i=0;i<dependencies.length();i++)admitted|=root.equals(dependencies.opt(i));
        if(!admitted)throw new SecurityException("native_entry_selector_source_missing");
        JSONArray facts=context.getJSONObject("knowledge").getJSONArray("bases");boolean alias=false,select=false,snap=false;
        for(int i=0;i<facts.length();i++){
            JSONObject fact=facts.getJSONObject(i),atom=fact.optJSONObject("atom");JSONArray sources=fact.optJSONArray("sources");
            if(atom==null||!"observed".equals(fact.opt("epistemic"))||!Boolean.FALSE.equals(atom.opt("negative"))||
                sources==null||sources.length()!=1||!root.equals(sources.opt(0)))continue;
            JSONArray args=atom.optJSONArray("arguments");if(args==null||args.length()!=2)continue;
            if(binding.optString("aliasFactId").equals(fact.opt("id"))&&"alias_of".equals(atom.opt("predicate"))&&
                label.equals(args.opt(0))&&entity.equals(args.opt(1)))alias=true;
            if(binding.optString("selectorFactId").equals(fact.opt("id"))&&"entry_selector".equals(atom.opt("predicate"))&&
                entity.equals(args.opt(0))&&args.optJSONObject(1)!=null&&
                ControlCognitiveTasks.requestSha256(selector).equals(ControlCognitiveTasks.requestSha256(args.getJSONObject(1))))select=true;
            if(binding.optString("snapshotFactId").equals(fact.opt("id"))&&"snapshot_entry".equals(atom.opt("predicate"))&&
                ("repository-snapshot:"+snapshot).equals(args.opt(0))&&entity.equals(args.opt(1)))snap=true;
        }
        if(!alias||!select||!snap)throw new SecurityException("native_entry_selector_witness_changed");
        return new JSONObject(binding.toString());
    }
    static JSONObject nativeLocalWorkGoal(JSONObject result){
        if(result!=null&&result.optJSONObject("reviewedPlannedLocalWork")!=null){
            JSONObject exact=plannedLocalWorkGoal(result);
            try{return exact!=null&&ControlCognitiveTasks.requestSha256(exact).equals(
                ControlCognitiveTasks.requestSha256(result.getJSONObject("reviewedPlannedLocalWork")))?exact:null;}catch(Exception invalid){return null;}
        }
        if(result==null||!INTERACTION.equals(result.opt("schema"))||!"awaiting-action".equals(result.opt("state"))||
            !Boolean.FALSE.equals(result.opt("objectiveComplete"))||!Boolean.FALSE.equals(result.opt("externalEffectsAuthorized"))||
            !Boolean.TRUE.equals(result.opt("reviewedOwnerWorkProposal")))return null;
        JSONObject plan=result.optJSONObject("plan"),meaning=result.optJSONObject("meaning"),grounding=result.optJSONObject("grounding"),context=result.optJSONObject("context"),answers=result.optJSONObject("answers");
        if(ControlReviewedLocalWork.capability(plan)==null||meaning==null||grounding==null||context==null||answers==null||
            !"reviewable-local-work".equals(answers.opt("status"))||!"invoke".equals(meaning.opt("act"))||
            !Boolean.FALSE.equals(grounding.opt("worldEffectsExecuted"))||!(meaning.opt("utteranceSource") instanceof String source)||
            !source.equals(grounding.opt("utteranceSource"))||!(context.opt("modelRevision") instanceof String revision)||revision.isBlank())return null;
        try{
            if(!ControlCognitiveTasks.requestSha256(plan).equals(ControlCognitiveTasks.requestSha256(meaning.getJSONObject("arguments"))))return null;
            JSONObject objective=new JSONObject().put("schema","asterion.control.reviewed-local-work/1").put("plan",new JSONObject(plan.toString()))
                .put("sourceRoot",source).put("modelRevision",revision).put("externalEffectsAuthorized",false);
            JSONObject binding=checkedEntrySelectorBinding(meaning,context,plan);
            if(binding!=null)objective.put("entrySelectorBinding",binding).put("snapshotDigest",binding.getString("snapshotDigest"))
                .put("referenceSourceRoots",new JSONArray().put(binding.getString("sourceRoot")));
            return objective;
        }catch(Exception invalid){return null;}
    }
    static JSONObject nativeMechanismAcquisitionGoal(JSONObject result){
        if(!nativeMechanismAcquisitionNeeded(result))return null;
        JSONObject meaning=result.optJSONObject("meaning"),context=result.optJSONObject("context");
        if(meaning==null||context==null||!"discover-composition".equals(meaning.opt("act"))||
            meaning.optJSONArray("inputs")==null||!(context.opt("modelRevision") instanceof String revision)||revision.isBlank())return null;
        try{
            JSONObject objective=new JSONObject();
            for(String field:new String[]{"inputs","target","targets","criterion","criteria"})
                if(meaning.has(field))objective.put(field,meaning.get(field));
            return new JSONObject().put("schema","asterion.control.reviewed-goal-replay-request/1").put("predecessorRevision",revision)
                .put("sourceRoot",result.getJSONObject("answers").getJSONObject("acquisitionObjective").getString("sourceRoot"))
                .put("objective",new JSONObject(objective.toString()));
        }catch(Exception invalid){return null;}
    }
    static boolean nativeMechanismAcquisitionNeeded(JSONObject result){
        if(result==null||!INTERACTION.equals(result.opt("schema"))||!"unresolved".equals(result.opt("state"))||
            !"blocked".equals(result.opt("phase"))||!Boolean.FALSE.equals(result.opt("objectiveComplete")))return false;
        JSONObject answers=result.optJSONObject("answers"),blocker=result.optJSONObject("blocker"),grounding=result.optJSONObject("grounding");
        JSONObject need=answers==null?null:answers.optJSONObject("acquisitionObjective");
        JSONArray typed=need==null?null:need.optJSONArray("typedArgumentNeeds");
        return answers!=null&&blocker!=null&&grounding!=null&&need!=null&&typed!=null&&typed.length()==0&&
            "operational-goal-evidence".equals(blocker.opt("kind"))&&"operational-goal-evidence-required".equals(answers.opt("status"))&&
            "asterion.control.grounded-goal-acquisition/1".equals(need.opt("schema"))&&
            "more-mechanisms-or-evidence-required".equals(need.opt("state"))&&Boolean.TRUE.equals(need.opt("exhaustedCurrentAcquiredMechanisms"))&&
            Boolean.FALSE.equals(need.opt("unrestrictedImpossibilityEstablished"))&&Boolean.FALSE.equals(need.opt("observationEstablished"))&&
            Boolean.FALSE.equals(need.opt("externalEffectsAuthorized"))&&Boolean.FALSE.equals(answers.opt("externalEffectsAuthorized"))&&
            Boolean.FALSE.equals(grounding.opt("worldEffectsExecuted"))&&need.opt("sourceRoot") instanceof String source&&!source.isBlank()&&
            (source.equals(grounding.opt("utteranceSource"))||ownerContinuedGoal(result,source,grounding.opt("utteranceSource")));
    }
    /** The native gap must refer to an actual requirement in a completed
     * regressed source plan, never to an arbitrary proposed search string. */
    private static boolean verifiedPlanningGap(JSONObject result,JSONObject answers){
        if(answers==null||!"planning-evidence-required".equals(answers.opt("status"))||
            !Boolean.FALSE.equals(answers.opt("hypothesesAreFacts"))||!Boolean.FALSE.equals(answers.opt("externalEffectsAuthorized"))||
            !INTERACTION.equals(result.opt("schema"))||!"unresolved".equals(result.opt("state"))||
            !Boolean.FALSE.equals(result.opt("objectiveComplete")))return false;
        JSONObject gap=answers.optJSONObject("evidenceGap"),plans=result.optJSONObject("capabilityPlans"),grounding=result.optJSONObject("grounding");
        if(gap==null||plans==null||grounding==null||!"asterion.control.planning-evidence-gap/1".equals(gap.opt("schema"))||
            !"evidence-required".equals(gap.opt("state"))||!Boolean.FALSE.equals(gap.opt("observationEstablished"))||
            !Boolean.FALSE.equals(gap.opt("sourceTruthEstablished"))||!Boolean.FALSE.equals(gap.opt("externalEffectsAuthorized"))||
            !Boolean.FALSE.equals(grounding.opt("worldEffectsExecuted"))||!(gap.opt("utteranceSource") instanceof String source)||source.isBlank()||!source.equals(grounding.opt("utteranceSource"))||
            !"requirements-regressed".equals(plans.opt("state"))||!Boolean.TRUE.equals(plans.opt("complete"))||!Boolean.FALSE.equals(plans.opt("hostAuthorityGranted")))return false;
        JSONObject scope=gap.optJSONObject("candidateObservationScope"),atom=gap.optJSONObject("candidateObservation");
        JSONArray alternatives=plans.optJSONArray("alternatives");if(scope==null||atom==null||!scalarAtom(atom)||alternatives==null)return false;
        JSONObject alternative=alternatives.optJSONObject(scope.optInt("alternativeIndex",-1));
        JSONArray needs=alternative==null?null:alternative.optJSONArray("requirements");
        JSONObject need=needs==null?null:needs.optJSONObject(scope.optInt("requirementIndex",-1));
        if(need==null||need.optJSONObject("atom")==null||!Boolean.TRUE.equals(alternative.opt("evidenceRequired"))||
            !Boolean.FALSE.equals(alternative.opt("hostAuthorityGranted"))||!Boolean.FALSE.equals(alternative.opt("hypothesesAreFacts"))||
            !java.util.Objects.equals(scope.opt("requirementKind"),need.opt("kind")))return false;
        try{return ControlCognitiveTasks.requestSha256(atom).equals(ControlCognitiveTasks.requestSha256(need.getJSONObject("atom")));}catch(Exception invalid){return false;}
    }
    static JSONObject nativeLocalCapabilityPrerequisite(JSONObject result){
        JSONObject answers=result==null?null:result.optJSONObject("answers");
        if(result==null||!verifiedPlanningGap(result,answers))return null;
        JSONObject gap=answers.optJSONObject("evidenceGap"),scope=gap.optJSONObject("candidateObservationScope"),atom=gap.optJSONObject("candidateObservation");
        if(!"observe-precondition".equals(scope.opt("requirementKind"))||!"local_work_capability_admitted".equals(atom.opt("predicate"))||
            !Boolean.FALSE.equals(atom.opt("negative")))return null;
        try{
            JSONArray args=atom.getJSONArray("arguments");
            if(args.length()!=3||!(args.opt(0) instanceof String snapshot)||!snapshot.matches("[0-9a-f]{64}")||
                !(args.opt(1) instanceof String capability)||!(args.opt(2) instanceof String encoded))return null;
            JSONObject plan=new JSONObject().put("kind","local-work").put("capability",capability).put("inputs",new JSONObject(encoded));
            if(ControlReviewedLocalWork.capability(plan)==null||result.optJSONObject("meaning")==null||
                !ControlCognitiveTasks.requestSha256(new JSONObject().put("atoms",gap.getJSONArray("originalGoal"))).equals(
                    ControlCognitiveTasks.requestSha256(new JSONObject().put("atoms",result.getJSONObject("meaning").getJSONArray("atoms")))))return null;
            return new JSONObject().put("snapshotDigest",snapshot).put("plan",plan).put("typedInputsJson",encoded)
                .put("utteranceSource",gap.getString("utteranceSource")).put("originalGoal",gap.getJSONArray("originalGoal"))
                .put("transitionSources",scope.getJSONArray("transitionSources")).put("atom",atom);
        }catch(Exception invalid){return null;}
    }
    private static String verifiedResearchGap(JSONObject result,JSONObject answers){
        if(nativeLocalCapabilityPrerequisite(result)!=null)return null;
        if(answers==null||!Boolean.FALSE.equals(answers.opt("hypothesesAreFacts"))||
            !INTERACTION.equals(result.opt("schema"))||!Boolean.FALSE.equals(result.opt("objectiveComplete")))return null;
        boolean planning="planning-evidence-required".equals(answers.opt("status"));
        if(planning?!verifiedPlanningGap(result,answers):!"unknown".equals(answers.opt("status")))return null;
        JSONObject gap=answers.optJSONObject("evidenceGap"),grounding=result.optJSONObject("grounding");
        JSONObject proposal=gap==null?null:gap.optJSONObject("externalSearchProposal");
        if(gap==null||grounding==null||proposal==null||!(planning?"asterion.control.planning-evidence-gap/1":"asterion.control.evidence-gap/1").equals(gap.opt("schema"))||
            !"evidence-required".equals(gap.opt("state"))||gap.optJSONObject("candidateObservation")==null||
            !Boolean.FALSE.equals(gap.opt("observationEstablished"))||!Boolean.FALSE.equals(gap.opt("sourceTruthEstablished"))||
            !Boolean.FALSE.equals(gap.opt("externalEffectsAuthorized"))||!Boolean.FALSE.equals(grounding.opt("worldEffectsExecuted"))||
            !Boolean.TRUE.equals(proposal.opt("requiresOwnerReview"))||!Boolean.FALSE.equals(proposal.opt("externalFetchPerformed"))||
            !(planning?"typed unresolved planning requirement":"typed unresolved semantic observation").equals(proposal.opt("derivedFrom")))return null;
        JSONObject contextual=result.optJSONObject("contextInterpretation");
        if(contextual!=null){
            JSONObject scope=gap.optJSONObject("candidateObservationScope"),proposed=proposal.optJSONObject("observationScope"),
                meaning=result.optJSONObject("meaning"),context=result.optJSONObject("context");
            JSONObject binding=scope==null?null:scope.optJSONObject("contextualInterpretation");
            if(meaning==null||context==null||proposed==null||binding==null||planning||
                !("owner-selected-contextual-reference".equals(contextual.opt("basis"))||"owner-confirmed-contextual-alias".equals(contextual.opt("basis")))||
                !"asterion.control.contextual-evidence-need/1".equals(binding.opt("schema"))||
                !Boolean.TRUE.equals(binding.opt("conditionalReading"))||!Boolean.FALSE.equals(binding.opt("lexicalMeaningAcquired"))||
                !binding.optString("originalQuestionTextSha256").matches("[0-9a-f]{64}")||
                !Boolean.FALSE.equals(contextual.opt("symbolicallyVerified"))||
                !grounding.optString("utteranceSource").equals(contextual.opt("utteranceSource")))return null;
            JSONArray roots=binding.optJSONArray("interpretationSourceRoots"),dependencies=context.optJSONArray("sourceDependencies"),
                original=meaning.optJSONArray("operandSources"),atoms=meaning.optJSONArray("atoms"),question=binding.optJSONArray("exactQuestionAtoms");
            if(roots==null||roots.length()==0||dependencies==null||original==null||atoms==null||question==null)return null;
            try{
                if(!ControlCognitiveTasks.requestSha256(scope).equals(ControlCognitiveTasks.requestSha256(proposed))||
                    !ControlCognitiveTasks.requestSha256(new JSONObject().put("roots",roots)).equals(ControlCognitiveTasks.requestSha256(new JSONObject().put("roots",original)))||
                    !ControlCognitiveTasks.requestSha256(new JSONObject().put("atoms",question)).equals(ControlCognitiveTasks.requestSha256(new JSONObject().put("atoms",atoms)))||
                    !ControlCognitiveTasks.requestSha256(new JSONObject().put("excluded",binding.opt("excludedBinding")==null?JSONObject.NULL:binding.opt("excludedBinding"))).equals(
                        ControlCognitiveTasks.requestSha256(new JSONObject().put("excluded",meaning.opt("excludedBinding")==null?JSONObject.NULL:meaning.opt("excludedBinding")))))return null;
                String candidate=ControlCognitiveTasks.requestSha256(gap.getJSONObject("candidateObservation"));
                boolean directlyRequested=false;
                for(int i=0;i<atoms.length();i++)directlyRequested|=candidate.equals(ControlCognitiveTasks.requestSha256(atoms.getJSONObject(i)));
                if(!directlyRequested)return null;
                java.util.HashSet<String> current=new java.util.HashSet<>();
                for(int i=0;i<dependencies.length();i++)current.add(dependencies.getString(i));
                for(int i=0;i<roots.length();i++)if(!current.contains(roots.getString(i)))return null;
                JSONObject clarified=meaning.optJSONObject("clarifiedBy");
                String originalQuestion=clarified==null?grounding.getString("utteranceSource"):clarified.getString("source");
                if(!originalQuestion.equals(binding.opt("originalQuestionSource"))||
                    clarified!=null&&!binding.optString("originalQuestionTextSha256").equals(clarified.opt("originalQuestionTextSha256")))return null;
            }catch(Exception invalid){return null;}
        }
        if(planning){
            JSONObject scope=gap.optJSONObject("candidateObservationScope"),proposed=proposal.optJSONObject("observationScope");
            if(scope==null||proposed==null||"state-change-or-reconciliation".equals(scope.opt("requirementKind")))return null;
            try{if(!ControlCognitiveTasks.requestSha256(scope).equals(ControlCognitiveTasks.requestSha256(proposed)))return null;}catch(Exception invalid){return null;}
        }
        String root=gap.optString("utteranceSource","");if(root.isBlank()||!root.equals(grounding.opt("utteranceSource"))||!root.equals(proposal.opt("utteranceSource")))return null;
        try{return AssistantResearchPlan.query(proposal.optString("query",""));}catch(IllegalArgumentException invalid){return null;}
    }
    private static String verifiedPlanProposal(JSONObject result,JSONObject answers){
        if(answers==null||!"plan-proposal".equals(answers.opt("status"))||!Boolean.TRUE.equals(answers.opt("symbolicallyVerified"))||
            !Boolean.FALSE.equals(answers.opt("externalEffectsAuthorized"))||!Boolean.FALSE.equals(answers.opt("predictedGoalIsObserved"))||
            !Boolean.FALSE.equals(result.opt("objectiveComplete"))||!INTERACTION.equals(result.opt("schema")))return null;
        JSONObject plan=result.optJSONObject("plan"),proof=plan==null?null:plan.optJSONObject("verification");
        if(plan==null||!"plan_found".equals(plan.opt("state"))||!Boolean.FALSE.equals(plan.opt("hostAuthorityGranted"))||proof==null||
            !Boolean.TRUE.equals(proof.opt("verified"))||!Boolean.FALSE.equals(proof.opt("executionObserved")))return null;
        JSONArray steps=plan.optJSONArray("plan");if(steps==null||proof.optInt("steps",-1)!=steps.length())return null;
        boolean conditional=Boolean.TRUE.equals(answers.opt("conditional"));
        StringBuilder text=new StringBuilder(conditional?"Conditional plan (independently replayed in the native model):":"Proposed plan (independently replayed in the native model):");
        for(int i=0;i<steps.length();i++){
            JSONObject row=steps.optJSONObject(i);if(row==null||!row.has("action")||row.optJSONArray("sources")==null)return null;
            Object action=row.opt("action");String description=action instanceof String?(String)action:String.valueOf(action);
            text.append('\n').append(i+1).append(". ").append(description);
        }
        if(steps.length()==0)text.append("\nThe supplied planning conditions already satisfy the goal.");
        if("source-conditional".equals(answers.opt("planningProjection")))text.append("\nThis route needs attributed source conditions that are not established observations.");
        if(conditional)text.append("\nThe source conditions or learned transitions may be incomplete.");
        text.append("\nNothing was executed; the actual outcome still needs authorized action and observation.");
        return inertAnswer(text.toString());
    }
    static boolean directReviewedInvocation(JSONObject owner,JSONObject result)throws Exception{
        if(!"awaiting-action".equals(result.opt("state"))||!Boolean.FALSE.equals(result.opt("objectiveComplete")))return false;
        JSONObject meaning=result.optJSONObject("meaning"),grounding=result.optJSONObject("grounding"),plan=result.optJSONObject("plan");
        if(meaning==null||grounding==null||plan==null||!"invoke".equals(meaning.opt("act"))||
            !Boolean.FALSE.equals(grounding.opt("worldEffectsExecuted"))||meaning.optJSONObject("arguments")==null)return false;
        String source=ControlNativeCognition.transientSourceIdentity(owner);
        return source.equals(grounding.opt("utteranceSource"))&&source.equals(meaning.opt("utteranceSource"))&&
            ControlCognitiveTasks.requestSha256(plan).equals(ControlCognitiveTasks.requestSha256(meaning.getJSONObject("arguments")));
    }
    static JSONObject exactActionProposal(JSONObject envelope){
        JSONObject result=ControlObjectiveOutcome.interaction(envelope);
        if(result==null||reviewableProposal(result,result.optJSONObject("answers"))==null)return null;
        ControlObjectiveOutcome.View outcome=ControlObjectiveOutcome.inspect(envelope);
        if(outcome.present()&&(!outcome.valid()||!outcome.awaitingAction()))return null;
        try{return new JSONObject(result.getJSONObject("answers").getJSONObject("action").toString());}catch(Exception malformed){return null;}
    }
    static JSONObject reviewedOwnerAction(JSONObject result){
        if(!Boolean.TRUE.equals(result.opt("reviewedOwnerActionProposal"))||!Boolean.FALSE.equals(result.opt("externalEffectsAuthorized")))return null;
        JSONObject answers=result.optJSONObject("answers");
        if(reviewableProposal(result,answers)==null)return null;
        try{return new JSONObject(answers.getJSONObject("action").toString());}catch(Exception invalid){return null;}
    }
    private static String reviewableProposal(JSONObject result,JSONObject answers){
        if(!INTERACTION.equals(result.opt("schema"))||!"awaiting-action".equals(result.opt("state"))
                ||!Boolean.FALSE.equals(result.opt("objectiveComplete"))
                ||!Boolean.TRUE.equals(result.opt("authorizationPending"))||!Boolean.FALSE.equals(result.opt("providerCompleted"))
                ||!Boolean.FALSE.equals(result.opt("worldEffectsExecuted"))||answers==null
                ||!(result.opt("answer") instanceof String text)||text.isBlank())return null;
        JSONObject action=answers.optJSONObject("action");
        if(action==null||!(action.opt("package") instanceof String app)||app.isBlank()
                ||!app.equals(result.opt("partnerPackage"))||!(action.opt("action") instanceof String name)||name.isBlank()
                ||!name.equals(result.opt("partnerAction"))||action.optJSONObject("payload")==null
                ||!(action.opt("expected_authority_revision") instanceof String revision)||!revision.matches("[a-f0-9]{64}"))return null;
        try{
            JSONObject shown=AssistantCapabilities.proposal(text);
            // The review UI consumes the fenced display copy. Only carry it
            // forward if it is exactly the same signed proposal as the receipt.
            return shown!=null&&ControlCognitiveTasks.requestSha256(action).equals(ControlCognitiveTasks.requestSha256(shown))?text:null;
        }catch(Exception invalid){return null;}
    }
    private static final Pattern ACTION_FENCE=Pattern.compile("(^|\\R)```asterion_action(?=\\R|$)");
    private static String inertAnswer(String answer){
        // Evidence can quote an action-shaped block verbatim. Keep the payload
        // readable, but don't give quoted data the authorization affordance.
        String inert=AssistantStructured.singleBlock(answer,"asterion_action")==null?answer:ACTION_FENCE.matcher(answer).replaceAll("$1```json");
        for(String fence:new String[]{"asterion_research","asterion_schedule"})if(AssistantStructured.singleBlock(inert,fence)!=null)
            inert=Pattern.compile("(^|\\R)```"+fence+"(?=\\s|$)").matcher(inert).replaceAll("$1```text");
        return inert;
    }
    private static JSONObject resumableDiscourse(JSONObject result,boolean historyOff){
        if(!INTERACTION.equals(result.opt("schema"))||!"unresolved".equals(result.opt("state"))
                ||!Boolean.FALSE.equals(result.opt("objectiveComplete"))
                ||(!historyOff&&result.optString("contextRecordId").isBlank()))return null;
        JSONObject context=result.optJSONObject("context");
        return context==null?null:context.optJSONObject("discourse");
    }
    private static String pendingReferenceChoices(JSONObject result,boolean historyOff,JSONObject detail){
        JSONObject discourse=resumableDiscourse(result,historyOff),grounding=result.optJSONObject("grounding");
        JSONObject pending=discourse==null?null:discourse.optJSONObject("clarification");
        if(detail==null||pending==null||grounding==null
                ||!(pending.opt("source") instanceof String source)||source.isBlank()
                ||!source.equals(grounding.opt("utteranceSource")))return null;
        JSONObject pendingDetail=pending.optJSONObject("detail");
        if(pendingDetail==null||!detail.optString("kind").equals(pendingDetail.optString("kind")))return null;
        // The current blocker and the resumable question must describe the
        // same mention and the same ordered options before showing numbers.
        for(String key:new String[]{"slot","surface","mention","part"})
            if(!java.util.Objects.equals(detail.opt(key),pendingDetail.opt(key)))return null;
        JSONArray choices=pendingDetail.optJSONArray("options"),shown=detail.optJSONArray("options");
        if(choices==null||shown==null||choices.length()==0||choices.length()!=shown.length())return null;
        java.util.StringJoiner names=new java.util.StringJoiner(", ");
        for(int i=0;i<choices.length();i++){
            if(!(choices.opt(i) instanceof String name)||name.isBlank()||!name.equals(shown.opt(i)))return null;
            names.add((i+1)+") "+term(name));
        }
        return names+".";
    }
    private static String pendingSkillPrompt(JSONObject result,boolean historyOff){
        JSONObject discourse=resumableDiscourse(result,historyOff),plan=result.optJSONObject("plan");
        JSONObject pending=discourse==null?null:discourse.optJSONObject("pendingSkillInputs");
        if(pending==null||plan==null||!(pending.opt("skill_id") instanceof String skill)||skill.isBlank()
                ||!(plan.opt("skill_id") instanceof String requested)||!skill.equalsIgnoreCase(requested))return null;
        JSONArray missing=pending.optJSONArray("missing");
        if(missing==null||missing.length()==0)return null;
        java.util.StringJoiner names=new java.util.StringJoiner(", ");
        java.util.StringJoiner reply=new java.util.StringJoiner(", ","with ","");
        for(int i=0;i<missing.length();i++){
            if(!(missing.opt(i) instanceof String name)||name.isBlank())return null;
            names.add(term(name));reply.add(name+"=…");
        }
        JSONObject inputs=pending.optJSONObject("inputs");
        return "I still need "+names+" to run "+term(skill)+". "+
            (inputs!=null&&inputs.length()>0?"The values you already supplied are kept. ":"")+
            "Send the missing whole-number values together, replacing each … here:\n"+reply;
    }
    /** Contrast only semantic readings that the completed parser replayed.
     * Nothing here selects a reading or treats its fields as facts. */
    private static String distinctReadings(JSONObject result,JSONObject detail){
        if(!INTERACTION.equals(result.opt("schema"))||!"unresolved".equals(result.opt("state"))
                ||!Boolean.FALSE.equals(result.opt("objectiveComplete")))return null;
        JSONArray interpretations=detail.optJSONArray("interpretations");
        if(interpretations==null||interpretations.length()<2)return null;
        java.util.LinkedHashSet<String> readings=new java.util.LinkedHashSet<>();
        for(int i=0;i<interpretations.length();i++){
            JSONObject row=interpretations.optJSONObject(i);
            if(row==null||!Boolean.TRUE.equals(row.opt("surfaceReplayed")))return null;
            JSONObject meaning=row.optJSONObject("meaning");
            if(meaning==null)return null;
            String purpose=switch(meaning.optString("act")){
                case "assert"->"Statement";
                case "query"->"Question";
                case "goal"->"Requested outcome";
                default->null;
            };
            JSONArray atoms=meaning.optJSONArray("atoms");
            if(purpose==null||atoms==null||atoms.length()==0)return null;
            java.util.StringJoiner claims=new java.util.StringJoiner("; ");
            for(int j=0;j<atoms.length();j++){
                JSONObject claim=atoms.optJSONObject(j);
                if(claim==null||!(claim.opt("predicate") instanceof String predicate)||predicate.isBlank())return null;
                JSONArray roles=claim.optJSONArray("arguments");
                if(roles==null||roles.length()==0)return null;
                java.util.StringJoiner fields=new java.util.StringJoiner(" · ");
                for(int k=0;k<roles.length();k++){
                    String role=readingTerm(roles.opt(k));
                    if(role==null)return null;
                    fields.add(k==0?"Subject: "+role:k==1?"Object: "+role:"Additional term: "+role);
                }
                claims.add(fields+" · "+(claim.optBoolean("negative")?"Does not apply: ":"Relationship: ")+term(predicate));
            }
            if(!readings.add("• "+purpose+" — "+claims))return null;
        }
        return String.join("\n",readings);
    }
    private static String readingTerm(Object value){
        if(value instanceof String literal&&!literal.isBlank())return term(literal);
        if(value instanceof Number||value instanceof Boolean)return value.toString();
        if(value instanceof JSONObject variable&&variable.length()==1
                &&variable.opt("var") instanceof String name&&!name.isBlank())return "unknown "+term(name);
        return null;
    }
    private static JSONObject currentExplicitLearning(JSONObject result,boolean historyOff){
        if(!INTERACTION.equals(result.opt("schema")))return null;
        JSONObject receipt=result.optJSONObject("adaptation"),grounding=result.optJSONObject("grounding"),
            context=result.optJSONObject("context");
        if(receipt==null||grounding==null||context==null||context.optJSONObject("nativeLearning")==null
                ||(!historyOff&&result.optString("contextRecordId").isBlank())
                ||!Boolean.TRUE.equals(receipt.opt("explicitCorrection"))
                ||!(receipt.opt("source") instanceof String source)||source.isBlank()
                ||!source.equals(grounding.opt("utteranceSource")))return null;
        return receipt;
    }
    /** Preserve established query results when expression is unfinished.
     * Never substitute hypotheses, parser candidates or partial prose. */
    private static String groundedPreview(JSONObject envelope,JSONObject result,JSONObject answers,boolean suspended){
        if(suspended){
            // Only these stages are reached after semantic closure and binding
            // verification. A cursor in parse/reason/answer has no preview.
            String phase=result.optString("phase");
            if(!"suspended".equals(result.opt("state"))||
                !java.util.Set.of("formulate","explain","realize","adapt").contains(phase))return null;
        }else if(!"unresolved".equals(result.opt("state")))return null;
        if(!Boolean.FALSE.equals(result.opt("objectiveComplete")))return null;
        return groundedOutcome(envelope,result,answers,false);
    }
    /** Display exact, jointly bound source claims, not an actual-world
     * verdict; the current source leases were checked by the reviewed host. */
    /** Display exact scoped repository identity as its observed original
     * path. Never substitute arbitrary labels or an older snapshot, and
     * retain a stable exact file alias for another source question. */
    private static String reviewedFilePath(JSONObject result,String root){
        if(root==null||!root.startsWith("reviewed-repository:")||root.length()!="reviewed-repository:".length()+64)return null;
        JSONObject evidence=result.optJSONObject("reviewedEvidence"),context=result.optJSONObject("context"),
            knowledge=context==null?null:context.optJSONObject("knowledge");
        JSONArray receipts=evidence==null?null:evidence.optJSONArray("sourceReceipts"),bases=knowledge==null?null:knowledge.optJSONArray("bases");
        boolean current=false;for(int i=0;receipts!=null&&i<receipts.length();i++){
            JSONObject receipt=receipts.optJSONObject(i);if(receipt!=null&&root.equals(receipt.opt("sourceRoot")))current=true;
        }
        if(!current)return null;
        String path=null;
        for(int i=0;bases!=null&&i<bases.length();i++){
            JSONObject fact=bases.optJSONObject(i),atom=fact==null?null:fact.optJSONObject("atom");
            JSONArray sources=fact==null?null:fact.optJSONArray("sources"),args=atom==null?null:queryArguments(atom);
            if(atom==null||!"file_path".equals(atom.opt("predicate"))||atom.optBoolean("negative")||!"observed".equals(fact.opt("epistemic"))||
                sources==null||sources.length()!=1||!root.equals(sources.optString(0))||args==null||args.length()!=2||!root.equals(args.optString(0)))continue;
            String candidate=args.optString(1);if(candidate.isBlank()||candidate.codePoints().anyMatch(Character::isISOControl)||path!=null&&!path.equals(candidate))return null;
            path=candidate;
        }
        return path==null?null:path+" (file-"+root.substring("reviewed-repository:".length(),"reviewed-repository:".length()+12)+")";
    }
    private static String reviewedWorkLabel(JSONObject result,String root){
        if(root==null)return null;
        boolean status=root.startsWith("reviewed-work-status:");
        String prefix=status?"reviewed-work-status:":"reviewed-work:";
        if(!root.startsWith(prefix)||root.length()!=prefix.length()+64)return null;
        JSONObject evidence=result.optJSONObject("reviewedEvidence"),context=result.optJSONObject("context"),
            knowledge=context==null?null:context.optJSONObject("knowledge");
        JSONArray receipts=evidence==null?null:evidence.optJSONArray("sourceReceipts"),bases=knowledge==null?null:knowledge.optJSONArray("bases");
        boolean current=false;for(int i=0;receipts!=null&&i<receipts.length();i++){
            JSONObject receipt=receipts.optJSONObject(i);if(receipt!=null&&root.equals(receipt.opt("sourceRoot")))current=true;
        }
        if(!current)return null;
        String objective=null;
        for(int i=0;bases!=null&&i<bases.length();i++){
            JSONObject fact=bases.optJSONObject(i),atom=fact==null?null:fact.optJSONObject("atom");
            JSONArray sources=fact==null?null:fact.optJSONArray("sources"),args=atom==null?null:queryArguments(atom);
            if(atom==null||!(status?"work_status_objective":"work_objective").equals(atom.opt("predicate"))||atom.optBoolean("negative")||!"observed".equals(fact.opt("epistemic"))||
                sources==null||sources.length()!=1||!root.equals(sources.optString(0))||args==null||args.length()!=2||!root.equals(args.optString(0)))continue;
            String candidate=args.optString(1);if(candidate.isBlank()||objective!=null&&!objective.equals(candidate))return null;
            objective=candidate;
        }
        if(objective==null)return null;
        objective=objective.replaceAll("\\R"," ");
        if(objective.codePointCount(0,objective.length())>160)objective=objective.substring(0,objective.offsetByCodePoints(0,160))+"…";
        return objective+" ("+(status?"status-":"work-")+root.substring(prefix.length(),prefix.length()+12)+")";
    }
    private static String reviewedValue(JSONObject result,Object value){
        String path=value instanceof String root?reviewedFilePath(result,root):null;
        if(path==null&&value instanceof String root)path=reviewedWorkLabel(result,root);
        return path==null?typedValue(value):quoted(path);
    }
    private static String reviewedConditionalQuery(JSONObject envelope,JSONObject result,JSONObject answers){
        JSONObject marker=answers.optJSONObject("reviewedSourceQuery"),meaning=result.optJSONObject("meaning"),
            grounding=result.optJSONObject("grounding"),reviewed=result.optJSONObject("reviewedEvidence");
        if(marker==null||meaning==null||grounding==null||reviewed==null||rejectedProof(envelope)||rejectedProof(result)||
            !INTERACTION.equals(result.opt("schema"))||!"asterion.control.reviewed-source-query/1".equals(marker.opt("schema"))||
            !"unknown".equals(marker.opt("independentFactualSearch"))||!Boolean.FALSE.equals(marker.opt("sourceTruthIndependentlyEstablished"))||
            !Boolean.FALSE.equals(result.opt("objectiveComplete"))||!Boolean.FALSE.equals(grounding.opt("worldEffectsExecuted"))||
            !Boolean.TRUE.equals(answers.opt("closureComplete"))||!"query".equals(meaning.opt("act"))||
            !Boolean.FALSE.equals(reviewed.opt("sourceTruthIndependentlyEstablished"))||
            !Boolean.FALSE.equals(reviewed.opt("externalEffectsAuthorized")))return null;
        JSONArray atoms=meaning.optJSONArray("atoms"),rows=answers.optJSONArray("conditionalSolutions"),
            refutations=answers.optJSONArray("conditionalRefutations"),
            receipts=reviewed.optJSONArray("sourceReceipts"),established=answers.optJSONArray("solutions");
        InterpretedQuestion question=interpretedQuestion(meaning);
        if(atoms==null||question==null||rows==null||(rows.length()==0&&(refutations==null||refutations.length()==0))||
            receipts==null||receipts.length()==0||established==null||established.length()!=0)return null;
        java.util.HashMap<String,Integer> roots=new java.util.HashMap<>();
        for(int i=0;i<receipts.length();i++){
            JSONObject row=receipts.optJSONObject(i);
            if(row==null||!(row.opt("sourceRoot") instanceof String root)||root.isBlank()||
                !Boolean.FALSE.equals(row.opt("sourceTruthIndependentlyEstablished")))return null;
            roots.put(root,i+1);
        }
        java.util.LinkedHashSet<String> findings=new java.util.LinkedHashSet<>();
        boolean opposed=false;
        for(int i=0;i<rows.length();i++){
            JSONObject row=rows.optJSONObject(i),bindings=row==null?null:row.optJSONObject("bindings");
            JSONArray witnesses=row==null?null:row.optJSONArray("evidence"),contrary=row==null?null:row.optJSONArray("contraryEvidence");
            if(bindings==null||bindings.length()!=question.values().size()||witnesses==null||witnesses.length()!=atoms.length()||
                contrary==null||!Boolean.FALSE.equals(row.opt("sourceTruthIndependentlyEstablished")))return null;
            java.util.TreeSet<Integer> used=new java.util.TreeSet<>();
            boolean conditional=false;
            for(int j=0;j<witnesses.length();j++){
                JSONObject witness=witnesses.optJSONObject(j);
                if(witness==null||!Boolean.TRUE.equals(witness.opt("supportsRequestedPolarity"))||
                    !matchesInterpretedAtom(atoms.optJSONObject(j),witness.optJSONObject("atom"),bindings))return null;
                if("hypothesis".equals(witness.opt("epistemic"))){
                    JSONArray sources=witness.optJSONArray("sources");boolean pinned=false;
                    for(int k=0;sources!=null&&k<sources.length();k++){
                        Integer number=roots.get(sources.optString(k));if(number!=null){used.add(number);pinned=true;}
                    }
                    if(!pinned)return null;
                    conditional=true;
                }else if(!qualifiedWitness(witness,true))return null;
            }
            if(!conditional||used.isEmpty())return null;
            java.util.StringJoiner values=new java.util.StringJoiner(" · ");
            for(var slot:question.values().entrySet()){
                Object value=bindings.opt(slot.getKey());if(!queryLiteral(value)||value instanceof String v&&question.excluded().contains(v))return null;
                values.add((bindings.length()==1?"":valueLabel(slot.getValue())+": ")+reviewedValue(result,value));
            }
            String finding=bindings.length()==0?"The requested condition is supported by source claims":values.toString();
            findings.add("• "+finding+" (reviewed source "+used+")");
            opposed|=contrary.length()>0;
        }
        for(int i=0;refutations!=null&&i<refutations.length();i++){
            JSONObject row=refutations.optJSONObject(i),witness=row==null?null:row.optJSONObject("evidence");
            int index=row==null?-1:row.optInt("queryIndex",-1);
            JSONObject query=index<0?null:atoms.optJSONObject(index),actual=witness==null?null:witness.optJSONObject("atom");
            if(query==null||actual==null||!groundedAtom(query)||!"hypothesis".equals(witness.opt("epistemic"))||
                !Boolean.FALSE.equals(witness.opt("supportsRequestedPolarity"))||
                !Boolean.FALSE.equals(row.opt("sourceTruthIndependentlyEstablished")))return null;
            try{
                JSONObject opposite=new JSONObject(query.toString()).put("negative",!query.optBoolean("negative"));
                if(!matchesInterpretedAtom(opposite,actual,new JSONObject()))return null;
            }catch(Exception invalid){return null;}
            java.util.TreeSet<Integer> used=new java.util.TreeSet<>();
            JSONArray sources=witness.optJSONArray("sources");
            for(int j=0;sources!=null&&j<sources.length();j++){
                Integer number=roots.get(sources.optString(j));if(number!=null)used.add(number);
            }
            if(used.isEmpty())return null;
            String detail=atoms.length()==1?"the requested condition":"condition "+(index+1);
            findings.add("• Source claims dispute "+detail+" (reviewed source "+used+")");
            opposed|=rows.length()>0;
        }
        String explanation="";
        if(Boolean.TRUE.equals(meaning.opt("explain"))){
            String proof=conditionalExplanation(result,rows,refutations,roots);
            explanation=proof==null?"\n\nI couldn’t reconstruct a complete explanation from the current source witnesses.":"\n\nHow the source claims support this answer:\n"+proof;
        }
        return inertAnswer("The reviewed sources suggest:\n"+String.join("\n",findings)+
            (opposed?"\nContrary evidence also exists; I can’t resolve the disagreement.":"")+
            "\nThese claims are not independently verified."+explanation);
    }
    private static boolean sameProofValue(Object a,Object b)throws Exception{
        return ControlCognitiveTasks.requestSha256(new JSONObject().put("v",a==null?JSONObject.NULL:a)).equals(
            ControlCognitiveTasks.requestSha256(new JSONObject().put("v",b==null?JSONObject.NULL:b)));
    }
    /** Render the actual source proof, never the received prose or unrelated
     * historical beliefs. Verify every step against the kernel's exact
     * current belief graph and every root against the already checked query. */
    private static String conditionalExplanation(JSONObject result,JSONArray rows,JSONArray refutations,java.util.Map<String,Integer> roots){
        try{
            JSONArray steps=result.optJSONArray("explanationSteps");
            JSONObject context=result.optJSONObject("context"),knowledge=context==null?null:context.optJSONObject("knowledge");
            JSONArray beliefs=knowledge==null?null:knowledge.optJSONArray("beliefs");
            if(steps==null||steps.length()==0||beliefs==null||!"done".equals(result.opt("phase")))return null;
            java.util.HashMap<String,Integer> indices=new java.util.HashMap<>(),stepNumber=new java.util.HashMap<>();
            for(int i=0;i<beliefs.length();i++){
                JSONObject belief=beliefs.optJSONObject(i);if(belief==null)continue;
                String id=belief.getString("id");if(indices.put(id,i)!=null)return null;
            }
            java.util.ArrayList<JSONObject> witnesses=new java.util.ArrayList<>();
            for(int i=0;i<rows.length();i++){
                JSONArray ws=rows.getJSONObject(i).getJSONArray("evidence");
                for(int j=0;j<ws.length();j++)witnesses.add(ws.getJSONObject(j));
            }
            for(int i=0;refutations!=null&&i<refutations.length();i++)witnesses.add(refutations.getJSONObject(i).getJSONObject("evidence"));
            java.util.HashSet<String> required=new java.util.HashSet<>();
            for(JSONObject witness:witnesses){
                String id=witness.getString("belief");Integer index=indices.get(id);if(index==null)return null;
                JSONObject belief=beliefs.getJSONObject(index);
                for(String field:new String[]{"atom","epistemic","sources"})if(!sameProofValue(witness.opt(field),belief.opt(field)))return null;
                required.add(id);
            }
            if(required.isEmpty())return null;
            java.util.ArrayList<String> display=new java.util.ArrayList<>();
            for(int i=0;i<steps.length();i++){
                JSONObject step=steps.getJSONObject(i),meaning=step.getJSONObject("meaning");
                String id=step.getString("belief");Integer index=indices.get(id);
                if(index==null||stepNumber.put(id,i+1)!=null||!"assert".equals(meaning.opt("act")))return null;
                JSONObject belief=beliefs.getJSONObject(index),atom=belief.getJSONObject("atom");
                JSONArray atoms=meaning.getJSONArray("atoms"),parents=step.getJSONArray("parents"),originalParents=belief.getJSONArray("parents"),sources=belief.getJSONArray("sources");
                if(atoms.length()!=1||!sameProofValue(atoms.get(0),atom)||parents.length()!=originalParents.length()||!groundedAtom(atom))return null;
                for(String field:new String[]{"epistemic","rule","sources"})if(!sameProofValue(step.opt(field),belief.opt(field)))return null;
                java.util.StringJoiner references=new java.util.StringJoiner(", "),args=new java.util.StringJoiner(", ");
                for(int j=0;j<parents.length();j++){
                    int number=parents.getInt(j),parentIndex=originalParents.getInt(j);
                    if(number<1||number>i||parentIndex<0||parentIndex>=index||
                        !beliefs.getJSONObject(parentIndex).getString("id").equals(steps.getJSONObject(number-1).getString("belief")))return null;
                    references.add(Integer.toString(number));
                }
                JSONArray values=queryArguments(atom);for(int j=0;j<values.length();j++)args.add(reviewedValue(result,values.get(j)));
                java.util.TreeSet<Integer> from=new java.util.TreeSet<>();for(int j=0;j<sources.length();j++){
                    Integer n=roots.get(sources.getString(j));if(n!=null)from.add(n);
                }
                String label=parents.length()>0?"From "+references:
                    "hypothesis".equals(belief.opt("epistemic"))?"Conditional premise":"Recorded premise";
                if(!from.isEmpty())label+=" · reviewed source "+from;
                String condition=(atom.optBoolean("negative")?"not ":"")+quoted(atom.getString("predicate"))+"("+args+")";
                display.add((i+1)+". "+label+" — "+condition);
            }
            if(!stepNumber.keySet().containsAll(required))return null;
            java.util.BitSet used=new java.util.BitSet(steps.length());
            for(String id:required)used.set(stepNumber.get(id)-1);
            for(int i=steps.length()-1;i>=0;i--)if(used.get(i)){
                JSONArray parents=steps.getJSONObject(i).getJSONArray("parents");for(int j=0;j<parents.length();j++)used.set(parents.getInt(j)-1);
            }
            if(used.cardinality()!=steps.length())return null;
            return String.join("\n",display);
        }catch(Exception invalid){return null;}
    }
    private static boolean needsJoinedRows(JSONObject answers){
        if(answers==null||!"supported".equals(answers.opt("status")))return false;
        JSONArray conjuncts=answers.optJSONArray("conjuncts"),solutions=answers.optJSONArray("solutions");
        if(conjuncts==null||solutions==null)return false;
        for(int i=0;i<solutions.length();i++){
            JSONObject row=solutions.optJSONObject(i),bindings=row==null?null:row.optJSONObject("bindings");
            if(bindings!=null&&(bindings.length()>1||bindings.length()>0&&conjuncts.length()>1))return true;
        }
        return false;
    }
    private static String groundedOutcome(JSONObject envelope,JSONObject result,JSONObject answers,boolean tuplesOnly){
        return groundedOutcome(envelope,result,answers,tuplesOnly,null);
    }
    private static String groundedOutcome(JSONObject envelope,JSONObject result,JSONObject answers,boolean tuplesOnly,
                                          InterpretedQuestion reading){
        if(!INTERACTION.equals(result.opt("schema"))||rejectedProof(envelope)||rejectedProof(result)
                ||answers==null||!Boolean.TRUE.equals(answers.opt("closureComplete")))return null;
        JSONObject meaning=result.optJSONObject("meaning");
        if(meaning==null||!"query".equals(meaning.opt("act")))return null;
        java.util.Set<String> exclusions=java.util.Set.of();
        if(meaning.has("excludedBinding")){
            InterpretedQuestion constrained=reading==null?interpretedQuestion(meaning):reading;
            if(constrained==null)return null;
            exclusions=constrained.excluded();
        }
        JSONArray conjuncts=answers.optJSONArray("conjuncts"),solutions=answers.optJSONArray("solutions"),
            conflicts=answers.optJSONArray("conflicts");
        if(conjuncts==null||conjuncts.length()==0||solutions==null||conflicts==null||conflicts.length()!=0)return null;
        JSONArray shown=reading==null?null:meaning.optJSONArray("atoms");
        if(reading!=null){
            if(shown==null||shown.length()!=conjuncts.length())return null;
            for(int i=0;i<shown.length();i++){
                JSONObject row=conjuncts.optJSONObject(i);
                if(row==null||!matchesInterpretedAtom(shown.optJSONObject(i),row.optJSONObject("query"),null))return null;
            }
        }
        String verdict=tuplesOnly?null:groundedVerdict(answers.optString("status"),conjuncts,solutions);
        if(verdict!=null){
            if(reading==null)return verdict;
            if("supported".equals(answers.opt("status")))return "the evidence supports "+(conjuncts.length()==1?"that condition.":"all of those conditions.");
            return "the evidence contradicts "+(conjuncts.length()==1?"that condition.":"at least one of those conditions.");
        }
        if(!"supported".equals(answers.opt("status"))||solutions.length()==0)return null;
        java.util.LinkedHashSet<String> rows=new java.util.LinkedHashSet<>();
        for(int i=0;i<solutions.length();i++){
            JSONObject solution=solutions.optJSONObject(i);
            if(solution==null)return null;
            JSONObject bindings=solution.optJSONObject("bindings");
            JSONArray evidence=solution.optJSONArray("evidence");
            if(bindings==null||bindings.length()==0||evidence==null||evidence.length()!=conjuncts.length())return null;
            for(int j=0;j<evidence.length();j++){
                JSONObject witness=evidence.optJSONObject(j);
                if(!qualifiedWitness(witness,true)||
                    reading!=null&&!matchesInterpretedAtom(shown.optJSONObject(j),witness.optJSONObject("atom"),bindings))return null;
            }
            if(reading!=null){
                // Use the same labels and order as the interpreted question,
                // never the internal variable IDs from the learner.
                if(bindings.length()!=reading.values().size())return null;
                java.util.StringJoiner row=new java.util.StringJoiner(" · ");
                for(var slot:reading.values().entrySet()){
                    Object value=bindings.opt(slot.getKey());
                    if(!queryLiteral(value)||value instanceof String v&&reading.excluded().contains(v))return null;
                    row.add((bindings.length()==1?"":valueLabel(slot.getValue())+": ")+typedValue(value));
                }
                rows.add("• "+row);
                continue;
            }
            java.util.TreeMap<String,String> ordered=new java.util.TreeMap<>();
            for(java.util.Iterator<String> keys=bindings.keys();keys.hasNext();){
                String key=keys.next();Object value=bindings.opt(key);
                if(!queryLiteral(value)||value instanceof String excluded&&exclusions.contains(excluded))return null;
                ordered.put(key,typedValue(value));
            }
            java.util.StringJoiner row=new java.util.StringJoiner(" · ");
            ordered.forEach((key,value)->row.add(ordered.size()==1?value:term(key)+": "+value));
            rows.add("• "+row);
        }
        return (reading==null?"Matches already supported by the available evidence:\n":
            "these matches are supported by the evidence:\n")+String.join("\n",rows);
    }
    // For ordinary conjunctions, an unknown answer can still contain proved
    // individual conditions. Do not equate that with a proof of the whole
    // conjunction, or join independent matches with unbound variables.
    private static String partialGroundedConditions(JSONObject envelope,JSONObject result,JSONObject answers){
        if(!INTERACTION.equals(result.opt("schema"))||rejectedProof(envelope)||rejectedProof(result)||
                !Boolean.FALSE.equals(result.opt("objectiveComplete"))||answers==null||
                !Boolean.TRUE.equals(answers.opt("closureComplete"))||!"unknown".equals(answers.opt("status")))return null;
        JSONObject meaning=result.optJSONObject("meaning");
        if(meaning==null||!"query".equals(meaning.opt("act"))||meaning.has("premises")||meaning.has("condition")||
                result.optJSONObject("contextInterpretation")!=null)return null;
        JSONArray atoms=meaning.optJSONArray("atoms"),conjuncts=answers.optJSONArray("conjuncts"),
            conflicts=answers.optJSONArray("conflicts"),solutions=answers.optJSONArray("solutions");
        if(atoms==null||atoms.length()<2||conjuncts==null||conjuncts.length()!=atoms.length()||
                conflicts==null||conflicts.length()!=0||solutions==null||solutions.length()!=0)return null;
        java.util.StringJoiner findings=new java.util.StringJoiner("\n");
        boolean established=false,missing=false;
        for(int i=0;i<atoms.length();i++){
            JSONObject row=conjuncts.optJSONObject(i),query=row==null?null:row.optJSONObject("query");
            if(!groundedAtom(query)||!matchesInterpretedAtom(atoms.optJSONObject(i),query,null))return null;
            JSONArray positive=row.optJSONArray("positive"),negative=row.optJSONArray("negative");
            if(positive==null||negative==null||negative.length()!=0)return null;
            String assessment;
            if("supported".equals(row.opt("status"))){
                boolean matched=false;
                for(int j=0;j<positive.length();j++)
                    if(matchesGroundedWitness(query,positive.optJSONObject(j),true)){matched=true;break;}
                if(!matched)return null;
                established=true;assessment="supported";
            }else if(positive.length()==0&&("unknown".equals(row.opt("status"))||"conditional".equals(row.opt("status")))){
                missing=true;assessment="not established";
            }else return null;
            java.util.StringJoiner args=new java.util.StringJoiner(", ");
            JSONArray values=queryArguments(query);
            for(int j=0;j<values.length();j++)args.add(typedValue(values.opt(j)));
            String condition=quoted(query.optString("predicate"))+(query.optBoolean("negative")?" does not hold":" holds");
            if(args.length()>0)condition+=" for "+args;
            findings.add("• "+condition+" — "+assessment+".");
        }
        return established&&missing?inertAnswer(findings.toString()):null;
    }
    // A string named "true" or "1" is not a Boolean or numeric value. Preserve
    // that distinction when visible rows are deduplicated.
    private static String typedValue(Object value){
        return value instanceof String text?quoted(text):value.toString();
    }
    // A fully specified question can have a proved outcome without any returned
    // variables. Explicit opposite evidence is required for a negative result;
    // a missing match is never taken to mean false.
    private static String groundedVerdict(String status,JSONArray conjuncts,JSONArray solutions){
        boolean supports="supported".equals(status),refutes="refuted".equals(status);
        if(!(supports||refutes))return null;
        boolean contradicted=false;
        for(int i=0;i<conjuncts.length();i++){
            JSONObject row=conjuncts.optJSONObject(i),query=row==null?null:row.optJSONObject("query");
            if(!groundedAtom(query)||"inconsistent".equals(row.opt("status")))return null;
            if(refutes&&"refuted".equals(row.opt("status"))){
                JSONArray negative=row.optJSONArray("negative"),positive=row.optJSONArray("positive");
                if(negative==null||positive==null||positive.length()!=0)return null;
                for(int j=0;j<negative.length();j++)
                    if(matchesGroundedWitness(query,negative.optJSONObject(j),false))contradicted=true;
            }
        }
        if(refutes)return contradicted&&solutions.length()==0?
            (conjuncts.length()==1?"The available evidence contradicts what you asked.":
                "The available evidence contradicts at least one of the conditions you asked about."):null;
        for(int i=0;i<solutions.length();i++){
            JSONObject solution=solutions.optJSONObject(i);
            JSONArray evidence=solution==null?null:solution.optJSONArray("evidence");
            JSONObject bindings=solution==null?null:solution.optJSONObject("bindings");
            if(evidence==null||evidence.length()!=conjuncts.length()||bindings==null||bindings.length()!=0)continue;
            boolean exact=true;
            for(int j=0;j<evidence.length();j++){
                JSONObject row=conjuncts.optJSONObject(j);
                if(!"supported".equals(row.opt("status"))||
                    !matchesGroundedWitness(row.optJSONObject("query"),evidence.optJSONObject(j),true)){exact=false;break;}
            }
            if(exact)return conjuncts.length()==1?"The available evidence supports what you asked.":
                "The available evidence supports all of the conditions you asked about.";
        }
        return null;
    }
    /** Grounded structured values may be displayed after proof checking.
     * Keep planning's scalar-only admission contract separate. */
    private static boolean groundedAtom(JSONObject atom){
        if(atom==null||!(atom.opt("negative") instanceof Boolean)||!(atom.opt("predicate") instanceof String predicate)||predicate.isBlank())return false;
        JSONArray args=queryArguments(atom);if(args==null)return false;
        for(int i=0;i<args.length();i++)if(!queryLiteral(args.opt(i)))return false;
        return true;
    }
    private static boolean scalarAtom(JSONObject atom){
        if(atom==null||!(atom.opt("negative") instanceof Boolean)||!(atom.opt("predicate") instanceof String predicate)
                ||predicate.isBlank())return false;
        JSONArray arguments=atom.optJSONArray("arguments");
        if(arguments==null)return false;
        for(int i=0;i<arguments.length();i++){
            Object argument=arguments.opt(i);
            if(!(argument instanceof String||argument instanceof Number||argument instanceof Boolean))return false;
        }
        return true;
    }
    private static boolean qualifiedWitness(JSONObject witness,boolean supports){
        if(witness==null||!Boolean.valueOf(supports).equals(witness.opt("supportsRequestedPolarity"))||
            !java.util.Set.of("observed","trusted","acquired","inferred").contains(witness.optString("epistemic")))return false;
        JSONArray sources=witness.optJSONArray("sources");
        return sources!=null&&sources.length()>0;
    }
    private static boolean matchesGroundedWitness(JSONObject query,JSONObject witness,boolean supports){
        if(!qualifiedWitness(witness,supports))return false;
        JSONObject atom=witness.optJSONObject("atom"),bindings=witness.optJSONObject("bindings");
        if(bindings==null||bindings.length()!=0||!groundedAtom(atom)||
            !query.opt("predicate").equals(atom.opt("predicate"))||
            query.opt("negative").equals(atom.opt("negative"))!=supports)return false;
        JSONArray wanted=queryArguments(query),actual=queryArguments(atom);
        if(wanted==null||actual==null||wanted.length()!=actual.length())return false;
        for(int i=0;i<wanted.length();i++)if(!matchesQueryTerm(wanted.opt(i),actual.opt(i),null,false))return false;
        return true;
    }
    private static boolean rejectedProof(JSONObject receipt){
        return receipt!=null&&(Boolean.FALSE.equals(receipt.opt("objectiveComplete"))||GROUNDED.equals(receipt.opt("schema")))
            &&(INVALID_PROOF.equals(receipt.opt("blockKind"))||INVALID_PROOF.equals(receipt.opt("reason")));
    }
    private static String preview(StringBuilder out,int budget,int complete){
        if(out.length()<=budget)return out.toString();
        if(budget<MORE.length())return budget==0?"":"…";
        return out.substring(0,complete)+MORE;
    }
    private static boolean resourceBlocked(JSONObject value){
        return value!=null&&"asterion.control.induction-result/1".equals(value.opt("schema"))&&
            "resource_blocked".equals(value.opt("status"))&&Boolean.FALSE.equals(value.opt("candidate_constructed"));
    }
    private static String byteCount(JSONObject resource,String field,String label){
        if(resource==null||resource.isNull(field))return null;
        Object raw=resource.opt(field);
        String value=raw instanceof String||raw instanceof Number?raw.toString():"";
        return label+(value.matches("[0-9]+")?value+" bytes":"exact byte count unavailable");
    }
    private static String validationSummary(JSONObject result,JSONObject synthesis){
        JSONObject checks=synthesis==null?null:synthesis.optJSONObject("verification");
        if(checks==null)return null;
        Object passed=checks.opt("validation_passed");
        if(Boolean.TRUE.equals(passed)&&"validated_source_only".equals(result.opt("status")))
            return "The source passed validation.";
        if(Boolean.FALSE.equals(passed)){
            if("unexecuted".equals(checks.opt("validation_status")))return "Validation was not run.";
            if("failed".equals(checks.opt("validation_status")))return "Validation failed.";
        }
        return null;
    }
    private static String blocked(JSONObject result,boolean objective,int budget){
        JSONObject synthesis=objective?result.optJSONObject("synthesis"):result;
        JSONObject resource=resourceBlocked(synthesis)?synthesis:null;
        JSONObject verification=result.optJSONObject("verification");
        Object example=verification==null?null:verification.opt("observed_counterexample");
        String[] lines={
            objective?"Objective blocked. No operational capability was acquired.":"Computation blocked. No candidate was constructed.",
            result.opt("reason") instanceof String reason&&!reason.isBlank()?reason:
                objective?"Independent evidence is still required.":null,
            objective&&resource!=null&&resource.opt("reason") instanceof String cause?cause:null,
            objective?validationSummary(result,synthesis):null,
            example instanceof Number||example instanceof String?"Observed counterexample: "+example:null,
            byteCount(resource,"estimated_matrix_bytes","Estimated working memory: "),
            byteCount(resource,"memory_grant","Memory grant: ")
        };
        StringBuilder out=new StringBuilder();int complete=0;
        for(String line:lines){
            if(line==null||line.isBlank())continue;
            out.append(line).append('\n');
            if(out.length()<=budget-MORE.length())complete=out.length();
            if(out.length()>budget)break;
        }
        return preview(out,budget,complete);
    }
    // A line break inside a name can make its suffix look like a new assignment.
    private static final Pattern NAME_LINE_BREAK=Pattern.compile("\\R");
    // The solver identifies variables by column, not by their display names.
    // If any name is ambiguous, number every column to avoid label collisions.
    private static boolean needsColumnNumbers(JSONArray names){
        if(names==null)return false;
        HashSet<String> seen=new HashSet<>();
        for(int i=0;i<names.length();i++){
            String name=names.optString(i);
            // Composed and combining accents can render identically. Normalize
            // only the collision key; columnLabel preserves the receipt text.
            if(name.isBlank()||NAME_LINE_BREAK.matcher(name).find()||
                !seen.add(Normalizer.normalize(name,Normalizer.Form.NFC)))return true;
        }
        return false;
    }
    private static String columnLabel(JSONArray names,int index,boolean numbered){
        if(names==null)return "x"+index;
        String name=names.optString(index);
        return numbered?"Column "+(index+1)+" ("+quoted(name)+")":name;
    }
    // The native certificate combines input rows into 0 = nonzero_right.
    // Its coordinates are exact strings, not machine-precision numbers.
    private static final Pattern NONZERO=Pattern.compile("-?[1-9][0-9]*(?:/[1-9][0-9]*)?");
    private static boolean nonzeroRational(Object value){
        return value instanceof String text&&NONZERO.matcher(text).matches();
    }
    private static JSONObject contradiction(JSONObject result){
        JSONObject proof=result.optJSONObject("certificate");
        if(proof==null||!nonzeroRational(proof.opt("nonzero_right")))return null;
        JSONArray zeros=proof.optJSONArray("zero_left"),weights=proof.optJSONArray("row_combination");
        if(zeros==null||weights==null||!(result.opt("variables") instanceof Number width)||
            !Integer.toString(zeros.length()).equals(width.toString()))return null;
        for(int i=0;i<zeros.length();i++)if(!"0".equals(zeros.opt(i)))return null;
        boolean used=false;
        for(int i=0;i<weights.length();i++){
            Object weight=weights.opt(i);
            if("0".equals(weight))continue;
            if(!nonzeroRational(weight))return null;
            used=true;
        }
        return used?proof:null;
    }
    private static String linear(JSONObject result,int budget){return linear(result,budget,false);}
    private static String linear(JSONObject result,int budget,boolean french){
        // The caller also trims previews by character count. Never hand it a
        // partial numerator, denominator or direction that reads as a value.
        int previewLimit=budget-MORE.length();
        String status=result.optString("status");StringBuilder out=new StringBuilder();
        if("inconsistent".equals(status))out.append(french?"Aucune solution ne satisfait toutes les équations.\n":"No solution satisfies all equations.\n");
        else if("unique".equals(status))out.append(french?"Solution exacte unique\n":"Unique exact solution\n");
        else if("underdetermined".equals(status))out.append(french?"Il existe une famille de solutions. Une solution exacte est :\n":"A family of solutions exists. One exact solution is:\n");
        else out.append("Linear system: ").append(status).append('\n');
        int complete=out.length()<=previewLimit?out.length():0;
        JSONArray names=result.optJSONArray("names"),values=result.optJSONArray("particular");
        boolean numbered=needsColumnNumbers(names);
        if(names!=null&&values!=null&&names.length()==values.length())for(int i=0;i<names.length()&&out.length()<=budget;i++){
            out.append(columnLabel(names,i,numbered)).append(" = ").append(String.valueOf(values.opt(i))).append('\n');
            if(out.length()<=previewLimit)complete=out.length();
        }
        JSONArray basis=result.optJSONArray("nullspace");if(basis!=null&&basis.length()>0){
            out.append(french?"\nAjoutez toute combinaison de ces directions :\n":"\nAdd any combination of these solution directions:\n");
            for(int i=0;i<basis.length()&&out.length()<=budget;i++){
                JSONArray direction=basis.optJSONArray(i);if(direction==null)continue;out.append("Direction ").append(i+1).append(": ");
                for(int j=0;j<direction.length()&&out.length()<=budget;j++){if(j>0)out.append(", ");out.append(columnLabel(names,j,numbered)).append(" = ").append(String.valueOf(direction.opt(j)));}out.append('\n');
                if(out.length()<=previewLimit)complete=out.length();
            }
        }
        JSONObject verification=result.optJSONObject("verification");if(out.length()<=budget&&verification!=null&&Boolean.TRUE.equals(verification.opt("certificate_recomputed"))){
            out.append(french?"\nLe certificat d’élimination a été recalculé indépendamment.":"\nThe elimination certificate was independently recomputed.");
            JSONObject proof="inconsistent".equals(status)?contradiction(result):null;
            if(proof!=null){
                out.append('\n');
                if(out.length()<=previewLimit)complete=out.length();
                out.append(french?"Contradiction : 0 = ":"Contradiction: 0 = ").append(proof.optString("nonzero_right")).append('\n');
                if(out.length()<=previewLimit)complete=out.length();
                if(out.length()<=budget)out.append(french?"Poids des équations (ordre d’entrée) : [":"Equation weights (input order): [")
                    .append(join(proof.optJSONArray("row_combination"))).append(']');
            }
            if(verification.has("original_residuals"))out.append(french?" Résidus exacts : ":" Exact residuals: ").append(join(verification.optJSONArray("original_residuals"))).append('.');
            if(Boolean.TRUE.equals(verification.opt("nullspace_recomputed"))&&basis!=null&&basis.length()>0)out.append(french?" Chaque direction de solution a été vérifiée indépendamment.":" Every solution direction was independently checked.");
        }
        return preview(out,budget,complete);
    }
    // A replayed derivation can still depend entirely on hypotheses. Preserve
    // the native verdict and qualify each side using only its typed proofs.
    private static String evidenceScope(JSONArray proofs){
        if(proofs==null||proofs.length()==0)return "provenance unknown";
        int hypothetical=0,unknown=0;
        for(int i=0;i<proofs.length();i++){
            JSONObject proof=proofs.optJSONObject(i);
            Object flag=proof==null?null:proof.opt("hypothetical");
            if(Boolean.TRUE.equals(flag))hypothetical++;
            else if(!Boolean.FALSE.equals(flag))unknown++;
        }
        if(hypothetical==proofs.length())return "hypothetical evidence only";
        if(hypothetical>0)return "includes hypothetical evidence"+(unknown>0?"; some provenance unknown":"");
        return unknown>0?"provenance unknown":"";
    }
    private static String queryLabel(JSONObject row,boolean incomplete){
        String label,scope;
        switch(row.optString("status","unknown")){
            case "supported":label="Supported";scope=evidenceScope(row.optJSONArray("support"));break;
            case "refuted":label="Refuted";scope=evidenceScope(row.optJSONArray("opposition"));break;
            case "both":
                label="Conflicting evidence";
                String support=evidenceScope(row.optJSONArray("support"));
                String opposition=evidenceScope(row.optJSONArray("opposition"));
                scope=support.isEmpty()?"":"support: "+support;
                if(!opposition.isEmpty())scope+=(scope.isEmpty()?"":"; ")+"opposition: "+opposition;
                break;
            default:return incomplete?"Unknown so far":"Unknown";
        }
        return scope.isEmpty()?label:label+" ("+scope+")";
    }
    private static String reasoning(JSONObject result,int budget,JSONObject outcome){
        StringBuilder out=new StringBuilder();JSONArray queries=result.optJSONArray("queries");
        boolean unfinished="checkpointed".equals(result.opt("status"))||
            Boolean.FALSE.equals(outcome.opt("objectiveComplete"))||Boolean.FALSE.equals(result.opt("objectiveComplete"));
        if(unfinished){
            out.append("Reasoning is unfinished. Conclusions below are partial.\n");
            JSONObject state=outcome.has("reason")?outcome:result;
            String detail=switch(state.optString("reason")){
                case "reasoning_checkpointed" -> Boolean.FALSE.equals(state.opt("objectiveComplete"))&&
                    Boolean.TRUE.equals(state.opt("continuationSaved"))&&"reasoning_checkpoint".equals(state.opt("blockKind"))
                    ?"A verified step is saved.":null;
                case "reasoning_no_progress" -> "The next step did not advance, so it was not retried.";
                case "reasoning_resource_exhausted" -> "This computation could not advance with the available grant.";
                case "counterfactual_resume_unsupported" -> "This version cannot resume this counterfactual.";
                default -> null;
            };
            if(detail!=null)out.append(detail).append('\n');
            out.append('\n');
        }
        if(result.optJSONObject("counterfactual")!=null)out.append("Counterfactual scenario\n\n");
        // A clipped query must never lose just its hypothetical qualifier.
        int complete=out.length()<=budget-MORE.length()?out.length():0;
        if(queries!=null)for(int i=0;i<queries.length()&&out.length()<=budget;i++){
            JSONObject row=queries.optJSONObject(i);if(row==null)continue;
            out.append(atom(row.optJSONObject("query"))).append(" — ").append(queryLabel(row,unfinished)).append('\n');
            if(out.length()<=budget-MORE.length())complete=out.length();
        }
        JSONArray conflicts=result.optJSONArray("conflicts");if(conflicts!=null&&conflicts.length()>0)out.append("\n").append(conflicts.length()).append(" explicit evidence conflicts retained.\n");
        JSONObject verification=result.optJSONObject("verification");if(verification!=null&&Boolean.TRUE.equals(verification.opt("proof_replayed")))
            out.append(unfinished?"\nAvailable proofs were replayed. That does not establish closure.":
                "\nConclusion proofs were independently replayed. Missing facts remain unknown.");
        if(out.length()==0)out.append("No query result was recorded.");return preview(out,budget,complete);
    }
    private static String source(JSONObject result,int budget){
        JSONArray files=result.optJSONArray("files");
        JSONArray calls=result.optJSONArray("calls"),dependencies=result.optJSONArray("dependencies");
        String counts=(calls==null?"":calls.length()+" observed call sites. ")+
            (dependencies==null?"":dependencies.length()+" dependency references.\n");
        String footer=counts+"Call targets remain candidate or unresolved until checked by the language compiler. Exact spans and limitations are retained in the evidence.";
        String full=sourceRows(files,budget-footer.length(),false);
        if(full!=null)return full+footer;

        String notice="Call targets need compiler verification.\n"+MORE;
        if(budget<notice.length())return budget>=MORE.length()?MORE:budget==0?"":"…";
        String rows=sourceRows(files,budget-notice.length(),true);
        return rows+(counts.length()<=budget-notice.length()-rows.length()?counts:"")+notice;
    }
    // Reserve each file's whole digest before admitting any of its symbols.
    // The full pass stops at the first overflow; only then use a compact footer.
    private static String sourceRows(JSONArray files,int budget,boolean partial){
        if(budget<0)return null;
        StringBuilder out=new StringBuilder();
        if(files!=null)for(int i=0;i<files.length();i++){
            JSONObject file=files.optJSONObject(i);if(file==null)continue;
            String header=file.optString("path","Source")+" · "+file.optInt("lines")+" lines\n";
            String digest="Source SHA-256: "+file.optString("source_sha256","unavailable")+"\n\n";
            if(header.length()>budget-out.length()-digest.length()){
                if(!partial)return null;
                String omitted="Source SHA-256 omitted.\n\n";
                if(header.length()<=budget-out.length()-omitted.length())out.append(header).append(omitted);
                break;
            }
            out.append(header);
            JSONArray symbols=file.optJSONArray("symbols");
            if(symbols!=null)for(int j=0;j<symbols.length();j++){
                JSONObject symbol=symbols.optJSONObject(j);if(symbol==null)continue;
                String line="  "+symbol.optString("kind")+" "+symbol.optString("name")+" · line "+symbol.optInt("line")+"\n";
                if(line.length()>budget-out.length()-digest.length())return partial?out.append(digest).toString():null;
                out.append(line);
            }
            out.append(digest);
        }
        return out.toString();
    }
    private static String quoted(String value){
        return JSONObject.quote(value).replace("\u0085","\\u0085").replace("\u2028","\\u2028").replace("\u2029","\\u2029");
    }
    // Native atoms use literal strings. Quote delimiters so one argument cannot
    // look like two, and a predicate named "!rain" cannot look like negation.
    private static String term(String value){
        for(int i=0;i<value.length();i++){
            char c=value.charAt(i);
            if((i==0&&c=='!')||",()\"\\".indexOf(c)>=0||Character.isISOControl(c)||c==0x2028||c==0x2029||
                ((i==0||i==value.length()-1)&&Character.isSpaceChar(c)))
                return quoted(value);
        }
        return value;
    }
    private static String atom(JSONObject atom){
        if(atom==null)return "Query";
        StringBuilder out=new StringBuilder(atom.optBoolean("negative")?"!":"");
        out.append(term(atom.optString("predicate"))).append('(');
        JSONArray args=atom.optJSONArray("args");
        if(args!=null)for(int i=0;i<args.length();i++){
            if(i>0)out.append(", ");out.append(term(String.valueOf(args.opt(i))));
        }
        return out.append(')').toString();
    }
    private static String join(JSONArray items){if(items==null)return "";StringBuilder out=new StringBuilder();for(int i=0;i<items.length();i++){if(i>0)out.append(", ");out.append(String.valueOf(items.opt(i)));}return out.toString();}
    /** A retained learned-protocol project is genuine generated source,
     * not a compiled or independently qualified application. Export remains
     * the existing owner-selected exact-source workflow. */
    static JSONArray protocolProjectFiles(JSONObject result){
        if(result==null||!"asterion.control.inferred-protocol-project-source/1".equals(result.opt("schema"))||
            !"native-project-source-proposed".equals(result.opt("state"))||!Boolean.TRUE.equals(result.opt("complete"))||
            !Boolean.FALSE.equals(result.opt("publicationAuthorized"))||!Boolean.FALSE.equals(result.opt("externalEffectsAuthorized"))||
            !Boolean.TRUE.equals(result.opt("independentlyInferredMechanismReused"))||
            !result.optString("sourceModelDigest").matches("[a-f0-9]{64}")||result.optJSONObject("interfacePlan")==null)return null;
        JSONArray files=result.optJSONArray("generatedFiles");
        if(files==null||files.length()==0)return null;
        java.util.HashSet<String> seen=new java.util.HashSet<>();
        for(int i=0;i<files.length();i++){
            JSONObject f=files.optJSONObject(i);if(f==null||!(f.opt("source") instanceof String)||!f.optString("sha256").matches("[a-f0-9]{64}"))return null;
            String path=f.optString("path");
            if(path.isBlank()||path.startsWith("/")||path.contains("\\")||!seen.add(path))return null;
            for(String part:path.split("/",-1))if(part.isEmpty()||part.equals(".")||part.equals("..")||!part.matches("[A-Za-z0-9_.-]+"))return null;
        }
        return files;
    }
    static String learnedProtocolPreview(JSONObject result){
        if(result==null)return null;
        if(protocolProjectFiles(result)!=null){
            JSONObject plan=result.optJSONObject("interfacePlan");
            return plan.optString("title","Learned local workflow")+"\n"+plan.optInt("stateCount")+" inferred states · "+plan.optInt("observedTransitions")+" observed transitions.\n"+
                "Generated Android and browser source is ready to review or export. This local workflow is not independently qualified as a device application; no external action or publication was authorized.";
        }
        if("asterion.control.owned-observed-protocol/1".equals(result.opt("schema"))&&"candidate".equals(result.opt("state"))&&
            Boolean.TRUE.equals(result.opt("originalObservedTransitionsReplayed"))&&Boolean.FALSE.equals(result.opt("externalEffectsAuthorized"))&&result.optJSONObject("candidate")!=null)
            return "Inferred "+result.optJSONObject("candidate").optInt("inferredStates")+" protocol states and replayed the original observations. Independent assessment is still required; no model was activated.";
        if("asterion.control.controlled-compositional-entailment/1".equals(result.opt("schema"))&&
            Boolean.FALSE.equals(result.opt("worldTruthEstablished"))){
            return switch(result.optString("relation")){
                case "entailed" -> "The conclusion follows from the explicitly parsed premises. No countermodel exists in the represented interpretation.";
                case "contradicted" -> "The explicitly parsed premises imply the opposite conclusion.";
                case "underdetermined" -> "Both the conclusion and its negation are consistent with the parsed premises.";
                case "inconsistent-premises" -> "The explicitly parsed premises are mutually inconsistent.";
                default -> "The statements could not be established in the supported compositional fragment.";
            };
        }
        if("asterion.control.exact-discrete-factor-maximum/1".equals(result.opt("schema"))&&"maximum".equals(result.opt("state"))&&
            Boolean.TRUE.equals(result.opt("globalMaximumEstablishedForSuppliedFactors"))&&Boolean.FALSE.equals(result.opt("worldTruthEstablished"))){
            JSONArray assignment=result.optJSONArray("assignment");return assignment==null?null:"Exact optimum for "+assignment.length()+" supplied finite hypotheses: "+result.optString("logScore")+". The supplied constraints were solved; this does not establish world truth.";
        }
        return null;
    }
}
