package com.asterion.control;

import java.math.BigInteger;
import java.math.BigDecimal;
import org.json.JSONObject;

/** Actual production admission against genuine JSON-java core; no device claim. */
public final class EH01ResourceAdmissionRegressionTest {
    private static int cases;
    private static final long NOW = 1700000000000L;
    private static JSONObject health() {
        return new JSONObject().put("observed_at_ms", NOW).put("available_memory_bytes", 1024L)
            .put("reserve_memory_bytes", 24L).put("battery_percent", 70).put("thermal_status", 0).put("charging", false);
    }
    private static JSONObject task() { return new JSONObject().put("memoryBytes", 256L); }
    private static ControlAttentionPolicy.Decision assess(JSONObject health, JSONObject task) {
        return ControlAttentionPolicy.assess(health, task, 0, 0, 4, NOW);
    }
    private static void require(boolean value, String message) { cases++; if (!value) throw new AssertionError(message); }
    private static void reject(JSONObject health, JSONObject task, String reason) {
        var result=assess(health,task);
        require(!result.admitted && reason.equals(result.reason), "Expected " + reason + ", got " + result.admitted + "/" + result.reason);
    }
    private static void existingBoundaries() {
        var normal=assess(health(),task());
        require(normal.admitted && normal.availableBytes==1000 && normal.workerLimit==4 && "ultra".equals(normal.effort),"Ordinary exact telemetry failed");
        reject(health().put("available_memory_bytes",Long.MIN_VALUE).put("reserve_memory_bytes",1),task(),"memory_pressure");
        reject(health().put("available_memory_bytes",100).put("reserve_memory_bytes",Long.MAX_VALUE),task(),"memory_pressure");
        reject(health().put("thermal_status",1L<<32),task(),"thermal_critical");
        var boundary=ControlAttentionPolicy.assess(health().put("observed_at_ms",Long.MAX_VALUE),task(),0,0,4,Long.MAX_VALUE-1000);
        require(boundary.admitted && boundary.workerLimit==4,"Fresh near-boundary clock rejected");
        var expired=ControlAttentionPolicy.assess(health().put("observed_at_ms",Long.MAX_VALUE-121000),task(),0,0,4,Long.MAX_VALUE);
        require(expired.admitted && expired.workerLimit==1,"Stale clock ignored");
    }
    private static void malformedTelemetry() {
        reject(health().put("thermal_status",new BigInteger("18446744073709551616")),task(),"invalid_resource_telemetry");
        reject(health().put("available_memory_bytes",new BigInteger("18446744073709552640")),task(),"invalid_resource_telemetry");
        reject(health().put("available_memory_bytes","not telemetry"),task(),"invalid_resource_telemetry");
        reject(health().put("reserve_memory_bytes",new BigDecimal("24.9")),task(),"invalid_resource_telemetry");
        reject(health().put("battery_percent",JSONObject.NULL),task(),"invalid_resource_telemetry");
        reject(health(),task().put("memoryBytes",new BigDecimal("256.1")),"invalid_resource_telemetry");
        reject(health(),task().put("memoryBytes","256"),"invalid_resource_telemetry");
        reject(health().put("observed_at_ms",new BigInteger("18446744073709551616")),task(),"invalid_resource_telemetry");
        require(!ControlAttentionPolicy.freshObservation(health().put("observed_at_ms",Long.toString(NOW)),NOW),"Coerced renewal observation accepted");
        require(ControlAttentionPolicy.freshObservation(health().put("observed_at_ms",Long.MAX_VALUE),Long.MAX_VALUE-1000),"Fresh boundary observation lost");
        require(!ControlAttentionPolicy.freshObservation(health().put("observed_at_ms",Long.MAX_VALUE-121000),Long.MAX_VALUE),"Stale renewal observation accepted");
        require(assess(health().put("available_memory_bytes",new BigInteger("1024")),task()).admitted,"Exact in-range BigInteger rejected");
    }
    public static void main(String[] args) {
        existingBoundaries();
        if(args.length==0 || !args[0].equals("existing")) malformedTelemetry();
        System.out.println("EH01 resource admission: " + cases + " actual production-class assertions passed");
    }
}
