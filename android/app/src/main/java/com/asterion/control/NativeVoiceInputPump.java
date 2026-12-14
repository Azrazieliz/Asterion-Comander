package com.asterion.control;

import java.util.Arrays;
import java.util.concurrent.TimeUnit;
import java.util.function.BooleanSupplier;
import java.util.function.LongSupplier;

/** One transient contiguous original PCM stream. Backpressure never discards
 * accepted samples, invents silence or moves the source frame clock. A known
 * source failure, cancellation or exhausted admitted extent is not a final. */
final class NativeVoiceInputPump {
    interface Source {
        void verify() throws Exception;
        int read(short[] destination,int count)throws Exception;
    }
    interface Target {boolean offer(long firstFrame,short[] pcm)throws Exception;}
    interface Wait {void pause()throws InterruptedException;}
    enum Outcome { OWNER_FINISHED, SOURCE_EXTENT_EXHAUSTED, RETIRED }
    record Result(Outcome outcome,long frames){}
    private NativeVoiceInputPump(){}
    static Result run(Source source,Target target,int rate,int channels,long maxFrames,int bufferFrames,
            BooleanSupplier retired,BooleanSupplier finish,LongSupplier clock,Wait wait)throws Exception{
        if(rate<=0||(channels!=1&&channels!=2)||maxFrames<=0||bufferFrames<=0)
            throw new IllegalArgumentException("Invalid admitted PCM extent");
        int chunkFrames=Math.max(1,Math.min(rate/50,9600/channels));
        short[] buffer=new short[chunkFrames*channels];long frames=0;
        // A stalled native queue cannot safely wait for an entire device
        // buffer. This is a conservative backpressure deadline, not proof
        // that Android never dropped a frame before returning a timestamp.
        long stallNanos=Math.max(1,TimeUnit.SECONDS.toNanos(1)*Math.max(1,bufferFrames/4)/rate);
        long emptySince=-1;
        try{
            while(true){
                if(retired.getAsBoolean())return new Result(Outcome.RETIRED,frames);
                source.verify();
                if(finish.getAsBoolean())return new Result(Outcome.OWNER_FINISHED,frames);
                if(frames==maxFrames)return new Result(Outcome.SOURCE_EXTENT_EXHAUSTED,frames);
                int capacity=(int)Math.min(chunkFrames,maxFrames-frames)*channels;
                int count=source.read(buffer,capacity);
                if(count<0||count>capacity||count%channels!=0)
                    throw new IllegalStateException("PCM device read failed or returned an incomplete source frame");
                if(count==0){
                    long now=clock.getAsLong();
                    if(emptySince<0)emptySince=now;
                    if(now-emptySince>=Math.max(TimeUnit.SECONDS.toNanos(1),stallNanos*4))
                        throw new IllegalStateException("PCM device made no progress");
                    wait.pause();continue;
                }
                emptySince=-1;
                short[] chunk=Arrays.copyOf(buffer,count);
                try{
                    long since=clock.getAsLong();
                    while(true){
                        if(retired.getAsBoolean())return new Result(Outcome.RETIRED,frames);
                        source.verify();
                        if(target.offer(frames,chunk)){frames=Math.addExact(frames,count/channels);break;}
                        if(clock.getAsLong()-since>=stallNanos)
                            throw new IllegalStateException("PCM native backpressure exceeded device-buffer safety interval");
                        wait.pause();
                    }
                }finally{Arrays.fill(chunk,(short)0);Arrays.fill(buffer,0,count,(short)0);}
            }
        }finally{Arrays.fill(buffer,(short)0);}
    }
}
