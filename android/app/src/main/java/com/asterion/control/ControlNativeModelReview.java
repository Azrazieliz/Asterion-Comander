package com.asterion.control;

import org.json.JSONArray;
import org.json.JSONObject;
import java.util.HashSet;
import java.util.Locale;

/** Compact, source-pinned numerical study review. Never returns packed
 * model parameters, original text, oracle values or execution authority. */
final class ControlNativeModelReview {
    private ControlNativeModelReview(){}
    private static double metric(JSONObject row,String field,double upper)throws Exception{
        Object raw=row.opt(field);if(!(raw instanceof Number n)||!Double.isFinite(n.doubleValue())||n.doubleValue()<0||n.doubleValue()>upper)throw new SecurityException("Invalid recorded numerical "+field);return n.doubleValue();
    }
    private static long count(JSONObject row,String field)throws Exception{
        Object raw=row.opt(field);if(!(raw instanceof Integer||raw instanceof Long)||((Number)raw).longValue()<0)throw new SecurityException("Invalid recorded count "+field);return ((Number)raw).longValue();
    }
    static JSONObject assessment(JSONObject original,JSONObject compared,String pin,String assessmentPin)throws Exception{
        if(!ControlSequenceWork.numericalEvidence(original)||!pin.equals(original.opt("checkpointSha256"))||!assessmentPin.equals(ControlCognitiveTasks.requestSha256(original))||!original.optString("evaluationSourceDigest").matches("[a-f0-9]{64}"))throw new SecurityException("Original independent numerical assessment changed");
        long tokens=count(original,"tokens");JSONObject row=new JSONObject().put("assessmentDigest",assessmentPin).put("evaluationSourceDigest",original.getString("evaluationSourceDigest"))
            .put("tokens",tokens).put("nextTokenAccuracy",metric(original,"nextTokenAccuracy",1)).put("meanCrossEntropy",metric(original,"meanCrossEntropy",Double.MAX_VALUE));
        JSONArray languages=original.optJSONArray("perLanguage"),measures=new JSONArray();HashSet<String> seen=new HashSet<>();
        if(languages!=null)for(int i=0;i<languages.length();i++){
            JSONObject lang=languages.getJSONObject(i);String code=lang.getString("language");long total=count(lang,"tokens"),context=count(lang,"contextualTargetTokens");
            if(code.isBlank()||!seen.add(code)||context>total||total>tokens)throw new SecurityException("Invalid recorded language assessment extent");
            measures.put(new JSONObject().put("language",code).put("tokens",total).put("contextualTargetTokens",context).put("nextTokenAccuracy",metric(lang,"nextTokenAccuracy",1)).put("meanCrossEntropy",metric(lang,"meanCrossEntropy",Double.MAX_VALUE)).put("contextEvidenceQualified",Boolean.TRUE.equals(lang.opt("actualLanguageContextEvidenceQualified"))));
        }
        row.put("languageMeasures",measures);
        if(compared!=null&&Boolean.TRUE.equals(compared.opt("sameOriginalTargetTokensEstablished"))){
            JSONObject reference=compared.getJSONObject("actualReference"),score=reference.getJSONObject("actualReferenceScore");
            if(!original.getString("evaluationSourceDigest").equals(reference.opt("evaluationSourceDigest"))||tokens!=count(score,"tokens")||!Boolean.FALSE.equals(reference.opt("candidateWeightsUsedForPrediction")))throw new SecurityException("Original matched reference changed");
            row.put("referenceNextTokenAccuracy",metric(score,"nextTokenAccuracy",1)).put("referenceMeanCrossEntropy",metric(score,"meanCrossEntropy",Double.MAX_VALUE)).put("referenceComparisonQualified",Boolean.TRUE.equals(compared.opt("referenceComparisonQualified")));
        }
        return row;
    }
    static JSONObject project(JSONObject descriptor,JSONObject request,JSONObject result)throws Exception{
        String pin=descriptor.getString("checkpointSha256"),digest=descriptor.getString("resultDigest");
        if(!pin.matches("[a-f0-9]{64}")||!pin.equals(result.opt("checkpointSha256"))||!digest.equals(ControlCognitiveTasks.requestSha256(result))||!Boolean.FALSE.equals(result.opt("candidateActivated"))||!Boolean.TRUE.equals(result.opt("candidateRetainedInPrivateWorkCheckpoint")))throw new SecurityException("Exact retained model identity changed");
        JSONObject scope=request.getJSONObject("sequenceScope"),configuration=descriptor.getJSONObject("configuration");JSONArray refs=scope.getJSONArray("references"),sources=new JSONArray();HashSet<String> groups=new HashSet<>();int fit=0,selection=0,held=0;
        for(int i=0;i<refs.length();i++){
            JSONObject ref=refs.getJSONObject(i);String partition=ref.getString("partition"),group=ref.getString("sourceGroup"),sha=ref.getString("sha256");
            if(group.isBlank()||!groups.add(group)||!sha.matches("[a-f0-9]{64}")||ref.getString("revision").isBlank())throw new SecurityException("Original model source provenance changed");
            switch(partition){case "train"->fit++;case "selection"->selection++;case "heldout"->held++;default->throw new SecurityException("Unknown original source partition");}
            sources.put(new JSONObject().put("partition",partition).put("language",ref.getString("language")).put("sourceSha256",sha).put("revision",ref.getString("revision")));
        }
        if(fit==0||selection==0||held==0)throw new SecurityException("Original independent model source groups missing");
        JSONObject selectionReport=assessment(result.getJSONObject("selectionAssessment"),result.optJSONObject("selectionEmpiricalReferenceComparison"),pin,descriptor.getString("selectionAssessmentPin"));
        JSONObject heldReport=assessment(result.getJSONObject("heldoutAssessment"),result.optJSONObject("heldoutEmpiricalReferenceComparison"),pin,descriptor.getString("heldoutAssessmentPin"));
        if(selectionReport.getString("evaluationSourceDigest").equals(heldReport.getString("evaluationSourceDigest")))throw new SecurityException("Selection and held-out evidence not distinct");
        JSONObject out=new JSONObject().put("taskId",descriptor.getString("taskId")).put("resultDigest",digest).put("project",descriptor.getString("project")).put("checkpointSha256",pin)
            .put("architecture",configuration.optString("nativeArchitectureKind","native sequence candidate")).put("width",configuration.optInt("width")).put("depth",configuration.optInt("depth")).put("context",configuration.optInt("context"))
            .put("parameterCount",count(result,"parameterCount")).put("trainedTokens",count(result,"trainedTokens")).put("fitSourceGroups",fit).put("selectionSourceGroups",selection).put("heldoutSourceGroups",held).put("originalSourceProvenance",sources)
            .put("selection",selectionReport).put("heldout",heldReport).put("candidateActivated",false).put("freeformConversationEstablished",false).put("newAssessmentPerformed",false);
        JSONArray contextual=descriptor.optJSONArray("actualIndependentlyQualifiedOriginalPrecedingContextLanguages");if(contextual!=null)out.put("actualNumericalPrecedingContextLanguages",contextual);
        JSONObject decision=result.optJSONObject("architectureDecision");if(decision!=null){JSONObject prior=decision.optJSONObject("exactPriorArchitectureWork");out.put("architectureDecision",decision.optString("state"));if(prior!=null)out.put("predecessorWorkId",prior.getString("taskId")).put("predecessorCheckpointSha256",prior.getString("checkpointSha256"));}
        return out;
    }
    private static String percent(double v){return String.format(Locale.ROOT,"%.2f%%",v*100);}
    private static void assessmentText(StringBuilder b,String label,JSONObject row)throws Exception{
        b.append("\n\n").append(label).append(" · ").append(row.getLong("tokens")).append(" original target tokens\nNext-token accuracy: ").append(percent(row.getDouble("nextTokenAccuracy"))).append(" · mean cross entropy: ").append(String.format(Locale.ROOT,"%.4f",row.getDouble("meanCrossEntropy")));
        if(row.has("referenceNextTokenAccuracy"))b.append("\nMatched empirical reference: ").append(percent(row.getDouble("referenceNextTokenAccuracy"))).append(" · mean cross entropy: ").append(String.format(Locale.ROOT,"%.4f",row.getDouble("referenceMeanCrossEntropy")));
        JSONArray languages=row.getJSONArray("languageMeasures");for(int i=0;i<languages.length();i++){JSONObject l=languages.getJSONObject(i);b.append("\n").append(l.getString("language")).append(": ").append(percent(l.getDouble("nextTokenAccuracy"))).append(" · ").append(l.getLong("tokens")).append(" targets, ").append(l.getLong("contextualTargetTokens")).append(" contextual");}
        b.append("\nAssessment SHA-256: ").append(row.getString("assessmentDigest"));
    }
    static String describe(JSONObject model)throws Exception{
        StringBuilder b=new StringBuilder("Retained native numerical checkpoint\n").append(model.getString("architecture")).append(" · ").append(model.getLong("parameterCount")).append(" coefficients · ").append(model.getLong("trainedTokens")).append(" trained targets\nProject: ").append(model.getString("project")).append("\nWork: ").append(model.getString("taskId")).append("\nCheckpoint SHA-256: ").append(model.getString("checkpointSha256")).append("\nResult SHA-256: ").append(model.getString("resultDigest"));
        b.append("\n").append(model.getInt("fitSourceGroups")).append(" fitting, ").append(model.getInt("selectionSourceGroups")).append(" selection, ").append(model.getInt("heldoutSourceGroups")).append(" separately held-out original source groups.");
        if(model.has("architectureDecision"))b.append("\nArchitecture decision: ").append(model.getString("architectureDecision"));
        if(model.has("predecessorCheckpointSha256"))b.append("\nRecorded predecessor checkpoint identity (not reopened here): ").append(model.getString("predecessorCheckpointSha256"));
        assessmentText(b,"Selection (not fitting)",model.getJSONObject("selection"));assessmentText(b,"Held-out (not fitting)",model.getJSONObject("heldout"));
        if(model.has("actualNumericalPrecedingContextLanguages"))b.append("\nNumerically reviewed preceding-context language cohorts: ").append(model.getJSONArray("actualNumericalPrecedingContextLanguages"));
        if(model.has("nativeResidency"))b.append("\nNative read-only proposal residency: ").append(model.getString("nativeResidency"));
        if(model.has("actualNativeResponseObjective"))b.append("\nResident response objective: ").append(model.getString("actualNativeResponseObjective"));
        b.append("\n\nOriginal source provenance (content not displayed):");JSONArray sources=model.getJSONArray("originalSourceProvenance");for(int i=0;i<sources.length();i++){JSONObject source=sources.getJSONObject(i);b.append("\n").append(source.getString("partition")).append(" · ").append(source.getString("language")).append(" · revision ").append(source.getString("revision")).append("\nSHA-256 ").append(source.getString("sourceSha256"));}
        b.append("\n\nThese are previous source-disjoint numerical observations, not proof of coherent conversation, general intelligence, physical-device performance, or production activation. No new assessment or model load occurred.");
        return b.toString();
    }
}
