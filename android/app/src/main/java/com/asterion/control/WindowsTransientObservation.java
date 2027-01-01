package com.asterion.control;

import android.content.Context;
import android.content.SharedPreferences;
import org.json.JSONArray;
import org.json.JSONObject;
import java.util.HashSet;
import java.util.Set;
import java.util.UUID;
import java.util.concurrent.atomic.AtomicBoolean;
import java.util.concurrent.atomic.AtomicReference;

/** A single owner-selected, historical desktop observation. Never carries an
 * operation ticket into native cognition and never opens a worker route.
 * Its pairing/content lease belongs to the process, not an Activity view. */
final class WindowsTransientObservation implements AutoCloseable {
    static final String EXTRA="com.asterion.control.PRIVATE_WINDOWS_OBSERVATION";
    private static final AtomicReference<WindowsTransientObservation> HANDOFF=new AtomicReference<>();
    private final String id=UUID.randomUUID().toString();
    private final Scope scope;
    private final AtomicBoolean claimed=new AtomicBoolean();
    private volatile String evidence;
    private volatile Runnable revokeCallback;

    /** Keep the capture interval bound to the same worker AND phone pairing.
     * A change-away/back is revocation too. The listener does not own an
     * Activity reference; closing the lease releases the listeners and source. */
    static final class Scope implements AutoCloseable {
        final Context app;
        private final SharedPreferences control,agent,policy;
        private final String url,windows,phone;
        private final AtomicBoolean revoked=new AtomicBoolean();
        private final SharedPreferences.OnSharedPreferenceChangeListener listener;
        private volatile Runnable retired;
        Scope(Context owner){
            app=owner.getApplicationContext();control=app.getSharedPreferences("control",Context.MODE_PRIVATE);
            agent=app.getSharedPreferences("agent",Context.MODE_PRIVATE);policy=app.getSharedPreferences("owner_security_policy_v1",Context.MODE_PRIVATE);
            url=control.getString("url","");windows=control.getString("token","");phone=agent.getString("token","");
            listener=(prefs,key)->{if(key==null||(prefs==control&&Set.of("url","token").contains(key))||
                (prefs==agent&&Set.of("token",AgentService.PREF_REMOTE_ENABLED).contains(key))||prefs==policy)close();};
            control.registerOnSharedPreferenceChangeListener(listener);agent.registerOnSharedPreferenceChangeListener(listener);policy.registerOnSharedPreferenceChangeListener(listener);
            if(!current())close();
        }
        boolean current(){return !revoked.get()&&!url.isBlank()&&windows.length()>=32&&phone.length()>=32&&
            url.equals(control.getString("url",""))&&windows.equals(control.getString("token",""))&&phone.equals(agent.getString("token",""))&&
            agent.getBoolean(AgentService.PREF_REMOTE_ENABLED,false)&&ControlSecurityPolicy.canRemote(app,"GET","/health")&&
            ControlSecurityPolicy.canRemote(app,"GET","/ui");}
        void onRetire(Runnable task){retired=task;if(revoked.get())task.run();}
        public void close(){if(revoked.compareAndSet(false,true)){control.unregisterOnSharedPreferenceChangeListener(listener);agent.unregisterOnSharedPreferenceChangeListener(listener);policy.unregisterOnSharedPreferenceChangeListener(listener);Runnable task=retired;if(task!=null)task.run();}}
    }
    private WindowsTransientObservation(Scope scope,String evidence){this.scope=scope;this.evidence=evidence;scope.onRetire(()->{this.evidence=null;HANDOFF.compareAndSet(this,null);Runnable task=revokeCallback;if(task!=null)task.run();});}
    static WindowsTransientObservation capture(Scope scope,JSONObject observed,long capturedAt)throws Exception{
        if(scope==null||!scope.current())throw new SecurityException("Original desktop observation authority revoked");
        String projected=project(observed,capturedAt).toString();
        if(!scope.current())throw new SecurityException("Original desktop observation authority changed");
        return new WindowsTransientObservation(scope,projected);
    }
    String offer(){
        if(!current()||claimed.get())return "";
        WindowsTransientObservation previous=HANDOFF.getAndSet(this);if(previous!=null&&previous!=this)previous.close();
        new android.os.Handler(android.os.Looper.getMainLooper()).postDelayed(()->{if(HANDOFF.compareAndSet(this,null))close();},60_000);
        return id;
    }
    static WindowsTransientObservation claim(String id){
        WindowsTransientObservation pending=HANDOFF.get();
        if(pending==null||!pending.id.equals(id)||!HANDOFF.compareAndSet(pending,null))return null;
        if(!pending.current()||!pending.claimed.compareAndSet(false,true)){pending.close();return null;}
        return pending;
    }
    boolean current(){return evidence!=null&&scope.current();}
    void onRevoked(Runnable task){revokeCallback=task;if(!current())task.run();}
    JSONObject source()throws Exception{
        String exact=evidence;if(!current()||exact==null)throw new SecurityException("Original Windows observation revoked");
        JSONObject out=new JSONObject(exact);if(!current())throw new SecurityException("Original Windows observation changed");return out;
    }
    public void close(){HANDOFF.compareAndSet(this,null);evidence=null;revokeCallback=null;scope.close();}

    private static final Set<String> ACTIONS=Set.of("focus","invoke","toggle","set_value");
    private static JSONObject node(JSONObject raw,int ordinal,HashSet<String> seen)throws Exception{
        String ticket=raw.getString("ticket"),name=raw.getString("name"),automation=raw.getString("automation_id"),type=raw.getString("control_type");
        if(!ticket.matches("[a-f0-9]{32}")||!seen.add(ticket)||name.length()>2048||automation.length()>2048||type.isBlank()||type.length()>256)
            throw new IllegalArgumentException("Invalid Windows observation identity");
        for(String flag:new String[]{"enabled","offscreen","password","children"})if(!(raw.get(flag) instanceof Boolean))throw new IllegalArgumentException("Invalid Windows observation flag");
        boolean password=raw.getBoolean("password"),offscreen=raw.getBoolean("offscreen"),enabled=raw.getBoolean("enabled");
        JSONArray supported=raw.getJSONArray("actions");HashSet<String> actions=new HashSet<>();
        for(int i=0;i<supported.length();i++){String action=supported.getString(i);if(!ACTIONS.contains(action)||!actions.add(action))throw new IllegalArgumentException("Invalid Windows observed operation");}
        if((password||offscreen||!enabled)&&!actions.isEmpty()||password&&(!name.isEmpty()||!automation.isEmpty()))throw new IllegalArgumentException("Protected Windows observation");
        // Observe advertised operation names only, never provider dispatch
        // tickets, runtime IDs, credentials, window handles or arbitrary data.
        return new JSONObject().put("ordinal",ordinal).put("name",name).put("automationId",automation).put("type",type)
            .put("enabled",enabled).put("offscreen",offscreen).put("protected",password).put("hasChildren",raw.getBoolean("children"))
            .put("observedSupportedPatterns",new JSONArray(new java.util.TreeSet<>(actions)));
    }
    private static void fact(JSONArray facts,String root,String predicate,Object... args)throws Exception{
        JSONArray operands=new JSONArray();for(Object value:args)operands.put(value);
        JSONObject atom=new JSONObject().put("predicate",predicate).put("arguments",operands).put("negative",false);
        facts.put(new JSONObject().put("id",root+":fact:"+facts.length()).put("atom",atom).put("epistemic","observed").put("sources",new JSONArray().put(root)));
    }
    static JSONObject project(JSONObject original,long observedAt)throws Exception{
        if(observedAt<=0||!Boolean.TRUE.equals(original.opt("ok"))||!"windows_ui_automation_control_view".equals(original.opt("source"))||
            !Boolean.FALSE.equals(original.opt("pixel_fallback_used"))||!Boolean.TRUE.equals(original.getJSONObject("window").opt("foreground_bound")))throw new IllegalArgumentException("Actual foreground UIA source required");
        JSONArray children=original.getJSONArray("children");if(children.length()>16)throw new IllegalArgumentException("Invalid observed page extent");
        HashSet<String> seen=new HashSet<>();JSONArray nodes=new JSONArray().put(node(original.getJSONObject("parent"),0,seen));
        for(int i=0;i<children.length();i++)nodes.put(node(children.getJSONObject(i),i+1,seen));
        Object cursor=original.opt("next_after");if(cursor!=JSONObject.NULL&&(children.length()==0||!children.getJSONObject(children.length()-1).getString("ticket").equals(cursor)))throw new IllegalArgumentException("Invalid observed page cursor");
        JSONObject body=new JSONObject().put("schema","asterion.control.private-windows-observation/1")
            .put("originalWorkerReceiptSha256",ControlReviewedEvidence.sha(original.toString())).put("observedAtMs",observedAt)
            .put("foregroundAtCapture",true).put("currentForegroundEstablished",false).put("childPageContinues",cursor!=JSONObject.NULL)
            .put("completeDesktopEstablished",false).put("externalEffectsAuthorized",false).put("privateTransient",true).put("nodes",nodes);
        String text=body.toString(),digest=ControlReviewedEvidence.sha(text),root="reviewed-windows-observation:"+digest;
        JSONArray facts=new JSONArray();fact(facts,root,"windows_ui_observed_at_ms",root,observedAt);fact(facts,root,"alias_of","Windows control observation",root);
        for(int i=0;i<nodes.length();i++){
            JSONObject row=nodes.getJSONObject(i);String identity=root+":control:"+i;
            fact(facts,root,"windows_control_type",identity,row.getString("type"));
            fact(facts,root,"windows_control_observed_enabled",identity,row.getBoolean("enabled"));
            fact(facts,root,"windows_control_observed_offscreen",identity,row.getBoolean("offscreen"));
            fact(facts,root,"windows_control_protected",identity,row.getBoolean("protected"));
            fact(facts,root,"windows_control_has_children",identity,row.getBoolean("hasChildren"));
            if(!row.getString("name").isEmpty()){fact(facts,root,"windows_control_name",identity,row.getString("name"));fact(facts,root,"alias_of",row.getString("name"),identity);}
            if(!row.getString("automationId").isEmpty())fact(facts,root,"windows_control_automation_id",identity,row.getString("automationId"));
            JSONArray patterns=row.getJSONArray("observedSupportedPatterns");for(int j=0;j<patterns.length();j++)fact(facts,root,"windows_control_observed_pattern",identity,patterns.getString(j));
            if(i>0)fact(facts,root,"windows_control_observed_child",root+":control:0",identity);
        }
        return new JSONObject().put("sourceRoot",root).put("sourceRevision",digest).put("sourceSha256",digest).put("kind","typed-observation").put("text",text).put("facts",facts);
    }
}
