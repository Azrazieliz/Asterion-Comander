package com.asterion.control;

/** Native response and host reviewed-source observations are two different
 * delivery surfaces. Never use host provenance as generated language or an
 * independent objective proof. Existing exact result validators classify the
 * reply before this presentation-only projection. */
final class ControlReviewedDeliverySurface {
    private ControlReviewedDeliverySurface(){}
    record Delivery(String text,String state,String sourceDetails,String warning,boolean directMeasurement){
        boolean exactNativeSpeech(ControlCognitivePresentation.Reply shown,String nativeSpeechText){
            return !directMeasurement&&shown.communicative()&&text.equals(nativeSpeechText);
        }
    }
    static Delivery project(ControlCognitivePresentation.Reply shown,boolean stopped,boolean exactMeasurement,
                            String measured,String sourceDetails,String warning){
        if(stopped||"cancelled".equals(shown.state()))
            return new Delivery(shown.forDelivery(true).text(),"cancelled","","",false);
        // Keep the existing narrow, owner-requested direct measurement path,
        // never promote a blank or merely conditional observation.
        boolean direct=exactMeasurement&&!shown.exactActionProposal()&&measured!=null&&!measured.isBlank();
        return new Delivery(direct?measured:shown.text(),direct?"completed":shown.state(),
            sourceDetails==null?"":sourceDetails.strip(),warning==null?"":warning.strip(),direct);
    }
}
