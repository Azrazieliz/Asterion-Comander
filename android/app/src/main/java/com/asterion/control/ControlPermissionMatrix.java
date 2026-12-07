package com.asterion.control;

import android.Manifest;
import android.app.AppOpsManager;
import android.app.NotificationManager;
import android.content.ComponentName;
import android.content.Context;
import android.content.pm.PackageManager;
import android.net.ConnectivityManager;
import android.net.Network;
import android.net.NetworkCapabilities;
import android.os.Build;
import android.os.PowerManager;
import android.provider.Settings;
import android.view.accessibility.AccessibilityManager;
import android.accessibilityservice.AccessibilityServiceInfo;
import org.json.JSONObject;

/** Actual OS capability matrix. Distinguish an observed denial, an active
 * service and an unavailable observation. No OS permission is granted here. */
final class ControlPermissionMatrix {
  private ControlPermissionMatrix(){}
  private static Object granted(Context context,String permission){
    try{return context.checkSelfPermission(permission)==PackageManager.PERMISSION_GRANTED;}
    catch(RuntimeException unavailable){return JSONObject.NULL;}
  }
  static JSONObject status(Context context)throws Exception{
    boolean accessibilityRunning=ControlAccessibilityService.active!=null;
    JSONObject result=new JSONObject().put("ok",true)
      .put("scope","owner_control_app_only")
      .put("observed_at_ms",System.currentTimeMillis())
      .put("android",Build.VERSION.SDK_INT)
      .put("accessibility_enabled",accessibilityRunning) // legacy running-service observation
      .put("accessibility_running",accessibilityRunning)
      .put("accessibility_service_granted",JSONObject.NULL)
      .put("media_projection_active",CaptureService.active)
      .put("media_projection_frame_ready",CaptureService.currentFrame(5000L)!=null)
      .put("developer_options_enabled",JSONObject.NULL)
      .put("root_privileges_claimed",false)
      .put("other_app_private_logs_available",false);
    try{
      AccessibilityManager manager=context.getSystemService(AccessibilityManager.class);
      if(manager!=null){
        ComponentName expected=new ComponentName(context,ControlAccessibilityService.class);
        boolean enabled=false;
        for(AccessibilityServiceInfo service:manager.getEnabledAccessibilityServiceList(AccessibilityServiceInfo.FEEDBACK_ALL_MASK)){
          android.content.pm.ServiceInfo info=service.getResolveInfo().serviceInfo;
          if(info!=null&&expected.equals(new ComponentName(info.packageName,info.name))){enabled=true;break;}
        }
        result.put("accessibility_service_granted",enabled);
      }
    }catch(Exception unavailable){}
    try{
      result.put("developer_options_enabled",Settings.Global.getInt(
        context.getContentResolver(),Settings.Global.DEVELOPMENT_SETTINGS_ENABLED,0)!=0);
    }catch(Exception unavailable){}
    Object notificationPermission=Build.VERSION.SDK_INT<33?Boolean.TRUE:granted(context,Manifest.permission.POST_NOTIFICATIONS);
    result.put("notifications_granted",notificationPermission).put("notifications_enabled",JSONObject.NULL)
      .put("reminder_channel_enabled",JSONObject.NULL);
    try{
      NotificationManager manager=context.getSystemService(NotificationManager.class);
      if(manager!=null){
        result.put("notifications_enabled",manager.areNotificationsEnabled());
        android.app.NotificationChannel channel=manager.getNotificationChannel("asterion_local_schedules");
        if(channel!=null)result.put("reminder_channel_enabled",channel.getImportance()!=NotificationManager.IMPORTANCE_NONE);
      }
    }catch(Exception unavailable){}
    result.put("microphone_granted",granted(context,Manifest.permission.RECORD_AUDIO))
      .put("voice_service_running",VoiceDialogueService.active!=null)
      .put("camera_granted",granted(context,Manifest.permission.CAMERA))
      .put("location_approximate_granted",granted(context,Manifest.permission.ACCESS_COARSE_LOCATION))
      .put("location_precise_granted",granted(context,Manifest.permission.ACCESS_FINE_LOCATION))
      .put("usage_stats_granted",JSONObject.NULL)
      .put("battery_optimization_exempt",JSONObject.NULL)
      .put("package_install_allowed",JSONObject.NULL);
    try{
      AppOpsManager a=context.getSystemService(AppOpsManager.class);
      if(a!=null)result.put("usage_stats_granted",a.checkOpNoThrow(AppOpsManager.OPSTR_GET_USAGE_STATS,
        android.os.Process.myUid(),context.getPackageName())==AppOpsManager.MODE_ALLOWED);
    }catch(Exception unavailable){}
    try{
      PowerManager manager=context.getSystemService(PowerManager.class);
      if(manager!=null)result.put("battery_optimization_exempt",manager.isIgnoringBatteryOptimizations(context.getPackageName()));
    }catch(Exception unavailable){}
    try{
      result.put("package_install_allowed",Build.VERSION.SDK_INT>=26&&context.getPackageManager().canRequestPackageInstalls());
    }catch(Exception unavailable){}
    result.put("other_vpn_or_active_vpn",JSONObject.NULL).put("asterion_vpn_active",JSONObject.NULL);
    try{
      ConnectivityManager cm=context.getSystemService(ConnectivityManager.class);
      if(cm!=null){
        Network network=cm.getActiveNetwork();
        NetworkCapabilities caps=network==null?null:cm.getNetworkCapabilities(network);
        if(caps!=null)result.put("other_vpn_or_active_vpn",caps.hasTransport(NetworkCapabilities.TRANSPORT_VPN));
      }
    }catch(Exception unavailable){}
    try{
      JSONObject tunnel=ControlPrivateVpn.status(context);
      if(tunnel.opt("active") instanceof Boolean)result.put("asterion_vpn_active",tunnel.getBoolean("active"));
    }catch(Exception unavailable){}
    return result.put("asterion_vpn_implemented",true)
      .put("vpn_requires_android_system_consent",true)
      .put("own_app_exit_history_available",Build.VERSION.SDK_INT>=30)
      .put("partner_engine_diagnostics_requires_signed_approval",true);
  }
}
