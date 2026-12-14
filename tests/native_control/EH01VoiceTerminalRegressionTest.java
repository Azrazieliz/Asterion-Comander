package com.asterion.control;

import java.util.concurrent.CountDownLatch;
import java.util.concurrent.TimeUnit;
import java.util.concurrent.atomic.AtomicBoolean;
import java.util.concurrent.atomic.AtomicInteger;
import java.util.concurrent.atomic.AtomicReference;

/** Controlled host engine/capture/sink only; no native speech or device claim. */
public final class EH01VoiceTerminalRegressionTest {
    private static void require(boolean value, String reason) {
        if (!value) throw new AssertionError(reason);
    }
    private static void await(CountDownLatch latch, String reason) throws Exception {
        require(latch.await(3, TimeUnit.SECONDS), reason);
    }
    static final class Engine implements NativeVoiceRuntime.Engine {
        final CountDownLatch input = new CountDownLatch(1), retired = new CountDownLatch(1);
        final AtomicInteger stops = new AtomicInteger(), closes = new AtomicInteger();
        final boolean empty;
        volatile boolean missingOpen;
        int read;
        Engine(boolean empty) { this.empty = empty; }
        public NativeVoiceRuntime.NativeId open(int rate, int channels, String language) {
            return missingOpen ? null : new NativeVoiceRuntime.NativeId(1, 1);
        }
        public void input(NativeVoiceRuntime.NativeId id, long firstSample, short[] pcm) { input.countDown(); }
        public NativeVoiceRuntime.Recognition finish(NativeVoiceRuntime.NativeId id, boolean truncated) {
            throw new AssertionError("Recognition was not requested");
        }
        public NativeVoiceRuntime.Format beginSpeech(NativeVoiceRuntime.NativeId id, String text, String language, String voice, boolean allowed) {
            return new NativeVoiceRuntime.Format(16000, 1);
        }
        public NativeVoiceRuntime.Chunk readSpeech(NativeVoiceRuntime.NativeId id, int maximum) {
            if (empty) return new NativeVoiceRuntime.Chunk(0, new short[0], 16000, 1, true);
            if (read++ == 0) return new NativeVoiceRuntime.Chunk(0, new short[160], 16000, 1, false);
            return new NativeVoiceRuntime.Chunk(160, new short[0], 16000, 1, true);
        }
        public void stop(NativeVoiceRuntime.NativeId id, String reason) { stops.incrementAndGet(); }
        public void close(NativeVoiceRuntime.NativeId id) { closes.incrementAndGet(); retired.countDown(); }
    }
    static final class Fixture implements AutoCloseable {
        final Engine engine;
        final AtomicReference<NativeVoiceRuntime> owner = new AtomicReference<>();
        final AtomicBoolean closeAtTerminal = new AtomicBoolean(), terminalBeforeCaptureStopped = new AtomicBoolean();
        final AtomicInteger captureStops = new AtomicInteger(), sinkOpens = new AtomicInteger(), activeNotifications = new AtomicInteger();
        final CountDownLatch terminal = new CountDownLatch(1), captureRetiring = new CountDownLatch(1), releaseCapture = new CountDownLatch(1);
        final AtomicBoolean blockCapture = new AtomicBoolean();
        final AtomicReference<NativeVoiceRuntime.Status> receipt = new AtomicReference<>();
        final NativeVoiceRuntime runtime;
        Fixture(boolean empty) { this(empty, Runnable::run); }
        Fixture(boolean empty, java.util.concurrent.Executor callbacks) {
            engine = new Engine(empty);
            runtime = new NativeVoiceRuntime(engine, new NativeVoiceRuntime.Dialogue() {
                public boolean submit(long epoch, String text, String language, Reply reply) { throw new AssertionError("Unexpected dialogue"); }
                public void cancel(long epoch) {}
            }, epoch -> {
                if (epoch > 0) captureStops.incrementAndGet();
                if (blockCapture.get()) {
                    captureRetiring.countDown();
                    try { await(releaseCapture, "Capture teardown was not released"); }
                    catch (InterruptedException stopped) { Thread.currentThread().interrupt(); throw new IllegalStateException(stopped); }
                    catch (Exception problem) { throw new IllegalStateException(problem); }
                }
            }, (rate, channels, maximum) -> {
                sinkOpens.incrementAndGet();
                return new NativeVoicePlayback.Sink() {
                    long presented;
                    public int write(short[] samples, int offset, int count) { presented += count; return count; }
                    public void play() {}
                    public long playedFrames() { return presented; }
                    public void pauseAndFlush() {}
                    public void close() {}
                };
            }, new NativeVoiceRuntime.Listener() {
                public void changed(NativeVoiceRuntime.Status status) {
                    if (status.epoch() == 0) return;
                    if (status.state() != NativeVoiceRuntime.State.STOPPED && status.state() != NativeVoiceRuntime.State.FAILED) {
                        activeNotifications.incrementAndGet(); return;
                    }
                    receipt.set(status);
                    if (closeAtTerminal.getAndSet(false)) {
                        if (captureStops.get() == 0) terminalBeforeCaptureStopped.set(true);
                        owner.get().close();
                    }
                    terminal.countDown();
                }
                public void recognized(long epoch, NativeVoiceRuntime.Recognition value) { throw new AssertionError("Unexpected recognition"); }
            }, callbacks);
            owner.set(runtime);
        }
        public void close() { releaseCapture.countDown(); runtime.close(); }
    }
    static void closeFromTerminalCallback() throws Exception {
        try (Fixture f = new Fixture(false)) {
            f.runtime.microphonePermission(true);
            long turn = f.runtime.beginInput(16000, 1, "en", NativeVoiceRuntime.Input.OWNER_MICROPHONE);
            require(f.runtime.captureStarted(turn), "Capture start rejected");
            require(f.runtime.input(turn, 0, new short[160]), "PCM admission rejected");
            await(f.engine.input, "Native input never executed");
            f.closeAtTerminal.set(true);
            f.runtime.stop();
            await(f.terminal, "No terminal callback");
            await(f.engine.retired, "Reentrant close lost native cancellation");
            require(f.engine.stops.get() == 1 && f.engine.closes.get() == 1, "Duplicate or missing retirement");
            require(f.captureStops.get() > 0 && !f.terminalBeforeCaptureStopped.get(), "Terminal callback preceded capture stop");
        }
    }
    static void emptySpeech(boolean empty) throws Exception {
        try (Fixture f = new Fixture(empty)) {
            f.runtime.speak("controlled development fixture", "en");
            await(f.terminal, "Synthesis never reached a terminal state");
            await(f.engine.retired, "Synthesis leaked native session");
            NativeVoiceRuntime.Status status = f.receipt.get();
            if (empty) {
                require(status.state() == NativeVoiceRuntime.State.FAILED && status.reason().contains("E_PROTOCOL"), "Empty PCM stream claimed completion: " + status);
                require(f.sinkOpens.get() == 0, "Empty stream opened a sink");
            } else {
                require(status.state() == NativeVoiceRuntime.State.STOPPED && "completed".equals(status.reason()), "Valid empty EOF rejected: " + status);
                require(f.runtime.playbackStatus().playedFrames() == 160, "Completion missing presented frames");
            }
        }
    }
    static void replacementDuringTeardown() throws Exception {
        try (Fixture f = new Fixture(false)) {
            f.runtime.microphonePermission(true);
            long turn = f.runtime.beginInput(16000, 1, "en", NativeVoiceRuntime.Input.OWNER_MICROPHONE);
            require(f.runtime.captureStarted(turn), "Capture start rejected");
            require(f.runtime.input(turn, 0, new short[160]), "PCM admission rejected");
            await(f.engine.input, "Native input never executed");
            f.blockCapture.set(true);
            AtomicReference<Throwable> failure = new AtomicReference<>();
            Thread stopper = new Thread(() -> { try { f.runtime.stop(); } catch (Throwable problem) { failure.set(problem); } });
            stopper.start();
            try {
                await(f.captureRetiring, "Capture stop not reached");
                boolean rejected = false;
                try { f.runtime.speak("replacement", "en"); } catch (IllegalStateException expected) { rejected = true; }
                require(rejected && f.runtime.status().epoch() == turn, "Replacement crossed in-progress teardown");
                f.runtime.microphonePermission(false);
                require(f.terminal.getCount() == 1, "Terminal notification preceded completed teardown");
            } finally { f.releaseCapture.countDown(); stopper.join(3000); }
            require(!stopper.isAlive() && failure.get() == null, "Retirement failed");
            await(f.terminal, "No final retirement notification");
            await(f.engine.retired, "Native cancellation missing");
            f.blockCapture.set(false);
            require(f.runtime.speak("replacement", "en") > turn, "Completed teardown blocked valid replacement");
        }
    }
    static void staleQueuedStatusDuringTeardown() throws Exception {
        java.util.concurrent.ConcurrentLinkedQueue<Runnable> callbacks = new java.util.concurrent.ConcurrentLinkedQueue<>();
        try (Fixture f = new Fixture(false, callbacks::add)) {
            f.runtime.microphonePermission(true);
            long turn = f.runtime.beginInput(16000, 1, "en", NativeVoiceRuntime.Input.OWNER_MICROPHONE);
            require(f.runtime.captureStarted(turn), "Capture start rejected");
            require(f.runtime.input(turn, 0, new short[160]), "PCM admission rejected");
            await(f.engine.input, "Native input never executed");
            f.blockCapture.set(true);
            AtomicReference<Throwable> failure = new AtomicReference<>();
            Thread stopper = new Thread(() -> { try { f.runtime.stop(); } catch (Throwable problem) { failure.set(problem); } });
            stopper.start();
            try {
                await(f.captureRetiring, "Capture stop not reached");
                require(!callbacks.isEmpty(), "No queued pre-stop status to challenge");
                for (Runnable action; (action = callbacks.poll()) != null;) action.run();
                require(f.activeNotifications.get() == 0, "Retiring capture published stale active status");
                require(f.terminal.getCount() == 1, "Terminal status preceded capture retirement");
            } finally { f.releaseCapture.countDown(); stopper.join(3000); }
            require(!stopper.isAlive() && failure.get() == null, "Retirement failed");
            for (Runnable action; (action = callbacks.poll()) != null;) action.run();
            await(f.terminal, "Final terminal status was lost");
            await(f.engine.retired, "Native cancellation missing");
            require(f.receipt.get().epoch() == turn && f.receipt.get().state() == NativeVoiceRuntime.State.STOPPED,
                    "Terminal status lost retired turn identity");
        }
    }
    static void missingSession() throws Exception {
        try (Fixture f = new Fixture(false)) {
            f.engine.missingOpen = true;
            f.runtime.speak("missing session", "en");
            await(f.terminal, "Null session left runtime processing indefinitely");
            require(f.receipt.get().state() == NativeVoiceRuntime.State.FAILED && f.receipt.get().reason().contains("E_PROTOCOL"), "Null session accepted");
            require(f.engine.closes.get() == 0 && f.sinkOpens.get() == 0, "Nonexistent native session consumed");
        }
    }
    public static void main(String[] args) throws Exception {
        if (args.length == 1 && args[0].equals("reentrant")) closeFromTerminalCallback();
        else if (args.length == 1 && args[0].equals("empty")) emptySpeech(true);
        else if (args.length == 1 && args[0].equals("queued")) staleQueuedStatusDuringTeardown();
        else { closeFromTerminalCallback(); emptySpeech(true); emptySpeech(false); replacementDuringTeardown(); missingSession(); staleQueuedStatusDuringTeardown(); }
        System.out.println("EH01 voice terminal regression: 6 host scenarios passed");
    }
}
