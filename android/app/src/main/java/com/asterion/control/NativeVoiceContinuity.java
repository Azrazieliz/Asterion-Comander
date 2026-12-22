package com.asterion.control;

/** Owner's explicit foreground session consent. A settled turn can schedule
 * exactly one successor, tied to the same conversation and accepted binding.
 * Stop and error invalidate every outstanding asynchronous readiness result. */
final class NativeVoiceContinuity {
    private Object conversation,binding;
    private long generation;
    private boolean armed,waiting;
    void arm(Object conversation,Object binding){
        if(conversation==null||binding==null||armed)throw new IllegalStateException("Exact session binding required");
        this.conversation=conversation;this.binding=binding;armed=true;waiting=false;generation++;
    }
    boolean armed(){return armed;}
    boolean waiting(){return waiting;}
    Object conversation(){return conversation;}
    long settled(boolean completed,boolean microphoneClosed,boolean ownerPresent){
        if(waiting)return 0;
        if(!armed||!completed||!microphoneClosed||!ownerPresent){stop();return 0;}
        waiting=true;return ++generation;
    }
    boolean claim(long ticket,Object currentConversation,Object currentBinding,boolean ownerPresent){
        if(!armed||!waiting||ticket==0||ticket!=generation)return false;
        if(!ownerPresent||conversation!=currentConversation||!binding.equals(currentBinding)){stop();return false;}
        waiting=false;return true;
    }
    void stop(){armed=false;waiting=false;conversation=null;binding=null;generation++;}
}
