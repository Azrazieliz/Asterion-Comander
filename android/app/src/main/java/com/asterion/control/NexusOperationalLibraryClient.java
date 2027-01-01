package com.asterion.control;
import android.content.ComponentName;
import android.content.Context;
import android.content.Intent;
import android.content.pm.ActivityInfo;
import android.content.pm.ProviderInfo;
import android.net.Uri;
import android.os.Bundle;
import android.os.CancellationSignal;
import android.os.ParcelFileDescriptor;
import android.os.SystemClock;
import org.json.JSONArray;
import org.json.JSONObject;
import java.io.File;
import java.io.FileInputStream;
import java.io.FileOutputStream;
import java.io.IOException;
import java.nio.ByteBuffer;
import java.nio.charset.CodingErrorAction;
import java.nio.charset.StandardCharsets;
import java.util.Map;
import java.util.concurrent.TimeUnit;
import java.util.concurrent.Future;
import java.util.concurrent.TimeoutException;
import java.util.concurrent.ExecutionException;
import java.util.concurrent.ThreadPoolExecutor;
import java.util.concurrent.atomic.AtomicBoolean;

/** Existing Nexus v1 signed application-to-application Library brokering.
 * Owner selection is performed only by Nexus' existing consent Activity.
 * There is no catalog scan, duplicate database, credential, cloud client,
 * arbitrary content URI or automatic publication authority. */
final class NexusOperationalLibraryClient {
    private static final Uri AUTHORITY=Uri.parse("content://"+NexusLibraryProtocol.AUTHORITY);
    private static final ComponentName CONSENT=new ComponentName(NexusLibraryProtocol.PACKAGE,NexusLibraryProtocol.CONSENT);
    private static final ThreadPoolExecutor CALLS=PartnerDispatchPolicy.executor();
    private NexusOperationalLibraryClient(){}
    static String identity(Context c)throws Exception{
        ProviderInfo provider=c.getPackageManager().resolveContentProvider(NexusLibraryProtocol.AUTHORITY,0);
        NexusLibraryProtocol.require(provider!=null&&provider.exported&&!provider.grantUriPermissions&&NexusLibraryProtocol.PACKAGE.equals(provider.packageName),"Actual signed Nexus scoped Library unavailable");
        ActivityInfo consent=c.getPackageManager().getActivityInfo(CONSENT,0);
        NexusLibraryProtocol.require(consent.exported&&NexusLibraryProtocol.PACKAGE.equals(consent.packageName),"Actual Nexus consent Activity unavailable");
        return AppBridge.approvedExternalIdentity(c,NexusLibraryProtocol.PACKAGE);
    }
    static final class Consent{
        private final Context app;private final String signer,mode;private final String brief;private final AtomicBoolean accepted=new AtomicBoolean();
        private final NexusOperationalLibraryProtocol.WriteRequest exactWrite;private final String writeProject;
        Consent(Context app,String mode,String brief)throws Exception{this(app,mode,brief,null,null);}
        Consent(Context app,String mode,String brief,NexusOperationalLibraryProtocol.WriteRequest exactWrite,String writeProject)throws Exception{
            this.app=app.getApplicationContext();this.signer=identity(this.app);this.mode=mode;this.brief=brief;this.exactWrite=exactWrite;this.writeProject=writeProject;
        }
        Intent intent()throws Exception{Intent intent=new Intent(mode).setComponent(CONSENT);if(brief!=null)intent.putExtra("brief_json",brief);
            if(exactWrite!=null)intent.putExtra("write_request_json",exactWrite.json().toString()).putExtra("write_project",writeProject);return intent;}
        private NexusLibraryProtocol.Grant accept(Intent result)throws Exception{
            NexusLibraryProtocol.require(accepted.compareAndSet(false,true)&&result!=null&&result.getData()==null&&result.getClipData()==null&&
                (result.getFlags()&(Intent.FLAG_GRANT_READ_URI_PERMISSION|Intent.FLAG_GRANT_WRITE_URI_PERMISSION))==0,"Exact single Nexus consent result required");
            NexusLibraryProtocol.require(signer.equals(identity(app)),"Nexus installed signer changed");Bundle b=result.getExtras();NexusLibraryProtocol.require(b!=null&&b.keySet().equals(java.util.Set.of("scope","contract","authority","expires_at_ms")),"Unexpected Nexus consent record");
            JSONObject row=new JSONObject().put("scope",b.getString("scope")).put("contract",b.getString("contract")).put("authority",b.getString("authority")).put("expires_at_ms",b.getLong("expires_at_ms"));return NexusLibraryProtocol.Grant.accept(row,System.currentTimeMillis(),SystemClock.elapsedRealtime());
        }
        JSONObject acceptPlan(Intent result)throws Exception{
            NexusLibraryProtocol.require(NexusOperationalLibraryProtocol.REQUEST_ANIMATION.equals(mode)&&accepted.compareAndSet(false,true)&&result!=null&&
                result.getData()==null&&result.getClipData()==null&&signer.equals(identity(app)),"Exact signed Animation plan result required");
            Bundle e=result.getExtras();NexusLibraryProtocol.require(e!=null&&e.keySet().equals(java.util.Set.of("contract","brief","state")),"Unexpected Nexus plan result");
            String hash=NexusSpecialistDelivery.digest(new JSONObject(brief).getJSONObject("body"));
            NexusLibraryProtocol.require(NexusLibraryProtocol.CONTRACT.equals(e.getString("contract"))&&hash.equals(e.getString("brief"))&&"private-plan-retained".equals(e.getString("state")),"Exact private Animation plan not established");
            return new JSONObject().put("contract",e.getString("contract")).put("brief",hash).put("state",e.getString("state"));
        }
        ReadLease acceptRead(Intent result)throws Exception{NexusLibraryProtocol.require(!NexusOperationalLibraryProtocol.REQUEST_WRITE.equals(mode)&&!NexusOperationalLibraryProtocol.REQUEST_ANIMATION.equals(mode),"Write or plan consent is not a read scope");return new ReadLease(app,signer,mode,accept(result));}
        WriteLease acceptWrite(Intent result)throws Exception{NexusLibraryProtocol.require(NexusOperationalLibraryProtocol.REQUEST_WRITE.equals(mode),"Read consent is not a write scope");return new WriteLease(app,signer,accept(result),exactWrite,writeProject); }
    }
    static Consent readConsent(Context app)throws Exception{return new Consent(app,NexusLibraryProtocol.READ,null);}
    static Consent originalConsent(Context app)throws Exception{return new Consent(app,NexusOperationalLibraryProtocol.REQUEST_ORIGINAL,null);}
    static Consent nativeRevisionConsent(Context app)throws Exception{return new Consent(app,NexusOperationalLibraryProtocol.REQUEST_NATIVE,null);}
    static Consent writeConsent(Context app,NexusOperationalLibraryProtocol.WriteRequest request,String project)throws Exception{
        NexusLibraryProtocol.require(request!=null&&project!=null&&project.matches("[A-Za-z0-9][A-Za-z0-9_-]{0,63}"),"Exact owner-selected write required");
        return new Consent(app,NexusOperationalLibraryProtocol.REQUEST_WRITE,null,request,project);
    }
    /** The specialist brief must be an existing owner-authorized exact signed
     * brief supplied by the existing producer. Nexus validates it again. */
    static Consent specialistConsent(Context app,String mode,String exactBrief)throws Exception{
        NexusLibraryProtocol.require(java.util.Set.of(NexusOperationalLibraryProtocol.REQUEST_ASSET,NexusOperationalLibraryProtocol.REQUEST_ANIMATION,NexusOperationalLibraryProtocol.REQUEST_ANIMATION_RESULT).contains(mode)&&exactBrief!=null&&!exactBrief.isBlank(),"Existing exact specialist project brief required");new JSONObject(exactBrief);return new Consent(app,mode,exactBrief);
    }
    private abstract static class Lease implements AutoCloseable{
        final Context app;final String signer;final NexusLibraryProtocol.Grant grant;final AtomicBoolean closed=new AtomicBoolean();
        Lease(Context app,String signer,NexusLibraryProtocol.Grant grant){this.app=app;this.signer=signer;this.grant=grant;}
        void check(CancellationSignal stop)throws Exception{if(closed.get()||stop.isCanceled()||!grant.active(System.currentTimeMillis(),SystemClock.elapsedRealtime())||!signer.equals(identity(app)))throw new SecurityException("Nexus scoped access ended");}
        Bundle args(){Bundle b=new Bundle();b.putString("scope",grant.token);return b;}
        Bundle call(String method,Bundle arguments,CancellationSignal stop,long seconds)throws Exception{
            check(stop);CALLS.purge();Future<Bundle> pending=CALLS.submit(()->{check(stop);Bundle reply=app.getContentResolver().call(AUTHORITY,method,null,arguments);check(stop);return reply;});long deadline=System.nanoTime()+TimeUnit.SECONDS.toNanos(seconds);
            try{for(;;){check(stop);long remaining=deadline-System.nanoTime();if(remaining<=0)throw new IOException("Nexus exact result unavailable");try{return pending.get(Math.min(remaining,TimeUnit.MILLISECONDS.toNanos(250)),TimeUnit.NANOSECONDS);}catch(TimeoutException waiting){}catch(ExecutionException failed){if(failed.getCause() instanceof Exception cause)throw cause;throw new IOException("Nexus scoped call failed");}}}
            finally{if(!pending.isDone())pending.cancel(true);CALLS.purge();}
        }
        JSONObject response(Bundle response)throws Exception{if(response==null||!response.getBoolean("ok",false)){String reason=response==null?"UNAVAILABLE":response.getString("reason", "UNAVAILABLE");if(reason==null||!reason.matches("[A-Z_]{1,48}"))reason="UNAVAILABLE";throw new SecurityException("Nexus scoped result: "+reason);}String json=response.getString("result_json");NexusLibraryProtocol.require(json!=null&&!json.isEmpty()&&json.getBytes(StandardCharsets.UTF_8).length<=64*1024,"Invalid Nexus result extent");return new JSONObject(json);}
    }
    static final class VerifiedSource implements AutoCloseable{
        final NexusOperationalLibraryProtocol.Item item;final File staged;private final AtomicBoolean closed=new AtomicBoolean();
        VerifiedSource(NexusOperationalLibraryProtocol.Item item,File staged){this.item=item;this.staged=staged;}
        File exactFile()throws Exception{if(closed.get()||!staged.isFile())throw new SecurityException("Exact transient Nexus source retired");return staged;}
        JSONObject evidence()throws Exception{return new JSONObject().put("schema","asterion.control.nexus-scoped-source-observation/1").put("sourceRoot","reviewed-nexus:"+item.id+":"+item.revision).put("sourceRevision",item.revision).put("sourceSha256",item.sha).put("sourceItem",item.metadata()).put("actualBytesVerified",true).put("separateRetentionAuthorized",false).put("contentExecutionAuthorized",false).put("externalEffectsAuthorized",false);}
        JSONObject exactText(long admittedBytes)throws Exception{
            NexusLibraryProtocol.require(java.util.Set.of("text/plain","text/markdown","text/csv").contains(item.mime)&&item.bytes<=admittedBytes&&item.bytes<=Integer.MAX_VALUE-1,"Actual text source requires an admitted text extent");
            byte[] bytes;try(FileInputStream in=new FileInputStream(exactFile())){bytes=in.readNBytes((int)item.bytes+1);}NexusLibraryProtocol.require(bytes.length==item.bytes&&NexusLibraryProtocol.hash(bytes).equals(item.sha),"Verified original source bytes changed");String text=StandardCharsets.UTF_8.newDecoder().onMalformedInput(CodingErrorAction.REPORT).onUnmappableCharacter(CodingErrorAction.REPORT).decode(ByteBuffer.wrap(bytes)).toString();java.util.Arrays.fill(bytes,(byte)0);JSONObject receipt=evidence();JSONObject original=new JSONObject().put("sourceRoot",receipt.getString("sourceRoot")).put("sourceRevision",item.revision).put("sourceSha256",item.sha).put("kind","original-nexus-text").put("text",text).put("label","Owner-selected Nexus original");return new JSONObject().put("reviewedSource",original).put("sourceReceipt",receipt);
        }
        @Override public void close(){if(closed.compareAndSet(false,true))staged.delete();}
    }
    /** Direct seekable read of the revocable Nexus proxy. Only requested
     * blocks are fetched; no host file or unverified complete copy exists.
     * Nexus verifies every returned range against the exact admitted digest. */
    static final class ScopedStream implements AutoCloseable{
        final NexusOperationalLibraryProtocol.Item item;
        private final ReadLease lease;private final CancellationSignal stop;private final ParcelFileDescriptor fd;
        private final ParcelFileDescriptor.AutoCloseInputStream input;private boolean closed;
        ScopedStream(ReadLease lease,NexusOperationalLibraryProtocol.Item item,ParcelFileDescriptor fd,CancellationSignal stop)throws Exception{
            this.lease=lease;this.item=item;this.stop=stop;this.fd=fd;this.input=new ParcelFileDescriptor.AutoCloseInputStream(fd);
        }
        private void check()throws Exception{if(closed)throw new IOException("Nexus scoped stream closed");lease.check(stop);}
        synchronized byte[] range(long offset,int extent)throws Exception{
            check();NexusLibraryProtocol.require(offset>=0&&extent>0&&extent<=256*1024&&offset<=item.bytes-extent,"Exact bounded Nexus range required");
            // FileInputStream's seekable channel is backed by the Android
            // revocable proxy descriptor, not a local copied original.
            try{android.system.Os.lseek(fd.getFileDescriptor(),offset,android.system.OsConstants.SEEK_SET);byte[] bytes=input.readNBytes(extent);if(bytes.length!=extent)throw new IOException("Nexus exact range truncated");check();return bytes;}
            catch(Exception unavailable){close();throw unavailable;}
        }
        synchronized long verifyTo(java.io.OutputStream target)throws Exception{
            check();try{android.system.Os.lseek(fd.getFileDescriptor(),0,android.system.OsConstants.SEEK_SET);long count=NexusVerifiedStream.copy(input,target,item.bytes,item.sha,()->check());lease.requireCurrent(stop);check();return count;}
            catch(Exception unavailable){close();throw unavailable;}
        }
        @Override public synchronized void close(){if(!closed){closed=true;try{input.close();}catch(IOException ignored){}}}
    }
    static final class ReadLease extends Lease{
        final String mode;private Map<String,NexusOperationalLibraryProtocol.Item> pinned;
        ReadLease(Context app,String signer,String mode,NexusLibraryProtocol.Grant grant){super(app,signer,grant);this.mode=mode;}
        synchronized Map<String,NexusOperationalLibraryProtocol.Item> list(CancellationSignal stop)throws Exception{
            Map<String,NexusOperationalLibraryProtocol.Item> actual=NexusOperationalLibraryProtocol.inventory(response(call(NexusLibraryProtocol.LIST,args(),stop,3)),mode);check(stop);
            if(pinned==null)pinned=actual;else{NexusLibraryProtocol.require(pinned.size()==actual.size(),"Nexus selected item set changed");for(var e:pinned.entrySet())NexusLibraryProtocol.require(e.getValue().same(actual.get(e.getKey())),"Exact Nexus selected source changed");}return pinned;
        }
        boolean current(CancellationSignal stop){try{check(stop);return true;}catch(Exception ended){return false;}}
        void requireCurrent(CancellationSignal stop)throws Exception{list(stop);check(stop);}
        JSONArray metadata(CancellationSignal stop)throws Exception{JSONArray rows=new JSONArray();for(var item:list(stop).values())rows.put(item.metadata());return rows;}
        ScopedStream openStream(String id,String revision,CancellationSignal stop)throws Exception{
            NexusOperationalLibraryProtocol.Item item=list(stop).get(id);NexusLibraryProtocol.require(item!=null&&item.revision.equals(revision),"Nexus item is not in exact selected scope");check(stop);
            Uri uri=Uri.parse("content://"+NexusLibraryProtocol.AUTHORITY+"/v1/read/"+grant.token+"/"+item.id+"/"+item.revision);
            ParcelFileDescriptor remote=app.getContentResolver().openFileDescriptor(uri,"r",stop);if(remote==null)throw new IOException("Nexus file unavailable");
            try{check(stop);return new ScopedStream(this,item,remote,stop);}catch(Exception failed){remote.close();throw failed;}
        }
        VerifiedSource read(String id,String revision,CancellationSignal stop)throws Exception{
            NexusOperationalLibraryProtocol.Item item=list(stop).get(id);NexusLibraryProtocol.require(item!=null&&item.revision.equals(revision),"Nexus item is not in exact selected scope");check(stop);
            File stage=File.createTempFile("nexus-operational-",".stage",app.getCacheDir());boolean success=false;
            try{long usable=app.getCacheDir().getUsableSpace(),reserve=Math.max(64L*1024*1024,usable/20);
                NexusLibraryProtocol.require(item.bytes<=Math.max(0,usable-reserve),"Transient exact source staging unavailable; scoped range access remains available");
                try(ScopedStream stream=openStream(id,revision,stop);FileOutputStream write=new FileOutputStream(stage)){
                    stream.verifyTo(write);write.getFD().sync();}
                NexusLibraryProtocol.require(item.same(list(stop).get(id)),"Nexus source changed after read");check(stop);success=true;return new VerifiedSource(item,stage);
            }finally{if(!success)stage.delete();}
        }
        @Override public void close(){if(!closed.compareAndSet(false,true))return;try{CALLS.execute(()->{try{if(grant.active(System.currentTimeMillis(),SystemClock.elapsedRealtime())&&signer.equals(identity(app)))app.getContentResolver().call(AUTHORITY,NexusLibraryProtocol.CLOSE,null,args());}catch(Exception ignored){/* scope expiry remains provider-owned */}});}catch(RuntimeException unavailable){}}
    }
    private static final String PENDING_WRITE="nexus-authorized-write-receipts";
    private static final java.util.Set<String> ACTIVE_WRITES=java.util.concurrent.ConcurrentHashMap.newKeySet();
    private static final AtomicBoolean RECOVERING=new AtomicBoolean();
    private static final java.util.concurrent.ExecutorService RECOVERY=java.util.concurrent.Executors.newSingleThreadExecutor(r->{Thread t=new Thread(r,"Nexus receipt recovery");t.setDaemon(true);return t;});
    private static android.content.SharedPreferences writeJournal(Context app){return app.getSharedPreferences(PENDING_WRITE,Context.MODE_PRIVATE);}
    private static void retirePending(Context app,String id){writeJournal(app).edit().remove(id).commit();}
    private static android.content.SharedPreferences receiptState(Context app){return app.getSharedPreferences("nexus-knowledge-receipt-state",Context.MODE_PRIVATE);}
    static String latestRecoveryStatus(Context app){return receiptState(app).getString("status","");}
    private static void rememberStatus(Context app,String status){receiptState(app).edit().putString("status",status).commit();}
    private static void recordVerified(Context app,JSONObject receipt)throws Exception{
        String status="Nexus verified the Knowledge publication · project "+receipt.getString("projectId")+" · revision "+receipt.getString("revision").substring(0,12)+".";
        NexusLibraryProtocol.require(receiptState(app).edit().putString("status",status).putString("exactReceipt",receipt.toString()).commit(),"Could not durably retain the verified Knowledge receipt");
    }

    /** Recover only an already admitted exact write, with its original
     * provider token and request, no source path and no new CREATE. The token
     * remains private in non-backed-up Control app preferences only until
     * receipt verification or grant expiry. */
    static String recoverPending(Context context,CancellationSignal stop)throws Exception{
        Context app=context.getApplicationContext();var journal=writeJournal(app);String result="";
        for(var entry:journal.getAll().entrySet()){
            if(ACTIVE_WRITES.contains(entry.getKey())||!(entry.getValue() instanceof String raw))continue;
            JSONObject row=new JSONObject(raw);long expires=row.getLong("expires");long now=System.currentTimeMillis();
            if(now>=expires||now<row.getLong("issued")){
                retirePending(app,entry.getKey());result="A Nexus Knowledge write's receipt grant expired before verification; inspect its original collection before any new publication.";continue;
            }
            String signer=row.getString("signer");if(!signer.equals(identity(app))){result="The original Nexus Knowledge receipt authority changed. No write was replayed.";continue;}
            var request=NexusOperationalLibraryProtocol.WriteRequest.parse(row.getJSONObject("request"));
            NexusLibraryProtocol.require(request.operationId.equals(entry.getKey()),"Exact Knowledge receipt journal identity changed");
            var grant=NexusLibraryProtocol.Grant.accept(new JSONObject().put("contract",NexusLibraryProtocol.CONTRACT).put("authority",NexusLibraryProtocol.AUTHORITY)
                .put("scope",row.getString("scope")).put("expires_at_ms",expires),now,SystemClock.elapsedRealtime());
            try(WriteLease lease=new WriteLease(app,signer,grant,request,row.getString("project"))){
                // The recovered object is receipt-only, even if a programming
                // error later tries to call create() with a different file.
                lease.attempted.set(true);JSONObject receipt=lease.receipt(stop);
                return "Nexus verified the previously submitted Knowledge publication · project "+receipt.getString("projectId")+" · revision "+receipt.getString("revision").substring(0,12)+".";
            }catch(Exception unavailable){result="A Nexus Knowledge publication is awaiting its exact receipt. No new write will be attempted.";}
        }
        return result;
    }
    static void recoverPendingAsync(Context context,java.util.function.Consumer<String> result){
        Context app=context.getApplicationContext();if(writeJournal(app).getAll().isEmpty()||!RECOVERING.compareAndSet(false,true))return;
        RECOVERY.execute(()->{try{String observed=recoverPending(app,new CancellationSignal());if(!observed.isBlank()){rememberStatus(app,observed);result.accept(observed);}}catch(Exception unavailable){/* exact pending receipt remains durable */}finally{RECOVERING.set(false);}});
    }
    static final class WriteLease extends Lease{
        private final AtomicBoolean attempted=new AtomicBoolean();private final NexusOperationalLibraryProtocol.WriteRequest exact;private final String project;
        WriteLease(Context app,String signer,NexusLibraryProtocol.Grant grant,NexusOperationalLibraryProtocol.WriteRequest exact,String project){super(app,signer,grant);this.exact=exact;this.project=project;}
        private long remainingSeconds(){return Math.max(1,(grant.deadlineElapsed-SystemClock.elapsedRealtime()+999)/1000);}
        JSONObject create(File signedNativeKnowledge,NexusOperationalLibraryProtocol.WriteRequest request,String ownerProject,CancellationSignal stop)throws Exception{
            check(stop);NexusLibraryProtocol.require(exact!=null&&exact.same(request)&&project!=null&&project.equals(ownerProject)&&ownerProject.matches("[A-Za-z0-9][A-Za-z0-9_-]{0,63}")&&attempted.compareAndSet(false,true),"Single exact owner-approved Nexus Knowledge create required");
            File canonical=signedNativeKnowledge.getCanonicalFile();NexusLibraryProtocol.require(canonical.equals(signedNativeKnowledge)&&canonical.isFile()&&(canonical.toPath().startsWith(app.getFilesDir().getCanonicalFile().toPath())||canonical.toPath().startsWith(app.getCacheDir().getCanonicalFile().toPath())),"Exact private host-owned signed Knowledge source required");
            try(FileInputStream input=new FileInputStream(canonical)){NexusVerifiedStream.verify(input,request.bytes,request.sha,()->check(stop));}
            NexusLibraryProtocol.require(ACTIVE_WRITES.add(request.operationId),"Exact Knowledge write already in progress");
            try(ParcelFileDescriptor source=ParcelFileDescriptor.open(canonical,ParcelFileDescriptor.MODE_READ_ONLY)){
                // This is the only persistence of the temporary bearer and the
                // exact status-only request. No source path, trust key or media.
                JSONObject pending=new JSONObject().put("scope",grant.token).put("expires",grant.expiresAt).put("issued",grant.issuedAt)
                    .put("signer",signer).put("project",project).put("request",request.json());
                NexusLibraryProtocol.require(writeJournal(app).edit().putString(request.operationId,pending.toString()).commit(),"Cannot retain exact Knowledge receipt recovery");
                Bundle b=args();b.putString("request_json",request.json().toString());b.putParcelable("source",source);
                try{JSONObject receipt=request.verifyReceipt(response(call(NexusOperationalLibraryProtocol.CREATE,b,stop,remainingSeconds())),ownerProject);recordVerified(app,receipt);retirePending(app,request.operationId);return receipt;}
                catch(Exception uncertain){check(stop);return receipt(stop); /* NEVER replay a create. */}
            }finally{ACTIVE_WRITES.remove(request.operationId);}
        }
        JSONObject receipt(CancellationSignal stop)throws Exception{check(stop);NexusLibraryProtocol.require(attempted.get()&&exact!=null&&project!=null,"No exact prior Nexus create request");Bundle b=args();b.putString("request_json",exact.json().toString());JSONObject receipt=exact.verifyReceipt(response(call(NexusOperationalLibraryProtocol.RECEIPT,b,stop,remainingSeconds())),project);recordVerified(app,receipt);retirePending(app,exact.operationId);return receipt;}
        @Override public void close(){closed.set(true);/* v1 CLOSE is read-only; Nexus owner UI/expiry governs writes. */}
    }
}
