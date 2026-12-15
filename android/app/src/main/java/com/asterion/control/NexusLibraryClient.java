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
import org.json.JSONObject;
import java.io.IOException;
import java.util.Set;
import java.util.concurrent.ExecutionException;
import java.util.concurrent.Future;
import java.util.concurrent.RejectedExecutionException;
import java.util.concurrent.ThreadPoolExecutor;
import java.util.concurrent.TimeUnit;
import java.util.concurrent.TimeoutException;
import java.util.concurrent.atomic.AtomicBoolean;

/** C59's separate Nexus Library channel, restricted here to the owner-consented
 * K01 read path. No catalog grant, credentials, transfer fallback, or write call. */
final class NexusLibraryClient {
    private static final ThreadPoolExecutor CALLS=PartnerDispatchPolicy.executor();
    static {CALLS.setThreadFactory(work->{
        Thread thread=new Thread(work,"Control scoped Nexus call");thread.setDaemon(true);return thread;
    });}
    private static final ComponentName CONSENT=new ComponentName(NexusLibraryProtocol.PACKAGE,NexusLibraryProtocol.CONSENT);
    private NexusLibraryClient(){}

    private static String identity(Context c)throws Exception{
        ProviderInfo provider=c.getPackageManager().resolveContentProvider(NexusLibraryProtocol.AUTHORITY,0);
        NexusLibraryProtocol.require(provider!=null&&provider.exported&&!provider.grantUriPermissions&&
            NexusLibraryProtocol.PACKAGE.equals(provider.packageName),"Nexus scoped Library unavailable");
        ActivityInfo consent=c.getPackageManager().getActivityInfo(CONSENT,0);
        NexusLibraryProtocol.require(consent.exported&&NexusLibraryProtocol.PACKAGE.equals(consent.packageName),
            "Nexus consent unavailable");
        return AppBridge.approvedExternalIdentity(c,NexusLibraryProtocol.PACKAGE);
    }
    static ElysiumCharacterPicker.LibraryRequest prepare(Context owner)throws Exception{
        Context app=owner.getApplicationContext();
        String expected=identity(app);
        return new ElysiumCharacterPicker.LibraryRequest(){
            public Intent intent(){return new Intent(NexusLibraryProtocol.READ).setComponent(CONSENT);}
            public ElysiumCharacterPicker.LibrarySource accept(Intent result)throws Exception{
                NexusLibraryProtocol.require(result!=null&&result.getData()==null&&result.getClipData()==null&&
                    result.getExtras()!=null&&result.getExtras().keySet().equals(Set.of("contract","authority","scope","expires_at_ms"))&&
                    expected.equals(identity(app)),"Nexus access was not approved or changed");
                JSONObject values=new JSONObject().put("contract",result.getStringExtra("contract"))
                    .put("authority",result.getStringExtra("authority")).put("scope",result.getStringExtra("scope"))
                    .put("expires_at_ms",result.getLongExtra("expires_at_ms",-1));
                return new ReadLease(app,expected,NexusLibraryProtocol.Grant.accept(values,
                    System.currentTimeMillis(),SystemClock.elapsedRealtime()));
            }
        };
    }

    private static final class ReadLease implements ElysiumCharacterPicker.LibrarySource {
        private final Context context;
        private final String expected;
        private final NexusLibraryProtocol.Grant grant;
        private final AtomicBoolean retired=new AtomicBoolean();
        private final AtomicBoolean terminal=new AtomicBoolean();
        private volatile NexusLibraryProtocol.Item selected;
        ReadLease(Context context,String expected,NexusLibraryProtocol.Grant grant){
            this.context=context;this.expected=expected;this.grant=grant;
        }
        private boolean authorityCurrent(){
            try{return grant.active(System.currentTimeMillis(),SystemClock.elapsedRealtime())&&
                expected.equals(identity(context));}
            catch(Exception unavailable){return false;}
        }
        public boolean current(){return !retired.get()&&!terminal.get()&&authorityCurrent();}
        private void check(CancellationSignal stop,boolean closing)throws IOException{
            if(stop!=null)stop.throwIfCanceled();
            if(!(closing?authorityCurrent():current()))throw ended();
        }
        private ElysiumCharacterPicker.LibraryFailure ended(){
            terminal.set(true);
            return new ElysiumCharacterPicker.LibraryFailure("Nexus access ended. Select the Character again.");
        }
        private Bundle arguments(){Bundle values=new Bundle();values.putString("scope",grant.token);return values;}
        private Bundle observe(CancellationSignal stop)throws Exception{
            check(stop,false);CALLS.purge();
            Future<Bundle> pending=CALLS.submit(()->{
                check(stop,false);
                Bundle reply=context.getContentResolver().call(Uri.parse("content://"+NexusLibraryProtocol.AUTHORITY),
                    NexusLibraryProtocol.LIST,null,arguments());
                check(stop,false);
                return reply;
            });
            long deadline=System.nanoTime()+TimeUnit.SECONDS.toNanos(3);
            try{
                for(;;){
                    check(stop,false);
                    long remaining=deadline-System.nanoTime();
                    if(remaining<=0)throw new IOException("Nexus read confirmation unavailable");
                    try{
                        Bundle reply=pending.get(Math.min(remaining,TimeUnit.MILLISECONDS.toNanos(250)),TimeUnit.NANOSECONDS);
                        check(stop,false);return reply;
                    }catch(TimeoutException waiting){/* Keep cancellation live while Binder is pending. */}
                    catch(ExecutionException failed){
                        if(failed.getCause() instanceof Exception cause)throw cause;
                        throw new IOException("Nexus read confirmation unavailable");
                    }
                }
            }catch(InterruptedException stopped){Thread.currentThread().interrupt();throw stopped;}
            finally{if(!pending.isDone())pending.cancel(true);CALLS.purge();}
        }
        private NexusLibraryProtocol.Item resolve(CancellationSignal stop)throws Exception{
            final Bundle reply;
            try{reply=observe(stop);}
            catch(SecurityException refused){throw ended();}
            if(reply==null||!reply.getBoolean("ok",false))
                throw refused(reply==null?"":reply.getString("reason",""));
            String json=reply.getString("result_json","");
            NexusLibraryProtocol.require(!json.isEmpty()&&json.length()<=64*1024&&
                json.getBytes(java.nio.charset.StandardCharsets.UTF_8).length<=64*1024,
                "Invalid scoped inventory");
            NexusLibraryProtocol.Item observed=NexusLibraryProtocol.selection(new JSONObject(json));
            check(stop,false);
            NexusLibraryProtocol.Item pinned=selected;
            if(pinned==null){
                synchronized(this){if(selected==null)selected=observed;pinned=selected;}
            }
            if(!pinned.same(observed))throw refused("STALE");
            return pinned;
        }
        public ParcelFileDescriptor open(CancellationSignal stop)throws Exception{
            NexusLibraryProtocol.Item item=resolve(stop);
            Uri uri=Uri.parse(grant.readAddress(item));
            ParcelFileDescriptor file=null;
            boolean usable=false;
            try{
                file=context.getContentResolver().openFileDescriptor(uri,"r",stop);
                check(stop,false);
                if(file==null||file.getStatSize()!=item.bytes)throw new IOException("Nexus extent changed");
                // Verify the exact descriptor that will go to native code. Use
                // a duplicate only to scope Java's read lifetime, never reopen
                // a different source between hashing and rendering.
                try(ParcelFileDescriptor.AutoCloseInputStream bytes=new ParcelFileDescriptor.AutoCloseInputStream(
                    ParcelFileDescriptor.dup(file.getFileDescriptor()))){
                    try{
                        NexusVerifiedStream.verify(bytes,item.bytes,item.sha256,()->{
                            stop.throwIfCanceled();
                            if(terminal.get()||retired.get()||!grant.active(System.currentTimeMillis(),SystemClock.elapsedRealtime()))
                                throw ended();
                        });
                    }catch(SecurityException mismatch){
                        terminal.set(true);
                        throw new ElysiumCharacterPicker.LibraryFailure("The Nexus file did not match the approved bytes. No Character was opened.");
                    }
                }
                check(stop,false);
                resolve(stop); // Check the grant after the last byte, before native code sees it.
                android.system.Os.lseek(file.getFileDescriptor(),0,android.system.OsConstants.SEEK_SET);
                usable=true;return file;
            }catch(ElysiumCharacterPicker.LibraryFailure refused){throw refused;}
            catch(SecurityException denied){throw ended();}
            catch(IOException unreadable){
                // Only a new authoritative denial, not an IO failure, proves
                // expiry, revocation or loss of the selected scope.
                try{resolve(stop);}
                catch(ElysiumCharacterPicker.LibraryFailure refusal){throw refusal;}
                catch(Exception unavailable){stop.throwIfCanceled();}
                throw new ElysiumCharacterPicker.LibraryFailure("The selected Nexus file is unreadable. No Character was opened.");
            }finally{if(!usable&&file!=null)try{file.close();}catch(IOException ignored){}}
        }
        public String revision(){return selected==null?"":selected.revision;}
        public void confirm(CancellationSignal stop)throws Exception{resolve(stop);}
        private ElysiumCharacterPicker.LibraryFailure refused(String reason){
            return switch(reason){
                case "REVOKED","EXPIRED","NOT_APPROVED","CALLER_DENIED"->ended();
                case "OUT_OF_SCOPE","STALE"->{
                    terminal.set(true);
                    yield new ElysiumCharacterPicker.LibraryFailure("The requested Character revision is no longer in scope. Select it again.");
                }
                default->new ElysiumCharacterPicker.LibraryFailure("Nexus could not verify the selected Character. No Character was opened.");
            };
        }
        public void close(){
            if(!retired.compareAndSet(false,true))return;
            CALLS.purge();
            try{CALLS.execute(()->{
                try{
                    check(null,true);
                    context.getContentResolver().call(Uri.parse("content://"+NexusLibraryProtocol.AUTHORITY),
                        NexusLibraryProtocol.CLOSE,null,arguments());
                }catch(Exception ended){/* Already unusable locally. Unconfirmed close never reopens the scope. */}
            });}catch(RejectedExecutionException busy){/* The scoped grant also expires at Nexus. */}
        }
    }
}
