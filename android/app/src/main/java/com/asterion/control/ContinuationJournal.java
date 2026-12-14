package com.asterion.control;

import android.content.ContentValues;
import android.content.Context;
import android.database.Cursor;
import android.database.sqlite.SQLiteDatabase;
import android.security.keystore.KeyGenParameterSpec;
import android.security.keystore.KeyProperties;
import android.util.AtomicFile;
import org.json.JSONArray;
import org.json.JSONObject;
import java.io.*;
import java.nio.charset.StandardCharsets;
import java.security.KeyStore;
import java.security.MessageDigest;
import java.util.Arrays;
import java.util.HashSet;
import javax.crypto.Cipher;
import javax.crypto.KeyGenerator;
import javax.crypto.SecretKey;
import javax.crypto.spec.GCMParameterSpec;

/**
 * Indexed successor of the phone's continuation-state AtomicFile. The current
 * state and exact used-checkpoint identities are committed together before any
 * UI effect. The historical file remains untouched for coordinated recovery.
 * This is not a new executor, credential vault, or permission to send.
 */
final class ContinuationJournal {
    private static final String KEY="asterion.control.continuation.journal.v2";
    private static final int MAX_STATE_BYTES=256*1024;
    private final SQLiteDatabase db;
    private final SecretKey key;
    private long revision;

    private ContinuationJournal(SQLiteDatabase db,SecretKey key){this.db=db;this.key=key;}

    private static void createSchema(SQLiteDatabase db){
        db.execSQL("CREATE TABLE current_state(singleton INTEGER PRIMARY KEY CHECK(singleton=1),revision INTEGER NOT NULL,nonce BLOB NOT NULL,payload BLOB NOT NULL)");
        db.execSQL("CREATE TABLE checkpoint_identity(id TEXT PRIMARY KEY NOT NULL,sequence INTEGER NOT NULL UNIQUE,nonce BLOB NOT NULL,payload BLOB NOT NULL)");
        db.execSQL("CREATE TABLE migration(singleton INTEGER PRIMARY KEY CHECK(singleton=1),nonce BLOB NOT NULL,payload BLOB NOT NULL)");
    }
    private static byte[] readBounded(AtomicFile file,int maximum)throws Exception{
        try(FileInputStream in=file.openRead()){
            byte[] data=in.readNBytes(maximum+1);
            if(data.length>maximum)throw new IOException("continuation_record_budget");
            return data;
        }
    }
    private static boolean present(AtomicFile file){
        File f=file.getBaseFile();
        return f.exists()||new File(f.getPath()+".bak").exists()||new File(f.getPath()+".new").exists();
    }
    private static void writeMarker(AtomicFile file,String value)throws Exception{
        FileOutputStream out=file.startWrite();
        try{out.write(value.getBytes(StandardCharsets.UTF_8));file.finishWrite(out);}
        catch(Exception failure){file.failWrite(out);throw failure;}
    }
    static String sha(String value)throws Exception{
        byte[] digest=MessageDigest.getInstance("SHA-256").digest(value.getBytes(StandardCharsets.UTF_8));
        StringBuilder text=new StringBuilder(64);for(byte b:digest)text.append(String.format(java.util.Locale.ROOT,"%02x",b&255));
        return text.toString();
    }
    private static SecretKey loadKey(boolean create)throws Exception{
        KeyStore store=KeyStore.getInstance("AndroidKeyStore");store.load(null);
        java.security.Key existing=store.getKey(KEY,null);
        if(existing instanceof SecretKey)return (SecretKey)existing;
        if(!create||existing!=null)throw new IllegalStateException("continuation_journal_key_unavailable");
        KeyGenerator generator=KeyGenerator.getInstance(KeyProperties.KEY_ALGORITHM_AES,"AndroidKeyStore");
        generator.init(new KeyGenParameterSpec.Builder(KEY,KeyProperties.PURPOSE_ENCRYPT|KeyProperties.PURPOSE_DECRYPT)
            .setBlockModes(KeyProperties.BLOCK_MODE_GCM).setEncryptionPaddings(KeyProperties.ENCRYPTION_PADDING_NONE)
            .setKeySize(256).build());
        return generator.generateKey();
    }
    private static void validId(String id){
        if(!id.matches("[A-Za-z0-9_.-]{3,100}"))throw new IllegalArgumentException("continuation_checkpoint_identity");
    }
    private static void validState(JSONObject state)throws Exception{
        String phase=state.getString("state");
        if(!java.util.Set.of("idle","paused","queued","dispatching","submitted_unverified","acknowledged","cancelled","failed","requires_manual_review").contains(phase)
            ||state.getLong("sequence")<0)throw new IllegalStateException("continuation_state_shape");
        state.getBoolean("enabled");
        String id=state.optString("last_checkpoint","");
        if(!id.isEmpty())validId(id);
        JSONObject pending=state.optJSONObject("pending");
        if(pending!=null&&!id.equals(pending.getString("checkpoint_id")))throw new IllegalStateException("continuation_pending_identity");
        if(("queued".equals(phase)||"dispatching".equals(phase))&&pending==null)throw new IllegalStateException("continuation_pending_missing");
    }
    static ContinuationJournal open(Context context,JSONObject initial)throws Exception{
        File root=context.getNoBackupFilesDir();
        AtomicFile legacy=new AtomicFile(new File(root,"continuation-state.json"));
        AtomicFile marker=new AtomicFile(new File(root,"continuation-journal-v2.marker"));
        File location=new File(root,"continuation-journal-v2.db");
        boolean started=present(marker),databaseExists=location.exists();
        if(started&&!databaseExists)throw new IllegalStateException("continuation_journal_missing_no_legacy_replay");
        if(!started&&databaseExists)throw new IllegalStateException("continuation_journal_marker_missing");
        String identity;
        JSONObject previous=null;
        if(!started){
            if(present(legacy)){
                byte[] original=readBounded(legacy,MAX_STATE_BYTES);
                String text=new String(original,StandardCharsets.UTF_8);
                previous=new JSONObject(text);identity=sha(text);
            }else{previous=new JSONObject(initial.toString());identity="fresh";}
            validState(previous);
            // Intent precedes creation: a lost post-migration database cannot
            // cause the stale legacy snapshot to be re-imported automatically.
            writeMarker(marker,identity);
        }else identity=new String(readBounded(marker,128),StandardCharsets.UTF_8);
        if(!identity.equals("fresh")&&!identity.matches("[0-9a-f]{64}"))throw new IllegalStateException("continuation_migration_marker_invalid");
        SecretKey key=loadKey(!started);
        SQLiteDatabase db=SQLiteDatabase.openDatabase(location.getPath(),null,
            SQLiteDatabase.OPEN_READWRITE|(!started?SQLiteDatabase.CREATE_IF_NECESSARY:0),
            damaged->{throw new IllegalStateException("continuation_journal_corrupt_preserved");});
        ContinuationJournal result=new ContinuationJournal(db,key);
        try{
            db.execSQL("PRAGMA synchronous=FULL");
            if(!started){
                db.beginTransaction();
                try{
                    createSchema(db);
                    JSONArray history=previous.optJSONArray("history");
                    HashSet<String> seen=new HashSet<>();
                    long sequence=previous.getLong("sequence");
                    if(history!=null&&history.length()>sequence)throw new IllegalStateException("legacy_continuation_sequence");
                    if(history!=null)for(int i=0;i<history.length();i++){
                        String id=history.getString(i);validId(id);
                        if(!seen.add(id))throw new IllegalStateException("legacy_duplicate_checkpoint_identity");
                        result.insert(id,sequence-history.length()+i+1,new JSONObject()
                            .put("checkpoint_id",id).put("legacy_identity_only",true).put("state","historical"));
                    }
                    String last=previous.optString("last_checkpoint","");
                    if(!last.isEmpty()){
                        if(!seen.contains(last)){
                            if(sequence<=0||!seen.isEmpty())throw new IllegalStateException("legacy_last_checkpoint_missing");
                            result.insert(last,sequence,new JSONObject().put("checkpoint_id",last).put("legacy_identity_only",true));
                        }
                        result.updateIdentity(previous);
                    }
                    previous.remove("history");
                    previous.put("legacy_history_complete",sequence==seen.size()||sequence==0);
                    ContentValues migration=new ContentValues();migration.put("singleton",1);
                    result.seal(migration,"migration",new JSONObject().put("legacy_sha256",identity));
                    db.insertOrThrow("migration",null,migration);
                    ContentValues row=new ContentValues();row.put("singleton",1);row.put("revision",1L);
                    result.seal(row,"state/1",previous);db.insertOrThrow("current_state",null,row);
                    db.setTransactionSuccessful();
                }finally{db.endTransaction();}
            }
            try(Cursor c=db.rawQuery("SELECT nonce,payload FROM migration WHERE singleton=1",null)){
                if(!c.moveToFirst()||!identity.equals(result.open("migration",c.getBlob(0),c.getBlob(1)).getString("legacy_sha256")))
                    throw new IllegalStateException("continuation_migration_incomplete");
            }
            result.read();return result;
        }catch(Exception failure){db.close();throw failure;}
    }
    private void seal(ContentValues values,String aad,JSONObject value)throws Exception{
        byte[] plain=value.toString().getBytes(StandardCharsets.UTF_8);
        if(plain.length>MAX_STATE_BYTES)throw new IOException("continuation_record_budget");
        try{
            Cipher c=Cipher.getInstance("AES/GCM/NoPadding");c.init(Cipher.ENCRYPT_MODE,key);
            c.updateAAD(("continuation-v2/"+aad).getBytes(StandardCharsets.UTF_8));
            values.put("nonce",c.getIV());values.put("payload",c.doFinal(plain));
        }finally{Arrays.fill(plain,(byte)0);}
    }
    private JSONObject open(String aad,byte[] nonce,byte[] payload)throws Exception{
        if(nonce==null||nonce.length!=12||payload==null||payload.length<16||payload.length>MAX_STATE_BYTES+16)
            throw new IllegalStateException("continuation_ciphertext_shape");
        Cipher c=Cipher.getInstance("AES/GCM/NoPadding");
        c.init(Cipher.DECRYPT_MODE,key,new GCMParameterSpec(128,nonce));
        c.updateAAD(("continuation-v2/"+aad).getBytes(StandardCharsets.UTF_8));
        byte[] plain=c.doFinal(payload);
        try{return new JSONObject(new String(plain,StandardCharsets.UTF_8));}finally{Arrays.fill(plain,(byte)0);}
    }
    JSONObject read()throws Exception{
        try(Cursor c=db.rawQuery("SELECT revision,nonce,payload FROM current_state WHERE singleton=1",null)){
            if(!c.moveToFirst())throw new IllegalStateException("continuation_current_state_missing");
            long r=c.getLong(0);if(r<=0)throw new IllegalStateException("continuation_revision_invalid");
            JSONObject state=open("state/"+r,c.getBlob(1),c.getBlob(2));validState(state);
            String last=state.optString("last_checkpoint","");
            if(!last.isEmpty()){
                JSONObject identity=find(last);
                if(identity==null||identity.getLong("sequence")!=state.getLong("sequence")||
                    !state.getString("state").equals(identity.optString("state")))
                    throw new IllegalStateException("continuation_state_identity_mismatch");
            }
            revision=r;return state;
        }
    }
    JSONObject find(String id)throws Exception{
        validId(id);
        try(Cursor c=db.rawQuery("SELECT sequence,nonce,payload FROM checkpoint_identity WHERE id=?",new String[]{id})){
            if(!c.moveToFirst())return null;
            long sequence=c.getLong(0);JSONObject value=open("identity/"+id+"/"+sequence,c.getBlob(1),c.getBlob(2));
            if(sequence<=0||!id.equals(value.getString("checkpoint_id"))||value.getLong("sequence")!=sequence)
                throw new IllegalStateException("continuation_identity_mismatch");
            return value;
        }
    }
    private void insert(String id,long sequence,JSONObject value)throws Exception{
        validId(id);if(sequence<=0)throw new IllegalStateException("continuation_sequence_invalid");
        value.put("sequence",sequence);
        ContentValues row=new ContentValues();row.put("id",id);row.put("sequence",sequence);
        seal(row,"identity/"+id+"/"+sequence,value);db.insertOrThrow("checkpoint_identity",null,row);
    }
    private void updateIdentity(JSONObject state)throws Exception{
        String id=state.optString("last_checkpoint","");if(id.isEmpty())return;
        JSONObject value=find(id);
        if(value==null||value.getLong("sequence")!=state.getLong("sequence"))
            throw new IllegalStateException("continuation_checkpoint_unindexed");
        value.put("state",state.getString("state")).put("last_attempt_ms",state.optLong("last_attempt_ms"))
            .put("last_submit_ms",state.optLong("last_submit_ms")).put("response_observed_ms",state.optLong("response_observed_ms"))
            .put("response_receipt",state.optString("response_receipt","")).put("uncertain_send",state.optBoolean("uncertain_send",false));
        ContentValues row=new ContentValues();
        seal(row,"identity/"+id+"/"+value.getLong("sequence"),value);
        if(db.update("checkpoint_identity",row,"id=? AND sequence=?",new String[]{id,Long.toString(value.getLong("sequence"))})!=1)
            throw new IllegalStateException("continuation_identity_changed");
    }
    void save(JSONObject state,String newFingerprint)throws Exception{
        validState(state);
        long next=Math.addExact(revision,1L);
        db.beginTransaction();
        try{
            if(newFingerprint!=null){
                String id=state.getString("last_checkpoint");
                insert(id,state.getLong("sequence"),new JSONObject().put("checkpoint_id",id).put("request_sha256",newFingerprint));
            }
            updateIdentity(state);
            ContentValues row=new ContentValues();row.put("revision",next);seal(row,"state/"+next,state);
            if(db.update("current_state",row,"singleton=1 AND revision=?",new String[]{Long.toString(revision)})!=1)
                throw new IllegalStateException("continuation_current_revision_changed");
            db.setTransactionSuccessful();
        }finally{db.endTransaction();}
        revision=next;
    }
    long count(){
        try(Cursor c=db.rawQuery("SELECT COUNT(*) FROM checkpoint_identity",null)){c.moveToFirst();return c.getLong(0);}
    }
    JSONArray preview()throws Exception{
        // This is a bounded compatibility view, not the identity index.
        JSONArray ids=new JSONArray();
        try(Cursor c=db.rawQuery("SELECT id FROM (SELECT id,sequence FROM checkpoint_identity ORDER BY sequence DESC LIMIT 63) ORDER BY sequence",null)){
            while(c.moveToNext())ids.put(c.getString(0));
        }
        return ids;
    }
}
