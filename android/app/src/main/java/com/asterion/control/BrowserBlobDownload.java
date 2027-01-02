package com.asterion.control;

import android.content.Context;
import android.content.Intent;
import android.content.pm.PackageManager;
import android.net.Uri;
import java.io.*;
import java.net.URI;
import java.security.MessageDigest;
import java.util.Base64;
import java.util.Locale;
import java.util.function.BooleanSupplier;
import org.json.JSONObject;

/** Explicitly selected, current-document Blob bytes, not a network downloader.
 * The JS protocol is fixed; a page can supply content, never native commands. */
final class BrowserBlobDownload {
    static final int CHUNK=96*1024;
    private BrowserBlobDownload(){}
    static String origin(String url){
        if(!BrowserNavigationPolicy.isWeb(url))return "";
        URI u=URI.create(url);
        String scheme=u.getScheme().toLowerCase(Locale.ROOT);
        int port=u.getPort(),defaultPort=scheme.equals("https")?443:80;
        return scheme+"://"+u.getHost().toLowerCase(Locale.ROOT)+(port<0||port==defaultPort?"":":"+port);
    }
    static boolean sameOriginBlob(String blob,String document){
        if(blob==null||!blob.startsWith("blob:"))return false;
        try{
            String inside=blob.substring(5),expected=origin(document);
            URI u=URI.create(inside);
            return !expected.isEmpty()&&expected.equals(origin(inside))&&u.getRawQuery()==null&&u.getRawFragment()==null&&
                u.getRawPath()!=null&&u.getRawPath().matches("/[a-fA-F0-9]{8}-[a-fA-F0-9]{4}-[a-fA-F0-9]{4}-[a-fA-F0-9]{4}-[a-fA-F0-9]{12}");
        }catch(RuntimeException invalid){return false;}
    }
    static String mime(String type){
        return type!=null&&type.matches("[a-zA-Z0-9!#$&^_.+-]+/[a-zA-Z0-9!#$&^_.+-]+")?type:"application/octet-stream";
    }
    static String beginScript(String key,String blob,String origin){
        return "(()=>{const k="+JSONObject.quote(key)+",u="+JSONObject.quote(blob)+",o="+JSONObject.quote(origin)+
            ";if(location.origin!==o||Object.prototype.hasOwnProperty.call(window,k))return false;"+
            "const s={status:'loading'};Object.defineProperty(window,k,{value:s,configurable:true});"+
            "fetch(u,{credentials:'omit',redirect:'error',cache:'no-store'}).then(r=>{if(!r.ok||r.url!==u)throw 0;return r.blob();})"+
            ".then(b=>{s.blob=b;s.status='ready';}).catch(()=>{s.status='error';});return true;})()";
    }
    static String statusScript(String key){
        return "(()=>{const s=window["+JSONObject.quote(key)+"];if(!s)return null;"+
            "return JSON.stringify(s.status==='ready'?{status:s.status,size:s.blob.size,mime:s.blob.type}:"+
            "s.status==='chunk'?{status:s.status,offset:s.offset,data:s.data}:{status:s.status});})()";
    }
    static String chunkScript(String key,long offset,int bytes){
        return "(()=>{const s=window["+JSONObject.quote(key)+"];if(!s||!s.blob||(s.status!=='ready'&&s.status!=='chunk'))return false;"+
            "s.status='loading';s.data=null;s.offset="+offset+";s.blob.slice("+offset+","+(offset+bytes)+").arrayBuffer().then(a=>{"+
            "const b=new Uint8Array(a);let v='';for(let i=0;i<b.length;i+=8192)v+=String.fromCharCode.apply(null,b.subarray(i,i+8192));"+
            "s.data=btoa(v);s.status='chunk';}).catch(()=>{s.status='error';});return true;})()";
    }
    static String clearScript(String key){return "(()=>{delete window["+JSONObject.quote(key)+"];})()";}
    static Intent destination(String name,String mime){
        return new Intent(Intent.ACTION_CREATE_DOCUMENT).addCategory(Intent.CATEGORY_OPENABLE)
            .setType(mime(mime)).putExtra(Intent.EXTRA_TITLE,name).putExtra(Intent.EXTRA_LOCAL_ONLY,true)
            .addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION|Intent.FLAG_GRANT_WRITE_URI_PERMISSION);
    }

    /** The staging name is unlinked before any content is written. Both
     * normal and private tabs leave no recoverable file path on process exit. */
    static final class Stage implements AutoCloseable {
        private final RandomAccessFile file;
        private final MessageDigest digest;
        private final long expected;
        private long bytes;
        private BrowserDownloadContract.DestinationEvidence sealed;
        private boolean closed;
        Stage(File cache,long expected)throws Exception{
            if(expected<0||expected>cache.getUsableSpace())throw new IOException("Insufficient local staging capacity");
            this.expected=expected;
            digest=MessageDigest.getInstance("SHA-256");
            File temporary=File.createTempFile("browser-blob-",".stage",cache);
            RandomAccessFile opened=null;
            try{
                opened=new RandomAccessFile(temporary,"rw");
                if(!temporary.delete())throw new IOException("Could not unlink private stage");
                file=opened;opened=null;
            }finally{
                if(opened!=null)opened.close();
                temporary.delete();
            }
        }
        synchronized void append(long offset,String encoded,int count)throws IOException{
            if(closed||sealed!=null||offset!=bytes||count<=0||count>CHUNK||count>expected-bytes||
                encoded==null||encoded.length()>4*((count+2)/3))throw new IOException("Malformed Blob chunk");
            byte[] data;
            try{data=Base64.getDecoder().decode(encoded);}catch(IllegalArgumentException invalid){throw new IOException("Malformed Blob bytes",invalid);}
            if(data.length!=count)throw new IOException("Incomplete Blob chunk");
            file.write(data);digest.update(data);bytes+=data.length;
        }
        private InputStream fromStart()throws IOException{
            file.seek(0);
            return new InputStream(){
                @Override public int read()throws IOException{return file.read();}
                @Override public int read(byte[] b,int off,int len)throws IOException{return file.read(b,off,len);}
            };
        }
        synchronized BrowserDownloadContract.DestinationEvidence seal(BooleanSupplier cancelled)throws Exception{
            if(closed||sealed!=null||bytes!=expected)throw new IOException("Incomplete Blob stage");
            file.getFD().sync();
            StringBuilder hex=new StringBuilder();
            for(byte b:digest.digest())hex.append(String.format(Locale.ROOT,"%02x",b&255));
            String hash=hex.toString();
            var actual=BrowserDownloadContract.readDestination(fromStart(),expected,cancelled);
            if(!hash.equals(actual.sha256))throw new IOException("Blob staging readback differs");
            sealed=actual;return actual;
        }
        synchronized BrowserDownloadRisk.Kind kind()throws IOException{
            if(closed||sealed==null)throw new IOException("Blob not verified");
            file.seek(0);
            byte[] prefix=new byte[(int)Math.min(expected,4096)];
            file.readFully(prefix);
            return BrowserDownloadRisk.kind(prefix);
        }
        synchronized BrowserDownloadContract.DestinationEvidence export(Context c,Uri uri,BooleanSupplier cancelled)throws Exception{
            if(closed||sealed==null||uri==null||!"content".equals(uri.getScheme())||uri.getAuthority()==null||
                c.checkUriPermission(uri,android.os.Process.myPid(),android.os.Process.myUid(),
                    Intent.FLAG_GRANT_READ_URI_PERMISSION|Intent.FLAG_GRANT_WRITE_URI_PERMISSION)!=PackageManager.PERMISSION_GRANTED)
                throw new IOException("Selected destination or staging unavailable");
            var actual=BrowserDownloadContract.readDestination(fromStart(),expected,cancelled);
            if(!sealed.sha256.equals(actual.sha256))throw new IOException("Blob stage changed");
            BrowserDownloadContract.DestinationEvidence written;
            if(cancelled.getAsBoolean())throw new java.util.concurrent.CancellationException();
            try(OutputStream target=c.getContentResolver().openOutputStream(uri,"wt")){
                if(target==null)throw new IOException("Selected document unavailable");
                written=BrowserDownloadContract.copyTo(fromStart(),target,expected,cancelled);
                target.flush();
            }
            if(!sealed.sha256.equals(written.sha256))throw new IOException("Exported Blob changed");
            try(InputStream reopened=c.getContentResolver().openInputStream(uri)){
                return BrowserDownloadContract.verifyCopy(reopened,written,cancelled);
            }
        }
        @Override public synchronized void close()throws IOException{
            if(!closed){closed=true;file.close();}
        }
    }
}
