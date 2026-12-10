package com.asterion.control;

import android.content.Context;
import android.content.ContextWrapper;
import android.content.ContentValues;
import android.database.Cursor;
import android.database.MatrixCursor;
import android.net.Uri;
import android.provider.MediaStore;
import android.util.AtomicFile;
import java.io.ByteArrayInputStream;
import java.io.ByteArrayOutputStream;
import java.io.DataInputStream;
import java.io.File;
import java.io.FileInputStream;
import java.io.FileOutputStream;
import java.io.InputStream;
import java.io.OutputStream;
import java.io.RandomAccessFile;
import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;
import java.util.ArrayDeque;
import java.util.Arrays;
import java.util.Base64;
import java.util.UUID;
import org.json.JSONObject;

/** Isolated actual TransferStore disk journal exercise. No user files or MediaStore publication. */
final class TransferIdentityProbe {
    private static void require(boolean value,String message){
        if(!value)throw new AssertionError(message);
    }
    private static String identity(){
        return UUID.randomUUID().toString().replace("-","");
    }
    private static String digest(byte[] bytes)throws Exception{
        StringBuilder out=new StringBuilder();
        for(byte b:MessageDigest.getInstance("SHA-256").digest(bytes))
            out.append(String.format(java.util.Locale.ROOT,"%02x",b&255));
        return out.toString();
    }
    private static JSONObject request(String id,byte[] content)throws Exception{
        return new JSONObject().put("request_id",id).put("name","fixture.bin")
            .put("size",content.length).put("sha256",digest(content));
    }
    private static void removeFixture(File root){
        File[] children=root.listFiles();
        if(children!=null)for(File child:children)removeFixture(child);
        root.delete();
    }
    private static boolean bytesMatch(File stage,byte[] expected)throws Exception{
        byte[] actual=new byte[expected.length];
        try(DataInputStream input=new DataInputStream(new FileInputStream(stage))){
            input.readFully(actual);
            return input.read()==-1&&Arrays.equals(actual,expected);
        }
    }
    private static void writeFixture(File target,byte[] bytes)throws Exception{
        try(FileOutputStream file=new FileOutputStream(target)){file.write(bytes);file.getFD().sync();}
    }
    private static String legacyExport(Context c,File directory,byte[] original,byte[] staged)throws Exception{
        String id=identity();
        writeFixture(new File(directory,id+".bin"),staged);
        JSONObject record=new JSONObject().put("schema",1).put("id",id)
            .put("sha256",digest(original)).put("size",original.length).put("name","export.bin")
            .put("pairing",digest(AgentService.token(c).getBytes(StandardCharsets.UTF_8)))
            .put("created_at_ms",System.currentTimeMillis());
        writeFixture(new File(directory,id+".json"),record.toString().getBytes(StandardCharsets.UTF_8));
        return id;
    }
    private static JSONObject exportRange(String id,long offset,int length)throws Exception{
        return new JSONObject().put("export_id",id).put("offset",offset).put("length",length);
    }
    private static void checkPrivateExportRanges(Context c)throws Exception{
        File directory=new File(c.getNoBackupFilesDir(),"native-phone-export-v1");
        require(directory.mkdir(),"isolated private export directory");
        int block=PhoneExportStore.CHUNK_MAX;
        byte[] source=new byte[block+23];
        for(int i=0;i<source.length;i++)source[i]=(byte)i;
        String id=legacyExport(c,directory,source,source);
        JSONObject request=exportRange(id,block-3,12);
        JSONObject reply=PhoneExportStore.chunk(c,request);
        byte[] expected=Arrays.copyOfRange(source,block-3,block+9);
        require(Arrays.equals(expected,Base64.getDecoder().decode(reply.getString("data")))&&
            reply.getBoolean("range_integrity_bound")&&digest(source).equals(reply.getString("sha256")),
            "legacy authorized copy acquires canonical range proof across both touched blocks");
        require(reply.getString("data").equals(PhoneExportStore.chunk(c,request).getString("data")),
            "repeated authorized reads remain idempotent");

        File snapshot=new File(directory,id+".bin");
        try(RandomAccessFile modified=new RandomAccessFile(snapshot,"rw")){modified.write(99);}
        try{
            PhoneExportStore.chunk(c,request);
            throw new AssertionError("same-length changed block escaped the approved snapshot");
        }catch(IllegalStateException expectedFailure){}
        require(PhoneExportStore.chunk(c,exportRange(id,block,8)).getBoolean("range_integrity_bound"),
            "an independently intact range still works");

        File proof=new File(directory,id+".proof");
        try(RandomAccessFile modified=new RandomAccessFile(proof,"rw")){
            modified.seek(32);int was=modified.readUnsignedByte();
            modified.seek(32);modified.write(was^1);
        }
        try{
            PhoneExportStore.chunk(c,exportRange(id,block,8));
            throw new AssertionError("a tampered proof released private export bytes");
        }catch(IllegalStateException expectedFailure){}
        byte[] mismatched=source.clone();mismatched[0]^=1;
        String stale=legacyExport(c,directory,source,mismatched);
        try{
            PhoneExportStore.chunk(c,exportRange(stale,block,1));
            throw new AssertionError("a changed legacy copy acquired a new range proof");
        }catch(IllegalStateException expectedFailure){}
        require(!new File(directory,stale+".proof").exists(),"invalid legacy proof not published");
        PhoneExportStore.revoke(c,id);
        require(!snapshot.exists()&&!proof.exists(),"exact revoke removes snapshot and its proof");
    }
    /** A disposable provider fixture, never a real MediaStore row. */
    private static final class PendingMedia implements TransferStore.MediaAccess {
        private final Uri uri=Uri.parse("content://media/external/downloads/42");
        private final String owner;
        private final boolean corrupt;
        private final ByteArrayOutputStream stored=new ByteArrayOutputStream();
        private boolean pending=true,removed=false;
        int inserts,writes,pendingReads,visibleReads,releases,deletes;
        boolean loseReleaseReply;
        PendingMedia(String owner,boolean corrupt){this.owner=owner;this.corrupt=corrupt;}
        private void exact(Uri target){require(uri.getPath().equals(target.getPath())&&
            uri.getAuthority().equals(target.getAuthority()),"only the original provider row is observed");}
        @Override public Uri insert(ContentValues values){
            require(values.getAsInteger(MediaStore.MediaColumns.IS_PENDING)==1,"initially hidden row");
            inserts++;return uri;
        }
        @Override public OutputStream write(Uri target){exact(target);writes++;return stored;}
        @Override public InputStream read(Uri target){
            exact(target);byte[] bytes=stored.toByteArray();
            if(pending){
                pendingReads++;
                if(corrupt)bytes[0]^=1; // valid extent, wrong destination bytes
            }else visibleReads++;
            return new ByteArrayInputStream(bytes);
        }
        @Override public Cursor query(Uri target,String[] projection){
            exact(target);
            MatrixCursor cursor=new MatrixCursor(projection);
            if(removed)return cursor;
            Object[] row=new Object[projection.length];
            for(int i=0;i<row.length;i++){
                switch(projection[i]){
                    case MediaStore.MediaColumns.DISPLAY_NAME: row[i]="fixture.bin";break;
                    case MediaStore.MediaColumns.RELATIVE_PATH: row[i]="Download/Asterion Control/";break;
                    case MediaStore.MediaColumns.IS_PENDING: row[i]=pending?1:0;break;
                    case MediaStore.MediaColumns.OWNER_PACKAGE_NAME: row[i]=owner;break;
                    default:throw new AssertionError("unexpected provider column");
                }
            }
            cursor.addRow(row);return cursor;
        }
        private void exactGuard(Uri target,String where,String[] arguments){
            exact(target);
            require(pending&&!removed&&where.contains(MediaStore.MediaColumns.IS_PENDING)&&
                where.contains(MediaStore.MediaColumns.RELATIVE_PATH)&&where.contains(MediaStore.MediaColumns.OWNER_PACKAGE_NAME)&&
                Arrays.equals(arguments,new String[]{"1","Download/Asterion Control/",owner}),
                "provider mutation is conditional on the exact pending owned row");
        }
        @Override public int update(Uri target,ContentValues values,String where,String[] arguments){
            exactGuard(target,where,arguments);
            require(pendingReads==1&&values.getAsInteger(MediaStore.MediaColumns.IS_PENDING)==0,
                "visibility is changed only after one pending byte readback");
            pending=false;releases++;
            if(loseReleaseReply)throw new IllegalStateException("fixture lost release reply");
            return 1;
        }
        @Override public int delete(Uri target,String where,String[] arguments){
            exactGuard(target,where,arguments);
            removed=true;deletes++;return 1;
        }
    }
    private static void checkPublicationReadback(Context c,boolean corrupt)throws Exception{
        PendingMedia pending=new PendingMedia(c.getPackageName(),corrupt);
        String id=identity();
        byte[] source={11,12,13,14};
        TransferStore store=new TransferStore(c,Runnable::run,pending);
        store.start(request(id,source));store.append(id,0,new ByteArrayInputStream(source),source.length);
        JSONObject finalStatus=store.finish(id);
        require(pending.pendingReads==1,"actual provider destination was independently read");
        if(corrupt){
            require("failed".equals(finalStatus.getString("phase"))&&
                "pending_destination_not_verified".equals(finalStatus.getString("error_code"))&&
                pending.releases==0&&pending.visibleReads==0&&pending.deletes==1,
                "same-size content corruption is removed before publication");
        }else{
            require("completed".equals(finalStatus.getString("phase"))&&pending.releases==1&&
                pending.visibleReads==1&&pending.deletes==0&&
                finalStatus.getJSONObject("result").getBoolean("verified_before_release"),
                "valid bytes are checked before and after the single release");
        }
    }
    private static Context nestedTransferContext(Context parent,String name){
        File j=new File(parent.getNoBackupFilesDir(),name),c=new File(parent.getCacheDir(),name);
        require(j.mkdir()&&c.mkdir(),"isolated restart fixture directories");
        return new ContextWrapper(parent){
            @Override public Context getApplicationContext(){return this;}
            @Override public File getNoBackupFilesDir(){return j;}
            @Override public File getCacheDir(){return c;}
        };
    }
    private static void checkRestartPublication(Context parent,String mode)throws Exception{
        Context c=nestedTransferContext(parent,"restart-"+mode);
        byte[] source={91,92,93};
        PendingMedia provider=new PendingMedia(c.getPackageName(),false);
        String id=identity();
        TransferStore initial=new TransferStore(c,Runnable::run,provider);
        initial.start(request(id,source));initial.append(id,0,new ByteArrayInputStream(source),source.length);
        // Model termination after the pending row ID reached disk, with all
        // or some provider bytes, at an exact point relative to release.
        AtomicFile receipt=new AtomicFile(new File(c.getNoBackupFilesDir(),"transfer-receipts-v1/"+id+".json"));
        JSONObject saved=new JSONObject(new String(receipt.readFully(),StandardCharsets.UTF_8));
        saved.put("phase","publishing").put("publication_uri",provider.uri.toString());
        if("legacy".equals(mode))saved.remove("release_started");
        if("post-barrier".equals(mode)||"already-visible".equals(mode))
            saved.put("release_started",true).put("pending_verified",true);
        if("already-visible".equals(mode)){
            provider.pending=false;provider.releases=1;
        }
        if("cancelled".equals(mode))saved.put("cancel_requested",true);
        FileOutputStream stream=receipt.startWrite();
        try{stream.write(saved.toString().getBytes(StandardCharsets.UTF_8));receipt.finishWrite(stream);}
        catch(Exception failure){receipt.failWrite(stream);throw failure;}
        provider.stored.write(source,0,"partial".equals(mode)?source.length-1:source.length);
        provider.loseReleaseReply="lost-release-reply".equals(mode);
        TransferStore restarted=new TransferStore(c,Runnable::run,provider);
        JSONObject result=restarted.status(id);
        require(provider.inserts==0&&provider.writes==0,"recovery never inserts or overwrites provider bytes");
        if("cancelled".equals(mode)){
            require("cancelled".equals(result.getString("phase"))&&provider.deletes==1&&provider.releases==0,
                "durable cancellation takes precedence over full verified data");
        }else if("complete".equals(mode)||"lost-release-reply".equals(mode)||"already-visible".equals(mode)){
            require("completed".equals(result.getString("phase"))&&provider.releases==1&&
                provider.visibleReads==1&&provider.deletes==0&&
                result.getJSONObject("result").getBoolean("verified_before_release"),
                "exact publication is proven and never replayed after possible release");
            require("completed".equals(new TransferStore(c,Runnable::run,provider).finish(id).getString("phase"))&&
                provider.releases==1&&provider.visibleReads==1,"repeat restart retains the exact terminal receipt");
        }else{
            require("outcome_unknown".equals(result.getString("phase"))&&provider.pending&&
                provider.releases==0&&provider.deletes==0&&provider.visibleReads==0,
                "partial, legacy and post-barrier pending rows stay private and are not replayed");
        }
    }
    static void run(Context context)throws Exception{
        File root=new File(context.getCacheDir(),"transfer-id-probe-"+identity());
        require(root.mkdir(),"isolated transfer fixture");
        File journalRoot=new File(root,"journal"),cacheRoot=new File(root,"cache");
        require(journalRoot.mkdir()&&cacheRoot.mkdir(),"isolated fixture directories");
        Context isolated=new ContextWrapper(context){
            @Override public Context getApplicationContext(){return this;}
            @Override public File getNoBackupFilesDir(){return journalRoot;}
            @Override public File getCacheDir(){return cacheRoot;}
            @Override public android.content.SharedPreferences getSharedPreferences(String name,int mode){
                return context.getSharedPreferences(root.getName()+"-"+name,mode);
            }
        };
        try{
            byte[] original={1,2,3,4};
            String id=identity(),second=identity(),expired=identity();
            JSONObject body=request(id,original);
            TransferStore first=new TransferStore(isolated);
            JSONObject ack=first.start(body);
            require(id.equals(ack.getString("id"))&&ack.getLong("received")==0,"exact caller identity");
            first.append(id,0,new ByteArrayInputStream(original,0,2),2);
            File stage=new File(cacheRoot,"incoming-asterion/"+id+".part");
            try{
                first.append(id,2,new ByteArrayInputStream(new byte[]{99}),2);
                throw new AssertionError("truncated chunk was acknowledged");
            }catch(IllegalArgumentException expected){}
            require(first.status(id).getLong("received")==2&&stage.length()==2,
                "short input neither advances the receipt nor leaves a staged suffix");
            require(bytesMatch(stage,Arrays.copyOf(original,2)),"rollback preserves committed prefix");
            // Model a lost process after data reaches disk but before the
            // journal commits it; restart must not infer progress from length.
            try(FileOutputStream uncommitted=new FileOutputStream(stage,true)){
                uncommitted.write(new byte[]{88,99});uncommitted.getFD().sync();
            }
            require(stage.length()==4,"uncheckpointed suffix present before recovery");
            TransferStore restored=new TransferStore(isolated);
            require(restored.status(id).getLong("received")==2,"durable byte offset after store restart");
            require(stage.length()==2,"restart rolls back the uncheckpointed suffix");
            require(restored.start(body).getLong("received")==2,"repeat start reads original receipt");
            try{
                restored.start(request(id,new byte[]{9,9,9,9}));
                throw new AssertionError("different source rebound to existing identity");
            }catch(IllegalArgumentException expected){}
            require(restored.append(id,2,new ByteArrayInputStream(original,2,2),2).getLong("received")==4,
                "exact original suffix resumes after both kinds of interruption");
            require(bytesMatch(stage,original),"resumed staged bytes match the source");
            require(restored.cancel(id).getBoolean("cancelled"),"cancel acknowledged");
            TransferStore afterCancel=new TransferStore(isolated);
            require("cancelled".equals(afterCancel.status(id).getString("phase")),"durable cancellation");
            require("cancelled".equals(afterCancel.start(body).getString("phase")),"cancelled identity not reopened");
            require(!new File(cacheRoot,"incoming-asterion/"+id+".part").exists(),"cancelled staging removed");
            require(second.equals(afterCancel.start(request(second,original)).getString("id")),
                "distinct intentional request not aliased by filename/checksum");
            afterCancel.start(request(expired,original));
            // Alter only this disposable fixture's age. A fresh store uses
            // the actual persisted receipt and expiry policy.
            AtomicFile record=new AtomicFile(new File(journalRoot,"transfer-receipts-v1/"+expired+".json"));
            JSONObject old=new JSONObject(new String(record.readFully(),StandardCharsets.UTF_8));
            old.put("created",System.currentTimeMillis()-7200000L);
            FileOutputStream stream=record.startWrite();
            try{stream.write(old.toString().getBytes(StandardCharsets.UTF_8));record.finishWrite(stream);}
            catch(Exception failure){record.failWrite(stream);throw failure;}
            TransferStore afterExpiry=new TransferStore(isolated);
            JSONObject expiredAck=afterExpiry.start(request(expired,original));
            require("failed".equals(expiredAck.getString("phase")),"expired staging not reopened");
            require("staging_expired".equals(expiredAck.getString("error_code")),"explicit expiry reason");
            require(!new File(cacheRoot,"incoming-asterion/"+expired+".part").exists(),"expired staging removed");
            TransferStore afterExpiryRestart=new TransferStore(isolated);
            require("failed".equals(afterExpiryRestart.start(request(expired,original)).getString("phase")),
                "expiry replay barrier survives restart");

            // Hold the real finalizer at its durable verifying boundary.
            // Cancellation here must survive restart without touching MediaStore.
            String finalizing=identity();
            ArrayDeque<Runnable> scheduled=new ArrayDeque<>();
            TransferStore waiting=new TransferStore(isolated,scheduled::add);
            waiting.start(request(finalizing,original));
            waiting.append(finalizing,0,new ByteArrayInputStream(original),original.length);
            require("verifying".equals(waiting.finish(finalizing).getString("phase"))&&scheduled.size()==1,
                "finalization is durably accepted before background execution");
            JSONObject pending=waiting.cancel(finalizing);
            require(!pending.getBoolean("cancelled")&&pending.getBoolean("cancellation_requested"),
                "abort acceptance is not a terminal provider-cleanup receipt");
            require(waiting.cancel(finalizing).getBoolean("cancellation_requested")&&scheduled.size()==1,
                "repeated cancellation does not schedule another worker");
            scheduled.clear();
            ArrayDeque<Runnable> recoveredJobs=new ArrayDeque<>();
            TransferStore abortRestart=new TransferStore(isolated,recoveredJobs::add);
            require(abortRestart.status(finalizing).getBoolean("cancellation_requested")&&recoveredJobs.size()==1,
                "cancellation is restored with the exact pending worker");
            recoveredJobs.remove().run();
            JSONObject terminal=abortRestart.status(finalizing);
            require("cancelled".equals(terminal.getString("phase"))&&!terminal.has("result"),
                "pre-publication abort produces only a cancellation receipt");
            require(!new File(cacheRoot,"incoming-asterion/"+finalizing+".part").exists(),
                "staging is retired only after terminal cancellation");
            checkPrivateExportRanges(isolated);
            checkPublicationReadback(isolated,true);
            checkPublicationReadback(isolated,false);
            for(String mode:new String[]{"complete","lost-release-reply","already-visible","partial",
                "cancelled","legacy","post-barrier"})checkRestartPublication(isolated,mode);
        }finally{
            context.deleteSharedPreferences(root.getName()+"-agent");
            removeFixture(root);
        }
    }
}
