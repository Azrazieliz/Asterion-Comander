package com.asterion.control;

import android.content.Context;
import android.graphics.Canvas;
import android.os.SystemClock;
import org.json.JSONArray;
import org.json.JSONObject;

import java.io.File;
import java.util.List;
import javax.crypto.KeyGenerator;
import javax.crypto.SecretKey;

/** Exercises production drawing decisions on a recording Canvas double, not a physical display. */
public final class ElysiumPresenceViewTest {
    private static int assertions;
    private static void check(boolean ok,String message) {
        assertions++;
        if(!ok)throw new AssertionError(message);
    }

    private static List<Float> draw(ElysiumPresenceView view) {
        Canvas canvas=new Canvas();
        view.onDraw(canvas);
        check(!canvas.points.isEmpty()&&canvas.points.stream().allMatch(Float::isFinite),"finite geometry");
        return canvas.points;
    }

    private static List<Float> render(ElysiumPresenceView view,JSONObject affect) {
        view.bind(affect,false,true);
        return draw(view);
    }

    private static void mapping() throws Exception {
        JSONObject dimensions=new JSONObject().put("activation",.4).put("focus",.5)
            .put("valence",-.6).put("curiosity",.3).put("confidence",-.8);
        JSONObject personality=new JSONObject().put("expressiveness",.2);
        JSONObject affect=new JSONObject().put("dimensions",dimensions).put("personality",personality)
            .put("valence",1).put("arousal",1).put("curiosity",1).put("confidence",1);
        ControlAffect.Presence partial=ControlAffect.presence(affect);
        check(partial.equals(new ControlAffect.Presence(-.6f,.53f,.3f,.1f,.26f,.75f)),
            "project raw activation, focus, personality and signed confidence; ignore conflicting flat values");
        JSONObject expression=new JSONObject().put("valence",.1).put("energy",.9)
            .put("attention",.2).put("openness",.25);
        affect.put("expression",expression);
        check(ControlAffect.presence(affect).equals(new ControlAffect.Presence(.1f,.9f,.3f,.1f,.25f,.2f)),
            "prefer explicit expression without applying the energy transformation twice");
        expression.put("valence",JSONObject.NULL).put("energy","NaN").put("attention",new JSONArray())
            .put("openness","Infinity");
        check(ControlAffect.presence(affect).equals(partial),"invalid channels fall back individually");
        dimensions.put("curiosity",9).put("confidence",-19).put("activation","-Infinity");
        expression.put("valence",-7).put("attention",7).put("openness",4);
        check(ControlAffect.presence(affect).equals(new ControlAffect.Presence(-1,.35f,1,0,1,1)),
            "invalid and excessive values remain finite and bounded");
        JSONObject legacy=new JSONObject().put("valence",-.3).put("arousal",.4)
            .put("curiosity",.5).put("confidence",.2);
        check(ControlAffect.presence(legacy).equals(new ControlAffect.Presence(-.3f,.4f,.5f,.2f,.5f,0)),
            "flat view inputs keep their original unsigned confidence");
    }

    private static void channels(JSONObject affect) throws Exception {
        ElysiumPresenceView view=new ElysiumPresenceView(new Context());
        List<Float> baseline=render(view,affect);
        for(String name:new String[]{"valence","energy","attention","openness","curiosity","confidence"}) {
            JSONObject copy=new JSONObject(affect.toString());
            boolean dimension="curiosity".equals(name)||"confidence".equals(name);
            copy.getJSONObject(dimension?"dimensions":"expression").put(name,"confidence".equals(name)?-.7:0);
            check(!baseline.equals(render(view,copy)),name+" must independently affect submitted geometry");
        }
        JSONObject missingProjection=new JSONObject(affect.toString());
        missingProjection.remove("expression");
        check(baseline.equals(render(view,missingProjection)),"reconstruct missing projection from grounded inputs");
        missingProjection.getJSONObject("personality").put("expressiveness",.1);
        check(!baseline.equals(render(view,missingProjection)),"temperament drives openness without projection");
    }

    private static void lifecycle(JSONObject snapshot,List<Float> changed) throws Exception {
        ElysiumPresenceView view=new ElysiumPresenceView(new Context());
        JSONObject state=new JSONObject(snapshot.toString());
        JSONObject task=new JSONObject().put("status","queued");
        state.put("tasks",new JSONArray().put(JSONObject.NULL).put(task));
        view.bindSnapshot(state,true);
        check(changed.equals(draw(view))&&view.delayed==0,"quiet snapshot renders immediately, queued is not running");
        int count=view.invalidations;
        view.bindSnapshot(new JSONObject(state.toString()),true);
        check(view.invalidations==count,"identical detached snapshots do not restart drawing");
        task.put("status","running");
        view.bindSnapshot(state,true);
        List<Float> active=draw(view);
        check(!active.equals(changed)&&view.delayed==0,"work gesture is distinct even in quiet mode");
        JSONObject expression=state.getJSONObject("affect").getJSONObject("expression");
        expression.put("attention",0);
        check(active.equals(draw(view)),"mutating a detached snapshot cannot alter the bound target");
        view.bindSnapshot(state,true);
        List<Float> refocused=draw(view);
        check(!refocused.equals(active),"focus still reaches gaze during running work");
        view.bindSnapshot(state,false);
        draw(view);
        check(view.delayed==1&&view.getContentDescription().toString().contains("active work"),
            "active state and bounded easing resume after quiet");
        task.put("status","completed");
        view.shown=false;
        view.bindSnapshot(state,false);
        draw(view);
        check(view.delayed==1,"hidden view must not perpetuate drawing");
        SystemClock.now+=1000;
        view.shown=true;
        List<Float> resumed=draw(view);
        check(view.delayed==1&&view.getContentDescription().toString().contains("available"),
            "no endless loop after missed frames");
        view.bindSnapshot(state,true);
        check(resumed.equals(draw(view)),"first late draw reached the exact target");
        view.bindSnapshot(null,true);
        check(draw(view).equals(render(new ElysiumPresenceView(new Context()),null)),
            "unavailable snapshot clears the previous expression");
    }

    public static void main(String[] args) throws Exception {
        KeyGenerator generator=KeyGenerator.getInstance("AES");
        generator.init(256);
        SecretKey key=generator.generateKey();
        File directory=new File(args[0]);
        ControlCognitiveStore store=new ControlCognitiveStore(directory,key);
        ElysiumPresenceView view=new ElysiumPresenceView(new Context());
        JSONObject empty=store.snapshot().getJSONObject("affect");
        List<Float> resting=render(view,empty);
        JSONObject appraisal=new JSONObject().put("progress",.9).put("feedback",.6)
            .put("effort",.7).put("agency",.8).put("novelty",.8).put("uncertainty",.4).put("surprise",.5);
        store.apply("experience",new JSONObject().put("id","event").put("appraisal",appraisal),"conversation:surface");
        JSONObject snapshot=store.snapshot(),affect=snapshot.getJSONObject("affect");
        check(affect.getInt("evidence_count")==1&&affect.getJSONObject("dimensions").getDouble("valence")>0,
            "encrypted store produced the grounded, nested affect");
        String before=affect.toString();
        List<Float> changed=render(view,affect);
        check(!resting.equals(changed),"grounded experience did not change any presence drawing command");
        check(affect.toString().equals(before),"rendering may not change cognitive evidence");
        check(!resting.equals(render(view,new ControlCognitiveStore(directory,key).snapshot().getJSONObject("affect"))),
            "reopened experience still drives expression");
        store.deleteConversation("surface");
        check(resting.equals(render(view,store.snapshot().getJSONObject("affect"))),
            "deleting sole experience restores initial expression");
        mapping();
        channels(affect);
        lifecycle(snapshot,changed);
        System.out.println(assertions+" grounded presence assertions passed (host geometry, not device pixels)");
    }
}
