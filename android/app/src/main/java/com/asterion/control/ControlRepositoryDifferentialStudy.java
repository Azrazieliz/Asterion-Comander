package com.asterion.control;

import org.json.JSONArray;
import org.json.JSONObject;
import java.nio.charset.StandardCharsets;
import java.util.Arrays;
import java.util.HashMap;
import java.util.HashSet;
import java.util.Map;
import java.util.Set;

/** Owner-selected, immutable source originals. Reference implementation only
 * supplies public behavior for local investigation. Native proposals never
 * write files, install source or acquire repository permissions. */
final class ControlRepositoryDifferentialStudy {
    static final String OP="cognition.integration.repository_differential_study.work",
        AUTH="asterion.control.owner-reviewed-repository-differential-study/1",
        NATIVE="cognition.engineering.repository.differential_semantic_repair";
    private static JSONObject budget()throws Exception{
        return new JSONObject().put("memoryBytes",192L<<20).put("steps",3000000).put("primitiveWork",120000000)
            .put("maxTrainingPerPort",24).put("maxSourceAlternatives",256).put("maxCandidateEvaluations",640)
            .put("maxRetainedRepairFrontier",12).put("maxChangedSourceExpressions",3);
    }
    static JSONArray choices(ControlCognitiveStore store,String project)throws Exception{
        if(project==null||project.isBlank())throw new SecurityException("Exact project scope required.");
        return ControlDocumentObjectiveWork.choices(store,project);
    }
    static JSONObject review(ControlCognitiveStore store,String project,String objective,JSONObject original,JSONObject reference,boolean independentlyReviewed)throws Exception{
        if(project==null||project.isBlank()||objective==null||objective.isBlank()||objective.length()>16384||!independentlyReviewed)
            throw new SecurityException("Need the original objective and a separately reviewed reference implementation.");
        JSONObject a=ControlDocumentObjectiveWork.scope(store,original,project),b=ControlDocumentObjectiveWork.scope(store,reference,project);
        if(a.getString("sourceRoot").equals(b.opt("sourceRoot"))||a.getString("sourceSha256").equals(b.opt("sourceSha256")))
            throw new SecurityException("Select distinct target and independent reference repositories.");
        JSONObject r=new JSONObject().put("schema",AUTH).put("project",project).put("originalObjective",objective)
            .put("targetRepositoryDocument",a).put("independentReferenceRepositoryDocument",b).put("ownerConfirmedIndependentReferencePurpose",true)
            .put("localBudget",budget()).put("proposeOnly",true).put("publicationAuthorized",false).put("externalEffectsAuthorized",false);
        return r.put("reviewDigest",ControlCognitiveTasks.requestSha256(r));
    }
    static JSONObject admit(ControlCognitiveStore store,JSONObject granted)throws Exception{
        JSONObject r=review(store,granted.getString("project"),granted.getString("originalObjective"),granted.getJSONObject("targetRepositoryDocument"),
            granted.getJSONObject("independentReferenceRepositoryDocument"),Boolean.TRUE.equals(granted.opt("ownerConfirmedIndependentReferencePurpose")));
        if(!ControlCognitiveTasks.requestSha256(r).equals(ControlCognitiveTasks.requestSha256(granted)))
            throw new SecurityException("Original source snapshots, objective or execution grant changed.");
        return new JSONObject().put("operation",OP).put("hostRepositoryDifferentialAuthority",AUTH).put("reviewedRepositoryDifferentialStudy",r)
            .put("project",r.getString("project")).put("sourceDependencies",new JSONArray().put(r.getJSONObject("targetRepositoryDocument").getString("sourceRoot"))
                .put(r.getJSONObject("independentReferenceRepositoryDocument").getString("sourceRoot")));
    }
    private static JSONObject exactSource(ControlCognitiveStore store,JSONObject selected)throws Exception{
        if(!ControlDocumentObjectiveWork.current(store,selected))throw new SecurityException("Exact reviewed source revoked.");
        JSONObject source=store.sourceSnapshot(selected.getString("sourceRoot"));String text=source.getString("text");byte[] bytes=text.getBytes(StandardCharsets.UTF_8);
        if(bytes.length>1024*1024||!NexusLibraryProtocol.hash(bytes).equals(selected.opt("sourceSha256"))||!selected.getString("sourceRevision").equals(source.opt("revision")))
            throw new SecurityException("Original repository source bytes changed.");
        JSONObject snap=new JSONObject(text);files(snap);return snap;
    }
    static boolean looksLikeRepositorySnapshot(String text){
        if(text==null||text.length()>1024*1024||!text.stripLeading().startsWith("{"))return false;
        try{files(new JSONObject(text));return true;}catch(Exception invalid){return false;}
    }
    private static Map<String,String> files(JSONObject snap)throws Exception{
        Map<String,String> out=new HashMap<>();JSONArray docs=snap.getJSONArray("files");if(docs.length()==0||docs.length()>128)throw new SecurityException("Original source extent unavailable.");
        for(int i=0;i<docs.length();i++){JSONObject f=docs.getJSONObject(i);String path=f.getString("path"),source=f.getString("source");
            if(path.isBlank()||path.startsWith("/")||path.contains("\\")||Arrays.stream(path.split("/")).anyMatch(x->x.equals("..")||x.isBlank())||out.put(path,source)!=null||
                (f.has("sha256")&&!NexusLibraryProtocol.hash(source.getBytes(StandardCharsets.UTF_8)).equals(f.getString("sha256"))))
                throw new SecurityException("Invalid reviewed repository source bytes or path.");}
        return out;
    }
    private static void validateProposal(JSONObject result,JSONObject target)throws Exception{
        if(!"native-repository-cross-file-semantic-repair-proposed".equals(result.opt("state"))){
            if(result.has("actualSourceTransaction"))throw new SecurityException("Unqualified source change must not be emitted.");
            return;
        }
        if(!Boolean.TRUE.equals(result.opt("allProspectiveMatched"))||!NexusLibraryProtocol.sha(result.optString("frozenSourceCandidateDigest")))
            throw new SecurityException("No independently frozen source qualification.");
        JSONObject tx=result.getJSONObject("actualSourceTransaction");JSONArray changes=tx.getJSONArray("sourceEdits");
        if(changes.length()==0||changes.length()>3||!result.getString("frozenSourceCandidateDigest").equals(tx.opt("candidateDigest"))||
            !Boolean.FALSE.equals(tx.opt("activationAuthorized")))throw new SecurityException("Unexpected source transaction authority.");
        Map<String,String> original=files(target);Set<String> seen=new HashSet<>();
        for(int i=0;i<changes.length();i++){JSONObject edit=changes.getJSONObject(i);String path=edit.getString("path"),before=edit.getString("beforeSource"),after=edit.getString("afterSource");
            if(!seen.add(path)||!before.equals(original.get(path))||before.equals(after)||!NexusLibraryProtocol.hash(before.getBytes(StandardCharsets.UTF_8)).equals(edit.opt("beforeSha256"))||
                !NexusLibraryProtocol.hash(after.getBytes(StandardCharsets.UTF_8)).equals(edit.opt("afterSha256")))throw new SecurityException("Proposed source edit no longer matches original bytes.");}
    }
    static JSONObject quantum(ControlCognitiveStore store,JSONObject request,ControlNativeCognition.Kernel call)throws Exception{
        for(String key:Arrays.asList("snapshot","referenceSnapshot","program","checkpoint","grant","expected","candidateSource"))
            if(request.has(key))throw new SecurityException("Only exact reviewed repository evidence can be loaded.");
        if(!OP.equals(request.opt("operation"))||!AUTH.equals(request.opt("hostRepositoryDifferentialAuthority")))throw new SecurityException("Owner-reviewed local source task required.");
        JSONObject selected=request.getJSONObject("reviewedRepositoryDifferentialStudy"),admitted=admit(store,selected);
        if(!admitted.getString("project").equals(request.opt("project")))throw new SecurityException("Original project scope changed.");
        JSONObject target=exactSource(store,selected.getJSONObject("targetRepositoryDocument")),reference=exactSource(store,selected.getJSONObject("independentReferenceRepositoryDocument"));
        JSONObject r=call.call(new JSONObject().put("operation",NATIVE).put("originalObjective",selected.getString("originalObjective"))
            .put("snapshot",target).put("referenceSnapshot",reference).put("grant",selected.getJSONObject("localBudget")));
        admit(store,selected);
        if(!"asterion.control.repository-differential-semantic-repair/1".equals(r.opt("schema"))||!Boolean.FALSE.equals(r.opt("externalEffectsAuthorized"))||
            !Boolean.FALSE.equals(r.opt("publicationAuthorized"))||!Boolean.FALSE.equals(r.opt("productionActivationAuthorized")))throw new SecurityException("Unexpected native source proposal authority.");
        validateProposal(r,target);
        return r.put("originalObjective",selected.getString("originalObjective")).put("exactOriginalSourcesReviewedAndStillLive",true)
            .put("proposalOnly",true).put("complete",true).put("objectiveComplete",false);
    }
}
