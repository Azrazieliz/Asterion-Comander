package com.asterion.control;

import android.content.Context;
import android.graphics.Canvas;
import android.graphics.Color;
import android.graphics.LinearGradient;
import android.graphics.Paint;
import android.graphics.Path;
import android.graphics.RadialGradient;
import android.graphics.Shader;
import android.os.SystemClock;
import android.view.View;
import org.json.JSONArray;
import org.json.JSONObject;

/** Native procedural expression surface for the shared cognitive state. No dialogue or sensor inference lives here. */
public class ElysiumPresenceView extends View {
    private final Paint p=new Paint(Paint.ANTI_ALIAS_FLAG);
    private final Path path=new Path();
    // These gradients use the same local coordinates at every viewport size.
    // The canvas transform changes; the per-view shaders never need to.
    private final Shader aura=new RadialGradient(56,76,58,new int[]{0x276B8BFF,0x126F5DCF,0x006F5DCF},null,Shader.TileMode.CLAMP);
    private final Shader outfit=new LinearGradient(36,107,76,147,new int[]{0xFFE1DFFF,0xFF8F8AE5,0x889EA7FA},null,Shader.TileMode.CLAMP);
    private final Shader face=new LinearGradient(34,32,74,78,new int[]{0xFFFFF1F4,0xFFEBD8ED},null,Shader.TileMode.CLAMP);
    private ControlAffect.Presence target=ControlAffect.presence(null);
    private ControlAffect.Presence durableTarget=target;
    private JSONObject ephemeralNativePresence;
    private Object ephemeralPresenceScope;
    private ControlAffect.Motion motion=ControlAffect.motion(null,target);
    private float accent,lean,brace,targetLean,targetBrace;
    private float valence=target.valence(),arousal=target.arousal(),curiosity=target.curiosity();
    private float confidence=target.confidence(),openness=target.openness(),attention=target.attention(),work;
    enum Surface { OVERLAY, WORKSPACE, CHAT }
    private enum WorkStatus {
        UNKNOWN("work status unknown"), AVAILABLE("available"), PAUSED("work paused"), BLOCKED("work blocked"),
        QUEUED("work queued"), RUNNING("attending to active work");
        final String label;
        WorkStatus(String label){this.label=label;}
    }
    private final Surface surface;
    private Work workSummary=new Work(0,0,0,0,true);
    private final ElysiumDiscourseScore.Track discourse=new ElysiumDiscourseScore.Track();
    private boolean bound,quiet;
    private java.util.function.Supplier<NativeVoicePlayback.Presentation> speechPresentation;
    private double jaw,rounded,spread;
    /** A transient pose source tracks the same native speech playback epoch. */
    Runnable bindSpeechPresentation(java.util.function.Supplier<NativeVoicePlayback.Presentation> source){
        speechPresentation=source;invalidate();
        return ()->{if(speechPresentation==source){speechPresentation=null;jaw=rounded=spread=0;invalidate();}};
    }

    private long lastFrame,settleBy;
    private int frames;
    private long drawNanos;

    public ElysiumPresenceView(Context context){this(context,Surface.OVERLAY);}
    ElysiumPresenceView(Context context,Surface surface) {
        super(context);
        this.surface=surface;
        setMinimumWidth(DesignSystem.dp(context,64));setMinimumHeight(DesignSystem.dp(context,96));
        describe();
        setImportantForAccessibility(IMPORTANT_FOR_ACCESSIBILITY_YES);setFocusable(true);
    }

    String appearanceDescription(){return "";}
    final void describe(){
        String action=surface==Surface.WORKSPACE?"open presence controls":surface==Surface.CHAT?"open native conversation":"continue your conversation";
        // The workspace can describe its visible counts. Keep the system overlay
        // at its existing coarse status; never put task details into this label.
        String status=surface==Surface.WORKSPACE?workSummary.accessible():workSummary.status().label;
        setContentDescription("Elysium, "+(quiet?"quiet, ":"")+status+". Tap to "+action+"."+appearanceDescription());
    }

    /** Project on the reader without touching a View. No source, task or
     * expression JSON travels with the queued overlay callback. */
    record Frame(ControlAffect.Presence target,ControlAffect.Motion motion,Work work,ElysiumDiscourseScore.Cue cue) {
        String headline(){return work.headline();}
    }

    @FunctionalInterface interface TaskVisitor {void visit(int index,String status);}

    /** The workspace and the spoken accessibility description use the same
     * observed task states, independent of task ordering or quiet mode. */
    record Work(int running,int queued,int blocked,int paused,boolean unknown,int reassessment) {
        Work(int running,int queued,int blocked,int paused,boolean unknown){this(running,queued,blocked,paused,unknown,0);}
        static Work read(JSONArray rows,TaskVisitor visitor){
            int running=0,queued=0,blocked=0,paused=0,reassessment=0;
            boolean unknown=rows==null,observed=false;
            for(int i=0;rows!=null&&i<rows.length();i++){
                JSONObject task=rows.optJSONObject(i);
                if(task==null&&rows.isNull(i))continue; // Retain support for sparse task arrays.
                observed=true;
                String status=task==null?"":task.optString("status");
                if(task!=null&&visitor!=null)visitor.visit(i,status);
                JSONObject impact=task==null?null:task.optJSONObject("semanticReassessment");
                if(impact!=null&&Boolean.TRUE.equals(impact.opt("reassessmentRequired")))reassessment++;
                switch(status){
                    case "running" -> running++;
                    case "queued" -> queued++;
                    case "blocked" -> blocked++;
                    case "paused" -> paused++;
                    case "completed","succeeded","failed","cancelled","canceled" -> {}
                    default -> unknown=true;
                }
            }
            // A nonempty array with no usable rows is not proof of availability.
            if(rows!=null&&rows.length()!=0&&!observed)unknown=true;
            return new Work(running,queued,blocked,paused,unknown,reassessment);
        }
        WorkStatus status(){
            if(running>0)return WorkStatus.RUNNING;
            if(queued>0)return WorkStatus.QUEUED;
            if(blocked>0)return WorkStatus.BLOCKED;
            if(paused>0)return WorkStatus.PAUSED;
            return unknown?WorkStatus.UNKNOWN:WorkStatus.AVAILABLE;
        }
        String accessible(){
            String primary=status().label;
            if(reassessment==0&&(long)running+queued+blocked+paused+(unknown?1:0)<=1)return primary;
            return primary+". "+headline().replace(" · ",", ");
        }
        String headline(){
            java.util.StringJoiner summary=new java.util.StringJoiner(" · ");
            if(running>0)summary.add(running+" active "+(running==1?"lane":"lanes"));
            if(queued>0)summary.add(queued+" queued");
            if(blocked>0)summary.add(blocked+" blocked");
            if(paused>0)summary.add(paused+" paused");
            if(reassessment>0)summary.add(reassessment+" to reassess");
            if(unknown)summary.add(summary.length()==0?"Work status unavailable":"Other status unknown");
            return summary.length()==0?"Native intelligence workspace":summary.toString();
        }
    }

    static Frame project(JSONObject snapshot) {return snapshotFrame(snapshot,null,false);}


    static Frame projectWorkspace(JSONObject snapshot,TaskVisitor visitor) {
        return snapshotFrame(snapshot,visitor,true);
    }
    private static Frame snapshotFrame(JSONObject snapshot,TaskVisitor visitor,boolean workspace){
        if(snapshot!=null&&snapshot.has("error"))snapshot=null;
        JSONArray tasks=snapshot==null?null:snapshot.optJSONArray("tasks");
        return project(snapshot==null?null:snapshot.optJSONObject("affect"),Work.read(tasks,visitor),workspace);
    }

    private static Frame project(JSONObject affect,Work work,boolean workspace) {
        ControlAffect.Presence next=ControlAffect.presence(affect);
        return new Frame(next,ControlAffect.motion(affect,next),work,workspace
            ?ElysiumDiscourseScore.Cue.read(affect):ElysiumDiscourseScore.Cue.NONE);
    }

    void bindSnapshot(JSONObject snapshot,boolean quiet) {
        bindFrame(snapshotFrame(snapshot,null,surface==Surface.WORKSPACE),quiet);
    }

    public void bind(JSONObject affect,boolean active,boolean quiet) {
        bindFrame(project(affect,new Work(active?1:0,0,0,0,false),surface==Surface.WORKSPACE),quiet);
    }

    /** Only the explicitly opened live conversation owns this transient
     * plan. It never writes shared persistent experience. */
    void bindNativePresence(Object scope,JSONObject plan){
        if(scope==null)return;
        if(plan==null){if(ephemeralPresenceScope!=scope)return;ephemeralPresenceScope=null;ephemeralNativePresence=null;target=durableTarget;transition();return;}
        ephemeralPresenceScope=scope;ephemeralNativePresence=plan;
        target=quiet?durableTarget:ControlAffect.contextualPresence(durableTarget,plan);transition();
    }

    void bindFrame(Frame frame,boolean quiet) {
        durableTarget=frame.target();ControlAffect.Presence next=quiet?durableTarget:ControlAffect.contextualPresence(durableTarget,ephemeralNativePresence);
        ControlAffect.Motion nextMotion=frame.motion();
        Work nextWork=frame.work();
        boolean phrase=discourse.bind(frame.cue(),surface==Surface.WORKSPACE&&!quiet&&isShown()&&getWindowVisibility()==VISIBLE,
            System.currentTimeMillis(),SystemClock.uptimeMillis(),nextMotion.tempo());
        boolean redraw=phrase||!bound||!target.equals(next)||!motion.equals(nextMotion)||this.quiet!=quiet
            ||(workSummary.running()>0)!=(nextWork.running()>0);
        boolean relabel=!bound||this.quiet!=quiet||(surface==Surface.WORKSPACE
            ?!workSummary.equals(nextWork):workSummary.status()!=nextWork.status()||workSummary.reassessment()!=nextWork.reassessment());
        if(!redraw&&!relabel)return;
        bound=true;target=next;motion=nextMotion;workSummary=nextWork;this.quiet=quiet;
        if(relabel)describe();
        if(redraw)transition();
    }

    /** Quiet is an immediate display choice, not a new cognitive observation. */
    void setQuiet(boolean quiet){
        if(this.quiet==quiet)return;
        this.quiet=quiet;target=quiet?durableTarget:ControlAffect.contextualPresence(durableTarget,ephemeralNativePresence);if(quiet)discourse.stop();
        describe();transition();
    }

    private void transition(){
        settleBy=SystemClock.uptimeMillis()+600;
        lastFrame=0;
        invalidate();
    }
    /** Counterbalance the actual displacement. At a clamped boundary the
     * unconsumed drag increases bracing without moving outside the safe area.
     * These transient physical cues never become cognitive evidence. */
    void dragResponse(int dx,int dy,int actualX,int actualY) {
        double w=Math.max(1,getWidth()),h=Math.max(1,getHeight());
        double resistedX=(dx-(double)actualX)/w,resistedY=(dy-(double)actualY)/h;
        float nextLean=(float)(-4*Math.tanh(actualX/w)-2*Math.tanh(resistedX));
        float nextBrace=(float)Math.tanh(Math.hypot(actualX/w,actualY/h)+Math.hypot(resistedX,resistedY));
        if(nextLean==targetLean&&nextBrace==targetBrace)return;
        targetLean=nextLean;targetBrace=nextBrace;
        settleBy=SystemClock.uptimeMillis()+600;
        invalidate();
    }

    public JSONObject renderingMeasurements() {
        JSONObject result=new JSONObject();
        try {result.put("drawnFrames",frames).put("drawNanos",drawNanos).put("measurement","view CPU draw only; device composition unmeasured");}
        catch(org.json.JSONException impossible){throw new IllegalStateException(impossible);}return result;
    }
    private void fill(int color) {p.setShader(null);p.setColor(color);p.setStyle(Paint.Style.FILL);}
    private void stroke(int color,float width) {p.setShader(null);p.setColor(color);p.setStyle(Paint.Style.STROKE);p.setStrokeWidth(width);p.setStrokeCap(Paint.Cap.ROUND);p.setStrokeJoin(Paint.Join.ROUND);}
    private void curve(Canvas c,float x1,float y1,float x2,float y2,float x3,float y3) {path.reset();path.moveTo(x1,y1);path.quadTo(x2,y2,x3,y3);c.drawPath(path,p);}
    @Override protected void onDraw(Canvas c) {
        long start=System.nanoTime();super.onDraw(c);long now=SystemClock.uptimeMillis();
        float dt=lastFrame==0?.04f:Math.min(.1f,(now-lastFrame)/1000f);lastFrame=now;
        // A hidden or throttled view may miss every intermediate frame. The
        // next draw after the deadline must still reach the exact target.
        float blend=quiet||now>=settleBy?1f:Math.min(1,dt*11*motion.tempo()),remain=1-blend;
        valence=remain*valence+blend*target.valence();
        arousal=remain*arousal+blend*target.arousal();
        curiosity=remain*curiosity+blend*target.curiosity();
        confidence=remain*confidence+blend*target.confidence();
        openness=remain*openness+blend*target.openness();
        attention=remain*attention+blend*target.attention();
        // A running task raises the hand; it does not overwrite cognitive attention.
        boolean active=workSummary.running()>0;
        work=remain*work+blend*(active?1:0);
        accent=remain*accent+blend*(active||quiet?0:motion.playfulAccent());
        lean=quiet?0:remain*lean+blend*targetLean;
        brace=quiet?0:remain*brace+blend*targetBrace;
        if(quiet||!isShown()||getWindowVisibility()!=VISIBLE)discourse.stop();
        ElysiumDiscourseScore.Pose speechPose=discourse.pose(now);
        NativeVoicePlayback.Presentation presented=null;
        if(!quiet&&speechPresentation!=null&&isShown()&&getWindowVisibility()==VISIBLE)
            try{presented=speechPresentation.get();}catch(RuntimeException unavailable){}
        boolean speaking=presented!=null&&presented.active()&&presented.mouth().nativePhone();
        NativeVoicePlayback.Mouth mouth=speaking?presented.mouth():NativeVoicePlayback.Mouth.NEUTRAL;
        jaw=.32*jaw+.68*mouth.jaw();rounded=.32*rounded+.68*mouth.round();spread=.32*spread+.68*mouth.spread();

        float s=Math.min(getWidth()/112f,getHeight()/160f);c.save();c.translate((getWidth()-112*s)/2f,(getHeight()-160*s)/2f);c.scale(s,s);
        fill(Color.WHITE);p.setShader(aura);
        c.drawOval(0,9,112,155,p);p.setShader(null);
        // Original procedural figure; independently acquired Character/Animation material remains a separate qualification obligation.
        c.save();c.rotate((curiosity-.5f)*5+lean+speechPose.tilt(),56,86);
        fill(0x887B6EE5);path.reset();path.moveTo(36,83);path.cubicTo(25,94,34,120,21,140);path.quadTo(54,159,90,140);path.cubicTo(78,123,86,99,75,84);path.close();c.drawPath(path,p);
        fill(0xFFCBC4FF);c.drawRoundRect(49,72,63,92,5,5,p);
        fill(0xFFE6E2FF);path.reset();path.moveTo(40,84);path.quadTo(55,94,72,84);path.quadTo(82,102,77,118);path.quadTo(57,128,34,117);path.quadTo(31,96,40,84);path.close();c.drawPath(path,p);
        p.setShader(outfit);
        path.reset();path.moveTo(36,111);path.quadTo(54,118,76,111);path.cubicTo(78,123,78,138,88,144);path.quadTo(54,155,25,142);path.cubicTo(34,133,33,119,36,111);path.close();c.drawPath(path,p);p.setShader(null);
        stroke(0xFF8BF0F1,1.25f);curve(c,36,114,55,123,76,114);curve(c,29,141,55,151,84,143);
        fill(0xFFEEE9FF);c.drawRoundRect(42,145,49,156,3,3,p);c.drawRoundRect(64,146,71,157,3,3,p);
        float leftHandX=23-brace*3-.55f*speechPose.palmForward(),leftHandY=116-brace*8-speechPose.palmForward();
        float rightHandX=89+work*4+.52f*speechPose.openHand(),rightHandY=106-work*6-speechPose.openHand();
        stroke(0xFFD8D0FA,7);curve(c,37,93,26,103,leftHandX,leftHandY);curve(c,74,93,83,100-.48f*speechPose.openHand(),rightHandX,rightHandY);
        fill(0xFFF4E5F4);c.drawCircle(leftHandX,leftHandY+1,4,p);c.drawCircle(rightHandX+1,rightHandY,4,p);
        fill(0xFF9B96DC);path.reset();path.moveTo(30,48);path.cubicTo(31,14,78,10,85,41);path.cubicTo(92,59,80,74,86,99);path.quadTo(68,95,71,67);path.lineTo(39,66);path.quadTo(40,90,27,98);path.cubicTo(32,81,22,65,30,48);c.drawPath(path,p);
        p.setShader(face);c.drawOval(34,30,78,80,p);p.setShader(null);
        fill(0xFFDBD7FF);path.reset();path.moveTo(29,48);path.cubicTo(27,18,73,9,82,39);path.lineTo(78,61);path.quadTo(69,51,65,33);path.quadTo(59,48,38,53);path.lineTo(36,64);path.close();c.drawPath(path,p);
        stroke(0xFFB2AAEF,1.1f);curve(c,42,26,55,20,70,30);curve(c,39,33,50,29,58,25);
        float eyeY=58-arousal*1.6f+speechPose.eyeDrop(),gaze=attention*(.6f+.6f*confidence)+(curiosity-.5f)*(2-confidence)+speechPose.gazeX();
        float lid=(openness-.5f)*1.2f;
        fill(0xFF574C9F);c.drawOval(41+gaze,eyeY-3.1f-lid,47+gaze,eyeY+3.4f+lid,p);c.drawOval(62+gaze,eyeY-3.1f-lid,68+gaze,eyeY+3.4f+lid,p);
        fill(0xFFB7FFF2);c.drawCircle(44.2f+gaze,eyeY+1,.95f,p);c.drawCircle(65.2f+gaze,eyeY+1,.95f,p);
        fill(Color.WHITE);c.drawCircle(43.2f+gaze,eyeY-1.6f,.9f,p);c.drawCircle(64.2f+gaze,eyeY-1.6f,.9f,p);
        stroke(0xFF8477B5,1.2f);
        curve(c,40,eyeY-6-curiosity*2,44,eyeY-7-arousal*2-accent*3-speechPose.brow(),48,eyeY-6);
        curve(c,61,eyeY-6,65,eyeY-7-arousal*2-.45f*speechPose.brow(),69,eyeY-6-curiosity*2);
        stroke(0xFFAC7F9D,1.35f);
        if(speaking||jaw>.02){float half=(float)(5.5+spread*1.6-rounded*2.7),depth=(float)(jaw*4.5);
            if(depth>.25){fill(0xFF714B68);c.drawOval(56-half,69-depth*.42f,56+half,69+depth,p);}
            else curve(c,56-half,69,56,69+(float)(rounded*.8),56+half,69);
        }else curve(c,50,69,56,69+valence*3,61,69);
        fill(0x326E63C3);c.drawCircle(40,66,3.8f,p);c.drawCircle(71,66,3.8f,p);
        fill(0xFF9CEDE8);path.reset();path.moveTo(77,34);path.lineTo(84,39);path.lineTo(78,46);path.lineTo(75,41);path.close();c.drawPath(path,p);
        stroke(quiet?0xFF9593B1:0xFF83E7E1,1.3f);c.drawArc(44,150,70,160,20,140,false,p);c.restore();c.restore();frames++;drawNanos+=System.nanoTime()-start;
        // Finite easing after actual state changes; no permanent animation loop.
        if(!quiet&&(now<settleBy||discourse.active(now)||speechPresentation!=null||jaw>.02)&&isShown()&&getWindowVisibility()==VISIBLE)postInvalidateDelayed(32);
    }
}
