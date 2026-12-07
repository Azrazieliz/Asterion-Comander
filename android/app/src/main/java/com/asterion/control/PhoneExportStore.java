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
 * Immutable, app-private, time-limited snapshots; no cloud or GitHub bytes.
 */
final class PhoneExportStore {
    static final long FILE_MAX=TransferCapacityPolicy.MAX_FILE_BYTES;
    static final int MAX_EXPORTS=64;
    static final int CHUNK_MAX=512*1024;
    static final long TTL_MS=24L*60*60*1000;
    private static final Object LOCK=new Object();
    private static boolean preparing=false;
    private PhoneExportStore(){}

    private static File dir(Context c){return new File(c.getNoBackupFilesDir(),"native-phone-export-v1");}
    private static AtomicFile record(Context c,String key){return new AtomicFile(new File(dir(c),key+".json"));}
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
    private static JSONObject read(Context c,String key)throws Exception{
        AtomicFile file=record(c,key);
        if(!file.getBaseFile().exists()&&!new File(file.getBaseFile()+".bak").exists())return null;
        try(FileInputStream in=file.openRead()){
            byte[] raw=in.readNBytes(8193);
            if(raw.length>8192)throw new IllegalStateException("Export receipt invalid");
            JSONObject r=new JSONObject(new String(raw,StandardCharsets.UTF_8));
            String id=r.optString("id");
            if(!identity(id)||(!"active".equals(key)&&!key.equals(id))||r.optInt("schema")!=1||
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
    private static java.util.SortedSet<String> recordKeys(Context c){
        java.util.SortedSet<String> keys=new java.util.TreeSet<>();
        keys.add("active"); // A prepared file from 0.9.41 retains its ID and original lifetime.
        String[] names=dir(c).list();
        if(names!=null)for(String name:names){
            if(name.matches("[a-f0-9]{32}\\.json(?:\\.bak)?"))keys.add(name.substring(0,32));
        }
        return keys;
    }
    private static JSONObject find(Context c,String id)throws Exception{
        if(!identity(id))return null;
        JSONObject row=read(c,id);
        if(row!=null)return row;
        row=read(c,"active");
        return row!=null&&id.equals(row.getString("id"))?row:null;
    }
    static JSONObject list(Context c)throws Exception{
        synchronized(LOCK){
            JSONArray entries=new JSONArray();
            java.util.Set<String> seen=new java.util.HashSet<>();
            int unavailable=0;
            for(String key:recordKeys(c)){
                try{
                    JSONObject row=read(c,key);
                    if(row!=null){
                        if(seen.add(row.getString("id")))entries.put(publicRecord(row));
                        else unavailable++;
                    }
                }catch(Exception invalid){
                    // One interrupted or damaged receipt must not hide every
                    // independent authorized snapshot. Do not grant access to,
                    // repair or delete an unreadable record automatically.
                    unavailable++;
                }
            }
            return new JSONObject().put("ok",true).put("exports",entries)
                .put("unavailable_count",unavailable);
        }
    }
    private static final class Snapshot {
        final long size;final String digest;
        Snapshot(long size,String digest){this.size=size;this.digest=digest;}
    }
    interface Writer { Snapshot write(File file)throws Exception; }
    /** Called only by the owner-confirmed picker workflow, off the UI thread. */
    static JSONObject prepare(Context c,Uri uri)throws Exception{
        if(uri==null||!"content".equals(uri.getScheme()))
            throw new IllegalArgumentException("Select a file using Android's document picker");
        String id=UUID.randomUUID().toString().replace("-","");
        String name=displayName(c,uri);
        return prepareSnapshot(c,id,name,file->{
            MessageDigest hash=MessageDigest.getInstance("SHA-256");
            long size=0;
            try(Cursor meta=c.getContentResolver().query(uri,new String[]{OpenableColumns.SIZE},null,null,null)){
                if(meta!=null&&meta.moveToFirst()&&!meta.isNull(0)&&meta.getLong(0)>file.getParentFile().getUsableSpace())
                    throw new java.io.IOException("Insufficient phone storage for the prepared copy");
            }catch(IllegalArgumentException ignored){ /* Some document providers omit the optional size. */ }
            try(InputStream in=c.getContentResolver().openInputStream(uri);
                FileOutputStream out=new FileOutputStream(file)){
                if(in==null)throw new IllegalStateException("Selected document is unavailable");
                byte[] buffer=new byte[128*1024];
                int n;
                while((n=in.read(buffer))!=-1){
                    if(Thread.currentThread().isInterrupted())throw new InterruptedException("Export preparation stopped");
                    if(n==0)continue;
                    size+=n;
                    if(size>FILE_MAX)throw new IllegalArgumentException("File exceeds the exact wire-size range");
                    hash.update(buffer,0,n);out.write(buffer,0,n);
                }
                out.flush();out.getFD().sync();
            }
            return new Snapshot(size,hex(hash.digest()));
        });
    }
    /** Folder bytes enter the exact same immutable, expiring prepared export
     * store; no separate server, broad storage grant or extra staged copy. */
    static JSONObject prepareFolder(Context c,Uri selected,FolderBundle.Progress progress)throws Exception{
        FolderDocuments tree=new FolderDocuments(c,selected);
        String id=UUID.randomUUID().toString().replace("-","");
        return prepareSnapshot(c,id,"Control-"+id+FolderBundle.SUFFIX,file->{
            FolderBundle.pack(tree,tree.rootId,file,progress);
            MessageDigest hash=MessageDigest.getInstance("SHA-256");long size=0;
            try(InputStream input=new FileInputStream(file)){
                byte[] block=new byte[256*1024];
                for(int n;(n=input.read(block))!=-1;){
                    FolderBundle.checkpoint();
                    size=Math.addExact(size,n);
                    if(size>FILE_MAX)throw new java.io.IOException("Folder bundle exceeds transfer range");
                    hash.update(block,0,n);
                }
            }
            return new Snapshot(size,hex(hash.digest()));
        });
    }
    private static JSONObject prepareSnapshot(Context c,String id,String name,Writer writer)throws Exception{
        String bound=pairing(c);
        File folder=dir(c),data=bytes(c,id);
        synchronized(LOCK){
            if(preparing)throw new IllegalStateException("Another file is being prepared");
            if(!folder.isDirectory()&&!folder.mkdirs())throw new IllegalStateException("Private storage unavailable");
            JSONObject inventory=list(c);
            JSONArray entries=inventory.getJSONArray("exports");
            int unavailable=inventory.getInt("unavailable_count");
            if(entries.length()+unavailable>=MAX_EXPORTS)
                throw new IllegalStateException("Prepared-file limit reached; revoke copies first");
            java.util.Set<String> retained=new java.util.HashSet<>();
            for(int i=0;i<entries.length();i++)retained.add(entries.getJSONObject(i).getString("id")+".bin");
            // A damaged legacy receipt may refer to an otherwise unknown
            // snapshot. Do not infer orphan status or delete those bytes.
            if(unavailable==0){
                File[] stale=folder.listFiles((d,n)->n.matches("[a-f0-9]{32}\\.bin")&&!retained.contains(n));
                if(stale!=null)for(File f:stale)if(!f.delete())throw new IllegalStateException("Old export cleanup failed");
            }
            preparing=true;
        }
        boolean ready=false,owned=false;
        try{
            if(!data.createNewFile())throw new IllegalStateException("Prepared snapshot identity already exists");
            owned=true;
            Snapshot snapshot=writer.write(data);
            if(snapshot.size<0||snapshot.size>FILE_MAX||!data.isFile()||data.length()!=snapshot.size||
                !snapshot.digest.matches("[a-f0-9]{64}"))throw new IllegalStateException("Prepared bytes failed extent verification");
            JSONObject r=new JSONObject().put("schema",1).put("id",id).put("name",name)
                .put("size",snapshot.size).put("sha256",snapshot.digest).put("pairing",bound)
                .put("created_at_ms",System.currentTimeMillis());
            synchronized(LOCK){
                if(Thread.currentThread().isInterrupted()||!bound.equals(pairing(c)))
                    throw new IllegalStateException("Preparation or pairing changed");
                AtomicFile atomic=record(c,id);FileOutputStream stream=atomic.startWrite();
                try{stream.write(r.toString().getBytes(StandardCharsets.UTF_8));stream.getFD().sync();atomic.finishWrite(stream);}
                catch(Exception e){atomic.failWrite(stream);throw e;}
                ready=true;
            }
            return publicRecord(r);
        }finally{
            synchronized(LOCK){
                if(!ready&&owned)data.delete();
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
            JSONObject r=find(c,id);
            if(r==null||!id.equals(r.getString("id")))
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
    static void revoke(Context c,String id)throws Exception{
        synchronized(LOCK){
            if(!identity(id))throw new IllegalArgumentException("Invalid prepared file");
            // Revoke the exact ID even if an unrelated legacy record is
            // damaged. A legacy copy is removed only when its ID is proved.
            record(c,id).delete();
            try{
                JSONObject legacy=read(c,"active");
                if(legacy!=null&&id.equals(legacy.getString("id")))record(c,"active").delete();
            }catch(Exception damagedLegacy){
                // Local full revocation remains available; never infer its ID.
            }
            File snapshot=bytes(c,id);
            if(snapshot.exists()&&!snapshot.delete())throw new IllegalStateException("Authorization removed; copy cleanup pending");
        }
    }
    static void revoke(Context c)throws Exception{
        synchronized(LOCK){
            if(preparing)throw new IllegalStateException("Preparation still active");
            for(String key:recordKeys(c))record(c,key).delete();
            File[] snapshots=dir(c).listFiles((d,n)->n.matches("[a-f0-9]{32}\\.bin"));
            if(snapshots!=null)for(File data:snapshots)if(!data.delete())
                throw new IllegalStateException("Authorization removed; copy cleanup pending");
        }
    }
}
