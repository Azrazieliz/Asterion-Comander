package com.asterion.control;

import org.json.JSONObject;

/** Host resource admission, separate from permissions, evidence and cognition.
 * Concurrency changes under actual device pressure; task lifetime and required
 * reasoning correctness do not acquire an arbitrary ceiling. */
public final class ControlAttentionPolicy {
    private ControlAttentionPolicy() {}
    public static final class Decision {
        public final boolean admitted;
        public final String reason,effort;
        public final int workerLimit;
        public final long availableBytes;
        Decision(boolean admitted,String reason,String effort,int workers,long available){
            this.admitted=admitted;this.reason=reason;this.effort=effort;this.workerLimit=workers;this.availableBytes=available;
        }
        public JSONObject json()throws Exception{return new JSONObject().put("admitted",admitted).put("reason",reason)
            .put("effort",effort).put("workerLimit",workerLimit).put("availableMemoryBytes",availableBytes);}
    }
    public static Decision assess(JSONObject health,JSONObject task,long reservedBytes,int active,int requestedLimit,long now){
        if(health==null)health=new JSONObject();if(task==null)task=new JSONObject();
        String effort=task.optString("effort","ultra");
        if(!task.has("effort")&&task.optDouble("difficulty",1)<.1&&task.optDouble("uncertainty",1)<.05&&task.optDouble("consequence",1)<.1)effort="standard";
        int workers=Math.max(1,requestedLimit);
        long observed=number(health,"observedAt","observed_at_ms",0);
        boolean stale=observed>0&&(observed>now+5000||now-observed>120000);if(stale)workers=1;
        int thermal=(int)number(health,"thermalStatus","thermal_status",-1),battery=(int)number(health,"batteryPercent","battery_percent",-1);
        boolean charging=bool(health,"charging","charging",false),foreground=task.optBoolean("foreground",false);
        // A task originally launched from a visible screen does not retain
        // that battery-reserve exception after the UI is actually hidden.
        if(health.optBoolean("device_observation_required",false))foreground&=health.optBoolean("foreground",false);
        boolean pressure=bool(health,"foregroundPressure","foreground_pressure",false)||health.optBoolean("memory_pressure",false);
        boolean saver=bool(health,"powerSave","power_save",false);
        long runtimeFree=Math.max(0,Runtime.getRuntime().maxMemory()-(Runtime.getRuntime().totalMemory()-Runtime.getRuntime().freeMemory()));
        long available=number(health,"availableMemoryBytes","available_memory_bytes",runtimeFree);
        long reserve=number(health,"reserveMemoryBytes","reserve_memory_bytes",0),need=task.optLong("memoryBytes",0);
        long usable=Math.max(0,available-Math.max(0,reserve));
        // Production local-host admission requires an actual fresh physical
        // sample. Test/legacy callers without this contract keep their
        // previous conservative behavior; missing or stale telemetry is
        // never permission to start/restart a production worker.
        if(health.optBoolean("device_observation_required",false)&&
            (!health.optBoolean("device_observation_available",false)||observed<=0||stale))
            return new Decision(false,"device_unavailable",effort,1,usable);
        if(!bool(health,"deviceAvailable","device_available",true))return new Decision(false,"device_unavailable",effort,workers,usable);
        if(thermal>=4)return new Decision(false,"thermal_critical",effort,1,usable);
        if(thermal>=3||pressure||saver||(battery>=0&&battery<=20&&!charging))workers=1;
        if(battery>=0&&battery<=10&&!charging&&!foreground)return new Decision(false,"battery_reserve",effort,workers,usable);
        if(need<0||reservedBytes<0||need>usable||reservedBytes>usable-need)return new Decision(false,"memory_pressure",effort,workers,usable);
        if(active>=workers)return new Decision(false,"worker_capacity",effort,workers,usable);
        return new Decision(true,stale?"conservative_stale_telemetry":"admitted",effort,workers,usable);
    }
    public static double priority(JSONObject task,long now){return task.optInt("priority",0)+(task.optBoolean("foreground",false)?100d:0d)
        +Math.log1p(Math.max(0,now-task.optLong("createdAt",now))/1000d);}
    private static long number(JSONObject value,String camel,String snake,long fallback){return value.has(camel)?value.optLong(camel,fallback):value.optLong(snake,fallback);}
    private static boolean bool(JSONObject value,String camel,String snake,boolean fallback){return value.has(camel)?value.optBoolean(camel,fallback):value.optBoolean(snake,fallback);}
}
