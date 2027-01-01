package com.asterion.control;

import java.util.Map;
import java.util.SortedSet;
import java.util.TreeSet;
import java.util.function.Predicate;

/** Enumerate the existing site-device exception keys, without creating
 * another policy store or retaining browsing history. */
final class BrowserSitePermissionIndex {
    private static final String PREFIX="site_device_block:";
    private BrowserSitePermissionIndex(){}

    static SortedSet<String> blockedOrigins(Map<String,?> preferences,Predicate<String> exactOrigin){
        SortedSet<String> origins=new TreeSet<>();
        if(preferences==null)return origins;
        for(Map.Entry<String,?> item:preferences.entrySet()){
            String key=item.getKey();
            if(key==null||!key.startsWith(PREFIX)||Boolean.FALSE.equals(item.getValue())||item.getValue()==null)continue;
            String origin=key.substring(PREFIX.length());
            // Wrong-type values are effectively blocked by the existing
            // permission lookup; the owner is able to repair that exception.
            if(exactOrigin.test(origin))origins.add(origin);
        }
        return origins;
    }
}
