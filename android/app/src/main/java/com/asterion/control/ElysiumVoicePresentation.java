package com.asterion.control;

import java.util.ArrayList;

/** Main-thread presentation bridge. It publishes only device-clock-derived
 * amplitude, never source text, captured audio, phonemes or Character identity. */
final class ElysiumVoicePresentation {
    record Binding(NativeVoiceRuntime runtime,long epoch){}
    record Clock(String state,long playbackEpoch,long playedFrames,int sampleRate){}
    static Binding currentBinding(){return binding;}
    static Clock clock(Binding expected){
        if(expected==null||binding!=expected)return new Clock("ended",0,0,0);
        NativeVoiceRuntime.Status status=expected.runtime().status();
        if(status.epoch()!=expected.epoch()||status.state()==NativeVoiceRuntime.State.STOPPED||
            status.state()==NativeVoiceRuntime.State.FAILED||status.state()==NativeVoiceRuntime.State.INTERRUPTED)
            return new Clock("ended",0,0,0);
        NativeVoicePlayback.Presentation p=expected.runtime().presentation(expected.epoch());
        if(!p.active())return new Clock("waiting",p.epoch(),p.playedFrames(),p.sampleRate());
        return new Clock("played",p.epoch(),p.playedFrames(),p.sampleRate());
    }
    private static Binding binding;
    private static final ArrayList<Runnable> observers=new ArrayList<>();
    private ElysiumVoicePresentation(){}
    static void attach(Runnable observer){if(!observers.contains(observer))observers.add(observer);}
    static void detach(Runnable observer){observers.remove(observer);}
    static void bind(NativeVoiceRuntime runtime,long epoch){
        binding=new Binding(runtime,epoch);notifyObservers();
    }
    static void clear(NativeVoiceRuntime runtime){
        if(binding!=null&&binding.runtime()==runtime){binding=null;notifyObservers();}
    }
    static boolean bound(){return binding!=null;}
    static double amplitude(){
        Binding b=binding;if(b==null)return 0;
        NativeVoicePlayback.Presentation p=b.runtime().presentation(b.epoch());
        return p.active()?p.rms():0;
    }
    private static void notifyObservers(){for(Runnable observer:new ArrayList<>(observers))try{observer.run();}catch(RuntimeException ignored){/* one stale surface cannot prevent another from retiring */}}
}
