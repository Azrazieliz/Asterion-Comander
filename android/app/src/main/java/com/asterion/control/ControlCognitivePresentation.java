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
    /** Returns null when the caller's general structured presentation is needed. */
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
        if(INTERACTION.equals(result.opt("schema"))||nested!=null&&INTERACTION.equals(nested.opt("schema"))){
            Reply reply=interaction(result);
            // Never trim a clause into a different answer. In particular, do
            // not fall through to a recursive dump of conversation context.
            if(reply.text().length()<=budget)return reply.text();
            String hint="completed".equals(reply.state())?"Open Exact evidence for the full answer.":"No complete answer.";
            return hint.length()<=budget?hint:budget==0?"":"…";
        }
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
        String development=development(result,budget);if(development!=null)return development;
        boolean objective=Boolean.TRUE.equals(result.opt("blocked"))&&Boolean.FALSE.equals(result.opt("objectiveComplete"))&&
            Boolean.FALSE.equals(result.opt("competence_acquired"))&&"independent_evidence".equals(result.opt("blockKind"));
        if(objective||resourceBlocked(result))return blocked(result,objective,budget);
        if(schema.equals("asterion.control.exact-linear-result/1"))return linear(result,budget);
        if(schema.equals(GROUNDED))return reasoning(result,budget,result);
        if(schema.equals("asterion.control.source-structure/1"))return source(result,budget);return null;
    }
    private static final String INTERACTION="asterion.control.interaction-result/1";
    /** Present measured developmental state without relabeling it competence. */
    private static String development(JSONObject result,int budget){
        String schema=result.optString("schema"),state=result.optString("state");StringBuilder out=new StringBuilder();
        if(schema.equals("asterion.control.relation-study/1")){
            JSONObject diagnosis=result.optJSONObject("diagnosis"),joint=result.optJSONObject("joint");
            if(diagnosis==null||joint==null)return "Investigation in progress. The next comparison is saved in Work.";
            out.append(result.optBoolean("reusableForDevelopment")?"Candidate retained for further investigation.":"No improvement met all conditions.");
            out.append("\n").append(result.optLong("trials")).append(" feature trials · ").append(result.optLong("verifiedRows"))
                .append(" native predictions checked · ").append(joint.optInt("improvedDevelopmentConditions")).append(" improved conditions");
            out.append("\n").append(diagnosis.optString("nextInvestigation")).append(".");
            JSONObject test=diagnosis.optJSONObject("proposedMeasurement");
            if(test!=null)out.append("\nProposed input ").append(test.opt("input")).append(" · predicted ")
                .append(test.opt("candidatePrediction")).append(" vs ").append(test.opt("controlPrediction")).append(" · unobserved");
            JSONObject appraisal=diagnosis.optJSONObject("priorPredictionReview"),investigation=result.optJSONObject("sourceInvestigation");
            if(appraisal!=null)out.append("\nPrevious prediction · ").append(appraisal.optString("state").replace('-',' '));
            if(investigation!=null)out.append("\n").append(investigation.optString("nextInvestigation")).append(".");
            JSONObject forecast=result.optJSONObject("engineeringForecast");
            if(forecast!=null)out.append("\nDevelopment estimate · ").append(forecast.opt("estimate")).append(" ").append(forecast.optJSONObject("port").optString("unit"));
            out.append("\nIndependent review is still required. No activation or source edits.");
        }else if(schema.equals("asterion.control.cumulative-discovery-result/1")){
            out.append(switch(state){case "candidate"->"An executable candidate fits the admitted observations.";
                case "reusable-candidate"->"The discovered computation is available to later searches in this investigation.";
                case "hypotheses"->"Alternative executable hypotheses are available.";
                case "suspended"->"Mechanism discovery is saved and waiting for another computation grant.";
                case "needs-reacquisition"->"Withdrawn source evidence invalidated dependent computation.";
                default->"Mechanism investigation: "+state+".";});
            JSONArray retained=result.optJSONArray("retainedMechanisms");
            if(retained!=null)out.append("\nReusable experimental mechanisms: ").append(retained.length()).append('.');
            JSONObject progress=result.optJSONObject("progress");
            if(progress!=null&&progress.has("observationRunsTotal"))out.append("\nActual observation executions: ").append(progress.optLong("observationRunsTotal")).append('.');
            out.append("\nIndependent qualification and activation remain separate.");
        }else if(schema.equals("asterion.control.development-comparison-result/1")){
            boolean complete=Boolean.TRUE.equals(result.opt("complete"));
            out.append(complete?"The frozen output comparison is complete.":"The output comparison is incomplete; its exact computation is saved.");
            JSONObject assessment=result.optJSONObject("assessment");
            if(assessment!=null){
                String capability=assessment.optString("capability");if(!capability.isBlank())out.append("\nCapability: ").append(capability).append('.');
                JSONArray alternatives=assessment.optJSONArray("alternatives");
                if(alternatives!=null)for(int i=0;i<alternatives.length();i++){
                    JSONObject row=alternatives.optJSONObject(i),comparison=row==null?null:row.optJSONObject("comparison");if(comparison==null)continue;
                    JSONArray gains=comparison.optJSONArray("observedImprovements"),losses=comparison.optJSONArray("observedRegressions");
                    out.append("\n").append(row.optString("id","Candidate")).append(": ").append(gains==null?0:gains.length()).append(" observed improvements, ")
                        .append(losses==null?0:losses.length()).append(" regressions; required checks ")
                        .append(Boolean.TRUE.equals(comparison.opt("allHardRequirementsPassed"))?"passed":"not all passed").append('.');
                }
            }
            out.append("\nThese are developmental measurements. No mechanism has been activated.");
        }else if(schema.equals("asterion.control.interaction-comparison-result/1")){
            boolean complete=Boolean.TRUE.equals(result.opt("complete"));
            out.append(complete?"The matched producer and consumer comparison is complete.":"The matched producer and consumer comparison is saved and incomplete.");
            JSONObject summary=result.optJSONObject("summary");
            if(summary!=null){
                out.append("\nMeasured combinations: ").append(summary.optLong("cellsObserved")).append(" of ").append(summary.optLong("cellsRequired")).append('.');
                JSONArray combinations=summary.optJSONArray("combinations");
                if(combinations!=null)for(int i=0;i<combinations.length();i++){
                    JSONObject row=combinations.optJSONObject(i);if(row==null)continue;
                    out.append("\n").append(row.optString("producer")).append(" with ").append(row.optString("consumer")).append(": ");
                    out.append(Boolean.TRUE.equals(row.opt("observedBenefitOnlyInJointPair"))?"improvement was observed only when both components changed.":
                        Boolean.TRUE.equals(row.opt("producerBenefitWithUnchangedConsumer"))?"the producer improved outputs with the retained consumer.":"no producer-only improvement was established.");
                }
            }
            out.append("\nObserved interactions do not establish causal necessity or authorize activation.");
        }else if(schema.equals("asterion.control.mechanism-observation/1")){
            out.append(Boolean.TRUE.equals(result.opt("complete"))?"The pinned mechanism was executed.":"Mechanism execution is saved and incomplete.");
            if(result.has("outputTypeSatisfied"))out.append("\nOutput contract: ").append(Boolean.TRUE.equals(result.opt("outputTypeSatisfied"))?"type satisfied":"not established").append('.');
            JSONObject execution=result.optJSONObject("execution");JSONArray reached=execution==null?null:execution.optJSONArray("reachedFunctions");
            if(reached!=null)out.append("\nActual function bodies reached: ").append(reached.length()).append('.');
            out.append("\nExecution alone does not establish a dependency's causal contribution.");
        }else{
            JSONObject proposal=result.optJSONObject("proposal");
            if(proposal==null||!"asterion.control.mechanism-review-proposal/1".equals(proposal.optString("schema")))return null;
            out.append("A concrete successor proposal is prepared, with its exact predecessor available for rollback.")
                .append("\nCapability: ").append(proposal.optString("capability","declared scope")).append('.')
                .append("\nFresh independent qualification, host compatibility checks and scoped activation authority are still required.");
        }
        if(out.length()<=budget)return out.toString();
        String brief="Open the complete development result for measured outcomes and remaining requirements.";
        return brief.length()<=budget?brief:budget==0?"":"…";
    }
    record Reply(String text,String state){
        // A stop can race the UI post after the calculation has returned.
        // Suppress delivery without asserting that the calculation was undone.
        Reply forDelivery(boolean stopped){
            return stopped&&!"cancelled".equals(state)?new Reply("Reply stopped.","cancelled"):this;
        }
    }

    private static boolean fixedProfile(JSONObject value){
        JSONObject boundary=value==null?null:value.optJSONObject("policyBoundary");
        return boundary!=null&&Boolean.FALSE.equals(boundary.opt("renewableByPrimitiveGrant"));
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
    static Reply interaction(JSONObject envelope){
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
        boolean profile="native-profile".equals(block)||fixedProfile(result)||fixedProfile(blocker);
        boolean paused=taskState(result,"paused")||taskState(envelope,"paused");
        boolean waiting=taskState(result,"suspended")||taskState(envelope,"suspended")||
            "resource-admission".equals(block)||"resource-admission".equals(kind);
        String state="unresolved",message;
        if(taskState(envelope,"cancelled")||taskState(result,"cancelled")){
            state="cancelled";message="Work was cancelled.";
        }else if(paused||waiting||profile){
            state="suspended";
            if(paused)message="Work is paused.";
            else if(profile)message="The acquired language structures do not cover this request yet.";
            else if("resource-admission".equals(block)||"resource-admission".equals(kind))
                message="Work is waiting for resources.";
            else message="The answer is not complete yet.";
            if(!historyOff&&saveAllowed(result)&&saveAllowed(envelope)&&Boolean.TRUE.equals(result.opt("continuationInTaskCheckpoint")))
                message+=" Progress is saved in Native work.";
        }else if(taskState(result,"awaiting-action")){
            message="A plan is ready. It still needs authorized execution and an observed outcome.";
        }else if(conflict){
            message="The available evidence conflicts. I can’t give a reliable answer.";
        }else if("unknown".equals(status)){
            message="There isn’t enough evidence to answer this.";
        }else if(INTERACTION.equals(result.opt("schema"))&&"answered".equals(result.opt("state"))&&
            "done".equals(result.opt("phase"))&&Boolean.TRUE.equals(result.opt("objectiveComplete"))&&
            allowsAnswer(result)&&allowsAnswer(envelope)&&answers!=null&&
            (!answers.has("closureComplete")||Boolean.TRUE.equals(answers.opt("closureComplete")))&&
            (result==envelope||Boolean.TRUE.equals(envelope.opt("ok"))||"completed".equals(envelope.opt("status")))){
            if("scoped-estimate".equals(status)&&"conversation.measurement/1".equals(answers.opt("consumer"))&&
                result.optString("acceptedRevision","").matches("[a-f0-9]{64}")&&Boolean.FALSE.equals(answers.opt("observedFact"))&&
                result.opt("answer") instanceof String estimate&&!estimate.isBlank())return new Reply(estimate,"completed");
            if("attributed-claim".equals(status)&&"conversation-claims".equals(answers.opt("basis"))&&
                result.opt("answer") instanceof String statement&&!statement.isBlank())return new Reply(statement,"completed");
            if("attributed-rule-retained".equals(status))
                return new Reply("This rule is attributed to its source, not independently verified.","completed");
            if(("supported".equals(status)||"refuted".equals(status)||"formal-computed".equals(status))&&
                result.opt("answer") instanceof String answer&&!answer.isBlank())return new Reply(answer,"completed");
            message="No complete answer was established.";
        }else if("linguistic-evidence".equals(kind)||"linguistic-or-formal-evidence".equals(kind)){
            JSONObject detail=blocker.optJSONObject("detail");
            message=detail!=null&&"ambiguous".equals(detail.opt("state"))
                ?"I found more than one interpretation. Please rephrase the request."
                :"I couldn’t interpret that request. Please rephrase it.";
        }else if("expressive-knowledge".equals(kind)){
            message="I couldn’t put the result into a complete answer.";
        }else message="No complete answer was established.";
        if(historyOff)message+=" History is off. This interaction was not saved.";
        return new Reply(message,state);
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
    private static String linear(JSONObject result,int budget){
        // The caller also trims previews by character count. Never hand it a
        // partial numerator, denominator or direction that reads as a value.
        int previewLimit=budget-MORE.length();
        String status=result.optString("status");StringBuilder out=new StringBuilder();
        if("inconsistent".equals(status))out.append("No solution satisfies all equations.\n");
        else if("unique".equals(status))out.append("Unique exact solution\n");
        else if("underdetermined".equals(status))out.append("A family of solutions exists. One exact solution is:\n");
        else out.append("Linear system: ").append(status).append('\n');
        int complete=out.length()<=previewLimit?out.length():0;
        JSONArray names=result.optJSONArray("names"),values=result.optJSONArray("particular");
        boolean numbered=needsColumnNumbers(names);
        if(names!=null&&values!=null&&names.length()==values.length())for(int i=0;i<names.length()&&out.length()<=budget;i++){
            out.append(columnLabel(names,i,numbered)).append(" = ").append(String.valueOf(values.opt(i))).append('\n');
            if(out.length()<=previewLimit)complete=out.length();
        }
        JSONArray basis=result.optJSONArray("nullspace");if(basis!=null&&basis.length()>0){
            out.append("\nAdd any combination of these solution directions:\n");
            for(int i=0;i<basis.length()&&out.length()<=budget;i++){
                JSONArray direction=basis.optJSONArray(i);if(direction==null)continue;out.append("Direction ").append(i+1).append(": ");
                for(int j=0;j<direction.length()&&out.length()<=budget;j++){if(j>0)out.append(", ");out.append(columnLabel(names,j,numbered)).append(" = ").append(String.valueOf(direction.opt(j)));}out.append('\n');
                if(out.length()<=previewLimit)complete=out.length();
            }
        }
        JSONObject verification=result.optJSONObject("verification");if(out.length()<=budget&&verification!=null&&Boolean.TRUE.equals(verification.opt("certificate_recomputed"))){
            out.append("\nThe elimination certificate was independently recomputed.");
            JSONObject proof="inconsistent".equals(status)?contradiction(result):null;
            if(proof!=null){
                out.append('\n');
                if(out.length()<=previewLimit)complete=out.length();
                out.append("Contradiction: 0 = ").append(proof.optString("nonzero_right")).append('\n');
                if(out.length()<=previewLimit)complete=out.length();
                if(out.length()<=budget)out.append("Equation weights (input order): [")
                    .append(join(proof.optJSONArray("row_combination"))).append(']');
            }
            if(verification.has("original_residuals"))out.append(" Exact residuals: ").append(join(verification.optJSONArray("original_residuals"))).append('.');
            if(Boolean.TRUE.equals(verification.opt("nullspace_recomputed"))&&basis!=null&&basis.length()>0)out.append(" Every solution direction was independently checked.");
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
}
