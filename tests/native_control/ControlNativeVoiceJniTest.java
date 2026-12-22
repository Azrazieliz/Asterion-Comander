package com.asterion.control;

import java.nio.file.Files;
import java.nio.file.Path;
import java.security.MessageDigest;
import java.util.ArrayDeque;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.HexFormat;
import java.util.List;
import java.util.Set;
import java.util.concurrent.ConcurrentHashMap;
import java.util.concurrent.ConcurrentLinkedQueue;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;
import java.util.concurrent.TimeUnit;
import java.util.concurrent.atomic.AtomicInteger;
import java.util.function.BooleanSupplier;
import javax.sound.sampled.AudioInputStream;
import javax.sound.sampled.AudioSystem;
import org.json.JSONArray;
import org.json.JSONObject;

/** Actual production JNI and voice runtime, with explicitly controlled audio hardware.
 * Licensed recordings are input-only. This does not claim ASR, intelligibility,
 * real microphone capture, physical echo rejection, or Samsung qualification.
 */
public final class ControlNativeVoiceJniTest {
    private static final AtomicInteger checks = new AtomicInteger();
    private static final JSONArray measurements = new JSONArray();
    private static JSONObject nativeBuild;
    private static final String VOICE = "asterion.experimental.formant";
    private static void require(boolean value, String detail) {
        checks.incrementAndGet(); if (!value) throw new AssertionError(detail);
    }
    private interface Checked { void run() throws Exception; }
    private static void rejects(String code, Checked action) throws Exception {
        boolean rejected = false;
        try { action.run(); } catch (IllegalStateException expected) { rejected = expected.getMessage().contains(code); }
        require(rejected, "Expected explicit rejection: " + code);
    }
    private static void until(BooleanSupplier condition, String detail) throws Exception {
        long limit = System.nanoTime() + TimeUnit.SECONDS.toNanos(8);
        while (!condition.getAsBoolean() && System.nanoTime() < limit) Thread.sleep(2);
        require(condition.getAsBoolean(), detail);
    }
    private static JSONObject request(String operation, NativeVoiceRuntime.NativeId id) throws Exception {
        JSONObject value = new JSONObject().put("operation", operation);
        if (id != null) value.put("handle", id.handle()).put("epoch", id.epoch());
        return value;
    }
    private static JSONObject voice(String operation, NativeVoiceRuntime.NativeId id) throws Exception {
        return NativeControlKernel.callVoiceHost(request(operation, id));
    }
    private static short[] recording(Path path) throws Exception { return recording(path, 16000); }
    private static short[] recording(Path path, int expectedRate) throws Exception {
        try (AudioInputStream input = AudioSystem.getAudioInputStream(path.toFile())) {
            var format = input.getFormat();
            require(format.getSampleRate() == expectedRate && format.getChannels() == 1
                && format.getSampleSizeInBits() == 16 && !format.isBigEndian(), "Fixture PCM clock changed");
            byte[] raw = input.readAllBytes();
            require(raw.length % 2 == 0 && raw.length < 640000, "Fixture PCM extent invalid");
            short[] samples = new short[raw.length / 2];
            for (int i = 0; i < samples.length; i++) samples[i] = (short) ((raw[2*i] & 255) | ((raw[2*i+1] & 255) << 8));
            return samples;
        }
    }
    private static void authority() throws Exception {
        require(NativeControlKernel.available(), "Actual Control JNI library did not load");
        JSONObject identity = NativeControlKernel.call(new JSONObject().put("operation", "foundation.inspect"));
        require(identity.getString("wp09Revision").equals("0fdb60ae13975f1c1f4b2d9d5e711a82123082fe"), "WP09 identity changed");
        nativeBuild = new JSONObject().put("controlSourceRevision", identity.get("controlSourceRevision"))
            .put("sourceDirtyAtBuild", identity.get("sourceDirtyAtBuild")).put("host", identity.getJSONObject("host"));
        JSONObject availability = NativeControlKernel.call(new JSONObject().put("operation", "voice.inspect"));
        require(!availability.getBoolean("recognitionAcquired") && !availability.getBoolean("thirdPartySpeechFallback"), "Voice availability manufactured capability");
        require(!availability.getBoolean("synthesisIntelligibilityVerified") && !availability.getBoolean("characterVoiceAvailable"), "Unqualified voice became qualified");
        JSONObject admission = availability.getJSONObject("temporalAdmission");
        require(!admission.getBoolean("defaultTrustRootInstalled") && !admission.getBoolean("hostRegistryInitialized"),
            "The isolated process must not supply a default evaluator or registry");
        rejects("E_ACCEPTANCE_HOST", NativeVoiceKernelEngine::activeBinding);
        var absent = NativeVoiceKernelEngine.forAcceptedModel("1".repeat(64), "2".repeat(64), "en");
        rejects("E_ACCEPTANCE_HOST", () -> absent.open(16000, 1, "en"));
        for(String language:new String[]{"de","ja"}){
            var unaccepted=NativeVoiceKernelEngine.forAcceptedModel("1".repeat(64),"2".repeat(64),language);
            rejects("E_ACCEPTANCE_HOST",()->unaccepted.open(16000,1,language));
        }
        measurements.put(new JSONObject().put("case", "native_recognition_admission_unprovisioned")
            .put("activeSelection", false).put("acceptedSessionOpened", false).put("recognitionAcquired", false));
        rejects("E_PERMISSION", () -> NativeControlKernel.call(new JSONObject().put("operation", "voice.open").put("trustedHost", true)));
        rejects("E_PERMISSION", () -> NativeControlKernel.callAuthenticatedContinuation(new JSONObject().put("operation", "voice.open")));
        rejects("E_PERMISSION", () -> NativeControlKernel.callVoiceHost(new JSONObject().put("operation", "foundation.evaluate").put("source", "7 * 6")));
    }
    private static void inputOnly(short[] pcm, String language, String label, boolean truncated) throws Exception {
        NativeVoiceKernelEngine engine = new NativeVoiceKernelEngine();
        long start = System.nanoTime(); NativeVoiceRuntime.NativeId id = engine.open(16000, 1, language);
        try {
            for (int offset = 0; offset < pcm.length; offset += 257) {
                short[] chunk = Arrays.copyOfRange(pcm, offset, Math.min(pcm.length, offset + 257));
                engine.input(id, offset, chunk); Arrays.fill(chunk, (short) 0);
            }
            JSONObject before = voice("voice.status", id);
            require(before.getJSONObject("input").getLong("acceptedSourceSamples") == pcm.length, "Actual JNI lost source samples: " + label);
            NativeVoiceRuntime.Recognition result = engine.finish(id, truncated);
            require(!result.acquired() && !result.finalSegment() && result.transcript() == null, "Actual audio invented transcript: " + label);
            require(result.language().equals(language), "Explicit recording language changed");
            measurements.put(new JSONObject().put("case", label).put("inputSamples", pcm.length)
                .put("inputDurationMs", pcm.length / 16.0).put("elapsedMicros", (System.nanoTime() - start) / 1000)
                .put("recognitionStatus", result.status()).put("transcript", JSONObject.NULL));
        } finally { engine.close(id); }
    }
    private static void resampledRecording(short[] pcm) throws Exception {
        NativeVoiceKernelEngine engine = new NativeVoiceKernelEngine();
        long started = System.nanoTime(); NativeVoiceRuntime.NativeId id = engine.open(44100, 1, "en");
        try {
            JSONObject opened = voice("voice.status", id);
            require(opened.getInt("sourceSampleRate") == 44100 && opened.getInt("analysisSampleRate") == 16000,
                "Production adapter did not request native normalization of real source clock");
            for (int offset = 0; offset < pcm.length; offset += 257) {
                short[] chunk = Arrays.copyOfRange(pcm, offset, Math.min(pcm.length, offset + 257));
                engine.input(id, offset, chunk); Arrays.fill(chunk, (short) 0);
            }
            NativeVoiceRuntime.Recognition result = engine.finish(id, false);
            require(!result.acquired() && !result.finalSegment() && result.transcript() == null,
                "Resampled source recording invented transcript");
            JSONObject status = voice("voice.status", id), resampling = status.getJSONObject("resampling");
            require(resampling.getLong("acceptedSourceSamples") == pcm.length && resampling.getLong("expectedSourceSample") == pcm.length
                && resampling.getLong("missingSourceSamples") == 0, "JNI adapter lost or reinterpreted original source sample clock");
            require(resampling.getBoolean("finished") && !resampling.getBoolean("truncated") && !resampling.getBoolean("zeroPadding"),
                "Resampler normal EOF fabricated padding or failed to finish");
            long emitted = resampling.getLong("emittedTargetSamples"), omittedStart = resampling.getLong("omittedStartTargetSamples"),
                omittedTail = resampling.getLong("omittedTailTargetSamples");
            long targetExtent = (pcm.length * 16000L + 44099) / 44100;
            require(emitted > 1000 && omittedStart > 0 && omittedTail > 0 && emitted + omittedStart + omittedTail == targetExtent,
                "Native rational filter accounting does not partition exact source-supported output extent");
            require(status.getJSONObject("input").getLong("acceptedSourceSamples") == emitted,
                "Resampled PCM did not enter the actual native acoustic input");
            measurements.put(new JSONObject().put("case", "independent_original_rate_english_input")
                .put("sourceSampleRate", 44100).put("analysisSampleRate", 16000).put("sourceSamples", pcm.length)
                .put("analysisSamples", emitted).put("omittedStartTargetSamples", omittedStart).put("omittedTailTargetSamples", omittedTail)
                .put("elapsedMicros", (System.nanoTime() - started)/1000).put("transcript", JSONObject.NULL));
        } finally { engine.close(id); }
    }
    private static void inputNegatives() throws Exception {
        NativeVoiceKernelEngine engine = new NativeVoiceKernelEngine();
        NativeVoiceRuntime.NativeId id = engine.open(16000, 1, "en");
        try {
            rejects("E_TYPE", () -> NativeControlKernel.callVoiceHost(request("voice.input", id)
                .put("firstSample", 0).put("pcm", new JSONArray(new int[]{10,65536}))));
            require(voice("voice.status", id).getJSONObject("input").getLong("acceptedSourceSamples") == 0, "Invalid JNI PCM advanced clock");
            engine.input(id, 0, new short[160]); engine.input(id, 320, new short[160]);
            JSONObject counters = voice("voice.status", id).getJSONObject("input");
            require(counters.getLong("missingSourceSamples") == 160 && counters.getLong("discardedSamples") == 160,
                "Actual JNI filled transport gap or retained incomplete prefix");
            rejects("E_AUDIO_CLOCK", () -> engine.input(id, 320, new short[160]));
            JSONObject injected = NativeControlKernel.callVoiceHost(request("voice.input", id).put("firstSample", 480)
                .put("pcm", new JSONArray(new int[]{0,0})).put("transcript", "this must never become recognized text"));
            require(injected.isNull("transcript"), "Supplied text escaped through PCM boundary");
            rejects("E_STALE", () -> NativeControlKernel.callVoiceHost(request("voice.stop", id).put("epoch", id.epoch()+1)));
            require(!voice("voice.status", id).getBoolean("stopped"), "Wrong epoch stopped live native input");
            engine.stop(id, "jni_stop");
            rejects("E_CANCELLED", () -> engine.input(id, 482, new short[1]));
            rejects("E_CANCELLED", () -> engine.finish(id, false));
        } finally { engine.close(id); }
        rejects("E_STALE", () -> engine.input(id, 0, new short[1]));
        NativeVoiceRuntime.NativeId next = engine.open(16000, 1, "fr");
        try { require(next.handle() != id.handle() && next.epoch() != id.epoch(), "Native restart reused retired identity"); }
        finally { engine.close(next); }
    }
    private static JSONObject generate(String text, String language, String label) throws Exception {
        NativeVoiceKernelEngine engine = new NativeVoiceKernelEngine();
        NativeVoiceRuntime.NativeId id = engine.open(16000, 1, language);
        long started = System.nanoTime(), first = 0, samples = 0, nonzero = 0; int chunks = 0;
        MessageDigest digest = MessageDigest.getInstance("SHA-256");
        try {
            NativeVoiceRuntime.Format format = engine.beginSpeech(id, text, language, VOICE, true);
            while (true) {
                NativeVoiceRuntime.Chunk chunk = engine.readSpeech(id, 320); chunks++;
                if (first == 0 && chunk.pcm().length != 0) first = System.nanoTime();
                if (chunk.firstSample() != samples || chunk.sampleRate() != format.sampleRate() || chunk.channels() != 1 || chunk.pcm().length > 320)
                    throw new AssertionError("Actual JNI changed output continuity/format or exceeded request");
                for (short sample : chunk.pcm()) { digest.update((byte) sample); digest.update((byte)(sample >> 8)); if (sample != 0) nonzero++; }
                samples += chunk.pcm().length; Arrays.fill(chunk.pcm(), (short) 0);
                if (chunk.finished()) break;
                if (chunks > 5000 || chunk.pcm().length == 0) throw new AssertionError("Actual native synthesis made no bounded progress");
            }
            long elapsed = System.nanoTime() - started;
            require(samples > 1600 && nonzero > 100 && first != 0, "Native synthesis emitted no substantial waveform");
            JSONObject report = new JSONObject().put("case", label).put("text", text).put("language", language)
                .put("samples", samples).put("pcmSha256", HexFormat.of().formatHex(digest.digest())).put("chunks", chunks)
                .put("firstPcmMicros", (first-started)/1000).put("generationMicros", elapsed/1000)
                .put("audioDurationMs", samples*1000.0/format.sampleRate())
                .put("generationRealtimeFactor", elapsed/1e9/(samples/(double)format.sampleRate()))
                .put("intelligibilityVerified", false).put("characterVoice", false);
            measurements.put(report); return report;
        } finally { engine.close(id); }
    }
    private static void synthesisNegativesAndClock() throws Exception {
        NativeVoiceKernelEngine engine = new NativeVoiceKernelEngine();
        NativeVoiceRuntime.NativeId id = engine.open(16000, 1, "en");
        try {
            rejects("E_UNAVAILABLE", () -> engine.beginSpeech(id, "Hello.", "en", "character:unbound", false));
            rejects("E_UNAVAILABLE", () -> engine.beginSpeech(id, "Hello.", "en", VOICE, false));
            rejects("E_UNAVAILABLE", () -> engine.beginSpeech(id, "Hello.", "und", VOICE, true));
            rejects("E_PRONUNCIATION", () -> engine.beginSpeech(id, "unacquiredwordxyz", "en", VOICE, true));
            engine.beginSpeech(id, "The result is 42.", "en", VOICE, true);
            JSONObject one = NativeControlKernel.callVoiceHost(request("voice.synthesis.read", id).put("maxSamples", 137));
            JSONObject two = NativeControlKernel.callVoiceHost(request("voice.synthesis.read", id).put("maxSamples", 211));
            require(one.getLong("firstSample") == 0 && two.getLong("firstSample") == 137, "Native output sample clock drifted");
            require(one.getJSONArray("pcm").length() == 137 && two.getJSONArray("pcm").length() == 211, "Native output chunk bound changed");
            engine.stop(id, "jni_mid_output_stop");
            rejects("E_CANCELLED", () -> engine.readSpeech(id, 320));
        } finally { engine.close(id); }
    }

    /** Timed in-memory output instrument. It consumes actual generated PCM on a
     * sample clock; it is deliberately not an Android AudioTrack or loudspeaker. */
    private static final class TimedSink implements NativeVoicePlayback.Sink {
        private final ArrayDeque<Short> buffer = new ArrayDeque<>();
        private final int rate, channels;
        private boolean playing, closed;
        private long presentedFrames, nonzeroSamples;
        TimedSink(int rate, int channels) {
            this.rate = rate; this.channels = channels;
            Thread clock = new Thread(() -> {
                long last = System.nanoTime(); double fractional = 0;
                synchronized (this) {
                    while (!closed) {
                        try { wait(2); } catch (InterruptedException stopped) { Thread.currentThread().interrupt(); return; }
                        long now = System.nanoTime();
                        if (playing) {
                            double available = fractional + (now-last)*rate/1e9;
                            int due = (int) Math.min(available, buffer.size()/channels);
                            fractional = available-Math.floor(available);
                            for (int i=0; i<due*channels; i++) if (buffer.removeFirst()!=0) nonzeroSamples++;
                            presentedFrames += due;
                        } else fractional = 0;
                        last = now;
                    }
                }
            }, "actual-JNI-controlled-PCM-clock");
            clock.setDaemon(true); clock.start();
        }
        public synchronized int write(short[] pcm, int offset, int count) {
            if (closed) throw new IllegalStateException("Output after close");
            int accepted = Math.min(count, 240*channels);
            for (int i=offset; i<offset+accepted; i++) buffer.addLast(pcm[i]); return accepted;
        }
        public synchronized void play() { if (closed) throw new IllegalStateException(); playing=true; }
        public synchronized long playedFrames() { return presentedFrames; }
        public synchronized void pauseAndFlush() { playing=false; buffer.clear(); }
        public synchronized void close() { pauseAndFlush(); closed=true; notifyAll(); }
        synchronized long nonzero() { return nonzeroSamples; }
        synchronized boolean empty() { return buffer.isEmpty(); }
    }
    private static final class Device implements NativeVoicePlayback.Factory {
        private final List<TimedSink> sinks = new ArrayList<>();
        public synchronized TimedSink open(int rate,int channels,int limit) {
            TimedSink sink = new TimedSink(rate,channels); sinks.add(sink); return sink;
        }
        synchronized TimedSink last() { return sinks.isEmpty()?null:sinks.get(sinks.size()-1); }
    }
    private static void runtimeWithActualJni(short[] english, int answer) throws Exception {
        Device device = new Device(); AtomicInteger submissions = new AtomicInteger();
        Set<Long> captureStops = ConcurrentHashMap.newKeySet();
        ConcurrentLinkedQueue<NativeVoiceRuntime.Recognition> recognitions = new ConcurrentLinkedQueue<>();
        ExecutorService callbacks = Executors.newSingleThreadExecutor();
        NativeVoiceRuntime.Dialogue dialogue = new NativeVoiceRuntime.Dialogue() {
            public boolean submit(long epoch,String text,String language,Reply reply) { submissions.incrementAndGet(); return false; }
            public void cancel(long epoch) {}
        };
        NativeVoiceRuntime.Listener listener = new NativeVoiceRuntime.Listener() {
            public void changed(NativeVoiceRuntime.Status status) {}
            public void recognized(long epoch,NativeVoiceRuntime.Recognition value) { recognitions.add(value); }
        };
        try (NativeVoiceRuntime runtime = new NativeVoiceRuntime(new NativeVoiceKernelEngine(), dialogue,
                captureStops::add,device,listener,callbacks)) {
            long recorded = runtime.beginInput(16000,1,"en",NativeVoiceRuntime.Input.AUTHORIZED_RECORDING);
            for (int offset=0;offset<english.length;offset+=257)
                if (!runtime.input(recorded,offset,Arrays.copyOfRange(english,offset,Math.min(english.length,offset+257))))
                    throw new AssertionError("Bounded real recording was rejected by product runtime");
            require(runtime.finishInput(recorded,false), "Product EOF rejected");
            until(()->!recognitions.isEmpty()&&runtime.status().state()==NativeVoiceRuntime.State.FAILED,"Actual JNI recognition gap not surfaced");
            require(submissions.get()==0&&recognitions.peek().transcript()==null,"Product path fabricated a canonical dialogue turn");
            require(runtime.status().reason().equals("acoustic_scoring_not_acquired"),"Product path hid missing recognition");
            runtime.selectVoice(VOICE,true);
            long start = System.nanoTime();
            long speaking = runtime.speak("The result is "+answer+". The microphone is stopped.","en");
            until(()->runtime.status().state()==NativeVoiceRuntime.State.SPEAKING&&device.last()!=null&&device.last().nonzero()>0,
                "Actual native generation never reached timed PCM presentation");
            long first = runtime.playbackStatus().firstAudioNanos();
            require(runtime.status().replyOrigin().equals("explicit_text"),"Computed text was mislabeled as recognized dialogue");
            long stopStart = System.nanoTime(); runtime.stop(); long stopMicros=(System.nanoTime()-stopStart)/1000;
            TimedSink retired=device.last(); long presented=retired.playedFrames(); Thread.sleep(60);
            require(presented>0&&retired.playedFrames()==presented&&retired.empty(),"Actual native PCM resumed after Stop");
            require(runtime.playbackStatus().droppedFrames()>0,"Stop did not discard generated-but-unplayed PCM");
            require(runtime.status().state()==NativeVoiceRuntime.State.STOPPED,"Real JNI Stop failed to become terminal");
            measurements.put(new JSONObject().put("case","computed_result_native_runtime_stop").put("result",answer)
                .put("replyProducer","foundation.evaluate:7 * 6").put("inputRoute","explicit_text")
                .put("firstPresentedPcmMicros",(first-start)/1000).put("stopReturnMicros",stopMicros)
                .put("presentedFramesAtStop",presented).put("droppedFrames",runtime.playbackStatus().droppedFrames())
                .put("noResumptionObservationMs",60).put("physicalOutput",false));
            long warmStart=System.nanoTime();long french=runtime.speak("Bonjour, le résultat est 43.","fr");
            until(()->runtime.status().epoch()==french&&runtime.status().state()==NativeVoiceRuntime.State.SPEAKING,"Actual JNI French restart failed");
            require(french!=speaking,"Product restart reused prior generation");
            require(!runtime.ownerInterruption(speaking,true,true),"Old owner interruption stopped replacement");
            measurements.put(new JSONObject().put("case","warm_french_runtime_start")
                .put("firstPresentedPcmMicros",(runtime.playbackStatus().firstAudioNanos()-warmStart)/1000));
            runtime.audioDeviceChanged(); long after=device.last().playedFrames();Thread.sleep(40);
            require(device.last().playedFrames()==after&&device.last().empty(),"Device change left generated PCM active");
            require(runtime.status().state()==NativeVoiceRuntime.State.INTERRUPTED,"Device change interruption missing");
            runtime.microphonePermission(true);
            require(!runtime.status().microphoneActive(),"Permission alone activated microphone");
            long microphone=runtime.beginInput(16000,1,"fr",NativeVoiceRuntime.Input.OWNER_MICROPHONE);
            require(!runtime.input(microphone,0,new short[320]),"PCM admitted before actual capture-start observation");
            // Match the physical capture controller: native admission is asynchronous,
            // and even an admitted native turn cannot receive PCM before AudioRecord starts.
            until(()->runtime.captureReady(microphone),"Actual native capture slot never became ready");
            require(!runtime.input(microphone,0,new short[320]),"Native admission alone authorized microphone PCM");
            require(runtime.captureStarted(microphone),"Controlled capture start rejected");
            runtime.microphonePermission(false);
            require(!runtime.status().microphoneActive()&&!runtime.input(microphone,0,new short[320])&&captureStops.contains(microphone),
                "Permission revocation left microphone input live");
            require(submissions.get()==0,"Unexpected dialogue synthesis fallback occurred");
        } finally { callbacks.shutdown(); require(callbacks.awaitTermination(5,TimeUnit.SECONDS),"Callback executor did not drain"); }
    }
    public static void main(String[] args) throws Exception {
        if(args.length!=1)throw new IllegalArgumentException("Repository root required");
        Path fixtures=Path.of(args[0]).resolve("native/control-intelligence/tests/fixtures/voice");
        authority();short[] en=recording(fixtures.resolve("en-us-hello-16000.wav"));
        short[] fr=recording(fixtures.resolve("fr-bonjour-16000.wav"));
        inputOnly(en,"en","independent_english_input",false);inputOnly(fr,"fr","independent_french_input",false);
        short[] originalRate = recording(fixtures.resolve("en-us-hello-44100.wav"), 44100);
        resampledRecording(originalRate); Arrays.fill(originalRate,(short)0);
        inputOnly(new short[1600],"en","silence_negative",false);inputOnly(new short[0],"und","empty_negative",false);
        inputOnly(Arrays.copyOf(en,en.length-17),"en","truncated_recording_negative",true);
        short[] mixed=new short[en.length+1600+fr.length];System.arraycopy(en,0,mixed,0,en.length);System.arraycopy(fr,0,mixed,en.length+1600,fr.length);
        inputOnly(mixed,"und","explicit_test_concatenation_en_fr",false);inputNegatives();
        JSONObject computation=NativeControlKernel.call(new JSONObject().put("operation","foundation.evaluate").put("source","7 * 6"));
        int answer=computation.getInt("result");require(answer==42,"Actual verifiable Control operation returned wrong answer");
        JSONObject first=generate("The result is "+answer+". The microphone is stopped.","en","first_composed_english_synthesis");
        JSONObject changed=generate("The result is "+(answer+1)+". The microphone is stopped.","en","changed_unseen_number_synthesis");
        require(!first.getString("pcmSha256").equals(changed.getString("pcmSha256")),"Different unseen text produced identical PCM");
        generate("Le résultat est 42. La voix est disponible.","fr","composed_french_synthesis");
        synthesisNegativesAndClock();runtimeWithActualJni(en,answer);
        Arrays.fill(en,(short)0);Arrays.fill(fr,(short)0);Arrays.fill(mixed,(short)0);
        System.out.println(new JSONObject().put("ok",true).put("schema","asterion.control.native-voice-jni/1")
            .put("checks",checks.get()).put("actualProductionJni",true).put("nativeEngineDouble",false)
            .put("audioSink","timed_in_memory_PCM_instrument").put("capture","controlled_permission_lifecycle_double")
            .put("recognitionVerified",false).put("synthesisIntelligibilityVerified",false).put("physicalOutput",false)
            .put("physicalBargeIn",false).put("androidBuilt",false).put("targetDeviceTested",false)
            .put("fullAudioTextAudioExchangePassed",false).put("nativeBuild",nativeBuild).put("measurements",measurements));
    }
}
