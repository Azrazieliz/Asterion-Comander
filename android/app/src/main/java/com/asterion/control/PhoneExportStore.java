package com.asterion.control;

import android.content.Context;
import android.database.Cursor;
import android.net.Uri;
import android.provider.OpenableColumns;
import android.util.AtomicFile;
import org.json.JSONArray;
import org.json.JSONObject;
import java.io.File;
import java.io.FileInputStream;
import java.io.FileOutputStream;
import java.io.InputStream;
import java.io.RandomAccessFile;
import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;
import java.util.Base64;
import java.util.UUID;

/**
 * Reverse half of Control's native transfer contract. Only a file explicitly
 * selected through Android's document picker and confirmed locally may be
 * staged. Neither LAN nor WSS accepts an arbitrary Android path or URI.
 * One immutable, app-private, time-limited snapshot; no cloud or GitHub bytes.
 */
final class PhoneExportStore {
    static final long FILE_MAX=2L*1024*1024*1024;
    static final int CHUNK_MAX=512*1024;
    static final long TTL_MS=24L*60*60*1000;
    private static final Object LOCK=new Object();
    private static boolean preparing=false;
    private PhoneExportStore(){}

    private static File dir(Context c){return new File(c.getNoBackupFilesDir(),"native-phone-export-v1");}
    private static AtomicFile record(Context c){return new AtomicFile(new File(dir(c),"active.json"));}
    private static File bytes(Context c,String id){return new File(dir(c),id+".bin");}
    private static boolean identity(String id){return id!=null&&id.matches("[a-f0-9]{32}");}
    private static String hex(byte[] bytes){
        StringBuilder out=new StringBuilder(bytes.length*2);
        for(byte b:bytes)out.append(String.format(java.util.Locale.ROOT,"%02x",b&255));
        return out.toString();
    }
    private static String digest(byte[] value)throws Exception{
        return hex(MessageDigest.getInstance("SHA-256").digest(value));
    }
    private static String pairing(Context c)throws Exception{
        return digest(AgentService.token(c).getBytes(StandardCharsets.UTF_8));
    }
    private static String displayName(Context c,Uri uri){
        String name="phone-file";
        try(Cursor row=c.getContentResolver().query(uri,new String[]{OpenableColumns.DISPLAY_NAME},null,null,null)){
            if(row!=null&&row.moveToFirst()&&!row.isNull(0))name=row.getString(0);
        }catch(Exception ignored){}
        name=name.replaceAll("[\\p{Cntrl}/\\\\:*?\"<>|]","_").strip();
        if(name.isEmpty()||name.equals(".")||name.equals(".."))name="phone-file";
        if(name.length()>180)name=name.substring(0,180);
        return name;
    }
    private static JSONObject read(Context c)throws Exception{
        AtomicFile file=record(c);
        if(!file.getBaseFile().exists()&&!new File(file.getBaseFile()+".bak").exists())return null;
        try(FileInputStream in=file.openRead()){
            byte[] raw=in.readNBytes(8193);
            if(raw.length>8192)throw new IllegalStateException("Export receipt invalid");
            JSONObject r=new JSONObject(new String(raw,StandardCharsets.UTF_8));
            String id=r.optString("id");
            if(!identity(id)||r.optInt("schema")!=1||
                !r.optString("sha256").matches("[a-f0-9]{64}")||
                r.optLong("size",-1)<0||r.optLong("size")>FILE_MAX)
                throw new IllegalStateException("Export receipt invalid");
            long now=System.currentTimeMillis(),created=r.optLong("created_at_ms",0);
            File data=bytes(c,id);
            if(now<created||now-created>=TTL_MS||!pairing(c).equals(r.optString("pairing"))){
                file.delete();data.delete();return null;
            }
            if(!data.isFile()||data.length()!=r.getLong("size"))
                throw new IllegalStateException("Prepared bytes unavailable");
            return r;
        }
    }
    private static JSONObject publicRecord(JSONObject r)throws Exception{
        return new JSONObject().put("id",r.getString("id")).put("name",r.getString("name"))
            .put("size",r.getLong("size")).put("sha256",r.getString("sha256"))
            .put("expires_at_ms",r.getLong("created_at_ms")+TTL_MS)
            .put("chunk_max",CHUNK_MAX).put("state","ready");
    }
    static JSONObject list(Context c)throws Exception{
        synchronized(LOCK){
            JSONObject r=read(c);
            JSONArray entries=new JSONArray();
            if(r!=null)entries.put(publicRecord(r));
            return new JSONObject().put("ok",true).put("exports",entries);
        }
    }
    /** Called only by the owner-confirmed picker workflow, off the UI thread. */
    static JSONObject prepare(Context c,Uri uri)throws Exception{
        if(uri==null||!"content".equals(uri.getScheme()))
            throw new IllegalArgumentException("Select a file using Android's document picker");
        String id=UUID.randomUUID().toString().replace("-","");
        String bound=pairing(c);
        File folder=dir(c),data=bytes(c,id);
        synchronized(LOCK){
            if(preparing||read(c)!=null)throw new IllegalStateException("Revoke the existing export first");
            if(!folder.isDirectory()&&!folder.mkdirs())throw new IllegalStateException("Private storage unavailable");
            // Remove only orphaned Control-owned snapshots, never original documents.
            File[] stale=folder.listFiles((d,n)->n.matches("[a-f0-9]{32}\\.bin"));
            if(stale!=null)for(File f:stale)if(!f.delete())throw new IllegalStateException("Old export cleanup failed");
            preparing=true;
        }
        boolean ready=false;
        try{
            String name=displayName(c,uri);
            MessageDigest hash=MessageDigest.getInstance("SHA-256");
            long size=0;
            try(InputStream in=c.getContentResolver().openInputStream(uri);
                FileOutputStream out=new FileOutputStream(data)){
                if(in==null)throw new IllegalStateException("Selected document is unavailable");
                byte[] buffer=new byte[128*1024];
                int n;
                while((n=in.read(buffer))!=-1){
                    if(Thread.currentThread().isInterrupted())throw new InterruptedException("Export preparation stopped");
                    if(n==0)continue;
                    size+=n;
                    if(size>FILE_MAX)throw new IllegalArgumentException("File exceeds 2 GiB limit");
                    hash.update(buffer,0,n);out.write(buffer,0,n);
                }
                out.flush();out.getFD().sync();
            }
            JSONObject r=new JSONObject().put("schema",1).put("id",id).put("name",name)
                .put("size",size).put("sha256",hex(hash.digest())).put("pairing",bound)
                .put("created_at_ms",System.currentTimeMillis());
            synchronized(LOCK){
                if(Thread.currentThread().isInterrupted()||!bound.equals(pairing(c)))
                    throw new IllegalStateException("Preparation or pairing changed");
                AtomicFile atomic=record(c);FileOutputStream stream=atomic.startWrite();
                try{stream.write(r.toString().getBytes(StandardCharsets.UTF_8));stream.getFD().sync();atomic.finishWrite(stream);}
                catch(Exception e){atomic.failWrite(stream);throw e;}
                ready=true;
            }
            return publicRecord(r);
        }finally{
            synchronized(LOCK){
                if(!ready)data.delete();
                preparing=false;
            }
        }
    }
    /** Idempotent exact-range read, safe to retry after a lost response. */
    static JSONObject chunk(Context c,JSONObject args)throws Exception{
        if(args.length()!=3||!args.has("export_id")||!args.has("offset")||!args.has("length"))
            throw new IllegalArgumentException("Invalid export request");
        String id=args.getString("export_id");
        Object o=args.get("offset"),l=args.get("length");
        if(!(o instanceof Integer||o instanceof Long)||!(l instanceof Integer||l instanceof Long))
            throw new IllegalArgumentException("Invalid export range");
        long offset=((Number)o).longValue(),length=((Number)l).longValue();
        synchronized(LOCK){
            JSONObject r=read(c);
            if(!identity(id)||r==null||!id.equals(r.getString("id")))
                throw new IllegalArgumentException("Export not authorized or expired");
            long size=r.getLong("size");
            if(offset<0||length<1||length>CHUNK_MAX||offset>size||length>size-offset)
                throw new IllegalArgumentException("Invalid export range");
            byte[] data=new byte[(int)length];
            try(RandomAccessFile from=new RandomAccessFile(bytes(c,id),"r")){
                if(from.length()!=size)throw new IllegalStateException("Prepared file changed");
                from.seek(offset);from.readFully(data);
            }
            return publicRecord(r).put("offset",offset).put("length",length)
                .put("chunk_sha256",digest(data)).put("data",Base64.getEncoder().encodeToString(data));
        }
    }
    /** Only the local UI may revoke the selected snapshot. Original is untouched. */
    static void revoke(Context c)throws Exception{
        synchronized(LOCK){
            if(preparing)throw new IllegalStateException("Preparation still active");
            record(c).delete();
            File[] snapshots=dir(c).listFiles((d,n)->n.matches("[a-f0-9]{32}\\.bin"));
            if(snapshots!=null)for(File data:snapshots)if(!data.delete())
                throw new IllegalStateException("Snapshot cleanup failed; authorization removed");
        }
    }
}
