package com.asterion.control;
import java.util.List;
import java.util.concurrent.atomic.AtomicLong;

/** Independent controlled sink clock: verifies source-aligned poses, not audio
 * intelligibility, user character fidelity, nor actual Android device time. */
public final class NativeVoiceArticulationClockTest {
    static void waitFor(java.util.function.BooleanSupplier ready)throws Exception{
        long deadline=System.nanoTime()+2_000_000_000L;
        while(!ready.getAsBoolean()&&System.nanoTime()<deadline)Thread.sleep(2);
        if(!ready.getAsBoolean())throw new AssertionError("Playback observation did not arrive");
    }
    public static void main(String[] args)throws Exception{
        AtomicLong presented=new AtomicLong();
        NativeVoicePlayback.Factory factory=(rate,channels,capacity)->new NativeVoicePlayback.Sink(){
            public int write(short[] s,int offset,int size){return size;}
            public void play(){}
            public long playedFrames(){return presented.get();}
            public void pauseAndFlush(){}
            public void close(){}
        };
        NativeVoicePlayback.Listener events=new NativeVoicePlayback.Listener(){
            public void firstAudio(long epoch,long time){}
            public void drained(long epoch){}
            public void failed(long epoch,String failure){throw new AssertionError(failure);}
        };
        try(NativeVoicePlayback player=new NativeVoicePlayback(factory,events,200)){
            long epoch=player.begin(16000,1);
            short[] pcm=new short[320];
            List<NativeVoicePlayback.PhoneSpan> spans=List.of(new NativeVoicePlayback.PhoneSpan(0,160,"AA"),new NativeVoicePlayback.PhoneSpan(160,400,"UW"));
            if(player.offer(epoch,pcm,spans)!=NativeVoicePlayback.Offer.ACCEPTED)throw new AssertionError("PCM offer");
            waitFor(()->player.snapshot().writtenFrames()==320);
            if(player.presentation().active()||player.presentation().mouth().nativePhone())throw new AssertionError("Enqueued but not presented audio animated");
            presented.set(100);waitFor(()->player.presentation().playedFrames()==100);
            if(!player.presentation().mouth().nativePhone()||player.presentation().mouth().jaw()<.8)throw new AssertionError("Open vowel pose not bound to played clock");
            presented.set(250);waitFor(()->player.presentation().playedFrames()==250);
            if(player.presentation().mouth().round()<.8)throw new AssertionError("Round vowel pose not bound to played clock");
            boolean rejected=false;
            try{player.offer(epoch,new short[40],List.of(new NativeVoicePlayback.PhoneSpan(330,360,"AA")));}catch(IllegalArgumentException expected){rejected=true;}
            if(!rejected||player.snapshot().acceptedFrames()!=320)throw new AssertionError("Noncontiguous native timing admitted");
            if(player.offer(epoch,new short[80],List.of(new NativeVoicePlayback.PhoneSpan(160,400,"UW")))!=NativeVoicePlayback.Offer.ACCEPTED)throw new AssertionError("Cross-chunk phoneme could not be clipped");
            player.stop(epoch);
            if(player.presentation().active()||player.presentation().mouth().nativePhone())throw new AssertionError("Stopped voice left a stale pose");
            System.out.println("actual_controlled_playback_articulation_clock: passed; hardware qualification false");
        }
    }
}
