package com.asterion.control;
import org.json.JSONArray;
import org.json.JSONObject;
import android.content.Context;
/** Compound Work member for an existing, exactly approved pure native Skill Studio
 * capsule. The owner selects its typed data locally. Matching objective text
 * can propose a member, but cannot select new inputs, versions, or permissions. */
final class ControlApprovedSkillWork {
    static final String OPERATION="cognition.integration.approved_skill.work",AUTHORITY="asterion.control.owner-admitted-approved-skill-work/1",SOURCE_KIND="exact-reviewed-native-skill";
    private ControlApprovedSkillWork(){}
    static JSONArray choices(Context app)throws Exception{
        JSONArray rows=ControlIntegrationServices.observeSkillCatalog(app).getJSONObject("payload").getJSONArray("items"),out=new JSONArray();
        for(int i=0;i<rows.length();i++){JSONObject r=rows.getJSONObject(i);String id=r.optString("id");if("approved".equals(r.opt("state"))&&id.startsWith("native:")&&r.optLong("approved_ms")>0&&NexusLibraryProtocol.sha(r.optString("sha256")))out.put(new JSONObject().put("skillId",id).put("version",r.getInt("version")).put("revision",r.getString("sha256")).put("approvalMs",r.getLong("approved_ms")));}return out;
    }
    private static void same(JSONObject a,JSONObject b,String... fields)throws Exception{
        for(String k:fields)if(!a.has(k)||!b.has(k)||!a.get(k).toString().equals(b.get(k).toString()))throw new SecurityException("approved capsule selection changed: "+k);
    }
    static JSONObject prepare(Context app,JSONObject choice,ControlNativeCognition.Kernel call)throws Exception{
        String pairing=ControlIntegrationServices.pairedScope(app);JSONObject approved=ControlIntegrationServices.approvedNativeCapsule(app,choice.getString("skillId"),call,true);
        same(approved,choice,"skillId","version","revision","approvalMs");
        JSONObject cap=approved.getJSONObject("capsule"),body=cap.getJSONObject("body");
        if(!pairing.equals(ControlIntegrationServices.pairedScope(app))||!Boolean.TRUE.equals(body.opt("portableStandaloneExecution"))||!Boolean.FALSE.equals(body.opt("ambientCapabilitiesAllowed"))||!Boolean.FALSE.equals(body.opt("externalEffectsAuthorized"))||!Boolean.FALSE.equals(body.opt("publicationAuthorized")))throw new SecurityException("exact standalone local computation required");
        return new JSONObject().put("sourceKind",SOURCE_KIND).put("skillId",choice.getString("skillId")).put("version",approved.getInt("version")).put("revision",approved.getString("revision")).put("approvalMs",approved.getLong("approvalMs")).put("pairingScope",pairing).put("artifactSha256",approved.getString("artifactSha256")).put("capsuleDigest",cap.getString("digest")).put("alias",body.getString("name")).put("originalSkillObjective",body.getString("originalObjective")).put("externalInputShape",body.getJSONObject("externalInputShape"));
    }
    /** Reject extra/linked ports rather than let purported input shadow an
     * internal dataflow edge. No sample values or defaults supplied. */
    static void typed(Object v,JSONObject s,int depth)throws Exception{ControlLocalSkillTypes.typed(v,s,depth);}
    static JSONObject scope(Context app,JSONObject selection,String project,ControlNativeCognition.Kernel call)throws Exception{
        if(!SOURCE_KIND.equals(selection.opt("sourceKind"))||project==null||project.isBlank())throw new SecurityException("reviewed skill project required");
        JSONObject base=prepare(app,selection,call);same(base,selection,"capsuleDigest","artifactSha256","pairingScope");JSONObject inputs=selection.getJSONObject("reviewedInputs");typed(inputs,base.getJSONObject("externalInputShape"),0);
        String digest=base.getString("capsuleDigest");base.put("shortAlias",base.getString("alias")).put("name",base.getString("alias")+" @ v"+base.getInt("version")).put("project",project).put("capabilityId","skill.compute_"+digest).put("resourceScope","control:approved-native-skill:"+digest).put("reviewedInputs",inputs).put("reviewedInputsSha256",ControlCognitiveTasks.requestSha256(inputs));return base.put("scopeDigest",ControlCognitiveTasks.requestSha256(base));
    }
    static JSONObject descriptor(JSONObject scope)throws Exception{return new JSONObject().put("id",scope.getString("capabilityId")).put("title",scope.getString("alias").replace('-',' ')).put("description",scope.getString("originalSkillObjective")).put("sourceKind",SOURCE_KIND).put("inputFields",new JSONArray().put("objective")).put("argumentContracts",new JSONArray().put(new JSONObject().put("name","objective").put("role","original-user-objective").put("required",true))).put("includesCapabilities",new JSONArray()).put("pure",true).put("publicationAuthorized",false);}
    static boolean current(Context app,JSONObject scope)throws Exception{
        // Re-hash local data and scope, and check independently refreshed
        // registry metadata before and after each native quantum.
        JSONObject base=new JSONObject(scope.toString());base.remove("scopeDigest");if(!ControlCognitiveTasks.requestSha256(base).equals(scope.opt("scopeDigest"))||!ControlCognitiveTasks.requestSha256(scope.getJSONObject("reviewedInputs")).equals(scope.opt("reviewedInputsSha256"))||!ControlIntegrationServices.pairedScope(app).equals(scope.opt("pairingScope")))return false;
        JSONObject row=ControlIntegrationServices.approvedNativeDefinition(app,scope.getString("skillId")),def=row.getJSONObject("definition");return row.getInt("version")==scope.getInt("version")&&row.getLong("approved_ms")==scope.getLong("approvalMs")&&row.getString("sha256").equals(scope.opt("revision"))&&def.getString("artifactSha256").equals(scope.opt("artifactSha256"))&&def.getString("nativeCapsuleDigest").equals(scope.opt("capsuleDigest"))&&ControlIntegrationServices.pairedScope(app).equals(scope.opt("pairingScope"));
    }
    static JSONObject admit(Context app,JSONObject scope,JSONObject plan,String project)throws Exception{
        if(!current(app,scope)||!project.equals(scope.opt("project"))||!"approved-skill-work".equals(plan.opt("kind"))||!scope.getString("capabilityId").equals(plan.opt("capability"))||plan.getJSONObject("inputs").length()!=1)throw new SecurityException("exact reviewed skill Work required");String goal=plan.getJSONObject("inputs").getString("objective");if(goal.isBlank())throw new SecurityException("empty reviewed objective");
        return new JSONObject().put("operation",OPERATION).put("hostApprovedSkillAuthority",AUTHORITY).put("reviewedSkillScope",scope).put("originalObjective",goal).put("skillInvocationId","skill-work:"+java.util.UUID.randomUUID()).put("project",project);
    }
    /** A single explicitly chosen approved computation needs no invented
     * second objective or native parallel plan. Only the exact registered
     * version and its owner-reviewed typed inputs may enter standalone Work. */
    static JSONObject admitStandalone(Context app,JSONObject scope,String project)throws Exception{
        if(!current(app,scope)||!project.equals(scope.opt("project"))||!SOURCE_KIND.equals(scope.opt("sourceKind")))throw new SecurityException("exact approved standalone skill Work required");
        typed(scope.getJSONObject("reviewedInputs"),scope.getJSONObject("externalInputShape"),0);
        return new JSONObject().put("operation",OPERATION).put("hostApprovedSkillAuthority",AUTHORITY).put("reviewedSkillScope",scope)
            .put("originalObjective",scope.getString("originalSkillObjective")).put("skillInvocationId","skill-work:"+java.util.UUID.randomUUID()).put("project",project)
            .put("standaloneSkillReviewDigest",scope.getString("scopeDigest"));
    }
    static boolean standalone(JSONObject req,JSONObject scope){
        return req.has("standaloneSkillReviewDigest")&&!req.has("parallelBundleDigest")&&!req.has("parallelBundleOwnerAdmitted")&&!req.has("parallelLaneId")&&!req.has("parallelSourceSnapshotDigest")&&!req.has("parallelSourceKind")&&!req.has("parallelCapability")
            &&NexusLibraryProtocol.sha(scope.optString("scopeDigest"))&&scope.optString("scopeDigest").equals(req.opt("standaloneSkillReviewDigest"))&&SOURCE_KIND.equals(scope.opt("sourceKind"))&&scope.optString("project").equals(req.opt("project"))&&scope.optString("originalSkillObjective").equals(req.opt("originalObjective"));
    }
    static JSONObject quantum(Context app,JSONObject req,ControlNativeCognition.Kernel call)throws Exception{
        JSONObject s=req.getJSONObject("reviewedSkillScope");String id=req.getString("skillInvocationId"),pin=s.getString("capsuleDigest");
        boolean single=standalone(req,s),parallel=!req.has("standaloneSkillReviewDigest")&&s.getString("scopeDigest").equals(req.opt("parallelSourceSnapshotDigest"))&&SOURCE_KIND.equals(req.opt("parallelSourceKind"))&&s.getString("capabilityId").equals(req.opt("parallelCapability"));
        if(!OPERATION.equals(req.opt("operation"))||!AUTHORITY.equals(req.opt("hostApprovedSkillAuthority"))||!current(app,s)||!s.getString("project").equals(req.opt("project"))||!(single||parallel))throw new SecurityException("current approved skill/input required");
        JSONObject saved=req.optJSONObject("checkpoint"),q=new JSONObject().put("operation","cognition.integration.native_skill.exact_transport").put("inputs",s.getJSONObject("reviewedInputs")).put("requestId",id).put("skillDigest",pin).put("grant",req.optJSONObject("grant")==null?new JSONObject():req.getJSONObject("grant"));if(saved==null){
            JSONObject loaded=ControlIntegrationServices.approvedNativeCapsule(app,s.getString("skillId"),call,true),cap=loaded.getJSONObject("capsule");same(loaded,s,"skillId","version","revision","approvalMs","artifactSha256");if(!pin.equals(cap.opt("digest")))throw new SecurityException("approved capsule changed");q.put("mode","start").put("capsuleJson",loaded.getString("capsuleJson")).put("artifactSha256",s.getString("artifactSha256"));
        }else{JSONObject cp=saved.getJSONObject("nativeCheckpoint");if(!"asterion.control.reviewed-native-skill-host-cursor/1".equals(saved.opt("schema"))||!s.getString("scopeDigest").equals(saved.opt("scopeDigest"))||!id.equals(cp.opt("requestId"))||!pin.equals(cp.opt("skillDigest")))throw new SecurityException("approved capsule/input cursor changed");q.put("mode","resume").put("checkpoint",cp);}
        JSONObject r=call.call(q);if(!current(app,s))throw new SecurityException("skill approval changed during local execution");
        JSONObject out=new JSONObject().put("schema","asterion.control.reviewed-native-skill-work-result/1").put("skillId",s.getString("skillId")).put("skillDigest",pin).put("reviewedInputsSha256",s.getString("reviewedInputsSha256")).put("originalObjective",req.getString("originalObjective")).put("executionMode",single?"standalone-owner-reviewed":"parallel-owner-reviewed").put("objectiveComplete",false).put("externalEffectsAuthorized",false);
        if("suspended".equals(r.opt("state")))return out.put("state","suspended").put("complete",false).put("progress",r.opt("progress")).put("checkpoint",new JSONObject().put("schema","asterion.control.reviewed-native-skill-host-cursor/1").put("scopeDigest",s.getString("scopeDigest")).put("nativeCheckpoint",r.getJSONObject("checkpoint")));
        boolean done="completed".equals(r.opt("state"))&&Boolean.TRUE.equals(r.opt("executionEstablished"))&&pin.equals(r.opt("skillDigest"))&&id.equals(r.opt("requestId"))&&Boolean.FALSE.equals(r.opt("externalEffectsAuthorized"))&&Boolean.FALSE.equals(r.opt("publicationAuthorized"))&&r.optJSONObject("results")!=null&&r.optJSONArray("stageReceipts")!=null;return out.put("state",done?"approved-skill-executed":"approved-skill-unresolved").put("complete",true).put("actualNativeExecutionEstablished",done).put("nativeResult",r);
    }
}
