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

    /** Exact native response-bound shared presence plan. It conveys
     * expressive/attention appraisal only, never permission or facts. */
    static JSONObject nativePresencePlan(JSONObject result){
        if(result==null||!"asterion.control.interaction-result/1".equals(result.optString("schema")))return null;
        JSONObject plan=result.optJSONObject("nativePresencePlan"),ground=result.optJSONObject("grounding");
        if(plan==null||ground==null||!"asterion.control.native-unified-presence-plan/1".equals(plan.optString("schema"))||
            !ground.optString("utteranceSource").equals(plan.optString("originalUtteranceSource"))||
            !Boolean.TRUE.equals(plan.opt("sameNativeMeaningAndPerceptionState"))||!Boolean.FALSE.equals(plan.opt("subjectiveConsciousnessClaimed"))||
            !Boolean.FALSE.equals(plan.opt("newCaptureOrExternalExecutionAuthorized")))return null;
        try{
            String answer=result.optString("answer","");if(answer.isBlank()||!NexusLibraryProtocol.hash(answer.getBytes(java.nio.charset.StandardCharsets.UTF_8)).equals(plan.optString("actualOriginalAnswerSha256")))return null;
            JSONObject a=plan.optJSONObject("actualCognitiveAppraisal");if(a==null)return null;
            for(String key:new String[]{"evidenceBackedProgress","sourceUncertainty","sourceNovelty","evidenceSeekingEngagement","cognitiveAttention","continuityEngagement","continuityPrecision"}){double x=a.optDouble(key,Double.NaN);if(!Double.isFinite(x)||x<0||x>1)return null;}
            if(!Boolean.FALSE.equals(a.opt("ownerEmotionOrSubjectiveFeelingInferred")))return null;
            JSONObject initiative=plan.optJSONObject("actualCurrentInitiative");if(initiative!=null&&(!Boolean.TRUE.equals(initiative.opt("reviewOnly"))||!Boolean.FALSE.equals(initiative.opt("newCaptureOrExternalExecutionAuthorized"))||initiative.optString("actualGroundedPresentationText").length()>1600))return null;
            return new JSONObject(plan.toString());
        }catch(Exception invalid){return null;}
    }
    /** The ephemeral foreground pose modulates the same durable baseline.
     * Uncertainty increases attentive reserve rather than asserting emotion. */
    static Presence contextualPresence(Presence base,JSONObject plan){
        if(plan==null)return base;JSONObject a=plan.optJSONObject("actualCognitiveAppraisal");if(a==null)return base;
        float uncertainty=(float)read(a,"sourceUncertainty",.5,0,1),interest=(float)read(a,"evidenceSeekingEngagement",.4,0,1),attention=(float)read(a,"cognitiveAttention",.4,0,1),progress=(float)read(a,"evidenceBackedProgress",.4,0,1);
        JSONObject continuity=plan.optJSONObject("actualSourceConditionedExpressiveContinuity");
        if(continuity!=null&&Boolean.FALSE.equals(continuity.opt("externalEffectsAuthorized"))&&Boolean.TRUE.equals(continuity.opt("historicalStyleNotCurrentTruthOrOwnerIntent"))){
            float engagement=(float)read(continuity,"actualExpressiveContinuityEngagement",interest,0,1),reserve=(float)read(continuity,"actualExpressiveContinuityReserve",uncertainty,0,1);
            // Same native appraisal informs both expressive speech and pose,
            // with current uncertainty dominating historical style.
            interest=.8f*interest+.2f*engagement;attention=.8f*attention+.2f*reserve;
        }
        return new Presence((float)clamp(.65*base.valence()+.35*(2*progress-1)*(1-uncertainty),-1,1),
            (float)clamp(.65*base.arousal()+.35*interest,0,1),(float)clamp(.55*base.curiosity()+.45*interest,0,1),
            (float)clamp(.65*base.confidence()+.35*(1-uncertainty),0,1),(float)clamp(.8*base.openness()+.2*(1-uncertainty),0,1),
            (float)clamp(.45*base.attention()+.55*attention,0,1));
    }

    /** Grounded event appraisal shared by native Work, Chat and Elysium.
     * Success of a finite computation, a conditional plan and a failed goal
     * remain different experiences. This is expressive state, never authority
     * over facts, permissions, native evaluations, or subjective emotion. */
    record EventAppraisal(String topic,JSONObject dimensions){}
    static EventAppraisal appraise(String operation,JSONObject result,JSONObject records,long elapsed,boolean completed)throws Exception{
        boolean cognitive=operation.startsWith("cognition.");
        ControlObjectiveOutcome.View outcome=ControlObjectiveOutcome.inspect(result);
        boolean objective=completed&&(outcome.present()?outcome.valid()&&outcome.objectiveComplete():Boolean.TRUE.equals(result.opt("objectiveComplete")));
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
        if(outcome.present()&&outcome.valid()){
            // Same actual original-clause ledger that Chat and Work use;
            // this is an appraisal of evidence, not an emotion attributed
            // to the owner or a qualification inferred from language output.
            double coverage=outcome.required()==0?0:(double)outcome.fulfilled()/outcome.required();
            if(completed&&!objective&&outcome.partiallyAnswered()){progress=Math.max(progress,.12+.46*coverage);agency=Math.max(agency,.35+.35*coverage);uncertainty=Math.max(.35,uncertainty);}
            if(outcome.awaitingAction()||outcome.suspended()){uncertainty=Math.max(.58,uncertainty);}
            extra.put("meaningful_answer_observed",outcome.meaningful()?1:0).put("original_required_obligation_coverage",coverage)
                .put("verified_external_effect_observed",outcome.verifiedExternalEffect()?1:0)
                .put("independently_demonstrated_competence_observed",outcome.independentCompetence()?1:0)
                .put("successful_transfer_observed",outcome.transfer()?1:0);
        }
        ElysiumDiscourseScore.appraise(extra,operation,result,completed);
        JSONObject sharedPresence=nativePresencePlan(result);
        if(sharedPresence!=null){
            JSONObject a=sharedPresence.getJSONObject("actualCognitiveAppraisal");
            extra.put("native_presence_attention",a.getDouble("cognitiveAttention")).put("native_presence_engagement",a.getDouble("evidenceSeekingEngagement"))
                .put("native_presence_uncertainty",a.getDouble("sourceUncertainty")).put("native_presence_continuity_engagement",a.getDouble("continuityEngagement"));
            // Do not turn native expressive metrics into proof, owner
            // feedback or completion. Actual task appraisal remains authority.
            novelty=.65*novelty+.35*a.getDouble("sourceNovelty");
            if(!objective&&a.optInt("actualSourceCompetingDecisionCount")>0)uncertainty=Math.max(uncertainty,a.getDouble("sourceUncertainty"));
        }

        // Keep visual work's affective appraisal consistent with its
        // source-grounded discourse pose. A partial artifact or a qualified
        // contextual reading must not become a completed-world assertion.
        if(extra.has("discourse.present")){
            if("original-native-document-created".equals(status)){
                progress=.36;uncertainty=Math.max(.72,extra.optDouble("discourse.reserve",1));agency=.62;
                extra.put("visual_source_constructed",1).put("visual_render_observed",0).put("unresolved_objective",1);
            }else if("visual-context-evidence-answered".equals(status)){
                double reserve=extra.optDouble("discourse.reserve",1),present=extra.optDouble("discourse.present",0);
                progress=.35+.26*present;uncertainty=Math.max(.25,reserve);agency=.5+.3*present;
                extra.put("visual_context_interpreted",present).put("visual_context_reservation",reserve)
                    .put("visual_world_truth_established",0);
            }
        }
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
        // A persistent identity has a stable prior and separate acquired
        // evidence for each trait. Repeated unrelated task appraisals cannot
        // erase a later explicit style preference or freeze its update rate.
        Map<String,TraitEvidence> acquired=new LinkedHashMap<>();
        for(Map.Entry<String,Double> e:traits.entrySet())acquired.put(e.getKey(),new TraitEvidence(e.getValue()));
        Map<String,Double> topicMass=new LinkedHashMap<>();
        double quickMass=0;
        JSONObject latestDiscourse=null;
        for(JSONObject row:experience) {
            if(ElysiumDiscourseScore.nativeConversation(row))latestDiscourse=row;
            JSONObject a=row.optJSONObject("appraisal");
            if(a==null)continue;
            double progress=value(a,"progress",-1,1),feedback=value(a,"feedback",-1,1);
            double novelty=value(a,"novelty",0,1),uncertainty=value(a,"uncertainty",0,1);
            double effort=value(a,"effort",0,1),agency=value(a,"agency",0,1),surprise=value(a,"surprise",0,1);
            double importance=clamp(row.optDouble("importance",0.5),0,1);
            double strength=0.25+0.75*importance;
            double elapsed=Math.max(0,nowMs-row.optLong("created_ms",nowMs));
            // Continuous time decay: no fixed sequence of moods or text triggers.
            double quick=Math.exp(-Math.log(2)*elapsed/1_800_000.0);quickMass+=strength*quick;
            accumulate(state,"valence",strength*quick*(0.55*progress+0.35*feedback+0.10*agency-0.15*effort));
            accumulate(state,"activation",strength*quick*(0.50*novelty+0.35*surprise+0.15*effort));
            accumulate(state,"curiosity",strength*quick*novelty*(0.4+0.6*uncertainty));
            accumulate(state,"confidence",strength*quick*(0.5*progress+0.3*agency-0.4*uncertainty));
            accumulate(state,"focus",strength*quick*effort*(1-0.5*novelty));
            JSONObject extra=a.optJSONObject("dimensions");
            if(extra!=null&&extra.has("native_presence_attention")){
                accumulate(state,"focus",.35*strength*quick*value(extra,"native_presence_attention",0,1));
                accumulate(state,"curiosity",.25*strength*quick*value(extra,"native_presence_engagement",0,1));
            }
            if(extra!=null)for(Iterator<String> it=extra.keys();it.hasNext();) {
                String key=it.next();
                if(!key.startsWith("discourse.")&&key.matches("[A-Za-z][A-Za-z0-9_.-]{0,63}"))
                    accumulate(state,"extension."+key,strength*quick*value(extra,key,-1,1));
            }
            // Durable trait acquisition uses independently relevant
            // evidence. Task failure informs transient appraisal and
            // uncertainty; it is not fabricated interpersonal feedback.
            boolean ownerFeedback=a.has("feedback")&&a.opt("feedback") instanceof Number;
            double actualGroundedEngagement=extra==null?0:read(extra,"native_presence_engagement",0,0,1);
            double actualVerified=extra==null?0:read(extra,"verified_computation",0,0,1);
            double experientialTonic=novelty*(.6+.4*actualGroundedEngagement);
            if(experientialTonic>0)acquired.get("curiosity").observe(.5+.5*novelty*(1-.5*Math.max(0,-progress)),strength*experientialTonic,false);
            if(effort>0&&progress>0)acquired.get("patience").observe(.5+.4*effort*progress,strength*effort*progress,false);
            if(actualVerified>0)acquired.get("precision").observe(.5+.36*actualVerified+.14*Math.max(0,progress),strength*actualVerified,false);
            if(actualGroundedEngagement>0)acquired.get("expressiveness").observe(.55+.35*actualGroundedEngagement,strength*actualGroundedEngagement*.4,false);
            if(ownerFeedback&&feedback!=0)acquired.get("warmth").observe(feedback>0?1:0,strength*Math.abs(feedback),true);
            if(extra!=null)for(String trait:acquired.keySet()){
                Object signalValue=extra.opt("temperament."+trait);
                if(!(signalValue instanceof Number))continue;
                double signal=read(extra,"temperament."+trait,0,-1,1);
                if(signal!=0)acquired.get(trait).observe(signal>0?1:0,strength*Math.abs(signal),true);
            }
            String topic=row.optString("topic","");
            if(!topic.isBlank()){
                // Interest reflects the actual distinct meaningful experience
                // signals. Repetitions within an already familiar context do
                // not drown out another topic merely by their count.
                double prior=topicMass.getOrDefault(topic,0.0);
                double interest=novelty*(.6+.4*actualGroundedEngagement)+Math.max(0,progress)*actualVerified*.35+(ownerFeedback?Math.max(0,feedback):0);
                double effective=strength*interest/(1+Math.sqrt(prior));
                topics.put(topic,topics.getOrDefault(topic,0.0)+effective);
                topicMass.put(topic,prior+strength);
            }
        }
        JSONObject dimensions=new JSONObject(),personality=new JSONObject(),interests=new JSONObject(),personalityEvidence=new JSONObject();
        double activationNormalizer=Math.max(1,Math.sqrt(quickMass));
        for(Map.Entry<String,Double> entry:state.entrySet())dimensions.put(entry.getKey(),Math.tanh(entry.getValue()/activationNormalizer));
        for(Map.Entry<String,TraitEvidence> entry:acquired.entrySet()){
            personality.put(entry.getKey(),entry.getValue().value());
            personalityEvidence.put(entry.getKey(),entry.getValue().receipt());
        }
        double total=topics.values().stream().mapToDouble(Double::doubleValue).sum();
        for(Map.Entry<String,Double> entry:topics.entrySet())interests.put(entry.getKey(),entry.getValue()/Math.max(1,total));
        Expression projection=project(dimensions,personality);
        JSONObject expression=new JSONObject()
            .put("valence",projection.valence()).put("energy",projection.energy())
            .put("openness",projection.openness()).put("attention",projection.attention());
        JSONObject discourse=ElysiumDiscourseScore.current(latestDiscourse,nowMs);
        if(discourse!=null)expression.put("communicative_motion",discourse);
        return new JSONObject().put("computed_at_ms",nowMs).put("evidence_count",experience.size())
            .put("dimensions",dimensions).put("personality",personality).put("actualTraitSourceEvidence",personalityEvidence).put("interests",interests)
            .put("expression",expression).put("subjective_consciousness_claimed",false);
    }

    /** Reversible identity adaptation from the exact surviving evidence
     * stream. Explicit source-attributed preference evidence is independent
     * of experiential trait development. New contrary feedback can revise
     * the previous preference without deleting the character anchor or
     * manufacturing an owner feeling from the success of a computation. */
    private static final class TraitEvidence {
        final double anchor;
        double experientialValue,explicitValue,experienceMass,explicitMass;
        int experienceObservations,explicitObservations;
        TraitEvidence(double anchor){this.anchor=anchor;this.experientialValue=anchor;this.explicitValue=anchor;}
        void observe(double target,double weight,boolean explicit){
            if(!Double.isFinite(target)||!Double.isFinite(weight)||weight<=0)return;
            target=clamp(target,0,1);weight=clamp(weight,0,1);
            if(explicit){
                // Source-specific contradictory signals remain influential
                // even after many unrelated or earlier observed interactions.
                double disagreement=Math.abs(target-explicitValue);
                double rate=1-Math.exp(-weight/(2.4+.12*Math.sqrt(explicitMass))*(1+.7*disagreement));
                explicitValue=clamp(explicitValue+rate*(target-explicitValue),0,1);
                explicitMass+=weight;explicitObservations++;
            }else{
                double rate=1-Math.exp(-weight/(9+Math.sqrt(experienceMass)));
                experientialValue=clamp(experientialValue+rate*(target-experientialValue),0,1);
                experienceMass+=weight;experienceObservations++;
            }
        }
        double value(){
            double empirical=experienceMass/(experienceMass+4),author=explicitMass/(explicitMass+1.8);
            double acquired=anchor*(1-empirical)+experienceValue()*empirical;
            return clamp(acquired*(1-author)+explicitValue*author,0,1);
        }
        double experienceValue(){return experientialValue;}
        JSONObject receipt()throws Exception{return new JSONObject().put("originalIdentityAnchor",anchor)
            .put("actualExperientialObservationCount",experienceObservations).put("actualExplicitScopedStyleObservationCount",explicitObservations)
            .put("actualExperientialEvidenceMass",experienceMass).put("actualExplicitStyleEvidenceMass",explicitMass)
            .put("actualExperientialTraitEstimate",experientialValue).put("actualExplicitStyleEstimate",explicitValue)
            .put("actualSubjectiveExperienceEstablished",false).put("unrelatedTaskVolumeUsedAsStyleFeedback",false);}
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

// Evidence-conditioned turn choreography from the existing shared cognition result.
final class ElysiumDiscourseScore {
    private static final String SCHEMA="asterion.control.interaction-result/1", P="discourse.";
    private static final long FRESH_MS=4800;
    private static boolean yes(JSONObject o,String k){return Boolean.TRUE.equals(o.opt(k));}
    private static boolean no(JSONObject o,String k){return Boolean.FALSE.equals(o.opt(k));}
    private static double number(JSONObject o,String k){
        Object v=o==null?null:o.opt(k);return v instanceof Number n&&Double.isFinite(n.doubleValue())?n.doubleValue():Double.NaN;
    }
    private static double sat(double v){return Double.isFinite(v)?Math.max(0,Math.min(1,v)):0;}
    private static boolean chat(String op){return "cognition.interact".equals(op)||"cognition.converse".equals(op);}
    static boolean nativeConversation(JSONObject row){
        return "asterion.control.host-cognition/1".equals(row.opt("native_origin"))&&"Control".equals(row.opt("subject"))
            &&"computation_executed".equals(row.opt("predicate"))&&chat(row.optString("value"))
            &&row.optString("scope").startsWith("conversation:")&&"observation".equals(row.opt("epistemic"));
    }

    static void appraise(JSONObject out,String op,JSONObject r,boolean completed)throws Exception{
        if(!completed||!chat(op)||!SCHEMA.equals(r.opt("schema")))return;
        JSONObject a=r.optJSONObject("answers");
        if(a==null)return;
        String status=a.optString("status");
        JSONObject blocker=r.optJSONObject("blocker"),limit=blocker==null?null:blocker.optJSONObject("detail");
        boolean boundedClarification=!a.has("externalEffectsAuthorized")&&"open-dialogue-clarification".equals(status)
            &&blocker!=null&&status.equals(blocker.opt("kind"))&&limit!=null&&yes(limit,"originalMeaningPreserved")&&no(limit,"externalEffectsAuthorized");
        JSONArray continuity=a.optJSONArray("semanticTaskContinuityUpdates");
        if(!no(a,"externalEffectsAuthorized")&&!boundedClarification&&continuity==null)return;
        double compare=0,present=0,reserve=0,yield=0;
        if(continuity!=null&&continuity.length()>0){
            // Same native correction and goal evidence drives Elysium's
            // reconsideration, without inventing success or a second agent.
            java.util.Set<String> tasks=new java.util.HashSet<>();int direct=0,dependencies=0;
            for(int i=0;i<continuity.length();i++){JSONObject u=continuity.optJSONObject(i);
                if(u==null||!"asterion.control.source-semantic-task-continuity/1".equals(u.opt("schema"))||
                    !yes(u,"reassessmentRequired")||!no(u,"originalObjectiveModified")||!no(u,"artifactModified")||
                    !no(u,"actualExecutionPerformed")||!no(u,"externalEffectsAuthorized")||!u.optString("taskSource").matches("utterance:[0-9a-f]{64}")||
                    !u.optString("newEvidenceSource").matches("utterance:[0-9a-f]{64}")||!tasks.add(u.optString("taskSource")))return;
                JSONArray c=u.optJSONArray("directConditionChanges"),d=u.optJSONArray("changedSourceDependencies");if(c==null||d==null)return;
                direct+=c.length();dependencies+=d.length();
            }
            compare=.45+.45*sat(tasks.size()/5.0);reserve=.7+.2*sat(dependencies/5.0);present=.25+.3*sat(direct/5.0);yield=.65;
        }else if("open-dialogue-clarification".equals(status)&&"unresolved".equals(r.opt("state"))&&no(a,"meaningEstablished")){
            JSONArray options=a.optJSONArray("options");if(options==null||options.length()<1||options.length()>128)return;
            java.util.Set<String> distinct=new java.util.HashSet<>();
            for(int i=0;i<options.length();i++){if(!(options.opt(i) instanceof String s)||s.isBlank())return;distinct.add(s);}
            compare=sat((distinct.size()-1)/2.0);reserve=.7;yield=1;
        }else if("answered".equals(r.opt("state"))&&"visual-context-evidence-answered".equals(status)&&no(a,"worldTruthEstablished")){
            // Cross-source perception is not a chart template. The same evidence
            // graph used to answer the objective drives a finite presentation:
            // breadth of sources governs orienting, depth and kinds of inferred
            // relationships govern uncertainty, and witnessed readings govern
            // the invitation to inspect. Never move from source content alone.
            JSONArray roots=a.optJSONArray("sourceRoots"),cards=a.optJSONArray("matchedRegions"),witnesses=a.optJSONArray("exactWitnesses");
            if(!"asterion.control.visual-context-evidence-query/1".equals(a.opt("schema"))||roots==null||roots.length()<1||roots.length()>64||
                cards==null||cards.length()<1||cards.length()>12||witnesses==null||witnesses.length()<1||witnesses.length()>2048)return;
            java.util.Set<String> sources=new java.util.HashSet<>(),proofs=new java.util.HashSet<>(),regions=new java.util.HashSet<>();
            for(int i=0;i<roots.length();i++){String v=roots.optString(i);
                if(!v.matches("reviewed-(image|recording|preview):[A-Za-z0-9:_-]{16,256}")||!sources.add(v))return;}
            for(int i=0;i<witnesses.length();i++){Object v=witnesses.opt(i);if(!(v instanceof String text)||text.isBlank()||text.length()>512)return;proofs.add(text);}
            int directlyObserved=0,actuallyWitnessed=0,relations=0,inferential=0;
            double depth=0;
            for(int i=0;i<cards.length();i++){
                JSONObject card=cards.optJSONObject(i),node=card==null?null:card.optJSONObject("node");
                JSONArray edges=card==null?null:card.optJSONArray("evidencePath"),nw=node==null?null:node.optJSONArray("witnesses");
                if(node==null||edges==null||edges.length()>3||nw==null||!yes(card,"candidateMeaningNotWorldTruth"))return;
                String source=node.optString("source"),id=node.optString("id");
                if(!sources.contains(source)||!(id.equals(source)||id.startsWith(source+":"))||!regions.add(id))return;
                boolean witnessed=false;for(int j=0;j<nw.length();j++)if(proofs.contains(nw.optString(j)))witnessed=true;
                if(witnessed)actuallyWitnessed++;
                if(yes(card,"directObservedSourceAnchor")&&witnessed)directlyObserved++;
                depth+=edges.length();
                for(int j=0;j<edges.length();j++){
                    JSONObject e=edges.optJSONObject(j);if(e==null||e.optString("from").isBlank()||e.optString("to").isBlank()||e.optString("relation").isBlank())return;
                    relations++;String k=e.optString("kind");
                    if(k.contains("hypothesis")||k.contains("inferred")||k.contains("not-identity")||!k.startsWith("observed"))inferential++;
                }
            }
            if(actuallyWitnessed==0)return;
            double support=(double)actuallyWitnessed/cards.length(),anchor=(double)directlyObserved/cards.length(),
                inferred=relations==0?0:(double)inferential/relations;
            compare=sat(.12+.18*Math.log1p(sources.size()-1)+.32*depth/(cards.length()*3)+.19*inferred);
            reserve=sat(.22+.35*(1-anchor)+.24*inferred+.19*(1-support));
            present=sat(.4+.47*support+.13*anchor);yield=.4+.34*reserve;
        }else if("answered".equals(r.opt("state"))&&"original-native-document-created".equals(status)){
            JSONObject document=a.optJSONObject("candidate");
            if(document==null||!"asterion.control.local-visual-document/1".equals(document.opt("schema"))||
                !yes(document,"actualDocumentSourceCreated")||!no(document,"actualVisualRenderedInThisRequest")||
                !no(document,"externalEffectsAuthorized")||!no(document,"publicationAuthorized"))return;
            JSONArray files=document.optJSONArray("generatedFiles");
            if(files==null||files.length()!=1||files.optJSONObject(0)==null||
                !files.optJSONObject(0).optString("sha256").matches("[0-9a-f]{64}"))return;
            // A generated source is an offering for inspection, not proof of
            // artistic quality. Acknowledge the open visual evaluation.
            present=.65;reserve=.72;compare=.1;yield=.8;
        }else if("answered".equals(r.opt("state"))&&no(a,"worldTruthEstablished")){
            String root=a.optString("sourceRoot");if(!root.matches("reviewed-image:[0-9a-f]{64}"))return;
            if("source-chart-estimate".equals(status)){
                JSONObject axis=a.optJSONObject("axisCalibration");JSONArray marks=a.optJSONArray("marks");
                if(axis==null||marks==null||marks.length()<2||marks.length()>512)return;
                double u=number(axis,"estimatedValueUncertainty");JSONArray ticks=axis.optJSONArray("sourceTickWitnesses");
                if(!Double.isFinite(u)||u<0||ticks==null||ticks.length()<2||ticks.length()>512)return;
                java.util.Set<String> ids=new java.util.HashSet<>();java.util.Set<Double> values=new java.util.HashSet<>();
                for(int i=0;i<ticks.length();i++){
                    JSONObject t=ticks.optJSONObject(i);double v=number(t,"parsedValue");
                    if(t==null||!Double.isFinite(v)||!t.optString("sourceOcrLine").startsWith(root+":ocr-line:"))return;
                    ids.add(t.optString("sourceOcrLine"));values.add(v);
                }
                if(ids.size()<2||values.size()<2||!a.optString("series").startsWith(root+":visual-layout:"))return;
                java.util.Set<Double> marksSeen=new java.util.HashSet<>();double top=-Double.MAX_VALUE,runner=-Double.MAX_VALUE;
                for(int i=0;i<marks.length();i++){
                    JSONObject m=marks.optJSONObject(i);double v=number(m,"estimatedValue"),id=number(m,"markIdentity");
                    if(!Double.isFinite(v)||!Double.isFinite(id)||!marksSeen.add(id)||!(number(m,"measuredPixels")>0))return;
                    if(v>top){runner=top;top=v;}else if(v>runner)runner=v;
                }
                double gap=top-runner;reserve=gap<=2*u?.85:sat(2*u/gap);present=.85;compare=.25+.45*reserve;
            }else if("visual-trajectory-comparison".equals(status)&&no(a,"exactIntersectionsEstablished")){
                JSONArray series=a.optJSONArray("series"),pairs=a.optJSONArray("orderReversals");
                if(series==null||series.length()<2||series.length()>128||pairs==null||pairs.length()<1||pairs.length()>2048)return;
                java.util.Set<String> seen=new java.util.HashSet<>();
                for(int i=0;i<series.length();i++){
                    JSONObject s=series.optJSONObject(i);if(s==null)return;String id=s.optString("observedSeries");
                    JSONArray w=s.optJSONArray("samples");if(!id.startsWith(root+":visual-layout:")||!seen.add(id)||w==null||w.length()<2||w.length()>1024)return;
                    for(int j=0;j<w.length();j++){JSONObject m=w.optJSONObject(j);if(!(number(m,"right")>=number(m,"left"))||
                        !Double.isFinite(number(m,"meanY"))||!(number(m,"sampledPixels")>0))return;}
                }
                for(int i=0;i<pairs.length();i++){
                    JSONObject b=pairs.optJSONObject(i);if(b==null||!yes(b,"conditionalOnDetectedTraces")||!no(b,"exactIntersectionEstablished")
                        ||!(number(b,"sampleDifferenceBefore")*number(b,"sampleDifferenceAfter")<0))return;
                }
                compare=sat(.4+.13*series.length());reserve=.65;present=.72;
            }else return;
            yield=.25+.15*reserve;
        }else return;
        out.put(P+"contrast",compare).put(P+"present",present).put(P+"reserve",reserve).put(P+"yield",yield);
    }
    static JSONObject current(JSONObject row,long now)throws Exception{
        if(row==null||!yes(row,"completion_observed"))return null;
        long at=row.optLong("created_ms",-1);
        JSONObject a=row.optJSONObject("appraisal"),d=a==null?null:a.optJSONObject("dimensions");
        if(at<=0||at>now||now-at>FRESH_MS||d==null||!(number(d,P+"yield")>0))return null;
        JSONObject small=new JSONObject().put("at",at);
        for(String k:new String[]{"contrast","present","reserve","yield"})small.put(k,sat(number(d,P+k)));
        return small;
    }
    record Cue(long at,float contrast,float present,float reserve,float floor){
        static final Cue NONE=new Cue(0,0,0,0,0);
        static Cue read(JSONObject affect){
            JSONObject e=affect==null?null:affect.optJSONObject("expression"),o=e==null?null:e.optJSONObject("communicative_motion");
            if(o==null||!(number(o,"yield")>0)||!(number(o,"at")>0))return NONE;
            return new Cue(o.optLong("at"),(float)sat(number(o,"contrast")),(float)sat(number(o,"present")),
                (float)sat(number(o,"reserve")),(float)sat(number(o,"yield")));
        }
    }
    record Pose(float gazeX,float eyeDrop,float tilt,float openHand,float palmForward,float brow){
        static final Pose STILL=new Pose(0,0,0,0,0,0);
    }
    static final class Track{
        private long newest,begin,span;
        private Cue current=Cue.NONE;
        boolean bind(Cue next,boolean allowed,long wall,long tick,float tempo){
            if(!allowed||next.at()==0||next.at()<newest||wall<next.at()||wall-next.at()>FRESH_MS){
                newest=Math.max(newest,next.at());return stop();
            }
            if(next.at()==newest)return false;
            newest=next.at();current=next;
            span=Math.round((1810+430*next.contrast()+260*next.floor())/Math.max(.7,Math.min(1.35,tempo)));
            begin=tick-(wall-next.at());
            if(tick>=begin+span){stop();return false;}return true;
        }
        boolean stop(){boolean active=current.at()!=0;current=Cue.NONE;span=0;return active;}
        boolean active(long t){return current.at()!=0&&t>=begin&&t<begin+span;}
        private static float smooth(float x){x=Math.max(0,Math.min(1,x));return x*x*(3-2*x);}
        private static float beat(float t,float a,float b,float c,float d){return smooth((t-a)/(b-a))*(1-smooth((t-c)/(d-c)));}
        Pose pose(long t){
            if(!active(t))return Pose.STILL;
            float f=(float)(t-begin)/span;
            float first=beat(f,0,.13f,.24f,.43f),second=beat(f,.23f,.40f,.48f,.65f),
                indicate=beat(f,.08f,.30f,.46f,.72f),qualify=beat(f,.38f,.54f,.61f,.80f),
                receive=beat(f,.57f,.73f,.84f,1);
            float scan=current.contrast(),show=current.present(),hesitate=current.reserve(),give=current.floor();
            return new Pose((1.7f*show+2.6f*scan)*first-3.1f*scan*second,
                .85f*indicate*show-.72f*receive*give,
                (2*show+3*scan)*first-(2.5f*scan)*second-2.2f*hesitate*qualify,
                12*show*indicate,8*give*receive,(1.9f*hesitate)*qualify+1.25f*give*receive);
        }
    }
}
