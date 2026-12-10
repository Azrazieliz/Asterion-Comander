package com.asterion.control;

import android.webkit.WebView;
import androidx.webkit.Profile;
import androidx.webkit.ProfileStore;
import androidx.webkit.WebStorageCompat;
import androidx.webkit.WebViewCompat;
import androidx.webkit.WebViewFeature;
import java.util.ArrayList;
import java.util.HashMap;
import java.util.HashSet;
import java.util.Map;
import java.util.Set;
import java.util.UUID;

/** Actual WebView profile isolation; no global CookieManager/cache deletion.
 * All lifecycle operations and the purge callback run on the UI thread. */
final class BrowserPrivateProfiles {
    private static final String PREFIX="asterion-private-";
    private static final Map<String,Session> live=new HashMap<>(),retired=new HashMap<>();
    private static final Set<String> reserved=new HashSet<>();
    private static boolean scannedPreviousProcess;
    private static final class Session{
        final Profile profile;
        int views=1;
        boolean clearing;
        Runnable onCleared;
        Session(Profile profile){this.profile=profile;}
    }
    private BrowserPrivateProfiles(){}
    static boolean supported(){
        try{return WebViewFeature.isFeatureSupported(WebViewFeature.MULTI_PROFILE)&&
            WebViewFeature.isFeatureSupported(WebViewFeature.DELETE_BROWSING_DATA);}
        catch(RuntimeException unavailable){return false;}
    }
    static void cleanPreviousProcess(){
        for(String name:new ArrayList<>(retired.keySet())){
            Session session=retired.get(name);
            if(session!=null)try{purge(name,session);}catch(RuntimeException ignored){}
        }
        if(scannedPreviousProcess)return;
        try{
            // A provider can still delete unloaded old profiles even if its
            // in-memory browsing-data removal feature is now unavailable.
            if(!WebViewFeature.isFeatureSupported(WebViewFeature.MULTI_PROFILE))return;
            ProfileStore store=ProfileStore.getInstance();
            for(String name:new ArrayList<>(store.getAllProfileNames())){
                if(name.startsWith(PREFIX)&&!live.containsKey(name)&&!retired.containsKey(name)&&!reserved.contains(name)){
                    try{store.deleteProfile(name);}catch(RuntimeException ignored){}
                }
            }
            scannedPreviousProcess=true;
        }catch(RuntimeException ignored){
            // A temporary failure opening the store is retried next time the
            // browser opens, before creating any new private profile.
        }
    }
    static String newName(){String name=PREFIX+UUID.randomUUID();reserved.add(name);return name;}
    static void dropUnopened(String name){reserved.remove(name);}
    static void attach(WebView view,String name){
        if(!supported()||name==null||!name.startsWith(PREFIX))throw new IllegalStateException("Private WebView profiles unavailable");
        Session session=live.get(name);
        if(session==null&&!reserved.remove(name))throw new IllegalStateException("Private profile is not live or newly reserved");
        // Must occur before navigation, settings access, or getProfile.
        WebViewCompat.setProfile(view,name);
        Profile actual=WebViewCompat.getProfile(view);
        if(!name.equals(actual.getName()))throw new IllegalStateException("Private profile was not attached");
        if(session==null)live.put(name,new Session(actual));
        else session.views++;
    }
    static void released(String name,Runnable done){
        if(name==null)return;
        Session session=live.get(name);
        if(session==null||--session.views>0)return;
        live.remove(name);
        session.onCleared=done;
        retired.put(name,session);
        purge(name,session);
    }
    private static void purge(String name,Session session){
        if(session.clearing)return;
        session.clearing=true;
        try{
            // Retain the retired profile until the provider confirms the
            // profile-local wipe. Keep no user content or view references.
            WebStorageCompat.deleteBrowsingData(session.profile.getWebStorage(),()->{
                if(retired.get(name)!=session)return;
                retired.remove(name);
                if(session.onCleared!=null)session.onCleared.run();
            });
        }catch(RuntimeException unavailable){
            session.clearing=false;
            throw unavailable;
        }
    }
}
