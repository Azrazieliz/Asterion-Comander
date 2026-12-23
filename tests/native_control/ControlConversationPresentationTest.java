package com.asterion.control;
import org.json.JSONArray;
import org.json.JSONObject;

/** Synthetic native shapes only. Source content and draft answers are tripwires. */
public final class ControlConversationPresentationTest {
    private static final String SECRET="private-fixture-source";
    private static final String DRAFT="first clause only";
    private static void check(boolean ok,String message){if(!ok)throw new AssertionError(message);}
    private static JSONObject result(String state,String status,boolean complete)throws Exception{
        return new JSONObject().put("schema","asterion.control.interaction-result/1")
            .put("state",state).put("phase",complete?"done":"realize")
            .put("objectiveComplete",complete).put("blocked",false).put("ok",true)
            .put("answer",DRAFT)
            .put("answers",new JSONObject().put("status",status).put("closureComplete",true))
            .put("context",new JSONObject().put("sourceDependencies",new JSONArray().put(SECRET)))
            .put("interpretations",new JSONArray().put(new JSONObject().put("text",SECRET)));
    }
    private static String incomplete(JSONObject value)throws Exception{
        String before=value.toString();
        ControlCognitivePresentation.Reply reply=ControlCognitiveResult.reply("cognition.converse",value);
        String chat=reply.text();
        check(!"completed".equals(reply.state()),"Incomplete interaction marked complete in chat history");
        check(reply.equals(ControlCognitiveResult.reply("cognition.interact",value)),"Recovered and immediate states disagree");
        check(!chat.isBlank()&&!chat.contains(DRAFT)&&!chat.contains(SECRET),"Incomplete answer or private context was shown in chat");
        check(chat.equals(ControlCognitiveResult.render("cognition.interact",value)),"Chat entry points disagree");
        check(chat.equals(ControlCognitivePresentation.render(value,1200)),"Native work did not preserve the same qualification");
        check(before.equals(value.toString()),"Presentation mutated the evidence receipt");
        return chat.toLowerCase(java.util.Locale.ROOT);
    }
    private static void structuredProof()throws Exception{
        JSONObject pattern=new JSONObject().put("predicate","comparison_left_only_paths").put("arguments",new JSONArray().put("comparison")
            .put(new JSONObject().put("files",new JSONObject().put("var","paths")))).put("negative",false);
        JSONArray actualPaths=new JSONArray().put("src/old.py").put("src/other.py");
        JSONObject atom=new JSONObject().put("predicate","comparison_left_only_paths").put("arguments",new JSONArray().put("comparison")
            .put(new JSONObject().put("files",actualPaths))).put("negative",false);
        JSONObject witness=new JSONObject().put("atom",atom).put("epistemic","observed").put("supportsRequestedPolarity",true)
            .put("sources",new JSONArray().put("actual-source"));
        JSONObject query=result("unresolved","supported",false)
            .put("meaning",new JSONObject().put("act","query").put("composition","exact-source-reference/1").put("atoms",new JSONArray().put(pattern)))
            .put("grounding",new JSONObject().put("utteranceSource","actual-question").put("worldEffectsExecuted",false))
            .put("contextInterpretation",new JSONObject().put("schema","asterion.control.context-interpretation/1").put("state","inferred-read-only")
                .put("utteranceSource","actual-question").put("basis","owner-confirmed-contextual-alias").put("symbolicallyVerified",true));
        query.getJSONObject("answers").put("conjuncts",new JSONArray().put(new JSONObject().put("query",pattern).put("status","supported")))
            .put("conflicts",new JSONArray()).put("solutions",new JSONArray().put(new JSONObject().put("bindings",new JSONObject().put("paths",actualPaths))
                .put("evidence",new JSONArray().put(witness))));
        String visible=ControlCognitivePresentation.interaction(query).text();
        check(visible.contains("src/old.py")&&visible.contains("src/other.py")&&visible.contains("matches are supported"),"Actual structured path proof was not displayed");
        JSONObject substituted=new JSONObject(query.toString());
        substituted.getJSONObject("answers").getJSONArray("solutions").getJSONObject(0).getJSONObject("bindings").put("paths",new JSONArray().put("invented.py"));
        String refused=ControlCognitivePresentation.interaction(substituted).text();
        check(!refused.contains("invented.py")&&!refused.contains("src/old.py"),"Substituted structured value was displayed despite mismatched source proof");
        JSONObject ungrounded=new JSONObject(query.toString());
        ungrounded.getJSONObject("answers").getJSONArray("solutions").getJSONObject(0).getJSONObject("bindings").put("paths",new JSONArray().put(new JSONObject().put("var","hidden")));
        check(!ControlCognitivePresentation.interaction(ungrounded).text().contains("hidden"),"Unresolved nested value was presented as a verified result");
    }
    private static void constrainedProof()throws Exception{
        JSONObject pattern=new JSONObject().put("predicate","read").put("arguments",new JSONArray().put("actual").put(new JSONObject().put("var","object"))).put("negative",false);
        JSONObject atom=new JSONObject().put("predicate","read").put("arguments",new JSONArray().put("actual").put("memory")).put("negative",false);
        JSONObject witness=new JSONObject().put("atom",atom).put("epistemic","observed").put("supportsRequestedPolarity",true).put("sources",new JSONArray().put("actual-source"));
        JSONObject query=result("unresolved","supported",false)
            .put("meaning",new JSONObject().put("act","query").put("composition","exact-source-reference/1").put("atoms",new JSONArray().put(pattern)).put("excludedBinding","source"))
            .put("grounding",new JSONObject().put("utteranceSource","actual-question").put("worldEffectsExecuted",false))
            .put("contextInterpretation",new JSONObject().put("schema","asterion.control.context-interpretation/1").put("state","inferred-read-only")
                .put("utteranceSource","actual-question").put("basis","owner-confirmed-contextual-alias").put("symbolicallyVerified",true));
        query.getJSONObject("answers").put("conjuncts",new JSONArray().put(new JSONObject().put("query",pattern).put("status","supported")))
            .put("conflicts",new JSONArray()).put("solutions",new JSONArray().put(new JSONObject().put("bindings",new JSONObject().put("object","memory"))
                .put("evidence",new JSONArray().put(witness))));
        String visible=ControlCognitivePresentation.interaction(query).text();
        check(visible.contains("Excluding")&&visible.contains("memory")&&visible.contains("matches are supported"),"The original acquired exclusion was not shown with the verified answer");
        JSONObject broadened=new JSONObject(query.toString()),solution=broadened.getJSONObject("answers").getJSONArray("solutions").getJSONObject(0);
        solution.getJSONObject("bindings").put("object","source");
        solution.getJSONArray("evidence").getJSONObject(0).getJSONObject("atom").getJSONArray("arguments").put(1,"source");
        check(!ControlCognitivePresentation.interaction(broadened).text().contains("matches are supported"),
            "A source-backed value excluded by the original native query was presented as a verified answer");
    }
    public static void main(String[] args)throws Exception{
        structuredProof();
        constrainedProof();
        JSONObject partial=result("suspended","supported",false).put("blockKind","resource-admission");
        String waiting=incomplete(partial);
        check("suspended".equals(ControlCognitiveResult.reply("cognition.converse",partial).state()),"Lost suspended task state");
        check(waiting.contains("resource")&&!waiting.contains("saved")&&!waiting.contains("retained"),"Suspension invented durable storage");
        partial.put("continuationInTaskCheckpoint",true);
        check(incomplete(partial).contains("saved"),"Confirmed continuation omitted from receipt");
        JSONObject saveFailed=new JSONObject(partial.toString()).put("continuationSaved",false);
        check(!incomplete(saveFailed).contains("saved"),"A conflicting persistence receipt was ignored");
        JSONObject profile=result("suspended","",false).put("blockKind","resource-admission")
            .put("blocker",new JSONObject().put("policyBoundary",new JSONObject()
                .put("renewableByPrimitiveGrant",false).put("diagnostic",SECRET)));
        check(incomplete(profile).contains("language"),"An incompatible language profile became a resource wait");
        partial.put("retention","volatile-history-disabled");
        String transientText=incomplete(partial);
        check(transientText.contains("history")&&transientText.contains("not saved")&&!transientText.contains("native work"),
            "History-off suspension was presented as durable work");
        JSONObject cancelled=result("answered","supported",true).put("taskState","cancelled");
        check(incomplete(cancelled).contains("cancel"),"Cancellation lost to prior payload");
        check("cancelled".equals(ControlCognitiveResult.reply("cognition.converse",cancelled).state()),"Cancellation state lost");
        check(incomplete(result("answered","supported",true).put("taskState","paused")).contains("paused"),"Pause lost to prior payload");
        check(incomplete(result("awaiting-action","supported",false)).contains("execution"),"A plan was presented as executed");
        check(incomplete(result("unresolved","inconsistent",false).put("blocker",new JSONObject().put("kind","expressive-knowledge")))
            .contains("conflict"),"Conflicting evidence hidden behind a wording failure");
        JSONObject conflict=result("answered","supported",true);
        conflict.getJSONObject("answers").put("conflicts",new JSONArray().put(SECRET));
        check(incomplete(conflict).contains("conflict"),"Unresolved conflict promoted by the outer success flag");
        JSONObject unknown=result("unresolved","unknown",false);
        unknown.getJSONObject("answers").put("hypotheses",new JSONArray().put(SECRET)).put("hypothesesAreFacts",false);
        String missing=incomplete(unknown);
        check(missing.contains("enough evidence")&&!missing.contains("refuted"),"Absence of evidence became a refutation");
        JSONObject detail=new JSONObject().put("kind","named-reference").put("slot",1).put("part",2)
            .put("surface","lark").put("mention","0:1:1").put("options",new JSONArray().put("actor:a").put("actor:b"));
        JSONObject pending=new JSONObject().put("source","current-choice").put("requestSource","original-query")
            .put("detail",new JSONObject(detail.toString()));
        JSONObject referent=result("unresolved","",false).put("contextRecordId","record").put("grounding",
            new JSONObject().put("utteranceSource","current-choice")).put("blocker",new JSONObject().put("kind","reference-resolution").put("detail",detail));
        referent.getJSONObject("context").put("discourse",new JSONObject().put("clarification",pending));
        String choice=incomplete(referent);
        check(choice.contains("object in part 2")&&choice.contains("2) actor:b"),"Chat hid the precise reference occurrence or its stable option numbers");
        pending.getJSONObject("detail").put("options",new JSONArray().put("actor:b").put("actor:a"));
        check(!incomplete(referent).contains("actor:b"),"Chat numbered a different order than the resumable blocker");
        check(incomplete(result("unresolved","",false).put("blocker",new JSONObject().put("kind","reference-source-deleted")))
            .contains("please ask again"),"Deleted selection source was not explained");
        JSONObject ambiguous=result("unresolved","",false).put("blocker",new JSONObject().put("kind","linguistic-evidence")
            .put("detail",new JSONObject().put("state","ambiguous").put("interpretations",new JSONArray().put(SECRET))));
        check(incomplete(ambiguous).contains("more than one"),"Ambiguity became generic missing evidence");
        check(incomplete(result("unresolved","",false).put("blocker",new JSONObject().put("kind","linguistic-or-formal-evidence")))
            .contains("rephrase"),"Unrecognized language offered no way forward");
        for(String flag:new String[]{"objectiveComplete","ok","blocked"}){
            JSONObject malformed=result("answered","supported",true);
            malformed.put(flag,flag.equals("blocked")?"false":"true");
            incomplete(malformed);
        }
        incomplete(result("answered","supported",true).put("phase","realize"));
        incomplete(result("answered","supported",true).put("answer",new JSONObject().put("text",SECRET)));
        JSONObject unfinished=result("answered","supported",true);
        unfinished.getJSONObject("answers").put("closureComplete",false);
        incomplete(unfinished);
        JSONObject nested=result("answered","supported",true);
        incomplete(new JSONObject().put("ok",true).put("objectiveComplete",false).put("result",nested));
        incomplete(new JSONObject().put("ok",false).put("result",nested));
        incomplete(new JSONObject().put("status","blocked").put("result",nested));
        for(String status:new String[]{"supported","refuted","formal-computed"}){
            String expected="7 + 4 = 11\nA complete answer. ✓";
            JSONObject exact=result("answered",status,true).put("answer",expected).put("taskState","completed");
            check(expected.equals(ControlCognitiveResult.render("cognition.converse",exact)),"A complete answer changed");
            ControlCognitivePresentation.Reply ready=ControlCognitiveResult.reply("cognition.interact",exact);
            check("completed".equals(ready.forDelivery(false).state()),"Valid completion lost");
            check("cancelled".equals(ready.forDelivery(true).state())&&!ready.forDelivery(true).text().contains("7 +"),
                "Stop before UI delivery left a stale answer in chat");
            check(expected.equals(ControlCognitivePresentation.render(new JSONObject().put("ok",true).put("result",exact))),
                "Completed native envelope was not presented");
            for(int n=0;n<expected.length();n++){
                String shown=ControlCognitivePresentation.render(exact,n);
                check(shown.length()<=n&&!shown.contains("7 +"),"Tiny preview cut an answer into a false result");
            }
            check(expected.equals(ControlCognitivePresentation.render(exact,expected.length())),"Exact fit shortened");
        }
        JSONObject translated=result("answered","translated",true).put("answer","Nexus utilise memory.").put("responseLanguage","fr")
            .put("meaning",new JSONObject().put("act","translate").put("targetLanguage","fr"))
            .put("grounding",new JSONObject().put("worldEffectsExecuted",false));
        translated.getJSONObject("answers").put("targetLanguage","fr").put("semanticTransfer",true)
            .put("worldFactsAsserted",false).put("generalTranslationQualified",false);
        check("Nexus utilise memory.".equals(ControlCognitiveResult.reply("cognition.converse",translated).text())&&
            "completed".equals(ControlCognitiveResult.reply("cognition.interact",translated).state()),"Verified native translation hidden from Chat");
        JSONObject unverifiedTranslation=new JSONObject(translated.toString());
        unverifiedTranslation.getJSONObject("answers").put("semanticTransfer",false);
        check(!ControlCognitiveResult.reply("cognition.converse",unverifiedTranslation).text().contains("Nexus utilise memory."),"Unverified translation displayed");
        JSONObject inventory=result("answered","capability-inventory",true).put("answer","Available mechanisms: exact arithmetic.")
            .put("meaning",new JSONObject().put("act","invoke")).put("plan",new JSONObject().put("kind","catalog").put("resource","capabilities"))
            .put("grounding",new JSONObject().put("worldEffectsExecuted",false));
        inventory.getJSONObject("answers").put("observedAtMs",123L).put("independentlyQualified",false).put("externalEffectsAuthorized",false);
        check("completed".equals(ControlCognitiveResult.reply("cognition.interact",inventory).state())&&
            ControlCognitiveResult.reply("cognition.interact",inventory).text().equals(inventory.getString("answer")),"Live catalog hidden from Chat");
        inventory.getJSONObject("answers").put("independentlyQualified",true);
        check(!ControlCognitiveResult.reply("cognition.interact",inventory).text().contains("Available mechanisms"),"Capability presentation exaggerated qualification");
        JSONObject rule=result("answered","attributed-rule-retained",true).put("answer",JSONObject.NULL);
        check(ControlCognitiveResult.render("cognition.converse",rule).contains("attributed"),"Rule promoted to an observed fact");
        JSONObject bare=new JSONObject().put("state","paused").put("objectiveComplete",false).put("taskId","synthetic");
        ControlCognitivePresentation.Reply paused=ControlCognitiveResult.reply("cognition.converse",bare);
        check("suspended".equals(paused.state())&&!paused.text().contains("saved"),"A task ID alone became storage evidence");
        JSONObject untyped=new JSONObject().put("answer",DRAFT).put("objectiveComplete",true);
        check(!ControlCognitiveResult.render("cognition.interact",untyped).contains(DRAFT),"Untyped result promoted to a complete answer");
        JSONObject ordinary=new JSONObject().put("result",17);
        ControlCognitivePresentation.Reply other=ControlCognitiveResult.reply("foundation.evaluate",ordinary);
        check("completed".equals(other.state())&&other.text().contains("17"),"Non-conversation operation changed");
        System.out.println("control_conversation_presentation_passed");
    }
}
