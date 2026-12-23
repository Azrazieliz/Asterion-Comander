package com.asterion.control;

import org.json.JSONArray;
import org.json.JSONObject;
import java.util.ArrayList;
import java.util.Comparator;
import java.util.Iterator;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;

/** Quantitative appraisal of grounded experience, shared by every Elysium surface.
 * This state may guide expression and attention proposals, never fact checking,
 * permission decisions or evaluation. No subjective experience is asserted.
 * Deriving from surviving evidence makes conversation deletion reversible in
 * personality as well as in retrieval. New dimensions remain representable. */
public final class ControlAffect {
    private ControlAffect() {}

    /** Grounded event appraisal shared by native Work, Chat and Elysium.
     * Success of a finite computation, a conditional plan and a failed goal
     * remain different experiences. This is expressive state, never authority
     * over facts, permissions, native evaluations, or subjective emotion. */
    record EventAppraisal(String topic,JSONObject dimensions){}
    static EventAppraisal appraise(String operation,JSONObject result,JSONObject records,long elapsed,boolean completed)throws Exception{
        boolean cognitive=operation.startsWith("cognition."),objective=completed&&result.optBoolean("objectiveComplete",!cognitive);
        JSONObject answers=result.optJSONObject("answers"),meaning=result.optJSONObject("meaning"),plan=result.optJSONObject("plan"),detail=result.optJSONObject("detail");
        String state=result.optString("state",""),status=answers==null?"":answers.optString("status",""),act=meaning==null?"":meaning.optString("act","");
        ControlReviewedGoalOutcome.State reviewedGoal=ControlReviewedGoalOutcome.classify(result);
        boolean reviewedSolved=reviewedGoal==ControlReviewedGoalOutcome.State.ESTABLISHED,
            reviewedUnresolved=reviewedGoal==ControlReviewedGoalOutcome.State.UNESTABLISHED;
        String topic=reviewedSolved||reviewedUnresolved?"repository.goal_replay":operation;
        if(("cognition.interact".equals(operation)||"cognition.converse".equals(operation))&&act.matches("[A-Za-z][A-Za-z0-9_-]{0,63}"))topic="conversation."+act;
        int prior=0;for(Iterator<String> it=records.keys();it.hasNext();){JSONObject row=records.optJSONObject(it.next());if(row!=null&&"experience".equals(row.optString("category"))&&row.optBoolean("active",true)&&topic.equals(row.optString("topic")))prior++;}
        double novelty=1.0/(1.0+Math.sqrt(prior));
        boolean explicitProof=result.optBoolean("verified",false)||result.optBoolean("proof_verified",false);
        boolean nativeValue=answers!=null&&"grounded-concept-computed".equals(status)&&Boolean.FALSE.equals(answers.opt("externalEffectsAuthorized"))&&
            (Boolean.TRUE.equals(answers.opt("executionObserved"))||Boolean.TRUE.equals(answers.opt("resultEstablished")))&&answers.optJSONArray("sourceEvidence")!=null;
        boolean nativeGoal=Boolean.TRUE.equals(result.opt("independentReplayVerified"))&&Boolean.FALSE.equals(result.opt("externalEffectsAuthorized"))||
            nativeValue&&Boolean.TRUE.equals(answers.opt("independentReplayVerified"));
        boolean nativeQuery=answers!=null&&Boolean.TRUE.equals(answers.opt("closureComplete"))&&("supported".equals(status)||"refuted".equals(status))&&objective;
        boolean selectedGoalObserved=objective&&answers!=null&&Boolean.TRUE.equals(result.opt("reviewedGoalObservationVerified"))&&
            "observed-selected-goal".equals(status)&&Boolean.TRUE.equals(answers.opt("selectedGoalOnly"))&&
            Boolean.FALSE.equals(answers.opt("overallProjectCompletionEstablished"))&&Boolean.FALSE.equals(answers.opt("newWorkAuthorized"))&&
            Boolean.FALSE.equals(answers.opt("externalEffectsAuthorized"));
        boolean proposed=plan!=null&&"plan_found".equals(plan.opt("state"))&&Boolean.FALSE.equals(plan.opt("hostAuthorityGranted"))&&
            plan.optJSONObject("verification")!=null&&Boolean.TRUE.equals(plan.getJSONObject("verification").opt("verified"))&&Boolean.FALSE.equals(plan.getJSONObject("verification").opt("executionObserved"));
        boolean assessed="repository-revision-assessed".equals(state)&&detail!=null&&Boolean.TRUE.equals(detail.opt("declaredCasesPassed"))&&Boolean.FALSE.equals(result.opt("publicationAuthorized"));
        boolean candidate="generalized-and-validated-on-supplied-evidence".equals(state)&&Boolean.TRUE.equals(result.opt("allMatchingBindingsChecked"))&&Boolean.FALSE.equals(result.opt("hostAuthorityGranted"));
        boolean inquiry=answers!=null&&answers.optJSONObject("evidenceGap")!=null&&Boolean.FALSE.equals(answers.getJSONObject("evidenceGap").opt("observationEstablished"));
        boolean partialMeaning=answers!=null&&"linguistic-acquisition-required".equals(status)&&!objective;
        boolean conditional=proposed&&(answers==null||Boolean.TRUE.equals(answers.opt("conditional")))||
            answers!=null&&Boolean.TRUE.equals(answers.opt("hypotheticalComputationComplete"));
        boolean refuted="repository-revision-rejected".equals(state)||"hypothesis-refuted".equals(state);
        double progress=!completed?-.5:objective?1:reviewedSolved?.8:reviewedUnresolved?(result.optInt("acquiredConcepts")>0?.25:.12):
            assessed?.7:candidate?.6:proposed?.45:inquiry?.2:partialMeaning?.15:refuted?-.25:0;
        double uncertainty=!completed?1:nativeGoal?.12:selectedGoalObserved?.18:reviewedSolved?.2:reviewedUnresolved?.85:conditional?.72:proposed?.55:
            assessed||candidate?.45:nativeValue||nativeQuery||explicitProof?.22:inquiry||partialMeaning?.9:1;
        if(!cognitive&&objective&&explicitProof)uncertainty=.05;
        JSONObject nativeProgress=result.optJSONObject("progress");long work=nativeProgress==null?0:Math.max(nativeProgress.optLong("workTotal",0),nativeProgress.optLong("nativeStepsTotal",0));
        double effort=Math.min(1,Math.max(Math.log1p(Math.max(0,elapsed))/Math.log1p(3600000),Math.log1p(Math.max(0,work))/Math.log1p(1000000)));
        double agency=!completed?.1:objective||nativeValue||nativeGoal?1:reviewedSolved?.8:reviewedUnresolved?.45:
            assessed||candidate?.75:proposed?.6:inquiry||partialMeaning?.35:.3;
        // Independent failure after a fit is new contradictory evidence, not
        // a negative interaction with the owner. Never manufacture feedback.
        double surprise=refuted?.65:0;
        JSONObject extra=new JSONObject().put("verified_computation",nativeGoal||nativeValue||nativeQuery||explicitProof||reviewedSolved||selectedGoalObserved?1:0)
            .put("reviewed_selected_goal_observed",selectedGoalObserved?1:0)
            .put("conditional_plan",conditional?1:0).put("evidence_gap",inquiry?1:0).put("unresolved_objective",objective?0:1)
            .put("reviewed_goal_candidate_established",completed&&reviewedSolved?1:0)
            .put("reviewed_goal_replayed_unestablished",completed&&reviewedUnresolved?1:0);
        return new EventAppraisal(topic,new JSONObject().put("progress",progress).put("uncertainty",uncertainty).put("effort",effort)
            .put("agency",agency).put("novelty",novelty).put("surprise",surprise).put("dimensions",extra));
    }

    public static JSONObject derive(JSONArray records,long nowMs) throws Exception {
        List<JSONObject> experience=new ArrayList<>();
        for(int i=0;i<records.length();i++) {
            JSONObject row=records.getJSONObject(i);
            if("experience".equals(row.optString("category"))&&row.optBoolean("active",true))
                experience.add(row);
        }
        // Records arrive through a JSON object; its iteration order is not
        // chronological. Progressive adaptation needs a stable order for ties.
        experience.sort(Comparator.comparingLong((JSONObject r)->r.optLong("created_ms"))
            .thenComparing(r->r.optString("id")));
        Map<String,Double> state=new LinkedHashMap<>(),traits=new LinkedHashMap<>(),topics=new LinkedHashMap<>();
        for(String k:new String[]{"valence","activation","curiosity","confidence","focus"})state.put(k,0.0);
        for(String k:new String[]{"curiosity","warmth","patience","precision"})traits.put(k,0.5);
        // Q17 specifies relative temperament, not an emotion or fabricated event.
        // On this unit scale .5 is neutral; keep headroom for experience and
        // the existing curiosity contribution to expressive openness.
        traits.put("liveliness",.75);
        traits.put("playfulness",.75);
        traits.put("expressiveness",.8);
        Map<String,Double> styleEvidence=new LinkedHashMap<>();
        double mass=0;
        for(JSONObject row:experience) {
            JSONObject a=row.optJSONObject("appraisal");
            if(a==null)continue;
            double progress=value(a,"progress",-1,1),feedback=value(a,"feedback",-1,1);
            double novelty=value(a,"novelty",0,1),uncertainty=value(a,"uncertainty",0,1);
            double effort=value(a,"effort",0,1),agency=value(a,"agency",0,1),surprise=value(a,"surprise",0,1);
            double importance=clamp(row.optDouble("importance",0.5),0,1);
            double strength=0.25+0.75*importance;
            double elapsed=Math.max(0,nowMs-row.optLong("created_ms",nowMs));
            // Continuous time decay: no fixed sequence of moods or text triggers.
            double quick=Math.exp(-Math.log(2)*elapsed/1_800_000.0);
            accumulate(state,"valence",strength*quick*(0.55*progress+0.35*feedback+0.10*agency-0.15*effort));
            accumulate(state,"activation",strength*quick*(0.50*novelty+0.35*surprise+0.15*effort));
            accumulate(state,"curiosity",strength*quick*novelty*(0.4+0.6*uncertainty));
            accumulate(state,"confidence",strength*quick*(0.5*progress+0.3*agency-0.4*uncertainty));
            accumulate(state,"focus",strength*quick*effort*(1-0.5*novelty));
            JSONObject extra=a.optJSONObject("dimensions");
            if(extra!=null)for(Iterator<String> it=extra.keys();it.hasNext();) {
                String key=it.next();
                if(key.matches("[A-Za-z][A-Za-z0-9_.-]{0,63}"))
                    accumulate(state,"extension."+key,strength*quick*value(extra,key,-1,1));
            }
            double rate=0.04*strength/(1+0.02*mass);
            adapt(traits,"curiosity",0.5+0.5*novelty*(1-0.5*Math.max(0,-progress)),rate);
            adapt(traits,"warmth",0.5+0.5*feedback,rate);
            if(extra!=null||surprise>0||feedback!=0) {
                learnStyle(traits,styleEvidence,extra,"liveliness",0,strength);
                learnStyle(traits,styleEvidence,extra,"playfulness",0,strength);
                learnStyle(traits,styleEvidence,extra,"expressiveness",.6*surprise+.4*feedback,strength);
            }
            adapt(traits,"patience",0.5+0.35*effort*Math.max(0,progress),rate);
            adapt(traits,"precision",0.5+0.4*uncertainty*effort+0.1*Math.max(0,progress),rate);
            String topic=row.optString("topic","");
            if(!topic.isBlank())topics.put(topic,topics.getOrDefault(topic,0.0)+strength*(novelty+Math.max(0,feedback)+Math.max(0,progress)));
            mass+=strength;
        }
        JSONObject dimensions=new JSONObject(),personality=new JSONObject(),interests=new JSONObject();
        for(Map.Entry<String,Double> entry:state.entrySet())dimensions.put(entry.getKey(),Math.tanh(entry.getValue()));
        for(Map.Entry<String,Double> entry:traits.entrySet())personality.put(entry.getKey(),entry.getValue());
        double total=topics.values().stream().mapToDouble(Double::doubleValue).sum();
        for(Map.Entry<String,Double> entry:topics.entrySet())interests.put(entry.getKey(),entry.getValue()/Math.max(1,total));
        Expression projection=project(dimensions,personality);
        JSONObject expression=new JSONObject()
            .put("valence",projection.valence()).put("energy",projection.energy())
            .put("openness",projection.openness()).put("attention",projection.attention());
        return new JSONObject().put("computed_at_ms",nowMs).put("evidence_count",experience.size())
            .put("dimensions",dimensions).put("personality",personality).put("interests",interests)
            .put("expression",expression).put("subjective_consciousness_claimed",false);
    }

    // Signed style feedback uses the existing grounded appraisal.dimensions
    // extension channel. A missing signal is not a request for neutrality.
    // Unrelated task volume must not drown out later feedback on a trait.
    private static void learnStyle(Map<String,Double> traits,Map<String,Double> evidence,JSONObject extra,
                                   String trait,double contextualSignal,double strength) {
        double signal=read(extra,"temperament."+trait,contextualSignal,-1,1);
        if(signal==0)return;
        double weight=strength*Math.abs(signal);
        double rate=.04*weight/(1+.02*evidence.getOrDefault(trait,0.0));
        adapt(traits,trait,signal>0?1:0,rate);
        accumulate(evidence,trait,weight);
    }

    // The encoder and partial-snapshot decoder must agree: activation is a raw
    // dimension; energy is the already projected arousal of the expression.
    private record Expression(double valence,double energy,double openness,double attention) {}

    private static Expression project(JSONObject dimensions,JSONObject personality) {
        double activation=read(dimensions,"activation",0,0,1);
        double curiosity=read(dimensions,"curiosity",0,0,1);
        double focus=read(dimensions,"focus",0,0,1);
        double expressiveness=read(personality,"expressiveness",.5,0,1);
        return new Expression(read(dimensions,"valence",0,-1,1),
            .35+.45*activation,clamp(expressiveness+.2*curiosity,0,1),.5+.5*focus);
    }

    /** Immutable render input. Only valence is signed. No evidence or task data
     * escapes into the view, and rendering cannot alter the originating state. */
    record Presence(float valence,float arousal,float curiosity,float confidence,float openness,float attention) {}

    static Presence presence(JSONObject affect) {
        if(affect==null||!(affect.has("dimensions")||affect.has("expression")||affect.has("personality"))) {
            // Previously supported flat view inputs use unsigned confidence.
            // Never mix them into a canonical snapshot, even a partial one.
            return new Presence((float)read(affect,"valence",0,-1,1),(float)read(affect,"arousal",.2,0,1),
                (float)read(affect,"curiosity",.4,0,1),(float)read(affect,"confidence",.5,0,1),.5f,0f);
        }
        JSONObject dimensions=affect.optJSONObject("dimensions");
        JSONObject expression=affect.optJSONObject("expression");
        Expression fallback=project(dimensions,affect.optJSONObject("personality"));
        // The signed confidence from tanh must retain differences below zero.
        double signedConfidence=read(dimensions,"confidence",0,-1,1);
        return new Presence(
            (float)read(expression,"valence",fallback.valence(),-1,1),
            (float)read(expression,"energy",fallback.energy(),0,1),
            (float)read(dimensions,"curiosity",0,0,1),
            (float)(.5+.5*signedConfidence),
            (float)read(expression,"openness",fallback.openness(),0,1),
            (float)read(expression,"attention",fallback.attention(),0,1));
    }

    /** Manner modulates movement, never the underlying emotion or task result. */
    record Motion(float tempo,float playfulAccent) {}

    static Motion motion(JSONObject affect,Presence expression) {
        JSONObject traits=affect==null?null:affect.optJSONObject("personality");
        float liveliness=(float)read(traits,"liveliness",.5,0,1);
        float playfulness=(float)read(traits,"playfulness",0,0,1);
        // Invert the focus projection (.5 + .5 * focus). Do not manufacture
        // cheer in neutral, adverse, uncertain or intensely focused contexts.
        float latitude=Math.min(1,2*(1-expression.attention()));
        float accent=playfulness*Math.max(0,expression.valence())*expression.confidence()*latitude;
        return new Motion(.5f+liveliness,accent);
    }

    private static double read(JSONObject object,String key,double fallback,double min,double max) {
        double n=object==null?fallback:object.optDouble(key,fallback);
        return Double.isFinite(n)?clamp(n,min,max):fallback;
    }

    static double value(JSONObject object,String key,double min,double max) {
        return read(object,key,0,min,max);
    }
    private static double clamp(double value,double min,double max){return Math.max(min,Math.min(max,value));}
    private static void accumulate(Map<String,Double> state,String key,double value){state.put(key,state.getOrDefault(key,0.0)+value);}
    private static void adapt(Map<String,Double> traits,String key,double target,double rate){traits.put(key,clamp(traits.get(key)+(clamp(target,0,1)-traits.get(key))*rate,0,1));}
}


// One typed outcome boundary for Work display, persistent appraisal and
// Elysium initiative; no independent truth or activation authority is added.
final class ControlReviewedGoalOutcome{
    enum State{NONE,ESTABLISHED,UNESTABLISHED}
    private ControlReviewedGoalOutcome(){}
    static State classify(JSONObject result){
        if(result==null||!"asterion.control.repository-concept-acquisition/1".equals(result.opt("schema"))||
            !Boolean.TRUE.equals(result.opt("complete"))||!Boolean.FALSE.equals(result.opt("objectiveComplete"))||
            !Boolean.TRUE.equals(result.opt("candidateDerivedFromOriginalSource"))||
            !Boolean.TRUE.equals(result.opt("sourceRolesAssignedBeforeCandidateExecution"))||
            !Boolean.FALSE.equals(result.opt("externalEffectsAuthorized"))||!Boolean.FALSE.equals(result.opt("activationAuthorized")))return State.NONE;
        JSONObject replay=result.optJSONObject("reviewedGoalReplay"),model=result.optJSONObject("model");
        if(replay==null||model==null||!"asterion.control.reviewed-goal-replay/1".equals(replay.opt("schema"))||
            !(replay.opt("sourceRoot") instanceof String source)||source.isBlank()||
            !(model.opt("revision") instanceof String revision)||revision.isBlank()||!revision.equals(replay.opt("evaluatedModelRevision"))||
            !(result.opt("predecessorRevision") instanceof String predecessor)||predecessor.isBlank()||!predecessor.equals(replay.opt("predecessorRevision"))||
            replay.optJSONObject("objective")==null||replay.optJSONObject("objective").optJSONArray("inputs")==null||
            !Boolean.FALSE.equals(replay.opt("activationAuthorized"))||!Boolean.FALSE.equals(replay.opt("externalEffectsAuthorized")))return State.NONE;
        if(Boolean.TRUE.equals(replay.opt("goalEstablishedWithinCandidate"))&&"goal-achieved".equals(replay.opt("state"))&&
            replay.has("result")&&replay.optJSONObject("replayEvidence")!=null){
            JSONArray roots=replay.optJSONArray("sourceEvidence");
            for(int i=0;roots!=null&&i<roots.length();i++)if(source.equals(roots.opt(i)))return State.ESTABLISHED;
            return State.NONE;
        }
        if(Boolean.FALSE.equals(replay.opt("goalEstablishedWithinCandidate"))&&"unresolved".equals(replay.opt("state"))&&replay.isNull("result"))
            return State.UNESTABLISHED;
        return State.NONE;
    }
}
