package com.asterion.control;
import org.json.JSONArray;
import org.json.JSONObject;
import java.nio.charset.StandardCharsets;
import java.util.HashSet;
import java.util.Set;

/** Direct ordinary source construction from original owner requirements.
 * Existing project and separately authored assessment are exact retained
 * documents, not arbitrary supplied source replacement or execution grants. */
final class ControlNaturalSourceProject {
    static final String OP="cognition.integration.natural_source_project.work",NATIVE="cognition.engineering.project.construct_ordinary_source",AUTH="asterion.control.owner-reviewed-natural-source-project/1";
    private static JSONObject budget()throws Exception{return new JSONObject().put("memoryBytes",192L<<20).put("steps",12000000).put("primitiveWork",450000000);}
    static JSONObject review(ControlCognitiveStore store,String project,String objective,String targetLanguage,JSONObject repository,JSONObject independent)throws Exception{
        if(project==null||project.isBlank()||objective==null||objective.isBlank()||objective.length()>65536||targetLanguage==null||targetLanguage.isBlank())throw new SecurityException("Exact original source construction objective and target language required.");
        JSONObject repo=repository==null?null:ControlDocumentObjectiveWork.scope(store,repository,project),accept=independent==null?null:ControlDocumentObjectiveWork.scope(store,independent,project);
        if(repo!=null&&accept!=null&&(repo.getString("sourceRoot").equals(accept.getString("sourceRoot"))||repo.getString("sourceSha256").equals(accept.getString("sourceSha256"))))throw new SecurityException("Original source and independent acceptance must be separate documents.");
        if(accept!=null&&NexusLibraryProtocol.hash(objective.getBytes(StandardCharsets.UTF_8)).equals(accept.getString("sourceSha256")))throw new SecurityException("Independent original assessment cannot reuse the original objective document.");
        JSONObject r=new JSONObject().put("schema",AUTH).put("project",project).put("objective",objective).put("targetLanguage",targetLanguage)
          .put("reviewedRepository",repo==null?JSONObject.NULL:repo).put("independentEvaluationDocument",accept==null?JSONObject.NULL:accept).put("localBudget",budget())
          .put("productionActivationAuthorized",false).put("externalEffectsAuthorized",false).put("publicationAuthorized",false);
        return r.put("reviewDigest",ControlCognitiveTasks.requestSha256(r));
    }
    static JSONObject admit(ControlCognitiveStore store,JSONObject granted)throws Exception{
        JSONObject fresh=review(store,granted.getString("project"),granted.getString("objective"),granted.getString("targetLanguage"),granted.optJSONObject("reviewedRepository"),granted.optJSONObject("independentEvaluationDocument"));
        if(!ControlCognitiveTasks.requestSha256(fresh).equals(ControlCognitiveTasks.requestSha256(granted)))throw new SecurityException("Original source construction review changed.");
        JSONArray deps=new JSONArray();for(String key:new String[]{"reviewedRepository","independentEvaluationDocument"}){JSONObject doc=fresh.optJSONObject(key);if(doc!=null)deps.put(doc.getString("sourceRoot"));}
        return new JSONObject().put("operation",OP).put("hostNaturalSourceProjectAuthority",AUTH).put("reviewedNaturalSourceProject",fresh).put("project",fresh.getString("project")).put("sourceDependencies",deps).put("memory_bytes",Math.multiplyExact(fresh.getJSONObject("localBudget").getLong("memoryBytes"),4L));
    }
    private static String load(ControlCognitiveStore store,JSONObject pin)throws Exception{
        if(!ControlDocumentObjectiveWork.current(store,pin))throw new SecurityException("Original source evidence revoked.");JSONObject doc=store.sourceSnapshot(pin.getString("sourceRoot"));String text=doc.getString("text");byte[] bytes=text.getBytes(StandardCharsets.UTF_8);
        if(bytes.length>1024*1024||!NexusLibraryProtocol.hash(bytes).equals(pin.opt("sourceSha256"))||!pin.getString("sourceRevision").equals(doc.opt("revision")))throw new SecurityException("Original source document changed.");return text;
    }
    static JSONObject assessmentInput(ControlCognitiveStore store,JSONObject request)throws Exception{
        JSONObject scope=request.getJSONObject("reviewedNaturalSourceProject");admit(store,scope);
        JSONObject repo=scope.optJSONObject("reviewedRepository"),original=repo==null?new JSONObject().put("files",new JSONArray()):new JSONObject(load(store,repo));
        String root=repo==null?"owner-original-source-objective:"+scope.getString("reviewDigest"):repo.getString("sourceRoot");
        return new JSONObject().put("operation",NATIVE).put("sourceRoot",root).put("objective",scope.getString("objective")).put("targetLanguage",scope.getString("targetLanguage")).put("snapshot",original);
    }
    static JSONObject quantum(ControlCognitiveTasks tasks,ControlCognitiveStore store,JSONObject request,ControlNativeCognition.Kernel call)throws Exception{
        if(!OP.equals(request.opt("operation"))||!AUTH.equals(request.opt("hostNaturalSourceProjectAuthority")))throw new SecurityException("Reviewed original source construction required.");
        for(String key:new String[]{"snapshot","targetLanguage","program","sourceEdits","independentEvaluationDocument"})if(request.has(key))throw new SecurityException("Caller-directed source machinery not admitted.");
        JSONObject scope=request.getJSONObject("reviewedNaturalSourceProject"),check=admit(store,scope),retained=ControlSourceConstructionCompetence.reopen(tasks,store,request,check,call);if(!check.getString("project").equals(request.opt("project")))throw new SecurityException("Original project scope changed.");
        JSONObject repo=scope.optJSONObject("reviewedRepository"),doc=scope.optJSONObject("independentEvaluationDocument"),original=repo==null?new JSONObject().put("files",new JSONArray()):new JSONObject(load(store,repo));
        String root=repo==null?"owner-original-source-objective:"+scope.getString("reviewDigest"):repo.getString("sourceRoot");
        JSONObject q=new JSONObject().put("operation",NATIVE).put("sourceRoot",root).put("objective",scope.getString("objective")).put("targetLanguage",scope.getString("targetLanguage")).put("snapshot",original).put("liveProjectCompetenceCatalog",retained).put("grant",ControlSourceSystemInvention.admittedBudget(scope,request));
        if(doc!=null)q.put("independentEvaluationDocument",new JSONObject().put("sourceRoot",doc.getString("sourceRoot")).put("sha256",doc.getString("sourceSha256")).put("text",load(store,doc)));
        JSONObject r=call.call(q);ControlSourceConstructionCompetence.validateAfter(tasks,store,retained,request,admit(store,scope),call);if(!"asterion.control.natural-source-project/1".equals(r.opt("schema"))||!root.equals(r.opt("sourceRoot"))||!scope.getString("objective").equals(r.opt("originalObjective"))||!Boolean.FALSE.equals(r.opt("productionActivationAuthorized"))||!Boolean.FALSE.equals(r.opt("externalEffectsAuthorized"))||!Boolean.FALSE.equals(r.opt("publicationAuthorized")))throw new SecurityException("Unexpected source construction authority.");
        JSONObject before=r.getJSONObject("originalSourceManifest"),after=r.getJSONObject("candidateSourceManifest");JSONArray files=original.getJSONArray("files"),next=r.getJSONObject("candidateSnapshot").getJSONArray("files"),edits=r.getJSONArray("actualSourceTransaction");
        if(files.length()>256||next.length()>256||edits.length()>64)throw new SecurityException("Candidate source inventory extent.");
        Set<String> originalPaths=new HashSet<>(),candidatePaths=new HashSet<>(),changed=new HashSet<>();
        for(int i=0;i<files.length();i++){JSONObject f=files.getJSONObject(i);String path=f.getString("path"),sha=NexusLibraryProtocol.hash(f.getString("source").getBytes(StandardCharsets.UTF_8));if(!originalPaths.add(path)||!sha.equals(before.opt(path)))throw new SecurityException("Original source inventory changed.");}
        for(int i=0;i<next.length();i++){JSONObject f=next.getJSONObject(i);String path=f.getString("path"),sha=NexusLibraryProtocol.hash(f.getString("source").getBytes(StandardCharsets.UTF_8));if(!candidatePaths.add(path)||!sha.equals(after.opt(path))||path.startsWith("/")||path.contains("..")||path.contains("\\"))throw new SecurityException("Candidate source inventory changed.");}
        for(int i=0;i<edits.length();i++){JSONObject f=edits.getJSONObject(i);String path=f.getString("path"),sha=NexusLibraryProtocol.hash(f.getString("afterSource").getBytes(StandardCharsets.UTF_8));if(!changed.add(path)||!sha.equals(after.opt(path))||!sha.equals(f.opt("afterSha256")))throw new SecurityException("Source transaction after-image changed.");
            if(before.has(path)){if(!NexusLibraryProtocol.hash(f.getString("beforeSource").getBytes(StandardCharsets.UTF_8)).equals(before.opt(path))||!before.opt(path).equals(f.opt("beforeSha256")))throw new SecurityException("Source transaction before-image changed.");}
            else if(!f.isNull("beforeSource")||!f.isNull("beforeSha256"))throw new SecurityException("New source transaction replaces original source.");}
        if(before.length()!=originalPaths.size()||after.length()!=candidatePaths.size()||!candidatePaths.containsAll(originalPaths))throw new SecurityException("Original source inventory removed.");
        for(String path:candidatePaths)if(!changed.contains(path)&&(!before.has(path)||!before.opt(path).equals(after.opt(path))))throw new SecurityException("Unreviewed source candidate edits.");
        return r.put("exactReviewedOriginalSourcesStillLive",true).put("complete",true).put("objectiveComplete",false);
    }
}
