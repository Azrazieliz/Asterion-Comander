package com.asterion.control;

import android.app.Activity;
import android.content.Context;
import android.content.Intent;
import android.content.pm.PackageManager;
import android.content.pm.ResolveInfo;
import android.os.Handler;
import android.os.Looper;
import org.json.JSONArray;
import org.json.JSONObject;
import java.util.List;
import java.util.Map;
import java.util.TreeMap;
import java.util.concurrent.CountDownLatch;
import java.util.concurrent.TimeUnit;

/**
 * Small generic installed-app integration adapter.
 * Asterion Control can discover and request opening any OWNER-installed launchable
 * application; it does not reimplement the application engine or infer actions.
 */
final class AppCatalog {
  private AppCatalog(){}
  private static final Handler MAIN=new Handler(Looper.getMainLooper());

  static Map<String,String> launchable(Context context) {
    PackageManager pm=context.getPackageManager();
    Intent launchable=new Intent(Intent.ACTION_MAIN).addCategory(Intent.CATEGORY_LAUNCHER);
    List<ResolveInfo> matches=pm.queryIntentActivities(launchable,0);
    Map<String,String> result=new TreeMap<>();
    for(ResolveInfo item:matches) {
      if(item.activityInfo==null||item.activityInfo.packageName==null)continue;
      String pkg=item.activityInfo.packageName;
      if(!pkg.matches("[A-Za-z][A-Za-z0-9_]*(\\.[A-Za-z][A-Za-z0-9_]*){1,12}"))continue;
      CharSequence label=item.loadLabel(pm);
      String name=label==null?pkg:label.toString();
      result.putIfAbsent(pkg,name);
    }
    return result;
  }

  static JSONObject list(Context context)throws Exception {
    JSONArray items=new JSONArray();
    for(Map.Entry<String,String> app:launchable(context).entrySet()){
      if(items.length()>=300)break;
      items.put(new JSONObject().put("package",app.getKey()).put("label",app.getValue()));
    }
    return new JSONObject().put("apps",items).put("truncated",items.length()>=300);
  }

  private record InstalledIdentity(String signer,long version,long updated){}
  private static InstalledIdentity installed(Context context,String pkg)throws Exception{
    android.content.pm.PackageInfo info=context.getPackageManager().getPackageInfo(pkg,0);
    return new InstalledIdentity(AppBridge.signer(context,pkg),info.getLongVersionCode(),info.lastUpdateTime);
  }
  private static boolean stillInstalled(Context context,String pkg,InstalledIdentity original){
    try{return original.equals(installed(context,pkg));}catch(Exception unavailable){return false;}
  }
  private static boolean launchPermission(Context context,PartnerRemoteAuthority.Scope original){
    try{
      PartnerRemoteAuthority.check(original);
      if(original!=null&&!ControlSecurityPolicy.canTool(context,"control_phone_app_launch")){
        original.retire();return false;
      }
      return true;
    }catch(SecurityException changed){return false;}
  }
  private static JSONObject refused(String pkg,String reason)throws Exception{
    return new JSONObject().put("ok",false).put("intent_dispatched",false).put("dispatch_attempted",false)
      .put("verified_foreground",false).put("status","not_dispatched").put("retry_safe",false)
      .put("package",pkg).put("reason",reason);
  }
  private static JSONObject uncertain(String pkg,String reason)throws Exception{
    return new JSONObject().put("ok",false).put("intent_dispatched",JSONObject.NULL).put("dispatch_attempted",true)
      .put("verified_foreground",false).put("status","outcome_unknown").put("retry_safe",false)
      .put("package",pkg).put("reason",reason);
  }
  static JSONObject requestLaunch(Context context,String packageName)throws Exception {
    PartnerRemoteAuthority.Scope original=PartnerRemoteAuthority.capture(context);
    if(packageName==null||!launchable(context).containsKey(packageName))
      throw new IllegalArgumentException("App is not an installed visible launcher application");
    final Activity foreground=MainActivity.foregroundActivity();
    if(foreground==null)
      return refused(packageName,"Open the Asterion Control screen before requesting a new application");
    final InstalledIdentity identity=installed(context,packageName);
    java.util.function.BooleanSupplier current=()->launchPermission(context,original)&&stillInstalled(context,packageName,identity);
    java.util.function.BooleanSupplier initial=()->MainActivity.foregroundActivity()==foreground&&current.getAsBoolean();
    if(!initial.getAsBoolean())return refused(packageName,"Original app or launch approval changed");
    // ChatGPT is special: the existing conversation/task is part of the cycle
    // state. Never recreate it through an ordinary launcher intent.
    if("com.openai.chatgpt".equals(packageName)){
      ControlAccessibilityService access=ControlAccessibilityService.active;
      if(access==null)
        return refused(packageName,"Accessibility unavailable; existing ChatGPT conversation preserved").put("existing_task_only",true);
      JSONObject resume=access.requestChatForeground(initial,current);
      if("outcome_unknown".equals(resume.optString("status")))
        return uncertain(packageName,resume.optString("reason","Original task restoration outcome uncertain")).put("existing_task_only",true);
      boolean requested=resume.optBoolean("requested",false),already=resume.optBoolean("already_foreground",false);
      return new JSONObject().put("ok",requested||already).put("intent_dispatched",requested)
        .put("dispatch_attempted",resume.optBoolean("dispatch_attempted",false))
        .put("verified_foreground",already)
        .put("status",already?"already_foreground":requested?"requested":resume.optBoolean("dispatch_attempted",false)?"restore_not_verified":"not_dispatched").put("retry_safe",false)
        .put("existing_task_only",true).put("package",packageName)
        .put("reason",resume.optString("reason","Existing ChatGPT task selected"));
    }
    Intent intent=foreground.getPackageManager().getLaunchIntentForPackage(packageName);
    android.content.ComponentName component=intent==null?null:intent.getComponent();
    if(component==null||!packageName.equals(component.getPackageName()))
      throw new IllegalArgumentException("Application has no exact launch component");
    final AppLaunchAdmission admission=new AppLaunchAdmission();
    final JSONObject[] result={null};
    final CountDownLatch completed=new CountDownLatch(1);
    boolean posted=MAIN.post(()->{
      try {
        java.util.function.BooleanSupplier exact=()->{
          if(!initial.getAsBoolean())return false;
          Intent observed=foreground.getPackageManager().getLaunchIntentForPackage(packageName);
          return observed!=null&&component.equals(observed.getComponent());
        };
        if(!admission.claim(exact)){
          result[0]=refused(packageName,"Original launch was withdrawn or app identity changed");
          return;
        }
        // A claimed platform call can have an effect before its reply.
        foreground.startActivity(intent);
        result[0]=new JSONObject().put("ok",true).put("intent_dispatched",true).put("dispatch_attempted",true)
          .put("verified_foreground",false).put("status","requested").put("retry_safe",false).put("package",packageName);
      }catch(Exception e){
        try{result[0]=admission.attempted()?uncertain(packageName,"Android launch result unavailable; inspect before retrying"):
          refused(packageName,"Android launch was not admitted");}catch(Exception ignored){}
      }finally{admission.finish();completed.countDown();}
    });
    if(!posted){admission.withdraw();return refused(packageName,"Android launch was not queued");}
    boolean finished;
    try{finished=completed.await(5,TimeUnit.SECONDS);}
    catch(InterruptedException stopped){Thread.currentThread().interrupt();finished=false;}
    if(!finished){
      return admission.withdraw()?uncertain(packageName,"Android UI launch outcome uncertain; inspect before retrying"):
        refused(packageName,"Android UI launch timed out before dispatch; queued request withdrawn");
    }
    if(result[0]==null)return admission.attempted()?uncertain(packageName,"Android launch result unavailable"):
      refused(packageName,"Android launch was not admitted");
    return result[0];
  }
}
