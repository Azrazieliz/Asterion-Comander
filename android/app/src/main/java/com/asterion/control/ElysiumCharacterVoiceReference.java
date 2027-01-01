package com.asterion.control;

import android.content.Context;
import android.net.Uri;
import android.util.AtomicFile;
import org.json.JSONArray;
import org.json.JSONObject;
import java.io.*;
import java.nio.ByteBuffer;
import java.nio.charset.CodingErrorAction;
import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;
import java.util.*;
import java.util.function.BooleanSupplier;

/** Explicitly retained references to native synthesis artifacts for one exact
 * owner-selected Character presentation. These are not character-speaker
 * identity, accepted acoustic models, raw audio, or new document authority. */
final class ElysiumCharacterVoiceReference {
    private ElysiumCharacterVoiceReference(){}
    record Source(String role,Uri uri,String sha,long bytes){
        Source{if(!Set.of("prosody","calibration","articulation").contains(role)||uri==null||!"content".equals(uri.getScheme())||!sha.matches("[a-f0-9]{64}")||bytes<=0)throw new IllegalArgumentException("Invalid exact voice source");}
        JSONObject json()throws Exception{return new JSONObject().put("role",role).put("uri",uri.toString()).put("sha256",sha).put("utf8Bytes",bytes);}
    }
    private static String key(ElysiumFloatingCharacter.ReviewedPresentation displayed)throws Exception{
        if(displayed==null||!displayed.current().getAsBoolean())throw new SecurityException("character presentation retired");
        return ElysiumVoiceCandidate.digest(new JSONArray().put(displayed.namespace()).put(displayed.identity()).put(displayed.revision()).put(displayed.representation()).put(displayed.form()).toString());
    }
    private static AtomicFile record(Context app,String key){return new AtomicFile(new File(new File(app.getNoBackupFilesDir(),"elysium-character-voice-references"),key+".json"));}
    private static String metadata(AtomicFile record)throws Exception{
        if(!record.getBaseFile().isFile())return null;
        try(InputStream in=record.openRead()){byte[] raw=in.readNBytes(32769);try{return raw.length>32768?null:new String(raw,StandardCharsets.UTF_8);}finally{Arrays.fill(raw,(byte)0);}}
    }
    private static synchronized boolean recordCurrent(Context app,String key,String digest){
        try{String raw=metadata(record(app,key));return raw!=null&&digest.equals(ElysiumVoiceCandidate.digest(raw));}catch(Exception unavailable){return false;}
    }
    private static synchronized void withdrawExact(Context app,String key,String digest){if(recordCurrent(app,key,digest))record(app,key).delete();}
    static boolean exists(Context app,ElysiumFloatingCharacter.ReviewedPresentation selected){try{return record(app,key(selected)).getBaseFile().isFile();}catch(Exception unavailable){return false;}}
    static boolean grantsCurrent(Context app,List<Source> sources){return !sources.isEmpty()&&sources.stream().allMatch(s->ElysiumCharacterKnowledgeReference.hasExistingReadGrant(app,s.uri()));}
    static synchronized void forget(Context app,ElysiumFloatingCharacter.ReviewedPresentation selected){try{record(app,key(selected)).delete();}catch(Exception ignored){}}
    /** One shared metadata-revocation witness; candidate copies hold separate
     * reference counts, never reuse the previous presentation's permission. */
    static final class Lease implements AutoCloseable{
        private final Context app;private final String key,digest;private final List<Source> sources;
        private final android.database.ContentObserver observer;private int holders=1;private volatile boolean invalid,closed;
        Lease(Context context,String key,String digest,List<Source> sources){
            app=context.getApplicationContext();this.key=key;this.digest=digest;this.sources=List.copyOf(sources);
            observer=new android.database.ContentObserver(new android.os.Handler(android.os.Looper.getMainLooper())){@Override public void onChange(boolean self){invalidate();}};
            try{for(Source source:sources)app.getContentResolver().registerContentObserver(source.uri(),false,observer);}
            catch(RuntimeException denied){try{app.getContentResolver().unregisterContentObserver(observer);}catch(RuntimeException ignored){}throw denied;}
        }
        private void invalidate(){if(invalid||closed)return;invalid=true;withdrawExact(app,key,digest);}
        boolean current(){
            if(invalid||closed)return false;
            if(!grantsCurrent(app,sources)||!recordCurrent(app,key,digest)){invalidate();return false;}
            return true;
        }
        boolean matchesSources(List<Source> selected){return sources.equals(selected);}
        boolean matches(ElysiumFloatingCharacter.ReviewedPresentation displayed){try{return key.equals(ElysiumCharacterVoiceReference.key(displayed))&&current();}catch(Exception unavailable){return false;}}
        synchronized Lease retain(){if(!current())throw new SecurityException("saved character voice reference changed");holders++;return this;}
        /** Providers may not emit change callbacks. Reopen exact original
         * bytes before actual synthesis; a stale artifact cannot continue. */
        void verifyBytes()throws Exception{
            if(!current())throw new SecurityException("saved character voice reference revoked");
            for(Source source:sources){
                if(!verify(app,source,()->invalid||closed)){invalidate();throw new SecurityException("saved character voice artifact changed");}
            }
            if(!current())throw new SecurityException("saved character voice reference revoked");
        }
        @Override public synchronized void close(){if(closed)return;if(--holders>0)return;closed=true;try{app.getContentResolver().unregisterContentObserver(observer);}catch(RuntimeException ignored){}}
    }
    private static String hex(byte[] digest){StringBuilder b=new StringBuilder(64);for(byte n:digest)b.append(String.format(Locale.ROOT,"%02x",n&255));return b.toString();}
    private static boolean verify(Context app,Source source,BooleanSupplier stopped)throws Exception{
        if(stopped.getAsBoolean()||!ElysiumCharacterKnowledgeReference.hasExistingReadGrant(app,source.uri()))return false;
        MessageDigest sha=MessageDigest.getInstance("SHA-256");long nread=0;byte[] buffer=new byte[16384];
        try(InputStream in=app.getContentResolver().openInputStream(source.uri())){
            if(in==null)return false;
            for(int n;(n=in.read(buffer))>=0;){if(n==0)continue;if(stopped.getAsBoolean()||(nread+=n)>source.bytes())return false;sha.update(buffer,0,n);}
            return nread==source.bytes()&&source.sha().equals(hex(sha.digest()))&&!stopped.getAsBoolean()&&ElysiumCharacterKnowledgeReference.hasExistingReadGrant(app,source.uri());
        }finally{Arrays.fill(buffer,(byte)0);}
    }
    private static final class Ephemeral extends ByteArrayOutputStream{@Override public void close(){Arrays.fill(buf,(byte)0);reset();}}
    private static String read(Context app,Source source,BooleanSupplier stopped)throws Exception{
        if(stopped.getAsBoolean())return null;if(source.bytes()>Math.min(800_000L,ProjectSourceText.availableHeap()/16))throw new ProjectSourceText.ResourceLimit("original Character voice source exceeds current memory");
        byte[] buffer=new byte[16384];
        try(InputStream in=app.getContentResolver().openInputStream(source.uri());Ephemeral out=new Ephemeral()){
            if(in==null)return null;
            for(int n;(n=in.read(buffer))>=0;){if(n==0)continue;if(stopped.getAsBoolean())return null;if((long)out.size()+n>source.bytes())throw new SecurityException("remembered voice artifact extent changed");out.write(buffer,0,n);}
            byte[] raw=out.toByteArray();try{if(stopped.getAsBoolean())return null;if(raw.length!=source.bytes()||!source.sha().equals(NexusLibraryProtocol.hash(raw)))throw new SecurityException("remembered voice artifact bytes changed");
                return StandardCharsets.UTF_8.newDecoder().onMalformedInput(CodingErrorAction.REPORT).onUnmappableCharacter(CodingErrorAction.REPORT).decode(ByteBuffer.wrap(raw)).toString();
            }finally{Arrays.fill(raw,(byte)0);}
        }finally{Arrays.fill(buffer,(byte)0);}
    }
    static Lease remember(Context app,ElysiumFloatingCharacter.ReviewedPresentation displayed,ElysiumVoiceCandidate candidate,BooleanSupplier stopped)throws Exception{
        String key=key(displayed);List<Source> sources=candidate.originalReferences();
        if(stopped.getAsBoolean()||!candidate.current()||!candidate.exactOriginalReferences()||!grantsCurrent(app,sources)||candidate.characterScope()==null||!key.equals(key(candidate.characterScope())))throw new SecurityException("exact Character voice reference unavailable");
        for(Source source:sources)if(!verify(app,source,stopped))throw new SecurityException("Original voice artifact or existing read grant changed");
        JSONArray artifacts=new JSONArray();for(Source source:sources)artifacts.put(source.json());
        String raw=new JSONObject().put("schema","asterion.control.reviewed-character-voice-reference/1").put("actualCharacterProfilePin",key).put("actualExactOriginalVoiceSources",artifacts)
            .put("actualOwnerExplicitPersistentReferenceSelection",true).put("rawVoiceArtifactRetained",false).put("conversationHistoryRetained",false).put("newReadOrActionAuthorityGranted",false).put("characterVoiceQualified",false).put("productActivationAuthorized",false).toString();
        String digest=ElysiumVoiceCandidate.digest(raw);
        synchronized(ElysiumCharacterVoiceReference.class){
            if(stopped.getAsBoolean()||!key.equals(key(displayed))||!grantsCurrent(app,sources))throw new SecurityException("Character source selection retired");
            AtomicFile ref=record(app,key);File folder=ref.getBaseFile().getParentFile();if(!folder.isDirectory()&&!folder.mkdirs())throw new IOException("Character voice reference directory unavailable");
            byte[] bytes=raw.getBytes(StandardCharsets.UTF_8);if(bytes.length>32768)throw new SecurityException("Character voice metadata extent");
            FileOutputStream stream=ref.startWrite();try{stream.write(bytes);ref.finishWrite(stream);}catch(Exception failed){ref.failWrite(stream);throw failed;}finally{Arrays.fill(bytes,(byte)0);}
        }
        try{return new Lease(app,key,digest,sources);}catch(RuntimeException failed){withdrawExact(app,key,digest);throw failed;}
    }
    static ElysiumVoiceCandidate reopen(Context app,ElysiumFloatingCharacter.ReviewedPresentation displayed,BooleanSupplier stopped)throws Exception{
        if(stopped.getAsBoolean())return null;String key=key(displayed),raw=metadata(record(app,key));if(raw==null)return null;
        String digest=ElysiumVoiceCandidate.digest(raw);JSONObject row;try{row=new JSONObject(raw);}catch(Exception malformed){withdrawExact(app,key,digest);return null;}List<Source> sources=new ArrayList<>();Set<String> roles=new HashSet<>();
        if(!"asterion.control.reviewed-character-voice-reference/1".equals(row.opt("schema"))||!key.equals(row.opt("actualCharacterProfilePin"))||!Boolean.TRUE.equals(row.opt("actualOwnerExplicitPersistentReferenceSelection"))||!Boolean.FALSE.equals(row.opt("rawVoiceArtifactRetained"))||!Boolean.FALSE.equals(row.opt("conversationHistoryRetained"))||!Boolean.FALSE.equals(row.opt("newReadOrActionAuthorityGranted"))||!Boolean.FALSE.equals(row.opt("characterVoiceQualified"))||!Boolean.FALSE.equals(row.opt("productActivationAuthorized"))){withdrawExact(app,key,digest);return null;}
        try{JSONArray parts=row.getJSONArray("actualExactOriginalVoiceSources");for(int i=0;i<parts.length();i++){JSONObject p=parts.getJSONObject(i);Source source=new Source(p.getString("role"),Uri.parse(p.getString("uri")),p.getString("sha256"),p.getLong("utf8Bytes"));if(!roles.add(source.role())){withdrawExact(app,key,digest);return null;}sources.add(source);}}catch(Exception malformed){withdrawExact(app,key,digest);return null;}
        if(!(roles.equals(Set.of("prosody","calibration"))||roles.equals(Set.of("articulation"))||roles.equals(Set.of("prosody","calibration","articulation")))||!grantsCurrent(app,sources)){withdrawExact(app,key,digest);return null;}
        long extent=0;for(Source source:sources)extent=Math.addExact(extent,source.bytes());if(extent>ProjectSourceText.availableHeap()/16)return null;
        BooleanSupplier retire=()->stopped.getAsBoolean()||!recordCurrent(app,key,digest)||!grantsCurrent(app,sources)||!displayed.current().getAsBoolean();
        Map<String,String> acquired=new HashMap<>();try{for(Source source:sources){
            if(retire.getAsBoolean()){if(!grantsCurrent(app,sources))withdrawExact(app,key,digest);return null;}
            // Renew metadata and grant checks between bounded artifacts,
            // not an additional file read for every input buffer.
            String value=read(app,source,()->stopped.getAsBoolean()||!displayed.current().getAsBoolean());if(value==null)return null;
            if(retire.getAsBoolean()){if(!grantsCurrent(app,sources))withdrawExact(app,key,digest);return null;}
            acquired.put(source.role(),value);
        }}catch(SecurityException changed){withdrawExact(app,key,digest);return null;}
        ElysiumVoiceCandidate prosody=null,articulation=null,combined=null,scoped=null;Lease lease=null;
        try{
            if(roles.contains("prosody"))prosody=ElysiumVoiceCandidate.prosody(acquired.get("prosody"),acquired.get("calibration"));
            if(roles.contains("articulation"))articulation=ElysiumVoiceCandidate.articulation(acquired.get("articulation"));
            combined=prosody!=null&&articulation!=null?ElysiumVoiceCandidate.combine(prosody,articulation):prosody!=null?prosody:articulation;
            combined.bindOriginalReferences(sources);if(retire.getAsBoolean())return null;
            scoped=combined.forCharacter(displayed);lease=new Lease(app,key,digest,sources);scoped.attachVoiceReferenceLease(lease);lease=null;
            if(retire.getAsBoolean()||!scoped.current())return null;
            ElysiumVoiceCandidate exact=scoped;scoped=null;return exact;
        }finally{if(lease!=null)lease.close();if(scoped!=null)scoped.close();if(combined!=null&&combined!=prosody&&combined!=articulation)combined.close();if(prosody!=null)prosody.close();if(articulation!=null)articulation.close();}
    }
}
