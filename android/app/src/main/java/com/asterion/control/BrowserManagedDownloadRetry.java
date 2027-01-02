package com.asterion.control;

/** Eligibility for a new ordinary GET after a failed Android download.
 * Paused jobs belong to Android's existing automatic resume mechanism. */
final class BrowserManagedDownloadRetry {
    private BrowserManagedDownloadRetry(){}
    static boolean recoverable(int reason){
        // Public Android DownloadManager reason values: HTTP data error,
        // cannot resume, or explicitly transient HTTP status.
        return reason==1004||reason==1008||
            reason==408||reason==429||reason==500||reason==502||reason==503||reason==504;
    }
    static boolean publicSource(String url,String expectedHost){
        if(!BrowserNavigationPolicy.isWeb(url)||!url.equals(BrowserNavigationPolicy.sessionUrl(url)))return false;
        try{
            java.net.URI u=java.net.URI.create(url);
            // Do not renew a signed URL, fragment or unclassified query
            // from a historical job; the originating page can issue it again.
            return u.getRawQuery()==null&&u.getRawFragment()==null&&
                expectedHost.equalsIgnoreCase(u.getHost());
        }catch(RuntimeException invalid){return false;}
    }
    static String newFilename(String original,String nonce){
        String name=original==null?"download":original.replaceAll("[^\\p{L}\\p{N}._ -]","_").strip();
        if(name.isEmpty()||name.equals(".")||name.equals(".."))name="download";
        int split=name.lastIndexOf('.');
        String ext=split>0&&name.length()-split<=16?name.substring(split):"";
        String stem=ext.isEmpty()?name:name.substring(0,split);
        if(stem.length()>90)stem=stem.substring(0,90);
        return stem+"-retry-"+nonce+ext;
    }
}
