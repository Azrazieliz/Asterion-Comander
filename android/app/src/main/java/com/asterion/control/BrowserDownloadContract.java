package com.asterion.control;

import java.io.IOException;
import java.io.InputStream;
import java.security.MessageDigest;
import java.security.NoSuchAlgorithmException;
import java.util.concurrent.CancellationException;
import java.util.function.BooleanSupplier;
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
    static String authenticatedRedirect(String requested,String location,String ownerOrigin){
        if(!supportedUrl(requested)||location==null||location.isBlank()||location.length()>3500)return null;
        try{
            String next=java.net.URI.create(requested).resolve(location).toASCIIString();
            if(!supportedUrl(next)||!ownerOrigin.equals(httpsOriginOf(next)))return null;
            return next;
        }catch(IllegalArgumentException invalid){return null;}
    }
    static String httpsOriginOf(String url){
        if(!supportedUrl(url))return "";
        java.net.URI parsed=java.net.URI.create(url);
        int port=parsed.getPort();
        return "https://"+parsed.getHost().toLowerCase(java.util.Locale.ROOT)+(port>0&&port!=443?":"+port:"");
    }
    static final class DestinationEvidence {
        final long bytes;
        final String sha256;
        DestinationEvidence(long bytes,String sha256){this.bytes=bytes;this.sha256=sha256;}
    }
    static long completedLength(long received,long expected)throws IOException{
        if(received< -1||expected< -1||received>=0&&expected>=0&&received!=expected)
            throw new IOException("Download Manager byte counts disagree");
        return expected>=0?expected:received;
    }
    /** Hash actual bytes at the Android destination, not a Download Manager
     * success flag or URI text. This is not a source digest comparison. */
    static DestinationEvidence readDestination(InputStream source,long expected,BooleanSupplier cancelled)throws IOException{
        if(source==null||cancelled==null||expected< -1)throw new IllegalArgumentException("Invalid download readback");
        final MessageDigest digest;
        try{digest=MessageDigest.getInstance("SHA-256");}
        catch(NoSuchAlgorithmException impossible){throw new IllegalStateException("SHA-256 unavailable",impossible);}
        byte[] buffer=new byte[64*1024];
        long length=0;
        while(true){
            if(cancelled.getAsBoolean()||Thread.currentThread().isInterrupted())throw new CancellationException();
            int n=source.read(buffer);
            if(n<0)break;
            if(n==0||Long.MAX_VALUE-length<n)throw new IOException("Invalid destination read length");
            length+=n;
            if(expected>=0&&length>expected)throw new IOException("Destination contains more bytes than reported");
            digest.update(buffer,0,n);
        }
        if(cancelled.getAsBoolean()||Thread.currentThread().isInterrupted())throw new CancellationException();
        if(expected>=0&&length!=expected)throw new IOException("Destination contains fewer bytes than reported");
        StringBuilder hash=new StringBuilder(64);
        for(byte b:digest.digest())hash.append(Character.forDigit((b&255)>>>4,16)).append(Character.forDigit(b&15,16));
        return new DestinationEvidence(length,hash.toString());
    }
    /** Decode only a modest thumbnail and reject implausible source bounds
     * instead of reserving memory based on untrusted file dimensions. */
    static int previewSampleSize(int width,int height){
        if(width<=0||height<=0||width>24000||height>24000||(long)width*height>96_000_000L)return 0;
        int sample=1,largest=Math.max(width,height);
        while((largest+sample-1)/sample>1280)sample*=2;
        return sample;
    }
    static boolean terminal(String status){
        return "completed".equals(status)||"failed".equals(status)||"rejected".equals(status)||
            "cancelled".equals(status)||"canceled".equals(status);
    }
}
