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
    private record Sources(JSONArray inputs,JSONArray oracles,JSONArray sourceScopes,JSONArray workPins,JSONArray sourceRoots,
                           JSONArray constructionRoots,JSONArray constructionHashes,boolean constructionProvenanceComplete){}
    private static void addPin(LinkedHashSet<String> hashes,Object value){
        if(value instanceof String p&&p.matches("[a-f0-9]{64}"))hashes.add(p);
    }
    /** Exact source witnesses disclosed by a prior independent evaluation
     * become construction-exposed after its failures guide the revision.
     * Retain only source identity and content pins, never expected answers. */
    private static boolean priorWitness(Object node,LinkedHashSet<String> roots,LinkedHashSet<String> hashes,int depth)throws Exception{
        if(depth>10||roots.size()>2048||hashes.size()>4096)return false;
        if(node instanceof JSONArray list){
            if(list.length()==0||list.length()>256)return false;
            boolean found=true;for(int i=0;i<list.length();i++)found&=priorWitness(list.get(i),roots,hashes,depth+1);
            return found;
        }
        if(!(node instanceof JSONObject row))return false;
        boolean found=false;
        for(String key:new String[]{"sourceId","originalTaskId","originalDocumentSourceId"}){
            String id=row.optString(key,"");if(!id.isBlank()){roots.add(id);found=true;}
        }
        for(String key:new String[]{"sourceSha256","originalDocumentSha256","originalQuestionTextSha256","originalRecordSha256","originalFieldSha256","originalWorkResultPin"}){
            Object value=row.opt(key);if(value instanceof String h&&h.matches("[a-f0-9]{64}")){hashes.add(h);found=true;}
        }
        for(String key:new String[]{"source","originalOracleSource","sourceWitness","originalInputWitness","oracleSourceWitness","independentOriginalOracleWitness"}){
            Object nested=row.opt(key);if(nested instanceof JSONObject||nested instanceof JSONArray)found|=priorWitness(nested,roots,hashes,depth+1);
        }
        return found;
    }
    private static boolean priorAssessmentExposure(JSONObject assessment,LinkedHashSet<String> roots,LinkedHashSet<String> hashes)throws Exception{
        JSONObject suite=assessment.optJSONObject("actualIndependentWholeIntelligenceSuiteAssessment");if(suite==null)return true;
        JSONObject report=suite.getJSONObject("actualOriginalIndependentSuiteComparison").getJSONObject("report").getJSONObject("body");
        JSONArray all=report.getJSONArray("actualOriginalBehaviorComparisons");if(all.length()==0||all.length()>128)return false;
        boolean complete=true;
        for(int i=0;i<all.length();i++){
            JSONObject row=all.getJSONObject(i);String id=row.optString("caseId","");if(id.isBlank())complete=false;else roots.add(id);
            complete&=priorWitness(row.opt("originalInputWitness"),roots,hashes,0);
            complete&=priorWitness(row.opt("independentOriginalOracleWitness"),roots,hashes,0);
        }
        // Older reports may contain witnesses only for failed cases, never
        // assume that absence establishes fresh qualification.
        JSONArray failed=report.optJSONArray("nextSourceRevisionObjectives");
        for(int i=0;failed!=null&&i<failed.length();i++){
            JSONObject row=failed.getJSONObject(i);String id=row.optString("originalCaseId","");if(!id.isBlank())roots.add(id);
            priorWitness(row.opt("originalInputWitness"),roots,hashes,0);priorWitness(row.opt("independentOriginalOracleWitness"),roots,hashes,0);
        }
        JSONObject continuity=suite.optJSONObject("actualCrossVersionConversationContinuity");
        JSONArray cases=continuity==null?null:continuity.optJSONArray("actualCases");
        for(int i=0;cases!=null&&i<cases.length();i++){
            JSONObject row=cases.getJSONObject(i);String id=row.optString("caseId","");if(!id.isBlank())roots.add(id);
            priorWitness(row.opt("originalInputWitness"),roots,hashes,0);priorWitness(row.opt("independentOriginalOracleWitness"),roots,hashes,0);
        }
        return complete;
    }
    /** The candidate's construction lineage includes exact ordinary failure
     * context even when no document source dependency was created, plus
     * every predecessor candidate source image. A selected original
     * correction is never a fresh independent reference for its own repair. */
    private static boolean constructionBasis(Context app,ControlCognitiveTasks tasks,ControlCognitiveStore store,String id,String resultPin,
            String project,String conversation,LinkedHashSet<String> roots,LinkedHashSet<String> hashes,
            JSONArray works,LinkedHashSet<String> seen,ControlNativeCognition.Kernel call)throws Exception{
        if(!seen.add(id))return true;
        if(seen.size()>8)return false;
        if(!tasks.reviewedResultCurrent(id,resultPin,project,conversation))return false;
        JSONObject task=tasks.task(id),request=task.getJSONObject("request"),result=task.getJSONObject("result");
        if(!resultPin.equals(pin(result)))return false;
        roots.add(id);works.put(new JSONObject().put("taskId",id).put("resultPin",resultPin));
        JSONArray deps=request.optJSONArray("sourceDependencies");LinkedHashSet<String> documentRoots=new LinkedHashSet<>();
        if(deps!=null)for(int i=0;i<deps.length();i++){String root=deps.getString(i);roots.add(root);documentRoots.add(root);}
        JSONObject metadata=store.sourceMetadataFor(documentRoots);
        for(String root:documentRoots){JSONObject row=metadata.optJSONObject(root);if(row!=null)addPin(hashes,row.opt("sha256"));}
        JSONArray workDeps=request.optJSONArray("hostEvidenceTaskDependencies");
        if(workDeps!=null)for(int i=0;i<workDeps.length();i++)roots.add(workDeps.getString(i));
        boolean complete=true;
        JSONObject transaction=result.optJSONObject("selfSourceEvolutionTransaction");
        if(transaction!=null){
            JSONObject body=transaction.optJSONObject("body");JSONArray changes=body==null?null:body.optJSONArray("exactChangedFileTransaction");
            if(body==null||!transaction.optString("digest").equals(pin(body))||changes==null)complete=false;
            else for(int i=0;i<changes.length();i++){
                JSONObject change=changes.getJSONObject(i);
                // Include every changed preimage and successor source pin,
                // regardless of the path or which declaration was repaired.
                addPin(hashes,change.opt("beforeSha256"));addPin(hashes,change.opt("afterSha256"));
                if(!(change.has("beforeSource")&&change.isNull("beforeSource")&&change.has("beforeSha256")&&change.isNull("beforeSha256")&&!body.getJSONObject("originalBuiltSourcePins").has(change.getString("path")))&&!sha(change.optString("beforeSource")).equals(change.optString("beforeSha256"))||
                    !sha(change.optString("afterSource")).equals(change.optString("afterSha256")))complete=false;
            }
        }
        JSONObject self=request.optJSONObject("reviewedSelfSourceObjective");
        JSONObject failure=self==null?null:self.optJSONObject("failureBasis");
        if(failure!=null){
            String conv=failure.getString("conversation");JSONObject selection=failure.getJSONObject("selection");
            roots.add("conversation:"+conv+":"+selection.getString("originalRequestId"));
            String correction=selection.optString("selectedCorrectionId","");
            if(!correction.isEmpty())roots.add("conversation-correction:"+conv+":"+correction);
            String prefix=selection.optString("selectedReplayPrefixStartId","");
            if(!prefix.isEmpty())roots.add("conversation:"+conv+":"+prefix);
            String selectedWork=selection.optString("selectedWorkId","");
            if(!selectedWork.isEmpty()){
                roots.add(selectedWork);String selectedPin=selection.optString("selectedWorkResultPin","");
                if(tasks.reviewedResultCurrent(selectedWork,selectedPin,failure.getString("project"),conv))
                    works.put(new JSONObject().put("taskId",selectedWork).put("resultPin",selectedPin));
                else complete=false;
            }
            // Every selected additional original failure is construction
            // evidence. Exclude its actual message/Work/prefix bytes from
            // independent held behavior, including transitive source aliases.
            JSONArray additional=selection.optJSONArray("selectedAdditionalFailureScopes");
            if(additional!=null)for(int i=0;i<additional.length();i++){
                JSONObject row=additional.getJSONObject(i),selected=row.getJSONObject("selection");String other=row.getString("conversation");
                roots.add("conversation:"+other+":"+selected.getString("originalRequestId"));
                String edit=selected.optString("selectedCorrectionId","");if(!edit.isEmpty())roots.add("conversation-correction:"+other+":"+edit);
                String work=selected.optString("selectedWorkId",""),workPin=selected.optString("selectedWorkResultPin","");
                if(!work.isEmpty()){roots.add(work);if(tasks.reviewedResultCurrent(work,workPin,failure.getString("project"),other))
                    works.put(new JSONObject().put("taskId",work).put("resultPin",workPin));else complete=false;}
                try{JSONObject retained=ControlCognitionFailureDiscovery.capture(app,tasks,failure.getString("project"),other,selected,call),b=retained.getJSONObject("body");
                    if(!row.getString("reviewedFailureDigest").equals(retained.getString("digest")))complete=false;
                    else{addPin(hashes,b.opt("originalObjectiveSha256"));addPin(hashes,b.opt("actualDeliveredTextSha256"));addPin(hashes,b.opt("correctionSha256"));addPin(hashes,b.opt("actualWorkResultPin"));
                        JSONArray prior=b.optJSONArray("selectedReplayPrefix");if(prior!=null)for(int j=0;j<prior.length();j++){JSONObject turn=prior.getJSONObject(j);
                            roots.add("conversation:"+other+":"+turn.getString("originalRequestId"));addPin(hashes,turn.opt("textSha256"));addPin(hashes,turn.opt("originalReplySha256"));}
                    }
                }catch(InterruptedException stopped){throw stopped;}catch(Exception withdrawn){complete=false;}
            }
            JSONArray unifiedPins=failure.optJSONArray("originalUnifiedExperienceConstructionSourcePins"),unifiedRoots=failure.optJSONArray("originalUnifiedExperienceSourceDependencies");
            for(int i=0;unifiedPins!=null&&i<unifiedPins.length();i++)addPin(hashes,unifiedPins.opt(i));
            for(int i=0;unifiedRoots!=null&&i<unifiedRoots.length();i++)roots.add(unifiedRoots.getString(i));
            JSONArray originalSources=failure.optJSONArray("reviewedSourceScopes");
            if(originalSources!=null)for(int i=0;i<originalSources.length();i++){
                JSONObject source=originalSources.getJSONObject(i);roots.add(source.getString("sourceRoot"));addPin(hashes,source.opt("sourceSha256"));
            }
            try{
                JSONObject retained=ControlCognitionFailureDiscovery.capture(app,tasks,failure.getString("project"),conv,selection,call),b=retained.getJSONObject("body");
                if(!failure.getString("reviewedFailureDigest").equals(retained.getString("digest")))complete=false;
                else{
                    addPin(hashes,b.opt("originalObjectiveSha256"));addPin(hashes,b.opt("actualDeliveredTextSha256"));addPin(hashes,b.opt("correctionSha256"));
                    JSONArray prior=b.optJSONArray("selectedReplayPrefix");
                    if(prior!=null)for(int i=0;i<prior.length();i++){
                        JSONObject turn=prior.getJSONObject(i);roots.add("conversation:"+conv+":"+turn.getString("originalRequestId"));
                        addPin(hashes,turn.opt("textSha256"));addPin(hashes,turn.opt("originalReplySha256"));
                    }
                }
            }catch(InterruptedException stopped){throw stopped;}catch(Exception withdrawn){complete=false;}
        }
        JSONObject upgrade=self==null?null:self.optJSONObject("upgradeRevisionBasis");
        if(upgrade!=null){
            String prior=upgrade.getString("originalCandidateTaskId"),priorPin=upgrade.getString("originalCandidateResultPin");
            roots.add(prior);String assessment=upgrade.getString("assessmentTaskId"),assessmentPin=upgrade.getString("assessmentResultPin");roots.add(assessment);
            if(tasks.reviewedResultCurrent(assessment,assessmentPin,"Control","")){
                JSONObject evidence=tasks.task(assessment).getJSONObject("result");
                if(!pin(evidence).equals(assessmentPin))complete=false;
                else{
                    works.put(new JSONObject().put("taskId",assessment).put("resultPin",assessmentPin));
                    complete&=priorAssessmentExposure(evidence,roots,hashes);
                }
            }else complete=false;
            if(!constructionBasis(app,tasks,store,prior,priorPin,"Control","",roots,hashes,works,seen,call))complete=false;
        }
        return complete;
    }
    static JSONObject constructionScope(Context app,ControlCognitiveTasks tasks,ControlCognitiveStore store,String project,String conversation,
                                        String candidateTask,String candidatePin,ControlNativeCognition.Kernel call)throws Exception{
        LinkedHashSet<String> roots=new LinkedHashSet<>(),hashes=new LinkedHashSet<>();JSONArray works=new JSONArray();
        boolean complete=true;
        if(candidateTask!=null&&!candidateTask.isBlank()){
            if(!tasks.reviewedResultCurrent(candidateTask,candidatePin,project,conversation))throw new SecurityException("Original construction Work changed.");
            complete=constructionBasis(app,tasks,store,candidateTask,candidatePin,project,conversation,roots,hashes,works,new LinkedHashSet<>(),call);
        }
        return new JSONObject().put("sourceIds",new JSONArray(roots)).put("sourceSha256",new JSONArray(hashes))
            .put("workPins",works).put("complete",complete);
    }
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
        boolean constructionComplete=true;
        if(candidateTask!=null&&!candidateTask.isBlank()){
            if(!tasks.reviewedResultCurrent(candidateTask,candidatePin,project,conversation))throw new SecurityException("Original candidate construction Work changed.");
            constructionComplete=constructionBasis(app,tasks,store,candidateTask,candidatePin,project,conversation,constructionRoots,constructionHashes,
                works,new LinkedHashSet<>(),call);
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
                        JSONObject turn=new JSONObject().put("text",u.text);if("auto".equals(ref.optString("replayLanguageMode")))turn.put("language","auto");turns.put(turn);
                    }
                }
                JSONObject finalTurn=new JSONObject().put("text",question.text);if("auto".equals(ref.optString("replayLanguageMode")))finalTurn.put("language","auto");turns.put(finalTurn);
                String caseId="conversation:"+conversation+":"+question.id,sourceId=caseId;
                if(!seenInputs.add(caseId))throw new SecurityException("Duplicate original behavior case.");
                JSONObject basis=new JSONObject().put("project",project).put("conversation",conversation).put("questionId",question.id)
                    .put("answerId",answer.id).put("questionSha256",sha(question.text)).put("answerSha256",sha(answer.text==null?"":answer.text))
                    .put("selectedPrefixSha256",sha(turns.toString()));
                JSONObject originalCase=input(caseId,sourceId,"retained-original-conversation-input",pin(basis),new JSONObject().put("turns",turns),
                    question.text,new JSONObject().put("answer",answer.text==null?"":answer.text).put("state",answer.state));
                originalCase.getJSONObject("originalInputWitness").put("originalQuestionTextSha256",sha(question.text));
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
                String operation=request.getString("operation");
                JSONObject nativeRequest=switch(operation){
                    case ControlIndexedSystemInvention.OP -> ControlIndexedSystemInvention.assessmentInput(tasks,store,request);
                    case ControlWholeProjectGoal.OP -> ControlWholeProjectGoal.assessmentInput(store,request);
                    case ControlNaturalSourceProject.OP -> ControlNaturalSourceProject.assessmentInput(store,request);
                    default -> new JSONObject(request.toString());
                };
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
                if(!scope.getString("sourceSha256").equals(sha(text))||!seenOracles.add(root))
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
        return new Sources(inputs,oracles,scopes,works,roots,new JSONArray(constructionRoots),new JSONArray(constructionHashes),constructionComplete);
    }
    static JSONObject acquire(Context app,ControlCognitiveTasks tasks,ControlCognitiveStore store,String project,String conversation,
                              String objective,JSONArray inputRefs,JSONArray oracleRefs,String candidateTask,String candidatePin,
                              boolean independentAuthorshipReviewed,String scopeDigest,JSONArray reviewedBindings,ControlNativeCognition.Kernel call)throws Exception{
        if(!independentAuthorshipReviewed||objective.isBlank())throw new SecurityException("Review original independent expected behavior sources.");
        Sources before=collect(app,tasks,store,project,conversation,inputRefs,oracleRefs,candidateTask,candidatePin,call);
        JSONObject q=new JSONObject().put("operation",OP).put("objective",objective).put("observedOriginalInputs",before.inputs)
            .put("originalOracleEvidence",before.oracles).put("candidateConstructionSourceIds",before.constructionRoots)
            .put("candidateConstructionSourceSha256",before.constructionHashes).put("candidateConstructionProvenanceComplete",before.constructionProvenanceComplete)
            .put("independentOracleAuthorshipAndScopeReviewed",true);
        if(reviewedBindings!=null){
            if(scopeDigest==null||!scopeDigest.matches("[0-9a-f]{64}"))throw new SecurityException("Review exact original input and observable expected role mapping.");
            q.put("caseAcquisitionScopeDigest",scopeDigest).put("selectedOriginalBindingDigests",reviewedBindings);
        }
        long evidenceBytes=(long)before.inputs.toString().getBytes(StandardCharsets.UTF_8).length+
            before.oracles.toString().getBytes(StandardCharsets.UTF_8).length;
        long reservation=Math.max(192L<<20,Math.multiplyExact(Math.max(1L,evidenceBytes),12L));
        q.put("memory_bytes",reservation).put("grant",new JSONObject().put("memoryBytes",reservation/4).put("work",20000L));
        JSONObject result=call.call(q);
        Sources now=collect(app,tasks,store,project,conversation,inputRefs,oracleRefs,candidateTask,candidatePin,call);
        if(!before.inputs.toString().equals(now.inputs.toString())||!before.oracles.toString().equals(now.oracles.toString())||
            !before.sourceScopes.toString().equals(now.sourceScopes.toString())||!before.workPins.toString().equals(now.workPins.toString())||
            !before.constructionRoots.toString().equals(now.constructionRoots.toString())||!before.constructionHashes.toString().equals(now.constructionHashes.toString())||
            before.constructionProvenanceComplete!=now.constructionProvenanceComplete||!Boolean.FALSE.equals(result.opt("externalEffectsAuthorized")))
            throw new SecurityException("Original retained behavior or independent expected evidence changed.");
        LinkedHashSet<String> deps=new LinkedHashSet<>();for(int i=0;i<before.workPins.length();i++)deps.add(before.workPins.getJSONObject(i).getString("taskId"));
        return result.put("sourceDependencies",before.sourceRoots).put("hostEvidenceTaskDependencies",new JSONArray(deps))
            .put("originalEvidenceProjectionBytes",evidenceBytes)
            .put("actualOriginalInputAndOracleSourcesRevalidated",true).put("newRetentionAuthorityGranted",false);
    }
}
