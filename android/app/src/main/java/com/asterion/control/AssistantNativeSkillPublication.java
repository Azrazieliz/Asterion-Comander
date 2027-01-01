package com.asterion.control;

import org.json.JSONArray;
import org.json.JSONObject;
import java.nio.charset.StandardCharsets;
import java.util.List;

/** Deliver the exact original native-created skill capsule, not a registry
 * activation, a newly acquired competence or a successful execution. */
final class AssistantNativeSkillPublication {
    private static final String SCHEMA="asterion.control.host-reviewed-native-skill-source/1";
    private static final String MIME="application/json";
    private static boolean yes(JSONObject o,String k){return Boolean.TRUE.equals(o.opt(k));}
    private static boolean no(JSONObject o,String k){return Boolean.FALSE.equals(o.opt(k));}
    private static String hash(String source)throws Exception{return NexusLibraryProtocol.hash(source.getBytes(StandardCharsets.UTF_8));}
    static boolean supports(JSONObject p){return p!=null&&SCHEMA.equals(p.opt("schema"));}
    private static JSONObject file(JSONObject candidate)throws Exception{
        if(candidate==null||!"asterion.control.portable-native-skill-source/1".equals(candidate.opt("schema"))||!"native-skill-capsule-source-proposed".equals(candidate.opt("state"))||!yes(candidate,"complete")||!no(candidate,"externalEffectsAuthorized")||!no(candidate,"publicationAuthorized")||!no(candidate,"actualExecutionEstablished"))return null;
        JSONObject capsule=candidate.getJSONObject("capsule"),body=capsule.getJSONObject("body");String name=body.getString("name"),skill=capsule.getString("digest");
        if(!name.matches("[A-Za-z0-9_:-]{1,72}")||!NexusLibraryProtocol.sha(skill)||!"asterion.control.native-computation-skill/1".equals(body.opt("schema"))||!candidate.getString("sourceRoot").equals(body.opt("creationSource"))||!yes(body,"portableStandaloneExecution")||!no(body,"ambientCapabilitiesAllowed")||!no(body,"externalEffectsAuthorized")||!no(body,"publicationAuthorized")||!no(body,"independentQualificationEstablished")||body.getJSONArray("stages").length()==0)return null;
        JSONArray files=candidate.getJSONArray("generatedFiles");if(files.length()!=1)return null;JSONObject row=files.getJSONObject(0);String raw=row.getString("source");
        if(!("native-skill-"+name+".json").equals(row.opt("path"))||raw.isBlank()||!hash(raw).equals(row.opt("sha256"))||!ControlCognitiveTasks.requestSha256(new JSONObject(raw)).equals(ControlCognitiveTasks.requestSha256(capsule)))return null;return row;
    }
    static JSONObject fromResult(JSONObject result,String exactQuestion)throws Exception{
        JSONObject answers=result.optJSONObject("answers"),meaning=result.optJSONObject("meaning"),grounding=result.optJSONObject("grounding");
        if(answers==null||meaning==null||grounding==null||!"original-native-source-constructed".equals(answers.opt("status"))||!"construct-original-native-mechanism".equals(meaning.opt("act"))||!"portable-native-skill-construction/1".equals(meaning.opt("composition"))||!no(answers,"publicationAuthorized")||!no(answers,"externalEffectsAuthorized")||!no(grounding,"worldEffectsExecuted"))return null;
        JSONObject candidate=answers.optJSONObject("candidate"),f=file(candidate);if(f==null)return null;JSONObject cap=candidate.getJSONObject("capsule"),body=cap.getJSONObject("body");String root=candidate.getString("sourceRoot"),objective=body.getString("originalObjective");
        if(!root.matches("(utterance|transient):[0-9a-f]{64}")||!root.equals(meaning.opt("utteranceSource"))||!root.equals(grounding.opt("utteranceSource"))||!cap.getString("digest").equals(meaning.opt("skillDigest"))||exactQuestion!=null&&!objective.equals(exactQuestion)&&!objective.equals(exactQuestion.strip()))return null;
        String objectiveSha=hash(objective);JSONObject owner=result.optJSONObject("actualOriginalOwnerSourceIdentity");if(owner!=null&&(owner.has("actualOriginalOwnerSource")&&!root.equals(owner.opt("actualOriginalOwnerSource"))||owner.has("actualOriginalOwnerTextSha256")&&exactQuestion!=null&&!objectiveSha.equals(owner.opt("actualOriginalOwnerTextSha256"))&&!hash(exactQuestion).equals(owner.opt("actualOriginalOwnerTextSha256"))))return null;
        if(owner!=null&&NexusLibraryProtocol.sha(owner.optString("actualOriginalOwnerTextSha256")))objectiveSha=owner.getString("actualOriginalOwnerTextSha256");
        long n=f.getString("source").getBytes(StandardCharsets.UTF_8).length;if(n<=0||n>ProjectSourceText.availableHeap()/8)return null;
        return new JSONObject().put("schema",SCHEMA).put("sourceRoot",root).put("originalObjectiveSha256",objectiveSha).put("nativeAnswerSha256",hash(result.optString("answer",""))).put("sourceCopySha256",f.getString("sha256")).put("skillDigest",cap.getString("digest")).put("candidate",candidate).put("independentQualificationEstablished",false).put("publicationAuthorized",false).put("externalEffectsAuthorized",false);
    }
    static JSONObject restore(JSONObject p)throws Exception{
        if(!supports(p)||!no(p,"independentQualificationEstablished")||!no(p,"publicationAuthorized")||!no(p,"externalEffectsAuthorized")||!NexusLibraryProtocol.sha(p.optString("originalObjectiveSha256"))||!NexusLibraryProtocol.sha(p.optString("nativeAnswerSha256")))return null;
        JSONObject c=p.getJSONObject("candidate"),f=file(c);if(f==null||!p.getString("sourceRoot").equals(c.opt("sourceRoot"))||!p.getString("sourceRoot").matches("(utterance|transient):[0-9a-f]{64}")||!p.getString("sourceCopySha256").equals(f.opt("sha256"))||!p.getString("skillDigest").equals(c.getJSONObject("capsule").opt("digest")))return null;
        return new JSONObject(p.toString());
    }
    static String receipt(JSONObject p)throws Exception{
        JSONObject f=file(p.getJSONObject("candidate"));return ControlCognitiveTasks.requestSha256(new JSONObject().put("sourceRoot",p.getString("sourceRoot")).put("originalObjectiveSha256",p.getString("originalObjectiveSha256")).put("nativeAnswerSha256",p.getString("nativeAnswerSha256")).put("sourceCopySha256",p.getString("sourceCopySha256")).put("skillDigest",p.getString("skillDigest")).put("filename",f.getString("path")));
    }
    static List<AssistantNativePublication.Choice> choices(JSONObject p,String receipt)throws Exception{JSONObject f=file(p.getJSONObject("candidate"));return List.of(new AssistantNativePublication.Choice(f.getString("path"),MIME,f.getString("sha256"),receipt));}
    static AssistantArtifact selected(JSONObject p,AssistantNativePublication.Choice choice)throws Exception{
        JSONObject f=file(p.getJSONObject("candidate"));if(!choice.filename().equals(f.opt("path"))||!MIME.equals(choice.mime())||!choice.sha256().equals(f.opt("sha256")))return null;String raw=f.getString("source"),skill=p.getString("skillDigest");
        // Explicit exact raw native transport validation. Never regenerate JSON
        // numbers or execute any of these computation stages during review.
        JSONObject verified=NativeControlKernel.call(new JSONObject().put("operation","cognition.integration.native_skill.exact_transport").put("mode","inspect").put("capsuleJson",raw).put("artifactSha256",choice.sha256()).put("skillDigest",skill));
        if(!"valid-portable-native-computation-skill".equals(verified.opt("state"))||!skill.equals(verified.opt("skillDigest"))||!no(verified,"externalEffectsAuthorized")||!no(verified,"independentQualificationEstablished"))return null;
        return AssistantArtifact.nativeSkillCapsule(choice.filename(),raw);
    }
}
