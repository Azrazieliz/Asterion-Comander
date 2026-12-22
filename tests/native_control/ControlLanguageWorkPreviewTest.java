package com.asterion.control;

import org.json.JSONArray;
import org.json.JSONObject;

/** Host / language v1 shapes with synthetic source, wording and receipt traps. */
public final class ControlLanguageWorkPreviewTest {
    private static final String SECRET="private-fixture-source";
    private static final String DRAFT="unverified-fixture-wording";
    private static final String OP="cognition.language.";
    private static int cases;
    private static void check(boolean value,String issue){if(!value)throw new AssertionError(issue);}
    private static JSONObject task(String operation,JSONObject receipt)throws Exception{
        return new JSONObject().put("operation",OP+operation).put("status","blocked").put("objectiveComplete",false)
            .put("request",new JSONObject().put("text",SECRET))
            .put("result",receipt.put("ok",true).put("objectiveComplete",false).put("blocked",true)
                .put("hostSchema","asterion.control.host-cognition/1").put("blockKind","independent-evidence-or-competence")
                .put("diagnostic",SECRET).put("verificationDiagnostic",SECRET).put("model",new JSONObject().put("source",SECRET)));
    }
    private static JSONObject evidence(String state)throws Exception{
        return new JSONObject().put("state",state).put("generalLanguageQualified",false).put("worldFactsAsserted",false);
    }
    private static JSONObject parse(String state,int count)throws Exception{
        JSONArray rows=new JSONArray();
        for(int i=0;i<count;i++)rows.put(new JSONObject().put("surfaceReplayed",true).put("meaning",SECRET));
        return evidence(state).put("interpretations",rows).put("completeSearch",!"suspended".equals(state));
    }
    private static JSONObject wording(String state)throws Exception{
        if("unresolved".equals(state))return evidence(state).put("selected",JSONObject.NULL).put("alternatives",new JSONArray()).put("text",JSONObject.NULL);
        JSONObject selected=new JSONObject().put("text",DRAFT).put("tree",SECRET).put("evidence",SECRET);
        return evidence(state).put("selected",selected).put("alternatives",new JSONArray().put(selected)).put("text",DRAFT);
    }
    private static JSONObject translation(String state,JSONObject source,JSONObject target)throws Exception{
        return new JSONObject().put("state",state).put("source",source).put("stage",target==null?"parse":"generate")
            .put("translation",target==null?JSONObject.NULL:target).put("semanticTransfer",target!=null)
            .put("generalTranslationQualified",false).put("worldFactsAsserted",false);
    }
    private static void preview(JSONObject task,String... expected)throws Exception{
        String before=task.toString(),operation=task.getString("operation");
        for(int limit:new int[]{1200,50000}){
            String text=ControlLanguageWorkPreview.render(operation,task,limit);
            check(text!=null&&!text.isBlank()&&text.length()<=limit,"A language result fell back to the raw receipt");
            check(!text.contains(SECRET)&&!text.contains(DRAFT)&&!text.contains("{"),"Private evidence or draft was displayed");
            for(String fragment:expected)check(text.toLowerCase(java.util.Locale.ROOT).contains(fragment),"Missing "+fragment+": "+text);
        }
        check(before.equals(task.toString()),"Presentation changed retained evidence");cases++;
    }
    public static void main(String[] args)throws Exception{
        JSONObject suspended=task("translate",translation("suspended",parse("understood",1),wording("suspended"))
            .put("suspension","work"));
        preview(suspended,"translation","unfinished");
        JSONObject profile=suspended.getJSONObject("result").put("policyBoundary",new JSONObject()
            .put("renewableByPrimitiveGrant",false).put("diagnostic",SECRET));
        preview(suspended,"language","support");
        profile.remove("policyBoundary");
        preview(task("translate",translation("ambiguous",parse("ambiguous",2),null)),"more than one","source");
        preview(task("translate",translation("unresolved",parse("unresolved",0),null)),"source","no interpretation");
        preview(task("translate",translation("unresolved",parse("understood",1),wording("unresolved"))),"target","no wording");
        preview(task("translate",translation("realized",parse("understood",1),wording("realized"))),"candidate translation","not verified");
        preview(task("translate",translation("realized",parse("ambiguous",2),wording("realized"))),"not confirmed");
        preview(task("translate",translation("realized",parse("understood",1),wording("realized")).put("semanticTransfer","true")),"not confirmed");
        preview(task("parse",parse("understood",1)),"one interpretation","not a verified fact");
        preview(task("parse",parse("ambiguous",2)),"more than one");
        preview(task("parse",parse("unresolved",0)),"no interpretation");
        preview(task("parse",parse("understood",2)),"not confirmed");
        preview(task("parse",parse("understood",1).put("completeSearch","true")),"not confirmed");
        for(String reason:new String[]{"objective_completion_invalid","durability_uncertain","dependency_input_deleted","reconciliation_required"}){
            preview(task("parse",parse("understood",1)).put("reason",reason),"not confirmed");
        }
        preview(task("parse",parse("understood",1)).put("status","completed"),"not confirmed");
        preview(task("realize",wording("realized")),"wording suggestion","not verified");
        preview(task("realize",wording("suspended")),"unfinished");
        JSONObject learned=evidence("fitted").put("phase","done").put("semanticSelectionExact",true)
            .put("surfaceSelectionState","fitted").put("selectionParametersUpdated",false)
            .put("semanticSelection",new JSONArray().put(new JSONObject().put("exact",true).put("observation",SECRET)));
        preview(task("learn",learned),"supplied examples","not verified");
        preview(task("learn",learned.put("semanticSelectionExact",false)),"not confirmed");
        preview(task("learn",learned.put("semanticSelectionExact",true).put("phase","selection")),"not confirmed");
        preview(task("import_conllu",evidence("imported").put("observations",new JSONArray().put(SECRET))
            .put("rawTextUnderstood",false)),"1 observation","understanding");
        preview(task("import_conllu",evidence("imported").put("observations",new JSONArray())
            .put("unresolvedAlignments",new JSONArray().put(new JSONObject().put("document",SECRET)))
            .put("rawTextUnderstood",false)),"0 observations","1 sentence skipped");
        preview(task("acquire_conllu",evidence("unresolved").put("acquisition",learned.put("phase","done"))),"not confirmed");
        preview(task("acquire_conllu",evidence("fitted").put("acquisition",learned)),"supplied examples","not verified");
        preview(task("bootstrap",evidence("acquired-bootstrap").put("independentBroadQualification",false)),"starter vocabulary","not verified");
        preview(task("inspect",evidence("").put("schema","asterion.control.language.capabilities/1")),"capability list");
        preview(task("retract",new JSONObject().put("state","needs-reacquisition").put("invalidated",true)),"rebuild");
        preview(task("retract",new JSONObject().put("state","unchanged").put("invalidated",false)),"no matching");
        preview(task("extend_lexicon",evidence("acquired").put("canonicalWrite",false)),"vocabulary","no permanent");
        preview(task("verify_tree",evidence("verified-semantic-derivation").put("worldFactVerified",false)),"derivation","not a verified fact");
        for(String status:new String[]{"queued","failed","cancelled","paused","running"}){
            preview(task("parse",parse("understood",1)).put("status",status),"no current");
        }
        for(String key:new String[]{"ok","objectiveComplete","blocked","hostSchema"}){
            JSONObject malformed=task("parse",parse("understood",1));
            malformed.getJSONObject("result").put(key,"true");
            preview(malformed,"not confirmed");
        }
        JSONObject rejected=task("parse",parse("understood",1));
        rejected.getJSONObject("result").put("hostRejectedResult",true).put("legacyReturn",SECRET);
        preview(rejected,"not confirmed");
        preview(task("parse",parse("understood",1)).put("reason","reconciled_objective_incomplete"),"not confirmed");
        JSONObject reviewed=new JSONObject().put("status","completed").put("operation",OP+"parse")
            .put("reason","independently_reconciled").put("result",new JSONObject().put("completed",true).put("content",SECRET));
        preview(reviewed,"independent review");
        preview(reviewed.put("objectiveComplete",false),"not confirmed");
        preview(task("acquire_corpus_morphology",evidence("fitted").put("selectionUsedToFit",false)
            .put("lexicalObservationCount",2)),"2 word forms","not verified");
        preview(task("acquire_corpus_morphology",evidence("fitted").put("selectionUsedToFit",false)
            .put("lexicalObservationCount","2")),"not confirmed");
        preview(task("acquire_morphology",evidence("fitted").put("canonicalWrite",false)),"word form","no permanent");
        JSONObject learningProgress=task("learn",evidence("suspended").put("phase","induction")
            .put("selectionParametersUpdated",false).put("continuationInTaskCheckpoint",true)
            .put("progress",new JSONObject().put("importedObservations",22).put("committedInductionSteps",7)
                .put("selectionCursor",0).put("totalWork",32)));
        learningProgress.getJSONObject("result").put("blockKind","resource-admission").put("model",JSONObject.NULL);
        preview(learningProgress,"grammar fitting","22 aligned observations","7 grammar steps","not verified");
        preview(learningProgress.put("status","paused").put("reason","checkpoint_paused"),"paused with saved progress","22 aligned observations");
        learningProgress.getJSONObject("result").getJSONObject("progress").put("selectionCursor",23);
        preview(learningProgress,"not confirmed");
        JSONObject lexical=task("import_corpus_lexical",evidence("imported").put("canonicalWrite",false)
            .put("selectionUsedToFit",false).put("observations",new JSONArray().put(SECRET).put(SECRET))
            .put("unresolvedAlignments",new JSONArray().put(SECRET)));
        preview(lexical,"2 exact original word-form observations","1 source sentence","does not establish");
        lexical.getJSONObject("result").put("canonicalWrite",true);preview(lexical,"not confirmed");
        JSONObject doc=new JSONObject().put("state","completed").put("complete",true)
            .put("sourceTruthIndependentlyEstablished",false).put("externalEffectsAuthorized",false)
            .put("independentQualification",false).put("records",new JSONArray().put(SECRET).put(SECRET))
            .put("facts",new JSONArray().put(SECRET)).put("rules",new JSONArray())
            .put("progress",new JSONObject().put("unresolvedSegments",1));
        preview(task("document.acquire",doc),"2 source passages","1 conditional claims","1 unresolved","not verified");
        JSONObject question=new JSONObject().put("state","completed").put("complete",true)
            .put("sourceTruthIndependentlyEstablished",false).put("externalEffectsAuthorized",false)
            .put("independentQualification",false).put("proofReplayCompleted",true)
            .put("answer",new JSONObject().put("status","conditional").put("evidence",SECRET));
        preview(task("document.question",question),"conditional document evidence","not verified");
        preview(task("document.question",question.put("sourceTruthIndependentlyEstablished",true)),"not confirmed");
        preview(task("future_operation",evidence("unknown").put("data",SECRET)),"not confirmed");
        preview(task("parse",parse("understood",1)).put("result",SECRET),"not confirmed");
        for(int i=-1;i<110;i++){
            String text=ControlLanguageWorkPreview.render(OP+"translate",suspended,i);
            check(text.length()<=Math.max(i,0)&&!text.contains(SECRET)&&!text.contains(DRAFT),"Truncated result changed the qualification");
        }
        check(ControlLanguageWorkPreview.render("memory.recall",suspended,1200)==null,"Unrelated operation intercepted");
        check(ControlLanguageWorkPreview.render("cognition.converse",suspended,1200)==null,"Conversation path intercepted");
        System.out.println(cases+" language work preview fixtures passed");
    }
}
