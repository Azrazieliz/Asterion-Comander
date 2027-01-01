package com.asterion.control;

import com.asterion.control.ControlCognitionActivity.TaskControls;
import com.asterion.control.ControlCognitionActivity.NativeStatus;
import org.json.JSONObject;

/** Task-card controls and evidence. No operation, worker, owner data or UI is started. */
public final class ControlWorkControlsTest {
    private static int cases;
    private static JSONObject row(String status)throws Exception{
        return new JSONObject().put("id","synthetic").put("status",status);
    }
    private static void expect(JSONObject task,String primary,String pending,boolean cancel){
        cases++;
        TaskControls shown=TaskControls.from(task);
        if(!shown.equals(new TaskControls(primary,pending,cancel)))
            throw new AssertionError(task+" yielded "+shown);
    }
    private static void note(JSONObject task,String expected){
        String actual=TaskControls.from(task).note(task);
        if(!actual.equals(expected))throw new AssertionError(task+" yielded "+actual);
    }
    private static void dependencyLabels()throws Exception{
        // A stopped dependent has no result; a parent needing review is
        // neither completed nor a permanent failure of its dependents.
        JSONObject stopped=row("blocked").put("operation","cognition.converse").put("objective","Count one.")
            .put("attempts",0).put("workerActive",false).put("reason","dependency_unsatisfied")
            .put("dependencies",new org.json.JSONArray().put("private-parent")).put("blockedBy","private-parent");
        note(stopped,"A required task didn’t complete, so this task can’t proceed.");
        expect(stopped,"","",true);
        for(String[] pair:new String[][]{
                {"dependency_unsatisfied","Required task incomplete"},
                {"dependency_input_deleted","Required input deleted"},
                {"reconciliation_required","Independent review needed"},
                {"durability_uncertain","Save unconfirmed · Review needed"}}){
            JSONObject item=pair[0].equals("dependency_unsatisfied")?stopped:row("blocked").put("objective","Count one.").put("reason",pair[0]);
            String before=item.toString(),label=ControlCognitionActivity.linkedTaskLabel(item,0);
            if(!label.equals("Blocked · "+pair[1]+" · Task 1 · Count one.")||!before.equals(item.toString())||item.has("result"))
                throw new AssertionError("Wrong linked task state or invented result: "+label);
        }
        for(String status:new String[]{"queued","completed","cancelled"}){
            JSONObject next=new JSONObject(stopped.toString()).put("status",status);
            if(ControlCognitionActivity.linkedTaskLabel(next,0).contains("incomplete"))
                throw new AssertionError("Old dependency reason overrode "+status);
        }
    }
    private static void receipts()throws Exception{
        for(String[] pair:new String[][]{{"pause","the pause request"},{"cancel","cancellation"},{"suspend","suspension"}}){
            String late="The calculation returned before "+pair[1]+" could take effect.";
            JSONObject task=row("completed").put("reason","computation_returned").put("controlTooLate",pair[0]);
            note(task,late);
            note(task.put("status","blocked").put("objectiveComplete",false).put("reason","independent evidence needed"),
                late+"\nindependent evidence needed");
            note(task.put("blocker","missing fixture").put("error",JSONObject.NULL),late+"\nmissing fixture");
            note(task.put("status","cancelled"),"missing fixture"); // later control superseded the old receipt
            note(row("running").put("reason","running").put("requestedControl",pair[0]).put("controlTooLate",pair[0]),"");
        }
        for(Object value:new Object[]{"unknown",JSONObject.NULL,false,1,new JSONObject()})
            note(row("completed").put("reason","computation_returned").put("controlTooLate",value),"");
        note(row("running").put("requestedControl","pause").put("reason","pause_requested"),"");
        note(row("running").put("requestedControl","cancel").put("reason","cancel_requested"),"");
        note(row("running").put("requestedControl","suspend").put("reason","host_suspension_requested"),"");
        note(row("running").put("requestedControl","suspend").put("reason","device_suspension_requested")
            .put("suspensionReason","thermal_critical"),"thermal_critical");
        note(row("running").put("reason","pause_requested"),"pause_requested");
        note(row("queued").put("reason","ready"),"");
        note(row("completed").put("reason","computation_returned"),"");
        note(row("completed").put("reason","computation_returned").put("error","retained warning"),"retained warning");
        note(row("blocked").put("reason","thermal_critical"),"thermal_critical");
        note(row("blocked").put("reason","reconciliation_required").put("controlTooLate","cancel"),
            "The outcome needs independent verification. Review the evidence before taking another action.");
        note(row("blocked").put("reason","durability_uncertain").put("error","stale"),
            "The final state could not be saved. Review the evidence before taking another action.");
        note(row("blocked").put("reason","dependency_input_deleted").put("objectiveComplete",false),
            "A required input was deleted. Start new work if you have a replacement you can use.");
        System.out.println("32 task evidence and late-control fixtures passed");
    }
    private static void nativeReceipts()throws Exception{
        JSONObject state=new JSONObject(),nativeState=new JSONObject();
        if(NativeStatus.from(null)!=NativeStatus.UNKNOWN||NativeStatus.from(state)!=NativeStatus.UNKNOWN)
            throw new AssertionError("missing receipt asserted a status");
        state.put("native",nativeState);
        for(Object value:new Object[]{JSONObject.NULL,0,1,"true","false",new JSONObject()}){
            nativeState.put("available",value);
            if(NativeStatus.from(state)!=NativeStatus.UNKNOWN)throw new AssertionError("untyped native state");
        }
        nativeState.put("available",false);
        if(NativeStatus.from(state)!=NativeStatus.UNAVAILABLE)throw new AssertionError("unavailable receipt lost");
        nativeState.put("available",true);
        if(NativeStatus.from(state)!=NativeStatus.AVAILABLE)throw new AssertionError("available receipt lost");
        if(NativeStatus.from(state.put("error","test"))!=NativeStatus.UNKNOWN)
            throw new AssertionError("failed snapshot asserted availability");
        System.out.println("11 native availability receipt checks passed");
    }
    private static void savedProgress()throws Exception{
        JSONObject task=row("blocked").put("objectiveComplete",false).put("operation","reasoning.deduce");
        JSONObject saved=new JSONObject().put("schema","asterion.control.reasoning-continuation/1")
            .put("operation","reasoning.deduce").put("taskId","synthetic").put("completedWork",5)
            .put("kernelCheckpoint",new JSONObject().put("derivations",new org.json.JSONArray()
                .put(1).put(2).put(3).put(4).put(5)));
        task.put("checkpoint",new JSONObject().put("continuation",saved));
        if(!TaskControls.savedProofSteps(task).equals("5 verified proof steps saved."))
            throw new AssertionError("A blocked objective lost its earlier verified progress");
        for(Object count:new Object[]{"5",5.0,0,-1L,6,Long.MAX_VALUE,JSONObject.NULL}){
            saved.put("completedWork",count);
            if(!TaskControls.savedProofSteps(task).isEmpty())throw new AssertionError("Invented progress for "+count);
        }
        saved.put("completedWork",5).put("taskId","another-task");
        if(!TaskControls.savedProofSteps(task).isEmpty())throw new AssertionError("Borrowed another task's progress");
        saved.put("taskId","synthetic");
        if(!TaskControls.savedProofSteps(task.put("status","completed")).isEmpty())
            throw new AssertionError("Completed objective advertised a resumable partial proof");
    }
    private static void nativeContinuations()throws Exception{
        JSONObject task=row("paused").put("objectiveComplete",false).put("cognitiveContinuationPending",true)
            .put("operation","cognition.program.run").put("replaySafe",true).put("reason","checkpoint_paused");
        expect(task,"resume","",true);
        note(task,"Work is saved. Resume to continue from this point.");
        note(task.put("reason","owner_pause"),"Work is saved. Resume to continue from this point.");
        if(!TaskControls.savedProofSteps(task).isEmpty())throw new AssertionError("Native cursor invented a proof count");
        expect(task.put("status","queued").put("reason","cognitive_checkpointed"),"pause","",true);
        note(task,"Work is saved. It will continue when resources are available.");
        expect(task.put("status","running").put("reason","running"),"pause","",true);
        expect(task.put("requestedControl","pause"),"","pause",true);
        expect(task.put("requestedControl","cancel"),"","cancel",false);
        task.remove("requestedControl");
        expect(task.put("status","blocked").put("reason","thermal_critical").put("blockKind","device_admission"),"pause","",true);
        expect(task.put("reason","reconciliation_required"),"","",false);
        expect(task.put("reason","dependency_unsatisfied"),"","",true);
        expect(task.put("blockKind","independent_evidence").put("reason","independent_evidence_required"),"","",true);
        task.remove("blockKind");task.put("status","paused").put("reason","checkpoint_paused");
        for(Object marker:new Object[]{JSONObject.NULL,0,1,"true",false})expect(task.put("cognitiveContinuationPending",marker),"","",true);
        expect(task.put("cognitiveContinuationPending",true).put("replaySafe",false),"","",true);
        expect(task.put("replaySafe",true).put("operation","fixture.nonai"),"","",true);
        expect(task.put("operation","cognition.converse").put("deletionPending",true),"","",false);
        note(row("blocked").put("reason","objective_completion_invalid"),
            "The task is blocked because its completion report was invalid.");
        note(row("blocked").put("reason","reconciled_objective_incomplete"),
            "The operation is confirmed, but the objective is still incomplete.");
    }
    private static void pages(){
        java.util.Random random=new java.util.Random(0x41317);
        String[] statuses={"running","queued","paused","blocked","completed","cancelled","failed","succeeded","canceled"};
        for(int pass=0;pass<129;pass++){
            int length=pass==0?4185:random.nextInt(700);
            ControlCognitionActivity.WorkRows rows=new ControlCognitionActivity.WorkRows(length);
            java.util.ArrayList<Integer> active=new java.util.ArrayList<>(),waiting=new java.util.ArrayList<>(),done=new java.util.ArrayList<>();
            for(int i=0;i<length;i++){
                if(pass>0&&random.nextInt(9)==0)continue; // sparse snapshot
                int state=pass==0?(i<4096?4:0):random.nextInt(statuses.length);
                rows.index(i,statuses[state]);
                (state==0?active:state<4?waiting:done).add(0,i);
            }
            int pinned=active.size();active.addAll(waiting);active.addAll(done);
            if(rows.size()!=active.size())throw new AssertionError("incorrect sparse row count");
            int limit=40;
            for(int page=0;page<3;page++){
                java.util.ArrayList<Integer> actual=new java.util.ArrayList<>();
                int shown=rows.display(limit,actual::add);
                int expected=Math.min(active.size(),Math.max(pinned,limit));
                if(shown!=expected||!actual.equals(active.subList(0,expected)))
                    throw new AssertionError("incorrect running/open/terminal order");
                int next=rows.nextLimit(shown);
                if(next!=Math.min(active.size(),shown+40))throw new AssertionError("Show more did not advance");
                limit=next;
            }
        }
        System.out.println("129 workspace order and page fixtures passed");
    }
    private static void filteredPages(){
        var rows=new ControlCognitionActivity.WorkRows(10);
        rows.index(0,"completed");rows.index(1,"queued");rows.index(2,"failed");
        rows.index(3,"running");rows.index(4,"blocked");rows.index(6,"paused");
        rows.index(7,"cancelled");rows.index(9,"unknown");
        var active=ControlCognitionActivity.WorkRows.Filter.ACTIVE;
        var attention=ControlCognitionActivity.WorkRows.Filter.ATTENTION;
        var history=ControlCognitionActivity.WorkRows.Filter.HISTORY;
        java.util.ArrayList<Integer> actual=new java.util.ArrayList<>();
        if(rows.count(active)!=3||rows.display(active,2,actual::add)!=2||!actual.equals(java.util.List.of(3,6))||
            rows.nextLimit(active,2)!=3)throw new AssertionError("active work filter");
        actual.clear();
        if(rows.count(attention)!=3||rows.display(attention,40,actual::add)!=3||
            !actual.equals(java.util.List.of(9,4,2)))throw new AssertionError("attention work filter");
        actual.clear();
        if(rows.count(history)!=3||rows.display(history,40,actual::add)!=3||
            !actual.equals(java.util.List.of(7,2,0)))throw new AssertionError("work history filter");
        actual.clear();
        if(rows.display(ControlCognitionActivity.WorkRows.Filter.ALL,40,actual::add)!=8||
            !actual.equals(java.util.List.of(3,9,6,4,1,7,2,0)))throw new AssertionError("all work reachable");
    }
    public static void main(String[] args)throws Exception{
        pages();filteredPages();
        dependencyLabels();
        receipts();
        nativeReceipts();
        savedProgress();
        nativeContinuations();
        expect(row("queued"),"pause","",true);
        expect(row("running"),"pause","",true);
        expect(row("paused"),"resume","",true);
        expect(row("running").put("requestedControl","pause"),"","pause",true);
        expect(row("running").put("requestedControl","cancel"),"","cancel",false);
        expect(row("running").put("deletionPending",true),"","",false);
        for(String status:new String[]{"completed","succeeded","failed","canceled","cancelled","unknown"})
            expect(row(status),"","",false);
        for(Object id:new Object[]{"",JSONObject.NULL,1})expect(row("running").put("id",id),"","",false);
        for(String reason:new String[]{"reconciliation_required","durability_uncertain"}){
            expect(row("blocked").put("reason",reason),"","",false);
            expect(row("paused").put("reason",reason),"","",false);
        }
        expect(row("blocked").put("objectiveComplete",false).put("blockKind","independent_evidence"),"","",true);
        expect(row("blocked").put("reason","dependency_unsatisfied"),"","",true);
        JSONObject admission=row("blocked").put("blockKind","device_admission");
        expect(admission.put("reason","thermal_critical"),"pause","",true);
        expect(admission.put("reason","memory_estimate_required"),"pause","",true);
        expect(admission.put("reason","dependency_unsatisfied"),"","",true);
        expect(admission.put("reason","thermal_critical").put("objectiveComplete",false),"","",true);
        // These are the scheduler's public states after a real slice has
        // committed. An unfinished objective is still eligible for controls.
        JSONObject continuation=row("paused").put("objectiveComplete",false).put("continuationPending",true);
        expect(continuation.put("reason","checkpoint_paused"),"resume","",true);
        note(continuation,"Verified progress is saved. Resume to continue from it.");
        expect(continuation.put("status","queued").put("reason","reasoning_checkpointed"),"pause","",true);
        note(continuation,"Verified progress is saved. Work will continue when resources are available.");
        expect(continuation.put("status","running").put("reason","running"),"pause","",true);
        expect(continuation.put("status","blocked").put("blockKind","device_admission").put("reason","thermal_critical"),"pause","",true);
        expect(continuation.put("reason","dependency_unsatisfied"),"","",true);
        expect(continuation.put("blockKind","reasoning_checkpoint_invalid").put("reason","reasoning_checkpoint_invalid"),"","",true);
        expect(continuation.put("status","paused").put("continuationPending","true"),"","",true);
        expect(continuation.put("continuationPending",true).put("requestedControl","cancel"),"","cancel",false);
        System.out.println(cases+" workspace task control assertions passed (host only)");
    }
}
