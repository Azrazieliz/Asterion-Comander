package com.asterion.control;

import android.content.Context;
import android.util.AtomicFile;
import java.io.*;
import java.nio.charset.StandardCharsets;
import java.util.UUID;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;
import org.json.JSONObject;

/** Local SAF folder work has a process-owned lifecycle, not an Activity-owned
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
               !("prepare".equals(row.optString("action"))||"restore".equals(row.optString("action"))))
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
    static JSONObject status(Context context)throws Exception{
        synchronized(LOCK){
            JSONObject row=read(context.getApplicationContext());
            if(row==null)return new JSONObject().put("state","idle").put("worker_active",false);
            boolean live=activeId.equals(row.optString("id"));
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
            activeId=id;cancellation=false;
            try{WORKER.execute(()->execute(app,row,work));}
            catch(Exception unavailable){activeId="";throw unavailable;}
            return id;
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
