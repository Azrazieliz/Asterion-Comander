package com.asterion.control;

import android.content.Context;
import android.content.UriPermission;
import android.net.Uri;
import android.util.AtomicFile;
import org.json.JSONArray;
import org.json.JSONObject;
import java.io.ByteArrayOutputStream;
import java.io.File;
import java.io.FileOutputStream;
import java.io.InputStream;
import java.nio.ByteBuffer;
import java.nio.charset.CodingErrorAction;
import java.nio.charset.StandardCharsets;
import java.util.Arrays;
import java.util.function.BooleanSupplier;

/** A separately owner-reviewed reference to character Knowledge, not a
 * character model, another intelligence, or a retained conversation. No
 * source text, audio, image or new Android document permission is stored. */
final class ElysiumCharacterKnowledgeReference {
    private ElysiumCharacterKnowledgeReference(){}
    private static String hash(String text)throws Exception{return NexusLibraryProtocol.hash(text.getBytes(StandardCharsets.UTF_8));}
    private static String profile(ElysiumFloatingCharacter.ReviewedPresentation displayed)throws Exception{
        if(displayed==null)return hash("asterion.elysium.default-character-knowledge/1");
        if(!displayed.current().getAsBoolean())throw new SecurityException("character representation retired");
        return hash(new JSONArray().put(displayed.namespace()).put(displayed.identity()).put(displayed.revision()).put(displayed.representation()).put(displayed.form()).toString());
    }
    private static AtomicFile record(Context app,String profile){return new AtomicFile(new File(new File(app.getNoBackupFilesDir(),"elysium-character-references"),profile+".json"));}
    static boolean hasExistingReadGrant(Context app,Uri uri){
        if(uri==null||!"content".equals(uri.getScheme()))return false;
        try{for(UriPermission permission:app.getContentResolver().getPersistedUriPermissions())if(permission.isReadPermission()&&uri.equals(permission.getUri()))return true;}catch(RuntimeException revoked){}
        return false;
    }
    record Restored(String original,ReferenceLease lease){}
    static final class ReferenceLease implements AutoCloseable {
        final Context app;final String profile,sourceSha;final Uri uri;private volatile boolean changed,closed;private volatile Runnable invalidation;
        private final android.database.ContentObserver observer;
        ReferenceLease(Context app,String profile,String sourceSha,Uri uri){
            this.app=app.getApplicationContext();this.profile=profile;this.sourceSha=sourceSha;this.uri=uri;
            observer=new android.database.ContentObserver(new android.os.Handler(android.os.Looper.getMainLooper())){
                @Override public void onChange(boolean selfChange){invalidate();}
            };
            this.app.getContentResolver().registerContentObserver(uri,false,observer);
        }
        void onInvalidated(Runnable callback){invalidation=callback;if(changed&&!closed&&callback!=null)callback.run();}
        private void invalidate(){if(changed||closed)return;changed=true;withdrawExact(app,profile,sourceSha,uri);Runnable callback=invalidation;if(callback!=null&&!closed)callback.run();}
        boolean current(){if(closed||changed)return false;if(!hasExistingReadGrant(app,uri)||!exactReferenceCurrent(app,profile,sourceSha,uri)){invalidate();return false;}return true;}
        public void close(){if(closed)return;closed=true;invalidation=null;try{app.getContentResolver().unregisterContentObserver(observer);}catch(RuntimeException ignored){}}
    }
    private static JSONObject readMetadata(AtomicFile ref)throws Exception{if(!ref.getBaseFile().isFile())return null;try(InputStream in=ref.openRead()){byte[] raw=in.readNBytes(32769);try{if(raw.length>32768)return null;return new JSONObject(new String(raw,StandardCharsets.UTF_8));}finally{Arrays.fill(raw,(byte)0);}}}
    private static synchronized boolean exactReferenceCurrent(Context app,String profile,String sha,Uri uri){try{JSONObject row=readMetadata(record(app,profile));return row!=null&&profile.equals(row.optString("actualCharacterProfilePin"))&&sha.equals(row.optString("actualOwnerReviewedOriginalSourceSha256"))&&uri.toString().equals(row.optString("actualOwnerReviewedSourceUri"));}catch(Exception unavailable){return false;}}
    private static synchronized void withdrawExact(Context app,String profile,String sha,Uri uri){if(exactReferenceCurrent(app,profile,sha,uri))record(app,profile).delete();}
    static synchronized boolean exists(Context app,ElysiumFloatingCharacter.ReviewedPresentation displayed){
        try{return record(app,profile(displayed)).getBaseFile().isFile();}catch(Exception unavailable){return false;}
    }
    static synchronized ReferenceLease remember(Context app,Uri uri,String original,ElysiumFloatingCharacter.ReviewedPresentation displayed)throws Exception{
        if(original==null||original.isBlank()||!hasExistingReadGrant(app,uri))throw new SecurityException("existing explicitly authorised persistent read grant unavailable");
        String profile=profile(displayed);AtomicFile ref=record(app,profile);File folder=ref.getBaseFile().getParentFile();if(!folder.isDirectory()&&!folder.mkdirs())throw new IllegalStateException("character reference directory unavailable");
        JSONObject body=new JSONObject().put("schema","asterion.control.reviewed-character-knowledge-reference/1").put("actualCharacterProfilePin",profile).put("actualOwnerReviewedSourceUri",uri.toString()).put("actualOwnerReviewedOriginalSourceSha256",hash(original)).put("actualOriginalSourceUtf8Bytes",original.getBytes(StandardCharsets.UTF_8).length).put("actualOwnerExplicitPersistentReferenceSelection",true).put("rawCharacterTextRetained",false).put("conversationHistoryRetained",false).put("newReadOrActionAuthorityGranted",false);
        byte[] bytes=body.toString().getBytes(StandardCharsets.UTF_8);if(bytes.length>32768)throw new SecurityException("character source reference exceeds metadata scope");FileOutputStream stream=ref.startWrite();try{stream.write(bytes);ref.finishWrite(stream);}catch(Exception failed){ref.failWrite(stream);throw failed;}finally{Arrays.fill(bytes,(byte)0);}
        try{return new ReferenceLease(app,profile,hash(original),uri);}catch(RuntimeException unavailable){ref.delete();throw unavailable;}
    }
    static synchronized void forget(Context app,ElysiumFloatingCharacter.ReviewedPresentation displayed){try{record(app,profile(displayed)).delete();}catch(Exception ignored){}}
    /** Reopen exactly the previously reviewed document. Any changed bytes or
     * revoked read permission withdraw the reference, not silently update it.
     * The persisted permission pre-existed this feature and remains owned by
     * the user/Android; forgetting a profile deletes only our own reference. */
    static Restored reopen(Context app,ElysiumFloatingCharacter.ReviewedPresentation displayed,BooleanSupplier current)throws Exception{
        if(!current.getAsBoolean())return null;String profile=profile(displayed);AtomicFile ref=record(app,profile);if(!ref.getBaseFile().isFile())return null;
        JSONObject body;byte[] metadata;try(InputStream in=ref.openRead()){metadata=in.readNBytes(32769);if(metadata.length>32768){Arrays.fill(metadata,(byte)0);ref.delete();return null;}try{body=new JSONObject(new String(metadata,StandardCharsets.UTF_8));}finally{Arrays.fill(metadata,(byte)0);}}
        String sha=body.optString("actualOwnerReviewedOriginalSourceSha256");long expected=body.optLong("actualOriginalSourceUtf8Bytes",-1);Uri uri=Uri.parse(body.optString("actualOwnerReviewedSourceUri"));
        if(!"asterion.control.reviewed-character-knowledge-reference/1".equals(body.optString("schema"))||!profile.equals(body.optString("actualCharacterProfilePin"))||!sha.matches("[a-f0-9]{64}")||expected<=0||!Boolean.TRUE.equals(body.opt("actualOwnerExplicitPersistentReferenceSelection"))||!Boolean.FALSE.equals(body.opt("newReadOrActionAuthorityGranted"))||!Boolean.FALSE.equals(body.opt("rawCharacterTextRetained"))||!Boolean.FALSE.equals(body.opt("conversationHistoryRetained"))||!hasExistingReadGrant(app,uri)){ref.delete();return null;}
        long maximum=Math.min((long)Integer.MAX_VALUE-8,ProjectSourceText.availableHeap()/16);if(expected>maximum||!exactReferenceCurrent(app,profile,sha,uri))return null;
        try(InputStream in=app.getContentResolver().openInputStream(uri);Ephemeral out=new Ephemeral()){
            if(in==null)return null;byte[] buffer=new byte[16384];try{for(int n;(n=in.read(buffer))>=0;){if(n==0)continue;if(!current.getAsBoolean()||!profile.equals(profile(displayed)))return null;if((long)out.size()+n>expected){withdrawExact(app,profile,sha,uri);return null;}out.write(buffer,0,n);}byte[] original=out.toByteArray();try{if(original.length!=expected||!sha.equals(NexusLibraryProtocol.hash(original))){withdrawExact(app,profile,sha,uri);return null;}if(!hasExistingReadGrant(app,uri)){withdrawExact(app,profile,sha,uri);return null;}if(!current.getAsBoolean()||!profile.equals(profile(displayed))||!exactReferenceCurrent(app,profile,sha,uri))return null;String text=StandardCharsets.UTF_8.newDecoder().onMalformedInput(CodingErrorAction.REPORT).onUnmappableCharacter(CodingErrorAction.REPORT).decode(ByteBuffer.wrap(original)).toString();ReferenceLease lease;try{lease=new ReferenceLease(app,profile,sha,uri);}catch(RuntimeException unavailable){withdrawExact(app,profile,sha,uri);return null;}if(!lease.current()){lease.close();return null;}return new Restored(text,lease);}finally{Arrays.fill(original,(byte)0);}}finally{Arrays.fill(buffer,(byte)0);}
        }catch(SecurityException revoked){if(!hasExistingReadGrant(app,uri))withdrawExact(app,profile,sha,uri);return null;}
    }
    private static final class Ephemeral extends ByteArrayOutputStream{public void close(){Arrays.fill(buf,(byte)0);reset();}}
}
