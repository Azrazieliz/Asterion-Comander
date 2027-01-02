package com.asterion.control;

import android.content.Context;
import android.content.SharedPreferences;
import android.content.pm.PackageManager;
import android.content.pm.ProviderInfo;
import android.content.pm.PackageInfo;
import android.content.pm.Signature;
import android.content.pm.SigningInfo;
import android.net.Uri;
import android.os.Build;
import android.os.Bundle;
import org.json.JSONArray;
import org.json.JSONObject;
import org.json.JSONException;
import java.security.MessageDigest;
import java.nio.charset.StandardCharsets;
import java.util.Map;
import java.util.regex.Pattern;
import java.util.concurrent.ThreadPoolExecutor;
import java.util.concurrent.RejectedExecutionException;
import java.util.concurrent.ExecutionException;
import java.util.concurrent.Future;
import java.util.concurrent.TimeUnit;
import java.util.concurrent.TimeoutException;

/** Opt-in cross-app protocol. Asterion Control is a transport, never a replacement engine.
 * Partner applications MUST independently verify the caller and authorize each action.
 * Only a provider with the exact package + ".asterion.bridge" authority is admitted.
 */
final class AppBridge {
  private AppBridge(){}
  private static final String PREF="app_bridge_v1";
  private static final Pattern PACKAGE=Pattern.compile(
      "[a-zA-Z][a-zA-Z0-9_]*(\\.[a-zA-Z][a-zA-Z0-9_]*){1,12}");
  private static final Pattern ACTION=Pattern.compile("[a-z][a-z0-9_.-]{0,79}");
  private static final Pattern REQUEST_ID=Pattern.compile("[A-Za-z0-9_.:-]{8,100}");
  private static final Object LOCK=new Object();
  private static final ThreadPoolExecutor CALLS=PartnerDispatchPolicy.executor();
  private static SharedPreferences prefs(Context ctx){
    return ctx.getSharedPreferences(PREF,Context.MODE_PRIVATE);
  }
  private static String authority(String pkg){return pkg+".asterion.bridge";}
  private static ProviderInfo provider(Context ctx,String pkg) throws Exception {
    if(pkg==null||!PACKAGE.matcher(pkg).matches()||!AppCatalog.launchable(ctx).containsKey(pkg))
      throw new IllegalArgumentException("App not installed or not visible in owner launcher");
    ProviderInfo info=ctx.getPackageManager().resolveContentProvider(authority(pkg),0);
    if(info==null||!pkg.equals(info.packageName)||!info.exported)
      throw new IllegalStateException("App does not provide an exported Asterion v1 bridge");
    return info;
  }
  static String signer(Context ctx,String pkg)throws Exception{
    PackageManager pm=ctx.getPackageManager();
    Signature[] signed;
    if(Build.VERSION.SDK_INT>=28){
      PackageInfo details=pm.getPackageInfo(pkg,PackageManager.GET_SIGNING_CERTIFICATES);
      SigningInfo info=details.signingInfo;
      if(info==null)throw new SecurityException("Application signature unavailable");
      signed=info.getApkContentsSigners(); // Pin current APK signers, not rotation ancestors.
    }else signed=pm.getPackageInfo(pkg,PackageManager.GET_SIGNATURES).signatures;
    if(signed==null||signed.length==0)throw new SecurityException("Application signing identity unavailable");
    java.util.TreeSet<String> fingerprints=new java.util.TreeSet<>();
    for(Signature signature:signed){
      byte[] sha=MessageDigest.getInstance("SHA-256").digest(signature.toByteArray());
      StringBuilder hex=new StringBuilder();
      for(byte value:sha)hex.append(String.format(java.util.Locale.US,"%02x",value&255));
      fingerprints.add(hex.toString());
    }
    // Preserve existing single-signer pins. A multi-signed APK must match
    // the complete signer set, never just whichever signer was first.
    return String.join("+",fingerprints);
  }
  private static final class Approval {
    final String signer,epoch;
    final long version,lastUpdate;
    Approval(String signer,String epoch,long version,long lastUpdate){
      this.signer=signer;this.epoch=epoch;this.version=version;this.lastUpdate=lastUpdate;
    }
  }
  private static Approval currentApproval(Context ctx,String pkg)throws Exception{
    provider(ctx,pkg);
    SharedPreferences p=prefs(ctx);
    String expected=p.getString("approved:"+pkg,""),epoch=p.getString("approval_epoch:"+pkg,"legacy");
    if(!PartnerDispatchPolicy.approved(expected,p.getString("approved:"+pkg,""),signer(ctx,pkg)))
      throw new SecurityException("Partner approval or signing identity changed");
    PackageInfo installed=ctx.getPackageManager().getPackageInfo(pkg,0);
    Approval approval=new Approval(expected,epoch,installed.getLongVersionCode(),installed.lastUpdateTime);
    requireCurrentApproval(ctx,pkg,approval);
    return approval;
  }
  private static void requireCurrentApproval(Context ctx,String pkg,Approval expected)throws Exception{
    provider(ctx,pkg);
    SharedPreferences p=prefs(ctx);
    if(!PartnerDispatchPolicy.approved(expected.signer,p.getString("approved:"+pkg,""),signer(ctx,pkg))||
       !expected.epoch.equals(p.getString("approval_epoch:"+pkg,"legacy")))
      throw new SecurityException("Partner approval or signing identity changed");
    PackageInfo installed=ctx.getPackageManager().getPackageInfo(pkg,0);
    if(installed.getLongVersionCode()!=expected.version||installed.lastUpdateTime!=expected.lastUpdate)
      throw new SecurityException("Installed partner version changed");
  }
  /** Identity continuity for a separately consented public partner channel.
   * This is not a Library grant and never calls a partner's private provider. */
  static String approvedExternalIdentity(Context ctx,String pkg)throws Exception{
    return approvalIdentity(pkg,currentApproval(ctx,pkg));
  }
  private static String approvalIdentity(String pkg,Approval a)throws Exception{
    JSONObject binding=new JSONObject().put("package",pkg).put("signer",a.signer)
        .put("epoch",a.epoch).put("version",a.version).put("lastUpdate",a.lastUpdate);
    byte[] digest=MessageDigest.getInstance("SHA-256").digest(binding.toString().getBytes(java.nio.charset.StandardCharsets.UTF_8));
    StringBuilder hex=new StringBuilder();for(byte b:digest)hex.append(String.format(java.util.Locale.US,"%02x",b&255));
    return hex.toString();
  }
  /** Renewable, idempotent route observation, not an external effect or
   * a durable acquisition request. Use the same exact installed signer and
   * current owner peer approval as the public bridge. Never allocate one
   * permanent dispatch journal entry for every ten-second heartbeat. */
  static JSONObject observeNexusDownloadRoute(Context context,JSONObject observation,String peerIdentity)throws Exception{
    Context app=context.getApplicationContext();String pkg="com.asterion.nexus";
    Approval expected=currentApproval(app,pkg);
    if(!approvalIdentity(pkg,expected).equals(peerIdentity))
      throw new SecurityException("Route activation belongs to another peer approval");
    Bundle args=new Bundle();args.putInt("protocol_version",1);
    args.putString("request_id","route-"+java.util.UUID.randomUUID());
    args.putString("action","download.route.observe");
    args.putString("payload_json",observation.toString());
    Future<Bundle> pending=submitApproved(app,pkg,expected,"asterion.v1.invoke",null,args,()->{
      long age=android.os.SystemClock.elapsedRealtime()-observation.getLong("elapsed_realtime_ms");
      if(age<0||age>10000L)throw new SecurityException("route observation expired before dispatch");
      if("active".equals(observation.getString("state"))&&!ControlNexusRoutePublisher.stillCurrent(app,observation))
        throw new SecurityException("route changed before dispatch");
    });
    try{
      Bundle result=pending.get(4,TimeUnit.SECONDS);
      if(result==null)throw new IllegalStateException("Route observation not acknowledged");
      String raw=result.getString("result_json","");
      if(raw.isEmpty()||raw.length()>8192)throw new IllegalStateException("Invalid route observation response");
      JSONObject receipt=new JSONObject(raw);requireCurrentApproval(app,pkg,expected);
      if(!Boolean.TRUE.equals(receipt.opt("ok"))||!"completed".equals(receipt.opt("status")))throw new SecurityException("Nexus did not admit route evidence");
      return receipt;
    }finally{if(!pending.isDone())pending.cancel(true);CALLS.purge();}
  }
  private static boolean sameOperationAuthority(SharedPreferences p,String id,Approval expected){
    return PartnerDispatchPolicy.sameOperationAuthority(p.getString("request_epoch:"+id,""),
        p.getLong("request_version:"+id,-1),p.getLong("request_update:"+id,0),
        expected.epoch,expected.version,expected.lastUpdate);
  }
  private static JSONObject retainedAuthorityMismatch(String pkg,String id,String status)throws Exception{
    return new JSONObject().put("ok",false).put("package",pkg).put("request_id",id)
        .put("status","receipt_authority_changed").put("last_observed_status",status)
        .put("dispatch_attempted",false).put("retry_safe",false);
  }
  @FunctionalInterface
  private interface BeforeDispatch { void check() throws Exception; }
  private static final class CancellationNotDispatched extends Exception {
    final String retainedStatus;
    CancellationNotDispatched(String retainedStatus){this.retainedStatus=retainedStatus;}
  }
  private static Future<Bundle> submitApproved(Context ctx,String pkg,Approval expected,
      String method,String argument,Bundle extras){
    return submitApproved(ctx,pkg,expected,method,argument,extras,()->{});
  }
  private static Future<Bundle> submitApproved(Context ctx,String pkg,Approval expected,
      String method,String argument,Bundle extras,BeforeDispatch guard){
    // Local owner UI retains its own authority. A service-originated
    // request must still be authorized when the bounded Binder worker runs.
    PartnerRemoteAuthority.Scope original=PartnerRemoteAuthority.capture(ctx);
    CALLS.purge();
    return CALLS.submit(()->{
      requireCurrentApproval(ctx,pkg,expected);
      checkRemotePartner(ctx,original);
      guard.check();
      // The route-specific guard can itself wait or commit a cancellation
      // claim. Recheck both the signed local approval and original remote
      // authority immediately before Binder. Do not hold LOCK across Binder.
      requireCurrentApproval(ctx,pkg,expected);
      checkRemotePartner(ctx,original);
      Bundle reply=ctx.getContentResolver().call(Uri.parse("content://"+authority(pkg)),method,argument,extras);
      // A late reply from an obsolete approval, transport or installed build is not evidence.
      requireCurrentApproval(ctx,pkg,expected);
      checkRemotePartner(ctx,original);
      return reply;
    });
  }
  private static void checkRemotePartner(Context ctx,PartnerRemoteAuthority.Scope original){
    PartnerRemoteAuthority.check(original);
    if(original!=null&&!ControlSecurityPolicy.canTool(ctx,"control_phone_app_invoke")){
      original.retire();throw new SecurityException("Remote partner permission changed");
    }
  }
  // A v1 partner inventory is not a WP09 corpus lease, a same-APK
  // Library context or an asset-action grant. This describes this channel
  // only; do not query or guess the authority of Nexus's private provider.
  static final String NEXUS_LIBRARY_CONTRACT="asterion.nexus-corpus/1";
  private static JSONObject scopedDiscovery(String pkg,JSONObject observation)throws Exception{
    if(BrowserDownloadContract.NEXUS.equals(pkg)){
      observation.put("nexus_library_access",new JSONObject()
          .put("contract",NEXUS_LIBRARY_CONTRACT)
          .put("read_granted_by_bridge",false).put("write_granted_by_bridge",false)
          .put("reason","separate_nexus_library_grant_required"));
    }
    return observation;
  }
  static JSONObject list(Context ctx)throws Exception{
    PartnerRemoteAuthority.capture(ctx);
    JSONArray found=new JSONArray();
    boolean truncated=false;
    for(Map.Entry<String,String> app:AppCatalog.launchable(ctx).entrySet()){
      String pkg=app.getKey();
      ProviderInfo info=ctx.getPackageManager().resolveContentProvider(authority(pkg),0);
      if(info==null||!pkg.equals(info.packageName)||!info.exported)continue;
      String fingerprint;
      try{fingerprint=signer(ctx,pkg);}catch(Exception e){continue;}
      boolean allowed=fingerprint.equals(prefs(ctx).getString("approved:"+pkg,""));
      if(found.length()>=100){truncated=true;break;}
      found.put(scopedDiscovery(pkg,new JSONObject().put("package",pkg).put("name",app.getValue())
        .put("authority",authority(pkg)).put("protocol","asterion.v1")
        .put("approved",allowed).put("requires_local_approval",!allowed)));
    }
    return new JSONObject().put("protocol","asterion.v1").put("apps",found).put("truncated",truncated)
      .put("approval","on_device_only")
      .put("notes","Only visible, exported v1 bridges are listed. Local approval is not proof of partner permissions.");
  }
  /** Signed specialist-defined capability pack, read-only and versioned.
   * Capabilities are declarative. Control NEVER reconstructs specialist engines
   * or speculatively invokes an action not explicitly advertised by that app.
   * Legacy providers missing this contract remain visible but not routable.
   */
  static JSONObject capabilities(Context ctx,String pkg)throws Exception{
    PartnerRemoteAuthority.capture(ctx);
    provider(ctx,pkg);
    String expected=prefs(ctx).getString("approved:"+pkg,"");
    if(expected.isEmpty()||!expected.equals(signer(ctx,pkg)))
      return scopedDiscovery(pkg,new JSONObject().put("ok",false).put("package",pkg).put("protocol","asterion.v1")
          .put("owner_approved",false).put("capabilities_available",false)
          .put("requires_local_approval",true).put("reason","signed_partner_local_approval_required"));
    return scopedDiscovery(pkg,capabilities(ctx,pkg,currentApproval(ctx,pkg)));
  }
  /** Exact locally reviewed capability read. An updated or reauthorized
   * successor must not be contacted as a substitute for the reviewed peer. */
  static JSONObject capabilitiesPinned(Context ctx,String pkg,String peer)throws Exception{
    PartnerRemoteAuthority.capture(ctx);
    Approval expected=currentApproval(ctx,pkg);
    if(peer==null||!peer.equals(approvalIdentity(pkg,expected)))
      throw new SecurityException("Original reviewed capability approval changed");
    return scopedDiscovery(pkg,capabilities(ctx,pkg,expected));
  }
  private static JSONObject capabilities(Context ctx,String pkg,Approval expected)throws Exception{
    Bundle arg=new Bundle();
    arg.putInt("protocol_version",1);
    Bundle response;
    try{
      Future<Bundle> task=submitApproved(ctx,pkg,expected,"asterion.v1.capabilities",null,arg);
      try{response=task.get(4,TimeUnit.SECONDS);}
      catch(TimeoutException timeout){
        task.cancel(true);CALLS.purge();
        return new JSONObject().put("ok",false).put("package",pkg)
            .put("capabilities_available",false).put("reason","signed_partner_capability_timeout");
      }
    }catch(RejectedExecutionException busy){
      return new JSONObject().put("ok",false).put("package",pkg)
          .put("capabilities_available",false).put("reason","partner_queue_busy");
    }catch(ExecutionException failure){
      return new JSONObject().put("ok",false).put("package",pkg)
          .put("capabilities_available",false)
          .put("reason",failure.getCause() instanceof SecurityException?
              "signed_partner_approval_changed":"signed_partner_did_not_publish_capabilities");
    }catch(Exception failure){
      return new JSONObject().put("ok",false).put("package",pkg)
          .put("capabilities_available",false)
          .put("reason","signed_partner_did_not_publish_capabilities");
    }
    if(response==null)
      return new JSONObject().put("ok",false).put("package",pkg)
          .put("capabilities_available",false).put("reason","no_partner_capabilities");
    String raw=response.getString("result_json","");
    if(raw.length()>8192)return new JSONObject().put("ok",false).put("package",pkg)
        .put("capabilities_available",false).put("reason","unsupported_partner_pack");
    JSONObject pack;
    try{pack=new JSONObject(raw);}
    catch(Exception invalid){
      return new JSONObject().put("ok",false).put("package",pkg)
          .put("capabilities_available",false).put("reason","invalid_partner_capabilities");
    }
    // Legacy v1 packs may omit these fields. A denial, coercible string
    // or conflicting identity must never become a positive inventory just
    // because a response also contains a cached list of actions.
    if(!PartnerDispatchPolicy.matchingOptionalReceiptField(pkg,pack.has("package"),pack.opt("package"))||
       (pack.has("ok")&&!Boolean.TRUE.equals(pack.opt("ok")))||
       (pack.has("owner_approved")&&!Boolean.TRUE.equals(pack.opt("owner_approved")))||
       (pack.has("capabilities_available")&&!Boolean.TRUE.equals(pack.opt("capabilities_available")))||
       (pack.has("requires_local_approval")&&!Boolean.FALSE.equals(pack.opt("requires_local_approval"))))
      return new JSONObject().put("ok",false).put("package",pkg)
          .put("capabilities_available",false).put("reason","partner_capabilities_not_confirmed");
    Object rawVersion=pack.opt("pack_version");
    int version=pack.optInt("pack_version",0);
    JSONArray offered=pack.optJSONArray("actions");
    if(!(rawVersion instanceof Integer)||version<1||version>1000||offered==null||offered.length()>80)
      return new JSONObject().put("ok",false).put("package",pkg)
          .put("capabilities_available",false).put("reason","unsupported_partner_pack");
    JSONArray vetted=new JSONArray();
    java.util.HashSet<String> exactActions=new java.util.HashSet<>();
    // Dropping a malformed route can turn two possible owners of a name
    // into an apparent unique match. Do not select from a partial inventory.
    for(int i=0;i<offered.length();i++){
      JSONObject entry=offered.optJSONObject(i);
      if(entry==null||!(entry.opt("name") instanceof String)||!(entry.opt("intent") instanceof String))
        return incompleteInventory(pkg);
      String action=entry.getString("name");
      String intent=entry.getString("intent");
      if(!ACTION.matcher(action).matches()||!ACTION.matcher(intent).matches())return incompleteInventory(pkg);
      Object module=entry.opt("module");
      JSONObject supported=new JSONObject().put("name",action).put("intent",intent);
      if(module!=null){
        if(!(module instanceof String)||!ACTION.matcher((String)module).matches())return incompleteInventory(pkg);
        supported.put("module",module);
      }
      if(PartnerDispatchPolicy.nexusDownloader(pkg,action)&&entry.has("receiving_modules")){
        JSONArray listed=entry.optJSONArray("receiving_modules");
        if(listed==null)return incompleteInventory(pkg);
        JSONArray receivers=new JSONArray();java.util.HashSet<String> seenReceivers=new java.util.HashSet<>();
        for(int j=0;j<listed.length();j++){
          Object receiver=listed.opt(j);
          if(!(receiver instanceof String)||((String)receiver).isBlank()||((String)receiver).length()>128||
             ((String)receiver).codePoints().anyMatch(Character::isISOControl)||!seenReceivers.add((String)receiver))return incompleteInventory(pkg);
          receivers.put(receiver);
        }
        supported.put("receiving_modules",receivers);
      }
      if(entry.has("typed_contract")){
        JSONObject advertised=entry.optJSONObject("typed_contract");
        if(advertised==null)return incompleteInventory(pkg);
        try{supported.put("typed_contract",PartnerTypedContract.sanitize(advertised));}
        catch(JSONException invalid){return incompleteInventory(pkg);}
      }
      if(!exactActions.add(supported.toString()))continue;
      vetted.put(supported);
    }
    requireCurrentApproval(ctx,pkg,expected);
    // Optional partner-authored declarative knowledge. Legacy providers remain
    // valid and explicitly incomplete. Only bounded non-executable metadata is
    // retained; no arbitrary schema, URI, shell operation or private app file.
    JSONArray published=pack.optJSONArray("knowledge"),knowledge=new JSONArray();
    java.util.HashSet<String> seen=new java.util.HashSet<>();
    java.util.Set<String> categories=java.util.Set.of("mode","model","limit","known_issue","data_format","owner_change");
    if(published!=null&&published.length()<=40){
      for(int i=0;i<published.length();i++){
        JSONObject entry=published.optJSONObject(i);
        if(entry==null||entry.length()!=3)continue;
        if(!(entry.opt("category") instanceof String)||!(entry.opt("id") instanceof String)||
           !(entry.opt("description") instanceof String))continue;
        String category=entry.getString("category"),id=entry.getString("id"),description=entry.getString("description");
        if(!categories.contains(category)||!ACTION.matcher(id).matches()||
           description.isBlank()||description.length()>300||
           description.codePoints().anyMatch(x->Character.isISOControl(x)&&x!=10&&x!=9)||
           !seen.add(category+":"+id))continue;
        knowledge.put(new JSONObject().put("category",category).put("id",id).put("description",description));
      }
    }
    String installedVersion="unknown";long installedCode=expected.version;
    try{
      PackageInfo installed=ctx.getPackageManager().getPackageInfo(pkg,0);
      installedVersion=installed.versionName==null?"unknown":installed.versionName;
      requireCurrentApproval(ctx,pkg,expected);
    }catch(SecurityException changed){throw changed;}
    catch(Exception ignored){}
    requireCurrentApproval(ctx,pkg,expected);
    JSONArray missing=new JSONArray();
    for(String category:new String[]{"mode","model","limit","known_issue","data_format","owner_change"}){
      boolean found=false;
      for(int i=0;i<knowledge.length();i++)if(category.equals(knowledge.getJSONObject(i).getString("category"))){found=true;break;}
      if(!found)missing.put(category);
    }
    // Give dependent workflows an opaque revision, not the local
    // approval epoch or any credential. A replacement or reapproval
    // cannot satisfy a previous revision even if the labels match.
    JSONArray authorityFrame=new JSONArray().put("asterion_partner_capability_v1").put(pkg)
        .put(expected.signer).put(expected.epoch).put(expected.version).put(expected.lastUpdate)
        .put(version).put(vetted);
    byte[] authorityDigest=MessageDigest.getInstance("SHA-256").digest(
        authorityFrame.toString().getBytes(java.nio.charset.StandardCharsets.UTF_8));
    StringBuilder revision=new StringBuilder(64);
    for(byte part:authorityDigest)revision.append(Character.forDigit((part&255)>>>4,16)).append(Character.forDigit(part&15,16));
    return new JSONObject().put("ok",true).put("package",pkg)
        .put("protocol","asterion.v1")
        .put("authority_revision",revision.toString())
        .put("capabilities_available",true)
        .put("owner_approved",true)
        .put("pack_version",version)
        .put("installed_version",installedVersion)
        .put("installed_version_code",installedCode)
        .put("observed_at_ms",System.currentTimeMillis())
        .put("knowledge",knowledge)
        .put("unpublished_knowledge_categories",missing)
        .put("actions",vetted)
        .put("actions_count",vetted.length());
  }

  private static JSONObject incompleteInventory(String pkg)throws Exception{
    return new JSONObject().put("ok",false).put("package",pkg)
        .put("capabilities_available",false).put("reason","incomplete_partner_action_inventory");
  }
  // The v1 invoke call carries the name only. Never present an ambiguous
  // name to an owner or bind it to a guessed module.
  static boolean uniqueAction(JSONArray actions,String name)throws Exception{
    int matches=0;
    for(int i=0;i<actions.length();i++)
      if(name.equals(actions.getJSONObject(i).opt("name"))&&++matches>1)return false;
    return matches==1;
  }
  private static void requireLocalApprovalScreen(Context ctx){
    if(android.os.Looper.myLooper()!=android.os.Looper.getMainLooper()||
       MainActivity.foregroundActivity()!=ctx)throw new SecurityException("Exact local owner screen required");
  }
  private static PartnerApprovalReview.Installed installedApprovalReview(Context ctx,String pkg)throws Exception{
    ProviderInfo component=provider(ctx,pkg);
    if(component.name==null||component.name.isBlank())throw new SecurityException("Provider identity unavailable");
    PackageInfo installed=ctx.getPackageManager().getPackageInfo(pkg,0);
    if(installed==null||!pkg.equals(installed.packageName))throw new SecurityException("Installed identity unavailable");
    String fingerprint=signer(ctx,pkg);
    PackageInfo check=ctx.getPackageManager().getPackageInfo(pkg,0);
    ProviderInfo current=provider(ctx,pkg);
    if(check==null||!pkg.equals(check.packageName)||installed.getLongVersionCode()!=check.getLongVersionCode()||
       installed.lastUpdateTime!=check.lastUpdateTime||!component.name.equals(current.name)||
       !java.util.Objects.equals(component.authority,current.authority)||!fingerprint.equals(signer(ctx,pkg)))
      throw new SecurityException("Installed identity changed during review");
    return new PartnerApprovalReview.Installed(pkg,authority(pkg),component.name,fingerprint,
      installed.getLongVersionCode(),installed.lastUpdateTime);
  }
  private static PartnerApprovalReview.Retained retainedApprovalReview(Context ctx,String pkg){
    if(pkg==null||!PACKAGE.matcher(pkg).matches())throw new IllegalArgumentException("Invalid package");
    SharedPreferences p=prefs(ctx);
    return new PartnerApprovalReview.Retained(pkg,p.getString("approved:"+pkg,""),
      p.getString("approval_epoch:"+pkg,"legacy"));
  }
  static PartnerApprovalReview.Review reviewLocalApproval(Context ctx,String pkg)throws Exception{
    requireLocalApprovalScreen(ctx);
    synchronized(LOCK){
      return new PartnerApprovalReview.Review(installedApprovalReview(ctx,pkg),retainedApprovalReview(ctx,pkg));
    }
  }
  /** Local metadata only. Include retained approvals even for uninstalled or
   * no-longer-exported providers, without contacting any provider. */
  static java.util.List<PartnerApprovalReview.Review> retainedLocalApprovals(Context ctx)throws Exception{
    requireLocalApprovalScreen(ctx);
    synchronized(LOCK){
      java.util.ArrayList<PartnerApprovalReview.Review> rows=new java.util.ArrayList<>();
      for(String key:prefs(ctx).getAll().keySet()){
        if(!key.startsWith("approved:"))continue;
        String pkg=key.substring("approved:".length());
        if(!PACKAGE.matcher(pkg).matches())continue;
        var retained=retainedApprovalReview(ctx,pkg);
        if(!retained.exists())continue;
        PartnerApprovalReview.Installed installed=null;
        try{installed=installedApprovalReview(ctx,pkg);}catch(Exception unavailable){}
        rows.add(new PartnerApprovalReview.Review(installed,retained));
      }
      rows.sort(java.util.Comparator.comparing(row->row.retained().packageName()));
      return java.util.List.copyOf(rows);
    }
  }
  private static void writeReviewedApproval(Context ctx,PartnerApprovalReview.Retained old,String pin)throws Exception{
    SharedPreferences p=prefs(ctx);String pkg=old.packageName();
    String key="approved:"+pkg,epochKey="approval_epoch:"+pkg;
    boolean hadPin=p.contains(key),hadEpoch=p.contains(epochKey);
    if(!p.edit().putString(key,pin).putString(epochKey,java.util.UUID.randomUUID().toString()).commit()){
      SharedPreferences.Editor restore=p.edit();
      if(hadPin)restore.putString(key,old.signer());else restore.remove(key);
      if(hadEpoch)restore.putString(epochKey,old.epoch());else restore.remove(epochKey);
      restore.commit();
      throw new IllegalStateException("Local approval change not confirmed");
    }
  }
  static JSONObject approveLocally(Context ctx,PartnerApprovalReview.Review reviewed)throws Exception{
    // Never accessible through network/MCP. Pin exactly what the owner saw,
    // not a newly installed signing identity discovered at button press.
    requireLocalApprovalScreen(ctx);
    if(reviewed==null||reviewed.installed()==null)throw new SecurityException("Missing local approval review");
    String pkg=reviewed.installed().packageName();
    synchronized(LOCK){
      PartnerApprovalReview.Review actual=new PartnerApprovalReview.Review(
        installedApprovalReview(ctx,pkg),retainedApprovalReview(ctx,pkg));
      if(!PartnerApprovalReview.canAuthorize(reviewed,actual))
        throw new SecurityException("App identity or previous approval changed; review again");
      requireLocalApprovalScreen(ctx);
      writeReviewedApproval(ctx,reviewed.retained(),reviewed.installed().signer());
    }
    if("com.asterion.nexus".equals(pkg))ControlNexusRoutePublisher.changed();
    return new JSONObject().put("package",pkg).put("approved",true).put("protocol","asterion.v1");
  }
  static JSONObject revokeLocally(Context ctx,PartnerApprovalReview.Retained reviewed)throws Exception{
    requireLocalApprovalScreen(ctx);
    if(reviewed==null)throw new SecurityException("Missing retained approval");
    String pkg=reviewed.packageName();
    synchronized(LOCK){
      if(!PartnerApprovalReview.canRevoke(reviewed,retainedApprovalReview(ctx,pkg)))
        throw new SecurityException("Retained approval changed; review again");
      requireLocalApprovalScreen(ctx);
      // Do not require presence of a provider. Exact stored signer and epoch
      // bind revocation even after removal or signer rotation.
      writeReviewedApproval(ctx,reviewed,"");
    }
    if("com.asterion.nexus".equals(pkg))ControlNexusRoutePublisher.changed();
    return new JSONObject().put("package",pkg).put("approved",false).put("protocol","asterion.v1");
  }
  static JSONObject invokePinned(Context ctx,JSONObject input)throws Exception{
    if(input.length()!=5||!(input.opt("expected_authority_revision") instanceof String)||
       !input.optString("expected_authority_revision").matches("[a-f0-9]{64}")||!input.has("payload"))
      throw new IllegalArgumentException("Exact partner authority and payload required");
    return invoke(ctx,input);
  }
  static JSONObject invoke(Context ctx,JSONObject input)throws Exception{
    return invoke(ctx,input,null,null,0);
  }
  static JSONObject invoke(Context ctx,JSONObject input,String selectedIntent,String selectedModule,int selectedPack)throws Exception{
    return invoke(ctx,input,selectedIntent,selectedModule,selectedPack,null);
  }
  private static JSONObject invoke(Context ctx,JSONObject input,String selectedIntent,String selectedModule,int selectedPack,String originalPreferencePeer)throws Exception{
    return invoke(ctx,input,selectedIntent,selectedModule,selectedPack,originalPreferencePeer,null);
  }
  static JSONObject invokeBrowserDownload(Context ctx,JSONObject input,String selectedModule,int selectedPack,String routeReview)throws Exception{
    if(!BrowserDownloadContract.NEXUS.equals(input.optString("package"))||routeReview==null||routeReview.isBlank())
      throw new SecurityException("Exact Browser download route review required");
    return invoke(ctx,input,"download",selectedModule,selectedPack,null,routeReview);
  }
  private static final class BrowserRouteNotDispatched extends Exception {}
  private static JSONObject browserRouteRefusal(String pkg,String id,boolean retained)throws Exception{
    return new JSONObject().put("ok",false).put("package",pkg).put("request_id",id)
      .put("status",retained?"not_dispatched":"outcome_unknown")
      .put("reason","browser_download_protection_changed").put("dispatch_attempted",false).put("retry_safe",false);
  }
  private static JSONObject invoke(Context ctx,JSONObject input,String selectedIntent,String selectedModule,int selectedPack,String originalPreferencePeer,String browserRouteReview)throws Exception{
    PartnerRemoteAuthority.Scope original=PartnerRemoteAuthority.capture(ctx);
    if(!(input.opt("package") instanceof String)||!(input.opt("action") instanceof String)||
       !(input.opt("request_id") instanceof String))throw new IllegalArgumentException("Invalid partner invocation identity");
    String pkg=input.getString("package"),action=input.getString("action"),
      requestId=input.getString("request_id");
    if(!ACTION.matcher(action).matches()||!REQUEST_ID.matcher(requestId).matches())
      throw new IllegalArgumentException("Invalid app action or idempotency request ID");
    if(input.has("payload")&&!(input.opt("payload") instanceof JSONObject))
      throw new IllegalArgumentException("Partner payload must be a JSON object");
    String expectedRevision=input.optString("expected_authority_revision","");
    if(input.has("expected_authority_revision")&&(!(input.opt("expected_authority_revision") instanceof String)||
       !expectedRevision.matches("[a-f0-9]{64}")))throw new IllegalArgumentException("Invalid partner authority revision");
    JSONObject data=input.optJSONObject("payload");
    if(data==null)data=new JSONObject();
    if(NexusPreferenceWire.reviewed(pkg,action))NexusPreferenceWire.requireMutation(action,data);
    String receivingModule=PartnerDispatchPolicy.nexusDownloader(pkg,action)?data.optString("module", ""):"";
    String payload=data.toString();
    if(!NexusPreferenceWire.payloadFits(pkg,action,payload))throw new IllegalArgumentException("Payload exceeds the signed partner transport extent");
    byte[] payloadBytes=MessageDigest.getInstance("SHA-256").digest(payload.getBytes(java.nio.charset.StandardCharsets.UTF_8));
    StringBuilder payloadHash=new StringBuilder(64);
    for(byte part:payloadBytes)payloadHash.append(String.format(java.util.Locale.ROOT,"%02x",part&255));
    Approval expected=currentApproval(ctx,pkg);
    if(originalPreferencePeer!=null&&(!NexusPreferenceWire.reviewed(pkg,action)||!originalPreferencePeer.equals(approvalIdentity(pkg,expected))))
      throw new SecurityException("Original approved Nexus preference peer changed");
    String receiptKey="request:"+requestId;
    String signerKey="request_signer:"+requestId;
    String payloadKey="request_payload:"+requestId;
    String binding=pkg+"/"+action;
    // A previous receipt is checked before performing discovery, and again
    // before committing the new intent. Never invoke an unadvertised action.
    synchronized(LOCK){
      String old=prefs(ctx).getString(receiptKey,"");
      if(!old.isEmpty()&&!expected.signer.equals(prefs(ctx).getString(signerKey,"")))
        return new JSONObject().put("ok",false).put("duplicate",true)
          .put("status","receipt_signing_identity_unverified").put("request_id",requestId);
      if(!old.isEmpty()&&old.startsWith(binding+"|")&&!sameOperationAuthority(prefs(ctx),requestId,expected))
        return retainedAuthorityMismatch(pkg,requestId,old.substring(binding.length()+1));
      if(!old.isEmpty()&&old.startsWith(binding+"|")&&
         payloadHash.toString().equals(prefs(ctx).getString(payloadKey,""))&&
         !"not_dispatched".equals(old.substring(binding.length()+1)))
        return new JSONObject().put("ok",false).put("duplicate",true)
          .put("status",old.substring(binding.length()+1)).put("request_id",requestId);
    }
    JSONObject pack=capabilities(ctx,pkg,expected);
    boolean matchingRoute=false;
    JSONObject typedContract=null;JSONArray receiverInventory=null;
    int routesWithAction=0;
    JSONArray actions=pack.optJSONArray("actions");
    boolean available=pack.optBoolean("ok",false)&&pack.optBoolean("capabilities_available",false)&&actions!=null;
    boolean currentContract=(selectedIntent==null||pack.optInt("pack_version",0)==selectedPack)&&
        (expectedRevision.isEmpty()||expectedRevision.equals(pack.optString("authority_revision","")));
    if(available)
      for(int i=0;i<actions.length();i++){
        JSONObject offered=actions.optJSONObject(i);
        if(offered==null||!action.equals(offered.optString("name","")))continue;
        routesWithAction++;
        if(selectedIntent==null||(selectedIntent.equals(offered.optString("intent",""))&&
            java.util.Objects.equals(selectedModule,offered.optString("module","")))){
          matchingRoute=true;typedContract=offered.optJSONObject("typed_contract");receiverInventory=offered.optJSONArray("receiving_modules");
        }
      }
    // Binder v1 receives just the action name. Owner selection does not
    // disambiguate a partner pack that maps that name to different routes,
    // because the receiver cannot see which route was selected.
    String reason=PartnerDispatchPolicy.routeConflict(available,currentContract,matchingRoute,routesWithAction);
    if(reason!=null)return new JSONObject().put("ok",false).put("package",pkg)
      .put("request_id",requestId).put("status","not_dispatched").put("reason",reason)
      .put("capability_reason",available?null:pack.optString("reason",""))
      .put("dispatch_attempted",false).put("retry_safe",true);
    if(PartnerDispatchPolicy.nexusDownloader(pkg,action)&&!receivingModule.isEmpty()){
      boolean listed=false;if(receiverInventory!=null)for(int i=0;i<receiverInventory.length();i++)if(receivingModule.equals(receiverInventory.opt(i)))listed=true;
      if(!listed)return new JSONObject().put("ok",false).put("package",pkg).put("request_id",requestId).put("status","not_dispatched")
        .put("reason","receiving_module_not_advertised").put("dispatch_attempted",false).put("retry_safe",false);
    }
    if(typedContract!=null&&!PartnerTypedContract.accepts(typedContract.getJSONObject("input"),data))
      return new JSONObject().put("ok",false).put("package",pkg).put("request_id",requestId)
        .put("status","not_dispatched").put("reason","reviewed_payload_does_not_match_current_typed_contract")
        .put("dispatch_attempted",false).put("retry_safe",false);
    requireCurrentApproval(ctx,pkg,expected);
    if(browserRouteReview!=null&&!ControlNexusRoutePublisher.matchesBrowserDownloadRoute(ctx,browserRouteReview))
      return browserRouteRefusal(pkg,requestId,true);
    synchronized(LOCK){
      requireCurrentApproval(ctx,pkg,expected);
      String old=prefs(ctx).getString(receiptKey,"");
      String oldPayload=prefs(ctx).getString(payloadKey,"");
      if(!old.isEmpty()){
        if(!expected.signer.equals(prefs(ctx).getString(signerKey,"")))
          return new JSONObject().put("ok",false).put("duplicate",true)
            .put("status","receipt_signing_identity_unverified").put("request_id",requestId);
        boolean sameAction=old.startsWith(binding+"|");
        boolean samePayload=payloadHash.toString().equals(oldPayload);
        if(!sameAction||!oldPayload.isEmpty()&&!samePayload)
          return new JSONObject().put("ok",false).put("duplicate",true)
              .put("status","request_id_collision").put("request_id",requestId);
        String oldStatus=old.substring(binding.length()+1);
        if(!sameOperationAuthority(prefs(ctx),requestId,expected))
          return retainedAuthorityMismatch(pkg,requestId,oldStatus);
        // Legacy, terminal and uncertain sends are queryable but never dispatched again.
        if(!samePayload||!"not_dispatched".equals(oldStatus))
          return new JSONObject().put("ok",false).put("duplicate",true)
              .put("status",oldStatus).put("request_id",requestId);
      }
      checkRemotePartner(ctx,original);
      // Commit prior to Binder call: an uncertain timeout MUST NOT replay a side effect.
      SharedPreferences.Editor journal=prefs(ctx).edit().putString(receiptKey,binding+"|submitted_unknown")
          .putString(payloadKey,payloadHash.toString()).putString(signerKey,expected.signer)
          .putString("request_epoch:"+requestId,expected.epoch)
          .putLong("request_version:"+requestId,expected.version)
          .putLong("request_update:"+requestId,expected.lastUpdate);
      // Bind only the declarative contract metadata to the same admitted
      // request, never retain a reviewed payload or provider result text here.
      if(typedContract!=null)journal.putString("typed_contract:"+requestId,typedContract.toString())
          .putString("typed_revision:"+requestId,pack.getString("authority_revision"));
      else journal.remove("typed_contract:"+requestId).remove("typed_revision:"+requestId);
      if(PartnerDispatchPolicy.nexusDownloader(pkg,action))journal.putString("download_receiver:"+requestId,receivingModule);
      if(!journal.commit())throw new IllegalStateException("Unable to save durable operation receipt");
    }
    Bundle args=new Bundle();
    args.putInt("protocol_version",1);
    args.putString("request_id",requestId);
    args.putString("action",action);
    args.putString("payload_json",payload);
    String status="outcome_unknown";
    try{
      Future<Bundle> executing;
      try{executing=submitApproved(ctx,pkg,expected,"asterion.v1.invoke",null,args,()->{
        if(browserRouteReview!=null&&!ControlNexusRoutePublisher.matchesBrowserDownloadRoute(ctx,browserRouteReview))
          throw new BrowserRouteNotDispatched();
      });}
      catch(RejectedExecutionException busy){
        boolean saved;
        synchronized(LOCK){saved=prefs(ctx).edit().putString(receiptKey,binding+"|not_dispatched").commit();}
        return new JSONObject().put("ok",false).put("package",pkg).put("request_id",requestId)
            .put("status",saved?"not_dispatched":"outcome_unknown")
            .put("reason","partner_queue_busy").put("dispatch_attempted",false).put("retry_safe",saved);
      }
      Bundle result;
      try{result=executing.get(7L,TimeUnit.SECONDS);}
      catch(ExecutionException failed){
        if(!(failed.getCause() instanceof BrowserRouteNotDispatched))throw failed;
        boolean saved;
        synchronized(LOCK){
          SharedPreferences retained=prefs(ctx);
          saved=(binding+"|submitted_unknown").equals(retained.getString(receiptKey,""))&&
            retained.edit().putString(receiptKey,binding+"|not_dispatched").commit();
        }
        return browserRouteRefusal(pkg,requestId,saved);
      }
      catch(TimeoutException timeout){
        executing.cancel(true);CALLS.purge();
        throw new IllegalStateException("Partner bridge timed out; outcome uncertain");
      }
      if(result==null)throw new IllegalStateException("App returned no result");
      String raw=result.getString("result_json","");
      if(!NexusPreferenceWire.receiptFits(pkg,action,raw))throw new IllegalStateException("Partner result exceeds size limit");
      JSONObject receipt=validatedReceipt(raw,requestId,pkg,action);
      validateDownloadBinding(ctx,pkg,action,requestId,receipt);
      status=receipt.getString("status");
      requireCurrentApproval(ctx,pkg,expected);
      if(!exactPartnerReceipt(receipt,requestId))
        return unboundPartnerObservation(pkg,requestId,receipt).put("dispatch_attempted",true);
      synchronized(LOCK){
        requireCurrentApproval(ctx,pkg,expected);
        String current=prefs(ctx).getString(receiptKey,"");
        String currentStatus=current.substring(current.lastIndexOf('|')+1);
        // Only our local executor rejection can grant safe resubmission.
        String retained="not_dispatched".equals(status)?"partner_not_dispatched":status;
        if(!PartnerDispatchPolicy.canObserve(currentStatus,retained,pkg,action))
          return new JSONObject().put("ok",false).put("package",pkg).put("request_id",requestId)
            .put("status",currentStatus).put("reason","newer_partner_receipt_already_retained");
        if(!prefs(ctx).edit().putString(receiptKey,binding+"|"+retained).commit())
          throw new IllegalStateException("Partner receipt could not be persisted");
      }
      JSONObject observed=observedResult(expected,pkg,action,requestId,receipt).put("dispatch_attempted",true).put("retry_safe",false);
      return typedObservation(ctx,expected,pkg,action,requestId,receipt,raw,observed,pack);
    }catch(Exception e){
      // Do NOT retry, including after a remote Binder failure.
      return new JSONObject().put("ok",false)
        .put("package",pkg).put("request_id",requestId)
        .put("status","outcome_unknown")
        .put("reason","Partner bridge failed or result was uncertain: "+e.getClass().getSimpleName())
        .put("retry_safe",false);
    }
  }
  // This slot is minted by Control, never copied from the provider. The
  // package manager was read as part of this exact call's admission and
  // checked again after Binder returned. It corroborates installation only.
  private static JSONObject typedObservation(Context ctx,Approval approval,String pkg,String action,String id,JSONObject receipt,String raw,JSONObject envelope,JSONObject admittedPack)throws Exception{
    if(!receipt.getBoolean("ok")||!"completed".equals(receipt.opt("status")))return envelope;
    String saved=prefs(ctx).getString("typed_contract:"+id,""),revision=prefs(ctx).getString("typed_revision:"+id,"");
    if(saved.isEmpty()||revision.isEmpty())return envelope; // existing legacy path unchanged
    if(!id.equals(receipt.opt("request_id"))||!pkg.equals(receipt.opt("package"))||!action.equals(receipt.opt("action")))
      return envelope.put("typed_outcome_status","explicit_operation_identity_not_observed");
    try{
      requireCurrentApproval(ctx,pkg,approval);
      JSONObject current=admittedPack==null?capabilities(ctx,pkg,approval):admittedPack;
      if(!revision.equals(current.optString("authority_revision"))||!current.optBoolean("ok"))
        return envelope.put("typed_outcome_status","original_typed_contract_changed");
      JSONObject original=PartnerTypedContract.sanitize(new JSONObject(saved)),currentContract=null;
      JSONArray actions=current.getJSONArray("actions");
      if(!uniqueAction(actions,action))return envelope.put("typed_outcome_status","original_typed_contract_changed");
      for(int i=0;i<actions.length();i++){JSONObject a=actions.getJSONObject(i);if(action.equals(a.optString("name")))currentContract=a.optJSONObject("typed_contract");}
      if(currentContract==null||!ControlCognitiveTasks.requestSha256(original).equals(ControlCognitiveTasks.requestSha256(currentContract)))
        return envelope.put("typed_outcome_status","original_typed_contract_changed");
      JSONObject values=receipt.optJSONObject("result");
      if(values==null||!PartnerTypedContract.accepts(original.getJSONObject("output"),values))
        return envelope.put("typed_outcome_status","provider_result_does_not_match_original_typed_contract");
      String typed=values.toString();
      if(typed.length()>4096)return envelope.put("typed_outcome_status","typed_result_extent");
      String payloadPin=prefs(ctx).getString("request_payload:"+id,"");
      if(!payloadPin.matches("[a-f0-9]{64}"))return envelope.put("typed_outcome_status","original_payload_pin_unavailable");
      requireCurrentApproval(ctx,pkg,approval);
      JSONObject evidence=new JSONObject().put("schema","asterion.control.typed-partner-observation/1")
        .put("package",pkg).put("action",action).put("requestId",id).put("authorityRevision",revision)
        .put("typedContract",original).put("typedContractHostPin",ControlCognitiveTasks.requestSha256(original))
        .put("originalPayloadSha256",payloadPin).put("providerReceiptSha256",NexusLibraryProtocol.hash(raw.getBytes(java.nio.charset.StandardCharsets.UTF_8)))
        .put("typedResultJson",typed).put("typedResultSha256",NexusLibraryProtocol.hash(typed.getBytes(java.nio.charset.StandardCharsets.UTF_8)))
        .put("providerReportedOnly",true).put("originalOperationMayHaveExternalEffects",true)
        .put("independentOutcomeEvidenceEstablished",false).put("externalEffectsAuthorized",false);
      // This is an ephemeral source candidate, not auto-retained history.
      return envelope.put("typed_outcome",evidence).put("typed_outcome_status","observed_declared_result_shape");
    }catch(Exception changed){return envelope.put("typed_outcome_status","original_typed_outcome_unavailable");}
  }
  private static JSONObject observedResult(Approval current,String pkg,String action,String id,JSONObject receipt)throws Exception{
    JSONObject envelope=new JSONObject().put("ok",receipt.getBoolean("ok")).put("package",pkg)
        .put("request_id",id).put("action",action).put("status",receipt.getString("status")).put("result",receipt);
    if(current.version>=0&&receipt.getBoolean("ok")&&"completed".equals(receipt.opt("status"))&&
        java.util.Set.of("status","diagnostics.summary","models.status").contains(action)){
      JSONObject e=receipt.optJSONObject("evidence");
      Object v=e==null?null:e.opt("version_code");
      if(e!=null&&pkg.equals(e.opt("package"))&&(v instanceof Integer||v instanceof Long)&&((Number)v).longValue()>=0)
        envelope.put("control_installed_version_code",current.version);
    }
    return envelope;
  }
  private static JSONObject unboundPartnerObservation(String pkg,String id,JSONObject receipt)throws Exception{
    String reported=receipt.getString("status");
    // Legacy v1 can report progress without echoing the request. Do not
    // release its result, persist a terminal state, or permit a second send.
    return new JSONObject().put("ok",false).put("package",pkg).put("request_id",id)
        .put("status","outcome_unknown").put("partner_reported_status",reported)
        .put("reason","partner_did_not_echo_operation_identity").put("retry_safe",false);
  }
  private static boolean exactPartnerReceipt(JSONObject value,String requested){
    return PartnerDispatchPolicy.exactReceiptIdentity(requested,value.opt("request_id"));
  }
  private static JSONObject validatedReceipt(String raw,String requestId,String pkg,String action)throws Exception{
    if(!NexusPreferenceWire.receiptFits(pkg,action,raw))throw new IllegalStateException("Missing or oversized partner receipt");
    JSONObject value=new JSONObject(raw);
    Object ok=value.opt("ok"),status=value.opt("status");
    if(!(ok instanceof Boolean)||!(status instanceof String)||
       !PartnerDispatchPolicy.validReceipt((Boolean)ok,(String)status,pkg,action)||
       !PartnerDispatchPolicy.matchingOptionalReceiptField(requestId,value.has("request_id"),value.opt("request_id"))||
       !PartnerDispatchPolicy.matchingOptionalReceiptField(pkg,value.has("package"),value.opt("package"))||
       !PartnerDispatchPolicy.matchingOptionalReceiptField(action,value.has("action"),value.opt("action")))
      throw new IllegalStateException("Invalid partner receipt identity or state");
    if(NexusPreferenceWire.reviewed(pkg,action)&&"completed".equals(status))NexusPreferenceWire.completedReceipt(value,action,requestId);
    if(PartnerDispatchPolicy.nexusDownloader(pkg,action)&&"completed".equals(status)){
      JSONObject p=value.optJSONObject("publication");
      if(p==null||!BrowserDownloadContract.verifiedNativePublication(value.optString("architecture"),p.optString("schema"),
          p.optString("work"),value.optString("engine_receipt"),p.optString("module"),value.optString("receiving_module"),
          p.opt("members"),value.opt("members_total"),value.opt("members_verified"),p.opt("outputs"),p.opt("bytes"),p.optString("manifestSha256")))
        throw new IllegalStateException("Nexus has not supplied an exact native publication receipt");
    }
    return value;
  }
  private static void validateDownloadBinding(Context ctx,String pkg,String action,String requestId,JSONObject receipt)throws Exception{
    if(!PartnerDispatchPolicy.nexusDownloader(pkg,action)||!"native-download-v11".equals(receipt.opt("architecture")))return;
    String expectedWork=NexusLibraryProtocol.hash(("control-exact-work\u0000control-browser:"+requestId).getBytes(java.nio.charset.StandardCharsets.UTF_8));
    String expectedReceiver=prefs(ctx).getString("download_receiver:"+requestId,"");
    if(!expectedWork.equals(receipt.opt("engine_receipt"))||!expectedReceiver.isEmpty()&&!expectedReceiver.equals(receipt.opt("receiving_module")))
      throw new SecurityException("Nexus reported a different durable work or receiving module");
  }
  // Separate from the provider's last operation state: a status reply of
  // "running" does not prove a previously submitted cancellation was rejected.
  static boolean cancellationClaimed(Context ctx,String id){
    return !prefs(ctx).getString("cancel_claim:"+id,"").isEmpty();
  }
  /** Local delivery journal only. This never grants a new action and never
   * contacts a provider. The caller can distinguish a crash before admission
   * from a genuinely uncertain Binder result. */
  static boolean hasReviewedPreferenceJournal(Context ctx,String id){
    String retained=prefs(ctx).getString("request:"+id,"");int cut=retained.indexOf('|');
    String prefix=NexusPreferenceWire.PACKAGE+"/";
    return cut>prefix.length()&&retained.startsWith(prefix)&&NexusPreferenceWire.reviewed(NexusPreferenceWire.PACKAGE,retained.substring(prefix.length(),cut));
  }
  static boolean reviewedPreferenceJournalCurrent(Context ctx,String id)throws Exception{
    if(!hasReviewedPreferenceJournal(ctx,id))return false;
    Approval approved=currentApproval(ctx,NexusPreferenceWire.PACKAGE);SharedPreferences p=prefs(ctx);
    return approved.signer.equals(p.getString("request_signer:"+id,""))&&approved.epoch.equals(p.getString("request_epoch:"+id,""));
  }
  /** Recovery is restricted to the exact, encrypted, owner-reviewed Nexus
   * preference payload. The general partner dispatcher never retries an
   * uncertain side effect. Only the authenticated receiver's own idempotent
   * journal can establish that this exact preference request was not admitted. */
  static JSONObject resumeReviewedPreference(Context ctx,JSONObject input,String originalPeerPin)throws Exception{
    String pkg=input.getString("package"),action=input.getString("action"),id=input.getString("request_id");
    if(input.length()!=5||!(input.opt("expected_authority_revision") instanceof String)||!input.optString("expected_authority_revision").matches("[a-f0-9]{64}")||
       !NexusPreferenceWire.reviewed(pkg,action)||!REQUEST_ID.matcher(id).matches()||
       !originalPeerPin.equals(approvedExternalIdentity(ctx,pkg)))throw new SecurityException("Original reviewed preference authority changed");
    JSONObject payload=input.getJSONObject("payload");NexusPreferenceWire.requireMutation(action,payload);
    String digest=NexusLibraryProtocol.hash(payload.toString().getBytes(StandardCharsets.UTF_8)),binding=pkg+"/"+action;
    Approval approved=currentApproval(ctx,pkg);String status;
    if(!originalPeerPin.equals(approvalIdentity(pkg,approved)))throw new SecurityException("Original approved Nexus preference peer changed");
    synchronized(LOCK){
      requireCurrentApproval(ctx,pkg,approved);SharedPreferences p=prefs(ctx);
      String saved=p.getString("request:"+id,"");
      if(saved.isEmpty())status="never_admitted";
      else{
        if(!saved.startsWith(binding+"|")||!digest.equals(p.getString("request_payload:"+id,""))||
            !approved.signer.equals(p.getString("request_signer:"+id,""))||!sameOperationAuthority(p,id,approved))
          throw new SecurityException("Original reviewed preference request changed");
        status=saved.substring(binding.length()+1);
      }
    }
    if("never_admitted".equals(status)||"not_dispatched".equals(status))return invoke(ctx,input,null,null,0,originalPeerPin);
    if(PartnerDispatchPolicy.terminal(status))return operation(ctx,pkg,id,false);
    Bundle probe=new Bundle();probe.putInt("protocol_version",1);probe.putString("request_id",id);
    probe.putString("action",action);probe.putString("payload_sha256",digest);
    Future<Bundle> pending=submitApproved(ctx,pkg,approved,"asterion.v1.status",id,probe);Bundle response;
    try{response=pending.get(6L,TimeUnit.SECONDS);}catch(TimeoutException timeout){pending.cancel(true);CALLS.purge();throw new IllegalStateException("Exact preference receipt still unavailable");}
    if(response==null)throw new IllegalStateException("Exact preference receiver unavailable");
    String raw=response.getString("result_json","");
    if(!NexusPreferenceWire.receiptFits(pkg,action,raw))throw new SecurityException("Invalid exact preference receiver result extent");
    JSONObject observed=validatedReceipt(raw,id,pkg,action);requireCurrentApproval(ctx,pkg,approved);
    if("request_id_collision".equals(observed.opt("status")))
      return new JSONObject().put("ok",false).put("status","request_id_collision").put("request_id",id);
    if(!Boolean.TRUE.equals(observed.opt("preference_delivery_absent")))return operation(ctx,pkg,id,false);
    NexusLibraryProtocol.require(Boolean.FALSE.equals(observed.opt("ok"))&&"not_found".equals(observed.opt("status"))&&
        id.equals(observed.opt("request_id"))&&pkg.equals(observed.opt("package"))&&action.equals(observed.opt("action"))&&
        digest.equals(observed.opt("payload_sha256")),"Exact receiver absence proof changed");
    synchronized(LOCK){
      requireCurrentApproval(ctx,pkg,approved);SharedPreferences p=prefs(ctx);
      // A late terminal receipt from the original invocation always wins.
      // The Receiver's exact-ID insert is also atomic, so a delayed original
      // invocation cannot cause the owner event to be applied twice.
      String current=p.getString("request:"+id,"");
      if(!current.equals(binding+"|"+status)||!sameOperationAuthority(p,id,approved)||!digest.equals(p.getString("request_payload:"+id,"")))
        return new JSONObject().put("ok",false).put("status","outcome_unknown").put("request_id",id);
      if(!p.edit().putString("request:"+id,binding+"|not_dispatched").commit())throw new IllegalStateException("Exact preference receiver admission proof was not retained");
    }
    return invoke(ctx,input,null,null,0,originalPeerPin);
  }
  /** Query an already submitted operation; no action replay occurs. */
  /** Local owner receipt browser: current approval only, exact original
   * journal identity, no Binder call or previous request/result replay. */
  private static PartnerReceiptJournal.Identity journalIdentity(String pkg,Approval approved){
    return new PartnerReceiptJournal.Identity(pkg,approved.signer,approved.epoch,approved.version,approved.lastUpdate);
  }
  static PartnerReceiptJournal.Page localReceiptPage(Context ctx,String pkg,String peer,String after)throws Exception{
    if(!ControlSecurityPolicy.canTool(ctx,"control_phone_app_invoke"))throw new SecurityException("Partner receipt review is not permitted");
    Approval expected=currentApproval(ctx,pkg);
    if(!peer.equals(approvalIdentity(pkg,expected)))throw new SecurityException("Original partner approval changed");
    synchronized(LOCK){
      requireCurrentApproval(ctx,pkg,expected);
      PartnerReceiptJournal.Page page=PartnerReceiptJournal.page(prefs(ctx).getAll(),journalIdentity(pkg,expected),after);
      requireCurrentApproval(ctx,pkg,expected);return page;
    }
  }
  static PartnerReceiptJournal.Entry currentLocalReceipt(Context ctx,String pkg,String peer,PartnerReceiptJournal.Entry selected)throws Exception{
    if(!ControlSecurityPolicy.canTool(ctx,"control_phone_app_invoke")||selected==null)throw new SecurityException("Exact original partner receipt required");
    Approval cert=currentApproval(ctx,pkg);if(!peer.equals(approvalIdentity(pkg,cert)))throw new SecurityException("Original partner approval changed");
    synchronized(LOCK){
      requireCurrentApproval(ctx,pkg,cert);
      // Final publication checks may run on the foreground thread. Read
      // only this exact receipt's fields, not another full journal snapshot.
      SharedPreferences p=prefs(ctx);String id=selected.id();
      if(!PartnerReceiptJournal.id(id))throw new SecurityException("Original receipt identifier changed");
      Map<String,Object> fields=new java.util.HashMap<>();
      for(String key:new String[]{"request:","request_signer:","request_epoch:","request_payload:","typed_contract:","typed_revision:"})
        fields.put(key+id,p.getString(key+id,""));
      for(String key:new String[]{"request_version:","request_update:"})fields.put(key+id,p.getLong(key+id,-1));
      PartnerReceiptJournal.Entry current=PartnerReceiptJournal.entry(fields,journalIdentity(pkg,cert),id);
      if(!selected.sameRequest(current))throw new SecurityException("Original request journal identity changed");
      requireCurrentApproval(ctx,pkg,cert);return current;
    }
  }
  static JSONObject recheckLocalReceipt(Context ctx,String pkg,String peer,PartnerReceiptJournal.Entry selected)throws Exception{
    PartnerReceiptJournal.Entry current=currentLocalReceipt(ctx,pkg,peer,selected);
    if(!current.statusQueryable())throw new SecurityException("No dispatched original operation is available to query");
    JSONObject observed=operation(ctx,pkg,current.id(),false,peer);
    currentLocalReceipt(ctx,pkg,peer,selected);
    if(!pkg.equals(observed.opt("package"))||!current.id().equals(observed.opt("request_id"))||
        observed.has("action")&&!current.action().equals(observed.opt("action")))throw new SecurityException("Original provider status identity changed");
    JSONObject providerReceipt=observed.optJSONObject("result");
    boolean actualStatus=providerReceipt!=null&&current.id().equals(providerReceipt.opt("request_id"))&&
        observed.optString("status").equals(providerReceipt.opt("status"));
    JSONObject result=new JSONObject().put("status",observed.optString("status","outcome_unknown")).put("package",pkg)
        .put("requestId",current.id()).put("action",current.action()).put("actualProviderStatusObserved",actualStatus)
        .put("providerReportedOnly",true).put("externalEffectsAuthorized",false);
    JSONObject typed=observed.optJSONObject("typed_outcome");
    if(actualStatus&&typed!=null&&"completed".equals(observed.opt("status"))){
      try{
        JSONObject contract=PartnerTypedContract.sanitize(new JSONObject(current.typedContract()));
        String values=typed.getString("typedResultJson");
        if("asterion.control.typed-partner-observation/1".equals(typed.opt("schema"))&&pkg.equals(typed.opt("package"))&&
            current.id().equals(typed.opt("requestId"))&&current.action().equals(typed.opt("action"))&&current.payloadSha().equals(typed.opt("originalPayloadSha256"))&&
            current.typedRevision().equals(typed.opt("authorityRevision"))&&ControlCognitiveTasks.requestSha256(contract).equals(typed.opt("typedContractHostPin"))&&
            ControlCognitiveTasks.requestSha256(contract).equals(ControlCognitiveTasks.requestSha256(typed.getJSONObject("typedContract")))&&
            NexusLibraryProtocol.sha(typed.optString("providerReceiptSha256"))&&NexusLibraryProtocol.hash(values.getBytes(StandardCharsets.UTF_8)).equals(typed.opt("typedResultSha256"))&&
            PartnerTypedContract.accepts(contract.getJSONObject("output"),new JSONObject(values))&&Boolean.TRUE.equals(typed.opt("providerReportedOnly"))&&
            Boolean.FALSE.equals(typed.opt("independentOutcomeEvidenceEstablished"))&&Boolean.FALSE.equals(typed.opt("externalEffectsAuthorized")))
          result.put("typedObservation",typed);
      }catch(Exception changed){/* Status is separate from exact typed result availability. */}
    }
    return result;
  }
  static JSONObject operation(Context ctx,String pkg,String requestId,boolean cancel)throws Exception{
    return operation(ctx,pkg,requestId,cancel,null);
  }
  private static JSONObject operation(Context ctx,String pkg,String requestId,boolean cancel,String originalPeer)throws Exception{
    PartnerRemoteAuthority.capture(ctx);
    if(!REQUEST_ID.matcher(requestId).matches())throw new IllegalArgumentException("Invalid request ID");
    Approval cert=currentApproval(ctx,pkg);
    if(originalPeer!=null&&(!originalPeer.equals(approvalIdentity(pkg,cert))||cancel||
        !ControlSecurityPolicy.canTool(ctx,"control_phone_app_invoke")))throw new SecurityException("Original status-only approval changed");
    if(!cert.signer.equals(prefs(ctx).getString("request_signer:"+requestId,"")))
      throw new SecurityException("Original partner receipt signing identity cannot be verified");
    String saved=prefs(ctx).getString("request:"+requestId,"");
    if(!saved.startsWith(pkg+"/")||saved.indexOf('|')<0)
      throw new IllegalArgumentException("No matching previously submitted request");
    String binding=saved.substring(0,saved.indexOf('|'));
    String action=binding.substring(pkg.length()+1);
    String prior=saved.substring(binding.length()+1);
    boolean recoveryAfterUpgrade=!sameOperationAuthority(prefs(ctx),requestId,cert);
    if(recoveryAfterUpgrade){
      // A replacement approval or another partner cannot recover this job.
      // Same signer/approval epoch may query the durable native one-off only;
      // resume a cancellation only after that exact status proves continuity.
      boolean preference=NexusPreferenceWire.reviewed(pkg,action);
      boolean download=PartnerDispatchPolicy.nexusDownloader(pkg,action)&&!prefs(ctx).getString("download_receiver:"+requestId,"").isBlank();
      if(cancel||!(preference||download)||!cert.epoch.equals(prefs(ctx).getString("request_epoch:"+requestId,""))||
          !prefs(ctx).getString("request_payload:"+requestId,"").matches("[a-f0-9]{64}"))return retainedAuthorityMismatch(pkg,requestId,prior);
      JSONObject pack=capabilities(ctx,pkg,cert);JSONArray actions=pack.optJSONArray("actions");
      if(!pack.optBoolean("ok")||pack.optInt("pack_version")<2||actions==null||!uniqueAction(actions,action))return retainedAuthorityMismatch(pkg,requestId,prior);
    }
    if("not_dispatched".equals(prior)||"partner_not_dispatched".equals(prior))
      return new JSONObject().put("ok",false).put("package",pkg).put("request_id",requestId)
        .put("status",prior).put("reason","No admitted partner operation to query or cancel");
    if(cancel&&PartnerDispatchPolicy.terminal(prior))
      return new JSONObject().put("ok",false).put("package",pkg).put("request_id",requestId)
        .put("status",prior).put("reason","Terminal operation cannot be cancelled");
    Bundle extras=new Bundle();
    extras.putInt("protocol_version",1);
    extras.putString("request_id",requestId);
    String operation=cancel?"asterion.v1.cancel":"asterion.v1.status";
    try{
      Future<Bundle> executing;
      try{executing=submitApproved(ctx,pkg,cert,operation,requestId,extras,()->{
        if(originalPeer!=null&&(!ControlSecurityPolicy.canTool(ctx,"control_phone_app_invoke")||
            !originalPeer.equals(approvalIdentity(pkg,cert))))throw new SecurityException("Original status-only approval changed before Binder");
        if(!cancel)return;
        // A queued cancellation is not authorized by stale progress.
        // Another Binder worker may have observed a terminal state while
        // this call waited. Never hold the journal lock across Binder.
        synchronized(LOCK){
          SharedPreferences current=prefs(ctx);
          requireCurrentApproval(ctx,pkg,cert);
          String retained=PartnerDispatchPolicy.cancellationConflict(current.getString("request:"+requestId,""),
              binding,sameOperationAuthority(current,requestId,cert));
          if(retained!=null)throw new CancellationNotDispatched(retained);
          if(cancellationClaimed(ctx,requestId))throw new CancellationNotDispatched("cancel_submission_unknown");
          if(!current.edit().putString("cancel_claim:"+requestId,binding).commit())
            throw new CancellationNotDispatched("cancel_claim_not_saved");
        }
      });}
      catch(RejectedExecutionException busy){
        return new JSONObject().put("ok",false).put("package",pkg).put("request_id",requestId)
            .put("status","not_dispatched").put("reason","partner_queue_busy")
            .put("dispatch_attempted",false).put("retry_safe",false);
      }
      Bundle reply;
      try{reply=executing.get(6L,TimeUnit.SECONDS);}
      catch(ExecutionException failure){
        if(!(failure.getCause() instanceof CancellationNotDispatched))throw failure;
        requireCurrentApproval(ctx,pkg,cert);
        String retained=((CancellationNotDispatched)failure.getCause()).retainedStatus;
        return new JSONObject().put("ok",false).put("package",pkg).put("request_id",requestId)
            .put("status",retained).put("reason","cancellation_no_longer_applicable")
            .put("dispatch_attempted",false).put("retry_safe",false);
      }catch(TimeoutException timeout){
        executing.cancel(true);CALLS.purge();
        throw new IllegalStateException("Partner outcome uncertain");
      }
      if(reply==null)throw new IllegalStateException("No partner response");
      String raw=reply.getString("result_json","");
      if(!NexusPreferenceWire.receiptFits(pkg,action,raw))throw new IllegalStateException("Partner response too long");
      JSONObject result=validatedReceipt(raw,requestId,pkg,action);
      validateDownloadBinding(ctx,pkg,action,requestId,result);
      String outcome=result.getString("status");
      requireCurrentApproval(ctx,pkg,cert);
      if(!exactPartnerReceipt(result,requestId))
        return unboundPartnerObservation(pkg,requestId,result);
      // Revoked peer consent prevents Nexus reading the job, not the job
      // itself. Do not retain this read refusal as a terminal job rejection.
      if(PartnerDispatchPolicy.nexusDownloader(pkg,action)&&"rejected".equals(outcome)&&
          !result.getBoolean("ok")&&"nexus_download_peer_approval_required".equals(result.opt("reason")))
        return new JSONObject().put("ok",false).put("package",pkg).put("request_id",requestId)
          .put("status","nexus_download_peer_approval_required");
      // Only a bound, explicit refusal of this cancellation permits another
      // owner request. Missing/malformed replies and ordinary progress checks
      // cannot re-arm a side effect, even after a process restart.
      if(cancel&&!result.getBoolean("ok")&&("busy".equals(outcome)||"not_dispatched".equals(outcome))){
        synchronized(LOCK){
          requireCurrentApproval(ctx,pkg,cert);
          if(!prefs(ctx).edit().putString("cancel_claim:"+requestId,"").commit())
            throw new IllegalStateException("Partner cancellation refusal could not be saved");
        }
      }
      // A cancellation acknowledgement is not proof of cancellation.
      // Store its explicit state, subject to the same monotonic rule.
      if(recoveryAfterUpgrade){
        if(NexusPreferenceWire.reviewed(pkg,action)){
          // Only a completed hash-bound receipt establishes continuity across
          // an update. A missing request or refusal is not a new authorization.
          if(!"completed".equals(outcome))return retainedAuthorityMismatch(pkg,requestId,prior);
          NexusPreferenceWire.completedReceipt(result,action,requestId);
        }else if(!"native-download-v11".equals(result.opt("architecture")))return retainedAuthorityMismatch(pkg,requestId,prior);
      }
      if(result.getBoolean("ok")||PartnerDispatchPolicy.terminal(outcome)){
        synchronized(LOCK){
          requireCurrentApproval(ctx,pkg,cert);
          String key="request:"+requestId;
          String previous=prefs(ctx).getString(key,"");
          String previousStatus=previous.substring(previous.lastIndexOf('|')+1);
          if(!PartnerDispatchPolicy.canObserve(previousStatus,outcome,pkg,action))
            return new JSONObject().put("ok",false).put("package",pkg)
              .put("request_id",requestId).put("status",previousStatus)
              .put("reason","stale_or_conflicting_partner_observation");
          SharedPreferences.Editor observation=prefs(ctx).edit().putString(key,binding+"|"+outcome);
          if(recoveryAfterUpgrade)observation.putLong("request_version:"+requestId,cert.version).putLong("request_update:"+requestId,cert.lastUpdate);
          if(!observation.commit())throw new IllegalStateException("Partner observation could not be persisted");
        }
      }
      JSONObject observed=observedResult(cert,pkg,action,requestId,result);
      // A cancellation response is not a typed operation result. Status of
      // an existing exact request may be observed, but never replayed.
      if(originalPeer!=null&&!ControlSecurityPolicy.canTool(ctx,"control_phone_app_invoke"))
        throw new SecurityException("Original status-only approval changed before typed observation");
      return cancel?observed:typedObservation(ctx,cert,pkg,action,requestId,result,raw,observed,null);
    }catch(Exception e){
      return new JSONObject().put("ok",false).put("package",pkg)
        .put("request_id",requestId).put("status","outcome_unknown")
        .put("reason","Partner did not confirm "+(cancel?"cancellation":"status")+
          ": "+e.getClass().getSimpleName()).put("retry_safe",false);
    }
  }

}
