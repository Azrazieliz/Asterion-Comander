package com.asterion.control;

import android.content.SharedPreferences;
import android.net.Uri;
import android.webkit.*;
import java.io.*;
import java.lang.reflect.Proxy;
import java.net.*;
import java.nio.charset.StandardCharsets;
import java.nio.file.*;
import java.util.*;
import java.util.concurrent.*;
import java.util.concurrent.atomic.AtomicInteger;

/**
 * Production BrowserProtection entry points on a host JVM. Android API classes
 * for URI/request/response, in-memory preferences, controlled main handler,
 * isolated app directory and synthetic HTTPS responses (no real traffic).
 */
public final class BrowserOfflineShieldTest {
    private static final Path ASSETS=Path.of("android/app/src/browserData/assets");
    private static final String PUBLISHER="https://publisher.test/";
    private static final String TRACKER="https://static.hotjar.com/c/hotjar.js";
    private static final String AD="https://oajs.openx.net/w/1.0/jstag";
    private static final String DIGEST="17eeb00d41c3dd322c2d09add3c61df2951705df9932d846258923a489cdaeb8";
    private static int checks;
    private static void check(boolean valid,String message){
        if(!valid)throw new AssertionError(message);
        ++checks;
    }
    private static SharedPreferences memory(){
        Map<String,Object> map=new ConcurrentHashMap<>();
        map.put("updated_ms",System.currentTimeMillis());
        map.put("lists_sha256","stale");
        var editor=(SharedPreferences.Editor)Proxy.newProxyInstance(BrowserOfflineShieldTest.class.getClassLoader(),
            new Class[]{SharedPreferences.Editor.class},(o,m,a)->switch(m.getName()){
                case "apply"->null;
                case "commit"->true;
                case "putBoolean","putString","putLong"->{map.put(a[0].toString(),a[1]);yield o;}
                default->throw new AssertionError(m.getName());});
        return (SharedPreferences) Proxy.newProxyInstance(BrowserOfflineShieldTest.class.getClassLoader(),
            new Class[]{SharedPreferences.class}, (o,m,a)->switch(m.getName()){
                case "getString","getLong","getBoolean"->map.getOrDefault(a[0].toString(),a[1]);
                case "edit"->editor;
                default->throw new AssertionError(m.getName());});
    }
    private static WebResourceRequest request(String resource,boolean main){
        return request(resource,main,"GET",Map.of("Sec-Fetch-Dest","script"));
    }
    private static WebResourceRequest request(String resource,boolean main,String method,Map<String,String> headers){
        return (WebResourceRequest) Proxy.newProxyInstance(BrowserOfflineShieldTest.class.getClassLoader(),
            new Class[]{WebResourceRequest.class},(o,m,a)->switch(m.getName()){
                case "getUrl"->Uri.parse(resource);
                case "isForMainFrame"->main;
                case "getRequestHeaders"->headers;
                case "getMethod"->method;
                default->throw new AssertionError(m.getName());});
    }
    /** The production popup policy, with the shipped bytes and inert URL
     * strings only. Source census is not a network or handset score. */
    private static void bundledPopups(BrowserProtection b)throws Exception{
        String page="https://publisher.test/read",target="https://candyoffers.com/fixture";
        check(b.blocksInitialPopup(target,page,Map.of()),"shipped destination-only popup rule inactive");
        check(!b.blocksInitialPopup("https://accounts.google.com/o/oauth2/auth",page,Map.of()),
            "sign-in popup exception lost");
        check(!b.blocksInitialPopup("https://accounts.example.test/authorize",page,Map.of()),"unlisted login popup blocked");
        check(!b.blocksInitialPopup(target,"about:blank",Map.of()),"unknown popup owner treated as a committed site");
        check(!b.blocks(target,page),"supplemental resource rules affected ordinary navigation");
        b.allowSite(page,true);
        check(!b.blocksInitialPopup(target,page,Map.of()),"popup filter ignored owner allowance");
        b.allowSite(page,false);b.allowSite(target,true);
        check(!b.blocksInitialPopup(target,page,Map.of()),"target site owner allowance ignored");
        b.allowSite(target,false);b.setEnabled(false);
        check(!b.blocksInitialPopup(target,page,Map.of()),"turned-off protection still blocked popup");
        b.setEnabled(true);
        var simple=new TreeSet<String>();
        var rawAnchors=new BrowserNetworkRules.Builder();
        var anchor=java.util.regex.Pattern.compile("\\|\\|[a-z0-9.-]+\\^\\$popup");
        boolean alsoContainsUnanchoredControl=false;
        try(var in=new BufferedReader(new InputStreamReader(BrowserFilterBundle.open(BrowserOfflineShieldTest::asset,0),
                StandardCharsets.UTF_8))){
            for(String line;(line=in.readLine())!=null;){
                if(anchor.matcher(line).matches()){
                    simple.add(line.substring(2,line.length()-7));
                    if(!rawAnchors.accept(line))throw new AssertionError("pinned plain popup host was refused");
                }
                if(line.equals(".prtrackings.com$popup"))alsoContainsUnanchoredControl=true;
            }
        }
        check(simple.size()==2476&&alsoContainsUnanchoredControl,"changed pinned popup source cohort");
        var anchors=rawAnchors.build();
        int selected=0,anchoredHits=0,anchoredNearHits=0;
        var fullNearHits=new TreeSet<String>();
        for(String h:simple){
            String u="https://"+h+"/fixture",near="https://www."+h+".example.test/fixture";
            if(anchors.decision(u,null,"popup",false,false)>0)anchoredHits++;
            if(anchors.decision(near,null,"popup",false,false)>0)anchoredNearHits++;
            if(b.blocksInitialPopup(u,page,Map.of()))selected++;
            if(b.blocksInitialPopup(near,page,Map.of()))fullNearHits.add(h);
        }
        check(anchoredHits==2476&&anchoredNearHits==0,"isolated anchored policy failed its boundary controls");
        // The complete list separately contains a literal, unanchored
        // '.prtrackings.com$popup'. Its match here is not a host-suffix match.
        check(selected==2476&&fullNearHits.equals(Set.of("prtrackings.com")),
            "unexpected complete-list popup decisions "+selected+" / "+fullNearHits);
        System.out.println("PINNED_POPUP_HOSTS anchored="+anchoredHits+"/"+simple.size()+
            ", anchored near="+anchoredNearHits+"/"+simple.size()+", complete="+selected+"/"+simple.size()+
            ", complete near="+fullNearHits.size()+"/"+simple.size()+" (separate unanchored rule); no network or device");
    }
    private static void bundledNestedHostPaths(BrowserProtection b)throws Exception{
        String page="https://publisher.test/story";
        String[] scripts={"https://cdn-fixture.cloudfront.net/project/sp.js","https://cdn-fixture.cloudfront.net/news/tracker.js",
            "https://cdn-fixture.cloudfront.net/news/trk.js","https://cdn-fixture.cloudfront.net/news/keywee.min.js"};
        for(String url:scripts)check(blocked(b,url),"pinned nested CDN tracker remained unfiltered "+url);
        for(String[] sample:new String[][]{
            {"https://platform.facebook.com/project/impression.php","empty","cors"},
            {"https://cdn-fixture.visualwebsiteoptimizer.com/news/ee.gif","image","no-cors"}}){
            var response=b.intercept(request(sample[0],false,"GET",Map.of("Sec-Fetch-Dest",sample[1],
                "Sec-Fetch-Mode",sample[2])),page,page);
            check(response!=null&&response.getStatusCode()==403&&"no-store".equals(response.getResponseHeaders().get("Cache-Control"))
                &&rejectedStream(response),"pinned nested request not blocked "+sample[0]);
        }
        check(blocked(b,"https://api.tblcontent.com/project/log/"),"already-blocked tracking control lost");
        for(String okay:new String[]{"https://cdn-fixture.cloudfront.net/shop/cart.js",
                "https://cdn-fixture.cloudfront.net/help?example=/sp.js",
                "https://cdn-fixture.cloudfront.net/help#/sp.js",
                "https://cdn-fixture.cloudfront.net/project/sp.js?release=1",
                "https://cdn-fixture.cloudfront.net.example.test/project/sp.js"})
            check(!blocked(b,okay),"benign off-target CDN request was blocked "+okay);
        check(b.intercept(request(scripts[0],true),page,page)==null,"ordinary path rule blocked the main frame");
        b.allowSite(PUBLISHER,true);
        check(!blocked(b,scripts[0]),"owner site allowance ignored by nested filters");
        b.allowSite(PUBLISHER,false);b.setEnabled(false);
        check(!blocked(b,scripts[0]),"disabled protection blocked nested filter");
        b.setEnabled(true);
        System.out.println("PINNED_NESTED_PATHS ordinary=6/6, existing=1/1, benign=0/5; host intercept only");
    }
    private static void hyperlinkAudits(BrowserProtection b){
        final String page="https://publisher.test/story";
        final String target="https://publisher.test/api/ad-track"; // Pinned EasyPrivacy $ping rule.
        final Map<String,String> audit=Map.of("Sec-Fetch-Dest","empty","Sec-Fetch-Mode","no-cors",
            "Content-Type","text/ping","Ping-From",page,"Ping-To","https://reader.test/next");
        java.util.function.BiFunction<String,Map<String,String>,WebResourceResponse> observed=
            (method,headers)->b.intercept(request(target,false,method,headers),page,page);

        var denied=observed.apply("POST",audit);
        check(denied!=null&&denied.getStatusCode()==403&&"no-store".equals(denied.getResponseHeaders().get("Cache-Control")),
            "pinned hyperlink-audit tracker remained unfiltered");
        check(b.intercept(request(target,false,"POST",audit),page,"https://publisher.test/other")==null,
            "a stale document supplied attribution");
        check(b.intercept(request(target,false,"POST",audit),page,null)==null,
            "a provisional document supplied attribution");
        check(b.intercept(request("https://publisher.test/api/ordinary",false,"POST",audit),page,page)==null,
            "ordinary audit endpoint without a matching list rule was blocked");
        check(b.intercept(request(target,true,"POST",audit),page,page)==null,"main document was blocked as an audit");
        check(observed.apply("GET",audit)==null,"non-POST was treated as a hyperlink audit");
        for(String removed:audit.keySet()){
            var missing=new HashMap<>(audit);missing.remove(removed);
            check(observed.apply("POST",missing)==null,"missing "+removed+" became a hyperlink audit");
        }
        for(var changed:Map.of("Sec-Fetch-Mode","cors","Sec-Fetch-Dest","script","Ping-From","https://foreign.test/elsewhere",
                "Ping-To","https://secret@reader.test/next","Content-Type","text/plain").entrySet()){
            var variants=new HashMap<>(audit);variants.put(changed.getKey(),changed.getValue());
            check(observed.apply("POST",variants)==null,"incompatible "+changed.getKey()+" became a hyperlink audit");
        }
        var duplicates=new HashMap<>(audit);duplicates.put("pInG-fRoM","https://foreign.test/other");
        check(observed.apply("POST",duplicates)==null,"contradictory initiating-document evidence was used");
        duplicates=new HashMap<>(audit);duplicates.put("referer",page);
        check(observed.apply("POST",duplicates)==null,"unexpected referrer reclassified an ordinary request");
        check(observed.apply("POST",Map.of("Sec-Fetch-Dest","empty","Sec-Fetch-Mode","no-cors",
            "Content-Type","text/plain"))==null,"ordinary beacon was treated as a hyperlink audit");

        b.allowSite(page,true);
        check(observed.apply("POST",audit)==null,"site allowance ignored for hyperlink auditing");
        b.allowSite(page,false);
        b.setEnabled(false);
        check(observed.apply("POST",audit)==null,"Shields toggle ignored for hyperlink auditing");
        b.setEnabled(true);
        check(observed.apply("POST",audit)!=null,"matched hyperlink-audit rule did not return after enabling Shields");
    }
    private static boolean rejectedStream(WebResourceResponse r)throws Exception{
        try{r.getData().available();return false;}catch(IOException denied){}
        try{r.getData().read();return false;}catch(IOException denied){return true;}
    }
    private static boolean blocked(BrowserProtection b,String u)throws Exception{
        var r=b.intercept(request(u,false),PUBLISHER);
        return r!=null&&r.getStatusCode()==403&&"no-store".equals(r.getResponseHeaders().get("Cache-Control"))&&
            rejectedStream(r)&&"same-origin".equals(r.getResponseHeaders().get("Cross-Origin-Resource-Policy"));
    }
    private static void await(CountDownLatch gate)throws IOException{
        try{if(!gate.await(20,TimeUnit.SECONDS))throw new IOException("Timeout waiting for controlled source");}
        catch(InterruptedException e){Thread.currentThread().interrupt();throw new IOException(e);}
    }
    private static void ready(BrowserProtection b)throws Exception{
        long deadline=System.nanoTime()+TimeUnit.SECONDS.toNanos(20);
        while(b.preparing()&&System.nanoTime()<deadline)Thread.sleep(5);
        check(!b.preparing(),"local preparation did not finish");
    }
    private enum Mode { FAIL_SECOND, SAME_OFFICIAL_PAIR, GOOD, SWAPPED, SHORT, OLDER, MALFORMED, MISSING_RULES, SHRUNK, OVERFLOW, MIXED }
    private static volatile Mode mode=Mode.FAIL_SECOND;
    private static final AtomicInteger downloads=new AtomicInteger();
    private static final CountDownLatch networkEntered=new CountDownLatch(1),networkRelease=new CountDownLatch(1);
    private static byte[] list(int index,Mode scenario){
        String title=index==0?"EasyList":"EasyPrivacy";
        if(scenario==Mode.SWAPPED&&index==1)title="EasyList";
        String version=scenario==Mode.OLDER?"202612100000":"202612180000";
        if(scenario==Mode.MIXED&&index==1)version="202612180001";
        StringBuilder text=new StringBuilder("[Adblock Plus 2.0]\n! Version: "+version+"\n! Title: "+title+"\n");
        int count=scenario==Mode.SHRUNK?1300:scenario==Mode.OVERFLOW?60500:40500;
        for(int i=0;i<count;i++)text.append(index==1&&scenario==Mode.MISSING_RULES?"! ":"||")
            .append("network-").append(index).append("-unit-").append(i).append(".example.test^\n");
        byte[] data=text.toString().getBytes(StandardCharsets.UTF_8);
        if(scenario==Mode.MALFORMED&&index==1)data[200]=(byte)255;
        return data;
    }
    private static class FakeHttps extends HttpURLConnection {
        final Mode scenario=mode;
        final int index;
        final byte[] data;
        FakeHttps(URL url)throws IOException{
            super(url);
            if(!url.getHost().equals("easylist.to")&&!url.getHost().equals("raw.githubusercontent.com"))throw new IOException("Unexpected source");
            index=switch(url.getPath()){
                case "/easylist/easylist.txt"->0;
                case "/easylist/easyprivacy.txt"->1;
                case "/hagezi/dns-blocklists/main/adblock/pro.mini.txt"->2;
                default->throw new IOException("Unexpected URL");};
            if(scenario==Mode.SAME_OFFICIAL_PAIR||index==2){
                try(InputStream original=BrowserFilterBundle.open(BrowserOfflineShieldTest::asset,index)){
                    data=original.readAllBytes();
                }
            }else data=list(index,scenario);
            downloads.incrementAndGet();
        }
        @Override public int getResponseCode()throws IOException{
            networkEntered.countDown();await(networkRelease);
            return index==1&&scenario==Mode.FAIL_SECOND?503:200;
        }
        @Override public long getContentLengthLong(){return data.length+(scenario==Mode.SHORT&&index==1?100:0);}
        @Override public InputStream getInputStream(){return new ByteArrayInputStream(data);}
        @Override public void connect(){}
        @Override public void disconnect(){}
        @Override public boolean usingProxy(){return false;}
    }
    private static boolean refresh(BrowserProtection b,boolean force)throws Exception{
        CompletableFuture<Boolean> response=new CompletableFuture<>();
        b.refresh(force,(success,message)->response.complete(success));
        return response.get(20,TimeUnit.SECONDS);
    }
    private static InputStream asset(String name)throws IOException{return Files.newInputStream(ASSETS.resolve(name));}
    private static void exercise(Path tmp)throws Exception{
        SharedPreferences pref=memory();
        BrowserSiteBoundary psl=BrowserSiteBoundary.readPinned(asset(BrowserSiteBoundary.ASSET));
        check(psl.isLoaded(),"PSL missing");
        File folder=tmp.resolve("subscriptions").toFile();
        CountDownLatch partial=new CountDownLatch(1),finish=new CountDownLatch(1),started=new CountDownLatch(1);
        BrowserProtection b=new BrowserProtection(pref,folder,name->{
            if(name.endsWith("Privacy.gzip")){partial.countDown();await(finish);}
            return asset(name);
        });
        await(partial);
        check(b.preparing()&&!b.subscriptionsLoaded()&&b.subscriptionRules()==0,"partially published bundle");
        check(b.sourceDigest().isEmpty()&&b.lastUpdated()==0,"stale metadata while preparing");
        CompletableFuture<Boolean> background=new CompletableFuture<>();
        b.refresh(false,(success,message)->background.complete(success));
        check(b.isUpdating(),"queued startup update missing");
        CompletableFuture<Boolean> first=CompletableFuture.supplyAsync(()->{
            started.countDown();
            try{return blocked(b,TRACKER);}catch(Exception e){throw new CompletionException(e);}
        });
        await(started);
        try{first.get(150,TimeUnit.MILLISECONDS);throw new AssertionError("request escaped during local load");}
        catch(TimeoutException expected){check(downloads.get()==0,"download raced startup");}
        finish.countDown();
        await(networkEntered);
        check(first.get(15,TimeUnit.SECONDS),"first script should be blocked before a network reply");
        check(b.isUpdating()&&b.usingBundle()&&!b.limited()&&b.subscriptionsLoaded(),"wrong local state during fetch");
        check(b.subscriptionRules()>200000,"network census with popup and literal nested-path rules");
        check(b.sourceDigest().equals(DIGEST)&&b.lastUpdated()==0,"bundle misrepresented as fresh download");
        check(blocked(b,"https://securepubads.g.doubleclick.net/ad.js"),"seed regression");
        check(blocked(b,"https://www.google-analytics.com/analytics.js"),"script classification lost");
        check(blocked(b,"https://media.net/ads.js"),"both sources unavailable");
        hyperlinkAudits(b);
        bundledPopups(b);
        bundledNestedHostPaths(b);
        check(blocked(b,AD),"missing ad network");
        String destination="https://ads.example.org/no-script.js";
        b.changeOwnerSiteRule(PUBLISHER,"ads.example.org",BrowserOwnerSiteRules.BLOCK);
        check(blocked(b,destination),"owner rule did not block a resource");
        check(b.interceptWorker(request(destination,false),PUBLISHER)!=null,"owner rule not applied to committed worker");
        check(b.intercept(request(destination,false), "https://different.test/")==null,"owner rule widened to another site");
        check(b.intercept(request(destination,true),PUBLISHER)==null,"resource rule blocked explicit main frame");
        b.allowSite(PUBLISHER,true);
        check(!blocked(b,destination),"custom rule bypassed owner's site-wide allow");
        b.allowSite(PUBLISHER,false);
        b.changeOwnerSiteRule(PUBLISHER,"ads.example.org",BrowserOwnerSiteRules.INHERIT);
        check(!blocked(b,destination),"removed owner block remained active");
        b.changeOwnerSiteRule(PUBLISHER,"oajs.openx.net",BrowserOwnerSiteRules.ALLOW);
        check(!blocked(b,AD),"exact owner resource exception lost to subscription");
        check(BrowserOwnerSiteRules.decode(pref.getString("ownerSiteRulesV1","")).decision("publisher.test","oajs.openx.net")==-1,"persisted owner rule missing");
        b.changeOwnerSiteRule(PUBLISHER,"oajs.openx.net",BrowserOwnerSiteRules.INHERIT);
        check(blocked(b,AD),"removed owner exception did not restore subscription");
        check(!blocked(b,"https://ads.example.org/no-script.js"),"false positive");
        check(!blocked(b,"https://openx.net.account.example/sign-in"),"suffix false positive");
        check(b.intercept(request(AD,true),PUBLISHER)==null,"main navigation blocked by resource filter");
        check(b.intercept(request(TRACKER,false),"https://www.hotjar.com/")==null,"third-party rule hit same site");
        check(b.interceptWorker(request(TRACKER,false),PUBLISHER)!=null,"committed worker lost filter");
        b.allowSite(PUBLISHER,true);
        check(!blocked(b,AD)&&b.interceptWorker(request(TRACKER,false),PUBLISHER)==null,"site exception ignored");
        b.allowSite(PUBLISHER,false);b.setEnabled(false);
        check(!blocked(b,AD),"owner toggle ignored");
        b.setEnabled(true);
        check(blocked(b,AD),"owner toggle did not restore protection");
        networkRelease.countDown();
        check(!background.get(15,TimeUnit.SECONDS),"partial refresh reported success");
        check(b.usingBundle()&&!b.updateError().isEmpty()&&b.sourceDigest().equals(DIGEST),"failed refresh displaced pair");
        check(!new File(folder,"active-generation.txt").exists(),"failed refresh promoted partial files");
        mode=Mode.SAME_OFFICIAL_PAIR;
        check(refresh(b,true)&&!b.usingBundle()&&b.sourceDigest().equals(DIGEST)&&blocked(b,AD),
            "real-list refresh while another generation is live");
        mode=Mode.GOOD;
        check(refresh(b,true)&&!b.usingBundle()&&b.subscriptionRules()==205273,"valid update rejected");
        check(blocked(b,AD)&&blocked(b,"https://network-1-unit-15.example.test/"),"new generation not selected");
        check(b.updateError().isEmpty()&&b.lastUpdated()>0,"successful refresh display");
        // The real publishers independently release updates; a newer
        // EasyPrivacy minute and unchanged EasyList must be admitted atomically.
        mode=Mode.MIXED;
        check(refresh(b,true)&&b.subscriptionRules()==205273,"independent official publication versions rejected");
        String newer=b.sourceDigest();
        Path pointer=folder.toPath().resolve("active-generation.txt");
        String id=Files.readString(pointer);
        for(Mode bad:List.of(Mode.SWAPPED,Mode.SHORT,Mode.OLDER,Mode.MALFORMED,Mode.MISSING_RULES,
                Mode.GOOD,Mode.SHRUNK,Mode.OVERFLOW)){
            mode=bad;
            check(!refresh(b,true),"bad generation accepted: "+bad);
            check(b.sourceDigest().equals(newer)&&Files.readString(pointer).equals(id),"failed update altered pair: "+bad);
        }
        int count=downloads.get();
        BrowserProtection cached=new BrowserProtection(pref,folder,n->{
            if(n.equals(BrowserSiteBoundary.ASSET))return asset(n);
            throw new AssertionError("ignored good cache");
        });
        ready(cached);
        check(cached.sourceDigest().equals(newer)&&!cached.usingBundle(),"verified newer cache not loaded");
        check(!refresh(cached,false)&&count==downloads.get(),"fresh cache re-downloaded");
        Files.writeString(pointer,"corrupted");
        BrowserProtection recovered=new BrowserProtection(pref,folder,BrowserOfflineShieldTest::asset);
        ready(recovered);
        check(recovered.recoveredSubscriptions()&&newer.equals(recovered.sourceDigest()),"cache not recovered");
    }
    private static void fallback(Path tmp)throws Exception{
        SharedPreferences pref=memory();
        BrowserProtection damaged=new BrowserProtection(pref,tmp.resolve("no-cache").toFile(),n->
            n.endsWith("Privacy.gzip")?new ByteArrayInputStream(new byte[15]):asset(n));
        ready(damaged);
        check(damaged.limited()&&!damaged.subscriptionsLoaded()&&damaged.subscriptionRules()==0,"broken second asset admitted");
        check(damaged.sourceDigest().isEmpty()&&damaged.lastUpdated()==0,"failed bundle showed old receipt");
        check(!blocked(damaged,AD)&&blocked(damaged,"https://securepubads.g.doubleclick.net/ad.js"),"basic fallback wrong");
        mode=Mode.GOOD;
        check(refresh(damaged,true)&&!damaged.limited(),"online repair failed");
        BrowserProtection noScope=new BrowserProtection(memory(),tmp.resolve("no-psl").toFile(),
            n->{if(n.equals(BrowserSiteBoundary.ASSET))throw new IOException("PSL missing");return asset(n);});
        ready(noScope);
        check(noScope.usingBundle()&&noScope.limited()&&!noScope.updateError().isEmpty(),"PSL failure not visible");
        check(blocked(noScope,AD)&&!blocked(noScope,TRACKER),"unknown party widened rule");
    }
    private static void oldCache(Path tmp)throws Exception{
        File old=tmp.resolve("old-cache").toFile();
        File stage=BrowserFilterCacheStore.newStagingDirectory(old);
        String[] names={"easylist.txt","easyprivacy.txt"};
        for(int i=0;i<2;i++)Files.write(new File(stage,names[i]).toPath(),list(i,Mode.OLDER));
        BrowserFilterCacheStore.commit(old,stage,names,10*1024*1024L);
        BrowserProtection updatedApp=new BrowserProtection(memory(),old,BrowserOfflineShieldTest::asset);
        ready(updatedApp);check(updatedApp.usingBundle()&&blocked(updatedApp,AD),"old cache outranked newer bundle");
        BrowserProtection rescue=new BrowserProtection(memory(),old,n->{
            if(n.equals(BrowserSiteBoundary.ASSET))return asset(n);
            throw new IOException("asset absent");
        });
        ready(rescue);
        check(rescue.recoveredSubscriptions()&&rescue.subscriptionRules()==81000,"older verified fallback lost");
        System.out.println("Browser offline startup and recovery: "+checks+" checks; no device traffic");
    }
    public static void main(String[] args)throws Exception{
        URL.setURLStreamHandlerFactory(protocol->new URLStreamHandler(){
            @Override protected URLConnection openConnection(URL u)throws IOException{
                if(!"https".equals(protocol))throw new IOException("Unexpected protocol");
                return new FakeHttps(u);
            }
        });
        Path tmp=Path.of(args[0]);
        if(args.length==2&&args[1].equals("--nested-host-paths")){
            var b=new BrowserProtection(memory(),tmp.resolve("subscriptions").toFile(),BrowserOfflineShieldTest::asset);
            ready(b);
            check(b.usingBundle()&&b.subscriptionRules()>200000,"verified pinned ordinary source pair not loaded");
            bundledNestedHostPaths(b);
            check(downloads.get()==0,"focused subscription test attempted network access");
            return;
        }
        // Each phase represents a new browser process. Do not retain retired
        // process instances while measuring two simultaneous generations.
        try{exercise(tmp);fallback(tmp);oldCache(tmp);}finally{networkRelease.countDown();}
    }
}
