package com.asterion.control;

/** Read-back is owned by the answer and visible conversation that admitted it. */
final class AssistantAnswerSpeech {
    private final VoiceTransportPolicy.Playback playback=new VoiceTransportPolicy.Playback();
    private Object owner,answer;
    private long revision;
    boolean active(){return owner!=null;}
    boolean isFor(Object current,Object message){return owner!=null&&owner==current&&answer==message;}
    boolean belongsTo(Object current,long currentRevision){return owner!=null&&owner==current&&revision==currentRevision;}
    String begin(Object conversation,Object message,long turnRevision){
        if(conversation==null||message==null)throw new IllegalArgumentException("missing_readback_owner");
        owner=conversation;answer=message;revision=turnRevision;
        return playback.admit();
    }
    boolean current(String token){return playback.current(token);}
    boolean started(String token){return playback.started(token);}
    VoiceTransportPolicy.Playback.End finish(String token,VoiceTransportPolicy.Playback.Event event){
        VoiceTransportPolicy.Playback.End result=playback.finish(token,event);
        if(result!=VoiceTransportPolicy.Playback.End.STALE){owner=null;answer=null;}
        return result;
    }
    void stop(){playback.invalidate();owner=null;answer=null;}
}
