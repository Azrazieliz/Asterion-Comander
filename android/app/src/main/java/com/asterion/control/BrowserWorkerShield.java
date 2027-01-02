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
        final BrowserProtection policy;
        final Supplier<String> url;
        final Runnable blocked;
        Page(BrowserProtection policy,Supplier<String> url,Runnable blocked){this.policy=policy;this.url=url;this.blocked=blocked;}
    }
    private static final class Scope {
        final ServiceWorkerController controller;
        final Map<WebView,Page> pages=new ConcurrentHashMap<>();
        final boolean privateProfile;final String profileName;
        volatile boolean retired;
        Scope(ServiceWorkerController controller,String profileName){this.controller=controller;this.profileName=profileName;this.privateProfile=profileName!=null;}
    }
    // Profile controllers are process-global. Keep a single broker per
    // actual profile; no individual Activity owns or replaces that client.
    // The map is mutated on main by attach/detach. Worker callbacks consume
    // the concurrent page map and the retirement flag of their own Scope.
    private static final Map<String,Scope> scopes=new HashMap<>();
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
    private static WebResourceResponse closedPrivateProfile(){
        return new WebResourceResponse("text/plain","UTF-8",410,"Private browser profile closed",
            Collections.singletonMap("Cache-Control","no-store"),new ByteArrayInputStream(new byte[0]));
    }
    private static WebResourceResponse pendingNormalClear(){
        return BrowserActivity.normalWebsiteDataClearPending()?
            new WebResourceResponse("text/plain","UTF-8",503,"Normal Browser website data clearing",
                Collections.singletonMap("Cache-Control","no-store"),new ByteArrayInputStream(new byte[0])):null;
    }
    private static final ServiceWorkerClient RETIRED_PRIVATE_CLIENT=new ServiceWorkerClient(){
        @Override public WebResourceResponse shouldInterceptRequest(WebResourceRequest request){
            return request==null?null:closedPrivateProfile();
        }
    };
    private static final ServiceWorkerClient ORDINARY_GUARD=new ServiceWorkerClient(){
        @Override public WebResourceResponse shouldInterceptRequest(WebResourceRequest request){
            if(request==null)return null;
            WebResourceResponse clearing=pendingNormalClear();
            return clearing==null?onionDenied(request):clearing;
        }
    };
    private static WebResourceResponse guardedWorkerResult(Scope scope,WebResourceResponse result){
        if(BrowserIdentityProfiles.retired(scope.profileName))return closedPrivateProfile();
        if(scope.privateProfile)return scope.retired?closedPrivateProfile():result;
        WebResourceResponse clearing=pendingNormalClear();
        return clearing==null?result:clearing;
    }
    private static WebResourceResponse intercept(Scope scope,WebResourceRequest request){
        if(request==null)return null;
        WebResourceResponse fenced=guardedWorkerResult(scope,null);
        if(fenced!=null)return fenced;
        WebResourceResponse onion=onionDenied(request);
        if(onion!=null)return onion;
        String referrer=BrowserNavigationPolicy.exactWorkerReferrer(request.getRequestHeaders());
        if(referrer.isEmpty())return guardedWorkerResult(scope,null);
        BrowserNavigationPolicy.WorkerContext<Page> context=new BrowserNavigationPolicy.WorkerContext<>(referrer);
        Page policyOwner=null;
        for(Page page:scope.pages.values())if(context.include(page,page.url.get())){
            if(policyOwner==null)policyOwner=page;
            // Browser Activities share their browser-process policy. Reject
            // any foreign policy attached to the same apparent context.
            else if(policyOwner.policy!=page.policy)return guardedWorkerResult(scope,null);
        }
        String document=context.document();
        if(document==null||policyOwner==null||!document.equals(policyOwner.url.get())||!scope.pages.containsValue(policyOwner))return guardedWorkerResult(scope,null);
        WebResourceResponse denied=policyOwner.policy.interceptWorker(request,document);
        WebResourceResponse result=guardedWorkerResult(scope,denied);
        // Temporary clearing and retirement are not ad-block decisions.
        Page exact=context.uniqueSource();
        if(result==denied&&denied!=null&&exact!=null&&document.equals(exact.url.get())&&scope.pages.containsValue(exact))exact.blocked.run();
        return result;
    }
    void attach(WebView view,String profile,Supplier<String> page,Runnable blocked){
        String key=scope(profile);
        try{
            Scope existing=scopes.get(key);
            if(existing==null){
                ServiceWorkerController controller;
                if(WebViewFeature.isFeatureSupported(WebViewFeature.MULTI_PROFILE)){
                    androidx.webkit.Profile attached=WebViewCompat.getProfile(view);
                    if(profile!=null&&!profile.equals(attached.getName()))return;
                    controller=attached.getServiceWorkerController();
                }else{
                    // Private profiles are unavailable without MULTI_PROFILE.
                    if(profile!=null)return;
                    controller=ServiceWorkerController.getInstance();
                }
                Scope fresh=new Scope(controller,profile);
                controller.setServiceWorkerClient(new ServiceWorkerClient(){
                    @Override public WebResourceResponse shouldInterceptRequest(WebResourceRequest request){
                        return intercept(fresh,request);
                    }
                });
                scopes.put(key,fresh);existing=fresh;
            }
            existing.pages.put(view,new Page(protection,page,blocked));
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
        existing.retired=true;
        try{
            // Workers can survive their last WebView until storage cleanup
            // finishes. Only the retired private profile stops all new
            // fetches; ordinary browsing retains its independent Tor guard.
            existing.controller.setServiceWorkerClient(existing.privateProfile?RETIRED_PRIVATE_CLIENT:ORDINARY_GUARD);
        }catch(RuntimeException ignored){
            // If replacement is unavailable, the old callback already sees
            // the retired flag and blocks private traffic without any tabs.
        }
    }
}
