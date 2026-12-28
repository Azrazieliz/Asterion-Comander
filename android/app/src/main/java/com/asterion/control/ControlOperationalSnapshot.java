package com.asterion.control;
import android.content.Context;
import android.content.pm.PackageManager;
import android.provider.Settings;
import org.json.JSONArray;
import org.json.JSONObject;

/** Read-only observation of the current installed Control process and exact
 * conversation scope. No sensor is acquired, and provider advertisements do
 * not confer execution authority. No task text, raw device identifiers,
 * credentials, arbitrary files or other conversation data are projected. */
final class ControlOperationalSnapshot {
    private ControlOperationalSnapshot(){}
    static JSONObject capture(Context app,JSONObject inventory,JSONObject health,JSONArray scopedTasks,String project,String conversation,ControlNativeCognition.Kernel invoke)throws Exception{return capture(app,inventory,health,scopedTasks,project,conversation,invoke,false);}
    static JSONObject capture(Context app,JSONObject inventory,JSONObject health,JSONArray scopedTasks,String project,String conversation,ControlNativeCognition.Kernel invoke,boolean localOnly)throws Exception{
        JSONObject scoped=new JSONObject(inventory.toString());JSONArray capabilities=scoped.getJSONArray("capabilities");
        for(int i=0;i<capabilities.length();i++){
            JSONObject row=capabilities.getJSONObject(i);int settled=0,verified=0;String id=row.getString("id");
            for(int j=0;j<scopedTasks.length();j++){
                JSONObject task=scopedTasks.getJSONObject(j);if(!id.equals(task.optString("operation"))||!"completed".equals(task.optString("status"))||task.optJSONObject("result")==null)continue;settled++;
                // A verified task receipt is an integrity-bound selected Work
                // result, not a general claim of independent intelligence.
                try{JSONObject selected=ControlWorkEvidence.selection(task,project,conversation);if(selected!=null&&selected.optString("resultDigest").matches("[a-f0-9]{64}"))verified++;}catch(Exception unavailable){/* Receipt integrity not established for this task. */}
            }
            row.put("completed_task_receipts",settled).put("completed_verified_receipts",verified);
        }
        JSONObject foundation=inspection(invoke,"foundation.inspect"),cognition=inspection(invoke,"cognition.inspect"),voice=inspection(invoke,"voice.inspect");
        JSONObject source=null;try{JSONObject actual=ControlSelfSource.list(app,new JSONObject().put("start",0).put("limit",1));source=new JSONObject().put("identity",actual.getString("identity")).put("total_sources",actual.getInt("total_sources")).put("source_authority",actual.getString("source_authority"));}catch(Exception unavailable){}
        JSONArray dispatchSources=new JSONArray();if(source!=null)for(String path:new String[]{"native/control-intelligence/src/cognition/mod.rs","native/control-intelligence/src/voice/mod.rs","native/control-intelligence/src/foundation.rs"})try{dispatchSources.put(ControlSelfSource.source(app,path));}catch(Exception unavailable){}
        JSONObject catalog=localOnly?null:ControlIntegrationServices.contextCatalog(app,"capabilities and connectors",invoke);
        JSONObject redactedHealth=new JSONObject();if(health!=null){copyNumber(health,redactedHealth,"available_memory_bytes","availableMemoryBytes");copyNumber(health,redactedHealth,"total_memory_bytes","totalMemoryBytes");copyNumber(health,redactedHealth,"thermal_status","thermalStatus");copyNumber(health,redactedHealth,"battery_percent","batteryPercent");copyBoolean(health,redactedHealth,"memory_pressure","memoryPressure");copyBoolean(health,redactedHealth,"charging","charging");}
        JSONObject device=new JSONObject().put("elysiumRunning",ElysiumOverlayService.isRunning()).put("overlayPermission",Settings.canDrawOverlays(app))
            .put("microphonePermission",app.checkSelfPermission(android.Manifest.permission.RECORD_AUDIO)==PackageManager.PERMISSION_GRANTED)
            .put("cameraPermission",app.checkSelfPermission(android.Manifest.permission.CAMERA)==PackageManager.PERMISSION_GRANTED);
        String scope=ControlCognitiveTasks.requestSha256(new JSONObject().put("project",project).put("conversation",conversation));
        return new JSONObject().put("schema","asterion.control.operational-self-observation/1").put("observedAtMs",System.currentTimeMillis()).put("scopeDigest",scope)
            .put("inventory",scoped).put("foundation",foundation==null?JSONObject.NULL:foundation).put("cognition",cognition==null?JSONObject.NULL:cognition).put("voice",voice==null?JSONObject.NULL:voice)
            .put("sourceIndex",source==null?JSONObject.NULL:source).put("dispatchSources",dispatchSources).put("integrationCatalog",catalog==null?JSONObject.NULL:catalog).put("device",device)
            .put("health",redactedHealth.length()==0?JSONObject.NULL:redactedHealth).put("sensorCaptureAuthorized",false).put("externalEffectsAuthorized",false);
    }
    private static JSONObject inspection(ControlNativeCognition.Kernel invoke,String operation){try{return invoke.call(new JSONObject().put("operation",operation));}catch(Exception unavailable){return null;}}
    private static void copyNumber(JSONObject from,JSONObject to,String key,String output)throws Exception{if(from.opt(key) instanceof Number number)to.put(output,number);}
    private static void copyBoolean(JSONObject from,JSONObject to,String key,String output)throws Exception{if(from.opt(key) instanceof Boolean bit)to.put(output,bit);}
}
