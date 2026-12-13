package com.asterion.control;

import android.media.AudioAttributes;
import android.media.AudioDeviceInfo;
import android.media.AudioFormat;
import android.media.AudioTrack;

/** Android PCM output only; no Android text-to-speech or recognition services. */
final class NativeVoiceAudioTrack implements NativeVoicePlayback.Sink {
    private final AudioTrack track;
    private long wraps, lastHead;
    private boolean closed;

    /** Constructed by NativeVoicePlayback's worker, never by the main thread. */
    NativeVoiceAudioTrack(int rate, int channels, int maximumBufferedFrames, AudioDeviceInfo device) {
        int mask = channels == 1 ? AudioFormat.CHANNEL_OUT_MONO : AudioFormat.CHANNEL_OUT_STEREO;
        int minimum = AudioTrack.getMinBufferSize(rate, mask, AudioFormat.ENCODING_PCM_16BIT);
        if (minimum <= 0) throw new IllegalStateException("PCM device format unavailable");
        int bytes = Math.max(minimum, Math.multiplyExact(Math.multiplyExact(maximumBufferedFrames, channels), 2));
        track = new AudioTrack.Builder()
            .setAudioAttributes(new AudioAttributes.Builder()
                .setUsage(AudioAttributes.USAGE_ASSISTANCE_ACCESSIBILITY)
                .setContentType(AudioAttributes.CONTENT_TYPE_SPEECH).build())
            .setAudioFormat(new AudioFormat.Builder().setSampleRate(rate).setChannelMask(mask)
                .setEncoding(AudioFormat.ENCODING_PCM_16BIT).build())
            .setTransferMode(AudioTrack.MODE_STREAM).setBufferSizeInBytes(bytes).build();
        if (track.getState() != AudioTrack.STATE_INITIALIZED) {
            track.release(); throw new IllegalStateException("PCM device not initialized");
        }
        if (device != null && !track.setPreferredDevice(device)) {
            track.release(); throw new IllegalStateException("Selected output device unavailable");
        }
    }
    @Override public int write(short[] samples, int offset, int count) {
        if (closed) throw new IllegalStateException("PCM sink closed");
        int written = track.write(samples, offset, count, AudioTrack.WRITE_NON_BLOCKING);
        if (written < 0) throw new IllegalStateException("PCM write failed:" + written);
        return written;
    }
    @Override public void play() { track.play(); }
    @Override public long playedFrames() {
        long head = Integer.toUnsignedLong(track.getPlaybackHeadPosition());
        if (head < lastHead) wraps += 1L << 32;
        lastHead = head;
        return wraps + head;
    }
    @Override public void pauseAndFlush() {
        if (closed) return;
        // AudioTrack.stop() alone may drain queued audio. Pause+flush discards it.
        track.pause();
        track.flush();
    }
    @Override public void close() {
        if (closed) return;
        try { pauseAndFlush(); }
        finally { closed = true; track.release(); }
    }
}
