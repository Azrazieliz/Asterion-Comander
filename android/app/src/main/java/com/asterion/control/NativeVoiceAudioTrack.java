package com.asterion.control;

import android.media.AudioAttributes;
import android.media.AudioDeviceInfo;
import android.media.AudioFormat;
import android.media.AudioTrack;

/** Android PCM output only; no Android text-to-speech or recognition services. */
final class NativeVoiceAudioTrack implements NativeVoicePlayback.Sink {
    private final AudioTrack track;
    private long wraps, lastHead;
    private final int preferredId;
    private final NativeVoiceDeviceRoute.Pin preferred;
    private int observedRoute = -1;
    private boolean started;
    private boolean closed;

    /** Constructed by NativeVoicePlayback's worker, never by the main thread. */
    NativeVoiceAudioTrack(int rate, int channels, int maximumBufferedFrames, AudioDeviceInfo device) {
        preferredId = device == null ? -1 : device.getId();
        preferred=device==null?null:NativeVoiceDeviceRoute.pin(device,false);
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
        if(preferred!=null)try{
            // The constructor runs on the playback worker before publication
            // under the playback gate. Verify routing on an empty track before
            // any PCM is queued; do not make Stop wait inside a write lock.
            track.play();started=true;long until=android.os.SystemClock.elapsedRealtime()+350;
            while(track.getRoutedDevice()==null){
                if(Thread.currentThread().isInterrupted()||android.os.SystemClock.elapsedRealtime()>=until)throw new IllegalStateException("Selected output route not established");
                try{Thread.sleep(10);}catch(InterruptedException stopped){Thread.currentThread().interrupt();throw new IllegalStateException("Output selection interrupted",stopped);}
            }
            checkRoute();
        }catch(RuntimeException|LinkageError failure){try{track.pause();track.flush();}finally{track.release();}throw failure;}
    }
    @Override public int write(short[] samples, int offset, int count) {
        if (closed) throw new IllegalStateException("PCM sink closed");
        checkRoute();
        int written = track.write(samples, offset, count, AudioTrack.WRITE_NON_BLOCKING);
        if (written < 0) throw new IllegalStateException("PCM write failed:" + written);
        return written;
    }
    @Override public void play() { if(!started){track.play(); started = true;} checkRoute(); }
    private void checkRoute() {
        if (!started) return;
        AudioDeviceInfo actual = track.getRoutedDevice();
        if (actual == null) {
            if (preferred!=null||observedRoute != -1) throw new IllegalStateException("Audio route disconnected");
            return;
        }
        int id = actual.getId();
        if ((preferred!=null&&!preferred.matches(actual))||(preferredId != -1 && preferredId != id) || (observedRoute != -1 && observedRoute != id))
            throw new IllegalStateException("Audio route changed");
        observedRoute = id;
    }
    @Override public long playedFrames() {
        checkRoute();
        long head = Integer.toUnsignedLong(track.getPlaybackHeadPosition());
        if (head < lastHead) {
            if (lastHead < 0xf0000000L || head > 0x0fffffffL)
                throw new IllegalStateException("Device playback clock reset");
            wraps += 1L << 32;
        }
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
