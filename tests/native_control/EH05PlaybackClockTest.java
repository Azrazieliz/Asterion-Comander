package com.asterion.control;

public final class EH05PlaybackClockTest{
    private static int checks;
    private static void check(boolean value){checks++;if(!value)throw new AssertionError("Clock check "+checks);}
    private static void reject(Runnable r){checks++;try{r.run();throw new AssertionError("Clock accepted invalid state");}catch(IllegalStateException expected){}}
    public static void main(String[] args){
        for(int rate:new int[]{8000,16000,22050,44100,48000,96000}){
            ElysiumPlaybackClock clock=new ElysiumPlaybackClock(3_000_000_000L);
            check(clock.sample(0,rate)==0);
            for(int i=1;i<=1000;i++){
                long frames=(long)i*rate/1000;
                long expected=frames*1_000_000_000L/rate;
                check(clock.sample(frames,rate)==expected);
            }
            check(clock.sample(rate,rate)==1_000_000_000L);
            check(clock.sample(rate*2L,rate)==2_000_000_000L);
            check(clock.sample(Long.MAX_VALUE,rate)==3_000_000_000L);
            reject(()->clock.sample(rate,rate));reject(()->clock.sample(Long.MAX_VALUE,rate));
        }
        ElysiumPlaybackClock changed=new ElysiumPlaybackClock(1000000000L);
        check(changed.sample(4000,16000)==250000000);
        reject(()->changed.sample(4000,48000));
        reject(()->changed.sample(6000,16000));
        ElysiumPlaybackClock stopped=new ElysiumPlaybackClock(1);
        stopped.stop();reject(()->stopped.sample(0,16000));
        ElysiumPlaybackClock malformed=new ElysiumPlaybackClock(1);
        reject(()->malformed.sample(-1,16000));
        System.out.println("EH05PlaybackClockTest: "+checks+" checks passed");
    }
}
