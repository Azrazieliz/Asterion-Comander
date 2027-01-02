package com.asterion.control;

import org.json.JSONArray;
import org.json.JSONObject;
import java.nio.ByteBuffer;
import java.nio.ByteOrder;
import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;
import java.util.ArrayList;
import java.util.List;
import java.util.TreeMap;

/** One original native source portfolio, not a selected or qualified app.
 * Keep mutually exclusive alternatives separate, even where file names
 * overlap. The original source result remains the authority for each choice. */
final class ControlGeneratedSourcePortfolio {
    private static final String PREVIEW="asterion.control.isolated-original-project-source-preview/1";
    private ControlGeneratedSourcePortfolio(){}
    record Choice(String pin,String route,JSONArray files,JSONObject preview){
        String label(){return route.replace('-',' ')+" · "+files.length()+" files · "+pin.substring(0,12);}
    }
    record Assessment(List<Choice> choices,int unavailable){
        String notice(){return unavailable==0?"":unavailable+" original source alternative(s) could not be verified for portable review. Original native result retained unchanged.";}
    }
    private static boolean no(JSONObject o,String key){return Boolean.FALSE.equals(o.opt(key));}
    private static boolean sourceOnly(JSONObject o){
        return !Boolean.TRUE.equals(o.opt("publicationAuthorized"))&&!Boolean.TRUE.equals(o.opt("externalEffectsAuthorized"))&&!Boolean.TRUE.equals(o.opt("productionActivationAuthorized"));
    }
    /** Exact canonical native path→source-digest artifact identity.
     * GeneratedWorkFiles admits only canonical ASCII path components; no JSON
     * escapes or Unicode normalization can alter this particular map. */
    static String artifactDigest(JSONArray files)throws Exception{
        TreeMap<String,String> identity=new TreeMap<>();
        for(var entry:GeneratedWorkFiles.manifest(files)){
            byte[] bytes=GeneratedWorkFiles.checkedBytes(entry);
            try{if(!(entry.original().opt("source") instanceof String text)||
                !text.equals(StandardCharsets.UTF_8.newDecoder().onMalformedInput(java.nio.charset.CodingErrorAction.REPORT)
                    .onUnmappableCharacter(java.nio.charset.CodingErrorAction.REPORT).decode(ByteBuffer.wrap(bytes)).toString()))
                throw new SecurityException("Exact generated UTF-8 source required");}
            finally{java.util.Arrays.fill(bytes,(byte)0);}
            identity.put(entry.path(),entry.sha256());
        }
        StringBuilder json=new StringBuilder("{");boolean comma=false;
        for(var entry:identity.entrySet()){
            if(comma)json.append(',');comma=true;
            json.append('"').append(entry.getKey()).append("\":\"").append(entry.getValue()).append('"');
        }
        json.append('}');
        byte[] content=json.toString().getBytes(StandardCharsets.UTF_8),domain="control.conversation.isolated-project-source-preview".getBytes(StandardCharsets.US_ASCII);
        MessageDigest sha=MessageDigest.getInstance("SHA-256");sha.update("ASTERION/request/v1\0".getBytes(StandardCharsets.US_ASCII));
        sha.update(ByteBuffer.allocate(8).order(ByteOrder.LITTLE_ENDIAN).putLong(domain.length).array());sha.update(domain);
        sha.update(ByteBuffer.allocate(8).order(ByteOrder.LITTLE_ENDIAN).putLong(content.length).array());sha.update(content);
        return java.util.HexFormat.of().formatHex(sha.digest());
    }
    static Choice preview(JSONObject candidate,String objective,String source,String route)throws Exception{
        if(candidate==null||!PREVIEW.equals(candidate.opt("schema"))||!Boolean.TRUE.equals(candidate.opt("actualNativeProjectPreviewOnly"))||
            !no(candidate,"publicationAuthorized")||!no(candidate,"externalEffectsAuthorized")||!no(candidate,"productionActivationAuthorized")||
            !no(candidate,"actualIndependentWholeObjectiveFulfillmentEstablished")||!(candidate.opt("complete") instanceof Boolean)||
            !objective.equals(candidate.opt("originalObjective"))||!source.equals(candidate.opt("sourceRoot"))||
            !NexusLibraryProtocol.hash(objective.getBytes(StandardCharsets.UTF_8)).equals(candidate.opt("originalObjectiveSha256")))
            throw new SecurityException("Original source preview identity changed");
        JSONArray files=candidate.getJSONArray("generatedFiles");String artifact=artifactDigest(files);
        if(!artifact.equals(candidate.opt("actualSourceArtifactDigest")))throw new SecurityException("Original source artifact digest changed");
        if(Boolean.TRUE.equals(candidate.opt("actualOriginalSourceOriginatedByNativeGeneration"))){
            if(!no(candidate,"complete")||!NexusLibraryProtocol.sha(candidate.optString("actualNativeModelCheckpointSha256"))||
                !NexusLibraryProtocol.sha(candidate.optString("actualNativeLearnedProposalSourceSha256")))throw new SecurityException("Native learned source identity changed");
        }else{
            JSONObject nativeCandidate=candidate.getJSONObject("actualNativeOriginalRouteCandidate");
            if(!sourceOnly(nativeCandidate)||!ControlCognitiveTasks.requestSha256(new JSONObject().put("files",files)).equals(
                ControlCognitiveTasks.requestSha256(new JSONObject().put("files",nativeCandidate.getJSONArray("generatedFiles")))))
                throw new SecurityException("Native route source bytes changed");
        }
        return new Choice(artifact,route,files,candidate);
    }
    static List<Choice> work(JSONObject result)throws Exception{return assessWork(result).choices();}
    static Assessment assessWork(JSONObject result)throws Exception{
        if(!"asterion.control.whole-project-original-goal/1".equals(result.opt("schema"))||!no(result,"publicationAuthorized")||
            !no(result,"externalEffectsAuthorized")||!no(result,"productionActivationAuthorized"))return new Assessment(List.of(),0);
        JSONArray routes=result.optJSONArray("nativeEngineeringRouteResults");if(routes==null)return new Assessment(List.of(),0);
        ArrayList<Choice> choices=new ArrayList<>();java.util.HashSet<String> seen=new java.util.HashSet<>();int unavailable=0;
        for(int i=0;i<routes.length();i++){
            JSONObject row=routes.getJSONObject(i),candidate=row.optJSONObject("result");if(candidate==null)continue;
            if(!sourceOnly(candidate))throw new SecurityException("Unexpected source route authority");
            JSONArray files=candidate.optJSONArray("generatedFiles");if(files==null||files.length()==0)continue;
            try{
                String artifact=artifactDigest(files),route=row.getString("route");
                String pin=ControlCognitiveTasks.requestSha256(new JSONObject().put("route",route).put("candidate",row.opt("reviewableOriginalSourceCandidateDigest")).put("artifact",artifact));
                if(seen.add(pin))choices.add(new Choice(pin,route,files,null));
            }catch(Exception unreviewable){unavailable++;}
        }
        return new Assessment(List.copyOf(choices),unavailable);
    }
    /** The native interaction already retained all sources from its portfolio;
     * none may be replaced by a newly generated answer to the same objective. */
    static List<Choice> interaction(JSONObject result,String objective,String source)throws Exception{return assessInteraction(result,objective,source).choices();}
    static Assessment assessInteraction(JSONObject result,String objective,String source)throws Exception{
        JSONObject answers=result.getJSONObject("answers"),meaning=result.getJSONObject("meaning"),grounding=result.getJSONObject("grounding");
        if(!no(answers,"publicationAuthorized")||!no(answers,"externalEffectsAuthorized")||!no(grounding,"worldEffectsExecuted")||
            !source.equals(meaning.opt("utteranceSource"))||!source.equals(grounding.opt("utteranceSource")))return new Assessment(List.of(),0);
        ArrayList<JSONObject> candidates=new ArrayList<>();int unavailable=0;
        if(answers.optJSONObject("candidate")!=null&&PREVIEW.equals(answers.getJSONObject("candidate").opt("schema")))candidates.add(answers.getJSONObject("candidate"));
        for(String key:new String[]{"actualOtherOriginalProjectSourceCandidates","actualIsolatedSourcePreviewAlternatives"}){
            JSONArray rows=answers.optJSONArray(key);for(int i=0;rows!=null&&i<rows.length();i++){try{JSONObject row=rows.getJSONObject(i);if(row==null)unavailable++;else candidates.add(row);}catch(Exception unavailableRow){unavailable++;}}
        }
        ArrayList<Choice> choices=new ArrayList<>();java.util.HashSet<String> seen=new java.util.HashSet<>();
        for(JSONObject candidate:candidates){
            if(!sourceOnly(candidate)||candidate.optJSONObject("actualNativeOriginalRouteCandidate")!=null&&!sourceOnly(candidate.getJSONObject("actualNativeOriginalRouteCandidate")))throw new SecurityException("Unexpected source candidate authority");
            try{
                Choice checked=preview(candidate,objective,source,Boolean.TRUE.equals(candidate.opt("actualOriginalSourceOriginatedByNativeGeneration"))?"native learned source":"native structured source");
                if(seen.add(checked.pin()))choices.add(checked);
            }catch(Exception unreviewable){unavailable++;}
        }
        return new Assessment(List.copyOf(choices),unavailable);
    }
    static JSONArray savedPreviews(List<Choice> choices)throws Exception{
        JSONArray rows=new JSONArray();for(Choice choice:choices)rows.put(new JSONObject(choice.preview().toString()));return rows;
    }
}
