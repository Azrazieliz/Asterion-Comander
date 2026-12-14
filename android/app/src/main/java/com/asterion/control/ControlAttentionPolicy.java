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
        final long observed,thermal,battery,available,reserve,need;
        long runtimeFree=Math.max(0,Runtime.getRuntime().maxMemory()-(Runtime.getRuntime().totalMemory()-Runtime.getRuntime().freeMemory()));
        try{
            observed=number(health,"observedAt","observed_at_ms",0);
            thermal=number(health,"thermalStatus","thermal_status",-1);
            battery=number(health,"batteryPercent","battery_percent",-1);
            available=number(health,"availableMemoryBytes","available_memory_bytes",runtimeFree);
            reserve=number(health,"reserveMemoryBytes","reserve_memory_bytes",0);
            need=number(task,"memoryBytes","memoryBytes",0);
        }catch(IllegalArgumentException invalid){return new Decision(false,"invalid_resource_telemetry",effort,1,0);}
        // Compare positive timestamps by direction; adding a tolerance to the
        // clock can overflow. Do not narrow telemetry and wrap critical heat.
        boolean stale=observed>0&&!freshTimestamp(observed,now);if(stale)workers=1;
        boolean charging=bool(health,"charging","charging",false),foreground=task.optBoolean("foreground",false);
        boolean pressure=bool(health,"foregroundPressure","foreground_pressure",false)||health.optBoolean("memory_pressure",false);
        boolean saver=bool(health,"powerSave","power_save",false);
        // Clamp before subtraction: a negative reported capacity plus a
        // positive reserve must not wrap into an enormous allocation grant.
        long capacity=Math.max(0,available);
        long usable=capacity-Math.min(capacity,Math.max(0,reserve));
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
    private static boolean freshTimestamp(long observed,long now){
        return observed>0&&now>=0&&(observed>now?observed-now<=5000:now-observed<=120000);
    }
    /** Resource renewal requires a fresh exact integer observation, never a coerced timestamp. */
    static boolean freshObservation(JSONObject health,long now){
        if(health==null)return false;
        try{return freshTimestamp(number(health,"observedAt","observed_at_ms",0),now);}
        catch(IllegalArgumentException malformed){return false;}
    }
    private static long number(JSONObject value,String camel,String snake,long fallback){
        String field=value.has(camel)?camel:value.has(snake)?snake:null;
        if(field==null)return fallback;
        Object raw=value.opt(field);
        if(raw instanceof Byte||raw instanceof Short||raw instanceof Integer||raw instanceof Long)
            return ((Number)raw).longValue();
        if(raw instanceof java.math.BigInteger)try{return ((java.math.BigInteger)raw).longValueExact();}
        catch(ArithmeticException overflow){throw new IllegalArgumentException("resource_integer_out_of_range:"+field,overflow);}
        throw new IllegalArgumentException("resource_integer_required:"+field);
    }
    private static boolean bool(JSONObject value,String camel,String snake,boolean fallback){return value.has(camel)?value.optBoolean(camel,fallback):value.optBoolean(snake,fallback);}
}
