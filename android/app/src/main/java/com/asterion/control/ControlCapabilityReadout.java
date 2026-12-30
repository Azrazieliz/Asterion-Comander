package com.asterion.control;

import org.json.JSONArray;
import org.json.JSONObject;

/** Presentation of live host inventory; a returned task receipt is not a
 * successful evaluation, and loaded source is not general competence. */
final class ControlCapabilityReadout {
    private ControlCapabilityReadout(){}
    static JSONObject resolve(JSONObject owner,JSONObject result,ControlNativeCognition.Kernel invoke)throws Exception{
        JSONObject meaning=result.optJSONObject("meaning"),plan=result.optJSONObject("plan");
        if(!"awaiting-action".equals(result.opt("state"))||meaning==null||!"invoke".equals(meaning.opt("act"))||
            plan==null||!"catalog".equals(plan.opt("kind"))||!"capabilities".equals(plan.opt("resource")))
            throw new SecurityException("native_capability_plan_required");
        JSONObject inventory=invoke.call(new JSONObject().put("operation","control.capabilities.read")
            .put("project",owner.optString("project","General")).put("conversation_id",owner.getString("conversation_id")).put("localOnly",owner.getString("conversation_id").startsWith("elysium-screen:")));
        JSONObject snapshot=inventory.optJSONObject("operationalObservation"),nativeAnswer=null;
        if(snapshot!=null){String original=plan.optString("originalOperationalQuestion",owner.optString("text","What are my current capabilities?"));
            JSONObject query=new JSONObject().put("operation","cognition.operational_self.query").put("objective",original).put("snapshot",snapshot).put("grant",owner.optJSONObject("grant")==null?new JSONObject().put("memoryBytes",Math.max(1,owner.optLong("memory_bytes",128L<<20)/2)).put("work",20000):owner.getJSONObject("grant"));
            JSONObject sourceIntent=plan.optJSONObject("actualNativeSourceIntentEvidence"),intentBody=sourceIntent==null?null:sourceIntent.optJSONObject("body");
            // Carry the exact native scope selected on the original turn to
            // the read-only inventory consumer. Do not recover intent by
            // lexical co-occurrence or reclassify the owner as authorizing
            // a concrete action. Native independently reopens this receipt.
            if(intentBody!=null){JSONObject meaningIntent=meaning.optJSONObject("actualOriginalNativeSelfInquiryOperation");if(!"asterion.control.original-operational-self-inquiry-scope/1".equals(intentBody.opt("schema"))||meaningIntent==null||!sourceIntent.optString("digest").equals(meaningIntent.optString("digest"))||!meaning.optString("utteranceSource").equals(intentBody.optString("actualOriginalOwnerSource"))||!NexusLibraryProtocol.hash(original.getBytes(java.nio.charset.StandardCharsets.UTF_8)).equals(intentBody.optString("actualOriginalSourceSha256"))||!Boolean.FALSE.equals(intentBody.opt("externalEffectsAuthorized")))throw new SecurityException("exact_native_original_self_inquiry_scope_required");query.put("actualOriginalSelfInquiryScope",sourceIntent).put("originalOwnerSource",meaning.getString("utteranceSource"));}
            JSONObject currentScope=plan.optJSONObject("actualCurrentNativeScopeCapabilityObservation");if(currentScope!=null&&meaning.optString("utteranceSource").equals(plan.optString("actualOriginalOwnerSource"))&&meaning.optString("utteranceSource").equals(currentScope.optString("originalSource")))query.put("currentScopeCapabilityReport",currentScope).put("originalOwnerSource",meaning.getString("utteranceSource"));
            JSONObject boundary=plan.optJSONObject("actualCurrentOwnCapabilityBoundary");JSONObject boundaryBody=boundary==null?null:boundary.optJSONObject("body");if(boundaryBody!=null&&meaning.optString("utteranceSource").equals(plan.optString("actualOriginalOwnerSource"))&&meaning.optString("utteranceSource").equals(boundaryBody.optString("originalSource"))&&Boolean.FALSE.equals(boundaryBody.opt("externalEffectsAuthorized")))query.put("actualOwnCapabilityBoundary",boundary).put("originalOwnerSource",meaning.getString("utteranceSource"));
            JSONObject foreground=plan.optJSONObject("actualCurrentAuthenticatedForegroundOperationalContext");if(foreground!=null&&owner.getString("conversation_id").startsWith("elysium-screen:")&&meaning.optString("utteranceSource").equals(plan.optString("actualOriginalOwnerSource"))&&meaning.optString("utteranceSource").equals(foreground.optString("actualOriginalQuestionSource"))&&Boolean.FALSE.equals(foreground.opt("sensorCaptureAuthorized"))&&Boolean.FALSE.equals(foreground.opt("externalEffectsAuthorized")))query.put("currentForegroundOperationalContext",foreground).put("originalOwnerSource",meaning.getString("utteranceSource")).put("actualCurrentForegroundSourcePacketLease",foreground.get("actualSourcePacketLease")).put("actualCurrentForegroundSourcePacketGeneration",foreground.get("actualSourcePacketGeneration"));
            JSONObject candidate=invoke.call(query);
            // The native source graph, not a hardcoded subsystem list, can
            // request one further exact compiled handler dependency view.
            // Each candidate is checked against the actual local manifest;
            // this reads no arbitrary user file or external service.
            if("asterion.control.operational-self-answer/1".equals(candidate.opt("schema"))&&Boolean.FALSE.equals(candidate.opt("externalEffectsAuthorized"))){
                JSONArray missing=candidate.optJSONArray("actualOriginalRequestedHandlerSourceInspection"),sources=snapshot.optJSONArray("dispatchSources");
                JSONObject sourceIndex=snapshot.optJSONObject("sourceIndex"),grant=query.optJSONObject("grant");long bytesLeft=grant==null?0:grant.optLong("memoryBytes",0)/64;boolean added=false;
                if(missing!=null&&sources!=null&&sourceIndex!=null&&bytesLeft>0){java.util.HashSet<String> seen=new java.util.HashSet<>();for(int i=0;i<sources.length();i++){JSONObject source=sources.optJSONObject(i);if(source!=null)seen.add(source.optString("path"));}
                    for(int i=0;i<missing.length()&&bytesLeft>0;i++){JSONObject need=missing.optJSONObject(i);if(need==null||!Boolean.FALSE.equals(need.opt("externalEffectsAuthorized")))continue;String path=need.optString("actualCandidateBuiltSourcePath");if(!path.startsWith("native/control-intelligence/src/")||path.contains("..")||!seen.add(path))continue;
                        try{JSONObject page=invoke.call(new JSONObject().put("operation","architecture.sources").put("prefix",path).put("start",0).put("limit",1));JSONArray rows=page.optJSONArray("sources");JSONObject originalSource=rows==null?null:rows.optJSONObject(0);if(originalSource==null||!path.equals(originalSource.optString("path"))||!sourceIndex.optString("identity").equals(page.optString("identity")))continue;long size=originalSource.optLong("bytes",-1);if(size<0||size>bytesLeft)continue;
                            JSONObject source=invoke.call(new JSONObject().put("operation","architecture.source").put("path",path));if(!path.equals(source.optString("path"))||!sourceIndex.optString("identity").equals(source.optString("identity"))||!originalSource.optString("sha256").equals(source.optString("sha256"))||size!=source.optLong("bytes",-1))continue;sources.put(source);bytesLeft-=size;added=true;
                        }catch(Exception unavailable){/* exact built callee remains unavailable; native answer stays source-limited */}
                    }
                    if(added)candidate=invoke.call(query);
                }
            }
            if(!"asterion.control.operational-self-answer/1".equals(candidate.opt("schema"))||!"answered-from-observed-operational-evidence".equals(candidate.opt("state"))||!Boolean.FALSE.equals(candidate.opt("sensorCaptured"))||!Boolean.FALSE.equals(candidate.opt("externalEffectsAuthorized"))||!Boolean.FALSE.equals(candidate.opt("generalIntelligenceQualificationEstablished")))throw new SecurityException("exact_native_operational_answer_required");
            JSONObject resolution=candidate.optJSONObject("actualCurrentSelfQuestionResolution");if(intentBody!=null&&(resolution==null||!sourceIntent.optString("digest").equals(resolution.optString("actualOriginalSelfInquiryScopeDigest"))))throw new SecurityException("native_original_self_inquiry_scope_not_reopened");
            JSONObject model=candidate.getJSONObject("model");if(!snapshot.getString("scopeDigest").equals(model.optString("scopeDigest"))||!model.optString("snapshotDigest").matches("[a-f0-9]{64}"))throw new SecurityException("exact_operational_observation_scope_required");nativeAnswer=candidate;
            JSONObject context=result.optJSONObject("context"),discourse=context==null?null:context.optJSONObject("discourse");if(discourse!=null)discourse.put("lastOperationalSelfObservation",new JSONObject().put("sourceRoot",meaning.getString("utteranceSource")).put("snapshotDigest",model.getString("snapshotDigest")).put("observedAtMs",model.getLong("observedAtMs")));
        }
        String answer=nativeAnswer==null?render(inventory):nativeAnswer.getString("answer");
        if(answer==null)return result.put("state","unresolved").put("phase","blocked").put("blocked",true)
            .put("objectiveComplete",false).put("blockKind","invocation")
            .put("blocker",new JSONObject().put("kind","invocation").put("detail","Live capability inventory unavailable"));
        JSONObject resolution=nativeAnswer==null?null:nativeAnswer.optJSONObject("actualCurrentSelfQuestionResolution");
        boolean complete=resolution!=null&&Boolean.TRUE.equals(resolution.opt("actualWholeOriginalSelfQuestionEstablished"));
        boolean useful=resolution==null?!answer.isBlank():Boolean.TRUE.equals(resolution.opt("actualUsefulObservedOperationalEvidenceDelivered"));
        JSONObject outcome=result.optJSONObject("objectiveOutcome");if(outcome!=null)outcome.put("phase","done").put("processingState","answered").put("answerState",complete?"meaningful":useful?"partial":"none").put("fulfillmentState",complete?"complete":useful?"partial":"unresolved").put("objectiveComplete",complete).put("meaningfulAnswerDelivered",useful).put("answerSha256",NexusLibraryProtocol.hash(answer.getBytes(java.nio.charset.StandardCharsets.UTF_8))).put("actualOriginalProofSurfaceDeliveryVerified",false).put("effectState","none").put("verifiedExternalEffect",false).put("actualCurrentOperationalEvidenceResolution",resolution==null?JSONObject.NULL:resolution);
        return result.put("state","answered").put("phase","done").put("blocked",false)
            .put("blockKind",JSONObject.NULL).put("objectiveComplete",complete)
             .put("answers",new JSONObject().put("status","capability-inventory").put("observedAtMs",inventory.getLong("observedAtMs"))
                .put("localWorkCapabilities",inventory.optJSONArray("localWorkCapabilities")==null?new JSONArray():inventory.getJSONArray("localWorkCapabilities"))
                .put("independentlyQualified",false).put("actualWholeOperationalQuestionEstablished",complete).put("actualUsefulOperationalEvidenceDelivered",useful).put("externalEffectsAuthorized",false).put("operationalSelfEvidence",nativeAnswer==null?JSONObject.NULL:nativeAnswer)).put("answer",answer);
    }
    static String render(JSONObject inventory){
        if(inventory==null||!"asterion.control.capability-inventory/1".equals(inventory.opt("schema"))||
            !(inventory.opt("runtimeLoaded") instanceof Boolean)||!(inventory.opt("observedAtMs") instanceof Number)||
            !Boolean.FALSE.equals(inventory.opt("independentlyQualified"))||
            !Boolean.FALSE.equals(inventory.opt("externalEffectsAuthorized")))return null;
        JSONArray capabilities=inventory.optJSONArray("capabilities");
        if(capabilities==null||capabilities.length()==0)return null;
        boolean loaded=inventory.optBoolean("runtimeLoaded");
        StringBuilder available=new StringBuilder(),unavailable=new StringBuilder();
        for(int i=0;i<capabilities.length();i++){
            JSONObject row=capabilities.optJSONObject(i);
            if(row==null||!Boolean.FALSE.equals(row.opt("qualified")))return null;
            String title=row.optString("title"),status=row.optString("status");
            if(title.isBlank()||title.length()>160||title.contains("\n")||title.contains("\r"))return null;
            StringBuilder output="available".equals(status)?available:unavailable;
            if(!java.util.Set.of("available","source","not_acquired").contains(status))return null;
            output.append("\n• ").append(title);
            if("source".equals(status))output.append(" (native runtime not loaded)");
            else if("not_acquired".equals(status))output.append(" (not acquired)");
            int receipts=row.optInt("executed_task_receipts"),failed=row.optInt("failed_invocations");
            if(receipts<0||failed<0)return null;
            if(receipts>0||failed>0)output.append(" · ").append(receipts).append(" task returns, ")
                .append(failed).append(" failed invocations in this conversation");
        }
        StringBuilder text=new StringBuilder(loaded?"The phone-native runtime is loaded.":"The phone-native runtime is not loaded.");
        if(available.length()>0)text.append("\n\nAvailable mechanisms (not general qualification):").append(available);
        if(unavailable.length()>0)text.append("\n\nUnavailable or incomplete:").append(unavailable);
        JSONArray local=inventory.optJSONArray("localWorkCapabilities");
        if(local!=null&&local.length()>0){
            text.append("\n\nReviewed local engineering Work (exact repository snapshot required):");
            for(int i=0;i<local.length();i++){JSONObject capability=local.optJSONObject(i);if(capability==null||!Boolean.FALSE.equals(capability.opt("publicationAuthorized")))return null;
                text.append("\n• ").append(capability.optString("title")).append(" · ").append(capability.optString("id"));}
        }
        return text.append("\n\nAsterion's broad reasoning, language and voice competence must be established by independent evaluation. This inventory does not authorize actions.").toString();
    }
}
