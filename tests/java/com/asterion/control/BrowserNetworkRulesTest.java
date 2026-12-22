package com.asterion.control;

import java.io.ByteArrayInputStream;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Map;

/** Real network rule parser + matcher, without Android or a benchmark fixture. */
public final class BrowserNetworkRulesTest {
    private static int checks;
    private static void check(boolean ok,String msg){checks++;if(!ok)throw new AssertionError(msg);}
    private static void expect(BrowserNetworkRules.Book b,String resource,String page,String type,boolean nav,int expected){
        int actual=b.decision(resource,page,type,nav);
        check(actual==expected,resource+" / "+page+" "+type+" expected "+expected+" got "+actual);
    }
    private static void first(BrowserSiteBoundary sites,String one,String two){
        check(sites.party(one,two)==BrowserSiteBoundary.Party.FIRST,"same site: "+one+" / "+two);
    }
    private static void third(BrowserSiteBoundary sites,String one,String two){
        check(sites.party(one,two)==BrowserSiteBoundary.Party.THIRD,"distinct site: "+one+" / "+two);
    }
    private static void unknown(BrowserSiteBoundary sites,String one,String two){
        check(sites.party(one,two)==BrowserSiteBoundary.Party.UNKNOWN,"uncertain sites: "+one+" / "+two);
    }
    private static void siteChecks(BrowserSiteBoundary available,Path asset)throws Exception{
        first(available,"cdn.publisher.co.uk","www.publisher.co.uk");
        third(available,"one.publisher.co.uk","other.co.uk");
        third(available,"one.k12.ma.us","two.k12.ma.us");
        third(available,"alpha.blogspot.com","beta.blogspot.com");
        first(available,"assets.alpha.blogspot.com","alpha.BLOGSPOT.com.");
        third(available,"docs.github.io","github.io");
        third(available,"alpha.us-west-1.compute.amazonaws.com","beta.us-west-1.compute.amazonaws.com");
        third(available,"alpha.provider.ck","beta.provider.ck"); // wildcard *.ck
        first(available,"a.www.ck","b.www.ck"); // exception !www.ck
        third(available,"a.provider.kawasaki.jp","b.provider.kawasaki.jp");
        first(available,"a.city.kawasaki.jp","b.city.kawasaki.jp");
        first(available,"a.食狮.公司.cn。","b.xn--85x722f.xn--55qx5d.cn");
        first(available,"a.example.ᬩᬮᬶ.id","b.example.xn--9tfky.id");
        unknown(available,"faß.de","fass.de");
        first(available,"a.unlisted.test","b.unlisted.test"); // implicit * rule
        first(available,"LOCALHOST","localhost.");
        third(available,"192.0.2.12","198.51.100.12");
        first(available,"[0:0:0:0:0:0:0:1]","::1");
        third(available,"::ffff:192.0.2.12","192.0.2.12");
        first(available,"[::ffff:192.0.2.12]","::FFFF:c000:20c");
        unknown(available,"1:2:3:4:5:6:192.0.2.12::","localhost");
        unknown(available,"1:2:3::4::5","localhost");
        unknown(available,"127.1","127.0.0.1");
        unknown(available,"0177.0.0.1","127.0.0.1");
        unknown(available,"0x7f000001","127.0.0.1");
        unknown(available,"256.2.3.4","publisher.test");
        unknown(available,"1.2.3.4.5","publisher.test");
        unknown(available,"[:::]","localhost");
        unknown(available,"fe80::1%local","localhost");
        unknown(available,"host..example","publisher.test");
        unknown(available,"one.githubusercontent.com@publisher.test","publisher.test");
        BrowserSiteBoundary absent=BrowserSiteBoundary.readPinned(null);
        check(!absent.isLoaded(),"missing source cannot supply boundaries");
        unknown(absent,"assets.publisher.co.uk","www.publisher.co.uk");
        first(absent,"www.publisher.co.uk","WWW.PUBLISHER.CO.UK.");
        third(absent,"192.0.2.12","198.51.100.12");
        byte[] changed=Files.readAllBytes(asset);
        changed[changed.length-5]^=1;
        check(!BrowserSiteBoundary.readPinned(new ByteArrayInputStream(changed)).isLoaded(),"changed source rejected");
        check(!BrowserSiteBoundary.readPinned(new ByteArrayInputStream(new byte[512*1024+1])).isLoaded(),"oversized source rejected");
        BrowserNetworkRules.Builder fallback=new BrowserNetworkRules.Builder(absent);
        check(fallback.accept("||publisher.co.uk/tracker$third-party"),"late boundary dependent rule");
        check(fallback.accept("||publisher.co.uk/local$~third-party"),"late boundary dependent first-party rule");
        check(fallback.accept("||publisher.co.uk/obvious$script"),"unscoped protections survive unavailable boundaries");
        check(fallback.accept("@@||publisher.co.uk/obvious/member.js$script,third-party"),"potential member request exception");
        BrowserNetworkRules.Book rules=fallback.build();
        expect(rules,"https://publisher.co.uk/tracker","https://other.co.uk/","image",false,0);
        expect(rules,"https://publisher.co.uk/local","https://assets.publisher.co.uk/","image",false,0);
        expect(rules,"https://publisher.co.uk/local","https://publisher.co.uk/","image",false,1);
        expect(rules,"https://publisher.co.uk/obvious","https://other.co.uk/","script",false,1);
        expect(rules,"https://publisher.co.uk/obvious/member.js","https://other.co.uk/","script",false,-1);
        expect(rules,"https://publisher.co.uk/obvious/member.js","https://publisher.co.uk/","script",false,1);
    }
    private static void destinationScopes(BrowserSiteBoundary suffixes){
        BrowserNetworkRules.Builder builder=new BrowserNetworkRules.Builder(suffixes);
        check(builder.accept("*$to=delivery.test|secondary.test|~forms.delivery.test,script,from=publisher.test|~account.publisher.test"),
            "indexed wildcard admits only explicit destinations and origins");
        check(builder.accept("@@||api.delivery.test/session^$script,from=members.publisher.test,to=api.delivery.test"),
            "legitimate authenticated API exception uses separate source and destination scopes");
        check(builder.accept("/promo-pixel$to=~payments.delivery.test,domain=merchant.test,image"),"negative destination on an indexed path");
        check(builder.accept("||disabled.delivery.test/ad^$from=publisher.test,to=disabled.delivery.test"),"host anchor intersects destination scope");
        check(!builder.accept("||disabled.delivery.test/ad^$badfilter,to=disabled.delivery.test,domain=publisher.test"),
            "alias and option order normalize to the same disabled identity");
        check(builder.accept("*$to=one.test|two.test|deep.two.test,document"),"positive host-indexed document filter");
        check(builder.accept("@@*$to=pay.two.test,document"),"host-indexed navigation and document exception");
        check(builder.accept("@@||publisher.test/safe^$genericblock"),"page generic policy");
        check(builder.accept("*$to=generic-dest.test,script"),"destination-only rule remains generic");
        check(builder.accept("*$to=fallback.test|other-fallback.test,image"),"Multi-destination wildcard is counted as a single active rule");
        check(builder.accept("*$to=temporary.test|other-temporary.test,image"),"candidate disabled at every destination");
        check(!builder.accept("*$image,to=other-temporary.test|temporary.test,badfilter"),"disable removes every indexed copy");
        check(!builder.accept("*$to=~payments.delivery.test,script"),"no unbounded destination-only deny subset");
        check(!builder.accept("*$from=publisher.test,script"),"no unbounded source-only rule");
        check(!builder.accept("/promo-pixel$to=delivery.test|"),"malformed destination list is not silently widened");
        check(!builder.accept("/promo-pixel$to=delivery.test|.*"),"glob destination host not silently stripped");
        check(!builder.accept("/promo-pixel$to=provider.*,domain=merchant.test"),"entity scopes are not interpreted as domains");
        check(!builder.accept("/promo-pixel$to=-bad.test"),"invalid DNS label rejected");
        check(!builder.accept("/promo-pixel$domain=merchant.test,from=publisher.test"),"duplicate source scopes not silently unioned");
        check(!builder.accept("/promo-pixel$to=delivery.test,to=other.test"),"duplicate destination scopes not silently unioned");
        BrowserNetworkRules.Book book=builder.build();
        check(book.count()==8,"only active semantic rules counted, not their destination-index copies");
        String page="https://publisher.test/";
        expect(book,"https://img.delivery.test/banner.js",page,"script",false,1);
        expect(book,"https://secondary.test/banner.js",page,"script",false,1);
        expect(book,"https://notsecondary.test/banner.js",page,"script",false,0);
        expect(book,"https://secondary.test.other.test/banner.js",page,"script",false,0);
        expect(book,"https://forms.delivery.test/checkout.js",page,"script",false,0);
        expect(book,"https://cdn.forms.delivery.test/checkout.js",page,"script",false,0);
        expect(book,"https://img.delivery.test/banner.js",page,"image",false,0);
        expect(book,"https://img.delivery.test/banner.js",page,"",false,0);
        expect(book,"https://img.delivery.test/banner.js","https://account.publisher.test/","script",false,0);
        expect(book,"https://img.delivery.test/banner.js","https://unrelated.test/","script",false,0);
        expect(book,"https://api.delivery.test/session?stage=confirm","https://members.publisher.test/","script",false,-1);
        expect(book,"https://api.delivery.test/session?stage=confirm","https://members.publisher.test/","",false,-1);
        expect(book,"https://api.delivery.test/session?stage=confirm",page,"script",false,1);
        expect(book,"https://api.delivery.test/sessions",page,"script",false,1);
        expect(book,"https://anywhere.test/promo-pixel","https://merchant.test/","image",false,1);
        expect(book,"https://payments.delivery.test/promo-pixel","https://merchant.test/","image",false,0);
        expect(book,"https://payments.delivery.test.evil.test/promo-pixel","https://merchant.test/","image",false,1);
        expect(book,"https://disabled.delivery.test/ad",page,"",false,0);
        expect(book,"https://deep.two.test/redirect",page,"",true,1);
        expect(book,"https://deep.two.test/redirect","https://two.test/","",true,0);
        expect(book,"https://pay.two.test/login",page,"",true,-1);
        check(book.documentAllowed("https://pay.two.test/login"),"matching document exception takes effect");
        expect(book,"https://generic-dest.test/script",page,"script",false,1);
        expect(book,"https://generic-dest.test/script","https://publisher.test/safe","script",false,0);
        expect(book,"https://other-fallback.test/tile",page,"image",false,1);
        expect(book,"https://temporary.test/tile",page,"image",false,0);
        expect(book,"https://other-temporary.test/tile",page,"image",false,0);
    }
    private static void nestedHostPaths(BrowserSiteBoundary sites){
        BrowserNetworkRules.Builder in=new BrowserNetworkRules.Builder(sites);
        check(in.accept("||cdn.test*/sp.js|"),"nested CDN script rule rejected");
        check(in.accept("||cdn.test*/pixel.gif?$image,domain=publisher.test"),"nested scoped image rule");
        check(in.accept("@@||cdn.test*/payment/sp.js|$script,domain=merchant.test"),"nested checkout exception");
        check(in.accept("||cdn.test*/Case.js$match-case"),"nested path match-case");
        check(in.accept("||cdn.test*/retired.js"),"candidate to disable");
        check(!in.accept("||cdn.test*/retired.js$badfilter"),"nested path badfilter");
        for(String wrong:new String[]{"||cdn.test*/","||cdn.test*/?q=", "||cdn.test*/a","||cdn.test*/**",
                "||cdn.*/*/sp.js","||cdn.test*host/sp.js","||cdn.test*/foo*bar"})
            check(!in.accept(wrong),"partial host or non-literal nested path accepted: "+wrong);
        var book=in.build();
        String page="https://publisher.test/story";
        for(String u:new String[]{"https://cdn.test/sp.js","https://assets.cdn.test/folder/sp.js",
                "https://assets.CDN.TEST:8443/deep/SP.JS#here"})
            expect(book,u,page,"script",false,1);
        for(String u:new String[]{"https://cdn.test/","https://cdn.test/folder/shop.js",
                "https://cdn.test/folder/sp.js?version=1","https://cdn.test/sp.js/other",
                "https://cdn.test/download?example=/sp.js","https://cdn.test/shop#/sp.js",
                "https://cdn.test/folder%2Fsp.js","https://cdn.test.example.org/folder/sp.js",
                "https://notcdn.test/folder/sp.js","https://unrelated.test/https://cdn.test/folder/sp.js",
                "https://cdn.test@unrelated.test/folder/sp.js","https://cdn.test/x/retired.js"})
            expect(book,u,page,"script",false,0);
        expect(book,"https://cdn.test/metrics/pixel.gif?id=7",page,"image",false,1);
        expect(book,"https://cdn.test/metrics/pixel.gif",page,"image",false,0);
        expect(book,"https://cdn.test/download?to=/pixel.gif?id=7",page,"image",false,0);
        expect(book,"https://cdn.test/metrics/pixel.gif?id=7","https://merchant.test/","image",false,0);
        expect(book,"https://cdn.test/metrics/pixel.gif?id=7",page,"script",false,0);
        expect(book,"https://cdn.test/metrics/Case.js",page,"script",false,1);
        expect(book,"https://cdn.test/metrics/case.js",page,"script",false,0);
        expect(book,"https://cdn.test/payment/sp.js","https://merchant.test/","script",false,-1);
        expect(book,"https://cdn.test/payment/sp.js",page,"script",false,1);
        expect(book,"https://cdn.test/app/sp.js",page,"",true,0);
    }
    private static void popupTypes(BrowserSiteBoundary sites){
        BrowserNetworkRules.Builder input=new BrowserNetworkRules.Builder(sites);
        check(input.accept("||sponsor.test^$popup"),"the bundled popup resource type was rejected");
        check(input.accept("@@||sponsor.test/sign-in^$popup"),"sign-in popup exception");
        check(input.accept("||ordinary.test^"),"ordinary resource block");
        check(input.accept("||partner.test^$popup,third-party,domain=reader.test"),"scoped popup block");
        check(input.accept("@@||sponsor.test/checkout^$popup,domain=member.test"),"scoped popup exception");
        check(input.accept("||promo.test^$subdocument,popup"),"multiple explicit request types");
        check(input.accept("||disabled.test^$popup"),"candidate for disable");
        check(!input.accept("||disabled.test^$popup,badfilter"),"disable exact popup rule");
        check(input.accept("||same.test^$script"),"ordinary typed resource block");
        check(input.accept("@@||same.test^$popup"),"unrelated popup exception");
        check(input.accept("||sponsor.test/critical^$popup,important"),"specific important popup rule");
        check(input.accept("@@||sponsor.test/critical^$popup"),"same-target ordinary exception");
        check(input.accept("||sibling.test^$third-party,popup"),"strict party dependent block");
        BrowserNetworkRules.Book book=input.build();
        String page="https://reader.test/story";
        expect(book,"https://sponsor.test/path",page,"popup",false,1);
        expect(book,"https://sponsor.test/sign-in?state=ok",page,"popup",false,-1);
        expect(book,"https://sponsor.test/path",page,"script",false,0);
        expect(book,"https://sponsor.test/path",page,"",false,0);
        expect(book,"https://sponsor.test/path",page,"",true,0);
        expect(book,"https://ordinary.test/path",page,"popup",false,0);
        expect(book,"https://partner.test/ad",page,"popup",false,1);
        expect(book,"https://partner.test/ad","https://wrong.test/","popup",false,0);
        expect(book,"https://sibling.test/ad","https://other.sibling.test/","popup",false,0);
        expect(book,"https://sponsor.test/checkout","https://member.test/home","popup",false,-1);
        expect(book,"https://promo.test/deal",page,"subdocument",false,1);
        expect(book,"https://promo.test/deal",page,"popup",false,1);
        expect(book,"https://promo.test/deal",page,"script",false,0);
        expect(book,"https://disabled.test/",page,"popup",false,0);
        expect(book,"https://sponsor.test/path",null,"popup",false,1);
        expect(book,"https://sponsor.test/checkout",null,"popup",false,-1);
        expect(book,"https://partner.test/ad",null,"popup",false,0);
        expect(book,"https://sibling.test/ad",null,"popup",false,0);
        expect(book,"https://sponsor.test.example.test/path",null,"popup",false,0);
        expect(book,"https://same.test/asset",page,"script",false,1);
        expect(book,"https://same.test/asset",page,"",false,0);
        expect(book,"https://sponsor.test/critical",page,"popup",false,1);
        check(book.decision("https://sponsor.test/ad",page,"popup",false,true)==0,
            "genericblock applies to unscoped popup rules");
        check(book.decision("https://partner.test/ad",page,"popup",false,true)==1,
            "genericblock retains source-specific popup rules");
    }
    public static void main(String[] args)throws Exception{
        Path asset=Path.of(args.length==0?"android/app/src/browserData/assets/"+BrowserSiteBoundary.ASSET:args[0]);
        BrowserSiteBoundary suffixes=BrowserSiteBoundary.readPinned(Files.newInputStream(asset));
        check(suffixes.isLoaded(),"pinned ICANN and PRIVATE suffix asset loaded");
        destinationScopes(suffixes);
        nestedHostPaths(suffixes);
        popupTypes(suffixes);
        BrowserNetworkRules.Builder builder=new BrowserNetworkRules.Builder(suffixes);
        String[] rules={
            "||adnet.test^","||publisher.test/assets/promotions/*$~third-party",
            "/scripts/promotion.js","||cdn.test/ad.js$script,domain=publisher.test|~safe.publisher.test",
            "@@||cdn.test/ad.js$script,domain=members.publisher.test",
            "||tracker.test^$third-party","||cdn.test/CaseOnly.js$match-case",
            "|https://fixed.test/sponsor.js|","@@||adnet.test/essential.js",
            "||scoped.test^$image","||excluded.test^$~image",
            "||publisher.test/banners^","||publisher.test/unsafe.js$redirect=noopjs",
            "||ajax.test^$xmlhttprequest","/complex.*regex/","##.advert",
            "||bad.test*foo","||cdn.test/ads.js$domain=",
            "||redirect.test^$document","@@||redirect.test/auth^$document",
            "||adnet.test^","@@||publisher.test/members^$document"};
        int accepted=0;
        for(String r:rules)if(builder.accept(r))accepted++;
        check(accepted==16,"exact supported subset "+accepted);
        check(!builder.accept(rules[0]),"deduplicate");
        BrowserNetworkRules.Book b=builder.build();
        check(b.count()==accepted,"count only accepted network rules");
        expect(b,"https://sub.adnet.test/pixel","https://publisher.test","",false,1);
        expect(b,"https://adnet.test/essential.js","https://publisher.test","script",false,-1);
        expect(b,"https://adnet.test.evil.test/pixel","https://publisher.test","",false,0);
        expect(b,"https://publisher.test/assets/promotions/ad.png","https://publisher.test","image",false,1);
        expect(b,"https://publisher.test/assets/promotions/ad.png","https://other.test","image",false,0);
        expect(b,"https://publisher.test/scripts/promotion.js","https://publisher.test","",false,1);
        expect(b,"https://publisher.test/scripts/main.js","https://publisher.test","script",false,0);
        expect(b,"https://cdn.test/ad.js","https://publisher.test","script",false,1);
        expect(b,"https://cdn.test/ad.js","https://publisher.test","image",false,0);
        expect(b,"https://cdn.test/ad.js","https://publisher.test","",false,0);
        expect(b,"https://cdn.test/ad.js","https://members.publisher.test","script",false,-1);
        expect(b,"https://cdn.test/ad.js","https://safe.publisher.test","script",false,0);
        expect(b,"https://cdn.test/ad.js","https://unrelated.test","script",false,0);
        expect(b,"https://tracker.test/pixel","https://shop.tracker.test","image",false,0);
        expect(b,"https://tracker.test/pixel","https://publisher.test","image",false,1);
        expect(b,"https://cdn.test/CaseOnly.js","https://publisher.test","",false,1);
        expect(b,"https://cdn.test/caseonly.js","https://publisher.test","",false,0);
        expect(b,"https://fixed.test/sponsor.js","https://publisher.test","",false,1);
        expect(b,"https://fixed.test/sponsor.js?x=1","https://publisher.test","",false,0);
        expect(b,"https://scoped.test/logo.png","https://publisher.test","image",false,1);
        expect(b,"https://scoped.test/code.js","https://publisher.test","script",false,0);
        expect(b,"https://excluded.test/logo.png","https://publisher.test","image",false,0);
        expect(b,"https://excluded.test/code.js","https://publisher.test","script",false,1);
        expect(b,"https://excluded.test/code.js","https://publisher.test","",false,0);
        expect(b,"https://publisher.test/banners?x=1","https://publisher.test","",false,1);
        expect(b,"https://publisher.test/banners","https://publisher.test","",false,1);
        expect(b,"https://publisher.test/bannersettings","https://publisher.test","",false,0);
        expect(b,"https://publisher.test/unsafe.js","https://publisher.test","script",false,0);
        expect(b,"https://ajax.test/","https://publisher.test","",false,0);
        expect(b,"https://ajax.test/","https://publisher.test","xmlhttprequest",false,1);
        expect(b,"https://ajax.test/","https://publisher.test","image",false,0);
        expect(b,"https://redirect.test/landing","https://publisher.test","",true,1);
        expect(b,"https://redirect.test/auth?continue=1","https://publisher.test","",true,-1);
        expect(b,"https://adnet.test/essential.js","https://publisher.test","",true,-1);
        expect(b,"https://redirect.test/landing","https://redirect.test","",true,0);
        check(b.documentAllowed("https://publisher.test/members?one=1"),"explicit document exception");
        check(b.documentAllowed("https://publisher.test/members?one=1"),"cached exact document exception");
        check(!b.documentAllowed("https://publisher.test/membership"),"separator boundary");
        check(!b.documentAllowed("https://adnet.test/essential.js"),"resource exception is not document-wide");
        check(!b.documentAllowed("https://publisher.test/ordinary"),"ordinary document remains shielded");
        check(!b.documentAllowed("https://publisher.test.evil.test/members"),"lookalike not allowed");
        expect(b,"https://publisher.test/scripts/promotion.js","https://publisher.test","",true,0);
        expect(b,"https://adnet.test/","https://publisher.test","",true,1);
        expect(b,"https://adnet.test/","https://adnet.test","",true,0);
        expect(b,"file:///ads.js","https://publisher.test","",false,0);
        expect(b,"https://publisher.test/","about:blank","",false,0);
        check("script".equals(BrowserNetworkRules.requestType(Map.of("Sec-Fetch-Dest","script"))),"script evidence");
        check("".equals(BrowserNetworkRules.requestType(Map.of("Accept","*/*"))),"unknown type");
        check("stylesheet".equals(BrowserNetworkRules.requestType(Map.of("sec-fetch-dest","style"))),"stylesheet evidence");
        check("xmlhttprequest".equals(BrowserNetworkRules.requestType(Map.of("Sec-Fetch-Dest","empty","Sec-Fetch-Mode","cors"))),"explicit fetch metadata");
        check("xmlhttprequest".equals(BrowserNetworkRules.requestType(Map.of("Sec-Fetch-Dest","empty","Sec-Fetch-Mode","same-origin"))),"same-origin fetch metadata");
        check("".equals(BrowserNetworkRules.requestType(Map.of("Sec-Fetch-Dest","empty","Sec-Fetch-Mode","no-cors"))),"ambiguous beacon/fetch not guessed");
        check("".equals(BrowserNetworkRules.requestType(Map.of("Sec-Fetch-Mode","cors"))),"absent destination is not empty");
        check("document".equals(BrowserNetworkRules.requestType(Map.of("Sec-Fetch-Dest","document"))),"document evidence");
        check("image".equals(BrowserNetworkRules.requestType(Map.of("Accept","image/avif,image/webp,image/*,*/*;q=0.8"))),"WebView image Accept");
        check("stylesheet".equals(BrowserNetworkRules.requestType(Map.of("Accept","text/css,*/*;q=0.1"))),"WebView CSS Accept");
        check("".equals(BrowserNetworkRules.requestType(Map.of("Accept","text/html,image/avif,*/*"))),"document Accept cannot be inferred as image");
        check("".equals(BrowserNetworkRules.requestType(Map.of("Sec-Fetch-Dest","empty","Accept","image/png"))),"explicit ambiguous destination overrides Accept");
        BrowserNetworkRules.Builder expanded=new BrowserNetworkRules.Builder(suffixes);
        check(expanded.accept("/ad^$image"),"short indexed literal");
        check(expanded.accept("||assets.test^$css,3p"),"CSS and party aliases");
        check(expanded.accept("||publisher.test/x$xhr,1p"),"XHR and first party aliases");
        check(expanded.accept("@@||assets.test/essential.css$css"),"typed exception alias");
        BrowserNetworkRules.Book e=expanded.build();
        expect(e,"https://publisher.test/ad/banner","https://publisher.test",BrowserNetworkRules.requestType(Map.of("Accept","image/*")),false,1);
        expect(e,"https://publisher.test/adapter/banner","https://publisher.test","image",false,0);
        expect(e,"https://assets.test/main.css","https://publisher.test","stylesheet",false,1);
        expect(e,"https://assets.test/essential.css","https://publisher.test","stylesheet",false,-1);
        expect(e,"https://publisher.test/x","https://publisher.test","xmlhttprequest",false,1);
        expect(e,"https://publisher.test/x","https://other.test","xmlhttprequest",false,0);
        check("script".equals(BrowserNetworkRules.requestType(Map.of("Accept","application/javascript,text/javascript,*/*;q=0.1"))),"explicit JS MIME evidence");
        check("".equals(BrowserNetworkRules.requestType(Map.of("Accept","text/javascript,text/html"))),"mixed JS and HTML ambiguous");
        BrowserNetworkRules.Builder priority=new BrowserNetworkRules.Builder(suffixes);
        check(priority.accept("||priority.test/advert.js$script,important"),"important supported");
        check(priority.accept("@@||priority.test^$script"),"normal exception");
        check(priority.accept("||disabled.test^$image,third-party"),"rule subject to disable");
        check(!priority.accept("||disabled.test^$3p,image,badfilter"),"badfilter is a disable not a block");
        check(!priority.accept("||future.test^$badfilter"),"disable can precede target");
        check(priority.accept("||future.test^"),"target accepted before book finalization");
        check(priority.accept("@@||ordinary.test^"),"normal exception");
        check(priority.accept("||ordinary.test^"),"normal block");
        check(!priority.accept("@@||ordinary.test^$badfilter"),"exception can be disabled");
        BrowserNetworkRules.Book q=priority.build();
        expect(q,"https://priority.test/advert.js","https://publisher.test","script",false,1);
        expect(q,"https://priority.test/ordinary.js","https://publisher.test","script",false,-1);
        expect(q,"https://disabled.test/img.png","https://publisher.test","image",false,0);
        expect(q,"https://future.test/ad","https://publisher.test","",false,0);
        expect(q,"https://ordinary.test/ad","https://publisher.test","",false,1);
        check(q.count()==3,"disabled rules not counted as active");
        BrowserNetworkRules.Builder policies=new BrowserNetworkRules.Builder(suffixes);
        check(policies.accept("@@||publisher.test^$generichide"),"generic hide policy");
        check(policies.accept("@@||publisher.test/private$specifichide"),"specific hide policy");
        check(policies.accept("@@||other.test^$elemhide"),"all hide policy");
        check(policies.accept("||publisher.test/ad.js"),"independent network block");
        check(policies.accept("@@||publisher.test/ad.js$script"),"typed allow");
        check(!policies.accept("||publisher.test^$generichide"),"blocking cosmetic modifier rejected");
        BrowserNetworkRules.Book policy=policies.build();
        BrowserNetworkRules.Builder generic=new BrowserNetworkRules.Builder(suffixes);
        check(generic.accept("@@||publisher.test/members^$genericblock,generichide"),"combined page modifiers");
        check(generic.accept("||generic-ad.test^"),"target-anchored generic filter");
        check(generic.accept("||excluded-ad.test^$domain=~safe.test"),"exclusion-only generic filter");
        check(generic.accept("||scoped-ad.test^$domain=publisher.test"),"publisher-specific filter");
        check(generic.accept("||priority-ad.test^$important"),"important block");
        check(!generic.accept("||wrong.test^$genericblock"),"genericblock never becomes a block itself");
        check(!generic.accept("@@||wrong.test^$genericblock,script"),"genericblock never becomes an asset allow");
        BrowserNetworkRules.Book genericBook=generic.build();
        String members="https://publisher.test/members?one=1";
        check(genericBook.genericBlocksDisabled(members),"exact page generic exception");
        check(!genericBook.documentAllowed(members),"generic exception isn't a blanket allow");
        check(genericBook.hideExceptions(members)==BrowserNetworkRules.GENERIC_HIDE,"cosmetic flags remain independent");
        expect(genericBook,"https://generic-ad.test/a",members,"script",false,0);
        expect(genericBook,"https://generic-ad.test/a","https://publisher.test/membership","script",false,1);
        expect(genericBook,"https://excluded-ad.test/a",members,"script",false,0);
        expect(genericBook,"https://scoped-ad.test/a",members,"script",false,1);
        expect(genericBook,"https://priority-ad.test/a",members,"script",false,1);
        check(genericBook.decision("https://generic-ad.test/a",members,"script",false,false)==1,
            "a referrer cannot suppress rules without the top-document policy");
        check(policy.hideExceptions("https://publisher.test/home")==BrowserNetworkRules.GENERIC_HIDE,"generic only");
        check(policy.hideExceptions("https://publisher.test/private")==3,"combined exact document policy");
        check(policy.hideExceptions("https://other.test/")==3,"all hide");
        check(policy.hideExceptions("https://else.test/")==0,"no exception");
        check(!policy.documentAllowed("https://publisher.test/"),"hide exception is not network allow");
        expect(policy,"https://publisher.test/ad.js","https://publisher.test/","image",false,1);
        expect(policy,"https://publisher.test/ad.js","https://publisher.test/","script",false,-1);
        expect(policy,"https://publisher.test/ad.js","https://publisher.test/","",false,-1);
        BrowserNetworkRules.Builder webView=new BrowserNetworkRules.Builder(suffixes);
        check(webView.accept("||delivery.publisher.test/shared^"),"representative shared host blocker");
        check(webView.accept("@@||delivery.publisher.test/shared/member.js$script"),"legitimate typed script exception");
        check(webView.accept("||delivery.publisher.test/private^$image"),"positively typed image rule");
        check(webView.accept("@@|https://publisher.test/checkout?place=A%23B|$document"),"exact document allow");
        check(webView.accept("/redirect-ad-marker"),"literal network resource block");
        BrowserNetworkRules.Book viewed=webView.build();
        String page="https://publisher.test/";
        String member="https://delivery.publisher.test/shared/member.js";
        String banner="https://delivery.publisher.test/private/banner";
        Map<String,String> contradictory=Map.of("Sec-Fetch-Dest","script","sec-fetch-dest","image");
        check("".equals(BrowserNetworkRules.requestType(contradictory)),"conflicting duplicate destinations are unknown");
        check("script".equals(BrowserNetworkRules.requestType(Map.of("Sec-Fetch-Dest"," Script ","sec-fetch-dest","script"))),"matching duplicate destinations retain evidence");
        expect(viewed,member,page,BrowserNetworkRules.requestType(contradictory),false,-1);
        expect(viewed,banner,page,BrowserNetworkRules.requestType(contradictory),false,0);
        expect(viewed,banner,page,BrowserNetworkRules.requestType(Map.of("Sec-Fetch-Dest","image")),false,1);
        expect(viewed,banner,page,BrowserNetworkRules.requestType(Map.of("Accept","image/png;q=0.000, */*;q=1")),false,0);
        expect(viewed,banner,page,BrowserNetworkRules.requestType(Map.of("Accept","text/css;q=0, image/png;q=0.001")),false,1);
        expect(viewed,banner,page,BrowserNetworkRules.requestType(Map.of("Accept","image/png;q=0.9, text/css;q=0.1")),false,0);
        expect(viewed,banner,page,BrowserNetworkRules.requestType(Map.of("Accept","image/png;q=0.0001")),false,0);
        expect(viewed,banner,page,BrowserNetworkRules.requestType(Map.of("Accept","image/png;q=1.000;q=0")),false,0);
        expect(viewed,banner,page,BrowserNetworkRules.requestType(Map.of("Accept","image/png","accept","text/css")),false,0);
        expect(viewed,banner,page,BrowserNetworkRules.requestType(Map.of("Accept","image/png","accept","text/css","sec-fetch-dest","image")),false,1);
        expect(viewed,banner,page,BrowserNetworkRules.requestType(Map.of("Accept","image/png","Sec-Fetch-Mode","navigate")),false,0);
        check("".equals(BrowserNetworkRules.requestType(Map.of("Sec-Fetch-Dest","empty","Sec-Fetch-Mode","cors","sec-fetch-mode","no-cors"))),"conflicting fetch modes are unknown");
        check(viewed.documentAllowed("https://publisher.test/checkout?place=A%23B"),"exact base document allowed");
        check(viewed.documentAllowed("https://publisher.test/checkout?place=A%23B#step2"),"exact document exception survives a local hash route");
        check(!viewed.documentAllowed("https://publisher.test/checkout?place=A%23C#step2"),"query remains exact even with fragment");
        expect(viewed,"https://publisher.test/widgets#/redirect-ad-marker",page,"image",false,0);
        expect(viewed,"https://publisher.test/widgets?redirect=/redirect-ad-marker#local",page,"image",false,1);
        BrowserNetworkRules.Builder sites=new BrowserNetworkRules.Builder(suffixes);
        check(sites.accept("||github.io/analytics$script,third-party"),"tenant-scoped third-party rule");
        check(sites.accept("||workers.dev/promoted$script,~third-party"),"tenant-scoped first-party rule");
        check(sites.accept("/tenant-ad$script,third-party"),"control rule over IP literals");
        BrowserNetworkRules.Book tenantRules=sites.build();
        expect(tenantRules,"https://stats.content.github.io/analytics","https://blog.content.github.io/","script",false,0);
        expect(tenantRules,"https://stats.adnetwork.github.io/analytics","https://content.github.io/","script",false,1);
        expect(tenantRules,"https://stats.publisher.workers.dev/promoted","https://news.publisher.workers.dev/","script",false,1);
        expect(tenantRules,"https://driver.other.workers.dev/promoted","https://publisher.workers.dev/","script",false,0);
        expect(tenantRules,"https://192.0.2.9/tenant-ad","https://198.51.100.9/","script",false,1);
        expect(tenantRules,"https://[::1]/tenant-ad","https://[0:0:0:0:0:0:0:1]/","script",false,0);
        expect(tenantRules,"https://[::ffff:192.0.2.9]/tenant-ad","https://192.0.2.9/","script",false,1);
        expect(tenantRules,"https://127.1/tenant-ad","https://127.0.0.1/","script",false,0);
        BrowserNetworkRules.Builder regex=new BrowserNetworkRules.Builder(suffixes);
        check(regex.accept("/sponsor-[0-9]+\\.js$/$script,domain=publisher.test,third-party"),"scoped character range and regex end anchor");
        check(regex.accept("@@/sponsor-42\\.js$/$script,domain=publisher.test"),"scoped exact regex exception");
        check(regex.accept("/^https:\\/\\/cdn\\.test\\/promo-.*\\.png$/$image,to=cdn.test"),"regex start/end bounded to destination");
        check(regex.accept("/Track[0-9]?-asset/$match-case,to=cdn.test,script"),"optional regex character and exact case");
        check(regex.accept("/campaign-[0-9]+\\.gif$/$image,to=cdn.test"),"regex before scoped disable");
        check(!regex.accept("/campaign-[0-9]+\\.gif$/$image,badfilter,to=cdn.test"),"regex anchor is not an option marker");
        check(!regex.accept("/sponsor-.*/"),"unscoped regex remains unsupported");
        check(!regex.accept("/sponsor-(foo|bar)/$to=cdn.test"),"alternation or grouping is not accidentally widened");
        check(!regex.accept("/sponsor-.*?/$to=cdn.test"),"lazy quantifier outside subset rejected");
        check(!regex.accept("/sponsor-[0-9/$to=cdn.test"),"malformed character class rejected");
        BrowserNetworkRules.Book regular=regex.build();
        check(regular.count()==4,"only supported scoped regexes remain active");
        expect(regular,"https://ads.other.test/sponsor-123.js","https://publisher.test","script",false,1);
        expect(regular,"https://ads.other.test/sponsor-.js","https://publisher.test","script",false,0);
        expect(regular,"https://ads.other.test/sponsor-42.js","https://publisher.test","script",false,-1);
        expect(regular,"https://ads.other.test/sponsor-123.js?needed=1","https://publisher.test","script",false,0);
        expect(regular,"https://ads.other.test/sponsor-123.js#local","https://publisher.test","script",false,1);
        expect(regular,"https://ads.other.test/sponsor-123.js","https://else.test","script",false,0);
        expect(regular,"https://ads.other.test/sponsor-123.js","https://publisher.test","image",false,0);
        expect(regular,"https://cdn.test/promo-new.png","https://publisher.test","image",false,1);
        expect(regular,"https://cdn.test/other?redirect=https://cdn.test/promo-new.png","https://publisher.test","image",false,0);
        expect(regular,"https://cdn.test.evil.test/promo-new.png","https://publisher.test","image",false,0);
        expect(regular,"https://cdn.test/Track-asset.js","https://publisher.test","script",false,1);
        expect(regular,"https://cdn.test/Track7-asset.js","https://publisher.test","script",false,1);
        expect(regular,"https://cdn.test/Track77-asset.js","https://publisher.test","script",false,0);
        expect(regular,"https://cdn.test/track7-asset.js","https://publisher.test","script",false,0);
        expect(regular,"https://cdn.test/campaign-3.gif","https://publisher.test","image",false,0);
        siteChecks(suffixes,asset);
        System.out.println("BROWSER_NETWORK_RULES_PASS "+checks+" assertions");
    }
}
