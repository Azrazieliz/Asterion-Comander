package com.asterion.control;
import org.json.JSONObject;

/** Exact native UI receipt parsing, including type and approval mismatch. */
final class WorkflowRunnerProbe {
    private static void require(boolean value,String label){if(!value)throw new AssertionError(label);}
    static void run()throws Exception{
        JSONObject retained=new JSONObject().put("request_id","phone-workflow-"+"a".repeat(32))
            .put("version",2).put("approval_ms",1790000000123L).put("sha256","b".repeat(64));
        JSONObject actual=new JSONObject(retained.toString());
        require(WorkflowRunnerUi.matchesRun(retained,actual),"exact reviewed workflow receipt");
        actual.put("approval_ms",1790000000124L);
        require(!WorkflowRunnerUi.matchesRun(retained,actual),"reapproval cannot inherit previous receipt");
        actual=new JSONObject(retained.toString()).put("version",2.0);
        require(!WorkflowRunnerUi.matchesRun(retained,actual),"fractional/coerced receipt not accepted");
        actual=new JSONObject(retained.toString()).put("request_id","phone-workflow-"+"f".repeat(32));
        require(!WorkflowRunnerUi.matchesRun(retained,actual),"different request receipt rejected");
        actual=new JSONObject(retained.toString()).put("sha256","d".repeat(64));
        require(!WorkflowRunnerUi.matchesRun(retained,actual),"different exact definition refused");
        JSONObject done=new JSONObject().put("state","completed").put("steps_total",2).put("completed_steps",2).put("failed_steps",0);
        require(WorkflowRunnerUi.verifiedTerminal(done),"complete durable step evidence");
        done.put("completed_steps",1);
        require(!WorkflowRunnerUi.verifiedTerminal(done),"partial steps not completion");
        done.put("completed_steps",2).put("failed_steps",1);
        require(!WorkflowRunnerUi.verifiedTerminal(done),"failure not completion");
        done.put("state","running");
        require(!WorkflowRunnerUi.verifiedTerminal(done),"running cannot admit subsequent workflow");
    }
}
