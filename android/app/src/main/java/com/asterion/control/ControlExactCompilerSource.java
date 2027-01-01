package com.asterion.control;

import org.json.JSONArray;
import org.json.JSONObject;
import java.nio.charset.StandardCharsets;
import java.util.HashMap;
import java.util.HashSet;
import java.util.Map;
import java.util.Set;

/** Exact source-only admission, independent of successful interpreter
 * evaluation. A verified preimage/transaction is not a successful build or
 * proof of the original behavior. The established worker review still applies. */
final class ControlExactCompilerSource {
    private ControlExactCompilerSource(){}
    private static boolean nonempty(JSONArray rows){return rows!=null&&rows.length()>0;}
    private static boolean no(JSONObject o,String key){return Boolean.FALSE.equals(o.opt(key));}
    static boolean hasSource(JSONObject candidate){
        if(candidate==null)return false;
        JSONObject snapshot=candidate.optJSONObject("candidateSnapshot");
        if(snapshot!=null&&nonempty(snapshot.optJSONArray("files"))||nonempty(candidate.optJSONArray("generatedFiles"))||
            nonempty(candidate.optJSONArray("candidateSourceFiles")))return true;
        for(String key:new String[]{"isolatedSourceTransaction","actualSourceTransaction","sourceProposal"}){
            JSONObject tx=candidate.optJSONObject(key);if(tx!=null&&nonempty(tx.optJSONArray("sourceEdits")))return true;
        }
        return false;
    }
    static boolean originalDiagnosticAvailable(JSONObject result){
        return result!=null&&Boolean.TRUE.equals(result.opt("actualOriginalCompilerDiagnosticAlternativeAvailable"))&&
            Boolean.TRUE.equals(result.opt("actualOriginalStaticSourceIndexEstablished"))&&
            no(result,"actualNativeImporterRequiredForOriginalSourceInvestigation")&&Boolean.TRUE.equals(result.opt("complete"))&&
            no(result,"objectiveComplete")&&no(result,"publicationAuthorized")&&no(result,"externalEffectsAuthorized")&&no(result,"productionActivationAuthorized");
    }
    static boolean staticCandidateAvailable(JSONObject result){
        return result!=null&&Boolean.TRUE.equals(result.opt("actualStaticCandidateRequiresReviewedCompilerAndFreshIndependentBehavior"))&&
            Boolean.TRUE.equals(result.opt("actualOriginalSourcePreimagesVerified"))&&Boolean.TRUE.equals(result.opt("complete"))&&no(result,"objectiveComplete")&&
            no(result,"publicationAuthorized")&&no(result,"externalEffectsAuthorized")&&no(result,"productionActivationAuthorized")&&
            result.optJSONObject("candidateSnapshot")!=null&&result.optJSONObject("sourceProposal")!=null&&
            nonempty(result.optJSONObject("candidateSnapshot").optJSONArray("files"))&&nonempty(result.optJSONObject("sourceProposal").optJSONArray("sourceEdits"));
    }
    private static String hash(String source)throws Exception{
        if(!StandardCharsets.UTF_8.newEncoder().canEncode(source))throw new SecurityException("Invalid exact source encoding");
        return NexusLibraryProtocol.hash(source.getBytes(StandardCharsets.UTF_8));
    }
    private static boolean sameOptional(JSONObject a,JSONObject b,String key){
        Object x=a.opt(key),y=b.opt(key);
        if(x==JSONObject.NULL)x=null;if(y==JSONObject.NULL)y=null;
        return java.util.Objects.equals(x,y);
    }
    private static String path(JSONObject file)throws Exception{
        String path=file.getString("path");
        if(path.isBlank()||path.startsWith("/")||path.contains("\\")||path.codePoints().anyMatch(Character::isISOControl))
            throw new SecurityException("Invalid exact repository path");
        for(String part:path.split("/",-1))if(part.isEmpty()||part.equals(".")||part.equals(".."))
            throw new SecurityException("Invalid exact repository path");
        return path;
    }
    private static Map<String,JSONObject> inventory(JSONObject snapshot)throws Exception{
        JSONArray files=snapshot.getJSONArray("files");Map<String,JSONObject> rows=new HashMap<>();
        if(files.length()==0)throw new SecurityException("Empty original source inventory");
        for(int i=0;i<files.length();i++){
            JSONObject row=files.getJSONObject(i);String path=path(row),actual=hash(row.getString("source"));
            if(rows.put(path,row)!=null||row.has("sha256")&&!actual.equals(row.opt("sha256")))throw new SecurityException("Original source inventory changed");
        }
        return rows;
    }
    /** Reconcile every exact source unit with its original retained bytes;
     * one valid changed file cannot hide an unrelated altered/omitted file. */
    static JSONObject verifyStaticCandidate(JSONObject original,JSONObject result,String objective)throws Exception{
        if(!staticCandidateAvailable(result)||!objective.equals(result.opt("originalObjective"))||
            result.optBoolean("originalSnapshotModified",false))throw new SecurityException("Unreviewable original static source candidate");
        JSONObject revised=result.getJSONObject("candidateSnapshot"),proposal=result.getJSONObject("sourceProposal");
        if(!original.getString("repositoryId").equals(revised.opt("repositoryId"))||revised.optString("revision").isBlank()||
            !Boolean.TRUE.equals(proposal.opt("actualOriginalAndRevisedSourceInventoryRevalidated"))||!no(proposal,"written")||
            !no(proposal,"actualIndependentOriginalBehaviorEstablished")||!no(proposal,"actualHostCompilationEstablished"))
            throw new SecurityException("Exact static repository source identity changed");
        Map<String,JSONObject> before=inventory(original),after=inventory(revised);
        if(!before.keySet().equals(after.keySet()))throw new SecurityException("Original static source inventory changed");
        JSONArray edits=proposal.getJSONArray("sourceEdits");Set<String> changed=new HashSet<>();
        for(int i=0;i<edits.length();i++){
            JSONObject edit=edits.getJSONObject(i);String path=path(edit);
            JSONObject old=before.get(path),next=after.get(path);
            if(old==null||next==null||!changed.add(path))throw new SecurityException("Undeclared or duplicate original source edit");
            String oldSource=old.getString("source"),replacement=edit.opt("replacementSource") instanceof String text?text:edit.getString("afterSource");
            if(oldSource.equals(replacement)||!hash(oldSource).equals(edit.opt("beforeSha256"))||
                !hash(replacement).equals(edit.opt("afterSha256"))||!replacement.equals(next.getString("source"))||
                edit.has("beforeSource")&&!oldSource.equals(edit.opt("beforeSource")))
                throw new SecurityException("Exact static source preimage or replacement changed");
        }
        for(var row:before.entrySet()){
            JSONObject old=row.getValue(),next=after.get(row.getKey());
            if(!sameOptional(old,next,"module")||old.has("language")&&!sameOptional(old,next,"language")||
                (!old.getString("source").equals(next.getString("source")))!=changed.contains(row.getKey()))
                throw new SecurityException("Static source candidate changed an unrelated original source or identity");
        }
        return revised;
    }
    static JSONObject sourceManifest(JSONObject original)throws Exception{
        JSONObject manifest=new JSONObject();for(var row:inventory(original).entrySet())manifest.put(row.getKey(),hash(row.getValue().getString("source")));return manifest;
    }
}
