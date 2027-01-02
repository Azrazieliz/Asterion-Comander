package com.asterion.control;

import org.json.JSONArray;
import org.json.JSONObject;
import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;
import java.util.TreeSet;
import java.util.Set;

/** Versioned adapter to existing encrypted memory and work, never an alternate store. */
final class ControlNativeCognition {
    static final String SCHEMA="asterion.control.host-cognition/1";
    static final String OPERATION="cognition.converse";
    private static final String CONTEXT="native_semantic_context";
    static final String SOURCE_LEARNING="native_source_semantic_learning";
    interface Kernel { JSONObject call(JSONObject request)throws Exception; }
    private final ControlCognitiveStore store;
    ControlNativeCognition(ControlCognitiveStore store){this.store=store;}
    static final String RETAINED_EXECUTABLE="native_executable_invocation";
    static final String EXECUTABLE_QUALIFICATION="asterion.control.verified-invocation/1";
    static JSONObject qualifiedRetainedInvocation(JSONObject row){
        if(!RETAINED_EXECUTABLE.equals(row.opt("predicate"))||!row.optBoolean("active",true))return null;
        JSONObject invocation=row.optJSONObject("value");
        if(invocation==null||!"evolution.invoke".equals(invocation.opt("operation"))
            ||!EXECUTABLE_QUALIFICATION.equals(invocation.opt("qualificationSchema"))
            ||!(invocation.opt("expectedRevision") instanceof String pin)||!pin.matches("[0-9a-f]{64}")
            ||invocation.optJSONObject("domain")==null)return null;
        return invocation;
    }
    static void requirePublicRecord(JSONObject row){
        if(CONTEXT.equals(row.optString("predicate"))||SOURCE_LEARNING.equals(row.optString("predicate")))throw new SecurityException("native_semantic_context_is_host_owned");
        if(RETAINED_EXECUTABLE.equals(row.optString("predicate")))throw new SecurityException("native_executable_invocation_is_host_owned");
        if(ControlSourceCompetence.PREDICATE.equals(row.optString("predicate")))throw new SecurityException("native_source_competence_repertoire_is_host_owned");
        if(ControlSourceCompetence.LAW_PREDICATE.equals(row.optString("predicate"))||ControlSourceCompetence.LAW_SCHEMA.equals(row.optString("native_origin")))throw new SecurityException("native_working_source_laws_are_host_owned");
        if(ControlSourceCompetence.ARCHITECTURE_PREDICATE.equals(row.optString("predicate"))||ControlSourceCompetence.ARCHITECTURE_SCHEMA.equals(row.optString("native_origin")))throw new SecurityException("native_source_architecture_competence_is_host_owned");
        if(ControlSourceSuccession.PREDICATE.equals(row.optString("predicate"))||ControlSourceSuccession.SCHEMA.equals(row.optString("native_origin")))throw new SecurityException("native_source_component_succession_is_host_owned");
        if(ControlProjectCompetence.PREDICATE.equals(row.optString("predicate"))||ControlProjectCompetence.SCHEMA.equals(row.optString("native_origin")))
            throw new SecurityException("retained_project_competence_is_host_owned");
        if(ControlProjectKnowledge.PREDICATE.equals(row.optString("predicate"))||ControlProjectKnowledge.SCHEMA.equals(row.optString("native_origin")))
            throw new SecurityException("retained_native_document_claims_are_host_owned");
    }
    private static String hash(String value)throws Exception{
        byte[] bytes=MessageDigest.getInstance("SHA-256").digest(value.getBytes(StandardCharsets.UTF_8));
        StringBuilder out=new StringBuilder();for(byte b:bytes)out.append(String.format(java.util.Locale.ROOT,"%02x",b&255));return out.toString();
    }
    private static JSONObject copy(JSONObject value)throws Exception{return new JSONObject(value.toString());}
    // Object serialization order is not computational progress. Native kernels
    // with an authenticated cursor expose its digest; other typed cursors use
    // the same order-independent identity used by the durable task store.
    private static boolean sameCursor(JSONObject prior,JSONObject next)throws Exception{
        if(prior==null||next==null)return false;
        Object digest=prior.opt("digest");
        if(digest instanceof String&&!((String)digest).isEmpty()&&next.opt("digest") instanceof String)
            return digest.equals(next.get("digest"));
        return ControlCognitiveTasks.requestSha256(prior).equals(ControlCognitiveTasks.requestSha256(next));
    }
    private static boolean stalled(JSONObject prior,JSONObject next,JSONObject result)throws Exception{
        JSONObject progress=result.optJSONObject("progress");
        return next==null||(progress!=null&&Boolean.TRUE.equals(progress.opt("zeroProgress")))
            ||sameCursor(prior,next)||differentGrant(result)||interruptedQuantum(result)||policyBoundary(result)!=null;
    }
    private static boolean interruptedQuantum(Object value){
        if(value instanceof String){String reason=(String)value;
            return "interrupted".equals(reason)||"cancelled".equals(reason)||reason.startsWith("E_CANCELLED");}
        if(value instanceof JSONObject){JSONObject object=(JSONObject)value;
            for(String key:new String[]{"kind","detail","suspension","suspensionReason","reason","blocker","parallelism","verificationDiagnostic"})
                if(interruptedQuantum(object.opt(key)))return true;}
        return false;
    }
    private static boolean differentGrant(Object value)throws Exception{
        if(value instanceof String)return java.util.Set.of("memory","primitive-grant","native-verification-resource","native-realization-resource","native-lexical-preparation-resource","cancelled","interrupted").contains(value);
        if(value instanceof JSONObject){JSONObject object=(JSONObject)value;
            for(String key:new String[]{"kind","detail","suspension","suspensionReason","reason","blocker"})if(object.has(key)&&differentGrant(object.get(key)))return true;}
        return false;
    }
    private static JSONObject policyBoundary(Object value)throws Exception{
        if(!(value instanceof JSONObject))return null;JSONObject object=(JSONObject)value,boundary=object.optJSONObject("policyBoundary");
        if(boundary!=null&&Boolean.FALSE.equals(boundary.opt("renewableByPrimitiveGrant")))return boundary;
        for(String key:new String[]{"blocker","detail","source","translation"}){JSONObject found=policyBoundary(object.opt(key));if(found!=null)return found;}
        return null;
    }
    private static String required(JSONObject value,String name){String s=value.optString(name,"");if(s.isBlank())throw new IllegalArgumentException(name+"_required");return s;}
    private static String requestIdentity(JSONObject q)throws Exception{
        // Invocation IDs and renewable grants change between execution attempts.
        JSONArray binding=new JSONArray().put(required(q,"objectiveId")).put(required(q,"conversation_id"))
            .put(q.optString("project","General")).put(required(q,"text")).put(q.optString("language","en"));
        if(q.has("speechSourceLanguageHint"))binding.put(new JSONObject().put("speechSourceLanguageHint",q.getString("speechSourceLanguageHint")));
        return hash(binding.toString());
    }
    static String sourceIdentity(JSONObject request)throws Exception{return "utterance:"+requestIdentity(request);}
    static String transientSourceIdentity(JSONObject request)throws Exception{return "transient:"+requestIdentity(request);}
    static boolean validScreenDialogueContext(JSONObject context,String root){return validScreenDialogueContext(context,root,Set.of());}
    static boolean validScreenDialogueContext(JSONObject context,String root,Set<String> reviewedLearnedModelRoots){
        if(context==null)return true;
        if(!root.matches("reviewed-screen:[0-9a-f]{64}")||context.has("reviewedCanonicalRecord")||
            context.has("reviewedProjectClaimPins")||context.has("projectKnowledgePins")||context.has("reviewedNativeModelTaskId"))return false;
        JSONObject languagePin=context.optJSONObject("screenLanguagePin"),model=context.optJSONObject("model");
        Set<String> modelRoots=Set.of();
        if(languagePin!=null||model!=null){
            try{
                if(languagePin==null||model==null||!languagePin.optString("revision").equals(model.opt("revision"))||
                    !languagePin.optString("revision").equals(context.opt("modelRevision"))||
                    !languagePin.optString("modelDigest").equals(ControlCognitiveTasks.requestSha256(model)))return false;
                // These are model provenance identifiers only. No original
                // conversation claim/source body is admitted by this test.
                modelRoots=languageSources(model);
            }catch(Exception invalid){return false;}
        }
        JSONArray dependencies=context.optJSONArray("sourceDependencies");boolean found=false;
        for(int i=0;dependencies!=null&&i<dependencies.length();i++){
            Object value=dependencies.opt(i);if(!(value instanceof String id))return false;
            if(id.equals(root))found=true;else if(id.startsWith("reviewed-")&&!modelRoots.contains(id)&&!reviewedLearnedModelRoots.contains(id))return false;
        }
        return found;
    }

    static TreeSet<String> languageSources(JSONObject model)throws Exception{
        TreeSet<String> sources=new TreeSet<>();
        for(String key:new String[]{"evidence","sourceWorks"}){
            JSONArray rows=model.optJSONArray(key);
            if(rows!=null)for(int i=0;i<rows.length();i++)sources.add(rows.getString(i));
        }
        return sources;
    }
    private static String modelSourceId(String revision,String digest){return "control-language-model:"+revision+":"+digest;}
    private JSONObject readPinnedModel(String id,String revision,String digest,String textPin)throws Exception{
        if(!id.equals(modelSourceId(revision,digest))||!digest.matches("[0-9a-f]{64}")||!textPin.matches("[0-9a-f]{64}"))
            throw new SecurityException("invalid_retained_native_language_pin");
        JSONObject source=store.sourceSnapshot(id);
        if(source==null||!"device".equals(source.opt("kind"))||!"Control".equals(source.opt("project"))||
            !revision.equals(source.opt("revision"))||!textPin.equals(source.opt("sha256")))
            throw new SecurityException("retained_native_language_source_revoked");
        String text=source.getString("text");
        JSONObject model=new JSONObject(text);
        if(!textPin.equals(hash(text))||!revision.equals(model.opt("revision"))||
            !digest.equals(ControlCognitiveTasks.requestSha256(model)))
            throw new SecurityException("retained_native_language_source_changed");
        return model;
    }
    private static JSONObject learningHead(JSONObject snapshot,String project,String conversation)throws Exception{
        JSONObject records=snapshot.getJSONObject("records"),head=null;
        for(java.util.Iterator<String> it=records.keys();it.hasNext();){JSONObject row=records.getJSONObject(it.next());
            if(!row.optBoolean("active",true)||!SOURCE_LEARNING.equals(row.optString("predicate"))||!conversation.equals(row.optString("subject"))||
                !project.equals(row.optString("project"))||!("conversation:"+conversation).equals(row.optString("scope")))continue;
            if(head!=null||!SCHEMA.equals(row.optString("native_origin"))||!"memory".equals(row.optString("category")))throw new SecurityException("untrusted_or_ambiguous_source_semantic_learning");
            head=row;
        }return head;
    }
    private static boolean sameModelPins(JSONObject a,JSONObject b){
        for(String key:new String[]{"modelRevision","retainedLanguageModelSource","retainedLanguageModelDigest","retainedLanguageModelTextSha256"})
            if(!a.has(key)||!a.optString(key).equals(b.optString(key)))return false;
        return true;
    }
    /** Independent learning is neither recalled as a fact nor rebuilt from a
     * deleted conversation context. Only an exact, current evidence set can
     * restore its source-confirmed observations and independently assessed bank. */
    private JSONObject independentLearningPublication(JSONObject state,JSONObject context,JSONObject snapshot)throws Exception{
        JSONObject learning=context.optJSONObject("nativeLearning"),semantic=learning==null?null:learning.optJSONObject("sourceSemantic");
        JSONArray nativeRoots=context.optJSONArray("sourceSemanticDependencies");
        if(semantic==null||nativeRoots==null||nativeRoots.length()==0)return null;
        TreeSet<String> roots=new TreeSet<>(),grammar=new TreeSet<>();JSONArray grammarRoots=state.getJSONArray("grammarSources");
        for(int i=0;i<grammarRoots.length();i++)grammar.add(grammarRoots.getString(i));
        String device=state.getString("deviceSource"),model=state.getString("retainedLanguageModelSource");
        roots.add(device);roots.add(model);
        JSONObject known=snapshot.getJSONObject("sources");
        for(int i=0;i<nativeRoots.length();i++){
            String root=nativeRoots.getString(i);if(grammar.contains(root)){roots.add(device);continue;}
            JSONObject row=known.optJSONObject(root);
            // Cross-project aliases remain canonical-context dependent; do not
            // detach a model whose full supporting claim cannot be carried here.
            if(row==null||!state.getString("project").equals(row.optString("project"))||!state.getString("conversation").equals(row.optString("conversation_id")))return null;
            roots.add(root);
        }
        JSONObject value=new JSONObject().put("sourceSemantic",semantic).put("sourceDependencies",new JSONArray(roots));
        for(String key:new String[]{"modelRevision","retainedLanguageModelSource","retainedLanguageModelDigest","retainedLanguageModelTextSha256"})value.put(key,state.get(key));
        String project=state.getString("project"),conversation=state.getString("conversation");
        JSONObject prior=learningHead(snapshot,project,conversation);
        if(prior!=null&&ControlCognitiveTasks.requestSha256(prior.getJSONObject("value")).equals(ControlCognitiveTasks.requestSha256(value)))return null;
        String priorId=prior==null?"":prior.getString("id");
        String id="native-source-learning:"+hash(project+"\n"+conversation+"\n"+priorId+"\n"+ControlCognitiveTasks.requestSha256(value));
        return new JSONObject().put("id",id).put("project",project).put("subject",conversation).put("predicate",SOURCE_LEARNING)
            .put("native_origin",SCHEMA).put("value",value).put("epistemic","inference").put("source_ids",new JSONArray(roots))
            .put("supersedes",prior==null?new JSONArray():new JSONArray().put(priorId));
    }
    private JSONObject prepare(JSONObject request,Kernel kernel)throws Exception{
        for(String forbidden:new String[]{"checkpoint","rebaseContext","knowledge","selfModel","sourceId","facts","rules","operators","model","discourse","nativeLearning","reviewedSources","reviewedSourcePins","appendReviewedObservation","objectiveCatalog","integrationCatalog","objectiveAnalysisAuthorized","projectIntentContinuity","projectCompetenceCatalog","nativeConversationModel"})
            if(request.has(forbidden))throw new SecurityException("conversation_context_is_host_owned:"+forbidden);
        String conversation=required(request,"conversation_id"),project=request.optString("project","General");
        JSONObject snapshot=store.evidenceMetadata(),records=snapshot.getJSONObject("records"),prior=null;String priorId="";
        for(java.util.Iterator<String> it=records.keys();it.hasNext();){String id=it.next();JSONObject row=records.getJSONObject(id);
            if(row.optBoolean("active",true)&&row.optString("subject").equals(conversation)&&row.optString("predicate").equals(CONTEXT)&&
               row.optString("project").equals(project)&&row.optString("scope").equals("conversation:"+conversation)){
                if(prior!=null)throw new IllegalStateException("ambiguous_conversation_context");prior=row;priorId=id;}}
        if(prior!=null&&(!SCHEMA.equals(prior.optString("native_origin"))||!"memory".equals(prior.optString("category"))))
            throw new SecurityException("untrusted_native_context_record");
        JSONObject retained=prior==null?null:prior.getJSONObject("value");
        JSONObject model;
        String modelRevision,deviceSource,modelSource,modelDigest,modelTextPin;
        if(retained!=null&&retained.has("retainedLanguageModelSource")){
            // Reuse the exact acquired model of this authenticated context
            // across app upgrades, without copying it into every turn.
            modelRevision=retained.getString("modelRevision");
            deviceSource="control-language:"+modelRevision;
            modelSource=retained.getString("retainedLanguageModelSource");
            modelDigest=retained.getString("retainedLanguageModelDigest");
            modelTextPin=retained.getString("retainedLanguageModelTextSha256");
            JSONArray deps=retained.getJSONArray("sourceDependencies");boolean bound=false;
            for(int i=0;i<deps.length();i++)if(modelSource.equals(deps.getString(i)))bound=true;
            if(!bound)throw new SecurityException("retained_native_language_source_not_bound");
            model=readPinnedModel(modelSource,modelRevision,modelDigest,modelTextPin);
        }else{
            JSONObject bootstrap=kernel.call(new JSONObject().put("operation","cognition.language.bootstrap").put("requestId",request.getString("requestId")));
            model=bootstrap.getJSONObject("model");modelRevision=model.getString("revision");deviceSource="control-language:"+modelRevision;
            if(retained!=null&&!modelRevision.equals(retained.opt("modelRevision")))
                throw new IllegalStateException("native_language_revision_changed_reacquisition_required");
            store.apply("source.put",new JSONObject().put("id",deviceSource).put("kind","device").put("project","Control").put("revision",modelRevision)
                .put("text",new JSONObject().put("modelRevision",modelRevision).put("originalSources",bootstrap.getJSONArray("originalSources"))
                    .put("annotationProducer",bootstrap.getString("annotationProducer")).put("grammarSources",new JSONArray(languageSources(model))).toString()),"device:control");
            modelDigest=ControlCognitiveTasks.requestSha256(model);modelSource=modelSourceId(modelRevision,modelDigest);
            JSONObject existing=store.sourceSnapshot(modelSource);
            if(existing==null){
                String modelText=model.toString();modelTextPin=hash(modelText);
                store.apply("source.put",new JSONObject().put("id",modelSource).put("kind","device").put("project","Control")
                    .put("revision",modelRevision).put("sha256",modelTextPin).put("text",modelText),"device:control");
            }else{
                modelTextPin=existing.getString("sha256");
                model=readPinnedModel(modelSource,modelRevision,modelDigest,modelTextPin);
            }
        }
        String text=required(request,"text"),identity=requestIdentity(request),sourceId="utterance:"+identity;
        store.apply("source.put",new JSONObject().put("id",sourceId).put("kind","conversation").put("project",project)
            .put("conversation_id",conversation).put("text",text).put("sha256",hash(text)),"conversation:"+conversation);
        JSONObject nativeRequest=new JSONObject().put("operation","cognition.interact").put("objectiveId",request.getString("objectiveId"))
            .put("text",text).put("sourceId",sourceId).put("language",request.optString("language","en")).put("model",model).put("objectiveAnalysisAuthorized",true);
        if(request.optBoolean("nativeSpeechExpressionRequested",false))nativeRequest.put("nativeSpeechExpressionRequested",true);
        if(request.has("speechSourceLanguageHint"))nativeRequest.put("speechSourceLanguageHint",request.getString("speechSourceLanguageHint"));
        TreeSet<String> dependencies=new TreeSet<>();dependencies.add(sourceId);dependencies.add(deviceSource);dependencies.add(modelSource);
        if(retained!=null){
            nativeRequest.put("knowledge",retained.getJSONObject("knowledge")).put("selfModel",retained.getJSONObject("selfModel"))
                .put("discourse",retained.optJSONObject("discourse")).put("nativeLearning",retained.optJSONObject("nativeLearning"));
            JSONArray sources=retained.getJSONArray("sourceDependencies");for(int i=0;i<sources.length();i++)dependencies.add(sources.getString(i));}
        JSONArray priorKnowledge=retained==null?null:retained.optJSONArray("projectKnowledgePins");
        ControlProjectKnowledge.Admission projectKnowledge=ControlProjectKnowledge.prepare(
            store.scopedProjectKnowledgeMetadata(project,modelRevision,priorKnowledge,true),project,modelRevision,
            languageSources(model),priorKnowledge);
        dependencies.addAll(projectKnowledge.roots());
        if(projectKnowledge.evidence().length()>0)nativeRequest.put("reviewedSources",projectKnowledge.evidence());
        JSONObject state=new JSONObject().put("schema",SCHEMA).put("requestIdentity",identity).put("conversation",conversation).put("project",project)
            .put("deviceSource",deviceSource).put("modelRevision",modelRevision).put("grammarSources",new JSONArray(languageSources(model)))
            .put("retainedLanguageModelSource",modelSource).put("retainedLanguageModelDigest",modelDigest).put("retainedLanguageModelTextSha256",modelTextPin)
            .put("sourceId",sourceId).put("sourceDependencies",new JSONArray(dependencies)).put("priorRecord",priorId).put("nativeRequest",nativeRequest);
        if(projectKnowledge.pins().length()>0)state.put("projectKnowledgePins",projectKnowledge.pins()).put("native_evidence_records",projectKnowledge.recordIds());
        JSONObject learner=learningHead(snapshot,project,conversation);
        if(learner!=null){JSONObject value=learner.getJSONObject("value"),learning=nativeRequest.optJSONObject("nativeLearning");
            JSONObject earlier=learning==null?null:learning.optJSONObject("sourceSemantic"),restored=value.getJSONObject("sourceSemantic");
            if(sameModelPins(state,value)&&(earlier==null||earlier.getJSONObject("observations").length()<restored.getJSONObject("observations").length())){
                JSONArray roots=value.getJSONArray("sourceDependencies");for(int i=0;i<roots.length();i++)dependencies.add(roots.getString(i));
                state.put("sourceDependencies",new JSONArray(dependencies));
                nativeRequest.put("nativeLearning",(learning==null?new JSONObject():learning).put("sourceSemantic",restored));
            }
        }
        validateSources(state,store.evidenceMetadata());return state;
    }
    private void validateSources(JSONObject state,JSONObject snapshot)throws Exception{
        String prior=state.optString("priorRecord","");if(!prior.isEmpty()&&!snapshot.getJSONObject("records").has(prior))
            throw new SecurityException("cognitive_memory_revoked");
        Set<String> projectRoots=ControlProjectKnowledge.validatePins(snapshot,state.optJSONArray("projectKnowledgePins"),state.getString("project"),state.getString("modelRevision"));
        JSONObject sources=snapshot.getJSONObject("sources");JSONArray ids=state.getJSONArray("sourceDependencies");
        for(int i=0;i<ids.length();i++){JSONObject source=sources.optJSONObject(ids.getString(i));
            if(projectRoots.contains(ids.getString(i)))continue; // Exact project claim and source pins already checked above.
            if(state.has("retainedLanguageModelSource")&&ids.getString(i).equals(state.getString("retainedLanguageModelSource"))&&
                source!=null&&"device".equals(source.opt("kind"))&&"Control".equals(source.opt("project"))&&
                state.getString("modelRevision").equals(source.opt("revision"))&&
                state.getString("retainedLanguageModelTextSha256").equals(source.opt("sha256")))continue;
            if(ids.getString(i).equals(state.getString("deviceSource"))&&source!=null&&source.optString("kind").equals("device")&&
                source.optString("project").equals("Control")&&source.optString("revision").equals(state.getString("modelRevision")))continue;
            if(source==null||!state.getString("project").equals(source.optString("project"))||
                !state.getString("conversation").equals(source.optString("conversation_id")))
                throw new SecurityException("cognitive_source_revoked_or_scope_changed");}
    }
    private JSONObject contextHead(JSONObject state,JSONObject snapshot)throws Exception{
        JSONObject rows=snapshot.getJSONObject("records"),head=null;
        for(java.util.Iterator<String> it=rows.keys();it.hasNext();){JSONObject row=rows.getJSONObject(it.next());
            if(row.optBoolean("active",true)&&row.optString("predicate").equals(CONTEXT)&&row.optString("subject").equals(state.getString("conversation"))&&
                row.optString("project").equals(state.getString("project"))&&row.optString("scope").equals("conversation:"+state.getString("conversation"))){
                if(head!=null)throw new IllegalStateException("ambiguous_conversation_context");
                if(!SCHEMA.equals(row.optString("native_origin"))||!"memory".equals(row.optString("category")))throw new SecurityException("untrusted_native_context_record");head=row;}}
        return head;
    }
    /** Reuse already-authenticated conversation knowledge in a reviewed
     * evidence turn without writing a second canonical context. */
    private JSONObject reviewedValidationState(JSONObject head,String project,String conversation)throws Exception{
        JSONObject context=head.getJSONObject("value");String modelRevision=context.getString("modelRevision");
        JSONObject state=new JSONObject().put("project",project).put("conversation",conversation)
            .put("priorRecord",head.getString("id")).put("sourceDependencies",context.getJSONArray("sourceDependencies"))
            .put("modelRevision",modelRevision).put("deviceSource","control-language:"+modelRevision);
        for(String key:new String[]{"retainedLanguageModelSource","retainedLanguageModelDigest","retainedLanguageModelTextSha256","projectKnowledgePins"})
            if(context.has(key))state.put(key,context.get(key));
        return state;
    }
    JSONObject reviewedContext(String project,String conversation)throws Exception{
        JSONObject scope=new JSONObject().put("project",project).put("conversation",conversation);
        JSONObject snapshot=store.scopedConversationContextMetadata(project,conversation),head=contextHead(scope,snapshot);
        if(head==null)return null;
        JSONObject context=copy(head.getJSONObject("value")),state=reviewedValidationState(head,project,conversation);
        validateSources(state,snapshot);
        context.put("reviewedCanonicalRecord",head.getString("id"))
            .put("reviewedCanonicalDigest",ControlCognitiveTasks.requestSha256(head.getJSONObject("value")));
        if(context.has("retainedLanguageModelSource"))context.put("model",readPinnedModel(
            context.getString("retainedLanguageModelSource"),context.getString("modelRevision"),
            context.getString("retainedLanguageModelDigest"),context.getString("retainedLanguageModelTextSha256")));
        return context;
    }
    void validateReviewedContextPin(JSONObject context,String project,String conversation)throws Exception{
        if(context==null||!context.has("reviewedCanonicalRecord"))return;
        JSONObject snapshot=store.scopedConversationContextMetadata(project,conversation);
        JSONObject head=contextHead(new JSONObject().put("project",project).put("conversation",conversation),snapshot);
        if(head==null||!context.getString("reviewedCanonicalRecord").equals(head.opt("id"))||
            !context.getString("reviewedCanonicalDigest").equals(ControlCognitiveTasks.requestSha256(head.getJSONObject("value"))))
            throw new SecurityException("reviewed_canonical_context_revoked");
        validateSources(reviewedValidationState(head,project,conversation),snapshot);
    }
    private boolean sameContext(JSONObject state,JSONObject snapshot)throws Exception{
        JSONObject head=contextHead(state,snapshot);String current=head==null?"":head.getString("id");
        return current.equals(state.optString("priorRecord",""))||(!current.isEmpty()&&current.equals(state.optString("contextRecordId","")));
    }
    private JSONObject prepareContextPublication(JSONObject state,JSONObject result,JSONObject snapshot)throws Exception{
        JSONObject context=result.optJSONObject("context");if(context==null)return null;
        TreeSet<String> sources=new TreeSet<>();JSONArray original=state.getJSONArray("sourceDependencies"),derived=context.getJSONArray("sourceDependencies");
        TreeSet<String> grammarSources=new TreeSet<>();JSONArray grammar=state.getJSONArray("grammarSources");for(int i=0;i<grammar.length();i++)grammarSources.add(grammar.getString(i));
        context.put("nativeSourceDependencies",new JSONArray(derived.toString()));
        context.put("predecessorContextRecord",state.optString("priorRecord",""));
        if(!state.getString("modelRevision").equals(context.opt("modelRevision")))
            throw new SecurityException("native_context_model_revision_changed");
        for(String field:new String[]{"retainedLanguageModelSource","retainedLanguageModelDigest","retainedLanguageModelTextSha256","projectKnowledgePins"})
            if(state.has(field))context.put(field,state.get(field));
        for(int i=0;i<original.length();i++)sources.add(original.getString(i));for(int i=0;i<derived.length();i++)sources.add(grammarSources.contains(derived.getString(i))?state.getString("deviceSource"):derived.getString(i));
        context.put("sourceDependencies",new JSONArray(sources));state.put("sourceDependencies",new JSONArray(sources));
        validateSources(state,snapshot);
        String id="native-context:"+state.getString("requestIdentity")+":"+hash(context.toString());
        state.put("contextRecordId",id);result.put("contextRecordId",id);
        JSONObject records=snapshot.getJSONObject("records");
        JSONArray supersedes=new JSONArray();String prior=state.optString("priorRecord","");if(!prior.isEmpty()&&records.has(prior))supersedes.put(prior);
        JSONObject discourse=context.optJSONObject("discourse");
        JSONArray skills=discourse==null?null:discourse.optJSONArray("record_ids");
        if(skills!=null)for(int i=0;i<skills.length();i++){
            JSONObject row=records.optJSONObject(skills.getString(i));
            if(row==null||qualifiedRetainedInvocation(row)==null)throw new SecurityException("skill_evidence_revoked");
        }
        TreeSet<String> recordIds=new TreeSet<>();
        if(skills!=null)for(int i=0;i<skills.length();i++)recordIds.add(skills.getString(i));
        JSONArray projectRecords=ControlProjectKnowledge.recordIds(state.optJSONArray("projectKnowledgePins"));
        for(int i=0;i<projectRecords.length();i++)recordIds.add(projectRecords.getString(i));
        JSONArray dependencies=new JSONArray(recordIds);
        // Persist the precise terminal receipt before publishing its context.
        // Do not store a second copy of learned parameters or the native cursor.
        JSONObject receipt=new JSONObject();
        for(java.util.Iterator<String> it=result.keys();it.hasNext();){String field=it.next();
            if(!"context".equals(field)&&!"checkpoint".equals(field))receipt.put(field,result.get(field));}
        receipt.put("continuationInTaskCheckpoint",true).put("hostSchema",SCHEMA);
        state.put("contextPublication",new JSONObject().put("receipt",receipt)
            .put("valueSha256",ControlCognitiveTasks.requestSha256(context)).put("record_ids",dependencies));
        return new JSONObject().put("id",id).put("record_ids",dependencies).put("project",state.getString("project"))
            .put("native_origin",SCHEMA)
            .put("subject",state.getString("conversation")).put("predicate",CONTEXT).put("value",context)
            .put("epistemic","inference").put("source_ids",new JSONArray(sources)).put("supersedes",supersedes);
    }
    private JSONObject recoverPublishedContext(JSONObject state,JSONObject snapshot)throws Exception{
        JSONObject publication=state.optJSONObject("contextPublication");if(publication==null)return null;
        JSONObject receipt=publication.getJSONObject("receipt");
        String id=state.getString("contextRecordId"),conversation=state.getString("conversation");
        JSONObject row=snapshot.getJSONObject("records").optJSONObject(id);if(row==null)return null;
        JSONObject context=row.getJSONObject("value");
        if(!id.equals(receipt.opt("contextRecordId"))||!SCHEMA.equals(row.opt("native_origin"))
            ||!"memory".equals(row.opt("category"))||!CONTEXT.equals(row.opt("predicate"))
            ||!conversation.equals(row.opt("subject"))||!("conversation:"+conversation).equals(row.opt("scope"))
            ||!state.getString("project").equals(row.opt("project"))
            ||!publication.getString("valueSha256").equals(ControlCognitiveTasks.requestSha256(context)))
            throw new SecurityException("native_context_publication_changed");
        validateSources(state,snapshot);
        // A later turn may have superseded the record; that does not make the
        // earlier publication uncommitted or authorize replaying its learning.
        return copy(receipt).put("context",context);
    }
    /** Settled Work intentionally no longer has the transient publication-staging receipt.
     * Validate the accepted result against the retained, independently committed
     * conversation object and its actual original program, not imported JSON. */
    JSONObject reviewedProjectPublication(JSONObject task,String wantedDigest)throws Exception{
        JSONObject req=task.getJSONObject("request"),result=task.getJSONObject("result"),state=task.getJSONObject("checkpoint").getJSONObject("nativeCognition");
        if(!"cognition.interact".equals(req.opt("operation"))||!SCHEMA.equals(state.opt("schema"))||!SCHEMA.equals(result.opt("hostSchema"))||
            !requestIdentity(req).equals(state.opt("requestIdentity"))||!state.getString("project").equals(req.optString("project","General"))||
            !state.getString("conversation").equals(req.opt("conversation_id"))||!wantedDigest.equals(ControlCognitiveTasks.requestSha256(result))||
            task.optBoolean("workerActive")||task.optBoolean("deletionPending")||!task.optString("requestedControl").isEmpty()||!Set.of("completed","blocked").contains(task.optString("status")))throw new SecurityException("An exact settled original project publication is required.");
        JSONObject snapshot=store.scopedConversationContextMetadata(state.getString("project"),state.getString("conversation"),state.getString("contextRecordId"));
        JSONObject row=snapshot.getJSONObject("records").optJSONObject(state.getString("contextRecordId")),context=result.getJSONObject("context");
        if(row==null||!state.getString("contextRecordId").equals(result.opt("contextRecordId"))||!SCHEMA.equals(row.opt("native_origin"))||!"memory".equals(row.opt("category"))||!CONTEXT.equals(row.opt("predicate"))||!state.getString("project").equals(row.opt("project"))||!state.getString("conversation").equals(row.opt("subject"))||!("conversation:"+state.getString("conversation")).equals(row.opt("scope"))||!ControlCognitiveTasks.requestSha256(context).equals(ControlCognitiveTasks.requestSha256(row.getJSONObject("value"))))throw new SecurityException("The selected canonical publication has been withdrawn or changed.");
        validateSources(state,snapshot);JSONObject a=result.getJSONObject("answers"),c=a.getJSONObject("candidate");String source=sourceIdentity(req);JSONObject original=context.getJSONObject("discourse").getJSONObject("lastOriginalSourceProgram").getJSONObject("body");
        for(String k:new String[]{"sourceRoot","mechanismDigest","originalObjective","program","prospectiveEvaluation","complete","publicationAuthorized","externalEffectsAuthorized"})if(!ControlCognitiveTasks.requestSha256(new JSONObject().put("v",c.get(k))).equals(ControlCognitiveTasks.requestSha256(new JSONObject().put("v",original.get(k)))))throw new SecurityException("Original construction receipt and retained project identity differ.");
        if(!"asterion.control.interaction-result/1".equals(result.opt("schema"))||!"answered".equals(result.opt("state"))||!"original-native-source-constructed".equals(a.opt("status"))||!source.equals(result.getJSONObject("grounding").opt("utteranceSource"))||!source.equals(c.opt("sourceRoot"))||!Boolean.TRUE.equals(c.opt("complete"))||!Boolean.FALSE.equals(c.opt("externalEffectsAuthorized"))||!Boolean.FALSE.equals(c.opt("publicationAuthorized"))||!"asterion.program/1".equals(c.getJSONObject("program").opt("schema"))||!c.optString("mechanismDigest").matches("[0-9a-f]{64}")||c.getJSONArray("prospectiveEvaluation").length()==0)throw new SecurityException("No closed original project is bound to this exact published turn.");
        JSONObject slim=new JSONObject();for(String k:new String[]{"program","sourceRoot","mechanismDigest","complete","publicationAuthorized","externalEffectsAuthorized","prospectiveEvaluation"})slim.put(k,c.get(k));
        JSONObject label=new JSONObject().put("taskId",task.getString("id")).put("ownerResultDigest",wantedDigest).put("project",state.getString("project")).put("conversation",state.getString("conversation")).put("projectSource",source).put("mechanismDigest",c.getString("mechanismDigest")).put("contextRecord",state.getString("contextRecordId"));
        return new JSONObject().put("choice",label).put("projectCandidate",slim).put("sourceDependencies",new JSONArray(state.getJSONArray("sourceDependencies").toString()));
    }
    static JSONArray dependentRecords(JSONObject snapshot,String root)throws Exception{
        java.util.LinkedHashSet<String> ids=new java.util.LinkedHashSet<>();ids.add(root);JSONObject rows=snapshot.getJSONObject("records");boolean more;
        JSONObject target=rows.optJSONObject(root);
        if(target!=null&&(CONTEXT.equals(target.optString("predicate"))||SOURCE_LEARNING.equals(target.optString("predicate")))){
            JSONObject value=target.optJSONObject("value");JSONObject learning=value==null?null:SOURCE_LEARNING.equals(target.optString("predicate"))?value:value.optJSONObject("nativeLearning");
            JSONObject semantic=learning==null?null:learning.optJSONObject("sourceSemantic"),observations=semantic==null?null:semantic.optJSONObject("observations");
            if(observations!=null)for(java.util.Iterator<String> it=rows.keys();it.hasNext();){String id=it.next();JSONObject row=rows.getJSONObject(id);
                if(!(CONTEXT.equals(row.optString("predicate"))||SOURCE_LEARNING.equals(row.optString("predicate")))||!target.optString("scope").equals(row.optString("scope"))||
                    !target.optString("project").equals(row.optString("project"))||!target.optString("subject").equals(row.optString("subject")))continue;
                JSONObject candidate=row.optJSONObject("value"),candidateLearning=candidate==null?null:SOURCE_LEARNING.equals(row.optString("predicate"))?candidate:candidate.optJSONObject("nativeLearning");
                JSONObject candidateSemantic=candidateLearning==null?null:candidateLearning.optJSONObject("sourceSemantic"),candidateObservations=candidateSemantic==null?null:candidateSemantic.optJSONObject("observations");
                if(candidateObservations!=null)for(java.util.Iterator<String> keys=observations.keys();keys.hasNext();)if(candidateObservations.has(keys.next())){ids.add(id);break;}
            }
        }
        do{more=false;for(java.util.Iterator<String> it=rows.keys();it.hasNext();){String id=it.next();JSONObject row=rows.getJSONObject(id),value=row.optJSONObject("value");
            boolean descendant=CONTEXT.equals(row.optString("predicate"))&&value!=null&&ids.contains(value.optString("predecessorContextRecord",""));
            boolean experience=SCHEMA.equals(row.optString("native_origin"))&&"experience".equals(row.optString("category"))&&ids.contains(row.optString("native_context_record",""));
            JSONArray evidence=row.optJSONArray("native_evidence_records");if(SCHEMA.equals(row.optString("native_origin"))&&evidence!=null)
                for(int i=0;i<evidence.length();i++)if(ids.contains(evidence.getString(i)))experience=true;
            if((descendant||experience)&&ids.add(id))more=true;
        }}while(more);return new JSONArray(ids);
    }
    private static void collectEvidence(Object value,TreeSet<String> ids)throws Exception{
        if(value instanceof JSONObject){JSONObject object=(JSONObject)value;for(java.util.Iterator<String> it=object.keys();it.hasNext();){String key=it.next();Object item=object.get(key);
            if(java.util.Set.of("sourceId","source_id","source","sourceRoot","sources","source_ids","sourceRoots","sourceDependencies","sourceWork","sourceWorks","source_roots","source_works","evidence","utteranceSource","native_evidence_records","priorRecord","contextRecordId","predecessorContextRecord","record_ids","recordIds").contains(key)){
                if(item instanceof String)ids.add((String)item);else if(item instanceof JSONArray){JSONArray array=(JSONArray)item;for(int i=0;i<array.length();i++)if(array.get(i) instanceof String)ids.add(array.getString(i));}}
            collectEvidence(item,ids);
        }}else if(value instanceof JSONArray){JSONArray array=(JSONArray)value;for(int i=0;i<array.length();i++)collectEvidence(array.get(i),ids);}
    }
    /** Existing exact evidence identities, including transitive record support.
     * Unknown labels do not invent durable sources or independent authority. */
    static JSONObject evidenceDependencies(JSONObject snapshot,Object... values)throws Exception{
        TreeSet<String> pending=new TreeSet<>(),seen=new TreeSet<>(),sources=new TreeSet<>(),records=new TreeSet<>();
        for(Object value:values)collectEvidence(value,pending);
        JSONObject knownSources=snapshot.getJSONObject("sources"),knownRecords=snapshot.getJSONObject("records");
        while(!pending.isEmpty()){String id=pending.pollFirst();if(!seen.add(id))continue;
            if(knownSources.has(id))sources.add(id);
            if(knownRecords.has(id)){records.add(id);collectEvidence(knownRecords.getJSONObject(id).optJSONArray("supports"),pending);}}
        return new JSONObject().put("source_ids",new JSONArray(sources)).put("record_ids",new JSONArray(records));
    }
    private static JSONObject suspendedConversationReport(JSONObject result,boolean stalled)throws Exception{
        result.remove("context");result.remove("checkpoint");
        result.put("continuationInTaskCheckpoint",true).put("hostSchema",SCHEMA).put("objectiveComplete",false);
        if(stalled)result.put("blocked",true).put("blockKind","resource-admission")
            .put("reason","A different resource grant is required to advance the retained cursor");
        JSONObject profile=policyBoundary(result);
        if(profile!=null)result.put("blocked",true).put("blockKind","native-profile").put("policyBoundary",profile)
            .put("reason","A compatible acquired profile is required; physical grant renewal cannot change it");
        return result;
    }
    /** Lossless source/proof interning. Only exact host-native relocation
     * paths are interpreted; original user/source objects cannot create
     * reference markers or alter the source authorization boundary. */
    private static String exactPointerToken(String encoded)throws Exception{
        StringBuilder out=new StringBuilder();for(int i=0;i<encoded.length();i++){char c=encoded.charAt(i);if(c!='~'){out.append(c);continue;}if(++i>=encoded.length())throw new SecurityException("native_interned_pointer_escape");char n=encoded.charAt(i);if(n=='0')out.append('~');else if(n=='1')out.append('/');else throw new SecurityException("native_interned_pointer_escape");}return out.toString();
    }
    private static int exactPointerIndex(String token,JSONArray values)throws Exception{
        if(!token.matches("0|[1-9][0-9]*"))throw new SecurityException("native_interned_pointer_index");int index;try{index=Integer.parseInt(token);}catch(NumberFormatException e){throw new SecurityException("native_interned_pointer_index",e);}if(index<0||index>=values.length())throw new SecurityException("native_interned_pointer_bounds");return index;
    }
    private static void setExactInternedPointer(JSONObject result,String pointer,Object value)throws Exception{
        if(!pointer.startsWith("/")||pointer.startsWith("/exactInternedInteractionTransport"))throw new SecurityException("native_interned_pointer_scope");String[] tokens=pointer.substring(1).split("/",-1);Object parent=result;for(int i=0;i<tokens.length-1;i++){String key=exactPointerToken(tokens[i]);if(parent instanceof JSONObject object){if(!object.has(key))throw new SecurityException("native_interned_pointer_missing");parent=object.get(key);}else if(parent instanceof JSONArray array){parent=array.get(exactPointerIndex(key,array));}else throw new SecurityException("native_interned_pointer_type");}String leaf=exactPointerToken(tokens[tokens.length-1]);if(parent instanceof JSONObject object){if(!object.has(leaf)||!object.isNull(leaf))throw new SecurityException("native_interned_nonnull_preimage");object.put(leaf,value);}else if(parent instanceof JSONArray array){int index=exactPointerIndex(leaf,array);if(!array.isNull(index))throw new SecurityException("native_interned_nonnull_preimage");array.put(index,value);}else throw new SecurityException("native_interned_pointer_type");
    }
    // Each mutable original tree was independent before transport. Restore
    // independent mutable JSON containers rather than sharing a new alias
    // that could change an unrelated sealed source/proof after a host edit.
    private static Object cloneExactInternedValue(Object value)throws Exception{
        if(value instanceof JSONObject object){JSONObject copy=new JSONObject();for(java.util.Iterator<String> it=object.keys();it.hasNext();){String key=it.next();copy.put(key,cloneExactInternedValue(object.get(key)));}return copy;}
        if(value instanceof JSONArray array){JSONArray copy=new JSONArray();for(int i=0;i<array.length();i++)copy.put(cloneExactInternedValue(array.get(i)));return copy;}return value;
    }
    private static void rehydrateInternedResult(JSONObject result)throws Exception{
        JSONObject transport=result.optJSONObject("exactInternedInteractionTransport");if(transport==null)return;JSONObject checkpoint=result.getJSONObject("checkpoint");if(!"asterion.control.exact-interned-interaction-output/1".equals(transport.optString("schema"))||!Boolean.TRUE.equals(transport.opt("originalReviewAuthorityUnchanged"))||!checkpoint.getString("digest").equals(transport.optString("checkpointDigest")))throw new SecurityException("native_interned_result_binding_changed");
        JSONArray values=transport.getJSONArray("values"),refs=transport.getJSONArray("references");int[] used=new int[values.length()];java.util.TreeSet<String> paths=new java.util.TreeSet<>();for(int i=0;i<refs.length();i++){JSONObject ref=refs.getJSONObject(i);String path=ref.getString("path");int slot=ref.getInt("slot");if(slot<0||slot>=values.length()||paths.contains(path))throw new SecurityException("native_interned_duplicate_reference");for(int slash=path.indexOf('/',1);slash>=0;slash=path.indexOf('/',slash+1))if(paths.contains(path.substring(0,slash)))throw new SecurityException("native_interned_overlapping_reference");String next=paths.ceiling(path+"/");if(next!=null&&next.startsWith(path+"/"))throw new SecurityException("native_interned_overlapping_reference");paths.add(path);used[slot]++;}
        for(int count:used)if(count<2)throw new SecurityException("native_interned_unshared_value");for(int i=0;i<refs.length();i++){JSONObject ref=refs.getJSONObject(i);setExactInternedPointer(result,ref.getString("path"),cloneExactInternedValue(values.get(ref.getInt("slot"))));}result.remove("exactInternedInteractionTransport");
    }
    /** Rehydrate only negotiated, fixed exact field references from the
     * sealed durable native checkpoint. This is a transport representation,
     * not a new inference, evidence source, permission or context revision. */
    private static JSONObject rehydrateSharedCheckpointResult(JSONObject result)throws Exception{
        rehydrateInternedResult(result);
        JSONObject shared=result.optJSONObject("exactSharedCheckpointTransport");
        if(shared==null)return result;
        JSONObject checkpoint=result.optJSONObject("checkpoint"),value=checkpoint==null?null:checkpoint.optJSONObject("value"),context=result.optJSONObject("context");
        if(value==null||context==null||!"asterion.control.exact-shared-interaction-output/1".equals(shared.optString("schema"))||
           !checkpoint.getString("digest").equals(shared.optString("checkpointDigest"))||!Boolean.TRUE.equals(shared.opt("originalReviewAuthorityUnchanged")))throw new SecurityException("native_shared_checkpoint_output_binding_changed");
        Set<String> allowedTop=Set.of("meaning","interpretations","answers","plan","capabilityPlans","blocker","revisionReceipt","generalObjectiveAnalysis"),seen=new java.util.HashSet<>();
        JSONArray top=shared.getJSONArray("sharedTopLevelFields"),nested=shared.getJSONArray("sharedContextFields");
        for(int i=0;i<top.length();i++){String k=top.getString(i),source=k.equals("generalObjectiveAnalysis")?"objectiveAnalysis":k;if(!allowedTop.contains(k)||!seen.add(k)||result.has(k)||!value.has(source))throw new SecurityException("native_shared_checkpoint_field_changed");result.put(k,value.get(source));}
        seen.clear();
        for(int i=0;i<nested.length();i++){String k=nested.getString(i),source=switch(k){case "knowledge"->"knowledge";case "nativeLearning"->"learning";case "selfModel"->"experiences";case "discourse"->"discourse";default->"";};
            if(source.isEmpty()||!seen.add(k)||context.has(k)||!value.has(source))throw new SecurityException("native_shared_context_field_changed");context.put(k,value.get(source));}
        result.remove("exactSharedCheckpointTransport");return result;
    }
    /** The compact JNI wire request omits its durable predecessor. The
     * synchronous trusted host adapter must nevertheless classify it as a
     * continuation, revalidate its original model and sources, and never
     * rebuild initial inputs. This scope is process/thread-local, not a
     * caller-provided field or a second retained copy of a checkpoint. */
    private record CompactHostCheckpoint(JSONObject request,JSONObject checkpoint){}
    private static final ThreadLocal<CompactHostCheckpoint> compactHostCheckpoint=new ThreadLocal<>();
    static JSONObject authenticatedHostCheckpoint(JSONObject request)throws Exception{
        JSONObject durable=request.optJSONObject("checkpoint"),reference=request.optJSONObject("checkpointReference");
        if(reference==null)return durable;
        CompactHostCheckpoint admitted=compactHostCheckpoint.get();
        if(durable!=null||admitted==null||admitted.request()!=request||
            !"asterion.control.host-local-interaction-reference/1".equals(reference.optString("schema"))||
            !Boolean.TRUE.equals(reference.opt("durableCheckpointRemainsAuthoritative"))||!reference.optString("token").matches("[a-f0-9]{64}")||
            !admitted.checkpoint().getString("digest").equals(reference.optString("checkpointDigest"))||
            !request.optString("requestId").equals(reference.optString("requestId"))||
            !request.optString("objectiveId").equals(reference.optString("objectiveId"))||
            !request.optString("sourceId").equals(reference.optString("sourceId")))throw new SecurityException("native_host_compact_checkpoint_scope_changed");
        return admitted.checkpoint();
    }
    static boolean initialHostInteraction(JSONObject request)throws Exception{
        return "cognition.interact".equals(request.opt("operation"))&&authenticatedHostCheckpoint(request)==null&&request.opt("text") instanceof String;
    }
    private static JSONObject scopedCompactKernelCall(JSONObject compact,JSONObject checkpoint,Kernel kernel)throws Exception{
        CompactHostCheckpoint prior=compactHostCheckpoint.get();compactHostCheckpoint.set(new CompactHostCheckpoint(compact,checkpoint));
        try{return kernel.call(compact);}finally{if(prior==null)compactHostCheckpoint.remove();else compactHostCheckpoint.set(prior);}
    }
    /** A host-only physical refusal to reopen the *same* independently
     * reviewed numerical model. No native step was run and no new result
     * or objective fulfillment may be inferred. */
    static final class DialogueResourcePause extends Exception{
        final String modelPin;final long minimumMemoryBytes;
        DialogueResourcePause(String modelPin,long minimumMemoryBytes){super("Exact reviewed native dialogue model needs a renewed physical memory grant");this.modelPin=modelPin;this.minimumMemoryBytes=minimumMemoryBytes;}
        JSONObject blocker()throws Exception{return new JSONObject().put("kind","memory").put("minimumMemoryBytes",minimumMemoryBytes).put("actualOriginalReviewedModelCheckpointSha256",modelPin).put("actualNativeStepNotExecuted",true).put("externalEffectsAuthorized",false);}
        JSONObject stopped(JSONObject exactCheckpoint,boolean durable)throws Exception{
            if(exactCheckpoint==null||!exactCheckpoint.optString("digest").matches("[a-f0-9]{64}"))throw new SecurityException("native_dialogue_resource_cursor_unavailable");
            return new JSONObject().put("ok",true).put("state","suspended").put("blocked",true).put("blockKind","resource-admission").put("objectiveComplete",false)
                .put("hostSchema",SCHEMA).put("continuationInTaskCheckpoint",durable).put("actualHostResourceStopOnly",true).put("actualPreservedCheckpointDigest",exactCheckpoint.getString("digest"))
                .put("reason",getMessage()).put("blocker",blocker());
        }
    }
    /** Optional exact native in-process cursor: the encrypted durable
     * checkpoint remains the authority and the fallback. No new source or
     * continuation is granted by the token itself. */
    private static JSONObject callWithExactCursorCache(JSONObject state,JSONObject nativeRequest,Kernel kernel)throws Exception{
        nativeRequest.put("cacheContinuation",true).put("compactHostResult",true).put("compactHostContextDiscourse",true).put("internExactNativeResult",true);
        JSONObject reference=state.optJSONObject("localCursorReference"),checkpoint=nativeRequest.optJSONObject("checkpoint");
        if(reference!=null&&checkpoint!=null&&!nativeRequest.has("rebaseContext")&&!nativeRequest.has("appendReviewedObservation")&&
            !nativeRequest.has("removeSources")&&!nativeRequest.has("removeRules")&&
            "asterion.control.host-local-interaction-reference/1".equals(reference.optString("schema"))&&
            checkpoint.getString("digest").equals(reference.optString("checkpointDigest"))&&
            nativeRequest.optString("requestId").equals(reference.optString("requestId"))&&
            nativeRequest.optString("objectiveId").equals(reference.optString("objectiveId"))&&
            nativeRequest.optString("sourceId").equals(reference.optString("sourceId"))){
            JSONObject compact=new JSONObject();
            for(java.util.Iterator<String> it=nativeRequest.keys();it.hasNext();){String key=it.next();if(!"checkpoint".equals(key))compact.put(key,nativeRequest.get(key));}
            compact.put("checkpointReference",reference);
            try{return rehydrateSharedCheckpointResult(scopedCompactKernelCall(compact,checkpoint,kernel));}
            catch(IllegalStateException unavailable){
                // A missing volatile cursor has not executed a native step.
                // Resume the exact already-admitted durable checkpoint once.
                String detail=unavailable.getMessage();
                if(detail==null||!detail.startsWith("E_CURSOR_CACHE_MISS:"))throw unavailable;
                state.remove("localCursorReference");
            }
        }
        return rehydrateSharedCheckpointResult(kernel.call(nativeRequest));
    }
    private static void retainExactCursorReference(JSONObject state,JSONObject nativeRequest,JSONObject checkpoint,JSONObject result)throws Exception{
        JSONObject reference=result.optJSONObject("continuationReference");result.remove("continuationReference");state.remove("localCursorReference");
        if(reference==null||!"suspended".equals(result.optString("state")))return;
        if(!"asterion.control.host-local-interaction-reference/1".equals(reference.optString("schema"))||
            !checkpoint.getString("digest").equals(reference.optString("checkpointDigest"))||
            !nativeRequest.optString("requestId").equals(reference.optString("requestId"))||
            !nativeRequest.optString("objectiveId").equals(reference.optString("objectiveId"))||
            !nativeRequest.optString("sourceId").equals(reference.optString("sourceId"))||
            !Boolean.TRUE.equals(reference.opt("durableCheckpointRemainsAuthoritative"))||!reference.optString("token").matches("[0-9a-f]{64}"))
            throw new SecurityException("native_continuation_cache_scope_changed");
        state.put("localCursorReference",reference);
    }
    private static void validateObjectiveReturn(JSONObject result,JSONObject original,String expectedSource){
        ControlObjectiveOutcome.View view=ControlObjectiveOutcome.inspectOwner(result,original,expectedSource);
        if(view.present()&&!view.valid())throw new SecurityException("native_objective_outcome_binding_changed:"+view.diagnostic());
        if(!view.present()&&ControlObjectiveOutcome.legacyIncomplete(result))try{result.put("objectiveComplete",false);}catch(Exception unavailable){throw new IllegalStateException(unavailable);}
    }
    JSONObject run(JSONObject request,ControlCognitiveTasks.Execution execution,Kernel kernel)throws Exception{
        if(execution==null)throw new IllegalStateException("durable_cognitive_task_required");
        JSONObject envelope=execution.checkpoint(),state=envelope.optJSONObject("nativeCognition");
        String taskRequestDigest=execution.requestSha256();
        if(state==null){state=prepare(request,kernel);envelope.put("nativeCognition",state);execution.checkpoint(envelope);}
        if(!SCHEMA.equals(state.optString("schema"))||!requestIdentity(request).equals(state.getString("requestIdentity")))
            throw new SecurityException("cognitive_continuation_input_changed");
        JSONObject nativeRequest=state.getJSONObject("nativeRequest");
        long reservation=request.optLong("memory_bytes",32L<<20);
        JSONObject grant=request.optJSONObject("grant");grant=grant==null?new JSONObject():copy(grant);
        if(!grant.has("work"))grant.put("work",20000);if(!grant.has("transitions"))grant.put("transitions",8);
        // Leave host memory for decrypted input, the JNI envelope and durable copying.
        grant.put("memoryBytes",Math.min(grant.optLong("memoryBytes",reservation/4),reservation/4));
        nativeRequest.put("grant",grant).put("memory_bytes",reservation).put("requestId",request.getString("requestId"));
        while(true){
            execution.checkCancelled();JSONObject observed=store.evidenceMetadata();validateSources(state,observed);
            JSONObject recovered=recoverPublishedContext(state,observed);
            if(recovered!=null){validateObjectiveReturn(recovered,request,sourceIdentity(request));execution.checkCancelled();return recovered;}
            if(!sameContext(state,observed)){
                JSONObject head=contextHead(state,observed);
                if(head==null)throw new SecurityException("cognitive_context_removed");
                nativeRequest.put("rebaseContext",copy(head.getJSONObject("value")));
                state.put("priorRecord",head.getString("id"));state.remove("contextRecordId");state.remove("contextPublication");
                state.remove("suspendedReturn");state.remove("localCursorReference");
                TreeSet<String> sources=new TreeSet<>();sources.add(state.getString("sourceId"));sources.add(state.getString("deviceSource"));
                if(state.has("retainedLanguageModelSource"))sources.add(state.getString("retainedLanguageModelSource"));
                if(!state.getString("modelRevision").equals(head.getJSONObject("value").opt("modelRevision")))
                    throw new SecurityException("native_context_model_revision_changed");
                JSONArray dependencies=head.getJSONObject("value").getJSONArray("sourceDependencies");for(int i=0;i<dependencies.length();i++)sources.add(dependencies.getString(i));
                JSONArray projectPins=ControlProjectKnowledge.combinePins(state.optJSONArray("projectKnowledgePins"),head.getJSONObject("value").optJSONArray("projectKnowledgePins"));
                sources.addAll(ControlProjectKnowledge.validatePins(observed,projectPins,state.getString("project"),state.getString("modelRevision")));
                if(projectPins.length()>0)state.put("projectKnowledgePins",projectPins).put("native_evidence_records",ControlProjectKnowledge.recordIds(projectPins));
                state.put("sourceDependencies",new JSONArray(sources));
                // Register newly consumed evidence before entering JNI. Source
                // deletion must see this active reader, and a durable deletion
                // fence rejects a snapshot read just before its source vanished.
                envelope.put("nativeCognition",state);execution.checkpoint(envelope);
            }else if(state.has("suspendedReturn")){
                JSONObject retained=state.getJSONObject("suspendedReturn"),report=retained.getJSONObject("report");
                if(!taskRequestDigest.equals(retained.opt("requestSha256"))||
                    !state.optString("priorRecord","").equals(retained.opt("priorRecord"))||
                    !"suspended".equals(report.opt("state"))||!SCHEMA.equals(report.opt("hostSchema"))||
                    !Boolean.FALSE.equals(report.opt("objectiveComplete"))||!Boolean.TRUE.equals(report.opt("blocked"))||
                    !Boolean.TRUE.equals(report.opt("continuationInTaskCheckpoint"))||
                    nativeRequest.optJSONObject("checkpoint")==null)
                    throw new SecurityException("conversation_stop_receipt_binding_changed");
                validateObjectiveReturn(report,request,sourceIdentity(request));execution.checkCancelled();return report;
            }
            JSONObject result;
            try{result=callWithExactCursorCache(state,nativeRequest,kernel);}
            catch(DialogueResourcePause unavailable){
                // The old exact encrypted continuation already exists. This
                // host receipt explicitly reports that no native step ran;
                // use the ordinary scheduler grant-renewal path. Do not
                // manufacture a native outcome or publish a context.
                JSONObject report=unavailable.stopped(nativeRequest.optJSONObject("checkpoint"),true);
                execution.checkCancelled();JSONObject observedAfter=store.evidenceMetadata();validateSources(state,observedAfter);
                if(!sameContext(state,observedAfter))continue;
                state.put("suspendedReturn",new JSONObject().put("requestSha256",taskRequestDigest).put("priorRecord",state.optString("priorRecord","")).put("report",report));
                envelope.put("nativeCognition",state);execution.checkpoint(envelope);execution.checkCancelled();return report;
            }
            validateObjectiveReturn(result,request,sourceIdentity(request));JSONObject checkpoint=result.optJSONObject("checkpoint");
            if(checkpoint==null)throw new IllegalStateException("native_interaction_continuation_missing");
            retainExactCursorReference(state,nativeRequest,checkpoint,result);
            JSONObject previous=nativeRequest.optJSONObject("checkpoint");
            nativeRequest.put("checkpoint",checkpoint);state.put("nativeRequest",nativeRequest);
            nativeRequest.remove("rebaseContext");nativeRequest.remove("knowledge");nativeRequest.remove("selfModel");nativeRequest.remove("discourse");nativeRequest.remove("nativeLearning");nativeRequest.remove("model");nativeRequest.remove("reviewedSources");
            JSONObject progress=result.optJSONObject("progress");boolean suspended="suspended".equals(result.optString("state"));
            boolean unchanged=suspended&&stalled(previous,checkpoint,result);
            state.put("presentation",new JSONObject().put("state",result.optString("state")).put("phase",result.optString("phase"))
                .put("answer",result.opt("answer")).put("objectiveComplete",result.optBoolean("objectiveComplete",false)).put("progress",progress));
            ControlObjectiveOutcome.View observedOutcome=ControlObjectiveOutcome.inspect(result);
            if(observedOutcome.present()&&observedOutcome.valid())state.getJSONObject("presentation")
                .put("answerState",observedOutcome.answerState()).put("fulfillmentState",observedOutcome.fulfillment())
                .put("meaningfulAnswerDelivered",observedOutcome.meaningful()).put("verifiedExternalEffect",observedOutcome.verifiedExternalEffect());
            // Stop evidence is bound to this exact request/grant and predecessor.
            // A pause or process death before scheduler settlement must not run
            // the known denied grant again. A real interruption is still live.
            JSONObject suspendedReport=null;
            if(unchanged&&!interruptedQuantum(result)&&(!result.has("ok")||Boolean.TRUE.equals(result.opt("ok")))){
                suspendedReport=suspendedConversationReport(result,true);
                state.put("suspendedReturn",new JSONObject().put("requestSha256",taskRequestDigest)
                    .put("priorRecord",state.optString("priorRecord","")).put("report",suspendedReport));
            }
            // A completed native quantum is saved even if the host requests a pause
            // while JNI is returning; deletion still forbids resurrecting a cursor.
            envelope.put("nativeCognition",state);execution.checkpointCompletedQuantum(envelope);
            boolean retryInterrupted=suspended&&unchanged&&policyBoundary(result)==null
                &&interruptedQuantum(result)&&execution.interruptedPauseMayResume();
            if(!suspended||(unchanged&&!retryInterrupted)){
                execution.checkCancelled();JSONObject snapshot=store.evidenceMetadata();
                if(!sameContext(state,snapshot))continue;
                // A suspended turn owns its partial work but cannot publish it
                // as the next turn's context or active learned parameters.
                if(!suspended){
                    JSONObject publication=prepareContextPublication(state,result,snapshot);
                    if(publication!=null){
                        execution.checkpointCompletedQuantum(envelope);
                        JSONObject committed=recoverPublishedContext(state,snapshot);
                        if(committed==null){
                            JSONObject independent=independentLearningPublication(state,result.getJSONObject("context"),snapshot);
                            store.apply("native.context.publish",new JSONObject().put("context",publication).put("learning",independent),"conversation:"+state.getString("conversation"));
                            committed=recoverPublishedContext(state,store.evidenceMetadata());
                        }
                        if(committed==null)throw new IllegalStateException("native_context_publication_not_retained");
                        execution.checkCancelled();return committed;
                    }
                }else return suspendedReport==null?suspendedConversationReport(result,unchanged):suspendedReport;
                result.remove("checkpoint");
                return result.put("continuationInTaskCheckpoint",true).put("hostSchema",SCHEMA);
            }
            execution.yieldNativeQuantum();
            result.remove("checkpoint");
            return result.put("objectiveComplete",false).put("continuationInTaskCheckpoint",true).put("hostSchema",SCHEMA);
        }
    }
    private static final java.util.regex.Pattern NATIVE_QUERY_RESOURCE=java.util.regex.Pattern.compile(
        "E_RESOURCE_EXHAUSTED: native query budget \\(work: used ([0-9]+), requested ([0-9]+), limit ([0-9]+); "
        +"read bytes: used ([0-9]+), requested ([0-9]+), limit ([0-9]+)\\)");
    private static JSONObject replayGrant(String diagnostic,long currentMemory)throws Exception{
        java.util.regex.Matcher numbers=NATIVE_QUERY_RESOURCE.matcher(diagnostic);
        if(!numbers.matches())return null;
        try{
            long work=Math.addExact(Long.parseLong(numbers.group(1)),Long.parseLong(numbers.group(2)));
            long workLimit=Long.parseLong(numbers.group(3));
            long read=Math.addExact(Long.parseLong(numbers.group(4)),Long.parseLong(numbers.group(5)));
            long readLimit=Long.parseLong(numbers.group(6));
            if(work<=workLimit&&read<=readLimit)return null;
            JSONObject blocker=new JSONObject().put("kind",work>workLimit?"primitive-grant":"memory")
                .put("requestBasis","exact native replay work and read shortfall");
            if(work>workLimit)blocker.put("requestedPrimitiveWork",work);
            // WP09's replay reads only from the grant remaining after retained
            // chart/generation state. Increase the grant by the denied delta.
            if(read>readLimit)blocker.put("minimumMemoryBytes",Math.addExact(currentMemory,read-readLimit));
            return blocker;
        }catch(ArithmeticException|NumberFormatException unrepresentable){return null;}
    }
    /** Older typed language and planning returns report a native memory stop
     * as a string or under a child result. Normalize those exact contracts
     * into the same diagnosis used for durable physical admission. A new
     * grant remains a proposal; only the scheduler can admit it. */
    static void normalizeTypedResourceStop(String operation,JSONObject result,long currentMemory,long currentPrimitive)throws Exception{
        if(!"suspended".equals(result.opt("state"))||!result.isNull("blocker")||policyBoundary(result)!=null)return;
        if("cognition.language.learn".equals(operation)){
            String reason=result.optString("reason"),stop=result.optString("suspension");
            if("memory".equals(reason)||"memory".equals(stop)){
                JSONObject blocker=new JSONObject().put("kind","memory");
                JSONObject progress=result.optJSONObject("progress");
                long resident=progress==null?0:progress.optLong("residentEstimateBytes",0);
                if(resident>currentMemory)blocker.put("minimumMemoryBytes",resident).put("requestBasis","native original corpus resident estimate");
                else if(currentMemory>0&&currentMemory<=Long.MAX_VALUE-Math.max(1,currentMemory/2))
                    blocker.put("requestedMemoryBytes",currentMemory+Math.max(1,currentMemory/2)).put("requestBasis","explicit corpus memory refusal");
                if(blocker.length()>1)result.put("blocker",blocker);
            }else if("primitive-grant".equals(reason)&&("induction-resource".equals(stop)||"selection-resource".equals(stop))
                &&currentPrimitive>0&&currentPrimitive<=Long.MAX_VALUE-Math.max(1,currentPrimitive/2)){
                result.put("blocker",new JSONObject().put("kind","primitive-grant")
                    .put("requestedPrimitiveWork",currentPrimitive+Math.max(1,currentPrimitive/2))
                    .put("requestBasis","explicit corpus primitive grant exhaustion"));
            }
            return;
        }
        if("cognition.plan.search".equals(operation)){
            JSONObject parallelism=result.optJSONObject("parallelism");
            JSONObject nested=parallelism==null?null:parallelism.optJSONObject("blocker");
            if(nested!=null&&"memory".equals(nested.opt("kind"))){
                result.put("blocker",copy(nested));return;
            }
        }
        boolean language="cognition.language.parse".equals(operation)||"cognition.language.realize".equals(operation);
        String suspension=result.optString("suspension"),diagnostic=result.optString("verificationDiagnostic");
        boolean replayResource=language&&("native-verification-resource".equals(suspension)||"native-realization-resource".equals(suspension)||"native-lexical-preparation-resource".equals(suspension));
        if(replayResource){
            JSONObject replay=replayGrant(diagnostic,currentMemory);
            if(replay!=null){result.put("blocker",replay);return;}
        }
        boolean languageMemory=language&&("memory".equals(suspension)||(replayResource
            &&"E_RESOURCE_EXHAUSTED: retained language state leaves no native workspace".equals(diagnostic)));
        boolean plannerMemory=("cognition.plan.search".equals(operation)||"cognition.plan.learn".equals(operation))
            &&"memory-grant".equals(result.opt("reason"));
        if(!languageMemory&&!plannerMemory)return;
        JSONObject blocker=new JSONObject().put("kind","memory");
        JSONObject progress=result.optJSONObject("progress");
        long resident=languageMemory&&progress!=null?progress.optLong("residentEstimateBytes",0):0;
        if(resident>currentMemory)blocker.put("minimumMemoryBytes",resident).put("requestBasis","native resident estimate");
        else if(currentMemory>0){
            // The producer did not report the staged allocation's exact extent.
            // Increase the physical grant, not the lifetime work allowance.
            long increase=Math.max(1,currentMemory/2);
            if(currentMemory<=Long.MAX_VALUE-increase)
                blocker.put("requestedMemoryBytes",currentMemory+increase).put("requestBasis","adaptive growth after explicit native memory refusal");
        }
        result.put("blocker",blocker);
    }
    // An adjudicated native return travels with its cursor. If the task
    // journal has not settled it yet, do not replay a terminal phase or run
    // the same known insufficient grant again just because the process died.
    private static final String NATIVE_RETURN_SCHEMA="asterion.control.typed-native-return/1";
    private static JSONObject typedReport(JSONObject result,String field,boolean unfinished,
                                          boolean retained)throws Exception{
        if(unfinished)result.put("objectiveComplete",false);
        else if(!result.has("objectiveComplete"))result.put("objectiveComplete",false).put("computationReturned",true);
        if(!result.optBoolean("objectiveComplete",false))result.put("blocked",true)
            .put("blockKind",result.optString("blockKind",unfinished?"resource-admission":"independent-evidence-or-competence"));
        if(unfinished&&policyBoundary(result)!=null)result.put("blocked",true).put("blockKind","native-profile");
        if(unfinished&&!retained)result.put("blockKind","missing-native-continuation");
        result.remove(field);
        return result.put("continuationInTaskCheckpoint",retained).put("hostSchema",SCHEMA);
    }
    // Avoid reserializing the hydrated original corpus or superseded DOM
    // checkpoint before discarding them from the next durable cursor.
    private static JSONObject typedCursor(JSONObject previous,String field,JSONObject successor,
                                          boolean retainedCorpus,boolean retainedDocument,boolean retainedRepository,boolean retainedTrial)throws Exception{
        if(!retainedCorpus&&!retainedDocument&&!retainedRepository&&!retainedTrial)return copy(previous);
        JSONObject next=new JSONObject();
        for(java.util.Iterator<String> keys=previous.keys();keys.hasNext();){
            String key=keys.next();
            if((retainedCorpus&&"documents".equals(key))||(retainedDocument&&"sourceText".equals(key))||(retainedRepository&&("snapshot".equals(key)||"maintenance".equals(key)||"reviewedSourceIndex".equals(key)||"priorCompilerCandidate".equals(key)))||(retainedTrial&&"model".equals(key))
                ||(successor!=null&&field.equals(key)))continue;
            Object value=previous.get(key);
            next.put(key,value instanceof JSONObject object?copy(object):
                value instanceof JSONArray rows?new JSONArray(rows.toString()):value);
        }
        return next;
    }
    /** Preserve every original question emitted by a resumable protocol
     * probe in the same encrypted task checkpoint as its native cursor. A
     * resumed task must not silently return only its final page. These are
     * requests for original observations, never independent proof or effects. */
    private static JSONObject collectProtocolProbePage(JSONObject envelope,JSONObject request,JSONObject result,long reservation)throws Exception{
        if(!"cognition.induction.protocol_probe".equals(request.opt("operation"))||
            !"asterion.control.owned-protocol-behavior-probes/1".equals(result.opt("schema")))return result;
        String pin=request.getString("modelDigest");
        if(!pin.equals(result.opt("candidateModelDigest"))||!Boolean.FALSE.equals(result.opt("candidateOutputsSupplied"))||
            !Boolean.TRUE.equals(result.opt("originalObservationRequired"))||!Boolean.FALSE.equals(result.opt("externalEffectsAuthorized")))
            throw new SecurityException("native_protocol_probe_identity_changed");
        JSONArray page=result.getJSONArray("probes");
        JSONObject prior=envelope.optJSONObject("protocolProbeCollection");
        if(prior!=null&&(!pin.equals(prior.opt("modelDigest"))||request.getLong("eventSequenceDepth")!=prior.getLong("eventSequenceDepth")))
            throw new SecurityException("retained_protocol_probe_identity_changed");
        JSONArray saved=prior==null?new JSONArray():prior.getJSONArray("probes");
        long count=prior==null?0:prior.getLong("pages");
        // Account for simultaneous serialized copies and decoded objects
        // inside the host reservation. This is an adaptive physical request,
        // not an arbitrary limit on total generated questions or task life.
        long serialized=(long)saved.toString().getBytes(java.nio.charset.StandardCharsets.UTF_8).length+
            page.toString().getBytes(java.nio.charset.StandardCharsets.UTF_8).length;
        long estimate=serialized>Long.MAX_VALUE/6?Long.MAX_VALUE:serialized*6+(1L<<20);
        if(estimate>reservation/2){
            JSONObject stopped=new JSONObject().put("schema","asterion.control.owned-protocol-behavior-probes/1")
                .put("state","suspended").put("complete",false).put("objectiveComplete",false)
                .put("retainedProbeCount",saved.length()).put("externalEffectsAuthorized",false)
                .put("blocker",new JSONObject().put("kind","memory").put("requestedMemoryBytes",estimate)
                    .put("requestBasis","retained original behavioral question page physical admission"));
            if(request.optJSONObject("checkpoint")!=null)stopped.put("checkpoint",request.getJSONObject("checkpoint"));
            return stopped;
        }
        // The native computation and retained page are committed together
        // below; restoring a prior checkpoint cannot append a consumed page.
        for(int i=0;i<page.length();i++){
            JSONObject question=page.getJSONObject(i);
            if(!Boolean.TRUE.equals(question.opt("originalObservationRequired"))||question.has("expected"))
                throw new SecurityException("native_protocol_probe_question_scope_changed");
            saved.put(question);
        }
        envelope.put("protocolProbeCollection",new JSONObject().put("modelDigest",pin)
            .put("eventSequenceDepth",request.getLong("eventSequenceDepth")).put("pages",count+1).put("probes",saved));
        result.put("retainedProbeCount",saved.length()).put("retainedProbePages",count+1);
        if("generated".equals(result.opt("state")))result.put("probes",saved);
        return result;
    }
    /** A typed operation continuation is protocol dispatch, not text interpretation. */
    static JSONObject runComputation(JSONObject original,ControlCognitiveTasks.Execution execution,Kernel kernel)throws Exception{
        // Old queued generic computations must also fail closed. Only
        // ControlReviewedEvidence's host-owned transient lane can attach them.
        if(original.has("reviewedSources")||original.has("reviewedSourcePins"))
            throw new SecurityException("reviewed_source_evidence_requires_owner_selection");
        JSONObject envelope=execution.checkpoint(),request=envelope.optJSONObject("nativeComputation");
        // Capture the stable, host-owned request identity before invoking JNI.
        // A late owner pause must not prevent the completed return from sealing.
        String taskRequestDigest=execution.requestSha256();
        JSONObject pending=envelope.optJSONObject("typedNativeReturn");
        if(pending!=null){
            JSONObject report=pending.getJSONObject("report");
            if(request==null||!NATIVE_RETURN_SCHEMA.equals(pending.opt("schema"))
                ||!taskRequestDigest.equals(pending.opt("requestSha256"))
                ||!SCHEMA.equals(report.opt("hostSchema"))||!ControlCognitiveTasks.validCompletionFlags(report))
                throw new SecurityException("typed_native_return_binding_changed");
            execution.checkCancelled();
            return report;
        }
        if(request==null){
            if(original.has("checkpoint")||original.has("generationCheckpoint")||original.has("rebaseContext")||original.has("appendReviewedObservation")||original.has("nativeLearning")||original.has("discourse"))throw new SecurityException("caller_cannot_supply_authenticated_continuation");
            // The first retained-corpus quantum is hydrated just like a
            // resumed one. Do not copy the large original documents merely
            // to replace the duplicate with the same host-owned reference.
            request=(ControlCorpusAcquisition.retained(original)||ControlRepositoryAcquisition.retained(original)||ControlLanguageTrial.retained(original)||ControlLanguageTrial.Integration.retained(original)||ControlDocumentAcquisition.hasModel(original))?
                typedCursor(original,"checkpoint",null,ControlCorpusAcquisition.retained(original),false,ControlRepositoryAcquisition.retained(original),ControlLanguageTrial.retained(original)||ControlRepositoryAcquisition.hasGroundingBase(original)||ControlLanguageTrial.Integration.retained(original)||ControlDocumentAcquisition.hasModel(original)):copy(original);}
        request.put("requestId",original.getString("requestId"));
        if(ControlCorpusAcquisition.retained(original)){
            // Resumable corpus cursor carries only the host's immutable
            // references; exact original bytes are hydrated for this grant.
            request.put("documents",original.getJSONArray("documents"));
        }
        if(ControlRepositoryAcquisition.retained(original))request.put("snapshot",original.getJSONObject("snapshot"));
        if(ControlRepositoryAcquisition.retained(original)&&original.has("compilerContinuationParentTaskId"))
            request.put("priorCompilerCandidate",original.getJSONObject("priorCompilerCandidate"));

        if(ControlRepositoryAcquisition.retained(original)&&ControlRepositoryAcquisition.PRODUCT_DESIGN_OPERATION.equals(original.opt("operation")))
            request.put("reviewedSourceIndex",original.getJSONObject("reviewedSourceIndex"));
        if(ControlRepositoryAcquisition.retained(original)&&ControlRepositoryAcquisition.ASSEMBLY_OPERATION.equals(original.opt("operation")))
            request.put("maintenance",original.getJSONObject("maintenance"));
        if(ControlRepositoryAcquisition.hasGroundingBase(original)||ControlLanguageTrial.Integration.retained(original))request.put("model",original.getJSONObject("model"));
        if(ControlDocumentAcquisition.hasModel(original)){
            JSONObject cursor=request.optJSONObject("checkpoint");
            if(cursor==null)request.put("model",original.getJSONObject("model"));
            else if(!original.getString("documentModelDigest").equals(ControlCognitiveTasks.requestSha256(cursor.getJSONObject("state").getJSONObject("model"))))
                throw new SecurityException("retained_document_cursor_model_changed");
        }
        if(ControlLanguageTrial.retained(original)){
            JSONObject model=original.getJSONObject("model"),cursor=request.optJSONObject("checkpoint");
            if(cursor!=null){
                JSONObject state=cursor.getJSONObject("value");
                if(state.has("model")&&!original.getString("candidateDigest").equals(ControlCognitiveTasks.requestSha256(state.getJSONObject("model"))))
                    throw new SecurityException("retained_language_trial_changed_model");
                state.put("model",model); // Restores exact native checkpoint digest.
            }
            request.put("model",model);
        }
        long reservation=original.optLong("memory_bytes",32L<<20);
        // The serialized cursor's grant describes the previous quantum, not
        // the authority for this one. Derive defaults from the newly admitted
        // host reservation while retaining explicit grants on the task itself.
        JSONObject grant=original.optJSONObject("grant");grant=grant==null?new JSONObject():copy(grant);
        grant.put("memoryBytes",Math.min(grant.optLong("memoryBytes",reservation/4),reservation/4));
        request.put("grant",grant).put("memory_bytes",reservation).put("memoryBytes",grant.getLong("memoryBytes"));
        if(grant.has("work")&&(request.getString("operation").startsWith("cognition.semantic.")||request.getString("operation").startsWith("cognition.plan.")))request.put("workGrant",grant.getLong("work"));
        while(true){
            execution.checkCancelled();JSONObject result=kernel.call(request);
            result=collectProtocolProbePage(envelope,request,result,reservation);
            String operation=request.getString("operation"),state=result.optString("state","");
            JSONObject nativeLimits=request.optJSONObject("limits");
            long currentPrimitive=grant.optLong("primitiveWork",nativeLimits==null?1000000:nativeLimits.optLong("work",1000000));
            normalizeTypedResourceStop(operation,result,grant.getLong("memoryBytes"),currentPrimitive);
            boolean unfinished="suspended".equals(state)||(!result.optBoolean("complete",true)&&state.isEmpty());
            String field="cognition.language.realize".equals(operation)?"generationCheckpoint":"checkpoint";
            JSONObject checkpoint=result.optJSONObject(field);
            if(ControlLanguageTrial.retained(original)){
                JSONObject context=result.optJSONObject("context");
                if(checkpoint==null||context==null||!original.getString("candidateRevision").equals(context.opt("modelRevision")))
                    throw new SecurityException("retained_language_trial_revision_changed");
            }
            JSONObject next=typedCursor(request,field,checkpoint,ControlCorpusAcquisition.retained(original),
                checkpoint!=null&&"cognition.language.document.acquire".equals(operation)&&Boolean.TRUE.equals(request.opt("retainedDocument")),ControlRepositoryAcquisition.retained(original),ControlLanguageTrial.retained(original)||ControlRepositoryAcquisition.hasGroundingBase(original)||ControlLanguageTrial.Integration.retained(original)||ControlDocumentAcquisition.hasModel(original));
            if(checkpoint!=null){
                if(ControlLanguageTrial.retained(original)){
                    JSONObject checkpointState=checkpoint.getJSONObject("value"),model=checkpointState.getJSONObject("model");
                    if(!original.getString("candidateDigest").equals(ControlCognitiveTasks.requestSha256(model)))
                        throw new SecurityException("retained_language_trial_changed_model");
                    // Exact model bytes are rehydrated from the retained
                    // candidate before each continuation, not copied into
                    // the encrypted task cursor or accepted from a caller.
                    checkpointState.remove("model");
                }
                next.put(field,checkpoint);
                if(operation.equals("cognition.program.run")||operation.equals("cognition.program.start"))next.put("operation","cognition.program.resume");
                if(operation.equals("cognition.engineering.construct")||operation.equals("cognition.engineering.repair")||operation.equals("cognition.engineering.refine"))next.put("operation","cognition.engineering.resume");
                if(operation.equals("cognition.engineering.evaluate"))next.put("operation","cognition.engineering.evaluate.resume");
                if(operation.equals("cognition.science.start")||operation.equals("cognition.science.extend"))next.put("operation","cognition.science.resume");
                if(operation.equals("cognition.induction.start")||operation.equals("cognition.induction.refine"))next.put("operation","cognition.induction.resume");
                if(java.util.Set.of("cognition.acquire.start","cognition.acquire.assess","cognition.acquire.alternative","cognition.acquire.experiment","cognition.acquire.observe","cognition.acquire.sources").contains(operation))next.put("operation","cognition.acquire.resume");
                if(operation.equals("cognition.acquire.scientific_models"))next.put("operation","cognition.science.resume");
                if(operation.equals("cognition.acquire.reuse"))next.put("operation","cognition.engineering.acquire");
            }
            // The native document cursor owns its original source. On a
            // retained-source task keep the exact handle in the host request,
            // not a second plaintext copy in the encrypted checkpoint.
            if(checkpoint!=null&&"cognition.language.document.acquire".equals(operation)&&Boolean.TRUE.equals(request.opt("retainedDocument")))
                next.remove("sourceText");
            if(ControlCorpusAcquisition.retained(original))next.remove("documents");
            if(ControlRepositoryAcquisition.retained(original)){next.remove("snapshot");next.remove("maintenance");next.remove("reviewedSourceIndex");next.remove("priorCompilerCandidate");}
            if(ControlLanguageTrial.retained(original)||ControlRepositoryAcquisition.hasGroundingBase(original)||ControlLanguageTrial.Integration.retained(original)||ControlDocumentAcquisition.hasModel(original))next.remove("model");
            JSONObject previous=request.optJSONObject(field);
            boolean advanced=unfinished&&!stalled(previous,checkpoint,result);
            boolean interrupted="interrupted".equals(state)||"cancelled".equals(state)||interruptedQuantum(result);
            envelope.put("nativeComputation",next).put("nativeProgress",result.opt("progress"));
            if(!unfinished||(!advanced&&!interrupted)){
                // A denied grant or unavailable profile is settled for this
                // request, not for the objective. Store its exact blocker
                // without claiming completion, before acknowledging a pause.
                JSONObject report=typedReport(result,field,unfinished,checkpoint!=null||(unfinished&&previous!=null));
                if(!interrupted&&(!report.has("ok")||Boolean.TRUE.equals(report.opt("ok")))
                    &&ControlCognitiveTasks.validCompletionFlags(report)){
                    envelope.put("typedNativeReturn",new JSONObject().put("schema",NATIVE_RETURN_SCHEMA)
                        .put("requestSha256",taskRequestDigest).put("report",report));
                }
                execution.checkpointCompletedQuantum(envelope);
                return report;
            }
            execution.checkpointCompletedQuantum(envelope);
            boolean retryInterrupted="suspended".equals(state)&&next.optJSONObject(field)!=null
                &&policyBoundary(result)==null&&interrupted&&execution.interruptedPauseMayResume();
            if(!advanced&&!retryInterrupted){
                // Positive flags from a suboperation are not objective completion.
                return typedReport(result,field,true,checkpoint!=null||previous!=null);
            }
            execution.yieldNativeQuantum();
            result.remove(field);
            return result.put("objectiveComplete",false).put("continuationInTaskCheckpoint",true).put("hostSchema",SCHEMA);
        }
    }
    interface VolatileAdmission {
        JSONObject renew(JSONObject grant,long reservation,JSONObject blocker)throws Exception;
    }
    static JSONObject runTransient(JSONObject original,JSONObject context,Kernel kernel,java.util.function.BooleanSupplier cancelled)throws Exception{
        return runTransient(original,context,kernel,cancelled,null);
    }
    /** Source-only question work is transient even when ordinary Chat
     * history is enabled. Reuse the same native continuation and physical
     * admission rather than admitting a caller-supplied checkpoint. */
    static JSONObject runTransientDocument(JSONObject original,Kernel kernel,java.util.function.BooleanSupplier cancelled,
                                           VolatileAdmission admission)throws Exception{
        if(!"cognition.language.document.question".equals(original.opt("operation"))||original.has("checkpoint"))
            throw new SecurityException("invalid_transient_document_request");
        JSONObject request=copy(original);
        long reservation=request.optLong("memory_bytes",32L<<20);
        JSONObject grant=new JSONObject().put("work",20000).put("memoryBytes",Math.max(1,reservation/4));
        request.put("grant",grant);
        while(true){
            if(cancelled.getAsBoolean())throw new InterruptedException("document_question_cancelled");
            JSONObject result=kernel.call(request);
            if(!"suspended".equals(result.opt("state")))return result;
            JSONObject checkpoint=result.optJSONObject("checkpoint");
            boolean stop=stalled(request.optJSONObject("checkpoint"),checkpoint,result);
            if(stop&&checkpoint!=null&&admission!=null&&policyBoundary(result)==null&&result.optJSONObject("blocker")!=null){
                JSONObject renewal=admission.renew(grant,reservation,result.getJSONObject("blocker"));
                if(renewal!=null){
                    JSONObject changes=renewal.getJSONObject("grant");String before=ControlCognitiveTasks.requestSha256(grant);long old=reservation;
                    for(java.util.Iterator<String> it=changes.keys();it.hasNext();){String field=it.next();grant.put(field,changes.get(field));}
                    reservation=renewal.getLong("memoryBytes");request.put("memory_bytes",reservation);
                    stop=old==reservation&&before.equals(ControlCognitiveTasks.requestSha256(grant));
                }
            }
            if(stop||checkpoint==null)return result;
            request.put("checkpoint",checkpoint);
            // The authenticated continuation retains the original inputs.
            // The caller independently fences the exact project source
            // revision around every quantum; avoid a duplicate large payload.
            request.remove("sourceText");request.remove("model");
        }
    }
    /** History-off conversations retain only the caller's live in-memory context. */
    static JSONObject runTransient(JSONObject original,JSONObject context,Kernel kernel,java.util.function.BooleanSupplier cancelled,
                                   VolatileAdmission admission)throws Exception{
        return runTransient(original,context,kernel,cancelled,null,admission);
    }
    /** One exact volatile source checkpoint, never an action, durable Work
     * request or a finished answer. Only the authenticated live embodiment
     * may keep the latest cursor and explicitly resume it. */
    record EphemeralProgress(String requestId,String objectiveId,String sourceId,String originalTextSha256,String sourcePacketLease,String reviewedModelDigest,String checkpointDigest,
                             JSONObject result,JSONObject grant,long reservation,boolean resourcePaused,boolean resumable,String preview,String label){
        /** Bounded projection of the native-selected semantic frontier at an
         * actual owner interruption. No answer, checkpoint body, knowledge,
         * model, speculative text, work or executable plan is transported. */
        JSONObject interruptedMeaning(JSONObject original)throws Exception{
            if(!matches(original))return null;
            JSONObject checkpoint=result.optJSONObject("checkpoint"),value=checkpoint==null?null:checkpoint.optJSONObject("value"),context=result.optJSONObject("context");
            if(value==null||context==null||!"asterion.control.interaction/1".equals(value.optString("schema"))||!sourceId.equals(value.optString("source"))||!objectiveId.equals(value.optString("id"))||!original.getString("text").equals(value.optString("text")))return null;
            String phase=value.optString("phase");JSONObject meaning=value.optJSONObject("meaning"),model=value.optJSONObject("model");JSONArray readings=value.optJSONArray("interpretations"),atoms=meaning==null?null:meaning.optJSONArray("atoms");
            if(meaning==null||model==null||atoms==null||atoms.length()==0||readings==null||!value.isNull("pending")||meaning.optBoolean("actualNoNativeMeaningSelected")||!meaning.toString().equals(result.getJSONObject("meaning").toString()))return null;
            String act=meaning.optString("act"),revision=model.optString("revision");if(act.isBlank()||revision.isBlank()||!revision.equals(context.optString("modelRevision")))return null;
            String meaningPin=ControlCognitiveTasks.requestSha256(meaning);boolean witnessed=false;int competing=0;
            for(int i=0;i<readings.length();i++){JSONObject row=readings.optJSONObject(i),candidate=row==null?null:row.optJSONObject("meaning");if(candidate==null)continue;if(meaningPin.equals(ControlCognitiveTasks.requestSha256(candidate))&&!Boolean.FALSE.equals(row.opt("surfaceReplayed")))witnessed=true;else competing++;}
            if(!witnessed||competing!=0)return null;
            // Preserve all query-shaping fields already represented by the
            // common native reader. Unknown scope-bearing fields cannot
            // establish an independently resumable complete objective.
            JSONObject projected=new JSONObject().put("act",act).put("atoms",new JSONArray(atoms.toString()));
            for(String key:new String[]{"explain","excludedBinding","queryExcluded","queryProjection","aggregate","countVariable","countDistinct","alternatives","projection","requestedBindings","queryScope","scopedQuantifier","quantifier","choice"})if(meaning.has(key)&&!meaning.isNull(key))projected.put(key,meaning.get(key));
            Object unresolved=meaning.opt("unresolvedReferences");boolean unresolvedEmpty=unresolved==null||unresolved==JSONObject.NULL||unresolved instanceof JSONArray a&&a.length()==0||unresolved instanceof JSONObject o&&o.length()==0;
            JSONObject executive=value.optJSONObject("executive");JSONArray obligations=executive==null?null:executive.optJSONArray("obligations");int required=0;for(int i=0;obligations!=null&&i<obligations.length();i++)if(obligations.getJSONObject(i).optBoolean("required"))required++;
            boolean completeReadOnly=Set.of("query","count-query","alternative-query").contains(act)&&required==1&&value.isNull("compound")&&!Set.of("parse","parse-native","evidence-acquire","document-semantic-pending","joint-discourse-acquire","mixed-source-acquire").contains(phase)&&unresolvedEmpty&&(meaning.isNull("actualSourceContextTemplate")||meaning.optBoolean("actualCompleteCurrentSourceFragmentAndInheritedMeaningQualified"))&&meaning.isNull("reviewedSourceQuery")&&meaning.isNull("actualNativeMixedSourceObjective");
            JSONArray roots=context.optJSONArray("sourceDependencies");if(roots==null||roots.length()==0)return null;
            JSONObject receipt=new JSONObject().put("schema","asterion.control.interrupted-native-semantic-frontier/1").put("actualOriginalSource",sourceId).put("actualOriginalObjective",objectiveId).put("actualOriginalInvocation",requestId).put("actualOriginalInputSha256",originalTextSha256).put("actualOriginalNativeCheckpointDigest",checkpointDigest).put("actualOriginalNativeModelRevision",revision).put("actualOriginalSourcePacketLease",sourcePacketLease).put("actualOriginalNativePhase",phase).put("actualOriginalSourceDependencies",new JSONArray(roots.toString())).put("actualSelectedNativeMeaningSha256",meaningPin).put("actualConditionalTypedNativeMeaning",projected).put("actualCompleteEarlierReadOnlyObjectiveCandidate",completeReadOnly).put("actualNativeMeaningWitnessedInCheckpoint",true).put("actualPriorAnswerCompletedOrAuthorized",false).put("newCaptureOrExternalExecutionAuthorized",false);
            if(receipt.toString().getBytes(java.nio.charset.StandardCharsets.UTF_8).length>Math.min(32_768L,Math.max(0,ProjectSourceText.availableHeap()/64)))return null;
            return receipt;
        }
        /** Native proof is fully closed for the offered semantic unit, not
         * for the whole still-forming response. Bind the independent offer
         * to this exact currently authorized source/checkpoint before audio. */
        String progressiveSpeechOffer(JSONObject original)throws Exception{
            if(!matches(original)||resourcePaused)return null;
            JSONObject offer=result.optJSONObject("nativeProgressiveSpeechDelivery"),context=result.optJSONObject("context"),grounding=result.optJSONObject("grounding");
            if(offer==null||context==null||grounding==null||!"asterion.control.native-progressive-proof-speech-offer/1".equals(offer.optString("schema"))||!Boolean.TRUE.equals(offer.opt("actualNativePrefixPreparationNotDelivery"))||!Boolean.FALSE.equals(grounding.opt("worldEffectsExecuted"))||!sourceId.equals(grounding.optString("utteranceSource")))return null;
            JSONObject proof=offer.getJSONObject("actualExactNativeProofPrefix"),body=proof.getJSONObject("body"),expression=offer.getJSONObject("actualExactPrefixSpeechExpression");
            String prefix=body.getString("actualExactPrefixText"),hash=NexusLibraryProtocol.hash(prefix.getBytes(java.nio.charset.StandardCharsets.UTF_8));
            if(!sourceId.equals(body.optString("actualOriginalOwnerSource"))||!originalTextSha256.equals(body.optString("actualOriginalInputSha256"))||!sourcePacketLease.equals(body.optString("actualSourcePacketLease"))||!context.optString("modelRevision").equals(body.optString("actualNativeModelRevision"))||!hash.equals(body.optString("actualExactPrefixSha256"))||
                !Boolean.FALSE.equals(body.opt("actualCompleteOriginalObjectiveFulfillmentEstablished"))||!Boolean.FALSE.equals(body.opt("actualDeviceDeliveryOrOwnerUnderstandingEstablished"))||!Boolean.FALSE.equals(body.opt("newCaptureOrExternalExecutionAuthorized"))||AssistantNativeSpeech.expressionForText(expression.toString(),prefix)==null)return null;
            JSONArray dependencies=context.optJSONArray("sourceDependencies"),roots=body.optJSONArray("actualOriginalSourceRoots"),claims=body.optJSONArray("actualIndependentlyLiveOriginalProofClaims");if(dependencies==null||roots==null||roots.length()==0||claims==null||claims.length()==0)return null;
            Set<String> live=new java.util.HashSet<>();for(int i=0;i<dependencies.length();i++)live.add(dependencies.getString(i));for(int i=0;i<roots.length();i++)if(!live.contains(roots.getString(i)))return null;
            return offer.toString();
        }
        boolean matches(JSONObject original)throws Exception{
            return requestId.equals(original.getString("requestId"))&&objectiveId.equals(original.getString("objectiveId"))&&sourceId.equals(transientSourceIdentity(original))&&
                originalTextSha256.equals(NexusLibraryProtocol.hash(original.getString("text").getBytes(java.nio.charset.StandardCharsets.UTF_8)))&&sourcePacketLease.equals(original.optString("sourcePacketLease"))&&
                result.optJSONObject("checkpoint")!=null&&checkpointDigest.equals(result.getJSONObject("checkpoint").optString("digest"))&&"suspended".equals(result.optString("state"))&&ElysiumScreenUnderstanding.sourcePacketLeaseCurrent(original.getString("conversation_id"),sourcePacketLease);
        }
    }
    static JSONObject runTransient(JSONObject original,JSONObject context,Kernel kernel,java.util.function.BooleanSupplier cancelled,
                                   JSONObject reviewedModel,VolatileAdmission admission)throws Exception{
        return runTransient(original,context,kernel,cancelled,reviewedModel,admission,null,null);
    }
    static JSONObject runTransient(JSONObject original,JSONObject context,Kernel kernel,java.util.function.BooleanSupplier cancelled,
                                   JSONObject reviewedModel,VolatileAdmission admission,EphemeralProgress resume,java.util.function.Consumer<EphemeralProgress> observer)throws Exception{
        return runTransient(original,context,kernel,cancelled,reviewedModel,admission,resume,observer,null);
    }
    /** Only the authenticated foreground host can admit the separately
     * revalidated pure project catalog. Caller-supplied request JSON never
     * grants access to a retained competence or historical source. */
    static JSONObject runTransient(JSONObject original,JSONObject context,Kernel kernel,java.util.function.BooleanSupplier cancelled,
                                   JSONObject reviewedModel,VolatileAdmission admission,EphemeralProgress resume,java.util.function.Consumer<EphemeralProgress> observer,
                                   JSONObject reviewedPureProjectCompetence)throws Exception{
        if(reviewedPureProjectCompetence!=null&&(!original.optString("conversation_id").startsWith("elysium-screen:")||!original.has("sourcePacketLease")||
            !ElysiumScreenUnderstanding.sourcePacketLeaseCurrent(original.getString("conversation_id"),original.getString("sourcePacketLease"))))throw new SecurityException("exact_pure_elysium_competence_scope_required");
        if(reviewedPureProjectCompetence!=null)ControlProjectCompetence.requirePureNativeCatalog(reviewedPureProjectCompetence.getString("project"),reviewedPureProjectCompetence);
        JSONObject effectiveModel=reviewedModel!=null?reviewedModel:context==null?null:context.optJSONObject("model");
        String modelDigest=effectiveModel==null?"":ControlCognitiveTasks.requestSha256(effectiveModel);
        if(resume!=null){
            if(!resume.resumable()||!resume.matches(original)||!modelDigest.equals(resume.reviewedModelDigest()))throw new SecurityException("exact_ephemeral_source_or_model_checkpoint_changed");
            JSONObject checkpointValue=resume.result().getJSONObject("checkpoint").getJSONObject("value"),savedCompetence=checkpointValue.optJSONObject("projectCompetenceCatalog");
            if((savedCompetence==null)!=(reviewedPureProjectCompetence==null)||savedCompetence!=null&&!ControlCognitiveTasks.requestSha256(savedCompetence).equals(ControlCognitiveTasks.requestSha256(reviewedPureProjectCompetence)))throw new SecurityException("exact_ephemeral_pure_competence_checkpoint_changed");
            JSONObject request=new JSONObject().put("operation","cognition.interact").put("requestId",resume.requestId()).put("sourceId",resume.sourceId())
                .put("objectiveId",resume.objectiveId()).put("sourcePacketLease",resume.sourcePacketLease()).put("checkpoint",resume.result().getJSONObject("checkpoint"));
            if(original.optBoolean("nativeSpeechExpressionRequested",false))request.put("nativeSpeechExpressionRequested",true);
        if(original.has("speechSourceLanguageHint"))request.put("speechSourceLanguageHint",original.getString("speechSourceLanguageHint"));
            return runTransientRequest(original,context,kernel,cancelled,admission,request,resume,observer,modelDigest);
        }
        JSONObject request=new JSONObject().put("operation","cognition.interact").put("text",required(original,"text"))
            .put("sourceId",transientSourceIdentity(original)).put("objectiveId",original.getString("objectiveId"))
            .put("language",original.optString("language","en")).put("requestId",original.getString("requestId")).put("objectiveAnalysisAuthorized",true);
        if(context!=null)request.put("knowledge",context.getJSONObject("knowledge")).put("selfModel",context.getJSONObject("selfModel")).put("discourse",context.optJSONObject("discourse"))
                .put("nativeLearning",context.optJSONObject("nativeLearning"));
        if(original.has("sourcePacketLease")){
            String lease=original.getString("sourcePacketLease");
            if(!ElysiumScreenUnderstanding.sourcePacketLeaseCurrent(original.getString("conversation_id"),lease))throw new SecurityException("transient_source_cache_lease_changed");
            request.put("sourcePacketLease",lease);
        }
        if(original.has("reviewedSources"))request.put("reviewedSources",original.getJSONArray("reviewedSources"));
        if(original.has("removeSources")&&original.optString("conversation_id").startsWith("elysium-screen:"))request.put("removeSources",original.getJSONArray("removeSources"));
        if(original.optBoolean("nativeSpeechExpressionRequested",false))request.put("nativeSpeechExpressionRequested",true);
        if(original.has("speechSourceLanguageHint"))request.put("speechSourceLanguageHint",original.getString("speechSourceLanguageHint"));
        if(original.has("objectiveCatalog"))request.put("objectiveCatalog",original.getJSONObject("objectiveCatalog"));
        if(reviewedPureProjectCompetence!=null)request.put("projectCompetenceCatalog",reviewedPureProjectCompetence);
        if(reviewedModel!=null)request.put("model",reviewedModel);
        else if(context!=null&&context.optJSONObject("model")!=null)request.put("model",context.getJSONObject("model"));
        return runTransientRequest(original,context,kernel,cancelled,admission,request,null,observer,modelDigest);
    }
    static JSONObject continueReviewedPlanning(JSONObject original,JSONObject context,JSONObject previous,JSONObject observation,
                                              Kernel kernel,java.util.function.BooleanSupplier cancelled,VolatileAdmission admission)throws Exception{
        JSONObject grounding=previous.optJSONObject("grounding");
        if(grounding==null||!transientSourceIdentity(original).equals(grounding.opt("utteranceSource"))||
            !original.getString("objectiveId").equals(previous.opt("objectiveId"))||!"blocked".equals(previous.opt("phase"))||
            previous.optJSONObject("checkpoint")==null)throw new SecurityException("original_planning_checkpoint_required");
        JSONObject request=new JSONObject().put("operation","cognition.interact").put("requestId",original.getString("requestId"))
            .put("sourceId",transientSourceIdentity(original)).put("objectiveId",original.getString("objectiveId"))
            .put("checkpoint",previous.getJSONObject("checkpoint")).put("appendReviewedObservation",observation);
        if(original.optBoolean("nativeSpeechExpressionRequested",false))request.put("nativeSpeechExpressionRequested",true);
        if(original.has("speechSourceLanguageHint"))request.put("speechSourceLanguageHint",original.getString("speechSourceLanguageHint"));
        return runTransientRequest(original,context,kernel,cancelled,admission,request);
    }
    private static JSONObject runTransientRequest(JSONObject original,JSONObject context,Kernel kernel,java.util.function.BooleanSupplier cancelled,
                                                  VolatileAdmission admission,JSONObject request)throws Exception{
        return runTransientRequest(original,context,kernel,cancelled,admission,request,null,null,"");
    }
    private static EphemeralProgress originalProgress(JSONObject original,JSONObject result,JSONObject grant,long reservation,boolean stopped,String modelDigest)throws Exception{
        if(!"suspended".equals(result.optString("state"))||!original.has("sourcePacketLease")||result.optJSONObject("checkpoint")==null)return null;
        ControlObjectiveOutcome.View proof=ControlObjectiveOutcome.inspectOwner(result,original,transientSourceIdentity(original));JSONObject grounding=result.optJSONObject("grounding");
        if(!proof.present()||!proof.valid()||!"suspended".equals(proof.processing())||proof.verifiedExternalEffect()||grounding==null||!Boolean.FALSE.equals(grounding.opt("worldEffectsExecuted")))return null;
        String checkpointDigest=result.getJSONObject("checkpoint").optString("digest");if(!checkpointDigest.matches("[0-9a-f]{64}"))return null;
        boolean resumable=policyBoundary(result)==null&&(!stopped||result.optJSONObject("blocker")!=null);String text=result.optString("answer","");
        if(!proof.meaningful()&&!"partial".equals(proof.answerState()))text="";
        return new EphemeralProgress(original.getString("requestId"),original.getString("objectiveId"),transientSourceIdentity(original),
            NexusLibraryProtocol.hash(original.getString("text").getBytes(java.nio.charset.StandardCharsets.UTF_8)),original.getString("sourcePacketLease"),modelDigest,checkpointDigest,result,new JSONObject(grant.toString()),reservation,stopped,resumable,text,proof.label());
    }
    private static void publishProgress(java.util.function.Consumer<EphemeralProgress> observer,EphemeralProgress progress){
        if(observer!=null&&progress!=null)try{observer.accept(progress);}catch(RuntimeException presentationUnavailable){}
    }
    private static JSONObject runTransientRequest(JSONObject original,JSONObject context,Kernel kernel,java.util.function.BooleanSupplier cancelled,
                                                  VolatileAdmission admission,JSONObject request,EphemeralProgress resume,java.util.function.Consumer<EphemeralProgress> observer,String modelDigest)throws Exception{
        long reservation=resume==null?original.optLong("memory_bytes",32L<<20):resume.reservation();
        JSONObject grant=resume==null?new JSONObject().put("work",20000).put("transitions",8).put("memoryBytes",reservation/4):new JSONObject(resume.grant().toString());
        if(resume!=null&&resume.resourcePaused()){
            if(cancelled.getAsBoolean())throw new InterruptedException("conversation_cancelled");
            // Do not repeatedly replay the same stalled native frontier
            // under the same resource grant. A renewed foreground grant
            // must actually become admissible before the next native step.
            JSONObject blocker=resume.result().optJSONObject("blocker");JSONObject renewal=admission==null||blocker==null?null:admission.renew(grant,reservation,blocker);
            if(renewal==null){publishProgress(observer,resume);return resume.result();}
            JSONObject changes=renewal.getJSONObject("grant");String before=ControlCognitiveTasks.requestSha256(grant);long previous=reservation;
            for(java.util.Iterator<String> it=changes.keys();it.hasNext();){String key=it.next();grant.put(key,changes.get(key));}
            reservation=renewal.getLong("memoryBytes");
            if(previous==reservation&&before.equals(ControlCognitiveTasks.requestSha256(grant))){publishProgress(observer,resume);return resume.result();}
        }
        request.put("grant",grant).put("memory_bytes",reservation).put("compactHostResult",true).put("compactHostContextDiscourse",true).put("internExactNativeResult",true);
        boolean scopedCache=request.has("sourcePacketLease");JSONObject localCursor=new JSONObject();
        JSONObject previousNativeResult=resume==null?null:resume.result();
        try{while(true){
            if(cancelled.getAsBoolean())throw new InterruptedException("conversation_cancelled");
            JSONObject result;
            try{result=scopedCache?callWithExactCursorCache(localCursor,request,kernel):rehydrateSharedCheckpointResult(kernel.call(request));}
            catch(DialogueResourcePause unavailable){
                if(cancelled.getAsBoolean())throw new InterruptedException("conversation_cancelled");
                JSONObject retained=request.optJSONObject("checkpoint"),prior=previousNativeResult==null?null:previousNativeResult.optJSONObject("checkpoint");
                if(retained==null)throw unavailable;
                if(prior!=null&&"suspended".equals(previousNativeResult.optString("state"))&&retained.getString("digest").equals(prior.optString("digest"))){
                    // Preserve the actual earlier native suspended result and
                    // exact source proof; append host resource refusal only.
                    result=new JSONObject();for(java.util.Iterator<String> it=previousNativeResult.keys();it.hasNext();){String key=it.next();result.put(key,previousNativeResult.get(key));}
                    result.put("blockKind","resource-admission").put("blocker",unavailable.blocker()).put("actualHostResourceStopOnly",true).put("blocked",true);
                    // Its original checkpoint (not the compact cache token)
                    // remains valid even when the previous host cache vanished.
                }else return unavailable.stopped(retained,false).put("retention","volatile-history-disabled");
            }
            validateObjectiveReturn(result,original,transientSourceIdentity(original));JSONObject checkpoint=result.getJSONObject("checkpoint");previousNativeResult=result;
            if(scopedCache)retainExactCursorReference(localCursor,request,checkpoint,result);
            if(!"suspended".equals(result.optString("state")))return result.put("retention","volatile-history-disabled");
            boolean stop=stalled(request.optJSONObject("checkpoint"),checkpoint,result);
            if(stop&&admission!=null&&policyBoundary(result)==null&&result.optJSONObject("blocker")!=null){
                JSONObject renewal=admission.renew(grant,reservation,result.getJSONObject("blocker"));
                if(renewal!=null){
                    JSONObject changes=renewal.getJSONObject("grant");
                    String previousGrant=ControlCognitiveTasks.requestSha256(grant);long previousReservation=reservation;
                    for(java.util.Iterator<String> it=changes.keys();it.hasNext();){
                        String key=it.next();grant.put(key,changes.get(key));
                    }
                    reservation=renewal.getLong("memoryBytes");
                    request.put("memory_bytes",reservation);
                    stop=previousReservation==reservation&&previousGrant.equals(ControlCognitiveTasks.requestSha256(grant));
                }
            }
            if(stop){
                result.put("objectiveComplete",false).put("blocked",true).put("context",context==null?JSONObject.NULL:context);
                result.put("retention","volatile-history-disabled");
                if(observer!=null)publishProgress(observer,originalProgress(original,result,grant,reservation,true,modelDigest));return result;
            }
            if(observer!=null&&!cancelled.getAsBoolean())publishProgress(observer,originalProgress(original,result,grant,reservation,false,modelDigest));
            request.put("checkpoint",checkpoint);request.remove("appendReviewedObservation");request.remove("nativeLearning");request.remove("discourse");
            request.remove("knowledge");request.remove("selfModel");request.remove("reviewedSources");request.remove("model");request.remove("removeSources");
        }}finally{
            // A volatile cursor is never a durable conversation or a
            // source authority. Drop it on both completion and interruption.
            if(scopedCache)try{NativeControlKernel.call(new JSONObject().put("operation","foundation.cancel").put("requestId",original.getString("requestId")));}catch(Exception|LinkageError unavailable){}
        }
    }
}
