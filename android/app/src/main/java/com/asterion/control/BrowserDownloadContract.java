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
        if(!supportedUrl(requested)||location==null||location.length()>3500)return null;
        String next=publicRedirect(requested,location);
        return next!=null&&supportedUrl(next)&&ownerOrigin.equals(httpsOriginOf(next))?next:null;
    }
    /** Ordinary Browser GET may follow a legitimate public HTTP(S) redirect
     * without forwarding cookies, authorization or referrer to another site. */
    static String publicRedirect(String requested,String location){
        if(!BrowserNavigationPolicy.isWeb(requested)||location==null||location.isBlank())return null;
        try{
            java.net.URI base=java.net.URI.create(requested),target=java.net.URI.create(location);
            String current=withoutFragment(base.toASCIIString()),next;
            if(target.getScheme()==null&&target.getRawAuthority()==null&&"".equals(target.getRawPath())){
                // java.net.URI.resolve("?x") incorrectly drops the last path
                // segment. Keep the raw path; never decode an escaped slash.
                if(target.getRawQuery()==null)return null;
                int query=current.indexOf('?');
                next=(query<0?current:current.substring(0,query))+"?"+target.getRawQuery();
                next=java.net.URI.create(next).toASCIIString();
            }else{
                next=withoutFragment(base.resolve(target).toASCIIString());
            }
            if(current.equals(next)||!BrowserNavigationPolicy.isWeb(next))return null;
            return next;
        }catch(IllegalArgumentException invalid){return null;}
    }
    private static String withoutFragment(String url){
        int hash=url.indexOf('#');return hash<0?url:url.substring(0,hash);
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
        return measure(source,null,expected,cancelled);
    }
    static DestinationEvidence copyTo(InputStream source,java.io.OutputStream target,long expected,BooleanSupplier cancelled)throws IOException{
        if(target==null||expected<0)throw new IllegalArgumentException("A fresh copy requires a measured source");
        return measure(source,target,expected,cancelled);
    }
    static DestinationEvidence verifyCopy(InputStream reopened,DestinationEvidence written,BooleanSupplier cancelled)throws IOException{
        DestinationEvidence actual=readDestination(reopened,written.bytes,cancelled);
        if(!written.sha256.equals(actual.sha256))throw new IOException("The reopened copy has different bytes");
        return actual;
    }
    private static DestinationEvidence measure(InputStream source,java.io.OutputStream target,long expected,BooleanSupplier cancelled)throws IOException{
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
            if(target!=null)target.write(buffer,0,n);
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
    // Translate only Control-defined observations, never a provider's
    // free-form text. Missing visibility is not proof of uninstallation.
    static String transferIssue(String reason){
        return switch(reason==null?"":reason){
            case "browser_download_protection_unverified" ->
                "Control's IP protection is active or requested, but Nexus has not acknowledged the current route. Wait for verification; this download was not sent.";
            case "browser_download_protection_changed" ->
                "The route selected for this transfer changed or is no longer verified. Reopen the Browser download chooser. No download was silently sent through an unprotected route.";
            case "nexus_bridge_not_visible" -> "Control cannot see a Nexus transfer bridge. Check that Nexus is installed and visible to Control.";
            case "bridge_inventory_truncated" -> "The list of visible bridges was incomplete. Control could not confirm Nexus access.";
            case "owner_approval_required","signed_partner_local_approval_required" ->
                "In Control, open Tools → Manage applications → Nexus to review “Authorize native bridge”. "+
                "That approval does not grant Nexus Library access.";
            case "signed_partner_approval_changed","signed_partner_contract_changed","action_not_advertised" ->
                "The approved Nexus connection or its actions changed. Reopen the download chooser to review the current offer.";
            case "partner_capabilities_not_confirmed" -> "Nexus did not confirm the action list. Check the partner connection in Nexus.";
            case "signed_partner_capability_timeout" -> "Nexus did not answer the capability check in time.";
            case "partner_queue_busy" -> "Control’s partner queue is busy. Check again when a slot is free.";
            case "unsupported_partner_pack","invalid_partner_capabilities" -> "Nexus returned an unsupported action list.";
            case "incomplete_partner_action_inventory" -> "Nexus returned an incomplete action list. Control cannot safely choose a download action.";
            case "receiving_module_not_advertised" -> "The selected Nexus receiving module changed. Choose a current module before sending.";
            case "signed_download_not_advertised" -> "The current Nexus connection offers no download action.";
            case "ambiguous_partner_action_name" -> "Nexus assigned the same download name to more than one action. Control cannot choose between them.";
            default -> "Control could not verify the current Nexus download options.";
        };
    }
    static long counter(Object value){
        if(!(value instanceof Integer||value instanceof Long))return -1;
        long count=((Number)value).longValue();
        return count>=0&&count<=(1L<<53)-1?count:-1;
    }
    static String transferState(String state){
        return switch(state==null?"":state){
            case "needs_auth" -> "site sign-in required in Nexus";
            case "awaiting_approval" -> "awaiting approval in Nexus";
            case "completed" -> "completed (reported by the owning app)";
            default -> state==null?"outcome unknown":state.replace('_',' ');
        };
    }
    /** Completion is a signed provider's exact valid native publication summary, not a queued job or byte count. */
    static boolean verifiedNativePublication(String architecture,String schema,String work,String engine,String module,String receiver,
            Object memberCount,Object totalCount,Object verifiedCount,Object outputCount,Object bytes,String digest){
        long members=counter(memberCount),total=counter(totalCount);
        return "native-download-v11".equals(architecture)&&"nexus.control.download-publication/1".equals(schema)&&
            work!=null&&work.matches("[a-f0-9]{64}")&&work.equals(engine)&&module!=null&&!module.isBlank()&&module.equals(receiver)&&
            members>0&&members==total&&members==counter(verifiedCount)&&counter(outputCount)>0&&counter(bytes)>0&&
            digest!=null&&digest.matches("[a-f0-9]{64}");
    }
    static boolean terminal(String status){
        return "completed".equals(status)||"failed".equals(status)||"rejected".equals(status)||
            "cancelled".equals(status)||"canceled".equals(status);
    }
}
