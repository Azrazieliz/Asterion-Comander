package com.asterion.control;

import android.app.Activity;
import android.content.Context;
import android.content.Intent;
import android.net.Uri;
import android.os.Bundle;
import android.os.CancellationSignal;
import android.view.View;
import android.view.ViewGroup;
import android.widget.Button;
import android.widget.TextView;
import org.json.JSONArray;
import org.json.JSONObject;
import java.io.File;
import java.lang.reflect.Field;
import java.nio.file.Files;
import java.util.ArrayList;
import java.util.Collections;
import java.util.IdentityHashMap;
import java.util.List;
import java.util.Map;
import java.util.Set;
import java.util.concurrent.CountDownLatch;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.TimeUnit;
import java.util.concurrent.atomic.AtomicBoolean;

/** Real Activity + Client, with deterministic host UI/transport scheduling.
 * These tests do not represent Android lifecycle or native-signature acceptance. */
public final class NexusLibraryActivityTest {
    private static int assertions;
    private static final String ITEM="1".repeat(64),REVISION="2".repeat(64);
    private static void check(boolean value,String reason){assertions++;if(!value)throw new AssertionError(reason);}
    private static Object field(Object owner,String name)throws Exception{Field value=owner.getClass().getDeclaredField(name);value.setAccessible(true);return value.get(owner);}
    private static Object state(NexusLibraryActivity screen)throws Exception{return field(screen,"state");}
    private static ExecutorService worker(NexusLibraryActivity screen)throws Exception{return (ExecutorService)field(state(screen),"worker");}
    private static void settled(NexusLibraryActivity screen)throws Exception{worker(screen).submit(()->{}).get(4,TimeUnit.SECONDS);}
    private static boolean retainedToken(String token)throws Exception{
        Field member=NexusLibraryClient.class.getDeclaredField("LIVE");member.setAccessible(true);Map<?,?> live=(Map<?,?>)member.get(null);
        synchronized(live){return live.containsKey(token);}
    }
    private static String token(int number){return String.format("%064x",number);}
    private static Intent grant(String token){return new Intent("owner-result").putExtra("scope",token)
        .putExtra("contract",NexusLibraryProtocol.CONTRACT).putExtra("authority",NexusLibraryProtocol.AUTHORITY)
        .putExtra("expires_at_ms",System.currentTimeMillis()+800000);}
    private static void walk(View view,List<View> out){out.add(view);if(view instanceof ViewGroup){for(View child:((ViewGroup)view).children)walk(child,out);}}
    private static Button button(NexusLibraryActivity screen,String prefix){
        List<View> views=new ArrayList<>();walk(screen.content,views);
        for(View view:views)if(view instanceof Button&&((Button)view).getText().toString().startsWith(prefix))return (Button)view;
        return null;
    }
    private static void click(NexusLibraryActivity screen,String prefix){Button selected=button(screen,prefix);check(selected!=null,"Missing owner action: "+prefix);check(selected.performClick(),"Owner action unavailable: "+prefix);}
    private static boolean textContains(NexusLibraryActivity screen,String fragment){List<View> views=new ArrayList<>();walk(screen.content,views);
        return views.stream().anyMatch(v->v instanceof TextView&&((TextView)v).getText().toString().contains(fragment));}
    private static final class Gate implements Runnable {
        final CountDownLatch entered=new CountDownLatch(1),release=new CountDownLatch(1);final AtomicBoolean once=new AtomicBoolean(true);
        public void run(){if(!once.compareAndSet(true,false))return;entered.countDown();
            try{if(!release.await(6,TimeUnit.SECONDS))throw new AssertionError("Host scheduling gate was not released");}
            catch(InterruptedException stopped){Thread.currentThread().interrupt();throw new RuntimeException(stopped);}}
        void await()throws Exception{check(entered.await(3,TimeUnit.SECONDS),"Expected operation did not reach its host gate");}
    }
    private static final class Harness implements AutoCloseable {
        final Context context;final File artifact;final String hash;final List<NexusLibraryActivity> screens=new ArrayList<>();final List<Gate> gates=new ArrayList<>();
        Harness(File root)throws Exception{
            context=new Context(root);Activity.application=context;AppBridge.approval="owner-approved-nexus-build";AppBridge.identityHook=()->{};
            byte[] bytes=new byte[256];for(int i=0;i<bytes.length;i++)bytes[i]=(byte)(i*37+9);
            artifact=new File(context.getFilesDir(),"owner-generated.asterion");Files.write(artifact.toPath(),bytes);hash=NexusLibraryProtocol.hash(bytes);context.resolver.source=artifact;
            JSONObject pin=new JSONObject().put("itemId",ITEM).put("revision",REVISION).put("type","K01")
                .put("bytes",bytes.length).put("sha256",hash).put("mime","application/x-asterion");
            context.resolver.inventory=new JSONObject().put("contract",NexusLibraryProtocol.CONTRACT).put("items",new JSONArray().put(pin));
        }
        NexusLibraryActivity screen(Object retained,Intent intent)throws Exception{
            Activity.application=context;NexusLibraryActivity screen=new NexusLibraryActivity();screen.retained=retained;
            if(intent!=null)screen.setIntent(intent);screens.add(screen);screen.onCreate(new Bundle());
            check((screen.getWindow().flags&android.view.WindowManager.LayoutParams.FLAG_SECURE)!=0,"Owner consent screen must remain secure");
            check(screen.getWindow().getDecorView().obscured,"Obscured owner touches must stay filtered");return screen;
        }
        Gate gate(){Gate gate=new Gate();gates.add(gate);return gate;}
        NexusLibraryActivity read(int number)throws Exception{
            NexusLibraryActivity screen=screen(null,null);click(screen,"Choose in Nexus");
            check(screen.consentStarts==1,"Exactly one owner consent request");check(NexusLibraryProtocol.READ.equals(screen.consentIntent.getAction()),"Actual scoped READ action");
            screen.onActivityResult(screen.consentCode,Activity.RESULT_OK,grant(token(number)));settled(screen);screen.flushUi();
            check(button(screen,"Character · ")!=null,"Real client inventory must reach the owner screen");return screen;
        }
        public void close()throws Exception{
            for(Gate gate:gates)gate.release.countDown();context.resolver.hold=false;context.resolver.beforeOpen=()->{};AppBridge.identityHook=()->{};AppBridge.approval="owner-approved-nexus-build";
            Set<NexusLibraryClient.Session> sessions=Collections.newSetFromMap(new IdentityHashMap<>());
            for(NexusLibraryActivity screen:screens){Object value=field(state(screen),"session");if(value instanceof NexusLibraryClient.Session)sessions.add((NexusLibraryClient.Session)value);screen.onDestroy();}
            for(NexusLibraryActivity screen:screens){ExecutorService worker=worker(screen);if(!worker.isShutdown())worker.shutdown();if(!worker.awaitTermination(4,TimeUnit.SECONDS))worker.shutdownNow();}
            for(NexusLibraryClient.Session session:sessions){session.close(null);}
        }
    }
    private static void destroyedScreenRejectsConsentAcceptedLater(File root)throws Exception{
        try(Harness h=new Harness(root)){
            NexusLibraryActivity screen=h.screen(null,null);click(screen,"Choose in Nexus");Gate acceptance=h.gate();AppBridge.identityHook=acceptance;
            screen.onActivityResult(screen.consentCode,Activity.RESULT_OK,grant(token(1)));acceptance.await();
            ExecutorService worker=worker(screen);screen.onDestroy();check((Boolean)field(state(screen),"terminal"),"Destroy must publish terminal state before acceptance returns");
            acceptance.release.countDown();check(worker.awaitTermination(4,TimeUnit.SECONDS),"Late acceptance must finish retirement without keeping worker alive");screen.flushUi();
            check(field(state(screen),"session")==null,"Terminal screen must not adopt a late scope");check(!retainedToken(token(1)),"Late accepted scope must leave process live registry");
            check(h.context.resolver.lists==0,"Terminal acceptance must not start a new source listing");check(h.context.resolver.closes==1,"Late read consent must be remotely closed once");
            check(screen.resultWrites==0&&screen.resultCode==Activity.RESULT_CANCELED,"Destroyed owner receives no source result");
        }
    }
    private static void rotationHandsPendingReadAndVerifiedSourceToReplacement(File root)throws Exception{
        try(Harness h=new Harness(root)){
            NexusLibraryActivity old=h.screen(null,null);click(old,"Choose in Nexus");h.context.resolver.hold=true;
            old.onActivityResult(old.consentCode,Activity.RESULT_OK,grant(token(2)));
            check(h.context.resolver.entered.await(3,TimeUnit.SECONDS),"Read must reach provider before rotation");Object retained=old.onRetainNonConfigurationInstance();
            old.changing=true;old.onDestroy();check(!worker(old).isShutdown(),"Configuration handoff must retain the worker");check(!(Boolean)field(retained,"terminal"),"Rotation must not revoke the owner's scope");
            NexusLibraryActivity replacement=h.screen(retained,null);check(state(replacement)==retained,"Replacement must adopt actual retained operation state");
            h.context.resolver.hold=false;settled(replacement);old.flushUi();replacement.flushUi();
            check(h.context.resolver.lists==1,"Rotation must not repeat the external list operation");check(h.context.resolver.closes==0,"Rotation must not remotely close retained access");
            click(replacement,"Character · ");settled(replacement);replacement.flushUi();old.flushUi();
            check(old.resultWrites==0,"Old screen must not return a replacement's source");check(replacement.resultWrites==1&&replacement.resultCode==Activity.RESULT_OK,"Replacement receives exactly one verified source");
            Intent result=replacement.result;check(result!=null&&result.getBooleanExtra("nexus_scope_verified",false),"Result must preserve scoped verification marker");
            check(REVISION.equals(result.getStringExtra("nexus_revision"))&&h.hash.equals(result.getStringExtra("nexus_sha256"))&&result.getLongExtra("nexus_bytes",0)==256,"Transferred source retains exact pins");
            Uri source=result.getData();check(NexusLibraryClient.hasLiveRead(h.context,source),"Recipient can use the authorized selected source");replacement.onDestroy();
            check(NexusLibraryClient.hasLiveRead(h.context,source),"Successful transfer survives the owner's finishing Activity");
        }
    }
    private static void stopDuringSourceOpenDoesNotReturnTheCancelledRead(File root)throws Exception{
        try(Harness h=new Harness(root)){
            NexusLibraryActivity screen=h.read(3);Gate source=h.gate();h.context.resolver.beforeOpen=source;click(screen,"Character · ");source.await();click(screen,"Stop");
            source.release.countDown();settled(screen);screen.flushUi();
            check(screen.resultWrites==0&&screen.resultCode==Activity.RESULT_CANCELED,"Stopped source must not escape after a blocked provider returns");
            check(!(Boolean)field(state(screen),"transferred"),"Stopped source must not acquire transfer ownership");check(!screen.isFinishing(),"Stop leaves an owner-visible recovery screen");
            h.context.resolver.beforeOpen=()->{};click(screen,"Character · ");settled(screen);screen.flushUi();
            check(screen.resultWrites==1,"A fresh owner retry may verify within the still-live read scope");
        }
    }
    private static void destroyDuringSourceOpenRetiresAccessAndSuppressesLateResult(File root)throws Exception{
        try(Harness h=new Harness(root)){
            NexusLibraryActivity screen=h.read(4);Gate source=h.gate();h.context.resolver.beforeOpen=source;click(screen,"Character · ");source.await();ExecutorService worker=worker(screen);
            screen.onDestroy();check(!retainedToken(token(4)),"Destroy retires local scope before blocked read completes");source.release.countDown();
            check(worker.awaitTermination(4,TimeUnit.SECONDS),"Read and queued remote close must end after destroy");screen.flushUi();
            check(screen.resultWrites==0,"Destroyed screen must suppress a late source result");check(h.context.resolver.closes==1,"Destroy closes the previously adopted read scope");
        }
    }
    private static void alreadyVerifiedButQueuedSourceStillObeysStopAndRevocation(File root)throws Exception{
        try(Harness h=new Harness(new File(root,"stop"))){
            NexusLibraryActivity screen=h.read(5);click(screen,"Character · ");settled(screen);check(screen.queuedUi()>0,"Verified result must be waiting in the actual UI posting path");
            check(screen.resultWrites==0,"Worker must not return a result outside owner UI");click(screen,"Stop");screen.flushUi();
            check(screen.resultWrites==0&&!(Boolean)field(state(screen),"transferred"),"Stop between verification and UI delivery must suppress handoff");
        }
        try(Harness h=new Harness(new File(root,"revocation"))){
            NexusLibraryActivity screen=h.read(6);click(screen,"Character · ");settled(screen);AppBridge.approval="another-installed-build";screen.flushUi();
            check(screen.resultWrites==0,"Approval revoked before UI delivery must suppress source handoff");check(!retainedToken(token(6)),"Late identity revocation must retire source scope");
            check(textContains(screen,"access ended"),"Owner must see that Library authority ended");
        }
    }
    private static void processRecreationWithRetainedWriteCannotInviteFreshConsent(File root)throws Exception{
        try(Harness h=new Harness(root)){
            JSONObject request=new JSONObject().put("operationId","01234567-89ab-cdef-0123-456789abcdef").put("profile","K07")
                .put("namespace","11111111-2222-3333-4444-555555555555").put("revision",REVISION).put("sha256",h.hash).put("bytes",256);
            NexusLibraryClient.Pending pending=NexusLibraryClient.prepare(h.context,NexusLibraryProtocol.WRITE);
            NexusLibraryClient.Session writer=NexusLibraryClient.accept(h.context,pending,Activity.RESULT_OK,grant(token(7)));h.context.resolver.failCreate=true;
            boolean uncertain=false;try{writer.create(h.artifact,request,new CancellationSignal());}catch(java.io.IOException failure){uncertain=true;}check(uncertain,"Fixture must retain a real uncertain dispatched write");
            writer.close(null);check(h.context.resolver.creates==1,"Fixture dispatches one signed-file request");
            check("outcome-unknown".equals(NexusLibraryClient.retainedWrite(h.context,request).getString("state")),"Durable original client journal exists");
            Activity.application=h.context;Intent intent=NexusLibraryActivity.createIntent(new Activity(),h.artifact,request);
            NexusLibraryActivity recreated=h.screen(null,intent);Button destination=button(recreated,"Choose destination in Nexus");
            check(destination!=null&&!destination.isEnabled(),"Process recreation must not invite replacement write consent");check(!destination.performClick()&&recreated.consentStarts==0,"Disabled destination cannot start a second consent flow");
            check(button(recreated,"Check creation receipt")==null,"A lost original scope cannot claim receipt recovery authority");
            check(textContains(recreated,"previous creation attempt")&&textContains(recreated,"original access scope"),"Owner must see retained uncertain operation rather than a fresh action");
            click(recreated,"Open Nexus");check(recreated.launches==1&&recreated.launchIntent.getAction().equals("launch:"+NexusLibraryProtocol.PACKAGE),"Recovery action opens Nexus without requesting new scope");
            recreated.onActivityResult(7402,Activity.RESULT_OK,grant(token(8)));settled(recreated);recreated.flushUi();
            check(h.context.resolver.creates==1&&!retainedToken(token(8)),"Unrequested late consent cannot replay retained creation");check(recreated.resultWrites==0,"Unknown write cannot produce a fabricated committed receipt");
        }
    }
    public static void main(String[] args)throws Exception{
        File root=new File(args[0]);destroyedScreenRejectsConsentAcceptedLater(new File(root,"late-acceptance"));
        rotationHandsPendingReadAndVerifiedSourceToReplacement(new File(root,"rotation"));
        stopDuringSourceOpenDoesNotReturnTheCancelledRead(new File(root,"stop-open"));
        destroyDuringSourceOpenRetiresAccessAndSuppressesLateResult(new File(root,"destroy-open"));
        alreadyVerifiedButQueuedSourceStillObeysStopAndRevocation(new File(root,"queued-ui"));
        processRecreationWithRetainedWriteCannotInviteFreshConsent(new File(root,"write-recreation"));
        System.out.println("Nexus owner Activity lifecycle host assertions passed: "+assertions);
    }
}
