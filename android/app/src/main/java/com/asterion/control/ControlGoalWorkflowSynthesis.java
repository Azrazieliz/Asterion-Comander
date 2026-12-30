package com.asterion.control;

import android.content.Context;
import org.json.*;
import java.util.LinkedHashSet;
import java.nio.charset.StandardCharsets;

/** Review-only composition of current retained native capabilities and
 * explicitly selected original source records. Compilation is pure, and
 * carries no authority to run an external connector or later reuse a source. */
final class ControlGoalWorkflowSynthesis {
    static final String NATIVE="cognition.integration.hybrid_workflow.discover_objective";
    private ControlGoalWorkflowSynthesis(){}
    private static String pin(JSONObject x)throws Exception{return ControlCognitiveTasks.requestSha256(x);}
    private static String sha(String x)throws Exception{return NexusLibraryProtocol.hash(x.getBytes(StandardCharsets.UTF_8));}
    private record Selected(JSONArray observations,JSONArray scopes,JSONArray sourceDependencies,JSONArray evidenceDependencies,JSONArray explanatoryDocuments){}
    private static void source(JSONArray observations,JSONArray scopes,String id,String kind,String scope,String name,String text,JSONArray pointers)throws Exception{
        scopes.put(new JSONObject().put("sourceId",id).put("sourceKind",kind).put("scopeDigest",scope)
            .put("name",name).put("description","Original selected source; availability of a typed reading must be established.")
            .put("ownerSelected",true).put("externalEffectsAuthorized",false));
        if(text==null||text.length()>512*1024)return;
        try{JSONTokener input=new JSONTokener(text);Object v=input.nextValue();if(!(v instanceof JSONObject)&&!(v instanceof JSONArray)||input.nextClean()!=0)return;}catch(JSONException notStructured){return;}
        JSONObject row=new JSONObject().put("sourceId",id).put("sourceKind",kind).put("sourceScopeDigest",scope)
            .put("sourceSha256",sha(text)).put("sourceJson",text).put("originalSourceSelected",true).put("externalEffectsAuthorized",false);
        if(pointers!=null)row.put("selectedPointers",pointers);
        observations.put(row);
    }
    /** Additional immutable revision proof for the ordinary-to-Work bridge.
     * Do not alter source envelopes of previously admitted unrelated Work. */
    private static void ordinaryDocumentRevisions(ControlCognitiveStore store,String project,Selected selection)throws Exception{
        LinkedHashSet<String> ids=new LinkedHashSet<>();
        for(int i=0;i<selection.observations.length();i++){JSONObject row=selection.observations.getJSONObject(i);if("reviewed-original-document".equals(row.opt("sourceKind")))ids.add(row.getString("sourceId"));}
        JSONObject metadata=store.sourceMetadataFor(ids);
        for(int i=0;i<selection.observations.length();i++){JSONObject row=selection.observations.getJSONObject(i);if(!"reviewed-original-document".equals(row.opt("sourceKind")))continue;
            JSONObject src=metadata.optJSONObject(row.getString("sourceId"));
            if(src==null||!project.equals(src.opt("project"))||!"project".equals(src.opt("kind"))||!src.optString("conversation_id","").isEmpty()||!row.getString("sourceSha256").equals(src.opt("sha256")))throw new SecurityException("Exact ordinary project document changed.");
            row.put("actualHostRevalidatedOriginalDocumentRevision",src.getString("revision"));
        }
    }
    private static String nativeCanonicalString(String input){
        String original=java.text.Normalizer.normalize(input,java.text.Normalizer.Form.NFC);
        StringBuilder out=new StringBuilder().append('"');
        for(int i=0;i<original.length();i++){char ch=original.charAt(i);switch(ch){
            case '"'->out.append("\\\"");case '\\'->out.append("\\\\");case '\b'->out.append("\\b");case '\f'->out.append("\\f");case '\n'->out.append("\\n");case '\r'->out.append("\\r");case '\t'->out.append("\\t");
            default->{if(ch<32)out.append(String.format(java.util.Locale.ROOT,"\\u%04x",(int)ch));else out.append(ch);}
        }}
        return out.append('"').toString();
    }
    private static String ordinaryDocumentScope(JSONObject row)throws Exception{
        String revision=row.optString("actualHostRevalidatedOriginalDocumentRevision");
        if(revision.isBlank()||!"reviewed-original-document".equals(row.opt("sourceKind")))return "";
        String[] parts={row.getString("sourceId"),revision,row.getString("sourceSha256"),row.getString("sourceKind")};
        java.util.StringJoiner joined=new java.util.StringJoiner(",","[","]");for(String part:parts)joined.add(nativeCanonicalString(part));
        String canonical=joined.toString();if(!StandardCharsets.UTF_8.newEncoder().canEncode(canonical))throw new SecurityException("Invalid original source identity encoding.");
        byte[] domain="control.goal-workflow.current-reviewed-source".getBytes(StandardCharsets.UTF_8),data=canonical.getBytes(StandardCharsets.UTF_8);
        java.security.MessageDigest hash=java.security.MessageDigest.getInstance("SHA-256");hash.update("ASTERION/request/v1\0".getBytes(StandardCharsets.UTF_8));
        hash.update(java.nio.ByteBuffer.allocate(8).order(java.nio.ByteOrder.LITTLE_ENDIAN).putLong(domain.length).array());hash.update(domain);
        hash.update(java.nio.ByteBuffer.allocate(8).order(java.nio.ByteOrder.LITTLE_ENDIAN).putLong(data.length).array());hash.update(data);
        StringBuilder hex=new StringBuilder(64);for(byte b:hash.digest())hex.append(String.format(java.util.Locale.ROOT,"%02x",b&255));return hex.toString();
    }
    private static void requireCurrentOutcomeSources(Selected selected)throws Exception{
        for(int i=0;i<selected.observations.length();i++)if(selected.observations.getJSONObject(i).optBoolean("originalSourceOperatorOnly"))
            throw new SecurityException("Historical compiler revision evidence is available as an original operator in Learn & solve, not as fresh current outcomes.");
    }
    private static Selected select(Context app,ControlCognitiveTasks ts,ControlCognitiveStore store,String project,String conversation,JSONArray refs,
                                   ControlNativeCognition.Kernel call,boolean replayContracts)throws Exception{
        if(refs.length()>16)throw new SecurityException("Select at most 16 exact original sources.");
        JSONArray observations=new JSONArray(),scopes=new JSONArray(),explanatoryDocuments=new JSONArray();
        LinkedHashSet<String> roots=new LinkedHashSet<>(),work=new LinkedHashSet<>(),seen=new LinkedHashSet<>();
        long extent=0;
        for(int i=0;i<refs.length();i++){
            JSONObject ref=refs.getJSONObject(i);
            String kind=ref.getString("kind");
            if("document".equals(kind)){
                JSONObject scope=ControlDocumentObjectiveWork.scope(store,ref.getJSONObject("source"),project);
                String id=scope.getString("sourceRoot");
                if(!seen.add(id))throw new SecurityException("Duplicate original source selection.");
                String text=store.sourceSnapshot(id).getString("text");
                if(!scope.getString("sourceSha256").equals(sha(text)))throw new SecurityException("Original source document changed.");
                int before=observations.length();
                source(observations,scopes,id,"reviewed-original-document",pin(scope),scope.getString("alias"),text,null);
                if(observations.length()==before&&text.length()<=512*1024&&explanatoryDocuments.length()<8)
                    explanatoryDocuments.put(new JSONObject().put("sourceId",id).put("sourceSha256",sha(text)).put("sourceScopeDigest",pin(scope))
                        .put("originalText",text).put("originalSourceSelected",true).put("externalEffectsAuthorized",false));
                roots.add(id);extent+=text.length();
            }else if("public-research-document".equals(kind)){
                String task=ref.getString("taskId"),resultPin=ref.getString("resultPin"),root=ref.getString("originalSourceRoot");
                if(!seen.add(root)||!ts.reviewedResultCurrent(task,resultPin,project,conversation))throw new SecurityException("Exact original public research document changed.");
                ControlWorkEvidence.Admission admission=ControlWorkEvidence.open(ts,store,project,conversation,task,resultPin);
                JSONObject attachment=reviewedPublicResearchAttachment(ts,admission.lease());if(attachment==null)throw new SecurityException("Original public research capture unavailable.");
                JSONObject study=attachment.getJSONObject("actualOriginalResearchStudy"),research=study.getJSONObject("researchResult");JSONArray rows=research.getJSONArray("sourceRows");JSONObject selected=null;
                for(int j=0;j<rows.length();j++){JSONObject candidate=rows.getJSONObject(j);if(root.equals(candidate.opt("sourceRoot"))){if(selected!=null)throw new SecurityException("Ambiguous original captured source.");selected=candidate;}}
                if(selected==null||!root.startsWith("crawler-source:")||!selected.getString("sourceSha256").equals(sha(selected.getString("sourceText"))))throw new SecurityException("Exact original public source text changed.");
                String text=selected.getString("sourceText"),receiptPin=selected.getString("receiptSha256"),contentPin=selected.getString("sourceRevision"),url=selected.getString("url");
                JSONArray receipts=study.getJSONArray("originalObservations");boolean matched=false;
                for(int j=0;j<receipts.length();j++){JSONObject receipt=receipts.getJSONObject(j),p=receipt.optJSONObject("payload");if(!receiptPin.equals(receipt.opt("payloadSha256"))||p==null||!sha(receipt.getString("payloadJson")).equals(receiptPin))continue;
                    if(Boolean.TRUE.equals(p.opt("ok"))&&text.equals(p.opt("text"))&&contentPin.equals(p.opt("content_sha256"))&&(url.equals(p.opt("source_url"))||url.equals(p.opt("original_url"))))matched=true;}
                if(!matched||!admission.lease().current()||text.length()>512*1024||explanatoryDocuments.length()>=8)throw new SecurityException("Exact public source receipt or original extent changed.");
                String scope=pin(new JSONObject().put("taskId",task).put("resultPin",resultPin).put("originalSourceRoot",root).put("captureReceiptPin",receiptPin).put("textPin",selected.getString("sourceSha256")));
                scopes.put(new JSONObject().put("sourceId",root).put("sourceKind","reviewed-original-public-research-document").put("scopeDigest",scope).put("name",url).put("description","Original selected captured public document; statements are attributed, not independently established truth.").put("ownerSelected",true).put("externalEffectsAuthorized",false));
                explanatoryDocuments.put(new JSONObject().put("sourceId",root).put("sourceSha256",selected.getString("sourceSha256")).put("sourceScopeDigest",scope)
                    .put("originalText",text).put("originalIndependentWitnessSha256s",new JSONArray().put(receiptPin).put(contentPin)).put("originalSourceSelected",true).put("externalEffectsAuthorized",false));
                work.add(task);extent+=text.length(); // immutable original public Work lease, not a fabricated project source ID
            }else if("contract".equals(kind)){
                String id=ref.getString("taskId"),resultPin=ref.getString("resultPin");
                if(!seen.add(id))throw new SecurityException("Duplicate original connector result.");
                JSONObject selected=ControlContractWork.currentEvidence(app,ts,store,project,id,resultPin,call);
                JSONObject original=selected.getJSONObject("contractQuery"),expected=selected.getJSONObject("expectedNativeResult");
                if(replayContracts&&!pin(call.call(original)).equals(pin(expected)))
                    throw new SecurityException("The selected connector result no longer reconstructs.");
                JSONObject definition=expected.getJSONObject("sourceBoundReadDefinition");
                JSONArray reads=original.getJSONArray("observations");
                JSONObject output=definition.getJSONObject("output");
                java.util.TreeMap<Integer,JSONArray> pointers=new java.util.TreeMap<>();
                if("observed-field-bundle".equals(output.optString("kind"))){
                    JSONArray fields=output.getJSONArray("fields");
                    for(int j=0;j<fields.length();j++){JSONObject f=fields.getJSONObject(j);pointers.computeIfAbsent(f.getInt("step"),n->new JSONArray()).put(f.getString("pointer"));}
                }else pointers.put(reads.length()-1,new JSONArray().put(output.getString("pointer")));
                for(var entry:pointers.entrySet()){
                    JSONObject receipt=reads.getJSONObject(entry.getKey()).getJSONObject("observation");
                    JSONObject payload=new JSONObject(receipt.getString("payloadJson"));
                    String text=payload.getString("responseText");
                    if(!payload.getString("responseSha256").equals(sha(text)))throw new SecurityException("Original connector response bytes changed.");
                    String bound=pin(new JSONObject().put("taskId",id).put("resultPin",resultPin)
                        .put("receipt",receipt.getString("payloadSha256")).put("pointers",entry.getValue()));
                    String role=definition.getJSONArray("steps").getJSONObject(entry.getKey()).getString("operationId");
                    if(entry.getKey()==reads.length()-1&&output.optString("pointer","/").isEmpty()&&output.has("fieldName"))role=output.getString("fieldName");
                    source(observations,scopes,"contract:"+id+":"+entry.getKey(),"reviewed-connector-observation",bound,role,text,entry.getValue());
                    extent+=text.length();
                }
                roots.add(selected.getString("sourceRoot"));JSONArray lineage=selected.getJSONArray("originalReadTasks");
                for(int j=0;j<lineage.length();j++)work.add(lineage.getJSONObject(j).getString("taskId"));
            }else if("typed-partner-outcome".equals(kind)){
                JSONObject projection=ControlTypedToolEvidence.select(app,project,conversation,ref,call);
                String id=projection.getString("sourceRoot"),scope=projection.getString("projectionDigest");
                if(!seen.add(id))throw new SecurityException("Duplicate original partner result.");
                String text=projection.getString("selectedProjectionJson");
                if(!projection.getString("selectedProjectionSha256").equals(sha(text)))
                    throw new SecurityException("Original selected partner result bytes changed.");
                JSONArray witnesses=projection.getJSONArray("selectedFieldWitnesses"),pointers=new JSONArray();
                for(int j=0;j<witnesses.length();j++)pointers.put(witnesses.getJSONObject(j).getString("originalPointer"));
                source(observations,scopes,id,"reviewed-partner-outcome-observation",scope,
                    projection.getString("package")+" / "+projection.getString("action"),text,pointers);
                observations.getJSONObject(observations.length()-1).put("providerReportedOnly",true)
                    .put("independentOutcomeEvidenceEstablished",false)
                    .put("originalProviderReceiptSha256",projection.getString("originalProviderReceiptSha256"));
                extent+=text.length();
            }else if(ControlOriginalRelationStudySources.KIND.equals(kind)){
                String id=ref.getString("taskId"),resultPin=ref.getString("resultPin"),pointer=ref.getString("originalPointer");
                if(!seen.add(id))throw new SecurityException("Choose one original relation projection per settled Work source.");
                JSONObject projection=ControlOriginalRelationStudySources.select(ts,project,conversation,id,resultPin,pointer);if(projection==null)throw new SecurityException("Original native relation observation no longer available.");
                String text=projection.getString("sourceJson"),root=projection.getString("sourceId"),scope=projection.getString("scopeDigest");int before=observations.length();
                source(observations,scopes,root,projection.getString("sourceKind"),scope,projection.getString("name"),text,null);
                if(observations.length()!=before+1)throw new SecurityException("Original native relation observation exceeds structured study extent.");
                observations.getJSONObject(observations.length()-1).put("actualNativeRelationWorkRevalidated",true).put("originalIndependentWitnessSha256s",projection.getJSONArray("originalIndependentWitnessSha256s")).put("originalRelationWorkResultPin",resultPin);
                work.add(id);extent+=text.length();
            }else if(ControlFailedCompetenceOperatorSource.KIND.equals(kind)){
                String id=ref.getString("taskId"),resultPin=ref.getString("resultPin");if(!seen.add(id))throw new SecurityException("Choose one original failed computation source per Work.");
                JSONObject original=ControlFailedCompetenceOperatorSource.select(ts,project,conversation,id,resultPin);String text=original.getString("sourceJson");int before=observations.length();
                source(observations,scopes,original.getString("sourceId"),original.getString("sourceKind"),original.getString("scopeDigest"),original.getString("name"),text,null);
                if(observations.length()!=before+1)throw new SecurityException("Original failed computation exceeds source abstraction extent.");
                observations.getJSONObject(observations.length()-1).put("originalSourceOperatorOnly",true).put("actualFailedCompetenceConstructionRevalidated",true)
                    .put("originalIndependentWitnessSha256s",original.getJSONArray("originalIndependentWitnessSha256s")).put("originalFailedCompetenceWorkResultPin",resultPin);
                JSONArray sourceRoots=original.getJSONArray("sourceDependencies"),sourceWorks=original.getJSONArray("hostEvidenceTaskDependencies");
                for(int j=0;j<sourceRoots.length();j++)roots.add(sourceRoots.getString(j));
                for(int j=0;j<sourceWorks.length();j++)work.add(sourceWorks.getString(j));
                extent+=text.length();
            }else if(ControlProjectCompilerContinuation.REVISION_STUDY_KIND.equals(kind)){
                String id=ref.getString("taskId"),resultPin=ref.getString("resultPin");if(!seen.add(id))throw new SecurityException("Choose one original revision evidence projection per settled Work source.");
                JSONObject revision=ControlProjectCompilerContinuation.revisionStudySource(app,ts,store,project,conversation,id,resultPin);
                String text=revision.getString("sourceJson");int before=observations.length();
                source(observations,scopes,revision.getString("sourceId"),revision.getString("sourceKind"),revision.getString("scopeDigest"),revision.getString("name"),text,null);
                if(observations.length()!=before+1)throw new SecurityException("Exact original compiler revision exceeds operator study extent.");
                observations.getJSONObject(observations.length()-1).put("originalSourceOperatorOnly",true).put("actualPairedCompilerRevisionEvidenceRevalidated",true)
                    .put("originalIndependentWitnessSha256s",revision.getJSONArray("originalIndependentWitnessSha256s")).put("originalRevisionWorkResultPin",resultPin);
                JSONArray revisionRoots=revision.getJSONArray("sourceDependencies"),revisionWorks=revision.getJSONArray("hostEvidenceTaskDependencies");
                for(int j=0;j<revisionRoots.length();j++)roots.add(revisionRoots.getString(j));
                for(int j=0;j<revisionWorks.length();j++)work.add(revisionWorks.getString(j));
                extent+=text.length();
            }else if("source-experience".equals(kind)){
                String id=ref.getString("taskId"),resultPin=ref.getString("resultPin");
                if(!seen.add(id)||!ts.reviewedResultCurrent(id,resultPin,project,conversation))throw new SecurityException("Select actual current source execution experience.");
                JSONObject task=ts.task(id),result=task.getJSONObject("result"),experience=result.getJSONObject("actualSourceExecutionExperience");
                if(!ControlProjectCompilerContinuation.OP.equals(task.getJSONObject("request").optString("operation"))||!pin(result).equals(resultPin)||!Boolean.TRUE.equals(result.opt("actualPairedWorkerReceiptSourceMatched"))||!result.getString("actualPairedWorkerReceiptSha256").equals(experience.opt("actualWorkerReceiptSha256"))||!"asterion.control.actual-source-execution-experience/1".equals(experience.opt("schema"))||!Boolean.FALSE.equals(experience.opt("candidateExpectedOutputsCopied"))||!Boolean.FALSE.equals(experience.opt("externalEffectsAuthorized"))||experience.getJSONArray("actualOriginalObservedRecords").length()==0)throw new SecurityException("Exact authenticated original execution outcome experience required.");
                JSONObject witnesses=experience.getJSONObject("originalIndependentSourceWitnesses");JSONArray sourceWitnessPins=new JSONArray();java.util.TreeSet<String> uniqueWitnesses=new java.util.TreeSet<>();
                for(var it=witnesses.keys();it.hasNext();){String root=it.next(),sha=witnesses.getString(root);JSONObject original=store.sourceSnapshot(root);if(original==null||!sha.equals(original.optString("sha256"))||!NexusLibraryProtocol.sha(sha))throw new SecurityException("Original independent execution experience source changed.");roots.add(root);uniqueWitnesses.add(sha);}
                for(String h:uniqueWitnesses)sourceWitnessPins.put(h);if(sourceWitnessPins.length()==0)throw new SecurityException("Exact original experience source witnesses required.");
                String text=new JSONObject().put("actualOriginalObservedRecords",experience.getJSONArray("actualOriginalObservedRecords")).toString(),scope=pin(new JSONObject().put("taskId",id).put("resultPin",resultPin).put("actualReceipt",experience.getString("actualWorkerReceiptSha256")).put("originalEvidence",witnesses));
                int previousObservationCount=observations.length();
                source(observations,scopes,"experience:"+id+":"+scope,"reviewed-actual-source-experience",scope,task.optString("objective","Actual original source execution experience"),text,new JSONArray().put("/actualOriginalObservedRecords"));
                if(observations.length()!=previousObservationCount+1)throw new SecurityException("Original source execution experience exceeds the structured study extent.");
                observations.getJSONObject(observations.length()-1).put("actualPairedWorkerExecutionEvidenceRevalidated",true).put("originalIndependentWitnessSha256s",sourceWitnessPins).put("originalExperienceWorkResultPin",resultPin).put("independentOutcomeEvidenceEstablished",true);work.add(id);extent+=text.length();
            }else if("laboratory-work".equals(kind)){
                String id=ref.getString("taskId"),resultPin=ref.getString("resultPin");
                if(!seen.add(id)||!ts.reviewedResultCurrent(id,resultPin,project,conversation))
                    throw new SecurityException("Select the exact current original laboratory result.");
                JSONObject r=ts.task(id).getJSONObject("result");
                if(!pin(r).equals(resultPin)||!Boolean.FALSE.equals(r.opt("externalEffectsAuthorized")))
                    throw new SecurityException("Original laboratory result changed.");
                String pointer=ref.getString("originalPointer");
                if(!pointer.startsWith("/")||pointer.length()>256)throw new SecurityException("Select the exact original laboratory evidence field.");
                // The user selected this precise result field, not the whole
                // Work payload or unrelated task metadata. Preserve its path
                // as provenance while exposing only the selected object.
                Object value=r;
                for(String part:pointer.substring(1).split("/",-1)){
                    String key=part.replace("~1","/").replace("~0","~");
                    if(value instanceof JSONObject m)value=m.get(key);
                    else if(value instanceof JSONArray a)value=a.get(Integer.parseInt(key));
                    else throw new SecurityException("Original laboratory field is absent.");
                }
                if(!(value instanceof JSONObject)&&!(value instanceof JSONArray))
                    throw new SecurityException("Choose a structured original laboratory observation or source program.");
                String text=new JSONObject().put("selectedEvidence",value).toString();
                String scope=pin(new JSONObject().put("taskId",id).put("resultPin",resultPin).put("originalPointer",pointer));
                source(observations,scopes,"lab:"+id+":"+scope,"reviewed-laboratory-observation",scope,
                    ts.task(id).optString("objective","Selected laboratory evidence"),text,new JSONArray().put("/selectedEvidence"));
                observations.getJSONObject(observations.length()-1).put("originalLaboratoryResultPin",resultPin)
                    .put("originalLaboratoryPointer",pointer).put("independentOutcomeEvidenceEstablished",false);
                work.add(id);extent+=text.length();
            }else if("repository-work".equals(kind)){
                String id=ref.getString("taskId"),resultPin=ref.getString("resultPin");
                if(!seen.add(id))throw new SecurityException("Duplicate selected repository evidence.");
                ControlWorkEvidence.Admission admission=ControlWorkEvidence.open(ts,store,project,conversation,id,resultPin);
                ControlWorkEvidence.Lease lease=admission.lease();
                if(!lease.current()||!ControlRepositoryAcquisition.retained(lease.request()))
                    throw new SecurityException("Exact retained repository Work evidence required.");
                JSONObject body=admission.evidence();
                String text=body.getString("text");
                if(!body.getString("sourceSha256").equals(sha(text)))throw new SecurityException("Original repository evidence projection changed.");
                source(observations,scopes,body.getString("sourceRoot"),"reviewed-repository-observation",pin(new JSONObject().put("taskId",id).put("resultPin",resultPin)),
                    ts.task(id).optString("objective","Selected repository observation"),text,null);
                work.add(id);extent+=text.length();
            }else throw new SecurityException("Unknown source selection. Use current original document, connector result or retained repository evidence.");
            if(extent>3*1024*1024)throw new SecurityException("Choose a smaller original evidence set.");
        }
        return new Selected(observations,scopes,new JSONArray(roots),new JSONArray(work),explanatoryDocuments);
    }
    /** Whole graph assessment uses actual current retained baseline plus
     * exact settled source-derived candidate Work. No arbitrary caller capsule,
     * no current task values embedded as defaults, no automatic activation. */
    static JSONObject qualifyWholeWorkflow(Context app,ControlCognitiveTasks ts,ControlCognitiveStore store,ControlNativeCognition cognition,
            String project,String conversation,String baselineName,String baselineDigest,JSONArray replacementRefs,JSONArray selectedSources,
            JSONArray assessmentSourceIds,String scopeDigest,String mappingDigest,JSONObject checkpoint,ControlNativeCognition.Kernel call)throws Exception{
        if(project.isBlank()||conversation.isBlank()||replacementRefs==null||replacementRefs.length()>16)
            throw new SecurityException("Exact original whole workflow baseline and source scope required.");
        // An explicitly empty replacement list means derive a pure source
        // repair from separately selected original construction/assessment
        // scopes. It does not activate a candidate or grant new source access.
        final boolean autonomous=replacementRefs.length()==0;
        JSONObject ctx=cognition.reviewedContext(project,conversation);
        JSONObject discourse=ctx==null?null:ctx.optJSONObject("discourse");
        JSONObject skills=discourse==null?null:discourse.optJSONObject("nativeComputationSkillCatalog");
        JSONObject baseline=skills==null?null:skills.optJSONObject(baselineName);
        if(baseline==null||!baselineDigest.equals(baseline.optString("digest")))
            throw new SecurityException("Original retained native workflow changed.");
        JSONArray replacements=new JSONArray(),baselineStages=baseline.getJSONObject("body").getJSONArray("stages");
        LinkedHashSet<String> work=new LinkedHashSet<>(),stageIds=new LinkedHashSet<>();
        for(int i=0;i<replacementRefs.length();i++){
            JSONObject ref=replacementRefs.getJSONObject(i);
            String stage=ref.getString("baselineStageId"),taskId=ref.getString("candidateTaskId"),resultPin=ref.getString("candidateResultPin");
            if(!stageIds.add(stage)||!ts.reviewedResultCurrent(taskId,resultPin,project,conversation))
                throw new SecurityException("Exact selected original source candidate changed.");
            JSONObject outcome=ts.task(taskId).getJSONObject("result");
            if(!pin(outcome).equals(resultPin)||!Boolean.FALSE.equals(outcome.opt("externalEffectsAuthorized")))
                throw new SecurityException("Original source candidate Work receipt changed.");
            JSONObject nested=outcome.optJSONObject("nativeContinuationResult");if(nested!=null)outcome=nested;
            JSONObject cap=null;
            if("acquired-source-derived-workflow-competence".equals(outcome.optString("state"))&&Boolean.TRUE.equals(outcome.opt("sourceDisjointEvaluationPassed")))
                cap=outcome.optJSONObject("capsule");
            else if("revised-native-mechanism-differential-improvement-established".equals(outcome.optString("state"))
                &&Boolean.TRUE.equals(outcome.opt("actualDifferentialImprovementEstablished"))){
                JSONObject revised=outcome.optJSONObject("revisedCandidate");if(revised!=null)cap=revised.optJSONObject("capsule");
            }
            if(cap==null)throw new SecurityException("Select actual independently evaluated source-derived candidate Work.");
            JSONObject oldStage=null,newStage=null;JSONArray candidateStages=cap.getJSONObject("body").getJSONArray("stages");
            String candidateStage=ref.getString("candidateStageId");
            for(int j=0;j<baselineStages.length();j++)if(stage.equals(baselineStages.getJSONObject(j).optString("id")))oldStage=baselineStages.getJSONObject(j);
            for(int j=0;j<candidateStages.length();j++)if(candidateStage.equals(candidateStages.getJSONObject(j).optString("id")))newStage=candidateStages.getJSONObject(j);
            if(oldStage==null||newStage==null)throw new SecurityException("Exact original or revised native source stage missing.");
            replacements.put(new JSONObject().put("baselineStageId",stage).put("baselineCapsuleDigest",baselineDigest)
                .put("baselineProgramDigest",oldStage.getString("programDigest")).put("candidateCapsule",cap)
                .put("candidateCapsuleDigest",cap.getString("digest")).put("candidateStageId",candidateStage)
                .put("candidateProgramDigest",newStage.getString("programDigest")));
            work.add(taskId);
        }
        for(int i=0;i<selectedSources.length();i++){
            JSONObject ref=selectedSources.getJSONObject(i);
            if(work.contains(ref.optString("taskId")))throw new SecurityException("A candidate Work result cannot independently assess its own whole workflow quality.");
        }
        Selected sources=select(app,ts,store,project,conversation,selectedSources,call,true);
        JSONObject q=new JSONObject().put("operation","cognition.integration.self_evolution.qualify_workflow")
            .put("baselineCapsule",baseline).put("reviewedReplacements",replacements)
            .put("sourceObservations",sources.observations).put("sourceScopes",sources.scopes).put("wholeWorkflowAssessmentSourceIds",assessmentSourceIds)
            .put("grant",new JSONObject().put("memoryBytes",192L<<20).put("steps",12000L).put("work",12000L));
        if(autonomous){
            if(assessmentSourceIds==null||assessmentSourceIds.length()==0)throw new SecurityException("Select genuinely independent whole-workflow assessment sources.");
            LinkedHashSet<String> held=new LinkedHashSet<>();
            for(int i=0;i<assessmentSourceIds.length();i++)if(!held.add(assessmentSourceIds.getString(i)))throw new SecurityException("Duplicate original assessment source.");
            LinkedHashSet<String> fit=new LinkedHashSet<>(),selected=new LinkedHashSet<>();
            for(int i=0;i<sources.observations.length();i++){
                JSONObject row=sources.observations.getJSONObject(i);
                String id=row.getString("sourceId");selected.add(id);
                if(!held.contains(id)&&!row.optBoolean("originalSourceOperatorOnly")&&!row.optBoolean("providerReportedOnly"))fit.add(id);
            }
            if(fit.isEmpty()||!selected.containsAll(held))throw new SecurityException("Select separate original workflow construction and independent assessment observations.");
            q.put("autonomousWorkflowEvolution",true).put("wholeWorkflowConstructionSourceIds",new JSONArray(fit));
            // Reopen already owner-retained project competence only. These
            // value-free prior diagnostic profiles rank source hypotheses;
            // no donor is invoked and no additional original source read is
            // authorized by the presence of a profile.
            JSONObject priorCatalog=ControlProjectCompetence.catalog(ts,store,project,
                baseline.getJSONObject("body").optString("originalObjective",baselineName),16,2L<<20,call);
            JSONArray causalProfiles=new JSONArray(),descriptors=priorCatalog.getJSONArray("descriptors"),capsulePins=priorCatalog.getJSONArray("capsulePins");
            for(int i=0;i<descriptors.length();i++){
                JSONObject descriptor=descriptors.getJSONObject(i),identity=descriptor.optJSONObject("sourceWorkIdentity"),profile=descriptor.optJSONObject("actualValueFreeWorkflowCausalDiagnosisProfile");
                if(identity==null||profile==null||!Boolean.TRUE.equals(descriptor.opt("causalDiagnosisProfileSearchPriorOnly"))||!Boolean.TRUE.equals(descriptor.opt("currentProjectScoped")))continue;
                JSONObject body=profile.optJSONObject("body");if(body==null||!pin(body).equals(profile.optString("digest")))continue;
                JSONObject actualPin=null;
                for(int j=0;j<capsulePins.length();j++){JSONObject p=capsulePins.getJSONObject(j);if(identity.optString("artifactDigest").equals(p.optString("artifactDigest"))&&identity.optString("originResultPin").equals(p.optString("originResultPin"))&&identity.optString("recordPin").equals(p.optString("recordPin"))){actualPin=p;break;}}
                if(actualPin==null)continue;
                causalProfiles.put(new JSONObject().put("artifactDigest",identity.getString("artifactDigest"))
                    .put("originResultPin",identity.getString("originResultPin")).put("currentProjectArtifactPin",actualPin).put("profile",profile));
            }
            q.put("actualHostReviewedCausalDiagnosisProfiles",causalProfiles).put("actualHostCausalDiagnosisProfilesRevalidated",true);
        }
        if(scopeDigest!=null&&!scopeDigest.isBlank()){
            if(mappingDigest==null||!scopeDigest.matches("[0-9a-f]{64}")||!mappingDigest.matches("[0-9a-f]{64}"))
                throw new SecurityException("Exact original full-workflow assessment mapping review required.");
            q.put("wholeWorkflowScopeDigest",scopeDigest).put("selectedWholeWorkflowMappingDigest",mappingDigest);
        }
        if(checkpoint!=null){
            JSONObject cursor=checkpoint.optJSONObject("body");
            boolean autoCursor=cursor!=null&&"asterion.control.autonomous-workflow-evolution-cursor/1".equals(cursor.optString("schema"));
            if(autoCursor!=autonomous)throw new SecurityException("Autonomous source derivation and reviewed replacement cursors cannot be interchanged.");
            q.put(autonomous?"autonomousWorkflowCheckpoint":"wholeWorkflowCheckpoint",checkpoint);
        }
        JSONObject result=call.call(q);
        Selected now=select(app,ts,store,project,conversation,selectedSources,call,false);
        JSONObject current=cognition.reviewedContext(project,conversation),d=current==null?null:current.optJSONObject("discourse");
        JSONObject catalog=d==null?null:d.optJSONObject("nativeComputationSkillCatalog");
        JSONObject currentBaseline=catalog==null?null:catalog.optJSONObject(baselineName);
        if(currentBaseline==null||!pin(currentBaseline).equals(pin(baseline))||
            !sources.observations.toString().equals(now.observations.toString())||!Boolean.FALSE.equals(result.opt("externalEffectsAuthorized")))
            throw new SecurityException("Original baseline or independent workflow assessment sources changed.");
        for(int i=0;i<replacementRefs.length();i++){
            JSONObject ref=replacementRefs.getJSONObject(i);
            if(!ts.reviewedResultCurrent(ref.getString("candidateTaskId"),ref.getString("candidateResultPin"),project,conversation))
                throw new SecurityException("Original selected source candidate was withdrawn.");
        }
        for(int i=0;i<sources.evidenceDependencies.length();i++)work.add(sources.evidenceDependencies.getString(i));
        return result.put("sourceDependencies",sources.sourceDependencies).put("hostEvidenceTaskDependencies",new JSONArray(work))
            .put("hostOriginalBaselineAndIndependentWorkflowSourcesRevalidated",true)
            .put("hostAutonomousWorkflowFitAndIndependentSourcesRevalidated",autonomous).put("activationAuthorized",false);
    }
    static JSONObject prepareIndependentIntelligenceSuite(Context app,ControlCognitiveTasks ts,ControlCognitiveStore store,
            String project,String conversation,String objective,JSONArray selectedSources,JSONArray inputSourceIds,JSONArray oracleSourceIds,
            String candidateTaskId,String candidateResultPin,boolean independentlyAuthoredOracleReviewed,ControlNativeCognition.Kernel call)throws Exception{
        if(project.isBlank()||conversation.isBlank()||objective.isBlank()||!independentlyAuthoredOracleReviewed)
            throw new SecurityException("Exact original whole-intelligence objective and independent behavior oracle review required.");
        JSONObject construction=ControlIndependentEvidenceSuiteAcquisition.constructionScope(app,ts,store,project,conversation,candidateTaskId,candidateResultPin,call);
        for(int i=0;i<selectedSources.length();i++)if(candidateTaskId!=null&&candidateTaskId.equals(selectedSources.getJSONObject(i).optString("taskId")))
            throw new SecurityException("A candidate result cannot author its own independent acceptance source.");
        Selected selected=select(app,ts,store,project,conversation,selectedSources,call,true);
        JSONObject query=new JSONObject().put("operation","cognition.integration.self_evolution.prepare_behavior_suite")
            .put("objective",objective).put("sourceObservations",selected.observations).put("originalInputSourceIds",inputSourceIds)
            .put("independentOracleSourceIds",oracleSourceIds).put("candidateConstructionSourceIds",construction.getJSONArray("sourceIds"))
            .put("candidateConstructionSourceSha256",construction.getJSONArray("sourceSha256")).put("candidateConstructionProvenanceComplete",construction.getBoolean("complete"))
            .put("independentOracleAuthorshipAndScopeReviewed",true);
        JSONObject result=call.call(query);
        Selected now=select(app,ts,store,project,conversation,selectedSources,call,false);
        JSONObject currentConstruction=ControlIndependentEvidenceSuiteAcquisition.constructionScope(app,ts,store,project,conversation,candidateTaskId,candidateResultPin,call);
        if(!pin(construction).equals(pin(currentConstruction))||!selected.observations.toString().equals(now.observations.toString())||!Boolean.FALSE.equals(result.opt("externalEffectsAuthorized"))||
            (candidateTaskId!=null&&!candidateTaskId.isBlank()&&!ts.reviewedResultCurrent(candidateTaskId,candidateResultPin,project,conversation)))
            throw new SecurityException("Original independent behavioral evidence or source candidate changed.");
        LinkedHashSet<String> deps=new LinkedHashSet<>();
        JSONArray constructionWork=construction.getJSONArray("workPins");
        for(int i=0;i<constructionWork.length();i++)deps.add(constructionWork.getJSONObject(i).getString("taskId"));
        for(int i=0;i<selected.evidenceDependencies.length();i++)deps.add(selected.evidenceDependencies.getString(i));
        return result.put("sourceDependencies",selected.sourceDependencies).put("hostEvidenceTaskDependencies",new JSONArray(deps))
            .put("hostOriginalIndependentBehaviorSourcesRevalidated",true).put("actualWorkerExecutionEstablished",false);
    }
    static JSONObject discover(Context app,ControlCognitiveTasks ts,ControlCognitiveStore store,ControlNativeCognition cognition,
                               String project,String conversation,String objective,JSONArray selectedSources,JSONObject priorDraft,
                               String reviewedDraftDigest,boolean originalConstraintsReviewed,ControlNativeCognition.Kernel call)throws Exception{
        if(project.isBlank()||conversation.isBlank()||objective.isBlank()||objective.length()>4096)
            throw new SecurityException("Original objective and exact project conversation required.");
        JSONObject context=cognition.reviewedContext(project,conversation);
        JSONObject discourse=context==null?null:context.optJSONObject("discourse");
        JSONObject skills=discourse==null?null:discourse.optJSONObject("nativeComputationSkillCatalog");
        if(skills==null)skills=new JSONObject();
        JSONObject catalog=ControlIntegrationServices.contextCatalog(app,"build hybrid workflow to "+objective,call);
        Selected selected=select(app,ts,store,project,conversation,selectedSources,call,true);
        JSONObject q=new JSONObject().put("operation",NATIVE).put("objective",objective).put("skills",skills)
            .put("sourceObservations",selected.observations).put("sourceScopes",selected.scopes)
            .put("grant",new JSONObject().put("memoryBytes",128L<<20).put("work",100_000_000L));
        if(catalog!=null)q.put("catalog",catalog);
        if(priorDraft!=null)q.put("priorDraft",priorDraft);
        if(reviewedDraftDigest!=null&&!reviewedDraftDigest.isBlank()){
            if(!reviewedDraftDigest.matches("[0-9a-f]{64}"))throw new SecurityException("Exact source-derived draft review required.");
            q.put("reviewedDraftDigest",reviewedDraftDigest).put("originalObjectiveConstraintsReviewed",originalConstraintsReviewed);
        }
        JSONObject result=call.call(q);
        Selected current=select(app,ts,store,project,conversation,selectedSources,call,false);
        JSONObject newContext=cognition.reviewedContext(project,conversation);
        JSONObject now=newContext==null?null:newContext.optJSONObject("discourse");
        JSONObject currentSkills=now==null?null:now.optJSONObject("nativeComputationSkillCatalog");
        if(currentSkills==null)currentSkills=new JSONObject();
        if(!pin(skills).equals(pin(currentSkills))||!selected.observations.toString().equals(current.observations.toString())
            ||!selected.scopes.toString().equals(current.scopes.toString())||!Boolean.FALSE.equals(result.opt("externalEffectsAuthorized")))
            throw new SecurityException("Current source or capability identity changed during planning.");
        return result.put("sourceDependencies",selected.sourceDependencies).put("hostEvidenceTaskDependencies",selected.evidenceDependencies)
            .put("hostSelectedOriginalSourcesRevalidated",true).put("executionAuthorized",false);
    }
    /** Acquire one genuinely missing typed role from separate exact labeled
     * source sets. Every quantum reconfirms original documents/Work and the
     * current retained operator corpus. A returned skill is a candidate until
     * an explicitly authorized registry/retention path admits it. */
    private record RelationalExperience(JSONArray witnesses,LinkedHashSet<String> workIds,LinkedHashSet<String> roots,JSONArray nativeOutcomeStudies,boolean nativeCaseCoverageComplete){}
    private static boolean eligibleRelationalMechanism(JSONObject w){
        JSONObject e=w.optJSONObject("originalEvidenceReceipt");if(e==null)return false;
        if("native-inductive-rule-outcome".equals(w.opt("kind"))&&"independently-qualified-conditional-relation-mechanism".equals(w.opt("epistemicState")))return e.optString("actualIndependentlyQualifiedOwnedProgramDigest").matches("[a-f0-9]{64}");
        // Independently supported authored document mechanisms can propose
        // a native computation, not claim an already qualified executable.
        // Exact Work reopening below retains the original source scope.
        JSONArray originals=e.optJSONArray("actualOriginalSourceIdentities");
        if("native-acquired-relational-concept-bridge".equals(w.opt("kind"))&&"independently-supported-source-acquired-relational-concept".equals(w.opt("epistemicState")))return
            e.optBoolean("actualIndependentWrapperBehaviorPassed",false)&&Boolean.FALSE.equals(e.opt("actualPriorCanonicalRuleProgramIndependentlyQualified"))&&
            Boolean.TRUE.equals(e.opt("actualCurrentContextRequiresFreshBindingAndProof"))&&e.optString("actualOriginalAcquiredConceptBridgeDigest").matches("[a-f0-9]{64}")&&
            originals!=null&&originals.length()>=2&&e.optJSONObject("conditionalCandidateRule")!=null;
        return "native-attributed-explanation-mechanism".equals(w.opt("kind"))&&"independently-supported-source-attributed-explanation-mechanism".equals(w.opt("epistemicState"))&&
            e.optBoolean("actualAttributedSourceConceptCanBeNativeCandidate",false)&&Boolean.FALSE.equals(e.opt("priorOwnedProgramIndependentlyQualified"))&&
            e.optBoolean("sourceAttributedConditionalOnly",false)&&e.optLong("actualSupportingConditionalCount")>0&&e.optLong("actualContraryConditionalCount",-1)==0&&
            originals!=null&&originals.length()>=4&&e.optString("actualOriginalSourceIdentitiesDigest").matches("[a-f0-9]{64}")&&e.optJSONObject("conditionalCandidateRule")!=null;
    }
    private static void collectRelationalAdmission(ControlWorkEvidence.Admission admission,java.util.TreeMap<String,JSONObject> witnesses,LinkedHashSet<String> work,LinkedHashSet<String> roots,java.util.Set<String> artifacts,java.util.TreeMap<String,JSONObject> studies)throws Exception{
        if(admission==null)return;JSONObject attachment=new JSONObject(admission.evidence().getString("text"));JSONArray rows=attachment.getJSONArray("actualRetainedQualifiedExperienceWitnesses");
        for(int i=0;i<rows.length();i++){JSONObject w=rows.getJSONObject(i);boolean executable=("native-executable-outcome".equals(w.opt("kind"))||"native-abstract-production-carrier-outcome".equals(w.opt("kind")))&&artifacts.contains(w.optString("artifactIdentity"));if(!eligibleRelationalMechanism(w)&&!executable)continue;
            witnesses.put(w.getString("witnessDigest"),w);work.add(admission.lease().id());roots.add(admission.evidence().getString("sourceRoot"));JSONObject e=w.getJSONObject("originalEvidenceReceipt");
            for(String field:new String[]{"originalSourceDependencies","originalOutcomeSourceDependencies"}){JSONArray deps=e.optJSONArray(field);for(int j=0;deps!=null&&j<deps.length();j++)roots.add(deps.getString(j));}}
        JSONArray selected=attachment.optJSONArray("actualRetainedNativeOutcomeArtifactSelection"),outcomes=attachment.optJSONArray("actualNativeIndependentOutcomes");
        if(selected==null||outcomes==null)return;
        for(int i=0;i<outcomes.length();i++){JSONObject outcome=outcomes.getJSONObject(i);String digest=outcome.getString("digest");java.util.TreeSet<String> chosen=new java.util.TreeSet<>();
            for(int j=0;j<selected.length();j++){JSONObject a=selected.getJSONObject(j);if(digest.equals(a.opt("outcomeDigest"))&&artifacts.contains(a.optString("artifactIdentity")))chosen.add(a.getString("artifactIdentity"));}
            if(chosen.isEmpty())continue;String sourceRoot=admission.evidence().getString("sourceRoot"),key=sourceRoot+":"+digest;
            JSONObject existing=studies.get(key);if(existing!=null){JSONArray previous=existing.getJSONArray("selectedArtifactIdentities");for(int k=0;k<previous.length();k++)chosen.add(previous.getString(k));}
            studies.put(key,new JSONObject().put("schema","asterion.control.host-reopened-original-native-outcome-study/1").put("taskId",admission.lease().id()).put("resultDigest",admission.lease().digest()).put("sourceRoot",sourceRoot).put("nativeOutcome",outcome).put("selectedArtifactIdentities",new JSONArray(chosen)).put("hostSelectedOriginalSourcesRevalidated",true).put("externalEffectsAuthorized",false));
        }
    }
    /** Exact original source evidence for current live skills, alongside
     * independent relational mechanisms. An executable case index merely
     * reopens the original immutable assessed Work; no stored outcomes
     * enter construction or become invocation defaults. */
    /** An ordinary native representation is not a historical Work result.
     * Reopen only an active candidate in the current canonical native
     * context whose original sources were already validated by reviewedContext.
     * Retain its exact qualification witness, not raw historical values.
     */
    private static boolean collectCurrentAndArchivedContextRepresentations(Context app,String project,String conversation,String objective,JSONObject context,java.util.TreeMap<String,JSONObject> out,LinkedHashSet<String> roots,LinkedHashSet<String> work)throws Exception{
        if(!ControlAssistantPreferences.reuseHistory(app))return true;
        java.util.TreeMap<String,ControlNativeContextRepresentationArchive.Slot> live=new java.util.TreeMap<>();java.util.HashSet<String> liveQualified=new java.util.HashSet<>();
        if(context!=null&&context.has("reviewedCanonicalRecord"))for(var slot:ControlNativeContextRepresentationArchive.slots(context)){
            String key=slot.rule()+":"+slot.role();live.put(key,slot);JSONObject w=slot.witness();if(w==null)continue;liveQualified.add(key);out.put(w.getString("witnessDigest"),w);roots.addAll(ControlNativeContextRepresentationArchive.strings(w.getJSONArray("sourceDependencies")));
        }
        // Independent source archives survive unrelated continuation loss.
        // Their current original source pins are reopened before the native
        // Work receives any value-free mechanism; archive recall is paged.
        java.util.HashSet<String> seen=new java.util.HashSet<>();var sourceValidation=new ControlNativeContextRepresentationArchive.ValidationCache();JSONObject cursor=null;long cap=ProjectSourceText.availableHeap()/64L,used=0,generation=-1;String lastCursor="";long deadline=android.os.SystemClock.elapsedRealtime()+Math.max(100L,cap/1024L);boolean complete=false;
        while(used<cap&&android.os.SystemClock.elapsedRealtime()<deadline){
            JSONObject page=ControlAssistantMemory.contextRepresentationArchivePage(app,project,conversation,objective,null,cursor,cap-used,()->Thread.currentThread().isInterrupted());JSONArray rows=page.getJSONArray("records");
            for(int i=0;i<rows.length();i++){if(Thread.currentThread().isInterrupted())throw new InterruptedException("context representation source reopening cancelled");JSONObject saved=rows.getJSONObject(i);String id=saved.getString("recordId");if(!seen.add(id))continue;long extent=saved.toString().getBytes(StandardCharsets.UTF_8).length;if(extent>cap-used)continue;used+=extent;
                String slotKey=saved.optString("representationRuleDigest")+":"+saved.optString("retentionRole");if(liveQualified.contains(slotKey))continue;var current=live.get(slotKey);if(current!=null&&!ControlNativeContextRepresentationArchive.preserves(current,saved))continue;
                JSONObject exact=ControlAssistantMemory.currentContextRepresentationArchive(app,project,conversation,id);if(exact==null||!pin(saved).equals(pin(exact)))continue;
                try{var reopened=ControlNativeContextRepresentationArchive.reopen(app,project,conversation,exact,sourceValidation);if(reopened==null)continue;JSONObject latest=ControlAssistantMemory.currentContextRepresentationArchive(app,project,conversation,id);if(latest==null||!pin(latest).equals(pin(exact)))continue;
                    out.put(reopened.witness().getString("witnessDigest"),reopened.witness());roots.addAll(reopened.roots());work.addAll(reopened.workIds());
                }catch(InterruptedException stopped){throw stopped;}catch(SecurityException|IllegalArgumentException|IllegalStateException unavailable){/* Exact authorizing source was withdrawn or unavailable. */}
            }
            complete=page.getBoolean("complete");if(complete)break;JSONObject next=page.optJSONObject("nextCursor");long nextGeneration=page.optLong("indexGeneration",-1);String nextPin=next==null?"":next.toString();if(generation==nextGeneration&&lastCursor.equals(nextPin))break;generation=nextGeneration;lastCursor=nextPin;cursor=next;
        }
        return complete;
    }
    private static RelationalExperience reopenRelationalExperience(Context app,String project,String conversation,String objective,boolean structured,JSONObject skills,JSONObject reviewedContext)throws Exception{
        java.util.TreeMap<String,JSONObject> witnesses=new java.util.TreeMap<>(),studies=new java.util.TreeMap<>();LinkedHashSet<String> work=new LinkedHashSet<>(),roots=new LinkedHashSet<>();
        if(!structured)return new RelationalExperience(new JSONArray(),work,roots,new JSONArray(),true);
        boolean representationRecallComplete=collectCurrentAndArchivedContextRepresentations(app,project,conversation,objective,reviewedContext,witnesses,roots,work);
        java.util.Set<String> artifacts=new java.util.TreeSet<>(),macroContent=new java.util.TreeSet<>();for(var it=skills.keys();it.hasNext();){JSONObject cap=skills.optJSONObject(it.next());if(cap==null||!cap.optString("digest").matches("[a-f0-9]{64}"))continue;artifacts.add(cap.getString("digest"));
            JSONObject body=cap.getJSONObject("body");JSONArray inherited=body.optJSONArray("originalSourceContentPins");for(int k=0;inherited!=null&&k<inherited.length();k++){String p=inherited.optString(k);if(p.matches("[a-f0-9]{64}"))macroContent.add(p);}
            JSONArray stages=body.optJSONArray("stages");for(int k=0;stages!=null&&k<stages.length();k++){JSONObject stage=stages.getJSONObject(k);JSONArray support=stage.optJSONArray("originalEvidenceSources");for(int j=0;support!=null&&j<support.length();j++){JSONObject r=support.getJSONObject(j);String p=r.optString("sourceSha256");if(p.matches("[a-f0-9]{64}"))macroContent.add(p);JSONArray upstream=r.optJSONArray("originalIndependentWitnessSha256s");for(int z=0;upstream!=null&&z<upstream.length();z++){String x=upstream.optString(z);if(x.matches("[a-f0-9]{64}"))macroContent.add(x);}}
                JSONObject historical=stage.optJSONObject("actualHistoricalQualifiedAbstractionCarrier"),hb=historical==null?null:historical.optJSONObject("body");
                for(JSONObject m:new JSONObject[]{stage.optJSONObject("actualQualifiedReusableAbstractionManifest"),hb==null?null:hb.optJSONObject("originalQualifiedAbstractionManifest")}){JSONObject mb=m==null?null:m.optJSONObject("body");JSONArray macros=mb==null?null:mb.optJSONArray("actualQualifiedReusableProductions");for(int j=0;macros!=null&&j<macros.length();j++){String id=macros.getJSONObject(j).optString("productionDigest");if(id.matches("[a-f0-9]{64}"))artifacts.add(id);}}
            }
        }
        JSONObject durablePage=ControlAssistantMemory.continualExperienceWork(app,project,conversation,objective,java.util.Set.of("current-original-structured-observation"),null,ProjectSourceText.availableHeap()/64L);JSONArray durable=durablePage.getJSONArray("records");
        JSONObject executable=ControlAssistantMemory.continualExecutableOutcomeIndexes(app,project,conversation,artifacts,macroContent,ProjectSourceText.availableHeap()/64L);boolean coverage=executable.getBoolean("complete")&&durablePage.getBoolean("complete")&&representationRecallComplete;
        java.util.LinkedHashMap<String,JSONArray> groups=new java.util.LinkedHashMap<>();java.util.HashSet<String> ids=new java.util.HashSet<>();java.util.HashSet<String> executableIds=new java.util.HashSet<>();
        for(int i=0;i<durable.length();i++){JSONObject saved=durable.getJSONObject(i);if(!eligibleRelationalMechanism(saved.getJSONObject("witness")))continue;String task=saved.getJSONObject("originalWorkPin").getString("taskId"),id=saved.getString("recordId");if(ids.add(id))groups.computeIfAbsent(task+":relations",k->new JSONArray()).put(id);}
        JSONArray indexes=executable.getJSONArray("indexes");for(int i=0;i<indexes.length();i++){JSONObject saved=indexes.getJSONObject(i),w=saved.getJSONObject("witness");String task=saved.getJSONObject("originalWorkPin").getString("taskId"),id=saved.getString("recordId"),study=w.getJSONObject("originalEvidenceReceipt").optString("nativeOutcomeDigest");if("native-abstract-production-carrier-outcome".equals(w.opt("kind")))artifacts.add(w.getString("artifactIdentity"));executableIds.add(id);if(ids.add(id))groups.computeIfAbsent(task+":"+study,k->new JSONArray()).put(id);}
        for(JSONArray group:groups.values())for(int at=0;at<group.length();at+=16){JSONArray chunk=new JSONArray();for(int i=at;i<Math.min(group.length(),at+16);i++)chunk.put(group.getString(i));
            try{collectRelationalAdmission(ControlCognitionRuntime.get(app).reviewedRetainedExperience(project,conversation,chunk),witnesses,work,roots,artifacts,studies);}
            catch(SecurityException revoked){for(int i=0;i<chunk.length();i++)try{collectRelationalAdmission(ControlCognitionRuntime.get(app).reviewedRetainedExperience(project,conversation,new JSONArray().put(chunk.getString(i))),witnesses,work,roots,artifacts,studies);}catch(SecurityException unavailable){if(executableIds.contains(chunk.getString(i)))coverage=false;/* Exact original witness unavailable. */}}
        }
        JSONArray admitted=new JSONArray();long bytes=0;for(JSONObject row:studies.values()){long extent=row.toString().getBytes(StandardCharsets.UTF_8).length;if(bytes+extent>(8L<<20)){coverage=false;continue;}admitted.put(row);bytes+=extent;}
        return new RelationalExperience(new JSONArray(witnesses.values()),work,roots,admitted,coverage);
    }
    /** Reopen historic original inputs only in the sealed post-freeze
     * historical regression phase. No historical body is part of the
     * construction/selection request or stored as a memory invocation default. */
    private static JSONArray historicalNativeReplaySources(Context app,ControlCognitiveTasks ts,ControlCognitiveStore store,String project,String conversation,JSONArray studies,JSONObject checkpoint,ControlNativeCognition.Kernel call)throws Exception{
        JSONArray rows=new JSONArray();JSONObject cursor=checkpoint==null?null:checkpoint.optJSONObject("body");if(cursor==null)return rows;
        if("acquire".equals(cursor.optString("phase"))){JSONObject child=cursor.optJSONObject("child");cursor=child==null?null:child.optJSONObject("body");}
        if(cursor==null||!"historical-original-regression".equals(cursor.optString("phase")))return rows;
        String old=cursor.optString("actualHistoricalRegressionTarget");if(!old.matches("[a-f0-9]{64}"))return rows;
        long bytes=0;java.util.TreeMap<String,JSONObject> required=new java.util.TreeMap<>();
        for(int i=0;i<studies.length();i++){JSONObject study=studies.getJSONObject(i);JSONArray ids=study.getJSONArray("selectedArtifactIdentities");boolean chosen=false;for(int k=0;k<ids.length();k++)if(old.equals(ids.getString(k)))chosen=true;if(!chosen)continue;
            JSONObject outcome=study.getJSONObject("nativeOutcome");String task=study.getString("taskId"),result=study.getString("resultDigest"),digest=outcome.getString("digest");
            required.put(task+":"+result+":"+digest,new JSONObject().put("taskId",task).put("resultDigest",result).put("nativeOutcomeDigest",digest));
            JSONObject body=outcome.getJSONObject("body"),comp=body.optJSONObject("exactNativeIncumbentComparison"),replay=comp==null?null:comp.optJSONObject("actualHistoricalRegressionReceipt"),basis=replay==null?null:replay.optJSONObject("body");
            if(!old.equals(body.opt("mechanismArtifactDigest"))||basis==null||!"historical-original-regression-evaluated".equals(replay.opt("state"))||!body.optString("nativeProgramDigest").equals(basis.opt("actualFrozenCandidateProgramDigest"))||!body.optString("actualNativeAssessmentDigest").equals(basis.opt("actualFreshIndependentResultDigest"))||!Boolean.FALSE.equals(basis.opt("historicalRegressionIsNewIndependentGain")))continue;
            JSONArray preserved=replay.optJSONArray("actualHistoricallyPreservedCasePins"),refs=basis.optJSONArray("actualHistoricalOriginalWorkCaseReferences");java.util.HashSet<String> known=new java.util.HashSet<>();for(int k=0;preserved!=null&&k<preserved.length();k++)known.add(preserved.getString(k));
            for(int k=0;refs!=null&&k<refs.length();k++){JSONObject ref=refs.getJSONObject(k);if(!known.contains(ref.optString("actualOriginalHistoricalCasePin")))continue;String t=ref.getString("taskId"),r=ref.getString("resultDigest"),d=ref.getString("nativeOutcomeDigest");required.put(t+":"+r+":"+d,new JSONObject().put("taskId",t).put("resultDigest",r).put("nativeOutcomeDigest",d));}
        }
        for(JSONObject study:required.values()){
            String taskId=study.getString("taskId"),result=study.getString("resultDigest");if(!ts.reviewedResultCurrent(taskId,result,project,conversation))continue;
            JSONObject task=ts.task(taskId),req=task==null?null:task.optJSONObject("request"),full=task==null?null:task.optJSONObject("result");if(req==null||full==null||!result.equals(pin(full)))continue;
            boolean unified=ControlGoalLearningCycleWork.OP.equals(req.optString("operation"));boolean component=ControlCompetenceAcquisitionWork.OP.equals(req.optString("operation"));if(!unified&&!component)continue;
            if(unified)ControlGoalLearningCycleWork.requireAdmitted(req);else ControlCompetenceAcquisitionWork.requireAdmitted(req);
            JSONObject scope=req.getJSONObject(unified?"reviewedGoalLearningCycle":"reviewedCompetenceAcquisition"),r=full.optJSONObject("nativeContinuationResult");if(r==null)r=full;
            JSONArray choices=new JSONArray().put(r);if(unified){JSONObject next=r.optJSONObject("nextOriginalStudyRequirement");if(next!=null)choices.put(next);JSONArray acquired=r.optJSONArray("actualSourceDerivedCompetenceAcquisitions");for(int k=0;acquired!=null&&k<acquired.length();k++)choices.put(acquired.getJSONObject(k));}
            JSONObject original=null;for(int k=0;k<choices.length();k++){JSONObject a=choices.getJSONObject(k),nested=a.optJSONObject("actualAcquisition");if(nested!=null)a=nested;JSONObject out=a.optJSONObject("actualUnifiedExperienceOutcome");if(out!=null&&out.optString("digest").equals(study.optString("nativeOutcomeDigest"))&&a.optJSONObject("selectedMapping")!=null&&a.optJSONObject("actualDerivedInputContract")!=null&&a.optJSONObject("independentAssessment")!=null){original=a;break;}}
            if(original==null)continue;Selected src=select(app,ts,store,project,conversation,scope.getJSONArray("reviewedSourceRefs"),call,false);
            if(component&&scope.optJSONObject("reviewedOrdinaryFailureCurriculum")!=null)ordinaryDocumentRevisions(store,project,src);
            if(!ts.reviewedResultCurrent(taskId,result,project,conversation))continue;
            JSONObject row=new JSONObject().put("schema","asterion.control.host-original-historical-regression-source/1").put("taskId",taskId).put("resultDigest",result).put("nativeOutcomeDigest",study.getString("nativeOutcomeDigest")).put("nativeOutcome",original.getJSONObject("actualUnifiedExperienceOutcome")).put("targetArtifact",old).put("selectedMapping",original.getJSONObject("selectedMapping")).put("actualDerivedInputContract",original.getJSONObject("actualDerivedInputContract")).put("originalNativeAssessment",original.getJSONObject("independentAssessment")).put("sourceObservations",src.observations).put("hostSelectedOriginalSourcesRevalidated",true).put("historicalRegressionOnly",true).put("externalEffectsAuthorized",false);
            if(component&&scope.optJSONObject("reviewedOrdinaryFailureCurriculum")!=null)row.put("reviewedOrdinaryFailureCurriculum",scope.getJSONObject("reviewedOrdinaryFailureCurriculum"));
            long n=row.toString().getBytes(StandardCharsets.UTF_8).length;if(bytes+n>(8L<<20))continue;bytes+=n;rows.put(row);
        }
        return rows;
    }
    private static void validateRelationalExperience(Context app,String project,String conversation,String objective,boolean structured,JSONObject skills,JSONObject reviewedContext,RelationalExperience expected)throws Exception{
        RelationalExperience current=reopenRelationalExperience(app,project,conversation,objective,structured,skills,reviewedContext);
        if(!current.witnesses.toString().equals(expected.witnesses.toString())||!current.workIds.equals(expected.workIds)||!current.roots.equals(expected.roots)||!current.nativeOutcomeStudies.toString().equals(expected.nativeOutcomeStudies.toString())||current.nativeCaseCoverageComplete!=expected.nativeCaseCoverageComplete)throw new SecurityException("Original independently qualified source mechanism scope changed.");
    }
    static JSONObject acquireCompetence(Context app,ControlCognitiveTasks ts,ControlCognitiveStore store,ControlNativeCognition cognition,
            String project,String conversation,JSONObject goalDraft,JSONObject selectedGap,JSONArray selectedSources,
            JSONArray fitSourceIds,JSONArray evaluationSourceIds,String scopeDigest,String mappingDigest,JSONObject checkpoint,
            ControlNativeCognition.Kernel call)throws Exception{
        return acquireCompetence(app,ts,store,cognition,project,conversation,goalDraft,selectedGap,selectedSources,fitSourceIds,evaluationSourceIds,
            new JSONArray(),scopeDigest,mappingDigest,checkpoint,call);
    }
    static JSONObject acquireCompetence(Context app,ControlCognitiveTasks ts,ControlCognitiveStore store,ControlNativeCognition cognition,
            String project,String conversation,JSONObject goalDraft,JSONObject selectedGap,JSONArray selectedSources,
            JSONArray fitSourceIds,JSONArray evaluationSourceIds,JSONArray operatorSourceIds,String scopeDigest,String mappingDigest,JSONObject checkpoint,
            ControlNativeCognition.Kernel call)throws Exception{
        return acquireCompetence(app,ts,store,cognition,project,conversation,goalDraft,selectedGap,selectedSources,fitSourceIds,evaluationSourceIds,operatorSourceIds,scopeDigest,mappingDigest,checkpoint,null,call);
    }
    static JSONObject acquireCompetence(Context app,ControlCognitiveTasks ts,ControlCognitiveStore store,ControlNativeCognition cognition,
            String project,String conversation,JSONObject goalDraft,JSONObject selectedGap,JSONArray selectedSources,
            JSONArray fitSourceIds,JSONArray evaluationSourceIds,JSONArray operatorSourceIds,String scopeDigest,String mappingDigest,JSONObject checkpoint,JSONObject selectedPriorFailure,
            ControlNativeCognition.Kernel call)throws Exception{
        return acquireCompetence(app,ts,store,cognition,project,conversation,goalDraft,selectedGap,selectedSources,fitSourceIds,evaluationSourceIds,
            operatorSourceIds,scopeDigest,mappingDigest,checkpoint,selectedPriorFailure,null,null,call);
    }
    static JSONObject acquireCompetence(Context app,ControlCognitiveTasks ts,ControlCognitiveStore store,ControlNativeCognition cognition,
            String project,String conversation,JSONObject goalDraft,JSONObject selectedGap,JSONArray selectedSources,
            JSONArray fitSourceIds,JSONArray evaluationSourceIds,JSONArray operatorSourceIds,String scopeDigest,String mappingDigest,JSONObject checkpoint,JSONObject selectedPriorFailure,
            JSONObject ordinaryFailureCurriculum,String ordinaryChoiceObjective,ControlNativeCognition.Kernel call)throws Exception{
        ControlCompetenceAcquisitionWork.PriorFailure prior=ControlCompetenceAcquisitionWork.priorFailure(ts,project,conversation,selectedPriorFailure);
        if(ordinaryFailureCurriculum!=null&&prior!=null)throw new SecurityException("Select one exact original failure scope.");
        if(prior!=null&&(!pin(prior.goalDraft()).equals(pin(goalDraft))||!java.util.Objects.equals(prior.selectedGap()==null?null:pin(prior.selectedGap()),selectedGap==null?null:pin(selectedGap))))throw new SecurityException("Exact original failure role changed.");
        if(project.isBlank()||conversation.isBlank())throw new SecurityException("Exact acquisition project conversation required.");
        JSONObject context=cognition.reviewedContext(project,conversation);
        JSONObject discourse=context==null?null:context.optJSONObject("discourse");
        JSONObject skills=discourse==null?null:discourse.optJSONObject("nativeComputationSkillCatalog");
        if(skills==null)skills=new JSONObject();else skills=new JSONObject(skills.toString());
        String originalObjective=ordinaryChoiceObjective!=null?ordinaryChoiceObjective:goalDraft.getJSONObject("body").getString("originalObjective");
        if(originalObjective.isBlank())throw new SecurityException("Exact original objective required.");
        JSONObject projectCatalog=ControlProjectCompetence.catalog(ts,store,project,originalObjective,16,call);
        JSONObject projectCaps=projectCatalog.getJSONObject("capsules");
        for(var it=projectCaps.keys();it.hasNext();){String name=it.next();skills.put(name,projectCaps.getJSONObject(name));}
        JSONObject predecessorSources=null;
        if(checkpoint==null){
            JSONObject candidates=ControlProjectCompetence.recoverablePredecessorSources(ts,store,project,originalObjective,projectCaps,4L<<20,call);
            if(candidates.getJSONObject("body").getJSONArray("actualReopenedRecoverableSourceDonors").length()>0)predecessorSources=candidates;
        }else{
            JSONObject cursor=checkpoint.optJSONObject("body"),previous=cursor==null?null:cursor.optJSONObject("actualRetainedPredecessorDonorCatalog");
            if(previous!=null&&previous.optJSONObject("body")!=null)predecessorSources=ControlProjectCompetence.reopenRecoverablePredecessorSources(ts,store,project,originalObjective,previous,call);
        }
        // Expose old original outcome evidence only in the independently
        // evaluated construction context. The active invocation catalog and
        // owner-selected goal are unchanged.
        JSONObject historicalSkills=new JSONObject(skills.toString());
        if(predecessorSources!=null){JSONObject donors=predecessorSources.getJSONObject("capsules");for(var it=donors.keys();it.hasNext();){String name=it.next();if(historicalSkills.has(name))throw new SecurityException("Recoverable predecessor source alias collided.");historicalSkills.put(name,donors.getJSONObject(name));}}
        Selected selected=select(app,ts,store,project,conversation,selectedSources,call,true);
        if(ordinaryFailureCurriculum!=null||ordinaryChoiceObjective!=null)ordinaryDocumentRevisions(store,project,selected);
        RelationalExperience relational=reopenRelationalExperience(app,project,conversation,originalObjective,selected.observations.length()>0,historicalSkills,context);
        JSONObject memory=discourse==null?null:discourse.optJSONObject("sourceUnifiedContinualExperience");
        JSONObject q=new JSONObject().put("operation","cognition.integration.hybrid_workflow.acquire_competence")
            .put("goalDraft",goalDraft).put("skills",skills).put("sourceObservations",selected.observations).put("sourceScopes",selected.scopes)
            .put("fitSourceIds",fitSourceIds).put("evaluationSourceIds",evaluationSourceIds).put("operatorSourceIds",operatorSourceIds)
            .put("actualHostRevalidatedDurableExperienceWitnesses",relational.witnesses).put("actualHostRevalidatedNativeOutcomeStudies",relational.nativeOutcomeStudies).put("actualHostNativeCaseCoverageTransportComplete",relational.nativeCaseCoverageComplete)
            .put("actualContinualExperienceMemory",memory==null?JSONObject.NULL:memory)
            .put("grant",new JSONObject().put("memoryBytes",128L<<20).put("steps",8000L).put("work",8000L));
        if(predecessorSources!=null)q.put("actualRecoverablePredecessorSourceCatalog",predecessorSources).put("actualAcquisitionProject",project);
        if(selectedGap!=null)q.put("selectedGap",selectedGap);
        if(ordinaryChoiceObjective!=null)q.put("ordinaryFailureChoicesRequested",true).put("objective",ordinaryChoiceObjective);
        if(ordinaryFailureCurriculum!=null)q.put("ordinaryFailureCurriculum",ordinaryFailureCurriculum).put("actualOrdinaryFailureCurriculumReviewed",true).put("objective",originalObjective);
        if(prior!=null)q.put("priorFailureLearningReceipt",prior.receipt()).put("previousFailureDiagnosticReviewed",true);
        if(scopeDigest!=null&&!scopeDigest.isBlank()){
            if(mappingDigest==null||!scopeDigest.matches("[0-9a-f]{64}")||!mappingDigest.matches("[0-9a-f]{64}"))
                throw new SecurityException("Exact original source-role mapping review required.");
            q.put("scopeDigest",scopeDigest).put("selectedMappingDigest",mappingDigest);
        }
        if(checkpoint!=null){q.put("checkpoint",checkpoint);q.put("actualHostOriginalHistoricalRegressionSources",historicalNativeReplaySources(app,ts,store,project,conversation,relational.nativeOutcomeStudies,checkpoint,call));}
        JSONObject result=call.call(q);
        if(prior!=null){ControlCompetenceAcquisitionWork.PriorFailure currentPrior=ControlCompetenceAcquisitionWork.priorFailure(ts,project,conversation,prior.reference());if(!pin(prior.reference()).equals(pin(currentPrior.reference())))throw new SecurityException("Original prior failed mechanism changed.");}
        Selected current=select(app,ts,store,project,conversation,selectedSources,call,false);
        if(ordinaryFailureCurriculum!=null||ordinaryChoiceObjective!=null)ordinaryDocumentRevisions(store,project,current);
        JSONObject now=cognition.reviewedContext(project,conversation);
        JSONObject next=now==null?null:now.optJSONObject("discourse");
        JSONObject currentSkills=next==null?null:next.optJSONObject("nativeComputationSkillCatalog");
        if(currentSkills==null)currentSkills=new JSONObject();else currentSkills=new JSONObject(currentSkills.toString());
        ControlProjectCompetence.validateCatalog(ts,store,project,projectCatalog,call);
        if(predecessorSources!=null){JSONObject livePredecessors=ControlProjectCompetence.reopenRecoverablePredecessorSources(ts,store,project,originalObjective,predecessorSources,call);
            if(!pin(livePredecessors).equals(pin(predecessorSources)))throw new SecurityException("Exact recoverable predecessor source corpus changed during acquisition.");}
        validateRelationalExperience(app,project,conversation,originalObjective,selected.observations.length()>0,historicalSkills,now,relational);
        JSONObject currentMemory=next==null?null:next.optJSONObject("sourceUnifiedContinualExperience");
        if(ordinaryFailureCurriculum!=null||ordinaryChoiceObjective!=null)cognition.validateReviewedContextPin(context,project,conversation);
        if(!java.util.Objects.equals(memory==null?null:pin(memory),currentMemory==null?null:pin(currentMemory)))throw new SecurityException("Current continual operator selection changed.");
        for(var it=projectCaps.keys();it.hasNext();){String name=it.next();currentSkills.put(name,projectCaps.getJSONObject(name));}
        if(!pin(skills).equals(pin(currentSkills))||!selected.observations.toString().equals(current.observations.toString())
            ||!selected.scopes.toString().equals(current.scopes.toString())||!Boolean.FALSE.equals(result.opt("externalEffectsAuthorized"))
            ||!Boolean.FALSE.equals(result.opt("activationAuthorized")))
            throw new SecurityException("Original acquisition source or retained operator corpus changed.");
        LinkedHashSet<String> work=new LinkedHashSet<>(),roots=new LinkedHashSet<>();
        for(int i=0;i<selected.evidenceDependencies.length();i++)work.add(selected.evidenceDependencies.getString(i));
        for(int i=0;i<selected.sourceDependencies.length();i++)roots.add(selected.sourceDependencies.getString(i));
        JSONArray retained=projectCatalog.getJSONArray("capsulePins"),retainedRoots=projectCatalog.getJSONArray("sourceDependencies");
        for(int i=0;i<retained.length();i++)work.add(retained.getJSONObject(i).getString("originTaskId"));
        for(int i=0;i<retainedRoots.length();i++)roots.add(retainedRoots.getString(i));
        if(prior!=null){for(int i=0;i<prior.sourceDependencies().length();i++)roots.add(prior.sourceDependencies().getString(i));for(int i=0;i<prior.taskDependencies().length();i++)work.add(prior.taskDependencies().getString(i));result.put("actualReviewedPriorFailureRef",prior.reference()).put("hostOriginalPriorFailedCompetenceRevalidated",true);}
        if(ordinaryFailureCurriculum!=null){
            // Native recipe roots include internal generated capsule
            // identities, not host source rows. Preserve the full native
            // dependency set in the sealed curriculum; host dependencies
            // contain only real current source leases.
            JSONArray dependencies=ordinaryFailureCurriculum.getJSONObject("body").getJSONArray("sourceDependencies"),canonicalSources=context==null?null:context.optJSONArray("sourceDependencies");
            java.util.Set<String> liveContextRoots=new java.util.HashSet<>();for(int i=0;canonicalSources!=null&&i<canonicalSources.length();i++)liveContextRoots.add(canonicalSources.getString(i));
            for(int i=0;i<dependencies.length();i++){String r=dependencies.getString(i);if(liveContextRoots.contains(r))roots.add(r);}
            result.put("actualReviewedOrdinaryFailureCurriculumDigest",ordinaryFailureCurriculum.getString("digest")).put("hostExactOrdinaryFailureCurriculumRevalidated",true);
        }
        work.addAll(relational.workIds);roots.addAll(relational.roots);
        if(predecessorSources!=null){JSONObject basis=predecessorSources.getJSONObject("body");JSONArray donorRoots=basis.getJSONArray("sourceDependencies"),donorWork=basis.getJSONArray("hostEvidenceTaskDependencies");for(int i=0;i<donorRoots.length();i++)roots.add(donorRoots.getString(i));for(int i=0;i<donorWork.length();i++)work.add(donorWork.getString(i));result.put("hostCurrentRecoverablePredecessorSourceCatalogPin",predecessorSources.getString("digest")).put("hostCurrentRecoverablePredecessorSourceScopeRevalidated",true);}
        JSONObject corpusIdentity=new JSONObject().put("skills",skills).put("actualIndependentRelationalWitnesses",relational.witnesses).put("actualContinualExperienceMemory",memory==null?JSONObject.NULL:memory);
        if(relational.nativeOutcomeStudies.length()>0||!relational.nativeCaseCoverageComplete)corpusIdentity.put("actualHostRevalidatedNativeOutcomeStudies",relational.nativeOutcomeStudies).put("actualHostNativeCaseCoverageTransportComplete",relational.nativeCaseCoverageComplete);
        if(predecessorSources!=null)corpusIdentity.put("actualRetainedPredecessorDonorCatalog",new JSONObject().put("body",predecessorSources.getJSONObject("body")).put("digest",predecessorSources.getString("digest")));
        String corpusPin=predecessorSources==null&&relational.witnesses.length()==0&&memory==null&&relational.nativeOutcomeStudies.length()==0&&relational.nativeCaseCoverageComplete?pin(skills):pin(corpusIdentity);
        return result.put("sourceDependencies",new JSONArray(roots)).put("hostEvidenceTaskDependencies",new JSONArray(work))
            .put("actualRetainedOperatorCorpusPin",corpusPin).put("hostSelectedOriginalSourcesRevalidated",true).put("executionAuthorized",false);
    }

    /** Resolve an actually discovered symbolic service graph from current
     * source bytes and explicitly public arguments; return the first exact
     * concrete GET for the existing per-read approval path. No fetch here. */
    static JSONObject prepareDiscoveredRead(Context app,ControlCognitiveTasks ts,ControlCognitiveStore store,String project,String conversation,
            JSONObject goalDraft,String candidateDigest,JSONObject selectedDocument,JSONObject publicInputs,ControlNativeCognition.Kernel call)throws Exception{
        JSONArray refs=new JSONArray().put(new JSONObject().put("kind","document").put("source",selectedDocument));
        Selected selected=select(app,ts,store,project,conversation,refs,call,false);
        if(selected.observations.length()!=1)throw new SecurityException("Select the entire exact original service definition.");
        JSONObject source=selected.observations.getJSONObject(0);
        JSONObject reviewed=call.call(new JSONObject().put("operation","cognition.integration.hybrid_workflow.review_discovered_read")
            .put("goalDraft",goalDraft).put("candidateDigest",candidateDigest).put("originalSource",source)
            .put("publicInputs",publicInputs).put("publicInputsDeclared",true));
        if(!"review-discovered-original-service-definition".equals(reviewed.optString("state"))
            ||!source.getString("sourceId").equals(reviewed.optString("sourceId"))
            ||!Boolean.TRUE.equals(reviewed.opt("requiresSeparateConcreteReadApproval"))
            ||!Boolean.FALSE.equals(reviewed.opt("actualNetworkReadAuthorized"))
            ||!Boolean.FALSE.equals(reviewed.opt("externalEffectsAuthorized")))
            throw new SecurityException("No exact current discovered original service graph.");
        JSONObject purpose=ControlContractWork.original(store,project,source.getString("sourceId"),source.getString("sourceSha256"),
            reviewed.getString("objective"),publicInputs,true);
        return ControlContractWork.next(app,ts,store,purpose,reviewed.getJSONObject("definition"),new JSONArray(),
            ControlIntegrationServices.pairedScope(app),call);
    }

    private record ResearchOrigins(JSONArray studies,JSONArray pins,JSONArray dependencies){}
    private static ResearchOrigins researchOrigins(ControlCognitiveTasks ts,String project,JSONArray selectedResearch)throws Exception{
        if(selectedResearch.length()>8)throw new SecurityException("Select at most eight original public research results.");
        JSONArray studies=new JSONArray(),pins=new JSONArray(),deps=new JSONArray();LinkedHashSet<String> seen=new LinkedHashSet<>();
        for(int i=0;i<selectedResearch.length();i++){
            JSONObject ref=selectedResearch.getJSONObject(i);
            String id=ref.getString("taskId"),resultPin=ref.getString("resultPin");
            if(!seen.add(id))throw new SecurityException("Duplicate original research source.");
            JSONObject archived=ControlPrivateResearchStudy.archive(ts.task(id),project),origin=archived.getJSONObject("origin");
            if(!resultPin.equals(origin.optString("resultPin")))throw new SecurityException("Original public research result changed.");
            studies.put(new JSONObject().put("researchResult",new JSONObject(archived.getString("exactNativeResearchJson")))
                .put("originalObservations",archived.getJSONArray("observations")));
            pins.put(origin);deps.put(id);
        }
        return new ResearchOrigins(studies,pins,deps);
    }
    static JSONObject crossProjectLearningBasis(Context app,ControlCognitiveTasks ts,ControlCognitiveStore store,String project,String conversation,
            JSONArray selectedSources,JSONObject originLease,ControlNativeCognition.Kernel call,boolean replayContracts)throws Exception{
        Selected evidence=select(app,ts,store,project,conversation,selectedSources,call,replayContracts);requireCurrentOutcomeSources(evidence);
        boolean computation="native-computation".equals(originLease.optString("artifactKind"));
        if(computation&&(evidence.observations.length()==0||evidence.explanatoryDocuments.length()!=0)||
            !computation&&evidence.observations.length()+evidence.explanatoryDocuments.length()==0)
            throw new SecurityException("Select fresh original destination evidence appropriate to the exact retained capability.");
        java.util.HashSet<String> oldRoots=new java.util.HashSet<>(),oldHashes=new java.util.HashSet<>();
        for(int i=0;i<originLease.getJSONArray("originSourceIds").length();i++)oldRoots.add(originLease.getJSONArray("originSourceIds").getString(i));
        for(int i=0;i<originLease.getJSONArray("originOriginalContentPins").length();i++)oldHashes.add(originLease.getJSONArray("originOriginalContentPins").getString(i));
        java.util.HashMap<String,String> labels=new java.util.HashMap<>();for(int i=0;i<evidence.scopes.length();i++){JSONObject r=evidence.scopes.getJSONObject(i);labels.put(r.getString("sourceId"),r.optString("name"));}
        JSONArray choices=new JSONArray(),suggestedFit=new JSONArray(),suggestedEval=new JSONArray();
        JSONArray selected=new JSONArray();for(JSONArray part:new JSONArray[]{evidence.observations,evidence.explanatoryDocuments})for(int i=0;i<part.length();i++)selected.put(part.getJSONObject(i));
        for(int i=0;i<selected.length();i++){
            JSONObject row=selected.getJSONObject(i);String id=row.getString("sourceId"),sha=row.getString("sourceSha256"),kind=row.optString("sourceKind","reviewed-original-document");
            if(oldRoots.contains(id)||oldHashes.contains(sha))throw new SecurityException("Selected destination source repeats an original origin competence source.");
            JSONArray upstream=row.optJSONArray("originalIndependentWitnessSha256s");if(upstream!=null)for(int j=0;j<upstream.length();j++)if(oldHashes.contains(upstream.getString(j)))throw new SecurityException("Selected destination source repeats an original upstream witness.");
            boolean evaluation=!row.optBoolean("providerReportedOnly")&&(java.util.Set.of("reviewed-original-document","reviewed-connector-observation").contains(kind)||"reviewed-actual-source-experience".equals(kind)&&row.optBoolean("actualPairedWorkerExecutionEvidenceRevalidated")&&row.optBoolean("independentOutcomeEvidenceEstablished"));
            String label=labels.getOrDefault(id,id),lower=label.toLowerCase(java.util.Locale.ROOT);
            if(evaluation&&lower.matches("(?s).*(hold[- ]?out|validation|assessment|test[- ]?cases).*"))suggestedEval.put(id);else suggestedFit.put(id);
            choices.put(new JSONObject().put("sourceId",id).put("sourceSha256",sha).put("sourceScopeDigest",row.getString("sourceScopeDigest")).put("label",label).put("sourceKind",kind)
                .put("freshFitReplayAllowed",!row.optBoolean("providerReportedOnly")).put("freshIndependentAssessmentAllowed",evaluation));
        }
        return new JSONObject().put("destinationSourceBasisDigest",sourceSynthesisPin(evidence)).put("actualDestinationOriginalSourceChoices",choices)
            .put("suggestedDestinationPartitions",new JSONObject().put("fitSourceIds",suggestedFit).put("evaluationSourceIds",suggestedEval))
            .put("sourceDependencies",evidence.sourceDependencies).put("hostEvidenceTaskDependencies",evidence.evidenceDependencies)
            .put("sourceTruthIndependentlyEstablished",false).put("externalEffectsAuthorized",false);
    }
    static JSONObject crossProjectLearningPartitions(JSONObject basis,JSONArray fit,JSONArray evaluation)throws Exception{
        java.util.HashMap<String,JSONObject> choices=new java.util.HashMap<>();JSONArray listed=basis.getJSONArray("actualDestinationOriginalSourceChoices");
        for(int i=0;i<listed.length();i++){JSONObject r=listed.getJSONObject(i);choices.put(r.getString("sourceId"),r);}
        java.util.TreeSet<String> f=new java.util.TreeSet<>(),e=new java.util.TreeSet<>();java.util.HashSet<String> all=new java.util.HashSet<>(),fitHashes=new java.util.HashSet<>();
        for(int i=0;i<fit.length();i++){String id=fit.getString(i);JSONObject x=choices.get(id);if(x==null||!x.optBoolean("freshFitReplayAllowed")||!all.add(id))throw new SecurityException("Select distinct eligible original destination fresh replay sources.");f.add(id);fitHashes.add(x.getString("sourceSha256"));}
        for(int i=0;i<evaluation.length();i++){String id=evaluation.getString(i);JSONObject x=choices.get(id);if(x==null||!x.optBoolean("freshIndependentAssessmentAllowed")||!all.add(id)||fitHashes.contains(x.getString("sourceSha256")))throw new SecurityException("Select separate original destination independent outcome sources.");e.add(id);}
        if(f.isEmpty()||e.isEmpty()||!all.equals(choices.keySet()))throw new SecurityException("All selected destination sources require one exact role, including independent outcomes.");
        return new JSONObject().put("fitSourceIds",new JSONArray(f)).put("evaluationSourceIds",new JSONArray(e));
    }
    static JSONObject crossProjectLearningQuantum(Context app,ControlCognitiveTasks ts,ControlCognitiveStore store,JSONObject scope,JSONObject origin,
            JSONObject checkpoint,JSONObject grant,ControlNativeCognition.Kernel call)throws Exception{
        String project=scope.getString("project"),conversation=scope.getString("conversation");JSONArray refs=scope.getJSONArray("reviewedDestinationSourceRefs");
        JSONObject lease=origin.getJSONObject("lease"),partition=scope.getJSONObject("destinationPartitions");
        JSONObject basis=crossProjectLearningBasis(app,ts,store,project,conversation,refs,lease,call,checkpoint==null);
        if(!scope.getString("destinationSourceBasisDigest").equals(basis.getString("destinationSourceBasisDigest"))||
            !crossProjectLearningPartitions(basis,partition.getJSONArray("fitSourceIds"),partition.getJSONArray("evaluationSourceIds")).toString().equals(partition.toString()))
            throw new SecurityException("Original selected destination partition scope changed.");
        Selected actual=select(app,ts,store,project,conversation,refs,call,false);
        if(!sourceSynthesisPin(actual).equals(basis.getString("destinationSourceBasisDigest")))throw new SecurityException("Original destination source values changed.");
        JSONObject q=new JSONObject().put("operation",ControlCrossProjectLearningWork.NATIVE).put("objective",scope.getString("originalDestinationObjective"))
            .put("originArtifact",origin.getJSONObject("artifact")).put("originLeaseDigest",pin(lease)).put("originOriginalContentPins",lease.getJSONArray("originOriginalContentPins"))
            .put("sourceObservations",actual.observations).put("sourceScopes",actual.scopes).put("originalExplanatoryDocuments",actual.explanatoryDocuments).put("fitSourceIds",partition.getJSONArray("fitSourceIds")).put("evaluationSourceIds",partition.getJSONArray("evaluationSourceIds"))
            .put("pureDestinationStudyOnly",true).put("externalEffectsAuthorized",false)
            .put("grant",new JSONObject().put("memoryBytes",Math.min(128L<<20,grant==null?128L<<20:grant.optLong("memoryBytes",128L<<20))).put("steps",100_000L).put("work",100_000L));
        if(checkpoint!=null)q.put("checkpoint",checkpoint);
        JSONObject result=call.call(q),current=crossProjectLearningBasis(app,ts,store,project,conversation,refs,lease,call,false);
        if(!basis.getString("destinationSourceBasisDigest").equals(current.getString("destinationSourceBasisDigest"))||
            !Boolean.FALSE.equals(result.opt("externalEffectsAuthorized"))||!Boolean.FALSE.equals(result.opt("activationAuthorized")))throw new SecurityException("Exact original destination learning evidence changed.");
        return result.put("destinationSourceBasisDigest",basis.getString("destinationSourceBasisDigest")).put("sourceDependencies",basis.getJSONArray("sourceDependencies"))
            .put("hostEvidenceTaskDependencies",basis.getJSONArray("hostEvidenceTaskDependencies"));
    }

    private record GoalLearningInputs(Selected originals,JSONObject skills,JSONObject projectCatalog,JSONObject basis,JSONArray durableExperience,JSONArray nativeOutcomeStudies,boolean nativeCaseCoverageComplete){}
    private static GoalLearningInputs goalLearningInputs(Context app,ControlCognitiveTasks ts,ControlCognitiveStore store,ControlNativeCognition cognition,
            String project,String conversation,String objective,JSONArray selectedSources,ControlNativeCognition.Kernel call,boolean replayContracts)throws Exception{
        if(project.isBlank()||conversation.isBlank()||objective.isBlank()||objective.length()>4096)throw new SecurityException("Exact original source study objective required.");
        Selected originals=select(app,ts,store,project,conversation,selectedSources,call,replayContracts);
        JSONObject context=cognition.reviewedContext(project,conversation),discourse=context==null?null:context.optJSONObject("discourse");
        JSONObject nativeSkills=discourse==null?null:discourse.optJSONObject("nativeComputationSkillCatalog");
        JSONObject skills=nativeSkills==null?new JSONObject():new JSONObject(nativeSkills.toString());
        JSONObject projectCatalog=ControlProjectCompetence.catalog(ts,store,project,objective,16,6L<<20,call);
        JSONObject projectCapsules=projectCatalog.getJSONObject("capsules");
        for(var it=projectCapsules.keys();it.hasNext();){String name=it.next();if(skills.has(name))throw new SecurityException("Ambiguous retained project competence alias.");skills.put(name,projectCapsules.getJSONObject(name));}
        if(skills.length()>64)throw new SecurityException("Select bounded actual retained goal study competence.");
        LinkedHashSet<String> roots=new LinkedHashSet<>(),works=new LinkedHashSet<>(),historicalRoots=new LinkedHashSet<>(),historicalContentPins=new LinkedHashSet<>();
        for(int i=0;i<originals.sourceDependencies.length();i++)roots.add(originals.sourceDependencies.getString(i));
        for(int i=0;i<originals.evidenceDependencies.length();i++)works.add(originals.evidenceDependencies.getString(i));
        JSONArray capPins=projectCatalog.getJSONArray("capsulePins");
        for(int i=0;i<capPins.length();i++){JSONObject p=capPins.getJSONObject(i);works.add(p.getString("originTaskId"));
            JSONArray deps=p.getJSONArray("sourceDependencies");for(int j=0;j<deps.length();j++){String id=deps.getString(j);roots.add(id);historicalRoots.add(id);}}
        if(nativeSkills!=null&&nativeSkills.length()>0&&context!=null){JSONArray deps=context.optJSONArray("sourceDependencies");
            if(deps!=null)for(int i=0;i<deps.length();i++)roots.add(deps.getString(i));}
        for(var it=skills.keys();it.hasNext();){JSONObject b=skills.getJSONObject(it.next()).getJSONObject("body");String creation=b.optString("creationSource");if(!creation.isBlank())historicalRoots.add(creation);
            JSONArray derived=b.optJSONArray("derivedSkillSources");if(derived!=null)for(int i=0;i<derived.length();i++)historicalRoots.add(derived.getString(i));
            JSONArray stages=b.getJSONArray("stages");for(int i=0;i<stages.length();i++){String r=stages.getJSONObject(i).optString("sourceRoot");if(!r.isBlank())historicalRoots.add(r);}}
        // Alias-by-copy must not turn a known prior capsule source into a
        // new holdout. Virtual candidate roots may not refer to stored
        // original bytes, so their identities remain excluded separately.
        for(String id:historicalRoots)try{
            JSONObject row=store.sourceSnapshot(id);if(row!=null&&row.has("text"))historicalContentPins.add(sha(row.getString("text")));
        }catch(Exception virtualOrUnavailable){}
        RelationalExperience relational=reopenRelationalExperience(app,project,conversation,objective,originals.observations.length()>0,skills,context);
        JSONArray reopened=relational.witnesses;works.addAll(relational.workIds);roots.addAll(relational.roots);
        for(int i=0;i<reopened.length();i++){JSONObject witness=reopened.getJSONObject(i),e=witness.getJSONObject("originalEvidenceReceipt");JSONArray deps=e.optJSONArray("originalSourceDependencies");if(deps!=null)for(int j=0;j<deps.length();j++)historicalRoots.add(deps.getString(j));JSONArray content=witness.optJSONArray("originalEvidenceContentPins");if(content!=null)for(int j=0;j<content.length();j++)historicalContentPins.add(content.getString(j));if(ControlNativeContextRepresentationArchive.KIND.equals(witness.opt("kind"))){historicalRoots.addAll(ControlNativeContextRepresentationArchive.strings(witness.optJSONArray("sourceDependencies")));JSONObject qualification=ControlNativeContextRepresentationArchive.qualification(witness);historicalContentPins.addAll(ControlNativeContextRepresentationArchive.strings(qualification.optJSONArray("actualOriginalPredecessorContentPins")));}}
        java.util.HashMap<String,JSONObject> byId=new java.util.HashMap<>();
        for(JSONArray source:new JSONArray[]{originals.observations,originals.explanatoryDocuments})for(int i=0;i<source.length();i++){
            JSONObject row=source.getJSONObject(i);if(byId.put(row.getString("sourceId"),row)!=null)throw new SecurityException("Duplicate exact original study source identity.");
        }
        JSONArray choices=new JSONArray();JSONObject suggestion=new JSONObject();
        String[] partitionKeys={"goalSourceIds","fitSourceIds","competenceEvaluationSourceIds","wholeGoalEvaluationSourceIds","operatorSourceIds"};
        for(String key:partitionKeys)suggestion.put(key,new JSONArray());
        for(int i=0;i<originals.scopes.length();i++){
            JSONObject scope=originals.scopes.getJSONObject(i);String id=scope.getString("sourceId");JSONObject row=byId.get(id);
            if(row==null)throw new SecurityException("Selected source has no admitted original study body.");
            boolean structured=row.has("sourceJson"),previous=historicalRoots.contains(id)||historicalContentPins.contains(row.getString("sourceSha256"));
            String kind=scope.getString("sourceKind"),label=scope.optString("name",id);
            boolean evaluation=structured&&!previous&&!row.optBoolean("providerReportedOnly")&&(java.util.Set.of("reviewed-original-document","reviewed-connector-observation").contains(kind)||"reviewed-actual-source-experience".equals(kind)&&row.optBoolean("actualPairedWorkerExecutionEvidenceRevalidated")||"reviewed-original-visual-observation".equals(kind)&&row.optBoolean("actualNativeRelationWorkRevalidated"));
            boolean operatorOnly=row.optBoolean("originalSourceOperatorOnly");
            JSONArray allowed=new JSONArray();if(operatorOnly){allowed.put("operatorSourceIds");}
            else{allowed.put("goalSourceIds");if(structured&&!row.optBoolean("providerReportedOnly"))allowed.put("fitSourceIds").put("operatorSourceIds");}
            if(evaluation&&!operatorOnly)allowed.put("competenceEvaluationSourceIds").put("wholeGoalEvaluationSourceIds");
            String l=label.toLowerCase(java.util.Locale.ROOT),proposed="goalSourceIds";
            if(operatorOnly)proposed="operatorSourceIds";
            else if(evaluation&&l.matches("(?s).*(whole[- ]?goal|end[- ]?to[- ]?end|final[- ]?outcome|independent[- ]?goal).*"))proposed="wholeGoalEvaluationSourceIds";
            else if(evaluation&&l.matches("(?s).*(hold[- ]?out|validation|assessment|test[- ]?cases).*"))proposed="competenceEvaluationSourceIds";
            else if(structured&&!row.optBoolean("providerReportedOnly")&&l.matches("(?s).*(training|construction|fit[- ]?cases|examples).*"))proposed="fitSourceIds";
            else if(structured&&!row.optBoolean("providerReportedOnly")&&l.matches("(?s).*(operator|source[- ]?program|algorithm|mechanism).*"))proposed="operatorSourceIds";
            suggestion.getJSONArray(proposed).put(id);
            choices.put(new JSONObject().put("sourceId",id).put("sourceSha256",row.getString("sourceSha256")).put("sourceScopeDigest",row.getString("sourceScopeDigest"))
                .put("sourceKind",kind).put("label",label).put("allowedStudyRoles",allowed).put("suggestedStudyRole",proposed)
                .put("knownHistoricalSkillSource",previous).put("originalIndependentWitnessSha256s",row.optJSONArray("originalIndependentWitnessSha256s")==null?new JSONArray():row.getJSONArray("originalIndependentWitnessSha256s")).put("sourceRoleSuggestionNotIndependenceProof",true));
        }
        JSONObject evidenceIdentity=new JSONObject().put("sourceObservations",originals.observations).put("originalDocuments",originals.explanatoryDocuments)
            .put("sourceScopes",originals.scopes).put("skills",skills).put("projectCapsulePins",capPins).put("actualHostRevalidatedDurableExperienceWitnesses",reopened)
            .put("sourceDependencies",new JSONArray(roots)).put("hostEvidenceTaskDependencies",new JSONArray(works));
        if(relational.nativeOutcomeStudies.length()>0||!relational.nativeCaseCoverageComplete)evidenceIdentity.put("actualHostRevalidatedNativeOutcomeStudies",relational.nativeOutcomeStudies).put("actualHostNativeCaseCoverageTransportComplete",relational.nativeCaseCoverageComplete);
        JSONObject basis=new JSONObject().put("sourceAndSkillBasisDigest",pin(evidenceIdentity)).put("actualOriginalStudySources",choices)
            .put("suggestedSourcePartitions",suggestion).put("sourceDependencies",new JSONArray(roots)).put("hostEvidenceTaskDependencies",new JSONArray(works))
            .put("actualRetainedSkillCount",skills.length()).put("sourceTruthIndependentlyEstablished",false).put("externalEffectsAuthorized",false);
        return new GoalLearningInputs(originals,skills,projectCatalog,basis,reopened,relational.nativeOutcomeStudies,relational.nativeCaseCoverageComplete);
    }
    static JSONArray reviewedRelationalStudies(Context app,ControlCognitiveTasks ts,ControlCognitiveStore store,ControlNativeCognition cognition,JSONObject scope,JSONObject result,ControlNativeCognition.Kernel call)throws Exception{
        JSONArray selected=result.optJSONArray("actualIndependentRelationalMechanismStudies"),out=new JSONArray();if(selected==null||selected.length()==0)return out;
        // The acquired conditional rule does not depend on unrelated
        // later changes to the project's live executable skill corpus.
        // Reopen only the exact original reviewed source and partition
        // identity, then compare the receipt's full record-pointer manifest.
        Selected actual=select(app,ts,store,scope.getString("project"),scope.getString("conversation"),scope.getJSONArray("reviewedSourceRefs"),call,false);
        JSONArray live=relationalStudies(actual,scope.getJSONObject("studyPartitions"));
        for(int i=0;i<selected.length();i++){JSONObject x=selected.getJSONObject(i),report=x.optJSONObject("nativeIndependentRelationalAssessment");
            if(report==null||!(report.opt("generalizedRuleQualified") instanceof Boolean)||!"asterion.control.independently-qualified-relational-mechanism/1".equals(report.opt("schema"))||
                !Boolean.TRUE.equals(report.opt("exactFitHeldSourceAndInputDisjoint"))||!Boolean.FALSE.equals(report.opt("semanticTruthEstablished"))||!Boolean.FALSE.equals(report.opt("worldStateModified"))||!Boolean.FALSE.equals(report.opt("activationAuthorized"))||!Boolean.FALSE.equals(report.opt("externalEffectsAuthorized")))continue;
            boolean found=false;for(int j=0;j<live.length();j++){JSONObject y=live.getJSONObject(j);if(!x.getString("logicalRole").equals(y.getString("logicalRole")))continue;JSONArray ids=relationalSourceIdentity(y.getJSONArray("relationalSources"));found=pin(new JSONObject().put("sources",ids)).equals(x.getString("originalRelationalSourceBasisDigest"))&&ids.toString().equals(x.getJSONArray("originalSourceIdentities").toString());}
            if(!found)throw new SecurityException("Independent relational study exact original source pins changed.");out.put(x);
        }return out;
    }
    static JSONObject goalLearningBasis(Context app,ControlCognitiveTasks ts,ControlCognitiveStore store,ControlNativeCognition cognition,
            String project,String conversation,String objective,JSONArray selectedSources,ControlNativeCognition.Kernel call,boolean replayContracts)throws Exception{
        return goalLearningInputs(app,ts,store,cognition,project,conversation,objective,selectedSources,call,replayContracts).basis;
    }
    /** Exact selected study observations for explicit Work attachment. Only
     * the original fit and whole-goal outcome roles are reopened. */
    static JSONObject principleAttachmentInputs(Context app,ControlCognitiveTasks ts,ControlCognitiveStore store,ControlNativeCognition cognition,
            JSONObject scope,ControlNativeCognition.Kernel call)throws Exception{
        Selected actual=select(app,ts,store,scope.getString("project"),scope.getString("conversation"),scope.getJSONArray("reviewedSourceRefs"),call,false);
        JSONObject partition=scope.getJSONObject("studyPartitions");
        java.util.HashSet<String> selected=new java.util.HashSet<>();for(String role:new String[]{"fitSourceIds","wholeGoalEvaluationSourceIds"}){
            JSONArray ids=partition.getJSONArray(role);for(int i=0;i<ids.length();i++)selected.add(ids.getString(i));}
        JSONArray observations=new JSONArray(),scopes=new JSONArray(),choices=new JSONArray();long bytes=0;
        for(int i=0;i<actual.observations.length();i++){JSONObject row=actual.observations.getJSONObject(i);if(selected.contains(row.getString("sourceId"))){
            if(row.optBoolean("providerReportedOnly")||row.optBoolean("originalSourceOperatorOnly")||!Boolean.TRUE.equals(row.opt("originalSourceSelected"))||!Boolean.FALSE.equals(row.opt("externalEffectsAuthorized")))throw new SecurityException("Original source principle observation no longer eligible.");
            observations.put(row);bytes+=row.toString().getBytes(StandardCharsets.UTF_8).length;
            choices.put(new JSONObject().put("sourceId",row.getString("sourceId")).put("sourceSha256",row.getString("sourceSha256")).put("sourceScopeDigest",row.getString("sourceScopeDigest")));}}
        for(int i=0;i<actual.scopes.length();i++){JSONObject row=actual.scopes.getJSONObject(i);if(selected.contains(row.getString("sourceId")))scopes.put(row);}
        if(observations.length()!=selected.size()||scopes.length()!=selected.size()||bytes>2L*1024*1024)throw new SecurityException("Exact portable principle source observations exceed attachment scope.");
        return new JSONObject().put("basis",new JSONObject().put("actualOriginalStudySources",choices)).put("sourceObservations",observations).put("sourceScopes",scopes);
    }
    /** Locate exact originally supplied relational records, never synthesize
     * an outcome or turn an absent fact into a negative assessment. */
    private static void relationalRecords(Object data,String path,JSONArray selected,java.util.Map<String,JSONArray> found,int depth,int[] budget)throws Exception{
        if(depth>10||budget[0]--<=0)return;
        boolean allowed=selected==null;
        if(selected!=null)for(int i=0;i<selected.length();i++){String p=selected.getString(i);if(path.equals(p)||path.startsWith(p+"/"))allowed=true;}
        if(data instanceof JSONObject row){
            JSONObject outcome=row.optJSONObject("outcome");JSONArray args=outcome==null?null:outcome.optJSONArray("arguments");if(args==null&&outcome!=null)args=outcome.optJSONArray("args");
            if(allowed&&row.length()==3&&row.opt("id") instanceof String&&row.optJSONArray("facts")!=null&&outcome!=null&&outcome.opt("predicate") instanceof String pred&&args!=null){
                String key=pred+" / "+args.length();found.computeIfAbsent(key,k->new JSONArray()).put(path);return;
            }
            for(var keys=row.keys();keys.hasNext();){String k=keys.next();relationalRecords(row.get(k),path+"/"+k.replace("~","~0").replace("/","~1"),selected,found,depth+1,budget);}
        }else if(data instanceof JSONArray a)for(int i=0;i<a.length()&&budget[0]>0;i++)relationalRecords(a.get(i),path+"/"+i,selected,found,depth+1,budget);
    }
    private static JSONArray relationalStudies(Selected actual,JSONObject partitions)throws Exception{
        java.util.HashMap<String,String> roles=new java.util.HashMap<>();for(String role:new String[]{"fitSourceIds","competenceEvaluationSourceIds","wholeGoalEvaluationSourceIds"}){
            JSONArray ids=partitions.getJSONArray(role);for(int i=0;i<ids.length();i++)roles.put(ids.getString(i),role);
        }
        java.util.TreeMap<String,JSONArray> inventory=new java.util.TreeMap<>();java.util.HashSet<String> fitKinds=new java.util.HashSet<>();
        for(int i=0;i<actual.observations.length();i++){
            JSONObject source=actual.observations.getJSONObject(i);String root=source.getString("sourceId"),studyRole=roles.get(root);String partition="fitSourceIds".equals(studyRole)?"fit":"held";
            if(studyRole==null||source.optBoolean("providerReportedOnly")||source.optBoolean("originalSourceOperatorOnly")||!Boolean.TRUE.equals(source.opt("originalSourceSelected"))||!Boolean.FALSE.equals(source.opt("externalEffectsAuthorized")))continue;
            String text=source.optString("sourceJson",""),digest=source.getString("sourceSha256");if(text.isEmpty()||!sha(text).equals(digest))throw new SecurityException("Original relational source bytes changed.");
            Object raw=new org.json.JSONTokener(text).nextValue();java.util.TreeMap<String,JSONArray> records=new java.util.TreeMap<>();relationalRecords(raw,"",source.optJSONArray("selectedPointers"),records,0,new int[]{16000});
            for(var entry:records.entrySet()){
                if("fit".equals(partition))fitKinds.add(entry.getKey());
                inventory.computeIfAbsent(entry.getKey(),k->new JSONArray()).put(new JSONObject().put("sourceRoot",root).put("sourceSha256",digest).put("originalText",text)
                    .put("recordPointers",entry.getValue()).put("partition",partition).put("selectedOriginalStudyRole",studyRole).put("sourceScopeDigest",source.getString("sourceScopeDigest"))
                    .put("originalIndependentWitnessSha256s",source.optJSONArray("originalIndependentWitnessSha256s")==null?new JSONArray():source.getJSONArray("originalIndependentWitnessSha256s")));
            }
        }
        JSONArray studies=new JSONArray();for(var entry:inventory.entrySet()){
            if(!fitKinds.contains(entry.getKey())||studies.length()>=6)continue;
            JSONArray candidates=entry.getValue(),rows=new JSONArray();boolean componentHeld=false;
            for(int i=0;i<candidates.length();i++)if("competenceEvaluationSourceIds".equals(candidates.getJSONObject(i).opt("selectedOriginalStudyRole")))componentHeld=true;
            // Keep the whole-goal evaluation source reserved when a
            // separately reviewed component assessment already supplies
            // this relational target. Whole-goal fallback is terminal only.
            for(int i=0;i<candidates.length();i++){JSONObject row=candidates.getJSONObject(i);if(!componentHeld||!"wholeGoalEvaluationSourceIds".equals(row.opt("selectedOriginalStudyRole")))rows.put(row);}
            int f=0,h=0,fc=0,hc=0;long bytes=0;java.util.HashMap<String,String> lineage=new java.util.HashMap<>();boolean disjoint=true;
            for(int i=0;i<rows.length();i++){JSONObject row=rows.getJSONObject(i);String role=row.getString("partition");int count=row.getJSONArray("recordPointers").length();
                if("fit".equals(role)){f++;fc+=count;}else{h++;hc+=count;}bytes+=row.getString("originalText").getBytes(StandardCharsets.UTF_8).length;
                JSONArray pins=new JSONArray(row.getJSONArray("originalIndependentWitnessSha256s").toString()).put(row.getString("sourceSha256"));for(int j=0;j<pins.length();j++){String pin=pins.getString(j);String old=lineage.put(pin,role);if(old!=null&&!old.equals(role))disjoint=false;}}
            if(disjoint&&f>=2&&h>=1&&fc>=3&&hc>=2&&fc+hc<=256&&bytes<=4L*1024*1024)studies.put(new JSONObject().put("logicalRole",entry.getKey()).put("relationalSources",rows));
        }return studies;
    }
    private static JSONArray relationalSourceIdentity(JSONArray records)throws Exception{
        JSONArray ids=new JSONArray();for(int i=0;i<records.length();i++){JSONObject row=records.getJSONObject(i),copy=new JSONObject(row.toString());copy.remove("originalText");ids.put(copy);}return ids;
    }
    private static JSONArray acquireRelationalStudies(Selected actual,JSONObject partitions,ControlNativeCognition.Kernel call)throws Exception{
        JSONArray studies=relationalStudies(actual,partitions),out=new JSONArray();
        for(int i=0;i<studies.length();i++){
            JSONObject study=studies.getJSONObject(i);JSONArray sources=study.getJSONArray("relationalSources");JSONObject report;
            try{report=call.call(new JSONObject().put("operation","cognition.semantic.acquire").put("relationalSources",sources)
                .put("grant",new JSONObject().put("work",500_000L).put("memoryBytes",128L<<20)));}catch(InterruptedException stopped){throw stopped;}catch(IllegalArgumentException|IllegalStateException incomplete){String error=incomplete.getMessage();if(error==null||!(error.startsWith("E_EVALUATION:")||error.startsWith("E_TYPE:")||error.startsWith("E_INPUT:")||error.startsWith("E_RESOURCE:")))throw incomplete;out.put(new JSONObject().put("state","original-relational-study-not-qualified").put("logicalRole",study.getString("logicalRole")).put("reason","Original relational source extent or outcomes did not establish the required study.").put("externalEffectsAuthorized",false));continue;}
            if(!Boolean.FALSE.equals(report.opt("externalEffectsAuthorized")))throw new SecurityException("Original relational study unexpectedly claimed external authority.");
            if(Boolean.TRUE.equals(report.opt("generalizedRuleQualified"))&&!Boolean.FALSE.equals(report.opt("activationAuthorized")))throw new SecurityException("Relational study unexpectedly activated a rule.");
            JSONArray identities=relationalSourceIdentity(sources);
            out.put(new JSONObject().put("logicalRole",study.getString("logicalRole")).put("originalSourceIdentities",identities).put("originalRelationalSourceBasisDigest",pin(new JSONObject().put("sources",identities)))
                .put("nativeIndependentRelationalAssessment",report).put("hostExactOriginalRecordPointersAndPartitionsRevalidated",true).put("externalEffectsAuthorized",false));
        }return out;
    }
    static JSONObject goalLearningQuantum(Context app,ControlCognitiveTasks ts,ControlCognitiveStore store,ControlNativeCognition cognition,
            JSONObject scope,JSONObject checkpoint,JSONObject grant,ControlNativeCognition.Kernel call)throws Exception{
        String project=scope.getString("project"),conversation=scope.getString("conversation"),objective=scope.getString("originalObjective");
        JSONArray refs=scope.getJSONArray("reviewedSourceRefs");
        GoalLearningInputs actual=goalLearningInputs(app,ts,store,cognition,project,conversation,objective,refs,call,checkpoint==null);
        String basis=actual.basis.getString("sourceAndSkillBasisDigest");
        if(!basis.equals(scope.getString("sourceAndSkillBasisDigest"))||
            !ControlGoalLearningCycleWork.partitions(actual.basis,scope.getJSONObject("studyPartitions")).toString().equals(scope.getJSONObject("studyPartitions").toString()))
            throw new SecurityException("Original partitioned study source or retained capability scope changed.");
        JSONObject q=new JSONObject().put("operation",ControlGoalLearningCycleWork.NATIVE).put("objective",objective)
            .put("reviewedOriginalStudyScope",scope.getString("reviewDigest")).put("pureLocalStudyOnly",true)
            .put("sourceObservations",actual.originals.observations).put("sourceScopes",actual.originals.scopes)
            .put("originalExplanatoryDocuments",actual.originals.explanatoryDocuments).put("skills",actual.skills).put("actualCurrentRetainedProjectCapabilityPins",actual.projectCatalog.optJSONArray("capsulePins")==null?new JSONArray():actual.projectCatalog.getJSONArray("capsulePins")).put("actualHostRevalidatedDurableExperienceWitnesses",actual.durableExperience).put("actualHostRevalidatedNativeOutcomeStudies",actual.nativeOutcomeStudies).put("actualHostNativeCaseCoverageTransportComplete",actual.nativeCaseCoverageComplete)
            .put("studyPartitions",scope.getJSONObject("studyPartitions")).put("externalEffectsAuthorized",false)
            .put("grant",new JSONObject().put("memoryBytes",Math.min(128L<<20,grant==null?128L<<20:grant.optLong("memoryBytes",128L<<20)))
                .put("work",100_000L).put("steps",100_000L).put("primitiveWork",4_000_000L));
        if(checkpoint!=null){q.put("checkpoint",checkpoint);q.put("actualHostOriginalHistoricalRegressionSources",historicalNativeReplaySources(app,ts,store,project,conversation,actual.nativeOutcomeStudies,checkpoint,call));}
        JSONObject result=call.call(q);
        if(!"suspended".equals(result.optString("state"))&&Boolean.FALSE.equals(result.opt("externalEffectsAuthorized")))
            result.put("actualIndependentRelationalMechanismStudies",acquireRelationalStudies(actual.originals,scope.getJSONObject("studyPartitions"),call));
        GoalLearningInputs current=goalLearningInputs(app,ts,store,cognition,project,conversation,objective,refs,call,false);
        ControlProjectCompetence.validateCatalog(ts,store,project,actual.projectCatalog,call);
        if(!basis.equals(current.basis.getString("sourceAndSkillBasisDigest"))||!Boolean.FALSE.equals(result.opt("externalEffectsAuthorized"))||
            !Boolean.FALSE.equals(result.opt("activationAuthorized")))throw new SecurityException("Original unified goal study scope changed during local execution.");
        return result.put("sourceAndSkillBasisDigest",basis).put("sourceDependencies",actual.basis.getJSONArray("sourceDependencies"))
            .put("hostEvidenceTaskDependencies",actual.basis.getJSONArray("hostEvidenceTaskDependencies"));
    }

    private static String sourceSynthesisPin(Selected selected)throws Exception{
        return pin(new JSONObject().put("sourceObservations",selected.observations).put("sourceScopes",selected.scopes).put("originalExplanatoryDocuments",selected.explanatoryDocuments)
            .put("sourceDependencies",selected.sourceDependencies).put("hostEvidenceTaskDependencies",selected.evidenceDependencies));
    }
    static JSONObject sourceSynthesisBasis(Context app,ControlCognitiveTasks ts,ControlCognitiveStore store,String project,String conversation,
            JSONArray selectedSources,ControlNativeCognition.Kernel call,boolean replayContracts)throws Exception{
        Selected evidence=select(app,ts,store,project,conversation,selectedSources,call,replayContracts);requireCurrentOutcomeSources(evidence);
        if(evidence.observations.length()+evidence.explanatoryDocuments.length()==0)throw new SecurityException("No selected original source body can be synthesized.");
        return new JSONObject().put("sourceBasisDigest",sourceSynthesisPin(evidence)).put("sourceDependencies",evidence.sourceDependencies)
            .put("hostEvidenceTaskDependencies",evidence.evidenceDependencies);
    }
    static JSONObject sourceSynthesis(Context app,ControlCognitiveTasks ts,ControlCognitiveStore store,ControlNativeCognition cognition,
            JSONObject scope,JSONObject checkpoint,JSONObject workGrant,ControlNativeCognition.Kernel call)throws Exception{
        String project=scope.getString("project"),conversation=scope.getString("conversation"),objective=scope.getString("originalObjective");
        JSONArray refs=scope.getJSONArray("reviewedSourceRefs");
        Selected actual=select(app,ts,store,project,conversation,refs,call,true);requireCurrentOutcomeSources(actual);
        String basis=sourceSynthesisPin(actual);
        if(!basis.equals(scope.getString("sourceBasisDigest")))throw new SecurityException("Original source synthesis review changed.");
        // This independently constructed research method originates only
        // from the separately selected original sources. Ordinary dialogue
        // can subsequently transfer it with explicit retained-method pins.
        JSONObject q=new JSONObject().put("operation",ControlSourceSynthesisWork.NATIVE).put("objective",objective)
            .put("objectiveSource","reviewed-source-synthesis:"+scope.getString("reviewDigest")).put("sourceObservations",actual.observations)
            .put("sourceScopes",actual.scopes).put("originalExplanatoryDocuments",actual.explanatoryDocuments)
            .put("externalEffectsAuthorized",false).put("resumableDocumentConceptAcquisition",true)
            .put("grant",workGrant==null?new JSONObject().put("memoryBytes",128L<<20).put("work",100_000L).put("steps",100_000L):workGrant);
        if(checkpoint!=null)q.put("checkpoint",checkpoint);
        JSONObject catalog=ControlIntegrationServices.contextCatalog(app,"research "+objective,call);if(catalog!=null)q.put("catalog",catalog);
        JSONObject result=call.call(q);
        Selected current=select(app,ts,store,project,conversation,refs,call,false);
        if(!sourceSynthesisPin(current).equals(basis)||!Boolean.FALSE.equals(result.opt("externalEffectsAuthorized"))||
            !Boolean.FALSE.equals(result.opt("sourceTruthIndependentlyEstablished")))throw new SecurityException("Original source synthesis evidence changed.");
        return result.put("sourceBasisDigest",basis).put("sourceDependencies",actual.sourceDependencies).put("hostEvidenceTaskDependencies",actual.evidenceDependencies)
            .put("hostSourceSynthesisMethodInputsRevalidated",true).put("hostSelectedOriginalSourcesRevalidated",true);
    }

    /** Exact source-bound explanatory research preview, hypothesis comparison
     * and fresh evidence revision. This route never performs an intervention,
     * public fetch, or activation of a learned hypothesis as an action. */
    static JSONObject explanatoryResearch(Context app,ControlCognitiveTasks ts,ControlCognitiveStore store,ControlNativeCognition cognition,
            String project,String conversation,String objective,JSONArray selectedSources,JSONArray selectedResearch,JSONObject selectedStudy,
            String scopeDigest,JSONObject priorAgenda,JSONObject researchSkill,JSONArray selectedHypothesisSkills,ControlNativeCognition.Kernel call)throws Exception{
        return explanatoryResearch(app,ts,store,cognition,project,conversation,objective,selectedSources,selectedResearch,selectedStudy,scopeDigest,
            priorAgenda,researchSkill,selectedHypothesisSkills,null,call);
    }
    static JSONObject explanatoryResearch(Context app,ControlCognitiveTasks ts,ControlCognitiveStore store,ControlNativeCognition cognition,
            String project,String conversation,String objective,JSONArray selectedSources,JSONArray selectedResearch,JSONObject selectedStudy,
            String scopeDigest,JSONObject priorAgenda,JSONObject researchSkill,JSONArray selectedHypothesisSkills,JSONObject skillAssessmentCheckpoint,ControlNativeCognition.Kernel call)throws Exception{
        return explanatoryResearch(app,ts,store,cognition,project,conversation,objective,selectedSources,selectedResearch,selectedStudy,scopeDigest,
            priorAgenda,researchSkill,selectedHypothesisSkills,skillAssessmentCheckpoint,false,call);
    }
    static JSONObject explanatoryResearch(Context app,ControlCognitiveTasks ts,ControlCognitiveStore store,ControlNativeCognition cognition,
            String project,String conversation,String objective,JSONArray selectedSources,JSONArray selectedResearch,JSONObject selectedStudy,
            String scopeDigest,JSONObject priorAgenda,JSONObject researchSkill,JSONArray selectedHypothesisSkills,JSONObject skillAssessmentCheckpoint,
            boolean reviewedProjectMethodTransfer,ControlNativeCognition.Kernel call)throws Exception{
        if(project.isBlank()||conversation.isBlank()||objective.isBlank()||objective.length()>4096)
            throw new SecurityException("Original explanatory objective and current source scope required.");
        JSONObject ctx=cognition.reviewedContext(project,conversation);
        JSONObject discourse=ctx==null?null:ctx.optJSONObject("discourse");
        JSONObject skills=discourse==null?null:discourse.optJSONObject("nativeComputationSkillCatalog");
        if(skills==null)skills=new JSONObject();else skills=new JSONObject(skills.toString());
        // Reopen the current exact project capabilities before passing them
        // to native research, then revalidate these same pins after execution.
        JSONObject projectCatalog=ControlProjectCompetence.catalog(ts,store,project,objective,16,2L<<20,call);
        JSONObject projectCaps=projectCatalog.getJSONObject("capsules");
        for(var it=projectCaps.keys();it.hasNext();){String name=it.next();if(skills.has(name))throw new SecurityException("Ambiguous retained project competence alias.");skills.put(name,projectCaps.getJSONObject(name));}
        Selected evidence=select(app,ts,store,project,conversation,selectedSources,call,true);
        ResearchOrigins research=researchOrigins(ts,project,selectedResearch);
        JSONObject q=new JSONObject().put("operation","cognition.integration.hybrid_workflow.explanatory_research")
            .put("objective",objective).put("sourceObservations",evidence.observations).put("sourceScopes",evidence.scopes).put("originalExplanatoryDocuments",evidence.explanatoryDocuments)
            .put("sourceResearchStudies",research.studies).put("skills",skills).put("externalEffectsAuthorized",false)
            .put("grant",new JSONObject().put("memoryBytes",128L<<20).put("steps",100_000L).put("work",100_000L));
        JSONObject descriptiveCatalog=ControlIntegrationServices.contextCatalog(app,"research "+objective,call);
        if(descriptiveCatalog!=null)q.put("catalog",descriptiveCatalog);
        if(selectedStudy!=null){
            if(scopeDigest==null||!scopeDigest.matches("[0-9a-f]{64}"))throw new SecurityException("Exact original explanatory view review required.");
            q.put("selectedStudy",selectedStudy).put("scopeDigest",scopeDigest);
        }
        if(priorAgenda!=null)q.put("priorAgenda",priorAgenda);
        if(researchSkill!=null)q.put("researchSkill",researchSkill);
        if(reviewedProjectMethodTransfer&&researchSkill!=null)q.put("freshResearchObjectiveTransferReviewed",true);
        if(selectedHypothesisSkills!=null)q.put("selectedHypothesisSkills",selectedHypothesisSkills);
        if(skillAssessmentCheckpoint!=null)q.put("skillAssessmentCheckpoint",skillAssessmentCheckpoint);
        JSONObject result=call.call(q);
        Selected current=select(app,ts,store,project,conversation,selectedSources,call,false);
        ResearchOrigins currentResearch=researchOrigins(ts,project,selectedResearch);
        JSONObject newCtx=cognition.reviewedContext(project,conversation),newDiscourse=newCtx==null?null:newCtx.optJSONObject("discourse");
        JSONObject currentSkills=newDiscourse==null?null:newDiscourse.optJSONObject("nativeComputationSkillCatalog");
        if(currentSkills==null)currentSkills=new JSONObject();else currentSkills=new JSONObject(currentSkills.toString());
        ControlProjectCompetence.validateCatalog(ts,store,project,projectCatalog,call);
        cognition.validateReviewedContextPin(ctx,project,conversation);
        for(var it=projectCaps.keys();it.hasNext();){String name=it.next();if(currentSkills.has(name))throw new SecurityException("Ambiguous retained project competence alias during research.");currentSkills.put(name,projectCaps.getJSONObject(name));}
        if(!pin(skills).equals(pin(currentSkills))||!evidence.observations.toString().equals(current.observations.toString())
            ||!evidence.scopes.toString().equals(current.scopes.toString())||!evidence.explanatoryDocuments.toString().equals(current.explanatoryDocuments.toString())||!research.pins.toString().equals(currentResearch.pins.toString())
            ||!Boolean.FALSE.equals(result.opt("externalEffectsAuthorized")))
            throw new SecurityException("Current original explanatory evidence changed during investigation.");
        LinkedHashSet<String> dependencies=new LinkedHashSet<>();
        for(JSONArray source:new JSONArray[]{evidence.evidenceDependencies,research.dependencies})
            for(int i=0;i<source.length();i++)dependencies.add(source.getString(i));
        JSONArray capsulePins=projectCatalog.getJSONArray("capsulePins");
        for(int i=0;i<capsulePins.length();i++)dependencies.add(capsulePins.getJSONObject(i).getString("originTaskId"));
        LinkedHashSet<String> sourceDependencies=new LinkedHashSet<>();
        for(JSONArray source:new JSONArray[]{evidence.sourceDependencies,projectCatalog.getJSONArray("sourceDependencies")})
            for(int i=0;i<source.length();i++)sourceDependencies.add(source.getString(i));
        return result.put("sourceDependencies",new JSONArray(sourceDependencies)).put("hostEvidenceTaskDependencies",new JSONArray(dependencies))
            .put("actualCurrentRetainedProjectCapabilityPins",capsulePins)
            .put("hostSelectedOriginalSourcesRevalidated",true).put("interventionAuthorized",false);
    }

    /** Reopen exact settled native competence Work through its current
     * owner-reviewed lease. No original examples or held labels are copied
     * into ordinary context; only sealed actual qualifications/counterexamples. */
    /** Reopen exact original fit/held tables of the selected completed local
     * native relation computation. This authenticates a conditional concept
     * candidate, not a current fact or an already qualified canonical rule. */
    private static boolean acquiredRelationConceptCurrent(JSONObject acquisition,JSONObject bridge,Selected original)throws Exception{
        JSONObject b=bridge.optJSONObject("body"),candidate=acquisition.optJSONObject("constructionCandidate"),assessment=acquisition.optJSONObject("independentAssessment"),
            identity=acquisition.optJSONObject("actualProtectedMappedRelationalInputIdentityStudy"),outcome=acquisition.optJSONObject("actualUnifiedExperienceOutcome"),mapping=acquisition.optJSONObject("selectedMapping");
        if(b==null||candidate==null||assessment==null||identity==null||outcome==null||mapping==null||!"acquired-source-derived-workflow-competence".equals(acquisition.opt("state"))||
            !"asterion.control.independently-acquired-relational-concept-bridge/1".equals(b.opt("schema"))||!pin(b).equals(bridge.opt("digest"))||
            !Boolean.TRUE.equals(b.opt("actualIndependentWrapperBehaviorPassed"))||!Boolean.FALSE.equals(b.opt("actualPriorCanonicalRuleProgramIndependentlyQualified"))||
            !Boolean.TRUE.equals(b.opt("actualCurrentContextRequiresFreshBindingAndProof"))||!Boolean.TRUE.equals(b.opt("conditionalMechanismNotSemanticTruth"))||
            !Boolean.FALSE.equals(b.opt("historicalValuesRetained"))||!Boolean.FALSE.equals(b.opt("activationAuthorized"))||!Boolean.FALSE.equals(b.opt("externalEffectsAuthorized"))||
            !Boolean.TRUE.equals(assessment.opt("passed"))||!"evaluated".equals(assessment.opt("state"))||!candidate.optString("programDigest").equals(assessment.opt("programDigest"))||
            !candidate.optString("programDigest").equals(b.opt("actualSelectedNativeProgramDigest"))||!assessment.optString("resultDigest").equals(b.opt("actualIndependentAssessmentDigest"))||
            !assessment.optString("evidenceDigest").equals(b.opt("actualFrozenAssessmentEvidenceDigest"))||!identity.optString("digest").equals(b.opt("actualMappedInputIdentityProofDigest"))||
            !outcome.optString("digest").equals(b.opt("actualUnifiedExperienceOutcomeDigest")))return false;
        JSONObject frozen=candidate.optJSONObject("actualFrozenRelationalDonor"),idBody=identity.getJSONObject("body"),outBody=outcome.getJSONObject("body");
        if(frozen==null||!pin(idBody).equals(identity.opt("digest"))||!pin(outBody).equals(outcome.opt("digest"))||
            !Boolean.TRUE.equals(idBody.opt("actualIndependentMappedRelationInputsNovelWithinOriginalScope"))||!Boolean.TRUE.equals(outBody.opt("independentActualBehaviorPassed"))||
            !frozen.optString("sourceWitnessDigest").equals(b.opt("actualOriginalSourceWitnessDigest"))||!frozen.optString("programContentSha256").equals(b.opt("actualSelectedNativeProgramContentSha256")))return false;
        java.util.Set<String> fit=new java.util.HashSet<>(),held=new java.util.HashSet<>(),sourceRoots=new java.util.HashSet<>();
        for(String k:new String[]{"constructionContentPins","independentHeldContentPins","originalSourceDependencies"}){
            JSONArray a=b.getJSONArray(k),expected=outBody.getJSONArray(k.equals("constructionContentPins")?"originalConstructionSourcePins":k.equals("independentHeldContentPins")?"originalIndependentSourcePins":"sourceDependencies");
            java.util.Set<String> got=new java.util.HashSet<>(),want=new java.util.HashSet<>();for(int j=0;j<a.length();j++)got.add(a.getString(j));for(int j=0;j<expected.length();j++)want.add(expected.getString(j));if(got.isEmpty()||!got.containsAll(want)||k.equals("originalSourceDependencies")&&!got.equals(want))return false;
            (k.equals("constructionContentPins")?fit:k.equals("independentHeldContentPins")?held:sourceRoots).addAll(got);
        }
        if(!java.util.Collections.disjoint(fit,held))return false;
        JSONArray identities=b.optJSONArray("actualOriginalSourceIdentities");
        java.util.Map<String,JSONObject> byRoot=new java.util.HashMap<>();
        if(identities!=null){for(int j=0;j<identities.length();j++){JSONObject r=identities.getJSONObject(j);String root=r.getString("sourceRoot"),partition=r.getString("partition");
            if(!sourceRoots.contains(root)||byRoot.put(root,r)!=null||!java.util.Set.of("fit","held").contains(partition))return false;
            java.util.Set<String> pins="held".equals(partition)?held:fit;
            if(!pins.contains(r.getString("sourceSha256"))||!pins.contains(r.getString("sourceScopeDigest")))return false;
            JSONArray upstream=r.getJSONArray("originalIndependentWitnessSha256s");for(int k=0;k<upstream.length();k++)if(!pins.contains(upstream.getString(k)))return false;}
            if(!byRoot.keySet().equals(sourceRoots))return false;
        }
        for(boolean independent:new boolean[]{false,true}){
            JSONArray tables=mapping.optJSONArray(independent?"evaluationTables":"fitTables");if(tables==null)tables=new JSONArray().put(mapping.getJSONObject(independent?"evaluationTable":"fitTable"));
            java.util.Set<String> pins=independent?held:fit;
            if(tables.length()==0)return false;for(int j=0;j<tables.length();j++){JSONObject table=tables.getJSONObject(j);boolean exact=false;
                for(int k=0;k<original.observations.length();k++){JSONObject row=original.observations.getJSONObject(k);if(table.optString("sourceId").equals(row.opt("sourceId"))&&table.optString("sourceSha256").equals(row.opt("sourceSha256"))&&(table.optString("scopeDigest").equals(row.opt("sourceScopeDigest"))||mapping.has("actualOrdinaryFailureCurriculumDigest")&&table.optString("scopeDigest").equals(ordinaryDocumentScope(row)))){exact=true;break;}}
                if(!exact||!sourceRoots.contains(table.getString("sourceId"))||!pins.contains(table.getString("sourceSha256")))return false;
                if(identities!=null){JSONObject id=byRoot.get(table.getString("sourceId"));if(id==null||!table.getString("sourceSha256").equals(id.opt("sourceSha256"))||!table.getString("scopeDigest").equals(id.opt("sourceScopeDigest"))||!(independent?"held":"fit").equals(id.opt("partition")))return false;}

            }
        }
        // Every held case was actually evaluated on the frozen program.
        JSONArray results=assessment.getJSONArray("results"),ids=idBody.getJSONArray("actualMappedIndependentInputWitnesses");if(results.length()!=ids.length()||results.length()<2)return false;
        java.util.Set<String> observed=new java.util.HashSet<>();int positive=0;
        for(int j=0;j<results.length();j++){JSONObject r=results.getJSONObject(j);if(!Boolean.TRUE.equals(r.opt("passed"))||!observed.add(r.getString("observation")))return false;boolean exact=false;
            for(int k=0;k<ids.length();k++){JSONObject id=ids.getJSONObject(k);if(r.optString("observation").equals(id.opt("originalCaseId"))&&r.optString("sourceRoot").equals(id.opt("originalSourceRoot"))){exact=true;break;}}
            if(!exact)return false;Object actual=r.opt("actual");if(Boolean.TRUE.equals(actual)||actual instanceof JSONArray a&&a.length()>0)positive++;
        }
        return positive>0&&positive==b.optLong("actualSupportingConditionalCount")&&b.optLong("actualContraryConditionalCount",-1)==0;
    }
    static JSONObject reviewedContinualExperienceAttachment(Context app,ControlCognitiveTasks ts,ControlCognitiveStore store,ControlNativeCognition cognition,
            ControlWorkEvidence.Lease lease,ControlNativeCognition.Kernel call)throws Exception{
        JSONObject req=lease.request();String op=req.optString("operation");
        boolean unified=ControlGoalLearningCycleWork.OP.equals(op),component=ControlCompetenceAcquisitionWork.OP.equals(op),lab=ControlMeasurementLabWork.OPERATION.equals(op);
        if(ControlSourceSynthesisWork.OP.equals(op)){
            JSONObject stable=new JSONObject(req.toString());for(String key:new String[]{"requestId","grant","memoryBytes","checkpoint"})stable.remove(key);ControlSourceSynthesisWork.requireAdmitted(stable);JSONObject task=ts.task(lease.id()),full=task==null?null:task.optJSONObject("result");if(full==null||!lease.current()||!lease.digest().equals(pin(full))||!Boolean.TRUE.equals(full.opt("complete"))||!Boolean.TRUE.equals(full.opt("hostSelectedOriginalSourcesRevalidated"))||!Boolean.FALSE.equals(full.opt("externalEffectsAuthorized")))return null;
            JSONObject body=full.optJSONObject("body"),study=body==null?full.optJSONObject("actualGeneralizedDocumentExplanationStudy"):body.optJSONObject("actualGeneralizedDocumentExplanationStudy");if(study==null)return null;
            JSONObject scope=req.getJSONObject("reviewedSourceSynthesis");Selected original=select(app,ts,store,lease.project(),scope.getString("conversation"),scope.getJSONArray("reviewedSourceRefs"),call,true);if(!scope.getString("sourceBasisDigest").equals(sourceSynthesisPin(original))||!scope.getString("reviewDigest").equals(full.opt("reviewedSourceSynthesisScopeDigest")))throw new SecurityException("Selected original document explanation Work scope changed.");
            JSONObject one=new JSONObject().put("documentExplanationStudy",study).put("originalExplanatoryDocuments",original.explanatoryDocuments).put("sourceScopes",original.scopes).put("hostSelectedOriginalSourcesRevalidated",true).put("externalEffectsAuthorized",false);
            if(one.toString().getBytes(StandardCharsets.UTF_8).length>2L*1024*1024)return null;if(!lease.current())throw new SecurityException("Selected original document explanation revoked.");
            return new JSONObject().put("schema","asterion.control.reviewed-work-continual-experience-attachment/1").put("taskId",lease.id()).put("resultDigest",lease.digest()).put("actualNativeIndependentOutcomes",new JSONArray()).put("actualIndependentRelationalMechanismStudies",new JSONArray()).put("actualIndependentDocumentExplanationStudies",new JSONArray().put(one)).put("hostSelectedOriginalSourcesRevalidated",true).put("historicalValuesAreNotInvocationDefaults",true).put("activationAuthorized",false).put("externalEffectsAuthorized",false);
        }
        if(!unified&&!component&&!lab)return null;
        if(unified)ControlGoalLearningCycleWork.requireAdmitted(req);else if(component)ControlCompetenceAcquisitionWork.requireAdmitted(req);
        JSONObject task=ts.task(lease.id()),full=task==null?null:task.optJSONObject("result");
        if(full==null||!lease.current()||!lease.digest().equals(pin(full))||!(lab?Boolean.TRUE.equals(full.opt("hostOriginalLaboratorySourcesRevalidated")):Boolean.TRUE.equals(full.opt("hostOriginalCompetenceSourcesRevalidated")))||
            !Boolean.TRUE.equals(full.opt("complete"))||!Boolean.FALSE.equals(full.opt("externalEffectsAuthorized")))return null;
        JSONObject r=full.optJSONObject("nativeContinuationResult");if(r==null)r=full;
        JSONArray candidates=new JSONArray().put(r),relational=new JSONArray();
        if(unified){
            if(!Boolean.TRUE.equals(full.opt("hostWholeGoalLearningStudySourcePartitionsRevalidated")))throw new SecurityException("Original independently partitioned Work scope changed.");
            JSONObject scope=req.getJSONObject("reviewedGoalLearningCycle");
            if(!scope.getString("reviewDigest").equals(full.opt("reviewedUnifiedGoalStudyScopeDigest"))||!scope.getString("sourceAndSkillBasisDigest").equals(full.opt("sourceAndSkillBasisDigest")))throw new SecurityException("Selected native study scope changed.");
            if(r.optJSONObject("nextOriginalStudyRequirement")!=null)candidates.put(r.getJSONObject("nextOriginalStudyRequirement"));
            for(String key:new String[]{"actualSourceDerivedCompetenceAcquisitions","actualSourceDerivedTransitionCompetenceAcquisitions"}){JSONArray rows=r.optJSONArray(key);if(rows!=null)for(int j=0;j<rows.length();j++)if(rows.optJSONObject(j)!=null)candidates.put(rows.getJSONObject(j));}
            relational=reviewedRelationalStudies(app,ts,store,cognition,scope,full,call);
        }else if(lab){relational=ControlMeasurementLabWork.reviewedRelationalStudies(store,req,full);}
        else if(!req.getJSONObject("reviewedCompetenceAcquisition").getString("reviewDigest").equals(full.opt("reviewedCompetenceAcquisitionScopeDigest")))throw new SecurityException("Selected competence acquisition scope changed.");
        // An alternative native carrier is evidence only when the exact
        // admitted Work froze it before current independent outcomes and
        // compared both on the same original assessment. It is not a new
        // selectable skill, nor a license to run unrelated source Work.
        int originalCandidateCount=candidates.length();for(int i=0;i<originalCandidateCount;i++){JSONObject acquisition=candidates.getJSONObject(i),wrapped=acquisition.optJSONObject("actualAcquisition");if(wrapped!=null)acquisition=wrapped;
            JSONArray alternatives=acquisition.optJSONArray("actualIndependentlyComparedFitPortfolioCarrierOutcomes");if(alternatives==null||alternatives.length()==0)continue;
            JSONObject comparison=acquisition.optJSONObject("actualFrozenFitPortfolioComparison"),proof=comparison==null?null:comparison.optJSONObject("body"),selected=acquisition.optJSONObject("actualUnifiedExperienceOutcome"),selectedBody=selected==null?null:selected.optJSONObject("body");
            if(alternatives.length()!=1||proof==null||selectedBody==null||!comparison.optString("digest").matches("[a-f0-9]{64}")||!"asterion.control.independently-compared-frozen-native-fit-portfolio/1".equals(proof.opt("schema"))||
                !Boolean.TRUE.equals(proof.opt("allAlternativesFrozenBeforeIndependentOutcomes"))||!Boolean.TRUE.equals(proof.opt("actualSameExternalInputRoleContract"))||!Boolean.FALSE.equals(proof.opt("independentOutcomeLabelsFedBackIntoConstruction"))||
                !Boolean.FALSE.equals(proof.opt("priorActiveCompetenceReplacementAuthorized"))||!Boolean.FALSE.equals(proof.opt("activationAuthorized"))||!Boolean.FALSE.equals(proof.opt("externalEffectsAuthorized"))||
                !selectedBody.optString("nativeProgramDigest").equals(proof.opt("actualSelectedProgramDigest"))||!selectedBody.optString("actualNativeAssessmentDigest").equals(proof.opt("actualSelectedIndependentResultDigest"))||!selectedBody.optString("actualFrozenAssessmentEvidenceDigest").equals(proof.opt("actualExactSameFreshIndependentEvidenceDigest")))throw new SecurityException("Original independently compared frozen native fit portfolio changed.");
            boolean selectedPrimary=proof.getString("actualSelectedProgramDigest").equals(proof.getString("actualPrimaryProgramDigest"));String otherProgram=proof.getString(selectedPrimary?"actualAlternativeProgramDigest":"actualPrimaryProgramDigest"),otherResult=proof.getString(selectedPrimary?"actualAlternativeIndependentResultDigest":"actualPrimaryIndependentResultDigest");
            JSONObject alternative=alternatives.getJSONObject(0),ab=alternative.getJSONObject("body");if(otherProgram.equals(proof.opt("actualSelectedProgramDigest"))||!otherProgram.equals(ab.opt("nativeProgramDigest"))||!otherResult.equals(ab.opt("actualNativeAssessmentDigest"))||
                !proof.getString("actualExactSameFreshIndependentEvidenceDigest").equals(ab.opt("actualFrozenAssessmentEvidenceDigest"))||!pin(new JSONObject().put("fit",selectedBody.getJSONArray("originalConstructionSourcePins")).put("held",selectedBody.getJSONArray("originalIndependentSourcePins"))).equals(pin(new JSONObject().put("fit",ab.getJSONArray("originalConstructionSourcePins")).put("held",ab.getJSONArray("originalIndependentSourcePins")))))throw new SecurityException("Original source-disjoint alternative carrier assessment changed.");
            candidates.put(new JSONObject().put("actualUnifiedExperienceOutcome",alternative));
        }
        java.util.HashSet<String> seen=new java.util.HashSet<>();JSONArray outcomes=new JSONArray();JSONArray bridges=new JSONArray();Selected conceptOriginals=null;java.util.HashSet<String> seenBridges=new java.util.HashSet<>();
        for(int i=0;i<candidates.length();i++){JSONObject c=candidates.getJSONObject(i),outcome=c.optJSONObject("actualUnifiedExperienceOutcome");
            if(outcome==null){JSONObject wrapped=c.optJSONObject("actualAcquisition");if(wrapped!=null)outcome=wrapped.optJSONObject("actualUnifiedExperienceOutcome");}
            JSONObject b=outcome==null?null:outcome.optJSONObject("body");if(b==null||!"asterion.control.unified-native-experience-outcome/1".equals(b.opt("schema"))||!Boolean.TRUE.equals(b.opt("actualEvaluationEstablished"))||
               !Boolean.FALSE.equals(b.opt("historicalValuesRetained"))||!Boolean.FALSE.equals(b.opt("externalEffectsAuthorized"))||
               !outcome.optString("digest").matches("[a-f0-9]{64}")||!seen.add(outcome.getString("digest")))continue;
            boolean passed=Boolean.TRUE.equals(b.opt("independentActualBehaviorPassed")),failed=Boolean.TRUE.equals(b.opt("independentActualBehaviorFailed"));if(passed==failed)continue;
            outcomes.put(outcome);
            JSONObject acquisition=c.optJSONObject("actualAcquisition");if(acquisition==null)acquisition=c;
            JSONObject bridge=acquisition.optJSONObject("actualAcquiredRelationalConceptBridge");
            if(bridge!=null&&!lab&&seenBridges.add(bridge.getString("digest"))){
                if(conceptOriginals==null){JSONObject scope=req.getJSONObject(unified?"reviewedGoalLearningCycle":"reviewedCompetenceAcquisition");conceptOriginals=select(app,ts,store,lease.project(),scope.getString("conversation"),scope.getJSONArray("reviewedSourceRefs"),call,false);if(component&&scope.optJSONObject("reviewedOrdinaryFailureCurriculum")!=null)ordinaryDocumentRevisions(store,lease.project(),conceptOriginals);}
                if(!acquiredRelationConceptCurrent(acquisition,bridge,conceptOriginals))throw new SecurityException("Selected source-acquired relation computation qualification changed.");
                bridges.put(bridge);
            }
        }
        if(outcomes.length()==0&&relational.length()==0)return null;
        if(!lease.current())throw new SecurityException("Selected original Work revoked while retaining experience.");
        return new JSONObject().put("schema","asterion.control.reviewed-work-continual-experience-attachment/1").put("taskId",lease.id()).put("resultDigest",lease.digest())
            .put("actualNativeIndependentOutcomes",outcomes).put("actualIndependentRelationalMechanismStudies",relational).put("actualAcquiredRelationalConceptBridges",bridges)
            .put("hostSelectedOriginalSourcesRevalidated",true).put("historicalValuesAreNotInvocationDefaults",true).put("activationAuthorized",false).put("externalEffectsAuthorized",false);
    }
    private static JSONArray settledProgress(ControlCognitiveTasks ts,String project,String conversation,JSONArray selectedWork)throws Exception{
        if(selectedWork.length()>32)throw new SecurityException("Select at most 32 original progress results.");
        JSONArray out=new JSONArray();LinkedHashSet<String> seen=new LinkedHashSet<>();
        for(int i=0;i<selectedWork.length();i++){
            JSONObject ref=selectedWork.getJSONObject(i);
            String id=ref.getString("taskId"),resultPin=ref.getString("resultPin");
            if(!seen.add(id)||!ts.reviewedResultCurrent(id,resultPin,project,conversation))
                throw new SecurityException("A selected original progress result changed or is no longer available.");
            JSONObject task=ts.task(id),r=task.getJSONObject("result");
            if(!pin(r).equals(resultPin)||!Boolean.FALSE.equals(r.opt("externalEffectsAuthorized")))
                throw new SecurityException("The selected progress result is not an exact settled local observation.");
            JSONObject row=new JSONObject().put("taskId",id).put("resultPin",resultPin)
                .put("resultSchema",r.optString("schema")).put("reportedState",r.optString("state"))
                .put("reportedComplete",r.optBoolean("complete")||r.optBoolean("objectiveComplete"))
                .put("selectedOriginalWorkRevalidated",true).put("externalEffectsAuthorized",false)
                .put("producerClaimUsedAsOutcomeEvidence",false).put("independentOutcomeEvidenceEstablished",false);
            if(Boolean.TRUE.equals(r.opt("editableDocumentTextReadbackVerified"))&&Boolean.TRUE.equals(r.opt("originalObservationsReplayed"))){
                row.put("actualEditableDocumentEncoded",true).put("originalSourceEvidenceRevalidated",true);
                JSONObject acquired=r.optJSONObject("sourceWorkSkill");
                if(acquired!=null)row.put("sourceWorkSkillDigest",acquired.optString("digest"));
                JSONArray artifacts=r.optJSONArray("generatedArtifacts");
                if(artifacts!=null)for(int j=0;j<artifacts.length();j++){
                    JSONObject a=artifacts.getJSONObject(j);
                    if("original-service-knowledge.json".equals(a.optString("filename")))row.put("knowledgeArtifactDigest",a.optString("sha256"));
                }
            }
            if("asterion.control.independent-project-observation-assessment/1".equals(r.optString("schema"))
                &&"completed-original-dataset-comparison".equals(r.optString("state"))){
                row.put("observedBehaviourDisagreementCount",r.optLong("disagreedInputs",0))
                    .put("contradictoryOriginalObservations",r.optLong("internallyInconsistentObservedInputs",0));
            }
            if("asterion.control.frozen-skill-blind-measured-assessment/1".equals(r.optString("schema"))
                &&"completed-local-blind-experiment".equals(r.optString("state")))
                row.put("blindMeasuredExperimentReported",true);
            if("acquired-source-derived-workflow-competence".equals(r.optString("state"))
                &&Boolean.TRUE.equals(r.opt("sourceDisjointEvaluationPassed"))&&r.optJSONObject("capsule")!=null&&r.optJSONObject("independentAssessment")!=null){
                row.put("sourceDisjointSkillAssessmentReported",true).put("portableSkillDigest",r.getJSONObject("capsule").optString("digest"))
                    .put("independentAssessmentReceiptDigest",pin(r.getJSONObject("independentAssessment")));
            }
            if("competence-independent-evaluation-failed".equals(r.optString("state"))&&r.optJSONObject("failureLearningReceipt")!=null){
                JSONObject f=r.getJSONObject("failureLearningReceipt"),b=f.optJSONObject("body"),m=r.optJSONObject("selectedMapping");
                if(b!=null&&"asterion.control.original-competence-failure/1".equals(b.optString("schema"))&&f.optString("digest").matches("[0-9a-f]{64}")){
                    row.put("actualFailedCompetenceLearningBasis",new JSONObject().put("failureLearningReceiptDigest",f.getString("digest"))
                        .put("originalGoalDigest",b.optString("goalDigest")).put("originalObjective",b.optString("originalObjective"))
                        .put("failedCandidateDigest",b.optString("failedCandidateDigest")).put("originalStableRoleObligation",b.optJSONObject("originalStableRoleObligation")==null?JSONObject.NULL:b.getJSONObject("originalStableRoleObligation")).put("originalFieldRole",m==null?"":m.optString("fieldRole"))
                        .put("previousOriginalFitWitnessPins",b.optJSONObject("previousFitTable")==null?JSONObject.NULL:b.getJSONObject("previousFitTable").optJSONArray("originalIndependentWitnessSha256s"))
                        .put("previousOriginalEvaluationWitnessPins",b.optJSONObject("previousEvaluationTable")==null?JSONObject.NULL:b.getJSONObject("previousEvaluationTable").optJSONArray("originalIndependentWitnessSha256s"))
                        .put("previousFitSourceSha256",b.optJSONObject("previousFitTable")==null?"":b.getJSONObject("previousFitTable").optString("sourceSha256"))
                        .put("previousEvaluationSourceSha256",b.optJSONObject("previousEvaluationTable")==null?"":b.getJSONObject("previousEvaluationTable").optString("sourceSha256"))
                        .put("freshIndependentAssessmentRequired",true));
                }
            }
            JSONObject body=r.optJSONObject("body"),research=body==null?null:body.optJSONObject("reusableResearchSkill");
            if(research!=null)row.put("researchSkillDigest",research.optString("digest"));
            if(body!=null&&"asterion.control.original-source-research-synthesis/1".equals(body.optString("schema"))&&
                "source-synthesis-original-evidence-reviewed".equals(r.optString("state"))&&Boolean.TRUE.equals(r.opt("hostSelectedOriginalSourcesRevalidated"))){
                JSONObject method=body.optJSONObject("portableMethodCandidate");
                if(method!=null)row.put("sourceSynthesisMethodDigest",method.optString("digest"));
                JSONArray gaps=body.optJSONArray("nextResearchObjectives"),selected=new JSONArray();
                if(gaps!=null)for(int j=0;j<Math.min(12,gaps.length());j++){JSONObject gap=gaps.getJSONObject(j);
                    selected.put(new JSONObject().put("facetId",gap.optString("facetId")).put("originalFacet",gap.optString("originalFacet"))
                        .put("nextOriginalResearchObjective",gap.optString("nextOriginalResearchObjective")).put("reason",gap.optString("reason")));}
                row.put("sourceSynthesisBasisDigest",r.optString("sourceBasisDigest")).put("actualOriginalResearchGaps",selected);
            }
            // Only exact stored outcomes from recognized original differential
            // evaluation routes enter strategy revision. Diagnostic strings
            // are observations, never executed or treated as requirements.
            JSONArray actualFailures=new JSONArray();
            if("asterion.control.self-upgrade-worker-assessment/1".equals(r.optString("schema"))&&r.optString("actualWorkerReceiptSha256").matches("[0-9a-f]{64}")){
                JSONArray diagnostics=r.optJSONArray("actualOutstandingWorkerDiagnostics");
                if(diagnostics!=null)for(int j=0;j<Math.min(12,diagnostics.length());j++){JSONObject d=diagnostics.getJSONObject(j);
                    if(!(d.opt("actualCandidateExitCode") instanceof Number)||d.optInt("actualCandidateExitCode")==0)continue;
                    actualFailures.put(new JSONObject().put("kind","actual-worker-verification-failure").put("originalBehaviorRole",d.optString("verificationProfile","original verification profile"))
                        .put("actualCandidateExitCode",d.getInt("actualCandidateExitCode")).put("actualBaselineExitCode",d.optInt("actualBaselineExitCode"))
                        .put("actualDiagnosticSha256",sha(d.optString("originalCandidateDiagnosticText"))).put("actualWorkerReceiptSha256",r.getString("actualWorkerReceiptSha256"))
                        .put("originalSourceUpgradeTransport",d.optString("sourceUpgradeTransport")));}
                JSONArray cases=r.optJSONArray("actualOutstandingIndependentBehaviorObjectives");
                if(cases!=null)for(int j=0;j<Math.min(12,cases.length());j++){JSONObject x=cases.getJSONObject(j);
                    JSONArray outcomes=x.optJSONArray("actualCandidateUnmetOriginalOutcomes"),paths=new JSONArray();
                    if(outcomes!=null)for(int k=0;k<Math.min(8,outcomes.length());k++){String path=outcomes.getJSONObject(k).optString("originalObservablePointer");if(path.startsWith("/")&&path.length()<=512)paths.put(path);}
                    actualFailures.put(new JSONObject().put("kind","actual-independent-behavior-failure").put("originalBehaviorRole",x.optString("domain")+" / "+x.optString("originalCaseId"))
                        .put("originalCaseId",x.optString("originalCaseId")).put("originalOutcomePointers",paths).put("actualCaseEvidenceDigest",pin(x))
                        .put("actualWorkerReceiptSha256",r.getString("actualWorkerReceiptSha256")));}
                JSONArray continuity=r.optJSONArray("actualOutstandingCrossVersionConversationContinuity");
                if(continuity!=null)for(int j=0;j<Math.min(8,continuity.length());j++){JSONObject x=continuity.getJSONObject(j);
                    actualFailures.put(new JSONObject().put("kind","actual-cross-version-context-continuity-failure").put("originalBehaviorRole","conversation continuity / "+x.optString("caseId"))
                        .put("originalCaseId",x.optString("caseId")).put("actualCaseEvidenceDigest",pin(x)).put("actualWorkerReceiptSha256",r.getString("actualWorkerReceiptSha256")));}
            }
            if("whole-workflow-revision-not-qualified".equals(r.optString("state"))&&r.optJSONObject("originalOutcomeAssessment")!=null){
                JSONArray trials=r.optJSONArray("actualFullGraphDifferentialReceipts");
                if(trials!=null)for(int j=0;j<Math.min(12,trials.length());j++){JSONObject trial=trials.getJSONObject(j);
                    JSONArray comparisons=trial.optJSONArray("originalOutcomeComparisons");if(comparisons==null)continue;
                    for(int k=0;k<Math.min(8,comparisons.length());k++){JSONObject x=comparisons.getJSONObject(k);
                        if(!Boolean.FALSE.equals(x.opt("candidateMatched")))continue;
                        actualFailures.put(new JSONObject().put("kind","actual-whole-workflow-original-outcome-failure")
                            .put("originalBehaviorRole",x.optString("originalOutcomeRole",x.optString("outputPath","original workflow output")))
                            .put("originalInputSha256",trial.optString("originalInputSha256")).put("actualOriginalComparisonDigest",pin(x))
                            .put("actualDifferentialReceiptDigest",pin(trial)).put("actualPreviouslyCorrectBehaviorRegressed",x.optBoolean("baselineMatched")));}
                }
            }
            if(actualFailures.length()>0)row.put("actualOriginalFailureBasis",actualFailures);
            // Exact selected Work is current; a nested native result may
            // supply an actual frozen source-disjoint assessment, but only
            // when its existing host source admission was completed.
            JSONObject nativeResult=r.optJSONObject("nativeContinuationResult");if(nativeResult==null)nativeResult=r;
            JSONObject mapping=nativeResult.optJSONObject("selectedMapping"),unified=nativeResult.optJSONObject("actualUnifiedExperienceOutcome");
            JSONObject ub=unified==null?null:unified.optJSONObject("body");
            String originalObjective=mapping==null?nativeResult.optString("originalObjective"):mapping.optString("originalObjective");
            if(!originalObjective.isBlank())row.put("actualOriginalWorkObjectiveDigest",sha(originalObjective));
            if(mapping!=null)row.put("actualOriginalWorkRoleObligation",new JSONObject().put("logicalRole",mapping.optString("fieldRole")).put("goalDigest",mapping.optString("goalDigest")));
            boolean admitted=Boolean.TRUE.equals(r.opt("hostSelectedOriginalSourcesRevalidated"))||Boolean.TRUE.equals(r.opt("hostOriginalCompetenceSourcesRevalidated"));
            if(admitted&&ub!=null&&"asterion.control.unified-native-experience-outcome/1".equals(ub.opt("schema"))&&unified.optString("digest").matches("[0-9a-f]{64}")
                &&Boolean.TRUE.equals(ub.opt("actualEvaluationEstablished"))&&Boolean.FALSE.equals(ub.opt("historicalValuesRetained"))&&Boolean.FALSE.equals(ub.opt("externalEffectsAuthorized"))){
                // Native experience kernel replays the exact body seal and
                // fit/held lineage; this flag identifies the host-selected
                // original independently assessed source context only.
                row.put("actualUnifiedExperienceOutcome",unified).put("actualUnifiedOutcomeHostRevalidated",true);
                JSONObject cap=nativeResult.optJSONObject("capsule");
                if(cap!=null&&cap.optString("digest").equals(ub.optString("mechanismArtifactDigest"))&&Boolean.TRUE.equals(ub.opt("independentActualBehaviorPassed"))&&Boolean.TRUE.equals(nativeResult.opt("sourceDisjointEvaluationPassed"))){
                    row.put("portableSkillDigest",cap.getString("digest")).put("sourceDisjointSkillAssessmentReported",true);
                    JSONObject assessment=nativeResult.optJSONObject("independentAssessment");if(assessment!=null)row.put("independentAssessmentReceiptDigest",pin(assessment));
                }
            }
            JSONObject failedBasis=row.optJSONObject("actualFailedCompetenceLearningBasis");
            if(failedBasis!=null){
                JSONObject stable=failedBasis.optJSONObject("originalStableRoleObligation");
                if(stable!=null)row.put("actualOriginalWorkObjectiveDigest",stable.optString("originalObjectiveSha256"))
                    .put("actualOriginalWorkRoleObligation",new JSONObject().put("logicalRole",stable.optString("goalLogicalRole",failedBasis.optString("originalFieldRole"))).put("goalDigest",failedBasis.optString("originalGoalDigest")));
            }
            if("completed-typed-relational-experiment".equals(r.optString("state"))&&Boolean.TRUE.equals(r.opt("hostOriginalLaboratorySourcesRevalidated"))){
                JSONArray exact=r.optJSONArray("actualIndependentRelationalMechanismStudies"),comparisons=new JSONArray();
                for(int j=0;exact!=null&&j<exact.length();j++){JSONObject study=exact.getJSONObject(j),report=study.optJSONObject("nativeIndependentRelationalAssessment");if(report==null||!Boolean.TRUE.equals(report.opt("exactFitHeldSourceAndInputDisjoint"))||!Boolean.FALSE.equals(report.opt("heldOutcomesUsedToSelectOrFitMechanism")))continue;
                    JSONArray assessments=report.optJSONArray("independentAssessment");int yes=0,no=0;
                    for(int k=0;assessments!=null&&k<assessments.length();k++)if(assessments.getJSONObject(k).optBoolean("allIndependentlyObservedHeldOutcomesMatched"))yes++;else no++;
                    comparisons.put(new JSONObject().put("logicalRole",study.getString("logicalRole")).put("actualNativeIndependentReportDigest",pin(report)).put("originalFitSourcePins",report.getJSONArray("originalFitSourcePins")).put("originalHeldSourcePins",report.getJSONArray("originalIndependentHeldSourcePins")).put("actualSupportedConditionalMechanismCount",yes).put("actualCounterexampleMechanismCount",no)
                        .put("actualRemainingConditionalExplanationAlternatives",report.optJSONArray("actualRemainingConditionalExplanationAlternatives")).put("sourceTruthEstablished",false).put("causalDirectionEstablished",false));}
                row.put("actualTypedScientificAssessment",comparisons).put("actualOriginalWorkObjectiveDigest",sha(r.getString("originalObjective")));
            }
            if(row.optBoolean("blindMeasuredExperimentReported")){
                JSONObject skill=r.optJSONObject("frozenSkill");if(skill==null)skill=r.optJSONObject("skill");if(skill!=null)row.put("actualLaboratorySkillDigest",skill.optString("digest"));
                JSONArray originals=r.optJSONArray("exactOriginals"),pins=new JSONArray();
                if(originals!=null)for(int j=0;j<originals.length();j++)if(originals.optJSONObject(j)!=null)pins.put(pin(originals.getJSONObject(j)));
                row.put("actualOriginalWorkSourcePins",pins).put("actualOriginalWorkAcquisitionEvidence",new JSONObject().put("constructionRows",r.optInt("constructionRows")).put("blindRows",r.optInt("blindRows")).put("exactOriginalMeasurementRecordPins",pins).put("independentSourceQualificationEstablished",false).put("acceptableErrorEstablished",false));
            }
            out.put(row);
        }
        return out;
    }
    /** Exact current progress supervisor. This may derive a pure local source
     * candidate or a scoped next-step review, never a generic action executor.
     * Work settlement metadata is not certified original outcome evidence. */
    static JSONObject reviewedPublicResearchAttachment(ControlCognitiveTasks ts,ControlWorkEvidence.Lease lease)throws Exception{
        if(!ControlPublicResearchWork.OPERATION.equals(lease.request().opt("operation")))return null;
        if(!lease.current())throw new SecurityException("Original selected public research changed.");
        JSONObject task=ts.task(lease.id()),result=task.optJSONObject("result");if(result==null||!"completed-source-comparison".equals(result.opt("state")))return null;
        JSONObject archived=ControlPrivateResearchStudy.archive(task,lease.project()),origin=archived.getJSONObject("origin");
        if(!lease.digest().equals(origin.opt("resultPin")))throw new SecurityException("Original public research result pin changed.");
        JSONObject study=new JSONObject().put("researchResult",new JSONObject(archived.getString("exactNativeResearchJson"))).put("originalObservations",archived.getJSONArray("observations")).put("originalResearchWorkPin",origin);
        if(study.toString().getBytes(StandardCharsets.UTF_8).length>2L*1024*1024)return null;
        if(!lease.current())throw new SecurityException("Original selected public research source revoked.");
        return new JSONObject().put("schema","asterion.control.reviewed-work-public-research-attachment/1").put("taskId",lease.id()).put("resultDigest",lease.digest())
            .put("actualOriginalResearchStudy",study).put("sourceTruthEstablished",false).put("externalEffectsAuthorized",false);
    }
    private static JSONArray selectedResearchStudies(ControlCognitiveTasks ts,ControlCognitiveStore store,String project,String conversation,JSONArray selectedWork)throws Exception{
        JSONArray studies=new JSONArray();long bytes=0;
        for(int i=0;i<selectedWork.length()&&studies.length()<8;i++){JSONObject ref=selectedWork.getJSONObject(i);String task=ref.getString("taskId"),digest=ref.getString("resultPin");
            if(!ts.reviewedResultCurrent(task,digest,project,conversation))throw new SecurityException("Original research Work scope changed.");
            JSONObject request=ts.task(task).getJSONObject("request");if(!ControlPublicResearchWork.OPERATION.equals(request.opt("operation")))continue;
            ControlWorkEvidence.Admission admission=ControlWorkEvidence.open(ts,store,project,conversation,task,digest);JSONObject a=reviewedPublicResearchAttachment(ts,admission.lease());if(a==null)continue;JSONObject study=a.getJSONObject("actualOriginalResearchStudy");
            bytes+=study.toString().getBytes(StandardCharsets.UTF_8).length;if(bytes>3L*1024*1024)break;studies.put(study);
        }return studies;
    }
    static JSONObject nextDiscovery(Context app,ControlCognitiveTasks ts,ControlCognitiveStore store,ControlNativeCognition cognition,
            String project,String conversation,String objective,JSONArray selectedSources,JSONArray selectedWork,
            JSONObject goalDraft,JSONObject researchAgenda,JSONObject priorDiscovery,JSONObject reviewedDiscovery,String selectedActionDigest,
            JSONObject continuationInputs,ControlNativeCognition.Kernel call)throws Exception{
        if(project.isBlank()||conversation.isBlank()||objective.isBlank()||objective.length()>4096)
            throw new SecurityException("Original objective and exact project conversation required.");
        JSONObject ctx=cognition.reviewedContext(project,conversation),discourse=ctx==null?null:ctx.optJSONObject("discourse");
        JSONObject skills=discourse==null?null:discourse.optJSONObject("nativeComputationSkillCatalog");
        if(skills==null)skills=new JSONObject();else skills=new JSONObject(skills.toString());
        JSONObject projectCatalog=ControlProjectCompetence.catalog(ts,store,project,objective,16,2L*1024*1024,call);
        JSONObject projectCaps=projectCatalog.getJSONObject("capsules");
        for(var it=projectCaps.keys();it.hasNext();){String name=it.next();skills.put(name,projectCaps.getJSONObject(name));}
        JSONArray methodDigests=new JSONArray();JSONArray methodPins=projectCatalog.optJSONArray("methodPins");
        if(methodPins!=null)for(int i=0;i<methodPins.length();i++)methodDigests.put(methodPins.getJSONObject(i).getString("artifactDigest"));
        Selected evidence=select(app,ts,store,project,conversation,selectedSources,call,true);
        JSONObject memory=discourse==null?null:discourse.optJSONObject("sourceUnifiedContinualExperience");
        java.util.HashSet<String> liveArtifacts=new java.util.HashSet<>();for(var it=skills.keys();it.hasNext();){JSONObject cap=skills.optJSONObject(it.next());if(cap!=null)liveArtifacts.add(cap.optString("digest"));}
        if(evidence.observations.length()>0)liveArtifacts.add("current-original-structured-observation");
        JSONObject durablePage=ControlAssistantMemory.continualExperienceWork(app,project,conversation,objective,liveArtifacts,goalDraft==null?null:goalDraft.optJSONObject("body"),ProjectSourceText.availableHeap()/64L);JSONArray durable=durablePage.getJSONArray("records"),reopened=new JSONArray();java.util.LinkedHashMap<String,JSONArray> witnessGroups=new java.util.LinkedHashMap<>();
        java.util.LinkedHashSet<String> durableWorkIds=new java.util.LinkedHashSet<>(),durableRoots=new java.util.LinkedHashSet<>();
        for(int i=0;i<durable.length();i++){JSONObject saved=durable.getJSONObject(i);String task=saved.getJSONObject("originalWorkPin").getString("taskId");witnessGroups.computeIfAbsent(task,k->new JSONArray()).put(saved.getString("recordId"));}
        for(var group:witnessGroups.entrySet())for(int at=0;at<group.getValue().length();at+=16)try{
            JSONArray admittedIds=new JSONArray();for(int i=at;i<Math.min(at+16,group.getValue().length());i++)admittedIds.put(group.getValue().getString(i));
            ControlWorkEvidence.Admission admission=ControlCognitionRuntime.get(app).reviewedRetainedExperience(project,conversation,admittedIds);if(admission==null)continue;
            JSONObject attachment=new JSONObject(admission.evidence().getString("text"));JSONArray witnesses=attachment.getJSONArray("actualRetainedQualifiedExperienceWitnesses");
            for(int j=0;j<witnesses.length();j++)reopened.put(witnesses.getJSONObject(j));durableWorkIds.add(admission.lease().id());durableRoots.add(admission.evidence().getString("sourceRoot"));
        }catch(SecurityException revoked){/* Another independent source may remain live. */}
        LinkedHashSet<String> broadDurableWorkIds=new LinkedHashSet<>(durableWorkIds);
        RelationalExperience relational=reopenRelationalExperience(app,project,conversation,objective,evidence.observations.length()>0,skills,ctx);
        java.util.TreeMap<String,JSONObject> combined=new java.util.TreeMap<>();for(int i=0;i<reopened.length();i++){JSONObject row=reopened.getJSONObject(i);if(!eligibleRelationalMechanism(row))combined.put(row.getString("witnessDigest"),row);}for(int i=0;i<relational.witnesses.length();i++){JSONObject row=relational.witnesses.getJSONObject(i);combined.put(row.getString("witnessDigest"),row);}reopened=new JSONArray(combined.values());
        durableWorkIds.addAll(relational.workIds);durableRoots.addAll(relational.roots);
        JSONObject acceptedMeaning=null;JSONArray retained=discourse==null?null:discourse.optJSONArray("sourceRelationalPrincipleCredibility");
        if(retained!=null)for(int i=retained.length()-1;i>=0;i--){
            JSONObject candidate=retained.optJSONObject(i),b=candidate==null?null:candidate.optJSONObject("body");
            if(b!=null&&"asterion.control.accepted-native-meaning-experience-projection/1".equals(b.opt("schema"))&&sha(objective).equals(b.optString("originalObjectiveDigest"))&&Boolean.FALSE.equals(b.opt("externalEffectsAuthorized"))){
                if(acceptedMeaning!=null&&!candidate.optString("digest").equals(acceptedMeaning.optString("digest"))){acceptedMeaning=null;break;}
                acceptedMeaning=candidate;
            }
        }
        JSONArray progress=settledProgress(ts,project,conversation,selectedWork);
        for(int i=0;i<progress.length();i++){JSONObject row=progress.getJSONObject(i);if(!row.has("sourceWorkSkillDigest"))continue;try{JSONObject procedure=ControlContractEvidenceWork.reviewedPortableProcedure(app,ts,store,project,row.getString("taskId"),row.getString("resultPin"),call);if(procedure!=null)row.put("actualReviewedPortableSourceWorkflow",procedure);}catch(SecurityException revoked){/* Historical presentation is not an available executable procedure. */}}
        for(int i=0;i<progress.length();i++){JSONObject row=progress.getJSONObject(i);JSONObject task=ts.task(row.getString("taskId")),request=task.optJSONObject("request"),result=task.optJSONObject("result");if(request==null||result==null||!ControlSourceSynthesisWork.OP.equals(request.optString("operation")))continue;JSONObject body=result.optJSONObject("body"),study=body==null?result.optJSONObject("actualGeneralizedDocumentExplanationStudy"):body.optJSONObject("actualGeneralizedDocumentExplanationStudy");if(study==null)continue;try{JSONObject scope=request.getJSONObject("reviewedSourceSynthesis"),current=ControlSourceSynthesisWork.review(app,ts,store,cognition,project,conversation,scope.getString("originalObjective"),scope.getJSONArray("reviewedSourceRefs"),call);if(!pin(scope).equals(pin(current)))continue;JSONArray needs=study.getJSONObject("body").optJSONArray("actualDocumentConceptAcquisitionNeeds");if(needs!=null)row.put("actualDocumentConceptAcquisitionNeeds",needs).put("actualDocumentExplanationStudyDigest",study.getString("digest")).put("actualSourceDocumentConceptAcquisitionNeedsHostRevalidated",true);}catch(SecurityException revoked){/* Current source concept needs are unavailable after source revision. */}}
        JSONArray researchStudies=selectedResearchStudies(ts,store,project,conversation,selectedWork);
        JSONObject catalog=ControlIntegrationServices.contextCatalog(app,"build hybrid workflow to "+objective,call);
        JSONObject q=new JSONObject().put("operation",reviewedDiscovery==null?"cognition.integration.hybrid_workflow.next_discovery":"cognition.integration.hybrid_workflow.advance_next_discovery")
            .put("objective",objective).put("skills",skills).put("sourceObservations",evidence.observations).put("sourceScopes",evidence.scopes).put("originalExplanatoryDocuments",evidence.explanatoryDocuments)
            .put("selectedSettledWork",progress).put("sourceResearchStudies",researchStudies).put("liveProjectCompetenceCatalog",projectCatalog).put("currentProjectMethodArtifactDigests",methodDigests).put("acceptedMeaningExperienceProjection",acceptedMeaning==null?JSONObject.NULL:acceptedMeaning).put("actualContinualExperienceMemory",memory==null?JSONObject.NULL:memory).put("actualHostRevalidatedDurableExperienceWitnesses",reopened).put("actualHostRevalidatedNativeOutcomeStudies",relational.nativeOutcomeStudies).put("actualHostNativeCaseCoverageTransportComplete",relational.nativeCaseCoverageComplete&&durablePage.getBoolean("complete")).put("actualContinualExperienceRecallComplete",durablePage.getBoolean("complete")).put("externalEffectsAuthorized",false)
            .put("grant",new JSONObject().put("memoryBytes",128L<<20).put("steps",8000L).put("work",8000L));
        if(catalog!=null)q.put("catalog",catalog);
        if(goalDraft!=null)q.put("goalDraft",goalDraft);
        if(researchAgenda!=null)q.put("researchAgenda",researchAgenda);
        if(priorDiscovery!=null)q.put("priorDiscovery",priorDiscovery);
        if(reviewedDiscovery!=null){
            if(selectedActionDigest==null||!selectedActionDigest.matches("[0-9a-f]{64}")||goalDraft==null)
                throw new SecurityException("Exact original discovery action review required.");
            q.put("reviewedDiscovery",reviewedDiscovery).put("selectedActionDigest",selectedActionDigest);
        }
        if(continuationInputs!=null){
            // Contextual explicit review fields only. A caller cannot replace
            // live source records, current skills, catalog, objective, or
            // operation with JSON carried in a continuation.
            String[] allowed={"publicInputs","publicInputsDeclared","originalObjectiveConstraintsReviewed",
                "connectorPublicInputs","connectorPublicInputsDeclared","fitSourceIds","evaluationSourceIds","operatorSourceIds","scopeDigest","selectedMappingDigest",
                "selectedStrategyDigest","reviewedFirstStrategyStage","checkpoint","constructionCheckpoint","reviewedEvidenceGraphJoins","evidenceGraphScopeDigest","priorEvidenceGraph","knowledgeRevision","priorKnowledgeRevision","transferAbstraction","selectedAbstractionDigest","selectedTransferDigest","abstractionTransferScopeDigest","differentialCheckpoint","priorFailureTaskId","priorFailureResultPin","previousFailureDiagnosticReviewed","selectedStudy","researchSkill","selectedHypothesisSkills","priorAgenda","skillAssessmentCheckpoint"};
            java.util.Set<String> accepted=java.util.Set.of(allowed);
            for(var keys=continuationInputs.keys();keys.hasNext();){String key=keys.next();
                // This host-only field selects an exact public crawler scope.
                // The native proposal may nominate a query, never a public
                // origin or read permission. Do not send this to the kernel.
                if("reviewedPublicResearchOrigin".equals(key)){if(reviewedDiscovery==null)throw new SecurityException("Select the exact reviewed native investigation first.");continue;}
                if(!accepted.contains(key))throw new SecurityException("Unexpected discovery continuation field.");q.put(key,continuationInputs.get(key));}
        }
        if(continuationInputs!=null&&continuationInputs.has("priorFailureTaskId")){
            String id=continuationInputs.getString("priorFailureTaskId"),resultPin=continuationInputs.getString("priorFailureResultPin");
            boolean known=false;
            for(int i=0;i<selectedWork.length();i++){
                JSONObject row=selectedWork.getJSONObject(i);
                if(id.equals(row.optString("taskId"))&&resultPin.equals(row.optString("resultPin")))known=true;
            }
            if(!known||!ts.reviewedResultCurrent(id,resultPin,project,conversation))
                throw new SecurityException("Select the exact previous failed competence observation in current Work.");
            JSONObject outcome=ts.task(id).getJSONObject("result");
            JSONObject failure=outcome.optJSONObject("failureLearningReceipt");
            if(failure==null||!"competence-independent-evaluation-failed".equals(outcome.optString("state")))
                throw new SecurityException("Original Work did not establish the specified failed assessment.");
            q.put("priorFailureLearningReceipt",failure).put("previousFailureDiagnosticReviewed",continuationInputs.optBoolean("previousFailureDiagnosticReviewed"));
        }
        // The ordinary next-discovery continuation may itself enter pure
        // source competence acquisition. Reopen predecessor construction
        // donors only after an exact reviewed acquisition action and
        // separately selected original construction/assessment partitions.
        JSONObject discoveryPredecessors=null;
        if(reviewedDiscovery!=null&&selectedActionDigest!=null&&!selectedActionDigest.isBlank()){
            JSONArray actions=reviewedDiscovery.getJSONObject("body").getJSONArray("rankedActions");JSONObject selectedAcquisition=null;
            for(int i=0;i<actions.length();i++){JSONObject a=actions.getJSONObject(i);if(selectedActionDigest.equals(a.optString("actionDigest"))&&java.util.Set.of("acquire-missing-workflow-competence","acquire-missing-original-goal-competence","revise-actual-failed-competence").contains(a.optString("kind"))){if(selectedAcquisition!=null)throw new SecurityException("Ambiguous predecessor acquisition scope.");selectedAcquisition=a;}}
            if(selectedAcquisition!=null&&q.optJSONArray("fitSourceIds")!=null&&q.getJSONArray("fitSourceIds").length()>0&&q.optJSONArray("evaluationSourceIds")!=null&&q.getJSONArray("evaluationSourceIds").length()>0){
                JSONObject checkpoint=q.optJSONObject("checkpoint");
                if(checkpoint==null){JSONObject opened=ControlProjectCompetence.recoverablePredecessorSources(ts,store,project,objective,projectCaps,2L<<20,call);if(opened.getJSONObject("body").getJSONArray("actualReopenedRecoverableSourceDonors").length()>0)discoveryPredecessors=opened;}
                else{JSONObject cursor=checkpoint.optJSONObject("body"),previous=cursor==null?null:cursor.optJSONObject("actualRetainedPredecessorDonorCatalog");if(previous!=null&&previous.optJSONObject("body")!=null)discoveryPredecessors=ControlProjectCompetence.reopenRecoverablePredecessorSources(ts,store,project,objective,previous,call);}
                if(discoveryPredecessors!=null)q.put("actualRecoverablePredecessorSourceCatalog",discoveryPredecessors).put("actualAcquisitionProject",project);
            }
        }
        JSONObject result=call.call(q);
        Selected current=select(app,ts,store,project,conversation,selectedSources,call,false);
        JSONArray currentProgress=settledProgress(ts,project,conversation,selectedWork);
        JSONArray currentStudies=selectedResearchStudies(ts,store,project,conversation,selectedWork);
        JSONObject now=cognition.reviewedContext(project,conversation),next=now==null?null:now.optJSONObject("discourse");
        JSONObject currentSkills=next==null?null:next.optJSONObject("nativeComputationSkillCatalog");
        if(currentSkills==null)currentSkills=new JSONObject();else currentSkills=new JSONObject(currentSkills.toString());
        ControlProjectCompetence.validateCatalog(ts,store,project,projectCatalog,call);
        if(discoveryPredecessors!=null){JSONObject reopenedDonors=ControlProjectCompetence.reopenRecoverablePredecessorSources(ts,store,project,objective,discoveryPredecessors,call);if(!pin(reopenedDonors).equals(pin(discoveryPredecessors)))throw new SecurityException("Original reviewed predecessor acquisition continuation source changed.");}
        cognition.validateReviewedContextPin(ctx,project,conversation);
        for(var it=projectCaps.keys();it.hasNext();){String name=it.next();currentSkills.put(name,projectCaps.getJSONObject(name));}
        for(var group:witnessGroups.entrySet())if(broadDurableWorkIds.contains(group.getKey()))ControlCognitionRuntime.get(app).reviewedRetainedExperience(project,conversation,group.getValue());
        validateRelationalExperience(app,project,conversation,objective,evidence.observations.length()>0,skills,cognition.reviewedContext(project,conversation),relational);
        if(!pin(skills).equals(pin(currentSkills))||!evidence.observations.toString().equals(current.observations.toString())
            ||!evidence.scopes.toString().equals(current.scopes.toString())||!progress.toString().equals(currentProgress.toString())||!researchStudies.toString().equals(currentStudies.toString())
            ||!Boolean.FALSE.equals(result.opt("externalEffectsAuthorized")))
            throw new SecurityException("Original discovery evidence or retained capability scope changed during planning.");
        LinkedHashSet<String> deps=new LinkedHashSet<>();
        for(int i=0;i<evidence.evidenceDependencies.length();i++)deps.add(evidence.evidenceDependencies.getString(i));
        for(int i=0;i<progress.length();i++)deps.add(progress.getJSONObject(i).getString("taskId"));
        deps.addAll(durableWorkIds);
        LinkedHashSet<String> roots=new LinkedHashSet<>();
        for(int i=0;i<evidence.sourceDependencies.length();i++)roots.add(evidence.sourceDependencies.getString(i));
        roots.addAll(durableRoots);
        JSONArray liveRoots=projectCatalog.getJSONArray("sourceDependencies");for(int i=0;i<liveRoots.length();i++)roots.add(liveRoots.getString(i));
        for(String key:new String[]{"capsulePins","methodPins"}){JSONArray entries=projectCatalog.optJSONArray(key);if(entries!=null)for(int i=0;i<entries.length();i++)deps.add(entries.getJSONObject(i).getString("originTaskId"));}
        if(discoveryPredecessors!=null){JSONObject b=discoveryPredecessors.getJSONObject("body");JSONArray rr=b.getJSONArray("sourceDependencies"),ww=b.getJSONArray("hostEvidenceTaskDependencies");for(int i=0;i<rr.length();i++)roots.add(rr.getString(i));for(int i=0;i<ww.length();i++)deps.add(ww.getString(i));result.put("hostCurrentRecoverablePredecessorSourceCatalogPin",discoveryPredecessors.getString("digest")).put("hostCurrentRecoverablePredecessorSourceScopeRevalidated",true);}
        if(acceptedMeaning!=null){JSONArray sr=acceptedMeaning.getJSONObject("body").getJSONArray("sourceDependencies");for(int i=0;i<sr.length();i++)roots.add(sr.getString(i));}
        // The native graph only reopened exact relevant historical witnesses.
        // Its canonical conversation pin and all admitted roots have been
        // revalidated above; do not attach the entire historical corpus.
        JSONObject rb=result.optJSONObject("body"),experience=rb==null?null:rb.optJSONObject("actualUnifiedExperienceGraph");
        JSONObject eb=experience==null?null:experience.optJSONObject("body"),retrieval=eb==null?null:eb.optJSONObject("actualContinualMemoryRetrieval");
        if(memory!=null&&retrieval!=null&&memory.optString("digest").equals(retrieval.optString("actualRetainedContinualMemoryDigest"))){
            JSONArray witnesses=retrieval.optJSONArray("reopenedRelevantHistoricalWitnesses");
            if(witnesses!=null)for(int j=0;j<witnesses.length();j++){JSONArray rs=witnesses.getJSONObject(j).optJSONArray("originalSourceDependencies");if(rs!=null)for(int k=0;k<rs.length();k++)roots.add(rs.getString(k));}
        }
        JSONObject selectedAction=result.optJSONObject("selectedAction");
        if(selectedAction!=null&&selectedAction.optJSONObject("exactScope")!=null&&selectedAction.getJSONObject("exactScope").optJSONObject("ordinaryFailureCurriculum")!=null){
            JSONObject curriculum=selectedAction.getJSONObject("exactScope").getJSONObject("ordinaryFailureCurriculum");
            JSONObject preview=result.optJSONObject("nativeContinuationResult");
            if(preview!=null&&"review-original-competence-acquisition".equals(preview.opt("state"))&&continuationInputs!=null&&continuationInputs.has("scopeDigest")&&continuationInputs.has("selectedMappingDigest")){
                if(!preview.getString("scopeDigest").equals(continuationInputs.getString("scopeDigest")))throw new SecurityException("The selected ordinary error mapping changed.");
                JSONObject review=ControlCompetenceAcquisitionWork.review(app,ts,store,cognition,project,conversation,goalDraft,null,selectedSources,
                    q.getJSONArray("fitSourceIds"),q.getJSONArray("evaluationSourceIds"),q.optJSONArray("operatorSourceIds")==null?new JSONArray():q.getJSONArray("operatorSourceIds"),
                    continuationInputs.getString("scopeDigest"),continuationInputs.getString("selectedMappingDigest"),null,curriculum,call);
                result.put("reviewedExistingCompetenceAcquisitionWorkCandidate",review).put("requiresSeparateOwnerCompetenceWorkAdmission",true);
            }
        }
        if(selectedAction!=null&&"review-original-source-conceptual-synthesis".equals(selectedAction.opt("kind"))){
            JSONObject exact=selectedAction.getJSONObject("exactScope");
            JSONObject review=ControlSourceSynthesisWork.review(app,ts,store,cognition,project,conversation,exact.getString("proposedOriginalSourceQuery"),exact.getJSONArray("selectedOriginalSourceRefs"),call);
            result.put("reviewedExistingSourceSynthesisWorkCandidate",review).put("requiresSeparateOwnerSourceSynthesisWorkAdmission",true).put("additionalPublicFetchAuthorized",false);
        }
        if(continuationInputs!=null&&continuationInputs.has("reviewedPublicResearchOrigin")){
            JSONObject chosen=continuationInputs.getJSONObject("reviewedPublicResearchOrigin"),nativeScope=result.optJSONObject("selectedScope");
            JSONObject actualResult=result.optJSONObject("nativeContinuationResult");if(nativeScope==null&&actualResult!=null)nativeScope=actualResult.optJSONObject("selectedScope");
            if(nativeScope==null||!Boolean.FALSE.equals(nativeScope.opt("queryDisclosedExternally"))||
                !"crawler.scoped_capture".equals(nativeScope.opt("capabilityId"))||!chosen.optString("selectedActionDigest").equals(selectedActionDigest)||
                !chosen.optString("actualTypedInquiryDigest").matches("[a-f0-9]{64}")||!chosen.optString("actualTypedInquiryDigest").equals(nativeScope.optString("actualTypedInquiryDigest"))||!Boolean.TRUE.equals(chosen.opt("ownerPublicScopeSelected")))
                throw new SecurityException("Exact original inquiry and public-source scope review required.");
            JSONObject scope=ControlPublicResearchWork.scope(nativeScope.getString("proposedOriginalSourceQuery"),chosen.getString("seed"),chosen.getInt("maxPages"),chosen.getInt("maxDepth"));
            JSONObject review=ControlPublicResearchWork.prepare(app,scope,call);if(!nativeScope.getString("revision").equals(review.optString("descriptorRevision")))throw new SecurityException("Original crawler capability revision changed.");
            result.put("reviewedExistingPublicResearchWorkCandidate",review).put("actualPublicSourceReadAuthorized",false).put("requiresSeparateOwnerResearchWorkAdmission",true);
        }
        return result.put("sourceDependencies",new JSONArray(roots)).put("hostEvidenceTaskDependencies",new JSONArray(deps))
            .put("hostSelectedOriginalSourcesRevalidated",true).put("externalEffectsAuthorized",false);
    }

}
