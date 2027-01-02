package com.asterion.control;

import android.app.ActivityManager;
import android.app.ApplicationExitInfo;
import android.content.Context;
import android.os.Build;
import org.json.JSONArray;
import org.json.JSONObject;
import java.util.List;
import java.util.HashMap;
import java.util.Map;

/**
 * Bounded same-app process exit history for authorized Control diagnostics.
 * Developer Options do not grant access to private crash logs of other apps.
 * Partner apps must explicitly provide their own diagnostic adapters.
 */
final class ControlCrashDiagnostics {
  private ControlCrashDiagnostics(){}

  static JSONObject recentExitHistory(Context context) throws Exception {
    return recentExitHistory(context,false);
  }
  static JSONObject recentOwnerExitHistory(Context context)throws Exception{
    return recentExitHistory(context,true);
  }
  private static JSONObject recentExitHistory(Context context,boolean ownerIncidentView) throws Exception {
    JSONObject response=new JSONObject()
      .put("ok",true)
      .put("package",context.getPackageName())
      .put("scope","own_process_only")
      .put("global_logcat",false)
      .put("schema_version",1);
    JSONArray exits=new JSONArray();
    Map<String,JSONObject> records=new HashMap<>();
    // Preserve the established main/browser APIs without adding raw frames
    // for other processes to the broad exit endpoint.
    for(String role:ownerIncidentView?new String[]{"main","browser","tor","vpn_setup","assistant_pdf"}:
        new String[]{"main","browser"})records.put(role,ControlCrashRecorder.last(context,role));
    response.put("last_java_crash_browser",historicalRecord(records.get("browser")));
    response.put("last_java_crash_main",historicalRecord(records.get("main")));
    if(Build.VERSION.SDK_INT < 30){
      return response.put("supported",false).put("exits",exits);
    }
    ActivityManager manager=(ActivityManager)context.getSystemService(Context.ACTIVITY_SERVICE);
    if(manager==null){
      return response.put("supported",false).put("reason","activity_manager_unavailable")
        .put("exits",exits);
    }
    List<ApplicationExitInfo> items=manager.getHistoricalProcessExitReasons(
      context.getPackageName(),0,12);
    if(items==null)return response.put("supported",false).put("reason","exit_history_unavailable").put("exits",exits);
    for(ApplicationExitInfo e:items){
      String role=ControlCrashIdentity.role(context.getPackageName(),e.getProcessName());
      JSONObject row=new JSONObject()
        .put("timestamp_ms",e.getTimestamp())
        .put("reason_code",e.getReason())
        .put("status",e.getStatus())
        .put("importance",e.getImportance())
        .put("pss_kb",e.getPss())
        .put("rss_kb",e.getRss())
        .put("process",e.getProcessName())
        .put("process_role",role.isEmpty()?"other_control_process":role);
      if(ownerIncidentView){
        JSONObject evidence=matchedJavaEvidence(context.getPackageName(),e,records.get(role));
        if(evidence!=null)row.put("matched_java_evidence",evidence);
      }
      // Do not disclose raw messages, traces, PID or other-process stack
      // arrays in the exit list. Match internally with the actual OS PID.
      exits.put(row);
    }
    return response.put("supported",true).put("exits",exits);
  }
  private static JSONObject historicalRecord(JSONObject raw)throws Exception{
    JSONObject legacyView=new JSONObject(raw.toString());
    legacyView.remove("pid");legacyView.remove("process_name");
    return legacyView;
  }
  private static JSONObject matchedJavaEvidence(String pkg,ApplicationExitInfo exit,JSONObject record)throws Exception{
    if(record==null||!record.optBoolean("available")||record.optInt("schema_version")!=2||
        !ControlCrashIdentity.matchesJavaExit(pkg,exit.getReason(),exit.getProcessName(),exit.getPid(),exit.getTimestamp(),
            record.optString("process"),record.optString("process_name"),record.optInt("pid"),record.optLong("timestamp_ms")))return null;
    String type=ControlCrashIdentity.safeSymbol(record.optString("exception_type"));
    if(type.isEmpty())return null;
    JSONObject result=new JSONObject().put("exception_type",type).put("recorded_timestamp_ms",record.optLong("timestamp_ms"))
        .put("correlation","matching_process_pid_and_time").put("cause_established",false);
    JSONArray frames=record.optJSONArray("frames");
    if(frames!=null)for(int i=0;i<frames.length();i++){
      JSONObject frame=frames.optJSONObject(i);if(frame==null)continue;
      String owner=ControlCrashIdentity.safeSymbol(frame.optString("class")),method=ControlCrashIdentity.safeSymbol(frame.optString("method")),
        source=ControlCrashIdentity.safeSymbol(frame.optString("source"));
      int line=frame.optInt("line",-1);
      // Report only a directly observed app source frame, no raw trace.
      if(owner.startsWith(pkg+".")&&!method.isEmpty()){
        result.put("control_frame",new JSONObject().put("class",owner).put("method",method).put("source",source).put("line",line));break;
      }
    }
    return result;
  }
}
