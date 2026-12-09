package com.asterion.control;

import android.webkit.ServiceWorkerClient;
import android.webkit.ServiceWorkerController;
import android.webkit.WebResourceRequest;
import android.webkit.WebResourceResponse;
import android.webkit.WebView;
import androidx.webkit.WebViewCompat;
import androidx.webkit.WebViewFeature;
import java.io.ByteArrayInputStream;
import java.util.*;
import java.util.concurrent.ConcurrentHashMap;
import java.util.function.Supplier;

/** Profile-local service-worker interception. Never borrow another profile,
 * foreground tab or guessed origin as the initiating document. */
final class BrowserWorkerShield {
    private static final String DEFAULT="@ordinary";
    private static final class Page {
        final Supplier<String> url;
        final Runnable blocked;
        Page(Supplier<String> url,Runnable blocked){this.url=url;this.blocked=blocked;}
    }
    private static final class Scope {
        final ServiceWorkerController controller;
        final Map<WebView,Page> pages=new ConcurrentHashMap<>();
        Scope(ServiceWorkerController controller){this.controller=controller;}
    }
    private final Map<String,Scope> scopes=new HashMap<>();
    private final BrowserProtection protection;
    BrowserWorkerShield(BrowserProtection protection){this.protection=protection;}
    private static String scope(String profile){return profile==null?DEFAULT:profile;}
    private static WebResourceResponse onionDenied(WebResourceRequest request){
        // The ordinary WebView, including its workers, must not resolve an
        // onion address outside the independently isolated Tor transport.
        return TorRoutePolicy.onionHost(request.getUrl().toString())?
            new WebResourceResponse("text/plain","UTF-8",403,"Tor route required",
                Collections.singletonMap("Cache-Control","no-store"),new ByteArrayInputStream(new byte[0])):null;
    }
    static String exactReferrer(Map<String,String> headers){
        if(headers==null)return "";
        String referrer="";
        for(Map.Entry<String,String> entry:headers.entrySet()){
            if(entry.getKey()!=null&&entry.getKey().equalsIgnoreCase("Referer")){
                if(!referrer.isEmpty()&&!referrer.equals(entry.getValue()))return "";
                referrer=entry.getValue()==null?"":entry.getValue();
            }
        }
        try{
            java.net.URI u=java.net.URI.create(referrer);
            if(u.getHost()==null||u.getRawUserInfo()!=null||u.getRawFragment()!=null||
                !("http".equalsIgnoreCase(u.getScheme())||"https".equalsIgnoreCase(u.getScheme())))return "";
            return referrer;
        }catch(IllegalArgumentException invalid){return "";}
    }
    private WebResourceResponse intercept(Scope scope,WebResourceRequest request){
        if(request==null)return null;
        WebResourceResponse onion=onionDenied(request);
        if(onion!=null)return onion;
        String referrer=exactReferrer(request.getRequestHeaders());
        if(referrer.isEmpty())return null;
        List<Page> exact=new ArrayList<>();
        for(Page page:scope.pages.values()){
            String value=page.url.get();
            if(referrer.equals(value))exact.add(page);
        }
        // A worker can outlive its document and omit/refine its Referer.
        // Do not guess its page from an origin, stale foreground tab or URL.
        if(exact.isEmpty())return null;
        WebResourceResponse denied=protection.intercept(request,referrer);
        if(denied!=null&&exact.size()==1)exact.get(0).blocked.run();
        return denied;
    }
    void attach(WebView view,String profile,Supplier<String> page,Runnable blocked){
        String key=scope(profile);
        try{
            Scope existing=scopes.get(key);
            if(existing==null){
                ServiceWorkerController controller;
                if(WebViewFeature.isFeatureSupported(WebViewFeature.MULTI_PROFILE)){
                    controller=WebViewCompat.getProfile(view).getServiceWorkerController();
                }else{
                    // Private profiles are unavailable without MULTI_PROFILE.
                    if(profile!=null)return;
                    controller=ServiceWorkerController.getInstance();
                }
                Scope fresh=new Scope(controller);
                controller.setServiceWorkerClient(new ServiceWorkerClient(){
                    @Override public WebResourceResponse shouldInterceptRequest(WebResourceRequest request){
                        return intercept(fresh,request);
                    }
                });
                scopes.put(key,fresh);existing=fresh;
            }
            existing.pages.put(view,new Page(page,blocked));
        }catch(RuntimeException unavailable){
            // Older WebView providers may not expose interception. Preserve
            // browsing and its normal per-view shield; never fake a count.
            android.util.Log.w("ControlBrowser","Profile worker shield unavailable");
        }
    }
    void detach(WebView view,String profile){
        String key=scope(profile);Scope existing=scopes.get(key);
        if(existing==null)return;
        existing.pages.remove(view);
        if(!existing.pages.isEmpty())return;
        scopes.remove(key);
        try{
            // A background worker may survive the Activity. Retain the Tor
            // prohibition without retaining the Activity, tabs or URLs.
            existing.controller.setServiceWorkerClient(new ServiceWorkerClient(){
                @Override public WebResourceResponse shouldInterceptRequest(WebResourceRequest request){
                    return request==null?null:onionDenied(request);
                }
            });
        }catch(RuntimeException ignored){}
    }
}
