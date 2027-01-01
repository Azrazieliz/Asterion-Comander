package com.asterion.control;

import org.json.JSONArray;
import org.json.JSONObject;
import java.nio.charset.StandardCharsets;
import java.util.HashSet;
import java.util.Set;

/**
 * End-to-end result accounting shared by native Work, Chat and Elysium.
 * Native processing, a useful answer, completion of the original objective,
 * verified external effects and actual competence/transfer are independent
 * observations. A returned string, a proposed operation or successful JNI
 * return cannot establish any other dimension. This class confers no authority.
 */
final class ControlObjectiveOutcome {
    static final String SCHEMA="asterion.control.objective-outcome/1";
    static final String INTERACTION="asterion.control.interaction-result/1";
    private static final Set<String> PROCESS=Set.of("answered","unresolved","awaiting-action","suspended","deleted");
    private static final Set<String> ANSWER=Set.of("meaningful","partial","none");
    private static final Set<String> FULFILLMENT=Set.of("complete","partial","unresolved","awaiting-action","in-progress","deleted");
    private static final Set<String> EFFECT=Set.of("none","planned","observed","verified");
    private static final Set<String> QUALIFICATION=Set.of("unqualified","scoped","transfer-qualified");
    private static final Set<String> OBLIGATION=Set.of("fulfilled","conditional","unresolved","conflicting","deferred","awaiting-action");
    private ControlObjectiveOutcome(){}

    record View(boolean present,boolean valid,String processing,String answerState,String fulfillment,
                String effect,String qualification,boolean meaningful,boolean objectiveComplete,
                boolean verifiedExternalEffect,boolean independentCompetence,boolean transfer,
                boolean ownerSatisfied,int required,int fulfilled,String diagnostic){
        boolean partiallyAnswered(){return valid&&!objectiveComplete&&(meaningful||"partial".equals(answerState)||"partial".equals(fulfillment));}
        boolean speakUseful(){return valid&&meaningful&&!"deleted".equals(processing);}
        boolean awaitingAction(){return valid&&"awaiting-action".equals(fulfillment);}
        boolean suspended(){return valid&&"in-progress".equals(fulfillment);}
        String deliveryState(){return objectiveComplete?"completed":suspended()?"suspended":"unresolved";}
        String label(){
            if(!present)return "";
            if(!valid)return "Native completion evidence unavailable";
            if(objectiveComplete)return "Objective fulfilled";
            if(awaitingAction())return "Awaiting authorized action";
            if(suspended())return partiallyAnswered()?"Partial answer · continuing":"Processing incomplete";
            if(partiallyAnswered())return "Partial answer · objective incomplete";
            if("deleted".equals(fulfillment))return "Objective retired";
            return "Objective unresolved";
        }
    }
    private static View missing(){return new View(false,false,"","","","","",false,false,false,false,false,false,0,0,"legacy-receipt");}
    private static View invalid(String why){return new View(true,false,"","","","","",false,false,false,false,false,false,0,0,why);}
    static JSONObject interaction(JSONObject envelope){
        if(envelope==null)return null;
        if(INTERACTION.equals(envelope.opt("schema")))return envelope;
        JSONObject nested=envelope.optJSONObject("result");
        return nested!=null&&INTERACTION.equals(nested.opt("schema"))?nested:envelope;
    }
    private static boolean string(JSONObject row,String key){return row.opt(key) instanceof String&&!row.optString(key).isBlank();}
    private static boolean bool(JSONObject row,String key){return row.opt(key) instanceof Boolean;}
    private static boolean hash(Object value){return value instanceof String s&&s.matches("[a-f0-9]{64}");}
    private static String textDigest(String text)throws Exception{return NexusLibraryProtocol.hash(text.getBytes(StandardCharsets.UTF_8));}
    private static String source(JSONObject result){
        JSONObject grounding=result.optJSONObject("grounding");
        return grounding==null?"":grounding.optString("utteranceSource");
    }
    private static boolean exactSpan(JSONArray span){
        if(span==null||span.length()!=2||!(span.opt(0) instanceof Number a)||!(span.opt(1) instanceof Number b))return false;
        long start=a.longValue(),end=b.longValue();return start>=0&&end>=start&&a.doubleValue()==start&&b.doubleValue()==end;
    }
    private static boolean answerMatches(JSONObject result,JSONObject outcome)throws Exception{
        Object actual=result.opt("answer"),claimed=outcome.opt("answerSha256");
        if(actual instanceof String text&&!text.isEmpty())return hash(claimed)&&textDigest(text).equals(claimed)&&
            (!text.isBlank()||"none".equals(outcome.optString("answerState"))&&!Boolean.TRUE.equals(outcome.opt("meaningfulAnswerDelivered")));
        return (claimed==null||claimed==JSONObject.NULL||"".equals(claimed)||textDigest("").equals(claimed))&&
            "none".equals(outcome.optString("answerState"))&&!Boolean.TRUE.equals(outcome.opt("meaningfulAnswerDelivered"));
    }
    private static View validate(JSONObject result,JSONObject outcome,boolean host)throws Exception{
        if(result==null||outcome==null||!SCHEMA.equals(outcome.opt("schema")))return invalid("missing-or-incompatible-outcome");
        String process=outcome.optString("processingState"),answer=outcome.optString("answerState"),fulfillment=outcome.optString("fulfillmentState");
        String effect=outcome.optString("effectState"),qualification=outcome.optString("qualificationState");
        if(!PROCESS.contains(process)||!ANSWER.contains(answer)||!FULFILLMENT.contains(fulfillment)||!EFFECT.contains(effect)||!QUALIFICATION.contains(qualification))return invalid("unknown-outcome-dimension");
        for(String flag:new String[]{"objectiveComplete","meaningfulAnswerDelivered","verifiedExternalEffect","independentlyDemonstratedCompetence","successfulTransferEstablished","ownerSatisfactionEstablished"})
            if(!bool(outcome,flag))return invalid("outcome-flag-type");
        // Deleting an original utterance deliberately destroys its source
        // and clause witnesses. This exact tombstone is only a retired
        // processing observation; it must never revive the deleted source.
        if("deleted".equals(process)){
            JSONArray rows=outcome.optJSONArray("obligations");
            if(!"deleted".equals(result.opt("state"))||!"deleted".equals(result.opt("phase"))||!"deleted".equals(outcome.opt("phase"))||
                !"deleted".equals(fulfillment)||!"none".equals(answer)||!"none".equals(effect)||!"unqualified".equals(qualification)||
                !outcome.optString("objectiveId").equals(result.optString("objectiveId"))||!outcome.optString("originalSource","not-deleted").isEmpty()||
                !textDigest("").equals(outcome.opt("originalTextSha256"))||rows==null||rows.length()!=0||
                !answerMatches(result,outcome)||!source(result).isEmpty())return invalid("deleted-outcome-source-remained");
            for(String flag:new String[]{"objectiveComplete","meaningfulAnswerDelivered","verifiedExternalEffect","independentlyDemonstratedCompetence","successfulTransferEstablished","ownerSatisfactionEstablished"})
                if(!Boolean.FALSE.equals(outcome.opt(flag)))return invalid("deleted-outcome-claims-result");
            if(!Boolean.FALSE.equals(result.opt("objectiveComplete")))return invalid("deleted-objective-completion");
            return new View(true,true,process,answer,fulfillment,effect,qualification,false,false,false,false,false,false,0,0,"");
        }
        if(!string(outcome,"objectiveId")||!outcome.optString("objectiveId").equals(result.optString("objectiveId"))||
            !process.equals(result.optString("state"))||!outcome.optString("phase").equals(result.optString("phase"))||
            !string(outcome,"originalSource")||!outcome.optString("originalSource").equals(source(result))||
            !hash(outcome.opt("originalTextSha256"))||!answerMatches(result,outcome))return invalid("outcome-original-binding-changed");
        boolean complete=outcome.optBoolean("objectiveComplete"),meaningful=outcome.optBoolean("meaningfulAnswerDelivered"),
            verified=outcome.optBoolean("verifiedExternalEffect"),independent=outcome.optBoolean("independentlyDemonstratedCompetence"),
            transfer=outcome.optBoolean("successfulTransferEstablished"),satisfied=outcome.optBoolean("ownerSatisfactionEstablished");
        if(complete!="complete".equals(fulfillment)||!Boolean.valueOf(complete).equals(result.opt("objectiveComplete"))||
            complete&&Boolean.TRUE.equals(result.opt("blocked"))||complete&&!"answered".equals(process)||
            meaningful&&"none".equals(answer)||"meaningful".equals(answer)&&!meaningful||
            verified!="verified".equals(effect)||transfer&&(!independent||!"transfer-qualified".equals(qualification))||
            "transfer-qualified".equals(qualification)&&!transfer||"unqualified".equals(qualification)&&(independent||transfer)||
            "awaiting-action".equals(process)&&complete||"suspended".equals(process)&&complete||"deleted".equals(process)&&complete)
            return invalid("contradictory-outcome-dimensions");
        // Host-local evidence and native scope don't establish world effects
        // merely from a provider report, candidate or useful answer.
        JSONObject grounding=result.optJSONObject("grounding");
        if(!host&&verified&&(grounding==null||!Boolean.TRUE.equals(grounding.opt("worldEffectsExecuted"))))return invalid("effect-without-execution-evidence");
        JSONArray obligations=outcome.optJSONArray("obligations");if(obligations==null)return invalid("missing-original-obligations");
        Set<String> seen=new HashSet<>();int required=0,fulfilled=0;
        for(int i=0;i<obligations.length();i++){
            JSONObject row=obligations.optJSONObject(i);
            if(row==null||!string(row,"id")||!seen.add(row.optString("id"))||!exactSpan(row.optJSONArray("originalSpan"))||
                !hash(row.opt("originalClauseSha256"))||!bool(row,"required")||!OBLIGATION.contains(row.optString("state")))return invalid("original-obligation-binding");
            JSONArray evidence=row.optJSONArray("evidenceDigests");if(evidence==null)return invalid("missing-obligation-evidence");
            for(int j=0;j<evidence.length();j++)if(!(evidence.opt(j) instanceof String pin)||pin.isBlank())return invalid("invalid-obligation-evidence");
            if(row.optBoolean("required")){required++;if("fulfilled".equals(row.optString("state"))){if(evidence.length()==0)return invalid("fulfilled-obligation-without-evidence");fulfilled++;}}
        }
        if(complete&&(required==0||required!=fulfilled))return invalid("unfulfilled-required-original-obligation");
        return new View(true,true,process,answer,fulfillment,effect,qualification,meaningful,complete,verified,independent,transfer,satisfied,required,fulfilled,"");
    }
    static View inspect(JSONObject envelope){
        JSONObject result=interaction(envelope);if(result==null||!INTERACTION.equals(result.opt("schema")))return missing();
        JSONObject nativeOutcome=result.optJSONObject("objectiveOutcome"),hostOutcome=result.optJSONObject("hostObjectiveOutcome");
        if(nativeOutcome==null&&!result.has("objectiveOutcome")&&hostOutcome==null&&!result.has("hostObjectiveOutcome"))return missing();
        try{
            if(hostOutcome!=null){
                if(nativeOutcome==null||!SCHEMA.equals(nativeOutcome.opt("schema"))||!"asterion.control.host-observed-objective-outcome/1".equals(hostOutcome.opt("hostSchema"))||
                    !ControlCognitiveTasks.requestSha256(nativeOutcome).equals(hostOutcome.opt("nativeOutcomeSha256"))||
                    !nativeOutcome.optString("objectiveId").equals(hostOutcome.optString("objectiveId"))||
                    !nativeOutcome.optString("originalSource").equals(hostOutcome.optString("originalSource"))||
                    !nativeOutcome.optString("originalTextSha256").equals(hostOutcome.optString("originalTextSha256"))||
                    !hash(hostOutcome.opt("hostEvidenceSha256"))||!hostEvidenceDigest(result).equals(hostOutcome.opt("hostEvidenceSha256"))||
                    !Boolean.FALSE.equals(hostOutcome.opt("hostIntroducedAuthority")))return invalid("host-outcome-evidence-binding-changed");
                return validate(result,hostOutcome,true);
            }
            return validate(result,nativeOutcome,false);
        }catch(Exception malformed){return invalid("malformed-objective-outcome");}
    }
    /** Verify the actual owner wording as well as native source identity at
     * the live turn ingress. UI presentation may later retain only the pin. */
    static View inspectOwner(JSONObject envelope,JSONObject owner,String expectedSource){
        View view=inspect(envelope);if(!view.present()||!view.valid())return view;
        JSONObject result=interaction(envelope),outcome=result.optJSONObject("hostObjectiveOutcome");if(outcome==null)outcome=result.optJSONObject("objectiveOutcome");
        try{
            if("deleted".equals(view.processing()))return view;
            if(owner==null||!(owner.opt("text") instanceof String text)||!expectedSource.equals(outcome.opt("originalSource"))||
                !owner.optString("objectiveId").equals(outcome.optString("objectiveId")))return invalid("owner-objective-identity-changed");
            byte[] original=text.getBytes(StandardCharsets.UTF_8),trimmed=text.strip().getBytes(StandardCharsets.UTF_8);
            boolean full=textDigest(text).equals(outcome.opt("originalTextSha256")),strip=textDigest(text.strip()).equals(outcome.opt("originalTextSha256"));
            if(!full&&!strip)return invalid("owner-objective-witness-changed");byte[] bytes=full?original:trimmed;
            JSONArray obligations=outcome.getJSONArray("obligations");
            for(int i=0;i<obligations.length();i++){
                JSONObject row=obligations.getJSONObject(i);JSONArray span=row.getJSONArray("originalSpan");long a=span.getLong(0),z=span.getLong(1);
                if(a<0||z<a||z>bytes.length||!NexusLibraryProtocol.hash(java.util.Arrays.copyOfRange(bytes,(int)a,(int)z)).equals(row.opt("originalClauseSha256")))return invalid("owner-clause-span-changed");
            }
            return view;
        }catch(Exception malformed){return invalid("owner-obligation-unavailable");}
    }
    /** The encrypted Chat display may retain these dimensions, never the
     * source obligations or an action grant. Its hash binds the delivered
     * displayed text, including any independently measured source appendix. */
    static JSONObject presentationSummary(View view,String display){
        if(view==null||!view.present()||!view.valid())return null;
        try{return new JSONObject().put("schema","asterion.control.objective-presentation/1").put("displaySha256",textDigest(display))
            .put("processingState",view.processing()).put("answerState",view.answerState()).put("fulfillmentState",view.fulfillment())
            .put("effectState",view.effect()).put("qualificationState",view.qualification()).put("meaningfulAnswerDelivered",view.meaningful())
            .put("objectiveComplete",view.objectiveComplete()).put("verifiedExternalEffect",view.verifiedExternalEffect())
            .put("independentlyDemonstratedCompetence",view.independentCompetence()).put("successfulTransferEstablished",view.transfer())
            .put("ownerSatisfactionEstablished",view.ownerSatisfied()).put("requiredObligations",view.required()).put("fulfilledObligations",view.fulfilled());}
        catch(Exception unavailable){return null;}
    }
    static JSONObject restorePresentationSummary(JSONObject summary,String displayed){
        try{
            if(summary==null||!"asterion.control.objective-presentation/1".equals(summary.opt("schema"))||
                !textDigest(displayed).equals(summary.opt("displaySha256"))||!PROCESS.contains(summary.optString("processingState"))||
                !ANSWER.contains(summary.optString("answerState"))||!FULFILLMENT.contains(summary.optString("fulfillmentState"))||
                !EFFECT.contains(summary.optString("effectState"))||!QUALIFICATION.contains(summary.optString("qualificationState")))return null;
            for(String flag:new String[]{"objectiveComplete","meaningfulAnswerDelivered","verifiedExternalEffect","independentlyDemonstratedCompetence","successfulTransferEstablished","ownerSatisfactionEstablished"})if(!bool(summary,flag))return null;
            int required=summary.getInt("requiredObligations"),fulfilled=summary.getInt("fulfilledObligations");if(required<0||fulfilled<0||fulfilled>required||summary.getBoolean("objectiveComplete")!="complete".equals(summary.opt("fulfillmentState")))return null;
            return new JSONObject(summary.toString());
        }catch(Exception invalid){return null;}
    }
    /** A settled communicative surface can be delivered or read explicitly
     * without claiming meaningful answer, objective fulfillment or truth. */
    static boolean communicativeSurface(String processing,String answerState,String fulfillment,String effect,boolean meaningful){
        return !"suspended".equals(processing)&&!"deleted".equals(processing)&&!"awaiting-action".equals(processing)&&
            !"in-progress".equals(fulfillment)&&!"awaiting-action".equals(fulfillment)&&
            (meaningful||"partial".equals(answerState)&&"none".equals(effect));
    }
    static boolean presentationCommunicative(JSONObject summary,String displayed){
        JSONObject retained=restorePresentationSummary(summary,displayed);
        return retained!=null&&!displayed.isBlank()&&communicativeSurface(retained.optString("processingState"),retained.optString("answerState"),
            retained.optString("fulfillmentState"),retained.optString("effectState"),Boolean.TRUE.equals(retained.opt("meaningfulAnswerDelivered")));
    }
    static String presentationLabel(JSONObject summary,String displayed){
        JSONObject retained=restorePresentationSummary(summary,displayed);if(retained==null)return "";
        String state=retained.optString("fulfillmentState");
        return switch(state){case "complete"->"Objective fulfilled";case "awaiting-action"->"Awaiting authorized review";case "partial"->"Partial answer · objective incomplete";case "in-progress"->"Native processing incomplete";case "deleted"->"Objective retired";default->"Objective unresolved";};
    }
    /** Legacy producers predate the clause ledger. Keep a proved finite
     * computation/read, but do not overrule actual negative evidence from
     * the returned candidate/execution/translation itself. This is not a
     * list of accepted success-state names. */
    static boolean legacyIncomplete(JSONObject envelope){
        JSONObject result=interaction(envelope);if(result==null||!INTERACTION.equals(result.opt("schema"))||result.has("objectiveOutcome"))return false;
        JSONObject answers=result.optJSONObject("answers");
        if(answers==null)return true;
        JSONObject execution=answers.optJSONObject("execution"),candidate=answers.optJSONObject("candidate"),publication=answers.optJSONObject("nativePublication");
        return Boolean.FALSE.equals(answers.opt("actualExecutionEstablished"))||
            Boolean.FALSE.equals(answers.opt("actualAllOriginalSourceObligationsFulfilled"))||
            Boolean.FALSE.equals(answers.opt("fullPageTranslationEstablished"))||
            Boolean.FALSE.equals(answers.opt("allAnswered"))||
            answers.optJSONArray("unresolvedObligations")!=null&&answers.optJSONArray("unresolvedObligations").length()>0||
            answers.optJSONArray("actualUnresolvedOriginalScopes")!=null&&answers.optJSONArray("actualUnresolvedOriginalScopes").length()>0||
            execution!=null&&(Boolean.FALSE.equals(execution.opt("executionEstablished"))||Boolean.FALSE.equals(execution.opt("actualExecutionEstablished")))||
            candidate!=null&&(Boolean.FALSE.equals(candidate.opt("complete"))||Boolean.FALSE.equals(candidate.opt("actualOriginalObjectiveFulfillmentEstablished")))||
            publication!=null&&Boolean.FALSE.equals(publication.opt("originalObjectiveFulfillmentEstablished"));
    }
    static boolean taskFlagsValid(JSONObject result){View view=inspect(result);return !view.present()||view.valid();}
    private static String hostEvidenceDigest(JSONObject result)throws Exception{
        JSONObject observed=new JSONObject();
        for(String key:new String[]{"schema","objectiveId","state","phase","objectiveComplete","blocked","blockKind","grounding","answer","answers","plan","authorizationPending","providerCompleted","postconditions_independently_verified","worldEffectsExecuted","workTaskId","providerRequestId","providerObservation","providerMetadata","partnerPackage","partnerAction","outputVerified"})
            if(result.has(key))observed.put(key,result.get(key));
        return ControlCognitiveTasks.requestSha256(observed);
    }
    record HostFrame(JSONObject outcome,View view,String planDigest){}
    static HostFrame beforeHostResolution(JSONObject result){
        View prior=inspect(result);JSONObject outcome=result==null?null:result.optJSONObject("objectiveOutcome");
        if(outcome==null||!prior.valid()||!"awaiting-action".equals(prior.processing()))return null;
        try{JSONObject plan=result.optJSONObject("plan");if(plan==null)return null;return new HostFrame(new JSONObject(outcome.toString()),prior,ControlCognitiveTasks.requestSha256(plan));}
        catch(Exception malformed){return null;}
    }
    /**
     * A trusted, already-admitted host resolver may replace an awaiting
     * observation with an actual typed local result or a still-pending
     * review. Carry across original clause identities, never grant new
     * authority, and never turn one host receipt into several fulfilled
     * independent objectives. The presentation's existing exact receipt
     * validator must also accept the host result before it can count.
     */
    static JSONObject afterHostResolution(HostFrame frame,JSONObject result,boolean verifiedPresentation)throws Exception{
        if(frame==null||result==null)return result;
        if(inspect(result).valid())return result;
        JSONObject nativeOutcome=result.optJSONObject("objectiveOutcome"),plan=result.optJSONObject("plan");
        if(nativeOutcome==null||plan==null||!ControlCognitiveTasks.requestSha256(frame.outcome()).equals(ControlCognitiveTasks.requestSha256(nativeOutcome))||
            !frame.planDigest().equals(ControlCognitiveTasks.requestSha256(plan))||
            !frame.outcome().optString("originalSource").equals(source(result))||
            !frame.outcome().optString("objectiveId").equals(result.optString("objectiveId")))return result;
        JSONArray original=frame.outcome().getJSONArray("obligations"),rows=new JSONArray();
        int remaining=0;for(int i=0;i<original.length();i++){JSONObject row=original.getJSONObject(i);if(row.optBoolean("required")&&!"fulfilled".equals(row.optString("state")))remaining++;}
        boolean useful=verifiedPresentation&&result.opt("answer") instanceof String text&&!text.isBlank();
        boolean proposal=Boolean.TRUE.equals(result.opt("authorizationPending"))&&!Boolean.TRUE.equals(result.opt("providerCompleted"));
        // External execution is independently verified only by an exact
        // dedicated effect observation, never by the generic resolver or a
        // provider completion report. This reconciliation carries observations
        // of local/read operations, not real-world effect qualification.
        boolean observed=Boolean.TRUE.equals(result.opt("providerCompleted"));
        boolean complete=useful&&!proposal&&remaining==1&&Boolean.TRUE.equals(result.opt("objectiveComplete"))&&
            "answered".equals(result.optString("state"))&&Boolean.FALSE.equals(result.opt("blocked"))&&
            !(Boolean.TRUE.equals(result.opt("worldEffectsExecuted"))||"verified".equals(frame.view().effect()));
        result.put("objectiveComplete",complete);
        if(complete)result.put("blocked",false);
        String evidence=hostEvidenceDigest(result);
        for(int i=0;i<original.length();i++){
            JSONObject row=new JSONObject(original.getJSONObject(i).toString());
            if(row.optBoolean("required")&&!"fulfilled".equals(row.optString("state"))&&complete){
                row.put("state","fulfilled");JSONArray pins=row.getJSONArray("evidenceDigests");pins.put(evidence);
            }
            rows.put(row);
        }
        String process=result.optString("state"),fulfillment=complete?"complete":proposal||"awaiting-action".equals(process)?"awaiting-action":"suspended".equals(process)?"in-progress":useful?"partial":"unresolved";
        JSONObject outcome=new JSONObject(frame.outcome().toString()).put("processingState",process).put("phase",result.optString("phase"))
            .put("answerState",useful?complete?"meaningful":"partial":"none").put("fulfillmentState",fulfillment)
            .put("objectiveComplete",complete).put("meaningfulAnswerDelivered",useful)
            .put("effectState",proposal?"planned":observed?"observed":"none").put("verifiedExternalEffect",false)
            .put("qualificationState",frame.view().qualification()).put("independentlyDemonstratedCompetence",frame.view().independentCompetence())
            .put("successfulTransferEstablished",frame.view().transfer()).put("ownerSatisfactionEstablished",false)
            .put("answerSha256",result.opt("answer") instanceof String answer&&!answer.isEmpty()?textDigest(answer):JSONObject.NULL)
            .put("obligations",rows).put("hostSchema","asterion.control.host-observed-objective-outcome/1")
            .put("nativeOutcomeSha256",ControlCognitiveTasks.requestSha256(nativeOutcome)).put("hostEvidenceSha256",evidence).put("hostIntroducedAuthority",false);
        result.put("hostObjectiveOutcome",outcome);return result;
    }
}
