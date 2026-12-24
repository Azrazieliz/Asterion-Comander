package com.asterion.control;
public final class BrowserNavigationPolicyTest {
    private static int assertions;
    private static final String P="https://duckduckgo.com/?q=";
    private static void equal(Object expected,Object actual){
        assertions++;
        if(!expected.equals(actual))throw new AssertionError("Expected "+expected+"; got "+actual);
    }
    private static void firstPopup(){
        String page="https://reader.test/story",target="https://ads.test/promo";
        java.util.function.Supplier<BrowserNavigationPolicy.PopupStart> start=()->
            BrowserNavigationPolicy.PopupStart.from(page,page,7,0);
        var direct=start.get();
        equal(page,direct.take(target,false,page,page,7,0));
        equal(true,direct.take(target,false,page,page,7,0)==null);
        var blank=start.get();
        equal(true,blank.take("about:blank",false,page,page,7,0)==null);
        equal(true,blank.pending());
        equal(true,blank.started("about:blank",0));
        equal(page,blank.take(target,false,page,page,7,1));
        var repeatBlank=start.get();
        equal(true,repeatBlank.started("about:blank",0));
        equal(false,repeatBlank.started("about:blank",1));
        equal(true,repeatBlank.take(target,false,page,page,7,2)==null);
        var unobservedStart=start.get();
        equal(false,unobservedStart.started("https://accounts.test/login",0));
        equal(true,unobservedStart.take(target,false,page,page,7,1)==null);
        equal(true,start.get().take(target,true,page,page,7,0)==null); // HTTP redirect
        equal(true,start.get().take(target,false,page,page,8,0)==null); // opener reload
        equal(true,start.get().take(target,false,page,page,7,1)==null); // owner navigation
        equal(true,start.get().take(target,false,null,page,7,0)==null); // opener closed
        equal(true,start.get().take(target,false,page,"https://reader.test/other",7,0)==null);
        equal(true,start.get().take("file:///example",false,page,page,7,0)==null);
        equal(true,BrowserNavigationPolicy.PopupStart.from(null,page,7,0)==null);
    }
    public static void main(String[] args){
        firstPopup();
        String home=BrowserNavigationPolicy.HOME;
        equal(home,BrowserNavigationPolicy.resolve("",P));
        equal(home,BrowserNavigationPolicy.resolve(home,P));
        equal("https://example.com",BrowserNavigationPolicy.resolve("example.com",P));
        equal("https://example.com:8443/path",BrowserNavigationPolicy.resolve("example.com:8443/path",P));
        equal("HTTP://example.com/",BrowserNavigationPolicy.resolve("HTTP://example.com/",P));
        equal(P+"hello+world",BrowserNavigationPolicy.resolve("hello world",P));
        equal(P+"caf%C3%A9",BrowserNavigationPolicy.resolve("café",P));
        for(String bad:new String[]{"javascript:alert(1)","file:///etc/passwd","data:text/html,test","intent://x","https://user:pass@example.com/","https://example.com:65536","https://example.com:0","https://example.com\\evil","https://example.com\nother","https://","https://example.com:bad"}){
            equal(home,BrowserNavigationPolicy.resolve(bad,P));
        }
        // The configured search engines receive the same UTF-8 terms as data,
        // never as new parameters. Repeated tab restoration preserves raw bytes.
        for(String provider:new String[]{"https://www.google.com/search?q=",
            "https://www.bing.com/search?q=",P,"https://search.brave.com/search?q="}){
            String expected=provider+"caf%C3%A9+%26+C%2B%2B+100%25+2%2B2%3D4";
            String entered=BrowserNavigationPolicy.resolve("café & C++ 100% 2+2=4",provider);
            equal(expected,entered);
            String accepted=BrowserNavigationPolicy.committedSessionUrl(entered,entered,null);
            equal(expected,accepted);
            for(int i=0;i<3;i++){
                accepted=BrowserNavigationPolicy.sessionUrl(accepted);
                equal(expected,accepted);
            }
            equal(expected.substring("https://".length()),BrowserNavigationPolicy.compactAddress(accepted,true));
        }
        String notes="https://reader.example.test/chapters/2?q=literal%2520space#/notes?word=R%26D";
        equal(notes,BrowserNavigationPolicy.sessionUrl(notes));
        equal(notes,BrowserNavigationPolicy.committedSessionUrl(notes,notes,null));
        for(String excluded:new String[]{"https://reader.example.test/login",
            "https://reader.example.test/?password=","https://reader.example.test/#/library?access_token="}){
            equal(home,BrowserNavigationPolicy.sessionUrl(excluded));
            equal(home,BrowserNavigationPolicy.committedSessionUrl(excluded,excluded,null));
            equal("reader.example.test",BrowserNavigationPolicy.compactAddress(excluded,true));
        }
        // The former path-only fallback silently reopened the wrong page.
        // Refusing a non-replayable/sensitive link preserves the privacy gate.
        equal(home,BrowserNavigationPolicy.sessionUrl("https://example.com/a%20b?token=secret#oauth"));
        String images="https://www.bing.com/images/search?q=olive+oil&form=HDRSC3&first=1&cw=1080&ch=2340";
        String other="https://www.bing.com/images/search?q=black+olives&form=HDRSC3&first=1";
        equal(images,BrowserNavigationPolicy.sessionUrl(images));
        equal(other,BrowserNavigationPolicy.sessionUrl(other));
        equal(false,BrowserNavigationPolicy.sessionUrl(images).equals(BrowserNavigationPolicy.sessionUrl(other)));
        String encoded="https://www.bing.com/images/search?q=huile%20d%27olive%20%26%20citron&FORM=HDRSC3#results";
        equal(encoded,BrowserNavigationPolicy.sessionUrl(encoded));
        equal(encoded,BrowserNavigationPolicy.resolve(BrowserNavigationPolicy.sessionUrl(encoded),P));
        equal("https://www.google.com/search?q=olive+oil&tbm=isch",BrowserNavigationPolicy.sessionUrl("https://www.google.com/search?q=olive+oil&tbm=isch"));
        equal("https://duckduckgo.com/?q=olive+oil&ia=images",BrowserNavigationPolicy.sessionUrl("https://duckduckgo.com/?q=olive+oil&ia=images"));
        equal("https://search.brave.com/images?q=olive+oil&source=web",BrowserNavigationPolicy.sessionUrl("https://search.brave.com/images?q=olive+oil&source=web"));
        equal("https://example.com/article?page=2#section-3",BrowserNavigationPolicy.sessionUrl("https://example.com/article?page=2#section-3"));
        equal("https://example.com/a%20b",BrowserNavigationPolicy.sessionUrl("https://example.com/a%20b"));
        String pixiv="https://www.pixiv.net/en/tags/Fate/artworks?mode=safe&s_mode=s_tag&order=date_d&ai_type=1";
        equal(pixiv,BrowserNavigationPolicy.sessionUrl(pixiv));
        String chapter="https://reader.example.test/book?chapter_id=42&view_mode=continuous#/books/12/chapter-42";
        equal(chapter,BrowserNavigationPolicy.sessionUrl(chapter));
        equal(chapter,BrowserNavigationPolicy.resolve(BrowserNavigationPolicy.sessionUrl(chapter),P));
        String hashbang="https://reader.example.test/#!/library/volume-3";
        equal(hashbang,BrowserNavigationPolicy.sessionUrl(hashbang));
        String routeQuery="https://reader.example.test/book?view_mode=continuous#/books/12/chapter-42?chapter_id=42&lang=fr";
        equal(routeQuery,BrowserNavigationPolicy.sessionUrl(routeQuery));
        equal(routeQuery,BrowserNavigationPolicy.committedSessionUrl(routeQuery,routeQuery,null));
        equal(routeQuery,BrowserNavigationPolicy.resolve(BrowserNavigationPolicy.sessionUrl(routeQuery),P));
        equal("reader.example.test/book?view_mode=continuous#/books/12/chapter-42?chapter_id=42&lang=fr",
            BrowserNavigationPolicy.compactAddress(routeQuery,true));
        equal("www.bing.com/images/search?q=huile%20d%27olive%20%26%20citron&FORM=HDRSC3#results",
            BrowserNavigationPolicy.compactAddress(encoded,true));
        equal("www.bing.com",BrowserNavigationPolicy.compactAddress(encoded,false));
        equal("example.com",BrowserNavigationPolicy.compactAddress("https://example.com/oauth/callback?token=sample",true));
        equal("example.com:8443",BrowserNavigationPolicy.compactAddress("https://example.com:8443/",true));
        equal("",BrowserNavigationPolicy.compactAddress(home,true));
        BrowserNavigationPolicy.AddressDraft firstDraft=new BrowserNavigationPolicy.AddressDraft();
        BrowserNavigationPolicy.AddressDraft secondDraft=new BrowserNavigationPolicy.AddressDraft();
        equal(routeQuery,firstDraft.display(routeQuery));equal(true,firstDraft.typed()==null);
        firstDraft.edit("unsent query");firstDraft.selection(4,6);
        equal("unsent query",firstDraft.display(encoded));equal(4,firstDraft.start());equal(6,firstDraft.end());
        equal(encoded,secondDraft.display(encoded));equal(true,secondDraft.typed()==null);
        firstDraft.edit("");equal("",firstDraft.typed());equal(0,firstDraft.start());
        firstDraft.clear();equal(encoded,firstDraft.display(encoded));equal(true,firstDraft.typed()==null);
        // A single slash denotes the root of a hash-based application, not
        // a missing route. Keep the original query/fragment spelling.
        for(String suffix:new String[]{"#/", "#!/", "#/?page=2&lang=fr", "#!/?q=R%26D"}){
            String root="https://reader.example.test/app?view=grid"+suffix;
            equal(root,BrowserNavigationPolicy.committedSessionUrl(root,root,null));
            equal(root,BrowserNavigationPolicy.sessionUrl(BrowserNavigationPolicy.sessionUrl(root)));
        }
        for(String suffix:new String[]{"#/?access_token=secret","#//","#//!bad","#/../login","#/?q=x&"})
            equal(home,BrowserNavigationPolicy.sessionUrl("https://reader.example.test/"+suffix));
        String hashbangQuery="https://reader.example.test/#!/library/volume-3?tag=Fate%20Grand%20Order&page=2";
        equal(hashbangQuery,BrowserNavigationPolicy.sessionUrl(hashbangQuery));
        equal(home,BrowserNavigationPolicy.sessionUrl("https://reader.example.test/#/auth/callback?page=1"));
        equal(home,BrowserNavigationPolicy.sessionUrl("https://reader.example.test/#/library?%74oken=secret"));
        equal(home,BrowserNavigationPolicy.sessionUrl("https://reader.example.test/#/library?unclassified=secret"));
        equal(home,BrowserNavigationPolicy.sessionUrl("https://reader.example.test/#/library?page=2&"));
        equal(home,BrowserNavigationPolicy.sessionUrl("https://reader.example.test/#/library?q=https%3A%2F%2Fexample.com"));
        equal(home,BrowserNavigationPolicy.sessionUrl("https://reader.example.test/#section?access_token=secret"));
        equal(home,BrowserNavigationPolicy.sessionUrl("https://reader.example.test/#/library%3Fpage=2"));
        equal(home,BrowserNavigationPolicy.sessionUrl("https://reader.example.test/#/auth/callback"));
        equal(home,BrowserNavigationPolicy.sessionUrl("https://reader.example.test/#/library/../token"));
        equal(home,BrowserNavigationPolicy.sessionUrl("https://reader.example.test/#/library?access_token=secret"));
        for(String sensitive:new String[]{
            "https://example.com/?access_token=secret",
            "https://example.com/?%74oken=secret",
            "https://example.com/?q=olive+oil&code=secret",
            "https://example.com/?q=olive+oil;token=secret",
            "https://example.com/?q=https%3A%2F%2Fexample.com%2F%3Ftoken%3Dsecret",
            "https://example.com/?q=olive%0Aoil",
            "https://example.com/?q=olive+oil#access_token=secret",
            "https://example.com/oauth/callback?q=secret",
            "https://example.com/reset/secret",
            "https://www.bing.com.evil.test/images/search?q=olive+oil&form=HDRSC3",
            "https://example.com/article?unclassified=secret",
            "https://example.com/?q=x&"
        })equal(home,BrowserNavigationPolicy.sessionUrl(sensitive));
        equal(home,BrowserNavigationPolicy.sessionUrl("https://user@example.com/"));
        equal(home,BrowserNavigationPolicy.sessionUrl("file:///private"));
        equal(home,BrowserNavigationPolicy.sessionUrl(null));
        equal(home,BrowserNavigationPolicy.sessionUrl("https://example.com/"+"x".repeat(1201)));
        equal(images,BrowserNavigationPolicy.committedSessionUrl(images,images,null));
        equal(other,BrowserNavigationPolicy.committedSessionUrl(other,other,images));
        equal(home,BrowserNavigationPolicy.committedSessionUrl(images,images,images));
        equal(home,BrowserNavigationPolicy.committedSessionUrl(images,null,null));
        equal(home,BrowserNavigationPolicy.committedSessionUrl(images,other,null));
        equal(home,BrowserNavigationPolicy.committedSessionUrl(null,null,null));
        equal(home,BrowserNavigationPolicy.committedSessionUrl("https://example.com/?token=secret","https://example.com/?token=secret",null));
        equal(home,BrowserNavigationPolicy.sessionUrl("not a stored address"));
        equal(home,BrowserNavigationPolicy.sessionUrl("example.com"));
        BrowserNavigationPolicy.DocumentTitle titles=new BrowserNavigationPolicy.DocumentTitle();
        equal(true,titles.observe(images,"Olive oil","Olive oil"));
        equal("Olive oil",titles.forPage(images,"fallback"));
        equal("fallback",titles.forPage(other,"fallback"));
        equal("fallback",titles.forPage(null,"fallback"));
        equal(true,titles.observe(other,"Black olives","Black olives"));
        equal(false,titles.observe(other,"Olive oil","Black olives"));
        equal("Black olives",titles.forPage(other,"fallback"));
        equal(false,titles.observe(home,"Home","Home"));
        equal(true,titles.observe(other,"",""));
        equal("fallback",titles.forPage(other,"fallback"));
        equal(true,titles.observe(images,"Olive oil","Olive oil"));
        titles.clear();
        equal("fallback",titles.forPage(images,"fallback"));
        String accented="https://reader.example.test/?q=caf%C3%A9+%26+C%2B%2B";
        String inRoute="https://reader.example.test/C++/caf%C3%A9#/%E6%9C%AC?word=olive+oil";
        for(String term:new String[]{"café"," CAFÉ ","cafe\u0301","café & C++","C++","caf%C3%A9","saved","reader.example"," "}){
            BrowserNavigationPolicy.SavedPageFilter filter=new BrowserNavigationPolicy.SavedPageFilter(term);
            equal(accented,filter.matchingUrl(accented,"Saved page"));
        }
        for(String term:new String[]{"olive oil","本","café","C++/café","word=olive+oil"})
            equal(inRoute,new BrowserNavigationPolicy.SavedPageFilter(term).matchingUrl(inRoute,null));
        equal(home,new BrowserNavigationPolicy.SavedPageFilter("C  /café").matchingUrl(inRoute,null));
        equal(home,new BrowserNavigationPolicy.SavedPageFilter("chapter").matchingUrl(accented,"Saved page"));
        equal(home,new BrowserNavigationPolicy.SavedPageFilter("saved").matchingUrl("https://reader.example.test/login","Saved page"));
        equal(home,new BrowserNavigationPolicy.SavedPageFilter("").matchingUrl("https://reader.example.test/login","Saved page"));
        equal(home,new BrowserNavigationPolicy.SavedPageFilter(null).matchingUrl(null,null));
        equal(true,new BrowserNavigationPolicy.SavedPageFilter(" ").empty());
        equal(false,new BrowserNavigationPolicy.SavedPageFilter("books").empty());
        // Rotation and process recreation encode equivalent decisions using
        // different representations. Missing markers in a recorded snapshot
        // are not equivalent to a legacy snapshot without recovery metadata.
        java.util.List<Integer> flags=java.util.List.of(0,1);
        equal(false,BrowserNavigationPolicy.bundleRecovery(false,2,null,0));
        equal(false,BrowserNavigationPolicy.diskRecovery(false,2,0,null));
        for(int i=0;i<2;i++){
            equal(i==1,BrowserNavigationPolicy.bundleRecovery(true,2,flags,i));
            equal(i==1,BrowserNavigationPolicy.diskRecovery(true,2,2,i==1));
            equal(true,BrowserNavigationPolicy.bundleRecovery(true,2,null,i));
            equal(true,BrowserNavigationPolicy.bundleRecovery(true,2,java.util.List.of(0),i));
            equal(true,BrowserNavigationPolicy.bundleRecovery(true,2,java.util.List.of(0,0,1),i));
            equal(true,BrowserNavigationPolicy.diskRecovery(true,2,1,false));
            equal(true,BrowserNavigationPolicy.diskRecovery(true,2,3,false));
        }
        equal(true,BrowserNavigationPolicy.bundleRecovery(true,2,java.util.Arrays.asList(0,null),1));
        equal(true,BrowserNavigationPolicy.bundleRecovery(true,1,java.util.List.of(false),0));
        equal(true,BrowserNavigationPolicy.diskRecovery(true,2,2,null));
        equal(true,BrowserNavigationPolicy.diskRecovery(true,1,1,"false"));
        equal(true,BrowserNavigationPolicy.diskRecovery(true,1,1,0));
        for(int mask=0;mask<8;mask++){
            equal(mask==7,BrowserNavigationPolicy.allowPopup((mask&1)!=0,(mask&2)!=0,(mask&4)!=0));
        }
        equal(false,BrowserNavigationPolicy.allowPopupIntent(true,true,true,true,false,null));
        equal(false,BrowserNavigationPolicy.allowPopupIntent(false,true,true,true,true,"https://login.example/"));
        equal(true,BrowserNavigationPolicy.allowPopupIntent(true,true,true,true,false,"https://login.example/"));
        equal(true,BrowserNavigationPolicy.allowPopupIntent(true,true,true,true,true,null));
        equal(true,BrowserNavigationPolicy.allowPopupIntent(true,true,true,false,false,null));
        equal(false,BrowserNavigationPolicy.allowPopupIntent(true,true,false,true,true,null));
        equal(false,BrowserNavigationPolicy.allowPopupIntent(true,true,true,true,false,"javascript:alert(1)"));
        equal(true,BrowserNavigationPolicy.samePopupDestination("https://login.example:443/a?q=1#top","https://LOGIN.example/a?q=1#other"));
        equal(false,BrowserNavigationPolicy.samePopupDestination("https://reader.example/article","https://advertiser.example/"));
        equal(false,BrowserNavigationPolicy.samePopupDestination("https://reader.example/article?q=1","https://reader.example/article?q=2"));
        equal(true,BrowserNavigationPolicy.sameDocument("https://example.com/","https://example.com/"));
        equal(false,BrowserNavigationPolicy.sameDocument("https://example.com/","https://example.com/login"));
        equal(false,BrowserNavigationPolicy.sameDocument("https://example.com/",home));
        equal(false,BrowserNavigationPolicy.sameDocument(home,home));
        equal(false,BrowserNavigationPolicy.sameDocument(null,null));
        equal(true,BrowserNavigationPolicy.sameHttpsOrigin("https://example.com","https://EXAMPLE.com:443/path"));
        equal(true,BrowserNavigationPolicy.sameHttpsOrigin("https://example.com:8443","https://example.com:8443/a"));
        equal(false,BrowserNavigationPolicy.sameHttpsOrigin("https://example.com:8443","https://example.com"));
        equal(false,BrowserNavigationPolicy.sameHttpsOrigin("https://example.com.evil.test","https://example.com"));
        equal(false,BrowserNavigationPolicy.sameHttpsOrigin("https://sub.example.com","https://example.com"));
        equal(false,BrowserNavigationPolicy.sameHttpsOrigin("http://example.com","https://example.com"));
        equal(false,BrowserNavigationPolicy.sameHttpsOrigin("https://user@example.com","https://example.com"));
        equal(false,BrowserNavigationPolicy.sameHttpsOrigin(null,"https://example.com"));
        equal(false,BrowserNavigationPolicy.sameHttpsOrigin("https://example.com",home));
        String oldPage="http://reader.example.test:8080/book?page=1#intro";
        String route="http://reader.example.test:8080/book?page=2#/library?chapter_id=17";
        equal(true,BrowserNavigationPolicy.confirmsHistoryNavigation(oldPage,route,route,route,null,false));
        equal(route,BrowserNavigationPolicy.committedSessionUrl(route,route,null));
        equal(false,BrowserNavigationPolicy.confirmsHistoryNavigation(oldPage,route,oldPage,route,null,false));
        equal(false,BrowserNavigationPolicy.confirmsHistoryNavigation(oldPage,route,route,oldPage,null,false));
        equal(false,BrowserNavigationPolicy.confirmsHistoryNavigation(oldPage,route,route,null,null,false));
        equal(false,BrowserNavigationPolicy.confirmsHistoryNavigation(oldPage,route,route,route,route,false));
        equal(false,BrowserNavigationPolicy.confirmsHistoryNavigation(oldPage,route,route,route,null,true));
        equal(false,BrowserNavigationPolicy.confirmsHistoryNavigation(null,route,route,route,null,false));
        for(String offOrigin:new String[]{"https://reader.example.test:8080/book?page=2",
            "http://reader.example.test/book?page=2","http://foreign.example.test:8080/book?page=2"}){
            equal(false,BrowserNavigationPolicy.confirmsHistoryNavigation(oldPage,offOrigin,offOrigin,offOrigin,null,false));
        }
        String equivalent="http://READER.example.test:80/book?page=2";
        equal(true,BrowserNavigationPolicy.confirmsHistoryNavigation("http://reader.example.test/book",equivalent,equivalent,equivalent,null,false));
        String secret="http://reader.example.test:8080/book?token=hidden";
        equal(true,BrowserNavigationPolicy.confirmsHistoryNavigation(oldPage,secret,secret,secret,null,false));
        equal(home,BrowserNavigationPolicy.committedSessionUrl(secret,secret,null));
        equal(true,BrowserNavigationPolicy.fragmentOnlyNavigation(oldPage,"http://reader.example.test:8080/book?page=1#next"));
        equal(true,BrowserNavigationPolicy.fragmentOnlyNavigation(oldPage,"http://reader.example.test:8080/book?page=1"));
        equal(false,BrowserNavigationPolicy.fragmentOnlyNavigation(oldPage,oldPage));
        equal(false,BrowserNavigationPolicy.fragmentOnlyNavigation(oldPage,route));
        equal(false,BrowserNavigationPolicy.fragmentOnlyNavigation(oldPage,"http://reader.example.test:8080/other?page=1#intro"));
        equal(false,BrowserNavigationPolicy.fragmentOnlyNavigation(null,route));
        BrowserNavigationPolicy.NavigationFailure unavailable=BrowserNavigationPolicy.mainFrameFailure(
            route,route,"GET",BrowserNavigationPolicy.FailureKind.HTTP,503);
        equal(true,unavailable.retryable);
        equal(route,unavailable.url);
        equal("Page returned HTTP 503",unavailable.message());
        equal(home,BrowserNavigationPolicy.committedSessionUrl(route,route,unavailable.url));
        equal(true,BrowserNavigationPolicy.mainFrameFailure(route,oldPage,"GET",BrowserNavigationPolicy.FailureKind.HTTP,503)==null);
        equal(true,BrowserNavigationPolicy.mainFrameFailure(route,route,"GET",BrowserNavigationPolicy.FailureKind.HTTP,200)==null);
        equal(true,BrowserNavigationPolicy.mainFrameFailure(route,route,"GET",BrowserNavigationPolicy.FailureKind.HTTP,612)==null);
        equal(true,BrowserNavigationPolicy.mainFrameFailure(home,home,"GET",BrowserNavigationPolicy.FailureKind.NETWORK,0)==null);
        for(String unsafeMethod:new String[]{"POST","PUT","HEAD","get","",null})
            equal(false,BrowserNavigationPolicy.mainFrameFailure(route,route,unsafeMethod,BrowserNavigationPolicy.FailureKind.TIMEOUT,0).retryable);
        BrowserNavigationPolicy.NavigationFailure certificate=BrowserNavigationPolicy.mainFrameFailure(
            route,route,"GET",BrowserNavigationPolicy.FailureKind.CERTIFICATE,0);
        equal(false,certificate.retryable);
        equal("Secure connection blocked: certificate verification failed",certificate.message());
        equal(false,BrowserNavigationPolicy.mainFrameFailure(secret,secret,null,BrowserNavigationPolicy.FailureKind.DNS,0).message().contains("hidden"));
        BrowserNavigationPolicy.NavigationFailures failures=new BrowserNavigationPolicy.NavigationFailures();
        BrowserNavigationPolicy.FailureKind http=BrowserNavigationPolicy.FailureKind.HTTP;
        BrowserNavigationPolicy.FailureKind tls=BrowserNavigationPolicy.FailureKind.CERTIFICATE;
        // WebView implementations may post the network response callback
        // ahead of the start callback, including on an app-initiated URL.
        failures.prepare();
        equal(true,failures.response(route,route,"GET",http,503,100)==null);
        equal(503,failures.start(route,101).status);
        equal(true,failures.finish(route,102)==null);
        equal(true,failures.response(oldPage,route,"GET",http,503,200)==null);
        equal(true,failures.finish(oldPage,201)==null);
        equal(503,failures.start(route,202).status);
        equal(404,failures.response(route,route,"GET",http,404,203).status);
        equal(true,failures.finish(route,204)==null);
        // The commit can also be the first callback admitting the URL.
        equal(true,failures.response(oldPage,route,"GET",http,503,300)==null);
        equal(true,failures.commit(oldPage,301)==null);
        equal(503,failures.commit(route,302).status);
        equal(503,failures.start(route,303).status);
        equal(true,failures.finish(route,304)==null);
        failures.prepare();
        equal(true,failures.response(oldPage,route,"GET",http,503,400)==null);
        equal(true,failures.start(oldPage,401)==null);
        equal(true,failures.start(route,402)==null);
        failures.prepare();
        equal(true,failures.response(route,route,"GET",http,503,500)==null);
        failures.prepare();
        equal(true,failures.start(route,501)==null);
        failures.prepare();
        equal(true,failures.response(oldPage,route,"GET",http,503,600)==null);
        equal(true,failures.start(route,5700)==null);
        failures.prepare();
        equal(true,failures.response(route,route,null,tls,0,6000)==null);
        equal(true,failures.response(route,route,"GET",http,503,6001)==null);
        equal(tls,failures.start(route,6002).kind);
        String workerPage="https://reader.example.test:8443/book?q=a%2Bb%26c";
        String routeA=workerPage+"#/books/chapter-1",routeB=workerPage+"#/books/chapter-2";
        equal(workerPage,BrowserNavigationPolicy.exactWorkerReferrer(java.util.Map.of("rEfErEr",workerPage)));
        equal(workerPage,BrowserNavigationPolicy.exactWorkerReferrer(java.util.Map.of("Referer",workerPage,"referer",workerPage)));
        equal("",BrowserNavigationPolicy.exactWorkerReferrer(java.util.Map.of("Referer",workerPage,"referer",routeA)));
        equal("",BrowserNavigationPolicy.exactWorkerReferrer(java.util.Map.of("Referer",workerPage,"referer","")));
        equal("",BrowserNavigationPolicy.exactWorkerReferrer(java.util.Map.of("Referer",routeA)));
        equal("",BrowserNavigationPolicy.exactWorkerReferrer(java.util.Map.of("Referer","https://reader.example.test:8443/")));
        equal("",BrowserNavigationPolicy.exactWorkerReferrer(java.util.Map.of("Referer","https://reader.example.test:8443")));
        equal("",BrowserNavigationPolicy.exactWorkerReferrer(java.util.Map.of("Referer","https://owner:secret@reader.example.test/book")));
        equal("",BrowserNavigationPolicy.exactWorkerReferrer(null));
        String queryAddress="https://reader.example.test/?chapter=2";
        equal(queryAddress,BrowserNavigationPolicy.exactWorkerReferrer(java.util.Map.of("Referer",queryAddress)));
        BrowserNavigationPolicy.WorkerContext<String> fragments=new BrowserNavigationPolicy.WorkerContext<>(workerPage);
        fragments.include("other-path",workerPage.replace("/book?","/other?"));
        fragments.include("other-encoding",workerPage.replace("%2B","+"));
        fragments.include("other-port",workerPage.replace(":8443",""));
        fragments.include("pending",null);
        equal(true,fragments.document()==null);
        fragments.include("one",routeA);
        equal(routeA,fragments.document());
        equal("one",fragments.uniqueSource());
        fragments.include("two",routeA);
        equal(routeA,fragments.document());
        equal(true,fragments.uniqueSource()==null);
        fragments.include("three",routeB);
        equal(true,fragments.document()==null);
        equal(true,fragments.uniqueSource()==null);
        String publishingTab="https://publisher.example.test/account?page=7#visible";
        String embedded="https://widgets.example.net/forms?id=widgets%2Fstate";
        equal(embedded,BrowserNavigationPolicy.resourceRulePage(publishingTab,java.util.Map.of("referer",embedded)));
        equal("https://widgets.example.net/",BrowserNavigationPolicy.resourceRulePage(publishingTab,
            java.util.Map.of("Referer","https://widgets.example.net/")));
        equal(publishingTab,BrowserNavigationPolicy.resourceRulePage(publishingTab,
            java.util.Map.of("Referer",embedded,"REFERER","https://unrelated.example.test/other")));
        for(String invalidReferrer:new String[]{embedded+"#state","https://person:token@widgets.example.net/forms",
            embedded+",https://unrelated.example.test/forms","file:///data/browser/profile"})
            equal(publishingTab,BrowserNavigationPolicy.resourceRulePage(publishingTab,java.util.Map.of("Referer",invalidReferrer)));
        equal(true,BrowserNavigationPolicy.samePermissionDocument(routeA,routeA,19,19));
        equal(false,BrowserNavigationPolicy.samePermissionDocument(routeA,routeB,19,19));
        equal(false,BrowserNavigationPolicy.samePermissionDocument(routeA,routeA,19,20));
        equal(false,BrowserNavigationPolicy.samePermissionDocument(routeA,null,19,19));
        String[] devices={"microphone","camera"},location={"coarse","fine"};
        equal(true,BrowserNavigationPolicy.permissionResultAllows(devices,
            new String[]{"camera","microphone"},new int[]{0,0},0,-1,false));
        equal(false,BrowserNavigationPolicy.permissionResultAllows(devices,devices,new int[]{-1,0},0,-1,false));
        equal(false,BrowserNavigationPolicy.permissionResultAllows(devices,new String[]{"microphone","microphone"},
            new int[]{0,0},0,-1,false));
        equal(false,BrowserNavigationPolicy.permissionResultAllows(devices,location,new int[]{0,0},0,-1,false));
        equal(false,BrowserNavigationPolicy.permissionResultAllows(devices,devices,new int[0],0,-1,false));
        equal(true,BrowserNavigationPolicy.permissionResultAllows(location,location,new int[]{0,-1},0,-1,true));
        equal(false,BrowserNavigationPolicy.permissionResultAllows(location,location,new int[]{-1,-1},0,-1,true));
        equal(false,BrowserNavigationPolicy.permissionResultAllows(location,location,new int[]{0,7},0,-1,true));
        System.out.println("BrowserNavigationPolicy: "+assertions+" assertions passed");
    }
}
