package com.asterion.control;

import org.json.JSONArray;
import org.json.JSONObject;
import java.util.Set;
import java.util.HashSet;

/** The same independent source-system computation receipt can arise inside
 * a direct construction Work or an ordinary reviewed whole-project Work.
 * Authenticate exact original selected source pins, not producer claims;
 * the computational capsule is not evidence that the whole larger goal or
 * a generated package has been built or deployed. */
final class ControlSourceSystemQualification {
    private ControlSourceSystemQualification(){}
    static void addPortablePin(JSONArray rows,java.util.Set<String> seen,JSONObject doc,String use)throws Exception{
        if(seen.add(doc.getString("sourceRoot")))rows.put(new JSONObject().put("sourceId",doc.getString("sourceRoot")).put("sourceSha256",doc.getString("sourceSha256")).put("sourceScopeDigest",doc.getString("scopeDigest")).put("supportKind",use));
    }
    private static void addRetainedNativeOperatorPins(JSONArray target,JSONObject result,JSONObject catalog)throws Exception{
        JSONArray selected=result.optJSONArray("actualSelectedNativeExperienceSourceMechanisms");if(selected==null)return;
        Set<String> seen=new HashSet<>();for(int i=0;i<target.length();i++){JSONObject row=target.getJSONObject(i);seen.add(row.getString("sourceId")+"\n"+row.getString("sourceSha256")+"\n"+row.getString("sourceScopeDigest"));}
        JSONObject caps=catalog.getJSONObject("capsules");JSONArray pins=catalog.getJSONArray("capsulePins");
        for(int i=0;i<selected.length();i++){JSONObject row=selected.getJSONObject(i),cap=null,identity=null;for(var it=caps.keys();it.hasNext();){JSONObject x=caps.getJSONObject(it.next());if(x.getString("digest").equals(row.optString("actualRetainedCapsuleDigest"))){cap=x;break;}}
            if(cap==null)throw new SecurityException("Selected native source mechanism not in the exact reviewed project corpus.");
            for(int j=0;j<pins.length();j++){JSONObject pin=pins.getJSONObject(j);if(pin.getString("artifactDigest").equals(cap.getString("digest"))&&pin.getString("originResultPin").equals(row.optString("actualReviewedProjectOriginResultPin"))){identity=pin;break;}}
            JSONArray stages=cap.getJSONObject("body").getJSONArray("stages");JSONObject stage=null;for(int j=0;j<stages.length();j++){JSONObject x=stages.getJSONObject(j);if(x.getString("id").equals(row.optString("actualOriginalStage"))){stage=x;break;}}
            if(identity==null||stage==null||!identity.getString("originResultPin").equals(row.optString("actualReviewedProjectOriginResultPin"))||!stage.getString("programDigest").equals(row.optString("actualOriginalProgramDigest"))||!("retained-native-experience:"+cap.getString("digest")+":"+stage.getString("id")).equals(row.opt("actualSelectedSourceRoot")))throw new SecurityException("Exact selected acquired source mechanism changed.");
            JSONArray support=stage.optJSONArray("originalEvidenceSources");for(int j=0;support!=null&&j<support.length();j++){
                JSONObject original=support.getJSONObject(j),p=new JSONObject().put("sourceId",original.getString("sourceId")).put("sourceSha256",original.getString("sourceSha256")).put("sourceScopeDigest",original.getString("sourceScopeDigest")).put("supportKind","source-operator");JSONArray upstream=original.optJSONArray("originalIndependentWitnessSha256s");if(upstream!=null)p.put("originalIndependentWitnessSha256s",upstream);
                if(seen.add(p.getString("sourceId")+"\n"+p.getString("sourceSha256")+"\n"+p.getString("sourceScopeDigest")))target.put(p);
            }
        }
    }

    static boolean nativeQualifiedState(JSONObject result){
        if("native-independent-source-system-package-proposed".equals(result.opt("state")))return true;
        return Boolean.TRUE.equals(result.opt("actualNativeComputationIndependentlyQualified"))&&Boolean.TRUE.equals(result.opt("actualGeneratedPackageQualificationSeparate"))&&Boolean.TRUE.equals(result.opt("actualNativeInterpretedIndependentBehaviorEstablished"))&&Boolean.FALSE.equals(result.opt("completeTargetSourcePackage"))&&java.util.Set.of("native-source-system-target-platform-package-unresolved","native-frozen-generated-source-language-failed-independent-assessment","native-frozen-source-system-failed-independent-objective-evaluation","native-source-system-package-needs-independent-objective-evidence").contains(result.optString("state"));
    }
    static JSONArray nativeIndependentComparisons(JSONObject result){return Boolean.TRUE.equals(result.opt("actualGeneratedPackageQualificationSeparate"))?result.optJSONArray("actualNativeIndependentOutcomeComparisons"):result.optJSONArray("independentFrozenObjectiveEvaluation");}
    static boolean verify(JSONObject r,JSONArray portablePins,JSONObject independent,JSONObject retained)throws Exception{
        if(!"asterion.control.invented-source-system/1".equals(r.opt("schema")))return false;
        JSONObject portable=r.optJSONObject("portableNativeSystemSkill"),qualification=r.optJSONObject("portableNativeSystemSkillQualification");
        if(portable!=null||qualification!=null){
            JSONArray expectedPins=new JSONArray(portablePins.toString());addRetainedNativeOperatorPins(expectedPins,r,retained);
            JSONObject body=qualification==null?null:qualification.optJSONObject("body");JSONArray stages=portable==null?null:portable.getJSONObject("body").optJSONArray("stages"),held=nativeIndependentComparisons(r);
            if(body==null||!"asterion.control.independently-assessed-source-system-skill/1".equals(body.opt("schema"))||!NexusLibraryProtocol.sha(qualification.optString("digest"))||!NexusLibraryProtocol.sha(body.optString("actualIndependentOutcomeReceiptDigest"))||!nativeQualifiedState(r)||!Boolean.FALSE.equals(r.opt("externalEffectsAuthorized"))||!Boolean.FALSE.equals(r.opt("productionActivationAuthorized"))||stages==null||stages.length()!=1||held==null||held.length()<2||independent==null||!ControlCognitiveTasks.requestSha256(new JSONObject().put("pins",expectedPins)).equals(ControlCognitiveTasks.requestSha256(new JSONObject().put("pins",body.getJSONArray("sourceEvidencePins"))))||!r.getString("frozenProgramDigest").equals(stages.getJSONObject(0).optString("programDigest"))||!r.getString("frozenProgramDigest").equals(body.optString("originalSourceSystemDigest"))||!portable.getString("digest").equals(body.optString("capsuleDigest"))||body.optInt("actualIndependentOutcomeCount")!=held.length()||!independent.getString("sourceRoot").equals(body.optString("actualIndependentEvaluationSourceRoot"))||!independent.getString("sourceSha256").equals(body.optString("actualIndependentEvaluationSourceSha256"))||!Boolean.TRUE.equals(body.opt("actualNativeInterpretedProgramQualified"))||!Boolean.FALSE.equals(body.opt("externalEffectsAuthorized"))||!Boolean.FALSE.equals(body.opt("actualGeneratedPackageCompiled")))throw new SecurityException("Portable source-system qualification does not match exact original evaluated mechanism.");
            if(body.has("actualGeneratedPackageQualificationSeparate")){
                if(!Boolean.TRUE.equals(body.opt("actualGeneratedPackageQualificationSeparate"))||!Boolean.TRUE.equals(r.opt("actualGeneratedPackageQualificationSeparate"))||!Boolean.TRUE.equals(r.opt("actualNativeComputationIndependentlyQualified"))||!Boolean.TRUE.equals(r.opt("actualNativeInterpretedIndependentBehaviorEstablished")))throw new SecurityException("Native computation and generated package qualification distinction changed.");
                JSONArray aggregate=r.getJSONArray("independentFrozenObjectiveEvaluation");if(aggregate.length()!=held.length())throw new SecurityException("Independent native and package comparison identities changed.");
                for(int i=0;i<held.length();i++){JSONObject nativeRow=held.getJSONObject(i),packageRow=aggregate.getJSONObject(i);
                    for(String key:new String[]{"input","expected","actual","matched","sourceSpan","sourceSha256","executionReceipt"})if(!ControlCognitiveTasks.requestSha256(new JSONObject().put("value",nativeRow.get(key))).equals(ControlCognitiveTasks.requestSha256(new JSONObject().put("value",packageRow.get(key)))))throw new SecurityException("Exact independently assessed native computation outcome changed in later package comparison.");
                }
            }
            JSONArray inherited=body.optJSONArray("actualInheritedOriginalSourceContentPins"),capsuleInherited=portable.getJSONObject("body").optJSONArray("originalSourceContentPins");
            if(inherited!=null){if(capsuleInherited==null||!inherited.toString().equals(capsuleInherited.toString()))throw new SecurityException("Original acquired source content lineage changed.");for(int i=0;i<inherited.length();i++)if(independent.getString("sourceSha256").equals(inherited.getString(i)))throw new SecurityException("Previous acquired source cannot supply independent current outcome.");}
            JSONObject expansion=stages.getJSONObject(0).optJSONObject("actualIndependentObservedInterfaceExpansion");
            if(expansion!=null||body.has("actualIndependentObservedInterfaceExpansionDigest")){
                JSONObject observed=expansion==null?null:expansion.optJSONObject("body");JSONArray witnesses=observed==null?null:observed.optJSONArray("actualIndependentRowWitnesses");
                if(observed==null||witnesses==null||witnesses.length()!=held.length()||!NexusLibraryProtocol.sha(expansion.optString("digest"))||!expansion.getString("digest").equals(body.optString("actualIndependentObservedInterfaceExpansionDigest"))||!"asterion.control.independently-observed-skill-interface/1".equals(observed.opt("schema"))||!body.getString("originalSourceSystemDigest").equals(observed.optString("actualFrozenProgramDigest"))||!body.getString("actualIndependentOutcomeReceiptDigest").equals(observed.optString("actualIndependentComparisonDigest"))||!independent.getString("sourceRoot").equals(observed.optString("actualOriginalIndependentSourceId"))||!independent.getString("sourceSha256").equals(observed.optString("actualOriginalIndependentSourceSha256"))||!independent.getString("scopeDigest").equals(observed.optString("actualOriginalIndependentSourceScopeDigest"))||!Boolean.TRUE.equals(observed.opt("actualObservedInterfaceExpanded"))||!Boolean.FALSE.equals(observed.opt("heldLabelsUsedToConstructProgram"))||!Boolean.FALSE.equals(observed.opt("historicalHeldValuesRetained"))||!Boolean.FALSE.equals(observed.opt("externalEffectsAuthorized")))throw new SecurityException("Independent post-freeze observed source role contract changed.");
                for(int i=0;i<witnesses.length();i++){JSONObject witness=witnesses.getJSONObject(i);if(!NexusLibraryProtocol.sha(witness.optString("actualIndependentInputDigest"))||!NexusLibraryProtocol.sha(witness.optString("actualIndependentOutputDigest"))||!NexusLibraryProtocol.sha(witness.optString("actualOriginalNativeReceiptDigest"))||!witness.getJSONArray("originalSourceSpan").toString().equals(held.getJSONObject(i).getJSONArray("sourceSpan").toString()))throw new SecurityException("Independent observed role witness changed.");}
            }
            Set<String> fitInputs=new HashSet<>(),heldInputs=new HashSet<>();JSONArray fit=r.getJSONArray("objectiveExamples");
            for(int i=0;i<fit.length();i++)fitInputs.add(ControlCognitiveTasks.requestSha256(new JSONObject().put("input",fit.getJSONObject(i).get("input"))));
            for(int i=0;i<held.length();i++){JSONObject h=held.getJSONObject(i);String input=ControlCognitiveTasks.requestSha256(new JSONObject().put("input",h.get("input")));if(fitInputs.contains(input)||!heldInputs.add(input)||!Boolean.TRUE.equals(h.opt("matched"))||!independent.getString("sourceSha256").equals(h.opt("sourceSha256"))||!ControlCognitiveTasks.requestSha256(new JSONObject().put("value",h.get("actual"))).equals(ControlCognitiveTasks.requestSha256(new JSONObject().put("value",h.get("expected")))))throw new SecurityException("Original independently authored source system evaluation changed.");}
            r.put("hostOriginalCompetenceSourcesRevalidated",true);return true;
        }
        return false;
    }
    static JSONArray wholeProjectOriginalPins(JSONObject scope)throws Exception{
        JSONArray pins=new JSONArray();Set<String> seen=new HashSet<>();JSONArray repos=scope.getJSONArray("reviewedSourceRepositoryDocuments");
        for(int i=0;i<repos.length();i++)addPortablePin(pins,seen,repos.getJSONObject(i),"construction");
        JSONObject docs=scope.getJSONObject("reviewedDocuments"),repo=docs.optJSONObject("originalRepository");
        if(repo!=null)addPortablePin(pins,seen,repo,"construction");JSONObject independent=docs.optJSONObject("independentEvaluationDocument");
        if(independent!=null)addPortablePin(pins,seen,independent,"independent-assessment");
        for(String key:new String[]{"reviewedServiceContractDocument","reviewedDataContractDocument"}){JSONObject doc=docs.optJSONObject(key);if(doc!=null)addPortablePin(pins,seen,doc,"source-operator");}
        JSONArray services=docs.optJSONArray("reviewedServiceContractDocuments");for(int i=0;services!=null&&i<services.length();i++)addPortablePin(pins,seen,services.getJSONObject(i),"source-operator");
        return pins;
    }
    /** Only actual distinct owner-reviewed Work routes may expose a portable
     * source-computation component. Do not imply whole-project completion. */
    static boolean attachWholeProject(JSONObject result,JSONObject scope,JSONArray pins,JSONObject retained)throws Exception{
        JSONArray routes=result.optJSONArray("nativeEngineeringRouteResults");if(routes==null)return false;
        JSONArray candidates=new JSONArray();Set<String> seen=new HashSet<>();
        for(int i=0;i<routes.length();i++){JSONObject route=routes.getJSONObject(i),nested=route.optJSONObject("result");if(nested==null||!result.getString("sourceRoot").equals(nested.optString("sourceRoot"))||!scope.getString("objective").equals(nested.optString("originalObjective")))continue;
            if(verify(nested,pins,scope.getJSONObject("reviewedDocuments").optJSONObject("independentEvaluationDocument"),retained)){
                if(!nativeQualifiedState(nested)||!Boolean.FALSE.equals(nested.opt("externalEffectsAuthorized"))||!Boolean.FALSE.equals(nested.opt("productionActivationAuthorized")))throw new SecurityException("Unexpected source-system component qualification authority.");
                JSONObject capsule=nested.getJSONObject("portableNativeSystemSkill"),qualification=nested.getJSONObject("portableNativeSystemSkillQualification");if(!seen.add(capsule.getString("digest")))continue;
                candidates.put(new JSONObject().put("routeIndex",i).put("route",route.getString("route")).put("capsuleDigest",capsule.getString("digest")).put("qualificationDigest",qualification.getString("digest")).put("actualNativeSourceResultPin",ControlCognitiveTasks.requestSha256(nested)).put("componentOnly",true).put("wholeOriginalGoalQualified",false).put("actualGeneratedPackageExecutionEstablished",false).put("externalEffectsAuthorized",false));
            }}
        if(candidates.length()==0)return false;
        result.put("hostOriginalCompetenceSourcesRevalidated",true).put("hostIndependentlyQualifiedSourceComputationRoutes",candidates);return true;
    }
    static JSONArray wholeProjectCandidates(JSONObject full,JSONObject result){
        JSONArray selected=new JSONArray(),rows=result.optJSONArray("hostIndependentlyQualifiedSourceComputationRoutes"),routes=result.optJSONArray("nativeEngineeringRouteResults");
        if(rows==null||routes==null||!Boolean.TRUE.equals(full.opt("hostOriginalCompetenceSourcesRevalidated"))||!Boolean.TRUE.equals(full.opt("complete"))||!Boolean.FALSE.equals(full.opt("externalEffectsAuthorized"))||!"asterion.control.whole-project-original-goal/1".equals(result.opt("schema")))return selected;
        try{Set<String> known=new HashSet<>();for(int i=0;i<rows.length();i++){JSONObject row=rows.getJSONObject(i),route=routes.getJSONObject(row.getInt("routeIndex")),r=route.getJSONObject("result");JSONObject cap=r.getJSONObject("portableNativeSystemSkill"),q=r.getJSONObject("portableNativeSystemSkillQualification");
            if(!Boolean.TRUE.equals(row.opt("componentOnly"))||!Boolean.FALSE.equals(row.opt("wholeOriginalGoalQualified"))||!Boolean.FALSE.equals(row.opt("externalEffectsAuthorized"))||!row.getString("route").equals(route.getString("route"))||!row.getString("actualNativeSourceResultPin").equals(ControlCognitiveTasks.requestSha256(r))||!row.getString("capsuleDigest").equals(cap.getString("digest"))||!row.getString("qualificationDigest").equals(q.getString("digest"))||!known.add(cap.getString("digest"))||!Boolean.TRUE.equals(r.opt("hostOriginalCompetenceSourcesRevalidated")))return new JSONArray();selected.put(new JSONObject().put("origin",row).put("result",r).put("capsule",cap));}}
        catch(Exception changed){return new JSONArray();}
        return selected;
    }
}
