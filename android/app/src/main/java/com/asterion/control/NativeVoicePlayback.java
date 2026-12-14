package com.asterion.control;

import java.util.ArrayDeque;
import java.util.Arrays;

/**
 * Bounded PCM playback. Generation and audio-device ownership are independent.
 * No speech recognizer or synthesizer lives here. All device writes run on the
 * dedicated worker and must be nonblocking; Stop pauses and flushes the actual
 * sink before returning, not just its UI state. There is no retained audio.
 */
public final class NativeVoicePlayback implements AutoCloseable {
    public interface Sink extends AutoCloseable {
        /** Nonblocking interleaved PCM16 write; return accepted sample count. */
        int write(short[] samples, int offset, int count) throws Exception;
        void play() throws Exception;
        /** Frames actually presented since this sink was opened, not enqueued. */
        long playedFrames() throws Exception;
        /** Must stop presentation and discard all accepted but unplayed audio. */
        void pauseAndFlush() throws Exception;
        @Override void close() throws Exception;
    }
    public interface Factory {
        Sink open(int sampleRate, int channels, int maximumBufferedFrames) throws Exception;
    }
    public interface Listener {
        void firstAudio(long epoch, long firstAudioNanos);
        void drained(long epoch);
        void failed(long epoch, String reason);
    }
    public enum Offer { ACCEPTED, BACKPRESSURE, STALE, FINISHED }
    public record Snapshot(long epoch, String state, long acceptedFrames, long writtenFrames,
                           long playedFrames, long droppedFrames, long firstAudioNanos,
                           long stopNanos, String failure) {}
    private final Object gate = new Object();
    private final Factory factory;
    private final Listener listener;
    private final Thread worker;
    private final int maximumBufferedMillis;
    private final ArrayDeque<short[]> queue = new ArrayDeque<>();
    private long epoch;
    private int sampleRate, channels, maximumBufferedFrames, offset;
    private short[] current;
    private Sink sink;
    private boolean closed, finished, playing;
    private String state = "stopped", failure = "";
    private long accepted, written, played, dropped, firstAudioNanos, stopNanos;

    public NativeVoicePlayback(Factory factory, Listener listener, int maximumBufferedMillis) {
        if (factory == null || listener == null) throw new NullPointerException();
        if (maximumBufferedMillis < 20 || maximumBufferedMillis > 2000)
            throw new IllegalArgumentException("PCM buffer must be between 20 and 2000 milliseconds");
        this.factory = factory;
        this.listener = listener;
        this.maximumBufferedMillis = maximumBufferedMillis;
        worker = new Thread(this::run, "control-native-pcm");
        worker.setDaemon(true);
        worker.start();
    }

    /** Opens a new generation fence; device creation remains off the caller thread. */
    public long begin(int sampleRate, int channels) {
        if (sampleRate < 8000 || sampleRate > 96000 || (channels != 1 && channels != 2))
            throw new IllegalArgumentException("Unsupported PCM format");
        synchronized (gate) {
            if (closed) throw new IllegalStateException("Playback closed");
            retire("replaced");
            if (!failure.isEmpty()) throw new IllegalStateException("Playback requires device recovery:" + failure);
            epoch++;
            this.sampleRate = sampleRate;
            this.channels = channels;
            maximumBufferedFrames = Math.toIntExact((long) sampleRate * maximumBufferedMillis / 1000);
            accepted = written = played = dropped = firstAudioNanos = stopNanos = 0;
            failure = "";
            finished = playing = false;
            state = "buffering";
            gate.notifyAll();
            return epoch;
        }
    }

    /**
     * Copies a bounded chunk. Backpressure never discards part of a chunk. The
     * bound includes both this queue and frames already accepted by the device.
     */
    public Offer offer(long expectedEpoch, short[] samples) {
        if (samples == null) throw new NullPointerException();
        synchronized (gate) {
            if (!active(expectedEpoch)) return Offer.STALE;
            if (finished) return Offer.FINISHED;
            if (samples.length % channels != 0) throw new IllegalArgumentException("Truncated PCM frame");
            int frames = samples.length / channels;
            if (frames == 0) return Offer.ACCEPTED;
            if (frames > maximumBufferedFrames || accepted - played + frames > maximumBufferedFrames)
                return Offer.BACKPRESSURE;
            queue.addLast(Arrays.copyOf(samples, samples.length));
            accepted += frames;
            gate.notifyAll();
            return Offer.ACCEPTED;
        }
    }

    /** Completion is reported only after playedFrames reaches every accepted frame. */
    public boolean finish(long expectedEpoch) {
        synchronized (gate) {
            if (!active(expectedEpoch)) return false;
            finished = true;
            gate.notifyAll();
            return true;
        }
    }

    /** A stale generation cannot stop a later playback. */
    public boolean stop(long expectedEpoch) {
        synchronized (gate) {
            if (!active(expectedEpoch)) return false;
            retire("stopped");
            gate.notifyAll();
            return true;
        }
    }

    public Snapshot snapshot() {
        synchronized (gate) {
            return new Snapshot(epoch, state, accepted, written, played, dropped,
                    firstAudioNanos, stopNanos, failure);
        }
    }

    private boolean active(long token) {
        return !closed && token == epoch && (state.equals("buffering") || state.equals("speaking") || state.equals("draining"));
    }

    private void updatePlayed() throws Exception {
        if (sink == null) return;
        long observed = sink.playedFrames();
        if (observed < played || observed > written)
            throw new IllegalStateException("Invalid device playback clock");
        played = observed;
    }

    /** Called under gate: writes are also under gate, so none can follow this flush. */
    private void retire(String terminal) {
        if (sink != null) {
            try { updatePlayed(); }
            catch (Exception problem) { failure = "playback_clock_failed:" + problem.getClass().getSimpleName(); }
            try { sink.pauseAndFlush(); }
            catch (Exception problem) { failure = "playback_stop_failed:" + problem.getClass().getSimpleName(); }
            try { sink.close(); }
            catch (Exception problem) { failure = "playback_close_failed:" + problem.getClass().getSimpleName(); }
            sink = null;
        }
        dropped = Math.max(0, accepted - played);
        if (current != null) Arrays.fill(current, (short) 0);
        for (short[] chunk : queue) Arrays.fill(chunk, (short) 0);
        queue.clear();
        current = null;
        offset = 0;
        playing = false;
        finished = true;
        stopNanos = System.nanoTime();
        state = failure.isEmpty() ? terminal : "failed";
    }

    private void run() {
        while (true) {
            long token;
            boolean open;
            int rate, channelCount, limit;
            synchronized (gate) {
                if (closed) return;
                if (!active(epoch)) { idle(); continue; }
                if (sink == null && current == null && queue.isEmpty() && !finished) { idle(); continue; }
                token = epoch;
                open = sink == null && (current != null || !queue.isEmpty());
                rate = sampleRate; channelCount = channels; limit = maximumBufferedFrames;
            }
            if (open) {
                Sink created = null;
                try {
                    // Audio device creation can block; Stop is free to retire the
                    // generation meanwhile. A late opened sink is never played.
                    created = factory.open(rate, channelCount, limit);
                    if (created == null) throw new IllegalStateException("Missing PCM sink");
                    synchronized (gate) {
                        if (active(token)) { sink = created; created = null; }
                    }
                } catch (Exception problem) {
                    fail(token, problem);
                    continue;
                }
                if (created != null) {
                    discardLateSink(created);
                    continue;
                }
            }
            boolean first = false, drained = false;
            String terminalFailure = null;
            long started = 0;
            try {
                synchronized (gate) {
                    if (!active(token)) continue;
                    updatePlayed();
                    if (played > 0 && firstAudioNanos == 0) {
                        firstAudioNanos = System.nanoTime();
                        first = true; started = firstAudioNanos;
                    }
                    if (current == null && !queue.isEmpty()) { current = queue.removeFirst(); offset = 0; }
                    if (current != null && sink != null) {
                        int count = sink.write(current, offset, current.length - offset);
                        if (count < 0 || count > current.length - offset || count % channels != 0)
                            throw new IllegalStateException("Invalid PCM sink write");
                        offset += count;
                        written += count / channels;
                        if (count > 0 && !playing) { sink.play(); playing = true; state = "speaking"; }
                        if (offset == current.length) { Arrays.fill(current, (short) 0); current = null; offset = 0; }
                    }
                    if (finished && current == null && queue.isEmpty()) {
                        state = "draining";
                        if (played == accepted) {
                            retire("drained"); drained = state.equals("drained");
                            if (!drained) terminalFailure = failure;
                        }
                    }
                    if (!first && !drained) await();
                }
                if (first) listener.firstAudio(token, started);
                if (drained) listener.drained(token);
                if (terminalFailure != null) listener.failed(token, terminalFailure);
            } catch (Exception problem) { fail(token, problem); }
        }
    }

    /** A retired opening still owns a device until both teardown calls succeed.
     * A failed teardown is a shared device-ownership failure, not a stale callback.
     */
    private void discardLateSink(Sink retired) {
        String problem = "";
        try { retired.pauseAndFlush(); }
        catch (Exception failed) { problem = "late_playback_stop_failed:" + failed.getClass().getSimpleName(); }
        try { retired.close(); }
        catch (Exception failed) {
            String closeFailure = "late_playback_close_failed:" + failed.getClass().getSimpleName();
            problem = problem.isEmpty() ? closeFailure : problem + ";" + closeFailure;
        }
        if (problem.isEmpty()) return;
        long blocked;
        boolean notify;
        synchronized (gate) {
            blocked = epoch;
            notify = active(blocked);
            failure = problem;
            retire("failed");
            gate.notifyAll();
        }
        if (notify) try { listener.failed(blocked, problem); } catch (RuntimeException ignored) {}
    }

    private void fail(long token, Exception problem) {
        String reason;
        synchronized (gate) {
            if (!active(token)) return;
            failure = "pcm_playback_failed:" + problem.getClass().getSimpleName();
            retire("failed");
            reason = failure;
        }
        try { listener.failed(token, reason); } catch (RuntimeException ignored) {}
    }

    private void await() {
        try { gate.wait(5); }
        catch (InterruptedException stopped) { Thread.currentThread().interrupt(); closed = true; retire("stopped"); }
    }

    private void idle() {
        try { gate.wait(); }
        catch (InterruptedException stopped) { Thread.currentThread().interrupt(); closed = true; retire("stopped"); }
    }

    @Override public void close() {
        synchronized (gate) {
            if (closed) return;
            retire("stopped");
            closed = true;
            gate.notifyAll();
        }
    }
}
