package com.asterion.control;

import android.content.Context;
import android.content.SharedPreferences;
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
import java.nio.ByteBuffer;
import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;
import java.util.Arrays;
import java.util.Base64;
import java.util.UUID;
import javax.crypto.Mac;
import javax.crypto.spec.SecretKeySpec;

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
    private static final String RANGE_PROOF="control-phone-export-block-mac-v1";
    private static final int PROOF_BYTES=32;
    static final long TTL_MS=24L*60*60*1000;
    private static final Object LOCK=new Object();
    private static boolean preparing=false;
    private static String sealingLegacy=null;
    private PhoneExportStore(){}
    /** Exact local owner approval for one selected-file preparation. The
     * secrets remain only in the live worker; the receipt keeps a hash. */
    static final class PreparationScope implements AutoCloseable {
        private final String origin,windows,phone,pin;
        private final SharedPreferences control,agent,policy;
        private final SharedPreferences.OnSharedPreferenceChangeListener listener;
        private final java.util.concurrent.atomic.AtomicBoolean retired=new java.util.concurrent.atomic.AtomicBoolean();
        private PreparationScope(Context app,String origin,String windows,String phone)throws Exception{
            this.origin=origin;this.windows=windows;this.phone=phone;
            pin=preparationPin(origin,windows,phone);
            control=app.getSharedPreferences("control",Context.MODE_PRIVATE);
            agent=app.getSharedPreferences("agent",Context.MODE_PRIVATE);
            policy=app.getSharedPreferences("owner_security_policy_v1",Context.MODE_PRIVATE);
            // A relevant preference change retires this live grant even if
            // the owner restores the original values before the next read.
            listener=(prefs,key)->{
                if(key==null||(prefs==control&&("url".equals(key)||"token".equals(key)))||
                   (prefs==agent&&("token".equals(key)||AgentService.PREF_REMOTE_ENABLED.equals(key)))||
                   (prefs==policy&&("mode".equals(key)||"allow:file_transfer".equals(key))))close();
            };
            control.registerOnSharedPreferenceChangeListener(listener);
            agent.registerOnSharedPreferenceChangeListener(listener);
            policy.registerOnSharedPreferenceChangeListener(listener);
            if(retired.get())unregister();
        }
        String pin(){return pin;}
        boolean current(Context app){
            if(retired.get())return false;
            boolean valid=false;
            try{
                valid=agent.getBoolean(AgentService.PREF_REMOTE_ENABLED,false)&&
                    origin.equals(control.getString("url",""))&&windows.equals(control.getString("token",""))&&
                    phone.equals(agent.getString("token",""))&&ControlSecurityPolicy.canRemote(app,"POST","/transfer/start");
            }catch(RuntimeException unavailable){}
            if(!valid)close();
            return valid&&!retired.get();
        }
        void require(Context app)throws InterruptedException{
            if(Thread.currentThread().isInterrupted())throw new InterruptedException("Export preparation stopped");
            if(!current(app))throw new SecurityException("Original prepared-file authority changed");
        }
        private void unregister(){
            control.unregisterOnSharedPreferenceChangeListener(listener);
            agent.unregisterOnSharedPreferenceChangeListener(listener);
            policy.unregisterOnSharedPreferenceChangeListener(listener);
        }
        @Override public void close(){
            if(retired.compareAndSet(false,true))unregister();
        }
    }
    private static String preparationPin(String origin,String windows,String phone)throws Exception{
        return digest(("phone-file-preparation-v1\0"+origin+"\0"+windows+"\0"+phone).getBytes(StandardCharsets.UTF_8));
    }
    private static String currentPreparationPin(Context app)throws Exception{
        var pc=app.getSharedPreferences("control",Context.MODE_PRIVATE);
        var agent=app.getSharedPreferences("agent",Context.MODE_PRIVATE);
        return preparationPin(pc.getString("url",""),pc.getString("token",""),agent.getString("token",""));
    }
    static PreparationScope capturePreparationScope(Context context)throws Exception{
        Context app=context.getApplicationContext();
        var pc=app.getSharedPreferences("control",Context.MODE_PRIVATE);
        var agent=app.getSharedPreferences("agent",Context.MODE_PRIVATE);
        String origin=pc.getString("url",""),windows=pc.getString("token",""),phone=agent.getString("token","");
        if(origin.isBlank()||windows.length()<32||phone.length()<=32||origin.indexOf(0)>=0||windows.indexOf(0)>=0||phone.indexOf(0)>=0)
            throw new SecurityException("Original transfer pairing unavailable");
        PreparationScope scope=new PreparationScope(app,origin,windows,phone);
        try{scope.require(app);return scope;}
        catch(Exception invalid){scope.close();throw invalid;}
    }
    /** Reconcile only a pre-reserved exact export ID under the original
     * current scope. This never opens a selected SAF URI or creates proof. */
    static JSONObject preparationRecord(Context app,String id,String pin)throws Exception{
        if(!identity(id)||pin==null||!pin.matches("[a-f0-9]{64}"))return null;
        try(PreparationScope current=capturePreparationScope(app)){
            if(!pin.equals(current.pin()))return null;
            synchronized(LOCK){
                JSONObject row=read(app,id);
                if(row==null||!id.equals(row.optString("id"))||!pin.equals(row.opt("preparation_scope"))||
                    !RANGE_PROOF.equals(row.optString("range_proof"))||!current.current(app))return null;
                return publicRecord(row);
            }
        }
    }

    private static File dir(Context c){return new File(c.getNoBackupFilesDir(),"native-phone-export-v1");}
    private static AtomicFile record(Context c,String key){return new AtomicFile(new File(dir(c),key+".json"));}
    private static File bytes(Context c,String id){return new File(dir(c),id+".bin");}
    private static AtomicFile proof(Context c,String id){return new AtomicFile(new File(dir(c),id+".proof"));}
    private static long proofSize(long size){return ((size+CHUNK_MAX-1)/CHUNK_MAX)*PROOF_BYTES;}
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
        return pairing(AgentService.token(c));
    }
    private static String pairing(String token)throws Exception{
        return digest(token.getBytes(StandardCharsets.UTF_8));
    }
    private static Mac blockVerifier(String token)throws Exception{
        Mac mac=Mac.getInstance("HmacSHA256");
        mac.init(new SecretKeySpec(token.getBytes(StandardCharsets.UTF_8),"HmacSHA256"));
        return mac;
    }
    private static byte[] blockDomain(JSONObject row)throws Exception{
        return (RANGE_PROOF+":"+row.getString("id")+":"+row.getString("sha256")+":"+row.getLong("size")+":")
            .getBytes(StandardCharsets.US_ASCII);
    }
    private static byte[] blockProof(Mac mac,byte[] domain,long offset,byte[] block,int length){
        mac.update(domain);
        mac.update(ByteBuffer.allocate(Long.BYTES+Integer.BYTES).putLong(offset).putInt(length).array());
        mac.update(block,0,length);
        return mac.doFinal();
    }
    private static void writeRecord(Context c,String key,JSONObject row)throws Exception{
        byte[] wanted=row.toString().getBytes(StandardCharsets.UTF_8);
        AtomicFile atomic=record(c,key);FileOutputStream stream=atomic.startWrite();
        try{stream.write(wanted);stream.getFD().sync();}
        catch(Exception e){atomic.failWrite(stream);throw e;}
        atomic.finishWrite(stream);
        if(!Arrays.equals(wanted,atomic.readFully()))
            throw new IllegalStateException("Prepared export receipt could not be verified");
    }
    private static void buildProof(Context c,JSONObject row,String token,String legacyKey)throws Exception{
        buildProof(c,row,token,legacyKey,null,null);
    }
    private static void buildProof(Context c,JSONObject row,String token,String legacyKey,PreparationScope scope,FolderBundle.Progress progress)throws Exception{
        String id=row.getString("id");
        long size=row.getLong("size");
        byte[] domain=blockDomain(row),block=new byte[CHUNK_MAX];
        Mac mac=blockVerifier(token);
        MessageDigest full=MessageDigest.getInstance("SHA-256");
        AtomicFile sealed=proof(c,id);FileOutputStream out=sealed.startWrite();
        try(RandomAccessFile from=new RandomAccessFile(bytes(c,id),"r")){
            if(from.length()!=size)throw new IllegalStateException("Prepared file changed");
            for(long offset=0;offset<size;){
                FolderBundle.checkpoint();
                if(scope!=null)scope.require(c);
                if((scope==null?!token.equals(AgentService.token(c)):!scope.current(c))||
                    (legacyKey!=null&&!record(c,legacyKey).getBaseFile().isFile()))
                    throw new IllegalStateException("Prepared export authorization changed");
                int length=(int)Math.min(CHUNK_MAX,size-offset);
                from.readFully(block,0,length);
                full.update(block,0,length);
                out.write(blockProof(mac,domain,offset,block,length));
                offset+=length;
                if(progress!=null)progress.update("verifying_file",offset);
            }
            if(from.length()!=size||!row.getString("sha256").equals(hex(full.digest())))
                throw new IllegalStateException("Prepared file differs from its original checksum");
            out.getFD().sync();
        }catch(Exception e){sealed.failWrite(out);throw e;}
        sealed.finishWrite(out);
        File indexed=sealed.getBaseFile();
        if(!indexed.isFile()||indexed.length()!=proofSize(size))
            throw new IllegalStateException("Prepared range proof unavailable");
    }
    private static String displayName(Context c,Uri uri){
        String name="phone-file";
        try(Cursor row=c.getContentResolver().query(uri,new String[]{OpenableColumns.DISPLAY_NAME},null,null,null)){
            if(row!=null&&row.moveToFirst()&&!row.isNull(0))name=row.getString(0);
        }catch(Exception ignored){}
        name=name.replaceAll("[\\p{Cntrl}/\\\\:*?\"<>|]","_").strip();
        if(name.isEmpty()||name.equals(".")||name.equals(".."))name="phone-file";
        if(name.length()>180){
            // A split surrogate becomes '?' in the UTF-8 snapshot and
            // changes the name into one Windows cannot receive in a batch.
            int end=180;
            if(Character.isSurrogatePair(name.charAt(end-1),name.charAt(end)))end--;
            name=name.substring(0,end);
        }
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
                file.delete();data.delete();proof(c,id).delete();return null;
            }
            // Current reviewed file preparations are bound to both existing
            // paired endpoints. A successor Windows credential cannot read
            // them; report unavailable (rather than orphan) to preserve bytes.
            if(r.has("preparation_scope")&&(!r.optString("preparation_scope").matches("[a-f0-9]{64}")||
                !r.optString("preparation_scope").equals(currentPreparationPin(c))))
                throw new SecurityException("Original prepared-file pairing changed");
            if(!data.isFile()||data.length()!=r.getLong("size"))
                throw new IllegalStateException("Prepared bytes unavailable");
            if(r.has("range_proof")){
                File indexed=proof(c,id).getBaseFile();
                if(!RANGE_PROOF.equals(r.optString("range_proof"))||!indexed.isFile()||
                        indexed.length()!=proofSize(r.getLong("size")))
                    throw new IllegalStateException("Prepared range proof unavailable");
            }
            return r;
        }
    }
    private static JSONObject publicRecord(JSONObject r)throws Exception{
        return new JSONObject().put("id",r.getString("id")).put("name",r.getString("name"))
            .put("size",r.getLong("size")).put("sha256",r.getString("sha256"))
            .put("expires_at_ms",r.getLong("created_at_ms")+TTL_MS)
            .put("range_integrity_bound",RANGE_PROOF.equals(r.optString("range_proof")))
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
    private static final class GrantedExport {
        final String receiptKey;
        final JSONObject row;
        GrantedExport(String receiptKey,JSONObject row){this.receiptKey=receiptKey;this.row=row;}
    }
    private static GrantedExport find(Context c,String id,String token,long offset,long length)throws Exception{
        if(!identity(id))return null;
        JSONObject row=read(c,id);
        String key=id;
        if(row==null){row=read(c,"active");key="active";}
        if(row==null||!id.equals(row.getString("id"))||!pairing(token).equals(row.getString("pairing")))return null;
        long size=row.getLong("size");
        if(offset>size||length>size-offset)throw new IllegalArgumentException("Invalid export range");
        return new GrantedExport(key,row);
    }
    private static void ensureRangeProof(Context c,String id,String token,long offset,long length)throws Exception{
        GrantedExport legacy;
        synchronized(LOCK){
            legacy=find(c,id,token,offset,length);
            if(legacy==null)throw new IllegalArgumentException("Export not authorized or expired");
            if(legacy.row.has("range_proof"))return;
            if(sealingLegacy!=null)throw new IllegalStateException("A legacy prepared export is being verified");
            sealingLegacy=id;
        }
        try{
            // Full legacy readback can be large. Keep it outside the lock
            // used by revocation, short proven ranges, and export listing.
            buildProof(c,legacy.row,token,legacy.receiptKey);
            synchronized(LOCK){
                GrantedExport current=find(c,id,token,offset,length);
                if(current==null||!token.equals(AgentService.token(c))||
                    !legacy.receiptKey.equals(current.receiptKey)||!legacy.row.toString().equals(current.row.toString()))
                    throw new IllegalStateException("Original prepared export changed during proof verification");
                current.row.put("range_proof",RANGE_PROOF);
                writeRecord(c,current.receiptKey,current.row);
            }
        }finally{
            synchronized(LOCK){
                if(!record(c,legacy.receiptKey).getBaseFile().isFile())proof(c,id).delete();
                sealingLegacy=null;
            }
        }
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
        return prepareFile(c,uri,UUID.randomUUID().toString().replace("-",""),null,null);
    }
    static JSONObject prepareFile(Context c,Uri uri,String id,PreparationScope scope,FolderBundle.Progress progress)throws Exception{
        if(uri==null||!"content".equals(uri.getScheme())||!identity(id))
            throw new IllegalArgumentException("Select a file using Android's document picker");
        if(scope!=null)scope.require(c);
        String name=displayName(c,uri);
        return prepareSnapshot(c,id,name,file->{
            MessageDigest hash=MessageDigest.getInstance("SHA-256");
            long size=0;
            long declared=-1;
            try(Cursor meta=c.getContentResolver().query(uri,new String[]{OpenableColumns.SIZE},null,null,null)){
                if(meta!=null&&meta.moveToFirst()&&meta.getType(0)==Cursor.FIELD_TYPE_INTEGER){
                    declared=meta.getLong(0);
                    if(declared>file.getParentFile().getUsableSpace())
                        throw new java.io.IOException("Insufficient phone storage for the prepared copy");
                }
            }catch(IllegalArgumentException ignored){ /* Some document providers omit the optional size. */ }
            if(scope!=null)scope.require(c);
            if(progress!=null)progress.update("preparing_file",0);
            try(InputStream in=c.getContentResolver().openInputStream(uri);
                FileOutputStream out=new FileOutputStream(file)){
                if(in==null)throw new IllegalStateException("Selected document is unavailable");
                byte[] buffer=new byte[128*1024];
                while(true){
                    if(Thread.currentThread().isInterrupted())throw new InterruptedException("Export preparation stopped");
                    if(scope!=null)scope.require(c);
                    int n=in.read(buffer);if(n==-1)break;
                    if(scope!=null)scope.require(c);
                    if(n==0)continue;
                    size=Math.addExact(size,n);
                    if(size>FILE_MAX||(declared>=0&&size>declared))
                        throw new IllegalArgumentException("Provider stream exceeds its authorized extent");
                    hash.update(buffer,0,n);out.write(buffer,0,n);
                    if(progress!=null)progress.update("preparing_file",size);
                }
                out.flush();out.getFD().sync();
            }
            if(declared>=0&&declared!=size)
                throw new java.io.IOException("The document provider returned an incomplete original");
            return new Snapshot(size,hex(hash.digest()));
        },scope,progress);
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
        return prepareSnapshot(c,id,name,writer,null,null);
    }
    private static JSONObject prepareSnapshot(Context c,String id,String name,Writer writer,PreparationScope scope,FolderBundle.Progress progress)throws Exception{
        if(scope!=null)scope.require(c);
        String token=scope==null?AgentService.token(c):scope.phone,bound=pairing(token);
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
                if(stale!=null)for(File f:stale){
                    if(!f.delete())throw new IllegalStateException("Old export cleanup failed");
                    proof(c,f.getName().substring(0,32)).delete();
                }
            }
            if(scope!=null)scope.require(c);
            preparing=true;
        }
        boolean ready=false,owned=false,receiptAttempted=false;
        try{
            if(!data.createNewFile())throw new IllegalStateException("Prepared snapshot identity already exists");
            owned=true;
            Snapshot snapshot=writer.write(data);
            if(snapshot.size<0||snapshot.size>FILE_MAX||!data.isFile()||data.length()!=snapshot.size||
                !snapshot.digest.matches("[a-f0-9]{64}"))throw new IllegalStateException("Prepared bytes failed extent verification");
            JSONObject r=new JSONObject().put("schema",1).put("id",id).put("name",name)
                .put("size",snapshot.size).put("sha256",snapshot.digest).put("pairing",bound)
                .put("created_at_ms",System.currentTimeMillis()).put("range_proof",RANGE_PROOF);
            if(scope!=null)r.put("preparation_scope",scope.pin());
            if(progress!=null)progress.update("verifying_file",0);
            buildProof(c,r,token,null,scope,progress);
            synchronized(LOCK){
                if(scope!=null)scope.require(c);
                String currentScope=scope==null?pairing(c):pairing(c.getSharedPreferences("agent",Context.MODE_PRIVATE).getString("token",""));
                if(Thread.currentThread().isInterrupted()||!bound.equals(currentScope))
                    throw new IllegalStateException("Preparation or pairing changed");
                receiptAttempted=true;
                writeRecord(c,id,r);
                ready=true;
            }
            return publicRecord(r);
        }finally{
            synchronized(LOCK){
                // A failed receipt readback may follow a committed rename.
                // Do not delete the bytes of a possibly accepted receipt.
                if(!ready&&owned&&!receiptAttempted){data.delete();proof(c,id).delete();}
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
        if(offset<0||length<1||length>CHUNK_MAX)
            throw new IllegalArgumentException("Invalid export range");
        String token=AgentService.token(c);
        ensureRangeProof(c,id,token,offset,length);
        synchronized(LOCK){
            GrantedExport granted=find(c,id,token,offset,length);
            if(granted==null||!granted.row.has("range_proof"))
                throw new IllegalArgumentException("Export not authorized or expired");
            JSONObject r=granted.row;
            long size=r.getLong("size");
            byte[] data=new byte[(int)length];
            byte[] domain=blockDomain(r),block=new byte[CHUNK_MAX],expected=new byte[PROOF_BYTES];
            Mac verifier=blockVerifier(token);
            try(RandomAccessFile from=new RandomAccessFile(bytes(c,id),"r");
                RandomAccessFile sealed=new RandomAccessFile(proof(c,id).getBaseFile(),"r")){
                if(from.length()!=size||sealed.length()!=proofSize(size))
                    throw new IllegalStateException("Prepared file changed");
                long end=offset+length;
                for(long first=offset/CHUNK_MAX*CHUNK_MAX;first<end;first+=CHUNK_MAX){
                    int count=(int)Math.min(CHUNK_MAX,size-first);
                    from.seek(first);from.readFully(block,0,count);
                    sealed.seek(first/CHUNK_MAX*PROOF_BYTES);sealed.readFully(expected);
                    if(!MessageDigest.isEqual(expected,blockProof(verifier,domain,first,block,count)))
                        throw new IllegalStateException("Prepared block checksum or authority changed");
                    long left=Math.max(first,offset),right=Math.min(first+count,end);
                    System.arraycopy(block,(int)(left-first),data,(int)(left-offset),(int)(right-left));
                }
            }
            if(!token.equals(AgentService.token(c))||r.has("preparation_scope")&&
                !r.optString("preparation_scope").equals(currentPreparationPin(c)))
                throw new IllegalStateException("Export pairing changed");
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
            proof(c,id).delete();
        }
    }
    static void revoke(Context c)throws Exception{
        synchronized(LOCK){
            if(preparing)throw new IllegalStateException("Preparation still active");
            for(String key:recordKeys(c))record(c,key).delete();
            File[] snapshots=dir(c).listFiles((d,n)->n.matches("[a-f0-9]{32}\\.bin"));
            if(snapshots!=null)for(File data:snapshots)if(!data.delete())
                throw new IllegalStateException("Authorization removed; copy cleanup pending");
            File[] proofs=dir(c).listFiles((d,n)->n.matches("[a-f0-9]{32}\\.proof(?:\\.new|\\.bak)?"));
            if(proofs!=null)for(File index:proofs)proof(c,index.getName().substring(0,32)).delete();
        }
    }
}
