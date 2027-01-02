package com.asterion.control;

import android.content.Context;
import android.os.Looper;
import java.io.InputStream;
import java.util.concurrent.ExecutionException;
import java.util.concurrent.FutureTask;
import org.json.JSONArray;
import org.json.JSONObject;

/** Only the existing owner-signed packaged release may carry an independently
 * approved speech registry. The exact manifest and trust policy are pinned
 * inside the native build; no Settings/import/candidate API provisions keys.
 * Runs on demand, not on application startup, and cannot activate a recorder. */
final class NativeVoiceHostProvisioner {
    private static final String DIRECTORY="voice-host/";
    private static final int MAX_MANIFEST=1024*1024,MAX_MODELS=16;
    private static Context app;
    private static FutureTask<Boolean> pending;
    private NativeVoiceHostProvisioner(){}
    static synchronized void configure(Context application){if(app==null)app=application.getApplicationContext();}
    static void ensure()throws Exception{
        FutureTask<Boolean> exact;
        synchronized(NativeVoiceHostProvisioner.class){
            if(app==null)return; // Existing dedicated host still fails closed.
            if(pending==null){
                Context owner=app;
                pending=new FutureTask<Boolean>(()->open(owner)){
                    @Override protected void done(){
                        // Only a verified renewable resource refusal releases
                        // this exact attempt. Trust, format, signer, source and
                        // revocation failures remain latched for this process.
                        try{get();}
                        catch(ExecutionException failed){
                            if(failed.getCause() instanceof ProjectSourceText.ResourceLimit){
                                synchronized(NativeVoiceHostProvisioner.class){
                                    if(pending==this)pending=null;
                                }
                            }
                        }catch(InterruptedException stopped){Thread.currentThread().interrupt();}
                    }
                };
                Thread worker=new Thread(pending,"Control independent native voice release");worker.setDaemon(true);try{worker.start();}catch(RuntimeException|OutOfMemoryError unavailable){pending=null;throw unavailable;}
            }
            exact=pending;
        }
        // Model decoding and private ledger verification must never block the
        // main thread. A later owner query sees the same resulting bootstrap.
        if(Looper.myLooper()==Looper.getMainLooper()&&!exact.isDone())throw new IllegalStateException("Native voice release admission pending");
        try{exact.get();}
        catch(InterruptedException stopped){Thread.currentThread().interrupt();throw stopped;}
        catch(ExecutionException failed){throw new IllegalStateException("Independent native voice release unavailable",failed.getCause());}
    }
    private static byte[] read(Context owner,String filename,int maximum,boolean renewable)throws Exception{
        try(InputStream source=owner.getAssets().open(DIRECTORY+filename)){
            byte[] bytes=source.readNBytes(maximum+1);
            if(bytes.length>maximum&&renewable)throw new ProjectSourceText.ResourceLimit("Exact packaged model exceeds current physical memory admission");
            if(bytes.length==0||bytes.length>maximum)throw new SecurityException("Exact packaged voice source extent invalid");return bytes;
        }
    }
    private static boolean open(Context owner)throws Exception{
        String expected=NativeControlKernel.releaseVoiceManifestPin();
        if(expected==null||expected.isEmpty())return false; // no independent build pins, no registry
        if(!expected.matches("[0-9a-f]{64}"))throw new SecurityException("Unrecognized release voice pin");
        byte[] manifest=read(owner,"manifest.json",MAX_MANIFEST,false);
        if(!expected.equals(NexusLibraryProtocol.hash(manifest)))throw new SecurityException("Independent packaged voice manifest pin differs");
        JSONObject reviewed=new JSONObject(new String(manifest,java.nio.charset.StandardCharsets.UTF_8));
        if(!"asterion.control.release-voice-host/1".equals(reviewed.optString("schema")))throw new SecurityException("Independent packaged voice manifest schema differs");
        JSONArray records=reviewed.getJSONArray("models");
        if(records.length()==0||records.length()>MAX_MODELS)throw new SecurityException("Invalid independent voice model inventory");
        byte[][] models=new byte[records.length()][];
        long extent=manifest.length;java.util.HashMap<String,byte[]> loaded=new java.util.HashMap<>();
        for(int i=0;i<records.length();i++){
            String sha=records.getJSONObject(i).getJSONObject("acceptance").getString("artifactSha256");
            if(!sha.matches("[0-9a-f]{64}"))throw new SecurityException("Invalid exact release model pin");
            byte[] already=loaded.get(sha);if(already!=null){models[i]=already;continue;}
            android.app.ActivityManager manager=owner.getSystemService(android.app.ActivityManager.class);
            if(manager==null)throw new ProjectSourceText.ResourceLimit("Current physical audio resource observation unavailable");
            android.app.ActivityManager.MemoryInfo physical=new android.app.ActivityManager.MemoryInfo();manager.getMemoryInfo(physical);
            long nativeLimit=NativeControlKernel.releaseVoiceModelFileLimit(Math.max(0,physical.availMem-physical.threshold));
            long javaLimit=Math.max(0,ProjectSourceText.availableHeap()/8-extent);
            long bound=Math.min(Math.min(nativeLimit,javaLimit),Integer.MAX_VALUE-8L);
            if(bound<=0)throw new ProjectSourceText.ResourceLimit("Independent release voice models exceed current memory admission");
            byte[] model=read(owner,"model-"+sha+".bin",(int)bound,true);
            if(!sha.equals(NexusLibraryProtocol.hash(model)))throw new SecurityException("Exact release acoustic artifact changed");
            extent+=model.length;models[i]=model;loaded.put(sha,model);
        }
        JSONObject receipt=NativeControlKernel.provisionReleaseVoiceHost(manifest,models,owner);
        if(!"asterion.control.release-voice-bootstrap-receipt/1".equals(receipt.opt("schema"))||
            !"exact-release-registry-installed".equals(receipt.opt("state"))||
            !expected.equals(receipt.opt("actualReleaseManifestSha256"))||
            !Boolean.FALSE.equals(receipt.opt("microphoneAuthorized"))||
            !Boolean.FALSE.equals(receipt.opt("productionActivationGranted"))||
            !Boolean.FALSE.equals(receipt.opt("actualDeviceAudioQualified")))throw new SecurityException("Native release admission receipt differs");
        return true;
    }
}
