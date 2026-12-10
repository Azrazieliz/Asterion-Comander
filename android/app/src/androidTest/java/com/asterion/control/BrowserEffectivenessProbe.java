package com.asterion.control;

import android.app.Instrumentation;
import android.content.Context;
import android.content.SharedPreferences;
import android.webkit.WebResourceRequest;
import android.webkit.WebResourceResponse;
import android.webkit.WebView;
import android.webkit.WebViewClient;
import org.json.JSONObject;
import java.io.*;
import java.net.*;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.util.concurrent.*;
import java.util.concurrent.atomic.AtomicReference;

/** Independent HTTP-origin and DOM observations of the actual Android interceptor.
 * All requests remain on the emulator's loopback interface. This is a fixed
 * experimental fixture, not a public-site or production-subscription benchmark. */
final class BrowserEffectivenessProbe {
    private static final String[] LISTS={"easylist.txt","easyprivacy.txt"};
    private static final String AD="/advert-probe.js",APP="/app-probe.js",
        TRACK="/tracker-probe.json",DATA="/data-probe.json";
    private static void require(boolean valid,String message){
        if(!valid)throw new AssertionError("Browser effectiveness: "+message);
    }
    private static final class Origin implements AutoCloseable {
        final ServerSocket server;
        final Thread worker;
        final ConcurrentMap<String,Integer> hits=new ConcurrentHashMap<>();
        volatile boolean closed=false;
        Origin()throws IOException{
            server=new ServerSocket(0,16,InetAddress.getByName("127.0.0.1"));
            worker=new Thread(()->{
                while(!closed){
                    try(Socket socket=server.accept()){
                        socket.setSoTimeout(2000);
                        BufferedReader reader=new BufferedReader(new InputStreamReader(socket.getInputStream(),StandardCharsets.US_ASCII));
                        String first=reader.readLine();
                        if(first==null)continue;
                        String[] parts=first.split(" ",3);
                        if(parts.length!=3||!"GET".equals(parts[0]))continue;
                        for(int i=0;i<64;i++){
                            String header=reader.readLine();
                            if(header==null||header.isEmpty())break;
                        }
                        String path=parts[1].split("\\?",2)[0];
                        int attempt=hits.merge(path,1,Integer::sum);
                        String mime="text/plain",body="",status="200 OK";
                        if("/maintenance".equals(path)){
                            if(attempt==1){status="503 Service Unavailable";body="Temporarily unavailable";}
                            else body="Recovered";
                        }else if("/page".equals(path)){
                            mime="text/html";
                            body="<!doctype html><meta charset=utf-8><title>Fixture</title>"+
                                "<div class=probe-ad id=ad>Advertisement</div>"+
                                "<div class='probe-ad probe-excepted' id=excepted>Legitimate</div>"+
                                "<div id=content>Content</div>"+
                                "<script>window.obs={ad:false,app:false,tracker:0,data:0,done:false};</script>"+
                                "<script src='"+AD+"'></script><script src='"+APP+"'></script>"+
                                "<script>Promise.all(["+
                                "fetch('"+TRACK+"').then(r=>obs.tracker=r.status).catch(()=>obs.tracker=-1),"+
                                "fetch('"+DATA+"').then(r=>obs.data=r.status).catch(()=>obs.data=-1)"+
                                "]).then(()=>obs.done=true);</script>";
                        }else if(AD.equals(path)||APP.equals(path)){
                            mime="application/javascript";
                            body=AD.equals(path)?"window.obs.ad=true;":"window.obs.app=true;";
                        }else if(TRACK.equals(path)||DATA.equals(path)){
                            mime="application/json";body="{\"ok\":true}";
                        }
                        byte[] bytes=body.getBytes(StandardCharsets.UTF_8);
                        OutputStream out=socket.getOutputStream();
                        out.write(("HTTP/1.1 "+status+"\r\nContent-Type: "+mime+"\r\nContent-Length: "+
                            bytes.length+"\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n")
                            .getBytes(StandardCharsets.US_ASCII));
                        out.write(bytes);out.flush();
                    }catch(IOException error){if(closed)return;}
                }
            },"control-browser-fixture");
            worker.setDaemon(true);worker.start();
        }
        String address(String path){return "http://127.0.0.1:"+server.getLocalPort()+path;}
        String url(){return address("/page");}
        int count(String path){return hits.getOrDefault(path,0);}
        @Override public void close()throws IOException{closed=true;server.close();}
    }
    private static JSONObject snapshot(Instrumentation instrument,WebView view)throws Exception{
        CountDownLatch latch=new CountDownLatch(1);
        AtomicReference<String> result=new AtomicReference<>();
        instrument.runOnMainSync(()->view.evaluateJavascript(
            "(function(){if(!window.obs||!obs.done)return null;"+
            "return JSON.stringify({ad:obs.ad,app:obs.app,tracker:obs.tracker,data:obs.data,"+
            "hidden:getComputedStyle(document.getElementById('ad')).display==='none',"+
            "excepted:getComputedStyle(document.getElementById('excepted')).display==='none',"+
            "content:getComputedStyle(document.getElementById('content')).display!=='none'});})()",
            value->{result.set(value);latch.countDown();}));
        if(!latch.await(3,TimeUnit.SECONDS))throw new IOException("Browser DOM response timed out");
        String raw=result.get();
        if(raw==null||"null".equals(raw))return null;
        return new JSONObject((String)new org.json.JSONTokener(raw).nextValue());
    }
    private static JSONObject observe(Instrumentation instrument,WebView view,String url,
                                      boolean hidden)throws Exception{
        instrument.runOnMainSync(()->view.loadUrl(url));
        return observeCurrent(instrument,view,hidden);
    }
    private static JSONObject observeCurrent(Instrumentation instrument,WebView view,
                                             boolean hidden)throws Exception{
        long deadline=android.os.SystemClock.elapsedRealtime()+25000;
        while(android.os.SystemClock.elapsedRealtime()<deadline){
            JSONObject state=snapshot(instrument,view);
            if(state!=null&&state.getBoolean("hidden")==hidden)return state;
            Thread.sleep(100);
        }
        throw new AssertionError("Browser fixture did not reach expected DOM state");
    }
    private static void awaitSavedAddress(AtomicReference<String> observed,String expected)throws Exception{
        long until=android.os.SystemClock.elapsedRealtime()+8000;
        do{if(expected.equals(observed.get()))return;Thread.sleep(50);}
        while(android.os.SystemClock.elapsedRealtime()<until);
        throw new AssertionError("WebView navigation did not expose the expected committed address");
    }
    private static void changeHistory(Instrumentation instrument,WebView view,String script)throws Exception{
        CountDownLatch completed=new CountDownLatch(1);
        instrument.runOnMainSync(()->view.evaluateJavascript(script,ignored->completed.countDown()));
        require(completed.await(4,TimeUnit.SECONDS),"navigation fixture script did not run");
    }
    private static WebResourceRequest embeddedResource(String referrer){
        return embeddedResource(referrer,"https://ad-fixture.test/resource");
    }
    private static WebResourceRequest embeddedResource(String referrer,String url){
        return new WebResourceRequest(){
            @Override public android.net.Uri getUrl(){return android.net.Uri.parse(url);}
            @Override public boolean isForMainFrame(){return false;}
            @Override public boolean isRedirect(){return false;}
            @Override public boolean hasGesture(){return false;}
            @Override public String getMethod(){return "GET";}
            @Override public java.util.Map<String,String> getRequestHeaders(){
                return referrer==null?java.util.Map.of("Sec-Fetch-Dest","script"):
                    java.util.Map.of("Sec-Fetch-Dest","script","Referer",referrer);
            }
        };
    }
    private static void verifyFrameScope(BrowserProtection shield){
        String tab="https://publisher-fixture.test/active";
        require(shield.intercept(embeddedResource("https://widget-fixture.test/form"),tab)!=null,"embedded resource did not use frame rule scope");
        require(shield.intercept(embeddedResource("https://widget-fixture.test/"),tab)!=null,"reduced frame referrer lost host scope");
        require(shield.intercept(embeddedResource(null),tab)==null,"missing frame context invented a scoped rule match");
        require(shield.intercept(embeddedResource("https://widget-fixture.test/form#local"),tab)==null,"invalid wire referrer entered rule scope");
        require(shield.intercept(embeddedResource("https://widget-fixture.test/allowed"),tab)!=null,"frame referrer granted whole-document allow");
        String exempt="https://publisher-fixture.test/scoped";
        String generic="https://generic-fixture.test/asset";
        require(shield.intercept(embeddedResource(exempt,generic),tab)!=null,
            "referrer alone cannot disable generic shielding for another top document");
        require(shield.intercept(embeddedResource(tab,generic),exempt)==null,
            "exact top-document generic exception was not applied");
        require(shield.intercept(embeddedResource("https://widget-fixture.test/form"),exempt)!=null,
            "generic exception incorrectly disabled a frame-specific block");
        shield.allowSite(tab,true);
        try{require(shield.intercept(embeddedResource("https://widget-fixture.test/form"),tab)==null,"owner's top-tab exception lost authority");}
        finally{shield.allowSite(tab,false);}
    }
    private static void delete(File node){
        File[] children=node.listFiles();if(children!=null)for(File child:children)delete(child);
        node.delete();
    }
    static JSONObject run(Instrumentation instrument,Context context)throws Exception{
        File root=Files.createTempDirectory(context.getCacheDir().toPath(),"shield-probe-").toFile();
        String prefName="shield-probe-"+java.util.UUID.randomUUID();
        SharedPreferences preferences=context.getSharedPreferences(prefName,Context.MODE_PRIVATE);
        final WebView[] view={null},second={null};
        final Runnable[] observers={null,null};
        final AtomicReference<BrowserProtection> fixtureShield=new AtomicReference<>();
        final AtomicReference<String> savedAddress=new AtomicReference<>();
        final AtomicReference<BrowserNavigationPolicy.NavigationFailure> lastFailure=new AtomicReference<>();
        final CountDownLatch failureSeen=new CountDownLatch(1);
        final BrowserNavigationPolicy.NavigationFailures failures=new BrowserNavigationPolicy.NavigationFailures();
        final AtomicReference<String> httpCallback=new AtomicReference<>("none");
        try(Origin origin=new Origin()){
            File stage=BrowserFilterCacheStore.newStagingDirectory(root);
            StringBuilder list=new StringBuilder("[Adblock Plus 2.0]\n");
            for(int i=0;i<1200;i++)list.append("||unused-probe-").append(i).append(".test^\n");
            list.append(AD).append("\n").append(TRACK).append("\n")
                .append("||ad-fixture.test/resource$script,domain=widget-fixture.test\n")
                .append("@@|https://widget-fixture.test/allowed|$document\n")
                .append("||generic-fixture.test^\n")
                .append("@@|https://publisher-fixture.test/scoped|$genericblock\n")
                .append("##.probe-ad\n127.0.0.1#@#.probe-ad.probe-excepted\n");
            // Exceptions must match the selector being removed. Use a distinct
            // targeted hide for the excepted element and an exact exception.
            String rules=list.toString().replace("##.probe-ad\n","##.probe-ad:not(.probe-excepted)\n##.probe-ad.probe-excepted\n");
            Files.write(new File(stage,LISTS[0]).toPath(),rules.getBytes(StandardCharsets.UTF_8));
            Files.write(new File(stage,LISTS[1]).toPath(),("! Fixture\n||unused-privacy.test^\n").getBytes(StandardCharsets.UTF_8));
            BrowserFilterCacheStore.commit(root,stage,LISTS,10L*1024*1024);
            BrowserProtection shield=new BrowserProtection(preferences,root);
            fixtureShield.set(shield);
            require(BrowserProtection.forBrowserProcess(context)==BrowserProtection.forBrowserProcess(
                new android.content.ContextWrapper(context)),"browser contexts loaded separate production rulebooks");
            require(shield.subscriptionsLoaded(),"verified subscription cache did not load");
            String page=origin.url();
            shield.setEnabled(false);
            instrument.runOnMainSync(()->{
                view[0]=new WebView(context);
                view[0].getSettings().setJavaScriptEnabled(true);
                view[0].getSettings().setCacheMode(android.webkit.WebSettings.LOAD_NO_CACHE);
                view[0].setWebViewClient(new WebViewClient(){
                    volatile String activePage=page;
                    String committed;
                    @Override public void onPageStarted(WebView w,String url,android.graphics.Bitmap icon){
                        activePage=url;committed=null;lastFailure.set(null);shield.invalidateCosmetic(w);
                        applyFailure(failures.start(url,android.os.SystemClock.elapsedRealtime()));
                    }
                    @Override public void doUpdateVisitedHistory(WebView w,String url,boolean reload){
                        if(!reload&&!observeCommittedHistory(w,url))w.post(()->observeCommittedHistory(w,url));
                    }
                    private boolean observeCommittedHistory(WebView w,String url){
                        android.webkit.WebHistoryItem item=w.copyBackForwardList().getCurrentItem();
                        if(item==null||!BrowserNavigationPolicy.confirmsHistoryNavigation(
                            committed,url,w.getUrl(),item.getUrl(),null,false))return false;
                        committed=url;activePage=url;
                        savedAddress.set(BrowserNavigationPolicy.committedSessionUrl(url,committed,null));
                        return true;
                    }
                    @Override public WebResourceResponse shouldInterceptRequest(WebView w,WebResourceRequest r){
                        return shield.intercept(r,activePage);
                    }
                    @Override public void onReceivedHttpError(WebView w,WebResourceRequest request,WebResourceResponse response){
                        if(request.isForMainFrame()){
                            String url=request.getUrl().toString();
                            httpCallback.set(response.getStatusCode()+" "+url+" (started: "+activePage+")");
                            applyFailure(failures.response(activePage,url,request.getMethod(),
                                BrowserNavigationPolicy.FailureKind.HTTP,response.getStatusCode(),android.os.SystemClock.elapsedRealtime()));
                        }
                    }
                    private void applyFailure(BrowserNavigationPolicy.NavigationFailure actual){
                        if(actual==null||!actual.url.equals(activePage))return;
                        lastFailure.set(actual);savedAddress.set(BrowserNavigationPolicy.HOME);failureSeen.countDown();
                    }
                    @Override public void onPageCommitVisible(WebView w,String url){
                        if(url.equals(w.getUrl())){
                            activePage=url;
                            applyFailure(failures.commit(url,android.os.SystemClock.elapsedRealtime()));
                        }
                    }
                    @Override public void onPageFinished(WebView w,String url){
                        if(url.equals(w.getUrl())){
                            android.webkit.WebHistoryItem item=w.copyBackForwardList().getCurrentItem();
                            if(url.equals(activePage)||item!=null&&url.equals(item.getUrl())){
                                activePage=url;applyFailure(failures.finish(url,android.os.SystemClock.elapsedRealtime()));
                            }
                        }
                        if(committed==null&&lastFailure.get()==null&&url.equals(w.getUrl())){
                            committed=url;
                            savedAddress.set(BrowserNavigationPolicy.committedSessionUrl(url,committed,null));
                        }
                        shield.applyCosmetic(w,url);
                    }
                });
            });
            JSONObject before=observe(instrument,view[0],page+"?q=baseline",false);
            require(before.getBoolean("ad")&&before.getBoolean("app")&&before.getInt("tracker")==200&&
                before.getInt("data")==200&&before.getBoolean("content")&&!before.getBoolean("excepted"),"baseline did not execute");
            int adHits=origin.count(AD),trackerHits=origin.count(TRACK),
                appHits=origin.count(APP),dataHits=origin.count(DATA);
            require(adHits>0&&trackerHits>0&&appHits>0&&dataHits>0,"baseline server observations missing");
            shield.setEnabled(true);
            verifyFrameScope(shield);
            JSONObject after=observe(instrument,view[0],page+"?q=protected",true);
            require(!after.getBoolean("ad")&&after.getBoolean("app")&&after.getInt("tracker")==403&&
                after.getInt("data")==200&&after.getBoolean("content")&&!after.getBoolean("excepted"),"protected browser DOM/network behavior");
            require(origin.count(AD)==adHits&&origin.count(TRACK)==trackerHits,"blocked resources reached the independent origin");
            require(origin.count(APP)>appHits&&origin.count(DATA)>dataHits,"legitimate origin traffic interrupted");
            instrument.runOnMainSync(()->{
                second[0]=new WebView(context);
                second[0].getSettings().setJavaScriptEnabled(true);
                second[0].setWebViewClient(new WebViewClient(){
                    @Override public WebResourceResponse shouldInterceptRequest(WebView w,WebResourceRequest r){
                        return shield.intercept(r,page);
                    }
                    @Override public void onPageFinished(WebView w,String url){shield.applyCosmetic(w,url);}
                });
                observers[0]=()->shield.applyCosmetic(view[0],view[0].getUrl());
                observers[1]=()->shield.applyCosmetic(second[0],second[0].getUrl());
                shield.addObserver(observers[0]);shield.addObserver(observers[1]);
            });
            observe(instrument,second[0],page+"?q=other-context",true);
            int beforeAllowDocuments=origin.count("/page");
            shield.allowSite(page,true);
            JSONObject firstLive=observeCurrent(instrument,view[0],false);
            JSONObject secondLive=observeCurrent(instrument,second[0],false);
            require(origin.count("/page")==beforeAllowDocuments&&
                firstLive.getInt("tracker")==403&&secondLive.getInt("tracker")==403,
                "live rule change replaced a document rather than removing obsolete styles");
            instrument.runOnMainSync(()->{
                for(int i=0;i<32;i++){
                    shield.allowSite(page,(i&1)==0);
                    shield.applyCosmetic(view[0],view[0].getUrl());
                    shield.applyCosmetic(second[0],second[0].getUrl());
                }
            });
            observeCurrent(instrument,view[0],true);
            observeCurrent(instrument,second[0],true);
            shield.allowSite(page,true);
            observeCurrent(instrument,view[0],false);
            observeCurrent(instrument,second[0],false);
            require(origin.count("/page")==beforeAllowDocuments,
                "successive cosmetic policies reloaded or retired a real document");
            JSONObject allowed=observe(instrument,view[0],page+"?q=exception",false);
            require(allowed.getBoolean("ad")&&allowed.getInt("tracker")==200&&allowed.getBoolean("app")&&
                allowed.getBoolean("content")&&origin.count(AD)>adHits&&origin.count(TRACK)>trackerHits,"owner exception failed");
            awaitSavedAddress(savedAddress,page+"?q=exception");
            int pageRequests=origin.count("/page");
            String pushed=page+"?page=2#/library?chapter_id=17";
            changeHistory(instrument,view[0],"history.pushState({},'',"+JSONObject.quote(pushed)+")");
            awaitSavedAddress(savedAddress,pushed);
            String replaced=page+"?page=3#section-2";
            changeHistory(instrument,view[0],"history.replaceState({},'',"+JSONObject.quote(replaced)+")");
            awaitSavedAddress(savedAddress,replaced);
            String anchor=page+"?page=3#section-4";
            instrument.runOnMainSync(()->view[0].loadUrl(anchor));
            awaitSavedAddress(savedAddress,anchor);
            instrument.runOnMainSync(()->view[0].goBack());
            awaitSavedAddress(savedAddress,replaced);
            require(origin.count("/page")==pageRequests,"same-document actions made a new document request");
            String maintenance=origin.address("/maintenance");
            instrument.runOnMainSync(()->{failures.prepare();view[0].loadUrl(maintenance);});
            require(failureSeen.await(8,TimeUnit.SECONDS),"the fixture's real main-frame HTTP failure did not arrive (origin requests="+
                origin.count("/maintenance")+", observed HTTP callback="+httpCallback.get()+")");
            BrowserNavigationPolicy.NavigationFailure observedFailure=lastFailure.get();
            require(observedFailure!=null&&observedFailure.status==503&&observedFailure.retryable&&maintenance.equals(observedFailure.url),
                "main-frame failure could not be tied to the exact GET");
            require(BrowserNavigationPolicy.HOME.equals(savedAddress.get()),"the failed page was retained as a committed location");
            instrument.runOnMainSync(()->{failures.prepare();view[0].loadUrl(observedFailure.url);});
            awaitSavedAddress(savedAddress,maintenance);
            require(lastFailure.get()==null&&origin.count("/maintenance")==2,"explicit exact GET did not recover once");
            return new JSONObject().put("scope","isolated_loopback_fixture")
                .put("exact_committed_history_checks",4)
                .put("http_failure_exact_get_recovery",true)
                .put("embedded_scope_assertions",6)
                .put("genericblock_scope_assertions",3)
                .put("rapid_cosmetic_updates_without_reload",true)
                .put("baseline_ad_requests",2).put("blocked_ad_requests",2)
                .put("allowed_resource_checks",2).put("cosmetic_hidden_checks",1)
                .put("cosmetic_exception_checks",1).put("owner_site_exception_restored",true)
                .put("production_effectiveness_claim",false);
        }finally{
            instrument.runOnMainSync(()->{
                BrowserProtection shield=fixtureShield.get();
                if(shield!=null)for(Runnable observer:observers)if(observer!=null)shield.removeObserver(observer);
                for(WebView item:new WebView[]{view[0],second[0]})if(item!=null){
                    if(shield!=null)shield.invalidateCosmetic(item);
                    item.stopLoading();item.destroy();
                }
            });
            context.deleteSharedPreferences(prefName);delete(root);
        }
    }
}
