package com.asterion.control;

import android.content.Context;
import android.content.SharedPreferences;
import android.app.Activity;
import org.json.JSONObject;
import java.util.Locale;

/** Per-device security policy; only an actually foreground owner UI may change it.
 * All remote writes pass through this app's already authenticated agent.
 * No self-elevation, OS permission grant, or network-exposed policy mutation.
 */
final class ControlSecurityPolicy {
  static final String NORMAL="normal", DEVELOPER="developer",
                      LOCKDOWN="lockdown", CUSTOM="custom";
  private static final String PREF="owner_security_policy_v1";
  private static final String[] CAPABILITIES={
    "remote_input","app_launch","app_bridge","file_transfer",
    "cycle_automation","developer_diagnostics"
  };
  private ControlSecurityPolicy(){}
  private static SharedPreferences storage(Context c){
    return c.getSharedPreferences(PREF,Context.MODE_PRIVATE);
  }
  private static int bootCount(Context c){
    try{return android.provider.Settings.Global.getInt(c.getContentResolver(),
      android.provider.Settings.Global.BOOT_COUNT,-1);}
    catch(Exception unavailable){return -1;}
  }
  static String level(Context c){
    SharedPreferences p=storage(c);
    String current=p.getString("mode",NORMAL);
    if(DEVELOPER.equals(current)&&!RemoteCapabilityPolicy.developerValid(
      p.getLong("developer_started_wall",0),p.getLong("expires_at",0),
      p.getLong("developer_started_elapsed",-1),System.currentTimeMillis(),android.os.SystemClock.elapsedRealtime(),
      p.getInt("developer_boot",-1),bootCount(c)))
      return NORMAL; // No surviving Developer grant across restart/clock rollback or legacy unbound expiry.
    if(!NORMAL.equals(current)&&!DEVELOPER.equals(current)&&
       !LOCKDOWN.equals(current)&&!CUSTOM.equals(current))return LOCKDOWN;
    return current;
  }
  /** Browser B09 uses the same Control security authority. An owner-visible
   * verified HTTPS document and actual Android permission are both mandatory;
   * this method neither creates a second permission store nor grants an OS permission. */
  static boolean canRequestBrowserPermission(String requested,String visible,boolean foreground){
    return foreground && BrowserNavigationPolicy.sameHttpsOrigin(requested,visible);
  }
  static boolean browserPermissionGranted(Context c,String permission){
    if(!android.Manifest.permission.RECORD_AUDIO.equals(permission)&&
       !android.Manifest.permission.CAMERA.equals(permission)&&
       !android.Manifest.permission.ACCESS_COARSE_LOCATION.equals(permission)&&
       !android.Manifest.permission.ACCESS_FINE_LOCATION.equals(permission))return false;
    return c.checkSelfPermission(permission)==android.content.pm.PackageManager.PERMISSION_GRANTED;
  }
  static boolean canRemote(Context c,String method,String path){
    return RemoteCapabilityPolicy.allowed(level(c),RemoteCapabilityPolicy.http(method,path),
      capability->storage(c).getBoolean("allow:"+capability,false));
  }
  static boolean canTool(Context c,String name){
    return RemoteCapabilityPolicy.allowed(level(c),RemoteCapabilityPolicy.rpc(name),
      capability->storage(c).getBoolean("allow:"+capability,false));
  }
  static boolean developerAuthorized(Context c){
    return RemoteCapabilityPolicy.allowed(level(c),RemoteCapabilityPolicy.DIAGNOSTICS,
      capability->storage(c).getBoolean("allow:"+capability,false));
  }
  static boolean configureLocally(Context c,String mode,boolean[] allow,long developerDurationMs){
    Activity foreground=MainActivity.foregroundActivity();
    if(android.os.Looper.myLooper()!=android.os.Looper.getMainLooper()||
       foreground==null || !foreground.getPackageName().equals(c.getPackageName()))
      throw new SecurityException("Physical owner Control screen required");
    if(!NORMAL.equals(mode)&&!DEVELOPER.equals(mode)&&!LOCKDOWN.equals(mode)&&
       !CUSTOM.equals(mode))throw new IllegalArgumentException("Unknown security level");
    if(DEVELOPER.equals(mode) && (developerDurationMs<60000L || developerDurationMs>3600000L))
      throw new IllegalArgumentException("Developer access must be short-lived");
    if(CUSTOM.equals(mode) && (allow==null || allow.length!=CAPABILITIES.length))
      throw new IllegalArgumentException("Custom capability choices required");
    SharedPreferences.Editor editor=storage(c).edit().putString("mode",mode);
    if(DEVELOPER.equals(mode)){
      int boot=bootCount(c);
      if(boot<0)throw new IllegalStateException("Boot-bound Developer authorization unavailable");
      long started=System.currentTimeMillis();
      editor.putLong("developer_started_wall",started).putLong("expires_at",started+developerDurationMs)
        .putLong("developer_started_elapsed",android.os.SystemClock.elapsedRealtime()).putInt("developer_boot",boot);
    }else editor.putLong("expires_at",0).remove("developer_started_wall")
      .remove("developer_started_elapsed").remove("developer_boot");
    if(CUSTOM.equals(mode))
      for(int i=0;i<CAPABILITIES.length;i++)
        editor.putBoolean("allow:"+CAPABILITIES[i],allow[i]);
    boolean committed=editor.commit();
    if(committed)ControlEventJournal.write(c,"security_policy_changed","owner_ui",
      "completed",mode,0);
    return committed;
  }
  static JSONObject status(Context c)throws Exception{
    SharedPreferences p=storage(c);
    String lvl=level(c);
    JSONObject flags=new JSONObject();
    for(String cap:CAPABILITIES){
      boolean active=RemoteCapabilityPolicy.allowed(lvl,cap,capability->p.getBoolean("allow:"+capability,false));
      flags.put(cap,active);
    }
    return new JSONObject().put("ok",true).put("level",lvl)
      .put("owner_local_only",true).put("capabilities",flags)
      .put("remote_status_read_allowed",RemoteCapabilityPolicy.allowed(lvl,RemoteCapabilityPolicy.STATUS,cap->false))
      .put("remote_content_read_allowed",RemoteCapabilityPolicy.allowed(lvl,RemoteCapabilityPolicy.CONTENT,cap->false))
      .put("remote_voice_and_performance_actions_allowed",RemoteCapabilityPolicy.allowed(lvl,RemoteCapabilityPolicy.NORMAL_ONLY,cap->false))
      .put("expires_at_ms",DEVELOPER.equals(lvl)?p.getLong("expires_at",0):0)
      .put("android_permission_bypass",false)
      .put("external_access_granted",false)
      .put("vpn_enabled",ControlPrivateVpn.status(c).optBoolean("active",false));
  }
}
