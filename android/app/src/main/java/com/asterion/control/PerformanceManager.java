package com.asterion.control;

import android.app.ActivityManager;
import android.content.Context;
import android.content.Intent;
import android.content.IntentFilter;
import android.content.SharedPreferences;
import android.os.BatteryManager;
import android.os.PowerManager;
import android.os.SystemClock;
import org.json.JSONObject;

/**
 * Active, bounded Android Control resource manager.
 *
 * It changes REAL app workloads: screenshot encoding cadence/quality and
 * optional observation sampling. Never force-stops unrelated applications,
 * changes CPU/GPU clocks, erases user data or pauses checkpoint/voice/control.
 */
final class PerformanceManager {
  private static final String PREFS="performance_manager";
  private static volatile int captureIntervalMs=90, jpegQuality=62;
  private static volatile long observationIntervalMs=3000;
  private static volatile String activeMode="automatic",reason="normal";
  private static volatile int lastThermal=-1;
  private static volatile long lastSampleElapsed=0,lastActionMs=0;
  private static volatile long lastAvailable=0,lastTotal=0;
  private static volatile boolean lastLowMemory=false;
  private static volatile int lastBattery=-1;
  private static final long SAMPLE_INTERVAL_MS=5000;
  private static final PerformancePolicy.Governor governor=new PerformancePolicy.Governor();
  private static CaptureService.Metrics previousCapture;
  private static PerformancePolicy.Measurement measured=PerformancePolicy.measure(false,false,0,0,0,0,0);
  private static long measuredWindowMs=0,boostElapsedDeadline=0,lastPressureSampleElapsed=-1;
  private static boolean memoryKnown=false;
  private static final long BOOST_DURATION_MS=PerformancePolicy.BOOST_MS;
  private static final String[] MODES={"automatic","foreground","full","quiet"};
  private PerformanceManager(){}

  private static SharedPreferences prefs(Context c){
    return c.getApplicationContext().getSharedPreferences(PREFS,Context.MODE_PRIVATE);
  }
  private static boolean valid(String mode){
    if(mode==null)return false;
    for(String item:MODES)if(item.equals(mode))return true;
    return false;
  }
  static int captureIntervalMs(){return captureIntervalMs;}
  static int jpegQuality(){return jpegQuality;}
  static long observationIntervalMs(){return observationIntervalMs;}

  static synchronized JSONObject setMode(Context c,String mode)throws Exception{
    if(!valid(mode))throw new IllegalArgumentException("Unsupported performance mode");
    if(!prefs(c).edit().putString("mode",mode).remove("temporary_until")
       .remove("temporary_started").commit())throw new IllegalStateException("Performance preference unavailable");
    boostElapsedDeadline=0;
    lastSampleElapsed=0;
    sample(c,true);
    return status(c);
  }
  static synchronized JSONObject prioritizeForegroundNow(Context c)throws Exception{
    long started=System.currentTimeMillis(),until=started+BOOST_DURATION_MS;
    // Keep the user's selected base mode. A temporary override never changes
    // it, and elapsed time prevents wall-clock rollback extending a live boost.
    if(!prefs(c).edit().putLong("temporary_started",started)
      .putLong("temporary_until",until).commit())throw new IllegalStateException("Performance preference unavailable");
    boostElapsedDeadline=SystemClock.elapsedRealtime()+BOOST_DURATION_MS;
    lastSampleElapsed=0;
    sample(c,true);
    return status(c);
  }
  static synchronized void tick(Context c){
    sample(c,false);
  }
  private static void tune(int interval,int quality,long observation,String mode,String because){
    if(interval!=captureIntervalMs||quality!=jpegQuality||
       observation!=observationIntervalMs||!mode.equals(activeMode)||!because.equals(reason)){
      captureIntervalMs=interval;
      jpegQuality=quality;
      observationIntervalMs=observation;
      activeMode=mode;
      reason=because;
      lastActionMs=System.currentTimeMillis();
    }
  }
  private static void sample(Context c,boolean force){
    long now=SystemClock.elapsedRealtime(),wall=System.currentTimeMillis();
    SharedPreferences p=prefs(c);
    String mode=p.getString("mode","automatic");
    if(!valid(mode))mode="automatic";
    long until=p.getLong("temporary_until",0),started=p.getLong("temporary_started",0);
    boolean boost=PerformancePolicy.boostActive(started,until,wall)&&
      (boostElapsedDeadline==0||now<boostElapsedDeadline);
    boolean expired=until>0&&!boost;
    if(expired){
      SharedPreferences.Editor cleanup=p.edit().remove("temporary_until").remove("temporary_started");
      // Legacy builds replaced the permanent mode with foreground. Its
      // previous setting was not retained; preserve the legacy expiry behavior.
      if(started==0&&"foreground".equals(mode)){mode="automatic";cleanup.putString("mode",mode);}
      cleanup.apply();boostElapsedDeadline=0;
    }
    if(boost){
      if(boostElapsedDeadline==0)boostElapsedDeadline=now+(until-wall);
      mode="foreground";
    }
    if(!force&&!expired&&lastSampleElapsed>0&&now-lastSampleElapsed<SAMPLE_INTERVAL_MS)return;
    lastSampleElapsed=now;

    PowerManager power=(PowerManager)c.getSystemService(Context.POWER_SERVICE);
    int thermal=power==null?-1:power.getCurrentThermalStatus();
    ActivityManager activity=(ActivityManager)c.getSystemService(Context.ACTIVITY_SERVICE);
    ActivityManager.MemoryInfo memory=new ActivityManager.MemoryInfo();
    if(activity!=null)activity.getMemoryInfo(memory);
    memoryKnown=activity!=null&&memory.totalMem>0&&memory.availMem>=0&&memory.availMem<=memory.totalMem;
    boolean pressure=memoryKnown&&(memory.lowMemory||
      (double)memory.availMem/memory.totalMem<0.12);
    Intent battery=c.registerReceiver(null,new IntentFilter(Intent.ACTION_BATTERY_CHANGED));
    int level=battery==null?-1:battery.getIntExtra(BatteryManager.EXTRA_LEVEL,-1);
    int scale=battery==null?-1:battery.getIntExtra(BatteryManager.EXTRA_SCALE,-1);
    int percent=level>=0&&scale>0?level*100/scale:-1;
    boolean plugged=battery!=null&&battery.getIntExtra(BatteryManager.EXTRA_PLUGGED,0)!=0;

    lastThermal=thermal;lastAvailable=memory.availMem;lastTotal=memory.totalMem;
    lastLowMemory=pressure;lastBattery=percent;

    CaptureService.Metrics capture=CaptureService.metrics();
    if(previousCapture==null||!capture.active||capture.generation!=previousCapture.generation){
      measured=PerformancePolicy.measure(false,false,0,0,0,0,0);
      measuredWindowMs=0;previousCapture=capture;
    }else if(capture.elapsed-previousCapture.elapsed>=1000L){
      measuredWindowMs=capture.elapsed-previousCapture.elapsed;
      measured=PerformancePolicy.measure(capture.active,previousCapture.active,capture.generation,
        previousCapture.generation,measuredWindowMs,capture.frames-previousCapture.frames,
        capture.encodeMillis-previousCapture.encodeMillis);
      previousCapture=capture;
    }
    // A user mode, pressure ceiling and measured encoder load are combined;
    // a safety limit can never increase a previously quieter workload.
    boolean distinctPressureSample=lastPressureSampleElapsed<0||
      now-lastPressureSampleElapsed>=SAMPLE_INTERVAL_MS;
    if(distinctPressureSample)lastPressureSampleElapsed=now;
    PerformancePolicy.Budget budget=governor.update(mode,thermal,memoryKnown,pressure,
      percent>=0&&percent<15&&!plugged,capture.generation,
      distinctPressureSample&&measured.available?measured.meanEncodeMs:Double.NaN,distinctPressureSample);
    tune(budget.interval,budget.quality,budget.observation,mode,budget.reason);
  }

  static synchronized JSONObject status(Context c)throws Exception{
    sample(c,false);
    long until=prefs(c).getLong("temporary_until",0);
    CaptureService.Metrics capture=CaptureService.metrics();
    boolean sampleValid=measured.available&&previousCapture!=null&&capture.active&&
      capture.generation==previousCapture.generation&&
      capture.elapsed-previousCapture.elapsed<=2*SAMPLE_INTERVAL_MS;
    return new JSONObject()
      .put("ok",true).put("requested_mode",prefs(c).getString("mode","automatic"))
      .put("effective_mode",activeMode)
      .put("measurement_available",sampleValid)
      .put("measurement_window_ms",sampleValid?measuredWindowMs:0)
      .put("measured_fps",sampleValid?measured.fps:JSONObject.NULL)
      .put("mean_encode_ms",sampleValid&&Double.isFinite(measured.meanEncodeMs)?measured.meanEncodeMs:JSONObject.NULL)
      .put("capture_encode_duty_percent",sampleValid?measured.encodeDutyPercent:JSONObject.NULL)
      .put("memory_measurement_available",memoryKnown)
      .put("reason",reason)
      .put("capture_interval_ms",captureIntervalMs)
      .put("jpeg_quality",jpegQuality)
      .put("observation_interval_ms",observationIntervalMs)
      .put("last_applied_at_ms",lastActionMs)
      .put("temporary_until_ms",until)
      .put("thermal_status",lastThermal)
      .put("memory_pressure",lastLowMemory)
      .put("available_memory_bytes",lastAvailable)
      .put("total_memory_bytes",lastTotal)
      .put("battery_percent",lastBattery)
      .put("capture_active",capture.active)
      .put("frames_encoded",capture.frames)
      .put("frames_skipped",capture.skipped)
      .put("last_encode_ms",capture.active?capture.lastEncodeMs:JSONObject.NULL)
      .put("direct_control_preserved",true)
      .put("voice_and_cycles_preserved",true)
      .put("system_clock_control",false)
      .put("other_app_process_control",false);
  }
}
