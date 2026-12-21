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
    void stop(){ended=true;}
}
