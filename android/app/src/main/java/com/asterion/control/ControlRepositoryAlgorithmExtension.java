package com.asterion.control;
import org.json.JSONArray;
import org.json.JSONObject;
import java.nio.charset.StandardCharsets;
import java.util.HashSet;
import java.util.Set;

/** Owner-reviewed, source-only original repository feature extension by an
 * independently evaluated invented mechanism. No activation or source writes. */
final class ControlRepositoryAlgorithmExtension {
    static final String OP="cognition.integration.repository_algorithm_extension.work",
      NATIVE="cognition.engineering.repository.extend_with_algorithm",
      AUTH="asterion.control.owner-reviewed-repository-algorithm-extension/1";
    private static final String[] KEYS={"originalRepository","algorithmArtifact","algorithmObjective","algorithmAcceptance","featureAcceptance","repositoryWorkflowAcceptance"};
    private static JSONObject budget()throws Exception{return new JSONObject().put("memoryBytes",192L<<20).put("steps",12000000).put("primitiveWork",450000000).put("maxSourceIndexWork",1024);}
    static JSONObject review(ControlCognitiveStore store,String project,String objective,JSONObject selected)throws Exception{
        if(project==null||project.isBlank()||objective==null||objective.isBlank()||objective.length()>32768||selected==null)throw new SecurityException("Original project and feature objective required.");
        JSONObject docs=new JSONObject();Set<String> roots=new HashSet<>(),hashes=new HashSet<>();
        for(String key:KEYS){JSONObject doc=ControlDocumentObjectiveWork.scope(store,selected.getJSONObject(key),project);
            if(!roots.add(doc.getString("sourceRoot"))||!hashes.add(doc.getString("sourceSha256")))throw new SecurityException("Distinct reviewed original repository, invented mechanism and independent assessments required.");
            docs.put(key,doc);}
        JSONObject algorithm=new JSONObject(load(store,docs.getJSONObject("algorithmArtifact")));
        if(!("asterion.control.independent-sequence-algorithm/1".equals(algorithm.opt("schema"))||"asterion.control.independent-relational-algorithm/1".equals(algorithm.opt("schema")))||!Boolean.FALSE.equals(algorithm.opt("productionActivationAuthorized"))||!Boolean.FALSE.equals(algorithm.opt("externalEffectsAuthorized"))||
           !load(store,docs.getJSONObject("algorithmObjective")).equals(algorithm.opt("originalObjective")))throw new SecurityException("Exact isolated invented algorithm and original objective required.");
        JSONObject scope=new JSONObject().put("schema",AUTH).put("project",project).put("objective",objective).put("reviewedDocuments",docs).put("localBudget",budget())
            .put("productionActivationAuthorized",false).put("publicationAuthorized",false).put("externalEffectsAuthorized",false);
        return scope.put("reviewDigest",ControlCognitiveTasks.requestSha256(scope));
    }
    static JSONObject admit(ControlCognitiveStore store,JSONObject granted)throws Exception{
        JSONObject fresh=review(store,granted.getString("project"),granted.getString("objective"),granted.getJSONObject("reviewedDocuments"));
        if(!ControlCognitiveTasks.requestSha256(fresh).equals(ControlCognitiveTasks.requestSha256(granted)))throw new SecurityException("Original reviewed repository extension scope changed.");
        JSONArray deps=new JSONArray();for(String key:KEYS)deps.put(fresh.getJSONObject("reviewedDocuments").getJSONObject(key).getString("sourceRoot"));
        return new JSONObject().put("operation",OP).put("hostRepositoryAlgorithmExtensionAuthority",AUTH).put("reviewedRepositoryAlgorithmExtension",fresh).put("project",fresh.getString("project")).put("sourceDependencies",deps).put("memory_bytes",Math.multiplyExact(fresh.getJSONObject("localBudget").getLong("memoryBytes"),4L));
    }
    private static String load(ControlCognitiveStore store,JSONObject pin)throws Exception{
        if(!ControlDocumentObjectiveWork.current(store,pin))throw new SecurityException("Original source evidence revoked.");
        JSONObject data=store.sourceSnapshot(pin.getString("sourceRoot"));String text=data.getString("text");byte[] bytes=text.getBytes(StandardCharsets.UTF_8);
        if(bytes.length>1024*1024||!NexusLibraryProtocol.hash(bytes).equals(pin.opt("sourceSha256"))||!pin.getString("sourceRevision").equals(data.opt("revision")))throw new SecurityException("Original source bytes changed.");
        return text;
    }
    private static JSONObject document(ControlCognitiveStore store,JSONObject pin)throws Exception{return new JSONObject().put("sourceRoot",pin.getString("sourceRoot")).put("sha256",pin.getString("sourceSha256")).put("text",load(store,pin));}
    static JSONObject quantum(ControlCognitiveStore store,JSONObject request,ControlNativeCognition.Kernel call)throws Exception{
        if(!OP.equals(request.opt("operation"))||!AUTH.equals(request.opt("hostRepositoryAlgorithmExtensionAuthority")))throw new SecurityException("Original reviewed repository extension required.");
        for(String k:new String[]{"snapshot","reviewedInventedAlgorithm","independentEvaluationDocument","independentRepositoryWorkflowDocument","program","binding","entry"})if(request.has(k))throw new SecurityException("Caller-directed source machinery not admitted.");
        JSONObject scope=request.getJSONObject("reviewedRepositoryAlgorithmExtension"),checked=admit(store,scope);
        if(!checked.getString("project").equals(request.opt("project")))throw new SecurityException("Original project scope changed.");
        JSONObject docs=scope.getJSONObject("reviewedDocuments"),repo=docs.getJSONObject("originalRepository");
        JSONObject algorithm=new JSONObject().put("artifact",new JSONObject(load(store,docs.getJSONObject("algorithmArtifact"))))
            .put("originalObjectiveDocument",document(store,docs.getJSONObject("algorithmObjective"))).put("independentEvaluationDocument",document(store,docs.getJSONObject("algorithmAcceptance")));
        JSONObject q=new JSONObject().put("operation",NATIVE).put("objective",scope.getString("objective")).put("sourceRoot",repo.getString("sourceRoot"))
            .put("snapshot",new JSONObject(load(store,repo))).put("reviewedInventedAlgorithm",algorithm).put("grant",ControlSourceSystemInvention.admittedBudget(scope,request))
            .put("independentEvaluationDocument",document(store,docs.getJSONObject("featureAcceptance"))).put("independentRepositoryWorkflowDocument",document(store,docs.getJSONObject("repositoryWorkflowAcceptance")));
        JSONObject r=call.call(q);admit(store,scope);
        if(!"asterion.control.repository-algorithm-extension/1".equals(r.opt("schema"))||r.optBoolean("productionActivationAuthorized",false)||r.optBoolean("externalEffectsAuthorized",false)||r.optBoolean("publicationAuthorized",false))throw new SecurityException("Unexpected repository extension authority.");
        JSONObject tx=r.optJSONObject("isolatedSourceTransaction");if(tx!=null){JSONArray edits=tx.getJSONArray("sourceEdits");JSONObject before=tx.getJSONObject("originalSourceManifest"),after=tx.getJSONObject("candidateSourceManifest");
            JSONObject original=new JSONObject(load(store,repo));JSONArray originalFiles=original.getJSONArray("files");Set<String> paths=new HashSet<>();for(int i=0;i<originalFiles.length();i++){JSONObject f=originalFiles.getJSONObject(i);String path=f.getString("path"),hash=NexusLibraryProtocol.hash(f.getString("source").getBytes(StandardCharsets.UTF_8));if(!paths.add(path)||!hash.equals(before.opt(path)))throw new SecurityException("Original snapshot manifest changed.");}
            if(before.length()!=paths.size()||edits.length()!=2||tx.optBoolean("existingRepositoryWritten",false))throw new SecurityException("Unexpected repository transaction extent.");
            Set<String> changed=new HashSet<>();for(int i=0;i<edits.length();i++){JSONObject f=edits.getJSONObject(i);String path=f.getString("path"),source=f.getString("afterSource"),hash=NexusLibraryProtocol.hash(source.getBytes(StandardCharsets.UTF_8));if(path.startsWith("/")||path.contains("..")||path.contains("\\")||!changed.add(path)||!hash.equals(f.opt("afterSha256"))||!hash.equals(after.opt(path)))throw new SecurityException("Candidate source transaction changed.");
                if(before.has(path)){String pre=f.getString("beforeSource");if(!NexusLibraryProtocol.hash(pre.getBytes(StandardCharsets.UTF_8)).equals(before.opt(path))||!before.opt(path).equals(f.opt("beforeSha256")))throw new SecurityException("Original source preimage changed.");}
                else if(!f.isNull("beforeSource")||!f.isNull("beforeSha256"))throw new SecurityException("New source file unexpectedly replaces original source.");}
            for(String path:paths)if(!changed.contains(path)&&!before.opt(path).equals(after.opt(path)))throw new SecurityException("Unchanged original source manifest altered.");
            if(after.length()!=before.length()+1)throw new SecurityException("Unexpected added module count.");}
        return r.put("exactReviewedOriginalSourcesStillLive",true).put("objectiveComplete",false).put("complete",true);
    }
}
