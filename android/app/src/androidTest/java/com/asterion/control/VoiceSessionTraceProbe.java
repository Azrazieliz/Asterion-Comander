package com.asterion.control;

import org.json.JSONObject;

/** Exercise the actual trace implementation with deterministic callback times.
 * No generated timestamps are represented as physical audio evidence. */
final class VoiceSessionTraceProbe {
    private static void require(boolean value,String label){if(!value)throw new AssertionError(label);}
    static void run()throws Exception{
        VoiceSessionTrace trace=new VoiceSessionTrace();
        trace.admit("first",100);
        JSONObject row=trace.report("first",105);
        require(row.isNull("speaker_start_ms")&&row.isNull("speaker_playback_ms"),"no invented playback");
        trace.observe("first","speaker_finished",110);
        require(trace.report("first",111).isNull("speaker_playback_ms"),"end without start not qualified");
        trace.observe("first","speaker_started",120);
        trace.observe("first","speaker_finished",300);
        trace.observe("first","recognition_requested",305);
        trace.observe("first","microphone_ready",330);
        trace.observe("first","speech_started",400);
        trace.observe("first","speech_ended",800);
        trace.observe("first","recognized",900);
        row=trace.report("first",950);
        require(row.getLong("speaker_start_ms")==20&&row.getLong("speaker_playback_ms")==180,"actual event differences");
        require(row.getLong("microphone_ready_ms")==230&&row.getLong("speech_duration_ms")==400,"microphone timings");
        require(row.getLong("final_recognition_after_speech_ms")==100,"recognition latency");
        trace.observe("first","recognition_requested",1000);
        require(trace.report("first",1001).isNull("final_recognition_ms"),"fallback clears obsolete recognition evidence");
        trace.admit("second",1100);
        trace.observe("first","recognized",1200);
        trace.observe("first","speaker_started",1200);
        trace.observe("second","microphone_ready",1000);
        row=trace.report("second",1250);
        require(row.isNull("final_recognition_ms")&&row.isNull("speaker_start_ms")&&row.isNull("microphone_ready_ms"),"stale and impossible callbacks rejected");
        require(!trace.report("first",1250).getBoolean("observed"),"old exchange no longer active");
    }
}
