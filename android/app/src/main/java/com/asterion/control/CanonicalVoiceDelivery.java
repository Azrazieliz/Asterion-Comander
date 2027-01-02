package com.asterion.control;

import org.json.JSONObject;

/** Volatile presentation pin to the *already delivered* canonical answer.
 * No alternative transcript, conclusion, permission or persistent state. */
final class CanonicalVoiceDelivery {
    private CanonicalVoiceDelivery(){}
    interface Surface {boolean presentCanonical(long voiceEpoch,Presentation actual);}
    record Presentation(AssistantConversation owner,String project,String conversation,long revision,
                        AssistantConversation.Message question,AssistantConversation.Message reply,
                        String originalText,String answerText,String state,String qualification,String outcomeSummary,String sourceNote,String referenceNote,String warning,
                        String visualJson,JSONObject publication,boolean artifactAvailable,boolean settledText){
        boolean current(){try{
            AssistantSession live=AssistantSession.INSTANCE;
            if(live.conversation!=owner||live.deletingConversation()||!project.equals(owner.project)||!conversation.equals(owner.id)||revision!=owner.revision||owner.running()||owner.privateWindows()&&(owner.windowsObservation==null||!owner.windowsObservation.current()))return false;
            int n=owner.messages.size();if(n<2||owner.messages.get(n-2)!=question||owner.messages.get(n-1)!=reply||!originalText.equals(question.text)||!answerText.equals(reply.text)||!state.equals(reply.state)||!java.util.Objects.equals(outcomeSummary,reply.nativeOutcomePresentation==null?null:reply.nativeOutcomePresentation.toString())||!sourceNote.equals(reply.nativeReviewedEvidenceNote)||!referenceNote.equals(reply.nativeReferenceHypothesis)||!warning.equals(reply.nativeDeliveryWarning))return false;
            return (visualJson==null||reply.nativeVisual!=null&&visualJson.equals(reply.nativeVisual.toString()))&&(!artifactAvailable||publication==reply.nativePublication);
        }catch(RuntimeException unavailable){return false;}}
        JSONObject visual(){try{return visualJson==null?null:AssistantNativeVisual.restore(new JSONObject(visualJson));}catch(Exception|OutOfMemoryError invalid){return null;}}
        boolean hasVisual(){return visualJson!=null;}
        boolean hasDeliverable(){return settledText&&!answerText.isBlank()||hasVisual()||artifactAvailable;}
    }
    static Presentation capture(AssistantConversation owner,String project,long revision,AssistantConversation.Message question,AssistantConversation.Message reply,boolean settledText){
        if(owner==null||question==null||reply==null||!java.util.Set.of("completed","unresolved").contains(reply.state)||!"user".equals(question.role)||!"assistant".equals(reply.role)||!reply.nativeActionProposalDigest.isEmpty())return null;
        String visual=null;boolean publication=false;
        try{JSONObject actual=AssistantNativeVisual.restore(reply.nativeVisual);if(actual!=null)visual=actual.toString();}catch(RuntimeException|OutOfMemoryError ignored){}
        try{publication=!AssistantNativePublication.choices(reply).isEmpty();}catch(RuntimeException|OutOfMemoryError ignored){}
        Presentation value=new Presentation(owner,project,owner.id,revision,question,reply,question.text,reply.text,reply.state,reply.nativeOutcomeLabel(),reply.nativeOutcomePresentation==null?null:reply.nativeOutcomePresentation.toString(),reply.nativeReviewedEvidenceNote,reply.nativeReferenceHypothesis,reply.nativeDeliveryWarning,visual,reply.nativePublication,publication,settledText);
        return value.current()&&value.hasDeliverable()?value:null;
    }
}
