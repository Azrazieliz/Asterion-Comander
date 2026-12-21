package com.asterion.control;

/** Executable JVM-only CSS safety and site-scoping acceptance. */
public final class BrowserCosmeticFiltersTest {
  private static int checks=0;
  private static void check(boolean condition,String message){
    checks++;
    if(!condition)throw new AssertionError(message);
  }
  private static void has(String css,String expected,String message){
    check(css.contains(expected),message+" missing "+expected);
  }
  private static void lacks(String css,String unexpected,String message){
    check(!css.contains(unexpected),message+" unexpectedly contains "+unexpected);
  }
  private static void publicSuffixEntities()throws Exception{
    java.nio.file.Path assets=java.nio.file.Path.of("android/app/src/browserData/assets/browser");
    BrowserSiteBoundary psl=BrowserSiteBoundary.readPinned(java.nio.file.Files.newInputStream(assets.resolve("public_suffix_list.dat")));
    check(psl.isLoaded(),"real pinned suffix list");
    for(String name:new String[]{"www.brand.fr","www.brand.co.uk","www.brand.github.io"})
      check("www.brand.*".equals(psl.cosmeticEntity(name)),"registrant and labels: "+name);
    check("www.city.*".equals(psl.cosmeticEntity("www.city.kawasaki.jp")),"PSL exception");
    for(String name:new String[]{"co.uk","github.io","x.kawasaki.jp","www.google.invalid","127.0.0.1"})
      check(psl.cosmeticEntity(name)==null,"no guessed entity: "+name);
    BrowserCosmeticFilters.Builder custom=new BrowserCosmeticFilters.Builder(psl);
    for(String rule:new String[]{"brand.*##.brand-ad","www.brand.*#@#.generic-ad","##.generic-ad",
         "~brand.*##.other-ad","site.fr,brand.*##.mixed","~brand.*#@#.mixed",
         "*.brand.*##.invalid","www.*.brand.*##.invalid","bran_d.*##.invalid"})
        custom.accept(rule);
    BrowserCosmeticFilters.Book c=custom.build();
    String country=c.cssForHost("news.www.brand.co.uk"),other=c.cssForHost("www.brand.co.uk.example.com");
    has(country,".brand-ad{","entity targeted on country suffix");
    has(country,".mixed{","mixed literal/entity admission");
    lacks(country,".generic-ad{","entity exception applies before generic CSS");
    lacks(country,".other-ad{","entity exclusion");
    lacks(country,".invalid{","unsupported hostname globs and invalid labels");
    lacks(other,".brand-ad{","entity does not match hostname substring");
    has(other,".generic-ad{","site exception not widened to another registrant");
    has(other,".other-ad{","exclusion not widened");
    lacks(other,".mixed{","no mixed rule on unrelated host");
    BrowserCosmeticFilters.Builder absent=new BrowserCosmeticFilters.Builder();
    for(String line:new String[]{"brand.*##.scoped","~brand.*##.excluded","##.possibly-excepted",
        "brand.*#@#.possibly-excepted","www.example.com##.literal"})absent.accept(line);
    String withheld=absent.build().cssForHost("www.example.com");
    has(withheld,".literal{","ordinary exact domains still function without the boundary list");
    lacks(withheld,".scoped{","no entity guessing");
    lacks(withheld,".excluded{","unknown exclusion not broadened into a global hide");
    lacks(withheld,".possibly-excepted{","unknown exception is not silently discarded");
    BrowserCosmeticFilters.Builder shipped=new BrowserCosmeticFilters.Builder(psl);
    try(var zipped=new java.util.zip.GZIPInputStream(java.nio.file.Files.newInputStream(assets.resolve("BrowserEasyList.gzip")));
        var reader=new java.io.BufferedReader(new java.io.InputStreamReader(zipped,java.nio.charset.StandardCharsets.UTF_8))){
      for(String line;(line=reader.readLine())!=null;)shipped.accept(line);
    }
    var rules=shipped.build();
    String shopping=".commercial-unit-mobile-top > div[data-pla=\"1\"]{";
    for(String host:new String[]{"www.google.fr","www.google.co.uk","www.google.com"}){
      String css=String.join("",rules.cssBatchesForHost(host,false,true));
      has(css,shopping,"shipping search shopping filter on "+host);
      has(css,"#tads[aria-label]{","shipping ad result filter on "+host);
    }
    for(String host:new String[]{"www.google.com.example.org","notgoogle.fr","google.github.io","google.co.uk"}){
      lacks(String.join("",rules.cssBatchesForHost(host,false,true)),shopping,"do not apply www entity rule: "+host);
    }
    String merchant="li[data-promoted=\"true\"]{";
    has(String.join("",rules.cssBatchesForHost("www.opentable.co.uk",false,true)),merchant,
        "shipping merchant promotions filter");
    lacks(String.join("",rules.cssBatchesForHost("unrelated.org",false,true)),merchant,"merchant filter not global");
  }
  public static void main(String[] args)throws Exception{
    publicSuffixEntities();
    BrowserCosmeticFilters.Builder b=new BrowserCosmeticFilters.Builder();
    b.accept("##.generic-ad");
    b.accept("##[id^=\"sponsored_\"]");
    b.accept("example.com##.targeted-ad");
    b.accept("foo.example.com##.nested-ad");
    b.accept("example.com,news.test##.multi-site-banner");
    b.accept("example.com,~safe.example.com##.exclude-safe");
    b.accept("safe.example.com#@#.generic-ad");
    b.accept("news.test#@#.multi-site-banner");
    b.accept("##body");
    b.accept("##.ad, body");
    b.accept("##html:has(.ad)");
    b.accept("##.ad, *");
    b.accept("##:is(html,.ad)");
    b.accept("##:not(.advert)");
    b.accept("##.ad, div");
    b.accept("##.ad, :is(html,.hide)");
    b.accept("##div:not(:has(.advert))");
    b.accept("##.ad\u002f*inline*\u002f div");
    b.accept("##.complex:not(.ok):has([data-sponsored])");
    b.accept("##div:has(> .sponsor)");
    b.accept("##[data-label=\"x, body\"]");
    b.accept("##*");
    b.accept("##:root");
    b.accept("##div;body{display:none}");
    b.accept("##div{color:red}");
    b.accept("##div:has-text(sponsored)");
    b.accept("##div:-abp-properties(p)");
    b.accept("ads.example.com##.ads-dot");
    b.accept("http://evil##.unsafe-url-domain");
    b.accept("example.com##.targeted-ad");
    BrowserCosmeticFilters.Book book=b.build();
    String example=book.cssForHost("example.com");
    String nested=book.cssForHost("foo.example.com");
    String safe=book.cssForHost("safe.example.com");
    String news=book.cssForHost("news.test");
    String other=book.cssForHost("unrelated.test");
    has(example,".generic-ad{display:none!important;","generic");
    has(example,".targeted-ad{display:none!important;","site");
    has(example,".multi-site-banner{display:none!important;","multiple");
    has(example,".exclude-safe{display:none!important;","exclude elsewhere");
    has(nested,".nested-ad{display:none!important;","nested domain");
    has(nested,".targeted-ad{display:none!important;","parent domain scope");
    lacks(safe,".generic-ad{display:none!important;","exception hides no generic");
    lacks(safe,".exclude-safe{display:none!important;","domain exclusion");
    has(safe,".targeted-ad{display:none!important;","scoped parent survives");
    lacks(news,".multi-site-banner{display:none!important;","domain exception");
    has(other,".generic-ad{display:none!important;","global site default");
    lacks(other,".targeted-ad{display:none!important;","unrelated domain");
    lacks(other,".multi-site-banner{display:none!important;","unrelated multi");
    lacks(other,"body{display:none", "never hide entire body");
    lacks(other,".ad, body", "selector list cannot hide body");
    lacks(other,"html:has", "compound root selector rejected");
    lacks(other,".ad, *", "selector list cannot hide every element");
    lacks(other,":is(html", "root cannot be reached through a functional pseudo");
    lacks(other,":not(.advert)", "negative selector is not a positive anchor");
    lacks(other,".ad, div", "every branch needs evidence");
    lacks(other,"div:not(:has", "inverted relational selector is not evidence");
    lacks(other,"/*inline*/", "CSS comments cannot supply a hidden anchor");
    has(other,".complex:not(.ok):has([data-sponsored]){", "scoped native relational CSS");
    has(other,"div:has(> .sponsor){", "explicit element with positive relational evidence");
    has(other,"[data-label=\"x, body\"]{", "quoted comma is not a selector boundary");
    check(nested.indexOf(".targeted-ad{")<nested.indexOf(".nested-ad{"),"domain index preserves accepted rule order");
    BrowserCosmeticFilters.Builder limited=new BrowserCosmeticFilters.Builder();
    for(int i=0;i<6000;i++)limited.accept("##.generic-fixture-"+i+"-long-selector");
    limited.accept("publisher.test##.site-critical-ad");
    limited.accept("publisher.test#@#.generic-fixture-5998-long-selector");
    BrowserCosmeticFilters.Book complete=limited.build();
    java.util.List<String> batches=complete.cssBatchesForHost("publisher.test");
    String prioritized=String.join("",batches);
    check(batches.size()>1,"large accepted rulebook needs multiple IPC chunks");
    check(batches.get(0).startsWith(".site-critical-ad"),"site priority preserved");
    for(String batch:batches)check(batch.length()<=96000&&batch.endsWith("}\n"),"bounded complete rule boundaries");
    has(prioritized,".site-critical-ad{display:none","site rule survives generic CSS volume");
    has(prioritized,".generic-fixture-5999-long-selector{display:none","last accepted generic rule is not discarded");
    lacks(prioritized,".generic-fixture-5998-long-selector{display:none","exception applies even to late chunks");
    check(prioritized.equals(complete.cssForHost("publisher.test")),"all chunks represent complete rulebook");
    lacks(other,":root{display:none", "never hide root");
    lacks(other,"div;body", "no CSS rule injection");
    lacks(other,"{color:red}", "no arbitrary CSS declaration");
    lacks(other,"has-text", "no unimplemented selector");
    lacks(other,":-abp-", "no extended ABP selector");
    lacks(example,".unsafe-url-domain", "reject invalid scoped domain");
    check(book.cssForHost("localhost").isEmpty(),"invalid host");
    check(book.cssForHost("evil.example.com.attacker.test").contains(".generic-ad"),"global on lookalike");
    lacks(book.cssForHost("evil.example.com.attacker.test"),".targeted-ad", "strict host suffix");
    check(book.count()>=7,"parsed supported hide rules");
    for(String batch:book.cssBatchesForHost("example.com"))check(batch.length()<=96000,"bounded CSS delivery");
    check(book.cssForHost("example.com").indexOf(".targeted-ad{")==book.cssForHost("example.com").lastIndexOf(".targeted-ad{"),"duplicate accepted selector emitted once");
    String targetedOnly=String.join("",complete.cssBatchesForHost("publisher.test",false,true));
    has(targetedOnly,".site-critical-ad{display:none","specific hiding retained");
    lacks(targetedOnly,".generic-fixture-","generic hiding suppressed");
    String genericOnly=String.join("",complete.cssBatchesForHost("publisher.test",true,false));
    lacks(genericOnly,".site-critical-ad","specific hiding suppressed");
    has(genericOnly,".generic-fixture-5999-long-selector","generic hiding retained");
    lacks(genericOnly,".generic-fixture-5998-long-selector{display:none","exceptions still applied");
    check(complete.cssBatchesForHost("publisher.test",false,false).isEmpty(),"all hiding suppressed");
    System.out.println("BROWSER_COSMETIC_PASS "+checks+" assertions");
  }
}
