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

/** Foreground signed-in Browser save. Never hands cookies to DownloadManager or
 * another origin. A pending destination stays invisible until local byte verification. */
final class BrowserOriginDownload {
    record Saved(Uri uri,long bytes){}
    static final class SaveFailure extends IOException {
        SaveFailure(String message){super(message);}
    }
    private static final long BYTE_LIMIT=16L*1024*1024*1024;
    private static final int REDIRECT_LIMIT=5;
    private BrowserOriginDownload(){}

    private static void check(BooleanSupplier cancelled,ConnectivityManager manager,Network network)throws IOException{
        if(cancelled.getAsBoolean()||Thread.currentThread().isInterrupted())throw new CancellationException();
        if(!network.equals(manager.getActiveNetwork()))throw new SaveFailure("Network changed. No partial file was published.");
    }
    private static boolean redirect(int status){
        return status==301||status==302||status==303||status==307||status==308;
    }
    static Saved save(Context context,String requested,String ownerOrigin,String filename,String agent,
                      String mime,BooleanSupplier cancelled)throws Exception{
        if(!BrowserDownloadReceipts.ACTIVE.compareAndSet(false,true))
            throw new SaveFailure("Another signed-in download is still closing.");
        try{
            BrowserDownloadReceipts.recover(context);
            return saveAdmitted(context,requested,ownerOrigin,filename,agent,mime,cancelled);
        }finally{BrowserDownloadReceipts.ACTIVE.set(false);}
    }
    private static Saved saveAdmitted(Context context,String requested,String ownerOrigin,String filename,String agent,
                                      String mime,BooleanSupplier cancelled)throws Exception{
        if(ownerOrigin.isEmpty()||!ownerOrigin.equals(BrowserDownloadContract.httpsOriginOf(requested)))
            throw new SaveFailure("Open the download from its original HTTPS site.");
        ConnectivityManager manager=context.getSystemService(ConnectivityManager.class);
        Network network=manager==null?null:manager.getActiveNetwork();
        if(network==null)throw new SaveFailure("No active network.");
        String source=requested;
        for(int hops=0;hops<=REDIRECT_LIMIT;hops++){
            check(cancelled,manager,network);
            if(!ownerOrigin.equals(BrowserDownloadContract.httpsOriginOf(source)))throw new SaveFailure("Download changed sites.");
            String cookie=CookieManager.getInstance().getCookie(source);
            if(cookie==null||cookie.isBlank()||cookie.length()>32768||cookie.indexOf('\r')>=0||cookie.indexOf('\n')>=0)
                throw new SaveFailure("This site no longer has a usable signed-in session for the file.");
            HttpURLConnection connection=(HttpURLConnection)network.openConnection(new URL(source),Proxy.NO_PROXY);
            try{
                connection.setInstanceFollowRedirects(false);
                connection.setConnectTimeout(8000);
                connection.setReadTimeout(10000);
                connection.setUseCaches(false);
                connection.setRequestProperty("Cookie",cookie);
                connection.setRequestProperty("Accept-Encoding","identity");
                if(agent!=null&&!agent.isBlank()&&agent.length()<1024&&agent.indexOf('\r')<0&&agent.indexOf('\n')<0)
                    connection.setRequestProperty("User-Agent",agent);
                int status=connection.getResponseCode();
                if(redirect(status)){
                    source=BrowserDownloadContract.authenticatedRedirect(source,connection.getHeaderField("Location"),ownerOrigin);
                    if(source==null)throw new SaveFailure("The download redirects to another site. No session cookies were sent there.");
                    continue;
                }
                if(status!=200)throw new SaveFailure("Site did not provide the requested file (HTTP "+status+").");
                String encoding=connection.getContentEncoding();
                if(encoding!=null&&!"identity".equalsIgnoreCase(encoding))throw new SaveFailure("Site did not provide an identity-encoded file.");
                long length=connection.getContentLengthLong();
                if(length>BYTE_LIMIT)throw new SaveFailure("File exceeds the signed-in download size limit.");
                if((mime==null||!mime.toLowerCase(java.util.Locale.ROOT).startsWith("text/html"))&&
                    connection.getContentType()!=null&&connection.getContentType().toLowerCase(java.util.Locale.ROOT).startsWith("text/html")&&
                    !String.valueOf(connection.getHeaderField("Content-Disposition")).strip().toLowerCase(java.util.Locale.ROOT).startsWith("attachment"))
                    throw new SaveFailure("Site returned a web page instead of the selected file. Sign in again.");
                return stage(context,connection,filename,mime,length,manager,network,cancelled);
            }finally{connection.disconnect();}
        }
        throw new SaveFailure("The download redirected too many times.");
    }
    private static Saved stage(Context context,HttpURLConnection connection,String filename,String mime,long expected,
                               ConnectivityManager manager,Network network,BooleanSupplier cancelled)throws Exception{
        check(cancelled,manager,network);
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
            BrowserDownloadReceipts.admit(context,destination);
            BrowserDownloadReceipts.Destination pending=BrowserDownloadReceipts.identity(context,destination);
            if(pending==null||!pending.pending())throw new SaveFailure("Could not verify ownership of the pending file.");
            MessageDigest source=MessageDigest.getInstance("SHA-256");
            long bytes=0;
            ParcelFileDescriptor fd=files.openFileDescriptor(scoped,"w");
            if(fd==null)throw new SaveFailure("Could not open the pending Downloads file.");
            try(ParcelFileDescriptor.AutoCloseOutputStream out=new ParcelFileDescriptor.AutoCloseOutputStream(fd);
                InputStream in=connection.getInputStream()){
                byte[] buffer=new byte[128*1024];
                long nextRouteCheck=0;
                for(int n;(n=in.read(buffer))!=-1;){
                    if(cancelled.getAsBoolean()||Thread.currentThread().isInterrupted())throw new CancellationException();
                    long now=android.os.SystemClock.elapsedRealtime();
                    if(now>=nextRouteCheck){check(cancelled,manager,network);nextRouteCheck=now+500;}
                    if(n==0||n>BYTE_LIMIT-bytes||expected>=0&&n>expected-bytes)
                        throw new SaveFailure("Downloaded bytes exceed the admitted extent.");
                    out.write(buffer,0,n);source.update(buffer,0,n);bytes+=n;
                }
                if(expected>=0&&expected!=bytes)throw new SaveFailure("Site ended before the complete file arrived.");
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
            check(cancelled,manager,network);
            BrowserDownloadReceipts.beforeRelease(context,destination,bytes,readback.sha256);
            check(cancelled,manager,network);
            ContentValues visible=new ContentValues();
            visible.put(MediaStore.MediaColumns.IS_PENDING,0);
            releaseAttempted=true;
            try{
                if(files.update(scoped,visible,BrowserDownloadReceipts.EXACT_PENDING,BrowserDownloadReceipts.pendingArgs(context))!=1)
                    throw new IOException("Downloads publication not confirmed.");
                BrowserDownloadReceipts.Destination output=BrowserDownloadReceipts.identity(context,destination);
                if(output==null||output.pending()||!pending.name().equals(output.name()))
                    throw new IOException("Visible Downloads destination could not be confirmed.");
                BrowserDownloadReceipts.recordVisible(context,
                    new BrowserDownloadReceipts.Row(destination,output.name(),bytes,readback.sha256));
                return new Saved(destination,bytes);
            }catch(Exception uncertain){
                throw new SaveFailure("Publication outcome uncertain. Open Signed-in saves to reconcile it before retrying.");
            }
        }finally{
            // After a release request, never delete an already visible object.
            // Recovery will inspect the exact row and report what survived.
            if(!releaseAttempted){
                try{files.delete(scoped,BrowserDownloadReceipts.EXACT_PENDING,BrowserDownloadReceipts.pendingArgs(context));}
                catch(RuntimeException ignored){}
            }
        }
    }
    private static byte[] hexBytes(String value){
        byte[] bytes=new byte[value.length()/2];
        for(int i=0;i<bytes.length;i++)bytes[i]=(byte)Integer.parseInt(value.substring(i*2,i*2+2),16);
        return bytes;
    }
}
