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
    // Only names observed from a previous process can be removed through
    // ProfileStore. AndroidX forbids deleting a profile loaded in this process.
    private static final Set<String> staleNames=new HashSet<>(),createdBeforeScan=new HashSet<>();
    private static boolean scannedPreviousProcess;
    private static final java.util.regex.Pattern PRIVATE_NAME=java.util.regex.Pattern.compile(
        "asterion-private-[0-9a-f]{8}-[0-9a-f]{4}-4[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}");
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
        if(scannedPreviousProcess&&staleNames.isEmpty())return;
        try{
            // A provider can still delete unloaded old profiles even if its
            // in-memory browsing-data removal feature is now unavailable.
            if(!WebViewFeature.isFeatureSupported(WebViewFeature.MULTI_PROFILE))return;
            ProfileStore store=ProfileStore.getInstance();
            if(!scannedPreviousProcess){
                for(String name:store.getAllProfileNames()){
                    if(name!=null&&PRIVATE_NAME.matcher(name).matches()&&!live.containsKey(name)&&
                        !retired.containsKey(name)&&!reserved.contains(name)&&!createdBeforeScan.contains(name))staleNames.add(name);
                }
                scannedPreviousProcess=true;createdBeforeScan.clear();
            }
            for(String name:new ArrayList<>(staleNames)){
                if(live.containsKey(name)||retired.containsKey(name)||reserved.contains(name))continue;
                try{
                    // true = deletion requested (possibly asynchronous); false =
                    // already absent. An exception is neither: retain for retry.
                    store.deleteProfile(name);
                    staleNames.remove(name);
                }catch(RuntimeException pending){}
            }
        }catch(RuntimeException ignored){
            // Opening/listing the store is also retried before a new private session.
        }
    }
    static String newName(){
        cleanPreviousProcess();
        String name=PREFIX+UUID.randomUUID();reserved.add(name);
        if(!scannedPreviousProcess)createdBeforeScan.add(name);
        return name;
    }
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
