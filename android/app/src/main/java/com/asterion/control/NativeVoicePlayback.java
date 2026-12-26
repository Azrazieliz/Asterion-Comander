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
    @FunctionalInterface public interface Guard { void check() throws Exception; }
    /** Native planned articulation synchronized with observed device frame clock.
     * This is a generated pose, not verified audible speech or character fidelity. */
    public record PhoneSpan(long firstFrame,long endFrame,String phone){}
    public record Mouth(double jaw,double round,double spread,boolean nativePhone){
        static final Mouth NEUTRAL=new Mouth(0,0,0,false);
        static Mouth forPhone(String phone){
            if(phone==null)return NEUTRAL;
            return switch(phone){
                case "Pause","P","B","M" -> new Mouth(0,0,0,true);
                case "AA","AE","AH","AW" -> new Mouth(.90,.12,.15,true);
                case "AO","OW","OY" -> new Mouth(.68,.77,.04,true);
                case "UW","UH","YF","EU","OE","W" -> new Mouth(.36,.92,.01,true);
                case "IY","IH","EY","Y" -> new Mouth(.28,.03,.92,true);
                case "EH","ER","AX","AN","EN","ON","UN","AY" -> new Mouth(.55,.21,.38,true);
                case "F","V" -> new Mouth(.14,.02,.4,true);
                case "S","Z","SH","ZH","CH","JH","TH","DH" -> new Mouth(.23,.18,.4,true);
                case "T","D","K","G","N","NG","NY","L","R","RF","H" -> new Mouth(.29,.12,.28,true);
                default -> NEUTRAL;
            };
        }
    }
    public record Presentation(long epoch, boolean active, long playedFrames, double rms,int sampleRate,Mouth mouth) {
        public Presentation(long epoch,boolean active,long playedFrames,double rms){this(epoch,active,playedFrames,rms,0,Mouth.NEUTRAL);}
        public Presentation(long epoch,boolean active,long playedFrames,double rms,int sampleRate){this(epoch,active,playedFrames,rms,sampleRate,Mouth.NEUTRAL);}
    }
    private record Envelope(long endFrame, double rms) {}
    private record Articulation(long endFrame,Mouth mouth){}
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
    private final ArrayDeque<Envelope> envelopes = new ArrayDeque<>();
    private final ArrayDeque<Articulation> articulation=new ArrayDeque<>();
    private Mouth playedMouth=Mouth.NEUTRAL;
    private Guard guard;
    private long checkedAt, advancedAt, progressAt;
    private final long stallNanos;
    private double playedRms;
    private static final long GUARD_INTERVAL_NS = 25_000_000L;
    private static final long PRESENTATION_FRESH_NS = 150_000_000L;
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
        // A nonblocking write may return zero, and written frames are not
        // presented frames. Allow startup/route latency plus two whole device
        // queue spans before declaring a pending generation stalled.
        stallNanos = java.util.concurrent.TimeUnit.MILLISECONDS.toNanos(2000L + 2L * maximumBufferedMillis);
        worker = new Thread(this::run, "control-native-pcm");
        worker.setDaemon(true);
        worker.start();
    }

    /** Opens a new generation fence; device creation remains off the caller thread. */
    public long begin(int sampleRate, int channels) { return begin(sampleRate, channels, () -> {}); }
    public long begin(int sampleRate, int channels, Guard guard) {
        if (guard == null) throw new NullPointerException("playback guard");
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
            this.guard = guard;
            checkedAt = advancedAt = 0; playedRms = 0;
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
    public Offer offer(long expectedEpoch,short[] samples){return offer(expectedEpoch,samples,java.util.List.of());}
    public Offer offer(long expectedEpoch, short[] samples,java.util.List<PhoneSpan> phones) {
        if (samples == null) throw new NullPointerException();
        synchronized (gate) {
            if (!active(expectedEpoch)) return Offer.STALE;
            if (finished) return Offer.FINISHED;
            if (samples.length % channels != 0) throw new IllegalArgumentException("Truncated PCM frame");
            int frames = samples.length / channels;
            if (frames == 0) return Offer.ACCEPTED;
            if (frames > maximumBufferedFrames || accepted - played + frames > maximumBufferedFrames)
                return Offer.BACKPRESSURE;
            // Work is admitted atomically with the actual PCM. Clip each full
            // native phoneme to this exact accepted source chunk; repeated extents
            // across adjacent reads do not duplicate playback frames.
            long endAccepted=Math.addExact(accepted,frames),cursor=accepted;
            java.util.ArrayList<Articulation> observed=new java.util.ArrayList<>();
            for(PhoneSpan span:phones){
                long begin=Math.max(accepted,span.firstFrame()),end=Math.min(endAccepted,span.endFrame());
                Mouth mouth=Mouth.forPhone(span.phone());
                if(begin!=cursor||end<=begin||!mouth.nativePhone())throw new IllegalArgumentException("Invalid native articulation clock");
                observed.add(new Articulation(end,mouth));cursor=end;
            }
            if(!phones.isEmpty()&&cursor!=endAccepted)throw new IllegalArgumentException("Incomplete native articulation clock");
            if(phones.isEmpty())observed.add(new Articulation(endAccepted,Mouth.NEUTRAL));
            articulation.addAll(observed);
            // Envelope memory shares the PCM frame bound. No samples are retained
            // beyond the existing playback queue; one value per <=20 ms block.
            int window = Math.max(1, sampleRate / 50);
            for (int first = 0; first < frames; first += window) {
                int end = Math.min(frames, first + window);
                double squared = 0;
                for (int i = first * channels; i < end * channels; i++) {
                    double v = samples[i] / 32768.0; squared += v * v;
                }
                envelopes.addLast(new Envelope(accepted + end, Math.sqrt(squared / ((end - first) * channels))));
            }
            // A gap between offers with no outstanding frames is not a stall.
            if (accepted == played) progressAt = System.nanoTime();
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

    public Presentation presentation() {
        synchronized (gate) {
            boolean current = active(epoch) && played > 0 && advancedAt != 0
                    && System.nanoTime() - advancedAt <= PRESENTATION_FRESH_NS;
            return new Presentation(epoch, current, played, current ? playedRms : 0,sampleRate,current?playedMouth:Mouth.NEUTRAL);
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
        if (observed > played) {
            advancedAt = progressAt = System.nanoTime();
            while (!envelopes.isEmpty() && envelopes.peekFirst().endFrame() < observed)
                envelopes.removeFirst();
            playedRms = envelopes.isEmpty() ? 0 : envelopes.peekFirst().rms();
            while(!articulation.isEmpty()&&articulation.peekFirst().endFrame()<observed)articulation.removeFirst();
            playedMouth=articulation.isEmpty()?Mouth.NEUTRAL:articulation.peekFirst().mouth();
        }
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
        envelopes.clear();articulation.clear();playedMouth=Mouth.NEUTRAL; guard = null; checkedAt = advancedAt = 0; playedRms = 0;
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
            Guard currentGuard;
            boolean recheck;
            synchronized (gate) {
                if (closed) return;
                if (!active(epoch)) { idle(); continue; }
                if (sink == null && current == null && queue.isEmpty() && !finished) { idle(); continue; }
                token = epoch;
                open = sink == null && (current != null || !queue.isEmpty());
                rate = sampleRate; channelCount = channels; limit = maximumBufferedFrames;
                currentGuard = guard;
                recheck = open || checkedAt == 0 || System.nanoTime() - checkedAt >= GUARD_INTERVAL_NS;
            }
            // Never hold the playback gate while crossing the native boundary:
            // Stop can retire the generation even if validation is still running.
            try {
                if (recheck) {
                    currentGuard.check();
                    synchronized (gate) {
                        if (!active(token)) continue;
                        checkedAt = System.nanoTime();
                    }
                }
            } catch (Exception problem) { fail(token, problem); continue; }
            if (open) {
                Sink created = null;
                try {
                    // Audio device creation can block; Stop is free to retire the
                    // generation meanwhile. A late opened sink is never played.
                    created = factory.open(rate, channelCount, limit);
                    if (created == null) throw new IllegalStateException("Missing PCM sink");
                    currentGuard.check();
                    synchronized (gate) {
                        if (active(token)) { sink = created; created = null; checkedAt = progressAt = System.nanoTime(); }
                    }
                } catch (Exception problem) {
                    if (created != null) discardLateSink(created);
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
                    if (sink != null && accepted > played && System.nanoTime() - progressAt >= stallNanos)
                        throw new java.util.concurrent.TimeoutException("Device playback clock made no progress");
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
