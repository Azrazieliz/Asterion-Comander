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
    static final Set<String> REVIEWED=NexusPreferenceWire.REVIEWED;
    private static final ThreadPoolExecutor CALLS=PartnerDispatchPolicy.executor();
    private NexusPreferenceClient(){}
    static boolean reviewedAction(String pkg,String action){return NexusPreferenceWire.reviewed(pkg,action);}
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
        return readAt(app,pin,name,payload,stop);
    }
    private static JSONObject readAt(Context app,String pin,String name,JSONObject payload,CancellationSignal stop)throws Exception{
        JSONObject admitted=new JSONObject(payload.toString());
        boolean paged=Set.of("snapshot","evidence","calibration","calibration_agenda","usage_agenda","objective_query","improvement_query").contains(name)&&!admitted.has("evidenceIds");
        for(;;){
            try{JSONObject result=request(app,pin,PREFIX+name,admitted,stop);validateFence(name,payload,result);return result;}
            catch(java.io.IOException tooLarge){
                // A page is a transport window, not a feature ceiling. Retry
                // ONLY a provider-declared oversized read, with the same
                // offset/cursor/fence and no mutation or partial splice.
                int limit=admitted.optInt("limit",10);
                if(!paged||!"Nexus preference observation: PAGE_TOO_LARGE".equals(tooLarge.getMessage())||limit<=1)throw tooLarge;
                admitted.put("limit",Math.max(1,limit/2));
            }
        }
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
            JSONObject pinned=readAt(c.getApplicationContext(),offer.getString("authorityRevision"),"snapshot",scope,new CancellationSignal());
            if(!payload.has("expectedAuthority"))payload.put("expectedAuthority",pinned.getString("knowledgeAuthority"));
            if(!payload.has("expectedRevision"))payload.put("expectedRevision",pinned.getLong("revision"));
        }
        JSONObject data=readAt(c.getApplicationContext(),offer.getString("authorityRevision"),method.substring(PREFIX.length()),payload,new CancellationSignal());
        String raw=data.toString();
        return new JSONObject().put("schema","asterion.control.integration-observation/1")
            .put("capability",method).put("revision",plan.getString("revision")).put("access","local-read").put("requestId",plan.getString("request_id"))
            .put("payloadJson",raw).put("payloadSha256",NexusLibraryProtocol.hash(raw.getBytes(StandardCharsets.UTF_8))).put("payload",data)
            .put("observedOnly",true).put("externalEffectsAuthorized",false);
    }
    /** Obtain authority and optimistic revision before the normal native
     * action review. Never replace a supplied (possibly stale) fence when
     * the user later presses Authorize. The actual mutation remains the
     * signer's reviewed AppBridge operation, not a local preference store. */
    static void prepareForReview(Context c,JSONObject proposal)throws Exception{
        String action=proposal.getString("action"),pkg=proposal.getString("package");
        if(!reviewedAction(pkg,action))return;
        JSONObject input=proposal.getJSONObject("payload");String method=action.substring(PREFIX.length());
        if("objective_mutate".equals(method)){
            if("create".equals(input.opt("action"))){
                JSONObject observed=read(c,"objective_query",new JSONObject().put("kind",input.getJSONObject("definition").getString("kind")).put("limit",1),new CancellationSignal());
                if(!input.has("expectedAuthority"))input.put("expectedAuthority",observed.getString("objectiveAuthority"));
                if(!input.has("expectedRevision"))input.put("expectedRevision",0);
                NexusLibraryProtocol.require(input.getString("expectedAuthority").equals(observed.getString("objectiveAuthority"))&&NexusLibraryProtocol.integer(input,"expectedRevision")==0,"Objective creation authority changed");
            }
            // Correct/pause/resume/cancel must already carry the exact selected
            // objective's revision. The global list revision is not that pin.
        }else{
            String domain=input.optString("domain","personal");
            JSONObject scope=new JSONObject().put("domain",domain).put("limit",1);
            if(input.has("context"))scope.put("context",input.getJSONObject("context"));
            if(input.has("expectedAuthority"))scope.put("expectedAuthority",input.getString("expectedAuthority"));
            if(input.has("expectedRevision"))scope.put("expectedRevision",input.getLong("expectedRevision"));
            JSONObject observed=read(c,"snapshot",scope,new CancellationSignal());
            if(!input.has("expectedAuthority"))input.put("expectedAuthority",observed.getString("knowledgeAuthority"));
            if(!input.has("expectedRevision"))input.put("expectedRevision",observed.getLong("revision"));
        }
        NexusPreferenceWire.requireMutation(action,input);
    }

    /** Exact presented/declined proposal, never a personal score. This
     * type can only be obtained from the current signed agenda result. */
    record Offer(String authority,long revision,String kind,String domain,JSONObject context,String id,long observedAt,String profile,String prompt,JSONObject detail,String peerPin){
        JSONObject receipt(String disposition)throws Exception{
            NexusLibraryProtocol.require(Set.of("presented","dismissed","skipped").contains(disposition),"Actual presentation disposition required");
            JSONObject out=new JSONObject().put("disposition",disposition);
            if(kind.equals("usage"))return out.put("expectedAuthority",authority).put("sha256",id).put("revision",revision).put("observedAt",observedAt);
            if(kind.equals("improvement"))return out.put("profile",profile).put("reportId",id);
            return out.put("expectedAuthority",authority).put("candidateId",id).put("domain",domain).put("context",context).put("revision",revision);
        }
        String method(){return kind.equals("usage")?"usage_receipt":kind.equals("improvement")?"improvement_receipt":"calibration_receipt";}
    }
    private record AgendaProgress(String pin,String authority,long revision,JSONObject after){}
    private static AgendaProgress agendaProgress(android.content.SharedPreferences scan,String slot){
        try{String raw=scan.getString(slot,"");if(raw.isBlank())return null;JSONObject row=new JSONObject(raw);return new AgendaProgress(row.getString("pin"),row.getString("authority"),row.getLong("revision"),row.getJSONObject("after"));}catch(Exception invalid){return null;}
    }
    private static void saveAgendaProgress(android.content.SharedPreferences scan,String slot,AgendaProgress progress)throws Exception{
        var edit=scan.edit();if(progress==null)edit.remove(slot);else edit.putString(slot,new JSONObject().put("pin",progress.pin()).put("authority",progress.authority()).put("revision",progress.revision()).put("after",progress.after()).toString());
        NexusLibraryProtocol.require(edit.commit(),"Could not retain Nexus agenda continuation");
    }
    /** Fair, durable progress across the three genuine offer streams. A busy
     * calibration stream cannot indefinitely hide usage or improvement work. */
    static synchronized Offer nextOffer(Context c,CancellationSignal stop)throws Exception{
        String peerPin=identity(c);var scan=c.getSharedPreferences("nexus-preference-communication",Context.MODE_PRIVATE);
        int first=Math.floorMod(scan.getInt("offerLane",0),3);Exception unavailable=null;
        for(int i=0;i<3;i++){
            int lane=(first+i)%3;stop.throwIfCanceled();
            try{
                Offer offer=switch(lane){case 0->calibrationOffer(c,peerPin,scan,stop);case 1->usageOffer(c,peerPin,scan,stop);default->improvementOffer(c,peerPin,scan,stop);};
                if(offer!=null){NexusLibraryProtocol.require(scan.edit().putInt("offerLane",(lane+1)%3).commit(),"Could not retain offer scheduling progress");return offer;}
            }catch(Exception failure){unavailable=failure;}
        }
        NexusLibraryProtocol.require(scan.edit().putInt("offerLane",(first+1)%3).commit(),"Could not retain offer scheduling progress");
        if(unavailable!=null)throw unavailable;return null;
    }
    private static Offer calibrationOffer(Context c,String peerPin,android.content.SharedPreferences scan,CancellationSignal stop)throws Exception{
        JSONObject request=new JSONObject().put("limit",4);
        AgendaProgress frontier=agendaProgress(scan,"calibrationFrontier");
        if(frontier!=null&&peerPin.equals(frontier.pin()))request.put("expectedAuthority",frontier.authority()).put("expectedRevision",frontier.revision()).put("after",frontier.after());
        JSONObject page;
        try{page=read(c,"calibration_agenda",request,stop);}catch(Exception changed){
            // A transient disconnect or transport failure must not discard the
            // durable cursor. Only an authoritative revision conflict does.
            if(frontier==null||!(changed.getMessage()!=null&&(changed.getMessage().contains("REVISION_CONFLICT")||changed.getMessage().contains("AUTHORITY_CONFLICT"))))throw changed;
            saveAgendaProgress(scan,"calibrationFrontier",null);page=read(c,"calibration_agenda",new JSONObject().put("limit",4),stop);
        }
        String authority=page.getString("knowledgeAuthority");long revision=page.getLong("revision");
        JSONArray proposals=page.getJSONArray("proposals");
        for(int i=0;i<proposals.length();i++){
            JSONObject scope=proposals.getJSONObject(i);JSONArray entries=scope.getJSONArray("candidates");
            for(int j=0;j<entries.length();j++){
                JSONObject candidate=entries.getJSONObject(j);
                String value=candidate.optString("value");String reason=candidate.optString("reason");
                String prompt=value.isBlank()||reason.isBlank()?"":"Nexus found uncertainty about "+value+". "+reason+". Which circumstances change your appreciation?";
                if(prompt.isBlank())continue;
                return new Offer(authority,revision,"calibration",scope.getString("domain"),scope.optJSONObject("context")==null?new JSONObject():scope.getJSONObject("context"),candidate.getString("id"),0,"",prompt,candidate,peerPin);
            }
        }
        JSONObject next=page.optJSONObject("next");saveAgendaProgress(scan,"calibrationFrontier",next==null?null:new AgendaProgress(peerPin,authority,revision,next));return null;
    }
    private static Offer usageOffer(Context c,String peerPin,android.content.SharedPreferences scan,CancellationSignal stop)throws Exception{
        JSONObject request=new JSONObject().put("limit",4);AgendaProgress frontier=agendaProgress(scan,"usageFrontier");
        if(frontier!=null&&peerPin.equals(frontier.pin()))request.put("expectedAuthority",frontier.authority()).put("expectedRevision",frontier.revision()).put("after",frontier.after());
        JSONObject usage;
        try{usage=read(c,"usage_agenda",request,stop);}catch(Exception changed){
            if(frontier==null||!(changed.getMessage()!=null&&(changed.getMessage().contains("REVISION_CONFLICT")||changed.getMessage().contains("AUTHORITY_CONFLICT"))))throw changed;
            saveAgendaProgress(scan,"usageFrontier",null);usage=read(c,"usage_agenda",new JSONObject().put("limit",4),stop);
        }
        JSONArray rows=usage.getJSONArray("proposals");
        for(int i=0;i<rows.length();i++){
            JSONObject row=rows.getJSONObject(i);String name=row.optString("displayName", "");String prompt=row.optString("prompt");
            if(!name.isBlank()&&!"null".equals(name)&&!prompt.isBlank()&&row.optBoolean("optional")&&!row.optBoolean("appreciationEstablished",true))
                return new Offer(usage.getString("knowledgeAuthority"),usage.getLong("revision"),"usage",row.getString("domain"),
                    row.optJSONObject("context")==null?new JSONObject():row.getJSONObject("context"),row.getString("sha256"),row.getLong("observedAt"),"",name+"\n\n"+prompt,row,peerPin);
        }
        JSONObject next=usage.optJSONObject("next");saveAgendaProgress(scan,"usageFrontier",next==null?null:new AgendaProgress(peerPin,usage.getString("knowledgeAuthority"),usage.getLong("revision"),next));
        return null;
    }
    private static Offer improvementOffer(Context c,String peerPin,android.content.SharedPreferences scan,CancellationSignal stop)throws Exception{
        int profileNumber=Math.max(1,Math.min(9,scan.getInt("profile",1)));
        String profile="E0"+profileNumber;
        int offset=Math.max(0,scan.getInt("offset:"+profile,0));
        JSONObject report=read(c,"improvement_query",new JSONObject().put("profile",profile).put("offset",offset).put("limit",4),stop);
        JSONArray issues=report.getJSONArray("issues");
        for(int i=0;i<issues.length();i++){
            JSONObject issue=issues.getJSONObject(i);
            if(!issue.isNull("communicationReceipt")||issue.optString("route").equals("recorded-scope-recovery-observed"))continue;
            if(!issue.optString("reportId").matches("[0-9a-f]{64}"))continue;
            String prompt=profile+" reports "+issue.optLong("distinctOutcomes")+" distinct observed outcomes requiring "+issue.optString("route").replace('-',' ')+". The cause and any proposed software change have not been independently established.";
            return new Offer("",0,"improvement","",new JSONObject(),issue.getString("reportId"),offset,profile,prompt,issue,peerPin);
        }
        int nextOffset=report.isNull("nextOffset")?0:report.optInt("nextOffset",0);
        NexusLibraryProtocol.require(scan.edit().putInt("offset:"+profile,nextOffset).putInt("profile",nextOffset==0?profileNumber%9+1:profileNumber).commit(),"Could not retain improvement continuation");
        return null;
    }
    static boolean currentOffer(Context c,Offer offer,CancellationSignal stop)throws Exception{
        if(!offer.peerPin().equals(identity(c)))return false;
        if(offer.kind().equals("improvement")){
            JSONObject page=read(c,"improvement_query",new JSONObject().put("profile",offer.profile()).put("offset",offer.observedAt()).put("limit",4),stop);
            JSONArray rows=page.getJSONArray("issues");for(int i=0;i<rows.length();i++){JSONObject row=rows.getJSONObject(i);if(offer.id().equals(row.optString("reportId")))return true;}return false;
        }
        JSONObject state=read(c,"snapshot",new JSONObject().put("domain",offer.domain()).put("context",offer.context()).put("limit",1)
            .put("expectedAuthority",offer.authority()).put("expectedRevision",offer.revision()),stop);
        return offer.authority().equals(state.opt("knowledgeAuthority"))&&offer.revision()==state.optLong("revision",-1);
    }
    static JSONObject acknowledge(Context c,Offer offer,String disposition,CancellationSignal stop)throws Exception{
        NexusLibraryProtocol.require(offer!=null&&DELIVERY.contains(offer.method()),"Actual Nexus proposal is required");
        if(offer.kind().equals("improvement"))NexusLibraryProtocol.require(!"skipped".equals(disposition),"Improvement receipt disposition");
        String pin=identity(c.getApplicationContext());NexusLibraryProtocol.require(pin.equals(offer.peerPin()),"Original Nexus peer changed");JSONObject result=request(c.getApplicationContext(),pin,PREFIX+offer.method(),offer.receipt(disposition),stop);
        if(offer.kind().equals("improvement"))NexusLibraryProtocol.require(offer.profile().equals(result.opt("profile"))&&offer.id().equals(result.opt("reportId"))&&Boolean.FALSE.equals(result.opt("softwareChangeAuthorized")),"Exact improvement presentation receipt changed");
        else NexusLibraryProtocol.require(offer.authority().equals(result.opt("knowledgeAuthority"))&&offer.id().equals(result.opt(offer.kind().equals("usage")?"sha256":"candidateId")),"Exact preference receipt authority or offer changed");
        return result;
    }
    record ReviewedAnswer(Offer offer,JSONObject proposal,String requestId,String label){}
    static ReviewedAnswer prepareAnswer(Context c,Offer offer,Integer score,String action,String purpose)throws Exception{
        NexusLibraryProtocol.require(currentOffer(c,offer,new CancellationSignal()),"The original Nexus question changed");
        JSONObject payload=new JSONObject().put("domain",offer.domain()).put("context",offer.context())
            .put("expectedAuthority",offer.authority()).put("expectedRevision",offer.revision());
        String method,label;
        if(offer.kind().equals("calibration")){
            NexusLibraryProtocol.require(score!=null&&score>=-100&&score<=100,"Signed personal rating required");
            JSONObject facet=new JSONObject().put("role",offer.detail().getString("role")).put("key",offer.detail().getString("key")).put("value",offer.detail().getString("value"));
            payload.put("facet",facet).put("score",score).put("ratingScale","asterion.personal-rating.signed/1");
            method="statement";label="Personal appreciation of "+facet.getString("value")+": "+(score>0?"+":"")+score;
        }else{
            NexusLibraryProtocol.require(offer.kind().equals("usage")&&Set.of("read","replay","return","choose","finish").contains(action)&&Set.of("personal-appreciation","inspection","translation","reference","work-task","other").contains(purpose),"Explicit consumption action and purpose required");
            payload.put("sha256",offer.id()).put("action",action).put("purpose",purpose);method="consumption_purpose";label="Your confirmed purpose: "+purpose.replace('-',' ')+" ("+action+")";
        }
        String id="nexus-question-"+NexusLibraryProtocol.hash((offer.peerPin()+"\n"+offer.id()+"\n"+offer.revision()+"\n"+payload).getBytes(StandardCharsets.UTF_8));
        JSONObject proposal=new JSONObject().put("package",PACKAGE).put("action",PREFIX+method).put("payload",payload);
        AssistantCapabilities.validate(c,proposal); // same signed action admission as Assistant's review
        return new ReviewedAnswer(offer,proposal,id,label);
    }
    static synchronized JSONObject submitReviewedAnswer(Context c,ReviewedAnswer reviewed)throws Exception{
        Offer offer=reviewed.offer();
        NexusLibraryProtocol.require(offer.peerPin().equals(identity(c)),"Original reviewed Nexus peer changed");
        return submitReviewedMutation(c,new JSONObject(reviewed.proposal().toString()).put("request_id",reviewed.requestId()),offer.peerPin());
    }
    /** All nine direct owner-reviewed preference mutations use the same
     * sealed outbox. Callers with an additional source-evidence lease must
     * use their own lease-bound receipt route, not this replayable admission. */
    static synchronized JSONObject submitReviewedMutation(Context c,JSONObject approved,String peerPin)throws Exception{
        NexusLibraryProtocol.require(peerPin.equals(identity(c))&&NexusPreferenceWire.reviewed(approved.getString("package"),approved.getString("action")),"Original reviewed Nexus peer changed");
        JSONObject proposal=new JSONObject(approved.toString());String id=proposal.getString("request_id"),action=proposal.getString("action");
        NexusLibraryProtocol.require(id.matches("[A-Za-z0-9_.:-]{8,100}")&&proposal.length()==5&&proposal.optString("expected_authority_revision").matches("[a-f0-9]{64}"),"Exact reviewed Nexus mutation scope required");
        NexusPreferenceWire.requireMutation(action,proposal.getJSONObject("payload"));
        android.content.SharedPreferences prefs=c.getSharedPreferences("nexus-preference-communication",Context.MODE_PRIVATE);
        String key="pendingAnswer:"+id,saved=prefs.getString(key,"");
        if(NexusPreferenceOutbox.sealed(saved)){
            JSONObject retained=NexusPreferenceOutbox.open(id,saved),exact=retained.getJSONObject("proposal");
            JSONObject comparable=new JSONObject(exact.toString());if(!proposal.getJSONObject("payload").has("observedAt"))comparable.getJSONObject("payload").remove("observedAt");
            NexusLibraryProtocol.require(peerPin.equals(retained.opt("peerPin"))&&NexusSpecialistDelivery.digest(comparable).equals(NexusSpecialistDelivery.digest(proposal)),"Conflicting exact reviewed answer");
            proposal=exact;
        }else{
            // A prior identical reviewed answer may have already settled
            // and discarded its clear-text delivery bytes. Its request ID
            // binds the original semantic answer, not a later observation
            // clock; recover its receipt instead of manufacturing new bytes.
            if(AppBridge.hasReviewedPreferenceJournal(c,id)){
                JSONObject receipt=AppBridge.operation(c,PACKAGE,id,false);
                settleAnswer(prefs,key,receipt,id);return receipt;
            }
            // Legacy pending marker without any admitted operation contains
            // no payload. This is a new explicit review of the identical
            // answer, so a fresh exact admission is now authorized.
            JSONObject payload=proposal.getJSONObject("payload");String method=action.substring(PREFIX.length());
            if(!Set.of("objective_mutate","retract").contains(method)&&!payload.has("observedAt"))payload.put("observedAt",System.currentTimeMillis());
            JSONObject exact=new JSONObject().put("peerPin",peerPin).put("proposal",proposal);
            NexusLibraryProtocol.require(prefs.edit().putString(key,NexusPreferenceOutbox.seal(id,exact)).commit(),"Cannot retain exact approved answer");
        }
        JSONObject receipt=AppBridge.resumeReviewedPreference(c,proposal,peerPin);
        settleAnswer(prefs,key,receipt,id);return receipt;
    }
    private static String settleAnswer(android.content.SharedPreferences prefs,String key,JSONObject receipt,String id)throws Exception{
        String status=verifyAnswer(receipt,id)!=null?"Nexus confirmed your previous answer.":
            Set.of("rejected","failed","cancelled","request_id_collision").contains(receipt.optString("status"))||
            "not_dispatched".equals(receipt.optString("status"))&&!receipt.optBoolean("retry_safe",false)?
            "Nexus did not accept your previous answer. No confirmation was recorded.":"";
        if(!status.isBlank())NexusLibraryProtocol.require(prefs.edit().remove(key).putString("lastAnswerStatus",status).commit(),"Preference receipt settlement not retained");
        return status;
    }
    private static JSONObject verifyAnswer(JSONObject receipt,String id)throws Exception{
        if(!receipt.optBoolean("ok")||!"completed".equals(receipt.optString("status")))return null;
        JSONObject raw=receipt.getJSONObject("result");
        NexusLibraryProtocol.require(id.equals(receipt.optString("request_id")),"Exact Nexus answer receipt is invalid");
        return NexusPreferenceWire.completedReceipt(raw,raw.getString("action"),id);
    }
    static boolean completedAnswer(JSONObject receipt,String id)throws Exception{return verifyAnswer(receipt,id)!=null;}

    /** One contextual recheck, preserving the existing Assistant request ID. */
    static synchronized JSONObject recoverReviewedMutation(Context c,String id)throws Exception{
        android.content.SharedPreferences prefs=c.getSharedPreferences("nexus-preference-communication",Context.MODE_PRIVATE);
        String key="pendingAnswer:"+id,raw=prefs.getString(key,"");if(!NexusPreferenceOutbox.sealed(raw))return null;
        JSONObject retained=NexusPreferenceOutbox.open(id,raw),proposal=retained.getJSONObject("proposal");
        NexusLibraryProtocol.require(id.equals(proposal.opt("request_id"))&&NexusPreferenceWire.reviewed(proposal.getString("package"),proposal.getString("action")),"Exact pending answer changed");
        String current=identity(c);if(!current.equals(retained.opt("peerPin")))return null;
        JSONObject receipt=AppBridge.resumeReviewedPreference(c,proposal,current);settleAnswer(prefs,key,receipt,id);return receipt;
    }
    static boolean hasPendingAnswers(Context c){
        for(String key:c.getSharedPreferences("nexus-preference-communication",Context.MODE_PRIVATE).getAll().keySet())if(key.startsWith("pendingAnswer:"))return true;
        return false;
    }
    static synchronized String recoverAnswer(Context c)throws Exception{
        // An answer already approved by the owner is a durable outbox item,
        // not another personal preference. Only this same current peer and
        // exact reviewed payload can be admitted; uncertain sends require an
        // explicit receiver absence proof. Upgraded peers are status-only.
        String current=identity(c);
        android.content.SharedPreferences prefs=c.getSharedPreferences("nexus-preference-communication",Context.MODE_PRIVATE);
        String pending="";
        for(java.util.Map.Entry<String,?> entry:prefs.getAll().entrySet()){
            if(!entry.getKey().startsWith("pendingAnswer:")||!(entry.getValue() instanceof String raw))continue;
            String key=entry.getKey(),id=key.substring("pendingAnswer:".length());
            try{
                boolean journal=AppBridge.hasReviewedPreferenceJournal(c,id);
                JSONObject receipt;
                if(NexusPreferenceOutbox.sealed(raw)){
                    JSONObject retained=NexusPreferenceOutbox.open(id,raw),proposal=retained.getJSONObject("proposal");
                    NexusLibraryProtocol.require(id.equals(proposal.opt("request_id"))&&NexusPreferenceWire.reviewed(proposal.getString("package"),proposal.getString("action")),"Exact pending answer changed");
                    if(current.equals(retained.opt("peerPin")))receipt=AppBridge.resumeReviewedPreference(c,proposal,current);
                    else if(journal&&AppBridge.reviewedPreferenceJournalCurrent(c,id))receipt=AppBridge.operation(c,PACKAGE,id,false);
                    else {pending="A previous Nexus answer belongs to an older approval. No operation was replayed.";
                        NexusLibraryProtocol.require(prefs.edit().remove(key).putString("lastAnswerStatus",pending).commit(),"Revoked answer retention could not be retired");continue;}
                }else if(journal&&AppBridge.reviewedPreferenceJournalCurrent(c,id))receipt=AppBridge.operation(c,PACKAGE,id,false);
                else if(!journal){prefs.edit().remove(key).putString("lastAnswerStatus","A previous Nexus answer was not admitted for delivery.").commit();continue;}
                else{pending="A previous Nexus answer belongs to an older approval. No operation was replayed.";continue;}
                String settled=settleAnswer(prefs,key,receipt,id);if(!settled.isBlank())return settled;
                pending="The previous Nexus answer is awaiting its exact receipt.";
            }catch(Exception unavailable){pending="The previous Nexus answer is awaiting its exact receipt.";}
        }
        return pending.isBlank()?prefs.getString("lastAnswerStatus",""):pending;
    }

    static String peerIdentity(Context c)throws Exception{return identity(c);}
    static JSONObject deliverImprovementResult(Context c,String pin,JSONObject receipt)throws Exception{
        JSONObject r=request(c.getApplicationContext(),pin,PREFIX+"improvement_receipt",new JSONObject().put("profile",receipt.getString("profile"))
            .put("reportId",receipt.getString("reportId")).put("disposition","investigation-result").put("result",receipt)
            .put("receiptSha256",NexusSpecialistDelivery.digest(receipt)),new CancellationSignal());
        NexusLibraryProtocol.require(receipt.getString("reportId").equals(r.opt("reportId"))&&receipt.getString("jobId").equals(r.opt("jobId"))&&receipt.getString("resultDigest").equals(r.opt("resultDigest"))&&Boolean.FALSE.equals(r.opt("softwareChangeAuthorized")),"Exact improvement receipt not accepted");
        if(receipt.has("qualificationReceiptDigest"))NexusLibraryProtocol.require(receipt.getString("qualificationReceiptDigest").equals(r.opt("qualificationReceiptDigest"))&&Boolean.valueOf(receipt.getBoolean("behaviorQualified")).equals(r.opt("behaviorQualified"))&&Boolean.FALSE.equals(r.opt("currentPhoneBehaviorReverified")),"Independent worker qualification not retained");
        return r;
    }

}
