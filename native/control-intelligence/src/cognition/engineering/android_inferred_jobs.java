package __GENERATED_PACKAGE__;

import android.content.Context;
import android.util.AtomicFile;
import androidx.work.*;
import java.io.*;
import java.nio.charset.StandardCharsets;
import java.util.*;
import java.util.concurrent.TimeUnit;
import org.json.*;

/** One durable owner-approved active source effect per stateful product.
 * WorkManager survives process recreation. Immutable job request, reviewed
 * plan digest and expected app revision prevent arbitrary resumed effects. */
final class SourceJobs {
    static final Object LOCK=new Object();static final String UNIQUE="source-bound-system-job";
    private static AtomicFile file(Context c){return new AtomicFile(new File(c.getFilesDir(),"source-effect-job.json"));}
    static boolean supported(AppModel model){JSONObject p=model.plan.optJSONObject("sourceBoundEffectArchitecture");return p!=null&&p.optBoolean("complete");}
    static JSONObject snapshot(Context c)throws Exception{synchronized(LOCK){AtomicFile f=file(c);try{return new JSONObject(AppModel.read(f.openRead()));}catch(FileNotFoundException e){if(f.getBaseFile().exists())throw e;return new JSONObject();}}}
    static void save(Context c,JSONObject j)throws Exception{synchronized(LOCK){AtomicFile f=file(c);FileOutputStream stream=f.startWrite();try{stream.write(j.toString().getBytes(StandardCharsets.UTF_8));stream.getFD().sync();f.finishWrite(stream);}catch(Exception e){f.failWrite(stream);throw e;}}}
    static boolean terminal(String x){return List.of("completed","failed","cancelled").contains(x);}
    static void enqueue(Context c,AppModel model,Map<String,Object> input,long revision)throws Exception{
        synchronized(LOCK){if(!supported(model))throw new SecurityException("No reviewed effect architecture");JSONObject old=snapshot(c);if(old.has("jobId")&&!terminal(old.optString("state")))throw new IllegalStateException("A reviewed source job is already active.");
            JSONObject effect=model.plan.getJSONObject("sourceBoundEffectArchitecture");String id=UUID.randomUUID().toString();
            JSONObject job=new JSONObject().put("jobId",id).put("state","pending").put("expectedRevision",revision).put("input",AppModel.toJson(input)).put("explicitUserApproved",true)
                .put("effectDigest",effect.getString("frozenEffectArchitectureDigest")).put("attempts",0);save(c,job);
            Constraints constraints=new Constraints.Builder().setRequiredNetworkType(NetworkType.CONNECTED).build();
            OneTimeWorkRequest request=new OneTimeWorkRequest.Builder(SourceEffectWorker.class).setInputData(new Data.Builder().putString("jobId",id).build()).setConstraints(constraints)
                .setBackoffCriteria(BackoffPolicy.EXPONENTIAL,10,TimeUnit.SECONDS).build();
            WorkManager.getInstance(c).enqueueUniqueWork(UNIQUE,ExistingWorkPolicy.REPLACE,request);
        }
    }
    static void cancel(Context c)throws Exception{synchronized(LOCK){JSONObject j=snapshot(c);if(j.has("jobId")&&!terminal(j.optString("state"))){j.put("state","cancelled");save(c,j);WorkManager.getInstance(c).cancelUniqueWork(UNIQUE);}}}
}
