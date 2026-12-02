package com.asterion.control;

import java.util.regex.Pattern;

/** Routes new Browser transfers to Nexus and retains existing transfer receipts. */
final class BrowserDownloadContract {
    static final String LEGACY_DOWNLOADER="com.azrael.pixivdumpsync";
    static final String LEGACY_ACCEPTANCE="com.azrael.pixivdumpsync.acceptance";
    static final String NEXUS="com.asterion.nexus";
    private static final Pattern ID=Pattern.compile("browser-[a-f0-9-]{36}");
    private BrowserDownloadContract(){}
    static boolean canReadReceipt(String pkg){
        return NEXUS.equals(pkg)||LEGACY_DOWNLOADER.equals(pkg)||LEGACY_ACCEPTANCE.equals(pkg);
    }
    static boolean requestId(String id){return id!=null&&ID.matcher(id).matches();}
    static boolean supportedUrl(String url){
        return url!=null&&url.length()<=3500&&url.startsWith("https://")&&BrowserNavigationPolicy.isWeb(url);
    }
    static boolean canDispatch(String pkg,String intent,String url,String id){
        return NEXUS.equals(pkg)&&"download".equals(intent)&&requestId(id)&&supportedUrl(url);
    }
    static boolean terminal(String status){
        return "completed".equals(status)||"failed".equals(status)||"rejected".equals(status)||
            "cancelled".equals(status)||"canceled".equals(status);
    }
}
