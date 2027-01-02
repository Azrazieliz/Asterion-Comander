package com.asterion.control;

import org.json.JSONArray;
import org.json.JSONObject;
import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;
import java.util.HexFormat;
import java.util.HashMap;
import java.util.HashSet;

/** Read-only comparison of a retained original source and native isolated
 * candidate. The changed span is the exact differing range after stripping
 * the common prefix and suffix, not a claim of a minimal multi-hunk diff. */
final class ControlReviewedSourceComparison {
    private ControlReviewedSourceComparison(){}
    record Span(int start,int originalEnd,int candidateEnd){}
    static Span span(String original,String candidate){
        int a=0,b=0;
        while(a<original.length()&&b<candidate.length()){
            int x=original.codePointAt(a),y=candidate.codePointAt(b);if(x!=y)break;
            a+=Character.charCount(x);b+=Character.charCount(y);
        }
        int endA=original.length(),endB=candidate.length();
        while(endA>a&&endB>b){
            int x=original.codePointBefore(endA),y=candidate.codePointBefore(endB);if(x!=y)break;
            endA-=Character.charCount(x);endB-=Character.charCount(y);
        }
        return new Span(a,endA,endB);
    }
    private static String hash(String source)throws Exception{
        if(!StandardCharsets.UTF_8.newEncoder().canEncode(source))throw new SecurityException("Invalid exact source encoding");
        return HexFormat.of().formatHex(MessageDigest.getInstance("SHA-256").digest(source.getBytes(StandardCharsets.UTF_8)));
    }
    private static String path(JSONObject file)throws Exception{
        String name=file.getString("path");if(name.isBlank()||name.startsWith("/")||name.contains("\\")||name.codePoints().anyMatch(Character::isISOControl))throw new SecurityException("Noncanonical source path");
        for(String part:name.split("/",-1))if(part.isEmpty()||part.equals(".")||part.equals(".."))throw new SecurityException("Noncanonical source path");
        return name;
    }
    /** The caller first validates the original complete native result through
     * its original route. This independently binds the displayed bodies to
     * the exact declared pre/postimages in the retained original inventory. */
    static JSONArray comparedFiles(JSONObject original,JSONArray edits)throws Exception{
        JSONArray files=original.getJSONArray("files"),result=new JSONArray();HashMap<String,JSONObject> before=new HashMap<>();
        if(files.length()==0||edits.length()==0)throw new SecurityException("Original source change inventory unavailable");
        for(int i=0;i<files.length();i++){
            JSONObject row=files.getJSONObject(i);String name=path(row),actual=hash(row.getString("source"));
            if(before.put(name,row)!=null||!actual.equals(row.opt("sha256")))throw new SecurityException("Original source pin changed");
        }
        HashSet<String> seen=new HashSet<>();
        for(int i=0;i<edits.length();i++){
            JSONObject edit=edits.getJSONObject(i);String name=path(edit);JSONObject source=before.get(name);
            if(source==null||!seen.add(name))throw new SecurityException("Unknown or duplicated original source change");
            String old=source.getString("source"),replacement=edit.opt("replacementSource") instanceof String text?text:edit.getString("afterSource"),oldPin=hash(old),newPin=hash(replacement);
            if(old.equals(replacement)||!oldPin.equals(edit.opt("beforeSha256"))||!newPin.equals(edit.opt("afterSha256"))||edit.has("beforeSource")&&!old.equals(edit.opt("beforeSource")))throw new SecurityException("Original or candidate source bytes changed");
            Span difference=span(old,replacement);
            result.put(new JSONObject().put("path",name).put("beforeSha256",oldPin).put("afterSha256",newPin)
                .put("originalSource",old).put("candidateSource",replacement).put("commonPrefixChars",difference.start())
                .put("originalChangedEnd",difference.originalEnd()).put("candidateChangedEnd",difference.candidateEnd()));
        }
        return result;
    }
    static boolean available(JSONObject result){return result!=null&&(ControlExactCompilerSource.staticCandidateAvailable(result)||result.optJSONObject("editableCandidateArtifact")!=null);}
    static JSONObject review(ControlCognitiveTasks tasks,ControlCognitiveStore store,String id,String pin)throws Exception{
        JSONObject task=tasks.task(id),request=task.getJSONObject("request"),result=task.getJSONObject("result");
        String project=request.getString("project"),conversation=request.optString("conversation_id","");
        if(!ControlRepositoryAcquisition.OBJECTIVE_REPAIR_OPERATION.equals(request.opt("operation"))||!ControlRepositoryAcquisition.retained(request)||!Boolean.TRUE.equals(request.opt("ownerRepositoryPermission"))||!available(result)||!pin.equals(ControlCognitiveTasks.requestSha256(result))||!tasks.reviewedResultCurrent(id,pin,project,conversation))throw new SecurityException("Exact retained original source repair required");
        JSONObject original=ControlRepositoryAcquisition.hydrate(tasks,store,request);JSONArray edits;
        if(ControlExactCompilerSource.staticCandidateAvailable(result)){
            ControlRepositoryAcquisition.validateContractCurrent(tasks,store,request);
            ControlExactCompilerSource.verifyStaticCandidate(original,result,request.getString("probeObjective"));
            edits=result.getJSONObject("sourceProposal").getJSONArray("sourceEdits");
        }else edits=ControlRepositoryAcquisition.reviewedDocumentedCandidateArtifact(tasks,store,id,pin).getJSONArray("sourceEdits");
        JSONArray changes=comparedFiles(original,edits);
        if(!tasks.reviewedResultCurrent(id,pin,project,conversation))throw new SecurityException("Original source review withdrawn");
        return new JSONObject().put("taskId",id).put("resultPin",pin).put("project",project).put("conversation",conversation)
            .put("repositoryId",original.getString("repositoryId")).put("originalRevision",original.getString("revision"))
            .put("files",changes).put("originalSourceFileCount",original.getJSONArray("files").length());
    }
}
