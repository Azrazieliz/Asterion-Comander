package com.asterion.control;
import org.json.JSONObject;
import org.json.JSONArray;

/** Retain review-only candidates from completed exact native work. No
 * connector is invoked by this class. Existing single-use signed action
 * review can only be opened by a later explicit owner request. */
final class ControlHybridDrafts {
    private static final String SCHEMA="asterion.control.hybrid-reviewed-action-proposal/1";
    private ControlHybridDrafts(){}
    static JSONObject extracted(JSONObject execution)throws Exception{
        if(!"completed".equals(execution.opt("state"))||!Boolean.FALSE.equals(execution.opt("externalEffectsAuthorized")))return null;
        JSONObject outputs=execution.getJSONObject("outputs"),found=null;JSONArray receipts=execution.getJSONArray("receipts");
        for(java.util.Iterator<String> it=outputs.keys();it.hasNext();){String node=it.next();JSONObject result=outputs.optJSONObject(node);if(result==null||!SCHEMA.equals(result.opt("schema")))continue;
            if(found!=null||!"owner-review-required".equals(result.opt("state"))||!result.optString("digest").matches("[a-f0-9]{64}")||!Boolean.FALSE.equals(result.opt("externalEffectsAuthorized")))throw new SecurityException("exact_single_hybrid_reviewed_draft_required");
            JSONObject body=result.getJSONObject("body"),action=body.getJSONObject("signedAction");
            if(!Boolean.TRUE.equals(body.opt("actualEvidenceDerived"))||!Boolean.TRUE.equals(body.opt("ownerPayloadApprovalRequired"))||!Boolean.TRUE.equals(body.opt("separateSingleUseActionReviewRequired"))||!Boolean.FALSE.equals(body.opt("providerInvoked"))||!Boolean.FALSE.equals(body.opt("worldEffectsExecuted"))||!Boolean.FALSE.equals(body.opt("externalEffectsAuthorized"))||!action.optString("expected_authority_revision").matches("[a-f0-9]{64}"))throw new SecurityException("hybrid_reviewed_draft_has_no_action_authority");
            JSONObject receipt=null;for(int i=0;i<receipts.length();i++){JSONObject r=receipts.getJSONObject(i);if(node.equals(r.opt("node"))&&"reviewed-proposal".equals(r.opt("kind"))){if(receipt!=null)throw new SecurityException("duplicate_hybrid_reviewed_draft_receipt");receipt=r;}}
            if(receipt==null||!result.getString("digest").equals(receipt.getJSONObject("receipt").opt("draftDigest")))throw new SecurityException("actual_hybrid_reviewed_draft_receipt_required");
            found=new JSONObject(result.toString());
        }return found;
    }
    static String preview(String name,JSONObject draft)throws Exception{
        JSONObject action=draft.getJSONObject("body").getJSONObject("signedAction");
        return "Draft only: "+action.getString("action")+" for "+action.getString("partner")+". No action has run. Review the exact derived payload below.\n"+action.getJSONObject("payload").toString(2)+"\nWhen you want the existing single-use confirmation, say: Review hybrid draft "+name+" "+draft.getString("digest");
    }
}
