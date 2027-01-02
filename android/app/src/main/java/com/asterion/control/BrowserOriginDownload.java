package com.asterion.control;

import android.content.ContentResolver;
import android.content.ContentValues;
import android.content.Context;
import android.net.ConnectivityManager;
import android.net.Network;
import android.net.Uri;
import android.os.ParcelFileDescriptor;
import android.provider.MediaStore;
import android.webkit.CookieManager;

import java.io.IOException;
import java.io.InputStream;
import java.net.HttpURLConnection;
import java.net.Proxy;
import java.net.URL;
import java.security.MessageDigest;
import java.util.concurrent.CancellationException;
import java.util.function.BooleanSupplier;

/** Foreground generic Browser save on the exact locally reviewed route.
 * Signed-in cookies remain at the original HTTPS origin; public saves
 * carry no Browser credentials. Pending bytes are never published before readback. */
final class BrowserOriginDownload {
    record Saved(Uri uri,long bytes,String sha256){}
    static final class SaveFailure extends IOException {
        SaveFailure(String message){super(message);}
    }
    private static final long BYTE_LIMIT=16L*1024*1024*1024;
    private static final int REDIRECT_LIMIT=5;
    private BrowserOriginDownload(){}

    private static void check(Context context,BrowserDownloadRouteClient.Review route,
                              BooleanSupplier cancelled,ConnectivityManager manager,Network network)throws IOException{
        if(cancelled.getAsBoolean()||Thread.currentThread().isInterrupted())throw new CancellationException();
        if(!network.equals(manager.getActiveNetwork())||
            route.protectedRoute()&&network.getNetworkHandle()!=route.networkHandle()||
            !BrowserDownloadRouteClient.matches(context,route))
            throw new SaveFailure("Network or reviewed IP protection changed. No partial file was published.");
    }
    private static boolean redirect(int status){
        return status==301||status==302||status==303||status==307||status==308;
    }
    static Saved save(Context context,String requested,String ownerOrigin,String filename,String agent,
                      String mime,BrowserDownloadRouteClient.Review route,boolean privateSave,
                      BooleanSupplier cancelled)throws Exception{
        return save(context,requested,ownerOrigin,filename,agent,mime,route,privateSave,cancelled,(actual,expected,continuations,reopening)->{});
    }
    static Saved save(Context context,String requested,String ownerOrigin,String filename,String agent,
                      String mime,BrowserDownloadRouteClient.Review route,boolean privateSave,
                      BooleanSupplier cancelled,BrowserRangeResume.Progress progress)throws Exception{
        return save(context,requested,ownerOrigin,filename,agent,mime,route,privateSave,cancelled,progress,null);
    }
    static Saved save(Context context,String requested,String ownerOrigin,String filename,String agent,
                      String mime,BrowserDownloadRouteClient.Review route,boolean privateSave,
                      BooleanSupplier cancelled,BrowserRangeResume.Progress progress,String reviewedCookieDigest)throws Exception{
        if(!BrowserDownloadReceipts.ACTIVE.compareAndSet(false,true))
            throw new SaveFailure("Another verified Browser save is still closing.");
        try{
            BrowserDownloadReceipts.recover(context);
            return saveAdmitted(context,requested,ownerOrigin,filename,agent,mime,route,privateSave,cancelled,progress,reviewedCookieDigest);
        }finally{BrowserDownloadReceipts.ACTIVE.set(false);}
    }
    private static Saved saveAdmitted(Context context,String requested,String ownerOrigin,String filename,String agent,
                                      String mime,BrowserDownloadRouteClient.Review route,boolean privateSave,
                                      BooleanSupplier cancelled,BrowserRangeResume.Progress progress,String reviewedCookieDigest)throws Exception{
        boolean signedIn=ownerOrigin!=null&&!ownerOrigin.isEmpty();
        if(route==null||!BrowserDownloadRouteClient.matches(context,route))
            throw new SaveFailure("The reviewed IP protection is no longer available.");
        if(signedIn&&(privateSave||!ownerOrigin.equals(BrowserDownloadContract.httpsOriginOf(requested))))
            throw new SaveFailure("Open the download from its original HTTPS site.");
        if(!signedIn&&(!route.protectedRoute()||!BrowserNavigationPolicy.isWeb(requested)))
            throw new SaveFailure("A public foreground save requires the reviewed protected route.");
        ConnectivityManager manager=context.getSystemService(ConnectivityManager.class);
        Network network=manager==null?null:manager.getActiveNetwork();
        if(network==null)throw new SaveFailure("No active network.");
        check(context,route,cancelled,manager,network);
        String source=requested;
        for(int hops=0;hops<=REDIRECT_LIMIT;hops++){
            check(context,route,cancelled,manager,network);
            String cookie=null;
            if(signedIn){
                if(!ownerOrigin.equals(BrowserDownloadContract.httpsOriginOf(source)))throw new SaveFailure("Download changed sites.");
                cookie=CookieManager.getInstance().getCookie(source);
                if(cookie==null||cookie.isBlank()||cookie.length()>32768||cookie.indexOf('\r')>=0||cookie.indexOf('\n')>=0)
                    throw new SaveFailure("This site no longer has a usable signed-in session for the file.");
                if(hops==0&&reviewedCookieDigest!=null&&!reviewedCookieDigest.equals(BrowserResearchText.sha(cookie)))
                    throw new SaveFailure("The reviewed site session changed. No new signed-in request was sent.");
            }
            HttpURLConnection connection=(HttpURLConnection)network.openConnection(new URL(source),Proxy.NO_PROXY);
            try{
                connection.setInstanceFollowRedirects(false);
                connection.setConnectTimeout(8000);
                connection.setReadTimeout(10000);
                connection.setUseCaches(false);
                if(signedIn)connection.setRequestProperty("Cookie",cookie);
                connection.setRequestProperty("Accept-Encoding","identity");
                if(agent!=null&&!agent.isBlank()&&agent.length()<1024&&agent.indexOf('\r')<0&&agent.indexOf('\n')<0)
                    connection.setRequestProperty("User-Agent",agent);
                // Network.openConnection binds DNS and sockets to the exact
                // Android Network; recheck the reviewed route before its
                // lazy connection actually transmits any request.
                check(context,route,cancelled,manager,network);
                if(signedIn&&hops==0&&reviewedCookieDigest!=null&&
                    !java.util.Objects.equals(cookie,CookieManager.getInstance().getCookie(source)))
                    throw new SaveFailure("The reviewed site session changed. No new signed-in request was sent.");
                int status=connection.getResponseCode();
                if(redirect(status)){
                    source=signedIn?BrowserDownloadContract.authenticatedRedirect(source,connection.getHeaderField("Location"),ownerOrigin):
                        BrowserDownloadContract.publicRedirect(source,connection.getHeaderField("Location"));
                    if(source==null)throw new SaveFailure(signedIn?"The download redirects to another site. No session cookies were sent there.":
                        "The site did not provide a valid public download redirect.");
                    continue;
                }
                if(status!=200)throw new SaveFailure("Site did not provide the requested file (HTTP "+status+").");
                String encoding=connection.getContentEncoding();
                if(encoding!=null&&!"identity".equalsIgnoreCase(encoding))throw new SaveFailure("Site did not provide an identity-encoded file.");
                long length=connection.getContentLengthLong();
                // Preserve the established signed-in limit. Protected public
                // files use actual storage/stream extent, not a new fixed cap.
                if(signedIn&&length>BYTE_LIMIT)throw new SaveFailure("File exceeds the signed-in download size limit.");
                if(signedIn&&(mime==null||!mime.toLowerCase(java.util.Locale.ROOT).startsWith("text/html"))&&
                    connection.getContentType()!=null&&connection.getContentType().toLowerCase(java.util.Locale.ROOT).startsWith("text/html")&&
                    !String.valueOf(connection.getHeaderField("Content-Disposition")).strip().toLowerCase(java.util.Locale.ROOT).startsWith("attachment"))
                    throw new SaveFailure("Site returned a web page instead of the selected file. Sign in again.");
                return stage(context,connection,filename,mime,length,manager,network,route,privateSave,signedIn,
                    source,ownerOrigin,cookie,agent,cancelled,progress);
            }finally{connection.disconnect();}
        }
        throw new SaveFailure("The download redirected too many times.");
    }
    /** Reopen only the originally admitted final URL on the very same
     * Android Network. No redirect, new origin, new cookie or route is
     * accepted for an automatic in-flight continuation. */
    private static BrowserRangeResume.Segment resume(Context context,String source,String ownerOrigin,String cookie,String agent,
            ConnectivityManager manager,Network network,BrowserDownloadRouteClient.Review route,BooleanSupplier cancelled,
            long offset,BrowserRangeResume.Validator identity)throws Exception{
        check(context,route,cancelled,manager,network);
        boolean signedIn=ownerOrigin!=null&&!ownerOrigin.isEmpty();
        if(signedIn&&(!ownerOrigin.equals(BrowserDownloadContract.httpsOriginOf(source))||
            !java.util.Objects.equals(cookie,CookieManager.getInstance().getCookie(source))))
            throw new SaveFailure("The original signed-in session changed; the file was not resumed.");
        HttpURLConnection connection=(HttpURLConnection)network.openConnection(new URL(source),Proxy.NO_PROXY);
        boolean opened=false;
        try{
            connection.setInstanceFollowRedirects(false);
            connection.setConnectTimeout(8000);connection.setReadTimeout(10000);connection.setUseCaches(false);
            if(signedIn)connection.setRequestProperty("Cookie",cookie);
            connection.setRequestProperty("Accept-Encoding","identity");
            if(agent!=null&&!agent.isBlank()&&agent.length()<1024&&agent.indexOf('\r')<0&&agent.indexOf('\n')<0)
                connection.setRequestProperty("User-Agent",agent);
            connection.setRequestProperty("Range","bytes="+offset+"-");
            connection.setRequestProperty("If-Range",identity.strongEtag());
            check(context,route,cancelled,manager,network);
            if(signedIn&&!java.util.Objects.equals(cookie,CookieManager.getInstance().getCookie(source)))
                throw new SaveFailure("The original signed-in session changed; the file was not resumed.");
            int status=connection.getResponseCode();
            long end;
            try{end=BrowserRangeResume.resumeEnd(status,connection.getHeaderField("Content-Range"),
                connection.getHeaderField("ETag"),connection.getContentEncoding(),connection.getContentType(),
                connection.getContentLengthLong(),offset,identity);}
            catch(BrowserRangeResume.Failure invalid){throw new SaveFailure(invalid.getMessage());}
            check(context,route,cancelled,manager,network);
            BrowserRangeResume.Segment segment=new BrowserRangeResume.Segment(connection.getInputStream(),end,connection::disconnect);
            opened=true;return segment;
        }finally{if(!opened)connection.disconnect();}
    }
    private static Saved stage(Context context,HttpURLConnection connection,String filename,String mime,long expected,
                               ConnectivityManager manager,Network network,BrowserDownloadRouteClient.Review route,
                               boolean privateSave,boolean signedIn,String finalUrl,String ownerOrigin,String cookie,String agent,
                               BooleanSupplier cancelled,BrowserRangeResume.Progress progress)throws Exception{
        check(context,route,cancelled,manager,network);
        ContentResolver files=context.getContentResolver();
        ContentValues meta=new ContentValues();
        meta.put(MediaStore.MediaColumns.DISPLAY_NAME,filename);
        meta.put(MediaStore.MediaColumns.MIME_TYPE,mime!=null&&mime.matches("[a-zA-Z0-9!#$&^_.+-]+/[a-zA-Z0-9!#$&^_.+-]+")?
            mime:"application/octet-stream");
        meta.put(MediaStore.MediaColumns.RELATIVE_PATH,BrowserDownloadReceipts.DIRECTORY);
        meta.put(MediaStore.MediaColumns.IS_PENDING,1);
        Uri destination=files.insert(MediaStore.Downloads.EXTERNAL_CONTENT_URI,meta);
        if(destination==null)throw new SaveFailure("Could not reserve a Downloads file.");
        boolean releaseAttempted=false;
        Uri scoped=MediaStore.setIncludePending(destination);
        try{
            BrowserDownloadReceipts.admit(context,destination,privateSave);
            BrowserDownloadReceipts.Destination pending=BrowserDownloadReceipts.identity(context,destination);
            if(pending==null||!pending.pending())throw new SaveFailure("Could not verify ownership of the pending file.");
            MessageDigest source=MessageDigest.getInstance("SHA-256");
            long bytes=0;
            check(context,route,cancelled,manager,network);
            ParcelFileDescriptor fd=files.openFileDescriptor(scoped,"w");
            if(fd==null)throw new SaveFailure("Could not open the pending Downloads file.");
            try(ParcelFileDescriptor.AutoCloseOutputStream out=new ParcelFileDescriptor.AutoCloseOutputStream(fd)){
                BrowserRangeResume.Validator identity=BrowserRangeResume.validator(expected,connection.getHeaderField("ETag"));
                BrowserRangeResume.Segment initial=new BrowserRangeResume.Segment(connection.getInputStream(),expected,connection::disconnect);
                long[] nextRouteCheck={0},nextProgress={0};int[] lastContinuation={-1};
                BrowserRangeResume.Guard guard=()->{long now=android.os.SystemClock.elapsedRealtime();
                    if(now>=nextRouteCheck[0]){check(context,route,cancelled,manager,network);nextRouteCheck[0]=now+500;}};
                BrowserRangeResume.Progress paced=(actual,total,continuations,reopening)->{long now=android.os.SystemClock.elapsedRealtime();
                    if(reopening||continuations!=lastContinuation[0]||now>=nextProgress[0]||actual==total){
                        lastContinuation[0]=continuations;nextProgress[0]=now+500;progress.bytes(actual,total,continuations,reopening);
                    }};
                try{bytes=BrowserRangeResume.copy(initial,expected,signedIn?BYTE_LIMIT:Long.MAX_VALUE,identity,
                    (offset,validator)->resume(context,finalUrl,ownerOrigin,cookie,agent,manager,network,route,cancelled,offset,validator),
                    out,source,guard,paced,cancelled);}
                catch(BrowserRangeResume.Failure invalid){throw new SaveFailure(invalid.getMessage());}
                out.flush();fd.getFileDescriptor().sync();
            }
            byte[] digest=source.digest();
            BrowserDownloadContract.DestinationEvidence readback;
            try(InputStream saved=files.openInputStream(scoped)){
                if(saved==null)throw new SaveFailure("Could not reopen the pending Downloads file.");
                readback=BrowserDownloadContract.readDestination(saved,bytes,cancelled);
                if(!java.security.MessageDigest.isEqual(digest,hexBytes(readback.sha256)))
                    throw new SaveFailure("Downloaded bytes did not match the saved file.");
            }
            if(!pending.equals(BrowserDownloadReceipts.identity(context,destination)))
                throw new SaveFailure("The pending destination changed before publication.");
            check(context,route,cancelled,manager,network);
            BrowserDownloadReceipts.beforeRelease(context,destination,bytes,readback.sha256);
            check(context,route,cancelled,manager,network);
            ContentValues visible=new ContentValues();
            visible.put(MediaStore.MediaColumns.IS_PENDING,0);
            releaseAttempted=true;
            try{
                if(files.update(scoped,visible,BrowserDownloadReceipts.EXACT_PENDING,BrowserDownloadReceipts.pendingArgs(context,pending))!=1)
                    throw new IOException("Downloads publication not confirmed.");
                BrowserDownloadReceipts.Destination output=BrowserDownloadReceipts.identity(context,destination);
                if(output==null||output.pending()||!pending.name().equals(output.name()))
                    throw new IOException("Visible Downloads destination could not be confirmed.");
                BrowserDownloadReceipts.recordVisible(context,
                    new BrowserDownloadReceipts.Row(destination,output.name(),bytes,readback.sha256));
                return new Saved(destination,bytes,readback.sha256);
            }catch(Exception uncertain){
                throw new SaveFailure("Publication outcome uncertain. Check Android Downloads before retrying.");
            }
        }finally{
            // After a release request, never delete an already visible object.
            // Recovery will inspect the exact row and report what survived.
            if(!releaseAttempted){
                try{BrowserDownloadReceipts.dropStillPending(context,destination);}
                catch(Exception ignored){}
            }
        }
    }
    private static byte[] hexBytes(String value){
        byte[] bytes=new byte[value.length()/2];
        for(int i=0;i<bytes.length;i++)bytes[i]=(byte)Integer.parseInt(value.substring(i*2,i*2+2),16);
        return bytes;
    }
}
