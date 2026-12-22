package com.asterion.control;

import java.math.BigInteger;

/** Converts actual played PCM frame positions into an authored animation's
 * elapsed nanoseconds. No phoneme, affect, gaze or lip-sync identity claim. */
final class ElysiumPlaybackClock {
    private final long duration;
    private int rate;
    private long previous;
    private boolean ended;
    ElysiumPlaybackClock(long duration){
        if(duration<=0)throw new IllegalArgumentException("Positive authored duration required");
        this.duration=duration;
    }
    long sample(long frames,int sampleRate){
        if(ended)throw new IllegalStateException("Speech-linked clock retired");
        if(frames<0||frames<previous||sampleRate<8000||sampleRate>96000||rate!=0&&rate!=sampleRate){
            ended=true;throw new IllegalStateException("Speech playback clock or route changed");
        }
        rate=sampleRate;previous=frames;
        return BigInteger.valueOf(frames).multiply(BigInteger.valueOf(1_000_000_000L))
            .divide(BigInteger.valueOf(rate)).min(BigInteger.valueOf(duration)).longValueExact();
    }
    /** A rendered pose can miss its presentation turn without acquiring
     * authority to depict an older audio position. Allow three normal 80 ms
     * refresh intervals, then request the actual next device position. */
    static boolean presentationCurrent(long requestedFrame,long currentFrame,int sampleRate){
        if(requestedFrame<0||currentFrame<requestedFrame||sampleRate<8000||sampleRate>96000)return false;
        long maxFrames=(long)sampleRate*240/1000;
        return currentFrame-requestedFrame<=maxFrames;
    }
    void stop(){ended=true;}
}
