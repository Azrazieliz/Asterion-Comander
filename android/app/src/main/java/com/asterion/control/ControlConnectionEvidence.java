package com.asterion.control;

import org.json.JSONArray;
import org.json.JSONObject;

/** Read-only, timestamped local observations. No remote request, routing
 * choice, credentials, worker disclosure, or device operation is issued. */
final class ControlConnectionEvidence {
    private ControlConnectionEvidence(){}
    static final String METADATA="phone connection network internet wifi cellular VPN gateway relay Windows worker local agent readiness téléphone connexion réseau";
    interface Sample { JSONObject get()throws Exception; }
    record Lease(String project,String conversation,String descriptor,Sample sample) {
        JSONObject snapshot()throws Exception{return new JSONObject(descriptor);}
        String revision()throws Exception{return ControlCognitiveTasks.requestSha256(snapshot());}
        String root()throws Exception{return "reviewed-connection-status:"+revision();}
        boolean stateCurrent(){
            try{return ControlCognitiveTasks.requestSha256(snapshot().getJSONObject("state")).equals(
                ControlCognitiveTasks.requestSha256(state(sample.get())));}
            catch(Exception unavailable){return false;}
        }
        JSONObject evidence()throws Exception{
            String root=root();JSONObject snapshot=snapshot(),state=snapshot.getJSONObject("state");
            JSONArray facts=new JSONArray();
            for(java.util.Iterator<String> fields=state.keys();fields.hasNext();){
                String field=fields.next();observe(facts,root,field,new JSONArray().put(root).put(state.get(field)));
            }
            observe(facts,root,"connection_observed_at_ms",new JSONArray().put(root).put(snapshot.getLong("observedAt")));
            observe(facts,root,"alias_of",new JSONArray().put("connection-"+revision().substring(0,12)).put(root));
            observe(facts,root,"alias_of",new JSONArray().put("connection status").put(root));
            byte[] digest=java.security.MessageDigest.getInstance("SHA-256").digest(descriptor.getBytes(java.nio.charset.StandardCharsets.UTF_8));
            StringBuilder sha=new StringBuilder();for(byte b:digest)sha.append(String.format(java.util.Locale.ROOT,"%02x",b&255));
            return new JSONObject().put("sourceRoot",root).put("sourceRevision",revision()).put("sourceSha256",sha.toString())
                .put("kind","typed-observation").put("text",descriptor).put("facts",facts);
        }
    }
    static Lease observe(String project,String conversation,Sample sample,long time)throws Exception{
        JSONObject state=state(sample.get());
        JSONObject snapshot=new JSONObject().put("project",project).put("conversation",conversation).put("observedAt",time).put("state",state);
        return new Lease(project,conversation,snapshot.toString(),sample);
    }
    private static void observe(JSONArray facts,String root,String predicate,JSONArray args)throws Exception{
        JSONObject atom=new JSONObject().put("predicate",predicate).put("arguments",args).put("negative",false);
        facts.put(new JSONObject().put("id","connection-observation:"+ControlCognitiveTasks.requestSha256(atom))
            .put("atom",atom).put("epistemic","observed").put("sources",new JSONArray().put(root)));
    }
    private static JSONObject state(JSONObject raw)throws Exception{
        JSONObject state=new JSONObject().put("windows_worker_status","not_measured");
        for(String field:new String[]{"local_agent_ready","phone_native_local_operations_require_pc","remote_phone_commands_require_gateway_host","windows_remote_operations_require_worker","network_observation_available"})
            copyBoolean(state,field,raw,field);
        if(Boolean.TRUE.equals(raw.opt("network_observation_available"))){
            Object network=raw.opt("network");
            if(network instanceof String mode&&java.util.Set.of("offline","vpn","cellular","wifi","ethernet","other").contains(mode))state.put("network_mode",mode);
            copyBoolean(state,"os_internet_capability",raw,"connected");
            copyBoolean(state,"os_internet_validated",raw,"validated");
        }
        JSONObject direct=raw.optJSONObject("direct_mcp");
        if(direct!=null){
            copyBoolean(state,"authenticated_gateway_connected",direct,"connected");
            copyBoolean(state,"gateway_heartbeat_recent",direct,"heartbeat_recent");
        }
        return state;
    }
    private static void copyBoolean(JSONObject out,String target,JSONObject in,String source)throws Exception{
        if(in.opt(source) instanceof Boolean value)out.put(target,value);
    }
}
