package com.asterion.control;

import android.app.Activity;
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
import android.util.AtomicFile;
import android.system.Os;
import android.system.OsConstants;
import org.json.JSONObject;
import java.io.File;
import java.io.FileInputStream;
import java.io.FileOutputStream;
import java.io.InputStream;
import java.io.ByteArrayOutputStream;
import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;
import java.util.Arrays;
import java.util.LinkedHashMap;
import java.util.Map;
import java.util.concurrent.Future;
import java.util.concurrent.ThreadPoolExecutor;
import java.util.concurrent.TimeUnit;
import java.util.concurrent.TimeoutException;
import java.util.concurrent.ExecutionException;

/** Separate owner-consented Nexus channel. A bridge approval identifies the app;
 * Nexus alone grants selected files or one signed-artifact creation. All Binder
 * work belongs on an existing bounded background worker, never the main thread. */
final class NexusLibraryClient {
    interface Progress { void bytes(long complete,long total); }
    private static final Map<String,Session> LIVE=new LinkedHashMap<>();
    private static final java.util.concurrent.ScheduledThreadPoolExecutor EXPIRY=new java.util.concurrent.ScheduledThreadPoolExecutor(1,r->{
        Thread thread=new Thread(r,"Control Nexus scope expiry");thread.setDaemon(true);return thread;
    });
    static {EXPIRY.setRemoveOnCancelPolicy(true);}
    /** A single immutable, unlinked, read-only snapshot per live read scope.
     * It is not an offline grant or a substitute for provider revocation. */
    private static final class VerifiedFile implements AutoCloseable {
        final NexusLibraryProtocol.Item item;
        final ParcelFileDescriptor file;
        VerifiedFile(NexusLibraryProtocol.Item item,ParcelFileDescriptor file){this.item=item;this.file=file;}
        public void close(){try{file.close();}catch(java.io.IOException ignored){}}
    }
    private static final ThreadPoolExecutor CALLS=PartnerDispatchPolicy.executor();
    static {CALLS.setThreadFactory(work->{Thread thread=new Thread(work,"Control scoped Nexus call");thread.setDaemon(true);return thread;});}
    private NexusLibraryClient(){}
    private static byte[] readBounded(InputStream input,int limit)throws Exception{
        ByteArrayOutputStream out=new ByteArrayOutputStream();byte[] buffer=new byte[4096];
        try{int count;while((count=input.read(buffer))!=-1){if(count==0)continue;
            NexusLibraryProtocol.require(count<=limit-out.size(),"Artifact journal too large");out.write(buffer,0,count);}
            return out.toByteArray();}finally{Arrays.fill(buffer,(byte)0);}
    }
    private static void syncDirectory(File directory)throws Exception{
        java.io.FileDescriptor fd=Os.open(directory.getAbsolutePath(),
            OsConstants.O_RDONLY|OsConstants.O_DIRECTORY|OsConstants.O_CLOEXEC|OsConstants.O_NOFOLLOW,0);
        try{Os.fsync(fd);}finally{Os.close(fd);}
    }
    /** A recovered intent is evidence that CREATE must not be replayed. A new
     * owner consent cannot recover a receipt bound to an earlier secret scope. */
    static JSONObject retainedWrite(Context context,JSONObject supplied)throws Exception{
        JSONObject request=NexusLibraryProtocol.writeRequest(supplied);
        File parent=new File(context.getNoBackupFilesDir(),"nexus-library-transactions");
        if(!parent.exists())return null;
        NexusLibraryProtocol.require(parent.isDirectory()&&!java.nio.file.Files.isSymbolicLink(parent.toPath()),"Artifact journal unsafe");
        File target=new File(parent,request.getString("operationId")+".json");
        NexusLibraryProtocol.require(!java.nio.file.Files.isSymbolicLink(target.toPath()),"Artifact journal unsafe");
        if(!target.exists()&&!new File(target+".bak").exists()){
            NexusLibraryProtocol.require(!new File(target+".new").exists(),"Artifact intent interrupted; inspect Nexus before retry");return null;
        }
        try(FileInputStream input=new AtomicFile(target).openRead()){
            byte[] raw=readBounded(input,16*1024);
            try{
                JSONObject prior=new JSONObject(new String(raw,StandardCharsets.UTF_8));
                NexusLibraryProtocol.require("asterion.control.nexus-write/1".equals(prior.getString("schema"))&&
                    NexusLibraryProtocol.sameRequest(prior.getJSONObject("request"),request),"Artifact operation identity changed");
                String state=prior.getString("state");
                NexusLibraryProtocol.require(java.util.Set.of("outcome-unknown","committed").contains(state)&&
                    NexusLibraryProtocol.sha(prior.getString("scopeHash"))&&!prior.getString("authority").isBlank(),"Invalid retained write record");
                JSONObject result=new JSONObject().put("operationId",request.getString("operationId"))
                    .put("state",state).put("dispatchRetrySafe",false).put("receiptRequiresOriginalLiveScope",true);
                if("committed".equals(state)){
                    // Historical verified receipt, not a fresh provider read
                    // or authority to retrieve the committed object.
                    result.put("receipt",NexusLibraryProtocol.receipt(prior.getJSONObject("receipt"),request))
                        .put("historicalReceipt",true).put("receiptRequiresOriginalLiveScope",false)
                        .put("currentExistenceVerified",false);
                }
                return result;
            }finally{Arrays.fill(raw,(byte)0);}
        }
    }
    static final class Pending {
        final String mode,identity;
        Pending(String mode,String identity){this.mode=mode;this.identity=identity;}
        Intent intent(){return new Intent(mode).setComponent(new ComponentName(
            NexusLibraryProtocol.PACKAGE,NexusLibraryProtocol.CONSENT));}
    }
    private static String identity(Context c)throws Exception{
        ProviderInfo provider=c.getPackageManager().resolveContentProvider(NexusLibraryProtocol.AUTHORITY,0);
        NexusLibraryProtocol.require(provider!=null&&provider.exported&&!provider.grantUriPermissions&&
            NexusLibraryProtocol.PACKAGE.equals(provider.packageName),"Nexus scoped Library unavailable");
        ActivityInfo consent=c.getPackageManager().getActivityInfo(
            new ComponentName(NexusLibraryProtocol.PACKAGE,NexusLibraryProtocol.CONSENT),0);
        NexusLibraryProtocol.require(consent.exported&&NexusLibraryProtocol.PACKAGE.equals(consent.packageName),
            "Nexus consent unavailable");
        return AppBridge.approvedExternalIdentity(c,NexusLibraryProtocol.PACKAGE);
    }
    static Pending prepare(Context c,String mode)throws Exception{
        NexusLibraryProtocol.require(NexusLibraryProtocol.READ.equals(mode)||NexusLibraryProtocol.WRITE.equals(mode),
            "Unsupported Library consent");return new Pending(mode,identity(c));
    }
    static Session accept(Context c,Pending pending,int resultCode,Intent data)throws Exception{
        NexusLibraryProtocol.require(pending!=null&&resultCode==Activity.RESULT_OK&&data!=null&&
            pending.identity.equals(identity(c)),"Nexus consent was cancelled or its identity changed");
        JSONObject reply=new JSONObject().put("contract",data.getStringExtra("contract"))
            .put("authority",data.getStringExtra("authority")).put("scope",data.getStringExtra("scope"))
            .put("expires_at_ms",data.getLongExtra("expires_at_ms",-1));
        NexusLibraryProtocol.Grant grant=NexusLibraryProtocol.Grant.accept(reply,pending.mode,
            System.currentTimeMillis(),SystemClock.elapsedRealtime());
        Session session=new Session(c.getApplicationContext(),pending.identity,grant);
        synchronized(LIVE){
            java.util.Iterator<Session> entries=LIVE.values().iterator();
            while(entries.hasNext()){
                Session stale=entries.next();
                if(!stale.timeLive()){entries.remove();stale.retired=true;stale.clearVerified();}
            }
            NexusLibraryProtocol.require(LIVE.size()<32&&!LIVE.containsKey(grant.token()),"Library session capacity");
            LIVE.put(grant.token(),session);
            try{
                session.expiry=EXPIRY.schedule(session::retire,Math.max(0,grant.deadlineElapsed-SystemClock.elapsedRealtime()),TimeUnit.MILLISECONDS);
            }catch(RuntimeException unavailable){
                session.retire();throw unavailable;
            }
        }
        return session;
    }
    private static Session session(Context c,Uri uri)throws Exception{
        NexusLibraryProtocol.require(uri!=null&&"content".equals(uri.getScheme())&&
            NexusLibraryProtocol.AUTHORITY.equals(uri.getAuthority())&&uri.getQuery()==null&&uri.getFragment()==null,
            "Not an admitted Nexus source");
        java.util.List<String> path=uri.getPathSegments();
        NexusLibraryProtocol.require(path.size()==5&&"v1".equals(path.get(0))&&"read".equals(path.get(1))&&
            NexusLibraryProtocol.sha(path.get(2))&&NexusLibraryProtocol.sha(path.get(3))&&NexusLibraryProtocol.sha(path.get(4)),
            "Invalid Nexus source address");
        Session session; synchronized(LIVE){session=LIVE.get(path.get(2));}
        NexusLibraryProtocol.require(session!=null,"The Nexus read consent has ended");
        session.check(null);NexusLibraryProtocol.Item item=session.items.get(path.get(3));
        NexusLibraryProtocol.require(item!=null&&item.revision.equals(path.get(4))&&
            session.grant.readAddress(item).equals(uri.toString()),"Source is outside selected Nexus scope");
        return session;
    }
    static boolean hasLiveRead(Context c,Uri uri){
        try{
            Session selected=session(c,uri);
            NexusLibraryProtocol.Item item=selected.items.get(uri.getPathSegments().get(3));
            return item!=null&&(!"K01".equals(item.type)||selected.verifiedCurrent(item));
        }catch(Exception ended){return false;}
    }
    static JSONObject descriptor(Context c,Uri uri)throws Exception{
        Session session=session(c,uri);return session.items.get(uri.getPathSegments().get(3)).json();
    }
    /** The existing owner selection has already streamed the exact K01 bytes.
     * Probe the original provider again before each native use and return a
     * descriptor of those verified bytes, never a different reopened stream. */
    static ParcelFileDescriptor openCharacter(Context c,Uri uri,CancellationSignal stop)throws Exception{
        if(!NexusLibraryProtocol.AUTHORITY.equals(uri.getAuthority()))
            return c.getContentResolver().openFileDescriptor(uri,"r",stop);
        Session source=session(c,uri);
        NexusLibraryProtocol.Item item=source.items.get(uri.getPathSegments().get(3));
        NexusLibraryProtocol.require(item!=null&&"K01".equals(item.type),"Select a verified Character in Nexus");
        return source.openVerified(item,stop);
    }
    /** Local withdrawal is immediate. Nexus also rechecks its grant during every read. */
    static void retire(Context c,Uri uri){
        try{Session session=session(c,uri);session.retire();}catch(Exception ended){}
    }
    static final class Session {
        private final Context context;
        private final String identity;
        private final NexusLibraryProtocol.Grant grant;
        private volatile boolean retired;
        private volatile java.util.concurrent.ScheduledFuture<?> expiry;
        private final Object verifiedGate=new Object();
        private VerifiedFile verified;
        private void clearVerified(){
            synchronized(verifiedGate){if(verified!=null){verified.close();verified=null;}}
            java.util.concurrent.ScheduledFuture<?> task=expiry;if(task!=null)task.cancel(false);
        }
        private boolean verifiedCurrent(NexusLibraryProtocol.Item item){
            synchronized(verifiedGate){
                return timeLive()&&verified!=null&&verified.item.same(item)&&item.same(items.get(item.id));
            }
        }
        private volatile Map<String,NexusLibraryProtocol.Item> items=Map.of();
        private Session(Context context,String identity,NexusLibraryProtocol.Grant grant){
            this.context=context;this.identity=identity;this.grant=grant;
        }
        private boolean timeLive(){return !retired&&grant.active(System.currentTimeMillis(),SystemClock.elapsedRealtime());}
        private void check(CancellationSignal stop)throws Exception{
            if(stop!=null)stop.throwIfCanceled();
            try{
                if(!timeLive()||!identity.equals(NexusLibraryClient.identity(context))){
                    retire();throw new SecurityException("Nexus scope expired, approval was revoked, or the installed app changed");
                }
            }catch(SecurityException revoked){retire();throw revoked;}
        }
        private Bundle arguments(){Bundle b=new Bundle();b.putString("scope",grant.token());return b;}
        private void dispatchGuard(CancellationSignal stop,boolean closing)throws Exception{
            if(!closing){check(stop);return;}
            if(stop!=null)stop.throwIfCanceled();
            NexusLibraryProtocol.require(grant.active(System.currentTimeMillis(),SystemClock.elapsedRealtime())&&
                identity.equals(NexusLibraryClient.identity(context)),"Nexus close authority ended");
        }
        private Bundle dispatch(String method,Bundle arguments,CancellationSignal stop,boolean closing)throws Exception{
            dispatchGuard(stop,closing);CALLS.purge();
            Future<Bundle> pending=CALLS.submit(()->{
                dispatchGuard(stop,closing);
                Bundle reply=context.getContentResolver().call(Uri.parse("content://"+NexusLibraryProtocol.AUTHORITY),
                    method,null,arguments);
                dispatchGuard(stop,closing);return reply;
            });
            long deadline=System.nanoTime()+TimeUnit.SECONDS.toNanos(
                NexusLibraryProtocol.CREATE.equals(method)||NexusLibraryProtocol.RECEIPT.equals(method)?65:10);
            try{
                for(;;){
                    dispatchGuard(stop,closing);
                    if(System.nanoTime()>=deadline)throw new LibraryFailure("CALL_TIMEOUT");
                    try{return pending.get(250,TimeUnit.MILLISECONDS);}
                    catch(TimeoutException waiting){/* Stop is checked even when Binder cannot be interrupted. */}
                    catch(ExecutionException failed){
                        Throwable cause=failed.getCause();if(cause instanceof Exception)throw (Exception)cause;
                        throw new LibraryFailure("UNREADABLE");
                    }
                }
            }catch(InterruptedException stopped){Thread.currentThread().interrupt();throw stopped;}
            finally{if(!pending.isDone())pending.cancel(true);CALLS.purge();}
        }
        private JSONObject call(String method,Bundle arguments,CancellationSignal stop)throws Exception{
            check(stop);Bundle reply=dispatch(method,arguments,stop,false);
            check(stop);
            if(reply==null||!reply.getBoolean("ok",false)){
                String reason=reply==null?"NO_RESPONSE":reply.getString("reason","UNREADABLE");
                if(java.util.Set.of("REVOKED","EXPIRED","NOT_APPROVED","STALE","OUT_OF_SCOPE","CALLER_DENIED","STATE_UNAVAILABLE").contains(reason))
                    retire();
                throw new LibraryFailure(reason);
            }
            String result=reply.getString("result_json");
            return result==null?new JSONObject():new JSONObject(result);
        }
        Map<String,NexusLibraryProtocol.Item> list(CancellationSignal stop)throws Exception{
            NexusLibraryProtocol.require(NexusLibraryProtocol.READ.equals(grant.mode),"Read consent required");
            Map<String,NexusLibraryProtocol.Item> next=NexusLibraryProtocol.inventory(call(NexusLibraryProtocol.LIST,arguments(),stop));
            check(stop);items=next;
            synchronized(verifiedGate){if(verified!=null&&!verified.item.same(next.get(verified.item.id))){verified.close();verified=null;}}
            return next;
        }
        Uri address(NexusLibraryProtocol.Item item)throws Exception{
            check(null);NexusLibraryProtocol.require(item.same(items.get(item.id)),"Nexus source changed");
            return Uri.parse(grant.readAddress(item));
        }
        void verify(NexusLibraryProtocol.Item item,CancellationSignal stop,Progress progress)throws Exception{
            Uri uri=address(item);check(stop);
            if("K01".equals(item.type)){materialize(item,uri,stop,progress);return;}
            try(ParcelFileDescriptor file=context.getContentResolver().openFileDescriptor(uri,"r",stop)){
                NexusLibraryProtocol.require(file!=null&&file.getStatSize()==item.bytes,"Nexus file size changed");
                // Cancel an already-open proxy read, not only the next loop
                // iteration. No new acquisition follows an uncertain failure.
                if(stop!=null)stop.setOnCancelListener(()->{try{file.close();}catch(Exception ignored){}});
                try(ParcelFileDescriptor.AutoCloseInputStream input=new ParcelFileDescriptor.AutoCloseInputStream(file)){
                    NexusVerifiedStream.verify(input,item.bytes,item.sha256,()->check(stop),progress==null?null:progress::bytes);
                }finally{if(stop!=null)stop.setOnCancelListener(null);}
                check(stop);
                // LIST rechecks exact scope, descriptor revision and parent at
                // the provider after the last byte, before returning a source.
                Map<String,NexusLibraryProtocol.Item> after=list(stop);
                NexusLibraryProtocol.require(item.same(after.get(item.id)),"Nexus source pin changed during verification");
            }catch(SecurityException revoked){retire();throw revoked;}
            catch(java.io.IOException failure){
                if(stop!=null)stop.throwIfCanceled();
                // Distinguish provider revocation from a transient source read
                // error. The original IO failure still denies this read.
                try{list(stop);}catch(Exception unavailable){retire();}
                throw failure;
            }
        }
        /** No original bytes are retained in a file, transferred to another
         * app, interpreted as instructions, or admitted as cognition. */
        String previewOriginal(NexusLibraryProtocol.Item item,CancellationSignal stop,Progress progress)throws Exception{
            NexusLibraryProtocol.require("original".equals(item.type)&&NexusOriginalText.supports(item.mime,item.bytes),
                "Unsupported related original preview");
            Uri uri=address(item);check(stop);
            try(ParcelFileDescriptor file=context.getContentResolver().openFileDescriptor(uri,"r",stop)){
                NexusLibraryProtocol.require(file!=null&&file.getStatSize()==item.bytes,"Nexus original extent changed");
                if(stop!=null)stop.setOnCancelListener(()->{try{file.close();}catch(Exception ignored){}});
                String text;
                try(ParcelFileDescriptor.AutoCloseInputStream input=new ParcelFileDescriptor.AutoCloseInputStream(file)){
                    text=NexusOriginalText.read(input,item.mime,item.bytes,item.sha256,()->check(stop),
                        progress==null?null:progress::bytes);
                }finally{if(stop!=null)stop.setOnCancelListener(null);}
                requireOriginalCurrent(item,stop);
                return text;
            }catch(SecurityException revoked){retire();throw revoked;}
        }
        NativeArtifactRaster previewOriginalImage(NexusLibraryProtocol.Item item,CancellationSignal stop,Progress progress)throws Exception{
            NexusLibraryProtocol.require("original".equals(item.type)&&NexusOriginalImage.supports(item.mime,item.bytes),
                "Unsupported related original image preview");
            Uri uri=address(item);check(stop);
            NativeArtifactRaster raster=null;
            try(ParcelFileDescriptor file=context.getContentResolver().openFileDescriptor(uri,"r",stop)){
                NexusLibraryProtocol.require(file!=null&&file.getStatSize()==item.bytes,"Nexus original extent changed");
                if(stop!=null)stop.setOnCancelListener(()->{try{file.close();}catch(Exception ignored){}});
                try(ParcelFileDescriptor.AutoCloseInputStream input=new ParcelFileDescriptor.AutoCloseInputStream(file)){
                    raster=NexusOriginalImage.read(input,item.bytes,item.sha256,"nexus:"+item.id+":"+item.revision,
                        ()->check(stop),progress==null?null:progress::bytes);
                }finally{if(stop!=null)stop.setOnCancelListener(null);}
                requireOriginalCurrent(item,stop);
                NativeArtifactRaster accepted=raster;raster=null;return accepted;
            }catch(SecurityException revoked){retire();throw revoked;}
            finally{if(raster!=null)raster.close();}
        }
        void requireOriginalCurrent(NexusLibraryProtocol.Item item,CancellationSignal stop)throws Exception{
            check(stop);
            NexusLibraryProtocol.require("original".equals(item.type)&&item.same(list(stop).get(item.id)),
                "Nexus original or parent changed");
            check(stop);
        }
        private void materialize(NexusLibraryProtocol.Item item,Uri uri,CancellationSignal stop,Progress progress)throws Exception{
            // The provider contract retains its full read extent. The local
            // stage requires available private storage; it never silently truncates.
            File dir=context.getCacheDir();
            if(new android.os.StatFs(dir.getPath()).getAvailableBytes()<item.bytes)
                throw new java.io.IOException("Not enough private storage to verify the selected Character");
            File temporary=File.createTempFile("nexus-scope-",".stage",dir);
            ParcelFileDescriptor pinned=null;
            try{
                try(FileOutputStream output=new FileOutputStream(temporary);
                    ParcelFileDescriptor remote=context.getContentResolver().openFileDescriptor(uri,"r",stop)){
                    // Open a separate read-only handle, then unlink before any
                    // private bytes are written. No named cache survives a crash.
                    pinned=ParcelFileDescriptor.open(temporary,ParcelFileDescriptor.MODE_READ_ONLY);
                    Os.unlink(temporary.getAbsolutePath());
                    NexusLibraryProtocol.require(remote!=null&&remote.getStatSize()==item.bytes,"Nexus file size changed");
                    if(stop!=null)stop.setOnCancelListener(()->{try{remote.close();}catch(Exception ignored){}});
                    try(ParcelFileDescriptor.AutoCloseInputStream input=new ParcelFileDescriptor.AutoCloseInputStream(remote)){
                        NexusVerifiedStream.copy(input,output,item.bytes,item.sha256,()->check(stop),progress==null?null:progress::bytes);
                        output.flush();
                    }finally{if(stop!=null)stop.setOnCancelListener(null);}
                }
                check(stop);
                NexusLibraryProtocol.require(pinned.getStatSize()==item.bytes&&item.same(list(stop).get(item.id)),
                    "Nexus source pin changed during verification");
                check(stop);
                synchronized(verifiedGate){
                    if(retired||!timeLive()||!item.same(items.get(item.id))||(stop!=null&&stop.isCanceled()))
                        throw new SecurityException("Nexus source changed or scope ended");
                    if(verified!=null)verified.close();
                    verified=new VerifiedFile(item,pinned);pinned=null;
                }
            }catch(SecurityException revoked){retire();throw revoked;}
            catch(java.io.IOException failure){
                if(stop!=null)stop.throwIfCanceled();
                try{list(stop);}catch(Exception unavailable){retire();}
                throw failure;
            }finally{
                if(pinned!=null)try{pinned.close();}catch(java.io.IOException ignored){}
                if(temporary.exists()&&!temporary.delete())throw new java.io.IOException("Could not remove empty staging name");
            }
        }
        private ParcelFileDescriptor openVerified(NexusLibraryProtocol.Item item,CancellationSignal stop)throws Exception{
            Uri uri=address(item);check(stop);
            NexusLibraryProtocol.require(verifiedCurrent(item),"Verified Character selection ended");
            try(ParcelFileDescriptor probe=context.getContentResolver().openFileDescriptor(uri,"r",stop)){
                NexusLibraryProtocol.require(probe!=null&&probe.getStatSize()==item.bytes,"Nexus source extent changed");
                check(stop);
            }catch(SecurityException revoked){retire();throw revoked;}
            synchronized(verifiedGate){
                if(retired||!timeLive()||!item.same(items.get(item.id))||(stop!=null&&stop.isCanceled())||verified==null||!verified.item.same(item))
                    throw new SecurityException("Verified Character selection ended; select it again in Nexus");
                return ParcelFileDescriptor.dup(verified.file.getFileDescriptor());
            }
        }
        void retire(){retired=true;items=Map.of();synchronized(LIVE){LIVE.remove(grant.token(),this);}clearVerified();}
        void close(CancellationSignal stop)throws Exception{
            // Nexus v1 CLOSE authenticates a read inventory; write scopes are
            // one-use and expire or are revoked in Nexus's own consent manager.
            retire();
            if(stop!=null)stop.throwIfCanceled();
            if(NexusLibraryProtocol.READ.equals(grant.mode)&&
                grant.active(System.currentTimeMillis(),SystemClock.elapsedRealtime())&&
                identity.equals(NexusLibraryClient.identity(context))){
                Bundle result=dispatch(NexusLibraryProtocol.CLOSE,arguments(),stop,true);
                if(result==null||!result.getBoolean("ok",false))throw new LibraryFailure("CLOSE_UNCONFIRMED");
            }
        }
        private AtomicFile journal(JSONObject request)throws Exception{
            File dir=new File(context.getNoBackupFilesDir(),"nexus-library-transactions");
            boolean present=dir.isDirectory();
            NexusLibraryProtocol.require(!java.nio.file.Files.isSymbolicLink(dir.toPath())&&(present||dir.mkdir()),
                "Artifact journal unavailable");
            if(!present)syncDirectory(context.getNoBackupFilesDir());
            File target=new File(dir,request.getString("operationId")+".json");
            NexusLibraryProtocol.require(!java.nio.file.Files.isSymbolicLink(target.toPath()),"Artifact journal unsafe");
            return new AtomicFile(target);
        }
        private void retain(AtomicFile file,JSONObject request,String state,JSONObject receipt)throws Exception{
            JSONObject row=new JSONObject().put("schema","asterion.control.nexus-write/1")
                .put("authority",identity).put("scopeHash",NexusLibraryProtocol.hash(grant.token().getBytes(StandardCharsets.US_ASCII)))
                .put("request",request).put("state",state).put("dispatchRetrySafe",false);
            if(receipt!=null)row.put("receipt",receipt);
            byte[] raw=row.toString().getBytes(StandardCharsets.UTF_8);FileOutputStream stream=null;
            try{
                stream=file.startWrite();stream.write(raw);stream.getFD().sync();file.finishWrite(stream);stream=null;
                try(FileInputStream in=file.openRead()){
                    byte[] persisted=readBounded(in,16*1024);
                    try{NexusLibraryProtocol.require(Arrays.equals(raw,persisted),"Artifact intent did not persist");}
                    finally{Arrays.fill(persisted,(byte)0);}
                }
                // Persist the renamed intent directory entry before any remote
                // CREATE. File fsync/readback alone does not survive power loss.
                syncDirectory(file.getBaseFile().getParentFile());
            }catch(Exception failure){if(stream!=null)file.failWrite(stream);throw failure;}
            finally{Arrays.fill(raw,(byte)0);}
        }
        /** The host supplies an actual private regular signed .asterion file,
         * never raw model text. Nexus verifies the native signature and head. */
        JSONObject create(File source,JSONObject supplied,CancellationSignal stop)throws Exception{
            NexusLibraryProtocol.require(NexusLibraryProtocol.WRITE.equals(grant.mode),"Separate write consent required");
            NexusLibraryProtocol.WriteState transition=new NexusLibraryProtocol.WriteState(supplied);
            JSONObject request=transition.request();check(stop);
            File file=source.getCanonicalFile();
            boolean privateFile=false;
            for(File root:new File[]{context.getFilesDir(),context.getNoBackupFilesDir(),context.getCacheDir()})
                privateFile|=file.toPath().startsWith(root.getCanonicalFile().toPath());
            NexusLibraryProtocol.require(privateFile&&file.equals(source.getAbsoluteFile())&&file.isFile()&&
                !java.nio.file.Files.isSymbolicLink(source.toPath())&&file.length()==request.getLong("bytes"),
                "A private regular signed artifact is required");
            // Read the same opened regular descriptor that will be handed
            // to Nexus. Duplicating it for inspection shares its file offset;
            // reset to zero before Binder dispatch. Nexus still independently
            // verifies every received byte and native signature.
            try(ParcelFileDescriptor descriptor=ParcelFileDescriptor.open(file,ParcelFileDescriptor.MODE_READ_ONLY)){
                NexusLibraryProtocol.require(descriptor.getStatSize()==request.getLong("bytes"),"Artifact extent changed");
                try(ParcelFileDescriptor duplicate=ParcelFileDescriptor.dup(descriptor.getFileDescriptor());
                    ParcelFileDescriptor.AutoCloseInputStream input=new ParcelFileDescriptor.AutoCloseInputStream(duplicate)){
                    NexusVerifiedStream.verify(input,request.getLong("bytes"),request.getString("sha256"),()->check(stop),null);
                }
                Os.lseek(descriptor.getFileDescriptor(),0,OsConstants.SEEK_SET);
                check(stop);
                AtomicFile record=journal(request);
                synchronized(NexusLibraryClient.class){
                    NexusLibraryProtocol.require(!record.getBaseFile().exists()&&!new File(record.getBaseFile()+".bak").exists()&&!new File(record.getBaseFile()+".new").exists(),
                        "Use receipt recovery for the existing artifact operation");
                    transition.begin();retain(record,request,transition.state(),null);
                }
                check(stop);
                Bundle args=arguments();args.putString("request_json",request.toString());args.putParcelable("source",descriptor);
                JSONObject receipt=transition.accept(call(NexusLibraryProtocol.CREATE,args,stop));
                retain(record,request,transition.state(),receipt);return receipt;
            }
            // A timeout, cancellation or transport loss leaves outcome-unknown.
            // Cancel stops local work, not an already committed remote write.
        }
        JSONObject receipt(JSONObject supplied,CancellationSignal stop)throws Exception{
            NexusLibraryProtocol.require(NexusLibraryProtocol.WRITE.equals(grant.mode),"Write receipt scope required");
            JSONObject request=NexusLibraryProtocol.writeRequest(supplied);check(stop);
            AtomicFile record=journal(request);JSONObject prior;
            try(FileInputStream input=record.openRead()){
                byte[] raw=readBounded(input,16*1024);
                try{
                    NexusLibraryProtocol.require(raw.length<=16*1024,"Artifact journal too large");
                    prior=new JSONObject(new String(raw,StandardCharsets.UTF_8));
                }finally{Arrays.fill(raw,(byte)0);}
            }
            NexusLibraryProtocol.require(identity.equals(prior.getString("authority"))&&
                NexusLibraryProtocol.hash(grant.token().getBytes(StandardCharsets.US_ASCII)).equals(prior.getString("scopeHash"))&&
                NexusLibraryProtocol.sameRequest(prior.getJSONObject("request"),request),"Receipt authority or operation changed");
            Bundle args=arguments();args.putString("request_json",request.toString());
            JSONObject receipt=NexusLibraryProtocol.receipt(call(NexusLibraryProtocol.RECEIPT,args,stop),request);
            retain(record,request,"committed",receipt);return receipt;
        }
    }
    static final class LibraryFailure extends java.io.IOException {
        final String reason;
        LibraryFailure(String reason){super("Nexus Library request unavailable");this.reason=reason;}
    }
}
