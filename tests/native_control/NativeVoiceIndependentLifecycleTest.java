package com.asterion.control;

import java.util.ArrayList;
import java.util.List;
import java.util.concurrent.CountDownLatch;
import java.util.concurrent.Executor;
import java.util.concurrent.RejectedExecutionException;
import java.util.concurrent.TimeUnit;
import java.util.concurrent.atomic.AtomicInteger;
import java.util.function.BooleanSupplier;

/** New independent host adversarial cases. No speech or physical audio claims. */
public final class NativeVoiceIndependentLifecycleTest {
    interface Checked { void run() throws Exception; }
    record Result(String name, boolean passed, String detail) {}
    static final List<Result> results = new ArrayList<>();

    static void require(boolean value, String message) {
        if (!value) throw new AssertionError(message);
    }
    static void until(BooleanSupplier condition, String reason) throws Exception {
        long deadline = System.nanoTime() + TimeUnit.SECONDS.toNanos(3);
        while (!condition.getAsBoolean() && System.nanoTime() < deadline) Thread.sleep(2);
        require(condition.getAsBoolean(), reason);
    }
    static void run(String name, Checked action) {
        try { action.run(); results.add(new Result(name, true, "passed")); }
        catch (Throwable problem) {
            results.add(new Result(name, false, problem.getClass().getSimpleName() + ": " + problem.getMessage()));
        }
    }

    static final class Callbacks implements Executor {
        volatile boolean rejecting;
        @Override public void execute(Runnable action) {
            if (rejecting) throw new RejectedExecutionException("independent closed callback queue");
            action.run();
        }
    }
    static final class Engine implements NativeVoiceRuntime.Engine {
        final AtomicInteger opens = new AtomicInteger(), stops = new AtomicInteger(), closes = new AtomicInteger();
        final AtomicInteger finishes = new AtomicInteger();
        final CountDownLatch finishing = new CountDownLatch(1), release = new CountDownLatch(1);
        volatile boolean delayFinish;
        volatile NativeVoiceRuntime.Recognition recognition =
            new NativeVoiceRuntime.Recognition("independently controlled transcript", "en", true, true, "controlled_test_only");
        long nextSample;
        @Override public NativeVoiceRuntime.NativeId open(int rate, int channels, String language) {
            int id = opens.incrementAndGet();
            return new NativeVoiceRuntime.NativeId(id, id);
        }
        @Override public void input(NativeVoiceRuntime.NativeId id, long firstSample, short[] pcm) {}
        @Override public NativeVoiceRuntime.Recognition finish(NativeVoiceRuntime.NativeId id, boolean truncated) throws Exception {
            finishes.incrementAndGet();
            finishing.countDown();
            if (delayFinish && !release.await(3, TimeUnit.SECONDS)) throw new IllegalStateException("finish barrier timed out");
            return recognition;
        }
        @Override public NativeVoiceRuntime.Format beginSpeech(NativeVoiceRuntime.NativeId id, String text,
                String language, String voice, boolean experimental) {
            nextSample = 0;
            return new NativeVoiceRuntime.Format(16000, 1);
        }
        @Override public NativeVoiceRuntime.Chunk readSpeech(NativeVoiceRuntime.NativeId id, int maximum) {
            short[] pcm = new short[maximum];
            java.util.Arrays.fill(pcm, (short) 7000);
            long first = nextSample;
            nextSample += maximum;
            return new NativeVoiceRuntime.Chunk(first, pcm, 16000, 1, false);
        }
        @Override public void stop(NativeVoiceRuntime.NativeId id, String reason) { stops.incrementAndGet(); }
        @Override public void close(NativeVoiceRuntime.NativeId id) { closes.incrementAndGet(); }
    }
    static final class Sink implements NativeVoicePlayback.Sink {
        long accepted;
        boolean playing, closed;
        int flushes;
        @Override public synchronized int write(short[] samples, int offset, int count) {
            if (closed) throw new IllegalStateException("write after close");
            accepted += count;
            return count;
        }
        @Override public synchronized void play() { playing = true; }
        @Override public synchronized long playedFrames() { return 0; }
        @Override public synchronized void pauseAndFlush() { playing = false; flushes++; }
        @Override public synchronized void close() { playing = false; closed = true; }
        synchronized boolean retired() { return !playing && closed && flushes > 0; }
    }
    static final class Fixture implements AutoCloseable {
        final Engine engine = new Engine();
        final Callbacks callbacks = new Callbacks();
        final AtomicInteger captureStops = new AtomicInteger(), submitted = new AtomicInteger(), recognized = new AtomicInteger();
        final AtomicInteger nullRecognition = new AtomicInteger();
        volatile boolean holdStop;
        final java.util.concurrent.CountDownLatch stopEntered=new java.util.concurrent.CountDownLatch(1);
        final java.util.concurrent.CountDownLatch stopRelease=new java.util.concurrent.CountDownLatch(1);
        final Sink sink = new Sink();
        final NativeVoiceRuntime runtime = new NativeVoiceRuntime(engine,
            new NativeVoiceRuntime.Dialogue() {
                @Override public boolean submit(long epoch, String text, String language, Reply reply) {
                    submitted.incrementAndGet(); return true;
                }
                @Override public void cancel(long epoch) {}
            }, epoch -> {
                captureStops.incrementAndGet();
                if(holdStop){
                    stopEntered.countDown();
                    try{if(!stopRelease.await(3,TimeUnit.SECONDS))throw new IllegalStateException("test capture did not release");}
                    catch(InterruptedException stopped){Thread.currentThread().interrupt();throw new IllegalStateException(stopped);}
                }
            }, (rate, channels, maximum) -> sink,
            new NativeVoiceRuntime.Listener() {
                @Override public void changed(NativeVoiceRuntime.Status status) {}
                @Override public void recognized(long epoch, NativeVoiceRuntime.Recognition value) {
                    recognized.incrementAndGet();
                    if (value == null) nullRecognition.incrementAndGet();
                }
            }, callbacks);
        void beginOutput() throws Exception {
            runtime.selectVoice("asterion.experimental.formant", true);
            runtime.speak("controlled lifecycle payload", "en");
            until(() -> runtime.playbackStatus().writtenFrames() > 0, "PCM sink never accepted source");
        }
        long beginRecognition(String language, boolean truncated) throws Exception {
            long epoch = runtime.beginInput(16000, 1, language, NativeVoiceRuntime.Input.AUTHORIZED_RECORDING);
            require(runtime.input(epoch, 0, new short[320]), "authorized input rejected");
            require(runtime.finishInput(epoch, truncated), "EOF rejected");
            return epoch;
        }
        @Override public void close() {
            callbacks.rejecting = false;
            engine.release.countDown();
            try { runtime.close(); } finally { sink.pauseAndFlush(); sink.close(); }
        }
    }

    static void pollCannotReportTerminalBeforeDeviceStop()throws Exception{
        try(Fixture f=new Fixture()){
            f.runtime.beginInput(16000,1,"en",NativeVoiceRuntime.Input.AUTHORIZED_RECORDING);
            f.holdStop=true;
            Thread stop=new Thread(f.runtime::stop);stop.start();
            try{
                require(f.stopEntered.await(2,TimeUnit.SECONDS),"teardown did not begin");
                NativeVoiceRuntime.Status during=f.runtime.status();
                require(during.state()==NativeVoiceRuntime.State.PROCESSING&&"device_teardown_in_progress".equals(during.reason()),
                    "poll exposed a settled state while capture.stop was still pending: "+during);
            }finally{f.holdStop=false;f.stopRelease.countDown();stop.join(2000);}
            require(!stop.isAlive()&&f.runtime.status().state()==NativeVoiceRuntime.State.STOPPED,"Stop did not settle");
            f.runtime.beginInput(16000,1,"en",NativeVoiceRuntime.Input.AUTHORIZED_RECORDING);
        }
    }

    static void rejectionCannotSkipTeardown(String action) throws Exception {
        try (Fixture fixture = new Fixture()) {
            fixture.beginOutput();
            int capturesBefore = fixture.captureStops.get();
            fixture.callbacks.rejecting = true;
            Throwable thrown = null;
            try {
                switch (action) {
                    case "stop" -> fixture.runtime.stop();
                    case "revoke" -> fixture.runtime.microphonePermission(false);
                    case "route" -> fixture.runtime.audioDeviceChanged();
                    default -> throw new AssertionError("unknown action");
                }
            } catch (Throwable problem) { thrown = problem; }
            // These are synchronous teardown promises, not a timing benchmark.
            boolean retired = fixture.sink.retired();
            boolean captured = fixture.captureStops.get() > capturesBefore;
            String evidence = "action=" + action + ", thrown=" + (thrown == null ? "none" : thrown.getClass().getSimpleName())
                + ", outputRetired=" + retired + ", captureStopCalled=" + captured
                + ", outputState=" + fixture.runtime.playbackStatus().state();
            require(retired && captured, evidence);
            until(() -> fixture.engine.stops.get() > 0 && fixture.engine.closes.get() > 0,
                  "Native cancellation absent after callback rejection: " + evidence);
            require(thrown == null, "Termination leaked callback scheduling exception: " + evidence);
        }
    }

    static void invalidRecognition(String returnedLanguage, boolean truncated, boolean nullResult) throws Exception {
        try (Fixture fixture = new Fixture()) {
            fixture.engine.recognition = nullResult ? null : new NativeVoiceRuntime.Recognition(
                "independently controlled transcript", returnedLanguage, true, true, "controlled_test_only");
            fixture.beginRecognition("en", truncated);
            until(() -> fixture.engine.finishes.get() == 1, "recognition not exercised");
            until(() -> fixture.submitted.get() > 0 || fixture.runtime.status().state() == NativeVoiceRuntime.State.FAILED,
                  "recognition response never resolved");
            require(fixture.submitted.get() == 0, "Invalid recognition entered canonical dialogue: language="
                    + returnedLanguage + ", truncated=" + truncated + ", submissions=" + fixture.submitted.get());
            require(fixture.nullRecognition.get() == 0, "Null recognition was published to a listener");
            require(fixture.runtime.status().state() == NativeVoiceRuntime.State.FAILED,
                    "Invalid recognition lacks explicit failed state");
        }
    }

    static void delayedFinishCannotEnterReplacement() throws Exception {
        try (Fixture fixture = new Fixture()) {
            fixture.engine.delayFinish = true;
            long oldEpoch = fixture.beginRecognition("en", false);
            require(fixture.engine.finishing.await(3, TimeUnit.SECONDS), "finish barrier never reached");
            long replacement = fixture.runtime.beginInput(16000, 1, "fr", NativeVoiceRuntime.Input.AUTHORIZED_RECORDING);
            require(replacement > oldEpoch, "replacement did not change epoch");
            until(() -> fixture.engine.stops.get() > 0, "old native finish was not independently cancelled");
            fixture.engine.release.countDown();
            until(() -> fixture.engine.opens.get() == 2, "replacement did not open after old finish returned");
            require(fixture.runtime.status().epoch() == replacement && fixture.runtime.status().language().equals("fr"),
                    "old recognition changed replacement identity");
            require(fixture.submitted.get() == 0 && fixture.recognized.get() == 0,
                    "late native finish was published or submitted");
            require(fixture.runtime.playbackStatus().acceptedFrames() == 0, "late native finish produced speech");
        }
    }

    static void validFinalStillDispatches() throws Exception {
        try (Fixture fixture = new Fixture()) {
            fixture.beginRecognition("en", false);
            until(() -> fixture.submitted.get() == 1, "valid controlled final did not reach dialogue");
            require(fixture.recognized.get() == 1, "valid final was not published exactly once");
            require(fixture.runtime.playbackStatus().acceptedFrames() == 0, "unanswered transcript spontaneously produced PCM");
        }
    }
    static void failedCapturePublicationCannotReportStarted() throws Exception {
        try (Fixture fixture = new Fixture()) {
            fixture.runtime.microphonePermission(true);
            long turn = fixture.runtime.beginInput(16000, 1, "en", NativeVoiceRuntime.Input.OWNER_MICROPHONE);
            until(() -> fixture.runtime.captureReady(turn), "microphone native session did not open");
            int stopsBefore = fixture.captureStops.get();
            fixture.callbacks.rejecting = true;
            boolean accepted = fixture.runtime.captureStarted(turn);
            require(!accepted, "Capture start reported success after callback rejection retired its generation; state="
                    + fixture.runtime.status().state() + ", active=" + fixture.runtime.status().microphoneActive());
            require(!fixture.runtime.status().microphoneActive() && fixture.captureStops.get() > stopsBefore,
                    "Failed capture status publication left active microphone state");
            require(!fixture.runtime.input(turn, 0, new short[320]), "Retired capture accepted PCM");
        }
    }
    static void muteRetiresProcessingMicrophoneTurn() throws Exception {
        try (Fixture fixture = new Fixture()) {
            fixture.engine.delayFinish = true;
            fixture.runtime.microphonePermission(true);
            long turn = fixture.runtime.beginInput(16000, 1, "en", NativeVoiceRuntime.Input.OWNER_MICROPHONE);
            until(() -> fixture.runtime.captureReady(turn), "microphone native admission did not finish");
            require(fixture.runtime.captureStarted(turn), "microphone start rejected");
            require(fixture.runtime.input(turn, 0, new short[320]), "microphone PCM rejected");
            require(fixture.runtime.finishInput(turn, false), "microphone EOF rejected");
            require(fixture.engine.finishing.await(3, TimeUnit.SECONDS), "finish barrier never reached");
            require(!fixture.runtime.status().microphoneActive(), "finished capture was still active");
            fixture.runtime.microphoneMuted(true);
            require(fixture.runtime.status().state() == NativeVoiceRuntime.State.INTERRUPTED,
                    "Mute did not retire the processing microphone turn after capture ended");
            until(() -> fixture.engine.stops.get() == 1 && fixture.engine.closes.get() == 1,
                    "Mute did not independently cancel blocked native finish");
            fixture.engine.release.countDown();
            // A marker on the production work queue establishes that the late
            // finish has returned and all of its synchronous dispatch is done.
            java.lang.reflect.Field queue = NativeVoiceRuntime.class.getDeclaredField("work");
            queue.setAccessible(true);
            CountDownLatch drained = new CountDownLatch(1);
            ((java.util.concurrent.ExecutorService) queue.get(fixture.runtime)).execute(drained::countDown);
            require(drained.await(3, TimeUnit.SECONDS), "late native finish did not leave the work queue");
            require(fixture.recognized.get() == 0 && fixture.submitted.get() == 0,
                    "Muted microphone's late transcript entered UI or dialogue");
            require(fixture.runtime.status().state() == NativeVoiceRuntime.State.INTERRUPTED
                    && fixture.runtime.status().microphoneMuted(), "late recognition revived muted turn");
        }
    }
    static String quote(String text) {
        return "\"" + text.replace("\\", "\\\\").replace("\"", "\\\"").replace("\n", "\\n").replace("\r", "\\r") + "\"";
    }
    public static void main(String[] args) {
        run("stop_with_rejected_callbacks", () -> rejectionCannotSkipTeardown("stop"));
        run("revocation_with_rejected_callbacks", () -> rejectionCannotSkipTeardown("revoke"));
        run("route_change_with_rejected_callbacks", () -> rejectionCannotSkipTeardown("route"));
        run("mismatched_recognition_language", () -> invalidRecognition("fr", false, false));
        run("unsupported_recognition_language", () -> invalidRecognition("de", false, false));
        run("truncated_input_claiming_final", () -> invalidRecognition("en", true, false));
        run("null_recognition_response", () -> invalidRecognition("en", false, true));
        run("late_native_finish_after_replacement", NativeVoiceIndependentLifecycleTest::delayedFinishCannotEnterReplacement);
        run("valid_controlled_final_dispatch", NativeVoiceIndependentLifecycleTest::validFinalStillDispatches);
        run("capture_start_with_rejected_callbacks", NativeVoiceIndependentLifecycleTest::failedCapturePublicationCannotReportStarted);
        run("poll_during_actual_device_teardown", NativeVoiceIndependentLifecycleTest::pollCannotReportTerminalBeforeDeviceStop);
        run("mute_while_native_recognition_is_processing", NativeVoiceIndependentLifecycleTest::muteRetiresProcessingMicrophoneTurn);
        long passed = results.stream().filter(Result::passed).count();
        StringBuilder json = new StringBuilder("{\"schema\":\"asterion.control.independent-voice-lifecycle/1\",\"ok\":")
            .append(passed == results.size()).append(",\"passed\":").append(passed)
            .append(",\"total\":").append(results.size())
            .append(",\"evidenceBoundary\":\"controlled Java host engine, capture and PCM sink; no ASR or physical acoustics\",\"cases\":[");
        for (int i = 0; i < results.size(); i++) {
            Result result = results.get(i);
            if (i > 0) json.append(',');
            json.append("{\"name\":").append(quote(result.name())).append(",\"passed\":").append(result.passed())
                .append(",\"detail\":").append(quote(result.detail())).append('}');
        }
        System.out.println(json.append("]}"));
        if (passed != results.size()) System.exit(1);
    }
}
