package __GENERATED_PACKAGE__;

import android.content.Context;
import androidx.annotation.NonNull;
import androidx.work.Worker;
import androidx.work.WorkerParameters;
import org.json.*;
import java.util.*;

/** Generated WorkManager wrapper executes a qualified effect and the exact
 * original source backend, then atomically commits a single source job ID.
 * Stale state, failed schema checks or cancellation never overwrite state. */
public final class SourceEffectWorker extends Worker {
    public SourceEffectWorker(@NonNull Context c,@NonNull WorkerParameters p){super(c,p);}
    @SuppressWarnings("unchecked") @NonNull @Override public Result doWork(){
        Context c=getApplicationContext();String id=getInputData().getString("jobId");if(id==null)return Result.failure();
        try{
            AppModel model=new AppModel(c);JSONObject effect=model.plan.getJSONObject("sourceBoundEffectArchitecture");JSONObject job;
            synchronized(SourceJobs.LOCK){job=SourceJobs.snapshot(c);if(!id.equals(job.optString("jobId"))||!job.optBoolean("explicitUserApproved")||!effect.getString("frozenEffectArchitectureDigest").equals(job.optString("effectDigest"))||!SourceJobs.supported(model))return Result.failure();
                if(SourceJobs.terminal(job.optString("state")))return "completed".equals(job.optString("state"))?Result.success():Result.failure();
                AppStore previousStore=new AppStore(c,model);JSONObject persisted=previousStore.snapshot();
                if(id.equals(persisted.optString("lastJobId"))&&persisted.has("lastResult")){job.put("state","completed").put("result",persisted.get("lastResult"));SourceJobs.save(c,job);return Result.success();}
                if(model.stateField!=null&&persisted.optLong("revision")!=job.getLong("expectedRevision")){job.put("state","failed").put("error","Reviewed source job state changed before network execution; review a new read");SourceJobs.save(c,job);return Result.failure();}
                if(List.of("running","ready").contains(job.optString("state"))&&effect.getJSONObject("lifecycle").optInt("retryLimit")==0){job.put("state","failed").put("error","Original approved request was interrupted; review a new read");SourceJobs.save(c,job);return Result.failure();}
                job.put("state","running").put("attempts",getRunAttemptCount()+1);SourceJobs.save(c,job);}
            Map<String,Object> input=(Map<String,Object>)AppModel.fromJson(job.get("input"));
            Map<String,Object> bound=SourceEffectClient.fetch(effect,input);
            synchronized(SourceJobs.LOCK){JSONObject latest=SourceJobs.snapshot(c);if(isStopped()||!id.equals(latest.optString("jobId"))||"cancelled".equals(latest.optString("state")))return Result.failure();
                latest.put("state","ready");SourceJobs.save(c,latest);
                AppStore app=new AppStore(c,model);Map<String,Object> output=app.evaluateJob(bound,latest.getLong("expectedRevision"),id);
                latest.put("state","completed").put("result",AppModel.toJson(output));SourceJobs.save(c,latest);return Result.success();}
        }catch(Exception failure){
            try{synchronized(SourceJobs.LOCK){JSONObject latest=SourceJobs.snapshot(c);if(!id.equals(latest.optString("jobId"))||SourceJobs.terminal(latest.optString("state")))return Result.failure();
                AppModel model=new AppModel(c);JSONObject committed=new AppStore(c,model).snapshot();
                if(id.equals(committed.optString("lastJobId"))&&committed.has("lastResult")){latest.put("state","completed").put("result",committed.get("lastResult"));SourceJobs.save(c,latest);return Result.success();}
                int limit=model.plan.getJSONObject("sourceBoundEffectArchitecture").getJSONObject("lifecycle").optInt("retryLimit");
                boolean retry=failure instanceof SourceEffectClient.EffectError e&&e.transientFailure&&getRunAttemptCount()<limit&&!isStopped();
                latest.put("state",retry?"retry-wait":"failed").put("error",String.valueOf(failure.getMessage()));SourceJobs.save(c,latest);return retry?Result.retry():Result.failure();}}
            catch(Exception ignored){return Result.failure();}
        }
    }
}
