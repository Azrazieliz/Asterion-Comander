package com.asterion.control;

import java.util.ArrayList;

/** Main-thread presentation bridge. It publishes only device-clock-derived
 * amplitude, never source text, captured audio, phonemes or Character identity. */
final class ElysiumVoicePresentation {
    private record Binding(NativeVoiceRuntime runtime,long epoch){}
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
    private static void notifyObservers(){for(Runnable observer:new ArrayList<>(observers))observer.run();}
}
