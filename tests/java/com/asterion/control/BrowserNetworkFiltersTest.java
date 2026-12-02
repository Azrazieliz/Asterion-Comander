package com.asterion.control;

import java.util.Set;

public final class BrowserNetworkFiltersTest {
    public static void main(String[] args) {
        BrowserNetworkFilters.Builder builder=new BrowserNetworkFilters.Builder(Set.of("seed.example"));
        builder.add("||ads.test^$third-party");
        builder.add("||example.test/ads/preload^$script");
        builder.add("@@||example.test/ads/preload-safe.js$script");
        builder.add("||cdn.test/measurement?$xmlhttprequest,domain=publisher.test|~member.publisher.test");
        builder.add("||cdn.test/only-image$image");
        builder.add("||cdn.test/unsupported$redirect=noop.js");
        builder.add("||popup.test^$popup");
        BrowserNetworkFilters rules=builder.build();

        assert rules.blocks("sub.ads.test","/asset","publisher.test",true,"image");
        assert !rules.blocks("sub.ads.test","/asset","ads.test",false,"image");
        assert !rules.blocks("notads.test","/asset","publisher.test",true,"image");
        assert rules.blocks("example.test","/ads/preload?key=1","example.test",false,"script");
        assert !rules.blocks("example.test","/ads/preloaded","example.test",false,"script");
        assert !rules.blocks("example.test","/ads/preload-safe.js","example.test",false,"script");
        assert rules.blocks("cdn.test","/measurement?value=1","publisher.test",true,"xmlhttprequest");
        assert !rules.blocks("cdn.test","/measurement?value=1","member.publisher.test",true,"xmlhttprequest");
        assert !rules.blocks("cdn.test","/measurement?value=1","another.test",true,"xmlhttprequest");
        assert rules.blocks("cdn.test","/only-image?test=1","publisher.test",true,"image");
        assert !rules.blocks("cdn.test","/only-image?test=1","publisher.test",true,"script");
        assert !rules.blocks("cdn.test","/only-image?test=1","publisher.test",true,"");
        assert !rules.blocks("cdn.test","/unsupported","publisher.test",true,"script");
        assert rules.blocks("popup.test","/","publisher.test",true,"popup");
        assert !rules.blocks("popup.test","/","publisher.test",true,"document");
        assert rules.blocks("seed.example","/","",false,"image");
        assert builder.count()==6;
    }
}
