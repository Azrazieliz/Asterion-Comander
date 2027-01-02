package com.asterion.control;

import android.content.Context;
import android.util.AtomicFile;
import java.io.*;
import java.nio.charset.StandardCharsets;
import java.util.UUID;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;
import org.json.JSONObject;

/** Local SAF transfer preparation and folder work have a process-owned lifecycle, not an Activity-owned
 * executor. Receipts contain only operation metadata and verified output.
 * The selected URIs/grants are never persisted or replayed after process loss.
 */
final class FolderLocalOperation {
    interface Work{JSONObject run(Context context,FolderBundle.Progress progress)throws Exception;}
    private static final Object LOCK=new Object();
    private static final ExecutorService WORKER=Executors.newSingleThreadExecutor(r->new Thread(r,"asterion-folder-operation"));
    private static String activeId="";
    private static Thread runner;
    private static boolean cancellation;
    static final String REPOSITORY_RECEIPT_EXTRA="asterion.restored.repository.receipt";
    record LiveRestoredRoot(String operationId,android.net.Uri grantedParent,FolderBundle.Summary summary){}
    private static LiveRestoredRoot restoredRoot;
    private static AtomicFile journal(Context c){return new AtomicFile(new File(c.getNoBackupFilesDir(),"folder-operation-v1.json"));}
    private static boolean terminal(String state){
        return "completed".equals(state)||"failed".equals(state)||"cancelled".equals(state)||"outcome_unknown".equals(state);
    }
    private static JSONObject read(Context c)throws Exception{
        AtomicFile file=journal(c);
        if(!file.getBaseFile().exists()&&!new File(file.getBaseFile()+".bak").exists())return null;
        try(InputStream input=file.openRead()){
            byte[] raw=input.readNBytes(16385);
            if(raw.length>16384)throw new IOException("Folder receipt too large");
            JSONObject row=new JSONObject(new String(raw,StandardCharsets.UTF_8));
            if(row.optInt("schema")!=1||!row.optString("id").matches("[a-f0-9]{32}")||
               !("prepare".equals(row.optString("action"))||"restore".equals(row.optString("action"))||"prepare_files".equals(row.optString("action"))))
                throw new IOException("Folder receipt invalid");
            return row;
        }
    }
    private static void write(Context c,JSONObject row)throws Exception{
        row.put("updated_at_ms",System.currentTimeMillis());
        byte[] raw=row.toString().getBytes(StandardCharsets.UTF_8);
        if(raw.length>16384)throw new IOException("Folder receipt exceeds budget");
        AtomicFile file=journal(c);FileOutputStream stream=file.startWrite();
        try{stream.write(raw);stream.getFD().sync();file.finishWrite(stream);}
        catch(Exception e){file.failWrite(stream);throw e;}
        // A silent AtomicFile replacement failure can leave the prior job's
        // receipt in place. Do not start work on an unconfirmed checkpoint.
        try(InputStream saved=file.openRead()){
            if(!java.util.Arrays.equals(raw,saved.readNBytes(raw.length+1)))
                throw new IOException("Folder checkpoint was not retained");
        }
    }
    static boolean active(){synchronized(LOCK){return !activeId.isEmpty();}}
    static void retainLiveRestoredRoot(android.net.Uri parent,FolderBundle.Summary summary)throws Exception{
        synchronized(LOCK){
            if(runner!=Thread.currentThread()||activeId.isEmpty()||parent==null||summary==null||summary.restored==null)
                throw new SecurityException("Actual verified restore worker required");
            restoredRoot=new LiveRestoredRoot(activeId,parent,summary);
        }
    }
    static LiveRestoredRoot liveRestoredRoot(Context context,String id)throws Exception{
        synchronized(LOCK){
            JSONObject row=read(context.getApplicationContext());
            if(restoredRoot==null||!id.equals(restoredRoot.operationId())||!activeId.isEmpty()||row==null||
                !id.equals(row.optString("id"))||!"restore".equals(row.optString("action"))||!"completed".equals(row.optString("state")))return null;
            JSONObject result=row.optJSONObject("result");FolderBundle.Summary summary=restoredRoot.summary();
            if(result==null||!result.optBoolean("verified")||!summary.root.equals(result.optString("root"))||
                summary.files!=result.optInt("files",-1)||summary.directories!=result.optInt("directories",-1)||summary.bytes!=result.optLong("bytes",-1))return null;
            if(context.checkUriPermission(restoredRoot.grantedParent(),android.os.Process.myPid(),android.os.Process.myUid(),
                android.content.Intent.FLAG_GRANT_READ_URI_PERMISSION)!=android.content.pm.PackageManager.PERMISSION_GRANTED)return null;
            return restoredRoot;
        }
    }

    static JSONObject status(Context context)throws Exception{
        synchronized(LOCK){
            JSONObject row=read(context.getApplicationContext());
            if(row==null)return new JSONObject().put("state","idle").put("worker_active",false);
            boolean live=activeId.equals(row.optString("id"));
            if("prepare_files".equals(row.optString("action")))return fileStatus(context.getApplicationContext(),row,live);
            if(!live&&!terminal(row.optString("state")))
                row.put("state","outcome_unknown").put("error","Worker stopped. Inspect original destination; no operation was replayed.");
            return row.put("worker_active",live).put("replay_allowed",false);
        }
    }
    static String start(Context context,String action,Work work)throws Exception{
        if(!("prepare".equals(action)||"restore".equals(action)))throw new IllegalArgumentException("Invalid folder action");
        Context app=context.getApplicationContext();
        synchronized(LOCK){
            if(!activeId.isEmpty())throw new IllegalStateException("Folder operation active");
            String id=UUID.randomUUID().toString().replace("-","");
            JSONObject row=new JSONObject().put("schema",1).put("id",id).put("action",action)
                .put("state","queued").put("phase_bytes",0).put("created_at_ms",System.currentTimeMillis());
            write(app,row); // durable intent precedes all output creation
            activeId=id;cancellation=false;restoredRoot=null;
            try{WORKER.execute(()->execute(app,row,work));}
            catch(Exception unavailable){activeId="";throw unavailable;}
            return id;
        }
    }
    /** A pre-reserved export ID is the only resurrection evidence. Never
     * store the selected URI, provider credentials or the original document. */
    static String startFiles(Context context,java.util.List<android.net.Uri> selected,PhoneExportStore.PreparationScope scope)throws Exception{
        Context app=context.getApplicationContext();
        java.util.List<android.net.Uri> files=java.util.List.copyOf(selected);
        if(files.isEmpty()||files.size()>PhoneExportStore.MAX_EXPORTS||new java.util.HashSet<>(files).size()!=files.size())
            throw new IllegalArgumentException("Invalid selected file inventory");
        scope.require(app);
        synchronized(LOCK){
            if(!activeId.isEmpty())throw new IllegalStateException("Local transfer preparation active");
            String id=UUID.randomUUID().toString().replace("-","");
            org.json.JSONArray members=new org.json.JSONArray();
            for(int i=0;i<files.size();i++)members.put(new JSONObject().put("id",UUID.randomUUID().toString().replace("-",""))
                .put("state","pending"));
            JSONObject row=new JSONObject().put("schema",1).put("id",id).put("action","prepare_files")
                .put("state","queued").put("phase_bytes",0).put("file_index",0)
                .put("pairing_scope",scope.pin()).put("members",members).put("created_at_ms",System.currentTimeMillis());
            scope.require(app);write(app,row);
            activeId=id;cancellation=false;restoredRoot=null;
            try{WORKER.execute(()->executeFiles(app,row,files,scope));}
            catch(Exception unavailable){activeId="";throw unavailable;}
            return id;
        }
    }
    private static void acceptPrepared(JSONObject member,JSONObject receipt)throws Exception{
        if(!member.getString("id").equals(receipt.opt("id"))||
            !Boolean.TRUE.equals(receipt.opt("range_integrity_bound"))||!"ready".equals(receipt.opt("state"))||
            !receipt.optString("sha256").matches("[a-f0-9]{64}")||receipt.optLong("size",-1)<0)
            throw new IOException("Exact prepared export receipt unavailable");
        if(member.has("sha256")&&(!receipt.getString("sha256").equals(member.opt("sha256"))||
            receipt.getLong("size")!=member.optLong("size",-1)))throw new IOException("Original prepared export changed");
        member.put("state","completed").put("sha256",receipt.getString("sha256")).put("size",receipt.getLong("size"));
    }
    private static JSONObject fileStatus(Context app,JSONObject row,boolean live)throws Exception{
        org.json.JSONArray members=row.getJSONArray("members");
        if(members.length()<1||members.length()>PhoneExportStore.MAX_EXPORTS||
            !row.optString("pairing_scope").matches("[a-f0-9]{64}"))throw new IOException("Prepared file receipt invalid");
        java.util.Set<String> ids=new java.util.HashSet<>();
        int prepared=0,available=0,failed=0,remaining=0,unknown=0;
        for(int i=0;i<members.length();i++){
            JSONObject member=members.getJSONObject(i);
            String id=member.getString("id"),phase=member.optString("state");
            if(!id.matches("[a-f0-9]{32}")||!ids.add(id)||
                !java.util.Set.of("pending","preparing","completed","failed","not_prepared","outcome_unknown").contains(phase))
                throw new IOException("Prepared file member invalid");
            if(!live&&("preparing".equals(phase)||"completed".equals(phase)||"outcome_unknown".equals(phase))){
                member.put("currently_available",false);
                // A crash between an export's own verified publication and
                // the operation checkpoint need not lose that exact receipt.
                try{
                    JSONObject receipt=PhoneExportStore.preparationRecord(app,id,row.getString("pairing_scope"));
                    if(receipt!=null){acceptPrepared(member,receipt);member.put("currently_available",true);available++;}
                }catch(Exception unavailable){/* keep prior historical state; no repair or replay */}
                phase=member.optString("state");
            }
            if("completed".equals(phase)){
                if(!member.optString("sha256").matches("[a-f0-9]{64}")||member.optLong("size",-1)<0)
                    throw new IOException("Prepared member proof invalid");
                prepared++;
            }else if("failed".equals(phase))failed++;
            else if("outcome_unknown".equals(phase)||"preparing".equals(phase)&&!live)unknown++;
            else remaining++;
        }
        if(!live&&prepared==members.length()&&available==prepared&&!"completed".equals(row.optString("state"))){
            row.put("state","completed").put("reconciled",true);
        }else if(!live&&!terminal(row.optString("state")))
            row.put("state","outcome_unknown").put("error","Worker stopped. Completed private copies retained; no selected document was replayed.");
        return row.put("selected_count",members.length()).put("prepared_count",prepared).put("available_count",live?-1:available)
            .put("failed_count",failed).put("remaining_count",remaining).put("unknown_count",unknown)
            .put("worker_active",live).put("replay_allowed",false);
    }
    private static final class PreparationCheckpointFailure extends IOException {
        PreparationCheckpointFailure(Exception cause){super("Prepared-file checkpoint unavailable",cause);}
    }
    private static void executeFiles(Context app,JSONObject row,java.util.List<android.net.Uri> files,PhoneExportStore.PreparationScope scope){
        try{
            synchronized(LOCK){
                runner=Thread.currentThread();
                if(cancellation||!scope.current(app)||Thread.currentThread().isInterrupted()){
                    org.json.JSONArray pending=row.getJSONArray("members");
                    for(int i=0;i<pending.length();i++)pending.getJSONObject(i).put("state","not_prepared");
                    row.put("state",cancellation||Thread.currentThread().isInterrupted()?"cancelled":"failed")
                        .put("error","Preparation was not admitted; no selected file was opened.");
                    write(app,row);return;
                }
                scope.require(app);row.put("state","working");write(app,row);
            }
            org.json.JSONArray members=row.getJSONArray("members");
            for(int i=0;i<files.size();i++){
                JSONObject member=members.getJSONObject(i);
                synchronized(LOCK){
                    if(cancellation||!scope.current(app)||Thread.currentThread().isInterrupted())break;
                    row.put("state","preparing_file").put("file_index",i+1).put("phase_bytes",0);
                    member.put("state","preparing");write(app,row); // exact identity precedes every copy
                }
                final long[] last={0};
                JSONObject verified=null;
                boolean stopped=false,lookupKnown=false;
                try{
                    verified=PhoneExportStore.prepareFile(app,files.get(i),member.getString("id"),scope,(phase,bytes)->{
                        scope.require(app);
                        synchronized(LOCK){
                            if(cancellation)throw new InterruptedException("Preparation cancelled");
                            long now=android.os.SystemClock.elapsedRealtime();
                            if(!phase.equals(row.optString("state"))||now-last[0]>=500){
                                row.put("state",phase).put("phase_bytes",bytes);
                                try{write(app,row);}catch(Exception unavailable){throw new PreparationCheckpointFailure(unavailable);}
                                last[0]=now;
                            }
                        }
                    });
                }catch(PreparationCheckpointFailure unretained){throw unretained;}
                catch(InterruptedException|SecurityException withdrawn){stopped=true;}
                catch(Exception unavailable){
                    // A publication can have committed before its readback
                    // failed. Recheck its exact pre-reserved ID only.
                    try{verified=PhoneExportStore.preparationRecord(app,member.getString("id"),scope.pin());lookupKnown=true;}
                    catch(Exception ignored){}
                }
                synchronized(LOCK){
                    if(verified!=null)acceptPrepared(member,verified);
                    else if(stopped||cancellation||!scope.current(app))break;
                    else member.put("state",lookupKnown?"failed":"outcome_unknown");
                    // Failure to retain this checkpoint stops further work.
                    // A proven store publication can still be reconciled.
                    write(app,row);
                    if(stopped)break;
                }
            }
            synchronized(LOCK){
                int completed=0,failed=0;
                for(int i=0;i<members.length();i++){
                    JSONObject member=members.getJSONObject(i);String phase=member.optString("state");
                    if("completed".equals(phase))completed++;
                    else if("failed".equals(phase))failed++;
                    else if("pending".equals(phase))member.put("state","not_prepared");
                }
                boolean all=completed==members.length();
                row.put("state",all?"completed":cancellation||Thread.currentThread().isInterrupted()?"cancelled":"failed")
                    .put("result",new JSONObject().put("verified",all).put("prepared_count",completed).put("failed_count",failed))
                    .put("error",all?JSONObject.NULL:"Some selected files were not verified. Completed private copies retained; no automatic replay.");
                write(app,row);
            }
        }catch(Exception unavailable){
            // Preserve the last durable member checkpoint, even if a new
            // operation journal write failed after a verified store receipt.
        }finally{
            scope.close();
            synchronized(LOCK){runner=null;activeId="";cancellation=false;}
            Thread.interrupted();
        }
    }
    static boolean cancel(String id){
        synchronized(LOCK){
            if(!activeId.equals(id)||activeId.isEmpty())return false;
            cancellation=true;if(runner!=null)runner.interrupt();
            return true;
        }
    }
    private static void execute(Context app,JSONObject row,Work work){
        boolean verifiedOutput=false;
        try{
            synchronized(LOCK){
                runner=Thread.currentThread();
                if(cancellation)throw new InterruptedException("Cancelled before execution");
                row.put("state","working");write(app,row);
            }
            final long[] last={0};
            JSONObject result=work.run(app,(phase,bytes)->{
                FolderBundle.checkpoint();
                synchronized(LOCK){
                    if(cancellation)throw new InterruptedException("Folder operation cancelled");
                    long now=android.os.SystemClock.elapsedRealtime();
                    if(!phase.equals(row.optString("state"))||now-last[0]>=500){
                        row.put("state",phase).put("phase_bytes",bytes);write(app,row);last[0]=now;
                    }
                }
            });
            // Once the actual operation has returned verified output, a late
            // cancellation must not mislabel that output as unperformed.
            if(result==null||!result.optBoolean("verified",false))throw new IOException("Verified result missing");
            verifiedOutput=true;
            synchronized(LOCK){
                row.put("state","completed").put("result",result);write(app,row);
            }
        }catch(Exception failure){
            // A final write can commit even if readback then fails. Leave the
            // journal untouched: status() retains that result or reports an
            // unconfirmed nonterminal row once the worker releases ownership.
            if(verifiedOutput)return;
            synchronized(LOCK){
                try{
                    row.remove("result");
                    row.put("state",(failure instanceof InterruptedException||cancellation)?"cancelled":"failed")
                       .put("error","Folder operation refused or incomplete. Inspect any new partial tree; originals retained.");
                    write(app,row);
                }catch(Exception ignored){/* durable nonterminal state becomes unknown */}
            }
        }finally{
            synchronized(LOCK){runner=null;activeId="";cancellation=false;}
            Thread.interrupted(); // do not contaminate the next explicitly admitted task
        }
    }
}
