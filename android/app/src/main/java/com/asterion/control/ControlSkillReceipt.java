package com.asterion.control;
import java.math.BigDecimal; import java.util.Iterator;
import org.json.JSONArray; import org.json.JSONObject; import org.json.JSONTokener;
/** Validate a whole run before admitting its observations to memory. */
final class ControlSkillReceipt {
    private ControlSkillReceipt() {}
    private static void require(boolean ok) { if (!ok) throw new SecurityException("invalid_skill_run_receipt"); }
    static void validate(JSONObject run, JSONArray steps, String skillId, String revision, int version, String requestId) throws Exception {
        require(requestId.matches("[A-Za-z0-9_-]{8,100}") && "asterion.control.integration-skill-run/1".equals(run.opt("schema")));
        require(skillId.equals(run.opt("skillId")) && revision.equals(run.opt("revision")) && requestId.equals(run.opt("requestId")));
        require(run.opt("version") instanceof Number && same(run.opt("version"), Integer.valueOf(version), 0));
        require(Boolean.FALSE.equals(run.opt("objectiveComplete")) && Boolean.FALSE.equals(run.opt("externalEffectsAuthorized")));
        Object stateValue = run.opt("state"); require(stateValue instanceof String); String state = (String) stateValue;
        require(state.equals("running") || state.equals("observed") || state.equals("stopped") || state.equals("outcome-unknown"));
        JSONArray observations = run.getJSONArray("observations");
        require(steps.length() >= 1 && steps.length() <= 64 && observations.length() <= steps.length());
        require(!state.equals("observed") || observations.length() == steps.length());
        for (int i = 0; i < observations.length(); i++) {
            JSONObject step = steps.getJSONObject(i), wrapped = observations.getJSONObject(i); Object value = step.opt("id");
            require(value instanceof String); String id = (String) value;
            require(id.matches("[A-Za-z][A-Za-z0-9_.:-]{0,80}") && id.equals(wrapped.opt("step")));
            JSONObject receipt = wrapped.getJSONObject("observation");
            String expected = "skill-" + ControlReviewedEvidence.sha("{\"request\":\"" + requestId + "\",\"step\":\"" + id + "\"}").substring(0, 32);
            require("asterion.control.integration-observation/1".equals(receipt.opt("schema")) && expected.equals(receipt.opt("requestId")));
            require(step.opt("capability") instanceof String && step.opt("capability").equals(receipt.opt("capability")));
            require(step.opt("revision") instanceof String && step.opt("revision").equals(receipt.opt("revision")) && receipt.opt("access") instanceof String);
            require(Boolean.TRUE.equals(receipt.opt("observedOnly")) && Boolean.FALSE.equals(receipt.opt("generalTruthEstablished")) && Boolean.FALSE.equals(receipt.opt("externalEffectsAuthorized")));
            require(receipt.opt("payloadJson") instanceof String && receipt.has("payload"));
            String json = (String) receipt.opt("payloadJson"); require(ControlReviewedEvidence.sha(json).equals(receipt.opt("payloadSha256")));
            JSONTokener tokener = new JSONTokener(json); Object parsed = tokener.nextValue();
            require(tokener.nextClean() == 0 && same(parsed, receipt.opt("payload"), 0));
        }
    }
    private static boolean same(Object a, Object b, int depth) {
        if (depth > 64 || a == null || b == null) return false;
        if (a == JSONObject.NULL || b == JSONObject.NULL) return a == JSONObject.NULL && b == JSONObject.NULL;
        if (a instanceof JSONObject && b instanceof JSONObject) {
            JSONObject x = (JSONObject) a, y = (JSONObject) b; if (x.length() != y.length()) return false;
            Iterator<String> keys = x.keys();
            while (keys.hasNext()) { String key = keys.next(); if (!y.has(key) || !same(x.opt(key), y.opt(key), depth + 1)) return false; }
            return true;
        }
        if (a instanceof JSONArray && b instanceof JSONArray) {
            JSONArray x = (JSONArray) a, y = (JSONArray) b; if (x.length() != y.length()) return false;
            for (int i = 0; i < x.length(); i++) if (!same(x.opt(i), y.opt(i), depth + 1)) return false;
            return true;
        }
        if (a instanceof Number && b instanceof Number) {
            try { return new BigDecimal(a.toString()).compareTo(new BigDecimal(b.toString())) == 0; }
            catch (NumberFormatException ignored) { return false; }
        }
        return a.equals(b);
    }
}
