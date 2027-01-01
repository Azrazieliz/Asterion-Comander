package com.asterion.control;

import android.webkit.WebStorage;
import androidx.webkit.WebStorageCompat;
import androidx.webkit.WebViewFeature;

/** Full WebView-profile data deletion; not a selective cookie guess or an
 * app-data reset. Caller runs in the isolated Browser process on the UI
 * thread, after explicit review of affected normal tabs. */
final class BrowserWebsiteDataClear {
    private BrowserWebsiteDataClear(){}
    static boolean supported(){
        try{return WebViewFeature.isFeatureSupported(WebViewFeature.DELETE_BROWSING_DATA);}
        catch(RuntimeException unavailable){return false;}
    }
    static void clearDefaultProfile(Runnable complete){
        if(!supported())throw new UnsupportedOperationException("Full website data deletion unavailable");
        // WebStorage.getInstance is the normal profile of the Browser's
        // dedicated WebView process; private tabs use Profile.getWebStorage.
        WebStorageCompat.deleteBrowsingData(WebStorage.getInstance(),complete);
    }
}
