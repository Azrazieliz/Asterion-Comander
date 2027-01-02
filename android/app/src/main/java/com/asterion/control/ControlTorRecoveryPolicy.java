package com.asterion.control;

/** Admission and continuity decisions for an already owner-authorized
 * Control route. A retained TUN is not a verified public exit. */
final class ControlTorRecoveryPolicy {
    private ControlTorRecoveryPolicy(){}
    static boolean initialBaseline(boolean explicit,boolean previouslyRequested,boolean lockdown){
        return explicit&&!previouslyRequested&&!lockdown;
    }
    static boolean bootstrapCurrent(boolean closing,boolean requested,boolean sameRelay,long observed,long current,boolean tunExists){
        return !closing&&requested&&sameRelay&&observed==current&&!tunExists;
    }
    static boolean statusCurrent(long expected,long received,long observed,long now){
        return expected>0&&expected==received&&observed>=0&&observed<=now&&now-observed<=10000;
    }
    static boolean sameAttachment(String expected,String observed){
        return expected!=null&&!expected.isEmpty()&&expected.equals(observed);
    }
    static boolean liveAttachment(String expected,String reported,boolean exactAck,int attachedPort,int observedPort){
        if(observedPort<1||observedPort>65535)return false;
        if(reported!=null)return sameAttachment(expected,reported)&&
            (!exactAck||attachedPort<=0||attachedPort==observedPort);
        // Compatibility with already installed signed v3 companion without
        // a status attachment echo. Only its exact current attach ack plus
        // fresh port observation can admit a previously assigned descriptor.
        return exactAck&&attachedPort==observedPort;
    }
}
