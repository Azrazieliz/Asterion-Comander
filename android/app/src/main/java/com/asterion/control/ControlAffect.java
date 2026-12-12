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
