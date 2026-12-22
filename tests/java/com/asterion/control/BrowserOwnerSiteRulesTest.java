package com.asterion.control;

/** Exact per-tab owner rule scope, immutable snapshots and durable codec. */
public final class BrowserOwnerSiteRulesTest {
  private static int checks;
  private static void check(boolean yes,String message){checks++;if(!yes)throw new AssertionError(message);}
  private static void fails(Runnable task){
    try{task.run();}catch(IllegalArgumentException expected){checks++;return;}
    throw new AssertionError("Invalid rule accepted");
  }
  public static void main(String[] args){
    var empty=BrowserOwnerSiteRules.empty();
    var b=empty.change("News.Example","ADS.Example",BrowserOwnerSiteRules.BLOCK);
    check(empty.decision("news.example","ads.example")==0,"old immutable snapshot");
    check(b.decision("news.example","ads.example")==1,"exact owner block");
    check(b.decision("other.example","ads.example")==0,"other site unaffected");
    check(b.decision("www.news.example","ads.example")==0,"source subdomain unaffected");
    check(b.decision("news.example","sub.ads.example")==0,"target subdomain unaffected");
    check(b.decision("news.example.","ADS.EXAMPLE.")==1,"canonical DNS spelling");
    var a=b.change("news.example","ads.example",-1).change("news.example","cdn.example",1);
    check(a.decision("news.example","ads.example")==-1,"allow replaces block");
    check(b.decision("news.example","ads.example")==1,"previous generation unchanged");
    check(a.forSite("news.example").size()==2,"only bound site inventory");
    check(a.forSite("other.example").isEmpty(),"unrelated site inventory");
    var restored=BrowserOwnerSiteRules.decode(a.encode());
    check(restored.encode().equals(a.encode()),"codec preserves exact rules");
    check(restored.decision("news.example","ads.example")==-1,"allow restored");
    check(restored.change("news.example","ads.example",0).decision("news.example","ads.example")==0,"inherit restores subscription policy");
    for(String invalid:new String[]{"https://ads.example","ads.example/path","ads.example:443","*.example","a\tb.example"," user.example","ad.example?x=1","-bad.example","bad..example","127.1"})
      fails(()->empty.change("news.example",invalid,1));
    fails(()->empty.change("news.example","ads.example",2));
    fails(()->BrowserOwnerSiteRules.decode("asterion-browser-site-rules/1\nnews.example\tads.example\t1\nnews.example\tads.example\t-1\n"));
    fails(()->BrowserOwnerSiteRules.decode("asterion-browser-site-rules/1\nnews.example\tads.example\tgarbage\n"));
    fails(()->BrowserOwnerSiteRules.decode("wrong\n"));
    var capped=empty;
    for(int i=0;i<256;i++)capped=capped.change("news.example","r"+i+".example",1);
    check(capped.forSite("news.example").size()==256,"limit includes full capacity");
    var finalCapped=capped;
    fails(()->finalCapped.change("news.example","extra.example",1));
    check(capped.change("news.example","r0.example",-1).decision("news.example","r0.example")==-1,"replace existing rule at capacity");
    System.out.println("BrowserOwnerSiteRules: "+checks+" checks passed");
  }
}
