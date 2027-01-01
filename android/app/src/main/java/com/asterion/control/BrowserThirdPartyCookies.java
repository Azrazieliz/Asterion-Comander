package com.asterion.control;

import android.content.SharedPreferences;
import android.webkit.CookieManager;
import android.webkit.WebView;
import java.util.IdentityHashMap;
import java.util.List;
import java.util.Map;

/** Normal Browser's per-WebView third-party-cookie preference. Android's
 * target-21+ default is blocked; no existing cookie values are read or
 * removed. Callers must never include a private-profile view. */
final class BrowserThirdPartyCookies {
    static final String KEY="normal_third_party_cookies";
    private BrowserThirdPartyCookies(){}

    static boolean requested(SharedPreferences preferences){
        try{return preferences.getBoolean(KEY,false);}
        catch(ClassCastException unreadable){return false;}
    }
    static Boolean actual(WebView view){
        try{return CookieManager.getInstance().acceptThirdPartyCookies(view);}
        catch(RuntimeException unavailable){return null;}
    }
    static boolean apply(WebView view,boolean allow){
        try{CookieManager.getInstance().setAcceptThirdPartyCookies(view,allow);}
        catch(RuntimeException unavailable){/* Recheck whether the requested state was already active. */}
        Boolean actual=actual(view);
        return actual!=null&&actual==allow;
    }

    record Change(boolean saved,boolean restored){}

    /** Apply and verify the actual view policies first. Persist only after
     * every supplied regular view accepts the new preference. On failure,
     * restore the exact prior per-view settings without modifying cookies. */
    static Change configure(SharedPreferences preferences,List<WebView> normalViews,boolean allow){
        boolean wasPresent=preferences.contains(KEY),previousPreference=requested(preferences);
        Map<WebView,Boolean> previous=new IdentityHashMap<>();
        for(WebView view:normalViews){
            Boolean actual=actual(view);
            if(actual==null)return new Change(false,true);
            previous.put(view,actual);
        }
        boolean applied=true;
        for(Map.Entry<WebView,Boolean> old:previous.entrySet()){
            if(old.getValue()!=allow&&!apply(old.getKey(),allow)){applied=false;break;}
        }
        boolean restored=true;
        if(applied){
            try{
                if(preferences.edit().putBoolean(KEY,allow).commit()&&preferences.contains(KEY)&&
                    preferences.getBoolean(KEY,!allow)==allow)return new Change(true,true);
            }catch(RuntimeException unavailable){/* Roll back the view policies and the stored preference below. */}
            // commit() can fail after modifying SharedPreferences' in-memory
            // map. Restore its previous effective preference as well.
            try{
                SharedPreferences.Editor rollback=preferences.edit();
                if(wasPresent)rollback.putBoolean(KEY,previousPreference);else rollback.remove(KEY);
                restored=rollback.commit()&&(wasPresent?
                    preferences.contains(KEY)&&preferences.getBoolean(KEY,!previousPreference)==previousPreference:
                    !preferences.contains(KEY));
            }catch(RuntimeException unavailable){restored=false;}
        }
        for(Map.Entry<WebView,Boolean> old:previous.entrySet()){
            Boolean now=actual(old.getKey());
            if(now==null||!now.equals(old.getValue()))if(!apply(old.getKey(),old.getValue()))restored=false;
        }
        return new Change(false,restored);
    }
}
