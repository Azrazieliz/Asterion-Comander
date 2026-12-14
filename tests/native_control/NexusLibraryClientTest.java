package com.asterion.control;

import android.content.Context;
import android.content.Intent;
import android.net.Uri;
import android.os.CancellationSignal;
import org.json.JSONArray;
import org.json.JSONObject;
import java.io.File;
import java.nio.file.Files;

/** Transport doubles are in test_nexus_library_client.py; this is the real client. */
public final class NexusLibraryClientTest {
    static int checks;static final String A="a".repeat(64),B="b".repeat(64),C="c".repeat(64),D="d".repeat(64);
    interface Checked{void run()throws Exception;}
    static void check(boolean value){checks++;if(!value)throw new AssertionError();}
    static void fails(Checked call)throws Exception{checks++;try{call.run();throw new AssertionError("Expected failure");}catch(SecurityException|java.io.IOException|java.util.concurrent.CancellationException expected){}}
    static Intent grant(String token){return new Intent("result").putExtra("scope",token)
        .putExtra("contract",NexusLibraryProtocol.CONTRACT).putExtra("authority",NexusLibraryProtocol.AUTHORITY)
        .putExtra("expires_at_ms",System.currentTimeMillis()+800000);}
    static NexusLibraryClient.Session scope(Context context,String token,boolean write)throws Exception{
        NexusLibraryClient.Pending pending=NexusLibraryClient.prepare(context,write?NexusLibraryProtocol.WRITE:NexusLibraryProtocol.READ);
        return NexusLibraryClient.accept(context,pending,-1,grant(token));
    }
    static JSONObject request(String operation,String digest)throws Exception{return new JSONObject()
        .put("operationId",operation).put("profile","K07").put("namespace","11111111-2222-3333-4444-555555555555")
        .put("revision",A).put("sha256",digest).put("bytes",256);}
    static JSONObject receipt(JSONObject request)throws Exception{return new JSONObject(request.toString())
        .put("contract",NexusLibraryProtocol.CONTRACT).put("state","committed").put("projectId","Research")
        .put("collectionId","nexus-control-v1-"+D).put("itemId",B);}
    public static void main(String[] args)throws Exception{
        Context context=new Context(new File(args[0]));byte[] content=new byte[256];for(int i=0;i<256;i++)content[i]=(byte)i;
        File file=new File(context.getFilesDir(),"development.asterion");Files.write(file.toPath(),content);
        String hash=NexusLibraryProtocol.hash(content);context.resolver.source=file;
        JSONObject pin=new JSONObject().put("itemId",A).put("revision",B).put("type","K01")
            .put("bytes",256).put("sha256",hash).put("mime","application/x-asterion");
        context.resolver.inventory=new JSONObject().put("contract",NexusLibraryProtocol.CONTRACT).put("items",new JSONArray().put(pin));
        NexusLibraryClient.Session read=scope(context,C,false);
        var item=read.list(new CancellationSignal()).get(A);Uri uri=read.address(item);
        check(NexusLibraryClient.hasLiveRead(context,uri));check(NexusLibraryClient.descriptor(context,uri).getString("sha256").equals(hash));
        final long[] progress={0};read.verify(item,new CancellationSignal(),(done,total)->{check(total==256);progress[0]=done;});
        check(progress[0]==256);check(context.resolver.opens==1);
        check(!NexusLibraryClient.hasLiveRead(context,Uri.parse(uri.toString()+"?extra=1")));
        check(!NexusLibraryClient.hasLiveRead(context,Uri.parse(uri.toString().replace("/"+B,"/"+D))));
        AppBridge.approval="changed-build";check(!NexusLibraryClient.hasLiveRead(context,uri));
        AppBridge.approval="owner-approved-nexus-build";check(!NexusLibraryClient.hasLiveRead(context,uri)); // No resurrection.
        read=scope(context,C,false);item=read.list(new CancellationSignal()).get(A);uri=read.address(item);
        context.resolver.failure="REVOKED";final NexusLibraryClient.Session revoked=read;
        fails(()->revoked.list(new CancellationSignal()));check(!NexusLibraryClient.hasLiveRead(context,uri));
        context.resolver.failure=null;
        read=scope(context,C,false);item=read.list(new CancellationSignal()).get(A);uri=read.address(item);
        read.retire();read.close(null);check(context.resolver.closes==1);check(!NexusLibraryClient.hasLiveRead(context,uri));
        read=scope(context,C,false);item=read.list(new CancellationSignal()).get(A);uri=read.address(item);
        final NexusLibraryClient.Session badRead=read;final NexusLibraryProtocol.Item badItem=item;
        Files.write(file.toPath(),new byte[256]);fails(()->badRead.verify(badItem,new CancellationSignal(),null));
        Files.write(file.toPath(),content);read.close(null);
        context.pm.provider.packageName="wrong.package";fails(()->NexusLibraryClient.prepare(context,NexusLibraryProtocol.READ));
        context.pm.provider.packageName=NexusLibraryProtocol.PACKAGE;
        NexusLibraryClient.Session writer=scope(context,C,true);
        JSONObject request=request("01234567-89ab-cdef-0123-456789abcdef",hash);
        context.resolver.receipt=receipt(request);context.resolver.failCreate=true;
        fails(()->writer.create(file,request,new CancellationSignal()));check(context.resolver.creates==1);
        check(android.system.Os.syncs>=2);
        check(NexusLibraryClient.retainedWrite(context,request).getString("state").equals("outcome-unknown"));
        context.resolver.failCreate=false;
        fails(()->writer.create(file,request,new CancellationSignal()));check(context.resolver.creates==1);
        check(writer.receipt(request,new CancellationSignal()).getString("state").equals("committed"));check(context.resolver.receipts==1);
        fails(()->writer.receipt(new JSONObject(request.toString()).put("sha256",A),new CancellationSignal()));
        File journal=new File(context.getNoBackupFilesDir(),"nexus-library-transactions/"+request.getString("operationId")+".json");
        String retained=Files.readString(journal.toPath());check(retained.contains("committed"));check(!retained.contains(C));
        JSONObject historical=NexusLibraryClient.retainedWrite(context,request);check(historical.getBoolean("historicalReceipt"));check(!historical.getBoolean("currentExistenceVerified"));check(historical.getJSONObject("receipt").getString("itemId").equals(B));
        writer.close(null);
        NexusLibraryClient.Session cancelled=scope(context,C,true);
        JSONObject next=request("01234567-89ab-cdef-0123-456789abcdee",hash);context.resolver.receipt=receipt(next);
        CancellationSignal stop=new CancellationSignal();context.resolver.after=stop::cancel;
        fails(()->cancelled.create(file,next,stop));check(context.resolver.creates==2);
        context.resolver.after=()->{};
        fails(()->cancelled.create(file,next,new CancellationSignal()));check(context.resolver.creates==2);
        check(cancelled.receipt(next,new CancellationSignal()).getString("state").equals("committed"));
        cancelled.close(null);
        NexusLibraryClient.Session changedArtifact=scope(context,C,true);
        JSONObject wrong=request("01234567-89ab-cdef-0123-456789abcccd",A);
        fails(()->changedArtifact.create(file,wrong,new CancellationSignal()));check(context.resolver.creates==2);
        check(NexusLibraryClient.retainedWrite(context,wrong)==null);changedArtifact.close(null);
        NexusLibraryClient.Session noDurability=scope(context,C,true);
        JSONObject unsynced=request("01234567-89ab-cdef-0123-456789abcddd",hash);android.system.Os.failSync=true;
        fails(()->noDurability.create(file,unsynced,new CancellationSignal()));check(context.resolver.creates==2);
        android.system.Os.failSync=false;noDurability.close(null);
        NexusLibraryClient.Session stalled=scope(context,C,false);context.resolver.hold=true;
        CancellationSignal interrupted=new CancellationSignal();
        java.util.concurrent.FutureTask<Boolean> waiting=new java.util.concurrent.FutureTask<>(()->{
            try{stalled.list(interrupted);return false;}catch(java.util.concurrent.CancellationException stopped){return true;}});
        Thread caller=new Thread(waiting);caller.start();check(context.resolver.entered.await(2,java.util.concurrent.TimeUnit.SECONDS));
        long start=System.nanoTime();interrupted.cancel();
        check(waiting.get(2,java.util.concurrent.TimeUnit.SECONDS));check(System.nanoTime()-start<2_000_000_000L);
        context.resolver.hold=false;stalled.close(null);
        System.out.println("Nexus scoped client host assertions passed: "+checks);
    }
}
