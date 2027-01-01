package com.asterion.control;

import android.content.Context;
import android.os.SystemClock;
import org.json.JSONArray;
import org.json.JSONObject;
import java.util.ArrayList;
import java.util.List;
import java.util.concurrent.Callable;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;
import java.util.concurrent.Future;
import java.util.concurrent.TimeUnit;

/**
 * R04: deterministic no-model fast routing into EXISTING signer-approved
 * specialist ContentProviders. Control never generates images/music, downloads
 * files, writes specialist documents or runs any other specialist engine.
 *
 * The signed provider owns and advertises exact operations in its versioned
 * Asterion v1 capabilities pack. A missing contract is UNAVAILABLE, never a
 * placeholder action. A live signed-provider receipt is required for dispatch.
 */
final class AppIntentFastPath {
  private AppIntentFastPath(){}
  private static final java.util.concurrent.ThreadPoolExecutor PROBES=new java.util.concurrent.ThreadPoolExecutor(
      4,4,0L,TimeUnit.MILLISECONDS,new java.util.concurrent.ArrayBlockingQueue<>(24),
      new java.util.concurrent.ThreadPoolExecutor.AbortPolicy());
  private static final java.util.regex.Pattern TYPE=
      java.util.regex.Pattern.compile("[a-z][a-z0-9_.-]{0,79}");
  private static final java.util.regex.Pattern REQUEST=
      java.util.regex.Pattern.compile("[A-Za-z0-9_.:-]{8,100}");
  private static final int MAX_PROBES=24;
  private static final long PROBE_BUDGET_MS=5500;

  private static final class Choice {
    final String pkg,action,module,revision;
    final int version;
    Choice(String p,String a,String m,int v,String r){pkg=p;action=a;module=m;version=v;revision=r;}
  }

  static JSONObject route(Context owner,JSONObject input)throws Exception {
    PartnerRemoteAuthority.Scope original=PartnerRemoteAuthority.capture(owner);
    String intent=input.optString("intent","").toLowerCase(java.util.Locale.ROOT);
    String requestId=input.optString("request_id","");
    String selected=input.optString("package","");
    String module=input.optString("module","");
    if(input.has("payload")&&!(input.opt("payload") instanceof JSONObject))
      throw new IllegalArgumentException("Invalid specialist payload");
    JSONObject payload=input.optJSONObject("payload");
    if(payload==null)payload=new JSONObject();
    if(!TYPE.matcher(intent).matches()||!REQUEST.matcher(requestId).matches())
      throw new IllegalArgumentException("Invalid intent or durable request identifier");
    if(input.has("module")&&(!(input.opt("module") instanceof String)
        ||(!module.isEmpty()&&!TYPE.matcher(module).matches())))
      throw new IllegalArgumentException("Invalid specialist module");
    if(payload.toString().length()>4096)
      throw new IllegalArgumentException("Specialist payload exceeds 4096 characters");
    if(!selected.isEmpty()&&!selected.matches(
        "[a-zA-Z][a-zA-Z0-9_]*(\\.[a-zA-Z][a-zA-Z0-9_]*){1,12}"))
      throw new IllegalArgumentException("Invalid installed specialist package");

    JSONObject inventory=AppBridge.list(owner);
    JSONArray providers=inventory.getJSONArray("apps");
    List<String> packages=new ArrayList<>();
    int eligible=0;
    for(int i=0;i<providers.length();i++){
      JSONObject app=providers.optJSONObject(i);
      if(app==null||!app.optBoolean("approved",false))continue;
      String name=app.optString("package","");
      if(!selected.isEmpty()&&!selected.equals(name))continue;
      eligible++;
      if(packages.size()<MAX_PROBES&&!packages.contains(name))packages.add(name);
    }
    if(!selected.isEmpty()&&packages.isEmpty())
      return new JSONObject().put("routed",false).put("intent",intent)
        .put("status","partner_not_approved").put("package",selected)
        .put("requires_owner_local_approval",true);

    long begin=SystemClock.elapsedRealtime();
    java.util.concurrent.ExecutorCompletionService<JSONObject> completed=
      new java.util.concurrent.ExecutorCompletionService<>(PROBES);
    List<Future<JSONObject>> tasks=new ArrayList<>();
    List<Choice> matches=new ArrayList<>();
    int checked=0;
    long deadline=begin+PROBE_BUDGET_MS;
    try{
      PROBES.purge();
      for(String pkg:packages){
        try{tasks.add(completed.submit(()->PartnerRemoteAuthority.with(original,()->AppBridge.capabilities(owner,pkg))));}
        catch(java.util.concurrent.RejectedExecutionException busy){break;}
      }
      for(int i=0;i<tasks.size();i++){
        long remaining=deadline-SystemClock.elapsedRealtime();
        if(remaining<=0)break;
        Future<JSONObject> task=completed.poll(remaining,TimeUnit.MILLISECONDS);
        if(task==null)break;
        JSONObject pack;
        try{pack=task.get();}
        catch(java.util.concurrent.ExecutionException|java.util.concurrent.CancellationException unavailable){continue;}
        if(!pack.optBoolean("ok",false)||!pack.optBoolean("owner_approved",false)||
           !pack.optBoolean("capabilities_available",false))continue;
        JSONArray actions=pack.optJSONArray("actions");
        if(actions==null)continue;
        checked++;
        for(int j=0;j<actions.length();j++){
          JSONObject operation=actions.optJSONObject(j);
          if(operation==null||!intent.equals(operation.optString("intent","")))continue;
          String actualModule=operation.optString("module","");
          if(!module.isEmpty()&&!module.equals(actualModule))continue;
          matches.add(new Choice(pack.getString("package"),
            operation.getString("name"),actualModule,pack.optInt("pack_version",0),pack.getString("authority_revision")));
        }
      }
    }finally{
      for(Future<JSONObject> future:tasks)if(!future.isDone())future.cancel(true);
      PROBES.purge();
    }
    int observedMs=(int)(SystemClock.elapsedRealtime()-begin);
    boolean complete=checked==eligible&&packages.size()==eligible&&
      (!selected.isEmpty()||!inventory.optBoolean("truncated",false));
    // One reply is NOT proof of a unique owner when another eligible provider
    // timed out or the bounded discovery queue omitted it. Refuse dispatch
    // rather than choosing an arbitrary specialist on incomplete evidence.
    if(!complete&&matches.size()<2)
      return new JSONObject().put("routed",false).put("intent",intent)
        .put("status","signed_specialist_discovery_incomplete")
        .put("providers_checked",checked).put("eligible_providers",eligible)
        .put("discovery_complete",false).put("lookup_ms",observedMs);
    if(matches.isEmpty())
      return new JSONObject().put("routed",false).put("intent",intent)
        .put("status","no_approved_signed_specialist_capability")
        .put("providers_checked",checked).put("discovery_complete",true)
        .put("lookup_ms",observedMs);
    if(matches.size()>1){
      JSONArray alternatives=new JSONArray();
      for(Choice c:matches)
        alternatives.put(new JSONObject().put("package",c.pkg)
          .put("action",c.action).put("module",c.module).put("pack_version",c.version));
      return new JSONObject().put("routed",false).put("intent",intent)
        .put("status","ambiguous_signed_capabilities")
        .put("choices",alternatives).put("discovery_complete",complete).put("lookup_ms",observedMs);
    }
    Choice approved=matches.get(0);
    JSONObject invocation=new JSONObject().put("package",approved.pkg)
        .put("action",approved.action)
        .put("expected_authority_revision",approved.revision)
        .put("payload",payload)
        .put("request_id",requestId);
    // Single, owner-approved typed action, already idempotent before Binder.
    PartnerRemoteAuthority.check(original);
    JSONObject receipt=AppBridge.invoke(owner,invocation,intent,approved.module,approved.version);
    boolean routed=receipt.optBoolean("dispatch_attempted",true)&&!"not_dispatched".equals(receipt.optString("status"))&&
      !receipt.optBoolean("duplicate",false);
    return new JSONObject().put("routed",routed).put("intent",intent)
        .put("package",approved.pkg).put("action",approved.action)
        .put("module",approved.module)
        .put("pack_version",approved.version)
        .put("status",receipt.optString("status","outcome_unknown"))
        .put("ok",receipt.optBoolean("ok",false))
        .put("request_id",requestId).put("result",receipt)
        .put("lookup_ms",observedMs);
  }
}
