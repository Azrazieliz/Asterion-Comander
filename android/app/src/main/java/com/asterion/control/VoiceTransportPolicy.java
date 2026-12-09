package com.asterion.control;

/** Deterministic speech transport policy. Android engine presence is not
 * evidence that a specific locale's offline pack is installed. */
final class VoiceTransportPolicy {
    private VoiceTransportPolicy(){}
    static boolean systemAllowed(boolean explicitlyAllowed,boolean systemAvailable){
        return explicitlyAllowed&&systemAvailable;
    }
    static boolean canRecognize(boolean onDevice,boolean explicitlyAllowed,boolean systemAvailable){
        return onDevice||systemAllowed(explicitlyAllowed,systemAvailable);
    }
    static boolean voiceAllowed(String expected,String actual,boolean needsNetwork,boolean notInstalled,boolean explicitlyAllowed){
        return expected!=null&&actual!=null&&expected.equalsIgnoreCase(actual)&&!notInstalled&&
            (!needsNetwork||explicitlyAllowed);
    }
    static boolean canInterrupt(boolean pending,boolean dispatching,boolean nativeBusy,boolean claimed){
        return !pending&&!dispatching&&!nativeBusy&&!claimed;
    }
    static boolean explicitAudioInterruptible(String phase,boolean ambientCapture,boolean queuedOwnerAudio,boolean protectedRequest){
        if(ambientCapture||protectedRequest||"answered".equals(phase))return false;
        return queuedOwnerAudio||"speaking".equals(phase)||"listening".equals(phase)||
            "processing".equals(phase)||"fallback".equals(phase);
    }
    static boolean speakerPlaying(String phase,boolean began,boolean completed){
        return "speaking".equals(phase)&&began&&!completed;
    }
    /** Wake capture is a later turn, not an alternative to an active exchange. */
    static boolean wakeMayStart(String phase,boolean answerConsumed,boolean occupied){
        if(occupied||phase==null)return false;
        switch(phase){
            case "answered": return answerConsumed;
            case "stopped": case "initializing": case "unavailable": case "ready":
            case "failed": case "acknowledged": case "delivered": case "interrupted": case "permission_required":
            case "ambient_starting": case "ambient_ready": case "ambient_retry": case "wake_detected":
                return true;
            default: return false;
        }
    }

    /** TTS receives a private utterance token, never the reusable caller ID.
     * Only the admitted utterance may advance to the microphone, once. */
    static final class Playback {
        enum End {STALE, COMPLETED, UNCONFIRMED, STOPPED, FAILED}
        enum Event {DONE, STOP, ERROR}
        private String token;
        private boolean started;
        synchronized String admit(){
            token=java.util.UUID.randomUUID().toString();
            started=false;
            return token;
        }
        synchronized boolean current(String value){return token!=null&&token.equals(value);}
        synchronized boolean started(String value){
            if(!current(value)||started)return false;
            started=true;
            return true;
        }
        synchronized End finish(String value,Event event){
            if(!current(value))return End.STALE;
            End result=event==Event.STOP?End.STOPPED:event==Event.ERROR?End.FAILED:
                started?End.COMPLETED:End.UNCONFIRMED;
            invalidate();
            return result;
        }
        synchronized void invalidate(){token=null;started=false;}
    }
}
