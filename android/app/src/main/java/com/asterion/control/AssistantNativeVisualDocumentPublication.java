package com.asterion.control;

import org.json.JSONArray;
import org.json.JSONObject;
import java.nio.charset.StandardCharsets;
import java.util.List;

/** Actual native self-contained visual source delivered as an editable draft.
 * The result itself does not establish a rendered image or fulfilled goal. */
final class AssistantNativeVisualDocumentPublication {
    static final String SCHEMA="asterion.control.host-reviewed-native-visual-document/1";
    private AssistantNativeVisualDocumentPublication(){}
    static boolean supports(JSONObject p){return p!=null&&SCHEMA.equals(p.opt("schema"));}
    private static boolean yes(JSONObject o,String k){return Boolean.TRUE.equals(o.opt(k));}
    private static boolean no(JSONObject o,String k){return Boolean.FALSE.equals(o.opt(k));}
    private static boolean pin(String x){return NexusLibraryProtocol.sha(x);}
    private static String hash(String x)throws Exception{return NexusLibraryProtocol.hash(x.getBytes(StandardCharsets.UTF_8));}
    static JSONObject file(JSONObject candidate)throws Exception{
        if(candidate==null||!"asterion.control.local-visual-document/1".equals(candidate.opt("schema"))||!"native-visual-document-source-created".equals(candidate.opt("state"))||!yes(candidate,"actualDocumentSourceCreated")||!yes(candidate,"renderOnExplicitLocalOpen")||!no(candidate,"actualVisualRenderedInThisRequest")||!no(candidate,"publicationAuthorized")||!no(candidate,"externalEffectsAuthorized")||!no(candidate,"originalSnapshotModified")||!no(candidate,"userFacingProfessionalQualityEstablished")||!pin(candidate.optString("originalInputDigest")))return null;
        JSONArray files=candidate.getJSONArray("generatedFiles");if(files.length()!=1)return null;JSONObject row=files.getJSONObject(0);String source=row.getString("source");if(!"visual.html".equals(row.opt("path"))||!"text/html".equals(row.opt("mime"))||source.isBlank()||!pin(row.optString("sha256"))||!hash(source).equals(row.opt("sha256")))return null;
        return row;
    }
    static JSONObject fromResult(JSONObject result,String exactQuestion)throws Exception{
        JSONObject answers=result.optJSONObject("answers"),meaning=result.optJSONObject("meaning"),grounding=result.optJSONObject("grounding");if(answers==null||meaning==null||grounding==null||!"original-native-document-created".equals(answers.opt("status"))||!no(answers,"publicationAuthorized")||!no(answers,"externalEffectsAuthorized"))return null;
        JSONObject candidate=answers.optJSONObject("candidate"),f=file(candidate);if(f==null)return null;
        String root=candidate.getString("sourceRoot");if(!root.matches("(utterance|transient):[0-9a-f]{64}")||!root.equals(meaning.opt("utteranceSource"))||!root.equals(grounding.opt("utteranceSource"))||meaning.has("originalInputDigest")&&!candidate.getString("originalInputDigest").equals(meaning.opt("originalInputDigest")))return null;
        String objectiveSha=hash(exactQuestion==null?candidate.getString("originalObjective"):exactQuestion.strip());
        JSONObject owner=result.optJSONObject("actualOriginalOwnerSourceIdentity");if(owner!=null&&(owner.has("actualOriginalOwnerSource")&&!root.equals(owner.opt("actualOriginalOwnerSource"))||owner.has("actualOriginalOwnerTextSha256")&&exactQuestion!=null&&!objectiveSha.equals(owner.opt("actualOriginalOwnerTextSha256"))&&!hash(exactQuestion).equals(owner.opt("actualOriginalOwnerTextSha256"))))return null;
        if(owner!=null&&pin(owner.optString("actualOriginalOwnerTextSha256")))objectiveSha=owner.getString("actualOriginalOwnerTextSha256");
        long n=f.getString("source").getBytes(StandardCharsets.UTF_8).length;if(n<=0||n>ProjectSourceText.availableHeap()/8)return null;
        return new JSONObject().put("schema",SCHEMA).put("sourceRoot",root).put("originalObjectiveSha256",objectiveSha).put("nativeAnswerSha256",hash(result.optString("answer",""))).put("sourceCopySha256",f.getString("sha256"))
            .put("candidate",candidate).put("originalObjectiveFulfillmentEstablished",false).put("publicationAuthorized",false).put("externalEffectsAuthorized",false);
    }
    static JSONObject restore(JSONObject p)throws Exception{
        if(!supports(p)||!no(p,"originalObjectiveFulfillmentEstablished")||!no(p,"publicationAuthorized")||!no(p,"externalEffectsAuthorized")||!p.optString("sourceRoot").matches("(utterance|transient):[0-9a-f]{64}"))return null;
        for(String key:new String[]{"originalObjectiveSha256","nativeAnswerSha256","sourceCopySha256"})if(!pin(p.optString(key)))return null;
        JSONObject c=p.getJSONObject("candidate"),f=file(c);if(f==null||!p.getString("sourceRoot").equals(c.opt("sourceRoot"))||!p.getString("sourceCopySha256").equals(f.opt("sha256")))return null;return p;
    }
    static String receipt(JSONObject p)throws Exception{
        JSONObject c=p.getJSONObject("candidate");return ControlCognitiveTasks.requestSha256(new JSONObject().put("sourceRoot",p.getString("sourceRoot")).put("originalObjectiveSha256",p.getString("originalObjectiveSha256")).put("nativeAnswerSha256",p.getString("nativeAnswerSha256")).put("sourceCopySha256",p.getString("sourceCopySha256"))
            .put("sourceKind",c.getString("sourceKind")).put("originalInputDigest",c.getString("originalInputDigest")).put("includedLocalProgramCspHash",c.getString("includedLocalProgramCspHash")).put("includedLocalProgramBytes",c.getLong("includedLocalProgramBytes")));
    }
    static List<AssistantNativePublication.Choice> choices(JSONObject p,String receipt)throws Exception{return List.of(new AssistantNativePublication.Choice("visual.html","text/html",p.getString("sourceCopySha256"),receipt));}
    static AssistantArtifact selected(JSONObject p,AssistantNativePublication.Choice choice)throws Exception{
        JSONObject f=file(p.getJSONObject("candidate"));return f!=null&&choice.sha256().equals(f.opt("sha256"))&&"visual.html".equals(choice.filename())&&"text/html".equals(choice.mime())?AssistantArtifact.nativeVisualDocument(choice.filename(),f.getString("source")):null;
    }
    /** Native admission proves exact current compiled program and inert data
     * framing; a historical source may remain exportable if its old renderer
     * no longer matches the current native build. No arbitrary scripts. */
    static JSONObject verifyPreview(JSONObject candidate)throws Exception{
        JSONObject f=file(candidate);if(f==null)throw new SecurityException("Exact native visual source is no longer available");String sha=f.getString("sha256");
        JSONObject receipt=NativeControlKernel.call(new JSONObject().put("operation","cognition.engineering.visual.verify_preview").put("candidate",candidate).put("expectedSourceSha256",sha));
        if(!"asterion.control.native-visual-preview-admission/1".equals(receipt.opt("schema"))||!"exact-compiled-local-renderer-verified".equals(receipt.opt("state"))||!candidate.getString("sourceRoot").equals(receipt.opt("sourceRoot"))||!candidate.getString("sourceKind").equals(receipt.opt("sourceKind"))||!candidate.getString("originalInputDigest").equals(receipt.opt("actualOriginalInputDigest"))||!sha.equals(receipt.opt("originalSourceSha256"))||!yes(receipt,"actualFixedRendererAndPageFramingVerified")||!yes(receipt,"actualInertSourceJsonBoundaryVerified")||!no(receipt,"actualRenderedAppearanceEstablished")||!no(receipt,"publicationAuthorized")||!no(receipt,"externalEffectsAuthorized"))throw new SecurityException("Current native renderer verification unavailable");
        return receipt;
    }
}
