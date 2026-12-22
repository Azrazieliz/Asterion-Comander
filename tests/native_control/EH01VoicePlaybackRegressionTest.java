package com.asterion.control;

import java.util.concurrent.CountDownLatch;
import java.util.concurrent.TimeUnit;
import java.util.concurrent.atomic.AtomicInteger;
import java.util.concurrent.atomic.AtomicLong;
import java.util.concurrent.atomic.AtomicReference;

/** Host-only adversarial ownership regression; no physical audio or native intelligence claims. */
public final class EH01VoicePlaybackRegressionTest {
    private static void require(boolean value, String reason) {
        if (!value) throw new AssertionError(reason);
    }
    private static void await(CountDownLatch latch, String reason) throws Exception {
        require(latch.await(3, TimeUnit.SECONDS), reason);
    }
    private static void run(boolean failFlush, boolean failClose) throws Exception {
        CountDownLatch opening = new CountDownLatch(1), release = new CountDownLatch(1);
        CountDownLatch replacement = new CountDownLatch(1), failed = new CountDownLatch(1);
        AtomicInteger opens = new AtomicInteger(), flushes = new AtomicInteger(), closes = new AtomicInteger();
        AtomicLong failedEpoch = new AtomicLong(-1);
        AtomicReference<String> reason = new AtomicReference<>("");
        NativeVoicePlayback.Factory factory = (rate, channels, maximum) -> {
            int number = opens.incrementAndGet();
            if (number == 1) {
                opening.countDown();
                await(release, "Opening was not released");
            } else replacement.countDown();
            return new NativeVoicePlayback.Sink() {
                public int write(short[] samples, int offset, int count) {
                    if (number == 1) throw new AssertionError("Retired sink received PCM");
                    return 0;
                }
                public void play() { throw new AssertionError("Unexpected playback"); }
                public long playedFrames() { return 0; }
                public void pauseAndFlush() throws Exception {
                    if (number == 1) { flushes.incrementAndGet(); if (failFlush) throw new Exception("test flush"); }
                }
                public void close() throws Exception {
                    if (number == 1) { closes.incrementAndGet(); if (failClose) throw new Exception("test close"); }
                }
            };
        };
        try (NativeVoicePlayback playback = new NativeVoicePlayback(factory, new NativeVoicePlayback.Listener() {
            public void firstAudio(long epoch, long time) { throw new AssertionError("Unexpected audio"); }
            public void drained(long epoch) { throw new AssertionError("Unexpected drain"); }
            public void failed(long epoch, String problem) { failedEpoch.set(epoch); reason.set(problem); failed.countDown(); }
        }, 500)) {
            long first = playback.begin(16000, 1);
            require(playback.offer(first, new short[160]) == NativeVoicePlayback.Offer.ACCEPTED, "Initial offer");
            await(opening, "Sink did not start opening");
            require(playback.stop(first), "Stop during open");
            long next = playback.begin(16000, 1);
            require(playback.offer(next, new short[160]) == NativeVoicePlayback.Offer.ACCEPTED, "Replacement offer");
            release.countDown();
            if (failFlush || failClose) {
                await(failed, "Retired sink teardown failure was hidden");
                require(failedEpoch.get() == next, "Failure was not attributed to the blocked replacement");
                require(reason.get().startsWith("late_playback_"), "No explicit late teardown failure");
                require(opens.get() == 1, "Replacement device opened despite unresolved ownership");
                NativeVoicePlayback.Snapshot state = playback.snapshot();
                require(state.state().equals("failed") && state.droppedFrames() == 160, "Replacement was not retired");
                require(playback.offer(next, new short[1]) == NativeVoicePlayback.Offer.STALE, "Failed generation accepted PCM");
                boolean rejected = false;
                try { playback.begin(16000, 1); } catch (IllegalStateException expected) { rejected = true; }
                require(rejected, "Unverified device ownership permitted restart");
            } else {
                await(replacement, "Clean late teardown blocked legitimate replacement");
                require(playback.stop(next), "Replacement could not stop");
            }
            require(flushes.get() == 1 && closes.get() == 1, "Late device teardown was not attempted exactly once");
        } finally { release.countDown(); }
    }
    public static void main(String[] args) throws Exception {
        run(false, false);
        run(true, false);
        run(false, true);
        run(true, true);
        System.out.println("EH01 voice playback: 4 host-only ownership scenarios passed");
    }
}
