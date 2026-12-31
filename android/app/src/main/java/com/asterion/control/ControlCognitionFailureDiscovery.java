package com.asterion.control;

import android.content.Context;
import org.json.*;
import java.util.LinkedHashSet;
import java.nio.charset.StandardCharsets;

/** Review an actual retained ordinary failure and its original correction.
 * Never infer a user correction from unrelated conversation, fabricate a
 * failure, re-run an external action, or persist the selected message bodies. */
final class ControlCognitionFailureDiscovery {
    private static final String CAPTURE="cognition.integration.self_evolution.capture_failure";
    private static final String DISCOVER="cognition.integration.self_evolution.discover_failure";
    private ControlCognitionFailureDiscovery(){}
    private static String sha(String s)throws Exception{return NexusLibraryProtocol.hash(s.getBytes(StandardCharsets.UTF_8));}
    private static String pin(JSONObject x)throws Exception{return ControlCognitiveTasks.requestSha256(x);}
    /** Process-local exact replay evidence only: no message text or historic
     * context is cached. Reuse for the immediate source review/admission,
     * never as an authorization or as an independently supplied oracle. */
    private static final java.util.LinkedHashMap<String,JSONObject> replayBoundaries=new java.util.LinkedHashMap<>(8,0.75f,true);
    private static String replayKernelSourcePin(Context app){
        try{return ControlSelfSource.scope(app).getString("archiveIdentity");}catch(Exception unavailable){return "";}
    }
    private static synchronized void rememberBoundary(String failure,String source,JSONObject result)throws Exception{
        if(source.isBlank()||!"isolated-original-cognition-failure-replay-completed".equals(result.opt("state")))return;
        JSONObject evidence=result.optJSONObject("actualReplayBoundaryEvidence");if(evidence==null)return;JSONObject b=evidence.getJSONObject("body");
        if(!NexusLibraryProtocol.sha(evidence.optString("digest"))||!"asterion.control.actual-isolated-replay-boundary-evidence/1".equals(b.opt("schema"))||
            !failure.equals(b.opt("originalFailureDigest"))||!source.equals(b.opt("exactReplayKernelSourcePin"))||!Boolean.FALSE.equals(b.opt("rawOriginalOrReplayTextRetained"))||
            !Boolean.FALSE.equals(b.opt("externalEffectsAuthorized")))throw new SecurityException("Exact actual isolated replay boundary changed.");
        replayBoundaries.put(failure+":"+source,new JSONObject(evidence.toString()));
        while(replayBoundaries.size()>8)replayBoundaries.remove(replayBoundaries.keySet().iterator().next());
    }
    private static synchronized JSONObject boundary(String failure,String source)throws Exception{
        JSONObject value=source.isBlank()?null:replayBoundaries.get(failure+":"+source);return value==null?null:new JSONObject(value.toString());
    }
    private static AssistantConversation.Message at(AssistantConversation c,String id,String role)throws Exception{
        for(AssistantConversation.Message m:c.messages)if(id.equals(m.id)&&role.equals(m.role))return m;
        throw new SecurityException("Select the exact retained original conversation message.");
    }
    static JSONObject capture(Context app,ControlCognitiveTasks tasks,String project,String conversation,JSONObject selection,
                              ControlNativeCognition.Kernel call)throws Exception{
        if(project.isBlank()||conversation.isBlank())throw new SecurityException("Exact original failure project and conversation required.");
        AssistantConversation chat=ControlAssistantMemory.loadConversation(app,conversation);
        if(!project.equals(chat.project))throw new SecurityException("Original conversation project changed.");
        AssistantConversation.Message request=at(chat,selection.getString("originalRequestId"),"user");
        AssistantConversation.Message reply=at(chat,selection.getString("actualReplyId"),"assistant");
        int a=chat.messages.indexOf(request),b=chat.messages.indexOf(reply);
        if(a<0||b!=a+1||java.util.Set.of("running","cancelled","interrupted").contains(reply.state))
            throw new SecurityException("Select the actual settled reply to the original request, not an interrupted operation.");
        String correctionId=selection.optString("selectedCorrectionId",""),correction="";
        if(!correctionId.isEmpty()){
            AssistantConversation.Message m=at(chat,correctionId,"user");
            if(chat.messages.indexOf(m)<=b)throw new SecurityException("The selected correction must be after the actual reply.");
            correction=m.text;
        }
        JSONArray prefix=new JSONArray();
        String prefixId=selection.optString("selectedReplayPrefixStartId","");
        if(!prefixId.isEmpty()){
            AssistantConversation.Message first=at(chat,prefixId,"user");int start=chat.messages.indexOf(first);
            if(start<0||start>a||(a-start)%2!=0)throw new SecurityException("Select an exact prior conversation prefix.");
            long prefixBytes=0,available=ProjectSourceText.availableHeap();
            for(int i=start;i<a;i+=2){
                AssistantConversation.Message u=chat.messages.get(i),r=chat.messages.get(i+1);
                if(!"user".equals(u.role)||!"assistant".equals(r.role)||!"completed".equals(r.state))
                    throw new SecurityException("Original replay prefix includes an unavailable or unsettled turn.");
                prefixBytes=Math.addExact(prefixBytes,Math.addExact(u.text.getBytes(StandardCharsets.UTF_8).length,768L));
                if(Math.addExact(Math.multiplyExact(prefixBytes,6L),65536L)>available)throw new ProjectSourceText.ResourceLimit("original selected replay prefix exceeds current physical transport memory");
                prefix.put(new JSONObject().put("originalRequestId",u.id).put("actualReplyId",r.id)
                    .put("text",u.text).put("textSha256",sha(u.text)).put("originalReplySha256",sha(r.text)));
            }
        }
        JSONObject body=new JSONObject().put("schema","asterion.control.retained-cognition-failure-observation/1")
            .put("project",project).put("conversation",conversation).put("originalRequestId",request.id).put("actualReplyId",reply.id)
            .put("originalObjective",request.text).put("actualDeliveredText",reply.text==null?"":reply.text)
            .put("actualReplyState",reply.state).put("selectedReplayPrefixStartId",prefixId).put("selectedReplayPrefix",prefix)
            .put("selectedCorrectionId",correctionId).put("selectedOriginalCorrection",correction)
            .put("originalObjectiveSha256",sha(request.text)).put("actualDeliveredTextSha256",sha(reply.text==null?"":reply.text))
            .put("correctionSha256",sha(correction)).put("hostOriginalConversationRevalidated",true)
            .put("externalEffectsAuthorized",false).put("newRetentionAuthorityGranted",false);
        if("unresolved".equals(reply.state)&&correction.isBlank())body.put("actualObjectiveIncompletenessObserved",true);
        String workId=selection.optString("selectedWorkId",""),workPin=selection.optString("selectedWorkResultPin","");
        if(!workId.isEmpty()){
            if(!workPin.matches("[0-9a-f]{64}")||!tasks.reviewedResultCurrent(workId,workPin,project,conversation))
                throw new SecurityException("The selected actual Work result changed or is unavailable.");
            JSONObject task=tasks.task(workId),workResult=task.getJSONObject("result"),workRequest=task.getJSONObject("request");
            if(!pin(workResult).equals(workPin))throw new SecurityException("Original selected Work receipt changed.");
            // A selected Work result may relate to this original request
            // without having been invoked by this chat reply. Distinguish both.
            body.put("actualWorkTaskId",workId).put("actualWorkResultPin",workPin)
                .put("actualWorkOperation",workRequest.optString("operation"))
                .put("actualWorkRequestSha256",pin(workRequest))
                .put("actualWorkState",workResult.optString("state"))
                .put("actualWorkObjectiveComplete",workResult.optBoolean("objectiveComplete"))
                .put("workLinkedFromOriginalReply",workId.equals(reply.nativeTaskId));
        }else if(!java.util.Set.of("failed","unresolved").contains(reply.state)&&correction.isBlank()){
            throw new SecurityException("Select the original user correction, an unresolved original turn, or an exact settled Work failure; a completed reply alone is not proof of failure.");
        }
        long bodyBytes=body.toString().getBytes(StandardCharsets.UTF_8).length;
        ProjectSourceText.admitWholeSource(bodyBytes);
        long memory=Math.max(128L<<20,Math.addExact(Math.multiplyExact(bodyBytes,12L),1L<<20));
        return call.call(new JSONObject().put("operation",CAPTURE).put("failureBody",body).put("grant",new JSONObject().put("memoryBytes",memory)));
    }
    private record Repositories(JSONArray rows,JSONArray scopes,JSONArray roots,long bytes){}
    private static Repositories repositories(ControlCognitiveStore store,String project,JSONArray selected)throws Exception{
        JSONArray rows=new JSONArray(),scopes=new JSONArray(),roots=new JSONArray();LinkedHashSet<String> seen=new LinkedHashSet<>();
        long bytes=0,available=ProjectSourceText.availableHeap();
        for(int i=0;i<selected.length();i++){
            JSONObject scope=ControlDocumentObjectiveWork.scope(store,selected.getJSONObject(i),project);
            String root=scope.getString("sourceRoot");if(!seen.add(root))throw new SecurityException("Duplicate original cognition source.");
            JSONObject doc=store.sourceSnapshot(root);String text=doc.getString("text");
            if(!scope.getString("sourceSha256").equals(sha(text))||!scope.getString("sourceRevision").equals(doc.optString("revision")))
                throw new SecurityException("Original cognition source bytes changed.");
            bytes=Math.addExact(bytes,Math.addExact(text.getBytes(StandardCharsets.UTF_8).length,1024L));
            ProjectSourceText.admitWholeSource(bytes,available);
            JSONObject parsed=new JSONObject(text),snapshot=parsed.optJSONObject("snapshot");
            if(snapshot==null)snapshot=parsed;
            if(snapshot.optJSONArray("files")==null)throw new SecurityException("Select an exact retained native repository source snapshot.");
            rows.put(new JSONObject().put("sourceRoot",root).put("snapshot",snapshot));scopes.put(scope);roots.put(root);
        }
        return new Repositories(rows,scopes,roots,bytes);
    }
    /** Additional failures are explicitly selected retained conversation scopes.
     * Each must be revalidated and isolated replayed through the existing pure
     * boundary route. No additional conversation is selected automatically. */
    private static JSONArray normalizedAdditionalSelections(JSONObject selection)throws Exception{
        JSONArray rows=selection.optJSONArray("selectedAdditionalFailureScopes"),out=new JSONArray();if(rows==null)return out;
        for(int i=0;i<rows.length();i++){
            JSONObject row=rows.getJSONObject(i),input=row.getJSONObject("selection"),scope=new JSONObject()
                .put("originalRequestId",input.getString("originalRequestId")).put("actualReplyId",input.getString("actualReplyId"))
                .put("selectedCorrectionId",input.optString("selectedCorrectionId",""))
                .put("selectedReplayPrefixStartId",input.optString("selectedReplayPrefixStartId",""))
                .put("selectedWorkId",input.optString("selectedWorkId","")).put("selectedWorkResultPin",input.optString("selectedWorkResultPin",""));
            out.put(new JSONObject().put("conversation",row.getString("conversation")).put("reviewedFailureDigest",row.getString("reviewedFailureDigest")).put("selection",scope));
        }
        return out;
    }
    private static JSONArray additionalFailures(Context app,ControlCognitiveTasks tasks,String project,String primaryConversation,
                                                JSONObject selection,String replaySource,boolean replayMissing,
                                                ControlNativeCognition.Kernel call)throws Exception{
        JSONArray selected=selection.optJSONArray("selectedAdditionalFailureScopes"),result=new JSONArray();
        if(selected==null)return result;long originalBytes=0,available=ProjectSourceText.availableHeap();
        LinkedHashSet<String> seen=new LinkedHashSet<>();seen.add(primaryConversation);
        for(int i=0;i<selected.length();i++){
            JSONObject row=selected.getJSONObject(i),scope=row.getJSONObject("selection");
            String conversation=row.getString("conversation"),expected=row.getString("reviewedFailureDigest");
            if(!seen.add(conversation)||scope.has("selectedAdditionalFailureScopes")||!NexusLibraryProtocol.sha(expected))
                throw new SecurityException("Select separate exact original failure conversations.");
            JSONObject f=capture(app,tasks,project,conversation,scope,call);
            if(!expected.equals(f.getString("digest")))throw new SecurityException("Selected additional original failure changed.");
            JSONObject evidence=boundary(expected,replaySource);
            if(evidence==null&&replayMissing){
                JSONObject cursor=null;String last="";
                do{
                    JSONObject r=replay(app,tasks,project,conversation,scope,expected,cursor,call);
                    if(!"suspended".equals(r.optString("state")))break;
                    cursor=r.optJSONObject("replayCheckpoint");if(cursor==null||last.equals(cursor.optString("digest")))break;
                    last=cursor.optString("digest");
                }while(!Thread.currentThread().isInterrupted());
                evidence=boundary(expected,replaySource);
            }
            if(replayMissing&&evidence==null)throw new SecurityException("The selected additional original failure replay did not settle. Complete its existing replay before shared diagnosis.");
            JSONObject entry=new JSONObject().put("failureObservation",f);
            if(evidence!=null)entry.put("actualReplayBoundaryEvidence",evidence);
            originalBytes=Math.addExact(originalBytes,Math.addExact(entry.toString().getBytes(StandardCharsets.UTF_8).length,768L));
            ProjectSourceText.admitWholeSource(originalBytes,available);
            result.put(entry);
        }
        return result;
    }
    static JSONObject diagnose(Context app,ControlCognitiveTasks tasks,ControlCognitiveStore store,String project,String conversation,
                               JSONObject selection,String reviewedFailureDigest,JSONArray selectedSources,
                               ControlNativeCognition.Kernel call)throws Exception{
        JSONObject failure=capture(app,tasks,project,conversation,selection,call);
        if(!reviewedFailureDigest.equals(failure.getString("digest")))throw new SecurityException("Original selected cognition failure changed.");
        Repositories original=repositories(store,project,selectedSources);
        JSONObject built=null;long sourceBytes=original.bytes(),memory=192L<<20;
        if(selection.optBoolean("reviewActualControlBuiltSource")){
            built=ControlSelfSource.scope(app);
            String identity=built.getString("archiveIdentity");
            original.rows.put(new JSONObject().put("sourceRoot","actual-control-built:"+identity)
                .put("snapshot",ControlSelfSource.snapshot(app,identity,()->false)));
            sourceBytes=Math.addExact(sourceBytes,built.getLong("selectedPrimarySourceBytes"));memory=Math.max(memory,Math.multiplyExact(sourceBytes,12L));
        }
        String replaySource=built==null?replayKernelSourcePin(app):built.getString("archiveIdentity");JSONObject replay=boundary(reviewedFailureDigest,replaySource);
        JSONObject query=new JSONObject().put("operation",DISCOVER).put("failureObservation",failure)
            .put("reviewedSourceRepositories",original.rows).put("grant",new JSONObject().put("memoryBytes",memory).put("steps",12000000));
        if(replay!=null)query.put("actualReplayBoundaryEvidence",replay).put("actualReplayKernelSourcePin",replaySource).put("hostOriginalReplayScopeRevalidated",true);
        JSONObject unified=ControlUnifiedExperienceEvolution.current(store,project,conversation,failure,selection.optJSONObject("reviewedUnifiedExperienceGap"));
        if(unified!=null)query.put("actualUnifiedExperienceDeficiency",unified.getJSONObject("gapRecord")).put("hostOriginalUnifiedExperienceDeficiencyRevalidated",true);
        JSONArray additional=additionalFailures(app,tasks,project,conversation,selection,replaySource,true,call);
        if(additional.length()>0){if(replay==null)throw new SecurityException("Complete the primary selected original failure replay first.");query.put("additionalOriginalFailureObservations",additional).put("hostAllSelectedOriginalFailureScopesRevalidated",true);}
        long evidenceBytes=Math.addExact(failure.toString().getBytes(StandardCharsets.UTF_8).length,additional.toString().getBytes(StandardCharsets.UTF_8).length);
        if(replay!=null)evidenceBytes=Math.addExact(evidenceBytes,replay.toString().getBytes(StandardCharsets.UTF_8).length);
        if(unified!=null)evidenceBytes=Math.addExact(evidenceBytes,unified.toString().getBytes(StandardCharsets.UTF_8).length);
        long totalSourceBytes=Math.addExact(sourceBytes,evidenceBytes);
        memory=Math.max(memory,Math.addExact(64L<<20,Math.multiplyExact(totalSourceBytes,12L)));
        admitNativeMemory(app,memory);
        query.put("grant",new JSONObject().put("memoryBytes",memory).put("steps",Math.max(12000000L,Math.multiplyExact(totalSourceBytes,2L))));
        JSONObject result=call.call(query);
        JSONObject current=capture(app,tasks,project,conversation,selection,call);
        Repositories now=repositories(store,project,selectedSources);
        if(unified!=null){JSONObject nowGap=ControlUnifiedExperienceEvolution.current(store,project,conversation,current,unified.getJSONObject("review"));if(!pin(unified).equals(pin(nowGap)))throw new SecurityException("Original typed experience deficiency changed.");result.put("actualUnifiedExperienceDeficiencyReview",unified.getJSONObject("review"));}
        JSONArray additionalNow=additionalFailures(app,tasks,project,conversation,selection,replaySource,false,call);
        if(additional.length()!=additionalNow.length())throw new SecurityException("Selected original failure scope changed.");
        for(int i=0;i<additional.length();i++)if(!additional.getJSONObject(i).getJSONObject("failureObservation").getString("digest").equals(additionalNow.getJSONObject(i).getJSONObject("failureObservation").getString("digest")))throw new SecurityException("Selected additional original failure changed.");
        if(!reviewedFailureDigest.equals(current.getString("digest"))||!original.scopes.toString().equals(now.scopes.toString())
            ||!Boolean.FALSE.equals(result.opt("externalEffectsAuthorized"))||replay!=null&&!replaySource.equals(replayKernelSourcePin(app)))
            throw new SecurityException("Exact original failure, replay or affected source review changed.");
        if(built!=null){
            if(!pin(built).equals(pin(ControlSelfSource.scope(app))))throw new SecurityException("Actual Control built source changed.");
            result.put("actualControlBuiltSourceScope",built);
        }
        JSONArray work=new JSONArray();if(!selection.optString("selectedWorkId","").isEmpty())work.put(selection.getString("selectedWorkId"));
        for(int i=0;i<additional.length();i++){String related=additional.getJSONObject(i).getJSONObject("failureObservation").getJSONObject("body").optString("actualWorkTaskId","");if(!related.isEmpty())work.put(related);}
        return result.put("sourceDependencies",original.roots).put("hostEvidenceTaskDependencies",work)
            .put("hostOriginalFailureAndSourceRevalidated",true).put("productionKernelActivationAuthorized",false);
    }
    static JSONObject reviewBuiltRepair(Context app,ControlCognitiveTasks tasks,ControlCognitiveStore store,String project,String conversation,
                                       JSONObject selection,String reviewedFailureDigest,JSONArray selectedSources,String agendaDigest,
                                       String selectedRepairDigest,boolean authoredEvidence,ControlNativeCognition.Kernel call)throws Exception{
        if(!selection.optBoolean("reviewActualControlBuiltSource"))throw new SecurityException("Select actual installed Control source before preparing its repair.");
        JSONObject agenda=diagnose(app,tasks,store,project,conversation,selection,reviewedFailureDigest,selectedSources,call);
        if(!agendaDigest.equals(agenda.getString("digest")))throw new SecurityException("Original source diagnosis changed.");
        String root="actual-control-built:"+agenda.getJSONObject("actualControlBuiltSourceScope").getString("archiveIdentity");
        JSONArray candidates=agenda.getJSONObject("body").getJSONArray("candidateCrossComponentRepairObjectives");
        for(int i=0;i<candidates.length();i++){
            JSONObject row=candidates.getJSONObject(i);
            if(root.equals(row.optString("sourceRoot"))&&selectedRepairDigest.equals(row.optString("repairProposalDigest"))){
                // Prepare the existing exact built-source Work review only.
                // Its independent native source engine locates original
                // declarations and authored behavior; no source is changed here.
                JSONObject normalizedSelection=new JSONObject().put("originalRequestId",selection.getString("originalRequestId"))
                    .put("actualReplyId",selection.getString("actualReplyId"))
                    .put("selectedCorrectionId",selection.optString("selectedCorrectionId",""))
                    .put("selectedReplayPrefixStartId",selection.optString("selectedReplayPrefixStartId",""))
                    .put("selectedWorkId",selection.optString("selectedWorkId",""))
                    .put("selectedWorkResultPin",selection.optString("selectedWorkResultPin",""))
                    .put("reviewActualControlBuiltSource",true);
                if(selection.optJSONArray("selectedAdditionalFailureScopes")!=null)normalizedSelection.put("selectedAdditionalFailureScopes",normalizedAdditionalSelections(selection));
                Repositories selected=repositories(store,project,selectedSources);
                JSONArray componentWitnesses=new JSONArray(),components=row.getJSONArray("candidateAffectedNativeComponents");
                // The native diagnostic located these actual declarations
                // and source call paths; carry the witnessed locations into
                // construction, not just a generic textual repair request.
                long witnessBytes=0,witnessAvailable=ProjectSourceText.availableHeap();
                for(int j=0;j<components.length();j++){
                    JSONObject componentRow=components.getJSONObject(j),component=componentRow.getJSONObject("component");
                    if(!root.equals(component.getString("sourceRoot"))||!NexusLibraryProtocol.sha(component.getString("originalFileSha256"))||!NexusLibraryProtocol.sha(component.getString("declarationDigest")))throw new SecurityException("Original failure component source identity changed.");
                    JSONObject witness=new JSONObject().put("originalFilePath",component.getString("originalFilePath")).put("originalFileSha256",component.getString("originalFileSha256")).put("originalSymbol",component.getString("originalSymbol")).put("declarationDigest",component.getString("declarationDigest")).put("rank",componentRow.getLong("rank")).put("actualRuntimeDefectEstablished",false);
                    witnessBytes=Math.addExact(witnessBytes,Math.addExact(witness.toString().getBytes(StandardCharsets.UTF_8).length,512L));
                    ProjectSourceText.admitWholeSource(witnessBytes,witnessAvailable);componentWitnesses.put(witness);
                }
                JSONObject basis=new JSONObject().put("schema","asterion.control.exact-retained-cognition-failure-repair-basis/1")
                    .put("project",project).put("conversation",conversation).put("selection",normalizedSelection)
                    .put("reviewedFailureDigest",reviewedFailureDigest).put("agendaDigest",agendaDigest)
                    .put("selectedRepairDigest",selectedRepairDigest).put("reviewedSourceScopes",selected.scopes)
                    .put("actualBuiltSourceScopePin",pin(agenda.getJSONObject("actualControlBuiltSourceScope")))
                    .put("repairObjectiveSha256",sha(row.getString("repairObjective"))).put("actualNativeFailureComponentWitnesses",componentWitnesses)
                    .put("repairFromOriginalAuthoredEvidence",authoredEvidence)
                    .put("originalMessageBodiesRetainedInBasis",false).put("externalEffectsAuthorized",false);
                if(row.has("actualUnifiedExperienceDeficiencyDigest")){
                    JSONObject gapReview=agenda.getJSONObject("actualUnifiedExperienceDeficiencyReview");
                    if(!row.getString("actualUnifiedExperienceDeficiencyDigest").equals(gapReview.getString("gapDigest")))throw new SecurityException("Original source repair typed deficiency changed.");
                    normalizedSelection.put("reviewedUnifiedExperienceGap",gapReview);
                    JSONObject originalGap=ControlUnifiedExperienceEvolution.current(store,project,conversation,capture(app,tasks,project,conversation,selection,call),gapReview);
                    basis.put("actualUnifiedExperienceDeficiencyReview",gapReview).put("originalUnifiedExperienceConstructionSourcePins",originalGap.getJSONArray("originalConstructionContentPins"))
                        .put("originalUnifiedExperienceSourceDependencies",originalGap.getJSONArray("sourceDependencies"));
                }
                if(row.has("crossDomainFailureConvergenceDigest")){
                    basis.put("crossDomainFailureConvergenceDigest",row.getString("crossDomainFailureConvergenceDigest"));
                    JSONArray witnesses=agenda.getJSONObject("body").getJSONArray("actualCrossDomainFailureConvergences"),used=new JSONArray();
                    for(int j=0;j<witnesses.length();j++){
                        JSONObject witness=witnesses.getJSONObject(j);if(!row.getString("crossDomainFailureConvergenceDigest").equals(witness.getString("digest")))continue;
                        JSONArray items=witness.getJSONObject("body").getJSONArray("actualIndependentFailureWitnesses");
                        for(int k=0;k<items.length();k++){JSONObject item=items.getJSONObject(k);used.put(new JSONObject()
                            .put("failureDigest",item.getString("failureDigest")).put("actualReplayBoundaryEvidenceDigest",item.getString("actualReplayBoundaryEvidenceDigest"))
                            .put("originalIndependentContentPins",item.getJSONArray("originalIndependentContentPins")));}
                    }
                    if(used.length()<2)throw new SecurityException("Exact original cross-domain failure convergence changed.");
                    basis.put("actualCrossDomainFailureWitnessPins",used);
                }
                JSONObject replay=agenda.getJSONObject("body").optJSONObject("actualIsolatedReplayBoundaryEvidence");
                if(replay!=null)basis.put("actualOriginalIsolatedReplayBoundaryEvidenceDigest",replay.getString("digest"))
                    .put("actualReplayKernelSourceArchiveIdentity",replay.getJSONObject("body").getString("exactReplayKernelSourcePin"));
                basis.put("basisDigest",pin(basis));
                JSONObject scope=ControlSelfSourceWork.review(app,row.getString("repairObjective"),authoredEvidence);
                scope.remove("reviewDigest");scope.put("failureBasis",basis);return scope.put("reviewDigest",pin(scope));
            }
        }
        throw new SecurityException("Select the exact current actual built-source repair proposal.");
    }
    /** Cheap per-quantum revocation and exact input identity revalidation.
     * Full original native source diagnosis is rerun only for initial review
     * and admission, not for each construction quantum. */
    static void revalidateFailureBasis(Context app,ControlCognitiveTasks tasks,ControlCognitiveStore store,JSONObject basis,String repairObjective,
                                       ControlNativeCognition.Kernel call)throws Exception{
        JSONObject unsigned=new JSONObject(basis.toString());String expected=unsigned.getString("basisDigest");unsigned.remove("basisDigest");
        if(!"asterion.control.exact-retained-cognition-failure-repair-basis/1".equals(basis.optString("schema"))
            ||!pin(unsigned).equals(expected)||!sha(repairObjective).equals(basis.getString("repairObjectiveSha256")))
            throw new SecurityException("Original source repair failure basis changed.");
        JSONObject failure=capture(app,tasks,basis.getString("project"),basis.getString("conversation"),basis.getJSONObject("selection"),call);
        if(!basis.getString("reviewedFailureDigest").equals(failure.getString("digest")))
            throw new SecurityException("Original retained failure or owner correction changed.");
        additionalFailures(app,tasks,basis.getString("project"),basis.getString("conversation"),basis.getJSONObject("selection"),replayKernelSourcePin(app),false,call);
        if(basis.has("actualUnifiedExperienceDeficiencyReview")){
            JSONObject actual=ControlUnifiedExperienceEvolution.current(store,basis.getString("project"),basis.getString("conversation"),failure,basis.getJSONObject("actualUnifiedExperienceDeficiencyReview"));
            if(!actual.getJSONArray("originalConstructionContentPins").toString().equals(basis.getJSONArray("originalUnifiedExperienceConstructionSourcePins").toString())||!actual.getJSONArray("sourceDependencies").toString().equals(basis.getJSONArray("originalUnifiedExperienceSourceDependencies").toString()))throw new SecurityException("Original typed experience construction scope changed.");
        }
        JSONArray scopes=basis.getJSONArray("reviewedSourceScopes");
        for(int i=0;i<scopes.length();i++)if(!ControlDocumentObjectiveWork.current(store,scopes.getJSONObject(i)))
            throw new SecurityException("Original selected source evidence was withdrawn.");
        if(!basis.getString("actualBuiltSourceScopePin").equals(pin(ControlSelfSource.scope(app)))||
            basis.has("actualReplayKernelSourceArchiveIdentity")&&!basis.getString("actualReplayKernelSourceArchiveIdentity").equals(replayKernelSourcePin(app)))
            throw new SecurityException("Original built Control source archive or actual replay source changed.");
    }
    private static void admitNativeMemory(Context app,long memory){
        android.app.ActivityManager manager=(android.app.ActivityManager)app.getSystemService(Context.ACTIVITY_SERVICE);
        if(manager!=null){android.app.ActivityManager.MemoryInfo physical=new android.app.ActivityManager.MemoryInfo();manager.getMemoryInfo(physical);
            if(memory>physical.availMem/3L)throw new ProjectSourceText.ResourceLimit("original cognition investigation requires "+memory+" native bytes under current device memory");}
    }
    static JSONObject replay(Context app,ControlCognitiveTasks tasks,String project,String conversation,
                             JSONObject selection,String reviewedFailureDigest,JSONObject checkpoint,ControlNativeCognition.Kernel call)throws Exception{
        JSONObject failure=capture(app,tasks,project,conversation,selection,call);
        if(!reviewedFailureDigest.equals(failure.getString("digest")))throw new SecurityException("Exact original failure replay scope changed.");
        String replaySource=replayKernelSourcePin(app);
        long transport=Math.addExact(failure.toString().getBytes(StandardCharsets.UTF_8).length,checkpoint==null?0L:checkpoint.toString().getBytes(StandardCharsets.UTF_8).length);
        boolean legacy=checkpoint!=null&&checkpoint.optJSONObject("body")!=null&&!checkpoint.getJSONObject("body").has("actualReplayInputProfile");
        long memory=legacy?128L<<20:Math.addExact(128L<<20,Math.multiplyExact(transport,8L));
        admitNativeMemory(app,memory);
        JSONObject q=new JSONObject().put("operation","cognition.integration.self_evolution.replay_failure").put("failureObservation",failure)
            .put("exactReplayKernelSourcePin",replaySource.isBlank()?JSONObject.NULL:replaySource)
            .put("grant",new JSONObject().put("memoryBytes",memory).put("work",20000L).put("transitions",8));
        if(checkpoint!=null)q.put("replayCheckpoint",checkpoint);
        JSONObject result=call.call(q);
        if(!reviewedFailureDigest.equals(capture(app,tasks,project,conversation,selection,call).getString("digest"))
            ||!Boolean.FALSE.equals(result.opt("externalEffectsAuthorized"))||!replaySource.equals(replayKernelSourcePin(app)))
            throw new SecurityException("Original failure replay changed before delivery.");
        rememberBoundary(reviewedFailureDigest,replaySource,result);
        return result.put("hostOriginalConversationRevalidated",true).put("newRetentionAuthorityGranted",false);
    }
}
