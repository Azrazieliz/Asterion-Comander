package com.asterion.control;

import android.content.Context;
import android.graphics.Canvas;
import android.graphics.Shader;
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

    private static void floatingFallback() {
        ElysiumFloatingView view=new ElysiumFloatingView(new Context());
        var artwork=new android.graphics.Bitmap();
        for(String status:new String[]{"Checking","Unavailable"}) {
            view.present(artwork,"Owner's selected character");
            Canvas verified=new Canvas();view.onDraw(verified);
            check(verified.bitmap==artwork&&verified.points.isEmpty()&&verified.caption==null,
                "only the verified artwork should draw when available");

            view.present(null,status);
            Canvas fallback=new Canvas();view.onDraw(fallback);
            check(fallback.bitmap==null&&!fallback.points.isEmpty(),
                "show the native avatar, never the lost artwork, while "+status);
            check(status.equals(fallback.caption)&&fallback.baseline>view.getHeight()*.75f,
                "a visible status must not replace the face");
            String description=view.getContentDescription().toString();
            check(description.contains(status)&&!description.contains("Owner's selected character"),
                "accessibility reports current availability rather than the old selection");
        }
        view.present(null,null);
        Canvas cleared=new Canvas();view.onDraw(cleared);
        check(!cleared.points.isEmpty()&&cleared.bitmap==null&&cleared.caption==null,"normal presence after clear");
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
        // Compare with a separately settled normal view, not quiet mode,
        // which intentionally suppresses contextual emphasis.
        check(resumed.equals(pose(state.getJSONObject("affect"),false,false,true)),
            "first late draw reached the exact target");
        view.bindSnapshot(null,true);
        check(draw(view).equals(render(new ElysiumPresenceView(new Context()),null)),
            "unavailable snapshot clears the previous expression");
    }

    private static void temperament(ControlCognitiveStore store,File directory,SecretKey key) throws Exception {
        JSONObject initial=store.snapshot().getJSONObject("affect");
        JSONObject prior=initial.getJSONObject("personality");
        check(prior.optDouble("liveliness",.5)>.5&&prior.optDouble("playfulness",.5)>.5
            &&prior.optDouble("expressiveness",.5)>.5,"Q17 initial temperament is missing or neutral");
        check(initial.getInt("evidence_count")==0&&initial.getJSONObject("interests").length()==0
            &&!initial.getBoolean("subjective_consciousness_claimed"),"temperament is not an experience");
        for(String axis:new String[]{"valence","activation","curiosity","confidence","focus"})
            check(initial.getJSONObject("dimensions").getDouble(axis)==0,"no invented "+axis);
        JSONObject task=new JSONObject().put("progress",-1).put("agency",1).put("effort",.8).put("uncertainty",1);
        store.apply("experience",new JSONObject().put("id","failed-task").put("appraisal",task),"conversation:task");
        JSONObject failed=store.snapshot().getJSONObject("affect");
        check(failed.getJSONObject("expression").getDouble("valence")<0,"failure is not forced into a smile");
        for(String trait:new String[]{"liveliness","playfulness","expressiveness"})
            check(failed.getJSONObject("personality").getDouble(trait)==prior.getDouble(trait),
                "ordinary task outcomes are not manner feedback: "+trait);
        JSONObject axes=new JSONObject().put("temperament.liveliness",1).put("temperament.playfulness",-1)
            .put("temperament.expressiveness",-1).put("novelAxis",.4);
        store.apply("experience",new JSONObject().put("id","manner-feedback").put("appraisal",
            new JSONObject().put("dimensions",axes)),"conversation:style");
        JSONObject after=store.snapshot().getJSONObject("affect");
        JSONObject traits=after.getJSONObject("personality");
        check(traits.getDouble("liveliness")>prior.getDouble("liveliness")
            &&traits.getDouble("playfulness")<prior.getDouble("playfulness")
            &&traits.getDouble("expressiveness")<prior.getDouble("expressiveness"),"signed style feedback evolves traits");
        check(after.getJSONObject("dimensions").has("extension.novelAxis"),"new dimensions remain open");
        JSONObject reopened=new ControlCognitiveStore(directory,key).snapshot().getJSONObject("affect");
        for(String trait:new String[]{"liveliness","playfulness","expressiveness"})
            check(reopened.getJSONObject("personality").getDouble(trait)==traits.getDouble(trait),"restart: "+trait);
        store.deleteConversation("style");
        JSONObject surviving=store.snapshot().getJSONObject("affect");
        check(surviving.getInt("evidence_count")==1&&surviving.getJSONObject("dimensions").getDouble("valence")<0,
            "deleting feedback preserves independently supported failure");
        for(String trait:new String[]{"liveliness","playfulness","expressiveness"})
            check(surviving.getJSONObject("personality").getDouble(trait)==prior.getDouble(trait),
                "deletion reverses only the learned style: "+trait);
        store.deleteConversation("task");
    }

    private static List<Float> pose(JSONObject affect,boolean active,boolean quiet,boolean settle) {
        ElysiumPresenceView view=new ElysiumPresenceView(new Context());
        view.bind(affect,active,quiet);
        if(settle)SystemClock.now+=1000;
        return draw(view);
    }

    private static void context(JSONObject affect) throws Exception {
        JSONObject animated=new JSONObject(affect.toString());
        JSONObject restrained=new JSONObject(affect.toString());
        restrained.getJSONObject("personality").put("liveliness",0);
        check(!pose(animated,false,false,false).equals(pose(restrained,false,false,false)),"liveliness changes movement rate");
        check(pose(animated,false,false,true).equals(pose(restrained,false,false,true)),"tempo cannot change the final affect");
        restrained.getJSONObject("personality").put("playfulness",0);
        check(!pose(animated,false,false,true).equals(pose(restrained,false,false,true)),"positive context permits playful emphasis");
        check(pose(animated,false,true,true).equals(pose(restrained,false,true,true)),"quiet suppresses emphasis");
        check(pose(animated,true,false,true).equals(pose(restrained,true,false,true)),"active work stays focused");
        for(JSONObject state:new JSONObject[]{animated,restrained})state.getJSONObject("expression").put("attention",1);
        check(pose(animated,false,false,true).equals(pose(restrained,false,false,true)),"full focus suppresses emphasis");
        for(JSONObject state:new JSONObject[]{animated,restrained})state.getJSONObject("expression").put("attention",.6).put("valence",-.2);
        check(pose(animated,false,false,true).equals(pose(restrained,false,false,true)),"negative appraisal suppresses emphasis");
        for(JSONObject state:new JSONObject[]{animated,restrained}){
            state.getJSONObject("expression").put("valence",1);
            state.getJSONObject("dimensions").put("confidence",-1);
        }
        check(pose(animated,false,false,true).equals(pose(restrained,false,false,true)),
            "complete uncertainty suppresses emphasis");
    }

    private static void balance(JSONObject affect) {
        ElysiumPresenceView view=new ElysiumPresenceView(new Context());
        view.bind(affect,false,false);
        SystemClock.now+=1000;
        List<Float> rest=draw(view);
        view.dragResponse(56,0,56,0);
        SystemClock.now+=1000;
        List<Float> right=draw(view);
        view.dragResponse(-56,0,-56,0);
        SystemClock.now+=1000;
        List<Float> left=draw(view);
        check(!right.equals(left)&&!left.equals(rest),"opposite drags counterbalance in opposite directions");
        view.dragResponse(56,0,0,0);
        SystemClock.now+=1000;
        List<Float> resisted=draw(view);
        check(!resisted.equals(right)&&!resisted.equals(rest),"blocked displacement is distinct from free movement");
        view.dragResponse(0,80,0,80);
        SystemClock.now+=1000;
        check(!rest.equals(draw(view)),"vertical displacement braces independently of horizontal lean");
        view.dragResponse(0,0,0,0);
        SystemClock.now+=1000;
        check(rest.equals(draw(view)),"release returns to the current affect without a continuing loop");
        view.bind(affect,false,true);
        List<Float> quiet=draw(view);
        int delayed=view.delayed;
        view.dragResponse(400,-200,20,-90);
        check(quiet.equals(draw(view))&&view.delayed==delayed,"quiet keeps placement live without extra animation");
    }

    private static void projection(JSONObject affect) throws Exception {
        JSONObject source=new JSONObject().put("text","synthetic fixture only");
        JSONObject task=new JSONObject().put("status","running").put("objective","synthetic work");
        JSONObject state=new JSONObject().put("affect",new JSONObject(affect.toString()))
            .put("tasks",new JSONArray().put(task)).put("sources",new JSONArray().put(source));
        ElysiumPresenceView.Frame pending=ElysiumPresenceView.project(state);
        for(var field:ElysiumPresenceView.Frame.class.getRecordComponents()){
            Class<?> type=field.getType();
            check(type==ControlAffect.Presence.class||type==ControlAffect.Motion.class||type==ElysiumPresenceView.Work.class,
                "no retained work or source objects in the pending frame");
        }
        for(var field:ElysiumPresenceView.Work.class.getRecordComponents())
            check(field.getType().isPrimitive(),"no task details retained in the work indicator");
        source.put("text","different source");task.put("objective","different task");
        check(pending.equals(ElysiumPresenceView.project(state)),"unrelated private text is not part of the pose");
        state.getJSONObject("affect").getJSONObject("expression").put("valence",-1);
        task.put("status","completed");
        ElysiumPresenceView view=new ElysiumPresenceView(new Context());
        view.bindFrame(pending,true);
        check(view.getContentDescription().toString().contains("active work")&&view.delayed==0,
            "work frozen on read, quiet selected at delivery");
        check(draw(view).equals(pose(affect,true,true,true)),"queued pose cannot alias an updated snapshot");
        view.bindSnapshot(state,true);
        check(view.getContentDescription().toString().contains("available")&&!draw(view).equals(pose(affect,true,true,true)),
            "a fresh projection receives the newer state");
    }

    private static void workStatus() throws Exception {
        ElysiumPresenceView view=new ElysiumPresenceView(new Context());
        JSONObject state=new JSONObject();JSONArray tasks=new JSONArray();state.put("tasks",tasks);
        String[] statuses={"paused","blocked","queued","running"};
        String[] labels={"work paused","work blocked","work queued","active work"};
        for(int i=0;i<statuses.length;i++){
            tasks.put(new JSONObject().put("status",statuses[i]));
            ElysiumPresenceView.Frame frame=ElysiumPresenceView.project(state);
            view.bindFrame(frame,true);
            check(view.getContentDescription().toString().contains(labels[i]),"work label for "+statuses[i]);
            check(frame.headline().contains(i==3?"1 active lane":"1 "+statuses[i]),"count "+statuses[i]);
        }
        JSONArray reversed=new JSONArray();for(int i=tasks.length()-1;i>=0;i--)reversed.put(tasks.get(i));
        check(ElysiumPresenceView.project(state).equals(ElysiumPresenceView.project(new JSONObject().put("tasks",reversed))),
            "task order changed the projected work status");
        check(ElysiumPresenceView.project(state).headline().equals("1 active lane · 1 queued · 1 blocked · 1 paused"),
            "mixed task counts");
        tasks.put(new JSONObject().put("status","running"));
        check(ElysiumPresenceView.project(state).headline().startsWith("2 active lanes"),"plural live count");
        state.put("tasks",new JSONArray().put(new JSONObject().put("status","unknown")));
        view.bindSnapshot(state,false);
        check(view.getContentDescription().toString().contains("unknown")
            &&ElysiumPresenceView.project(state).headline().equals("Work status unavailable"),"unknown is not available");
    }

    private static void parallelSummary()throws Exception{
        ElysiumPresenceView workspace=new ElysiumPresenceView(new Context(),ElysiumPresenceView.Surface.WORKSPACE);
        ElysiumPresenceView overlay=new ElysiumPresenceView(new Context());
        JSONArray tasks=new JSONArray();
        JSONObject state=new JSONObject().put("tasks",tasks);
        tasks.put(new JSONObject().put("status","running").put("objective","synthetic private label"));
        workspace.bindSnapshot(state,false);overlay.bindSnapshot(state,false);
        String coarse=overlay.getContentDescription().toString();
        int calls=workspace.invalidations,delayed=workspace.delayed;
        tasks.put(new JSONObject().put("status","running")).put(new JSONObject().put("status","blocked"))
            .put(new JSONObject().put("status","paused")).put(new JSONObject().put("status","queued"));
        workspace.bindSnapshot(state,false);overlay.bindSnapshot(state,false);
        String mixed=workspace.getContentDescription().toString();
        check(mixed.contains("2 active lanes, 1 queued, 1 blocked, 1 paused"),"parallel work summary missing counts");
        check(!mixed.contains("synthetic")&&mixed.contains("open presence controls"),"workspace action or privacy");
        check(overlay.getContentDescription().toString().equals(coarse),"overlay exposed extra work data");
        tasks.getJSONObject(2).put("status","unknown");
        workspace.bindSnapshot(state,false);
        String changed=workspace.getContentDescription().toString();
        check(!changed.contains("blocked")&&changed.contains("Other status unknown"),"dominant status hid uncertainty");
        check(workspace.invalidations==calls&&workspace.delayed==delayed,"status counts restarted motion");
        workspace.setQuiet(true);
        check(workspace.getContentDescription().toString().contains("2 active lanes")
            &&workspace.getContentDescription().toString().contains("quiet"),"quiet masked the actual counts");
        JSONArray sparse=new JSONArray().put(JSONObject.NULL).put(JSONObject.NULL);
        state.put("tasks",sparse);
        workspace.bindSnapshot(state,true);overlay.bindSnapshot(state,true);
        check(workspace.getContentDescription().toString().contains("work status unknown")
            &&overlay.getContentDescription().toString().contains("work status unknown")
            &&ElysiumPresenceView.project(state).headline().equals("Work status unavailable"),"null rows reported available");
        sparse.put(new JSONObject().put("status","completed"));
        workspace.bindSnapshot(state,true);
        check(workspace.getContentDescription().toString().contains("available"),"real sparse rows dropped");
        state.put("tasks",new JSONArray());workspace.bindSnapshot(state,true);
        check(workspace.getContentDescription().toString().contains("available"),"legitimate empty workload is unknown");
    }

    private static void quietSwitch(JSONObject affect) throws Exception {
        ElysiumPresenceView view=new ElysiumPresenceView(new Context());
        JSONObject state=new JSONObject().put("affect",affect).put("tasks",new JSONArray()
            .put(new JSONObject().put("status","queued")).put(new JSONObject().put("status","running")));
        view.bindSnapshot(state,false);draw(view);
        int delayed=view.delayed;
        view.setQuiet(true);
        String description=view.getContentDescription().toString();
        check(description.contains("quiet")&&description.contains("active work")&&description.contains("open Control"),
            "quiet is independent of task progress and the overlay action");
        check(draw(view).equals(pose(affect,true,true,true))&&view.delayed==delayed,
            "quiet change settles immediately without replacing the bound expression or scheduling more frames");
        int calls=view.invalidations;
        view.setQuiet(true);
        check(view.invalidations==calls,"repeated preference notification restarted drawing");
        view.setQuiet(false);draw(view);
        check(view.delayed==delayed+1&&!view.getContentDescription().toString().contains("quiet"),
            "unquiet restores bounded motion without a new snapshot");
        ElysiumPresenceView inline=new ElysiumPresenceView(new Context(),ElysiumPresenceView.Surface.WORKSPACE);
        inline.bindSnapshot(null,false);
        check(inline.getContentDescription().toString().contains("work status unknown")
            &&inline.getContentDescription().toString().contains("open presence controls"),"workspace action and unknown work");
        inline.bindSnapshot(new JSONObject().put("error","test-only").put("tasks",new JSONArray()),true);
        check(inline.getContentDescription().toString().contains("work status unknown")
            &&!inline.getContentDescription().toString().contains("test-only"),"failed snapshot is not availability");
        state.getJSONArray("tasks").remove(1);
        inline.bindSnapshot(state,true);
        check(inline.getContentDescription().toString().contains("work queued"),"queued is not active or idle");
    }

    private static void simultaneousFeedback() throws Exception {
        JSONObject positive=new JSONObject().put("category","experience").put("id","a")
            .put("created_ms",1000).put("importance",1).put("appraisal",new JSONObject().put("feedback",1)
                .put("dimensions",new JSONObject().put("temperament.liveliness",1)));
        JSONObject correction=new JSONObject().put("category","experience").put("id","b")
            .put("created_ms",1000).put("importance",1).put("appraisal",new JSONObject().put("feedback",-1)
                .put("dimensions",new JSONObject().put("temperament.liveliness",-1)));
        JSONObject first=ControlAffect.derive(new JSONArray().put(positive).put(correction),1100);
        JSONObject reversed=ControlAffect.derive(new JSONArray().put(correction).put(positive),1100);
        check(ControlAffect.presence(first).equals(ControlAffect.presence(reversed)),
            "record enumeration must not choose a different expression");
        check(first.getJSONObject("personality").toString().equals(reversed.getJSONObject("personality").toString()),
            "equal-time appraisals must replay identically");
        positive.put("created_ms",1001);
        JSONObject later=ControlAffect.derive(new JSONArray().put(positive).put(correction),1100);
        check(first.getJSONObject("personality").getDouble("liveliness")!=later.getJSONObject("personality").getDouble("liveliness"),
            "identity ordering must not override genuine chronology");
    }

    private static void renderingResources(JSONObject affect) {
        int initial=Shader.created;
        ElysiumPresenceView view=new ElysiumPresenceView(new Context());
        view.bind(affect,false,false);
        view.onDraw(new Canvas());
        int first=Shader.created-initial;
        check(first==3,"expected aura, outfit and face gradients");
        for(int i=1;i<120;i++){
            SystemClock.now+=16;
            view.dragResponse(i,-i,Math.min(56,i),-Math.min(40,i));
            view.onDraw(new Canvas());
        }
        check(Shader.created==initial+first,"120 draws created "+(Shader.created-initial)+" gradients");
        ElysiumPresenceView second=new ElysiumPresenceView(new Context());
        second.bind(affect,true,true);second.onDraw(new Canvas());
        check(Shader.created==initial+2*first,"each surface owns its own shader resources");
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
        temperament(store,directory,key);
        simultaneousFeedback();
        projection(affect);
        workStatus();parallelSummary();
        quietSwitch(affect);
        context(affect);
        balance(affect);
        renderingResources(affect);
        floatingFallback();
        mapping();
        channels(affect);
        lifecycle(snapshot,changed);
        System.out.println(assertions+" grounded presence assertions passed (host geometry, not device pixels)");
    }
}
