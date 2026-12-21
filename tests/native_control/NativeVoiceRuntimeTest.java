package com.asterion.control;

import java.util.ArrayDeque;
import java.util.ArrayList;
import java.util.List;
import java.util.Set;
import java.util.concurrent.ConcurrentHashMap;
import java.util.concurrent.CountDownLatch;
import java.util.concurrent.Executor;
import java.util.concurrent.TimeUnit;
import java.util.concurrent.atomic.AtomicInteger;
import java.util.function.BooleanSupplier;

/** Host execution: real timed PCM buffers and controlled engine/dialogue doubles.
 * It tests neither acoustic recognition nor intelligibility nor Android hardware.
 */
public final class NativeVoiceRuntimeTest {
    private static int checks;
    private static void require(boolean value, String message) {
        checks++; if (!value) throw new AssertionError(message);
    }
    private static void until(BooleanSupplier condition, String reason) throws Exception {
        long limit = System.nanoTime() + TimeUnit.SECONDS.toNanos(3);
        while (!condition.getAsBoolean() && System.nanoTime() < limit) Thread.sleep(2);
        require(condition.getAsBoolean(), reason);
    }
    static final class TimedSink implements NativeVoicePlayback.Sink {
        final ArrayDeque<Short> buffer = new ArrayDeque<>();
        final int channels;
        final Thread clock;
        long frames, nonzero;
        boolean playing, closed;
        int flushes;
        TimedSink(int channels) {
            this.channels = channels;
            clock = new Thread(() -> {
                try {
                    while (true) {
                        Thread.sleep(5);
                        synchronized (this) {
                            if (closed) return;
                            if (!playing) continue;
                            int take = Math.min(80, buffer.size() / channels);
                            for (int i = 0; i < take * channels; i++) if (buffer.removeFirst() != 0) nonzero++;
                            frames += take;
                        }
                    }
                } catch (InterruptedException stopped) { Thread.currentThread().interrupt(); }
            }, "controlled-PCM-device-clock");
            clock.setDaemon(true); clock.start();
        }
        @Override public synchronized int write(short[] samples, int offset, int count) {
            if (closed) throw new IllegalStateException("write after close");
            int accepted = Math.min(count, 240 * channels);
            for (int i = offset; i < offset + accepted; i++) buffer.addLast(samples[i]);
            return accepted;
        }
        @Override public synchronized void play() { if (closed) throw new IllegalStateException(); playing = true; }
        @Override public synchronized long playedFrames() { return frames; }
        @Override public synchronized void pauseAndFlush() { playing = false; buffer.clear(); flushes++; }
        @Override public synchronized void close() { pauseAndFlush(); closed = true; }
        synchronized long presented() { return nonzero; }
        synchronized boolean empty() { return buffer.isEmpty(); }
    }
    static final class Device implements NativeVoicePlayback.Factory {
        final List<TimedSink> sinks = new ArrayList<>();
        @Override public synchronized TimedSink open(int rate, int channels, int limit) {
            TimedSink sink = new TimedSink(channels); sinks.add(sink); return sink;
        }
        synchronized TimedSink last() { return sinks.isEmpty() ? null : sinks.get(sinks.size() - 1); }
    }
    static short[] tone(int samples) {
        short[] pcm = new short[samples];
        for (int i = 0; i < samples; i++) pcm[i] = (short) (12000 * Math.sin(i * 0.13));
        return pcm;
    }
    static void playbackStopsAndDrains() throws Exception {
        Device device = new Device(); AtomicInteger completed = new AtomicInteger(), failures = new AtomicInteger();
        NativeVoicePlayback.Listener events = new NativeVoicePlayback.Listener() {
            public void firstAudio(long e, long t) {}
            public void drained(long e) { completed.incrementAndGet(); }
            public void failed(long e, String r) { failures.incrementAndGet(); }
        };
        try (NativeVoicePlayback playback = new NativeVoicePlayback(device, events, 500)) {
            long first = playback.begin(16000, 1);
            require(playback.offer(first, tone(8001)) == NativeVoicePlayback.Offer.BACKPRESSURE, "Oversize queue accepted");
            require(playback.snapshot().acceptedFrames() == 0, "Backpressure partially accepted audio");
            require(playback.offer(first, tone(6400)) == NativeVoicePlayback.Offer.ACCEPTED, "First PCM rejected");
            playback.finish(first);
            until(() -> playback.snapshot().playedFrames() >= 320, "Timed PCM did not present");
            long start = System.nanoTime();
            require(playback.stop(first), "Stop rejected active stream");
            long stopMicros = (System.nanoTime() - start) / 1000;
            TimedSink retired = device.last(); long before = retired.presented();
            Thread.sleep(60);
            require(before > 0 && retired.presented() == before && retired.empty(), "PCM continued after Stop");
            require(playback.snapshot().droppedFrames() > 0, "Stop did not discard unplayed frames");
            require(playback.snapshot().state().equals("stopped"), "Stop failed to become terminal");
            require(playback.offer(first, tone(320)) == NativeVoicePlayback.Offer.STALE, "Stale generation resumed output");
            require(completed.get() == 0, "Interrupted output reported drained");
            long next = playback.begin(16000, 1);
            require(!playback.stop(first), "Stale Stop affected replacement");
            require(playback.offer(next, tone(1600)) == NativeVoicePlayback.Offer.ACCEPTED, "Restart rejected PCM");
            playback.finish(next);
            until(() -> completed.get() == 1, "Playback completion did not wait for drain");
            require(playback.snapshot().playedFrames() == 1600 && playback.snapshot().droppedFrames() == 0, "Drain lost PCM");
            require(playback.snapshot().firstAudioNanos() > 0, "Actual playback clock did not mark first audio");
            require(failures.get() == 0, "Unexpected playback failure");
            System.out.println("timed_pcm_stop_micros=" + stopMicros + "; physical_device=false");
        }
    }
    static void stalledOutputNeverClaimsDrain() throws Exception {
        for (boolean acceptsWrites : new boolean[]{true, false}) {
            CountDownLatch failed = new CountDownLatch(1);
            AtomicInteger flushes = new AtomicInteger(), closes = new AtomicInteger(), drains = new AtomicInteger();
            NativeVoicePlayback.Factory factory = (rate, channels, maximum) -> new NativeVoicePlayback.Sink() {
                public int write(short[] pcm, int offset, int count) { return acceptsWrites ? count : 0; }
                public void play() {}
                public long playedFrames() { return 0; }
                public void pauseAndFlush() { flushes.incrementAndGet(); }
                public void close() { closes.incrementAndGet(); }
            };
            try (NativeVoicePlayback playback = new NativeVoicePlayback(factory, new NativeVoicePlayback.Listener() {
                public void firstAudio(long e, long t) { throw new AssertionError("Invented first audio on stalled output"); }
                public void drained(long e) { drains.incrementAndGet(); }
                public void failed(long e, String r) { failed.countDown(); }
            }, 200)) {
                long turn = playback.begin(16000, 1);
                require(playback.offer(turn, tone(320)) == NativeVoicePlayback.Offer.ACCEPTED, "Missing test PCM");
                playback.finish(turn);
                require(failed.await(4, TimeUnit.SECONDS), "Stalled device never failed; acceptsWrites=" + acceptsWrites);
                NativeVoicePlayback.Snapshot state = playback.snapshot();
                require(state.state().equals("failed") && state.failure().contains("Timeout")
                    && state.playedFrames() == 0 && state.writtenFrames() == (acceptsWrites ? 320 : 0)
                    && state.droppedFrames() == 320 && state.firstAudioNanos() == 0,
                    "Stalled output lost accounting or invented delivery");
                require(flushes.get() == 1 && closes.get() == 1 && drains.get() == 0, "Stalled output teardown missing");
            }
        }
    }

    static void lateOpenCannotPlay() throws Exception {
        CountDownLatch opening = new CountDownLatch(1), release = new CountDownLatch(1);
        Device device = new Device();
        NativeVoicePlayback.Factory factory = (rate, channels, maximum) -> {
            opening.countDown(); if (!release.await(3, TimeUnit.SECONDS)) throw new IllegalStateException("opening timeout");
            return device.open(rate, channels, maximum);
        };
        try (NativeVoicePlayback playback = new NativeVoicePlayback(factory, new NativeVoicePlayback.Listener() {
            public void firstAudio(long e, long t) { throw new AssertionError("Retired opening played"); }
            public void drained(long e) { throw new AssertionError("Retired opening drained"); }
            public void failed(long e, String r) { throw new AssertionError(r); }
        }, 500)) {
            long epoch = playback.begin(16000, 1); playback.offer(epoch, tone(320));
            require(opening.await(3, TimeUnit.SECONDS), "Device open was never scheduled");
            require(playback.stop(epoch), "Stop blocked on device opening");
            release.countDown();
            until(() -> device.last() != null && device.last().closed, "Late device was not closed");
            require(device.last().presented() == 0, "Late opening produced output");
        } finally { release.countDown(); }
    }
    static void failedDeviceStopCannotClaimSuccess() throws Exception {
        AtomicInteger opened = new AtomicInteger();
        NativeVoicePlayback.Factory broken = (rate, channels, maximum) -> {
            opened.incrementAndGet();
            return new NativeVoicePlayback.Sink() {
                public int write(short[] pcm, int offset, int count) { return count; }
                public void play() {}
                public long playedFrames() { return 0; }
                public void pauseAndFlush() { throw new IllegalStateException("controlled stop failure"); }
                public void close() { throw new IllegalStateException("controlled close failure"); }
            };
        };
        try (NativeVoicePlayback playback = new NativeVoicePlayback(broken, new NativeVoicePlayback.Listener() {
            public void firstAudio(long e, long t) {}
            public void drained(long e) { throw new AssertionError("Broken device claimed drain"); }
            public void failed(long e, String r) {}
        }, 500)) {
            long turn = playback.begin(16000, 1); playback.offer(turn, tone(320));
            until(() -> playback.snapshot().writtenFrames() == 320, "Broken sink fixture never accepted PCM");
            playback.stop(turn);
            require(playback.snapshot().state().equals("failed"), "Failed physical stop reported stopped");
            boolean rejected = false;
            try { playback.begin(16000, 1); } catch (IllegalStateException expected) { rejected = true; }
            require(rejected && opened.get() == 1, "Uncertain output was replaced with another speaker");
        }
    }
    static final class MainQueue implements Executor {
        final ArrayDeque<Runnable> tasks = new ArrayDeque<>();
        public synchronized void execute(Runnable task) { tasks.addLast(task); }
        void flush() { while (true) { Runnable task; synchronized (this) { task = tasks.pollFirst(); } if (task == null) return; task.run(); } }
        synchronized int size() { return tasks.size(); }
    }
    static final class FakeEngine implements NativeVoiceRuntime.Engine {
        final AtomicInteger opened = new AtomicInteger(), inputs = new AtomicInteger(), finishes = new AtomicInteger();
        final AtomicInteger spoken = new AtomicInteger(), inputSamples = new AtomicInteger(), afterEof = new AtomicInteger();
        volatile int samplesAtFinish;
        final Set<Long> stopped = ConcurrentHashMap.newKeySet();
        final Set<Long> closed = ConcurrentHashMap.newKeySet();
        volatile NativeVoiceRuntime.Recognition recognition = new NativeVoiceRuntime.Recognition(null, "en", false, false, "acoustic_decoder_not_acquired");
        volatile boolean blockRead;
        volatile boolean readBlocked;
        volatile CountDownLatch openRelease;
        volatile String outputFault = "";
        volatile int outputChannels = 1;
        volatile short[] lastChunkPcm;
        int output;
        public NativeVoiceRuntime.NativeId open(int rate, int channels, String language) throws Exception {
            int id = opened.incrementAndGet();
            if (openRelease != null && !openRelease.await(3, TimeUnit.SECONDS)) throw new IllegalStateException("controlled opening timeout");
            return new NativeVoiceRuntime.NativeId(id, id);
        }
        public void input(NativeVoiceRuntime.NativeId id, long firstSample, short[] pcm) {
            if (finishes.get() > 0) afterEof.incrementAndGet();
            inputs.incrementAndGet(); inputSamples.addAndGet(pcm.length);
        }
        public NativeVoiceRuntime.Recognition finish(NativeVoiceRuntime.NativeId id, boolean truncated) {
            samplesAtFinish = inputSamples.get(); finishes.incrementAndGet(); return recognition;
        }
        public NativeVoiceRuntime.Format beginSpeech(NativeVoiceRuntime.NativeId id, String text, String language, String voice, boolean allowed) {
            spoken.incrementAndGet(); output = 0; return new NativeVoiceRuntime.Format(16000, outputChannels);
        }
        public NativeVoiceRuntime.Chunk readSpeech(NativeVoiceRuntime.NativeId id, int maximum) throws Exception {
            if (blockRead) {
                readBlocked = true;
                long end = System.nanoTime() + TimeUnit.SECONDS.toNanos(3);
                while (!stopped.contains(id.handle()) && System.nanoTime() < end) Thread.sleep(2);
                if (!stopped.contains(id.handle())) throw new AssertionError("Cancellation queued behind blocked synthesis");
                throw new IllegalStateException("cancelled");
            }
            long firstSample = (long) output * maximum / outputChannels;
            short[] pcm = tone(maximum);
            int rate = 16000;
            if (output == 1) {
                switch (outputFault) {
                    case "duplicate": firstSample = 0; break;
                    case "gap": firstSample += maximum; break;
                    case "negative": firstSample = -1; break;
                    case "format": rate = 8000; break;
                    case "misaligned": pcm = tone(maximum - 1); break;
                    case "oversize": pcm = tone(maximum + 1); break;
                    case "empty": pcm = new short[0]; break;
                    case "missing_pcm": pcm = null; break;
                    default: break;
                }
            }
            lastChunkPcm = pcm;
            return new NativeVoiceRuntime.Chunk(firstSample, pcm, rate, outputChannels, ++output == 50);
        }
        public void stop(NativeVoiceRuntime.NativeId id, String reason) { stopped.add(id.handle()); }
        public void close(NativeVoiceRuntime.NativeId id) { closed.add(id.handle()); }
    }
    static final class FakeDialogue implements NativeVoiceRuntime.Dialogue {
        int submitted; long epoch; Reply reply; boolean throwSubmit;
        public boolean submit(long turn, String text, String language, Reply callback) {
            if (throwSubmit) throw new IllegalStateException("controlled dialogue dispatch failure");
            submitted++; epoch = turn; reply = callback; return true;
        }
        public void cancel(long turn) { if (turn == epoch) epoch = 0; }
    }
    static final class Fixture implements AutoCloseable {
        final FakeEngine engine = new FakeEngine();
        final FakeDialogue dialogue = new FakeDialogue();
        final MainQueue main = new MainQueue();
        final Device device = new Device();
        final Set<Long> captureStopped = ConcurrentHashMap.newKeySet();
        final List<NativeVoiceRuntime.Status> statuses = new ArrayList<>();
        final List<NativeVoiceRuntime.Recognition> recognitions = new ArrayList<>();
        final NativeVoiceRuntime runtime = new NativeVoiceRuntime(engine, dialogue, captureStopped::add, device,
            new NativeVoiceRuntime.Listener() {
                public void changed(NativeVoiceRuntime.Status s) { statuses.add(s); }
                public void recognized(long e, NativeVoiceRuntime.Recognition r) { recognitions.add(r); }
            }, main);
        public void close() { runtime.close(); main.flush(); }
    }
    static void permissionAndMissingRecognition() throws Exception {
        try (Fixture f = new Fixture()) {
            long denied = f.runtime.beginInput(16000, 1, "en", NativeVoiceRuntime.Input.OWNER_MICROPHONE);
            require(f.runtime.status().state() == NativeVoiceRuntime.State.FAILED && f.engine.opened.get() == 0, "Denied capture opened native work");
            f.runtime.microphonePermission(true);
            require(!f.runtime.status().microphoneActive(), "Grant started microphone");
            long pending = f.runtime.beginInput(16000, 1, "fr", NativeVoiceRuntime.Input.OWNER_MICROPHONE);
            f.runtime.microphoneMuted(true);
            require(!f.runtime.captureStarted(pending) && f.captureStopped.contains(pending), "Mute allowed pending capture to start");
            f.runtime.microphoneMuted(false);
            long active = f.runtime.beginInput(16000, 1, "fr", NativeVoiceRuntime.Input.OWNER_MICROPHONE);
            require(!f.runtime.input(active, 0, tone(320)), "PCM admitted before actual capture started");
            until(() -> f.runtime.captureReady(active), "Native microphone admission did not finish");
            require(f.runtime.captureStarted(active), "Observed microphone start rejected");
            f.runtime.microphonePermission(false);
            require(!f.runtime.status().microphoneActive() && !f.runtime.input(active, 0, tone(320)), "Permission revocation kept input alive");
            long recorded = f.runtime.beginInput(16000, 1, "en", NativeVoiceRuntime.Input.AUTHORIZED_RECORDING);
            require(!f.runtime.captureStarted(recorded), "Recorded input masqueraded as microphone");
            require(f.runtime.input(recorded, 0, new short[320]), "Silence PCM not admitted");
            require(f.runtime.finishInput(recorded, false), "Recorded EOF rejected");
            until(() -> f.engine.finishes.get() == 1, "Recorded input did not finish");
            until(() -> { f.main.flush(); return f.recognitions.size() == 1; }, "No recognition result scheduled");
            require(f.dialogue.submitted == 0 && f.recognitions.size() == 1, "Missing decoder fabricated a dialogue turn");
            require(f.runtime.status().reason().equals("acoustic_decoder_not_acquired"), "Missing decoder status obscured");
            require(f.recognitions.get(0).transcript() == null, "Missing decoder fabricated text");
            require(denied != pending && pending != active && active != recorded, "Repeated starts reused a fence");
        }
    }
    static void scheduledDialogueAndLateReplyAreFenced() throws Exception {
        try (Fixture f = new Fixture()) {
            f.engine.recognition = new NativeVoiceRuntime.Recognition("controlled transcript", "en", true, true, "host_double");
            long turn = f.runtime.beginInput(16000, 1, "en", NativeVoiceRuntime.Input.AUTHORIZED_RECORDING);
            f.main.flush();
            f.runtime.finishInput(turn, false);
            until(() -> f.engine.finishes.get() == 1, "Dialogue fixture did not finish input");
            until(() -> f.main.size() >= 2, "Dialogue was not pending on the main executor");
            f.runtime.stop(); f.main.flush();
            require(f.dialogue.submitted == 0, "Queued dialogue submitted after Stop");
            long next = f.runtime.beginInput(16000, 1, "en", NativeVoiceRuntime.Input.AUTHORIZED_RECORDING);
            f.runtime.finishInput(next, false);
            until(() -> f.engine.finishes.get() == 2, "Replacement input did not finish");
            until(() -> { f.main.flush(); return f.dialogue.submitted == 1; }, "Replacement dialogue not dispatched");
            require(f.dialogue.submitted == 1 && f.dialogue.reply != null, "Canonical dialogue bridge was not called");
            NativeVoiceRuntime.Dialogue.Reply stale = f.dialogue.reply;
            f.runtime.stop();
            long replacement = f.runtime.beginInput(16000, 1, "fr", NativeVoiceRuntime.Input.AUTHORIZED_RECORDING);
            stale.complete("late controlled reply"); f.main.flush(); Thread.sleep(20);
            require(f.runtime.status().epoch() == replacement && f.device.last() == null, "Late dialogue reply began synthesis");
            require(f.runtime.status().language().equals("fr"), "Stale callback changed replacement language");
        }
    }
    static void playbackInterruptionAndNativeCancellation() throws Exception {
        try (Fixture f = new Fixture()) {
            f.runtime.selectVoice("asterion.experimental.formant", true);
            f.runtime.microphonePermission(true);
            long turn = f.runtime.speak("controlled synthesis fixture", "en");
            until(() -> f.runtime.status().state() == NativeVoiceRuntime.State.SPEAKING, "Native fixture did not reach actual timed playback");
            require(!f.runtime.ownerInterruption(turn, true, false), "Speaker echo was admitted as owner interruption");
            require(!f.runtime.ownerInterruption(turn, false, true), "Unknown speaker was admitted as owner");
            require(f.runtime.ownerInterruption(turn, true, true), "Confirmed controlled interruption rejected");
            long presented = f.device.last().presented(); Thread.sleep(50);
            require(f.device.last().presented() == presented && f.device.last().empty(), "Interruption left queued PCM audible");
            require(f.runtime.status().state() == NativeVoiceRuntime.State.INTERRUPTED, "Interruption state missing");
            until(() -> !f.engine.stopped.isEmpty(), "Native generation was not cancelled");
            require(!f.runtime.status().microphoneActive(), "Interruption silently restarted microphone");
            f.engine.blockRead = true;
            f.runtime.speak("blocked read", "fr");
            until(() -> f.engine.readBlocked, "Native read fixture did not block");
            f.runtime.audioDeviceChanged();
            until(() -> f.engine.closed.size() >= 2, "Device change could not cancel in-flight generation");
            require(f.runtime.status().reason().equals("audio_device_changed"), "Late failure replaced device interruption");
        }
    }
    static void callbackFailureAndDuplicateReply() throws Exception {
        try (Fixture f = new Fixture()) {
            f.engine.recognition = new NativeVoiceRuntime.Recognition("controlled", "fr", true, true, "host_double");
            f.dialogue.throwSubmit = true;
            long turn = f.runtime.beginInput(16000, 1, "fr", NativeVoiceRuntime.Input.AUTHORIZED_RECORDING);
            f.runtime.finishInput(turn, false);
            until(() -> { f.main.flush(); return f.runtime.status().state() == NativeVoiceRuntime.State.FAILED; }, "Thrown dialogue submission left processing live");
            until(() -> f.engine.closed.size() == 1, "Thrown dialogue submission leaked native session");
            require(f.runtime.status().reason().equals("dialogue_dispatch_failed"), "Submission failure reason lost");
        }
        try (Fixture f = new Fixture()) {
            f.engine.recognition = new NativeVoiceRuntime.Recognition("controlled", "fr", true, true, "host_double");
            f.runtime.selectVoice("asterion.experimental.formant", true);
            f.engine.blockRead = true;
            long turn = f.runtime.beginInput(16000, 1, "fr", NativeVoiceRuntime.Input.AUTHORIZED_RECORDING);
            f.runtime.finishInput(turn, false);
            until(() -> { f.main.flush(); return f.dialogue.reply != null; }, "Reply fixture was not submitted");
            f.dialogue.reply.complete("first"); f.dialogue.reply.complete("duplicate"); f.dialogue.reply.failed("late_failure");
            until(() -> f.engine.readBlocked, "Accepted reply never began generation");
            require(f.engine.spoken.get() == 1 && f.runtime.status().state() == NativeVoiceRuntime.State.PROCESSING,
                "Repeated reply changed the first accepted response");
            f.runtime.stop();
        }
    }
    static void acceptedPcmCannotFollowEof() throws Exception {
        try (Fixture f = new Fixture()) {
            long turn = f.runtime.beginInput(16000, 1, "en", NativeVoiceRuntime.Input.AUTHORIZED_RECORDING);
            AtomicInteger accepted = new AtomicInteger(); CountDownLatch first = new CountDownLatch(1);
            Thread producer = new Thread(() -> {
                for (int i = 0; i < 250; i++) {
                    if (!f.runtime.input(turn, i * 320L, tone(320))) break;
                    accepted.incrementAndGet(); first.countDown();
                }
            });
            producer.start(); require(first.await(3, TimeUnit.SECONDS), "Concurrent producer never admitted input");
            f.runtime.finishInput(turn, false); producer.join(3000);
            until(() -> f.engine.finishes.get() == 1, "Concurrent EOF did not execute");
            require(!producer.isAlive() && f.engine.afterEof.get() == 0
                && f.engine.samplesAtFinish == accepted.get() * 320, "EOF overtook accepted PCM");
        }
    }
    static void closeDuringNativeOpen() throws Exception {
        try (Fixture f = new Fixture()) {
            CountDownLatch release = new CountDownLatch(1); f.engine.openRelease = release;
            long old = f.runtime.beginInput(16000, 1, "en", NativeVoiceRuntime.Input.AUTHORIZED_RECORDING);
            until(() -> f.engine.opened.get() == 1, "Native opening fixture did not begin");
            long replacement = f.runtime.beginInput(16000, 1, "fr", NativeVoiceRuntime.Input.AUTHORIZED_RECORDING);
            f.runtime.close(); release.countDown();
            until(() -> f.engine.closed.size() == 1, "Late native open leaked after runtime close");
            require(f.engine.opened.get() == 1 && f.device.last() == null, "Queued replacement reopened closed runtime");
            require(!f.runtime.input(old, 0, tone(320)) && !f.runtime.input(replacement, 0, tone(320)), "Closed runtime admitted stale input");
            boolean rejected = false;
            try { f.runtime.speak("closed", "en"); } catch (IllegalStateException expected) { rejected = true; }
            require(rejected, "Closed runtime was reopened");
        }
    }
    static void unknownCaptureStopRemainsVisible() throws Exception {
        FakeEngine engine = new FakeEngine(); MainQueue main = new MainQueue(); Device device = new Device();
        NativeVoiceRuntime runtime = new NativeVoiceRuntime(engine, new FakeDialogue(), e -> {
            throw new IllegalStateException("controlled capture stop failure");
        }, device, new NativeVoiceRuntime.Listener() {
            public void changed(NativeVoiceRuntime.Status status) {}
            public void recognized(long e, NativeVoiceRuntime.Recognition result) {}
        }, main);
        try {
            runtime.microphonePermission(true);
            long turn = runtime.beginInput(16000, 1, "en", NativeVoiceRuntime.Input.OWNER_MICROPHONE);
            until(() -> runtime.captureReady(turn), "Capture uncertainty fixture native admission did not finish");
            require(runtime.captureStarted(turn), "Capture uncertainty fixture never started");
            runtime.microphonePermission(false);
            require(runtime.status().state() == NativeVoiceRuntime.State.FAILED && runtime.status().microphoneStateUncertain(),
                "Failed capture stop reported known inactivity");
            boolean rejected = false;
            try { runtime.beginInput(16000, 1, "fr", NativeVoiceRuntime.Input.AUTHORIZED_RECORDING); }
            catch (IllegalStateException expected) { rejected = true; }
            require(rejected, "Unknown microphone state admitted another session");
        } finally { runtime.close(); main.flush(); }
    }
    static void outputClockAndFormatAreVerifiedBeforePlayback() throws Exception {
        for (String fault : new String[]{"duplicate", "gap", "negative", "format", "misaligned", "oversize", "empty", "missing_pcm"}) {
            try (Fixture f = new Fixture()) {
                f.engine.outputFault = fault;
                if (fault.equals("misaligned")) f.engine.outputChannels = 2;
                f.runtime.selectVoice("asterion.experimental.formant", true);
                f.runtime.speak("controlled protocol negative", "en");
                until(() -> f.runtime.status().state() == NativeVoiceRuntime.State.FAILED, "Invalid chunk was not rejected: " + fault);
                until(() -> f.engine.closed.size() == 1, "Invalid chunk leaked native session: " + fault);
                require(f.runtime.status().reason().contains("E_PROTOCOL"), "Invalid chunk lost protocol failure: " + fault);
                require(f.runtime.playbackStatus().acceptedFrames() == 320 / f.engine.outputChannels,
                    "Invalid chunk entered playback: " + fault);
                short[] rejected = f.engine.lastChunkPcm;
                boolean cleared = true;
                if (rejected != null) for (short sample : rejected) if (sample != 0) { cleared = false; break; }
                require(cleared, "Rejected PCM was not cleared: " + fault);
            }
        }
        NativeVoiceRuntime.Format stereo = new NativeVoiceRuntime.Format(16000, 2);
        long next = NativeVoiceRuntime.validateChunk(new NativeVoiceRuntime.Chunk(7, new short[4], 16000, 2, false), stereo, 7, 4);
        require(next == 9, "Output clock counted interleaved samples instead of per-channel frames");
        boolean overflowRejected = false;
        try {
            NativeVoiceRuntime.validateChunk(new NativeVoiceRuntime.Chunk(Long.MAX_VALUE - 1, new short[2], 16000, 1, true),
                new NativeVoiceRuntime.Format(16000, 1), Long.MAX_VALUE - 1, 2);
        } catch (IllegalStateException expected) { overflowRejected = expected.getMessage().contains("clock overflow"); }
        require(overflowRejected, "Output sample clock overflow was accepted");
        long finalClock = NativeVoiceRuntime.validateChunk(new NativeVoiceRuntime.Chunk(320, new short[0], 16000, 1, true),
            new NativeVoiceRuntime.Format(16000, 1), 320, 320);
        require(finalClock == 320, "Empty terminal chunk changed the final sample clock");
    }
    public static void main(String[] args) throws Exception {
        playbackStopsAndDrains();
        stalledOutputNeverClaimsDrain();
        lateOpenCannotPlay();
        failedDeviceStopCannotClaimSuccess();
        permissionAndMissingRecognition();
        scheduledDialogueAndLateReplyAreFenced();
        playbackInterruptionAndNativeCancellation();
        callbackFailureAndDuplicateReply();
        acceptedPcmCannotFollowEof();
        closeDuringNativeOpen();
        unknownCaptureStopRemainsVisible();
        outputClockAndFormatAreVerifiedBeforePlayback();
        System.out.println("PASS native_voice_host checks=" + checks + "; engine=controlled_double; playback=timed_PCM_sink; Android=false");
    }
}
