package com.asterion.control;

import java.util.function.Function;

/** One opt-in and one attempt per exact native microphone turn. It owns no
 * pixels, grant or audio. A missing/replaced selection never chooses a
 * different clip and cannot prevent independent audio teardown. */
final class NativeVoiceReplyMotion {
    enum State{NONE,LINKED,UNAVAILABLE}
    private Object selection;
    private long epoch;
    private State result=State.NONE;
    private Runnable unlink;

    void bind(long turn,Object approved){
        retire();
        if(turn>0&&approved!=null){epoch=turn;selection=approved;}
    }
    State speaking(long turn,Function<Object,Runnable> link){
        if(turn<=0||turn!=epoch)return State.NONE;
        Object approved=selection;
        if(approved==null)return result;
        selection=null;
        result=State.UNAVAILABLE;
        try{
            unlink=link.apply(approved);
            if(unlink!=null)result=State.LINKED;
        }catch(RuntimeException|LinkageError unavailable){}
        return result;
    }
    void retire(){
        Runnable old=unlink;
        epoch=0;selection=null;unlink=null;result=State.NONE;
        if(old!=null)try{old.run();}catch(RuntimeException|LinkageError unavailable){}
    }
}
