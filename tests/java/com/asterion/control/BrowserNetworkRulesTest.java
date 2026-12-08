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
        check(expanded.accept("/ad/$image"),"short indexed literal");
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
        System.out.println("BROWSER_NETWORK_RULES_PASS "+checks+" assertions");
    }
}
