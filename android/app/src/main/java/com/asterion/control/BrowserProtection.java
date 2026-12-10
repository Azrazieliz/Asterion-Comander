package com.asterion.control;

import android.content.Context;
import android.content.SharedPreferences;
import android.net.Uri;
import android.os.Handler;
import android.os.Looper;
import android.webkit.WebResourceRequest;
import android.webkit.WebResourceResponse;
import android.webkit.WebView;
import org.json.JSONObject;
import java.io.*;
import java.net.HttpURLConnection;
import java.net.URL;
import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;
import java.util.*;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;
import java.util.concurrent.atomic.AtomicReference;

/**
 * Browser network shield owned by Browser, not by Downloader. Downloads genuine
 * EasyList and EasyPrivacy over HTTPS. Scoped hostname and URL rules and a
 * bounded domain-scoped cosmetic CSS subset are enforced by the same subscription.
 * Unsupported ABP procedures/scriptlets, in-stream ads and opaque
 * service-worker traffic are NOT represented as blocked.
 * Report actual intercepted requests only; hidden elements are not counted as
 * network requests.
 */
final class BrowserProtection {
    interface Listener { void updated(boolean success, String message); }
    private static final String PREF="asterion_browser_filters_v1";
    private static final String[] SOURCES={
        "https://easylist.to/easylist/easylist.txt",
        "https://easylist.to/easylist/easyprivacy.txt"};
    private static final String[] CACHE={"easylist.txt","easyprivacy.txt"};
    private static final int MAX_SOURCE=10*1024*1024;
    private static final int MIN_RULES=1200;
    private static final long REFRESH_MS=24L*60*60*1000;
    private static final Set<String> SEED=new HashSet<>(Arrays.asList(
        "doubleclick.net","googlesyndication.com","googleadservices.com",
        "adnxs.com","criteo.com","taboola.com","outbrain.com",
        "scorecardresearch.com","pubmatic.com","rubiconproject.com",
        "casalemedia.com","adsrvr.org","smartadserver.com",
        "quantserve.com","adsafeprotected.com"));
    private static final ExecutorService WORK=Executors.newSingleThreadExecutor(r->{
        Thread t=new Thread(r,"asterion-filter-subscriptions");
        t.setDaemon(true);
        return t;
    });
    private static final ExecutorService VISUAL=Executors.newSingleThreadExecutor(r->{
        Thread t=new Thread(r,"asterion-cosmetic-filter-css");
        t.setDaemon(true);
        return t;
    });
    private final SharedPreferences pref;
    private final File folder;
    private static BrowserProtection processPolicy;
    private static BrowserSiteBoundary bundledSites;
    // Main-looper registrations, with explicit removal when a view owner closes.
    private final Set<Runnable> observers=Collections.newSetFromMap(new WeakHashMap<>());
    private boolean observationQueued;
    private final BrowserSiteBoundary sites;
    private final AtomicReference<Rules> active;
    private volatile boolean enabled;
    private volatile boolean updating;
    private volatile boolean recoveredCache;
    private volatile long recoveredAt;
    // Accessed only on the main looper. Weak keys do not retain closed tabs.
    private static final class VisualJob {
        final long id;
        final String page;
        final Rules rules;
        final boolean enabled;
        VisualJob(long id,String page,Rules rules,boolean enabled){
            this.id=id;this.page=page;this.rules=rules;this.enabled=enabled;
        }
    }
    private final Map<WebView,VisualJob> visualGenerations=new WeakHashMap<>();
    private static final class VisualWork {
        volatile VisualJob requested;
        boolean inFlight; // main looper only
    }
    private final Map<WebView,VisualWork> visualWork=new WeakHashMap<>();
    private long visualSequence;
    private static final String VISUAL_KEY="__asterionCosmeticV2";

    private static final class Rules {
        final boolean loaded;
        final BrowserNetworkRules.Book network;
        final BrowserCosmeticFilters.Book cosmetic;
        Rules(boolean cached,BrowserNetworkRules.Book networkRules,
              BrowserCosmeticFilters.Book cosmeticRules){
            loaded=cached;network=networkRules;cosmetic=cosmeticRules;
        }
    }
    private static final class Builder {
        final BrowserNetworkRules.Builder network;
        final BrowserCosmeticFilters.Builder cosmetics=new BrowserCosmeticFilters.Builder();
        int parsed=0;
        Builder(BrowserSiteBoundary sites){network=new BrowserNetworkRules.Builder(sites);}
        void accept(String line) {
            String rule=line.trim();
            if(rule.startsWith("!")||rule.startsWith("["))return;
            cosmetics.accept(rule);
            if(network.accept(rule))parsed++;
        }
        Rules build(){return new Rules(true,network.build(),cosmetics.build());}
    }
    /** All tabs and Activity instances in the browser process use the same
     * verified rule generation, owner settings and subscription refresh slot.
     * Keep only application storage/asset references, never the first Activity. */
    static synchronized BrowserProtection forBrowserProcess(Context context){
        if(processPolicy==null){
            Context application=context.getApplicationContext();
            processPolicy=new BrowserProtection(application.getSharedPreferences(PREF,Context.MODE_PRIVATE),
                new File(application.getFilesDir(),"browser-subscriptions"),loadBundledSites(application));
        }
        return processPolicy;
    }
    void addObserver(Runnable observer){observers.add(observer);}
    void removeObserver(Runnable observer){observers.remove(observer);}
    private void stateChanged(){
        if(Looper.myLooper()!=Looper.getMainLooper()){
            new Handler(Looper.getMainLooper()).post(this::stateChanged);
            return;
        }
        if(observationQueued)return;
        observationQueued=true;
        new Handler(Looper.getMainLooper()).post(()->{
            observationQueued=false;
            for(Runnable observer:new ArrayList<>(observers))
                if(observers.contains(observer))observer.run();
        });
    }
    private static synchronized BrowserSiteBoundary loadBundledSites(Context context){
        if(bundledSites==null){
            try{bundledSites=BrowserSiteBoundary.readPinned(context.getAssets().open(BrowserSiteBoundary.ASSET));}
            catch(IOException unavailable){bundledSites=BrowserSiteBoundary.unavailable();}
            if(!bundledSites.isLoaded())android.util.Log.w("ControlBrowser","Pinned site-boundary asset unavailable; scoped filtering degraded");
        }
        return bundledSites;
    }
    BrowserProtection(SharedPreferences preferences,File cacheFolder){
        this(preferences,cacheFolder,BrowserSiteBoundary.unavailable());
    }
    private BrowserProtection(SharedPreferences preferences,File cacheFolder,BrowserSiteBoundary siteBoundaries){
        pref=Objects.requireNonNull(preferences);
        folder=Objects.requireNonNull(cacheFolder);
        sites=siteBoundaries;
        active=new AtomicReference<>(new Rules(false,new BrowserNetworkRules.Builder(sites).build(),
            new BrowserCosmeticFilters.Builder().build()));
        enabled=pref.getBoolean("enabled",true);
        loadCached();
    }
    boolean isEnabled(){return enabled;}
    void setEnabled(boolean newValue){
        if(enabled==newValue)return;
        enabled=newValue;
        pref.edit().putBoolean("enabled",newValue).apply();
        stateChanged();
    }
    boolean isUpdating(){return updating;}
    boolean subscriptionsLoaded(){return active.get().loaded;}
    int domainRules(){return active.get().network.count()+SEED.size();}
    long lastUpdated(){return recoveredCache?recoveredAt:pref.getLong("updated_ms",0);}
    boolean recoveredSubscriptions(){return recoveredCache;}
    String sourceDigest(){return pref.getString("lists_sha256","");}
    String updateError(){
        String update=pref.getString("update_error","");
        if(sites.isLoaded())return update;
        return (update.isEmpty()?"":update+" · ")+"Site-boundary list unavailable; some request-scope rules are inactive";
    }
    private static String host(String raw){
        if(raw==null)return "";
        try{
            Uri uri=Uri.parse(raw);
            String scheme=uri.getScheme();
            if(!"http".equalsIgnoreCase(scheme)&&
               !"https".equalsIgnoreCase(scheme))return "";
            String value=uri.getHost();
            return value==null?"":value.toLowerCase(Locale.ROOT);
        }catch(Exception error){return "";}
    }
    // Hash-based suffix lookup: even 94k actual EasyList/EasyPrivacy domain
    // entries are checked in O(hostname labels), not O(rule-list length).
    private static boolean matchesRule(Set<String> rules,String host){
        if(rules.contains(host))return true;
        for(int i=host.indexOf('.');i>=0;i=host.indexOf('.',i+1))
            if(rules.contains(host.substring(i+1)))return true;
        return false;
    }
    boolean isAllowedSite(String page){
        String h=host(page);
        return !h.isEmpty()&&pref.getBoolean("allow:"+h,false);
    }
    void allowSite(String page,boolean value){
        String h=host(page);
        if(h.isEmpty()||h.length()>180)throw new IllegalArgumentException("No valid site");
        if(pref.getBoolean("allow:"+h,false)==value)return;
        pref.edit().putBoolean("allow:"+h,value).apply();
        stateChanged();
    }
    private boolean blocks(String resource,String rulePage,String tabPage,String type,boolean navigation){
        // An owner exception for the visited site remains authoritative for
        // the entire tab, even when an embedded frame supplied the referrer.
        if(!enabled||isAllowedSite(tabPage))return false;
        String target=host(resource),origin=host(rulePage);
        if(target.isEmpty()||origin.isEmpty())return false;
        Rules rules=active.get();
        // Whole-document exceptions need the document actually associated
        // with this view. A network referrer may be reduced by policy, and is
        // not equivalent to a committed frame address.
        if(rules.network.documentAllowed(tabPage))return false;
        boolean suppressGeneric=rules.network.genericBlocksDisabled(tabPage);
        int decision=rules.network.decision(resource,rulePage,type,navigation,suppressGeneric);
        if(decision!=0)return decision>0;
        // The small bootstrap list remains third-party only.
        String canonical=BrowserSiteBoundary.canonicalHost(target);
        return !suppressGeneric&&canonical!=null&&matchesRule(SEED,canonical)&&
            sites.canonicalParty(canonical,BrowserSiteBoundary.canonicalHost(origin))==BrowserSiteBoundary.Party.THIRD;
    }
    boolean blocks(String resource,String page){
        return blocks(resource,page,page,"",true);
    }
    WebResourceResponse intercept(WebResourceRequest req,String tabPage){
        if(req==null||req.isForMainFrame())return null;
        Map<String,String> headers=req.getRequestHeaders();
        return interceptResource(req,BrowserNavigationPolicy.resourceRulePage(tabPage,headers),tabPage,headers);
    }
    WebResourceResponse interceptWorker(WebResourceRequest req,String committedPage){
        if(req==null||req.isForMainFrame())return null;
        // WorkerShield has already bound the wire referrer to this exact
        // committed profile document. Do not resolve it a second time.
        return interceptResource(req,committedPage,committedPage,req.getRequestHeaders());
    }
    private WebResourceResponse interceptResource(WebResourceRequest req,String rulePage,String tabPage,
            Map<String,String> headers){
        if(!blocks(req.getUrl().toString(),rulePage,tabPage,BrowserNetworkRules.requestType(headers),false))return null;
        return new WebResourceResponse("text/plain","UTF-8",403,
            "Blocked by Asterion Browser",
            Collections.singletonMap("Cache-Control","no-store"),
            new ByteArrayInputStream(new byte[0]));
    }
    /** Hide visual ad containers using the same verified filter subscriptions.
     * WebView has no browser-extension element-hiding API; safely inject only
     * a bounded CSS subset, never remote JavaScript or second provider logic.
     * Computing the matched CSS is off the UI thread and navigation-checked.
     */
    /** Cancel unfinished CSS deliveries on document replacement or closure. */
    void invalidateCosmetic(WebView view){
        visualGenerations.remove(view);
        VisualWork work=visualWork.get(view);
        if(work!=null)work.requested=null;
    }
    void applyCosmetic(WebView view,String page){
        if(view==null||page==null||!page.equals(view.getUrl()))return;
        Rules observed=active.get();
        String site=host(page);
        boolean apply=enabled&&!isAllowedSite(page)&&!site.isEmpty()&&
            !observed.network.documentAllowed(page);
        VisualJob prior=visualGenerations.get(view);
        if(prior!=null&&prior.rules==observed&&prior.page.equals(page)&&prior.enabled==apply)return;
        VisualJob job=new VisualJob(++visualSequence,page,observed,apply);
        visualGenerations.put(view,job);
        VisualWork work=visualWork.computeIfAbsent(view,unused->new VisualWork());
        work.requested=job;
        scheduleCosmeticBuild(view,work);
    }
    // A view gets one outstanding build regardless of how quickly it
    // navigates or the owner toggles shielding. A queued task snapshots
    // only the latest request when the shared CSS worker becomes free.
    private void scheduleCosmeticBuild(WebView view,VisualWork work){
        if(work.inFlight||work.requested==null)return;
        work.inFlight=true;
        java.lang.ref.WeakReference<WebView> target=new java.lang.ref.WeakReference<>(view);
        VISUAL.execute(()->{
            VisualJob job=work.requested;
            List<String> compiled=Collections.emptyList();
            boolean compiledSuccessfully=true;
            if(job!=null&&job.enabled&&target.get()!=null){
                try{
                    int exceptions=job.rules.network.hideExceptions(job.page);
                    compiled=job.rules.cosmetic.cssBatchesForHost(host(job.page),
                        (exceptions&BrowserNetworkRules.GENERIC_HIDE)==0,
                        (exceptions&BrowserNetworkRules.SPECIFIC_HIDE)==0);
                }catch(RuntimeException invalid){compiledSuccessfully=false;}
            }
            final List<String> batches=compiled;
            final boolean ready=compiledSuccessfully;
            new Handler(Looper.getMainLooper()).post(()->{
                WebView latestView=target.get();
                work.inFlight=false;
                if(latestView==null)return;
                if(work.requested!=job){scheduleCosmeticBuild(latestView,work);return;}
                work.requested=null;
                if(job==null)return;
                String page=job.page;long generation=job.id;Rules observed=job.rules;
                if(!ready||!visualCurrent(latestView,page,generation,observed)){
                    forgetUnfinishedCss(latestView,generation);
                    return;
                }
                // Replace a complete previous generation, even when the new
                // result is empty or shielding is disabled. Never leave an
                // observer restoring obsolete styles after a site allow.
                String reset="(function(){var old=window."+VISUAL_KEY+";"+
                    "if(old){if(old.observer)old.observer.disconnect();"+
                    "old.nodes.forEach(function(n){n.remove();});}"+
                    "var legacy=document.getElementById('asterion-cosmetic-shield-v1');"+
                    "if(legacy&&legacy.tagName==='STYLE'){if(legacy.__asterionObserver)legacy.__asterionObserver.disconnect();legacy.remove();}"+
                    "window."+VISUAL_KEY+"={generation:"+generation+",nodes:[],observer:null};"+
                    "})();";
                latestView.evaluateJavascript(reset,ignored->deliverCss(latestView,page,generation,observed,batches,0));
            });
        });
    }
    private boolean visualCurrent(WebView view,String page,long generation,Rules observed){
        VisualJob current=visualGenerations.get(view);
        return current!=null&&current.id==generation&&active.get()==observed&&page.equals(view.getUrl())&&
            current.enabled==(enabled&&!isAllowedSite(page)&&!host(page).isEmpty()&&!observed.network.documentAllowed(page));
    }
    private void forgetUnfinishedCss(WebView view,long generation){
        VisualJob current=visualGenerations.get(view);
        if(current!=null&&current.id==generation)invalidateCosmetic(view);
    }
    private void deliverCss(WebView view,String page,long generation,Rules observed,List<String> batches,int index){
        if(!visualCurrent(view,page,generation,observed)){
            forgetUnfinishedCss(view,generation);
            return;
        }
        if(!enabled||isAllowedSite(page)||observed.network.documentAllowed(page)||index>=batches.size())return;
        // A single sequential IPC chain avoids filling the renderer queue.
        // Every callback is tied to both document and rulebook generation.
        String js="(function(){var s=window."+VISUAL_KEY+";"+
            "if(!s||s.generation!=="+generation+")return false;"+
            "var root=document.head||document.documentElement;if(!root)return false;"+
            "var node=document.createElement('style');node.textContent="+JSONObject.quote(batches.get(index))+";"+
            "root.appendChild(node);s.nodes.push(node);"+
            "if(!s.observer&&typeof MutationObserver==='function'){"+
            "var observe=function(){s.observer.disconnect();"+
            "if(document.documentElement)s.observer.observe(document.documentElement,{childList:true});"+
            "if(document.head)s.observer.observe(document.head,{childList:true});};"+
            "s.observer=new MutationObserver(function(){"+
            "if(window."+VISUAL_KEY+"!==s){s.observer.disconnect();return;}"+
            "var parent=document.head||document.documentElement;if(!parent)return;"+
            "s.nodes.forEach(function(n){if(!n.isConnected)parent.appendChild(n);});observe();});observe();}"+
            "return true;})();";
        view.evaluateJavascript(js,result->{
            if("true".equals(result))deliverCss(view,page,generation,observed,batches,index+1);
            else if(visualCurrent(view,page,generation,observed))invalidateCosmetic(view);
        });
    }
    private Rules readCachedRules(File[] files)throws IOException{
        Builder builder=new Builder(sites);
        for(File file:files){
            try(BufferedReader reader=new BufferedReader(new InputStreamReader(
                    new FileInputStream(file),StandardCharsets.UTF_8))){
                for(String line;(line=reader.readLine())!=null;)builder.accept(line);
            }
        }
        Rules rules=builder.build();
        if(rules.network.count()<MIN_RULES)throw new IOException("Cached lists contain too few usable active rules");
        return rules;
    }
    private void loadCached(){
        if(!folder.isDirectory())return;
        try{
            active.set(readCachedRules(BrowserFilterCacheStore.activeFiles(folder,CACHE,MAX_SOURCE)));
            return;
        }catch(Exception invalid){/* Never mix a damaged active pair with legacy lists. */}
        try{
            File[] recovered=BrowserFilterCacheStore.recoverVerifiedFiles(folder,CACHE,MAX_SOURCE);
            Rules rules=readCachedRules(recovered);
            recoveredAt=recovered[0].getParentFile().lastModified();
            recoveredCache=true;
            active.set(rules);
            pref.edit().putString("update_error","Recovered verified previous generation; refresh required").apply();
        }catch(Exception unavailable){
            pref.edit().putString("update_error","Full subscription cache unavailable").apply();
        }
    }
    void refresh(boolean force,Listener callback){
        if(!force&&active.get().loaded&&!recoveredCache&&
           System.currentTimeMillis()-lastUpdated()<REFRESH_MS){
            if(callback!=null)new Handler(Looper.getMainLooper()).post(
                ()->callback.updated(false,"Lists already current"));
            return;
        }
        synchronized(this){
            if(updating){
                if(callback!=null)new Handler(Looper.getMainLooper()).post(
                    ()->callback.updated(false,"Update already running"));
                return;
            }
            updating=true;
        }
        stateChanged();
        WORK.execute(()->{
            String reason="Filter update unavailable";
            boolean success=false;
            File stageDirectory=null;
            try{
                stageDirectory=BrowserFilterCacheStore.newStagingDirectory(folder);
                Builder builder=new Builder(sites);
                MessageDigest hash=MessageDigest.getInstance("SHA-256");
                File[] staging=new File[SOURCES.length];
                for(int n=0;n<SOURCES.length;n++){
                    staging[n]=new File(stageDirectory,CACHE[n]);
                    HttpURLConnection http=(HttpURLConnection)new URL(SOURCES[n]).openConnection();
                    http.setInstanceFollowRedirects(false);
                    http.setConnectTimeout(12000);
                    http.setReadTimeout(20000);
                    try{
                        if(http.getResponseCode()!=200)
                            throw new IOException("Official list HTTP "+http.getResponseCode());
                        int length=0;
                        try(InputStream input=http.getInputStream();
                            FileOutputStream output=new FileOutputStream(staging[n])){
                            byte[] buffer=new byte[32768];
                            for(int read;(read=input.read(buffer))!=-1;){
                                length+=read;
                                if(length>MAX_SOURCE)throw new IOException("Filter too large");
                                output.write(buffer,0,read);
                            }
                            output.getFD().sync();
                        }
                        if(length<30000)throw new IOException("Filter payload unexpectedly short");
                    }finally{http.disconnect();}
                }
                for(File file:staging){
                    try(BufferedReader reader=new BufferedReader(new InputStreamReader(
                            new FileInputStream(file),StandardCharsets.UTF_8))){
                        for(String line;(line=reader.readLine())!=null;){
                            builder.accept(line);
                            hash.update(line.getBytes(StandardCharsets.UTF_8));
                            hash.update((byte)'\n');
                        }
                    }
                }
                Rules verified=builder.build();
                if(verified.network.count()<MIN_RULES)
                    throw new IOException("Downloaded lists contain too few usable active rules");
                // Publish one atomic generation pointer only after both
                // complete lists have been downloaded and parsed. A failed
                // refresh leaves the previous pair active across app restarts.
                BrowserFilterCacheStore.commit(folder,stageDirectory,CACHE,MAX_SOURCE);
                StringBuilder digest=new StringBuilder(64);
                for(byte value:hash.digest())
                    digest.append(String.format(Locale.ROOT,"%02x",value&255));
                // The verified pair is already committed to disk. A failure
                // of secondary display metadata must not keep the running
                // matcher on its bootstrap or obsolete rules.
                active.set(verified);
                recoveredCache=false;
                recoveredAt=0;
                success=true;
                boolean metadata=pref.edit().putLong("updated_ms",System.currentTimeMillis())
                    .putString("lists_sha256",digest.toString())
                    .putString("update_error","").commit();
                reason=metadata?"EasyList + EasyPrivacy updated":"Full filters active; update metadata could not be saved";
            }catch(Exception failure){
                String detail=failure.getMessage();
                reason=failure.getClass().getSimpleName()+(detail==null?"":": "+detail.substring(0,Math.min(detail.length(),120)));
                pref.edit().putString("update_error",reason).apply();
            }finally{
                BrowserFilterCacheStore.discardStaging(folder,stageDirectory,CACHE);
                synchronized(this){updating=false;}
            }
            stateChanged();
            final boolean completed=success;
            final String message=reason;
            if(callback!=null)new Handler(Looper.getMainLooper()).post(
                ()->callback.updated(completed,message));
        });
    }
}
