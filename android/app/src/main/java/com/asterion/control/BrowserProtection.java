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
import java.security.DigestInputStream;
import java.util.concurrent.CountDownLatch;
import java.util.*;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;
import java.util.concurrent.atomic.AtomicReference;

/**
 * Browser network shield owned by Browser, not by Downloader. Downloads genuine
 * EasyList and EasyPrivacy over HTTPS after activating a verified local pair.
 * Scoped hostname and URL rules and a
 * bounded domain-scoped cosmetic CSS subset are enforced by the same subscription.
 * Literal-text domain-scoped procedures use a fixed local interpreter.
 * Unsupported other procedures/scriptlets, in-stream ads and opaque
 * service-worker traffic are NOT represented as blocked.
 * Report actual intercepted requests only; hidden elements are not counted as
 * network requests.
 */
final class BrowserProtection {
    interface Listener { void updated(boolean success, String message); }
    private static final String PREF="asterion_browser_filters_v1";
    private static final String[] SOURCES={
        "https://easylist.to/easylist/easylist.txt",
        "https://easylist.to/easylist/easyprivacy.txt",
        "https://raw.githubusercontent.com/hagezi/dns-blocklists/main/adblock/pro.mini.txt"};
    private static final String[] LEGACY_CACHE={"easylist.txt","easyprivacy.txt"};
    private static final String[] CACHE={"easylist.txt","easyprivacy.txt","hagezi-pro-mini.txt"};
    private static final int MAX_SOURCE=10*1024*1024;
    private static final int MIN_RULES=1200;
    // The pinned sources each contain over 47k simple host filters alone.
    // A clipped response can look like valid text and still lose almost
    // everything. Keep the prior pair if either feed shrinks drastically.
    private static final int MIN_SUBSCRIPTION=40000;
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
    private static final String OWNER_RULES="ownerSiteRulesV1";
    private volatile BrowserOwnerSiteRules ownerRules;
    private final boolean ownerRulesReadable;
    private final File folder;
    private static BrowserProtection processPolicy;
    // Main-looper registrations, with explicit removal when a view owner closes.
    private final Set<Runnable> observers=Collections.newSetFromMap(new WeakHashMap<>());
    private boolean observationQueued;
    private volatile BrowserSiteBoundary sites=BrowserSiteBoundary.unavailable();
    private final AtomicReference<Rules> active;
    private volatile boolean enabled;
    private volatile boolean updating;
    // Only local, bounded work is allowed before this latch opens. No web
    // request ever waits for subscription downloads or a main-looper callback.
    private final CountDownLatch localReady=new CountDownLatch(1);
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

    private enum Origin { BASIC, BUNDLE, CACHE, RECOVERED, DOWNLOADED }
    /** Matcher and its receipt must always refer to the same generation. */
    private static final class Rules {
        final Origin origin;
        final long version,easyListVersion,easyPrivacyVersion,domainVersion,updated;
        final String digest;
        final BrowserNetworkRules.Book network;
        final BrowserCosmeticFilters.Book cosmetic;
        final BrowserProceduralCosmeticFilters.Book procedural;
        Rules(Origin origin,long easyListVersion,long easyPrivacyVersion,long domainVersion,long updated,String digest,Builder input){
            this.origin=origin;this.version=Math.min(easyListVersion,easyPrivacyVersion);this.easyListVersion=easyListVersion;this.easyPrivacyVersion=easyPrivacyVersion;this.domainVersion=domainVersion;this.updated=updated;this.digest=digest;
            network=input.network.build();cosmetic=input.cosmetics.build();procedural=input.procedural.build();
        }
    }
    private static final class Builder {
        final BrowserNetworkRules.Builder network;
        final BrowserCosmeticFilters.Builder cosmetics;
        final BrowserProceduralCosmeticFilters.Builder procedural;
        int parsed=0;
        Builder(BrowserSiteBoundary sites){
            network=new BrowserNetworkRules.Builder(sites);cosmetics=new BrowserCosmeticFilters.Builder(sites);
            procedural=new BrowserProceduralCosmeticFilters.Builder(sites);
        }
        void accept(String line) {
            String rule=line.trim();
            if(rule.startsWith("!")||rule.startsWith("["))return;
            cosmetics.accept(rule);procedural.accept(rule);
            if(network.accept(rule))parsed++;
        }
    }
    /** All tabs and Activity instances in the browser process use the same
     * verified rule generation, owner settings and subscription refresh slot.
     * Keep only application storage/asset references, never the first Activity. */
    static synchronized BrowserProtection forBrowserProcess(Context context){
        if(processPolicy==null){
            Context application=context.getApplicationContext();
            processPolicy=new BrowserProtection(application.getSharedPreferences(PREF,Context.MODE_PRIVATE),
                new File(application.getFilesDir(),"browser-subscriptions"),
                application.getAssets()::open);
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
    BrowserProtection(SharedPreferences preferences,File cacheFolder){
        this(preferences,cacheFolder,null);
    }
    BrowserProtection(SharedPreferences preferences,File cacheFolder,BrowserFilterBundle.Source assets){
        pref=Objects.requireNonNull(preferences);
        folder=Objects.requireNonNull(cacheFolder);
        BrowserOwnerSiteRules restored;boolean readable;
        try{restored=BrowserOwnerSiteRules.decode(pref.getString(OWNER_RULES,""));readable=true;}
        catch(RuntimeException invalid){restored=BrowserOwnerSiteRules.empty();readable=false;}
        ownerRules=restored;ownerRulesReadable=readable;
        active=new AtomicReference<>(new Rules(Origin.BASIC,0,0,0,0,"",new Builder(sites)));
        enabled=pref.getBoolean("enabled",true);
        if(assets==null){
            // Preserve the synchronous cache-only constructor used by the
            // existing isolated Android effectiveness probe.
            try{loadLocal(null);}finally{localReady.countDown();}
        }else WORK.execute(()->{
            try{
                // Read the site-boundary asset on the same local worker, not
                // inside Activity.onCreate. Never guess a missing boundary.
                try{sites=BrowserSiteBoundary.readPinned(assets.open(BrowserSiteBoundary.ASSET));}
                catch(IOException|RuntimeException unavailable){sites=BrowserSiteBoundary.unavailable();}
                loadLocal(assets);
            }finally{localReady.countDown();stateChanged();}
        });
    }
    boolean preparing(){return localReady.getCount()!=0;}
    private void awaitLocal(){
        if(!enabled||!preparing()||Looper.myLooper()==Looper.getMainLooper())return;
        boolean interrupted=false;
        while(preparing()){
            try{localReady.await();}
            catch(InterruptedException stopped){interrupted=true;}
        }
        if(interrupted)Thread.currentThread().interrupt();
    }
    boolean isEnabled(){return enabled;}
    void setEnabled(boolean newValue){
        if(enabled==newValue)return;
        enabled=newValue;
        pref.edit().putBoolean("enabled",newValue).apply();
        stateChanged();
    }
    boolean isUpdating(){return updating;}
    boolean subscriptionsLoaded(){return active.get().origin!=Origin.BASIC;}
    boolean usingBundle(){return active.get().origin==Origin.BUNDLE;}
    boolean limited(){return !subscriptionsLoaded()||!sites.isLoaded()||active.get().domainVersion==0;}
    int domainRules(){return active.get().network.count()+SEED.size();}
    int subscriptionRules(){return active.get().network.count();}
    int proceduralRules(){return active.get().procedural.count();}
    long lastUpdated(){return active.get().updated;}
    boolean recoveredSubscriptions(){return active.get().origin==Origin.RECOVERED;}
    String sourceDigest(){return active.get().digest;}
    String updateError(){
        if(preparing())return "";
        if(active.get().domainVersion==0&&subscriptionsLoaded())return "Extended domain protection is not loaded. Update the lists.";
        if(!sites.isLoaded())return "Some filters can’t tell which site a request comes from.";
        return pref.getString("update_error","").isEmpty()?"":"The last update didn’t finish. Tap Update to try again.";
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
    boolean scriptedPopupAllowed(String page){
        String h=host(page);return !h.isEmpty()&&pref.getBoolean("scripted_popup:"+h,false);
    }
    void allowScriptedPopup(String page,boolean allow){
        String h=host(page);
        if(h.isEmpty()||h.length()>253)throw new IllegalArgumentException("Invalid popup site");
        pref.edit().putBoolean("scripted_popup:"+h,allow).apply();
        stateChanged();
    }
    boolean ownerSiteRulesReadable(){return ownerRulesReadable;}
    List<BrowserOwnerSiteRules.Rule> ownerSiteRules(String page){return ownerRules.forSite(host(page));}
    synchronized void changeOwnerSiteRule(String page,String destination,int decision){
        if(!ownerRulesReadable)throw new IllegalStateException("Stored custom rules are unreadable. Existing settings have not been overwritten.");
        String source=host(page);
        BrowserOwnerSiteRules next=ownerRules.change(source,destination,decision);
        // Commit before publishing the new in-memory generation. A failed
        // write leaves the previous live policy intact and is reported to UI.
        if(!pref.edit().putString(OWNER_RULES,next.encode()).commit())
            throw new IllegalStateException("Custom rule could not be saved.");
        ownerRules=next;stateChanged();
    }
    private boolean blocks(String resource,String rulePage,String tabPage,String type,boolean navigation){
        // An owner exception for the visited site remains authoritative for
        // the entire tab, even when an embedded frame supplied the referrer.
        if(!enabled||isAllowedSite(tabPage))return false;
        String target=host(resource),origin=host(rulePage);
        if(target.isEmpty())return false;
        // Scope custom resource rules to the visible tab, not a referrer
        // supplied by any embedded page. Explicit site allow above still wins.
        int ownerDecision=ownerRules.decision(host(tabPage),target);
        if(ownerDecision==BrowserOwnerSiteRules.BLOCK)return true;
        // An allow only overrides subscription resource matching. Do not let
        // a resource exception disable automatic cross-site redirect guards.
        if(ownerDecision==BrowserOwnerSiteRules.ALLOW&&!navigation)return false;
        if(origin.isEmpty())return false;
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
    /** Called only for the first web destination of a native-created
     * window. The visible opener owns the site toggle, but a WebView
     * opener may contain another frame: only wire evidence establishes
     * the frame origin for source-scoped rules. Never wait on the UI. */
    boolean blocksInitialPopup(String target,String opener,Map<String,String> headers){
        if(!enabled||!BrowserNavigationPolicy.isWeb(opener)||!BrowserNavigationPolicy.isWeb(target)||
            isAllowedSite(opener)||isAllowedSite(target))return false;
        int ownerDecision=ownerRules.decision(host(opener),host(target));
        // Explicit owner blocks may stop automatically created advertising
        // windows, but an allow never grants a popup or bypasses its other guards.
        if(ownerDecision==BrowserOwnerSiteRules.BLOCK)return true;
        Rules rules=active.get();
        if(rules.network.documentAllowed(opener)||rules.network.documentAllowed(target))return false;
        String frame=BrowserNavigationPolicy.observedHttpReferrer(headers);
        if(!frame.isEmpty()&&(isAllowedSite(frame)||rules.network.documentAllowed(frame)))return false;
        boolean skip=rules.network.genericBlocksDisabled(opener)||
            (!frame.isEmpty()&&rules.network.genericBlocksDisabled(frame));
        return rules.network.decision(target,frame.isEmpty()?null:frame,"popup",false,skip)>0;
    }
    boolean blocks(String resource,String page){
        return blocks(resource,page,page,"",true);
    }
    WebResourceResponse intercept(WebResourceRequest req,String tabPage){
        return intercept(req,tabPage,null);
    }
    WebResourceResponse intercept(WebResourceRequest req,String tabPage,String committedPage){
        if(req==null)return null;
        // WebView calls this off the UI thread, including first navigation.
        // Wait only on local storage. Do not send early requests through the
        // small emergency list while the packaged rules are being read.
        awaitLocal();
        if(req.isForMainFrame())return null;
        Map<String,String> headers=req.getRequestHeaders();
        String type=BrowserNetworkRules.requestType(headers);
        if(type.isEmpty()&&BrowserNavigationPolicy.boundHyperlinkAudit(headers,tabPage,committedPage)&&
                "POST".equals(req.getMethod()))type="ping";
        return interceptResource(req,BrowserNavigationPolicy.resourceRulePage(tabPage,headers),tabPage,type);
    }
    WebResourceResponse interceptWorker(WebResourceRequest req,String committedPage){
        if(req==null||req.isForMainFrame())return null;
        awaitLocal();
        // WorkerShield has already bound the wire referrer to this exact
        // committed profile document. Do not resolve it a second time.
        return interceptResource(req,committedPage,committedPage,BrowserNetworkRules.requestType(req.getRequestHeaders()));
    }
    private WebResourceResponse interceptResource(WebResourceRequest req,String rulePage,String tabPage,String type){
        if(!blocks(req.getUrl().toString(),rulePage,tabPage,type,false))return null;
        return new WebResourceResponse("text/plain","UTF-8",403,
            "Blocked by Asterion Browser",
            Map.of("Cache-Control","no-store","Cross-Origin-Resource-Policy","same-origin"),
            new RejectedResourceStream());
    }
    /** A denied network resource has no readable stream. Chromium's
     * InputStreamReader queries available() before emitting response headers;
     * an IOException fails that intercepted load, including HEAD/no-cors,
     * rather than delivering an opaque, apparently successful HTTP response.
     * This is a general resource cancellation, not a page or test override. */
    private static final class RejectedResourceStream extends InputStream {
        private IOException denied(){return new IOException("Resource denied by browser protection");}
        @Override public int available()throws IOException{throw denied();}
        @Override public int read()throws IOException{throw denied();}
        @Override public int read(byte[] b,int off,int len)throws IOException{throw denied();}
        @Override public long skip(long count)throws IOException{throw denied();}
    }
    /** Hide visual ad containers using the same verified filter subscriptions.
     * WebView has no browser-extension element-hiding API; safely inject only
     * safe CSS and a fixed declarative literal-text interpreter, never remote
     * JavaScript or second provider logic. Matching is off the UI thread,
     * delivery is batched and navigation-checked.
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
            List<BrowserProceduralCosmeticFilters.Procedure> procedures=Collections.emptyList();
            boolean compiledSuccessfully=true;
            if(job!=null&&job.enabled&&target.get()!=null){
                try{
                    int exceptions=job.rules.network.hideExceptions(job.page);
                    compiled=job.rules.cosmetic.cssBatchesForHost(host(job.page),
                        (exceptions&BrowserNetworkRules.GENERIC_HIDE)==0,
                        (exceptions&BrowserNetworkRules.SPECIFIC_HIDE)==0);
                    if((exceptions&BrowserNetworkRules.SPECIFIC_HIDE)==0)
                        procedures=job.rules.procedural.forHost(host(job.page));
                }catch(RuntimeException invalid){compiledSuccessfully=false;}
            }
            final List<String> batches=compiled;
            final List<BrowserProceduralCosmeticFilters.Procedure> textRules=procedures;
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
                    "if(old){if(old.observer)old.observer.disconnect();if(old.procCleanup)old.procCleanup();"+
                    "old.nodes.forEach(function(n){n.remove();});}"+
                    "var legacy=document.getElementById('asterion-cosmetic-shield-v1');"+
                    "if(legacy&&legacy.tagName==='STYLE'){if(legacy.__asterionObserver)legacy.__asterionObserver.disconnect();legacy.remove();}"+
                    "window."+VISUAL_KEY+"={generation:"+generation+",nodes:[],observer:null,procCleanup:null};"+
                    "})();";
                latestView.evaluateJavascript(reset,ignored->deliverCss(latestView,page,generation,observed,batches,textRules,0));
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
    private void deliverCss(WebView view,String page,long generation,Rules observed,List<String> batches,
            List<BrowserProceduralCosmeticFilters.Procedure> textRules,int index){
        if(!visualCurrent(view,page,generation,observed)){
            forgetUnfinishedCss(view,generation);
            return;
        }
        if(!enabled||isAllowedSite(page)||observed.network.documentAllowed(page))return;
        if(index>=batches.size()){
            deliverProcedural(view,page,generation,observed,textRules);
            return;
        }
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
            if("true".equals(result))deliverCss(view,page,generation,observed,batches,textRules,index+1);
            else if(visualCurrent(view,page,generation,observed))invalidateCosmetic(view);
        });
    }
    private void deliverProcedural(WebView view,String page,long generation,Rules observed,
            List<BrowserProceduralCosmeticFilters.Procedure> rules){
        if(rules.isEmpty()||!visualCurrent(view,page,generation,observed))return;
        deliverProceduralBatch(view,page,generation,observed,rules,0);
    }
    private void deliverProceduralBatch(WebView view,String page,long generation,Rules observed,
            List<BrowserProceduralCosmeticFilters.Procedure> rules,int index){
        if(index>=rules.size()||!visualCurrent(view,page,generation,observed))return;
        // Only native fixed code executes. Subscription literals/selectors
        // travel as JSON string data. Bound each IPC, not total applicable
        // procedures; subsequent batches append into the same owned observer.
        StringBuilder json=new StringBuilder("[");
        int next=index;
        while(next<rules.size()){
            var rule=rules.get(next);
            String entry="["+JSONObject.quote(rule.target())+","+JSONObject.quote(rule.descendant())+","+JSONObject.quote(rule.literal())+"]";
            if(next>index&&json.length()+entry.length()>96000)break;
            if(next>index)json.append(',');
            json.append(entry);next++;
        }
        json.append(']');
        String script=index==0?BrowserProceduralCosmeticScript.install(json.toString(),JSONObject.quote(page),generation,
            JSONObject.quote("asterion-proc-"+java.util.UUID.randomUUID().toString())):
            BrowserProceduralCosmeticScript.append(json.toString(),JSONObject.quote(page),generation);
        final int remaining=next;
        view.evaluateJavascript(script,result->{
            if("true".equals(result))deliverProceduralBatch(view,page,generation,observed,rules,remaining);
            else if(visualCurrent(view,page,generation,observed))invalidateCosmetic(view);
        });
    }
    /** Consume both files privately before publishing either. Signed APK
     * assets additionally have compressed and raw byte pins. Downloaded files
     * are checked for the right subscription, a usable count in EACH, and
     * version rollback before the existing atomic cache transaction. */
    private Rules readPair(File[] files,BrowserFilterBundle.Source assets,Origin origin,
                           long listFloor,long privacyFloor,long domainFloor,boolean requireHeaders)throws IOException{
        Builder builder=new Builder(sites);
        MessageDigest hash=BrowserFilterBundle.sha();
        long[] versions=new long[2];
        for(int i=0;i<2;i++){
            int previous=builder.parsed,number=0;
            long version=0;
            boolean title=false,header=false;
            String expected="! Title: "+(i==0?"EasyList":"EasyPrivacy");
            try(InputStream source=files==null?BrowserFilterBundle.open(assets,i):new FileInputStream(files[i]);
                BufferedReader reader=new BufferedReader(new InputStreamReader(
                    new DigestInputStream(source,hash),StandardCharsets.UTF_8.newDecoder()))){
                for(String line;(line=reader.readLine())!=null;){
                    if(++number<=32){
                        if(number==1)header=line.startsWith("[Adblock Plus ")&&line.endsWith("]");
                        if(expected.equals(line))title=true;
                        if(line.startsWith("! Version: ")){
                            String digits=line.substring(11).trim();
                            if(!digits.matches("[0-9]{12}"))throw new IOException("Invalid subscription version");
                            version=Long.parseLong(digits);
                            // EasyList and EasyPrivacy publish independently.
                            // Verify identity and monotonicity per feed; exact
                            // publication minute equality is not an upstream contract.
                            if(version<(i==0?listFloor:privacyFloor))throw new IOException("Older filter generation");
                        }
                        if(number==32&&requireHeaders&&(!header||!title||version==0))
                            throw new IOException("Unexpected filter list");
                    }
                    builder.accept(line);
                    if(builder.network.overflowed())throw new IOException("Filter index capacity exceeded");
                }
            }
            if(requireHeaders&&(!header||!title||version==0||builder.parsed-previous<MIN_SUBSCRIPTION))
                throw new IOException("Incomplete filter list");
            versions[i]=version;
        }
        long domainVersion=0;
        if(files==null||files.length==3){
            boolean title=false,header=false;
            int number=0,declared=0;
            try(InputStream source=files==null?BrowserFilterBundle.open(assets,2):new FileInputStream(files[2]);
                BufferedReader reader=new BufferedReader(new InputStreamReader(
                    new DigestInputStream(source,hash),StandardCharsets.UTF_8.newDecoder()))){
                for(String line;(line=reader.readLine())!=null;){
                    if(++number==1)header=line.equals("[Adblock Plus]");
                    if(number<=32){
                        if(line.startsWith("! Title: HaGeZi's Multi PRO mini"))title=true;
                        if(line.startsWith("! Version: ")){
                            String v=line.substring(11).trim();
                            if(!v.matches("[0-9]{4}\\.[0-9]{4}\\.[0-9]{4}\\.[0-9]{2}"))
                                throw new IOException("Malformed domain list version");
                            domainVersion=Long.parseLong(v.substring(0,14).replace(".",""));
                        }
                        if(line.startsWith("! Number of entries: "))declared=Integer.parseInt(line.substring(21).trim());
                    }
                    builder.network.acceptSupplemental(line.trim());
                }
            }
            if(!header||!title||domainVersion==0||domainVersion<domainFloor||
                declared!=builder.network.supplementalCount()||declared<100000)
                throw new IOException("Incomplete extended domain list");
        }
        String digest=BrowserFilterBundle.hex(hash.digest());
        long date=origin==Origin.DOWNLOADED?System.currentTimeMillis():
            origin==Origin.RECOVERED?files[0].getParentFile().lastModified():
            origin==Origin.CACHE&&digest.equals(pref.getString("lists_sha256",""))?pref.getLong("updated_ms",0):0;
        Rules rules=new Rules(origin,versions[0],versions[1],domainVersion,date,digest,builder);
        if(rules.network.count()<(requireHeaders?2*MIN_SUBSCRIPTION:MIN_RULES))
            throw new IOException("Too few usable filters");
        return rules;
    }
    private void loadLocal(BrowserFilterBundle.Source assets){
        File[] pair=null;
        Origin origin=Origin.CACHE;
        if(folder.isDirectory()){
            try{
                pair=BrowserFilterCacheStore.activeFiles(folder,CACHE,MAX_SOURCE);
                // Old loose files do not carry the atomic generation receipt.
                // Prefer a complete verified pair to unbound legacy data.
                if(assets!=null&&pair[0].getParentFile().equals(folder))
                    throw new IOException("Legacy cache has no verified generation");
            }catch(IOException|RuntimeException invalid){
                pair=null;
                try{
                    pair=BrowserFilterCacheStore.recoverVerifiedFiles(folder,CACHE,MAX_SOURCE);
                    origin=Origin.RECOVERED;
                }catch(IOException|RuntimeException unavailable){/* fall through to APK data */}
            }
        }
        if(pair!=null){
            try{
                active.set(readPair(pair,null,origin,assets==null?0:BrowserFilterBundle.VERSION,assets==null?0:BrowserFilterBundle.VERSION,assets==null?0:BrowserFilterBundle.DOMAIN_VERSION,assets!=null));
                return;
            }catch(IOException|RuntimeException invalid){/* A newer bundle may be available. */}
        }
        if(assets!=null){
            try{
                active.set(readPair(null,assets,Origin.BUNDLE,BrowserFilterBundle.VERSION,BrowserFilterBundle.VERSION,BrowserFilterBundle.DOMAIN_VERSION,true));
                return;
            }catch(IOException|RuntimeException damaged){/* Retain a verified older pair when possible. */}
            if(pair!=null)try{
                active.set(readPair(pair,null,Origin.RECOVERED,0,0,0,true));
                return;
            }catch(IOException|RuntimeException invalid){/* Try the verified legacy pair only. */}
        }
        // Old installations retain their verified pair only if the new
        // three-source bundle/cache cannot load. Status explicitly stays limited.
        try{
            File[] legacy=BrowserFilterCacheStore.recoverVerifiedFiles(folder,LEGACY_CACHE,MAX_SOURCE);
            active.set(readPair(legacy,null,Origin.RECOVERED,0,0,0,true));
        }catch(IOException|RuntimeException invalid){
            if(assets==null)try{
                File[] legacy=BrowserFilterCacheStore.activeFiles(folder,LEGACY_CACHE,MAX_SOURCE);
                active.set(readPair(legacy,null,Origin.CACHE,0,0,0,false));
            }catch(IOException|RuntimeException unavailable){/* Basic protection. */}

        }
    }
    void refresh(boolean force,Listener callback){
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
                // This worker runs after the local loader. Mark the refresh
                // pending immediately, but never start a download or test
                // freshness before local verification has completed.
                Rules current=active.get();
                long age=System.currentTimeMillis()-current.updated;
                if(!force&&(current.origin==Origin.CACHE||current.origin==Origin.DOWNLOADED)&&
                   current.domainVersion>0&&current.updated>0&&age>=0&&age<REFRESH_MS){
                    reason="Lists already current";
                    return;
                }
                stageDirectory=BrowserFilterCacheStore.newStagingDirectory(folder);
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
                        long expected=http.getContentLengthLong();
                        if(expected>MAX_SOURCE)throw new IOException("Filter too large");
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
                        if(length<30000||(expected>=0&&length!=expected))throw new IOException("Incomplete filter download");
                    }finally{http.disconnect();}
                }
                Rules verified=readPair(staging,null,Origin.DOWNLOADED,Math.max(BrowserFilterBundle.VERSION,current.easyListVersion),Math.max(BrowserFilterBundle.VERSION,current.easyPrivacyVersion),Math.max(BrowserFilterBundle.DOMAIN_VERSION,current.domainVersion),true);
                // Publish one atomic generation pointer only after both
                // complete lists have been downloaded and parsed. A failed
                // refresh leaves the previous pair active across app restarts.
                BrowserFilterCacheStore.commit(folder,stageDirectory,CACHE,MAX_SOURCE);
                // Metadata is secondary. A preference write failure must
                // never demote a successfully committed matcher.
                active.set(verified);
                success=true;
                boolean metadata=pref.edit().putLong("updated_ms",verified.updated)
                    .putString("lists_sha256",verified.digest)
                    .putString("update_error","").commit();
                reason=metadata?"Ad and tracker protection updated":"Protection updated. Update time could not be saved.";
            }catch(Exception failure){
                reason=success?"Protection updated. Update time could not be saved.":
                    subscriptionsLoaded()?"Couldn’t update. Your saved filters are still available.":
                    "Couldn’t update. Only basic protection is available.";
                if(!success)pref.edit().putString("update_error",reason).apply();
            }finally{
                BrowserFilterCacheStore.discardStaging(folder,stageDirectory,CACHE);
                synchronized(this){updating=false;}
                stateChanged();
                final boolean completed=success;
                final String message=reason;
                if(callback!=null)new Handler(Looper.getMainLooper()).post(
                    ()->callback.updated(completed,message));
            }
        });
    }
}
