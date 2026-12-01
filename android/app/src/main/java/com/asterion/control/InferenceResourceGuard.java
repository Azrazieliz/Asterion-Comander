package com.asterion.control;

import android.content.Context;
import android.os.PowerManager;
import java.io.BufferedReader;
import java.io.FileReader;
import java.io.IOException;
import java.util.concurrent.*;
import java.util.concurrent.atomic.AtomicReference;
import org.json.JSONException;
import org.json.JSONObject;

/** Observe Android resource pressure even before first token. Never kill other
 * apps, change clocks, or lower the signed allocation estimate. */
final class InferenceResourceGuard implements AutoCloseable {
    private static final ScheduledExecutorService WATCH=
        Executors.newSingleThreadScheduledExecutor(r->{Thread t=new Thread(r,"asterion-ai-resource");t.setDaemon(true);return t;});
    private final AtomicReference<String> failure=new AtomicReference<>("");
    private final ScheduledFuture<?> future;
    private volatile boolean closed;
    private long minAvailable=Long.MAX_VALUE,peakRssKib,lastRssKib;
    private int samples,rssSamples,maxThermal=-1;
    InferenceResourceGuard(Context c,InferenceGate gate,InferenceGate.Request request){
        Context app=c.getApplicationContext();
        record(new OnDeviceModelResources(app));
        future=WATCH.scheduleWithFixedDelay(()->{
            if(closed||request.isCancelled()||!failure.get().isEmpty())return;
            try{
                OnDeviceModelResources sample=new OnDeviceModelResources(app);
                record(sample);
                String reason=(sample.memory.lowMemory||sample.memory.availMem<ModelMemoryPolicy.MIN_RESERVE)?"android_memory_pressure":
                    sample.thermalStatus>=PowerManager.THERMAL_STATUS_SEVERE?"android_thermal_pressure":"";
                if(!reason.isEmpty()&&!closed&&failure.compareAndSet("",reason))
                    gate.abortActive(request);
            }catch(RuntimeException ignored){
                // Failed observation is not permission to increase allocations.
            }
        },1000,1000,TimeUnit.MILLISECONDS);
    }
    private static long residentKib(){
        try(BufferedReader status=new BufferedReader(new FileReader("/proc/self/status"))){
            for(String line;(line=status.readLine())!=null;){
                if(line.startsWith("VmRSS:")){
                    String[] fields=line.substring(6).trim().split("\\s+");
                    if(fields.length==2&&"kB".equals(fields[1]))return Long.parseLong(fields[0]);
                }
            }
        }catch(IOException|NumberFormatException|SecurityException unavailable){/* No RSS sample. */}
        return -1;
    }
    private synchronized void record(OnDeviceModelResources sample){
        if(closed)return;
        samples++;
        minAvailable=Math.min(minAvailable,sample.memory.availMem);
        maxThermal=Math.max(maxThermal,sample.thermalStatus);
        long rss=residentKib();
        if(rss>=0){
            rssSamples++;
            peakRssKib=Math.max(peakRssKib,rss);
            lastRssKib=rss;
        }
    }
    synchronized JSONObject evidence(OnDeviceModelResources end)throws JSONException{
        record(end);
        return new JSONObject().put("samples",samples).put("sample_interval_ms",1000)
            .put("minimum_android_available_bytes",minAvailable).put("highest_thermal_status",maxThermal)
            .put("process_rss_samples",rssSamples)
            .put("process_peak_rss_kib_sampled",rssSamples==0?JSONObject.NULL:peakRssKib)
            .put("process_rss_kib_after",rssSamples==0?JSONObject.NULL:lastRssKib);
    }
    String failure(){return failure.get();}
    void check(){
        String reason=failure();
        if(!reason.isEmpty())throw new IllegalStateException(reason);
    }
    @Override public void close(){closed=true;future.cancel(false);}
}
