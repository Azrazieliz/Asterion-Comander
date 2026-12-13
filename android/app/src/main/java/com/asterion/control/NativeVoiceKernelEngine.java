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
    private static long unsignedInteger(JSONObject result, String key) throws Exception {
        Object value = result.get(key);
        if (!(value instanceof Integer) && !(value instanceof Long))
            throw new IllegalStateException("E_PROTOCOL: native " + key + " must be an integer");
        long exact = ((Number) value).longValue();
        if (exact < 0) throw new IllegalStateException("E_PROTOCOL: native " + key + " is negative");
        return exact;
    }
    @Override public NativeVoiceRuntime.NativeId open(int rate, int channels, String language) throws Exception {
        JSONObject result = call(request("voice.open", null).put("sampleRate", rate)
            // Device PCM retains its original source clock at input(). Native
            // anti-alias conversion supplies the common 16 kHz analysis clock.
            .put("targetSampleRate", 16000).put("channels", channels).put("language", language));
        return new NativeVoiceRuntime.NativeId(unsignedInteger(result, "handle"), unsignedInteger(result, "epoch"));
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
        return new NativeVoiceRuntime.Format(Math.toIntExact(unsignedInteger(result, "sampleRate")),
            Math.toIntExact(unsignedInteger(result, "channels")));
    }
    @Override public NativeVoiceRuntime.Chunk readSpeech(NativeVoiceRuntime.NativeId id, int maximumSamples) throws Exception {
        JSONObject result = call(request("voice.synthesis.read", id).put("maxSamples", maximumSamples));
        long firstSample = unsignedInteger(result, "firstSample");
        int sampleRate = Math.toIntExact(unsignedInteger(result, "sampleRate"));
        int channels = Math.toIntExact(unsignedInteger(result, "channels"));
        Object finality = result.get("finished");
        if (!(finality instanceof Boolean)) throw new IllegalStateException("E_PROTOCOL: native PCM finality is not boolean");
        JSONArray pcm = result.getJSONArray("pcm");
        if (pcm.length() > maximumSamples) throw new IllegalStateException("Native PCM output exceeds requested bound");
        short[] samples = new short[pcm.length()];
        boolean accepted = false;
        try {
            for (int i = 0; i < samples.length; i++) {
                Object value = pcm.get(i);
                if (!(value instanceof Number)) throw new IllegalStateException("E_PROTOCOL: native PCM output is not numeric");
                double exact = ((Number) value).doubleValue();
                if (!Double.isFinite(exact) || exact < Short.MIN_VALUE || exact > Short.MAX_VALUE || exact != Math.rint(exact))
                    throw new IllegalStateException("E_PROTOCOL: native PCM output is not signed PCM16");
                samples[i] = (short) exact;
            }
            NativeVoiceRuntime.Chunk chunk = new NativeVoiceRuntime.Chunk(firstSample, samples, sampleRate, channels, (Boolean) finality);
            accepted = true; return chunk;
        } finally {
            if (!accepted) java.util.Arrays.fill(samples, (short) 0);
        }
    }
    @Override public void stop(NativeVoiceRuntime.NativeId id, String reason) throws Exception {
        call(request("voice.stop", id).put("reason", reason));
    }
    @Override public void close(NativeVoiceRuntime.NativeId id) throws Exception { call(request("voice.close", id)); }
}
