package com.asterion.control;

import org.json.JSONArray;
import org.json.JSONObject;

/** One search continuation across two independently owned encrypted stores.
 * Original identities are never merged, copied or silently replaced. */
final class ControlWorkspaceSearchFlow {
    private static final String COMBINED="asterion.control.workspace-combined-search-cursor/1";
    interface Search {JSONObject page(String project,String literal,JSONObject cursor)throws Exception;}
    private ControlWorkspaceSearchFlow(){}
    static JSONObject page(String project,String literal,JSONObject cursor,Search work,Search assistant)throws Exception{
        if(project==null||project.isBlank()||"*".equals(project)||literal==null||literal.isEmpty()||literal.length()>4096)
            throw new IllegalArgumentException("Choose an exact project and literal text.");
        String query=ControlReviewedEvidence.sha(literal),stage="work";JSONObject child=null,workEnd=null;
        if(cursor!=null){
            if(!COMBINED.equals(cursor.opt("schema"))||!project.equals(cursor.opt("project"))||!query.equals(cursor.opt("querySha256")))
                throw new SecurityException("Selected workspace search changed.");
            stage=cursor.getString("store");child=cursor.optJSONObject("child");workEnd=cursor.optJSONObject("workEnd");
            if(!"work".equals(stage)&&!"assistant".equals(stage)||"work".equals(stage)&&(workEnd!=null||child==null)||
                "assistant".equals(stage)&&workEnd==null)throw new SecurityException("Invalid workspace search continuation");
        }
        if("work".equals(stage)){
            JSONObject result=exact(work.page(project,literal,child),project,query);
            if(!result.getBoolean("complete"))return bind(result,"work",project,query,result.getJSONObject("cursor"),null,false);
            workEnd=new JSONObject().put("schema","asterion.control.workspace-original-search-cursor/1").put("project",project)
                .put("querySha256",query).put("sourceManifestSha256",result.getString("sourceManifestSha256"))
                .put("sourceOrdinal",result.getInt("sourceCount")).put("offsetUtf16",0);
            if(result.getJSONArray("hits").length()>0)return bind(result,"work",project,query,null,workEnd,false);
            // Empty exhausted Work stage: continue immediately to actual
            // Chat text instead of presenting a misleading empty final page.
            stage="assistant";child=null;
        }
        // Revalidate the previously exhausted Work manifest without opening
        // earlier source text. Any project-source change retires continuation.
        JSONObject prior=exact(work.page(project,literal,workEnd),project,query);
        if(!prior.getBoolean("complete")||prior.getJSONArray("hits").length()!=0||
            !workEnd.getString("sourceManifestSha256").equals(prior.opt("sourceManifestSha256")))
            throw new SecurityException("Earlier original source set changed. Start a new search.");
        JSONObject result=exact(assistant.page(project,literal,child),project,query);
        boolean done=result.getBoolean("complete");
        return bind(result,"assistant",project,query,done?null:result.getJSONObject("cursor"),workEnd,done);
    }
    private static JSONObject exact(JSONObject result,String project,String query)throws Exception{
        if(!"asterion.control.workspace-original-search/1".equals(result.opt("schema"))||!project.equals(result.opt("project"))||
            !query.equals(result.opt("querySha256"))||!NexusLibraryProtocol.sha(result.optString("sourceManifestSha256"))||
            !Boolean.FALSE.equals(result.opt("externalEffectsAuthorized")))throw new SecurityException("Selected source search changed");
        return result;
    }
    private static JSONObject bind(JSONObject result,String store,String project,String query,JSONObject next,JSONObject workEnd,boolean done)throws Exception{
        JSONArray hits=result.getJSONArray("hits");for(int i=0;i<hits.length();i++)hits.getJSONObject(i).put("sourceStore",store);
        result.put("sourceStore",store).put("complete",done);result.remove("cursor");
        if(!done){
            String nextStore="work".equals(store)&&workEnd!=null?"assistant":store;
            JSONObject c=new JSONObject().put("schema",COMBINED).put("project",project).put("querySha256",query).put("store",nextStore);
            if(next!=null)c.put("child",next);if(workEnd!=null)c.put("workEnd",workEnd);
            result.put("cursor",c);
        }
        return result;
    }
}
