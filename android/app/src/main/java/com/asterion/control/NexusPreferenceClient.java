package com.asterion.control;

import android.content.Context;
import android.content.pm.ProviderInfo;
import android.net.Uri;
import android.os.Bundle;
import android.os.CancellationSignal;
import org.json.JSONArray;
import org.json.JSONObject;
import java.nio.charset.StandardCharsets;
import java.util.Set;
import java.util.HashSet;
import java.util.concurrent.TimeUnit;
import java.util.concurrent.Future;
import java.util.concurrent.TimeoutException;
import java.util.concurrent.ExecutionException;
import java.util.concurrent.ThreadPoolExecutor;

/** The one Nexus preference authority is consulted through its authenticated
 * scoped ContentProvider. Control retains only source-bound observations
 * in its existing memory and reviewed action delivery receipts. */
final class NexusPreferenceClient {
    static final String SCHEMA="asterion.control.preference/1", PREFIX="asterion.control.preference.v1.";
    private static final String PACKAGE=NexusLibraryProtocol.PACKAGE;
    private static final Uri AUTHORITY=Uri.parse("content://"+NexusLibraryProtocol.AUTHORITY);
    static final Set<String> READS=Set.of("snapshot","evidence","calibration","calibration_agenda","usage_agenda","objective_query","maintenance_query","unknown_subject_query","improvement_query","work_assessment");
    static final Set<String> DELIVERY=Set.of("usage_receipt","calibration_receipt","improvement_receipt");
    static final Set<String> REVIEWED=Set.of("statement","retract","objective_mutate","comparison","work_comparison","work_feature_rating","proposition","consumption_purpose","creative_ambition");
    private static final ThreadPoolExecutor CALLS=PartnerDispatchPolicy.executor();
    private NexusPreferenceClient(){}
    static boolean reviewedAction(String pkg,String action){return PACKAGE.equals(pkg)&&action!=null&&action.startsWith(PREFIX)&&REVIEWED.contains(action.substring(PREFIX.length()));}
    static boolean readCapability(String id){return id!=null&&id.startsWith(PREFIX)&&READS.contains(id.substring(PREFIX.length()));}
    private static String identity(Context c)throws Exception {
        ProviderInfo provider=c.getPackageManager().resolveContentProvider(NexusLibraryProtocol.AUTHORITY,0);
        NexusLibraryProtocol.require(provider!=null&&provider.exported&&!provider.grantUriPermissions&&PACKAGE.equals(provider.packageName),"Actual Nexus preference authority unavailable");
        return AppBridge.approvedExternalIdentity(c,PACKAGE);
    }
    private static JSONObject request(Context c,String pin,String method,JSONObject input,CancellationSignal stop)throws Exception{
        if(!pin.equals(identity(c))||stop.isCanceled())throw new SecurityException("Nexus preference authority changed");
        Bundle args=new Bundle();
        if(input!=null){
            JSONObject exact=new JSONObject(input.toString());exact.put("schema",SCHEMA);
            String raw=exact.toString();
            NexusLibraryProtocol.require(raw.getBytes(StandardCharsets.UTF_8).length<=32*1024,"Nexus preference request extent");
            args.putString("request_json",raw);
        }
        Future<Bundle> pending=CALLS.submit(()->{
            if(!pin.equals(identity(c))||stop.isCanceled())throw new SecurityException("Nexus preference access ended");
            return c.getContentResolver().call(AUTHORITY,method,null,args);
        });
        try{
            long deadline=System.nanoTime()+TimeUnit.SECONDS.toNanos(30);
            for(;;){
                if(stop.isCanceled()||Thread.currentThread().isInterrupted()||!pin.equals(identity(c)))throw new SecurityException("Nexus preference access ended");
                long remaining=deadline-System.nanoTime();if(remaining<=0)throw new java.io.IOException("Nexus preference result unavailable");
                try{
                    Bundle returned=pending.get(Math.min(remaining,TimeUnit.MILLISECONDS.toNanos(250)),TimeUnit.NANOSECONDS);
                    if(!pin.equals(identity(c))||stop.isCanceled())throw new SecurityException("Nexus preference access ended");
                    if(returned==null||!returned.getBoolean("ok",false)){
                        String reason=returned==null?"UNAVAILABLE":returned.getString("reason","UNAVAILABLE");
                        if(reason==null||!reason.matches("[A-Z_]{1,48}"))reason="UNAVAILABLE";
                        throw new java.io.IOException("Nexus preference observation: "+reason);
                    }
                    String raw=returned.getString("result_json");
                    NexusLibraryProtocol.require(raw!=null&&!raw.isEmpty()&&raw.getBytes(StandardCharsets.UTF_8).length<=96*1024,"Invalid Nexus preference receipt extent");
                    return new JSONObject(raw);
                }catch(TimeoutException waiting){}catch(ExecutionException failed){if(failed.getCause() instanceof Exception e)throw e;throw new java.io.IOException("Nexus preference reader failed");}
            }
        }finally{if(!pending.isDone())pending.cancel(true);CALLS.purge();}
    }
    static JSONObject catalogOffer(Context context)throws Exception{
        Context c=context.getApplicationContext();String pin=identity(c);
        JSONObject contract=request(c,pin,PREFIX+"capabilities",null,new CancellationSignal());
        NexusLibraryProtocol.require(SCHEMA.equals(contract.opt("schema"))&&"Nexus".equals(contract.opt("authority"))&&Boolean.FALSE.equals(contract.opt("libraryGrant"))&&
            contract.optInt("requestBytes")==32*1024&&contract.optInt("responseBytes")==96*1024,"Nexus preference wire changed");
        JSONArray operations=contract.getJSONArray("operations");HashSet<String> seen=new HashSet<>();JSONArray actual=new JSONArray();
        for(int i=0;i<operations.length();i++){
            JSONObject row=operations.getJSONObject(i);String method=row.getString("method");
            NexusLibraryProtocol.require(method.startsWith(PREFIX)&&seen.add(method),"Duplicate or invalid preference operation");
            String name=method.substring(PREFIX.length()),access=READS.contains(name)?"read":DELIVERY.contains(name)?"delivery":REVIEWED.contains(name)?"reviewed":"";
            NexusLibraryProtocol.require(!access.isEmpty()&&access.equals(row.opt("access")),"Preference capability kind changed");
            if(access.equals("read"))actual.put(method);
        }
        NexusLibraryProtocol.require(seen.size()==READS.size()+DELIVERY.size()+REVIEWED.size(),"Incomplete Nexus preference capability inventory");
        return new JSONObject().put("schema",SCHEMA).put("authorityRevision",pin).put("readMethods",actual).put("authoritativeOwner","Nexus");
    }
    static JSONObject read(Context c,String name,JSONObject payload,CancellationSignal stop)throws Exception{
        NexusLibraryProtocol.require(READS.contains(name),"Only read operations are admitted without reviewed owner action");
        Context app=c.getApplicationContext();String pin=identity(app);
        JSONObject result=request(app,pin,PREFIX+name,payload,stop);
        validateFence(name,payload,result);return result;
    }
    static void validateFence(String name,JSONObject request,JSONObject result)throws Exception{
        if("objective_query".equals(name)){
            uuid(result.getString("objectiveAuthority"));nonNegative(result,"objectiveStateRevision");
            if(request.has("expectedAuthority"))NexusLibraryProtocol.require(request.getString("expectedAuthority").equals(result.getString("objectiveAuthority")),"Objective authority changed");
            if(request.has("expectedStateRevision"))NexusLibraryProtocol.require(request.getLong("expectedStateRevision")==result.getLong("objectiveStateRevision"),"Objective revision changed");
        }else if(Set.of("snapshot","evidence","calibration","calibration_agenda","usage_agenda","work_assessment").contains(name)){
            uuid(result.getString("knowledgeAuthority"));nonNegative(result,"revision");
            if(request.has("expectedAuthority"))NexusLibraryProtocol.require(request.getString("expectedAuthority").equals(result.getString("knowledgeAuthority")),"Preference authority changed");
            if(request.has("expectedRevision"))NexusLibraryProtocol.require(request.getLong("expectedRevision")==result.getLong("revision"),"Preference revision changed");
        }
    }
    private static void uuid(String value){NexusLibraryProtocol.require(java.util.UUID.fromString(value).toString().equals(value),"Exact authority identity required");}
    private static void nonNegative(JSONObject row,String field)throws Exception{NexusLibraryProtocol.require(NexusLibraryProtocol.integer(row,field)>=0,"Exact revision required");}

    static JSONObject observe(Context c,JSONObject plan,ControlNativeCognition.Kernel invoke)throws Exception{
        String method=plan.getString("capability");
        NexusLibraryProtocol.require(readCapability(method)&&"local-read".equals(plan.opt("access")),"Exact Nexus preference read plan required");
        JSONObject offer=catalogOffer(c);
        JSONObject catalogue=invoke.call(new JSONObject().put("operation","cognition.integration.catalog.compose")
            .put("worker",JSONObject.NULL).put("partners",new JSONArray()).put("nexusPreference",offer));
        JSONObject descriptor=null;
        JSONArray rows=catalogue.getJSONArray("descriptors");
        for(int i=0;i<rows.length();i++){JSONObject row=rows.getJSONObject(i);if(method.equals(row.opt("id")))descriptor=row;}
        NexusLibraryProtocol.require(descriptor!=null&&plan.getString("revision").equals(descriptor.opt("revision")),"Nexus preference contract changed");
        JSONObject payload=new JSONObject(plan.getJSONObject("inputs").getJSONObject("payload").toString());
        if(method.equals(PREFIX+"work_assessment")&&(!payload.has("expectedAuthority")||!payload.has("expectedRevision"))){
            JSONObject scope=new JSONObject().put("domain",payload.getString("domain")).put("context",payload.optJSONObject("context")==null?new JSONObject():payload.getJSONObject("context")).put("limit",1);
            JSONObject pinned=request(c.getApplicationContext(),offer.getString("authorityRevision"),PREFIX+"snapshot",scope,new CancellationSignal());
            if(!payload.has("expectedAuthority"))payload.put("expectedAuthority",pinned.getString("knowledgeAuthority"));
            if(!payload.has("expectedRevision"))payload.put("expectedRevision",pinned.getLong("revision"));
        }
        JSONObject data=request(c.getApplicationContext(),offer.getString("authorityRevision"),method,payload,new CancellationSignal());
        validateFence(method.substring(PREFIX.length()),payload,data);
        String raw=data.toString();
        return new JSONObject().put("schema","asterion.control.integration-observation/1")
            .put("capability",method).put("revision",plan.getString("revision")).put("access","local-read").put("requestId",plan.getString("request_id"))
            .put("payloadJson",raw).put("payloadSha256",NexusLibraryProtocol.hash(raw.getBytes(StandardCharsets.UTF_8))).put("payload",data)
            .put("observedOnly",true).put("externalEffectsAuthorized",false);
    }
    /** Exact presented/declined proposal, never a personal score. This
     * type can only be obtained from the current signed agenda result. */
    record Offer(String authority,long revision,String kind,String domain,JSONObject context,String id,long observedAt,String profile,String prompt){
        JSONObject receipt(String disposition)throws Exception{
            NexusLibraryProtocol.require(Set.of("presented","dismissed","skipped").contains(disposition),"Actual presentation disposition required");
            JSONObject out=new JSONObject().put("disposition",disposition);
            if(kind.equals("usage"))return out.put("expectedAuthority",authority).put("sha256",id).put("revision",revision).put("observedAt",observedAt);
            if(kind.equals("improvement"))return out.put("profile",profile).put("reportId",id);
            return out.put("expectedAuthority",authority).put("candidateId",id).put("domain",domain).put("context",context).put("revision",revision);
        }
        String method(){return kind.equals("usage")?"usage_receipt":kind.equals("improvement")?"improvement_receipt":"calibration_receipt";}
    }
    static Offer nextOffer(Context c,CancellationSignal stop)throws Exception{
        JSONObject page=read(c,"calibration_agenda",new JSONObject().put("limit",4),stop);
        String authority=page.getString("knowledgeAuthority");long revision=page.getLong("revision");
        JSONArray proposals=page.getJSONArray("proposals");
        for(int i=0;i<proposals.length();i++){
            JSONObject scope=proposals.getJSONObject(i);JSONArray entries=scope.getJSONArray("candidates");
            for(int j=0;j<entries.length();j++){
                JSONObject candidate=entries.getJSONObject(j);
                String value=candidate.optString("value");
                String reason=candidate.optString("reason");
                String prompt=value.isBlank()||reason.isBlank()?"":"Nexus found uncertainty about "+value+". "+reason+". Which circumstances change your appreciation?";
                if(prompt.isBlank())continue;
                return new Offer(authority,revision,"calibration",scope.getString("domain"),scope.optJSONObject("context")==null?new JSONObject():scope.getJSONObject("context"),candidate.getString("id"),0,"",prompt);
            }
        }
        JSONObject usage=read(c,"usage_agenda",new JSONObject().put("limit",4),stop);
        JSONArray rows=usage.getJSONArray("proposals");
        for(int i=0;i<rows.length();i++){
            JSONObject row=rows.getJSONObject(i);String prompt=row.optString("prompt");
            if(!prompt.isBlank()&&row.optBoolean("optional")&&!row.optBoolean("appreciationEstablished",true))
                return new Offer(usage.getString("knowledgeAuthority"),usage.getLong("revision"),"usage",row.getString("domain"),
                    row.optJSONObject("context")==null?new JSONObject():row.getJSONObject("context"),row.getString("sha256"),row.getLong("observedAt"),"",prompt);
        }
        return null;
    }
    static boolean currentOffer(Context c,Offer offer,CancellationSignal stop)throws Exception{
        if(offer.kind().equals("improvement"))return true; // actual report identity checked by receipt authority
        JSONObject state=read(c,"snapshot",new JSONObject().put("domain",offer.domain()).put("context",offer.context()).put("limit",1)
            .put("expectedAuthority",offer.authority()).put("expectedRevision",offer.revision()),stop);
        return offer.authority().equals(state.opt("knowledgeAuthority"))&&offer.revision()==state.optLong("revision",-1);
    }
    static JSONObject acknowledge(Context c,Offer offer,String disposition,CancellationSignal stop)throws Exception{
        NexusLibraryProtocol.require(offer!=null&&DELIVERY.contains(offer.method()),"Actual Nexus proposal is required");
        if(offer.kind().equals("improvement"))NexusLibraryProtocol.require(!"skipped".equals(disposition),"Improvement receipt disposition");
        String pin=identity(c.getApplicationContext());JSONObject result=request(c.getApplicationContext(),pin,PREFIX+offer.method(),offer.receipt(disposition),stop);
        if(!offer.kind().equals("improvement"))NexusLibraryProtocol.require(offer.authority().equals(result.opt("knowledgeAuthority")),"Preference receipt authority changed");
        return result;
    }
}
