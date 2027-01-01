package com.asterion.control;

import java.util.ArrayList;
import java.util.List;

/** Admit explicit native hit-test selections, not discovered site-wide assets. */
final class BrowserPageDownloadTarget {
    private BrowserPageDownloadTarget(){}
    record Item(String url,boolean image){}

    static List<Item> direct(String selected,boolean image){
        return BrowserNavigationPolicy.isWeb(selected)?List.of(new Item(selected,image)):List.of();
    }

    /** WebView versions may identify either member of a linked-image hit.
     * The asynchronous node answer must reproduce at least that member.
     * Preserve separate image and link destinations even when hosts differ. */
    static List<Item> linkedImage(String selected,String href,String src){
        if(selected==null||selected.isEmpty()||!(selected.equals(href)||selected.equals(src)))return List.of();
        ArrayList<Item> items=new ArrayList<>(2);
        if(BrowserNavigationPolicy.isWeb(src))items.add(new Item(src,true));
        if(BrowserNavigationPolicy.isWeb(href)&&!href.equals(src))items.add(new Item(href,false));
        return List.copyOf(items);
    }
}
