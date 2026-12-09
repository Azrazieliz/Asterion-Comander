package com.asterion.control;

import java.util.Map;

/** Real network rule parser + matcher, without Android or a benchmark fixture. */
public final class BrowserNetworkRulesTest {
    private static int checks;
    private static void check(boolean ok,String msg){checks++;if(!ok)throw new AssertionError(msg);}
    private static void expect(BrowserNetworkRules.Book b,String resource,String page,String type,boolean nav,int expected){
        int actual=b.decision(resource,page,type,nav);
        check(actual==expected,resource+" / "+page+" "+type+" expected "+expected+" got "+actual);
    }
    public static void main(String[] args){
        BrowserNetworkRules.Builder builder=new BrowserNetworkRules.Builder();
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
        BrowserNetworkRules.Builder expanded=new BrowserNetworkRules.Builder();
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
        BrowserNetworkRules.Builder priority=new BrowserNetworkRules.Builder();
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
        BrowserNetworkRules.Builder policies=new BrowserNetworkRules.Builder();
        check(policies.accept("@@||publisher.test^$generichide"),"generic hide policy");
        check(policies.accept("@@||publisher.test/private$specifichide"),"specific hide policy");
        check(policies.accept("@@||other.test^$elemhide"),"all hide policy");
        check(policies.accept("||publisher.test/ad.js"),"independent network block");
        check(policies.accept("@@||publisher.test/ad.js$script"),"typed allow");
        check(!policies.accept("||publisher.test^$generichide"),"blocking cosmetic modifier rejected");
        BrowserNetworkRules.Book policy=policies.build();
        check(policy.hideExceptions("https://publisher.test/home")==BrowserNetworkRules.GENERIC_HIDE,"generic only");
        check(policy.hideExceptions("https://publisher.test/private")==3,"combined exact document policy");
        check(policy.hideExceptions("https://other.test/")==3,"all hide");
        check(policy.hideExceptions("https://else.test/")==0,"no exception");
        check(!policy.documentAllowed("https://publisher.test/"),"hide exception is not network allow");
        expect(policy,"https://publisher.test/ad.js","https://publisher.test/","image",false,1);
        expect(policy,"https://publisher.test/ad.js","https://publisher.test/","script",false,-1);
        expect(policy,"https://publisher.test/ad.js","https://publisher.test/","",false,-1);
        BrowserNetworkRules.Builder webView=new BrowserNetworkRules.Builder();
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
        System.out.println("BROWSER_NETWORK_RULES_PASS "+checks+" assertions");
    }
}
