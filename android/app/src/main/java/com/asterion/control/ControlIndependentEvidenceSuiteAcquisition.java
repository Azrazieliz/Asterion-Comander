package com.asterion.control;

import android.content.Context;
import org.json.*;
import java.util.LinkedHashSet;
import java.nio.charset.StandardCharsets;

/** Review actual original inputs and separately authored oracle records,
 * without asking the owner to author an artificial machine-readable suite.
 * Retained ordinary conversation replies and Work values are input/shape
 * evidence only; they cannot certify their own desired outcome. */
final class ControlIndependentEvidenceSuiteAcquisition {
    private static final String OP="cognition.integration.self_evolution.acquire_behavior_cases";
    private ControlIndependentEvidenceSuiteAcquisition(){}
    private static String pin(JSONObject x)throws Exception{return ControlCognitiveTasks.requestSha256(x);}
    private static String sha(String x)throws Exception{return NexusLibraryProtocol.hash(x.getBytes(StandardCharsets.UTF_8));}
    private record Sources(JSONArray inputs,JSONArray oracles,JSONArray sourceScopes,JSONArray workPins,JSONArray sourceRoots,JSONArray constructionRoots,JSONArray constructionHashes){}
    private static AssistantConversation.Message message(AssistantConversation chat,String id,String role)throws Exception{
        for(AssistantConversation.Message m:chat.messages)if(id.equals(m.id)&&role.equals(m.role))return m;
        throw new SecurityException("Select the exact original retained conversation message.");
    }
    private static JSONObject input(String id,String sourceId,String kind,String scope,JSONObject original,String objective,JSONObject actual)throws Exception{
        String raw=original.toString();JSONObject row=new JSONObject(original.toString());
        return row.put("caseId",id).put("originalCaseObjective",objective).put("originalInputBytes",raw)
            .put("originalInputWitness",new JSONObject().put("sourceId",sourceId).put("sourceKind",kind).put("sourceScopeDigest",scope)
                .put("sourceSha256",sha(raw)).put("hostOriginalEvidenceRevalidated",true))
            .put("actualPriorObservation",actual).put("externalEffectsAuthorized",false);
    }
    private static JSONObject oracle(String id,String kind,String scope,String original,String bound,String role)throws Exception{
        JSONObject row=new JSONObject().put("sourceId",id).put("sourceKind",kind).put("sourceScopeDigest",scope)
            .put("sourceSha256",sha(original)).put("originalText",original).put("originalSelected",true)
            .put("hostOriginalEvidenceRevalidated",true).put("independentAuthorshipReviewed",true)
            .put("providerReportedOnly",false).put("externalEffectsAuthorized",false);
        if(bound!=null&&!bound.isBlank())row.put("boundOriginalCaseId",bound);
        if(role!=null&&!role.isBlank())row.put("originalObservedRole",role);
        return row;
    }
    private static Object pointer(JSONObject value,String path)throws Exception{
        if(!path.startsWith("/")||path.length()>512)throw new SecurityException("Select exact original reference observation field.");
        Object at=value;
        for(String part:path.substring(1).split("/",-1)){
            String key=part.replace("~1","/").replace("~0","~");
            if(at instanceof JSONObject m)at=m.get(key);
            else if(at instanceof JSONArray a)at=a.get(Integer.parseInt(key));
            else throw new SecurityException("Original reference observation field unavailable.");
        }
        return at;
    }
    private static String jsonValue(Object value)throws Exception{
        // JSONObject's own encoding preserves the exact selected typed
        // scalar/record/array, including strings and numeric values.
        String wrapped=new JSONObject().put("v",value).toString();return wrapped.substring(5,wrapped.length()-1);
    }
    private static Sources collect(Context app,ControlCognitiveTasks tasks,ControlCognitiveStore store,String project,String conversation,
                                   JSONArray inputRefs,JSONArray oracleRefs,String candidateTask,String candidatePin,ControlNativeCognition.Kernel call)throws Exception{
        if(project.isBlank()||conversation.isBlank()||inputRefs.length()>32||oracleRefs.length()>32)
            throw new SecurityException("Exact bounded original behavior input and oracle selection required.");
        JSONArray inputs=new JSONArray(),oracles=new JSONArray(),scopes=new JSONArray(),works=new JSONArray(),roots=new JSONArray();
        LinkedHashSet<String> seenInputs=new LinkedHashSet<>(),seenOracles=new LinkedHashSet<>(),workInputIds=new LinkedHashSet<>(),constructionRoots=new LinkedHashSet<>(),constructionHashes=new LinkedHashSet<>();
        if(candidateTask!=null&&!candidateTask.isBlank()){
            if(!tasks.reviewedResultCurrent(candidateTask,candidatePin,project,conversation))throw new SecurityException("Original candidate construction Work changed.");
            JSONObject request=tasks.task(candidateTask).getJSONObject("request");
            JSONArray deps=request.optJSONArray("sourceDependencies");
            if(deps!=null)for(int i=0;i<deps.length();i++)constructionRoots.add(deps.getString(i));
            JSONObject metadata=store.sourceMetadataFor(constructionRoots);
            for(String root:constructionRoots){JSONObject row=metadata.optJSONObject(root);if(row!=null&&!row.optString("sha256").isEmpty())constructionHashes.add(row.getString("sha256"));}
            JSONArray workDeps=request.optJSONArray("hostEvidenceTaskDependencies");
            if(workDeps!=null)for(int i=0;i<workDeps.length();i++)constructionRoots.add(workDeps.getString(i));
            works.put(new JSONObject().put("taskId",candidateTask).put("resultPin",candidatePin));
        }
        AssistantConversation chat=null;
        for(int i=0;i<inputRefs.length();i++){
            JSONObject ref=inputRefs.getJSONObject(i);String kind=ref.getString("kind");
            if("conversation".equals(kind)){
                if(chat==null){chat=ControlAssistantMemory.loadConversation(app,conversation);if(!project.equals(chat.project))throw new SecurityException("Original conversation project changed.");}
                AssistantConversation.Message question=message(chat,ref.getString("originalRequestId"),"user"),answer=message(chat,ref.getString("actualReplyId"),"assistant");
                int a=chat.messages.indexOf(question),b=chat.messages.indexOf(answer);
                if(b!=a+1||java.util.Set.of("running","interrupted","cancelled").contains(answer.state))
                    throw new SecurityException("Select the actual settled reply to the original behavior input.");
                JSONArray turns=new JSONArray();String prefix=ref.optString("selectedReplayPrefixStartId","");
                if(!prefix.isEmpty()){
                    int start=chat.messages.indexOf(message(chat,prefix,"user"));
                    if(start<0||start>a||a-start>16||(a-start)%2!=0)throw new SecurityException("Select bounded actual original preceding user turns.");
                    for(int j=start;j<a;j+=2){
                        AssistantConversation.Message u=chat.messages.get(j),r=chat.messages.get(j+1);
                        if(!"user".equals(u.role)||!"assistant".equals(r.role)||!"completed".equals(r.state))
                            throw new SecurityException("Original conversation prefix includes an unavailable turn.");
                        turns.put(new JSONObject().put("text",u.text));
                    }
                }
                turns.put(new JSONObject().put("text",question.text));
                String caseId="conversation:"+conversation+":"+question.id,sourceId=caseId;
                if(!seenInputs.add(caseId))throw new SecurityException("Duplicate original behavior case.");
                JSONObject basis=new JSONObject().put("project",project).put("conversation",conversation).put("questionId",question.id)
                    .put("answerId",answer.id).put("questionSha256",sha(question.text)).put("answerSha256",sha(answer.text==null?"":answer.text))
                    .put("selectedPrefixSha256",sha(turns.toString()));
                JSONObject originalCase=input(caseId,sourceId,"retained-original-conversation-input",pin(basis),new JSONObject().put("turns",turns),
                    question.text,new JSONObject().put("answer",answer.text==null?"":answer.text).put("state",answer.state));
                inputs.put(originalCase);
                String correctionId=ref.optString("selectedCorrectionId","");
                if(!correctionId.isEmpty()){
                    AssistantConversation.Message correction=message(chat,correctionId,"user");
                    if(chat.messages.indexOf(correction)<=b)throw new SecurityException("Select an independently authored correction following the original reply.");
                    String id="conversation-correction:"+conversation+":"+correction.id;
                    if(!seenOracles.add(id))throw new SecurityException("Duplicate selected original correction.");
                    JSONObject origin=new JSONObject().put("project",project).put("conversation",conversation).put("messageId",correction.id).put("textSha256",sha(correction.text));
                    oracles.put(oracle(id,"owner-authored-original-correction",pin(origin),correction.text,caseId,null));
                    JSONObject failure=ControlCognitionFailureDiscovery.capture(app,tasks,project,conversation,ref,call);
                    originalCase.put("originalFailureObservationDigest",failure.getString("digest"));
                }
            }else if("work".equals(kind)){
                String id=ref.getString("taskId"),resultPin=ref.getString("resultPin");
                if(!tasks.reviewedResultCurrent(id,resultPin,project,conversation)||!workInputIds.add(id))
                    throw new SecurityException("Exact original observed Work input changed.");
                JSONObject task=tasks.task(id),request=task.getJSONObject("request"),result=task.getJSONObject("result");
                if(!pin(result).equals(resultPin))throw new SecurityException("Original observed Work result changed.");
                // Reopen actual existing native request; strip only volatile
                // execution bookkeeping. Unsupported/host-action operations
                // become underdetermined rather than being dispatched.
                JSONObject nativeRequest=new JSONObject(request.toString());
                for(String k:new String[]{"requestId","checkpoint","grant","memory_bytes","memoryBytes"})nativeRequest.remove(k);
                JSONObject original=new JSONObject().put("request",nativeRequest);
                JSONObject basis=new JSONObject().put("taskId",id).put("resultPin",resultPin).put("originalRequestPin",pin(request));
                String caseId="work:"+id+":"+resultPin;
                if(!seenInputs.add(caseId))throw new SecurityException("Duplicate original behavior input.");
                JSONObject observedInput=input(caseId,caseId,"retained-original-native-work-input",pin(basis),original,task.optString("objective","Original native Work"),result);
                observedInput.getJSONObject("originalInputWitness").put("originalTaskId",id).put("originalWorkResultPin",resultPin);
                inputs.put(observedInput);
                works.put(new JSONObject().put("taskId",id).put("resultPin",resultPin));
            }else if("document".equals(kind)){
                JSONObject scope=ControlDocumentObjectiveWork.scope(store,ref.getJSONObject("source"),project);
                String root=scope.getString("sourceRoot"),text=store.sourceSnapshot(root).getString("text");
                if(!scope.getString("sourceSha256").equals(sha(text))||text.length()>512*1024)throw new SecurityException("Choose a bounded exact original objective document.");
                String id="document-input:"+root;
                if(!seenInputs.add(id))throw new SecurityException("Duplicate original objective source.");
                JSONObject row=input(id,root,"original-objective-document",pin(scope),new JSONObject().put("originalObjectiveDocumentText",text),
                    scope.getString("alias"),new JSONObject().put("answer",""));
                row.getJSONObject("originalInputWitness").put("originalDocumentSha256",scope.getString("sourceSha256"));
                inputs.put(row);
                scopes.put(scope);roots.put(root);
            }else throw new SecurityException("Choose actual original conversation, native Work, or objective document input.");
        }
        for(int i=0;i<oracleRefs.length();i++){
            JSONObject ref=oracleRefs.getJSONObject(i);
            String kind=ref.getString("kind"),bound=ref.optString("boundOriginalCaseId","");
            if(!bound.isBlank()&&!seenInputs.contains(bound))throw new SecurityException("Original oracle binding references an unavailable original behavior input.");
            if("document".equals(kind)){
                JSONObject scope=ControlDocumentObjectiveWork.scope(store,ref.getJSONObject("source"),project);
                String root=scope.getString("sourceRoot"),text=store.sourceSnapshot(root).getString("text");
                if(!scope.getString("sourceSha256").equals(sha(text))||!seenOracles.add(root)||constructionRoots.contains(root)||constructionHashes.contains(sha(text)))
                    throw new SecurityException("Independent original authored reference document changed or overlaps candidate construction.");
                oracles.put(oracle(root,"original-authored-reference-document",pin(scope),text,bound,null));
                scopes.put(scope);roots.put(root);
            }else if("reference-work".equals(kind)){
                String id=ref.getString("taskId"),resultPin=ref.getString("resultPin"),path=ref.getString("originalPointer");
                if(workInputIds.contains(id)||id.equals(candidateTask)||constructionRoots.contains(id)||!tasks.reviewedResultCurrent(id,resultPin,project,conversation))
                    throw new SecurityException("A behavior candidate or identical input Work cannot author its own independent reference outcome.");
                JSONObject task=tasks.task(id),result=task.getJSONObject("result");
                if(!pin(result).equals(resultPin)||Boolean.TRUE.equals(result.opt("providerReportedOnly"))||
                    !Boolean.FALSE.equals(result.opt("externalEffectsAuthorized")))
                    throw new SecurityException("Original independent reference observation unavailable.");
                // Only actual independent observation receipt families,
                // not generic producer success/defect claims, can provide
                // independently measured reference Work values.
                String schema=result.optString("schema"),state=result.optString("state");
                boolean measured=("asterion.control.independent-project-observation-assessment/1".equals(schema)&&"completed-original-dataset-comparison".equals(state))
                    ||("asterion.control.frozen-skill-blind-measured-assessment/1".equals(schema)&&"completed-local-blind-experiment".equals(state))
                    ||("asterion.control.self-upgrade-worker-assessment/1".equals(schema)&&result.optBoolean("exactPairedWorkerReceiptRevalidated"));
                if(!measured)throw new SecurityException("Select actual independently measured original source evidence, not a producer claim.");
                Object selected=pointer(result,path);String raw=jsonValue(selected);
                JSONObject basis=new JSONObject().put("taskId",id).put("resultPin",resultPin).put("originalPointer",path);
                String sourceId="independent-reference:"+id+":"+pin(basis);
                if(!seenOracles.add(sourceId))throw new SecurityException("Duplicate original reference observation.");
                oracles.put(oracle(sourceId,"independent-original-measured-reference",pin(basis),raw,bound,path.substring(path.lastIndexOf('/')+1)));
                works.put(new JSONObject().put("taskId",id).put("resultPin",resultPin));
            }else throw new SecurityException("Select independently authored original document or a separate exact observed reference result.");
        }
        return new Sources(inputs,oracles,scopes,works,roots,new JSONArray(constructionRoots),new JSONArray(constructionHashes));
    }
    static JSONObject acquire(Context app,ControlCognitiveTasks tasks,ControlCognitiveStore store,String project,String conversation,
                              String objective,JSONArray inputRefs,JSONArray oracleRefs,String candidateTask,String candidatePin,
                              boolean independentAuthorshipReviewed,String scopeDigest,JSONArray reviewedBindings,ControlNativeCognition.Kernel call)throws Exception{
        if(!independentAuthorshipReviewed||objective.isBlank())throw new SecurityException("Review original independent expected behavior sources.");
        Sources before=collect(app,tasks,store,project,conversation,inputRefs,oracleRefs,candidateTask,candidatePin,call);
        JSONObject q=new JSONObject().put("operation",OP).put("objective",objective).put("observedOriginalInputs",before.inputs)
            .put("originalOracleEvidence",before.oracles).put("candidateConstructionSourceIds",before.constructionRoots)
            .put("candidateConstructionSourceSha256",before.constructionHashes).put("independentOracleAuthorshipAndScopeReviewed",true);
        if(reviewedBindings!=null){
            if(scopeDigest==null||!scopeDigest.matches("[0-9a-f]{64}"))throw new SecurityException("Review exact original input and observable expected role mapping.");
            q.put("caseAcquisitionScopeDigest",scopeDigest).put("selectedOriginalBindingDigests",reviewedBindings);
        }
        JSONObject result=call.call(q);
        Sources now=collect(app,tasks,store,project,conversation,inputRefs,oracleRefs,candidateTask,candidatePin,call);
        if(!before.inputs.toString().equals(now.inputs.toString())||!before.oracles.toString().equals(now.oracles.toString())||
            !before.sourceScopes.toString().equals(now.sourceScopes.toString())||!before.workPins.toString().equals(now.workPins.toString())
            ||!Boolean.FALSE.equals(result.opt("externalEffectsAuthorized")))
            throw new SecurityException("Original retained behavior or independent expected evidence changed.");
        LinkedHashSet<String> deps=new LinkedHashSet<>();for(int i=0;i<before.workPins.length();i++)deps.add(before.workPins.getJSONObject(i).getString("taskId"));
        return result.put("sourceDependencies",before.sourceRoots).put("hostEvidenceTaskDependencies",new JSONArray(deps))
            .put("actualOriginalInputAndOracleSourcesRevalidated",true).put("newRetentionAuthorityGranted",false);
    }
}
