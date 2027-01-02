package com.asterion.control;

/** Process-local logical view identity. Never a pairing credential or an
 * input receipt. A rotation keeps its attempt counter; another owner view or
 * changed pairing gets a new identity. No wire input is retained here. */
final class DesktopViewContinuity {
    private static final int UNKNOWN=0,SUPPORTED=1,LEGACY=-1;
    record State(String id,long attempt,int mode){}
    private String id=newId();
    private long attempt;
    private int mode=UNKNOWN;
    private static String newId(){return java.util.UUID.randomUUID().toString().replace("-","");}
    synchronized State snapshot(){return new State(id,attempt,mode);}
    synchronized void restore(State state){
        if(state==null||!state.id.matches("[0-9a-f]{32}")||state.attempt<0||
            !java.util.Set.of(UNKNOWN,SUPPORTED,LEGACY).contains(state.mode))return;
        id=state.id;attempt=state.attempt;mode=state.mode;
    }
    synchronized void resetIdentity(){id=newId();attempt=0;mode=UNKNOWN;}
    synchronized void reprobe(){if(mode==LEGACY)mode=UNKNOWN;}
    synchronized String nextAttempt(){
        if(attempt==Long.MAX_VALUE)resetIdentity();
        return id+"."+(++attempt);
    }
    private boolean matches(String header){return (id+"."+attempt).equals(header);}
    synchronized boolean offer(String header){return matches(header)&&mode!=LEGACY;}
    synchronized boolean mayFallbackBeforeInitial(String header){return matches(header)&&mode==UNKNOWN;}
    synchronized void negotiated(String header,boolean supported){
        if(matches(header))mode=supported?SUPPORTED:LEGACY;
    }
}
