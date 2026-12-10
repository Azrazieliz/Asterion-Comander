package com.asterion.control;

import android.content.Context;
import android.content.ContextWrapper;
import android.os.SystemClock;
import java.io.*;
import java.util.UUID;
import java.util.concurrent.CountDownLatch;
import java.util.concurrent.TimeUnit;
import org.json.JSONObject;

/** Exercise the actual process-owned worker and durable AtomicFile receipts. */
final class FolderOperationProbe {
    private static void require(boolean value,String label){
        if(!value)throw new AssertionError(label);
    }
    private static JSONObject waitFor(Context context,String id)throws Exception{
        long deadline=SystemClock.elapsedRealtime()+8000;
        while(SystemClock.elapsedRealtime()<deadline){
            JSONObject row=FolderLocalOperation.status(context);
            if(id.equals(row.optString("id"))&&!row.optBoolean("worker_active",true))return row;
            Thread.sleep(25);
        }
        throw new AssertionError("Folder worker did not end");
    }
    static void run(Context context)throws Exception{
        File root=new File(context.getCacheDir(),"folder-operation-"+UUID.randomUUID());
        require(root.mkdir(),"isolated folder receipt directory");
        Context isolated=new ContextWrapper(context){
            @Override public Context getApplicationContext(){return this;}
            @Override public File getNoBackupFilesDir(){return root;}
        };
        String active="";
        try{
            File output=new File(root,"verified-output.bin");
            active=FolderLocalOperation.start(isolated,"prepare",(app,progress)->{
                JSONObject before=FolderLocalOperation.status(app);
                require("working".equals(before.optString("state"))&&before.optBoolean("worker_active"),"durable intent before output");
                try(FileOutputStream file=new FileOutputStream(output)){file.write(new byte[]{1,2,3});file.getFD().sync();}
                progress.update("verifying",3);
                return new JSONObject().put("verified",true).put("bytes",3).put("name","fixture");
            });
            JSONObject done=waitFor(isolated,active);
            require("completed".equals(done.getString("state"))&&done.getJSONObject("result").getBoolean("verified")&&output.length()==3,
                "actual worker output and retained receipt");
            require(!FolderLocalOperation.cancel(active),"terminal work cannot be cancelled");
            CountDownLatch entered=new CountDownLatch(1);
            active=FolderLocalOperation.start(isolated,"restore",(app,progress)->{
                progress.update("verifying",1);entered.countDown();
                Thread.sleep(60000);throw new AssertionError("Cancelled worker continued");
            });
            require(entered.await(5,TimeUnit.SECONDS),"worker entered");
            try{
                FolderLocalOperation.start(isolated,"prepare",(app,progress)->new JSONObject());
                throw new AssertionError("Concurrent folder operation admitted");
            }catch(IllegalStateException expected){}
            require(FolderLocalOperation.cancel(active),"active operation cancellation");
            JSONObject stopped=waitFor(isolated,active);
            require("cancelled".equals(stopped.getString("state"))&&!stopped.has("result"),"cancel receipt not completed");
            require(output.length()==3,"previous output retained");
            // Simulate process loss with a durable nonterminal receipt and
            // no live worker. No URI or work closure exists to replay.
            JSONObject orphan=new JSONObject().put("schema",1).put("id","a".repeat(32))
                .put("action","restore").put("state","restoring").put("phase_bytes",7);
            try(FileOutputStream file=new FileOutputStream(new File(root,"folder-operation-v1.json"))){
                file.write(orphan.toString().getBytes(java.nio.charset.StandardCharsets.UTF_8));file.getFD().sync();
            }
            JSONObject recovered=FolderLocalOperation.status(isolated);
            require("outcome_unknown".equals(recovered.getString("state"))&&!recovered.getBoolean("replay_allowed")&&
                !recovered.getBoolean("worker_active"),"interrupted process never replays");
        }finally{
            if(FolderLocalOperation.active()&&!active.isEmpty()){
                FolderLocalOperation.cancel(active);waitFor(isolated,active);
            }
            File[] files=root.listFiles();if(files!=null)for(File file:files)file.delete();
            root.delete();
        }
    }
}
