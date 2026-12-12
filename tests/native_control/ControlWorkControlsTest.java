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
    public static void main(String[] args)throws Exception{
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
