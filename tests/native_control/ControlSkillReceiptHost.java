package com.asterion.control;
import org.json.JSONArray; import org.json.JSONObject;
/** Host-level receipt regressions; no device or native kernel is involved. */
public final class ControlSkillReceiptHost {
    private static final String REQUEST = "integration-12345678";
    private static final String FIRST = "skill-7a7bbdf618ba44ebe0969162a9107eea";
    private static final String SECOND = "skill-ef658984559e2e6ee9263f8f0ef5e8ec";
    private static JSONObject step(String id, String cap, String rev) throws Exception { return new JSONObject().put("id",id).put("capability",cap).put("revision",rev); }
    private static JSONArray steps() throws Exception { return new JSONArray().put(step("first","read-a","r1")).put(step("second","read-b","r2")); }
    private static JSONObject observation(String id, String cap, String rev, String request) throws Exception {
        String json = "{\"a\":[1,null,true],\"text\":\"\u00e9\"}";
        JSONObject payload = new JSONObject("{\"text\":\"\u00e9\",\"a\":[1.0,null,true]}");
        JSONObject r = new JSONObject().put("schema","asterion.control.integration-observation/1").put("requestId",request);
        r.put("capability",cap).put("revision",rev).put("access","local-read").put("payload",payload).put("payloadJson",json).put("payloadSha256",ControlReviewedEvidence.sha(json));
        r.put("observedOnly",true).put("generalTruthEstablished",false).put("externalEffectsAuthorized",false);
        return new JSONObject().put("step",id).put("observation",r);
    }
    private static JSONObject first() throws Exception { return observation("first","read-a","r1",FIRST); }
    private static JSONObject second() throws Exception { return observation("second","read-b","r2",SECOND); }
    private static JSONObject run(String state, JSONArray obs) throws Exception {
        return new JSONObject().put("schema","asterion.control.integration-skill-run/1").put("skillId","demo").put("revision","rev").put("version",2).put("requestId",REQUEST).put("state",state).put("objectiveComplete",false).put("externalEffectsAuthorized",false).put("observations",obs);
    }
    private static void check(String name, JSONObject run, boolean valid) throws Exception {
        boolean accepted = true; try { ControlSkillReceipt.validate(run,steps(),"demo","rev",2,REQUEST); } catch(Exception ex) { accepted = false; }
        if (accepted != valid) throw new AssertionError(name + " accepted=" + accepted);
        System.out.println(name + ": " + (accepted ? "accepted" : "rejected"));
    }
    public static void main(String[] args) throws Exception {
        check("complete",run("observed",new JSONArray().put(first()).put(second())),true);
        check("partial running",run("running",new JSONArray().put(first())),true);
        check("stopped empty",run("stopped",new JSONArray()),true);
        check("unknown prefix",run("outcome-unknown",new JSONArray().put(first())),true);
        check("incomplete observed",run("observed",new JSONArray().put(first())),false);
        check("out of order",run("observed",new JSONArray().put(second()).put(first())),false);
        check("duplicate",run("observed",new JSONArray().put(first()).put(first())),false);
        check("unknown state",run("success",new JSONArray().put(first()).put(second())),false);
        check("wrong run",run("observed",new JSONArray().put(first()).put(second())).put("requestId","integration-87654321"),false);
        check("fractional version",run("observed",new JSONArray().put(first()).put(second())).put("version",2.5),false);
        check("wrong revision",run("observed",new JSONArray().put(first()).put(second())).put("revision","stale"),false);
        check("false completion",run("observed",new JSONArray().put(first()).put(second())).put("objectiveComplete",true),false);
        JSONObject forged = first(); forged.getJSONObject("observation").put("requestId",SECOND);
        check("step replay",run("running",new JSONArray().put(forged)),false);
        forged = first(); forged.getJSONObject("observation").getJSONObject("payload").put("text","different");
        check("payload divergence",run("running",new JSONArray().put(forged)),false);
        forged = first(); forged.getJSONObject("observation").put("payloadSha256","bad");
        check("bad digest",run("running",new JSONArray().put(forged)),false);
        forged = first(); forged.getJSONObject("observation").put("externalEffectsAuthorized",true);
        check("effect flag",run("running",new JSONArray().put(forged)),false);
        forged = first(); forged.getJSONObject("observation").put("revision","stale");
        check("step revision",run("running",new JSONArray().put(forged)),false);
        forged = first(); JSONObject obs = forged.getJSONObject("observation"); String extra = obs.getString("payloadJson") + " false";
        obs.put("payloadJson",extra).put("payloadSha256",ControlReviewedEvidence.sha(extra));
        check("trailing JSON",run("running",new JSONArray().put(forged)),false);
    }
}
