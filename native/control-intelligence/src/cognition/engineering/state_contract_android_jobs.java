package __GENERATED_PACKAGE__;
import android.app.job.*;
import android.content.*;
import java.util.concurrent.*;
import android.util.Log;

/** Lifecycle recovery for original explicitly queued local computations.
 * Periodic persisted recovery is scheduled before accepting a new job. */
public final class SourceJobService extends JobService {
    private static final int RECOVERY=641,IMMEDIATE=642;
    private ExecutorService executor;
    private Future<?> running;
    private int activeJob=-1;
    static void prepare(Context c){
        JobScheduler scheduler=(JobScheduler)c.getSystemService(Context.JOB_SCHEDULER_SERVICE);
        if(scheduler.getPendingJob(RECOVERY)==null&&scheduler.schedule(new JobInfo.Builder(RECOVERY,new ComponentName(c,SourceJobService.class)).setPersisted(true).setPeriodic(15*60*1000L).build())!=JobScheduler.RESULT_SUCCESS)throw new IllegalStateException("Unable to register durable queue recovery");
    }
    static void wake(Context c){
        JobScheduler scheduler=(JobScheduler)c.getSystemService(Context.JOB_SCHEDULER_SERVICE);
        if(scheduler.schedule(new JobInfo.Builder(IMMEDIATE,new ComponentName(c,SourceJobService.class)).setPersisted(true).setMinimumLatency(1L).setOverrideDeadline(1000L).build())!=JobScheduler.RESULT_SUCCESS)throw new IllegalStateException("Queued command retained; immediate worker scheduling failed");
    }
    @Override public boolean onStartJob(JobParameters params){
        // Recovery and immediate invocations can coexist; SQLite serializes
        // actual state+job commits; separate lifecycle invocations are retained.
        ExecutorService worker=Executors.newSingleThreadExecutor();
        synchronized(this){if(executor!=null){worker.shutdownNow();return false;}executor=worker;activeJob=params.getJobId();
            running=worker.submit(()->{try(StateStore store=new StateStore(this,new AppModel(this))){
                while(!Thread.currentThread().isInterrupted()&&store.processOne()){}
            }catch(InterruptedException stopped){Thread.currentThread().interrupt();}
            catch(Exception failure){try(StateStore store=new StateStore(this,new AppModel(this))){store.rememberFailure(failure.getMessage()==null?"Original worker failure":failure.getMessage());}catch(Exception ignored){Log.e("OriginalState","Could not retain worker failure",ignored);}}
            finally{synchronized(this){if(executor==worker){executor=null;running=null;activeJob=-1;jobFinished(params,false);}worker.shutdown();}}});
        }return true;
    }
    @Override public synchronized boolean onStopJob(JobParameters params){if(activeJob!=params.getJobId())return false;if(running!=null)running.cancel(true);if(executor!=null)executor.shutdownNow();running=null;executor=null;activeJob=-1;return true;}
}
