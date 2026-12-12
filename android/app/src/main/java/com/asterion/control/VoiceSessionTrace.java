package com.asterion.control;

import org.json.JSONObject;

/** Bounded monotonic timings for the current actual audio exchange.
 * Zero/unobserved is not treated as successful playback or recognition. */
final class VoiceSessionTrace {
    private String id="";
    private long admitted=-1,ready=-1,began=-1,ended=-1,recognized=-1,speakerStart=-1,speakerEnd=-1;
    private long startHandled=-1,endHandled=-1,finished=-1;
    private boolean interrupted;
    synchronized void admit(String exchange,long now){
        if(exchange==null||exchange.isEmpty()||now<0)return;
        // A caller may legitimately re-use an ID after interruption. During
        // an active turn, speaker-to-microphone handoff and fallback share it.
        if(!id.equals(exchange)||finished>=0){
            id=exchange;admitted=now;ready=began=ended=recognized=speakerStart=speakerEnd=-1;
            startHandled=endHandled=finished=-1;interrupted=false;
        }
    }
    synchronized void finish(String exchange,long now,boolean cancelled){
        if(!id.equals(exchange)||admitted<0||now<admitted||finished>=0)return;
        finished=now;interrupted=cancelled;
    }
    synchronized JSONObject interruption()throws Exception{
        // No secondary history: the next real admission retires this evidence.
        return interrupted?report(id,finished):new JSONObject().put("observed",false);
    }
    void observe(String exchange,String event,long now){
        observe(exchange,event,now,-1);
    }
    // TTS callbacks may be queued together. Keep the provider interval
    // separate from the delay before each callback was accepted by the UI.
    synchronized void observe(String exchange,String event,long now,long handled){
        if(!id.equals(exchange)||admitted<0||finished>=0||now<admitted||(handled>=0&&handled<now))return;
        switch(event){
            case "recognition_requested":ready=began=ended=recognized=-1;break;
            case "microphone_ready":if(ready<0)ready=now;break;
            case "speech_started":if(began<0)began=now;break;
            case "speech_ended":if(ended<0)ended=now;break;
            case "recognized":if(recognized<0)recognized=now;break;
            case "speaker_started":
                if(speakerStart<0){speakerStart=now;startHandled=handled;}
                break;
            case "speaker_finished":
                if(speakerStart>=0&&now>=speakerStart&&speakerEnd<0){speakerEnd=now;endHandled=handled;}
                break;
            default:throw new IllegalArgumentException("Unknown audio event");
        }
    }
    private static Object duration(long from,long to){
        return from>=0&&to>=from?Long.valueOf(to-from):JSONObject.NULL;
    }
    synchronized JSONObject report(String exchange,long now)throws Exception{
        if(!id.equals(exchange)||admitted<0)return new JSONObject().put("observed",false);
        return new JSONObject().put("observed",true).put("exchange_id",id)
            .put("terminal",finished>=0).put("interrupted",interrupted)
            .put("elapsed_ms",duration(admitted,finished>=0?finished:now))
            .put("speaker_start_ms",duration(admitted,speakerStart))
            .put("speaker_playback_ms",duration(speakerStart,speakerEnd))
            .put("speaker_start_handling_lag_ms",duration(speakerStart,startHandled))
            .put("speaker_finish_handling_lag_ms",duration(speakerEnd,endHandled))
            .put("microphone_ready_ms",duration(admitted,ready))
            .put("speech_duration_ms",duration(began,ended))
            .put("final_recognition_after_speech_ms",duration(ended,recognized))
            .put("final_recognition_ms",duration(admitted,recognized));
    }
}
