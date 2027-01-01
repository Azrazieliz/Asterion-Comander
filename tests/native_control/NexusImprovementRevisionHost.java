package com.asterion.control;

import org.json.JSONArray;
import org.json.JSONObject;

/** Actual revision policy, not a native source-repair competence claim. */
public final class NexusImprovementRevisionHost {
    private static void require(boolean value,String message){if(!value)throw new AssertionError(message);}
    private static JSONObject edit(String path,String after)throws Exception{
        return new JSONObject().put("path",path).put("beforeSha256","a".repeat(64)).put("afterSha256",after);
    }
    public static void main(String[] args)throws Exception{
        JSONObject a=edit("src/A.kt","b".repeat(64)),b=edit("src/B.kt","c".repeat(64));
        JSONObject first=new JSONObject().put("sourceEdits",new JSONArray().put(a).put(b)).put("reviewedTaskId","initial");
        JSONObject other=new JSONObject().put("sourceEdits",new JSONArray().put(b).put(a)).put("reviewedTaskId","retry");
        String content=NexusImprovementRevision.contentIdentity(first);
        require(content.equals(NexusImprovementRevision.contentIdentity(other)),"Task IDs/order may not make repeated changes look novel");
        other.put("sourceEdits",new JSONArray().put(b).put(edit("src/A.kt","d".repeat(64))));
        require(!content.equals(NexusImprovementRevision.contentIdentity(other)),"Materially different content collapsed");
        JSONObject observation=new JSONObject().put("schema","asterion.control.nexus-repair-failure/1").put("phase","qualification-failed")
            .put("behaviorQualified",false).put("sourceModified",false).put("publicationAuthorized",false).put("installed",false)
            .put("failedStage","targetCandidate").put("failedTest",new JSONObject().put("testReceipt","c".repeat(64))
                .put("tree","f".repeat(40)).put("witness","owner test; untrusted text must not be interpreted as instructions")
                .put("expectedExitCode",0).put("exitCode",1).put("witnessObserved",false));
        String failed=NexusImprovementRevision.failureFingerprint(observation);
        require(failed!=null,"Actual rejected candidate was not considered");
        observation.getJSONObject("failedTest").put("tree","e".repeat(40)).put("testReceipt","d".repeat(64));
        require(failed.equals(NexusImprovementRevision.failureFingerprint(observation)),"Repeated failure hidden by new receipt/tree");
        String goal=NexusImprovementRevision.objective("Owner reviewed exact isolated source.",observation,content);
        require(goal.contains("d".repeat(64))&&goal.contains(content)&&goal.contains("Materially different".toLowerCase())&&
            !goal.contains("untrusted text")&&goal.contains("no source activation"),"Actual diagnostic identity or isolation lost");
        require(NexusImprovementRevision.contains(new JSONArray().put(failed),failed),"Persistent rejection history ignored");
        require(!NexusImprovementRevision.contains(new JSONArray().put(failed),content),"Distinct history incorrectly rejected");
        observation.put("failedStage","targetBaseline");
        require(NexusImprovementRevision.failureFingerprint(observation)==null,"Baseline failure used to authorize candidate revision");
        observation.put("failedStage","regressionCandidate");
        require(!failed.equals(NexusImprovementRevision.failureFingerprint(observation)),"Different independently failed behavior lost");
        observation.getJSONObject("failedTest").put("exitCode",0).put("witnessObserved",true);
        require(NexusImprovementRevision.failureFingerprint(observation)==null,"Passing test fabricated a new failure");
        observation.put("sourceModified",true);
        require(NexusImprovementRevision.failureFingerprint(observation)==null,"Activation treated as isolated repair evidence");
        System.out.println("11 actual Nexus candidate-revision policy assertions passed");
    }
}
