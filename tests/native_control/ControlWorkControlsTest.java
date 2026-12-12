package com.asterion.control;

import com.asterion.control.ControlCognitionActivity.TaskControls;
import org.json.JSONObject;

/** Task-card actions only. No operation, worker, owner data or UI is started. */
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
    public static void main(String[] args)throws Exception{
        pages();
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
        System.out.println(cases+" workspace task control assertions passed (host only)");
    }
}
