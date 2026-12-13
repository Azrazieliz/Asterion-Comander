package com.asterion.control;

import org.json.JSONArray;
import org.json.JSONObject;

/** Exact transient voice JNI protocol; no platform or hosted speech fallback. */
final class NativeVoiceKernelEngine implements NativeVoiceRuntime.Engine {
    private JSONObject request(String operation, NativeVoiceRuntime.NativeId id) throws Exception {
        JSONObject value = new JSONObject().put("operation", operation);
        if (id != null) value.put("handle", id.handle()).put("epoch", id.epoch());
        return value;
    }
    private JSONObject call(JSONObject request) throws Exception { return NativeControlKernel.callVoiceHost(request); }
    @Override public NativeVoiceRuntime.NativeId open(int rate, int channels, String language) throws Exception {
        JSONObject result = call(request("voice.open", null).put("sampleRate", rate)
            .put("channels", channels).put("language", language));
        return new NativeVoiceRuntime.NativeId(result.getLong("handle"), result.getLong("epoch"));
    }
    @Override public void input(NativeVoiceRuntime.NativeId id, long firstSample, short[] samples) throws Exception {
        JSONArray pcm = new JSONArray();
        for (short sample : samples) pcm.put((int) sample);
        call(request("voice.input", id).put("firstSample", firstSample).put("pcm", pcm));
    }
    @Override public NativeVoiceRuntime.Recognition finish(NativeVoiceRuntime.NativeId id, boolean truncated) throws Exception {
        JSONObject result = call(request("voice.finish", id).put("truncated", truncated));
        boolean acquired = result.optBoolean("recognitionAcquired", false);
        // An acoustic activity event, supplied transcript, or absent decoder is
        // never accepted as recognized text. Current engine returns null here.
        String text = acquired && !result.isNull("transcript") ? result.getString("transcript") : null;
        return new NativeVoiceRuntime.Recognition(text, result.optString("language", "und"), acquired,
            result.optBoolean("finalSegment", false), result.optString("recognitionStatus", "recognition_unavailable"));
    }
    @Override public NativeVoiceRuntime.Format beginSpeech(NativeVoiceRuntime.NativeId id, String text,
            String language, String voiceId, boolean allowed) throws Exception {
        JSONObject result = call(request("voice.synthesis.start", id).put("text", text)
            .put("language", language).put("voiceId", voiceId).put("allowExperimental", allowed));
        return new NativeVoiceRuntime.Format(result.getInt("sampleRate"), result.getInt("channels"));
    }
    @Override public NativeVoiceRuntime.Chunk readSpeech(NativeVoiceRuntime.NativeId id, int maximumSamples) throws Exception {
        JSONObject result = call(request("voice.synthesis.read", id).put("maxSamples", maximumSamples));
        JSONArray pcm = result.getJSONArray("pcm");
        if (pcm.length() > maximumSamples) throw new IllegalStateException("Native PCM output exceeds requested bound");
        short[] samples = new short[pcm.length()];
        for (int i = 0; i < samples.length; i++) {
            Object value = pcm.get(i);
            if (!(value instanceof Number)) throw new IllegalStateException("Native PCM output is not numeric");
            double exact = ((Number) value).doubleValue();
            if (!Double.isFinite(exact) || exact < Short.MIN_VALUE || exact > Short.MAX_VALUE || exact != Math.rint(exact))
                throw new IllegalStateException("Native PCM output is not signed PCM16");
            samples[i] = (short) exact;
        }
        return new NativeVoiceRuntime.Chunk(samples, result.getInt("sampleRate"), result.getInt("channels"),
            result.getBoolean("finished"));
    }
    @Override public void stop(NativeVoiceRuntime.NativeId id, String reason) throws Exception {
        call(request("voice.stop", id).put("reason", reason));
    }
    @Override public void close(NativeVoiceRuntime.NativeId id) throws Exception { call(request("voice.close", id)); }
}
