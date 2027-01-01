package com.asterion.control;

import android.content.Context;
import android.content.SharedPreferences;
import java.text.DateFormat;
import java.util.Date;
import java.util.Locale;

/** Scoped local connection evidence. Raw provider explanations, addresses,
 * account data and tokens never enter new retained diagnostic events. */
public final class ConnectionDiagnostics {
  private static final String PREFS="control_connection_diagnostics";
  private static final String WINDOWS="windows_link",PHONE="phone_agent",
    CAPTURE="screen_capture",INPUT="input_access",OTHER="connection";
  private ConnectionDiagnostics(){}
  private static String safeCode(String input){
    if(input==null)return "unknown";
    String c=input.toLowerCase(Locale.ROOT);
    if(c.matches("(windows_http_|worker_probe_http_)[1-5][0-9][0-9]"))return c;
    return switch(c){
      case "not_paired","initial_registration","worker_phone_unreachable","worker_probe_failed",
        "agent_listener_unavailable","listener_error","agent_stopped","service_start_deferred",
        "accessibility_settings","capture_launch_failed","capture_permission_denied",
        "capture_resize_failed","capture_revoked","capture_failed" -> c;
      default -> "unknown";
    };
  }
  private static String scope(String code){
    if(code.startsWith("windows_http_")||code.startsWith("worker_")||
       "not_paired".equals(code)||"initial_registration".equals(code))return WINDOWS;
    if(code.startsWith("capture_"))return CAPTURE;
    if("accessibility_settings".equals(code))return INPUT;
    if("listener_error".equals(code)||"agent_listener_unavailable".equals(code)||
       "agent_stopped".equals(code)||"service_start_deferred".equals(code))return PHONE;
    return OTHER;
  }
  static String explanation(String code){
    String c=safeCode(code);
    if(c.startsWith("windows_http_")||c.startsWith("worker_probe_http_")){
      int status=Integer.parseInt(c.substring(c.lastIndexOf('_')+1));
      String source=c.startsWith("windows_http_")?"Windows health request":"Windows-to-phone probe";
      if(status==401||status==403)return source+" rejected the saved authorization (HTTP "+status+"). Review pairing; do not reset it automatically.";
      if(status==429)return source+" was rate-limited (HTTP 429). Wait for the worker and retry the check.";
      if(status>=500)return source+" returned a worker/server error (HTTP "+status+"). Check the Windows worker incidents.";
      return source+" returned HTTP "+status+". Inspect the Windows connection.";
    }
    return switch(c){
      case "not_paired" -> "No saved Windows pairing. Connect your computer once.";
      case "initial_registration" -> "Windows did not verify the new phone registration. Review the existing pairing.";
      case "worker_phone_unreachable" -> "Windows answered, but did not verify the Android agent reachable. Check the phone agent and authenticated route.";
      case "worker_probe_failed" -> "Windows link probe did not complete. Check the current network and Windows agent; the failing layer is not established.";
      case "agent_listener_unavailable","listener_error" -> "Phone's private-LAN listener is unavailable. Check the agent and network; native relay may still be independent.";
      case "agent_stopped" -> "Android stopped the phone service while remote access remained enabled. Check service and background settings.";
      case "service_start_deferred" -> "Android deferred recovery of the enabled phone service. Open Control if Android requires a foreground start.";
      case "capture_launch_failed" -> "The Android screen-sharing approval flow could not open.";
      case "capture_permission_denied" -> "Screen-sharing approval was not granted; Control cannot capture without Android consent.";
      case "capture_revoked" -> "Android ended screen sharing. A new MediaProjection approval is required.";
      case "capture_resize_failed" -> "Screen capture failed during display resize; reopen sharing to acquire a fresh frame.";
      case "capture_failed" -> "Android screen capture failed to start. Inspect the capture permission and process incident evidence.";
      case "accessibility_settings" -> "Android Accessibility settings could not open. Check the input permission from system Settings.";
      default -> "A connection check failed; the precise cause was not recorded.";
    };
  }
  static String eventDetail(String kind,String stage,String code,String state){
    if("screen_capture_access".equals(kind)&&CAPTURE.equals(stage)&&"owner_policy_denied".equals(code))
      return explanation("capture_permission_denied");
    String binding=scope(safeCode(code));
    if(!binding.equals(stage))return "";
    if((binding+"_failure").equals(kind)|| (binding+"_access").equals(kind))return explanation(code);
    if((binding+"_recovered").equals(kind)&&"completed".equals(state))
      return "A later verified check for this same component succeeded. Previous recorded issue: "+explanation(code);
    return "";
  }
  private static String key(String scope,String field){return scope+":"+field;}
  public static synchronized void failure(Context context,String code,String explanation){
    try{recordFailure(context,code);}catch(RuntimeException unavailable){/* Diagnostics must not interrupt recovery. */}
  }
  private static void recordFailure(Context context,String code){
    String safe=safeCode(code),scope=scope(safe);
    long now=System.currentTimeMillis();
    SharedPreferences p=context.getSharedPreferences(PREFS,Context.MODE_PRIVATE);
    String prior=p.getString(key(scope,"code"),"");
    long opened=p.getLong(key(scope,"first"),0),last=p.getLong(key(scope,"last"),0);
    boolean same=prior.equals(safe)&&"open".equals(p.getString(key(scope,"state"),""))&&opened>0&&last>=opened&&now>=last;
    long count=same?Math.min(Long.MAX_VALUE-1,p.getLong(key(scope,"count"),1))+1:1;
    // Keep the latest observation and repeat count, but journal only a
    // real change of symptom or a recurrence after verified recovery.
    p.edit().putString(key(scope,"code"),safe).putLong(key(scope,"first"),same?opened:now)
      .putLong(key(scope,"last"),now).putLong(key(scope,"count"),count).putString(key(scope,"state"),"open").apply();
    if(!same){
      boolean consent="capture_permission_denied".equals(safe);
      ControlEventJournal.write(context,scope+(consent?"_access":"_failure"),scope,
        consent?"blocked":"failed",consent?"owner_policy_denied":safe,0);
    }
  }
  public static void success(Context context){success(context,WINDOWS);}
  static synchronized void success(Context context,String scope){
    try{recordSuccess(context,scope);}catch(RuntimeException unavailable){/* Diagnostics must not interrupt recovery. */}
  }
  private static void recordSuccess(Context context,String scope){
    if(!WINDOWS.equals(scope)&&!PHONE.equals(scope)&&!CAPTURE.equals(scope)&&!INPUT.equals(scope))return;
    SharedPreferences p=context.getSharedPreferences(PREFS,Context.MODE_PRIVATE);
    long now=System.currentTimeMillis(),first=p.getLong(key(scope,"first"),0),last=p.getLong(key(scope,"last"),0);
    String code=p.getString(key(scope,"code"),"");
    boolean recovered=first>0&&last>=first&&now>=last&&!code.isBlank()&&"open".equals(p.getString(key(scope,"state"),""));
    var change=p.edit().putLong(key(scope,"success"),now);
    if(recovered)change.putString(key(scope,"state"),"resolved");
    change.apply();
    if(recovered)ControlEventJournal.write(context,scope+"_recovered",scope,"completed",code,0);
  }
  public static synchronized String lastFailure(Context context){
    SharedPreferences p=context.getSharedPreferences(PREFS,Context.MODE_PRIVATE);
    String selected=WINDOWS;
    boolean windowsOpen="open".equals(p.getString(key(WINDOWS,"state"),"")),
      phoneOpen="open".equals(p.getString(key(PHONE,"state"),""));
    if(phoneOpen&&!windowsOpen||(phoneOpen==windowsOpen&&p.getLong(key(PHONE,"last"),0)>p.getLong(key(WINDOWS,"last"),0)))selected=PHONE;
    long when=p.getLong(key(selected,"last"),0);
    String code=p.getString(key(selected,"code"),"");
    if(when<=0||code.isBlank()){
      String legacy=safeCode(p.getString("last_code","unknown"));
      if(!WINDOWS.equals(scope(legacy))&&!PHONE.equals(scope(legacy)))return "No connection failure recorded yet.";
      long at=p.getLong("last_failure_time",0);
      if(at<=0)return "No connection failure recorded yet.";
      return "Earlier local record ("+time(at)+"): "+explanation(legacy)+" Recovery was not scoped.";
    }
    boolean resolved="resolved".equals(p.getString(key(selected,"state"),""));
    return (resolved?"Earlier failure; same component later verified (":"Last failed check (")+time(when)+"): "+explanation(code)
      +(p.getLong(key(selected,"count"),1)>1?" Repeated "+p.getLong(key(selected,"count"),1)+" checks.":"");
  }
  private static String time(long millis){return DateFormat.getTimeInstance(DateFormat.SHORT).format(new Date(millis));}
  public static long lastSuccess(Context context){
    SharedPreferences p=context.getSharedPreferences(PREFS,Context.MODE_PRIVATE);
    return p.getLong(key(WINDOWS,"success"),p.getLong("last_success_time",0));
  }
}
