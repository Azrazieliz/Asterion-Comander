package com.asterion.control;

import android.content.Context;
import android.content.SharedPreferences;
import android.webkit.WebView;
import androidx.webkit.Profile;
import androidx.webkit.ProfileStore;
import androidx.webkit.WebStorageCompat;
import androidx.webkit.WebViewCompat;
import java.util.ArrayList;
import java.util.HashMap;
import java.util.List;
import java.util.Map;
import java.util.UUID;

/** Persistent owner-created WebView identities, distinct from both the
 * default profile and disposable private UUIDs. UI-thread lifecycle only;
 * no named identity contents or cookies are copied into another profile. */
final class BrowserIdentityProfiles {
    private static final String PREFIX="asterion-identity-",LABEL="named_profile:",DELETED="named_profile_delete:";
    private static final java.util.regex.Pattern NAME=java.util.regex.Pattern.compile(
        "asterion-identity-[0-9a-f]{8}-[0-9a-f]{4}-4[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}");
    private static final Map<String,Loaded> loaded=new HashMap<>();
    // Read on worker threads solely to stop requests from a retired identity.
    private static final java.util.Set<String> retired=java.util.concurrent.ConcurrentHashMap.newKeySet();
    private static final java.util.Set<String> wiped=java.util.concurrent.ConcurrentHashMap.newKeySet();
    private BrowserIdentityProfiles(){}
    record Identity(String name,String label){}
    private static final class Loaded{
        final Profile actual;int views;boolean clearing;
        Loaded(Profile actual){this.actual=actual;}
    }
    static boolean named(String name){return name!=null&&NAME.matcher(name).matches();}
    static boolean retired(String name){return named(name)&&retired.contains(name);}
    static boolean supported(){return BrowserPrivateProfiles.supported();}
    static Identity current(SharedPreferences preferences,String name){
        if(!named(name)||retired(name)||preferences.contains(DELETED+name))return null;
        try{String label=preferences.getString(LABEL+name,null);return label==null?null:new Identity(name,checkedLabel(label));}
        catch(RuntimeException invalid){return null;}
    }
    static List<Identity> list(SharedPreferences preferences){
        ArrayList<Identity> values=new ArrayList<>();
        for(String key:preferences.getAll().keySet())if(key.startsWith(LABEL)){
            Identity identity=current(preferences,key.substring(LABEL.length()));if(identity!=null)values.add(identity);
        }
        values.sort(java.util.Comparator.comparing(Identity::label,String.CASE_INSENSITIVE_ORDER).thenComparing(Identity::name));
        return List.copyOf(values);
    }
    static String checkedLabel(String label){
        if(label==null||label.isBlank()||label.length()>80||label.codePoints().anyMatch(c->Character.isISOControl(c)||c==0x2028||c==0x2029))
            throw new IllegalArgumentException("Use a nonempty identity name of up to 80 characters.");
        return label.strip();
    }
    static Identity create(SharedPreferences preferences,String label){
        if(!supported())throw new IllegalStateException("This WebView cannot isolate named identities.");
        label=checkedLabel(label);
        for(Identity existing:list(preferences))if(existing.label().equalsIgnoreCase(label))
            throw new IllegalArgumentException("That identity name already exists.");
        String name=PREFIX+UUID.randomUUID();
        if(!preferences.edit().putString(LABEL+name,label).commit()){
            preferences.edit().remove(LABEL+name).commit();throw new IllegalStateException("Identity name could not be saved.");
        }
        return new Identity(name,label);
    }
    static SharedPreferences permissions(Context context,String name){
        if(!named(name))throw new SecurityException("Named identity policy required");
        return context.getSharedPreferences("asterion_browser_identity_permission_"+name,Context.MODE_PRIVATE);
    }
    static void attach(WebView view,SharedPreferences preferences,String name){
        if(!supported()||current(preferences,name)==null)throw new IllegalStateException("Named identity unavailable.");
        // Profile must be attached before WebSettings, navigation or getProfile.
        WebViewCompat.setProfile(view,name);Profile actual=WebViewCompat.getProfile(view);
        if(!name.equals(actual.getName()))throw new SecurityException("Named WebView identity changed.");
        Loaded session=loaded.get(name);
        if(session==null){session=new Loaded(actual);loaded.put(name,session);}
        session.views++;
    }
    static final String THIRD_PARTY="third_party_cookies";
    static boolean thirdPartyRequested(Context context,String name){
        try{return permissions(context,name).getBoolean(THIRD_PARTY,false);}catch(RuntimeException unavailable){return false;}
    }
    static Boolean thirdPartyCookies(WebView view,String name){
        Loaded session=loaded.get(name);if(session==null||retired(name))return null;
        try{return name.equals(WebViewCompat.getProfile(view).getName())?session.actual.getCookieManager().acceptThirdPartyCookies(view):null;}
        catch(RuntimeException unavailable){return null;}
    }
    static boolean applyThirdPartyCookies(WebView view,String name,boolean allow){
        Loaded session=loaded.get(name);if(session==null||retired(name))return false;
        try{
            if(!name.equals(WebViewCompat.getProfile(view).getName()))return false;
            session.actual.getCookieManager().setAcceptThirdPartyCookies(view,allow);
        }
        catch(RuntimeException unavailable){/* verify actual policy below */}
        Boolean actual=thirdPartyCookies(view,name);return actual!=null&&actual==allow;
    }
    static void flush(String name){
        Loaded session=loaded.get(name);if(session!=null&&!retired(name))
            try{session.actual.getCookieManager().flush();}catch(RuntimeException unavailable){}
    }
    static void released(String name){
        Loaded session=loaded.get(name);if(session==null||session.views<=0)return;
        if(--session.views==0)flush(name);
    }
    static void flushLive(){
        for(var item:loaded.entrySet())if(!retired(item.getKey())&&item.getValue().views>0)
            flush(item.getKey());
    }
    /** Retire metadata before touching views. The durable tombstone prevents
     * an identity reopening after interrupted deletion. A new identity gets
     * a new UUID even if the owner later reuses the visible label. */
    static boolean retire(SharedPreferences preferences,Identity reviewed){
        if(reviewed==null||!reviewed.equals(current(preferences,reviewed.name())))return false;
        String name=reviewed.name();retired.add(name);
        return preferences.edit().remove(LABEL+name).putBoolean(DELETED+name,true).commit();
    }
    static int pendingCount(SharedPreferences preferences){
        int count=0;for(String key:preferences.getAll().keySet())if(key.startsWith(DELETED)&&named(key.substring(DELETED.length())))count++;
        return count;
    }
    /** Loaded ProfileStore entries cannot be removed in this process.
     * Wipe the exact unloaded-view profile first; keep tombstone until
     * the provider confirms the profile no longer exists on a later start. */
    static void purge(Context context,SharedPreferences preferences,String name,Runnable confirmed){
        if(!named(name)||!preferences.contains(DELETED+name))return;
        retired.add(name);
        Loaded session=loaded.get(name);
        if(session==null){cleanPending(context,preferences);if(!preferences.contains(DELETED+name))confirmed.run();return;}
        if(session.views!=0||session.clearing)return;
        if(wiped.contains(name)){confirmed.run();return;}
        try{
            session.clearing=true;
            WebStorageCompat.deleteBrowsingData(session.actual.getWebStorage(),()->{
                session.clearing=false;wiped.add(name);
                try{permissions(context,name).edit().clear().commit();}catch(RuntimeException unavailable){}
                confirmed.run();
            });
        }catch(RuntimeException notConfirmed){session.clearing=false;}
    }
    static void cleanPending(Context context,SharedPreferences preferences){
        for(String key:preferences.getAll().keySet()){
            if(!key.startsWith(DELETED))continue;
            String name=key.substring(DELETED.length());if(!named(name))continue;
            retired.add(name);
            if(loaded.containsKey(name))continue;
            try{
                if(!androidx.webkit.WebViewFeature.isFeatureSupported(androidx.webkit.WebViewFeature.MULTI_PROFILE))continue;
                ProfileStore store=ProfileStore.getInstance();
                if(store.getAllProfileNames().contains(name)){
                    store.deleteProfile(name);
                    if(store.getAllProfileNames().contains(name))continue;
                }
                if(permissions(context,name).edit().clear().commit())preferences.edit().remove(LABEL+name).remove(DELETED+name).commit();
            }catch(RuntimeException unavailable){/* keep tombstone and retry later */}
        }
    }
}
