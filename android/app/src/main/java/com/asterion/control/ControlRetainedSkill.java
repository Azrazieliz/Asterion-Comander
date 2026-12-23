package com.asterion.control;

import org.json.JSONArray;
import org.json.JSONObject;

/** Source-scoped retained mechanism discovery. A durable evidence record is
 * not evidence that the underlying native workspace still runs that revision. */
final class ControlRetainedSkill {
    private ControlRetainedSkill(){}
    record Workspace(String project,String conversation,String skill,String generation){
        static Workspace of(JSONObject descriptor){
            return new Workspace(descriptor.optString("project","General"),descriptor.optString("conversation_id",""),
                descriptor.optString("skill_id","primary"),descriptor.optString("source_generation","initial"));
        }
    }
    static int rank(JSONObject row,JSONObject candidate,String project,String conversation){
        if(candidate==null||!"memory".equals(row.optString("category"))||!project.equals(row.opt("project"))||
            !project.equals(candidate.opt("project")))return 0;
        String scope=row.optString("scope");
        return conversation.equals(candidate.opt("conversation_id"))&&scope.equals("conversation:"+conversation)?2:
            !candidate.has("conversation_id")&&scope.startsWith("task:")?1:0;
    }
    static JSONObject inspect(JSONObject owner,Workspace workspace,ControlNativeCognition.Kernel invoke)throws Exception{
        JSONObject request=new JSONObject().put("operation","evolution.inspect").put("project",workspace.project())
            .put("skill_id",workspace.skill()).put("source_generation",workspace.generation())
            .put("requestId",owner.optString("requestId",""));
        if(!workspace.conversation().isEmpty())request.put("conversation_id",workspace.conversation());
        try{
            JSONObject response=invoke.call(request);
            if(response==null||!(response.opt("current") instanceof String pin)||(!pin.isEmpty()&&!pin.matches("[a-f0-9]{64}")))return null;
            return response;
        }catch(InterruptedException stopped){throw stopped;}
        catch(Exception unavailable){return null;}
    }
    static boolean active(JSONObject descriptor,String revision,JSONObject inspected)throws Exception{
        if(inspected==null||!revision.equals(inspected.opt("current"))||inspected.optBoolean("requalificationRequired"))return false;
        JSONObject artifact=inspected.optJSONObject("artifact");
        if(artifact==null||!"asterion-native-executable".equals(artifact.opt("kind"))||
            !"ControlCandidate/apply".equals(artifact.opt("entrypoint"))||!revision.equals(artifact.opt("revision")))return false;
        JSONObject wanted=descriptor.getJSONObject("domain"),live=artifact.optJSONObject("domain");
        if(live==null||wanted.length()!=live.length())return false;
        for(java.util.Iterator<String> it=wanted.keys();it.hasNext();){
            String input=it.next();JSONArray before=wanted.optJSONArray(input),now=live.optJSONArray(input);
            if(before==null||before.length()!=2||now==null||now.length()!=2)return false;
            for(int i=0;i<2;i++){
                Object expected=before.opt(i),actual=now.opt(i);
                if(!(expected instanceof Integer||expected instanceof Long)||!(actual instanceof Integer||actual instanceof Long)||
                    ((Number)expected).longValue()!=((Number)actual).longValue())return false;
            }
        }
        return true;
    }
    /** Reviewed Chat can inspect only the exact native workspace of a
     * currently eligible retained record, never a caller-provided path. */
    static boolean permitsInspection(ControlCognitiveStore store,String project,String conversation,JSONObject request)throws Exception{
        if(!"evolution.inspect".equals(request.opt("operation"))||!project.equals(request.opt("project"))||
            !(request.opt("skill_id") instanceof String)||!(request.opt("source_generation") instanceof String)||
            request.has("conversation_id")&&!conversation.equals(request.opt("conversation_id")))return false;
        int expected=request.has("conversation_id")?6:5;
        if(request.length()!=expected||!(request.opt("requestId") instanceof String))return false;
        JSONObject rows=store.scopedRetainedSkills(project,conversation);
        for(java.util.Iterator<String> it=rows.keys();it.hasNext();){
            JSONObject row=rows.getJSONObject(it.next()),descriptor=ControlNativeCognition.qualifiedRetainedInvocation(row);
            if(rank(row,descriptor,project,conversation)==0)continue;
            Workspace workspace=Workspace.of(descriptor);
            if(workspace.skill().equals(request.opt("skill_id"))&&workspace.generation().equals(request.opt("source_generation"))&&
                workspace.conversation().equals(request.optString("conversation_id","")))return true;
        }
        return false;
    }
    static JSONArray catalog(ControlCognitiveStore store,JSONObject owner,ControlNativeCognition.Kernel invoke)throws Exception{
        String project=owner.optString("project","General"),conversation=owner.getString("conversation_id");
        if(conversation.isBlank())throw new SecurityException("skill_catalog_conversation_scope");
        JSONObject rows=store.scopedRetainedSkills(project,conversation);
        java.util.Map<Workspace,JSONObject> probes=new java.util.HashMap<>();
        java.util.ArrayList<JSONObject> eligible=new java.util.ArrayList<>();
        java.util.Map<JSONObject,String> identities=new java.util.IdentityHashMap<>();
        for(java.util.Iterator<String> it=rows.keys();it.hasNext();){
            String recordId=it.next();JSONObject row=rows.getJSONObject(recordId),descriptor=ControlNativeCognition.qualifiedRetainedInvocation(row);
            int rank=rank(row,descriptor,project,conversation);
            if(rank==0)continue;
            Workspace workspace=Workspace.of(descriptor);
            if(!probes.containsKey(workspace))probes.put(workspace,inspect(owner,workspace,invoke));
            JSONObject observed=probes.get(workspace);String revision=descriptor.getString("expectedRevision");
            String state=observed==null?"unverified":active(descriptor,revision,observed)?"active-verified":"retained-not-verified-active";
            JSONObject item=new JSONObject().put("skillId",descriptor.getString("skill_id")).put("revision",revision)
                .put("domain",new JSONObject(descriptor.getJSONObject("domain").toString())).put("scope",rank==2?"conversation":"project")
                .put("state",state).put("observedAtMs",System.currentTimeMillis()).put("externalEffectsAuthorized",false);
            eligible.add(item);identities.put(item,recordId);
        }
        // A source or record may have been withdrawn during inspection.
        // Never deliver a candidate from the old snapshot in that case.
        JSONObject current=store.scopedRetainedSkills(project,conversation);
        java.util.Iterator<JSONObject> iterator=eligible.iterator();
        while(iterator.hasNext()){
            JSONObject item=iterator.next();String id=identities.get(item);
            JSONObject before=rows.getJSONObject(id),after=current.optJSONObject(id);
            if(after==null||rank(after,ControlNativeCognition.qualifiedRetainedInvocation(after),project,conversation)==0||
                !ControlCognitiveTasks.requestSha256(before).equals(ControlCognitiveTasks.requestSha256(after)))iterator.remove();
        }
        eligible.sort(java.util.Comparator.comparing((JSONObject row)->row.optString("skillId"))
            .thenComparing(row->row.optString("revision")).thenComparing(row->row.optString("scope")));
        return new JSONArray(eligible);
    }
}
