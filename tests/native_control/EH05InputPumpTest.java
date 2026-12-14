package com.asterion.control;

import java.util.ArrayList;
import java.util.Arrays;
import java.util.List;
import java.util.concurrent.atomic.AtomicBoolean;
import java.util.concurrent.atomic.AtomicInteger;
import java.util.concurrent.atomic.AtomicLong;

/** Actual PCM pump with explicit source/target and clock doubles. No hardware
 * capture, recognition, JNI or independent speech evaluation. */
final class EH05InputPumpTest {
    private static int checks;
    private static void expect(boolean ok){checks++;if(!ok)throw new AssertionError("check "+checks);}
    private interface Attempt{void run()throws Exception;}
    private static void reject(Class<? extends Exception> type,Attempt attempt)throws Exception{
        checks++;try{attempt.run();throw new AssertionError("unexpected success");}
        catch(Exception actual){if(!type.isInstance(actual))throw actual;}
    }
    private static final class Source implements NativeVoiceInputPump.Source{
        final short[] original;final int channels;int offset,reads,empty;int invalid=Integer.MIN_VALUE;
        boolean denied;short[] last;
        Source(int frames,int channels){this.channels=channels;original=new short[frames*channels];for(int i=0;i<original.length;i++)original[i]=(short)(i*137+17);}
        @Override public void verify(){if(denied)throw new SecurityException("withdrawn");}
        @Override public int read(short[] destination,int count){
            reads++;last=destination;if(invalid!=Integer.MIN_VALUE)return invalid;
            if(empty>0){empty--;return 0;}
            int n=Math.min(count,Math.min(17*channels,original.length-offset));
            System.arraycopy(original,offset,destination,0,n);offset+=n;return n;
        }
    }
    public static void main(String[] args)throws Exception{
        for(int rate:new int[]{16000,44100,48000})for(int channels:new int[]{1,2}){
            Source source=new Source(123,channels);source.empty=2;
            AtomicLong clock=new AtomicLong();AtomicInteger rejects=new AtomicInteger(3);
            List<Short> admitted=new ArrayList<>();List<short[]> borrowed=new ArrayList<>();
            var result=NativeVoiceInputPump.run(source,(first,pcm)->{
                expect(first==admitted.size()/channels);
                if(rejects.getAndDecrement()>0)return false;
                for(short sample:pcm)admitted.add(sample);borrowed.add(pcm);return true;
            },rate,channels,123,rate/5,()->false,()->false,clock::get,()->clock.addAndGet(1000000));
            expect(result.outcome()==NativeVoiceInputPump.Outcome.SOURCE_EXTENT_EXHAUSTED&&result.frames()==123);
            expect(admitted.size()==source.original.length);
            for(int i=0;i<admitted.size();i++)expect(admitted.get(i)==source.original[i]);
            expect(borrowed.stream().allMatch(pcm->{for(short s:pcm)if(s!=0)return false;return true;}));
            expect(Arrays.equals(source.last,new short[source.last.length]));
        }
        Source ended=new Source(1000,1);AtomicLong now=new AtomicLong();AtomicBoolean finish=new AtomicBoolean();
        var result=NativeVoiceInputPump.run(ended,(first,pcm)->{finish.set(true);return true;},16000,1,1000,3200,
            ()->false,finish::get,now::get,()->now.addAndGet(1000000));
        expect(result.outcome()==NativeVoiceInputPump.Outcome.OWNER_FINISHED&&result.frames()==17&&ended.reads==1);
        Source revoked=new Source(1000,2);AtomicBoolean retired=new AtomicBoolean();
        var stopped=NativeVoiceInputPump.run(revoked,(first,pcm)->{retired.set(true);return false;},16000,2,1000,3200,
            retired::get,()->false,now::get,()->now.addAndGet(1000000));
        expect(stopped.outcome()==NativeVoiceInputPump.Outcome.RETIRED&&stopped.frames()==0);
        expect(Arrays.equals(revoked.last,new short[revoked.last.length]));
        Source denied=new Source(1000,1);
        reject(SecurityException.class,()->NativeVoiceInputPump.run(denied,(first,pcm)->{denied.denied=true;return false;},16000,1,1000,3200,
            ()->false,()->false,now::get,()->now.addAndGet(1000000)));
        expect(Arrays.equals(denied.last,new short[denied.last.length]));
        for(int invalid:new int[]{-3,1,10000}){
            Source bad=new Source(1000,2);bad.invalid=invalid;
            reject(IllegalStateException.class,()->NativeVoiceInputPump.run(bad,(first,pcm)->true,16000,2,1000,3200,
                ()->false,()->false,now::get,()->now.addAndGet(1000000)));
        }
        Source pressure=new Source(1000,1);
        reject(IllegalStateException.class,()->NativeVoiceInputPump.run(pressure,(first,pcm)->false,16000,1,1000,3200,
            ()->false,()->false,now::get,()->now.addAndGet(50000000)));
        expect(pressure.reads==1);
        Source empty=new Source(0,1);
        reject(IllegalStateException.class,()->NativeVoiceInputPump.run(empty,(first,pcm)->true,16000,1,1000,3200,
            ()->false,()->false,now::get,()->now.addAndGet(1000000000)));
        System.out.println("EH05 input pump checks: "+checks);
    }
}
