package com.asterion.control;

/** One explicitly selected synthesis-source candidate for the
 * current canonical conversation. It survives the document-picker Activity
 * transition, not conversation replacement/deletion or process death.
 * No recording, source execution, provider grant or new intelligence. */
final class NativeConversationVoiceSource {
    private static AssistantConversation owner;
    private static String ownerProject,ownerConversation;
    private static boolean sourceWithdrawn;
    private static ElysiumVoiceCandidate candidate;
    private static final Runnable lifecycle=NativeConversationVoiceSource::revalidate;
    private NativeConversationVoiceSource(){}
    static synchronized ElysiumVoiceCandidate current(AssistantConversation expected){
        revalidate();
        return expected!=null&&expected==owner?candidate:null;
    }
    private static synchronized void revalidate(){
        AssistantSession session=AssistantSession.INSTANCE;
        if(owner==null)return;
        if(session.conversation!=owner||session.deletingConversation()||!ownerProject.equals(owner.project)||!ownerConversation.equals(owner.id)){retire();return;}
        if(candidate!=null&&!candidate.current()){ElysiumVoiceCandidate old=candidate;candidate=null;sourceWithdrawn=true;old.close();}
    }
    private static void retire(){
        AssistantSession.INSTANCE.listeners.remove(lifecycle);ElysiumVoiceCandidate old=candidate;candidate=null;owner=null;ownerProject=null;ownerConversation=null;sourceWithdrawn=false;if(old!=null)old.close();
    }
    /** Revocation must not silently switch a selected source to formant.
     * Only the owner may explicitly choose the generic voice or another source. */
    static synchronized boolean matchesSelection(AssistantConversation expected,ElysiumVoiceCandidate exact){
        revalidate();
        if(expected==null||AssistantSession.INSTANCE.conversation!=expected||AssistantSession.INSTANCE.deletingConversation())return false;
        if(owner==expected)return !sourceWithdrawn&&candidate==exact;
        return exact==null;
    }
    static synchronized boolean requiresReview(AssistantConversation expected){
        revalidate();return expected!=null&&expected==owner&&sourceWithdrawn;
    }
    static synchronized boolean clear(AssistantConversation expected){
        if(expected==null||AssistantSession.INSTANCE.conversation!=expected)return false;
        revalidate();if(owner==expected)retire();return true;
    }
    static synchronized boolean select(AssistantConversation expected,ElysiumVoiceCandidate selected,boolean combine){
        if(expected==null||selected==null||!selected.current()||AssistantSession.INSTANCE.conversation!=expected||AssistantSession.INSTANCE.deletingConversation()){
            if(selected!=null)selected.close();return false;
        }
        revalidate();ElysiumVoiceCandidate next=selected;
        try{
            if(combine){if(owner!=expected||candidate==null)throw new SecurityException("current source candidate required");next=ElysiumVoiceCandidate.combine(candidate,selected);selected.close();}
            if(candidate!=null&&candidate!=next)candidate.close();owner=expected;ownerProject=expected.project;ownerConversation=expected.id;candidate=next;sourceWithdrawn=false;
            if(!AssistantSession.INSTANCE.listeners.contains(lifecycle))AssistantSession.INSTANCE.listeners.add(lifecycle);
            return true;
        }catch(Exception|OutOfMemoryError unavailable){selected.close();return false;}
    }
}
