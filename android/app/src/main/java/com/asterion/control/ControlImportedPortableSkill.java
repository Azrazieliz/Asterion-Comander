package com.asterion.control;

import java.nio.ByteBuffer;
import java.nio.charset.CodingErrorAction;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.Comparator;
import java.util.UUID;
import org.json.JSONArray;
import org.json.JSONObject;

/** An explicitly imported local native executable is an immutable candidate,
 * never an installed/approved skill or ordinary conversational Knowledge.
 * Retain its exact bytes and descriptive metadata in one encrypted project
 * source, with no passage record, automatic acquisition or registry transfer. */
final class ControlImportedPortableSkill {
    static final String OPERATION="cognition.integration.imported_private_skill_trial.work",AUTHORITY="asterion.control.owner-reviewed-imported-private-skill-trial/1";
    private static final String SCHEMA="asterion.control.imported-portable-skill-candidate/1";
    private static final String FIELD="portableSkillCandidate";
    private static final String URI_PREFIX="asterion-portable-skill://local-copy/";
    private static final String CAPSULE="asterion.control.native-computation-skill/1";
    private ControlImportedPortableSkill(){}
    static final class Review {
        final String project;
        private final String raw;
        private final JSONObject metadata;
        private Review(String project,String raw,JSONObject metadata){this.project=project;this.raw=raw;this.metadata=metadata;}
        JSONObject preview()throws Exception{return new JSONObject(metadata.toString());}
    }
    private record Candidate(JSONObject choice,String raw){}
    private static String hash(String raw)throws Exception{return NexusLibraryProtocol.hash(raw.getBytes(StandardCharsets.UTF_8));}
    static String decodeExact(byte[] bytes)throws Exception{
        if(bytes==null||bytes.length==0)throw new IllegalArgumentException("Select a nonempty native capsule file");
        String text=StandardCharsets.UTF_8.newDecoder().onMalformedInput(CodingErrorAction.REPORT).onUnmappableCharacter(CodingErrorAction.REPORT).decode(ByteBuffer.wrap(bytes)).toString();
        if(!java.util.Arrays.equals(bytes,text.getBytes(StandardCharsets.UTF_8)))throw new SecurityException("Portable capsule is not exact UTF-8");return text;
    }
    private static JSONObject describe(String raw,String artifact)throws Exception{
        if(!NexusLibraryProtocol.sha(artifact)||!artifact.equals(hash(raw)))throw new SecurityException("Portable capsule original bytes changed");
        JSONObject capsule=new JSONObject(raw),body=capsule.getJSONObject("body");String skill=capsule.getString("digest");
        if(!CAPSULE.equals(body.opt("schema"))||!NexusLibraryProtocol.sha(skill)||!Boolean.TRUE.equals(body.opt("portableStandaloneExecution"))||!Boolean.FALSE.equals(body.opt("ambientCapabilitiesAllowed"))||!Boolean.FALSE.equals(body.opt("externalEffectsAuthorized"))||!Boolean.FALSE.equals(body.opt("publicationAuthorized"))||!Boolean.FALSE.equals(body.opt("independentQualificationEstablished")))throw new SecurityException("Not a closed native computation capsule");
        JSONArray stages=body.getJSONArray("stages"),stagePins=new JSONArray();long examples=0;for(int i=0;i<stages.length();i++){JSONObject stage=stages.getJSONObject(i);String program=stage.getString("programDigest");if(!NexusLibraryProtocol.sha(program))throw new SecurityException("Original stage identity missing");JSONArray rows=stage.optJSONArray("sourceExamples");if(rows!=null)examples+=rows.length();stagePins.put(new JSONObject().put("stageId",stage.getString("id")).put("programDigest",program).put("embeddedSourceIdentifier",stage.optString("sourceRoot")));}
        if(stages.length()==0)throw new SecurityException("The selected artifact has no native computation stages");
        return new JSONObject().put("schema",SCHEMA).put("artifactSha256",artifact).put("skillDigest",skill).put("title",body.getString("name")).put("originalObjective",body.getString("originalObjective"))
            .put("externalInputShape",body.getJSONObject("externalInputShape")).put("stageCount",stages.length()).put("embeddedConstructionExampleCount",examples).put("originalStageIdentities",stagePins)
            .put("candidateOnly",true).put("nativeCapsuleInspectionEstablished",true).put("embeddedSourceProvenanceIndependentlyEstablished",false).put("independentQualificationEstablished",false).put("publicationAuthorized",false).put("externalEffectsAuthorized",false);
    }
    static Review inspect(String project,byte[] bytes,ControlNativeCognition.Kernel call)throws Exception{
        if(project==null||project.isBlank())throw new IllegalArgumentException("Exact destination project required");
        String raw=decodeExact(bytes),artifact=NexusLibraryProtocol.hash(bytes);JSONObject metadata=describe(raw,artifact);String skill=metadata.getString("skillDigest");
        JSONObject inspected=call.call(new JSONObject().put("operation","cognition.integration.native_skill.exact_transport").put("mode","inspect").put("capsuleJson",raw).put("artifactSha256",artifact).put("skillDigest",skill));
        if(!"valid-portable-native-computation-skill".equals(inspected.opt("state"))||!skill.equals(inspected.opt("skillDigest"))||!Boolean.FALSE.equals(inspected.opt("externalEffectsAuthorized"))||!Boolean.FALSE.equals(inspected.opt("independentQualificationEstablished")))throw new SecurityException("Exact native capsule inspection unavailable");
        return new Review(project,raw,metadata);
    }
    private static String digest(JSONObject value)throws Exception{return ControlCognitiveTasks.requestSha256(value);}
    private static JSONObject choice(JSONObject source,String project)throws Exception{
        JSONObject recorded=source.optJSONObject(FIELD);if(recorded==null||!SCHEMA.equals(recorded.opt("schema"))||!project.equals(source.opt("project"))||!"project".equals(source.opt("kind"))||!source.optString("conversation_id","").isEmpty()||!Boolean.TRUE.equals(recorded.opt("candidateOnly"))||!Boolean.TRUE.equals(recorded.opt("nativeCapsuleInspectionEstablished"))||!Boolean.FALSE.equals(recorded.opt("embeddedSourceProvenanceIndependentlyEstablished"))||!Boolean.FALSE.equals(recorded.opt("independentQualificationEstablished"))||!Boolean.FALSE.equals(recorded.opt("publicationAuthorized"))||!Boolean.FALSE.equals(recorded.opt("externalEffectsAuthorized")))throw new SecurityException("Selected private candidate identity unavailable");
        String artifact=recorded.getString("artifactSha256"),skill=recorded.getString("skillDigest");if(!NexusLibraryProtocol.sha(artifact)||!NexusLibraryProtocol.sha(skill)||!artifact.equals(source.opt("sha256"))||!artifact.equals(source.opt("revision"))||!(URI_PREFIX+artifact).equals(source.opt("uri")))throw new SecurityException("Original private candidate artifact pin changed");
        return new JSONObject(recorded.toString()).put("sourceRoot",source.getString("id")).put("project",project);
    }
    static JSONArray choices(ControlCognitiveStore store,String project)throws Exception{
        JSONObject sources=store.evidenceMetadata().getJSONObject("sources");ArrayList<JSONObject> out=new ArrayList<>();for(var keys=sources.keys();keys.hasNext();){JSONObject source=sources.getJSONObject(keys.next());if(!project.equals(source.opt("project"))||!source.has(FIELD))continue;try{out.add(choice(source,project));}catch(SecurityException|org.json.JSONException changed){/* changed/unavailable artifact */}}
        out.sort(Comparator.comparing((JSONObject row)->row.optString("title")).thenComparing(row->row.optString("sourceRoot")));return new JSONArray(out);
    }
    private static Candidate current(ControlCognitiveStore store,JSONObject selected)throws Exception{
        String project=selected.getString("project"),root=selected.getString("sourceRoot");JSONObject source=store.sourceSnapshot(root);if(source==null)throw new SecurityException("The imported native candidate was withdrawn");JSONObject actual=choice(source,project);
        if(!digest(actual).equals(digest(selected)))throw new SecurityException("The selected imported native candidate changed");String raw=source.getString("text");JSONObject rebuilt=describe(raw,actual.getString("artifactSha256"));if(!digest(rebuilt).equals(digest(source.getJSONObject(FIELD))))throw new SecurityException("Retained portable mechanism bytes or metadata changed");return new Candidate(actual,raw);
    }
    static JSONObject retain(ControlCognitiveStore store,Review review)throws Exception{
        JSONObject checked=describe(review.raw,review.metadata.getString("artifactSha256"));if(!digest(checked).equals(digest(review.metadata)))throw new SecurityException("The exact owner-reviewed candidate changed");
        String artifact=checked.getString("artifactSha256");JSONArray existing=choices(store,review.project);for(int i=0;i<existing.length();i++){JSONObject selected=existing.getJSONObject(i);if(artifact.equals(selected.opt("artifactSha256"))){current(store,selected);return new JSONObject().put("candidate",selected).put("alreadyRetained",true);}}
        String root="imported-portable-skill:"+hash(review.project+"\n"+artifact);if(store.evidenceMetadata().getJSONObject("tombstones").has("source:"+hash(root)))root="imported-portable-skill:"+UUID.randomUUID();
        JSONObject source=new JSONObject().put("id",root).put("kind","project").put("project",review.project).put("conversation_id","").put("uri",URI_PREFIX+artifact).put("revision",artifact).put("sha256",artifact).put("text",review.raw).put(FIELD,checked);
        JSONObject receipt=store.apply("source.put",source,"project:"+review.project);if(!Boolean.TRUE.equals(receipt.opt("committed")))throw new SecurityException("Private capsule retention not committed");JSONObject retained=store.sourceSnapshot(root);JSONObject selected=choice(retained,review.project);current(store,selected);return new JSONObject().put("candidate",selected).put("receipt",receipt).put("alreadyRetained",false);
    }
    static String verifyDeletionSelection(ControlCognitiveStore store,JSONObject selected)throws Exception{return current(store,selected).choice.getString("sourceRoot");}
    /** Separate owner review for copying the exact retained source to the
     * existing paired Skill Studio. The local import never grants this. */
    static JSONObject registryDraftReview(ControlCognitiveStore store,JSONObject selected,String pairing)throws Exception{
        return registryDraftReview(current(store,selected),pairing);
    }
    private static JSONObject registryDraftReview(Candidate candidate,String pairing)throws Exception{
        if(!NexusLibraryProtocol.sha(pairing))throw new SecurityException("Current exact paired worker required");
        JSONObject c=candidate.choice;String skill=c.getString("skillDigest"),id="native:skill-"+skill.substring(0,16);
        JSONObject reviewed=new JSONObject().put("schema","asterion.control.private-portable-registry-draft-review/1").put("candidate",c).put("pairingScope",pairing).put("registrySkillId",id).put("expectedVersion",0).put("localOriginalArtifactSha256",c.getString("artifactSha256")).put("nativeCapsuleDigest",skill)
            .put("embeddedOriginalSourceWillBeCopiedToCurrentPairedWorker",true).put("separateRegistryOwnerApprovalRequired",true).put("activationAuthorized",false).put("executionAuthorized",false).put("publicPublicationAuthorized",false).put("independentQualificationEstablished",false);
        return reviewed.put("reviewDigest",digest(reviewed));
    }
    static String exactRegistryDraftSource(ControlCognitiveStore store,JSONObject reviewed,String pairing)throws Exception{
        Candidate selected=current(store,reviewed.getJSONObject("candidate"));if(!digest(registryDraftReview(selected,pairing)).equals(digest(reviewed)))throw new SecurityException("The selected source or paired registry draft review changed");return selected.raw;
    }
    /** New inputs and an exact candidate are separately reviewed for an
     * isolated trial. This neither adopts the candidate as intelligence nor
     * assumes its embedded historical examples were independently qualified. */
    static JSONObject trialReview(ControlCognitiveStore store,JSONObject selected,JSONObject inputs)throws Exception{return trialReview(current(store,selected),inputs);}
    private static JSONObject trialReview(Candidate actual,JSONObject inputs)throws Exception{
        ControlLocalSkillTypes.typed(inputs,actual.choice.getJSONObject("externalInputShape"),0);
        JSONObject review=new JSONObject().put("schema","asterion.control.private-imported-skill-trial-review/1").put("candidate",actual.choice).put("inputs",inputs).put("inputsSha256",digest(inputs)).put("candidateActivationAuthorized",false).put("publicationAuthorized",false).put("externalEffectsAuthorized",false);return review.put("reviewDigest",digest(review));
    }
    private static Candidate checkedTrial(ControlCognitiveStore store,JSONObject review)throws Exception{
        Candidate actual=current(store,review.getJSONObject("candidate"));JSONObject expected=trialReview(actual,review.getJSONObject("inputs"));if(!digest(expected).equals(digest(review)))throw new SecurityException("The exact imported candidate or reviewed trial inputs changed");return actual;
    }
    static JSONObject admitTrial(ControlCognitiveStore store,JSONObject review)throws Exception{
        Candidate c=checkedTrial(store,review);return new JSONObject().put("operation",OPERATION).put("hostImportedSkillTrialAuthority",AUTHORITY).put("reviewedImportedSkillTrial",review).put("project",c.choice.getString("project")).put("sourceDependencies",new JSONArray().put(c.choice.getString("sourceRoot"))).put("skillInvocationId","imported-trial:"+UUID.randomUUID());
    }
    static void validateTrialRequest(ControlCognitiveStore store,JSONObject request)throws Exception{validatedRequest(store,request);}
    private static Candidate validatedRequest(ControlCognitiveStore store,JSONObject request)throws Exception{
        JSONObject review=request.getJSONObject("reviewedImportedSkillTrial");Candidate c=checkedTrial(store,review);if(!OPERATION.equals(request.opt("operation"))||!AUTHORITY.equals(request.opt("hostImportedSkillTrialAuthority"))||!c.choice.getString("project").equals(request.opt("project"))||request.optJSONArray("sourceDependencies")==null||!new JSONArray().put(c.choice.getString("sourceRoot")).toString().equals(request.getJSONArray("sourceDependencies").toString())||!request.optString("skillInvocationId").matches("imported-trial:[0-9a-f-]{36}"))throw new SecurityException("Exact isolated imported candidate trial required");return c;
    }
    static JSONObject quantum(ControlCognitiveStore store,JSONObject request,ControlNativeCognition.Kernel call)throws Exception{
        Candidate actual=validatedRequest(store,request);JSONObject review=request.getJSONObject("reviewedImportedSkillTrial");JSONObject c=actual.choice,input=review.getJSONObject("inputs"),saved=request.optJSONObject("checkpoint");String id=request.getString("skillInvocationId"),pin=c.getString("skillDigest");
        JSONObject q=new JSONObject().put("operation","cognition.integration.native_skill.exact_transport").put("skillDigest",pin).put("requestId",id).put("inputs",input).put("grant",request.optJSONObject("grant")==null?new JSONObject():request.optJSONObject("grant"));
        if(saved==null)q.put("mode","start").put("capsuleJson",actual.raw).put("artifactSha256",c.getString("artifactSha256"));else{JSONObject cp=saved.getJSONObject("nativeCheckpoint");if(!"asterion.control.private-imported-skill-trial-cursor/1".equals(saved.opt("schema"))||!review.getString("reviewDigest").equals(saved.opt("reviewDigest"))||!id.equals(cp.opt("requestId"))||!pin.equals(cp.opt("skillDigest")))throw new SecurityException("Imported candidate trial cursor changed");q.put("mode","resume").put("checkpoint",cp);}
        JSONObject r=call.call(q);validateTrialRequest(store,request);if(!Boolean.FALSE.equals(r.opt("externalEffectsAuthorized"))||!id.equals(r.opt("requestId")))throw new SecurityException("Imported trial execution receipt changed");JSONObject out=new JSONObject().put("schema","asterion.control.reviewed-native-skill-work-result/1").put("skillId",c.getString("title")).put("skillDigest",pin).put("reviewedInputsSha256",review.getString("inputsSha256")).put("executionMode","imported-candidate-isolated-trial").put("candidateActivationAuthorized",false).put("independentQualificationEstablished",false).put("publicationAuthorized",false).put("objectiveComplete",false).put("externalEffectsAuthorized",false);
        if("suspended".equals(r.opt("state"))){JSONObject cp=r.getJSONObject("checkpoint");if(!id.equals(cp.opt("requestId"))||!pin.equals(cp.opt("skillDigest")))throw new SecurityException("Imported trial continuation identity changed");return out.put("state","suspended").put("complete",false).put("progress",r.opt("progress")).put("blocker",r.opt("blocker")).put("checkpoint",new JSONObject().put("schema","asterion.control.private-imported-skill-trial-cursor/1").put("reviewDigest",review.getString("reviewDigest")).put("nativeCheckpoint",cp));}
        if(!pin.equals(r.opt("skillDigest")))throw new SecurityException("Imported trial frozen mechanism identity changed");
        boolean verified="completed".equals(r.opt("state"))&&Boolean.TRUE.equals(r.opt("executionEstablished"))&&Boolean.FALSE.equals(r.opt("independentQualificationEstablished"))&&Boolean.FALSE.equals(r.opt("publicationAuthorized"))&&r.optJSONObject("results")!=null&&r.optJSONObject("results").length()==c.getInt("stageCount")&&r.optJSONArray("stageReceipts")!=null&&r.optJSONArray("stageReceipts").length()==c.getInt("stageCount");
        return out.put("state",verified?"imported-candidate-trial-executed":"imported-candidate-trial-unresolved").put("complete",true).put("actualNativeExecutionEstablished",verified).put("nativeResult",r);
    }
}
