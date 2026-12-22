package com.asterion.control;

import org.json.JSONArray;
import org.json.JSONObject;

/** Language results have no common native result schema. Dispatch by the
 * scheduled operation and the versioned host receipt, never by a source's
 * nested fields. Exact evidence stays in the explicit evidence view. */
final class ControlLanguageWorkPreview {
    private static final String PREFIX="cognition.language.";
    private static final String UNKNOWN="Language result not confirmed. Review the exact evidence.";
    private ControlLanguageWorkPreview(){}

    static String label(String op){
        return switch(op){
            case "cognition.language.parse" -> "Interpretation";
            case "cognition.language.document.acquire" -> "Document evidence";
            case "cognition.language.document.question" -> "Document question";
            case "cognition.language.realize" -> "Wording";
            case "cognition.language.translate" -> "Translation";
            case "cognition.language.learn","cognition.language.acquire","cognition.language.acquire_conllu" -> "Language learning";
            case "cognition.language.import_conllu" -> "Language data import";
            case "cognition.language.import_corpus_lexical" -> "Original word-form evidence";
            case "cognition.language.verify_tree" -> "Meaning check";
            case "cognition.language.bootstrap" -> "Starter vocabulary";
            case "cognition.language.extend_lexicon" -> "Vocabulary update";
            case "cognition.language.inspect" -> "Language capabilities";
            case "cognition.language.retract" -> "Language source review";
            case "cognition.language.acquire_morphology","cognition.language.acquire_corpus_morphology" -> "Word forms";
            default -> op.startsWith(PREFIX)?"Language work":null;
        };
    }

    /** Null delegates only non-language work to the existing renderer. Never
     * truncate off a qualification or copy a candidate, tree, source or error. */
    static String render(String operation,JSONObject task,int limit){
        if(!operation.startsWith(PREFIX))return null;
        String text=describe(operation,task);
        return limit<=0?"":text.length()<=limit?text:UNKNOWN.length()<=limit?UNKNOWN:"…";
    }
    private static String describe(String op,JSONObject task){
        boolean pausedLearning="cognition.language.learn".equals(op)&&"paused".equals(task.opt("status"))
            &&"checkpoint_paused".equals(task.opt("reason"));
        if(!pausedLearning&&!"blocked".equals(task.opt("status"))&&!"completed".equals(task.opt("status")))
            return "No current language result to show.";
        JSONObject r=task.optJSONObject("result");
        if(r==null||r.has("hostRejectedResult"))return UNKNOWN;
        if(task.opt("reason") instanceof String reason&&switch(reason){
            case "objective_completion_invalid","durability_uncertain","dependency_input_deleted",
                "reconciliation_required","reconciled_objective_incomplete" -> true;
            default -> false;
        })return UNKNOWN;
        if("completed".equals(task.opt("status"))){
            return "independently_reconciled".equals(task.opt("reason"))&&Boolean.TRUE.equals(r.opt("completed"))
                &&(!r.has("objectiveComplete")||Boolean.TRUE.equals(r.opt("objectiveComplete")))
                &&(!task.has("objectiveComplete")||Boolean.TRUE.equals(task.opt("objectiveComplete")))
                &&(!r.has("ok")||Boolean.TRUE.equals(r.opt("ok")))&&(!r.has("blocked")||Boolean.FALSE.equals(r.opt("blocked")))
                ?"An independent review is on record. Check its scope in the exact evidence.":UNKNOWN;
        }
        // The v1 host returns a blocked objective even after a language
        // computation returns a useful local result. Neither is qualification.
        if(!"asterion.control.host-cognition/1".equals(r.opt("hostSchema"))
            ||!Boolean.TRUE.equals(r.opt("ok"))
            ||!Boolean.FALSE.equals(task.opt("objectiveComplete"))
            ||!Boolean.FALSE.equals(r.opt("objectiveComplete"))||!Boolean.TRUE.equals(r.opt("blocked"))
            ||"objective_completion_invalid".equals(r.opt("blockKind")))return UNKNOWN;
        JSONObject boundary=r.optJSONObject("policyBoundary");
        if("native-profile".equals(r.opt("blockKind"))||boundary!=null&&Boolean.FALSE.equals(boundary.opt("renewableByPrimitiveGrant"))
            ||"incomplete-profile".equals(r.opt("state")))return "The current language rules don’t support this request yet.";
        if("suspended".equals(r.opt("state"))){
            if("cognition.language.learn".equals(op))return retainedLearningProgress(r,pausedLearning);
            return "Unfinished: "+label(op)+".";
        }
        if(pausedLearning)return UNKNOWN;
        return switch(op){
            case "cognition.language.translate" -> translation(r);
            case "cognition.language.parse" -> interpretation(r,"");
            case "cognition.language.document.acquire" -> document(r);
            case "cognition.language.document.question" -> documentQuestion(r);
            case "cognition.language.realize" -> wording(r,"wording suggestion");
            case "cognition.language.learn","cognition.language.acquire" -> learning(r,op.endsWith(".learn"));
            case "cognition.language.acquire_conllu" -> {
                JSONObject acquired=r.optJSONObject("acquisition");
                yield limited(r)&&acquired!=null&&r.opt("state") instanceof String state&&state.equals(acquired.opt("state"))
                    ?learning(acquired,false):UNKNOWN;
            }
            case "cognition.language.inspect" -> limited(r)&&"asterion.control.language.capabilities/1".equals(r.opt("schema"))
                ?"This capability list does not establish language understanding.":UNKNOWN;
            case "cognition.language.bootstrap" -> limited(r)&&"acquired-bootstrap".equals(r.opt("state"))
                &&Boolean.FALSE.equals(r.opt("independentBroadQualification"))&&r.optJSONObject("model")!=null
                ?"Starter vocabulary and rules are available. General language ability is not verified.":UNKNOWN;
            case "cognition.language.extend_lexicon" -> "acquired".equals(r.opt("state"))&&Boolean.FALSE.equals(r.opt("generalLanguageQualified"))
                &&Boolean.FALSE.equals(r.opt("canonicalWrite"))&&r.optJSONObject("model")!=null
                ?"A vocabulary update was proposed. No permanent change was confirmed.":UNKNOWN;
            case "cognition.language.retract" -> {
                if("needs-reacquisition".equals(r.opt("state"))&&Boolean.TRUE.equals(r.opt("invalidated")))
                    yield "The language rules depend on an excluded source. Rebuild them from the remaining evidence.";
                yield "unchanged".equals(r.opt("state"))&&Boolean.FALSE.equals(r.opt("invalidated"))
                    ?"No matching source dependency was found.":UNKNOWN;
            }
            case "cognition.language.acquire_corpus_morphology" -> {
                Object count=r.opt("lexicalObservationCount");
                if(!limited(r)||!Boolean.FALSE.equals(r.opt("selectionUsedToFit"))
                    ||!(count instanceof Integer||count instanceof Long)||((Number)count).longValue()<0)yield UNKNOWN;
                long total=((Number)count).longValue();
                yield total+(total==1?" word form":" word forms")+" examined. Broader coverage is not verified.";
            }
            case "cognition.language.acquire_morphology" -> Boolean.FALSE.equals(r.opt("canonicalWrite"))
                &&Boolean.FALSE.equals(r.opt("generalLanguageQualified"))&&r.optJSONObject("model")!=null
                ?"A word form update was proposed. No permanent change was confirmed.":UNKNOWN;
            case "cognition.language.import_conllu" -> imported(r);
            case "cognition.language.import_corpus_lexical" -> importedLexical(r);
            case "cognition.language.verify_tree" -> "verified-semantic-derivation".equals(r.opt("state"))
                &&Boolean.FALSE.equals(r.opt("worldFactVerified"))?"The derivation was checked. Its meaning is not a verified fact.":UNKNOWN;
            default -> UNKNOWN;
        };
    }
    private static boolean sourceOnly(JSONObject r){
        return Boolean.FALSE.equals(r.opt("sourceTruthIndependentlyEstablished"))
            &&Boolean.FALSE.equals(r.opt("externalEffectsAuthorized"))
            &&Boolean.FALSE.equals(r.opt("independentQualification"));
    }
    private static String document(JSONObject r){
        if(!sourceOnly(r)||!"completed".equals(r.opt("state"))||!Boolean.TRUE.equals(r.opt("complete")))return UNKNOWN;
        JSONArray records=r.optJSONArray("records"),facts=r.optJSONArray("facts"),rules=r.optJSONArray("rules");
        JSONObject progress=r.optJSONObject("progress");
        if(records==null||facts==null||rules==null||progress==null)return UNKNOWN;
        Object unknown=progress.opt("unresolvedSegments");
        if(!(unknown instanceof Integer||unknown instanceof Long))return UNKNOWN;
        long count=((Number)unknown).longValue();
        if(count<0||count>records.length())return UNKNOWN;
        return records.length()+" source passages reviewed; "+facts.length()+" conditional claims, "+
            rules.length()+" conditional rules, "+count+" unresolved. Source truth is not verified.";
    }
    private static String documentQuestion(JSONObject r){
        if(!sourceOnly(r))return UNKNOWN;
        if("blocked".equals(r.opt("state")))return "The document question could not be resolved from the acquired language evidence.";
        if(!"completed".equals(r.opt("state"))||!Boolean.TRUE.equals(r.opt("complete"))||
            !Boolean.TRUE.equals(r.opt("proofReplayCompleted"))||r.optJSONObject("answer")==null)return UNKNOWN;
        return "conditional".equals(r.optJSONObject("answer").opt("status"))
            ?"Conditional document evidence was found and its proof replayed. Source truth is not verified."
            :"Document evidence was checked. The exact receipt shows any support, gaps or contradictions; source truth is not verified.";
    }
    private static boolean limited(JSONObject r){
        return r!=null&&Boolean.FALSE.equals(r.opt("generalLanguageQualified"))&&Boolean.FALSE.equals(r.opt("worldFactsAsserted"));
    }
    private static boolean unique(JSONObject r){
        if(!limited(r)||!"understood".equals(r.opt("state"))||!Boolean.TRUE.equals(r.opt("completeSearch")))return false;
        JSONArray rows=r.optJSONArray("interpretations");
        return rows!=null&&rows.length()==1&&rows.optJSONObject(0)!=null&&Boolean.TRUE.equals(rows.optJSONObject(0).opt("surfaceReplayed"));
    }
    private static String interpretation(JSONObject r,String subject){
        if(!limited(r)||!Boolean.TRUE.equals(r.opt("completeSearch")))return UNKNOWN;
        JSONArray rows=r.optJSONArray("interpretations");
        if(rows==null)return UNKNOWN;
        if("ambiguous".equals(r.opt("state"))&&rows.length()>1)return subject+"More than one interpretation fits. Clarify the intended meaning.";
        if("unresolved".equals(r.opt("state"))&&rows.length()==0)return subject+"No interpretation matched the available rules.";
        return unique(r)?subject+"One interpretation fits the available rules. It is not a verified fact.":UNKNOWN;
    }
    private static String wording(JSONObject r,String kind){
        if(!limited(r))return UNKNOWN;
        JSONArray candidates=r.optJSONArray("alternatives");
        if("unresolved".equals(r.opt("state"))&&candidates!=null&&candidates.length()==0&&r.isNull("selected")&&r.isNull("text"))
            return "No wording matched the available rules.";
        if(!"realized".equals(r.opt("state"))||candidates==null||candidates.length()==0
            ||r.optJSONObject("selected")==null||!(r.opt("text") instanceof String text)||text.isEmpty())return UNKNOWN;
        return "A "+kind+" is available. Its accuracy is not verified.";
    }
    private static String translation(JSONObject r){
        if(!Boolean.FALSE.equals(r.opt("generalTranslationQualified"))||!Boolean.FALSE.equals(r.opt("worldFactsAsserted")))return UNKNOWN;
        JSONObject source=r.optJSONObject("source"),target=r.optJSONObject("translation");
        if("parse".equals(r.opt("stage"))&&source!=null&&r.opt("state") instanceof String state
            &&state.equals(source.opt("state"))&&Boolean.FALSE.equals(r.opt("semanticTransfer"))&&r.isNull("translation"))
            return interpretation(source,"Source text: ");
        if(!"generate".equals(r.opt("stage"))||!Boolean.TRUE.equals(r.opt("semanticTransfer"))||!unique(source)
            ||target==null||!(r.opt("state") instanceof String state)||!state.equals(target.opt("state")))return UNKNOWN;
        String summary=wording(target,"candidate translation");
        return "unresolved".equals(state)&&!UNKNOWN.equals(summary)?"Target language: "+summary:summary;
    }
    private static String learning(JSONObject r,boolean phased){
        if(r==null||!Boolean.FALSE.equals(r.opt("generalLanguageQualified")))return UNKNOWN;
        if("evaluation-pending".equals(r.opt("state")))return "The check against supplied examples is unfinished.";
        if(phased&&!"done".equals(r.opt("phase")))return UNKNOWN;
        if("unresolved".equals(r.opt("state")))return "The supplied examples did not establish a language fit.";
        JSONArray examples=r.optJSONArray("semanticSelection");
        if(!"fitted".equals(r.opt("state"))||!"fitted".equals(r.opt("surfaceSelectionState"))
            ||!Boolean.TRUE.equals(r.opt("semanticSelectionExact"))||!Boolean.FALSE.equals(r.opt("selectionParametersUpdated"))
            ||examples==null||examples.length()==0)return UNKNOWN;
        return "A fit was reported for the supplied examples. General language ability is not verified.";
    }
    private static Long progressCount(JSONObject progress,String key){
        Object value=progress.opt(key);
        if(!(value instanceof Long||value instanceof Integer))return null;
        long count=((Number)value).longValue();return count<0?null:count;
    }
    private static String retainedLearningProgress(JSONObject r,boolean paused){
        if(!limited(r)||!Boolean.FALSE.equals(r.opt("selectionParametersUpdated"))
            ||!Boolean.TRUE.equals(r.opt("continuationInTaskCheckpoint"))
            ||!"resource-admission".equals(r.opt("blockKind"))||!r.isNull("model"))return "Unfinished: Language learning.";
        JSONObject p=r.optJSONObject("progress");
        if(p==null)return UNKNOWN;
        Long rows=progressCount(p,"importedObservations"),fit=progressCount(p,"committedInductionSteps");
        Long checked=progressCount(p,"selectionCursor"),work=progressCount(p,"totalWork");
        if(rows==null||fit==null||checked==null||work==null||rows>work||fit>work||checked>rows)return UNKNOWN;
        String stage=switch(r.optString("phase")){
            case "sources" -> "Source alignment";
            case "induction" -> "Grammar fitting";
            case "semantics" -> "Semantic fitting";
            case "selection" -> "Independent comparison";
            default -> null;
        };
        if(stage==null)return UNKNOWN;
        return (paused?"Paused with saved progress. ":"Unfinished. ")+stage+": "+rows+" aligned observations, "
            +fit+" grammar steps, "+checked+" selection examples checked. General language ability is not verified.";
    }
    private static String importedLexical(JSONObject r){
        JSONArray rows=r.optJSONArray("observations"),issues=r.optJSONArray("unresolvedAlignments");
        if(!limited(r)||!"imported".equals(r.opt("state"))||!Boolean.FALSE.equals(r.opt("selectionUsedToFit"))
            ||!Boolean.FALSE.equals(r.opt("canonicalWrite"))||rows==null||issues==null)return UNKNOWN;
        return rows.length()+" exact original word-form observations imported; "+issues.length()
            +(issues.length()==1?" source sentence has":" source sentences have")+" unresolved alignments. This does not establish text understanding.";
    }
    private static String imported(JSONObject r){
        JSONArray rows=r.optJSONArray("observations");
        if(!"imported".equals(r.opt("state"))||!Boolean.FALSE.equals(r.opt("rawTextUnderstood"))
            ||!Boolean.FALSE.equals(r.opt("worldFactsAsserted"))||rows==null)return UNKNOWN;
        JSONArray rejected=r.optJSONArray("unresolvedAlignments");
        String skipped=rejected==null||rejected.length()==0?"":" "+rejected.length()+(rejected.length()==1?" sentence":" sentences")+" skipped.";
        return rows.length()+(rows.length()==1?" observation":" observations")+" imported."+skipped+" This does not establish text understanding.";
    }
}
