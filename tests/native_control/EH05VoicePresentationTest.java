package com.asterion.control;

import java.util.Arrays;
import java.util.concurrent.CountDownLatch;
import java.util.concurrent.TimeUnit;
import java.util.concurrent.atomic.AtomicBoolean;
import java.util.concurrent.atomic.AtomicInteger;
import java.util.concurrent.atomic.AtomicLong;
import java.util.function.BooleanSupplier;

/** Host execution of the real queue, generation fences and output projection.
 * Device clock and authority are explicit doubles; no microphone, JNI, actual
 * audio device, recognition or speech intelligibility is tested. */
public final class EH05VoicePresentationTest {
    private static int checks;
    private static void require(boolean value,String what){checks++;if(!value)throw new AssertionError(what);}
    private static void waitFor(BooleanSupplier condition,String what)throws Exception{
        long end=System.nanoTime()+TimeUnit.SECONDS.toNanos(3);
        while(!condition.getAsBoolean()&&System.nanoTime()<end)Thread.sleep(2);
        require(condition.getAsBoolean(),what);
    }
    private static final class Sink implements NativeVoicePlayback.Sink {
        final AtomicLong written=new AtomicLong(),clock=new AtomicLong();
        final AtomicBoolean started=new AtomicBoolean(),flushed=new AtomicBoolean(),closed=new AtomicBoolean();
        @Override public int write(short[] samples,int offset,int count){
            if(flushed.get())throw new AssertionError("write after flush");
            written.addAndGet(count);return count;
        }
        @Override public void play(){started.set(true);}
        @Override public long playedFrames(){return clock.get();}
        @Override public void pauseAndFlush(){flushed.set(true);}
        @Override public void close(){closed.set(true);}
    }
    private static final class Listener implements NativeVoicePlayback.Listener {
        final AtomicInteger first=new AtomicInteger(),drains=new AtomicInteger(),failures=new AtomicInteger();
        @Override public void firstAudio(long epoch,long firstAudioNanos){first.incrementAndGet();}
        @Override public void drained(long epoch){drains.incrementAndGet();}
        @Override public void failed(long epoch,String reason){failures.incrementAndGet();}
    }
    public static void main(String[] args)throws Exception{
        Sink sink=new Sink();Listener observer=new Listener();AtomicBoolean authorized=new AtomicBoolean(true);
        try(NativeVoicePlayback output=new NativeVoicePlayback((r,c,m)->sink,observer,100)){
            long epoch=output.begin(16000,1,()->{if(!authorized.get())throw new SecurityException("lease withdrawn");});
            short[] wave=new short[640];Arrays.fill(wave,0,320,(short)16384);
            require(output.offer(epoch,wave)==NativeVoicePlayback.Offer.ACCEPTED,"initial offer");
            Arrays.fill(wave,(short)0);
            waitFor(()->sink.written.get()==640&&sink.started.get(),"device write");
            require(!output.presentation().active()&&observer.first.get()==0,"queued bytes do not establish presentation");
            require(output.offer(epoch,new short[1000])==NativeVoicePlayback.Offer.BACKPRESSURE,"queue plus device bound");
            sink.clock.set(160);waitFor(()->output.presentation().playedFrames()==160,"device clock observed");
            require(output.presentation().active()&&Math.abs(output.presentation().rms()-.5)<1e-8,"measured envelope of copied samples");
            waitFor(()->observer.first.get()==1,"one first audio");
            sink.clock.set(400);waitFor(()->output.presentation().playedFrames()==400,"silence clock observed");
            require(output.presentation().rms()==0,"silence envelope");
            require(output.finish(epoch),"generation drained declaration");
            waitFor(()->output.snapshot().state().equals("draining"),"unplayed output stays draining");
            authorized.set(false);
            waitFor(()->observer.failures.get()==1,"revocation during drain");
            require(sink.flushed.get()&&sink.closed.get(),"revocation flushes and closes");
            require(output.snapshot().droppedFrames()==240,"unpresented frames accounted");
            require(!output.presentation().active()&&output.presentation().rms()==0&&observer.drains.get()==0,"no completion or expression after revocation");
            require(output.offer(epoch,new short[1])==NativeVoicePlayback.Offer.STALE,"retired generation rejects PCM");
        }
        // Stop cannot wait behind a blocked authorization call. Its late failure
        // must not cancel the next generation or start an old device.
        CountDownLatch entered=new CountDownLatch(1),release=new CountDownLatch(1);
        Sink later=new Sink();Listener second=new Listener();AtomicInteger openings=new AtomicInteger();
        try(NativeVoicePlayback output=new NativeVoicePlayback((r,c,m)->{openings.incrementAndGet();return later;},second,100)){
            long old=output.begin(16000,1,()->{entered.countDown();release.await();throw new SecurityException("retired");});
            output.offer(old,new short[320]);
            require(entered.await(3,TimeUnit.SECONDS),"guard entered");
            require(output.stop(old),"stop while guard blocked");
            long next=output.begin(16000,1,()->{});
            require(!output.stop(old),"old stop cannot stop newer generation");
            output.offer(next,new short[320]);output.finish(next);release.countDown();
            waitFor(()->later.written.get()==320,"replacement reaches sink");
            require(openings.get()==1&&second.failures.get()==0,"late old guard cannot open or fail new output");
            later.clock.set(320);waitFor(()->second.drains.get()==1,"exact new device clock completes");
            require(output.snapshot().state().equals("drained")&&!output.presentation().active(),"terminal presentation retired");
        }finally{release.countDown();}
        require(NativeReadbackText.prose("Visible\n```asterion-action\n{\"hidden\":true}\n```\nAnswer").equals("Visible\nAnswer"),"fenced action excluded");
        require(NativeReadbackText.prose("Visible\n~~~~json\nhidden\n~~~\nstill hidden").equals("Visible"),"unclosed and shorter fence excluded");
        require(NativeReadbackText.prose("A\r\n```java\r\ncode\r\n```\r\nB").equals("A\nB"),"multiline text");
        System.out.println("EH05 voice presentation checks: "+checks);
    }
}
