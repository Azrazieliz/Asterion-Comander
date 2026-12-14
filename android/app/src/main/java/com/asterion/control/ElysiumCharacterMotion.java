package com.asterion.control;

import java.math.BigInteger;

/** Monotonic sampling of one explicitly selected, signed authored clip.
 * This is a playback clock, not an emotion policy or an inferred motion cue.
 * Every pose still goes through the existing pinned native K01 renderer. */
final class ElysiumCharacterMotion {
    record Sample(int phase,double sourceSeconds,long elapsedNanos,boolean complete) {}
    private final ElysiumCharacter.Selected identity;
    private final ElysiumCharacter.Clip clip;
    private final long origin,duration;
    private long previousElapsed;
    private boolean stopped;
    private int clockKind;
    private ElysiumPlaybackClock audio;

    ElysiumCharacterMotion(ElysiumCharacter.Selected selected,long now){
        if(selected==null||selected.mode()!=ElysiumCharacter.MODEL||selected.timeline().selected()==null)
            throw new IllegalArgumentException("Select an authored model clip first.");
        identity=selected;clip=selected.timeline().selected();origin=now;
        double nanos=(clip.end()-clip.start())*1e9;
        if(!Double.isFinite(nanos)||nanos<=0||nanos>Long.MAX_VALUE/4.)
            throw new IllegalArgumentException("Authored clip cannot be timed by this host clock.");
        // The monotonic host clock has integer-nanosecond resolution. Source
        // positions remain the renderer's explicit 0..1000 phase contract.
        duration=Math.max(1,(long)Math.ceil(nanos));
    }
    int clip(){return clip.index();}
    boolean matches(ElysiumCharacter.Selected selected){
        return selected!=null&&selected.mode()==ElysiumCharacter.MODEL
            &&identity.revision().equals(selected.revision())&&identity.namespace().equals(selected.namespace())
            &&identity.identity().equals(selected.identity())&&identity.form().equals(selected.form())
            &&identity.representation().equals(selected.representation())
            &&identity.timeline().clips().equals(selected.timeline().clips());
    }
    Sample sample(long now){
        if(stopped||clockKind==2)throw new IllegalStateException("Authored motion stopped or clock changed.");
        clockKind=1;
        // Subtraction permits System.nanoTime's signed origin and normal wrap.
        return elapsed(now-origin);
    }
    Sample samplePlayedFrames(long frames,int rate){
        if(stopped||clockKind==1)throw new IllegalStateException("Authored motion stopped or clock changed.");
        clockKind=2;
        if(audio==null)audio=new ElysiumPlaybackClock(duration);
        return elapsed(audio.sample(frames,rate));
    }
    private Sample elapsed(long elapsed){
        if(elapsed<0||elapsed<previousElapsed){stopped=true;throw new IllegalStateException("Motion clock moved backwards.");}
        previousElapsed=elapsed;
        int phase=elapsed>=duration?1000:BigInteger.valueOf(elapsed).multiply(BigInteger.valueOf(1000))
            .divide(BigInteger.valueOf(duration)).intValueExact();
        return new Sample(phase,clip.at(phase),elapsed,phase==1000);
    }
    void stop(){stopped=true;if(audio!=null)audio.stop();}
}
