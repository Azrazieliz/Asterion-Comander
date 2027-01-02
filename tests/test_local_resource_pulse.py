"""Actual local resource lifecycle and policy against inert Android telemetry doubles."""
from pathlib import Path
import shutil
import subprocess
import tempfile
import unittest

ROOT=Path(__file__).resolve().parents[1]
SRC=ROOT/"android/app/src/main/java/com/asterion/control"

class LocalResourcePulseTests(unittest.TestCase):
    def test_foreground_owned_lifecycle_actual_sampling_and_denials(self):
        if not shutil.which("javac") or not shutil.which("java"):self.skipTest("JVM toolchain unavailable")
        runtime=(SRC/"ControlCognitionRuntime.java").read_text()
        body=runtime[runtime.index("    private boolean hostOwnerPresent(){"):runtime.index("    static void serviceAvailability(")]
        body+=runtime[runtime.index("    private void availabilityChanged(){"):runtime.index("    private void observeImplementation()")]
        scheduler=(SRC/"ControlCognitiveTasks.java").read_text()
        stop=scheduler[scheduler.index("    synchronized java.util.List<String> suspendedNativeInvocations()"):scheduler.index("    public void updateHealth(JSONObject")]
        with tempfile.TemporaryDirectory() as temp:
            path=Path(temp)
            stubs={
                "org/json/JSONObject.java":'''package org.json;
public class JSONObject extends java.util.HashMap<String,Object>{
 public JSONObject put(String k,Object v){super.put(k,v);return this;}
 public Object opt(String k){return get(k);}
 public boolean has(String k){return containsKey(k);}
 public long optLong(String k,long fallback){return get(k) instanceof Number n?n.longValue():fallback;}
 public long optLong(String k){return optLong(k,0);}
 public int optInt(String k,int fallback){return (int)optLong(k,fallback);}
 public int getInt(String k){return (int)optLong(k,0);}
 public double optDouble(String k,double fallback){return get(k) instanceof Number n?n.doubleValue():fallback;}
 public boolean optBoolean(String k,boolean fallback){return get(k) instanceof Boolean b?b:fallback;}
 public boolean optBoolean(String k){return optBoolean(k,false);}
 public String optString(String k,String fallback){return get(k) instanceof String s?s:fallback;}
 public String optString(String k){return optString(k,"");}
}''',
                "android/os/SystemClock.java":'''package android.os; public class SystemClock{public static long elapsedRealtime(){return System.nanoTime()/1000000;}}''',
            }
            for name,text in stubs.items():
                target=path/name;target.parent.mkdir(parents=True,exist_ok=True);target.write_text(text)
            fixture=path/"ResourceHost.java"
            fixture.write_text('''package com.asterion.control;
import org.json.JSONObject;
import java.util.*;
import java.util.concurrent.*;
import java.util.concurrent.atomic.*;
class Context{
 static final String ACTIVITY_SERVICE="activity",BATTERY_SERVICE="battery",POWER_SERVICE="power";
 Object getSystemService(String service){return switch(service){case "activity"->new ActivityManager();case "battery"->new BatteryManager();default->new PowerManager();};}
}
class ActivityManager {
 static volatile boolean unavailable;
 static volatile long available=1000000000;
 static class MemoryInfo{long availMem,totalMem,threshold;boolean lowMemory;}
 void getMemoryInfo(MemoryInfo info){if(unavailable)throw new IllegalStateException();info.availMem=available;info.totalMem=2000000000;info.threshold=100000000;}
}
class BatteryManager{
 static final int BATTERY_PROPERTY_CAPACITY=1;
 static volatile int percent=80;
 static volatile boolean charging;
 int getIntProperty(int property){return percent;}
 boolean isCharging(){return charging;}
}
class PowerManager {
 static volatile int temperature;
 static volatile boolean saver;
 int getCurrentThermalStatus(){return temperature;}
 boolean isPowerSaveMode(){return saver;}
 boolean isInteractive(){return true;}
}
class NativeControlKernel{
 static boolean available(){return true;}
 static JSONObject call(JSONObject request){return new JSONObject();}
}
class ResourceTasks{
 volatile boolean available;
 volatile JSONObject health=new JSONObject();
 volatile String decision="unset";
 volatile int samples;
 final List<String> events=Collections.synchronizedList(new ArrayList<>());
 void updateHealth(JSONObject telemetry){health=telemetry;samples++;events.add("sample");assess();}
 void setExecutionAvailable(boolean active){available=active;events.add(active?"enable":"disable");assess();}
 void assess(){decision=available?ControlAttentionPolicy.assess(health,new JSONObject().put("memoryBytes",1000),0,0,4,System.currentTimeMillis()).reason:"host_closed";}
}
class ExactStops{
 final Map<String,Execution> active=new HashMap<>();
 final Map<String,JSONObject> tasks=new HashMap<>();
 record Execution(String id,long attempt){}
'''+stop+'''
}
public class ResourceHost{
 // Accelerated test clock; production uses the existing 3-second cadence.
 static final long RESOURCE_SAMPLE_MS=20;
 final Object resourceGate=new Object(),nativeResourceSignalGate=new Object();
 final AtomicBoolean hostActive=new AtomicBoolean();
 final AtomicInteger visibleOwners=new AtomicInteger();
 final IdentityHashMap<Object,Boolean> overlayResourceOwners=new IdentityHashMap<>();
 record OverlayResourcePresence(int attached,int visible){}
 volatile OverlayResourcePresence overlayResourcePresence=new OverlayResourcePresence(0,0);
 boolean serviceAvailable=false;
 final Context app=new Context();
 final ResourceTasks tasks=new ResourceTasks();
 final ControlResourcePulse resourcePulse=new ControlResourcePulse(RESOURCE_SAMPLE_MS,this::observeActiveResources);
 volatile JSONObject health=new JSONObject();
 volatile String persistenceIssue="";
 long lastHealthSample=-1;
 int nativeThermal=-1;
 void recoverPendingDeletions(){}
 void scheduleStorageRecovery(){}
 void scheduleReviewedGoalRecovery(){}
 void changed(){}
 void signalSuspendedWork(){}
'''+body+'''
 static void check(boolean value,String reason){if(!value)throw new AssertionError(reason);}
 static void await(java.util.function.BooleanSupplier value,String reason)throws Exception{
    long end=System.nanoTime()+TimeUnit.SECONDS.toNanos(2);
    while(!value.getAsBoolean()&&System.nanoTime()<end)Thread.sleep(4);
    check(value.getAsBoolean(),reason);
 }
 public static void main(String[] args)throws Exception{
    ResourceHost host=new ResourceHost();
    try{
       check(!host.serviceAvailable&&!host.hostActive.get(),"no transport or host authority");
       host.visibleOwners.incrementAndGet();host.availabilityChanged();
       check(host.tasks.events.size()>=2&&host.tasks.events.get(0).equals("sample")&&host.tasks.events.get(1).equals("enable"),"actual sample precedes host admission");
       check(host.tasks.available&&host.tasks.decision.equals("admitted"),"healthy foreground-only host admits");
       PowerManager.saver=true;
       await(()->host.tasks.health.optBoolean("power_save"),"local sample observes battery saver without service");
       check(ControlAttentionPolicy.assess(host.tasks.health,new JSONObject(),0,1,4,System.currentTimeMillis()).reason.equals("worker_capacity"),"power saver limits real concurrent work");
       PowerManager.saver=false;PowerManager.temperature=4;
       await(()->host.tasks.decision.equals("thermal_critical"),"local pulse delivers live severe thermal restriction");
       PowerManager.temperature=0;BatteryManager.percent=9;
       await(()->host.tasks.decision.equals("battery_reserve"),"local pulse delivers low battery background restriction");
       JSONObject originallyForeground=new JSONObject().put("foreground",true).put("memoryBytes",1000);
       check(ControlAttentionPolicy.assess(host.tasks.health,originallyForeground,0,0,4,System.currentTimeMillis()).admitted,"current foreground exception retained");
       host.serviceAvailable=true;host.visibleOwners.decrementAndGet();host.availabilityChanged();
       check(host.tasks.available&&!host.tasks.health.optBoolean("foreground")&&!ControlAttentionPolicy.assess(host.tasks.health,originallyForeground,0,0,4,System.currentTimeMillis()).admitted,"originally foreground task loses battery exception immediately when actual UI closes");
       host.serviceAvailable=false;host.visibleOwners.incrementAndGet();host.availabilityChanged();
       BatteryManager.percent=80;ActivityManager.available=50000000;
       await(()->host.tasks.decision.equals("memory_pressure"),"local pulse delivers physical RAM restriction");
       ActivityManager.available=1000000000;ActivityManager.unavailable=true;
       await(()->host.tasks.decision.equals("device_unavailable")&&!host.tasks.health.optBoolean("device_observation_available"),"missing sample denies production readmission");
       ActivityManager.unavailable=false;
       await(()->host.tasks.decision.equals("admitted"),"fresh healthy sample readmits existing queue");
       host.visibleOwners.decrementAndGet();host.availabilityChanged();
       check(!host.tasks.available,"retired foreground host closes execution");
       int samples=host.tasks.samples;Thread.sleep(100);
       check(host.tasks.samples==samples,"inactive local pulse cannot publish another observation");
       PowerManager.temperature=4;host.visibleOwners.incrementAndGet();host.availabilityChanged();
       check(host.tasks.available&&host.tasks.decision.equals("thermal_critical"),"reactivation samples before stale healthy admission");
       host.visibleOwners.decrementAndGet();host.availabilityChanged();
       Object overlay=new Object(),staleOverlay=new Object();PowerManager.temperature=0;BatteryManager.percent=9;
       host.attachOverlayResourceOwner(overlay);
       check(host.tasks.available&&!host.foregroundOwnerPresent()&&host.tasks.decision.equals("battery_reserve"),"hidden overlay retains host, not foreground exception");
       host.setOverlayResourceForeground(overlay,true);
       check(host.foregroundOwnerPresent()&&ControlAttentionPolicy.assess(host.tasks.health,originallyForeground,0,0,4,System.currentTimeMillis()).admitted,"visible interactive overlay may express current foreground");
       host.setOverlayResourceForeground(overlay,false);
       host.setOverlayResourceForeground(staleOverlay,true);
       check(host.tasks.available&&!host.foregroundOwnerPresent()&&!ControlAttentionPolicy.assess(host.tasks.health,originallyForeground,0,0,4,System.currentTimeMillis()).admitted,"hidden/passive or stale overlay cannot keep foreground battery exception");
       host.detachOverlayResourceOwner(overlay);
       check(!host.tasks.available,"retired overlay cannot keep host alive alone");
       JSONObject old=new JSONObject().put("device_observation_required",true).put("device_observation_available",true)
          .put("observed_at_ms",System.currentTimeMillis()-180000).put("available_memory_bytes",1000000000);
       check(!ControlAttentionPolicy.assess(old,new JSONObject(),0,0,4,System.currentTimeMillis()).admitted,"stale required production telemetry denies admission");
       JSONObject missing=new JSONObject().put("device_observation_required",true);
       check(!ControlAttentionPolicy.assess(missing,new JSONObject(),0,0,4,System.currentTimeMillis()).admitted,"missing required production telemetry denies admission");
       check(ControlAttentionPolicy.assess(new JSONObject(),new JSONObject(),0,0,4,System.currentTimeMillis()).admitted,"existing legacy fixture semantics retained");
       ExactStops exact=new ExactStops();
       exact.active.put("original:work",new ExactStops.Execution("original:work",2));
       exact.tasks.put("original:work",new JSONObject().put("requestedControl","suspend").put("attempts",2));
       exact.active.put("successor",new ExactStops.Execution("successor",3));
       exact.tasks.put("successor",new JSONObject().put("requestedControl","suspend").put("attempts",4));
       exact.active.put("owner-pause",new ExactStops.Execution("owner-pause",1));
       exact.tasks.put("owner-pause",new JSONObject().put("requestedControl","pause").put("attempts",1));
       check(exact.suspendedNativeInvocations().equals(List.of("work:original:work:2")),"only exact active suspension attempt selected");
    }finally{host.resourcePulse.close();}
 }
}
''',encoding="utf-8")
            sources=[str(SRC/"ControlResourcePulse.java"),str(SRC/"ControlAttentionPolicy.java"),str(fixture)]
            sources.extend(str(path/name) for name in stubs)
            subprocess.run(["javac","-d",temp,*sources],check=True,timeout=30)
            subprocess.run(["java","-cp",temp,"com.asterion.control.ResourceHost"],check=True,timeout=20)

    def test_actual_production_resource_lifecycle_and_exact_stop_path(self):
        runtime=(SRC/"ControlCognitionRuntime.java").read_text()
        actual=runtime[runtime.index("private void availabilityChanged(){"):runtime.index("private void observeImplementation()")]
        self.assertIn("resourcePulse.setActive(available)",actual)
        self.assertIn("observed=sampleDeviceHealthLocked(!previously||health.optBoolean",actual)
        self.assertLess(actual.index("observed=sampleDeviceHealthLocked(!previously||health.optBoolean"),actual.index("tasks.setExecutionAvailable(true)"))
        self.assertIn("tasks.updateHealth(observed)",actual)
        self.assertIn("power.isPowerSaveMode()",actual)
        stop=runtime[runtime.index("private void signalSuspendedWork()"):runtime.index("private long resourceReservation(")]
        self.assertNotIn("tasks.snapshot()",stop)
        self.assertIn("tasks.suspendedNativeInvocations()",stop)
        self.assertIn("invocation.equals(nativeCalls.get(taskId))",stop)
        recovery=runtime[runtime.index("private synchronized void recoverWorkAdmission()"):runtime.index("private void scheduleStorageRecovery()")]
        self.assertLess(recovery.index("sampleDeviceHealthLocked(false)"),recovery.index("tasks.setExecutionAvailable(available)"))


if __name__=="__main__":unittest.main()
