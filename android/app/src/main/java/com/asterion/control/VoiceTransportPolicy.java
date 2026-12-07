package com.asterion.control;

/** Deterministic speech transport policy. Android engine presence is not
 * evidence that a specific locale's offline pack is installed. */
final class VoiceTransportPolicy {
    private VoiceTransportPolicy(){}
    static boolean systemAllowed(boolean explicitlyAllowed,boolean systemAvailable){
        return explicitlyAllowed&&systemAvailable;
    }
    static boolean canRecognize(boolean onDevice,boolean explicitlyAllowed,boolean systemAvailable){
        return onDevice||systemAllowed(explicitlyAllowed,systemAvailable);
    }
    static boolean voiceAllowed(String expected,String actual,boolean needsNetwork,boolean notInstalled,boolean explicitlyAllowed){
        return expected!=null&&actual!=null&&expected.equalsIgnoreCase(actual)&&!notInstalled&&
            (!needsNetwork||explicitlyAllowed);
    }
    static boolean canInterrupt(boolean pending,boolean dispatching,boolean nativeBusy,boolean claimed){
        return !pending&&!dispatching&&!nativeBusy&&!claimed;
    }
}
