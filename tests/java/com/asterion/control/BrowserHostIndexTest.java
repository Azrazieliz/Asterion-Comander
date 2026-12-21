package com.asterion.control;
import java.nio.file.Files;
import java.nio.file.Path;
/** Differential oracle: the ordinary matcher still handles explicit aliases
 * and non-canonical spelling, which must agree with the compact host path. */
public final class BrowserHostIndexTest {
    private static void add(BrowserNetworkRules.Builder b,String line){
        if(!b.accept(line))throw new AssertionError("Rejected: "+line);
    }
    public static void main(String[] args)throws Exception{
        BrowserSiteBoundary psl=BrowserSiteBoundary.readPinned(Files.newInputStream(
            Path.of("android/app/src/browserData/assets/"+BrowserSiteBoundary.ASSET)));
        if(!psl.isLoaded())throw new AssertionError("PSL");
        int checks=0;
        for(BrowserSiteBoundary sites:new BrowserSiteBoundary[]{psl,BrowserSiteBoundary.unavailable()}){
            BrowserNetworkRules.Builder fast=new BrowserNetworkRules.Builder(sites);
            BrowserNetworkRules.Builder prior=new BrowserNetworkRules.Builder(sites);
            String[] rules={"||b.test^","||track.test^$third-party","||unused.test^","||excluded.test^$third-party",
                "||both.test^","||both.test^$third-party","||img.test^","@@||b.test/signup",
                "@@||track.test/library.js$script","||b.test/signup/ads$important",
                "@@||user.test^$genericblock","@@||host.other^$document","@@||img.test^$image,domain=host.other"};
            for(String rule:rules){
                add(fast,rule);
                add(prior,rule.replace(".test^",".TEST^"));
                if(fast.accept(rule))throw new AssertionError("duplicate "+rule);
            }
            for(String bad:new String[]{"||unused.test$badfilter","||excluded.test^$3p,badfilter",
                "||both.test^$badfilter,~1p","||img.test^$script,badfilter"}){
                fast.accept(bad);prior.accept(bad);
            }
            BrowserNetworkRules.Book first=fast.build(),control=prior.build();
            if(first.count()!=10||first.count()!=control.count())throw new AssertionError("active count "+first.count());
            fast.accept("||late.test^");
            if(first.decision("https://late.test/","https://publisher.test/","",false)!=0)
                throw new AssertionError("mutable snapshot");
            for(String host:new String[]{"b.test","sub.b.test","notb.test","b.test.evil","track.test",
                "unused.test","excluded.test","both.test","img.test","other.test","TRACK.test.","x.track.test"})
            for(String part:new String[]{"","?item=1","/signup","/signup/ads","/library.js",":443/a%20b","#fragment"})
            for(String top:new String[]{"publisher.test","track.test","b.test","host.other","user.test","img.test"})
            for(String type:new String[]{"","image","script"})
            for(boolean navigation:new boolean[]{false,true}){
                String u="https://"+host+part,p="https://"+top+"/";
                int got=first.decision(u,p,type,navigation),expected=control.decision(u,p,type,navigation);
                if(got!=expected)throw new AssertionError(u+" on "+p+" got "+got+" expected "+expected);
                ++checks;
            }
        }
        System.out.println("Host index: "+checks+" decision comparisons, duplicates, disabled aliases and immutable snapshots passed");
    }
}
