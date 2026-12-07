package com.asterion.control;

import android.content.Context;
import android.content.Intent;
import android.content.IntentFilter;
import android.net.ConnectivityManager;
import android.net.Network;
import android.net.NetworkCapabilities;
import android.os.BatteryManager;

/** Owner-selected, deterministic observations. UNKNOWN is never a match. */
final class ConditionalScheduleRule {
    static final String BATTERY_LOW="battery_at_or_below", CHARGING="charging",
        UNPLUGGED="unplugged", VALIDATED="internet_validated", NOT_VALIDATED="internet_not_validated",
        WIFI="wifi_validated";
    enum Match { TRUE, FALSE, UNKNOWN }
    interface Observer { Match observe(ConditionalScheduleRule rule); }
    final String type;
    final int threshold;
    ConditionalScheduleRule(String type,int threshold){
        if(!java.util.Set.of(BATTERY_LOW,CHARGING,UNPLUGGED,VALIDATED,NOT_VALIDATED,WIFI).contains(type))
            throw new IllegalArgumentException("Unknown condition");
        if(BATTERY_LOW.equals(type)?threshold<1||threshold>100:threshold!=0)
            throw new IllegalArgumentException("Invalid battery threshold");
        this.type=type;this.threshold=threshold;
    }
    boolean battery(){return BATTERY_LOW.equals(type)||CHARGING.equals(type)||UNPLUGGED.equals(type);}
    String description(){
        switch(type){
            case BATTERY_LOW:return "Battery at or below "+threshold+"%";
            case CHARGING:return "External power connected";
            case UNPLUGGED:return "External power disconnected";
            case VALIDATED:return "Default network has validated internet";
            case NOT_VALIDATED:return "No validated internet on default network";
            case WIFI:return "Default network is Wi-Fi with validated internet";
            default:throw new IllegalStateException("Unknown condition");
        }
    }
    Match batteryObservation(int level,int scale,int plugged){
        if(BATTERY_LOW.equals(type)){
            if(scale<=0||level<0||level>scale)return Match.UNKNOWN;
            return 100L*level<=((long)threshold)*scale?Match.TRUE:Match.FALSE;
        }
        if(plugged<0)return Match.UNKNOWN;
        boolean connected=plugged!=0;
        return (CHARGING.equals(type)?connected:!connected)?Match.TRUE:Match.FALSE;
    }
    Match networkObservation(boolean known,boolean hasNetwork,boolean validated,boolean wifi){
        if(!known)return Match.UNKNOWN;
        boolean available=hasNetwork&&validated;
        boolean match=VALIDATED.equals(type)?available:NOT_VALIDATED.equals(type)?!available:available&&wifi;
        return match?Match.TRUE:Match.FALSE;
    }
    Match observe(Context context){
        try{
            if(battery()){
                Intent battery=context.registerReceiver(null,new IntentFilter(Intent.ACTION_BATTERY_CHANGED));
                if(battery==null)return Match.UNKNOWN;
                return batteryObservation(battery.getIntExtra(BatteryManager.EXTRA_LEVEL,-1),
                    battery.getIntExtra(BatteryManager.EXTRA_SCALE,-1),battery.getIntExtra(BatteryManager.EXTRA_PLUGGED,-1));
            }
            if(context.checkSelfPermission(android.Manifest.permission.ACCESS_NETWORK_STATE)!=
                android.content.pm.PackageManager.PERMISSION_GRANTED)return Match.UNKNOWN;
            ConnectivityManager cm=context.getSystemService(ConnectivityManager.class);
            if(cm==null)return Match.UNKNOWN;
            Network network=cm.getActiveNetwork();
            if(network==null){
                // Confirm no default network rather than interpreting a
                // disappearing observation as a negative network result.
                return networkObservation(cm.getActiveNetwork()==null,false,false,false);
            }
            NetworkCapabilities caps=cm.getNetworkCapabilities(network);
            if(caps==null||!network.equals(cm.getActiveNetwork()))return Match.UNKNOWN;
            return networkObservation(true,true,caps.hasCapability(NetworkCapabilities.NET_CAPABILITY_VALIDATED),
                caps.hasTransport(NetworkCapabilities.TRANSPORT_WIFI));
        }catch(RuntimeException unavailable){return Match.UNKNOWN;}
    }
    static boolean shouldFire(Match sample,boolean dependencySatisfied,boolean latched){
        return sample==Match.TRUE&&dependencySatisfied&&!latched;
    }
    static boolean nextLatch(Match sample,boolean latched){
        return sample==Match.FALSE?false:latched;
    }
}
