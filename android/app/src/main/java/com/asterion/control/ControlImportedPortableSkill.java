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
    /** Compose closed native graphs only from an exact, ordered project
     * selection. Existing imported capsules remain inactive and unchanged. */
    private static final String COMPOSITION="asterion.control.private-skill-composition-sources/1";
    static JSONObject compositionSources(ControlCognitiveStore store,String project,JSONArray selected)throws Exception{
        if(project==null||project.isBlank()||selected.length()<2||selected.length()>16)throw new IllegalArgumentException("Select two to sixteen ordered original native capsules");
        JSONArray candidates=new JSONArray(),stages=new JSONArray();long bytes=0;int ordinal=0;
        for(int i=0;i<selected.length();i++){
            Candidate candidate=current(store,selected.getJSONObject(i));if(!project.equals(candidate.choice.getString("project")))throw new SecurityException("Composition sources must remain in one exact project");
            byte[] original=candidate.raw.getBytes(StandardCharsets.UTF_8);try{bytes=Math.addExact(bytes,original.length);}finally{java.util.Arrays.fill(original,(byte)0);}if(bytes>ProjectSourceText.availableHeap()/16)throw new ProjectSourceText.ResourceLimit("Selected native capsules exceed current composition memory");
            candidates.put(candidate.choice);JSONObject body=new JSONObject(candidate.raw).getJSONObject("body");JSONArray rows=body.getJSONArray("stages");
            for(int j=0;j<rows.length();j++){
                JSONObject row=rows.getJSONObject(j);String id=row.getString("id"),alias="skill"+(i+1)+":"+id;
                stages.put(new JSONObject().put("alias",alias).put("order",++ordinal).put("sourceSkillOrdinal",i+1).put("sourceSkillDigest",candidate.choice.getString("skillDigest")).put("sourceStageId",id).put("originalProgramDigest",row.getString("programDigest")).put("inputShape",row.getJSONObject("inputShape")).put("outputShape",row.getJSONObject("outputShape")));
            }
        }
        if(ordinal>32)throw new ProjectSourceText.ResourceLimit("The existing native capsule composition supports 32 graph stages per portable artifact");
        JSONObject body=new JSONObject().put("schema",COMPOSITION).put("project",project).put("orderedOriginalCandidates",candidates).put("originalStages",stages).put("sourceBytes",bytes).put("externalEffectsAuthorized",false);
        return body.put("scopeDigest",digest(body));
    }
    private static void compositionCurrent(ControlCognitiveStore store,JSONObject scoped)throws Exception{
        if(!COMPOSITION.equals(scoped.opt("schema"))||!digest(scoped).equals(digest(compositionSources(store,scoped.getString("project"),scoped.getJSONArray("orderedOriginalCandidates")))))throw new SecurityException("Original native composition source selection changed");
    }
    static final class Composed {
        private final JSONObject scope,receipt;private final Review candidate;
        private Composed(JSONObject scope,JSONObject receipt,Review candidate){this.scope=scope;this.receipt=receipt;this.candidate=candidate;}
        JSONObject preview()throws Exception{return new JSONObject(receipt.toString());}
        boolean ready(){return candidate!=null;}
    }
    /** The native engine derives and validates the new graph, including
     * compatible total producer paths and nonshadowing later input ports. */
    static Composed compose(ControlCognitiveStore store,JSONObject scope,String name,String objective,JSONArray links,boolean infer,ControlNativeCognition.Kernel call,java.util.function.BooleanSupplier active)throws Exception{
        if(!active.getAsBoolean()||name==null||!name.matches("[A-Za-z0-9_:-]{1,72}")||objective==null||objective.isBlank())throw new IllegalArgumentException("Enter a skill identifier and actual objective");
        compositionCurrent(store,scope);JSONObject reviewed=new JSONObject(scope.toString());JSONArray source=reviewed.getJSONArray("orderedOriginalCandidates"),stages=reviewed.getJSONArray("originalStages"),capsules=new JSONArray();
        java.util.HashMap<String,Integer> orders=new java.util.HashMap<>();for(int i=0;i<stages.length();i++){JSONObject stage=stages.getJSONObject(i);orders.put(stage.getString("alias"),stage.getInt("order"));}
        JSONArray exactLinks=new JSONArray();for(int i=0;i<links.length();i++){JSONObject link=links.getJSONObject(i);String from=link.getString("fromStage"),to=link.getString("toStage"),fp=link.getString("fromPath"),tp=link.getString("toPath");
            if(link.length()!=4||!orders.containsKey(from)||!orders.containsKey(to)||orders.get(from)>=orders.get(to)||!pointer(fp)||!pointer(tp))throw new SecurityException("Exact prior-stage and later-stage native port required");
            exactLinks.put(new JSONObject().put("fromStage",from).put("fromPath",fp).put("toStage",to).put("toPath",tp));
        }
        if(!infer&&exactLinks.length()==0)throw new IllegalArgumentException("Choose explicit typed links or native matching-port inference");
        for(int i=0;i<source.length();i++){if(!active.getAsBoolean())throw new InterruptedException("Composition cancelled");capsules.put(new JSONObject(current(store,source.getJSONObject(i)).raw));}
        JSONObject objectiveIdentity=new JSONObject().put("scopeDigest",reviewed.getString("scopeDigest")).put("name",name).put("objective",objective).put("links",exactLinks).put("inferMatchingPorts",infer);
        String ownerReview=digest(objectiveIdentity);
        long memory=ProjectSourceText.availableHeap()/4;
        if(memory<=0||reviewed.getLong("sourceBytes")>memory/4)throw new ProjectSourceText.ResourceLimit("Current native composition memory unavailable");
        JSONObject result=call.call(new JSONObject().put("operation","cognition.integration.native_skill.compose").put("requestId","private-compose:"+UUID.randomUUID()).put("name",name).put("objective",objective).put("sourceRoot","owner-private-skill-composition:"+ownerReview).put("capsules",capsules).put("links",exactLinks).put("inferMatchingPorts",infer).put("grant",new JSONObject().put("memoryBytes",memory)));
        if(!active.getAsBoolean())throw new InterruptedException("Composition cancelled");compositionCurrent(store,reviewed);
        if(!Boolean.FALSE.equals(result.opt("externalEffectsAuthorized"))||!Boolean.FALSE.equals(result.opt("publicationAuthorized")))throw new SecurityException("Native composition authority changed");
        if("skill-binding-ambiguous".equals(result.opt("state")))return new Composed(reviewed,new JSONObject().put("state","ambiguous").put("actualUnresolvedPorts",result.getJSONArray("unresolvedPorts")).put("actualCandidateBindings",result.getJSONArray("candidateBindings")),null);
        JSONObject capsule=result.getJSONObject("capsule"),body=capsule.getJSONObject("body");
        if(!"native-computation-skill-created".equals(result.opt("state"))||!Boolean.TRUE.equals(result.opt("portableCompositionEstablished"))||!Boolean.FALSE.equals(result.opt("executionEstablished"))||!capsule.getString("digest").equals(result.opt("skillDigest"))||!name.equals(body.opt("name"))||!objective.equals(body.opt("originalObjective"))||!("owner-private-skill-composition:"+ownerReview).equals(body.opt("creationSource")))throw new SecurityException("Native composition result scope changed");
        JSONArray lineage=body.getJSONArray("sourceSkillCapsules"),outputStages=body.getJSONArray("stages");if(lineage.length()!=source.length()||outputStages.length()!=stages.length())throw new SecurityException("Native composition stage closure changed");
        int at=0;java.util.HashMap<String,String> remapped=new java.util.HashMap<>();
        for(int i=0;i<lineage.length();i++){JSONObject origin=lineage.getJSONObject(i);if(!source.getJSONObject(i).getString("skillDigest").equals(origin.opt("sourceSkillDigest")))throw new SecurityException("Native composed original skill changed");
            JSONArray moves=origin.getJSONArray("stageCorrespondence");if(moves.length()!=source.getJSONObject(i).getInt("stageCount"))throw new SecurityException("Native stage correspondence extent changed");
            for(int j=0;j<moves.length();j++){JSONObject move=moves.getJSONObject(j),before=stages.getJSONObject(at),after=outputStages.getJSONObject(at);
                if(!before.getString("sourceStageId").equals(move.opt("originalStage"))||!before.getString("originalProgramDigest").equals(move.opt("originalProgramDigest"))||!before.getString("originalProgramDigest").equals(after.opt("programDigest"))||!after.getString("id").equals(move.opt("composedStage")))throw new SecurityException("Native composition stage identity changed");
                remapped.put(before.getString("alias"),after.getString("id"));at++;
            }
        }
        JSONArray bindings=body.getJSONArray("links");for(int i=0;i<exactLinks.length();i++){JSONObject link=exactLinks.getJSONObject(i);boolean found=false;
            for(int j=0;j<bindings.length();j++){JSONObject actual=bindings.getJSONObject(j);if("explicit-owner-link".equals(actual.opt("bindingOrigin"))&&remapped.get(link.getString("fromStage")).equals(actual.opt("fromStage"))&&remapped.get(link.getString("toStage")).equals(actual.opt("toStage"))&&link.getString("fromPath").equals(actual.opt("fromPath"))&&link.getString("toPath").equals(actual.opt("toPath"))){found=true;break;}}
            if(!found)throw new SecurityException("Exact explicit composition link was not preserved");
        }
        if(bindings.length()<=body.getInt("retainedOriginalInternalLinkCount"))throw new IllegalStateException("Native composition did not establish any new dataflow link; choose the required connection");
        byte[] raw=capsule.toString().getBytes(StandardCharsets.UTF_8);Review inspected;
        try{inspected=inspect(reviewed.getString("project"),raw,call);}finally{java.util.Arrays.fill(raw,(byte)0);}
        if(!active.getAsBoolean())throw new InterruptedException("Composition cancelled");compositionCurrent(store,reviewed);
        JSONObject receipt=inspected.preview().put("state","new-native-composition-candidate").put("ownerCompositionReviewSha256",ownerReview).put("actualSourceSkillCapsules",lineage).put("actualNativeBindings",bindings).put("actualOutputShape",body.getJSONObject("outputShape"))
            .put("actualNativeGraphComposed",true).put("actualNativeExecutionEstablished",false).put("independentNewCompetenceEstablished",false);
        return new Composed(reviewed,receipt,inspected);
    }
    private static boolean pointer(String v){if(v.isEmpty())return true;if(!v.startsWith("/"))return false;for(int i=0;i<v.length();i++)if(v.charAt(i)=='~'){if(++i>=v.length()||v.charAt(i)!='0'&&v.charAt(i)!='1')return false;}return true;}
    static JSONObject retainComposition(ControlCognitiveStore store,Composed composed,java.util.function.BooleanSupplier active)throws Exception{if(!composed.ready()||!active.getAsBoolean())throw new SecurityException("No current valid new native composition");compositionCurrent(store,composed.scope);return retain(store,composed.candidate,active);}
    static byte[] compositionBytes(ControlCognitiveStore store,Composed composed)throws Exception{
        if(!composed.ready())throw new SecurityException("No valid new native composition");compositionCurrent(store,composed.scope);
        byte[] raw=composed.candidate.raw.getBytes(StandardCharsets.UTF_8);if(!composed.receipt.getString("artifactSha256").equals(NexusLibraryProtocol.hash(raw))){java.util.Arrays.fill(raw,(byte)0);throw new SecurityException("Exact native composition bytes changed");}return raw;
    }
    static void verifyCompositionCurrent(ControlCognitiveStore store,Composed composed)throws Exception{if(!composed.ready())throw new SecurityException("No valid new native composition");compositionCurrent(store,composed.scope);}
    static JSONObject retain(ControlCognitiveStore store,Review review)throws Exception{return retain(store,review,()->true);}
    private static JSONObject retain(ControlCognitiveStore store,Review review,java.util.function.BooleanSupplier active)throws Exception{
        if(!active.getAsBoolean())throw new InterruptedException("Private candidate retention cancelled");
        JSONObject checked=describe(review.raw,review.metadata.getString("artifactSha256"));if(!digest(checked).equals(digest(review.metadata)))throw new SecurityException("The exact owner-reviewed candidate changed");
        String artifact=checked.getString("artifactSha256");JSONArray existing=choices(store,review.project);for(int i=0;i<existing.length();i++){JSONObject selected=existing.getJSONObject(i);if(artifact.equals(selected.opt("artifactSha256"))){current(store,selected);return new JSONObject().put("candidate",selected).put("alreadyRetained",true);}}
        String root="imported-portable-skill:"+hash(review.project+"\n"+artifact);if(store.evidenceMetadata().getJSONObject("tombstones").has("source:"+hash(root)))root="imported-portable-skill:"+UUID.randomUUID();
        JSONObject source=new JSONObject().put("id",root).put("kind","project").put("project",review.project).put("conversation_id","").put("uri",URI_PREFIX+artifact).put("revision",artifact).put("sha256",artifact).put("text",review.raw).put(FIELD,checked);
        if(!active.getAsBoolean())throw new InterruptedException("Private candidate retention cancelled");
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
