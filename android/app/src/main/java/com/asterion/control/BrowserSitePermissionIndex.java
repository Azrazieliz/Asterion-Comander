package com.asterion.control;

import java.util.Map;
import java.util.SortedSet;
import java.util.TreeSet;
import java.util.function.Predicate;

/** Enumerate the existing site-device exception keys, without creating
 * another policy store or retaining browsing history. */
final class BrowserSitePermissionIndex {
    private static final String PREFIX="site_device_block:";
    private static final String RESOURCE_PREFIX="site_device_block_resource:";
    enum Device {
        CAMERA("Camera"), MICROPHONE("Microphone"), LOCATION("Location");
        final String label;
        Device(String label){this.label=label;}
    }
    private BrowserSitePermissionIndex(){}
    static String resourceKey(String origin,Device device){
        if(origin==null||origin.isBlank()||device==null)throw new IllegalArgumentException("Invalid device scope");
        return RESOURCE_PREFIX+device.name()+":"+origin;
    }
    private static boolean denied(Object setting){
        return setting!=null&&!Boolean.FALSE.equals(setting);
    }
    static boolean resourceBlocked(Map<String,?> preferences,String origin,Device device){
        if(preferences==null||origin==null||device==null)return true;
        return denied(preferences.get(resourceKey(origin,device)));
    }
    /** Each combined request remains atomic: a blocked resource requires
     * rejecting the request, never silently granting the remaining subset. */
    static boolean allowsRequest(Map<String,?> preferences,String origin,java.util.Set<Device> requested){
        if(preferences==null||origin==null||requested==null||requested.isEmpty()||denied(preferences.get(PREFIX+origin)))return false;
        for(Device device:requested)if(resourceBlocked(preferences,origin,device))return false;
        return true;
    }

    static SortedSet<String> blockedOrigins(Map<String,?> preferences,Predicate<String> exactOrigin){
        SortedSet<String> origins=new TreeSet<>();
        if(preferences==null)return origins;
        for(Map.Entry<String,?> item:preferences.entrySet()){
            String key=item.getKey();
            if(key==null||!denied(item.getValue()))continue;
            String origin=null;
            if(key.startsWith(PREFIX))origin=key.substring(PREFIX.length());
            else for(Device device:Device.values()){
                String resource=RESOURCE_PREFIX+device.name()+":";
                if(key.startsWith(resource)){origin=key.substring(resource.length());break;}
            }
            if(origin==null)continue;
            // Wrong-type values are effectively blocked by the existing
            // permission lookup; the owner is able to repair that exception.
            if(exactOrigin.test(origin))origins.add(origin);
        }
        return origins;
    }
}
