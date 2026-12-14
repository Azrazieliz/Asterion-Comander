package com.asterion.control;
import org.json.JSONObject;

/** Explicit provider-response doubles: this does not authenticate a signer
 * or run a partner. Tests migration, exact receipt projection and replay fences. */
final class EH05PartnerObservationTest {
    private static int checks;
    private static void expect(boolean accepted){checks++;if(!accepted)throw new AssertionError("check "+checks);}
    private static final String ID="assistant-00000000-0000-0000-0000-000000000001";
    private static final String PKG="com.asterion.nexus";
    private static AssistantActionRecord old(String state)throws Exception{
        return new AssistantActionRecord(ID,PKG,"status","accepted",state,new JSONObject()
            .put("scope","provider_reported_metadata_only").put("values",new JSONObject().put("version_code",1)).toString());
    }
    private static JSONObject response(String state,String request,boolean ok)throws Exception{
        return new JSONObject().put("request_id",ID).put("package",PKG).put("status",state).put("ok",ok)
            .put("result",new JSONObject().put("request_id",request).put("package",PKG).put("action","status")
                .put("status",state).put("ok",ok).put("evidence",new JSONObject().put("package",PKG)
                    .put("version_code",7).put("private_files_read",false).put("arbitrary","not admitted")));
    }
    public static void main(String[] args)throws Exception{
        AssistantActionRecord legacy=old("completed");
        expect("outcome_unknown".equals(AssistantPartnerEvidence.boundStatus(legacy)));
        expect(!legacy.evidence().contains("last bound provider observation: completed"));
        AssistantActionRecord missing=AssistantPartnerEvidence.observe(legacy,null);
        expect("outcome_unknown".equals(AssistantPartnerEvidence.boundStatus(missing)));
        expect(new JSONObject(missing.data).has("legacy_values"));
        AssistantActionRecord running=AssistantPartnerEvidence.observe(missing,response("running",ID,true));
        expect("running".equals(AssistantPartnerEvidence.boundStatus(running)));
        expect(running.mayCancel());
        AssistantActionRecord wrong=AssistantPartnerEvidence.observe(running,response("completed","wrong-id",true));
        expect("running".equals(AssistantPartnerEvidence.boundStatus(wrong)));
        expect("unconfirmed".equals(new JSONObject(wrong.data).getString("last_check")));
        JSONObject mismatch=response("completed",ID,true);
        mismatch.getJSONObject("result").put("status","running");
        expect(AssistantPartnerEvidence.exact(running,mismatch)==null);
        AssistantActionRecord complete=AssistantPartnerEvidence.observe(wrong,response("completed",ID,true));
        expect("completed".equals(AssistantPartnerEvidence.boundStatus(complete)));
        expect(!complete.mayCancel());
        expect(new JSONObject(complete.data).getJSONObject("values").getInt("version_code")==7);
        expect(!complete.data.contains("arbitrary"));
        AssistantActionRecord conflict=AssistantPartnerEvidence.observe(complete,response("running",ID,true));
        expect("completed".equals(AssistantPartnerEvidence.boundStatus(conflict)));
        expect("conflicting".equals(new JSONObject(conflict.data).getString("last_check")));
        expect(new JSONObject(conflict.data).getJSONObject("values").getInt("version_code")==7);
        AssistantActionRecord withdrawn=AssistantPartnerEvidence.observe(conflict,null);
        expect("completed".equals(AssistantPartnerEvidence.boundStatus(withdrawn)));
        expect("unconfirmed".equals(new JSONObject(withdrawn.data).getString("last_check")));
        expect(new JSONObject(withdrawn.data).getJSONObject("values").getInt("version_code")==7);
        System.out.println("EH05 partner observation checks: "+checks);
    }
}
