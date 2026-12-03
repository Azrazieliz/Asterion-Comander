package com.asterion.control;

/** Choose between the usual private connection and the pinned owner relay. */
final class PairedRoutePolicy {
    private PairedRoutePolicy() {}

    static String mode(boolean cellular,boolean vpn,boolean privateProbeFailedForNetwork){
        if(vpn&&(cellular||privateProbeFailedForNetwork))return "vpn";
        return cellular?"cellular":"lan";
    }
}
