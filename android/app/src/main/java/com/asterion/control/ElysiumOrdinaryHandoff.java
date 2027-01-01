package com.asterion.control;

import org.json.JSONObject;

/** Exact ordinary typed foreground exchange; no volatile native graph, sensor,
 * Work, action grant or claim of answer correctness survives this handoff. */
final class ElysiumOrdinaryHandoff {
    private ElysiumOrdinaryHandoff(){}
    record Exchange(String foreground,String ownerSource,String ownerText,String replyText,JSONObject presentation,String resultDigest){
        boolean valid()throws Exception{
            return foreground.matches("elysium-screen:[0-9a-f-]{36}")&&ownerSource.matches("transient:[a-f0-9]{64}")&&resultDigest.matches("[a-f0-9]{64}")&&!ownerText.isBlank()&&!replyText.isBlank()&&ordinaryPresentation(presentation,replyText)&&AssistantCapabilities.proposal(replyText)==null;
        }
        JSONObject stored(String project,String conversation,String ownerId,String replyId)throws Exception{
            if(!valid())throw new SecurityException("elysium_handoff_exchange_changed");
            return new JSONObject().put("schema","asterion.control.owner-retained-elysium-ordinary-exchange/1").put("actualOriginalElysiumForeground",foreground)
                .put("actualOriginalElysiumOwnerSource",ownerSource).put("actualNativeResultSha256",resultDigest)
                .put("actualOriginalOwnerTextSha256",ControlReviewedEvidence.sha(ownerText)).put("actualOriginalAssistantTextSha256",ControlReviewedEvidence.sha(replyText))
                .put("actualCanonicalProject",project).put("actualCanonicalConversation",conversation).put("actualCanonicalOwnerMessage",ownerId).put("actualCanonicalAssistantMessage",replyId)
                .put("actualOwnerExplicitRetentionApproved",true).put("actualOrdinaryTypedExchangeOnly",true).put("actualNativeGraphCopied",false)
                .put("actualSensorWorkActionDataCopied",false).put("sourceTruthIndependentlyEstablished",false).put("externalEffectsAuthorized",false);
        }
    }
    static boolean ordinaryPresentation(JSONObject presentation,String answer){
        JSONObject p=ControlObjectiveOutcome.restorePresentationSummary(presentation,answer);
        return p!=null&&Boolean.TRUE.equals(p.opt("meaningfulAnswerDelivered"))&&Boolean.TRUE.equals(p.opt("objectiveComplete"))&&Boolean.FALSE.equals(p.opt("verifiedExternalEffect"))&&"none".equals(p.opt("effectState"));
    }
    static boolean storedCurrent(JSONObject marker,String project,String conversation,String ownerId,String ownerText,String replyId,String replyText,JSONObject outcome)throws Exception{
        return marker!=null&&"asterion.control.owner-retained-elysium-ordinary-exchange/1".equals(marker.opt("schema"))&&
            project.equals(marker.opt("actualCanonicalProject"))&&conversation.equals(marker.opt("actualCanonicalConversation"))&&ownerId.equals(marker.opt("actualCanonicalOwnerMessage"))&&replyId.equals(marker.opt("actualCanonicalAssistantMessage"))&&
            marker.optString("actualOriginalElysiumForeground").matches("elysium-screen:[0-9a-f-]{36}")&&marker.optString("actualOriginalElysiumOwnerSource").matches("transient:[a-f0-9]{64}")&&marker.optString("actualNativeResultSha256").matches("[a-f0-9]{64}")&&
            ControlReviewedEvidence.sha(ownerText).equals(marker.opt("actualOriginalOwnerTextSha256"))&&ControlReviewedEvidence.sha(replyText).equals(marker.opt("actualOriginalAssistantTextSha256"))&&ordinaryPresentation(outcome,replyText)&&AssistantCapabilities.proposal(replyText)==null&&
            Boolean.TRUE.equals(marker.opt("actualOwnerExplicitRetentionApproved"))&&Boolean.TRUE.equals(marker.opt("actualOrdinaryTypedExchangeOnly"))&&Boolean.FALSE.equals(marker.opt("actualNativeGraphCopied"))&&Boolean.FALSE.equals(marker.opt("actualSensorWorkActionDataCopied"))&&Boolean.FALSE.equals(marker.opt("sourceTruthIndependentlyEstablished"))&&Boolean.FALSE.equals(marker.opt("externalEffectsAuthorized"));
    }
}
