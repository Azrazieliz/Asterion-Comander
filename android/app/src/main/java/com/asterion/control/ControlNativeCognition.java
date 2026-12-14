package com.asterion.control;

import org.json.JSONArray;
import org.json.JSONObject;
import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;
import java.util.TreeSet;

/** Versioned adapter to existing encrypted memory and work, never an alternate store. */
final class ControlNativeCognition {
    static final String SCHEMA="asterion.control.host-cognition/1";
    static final String OPERATION="cognition.converse";
    private static final String CONTEXT="native_semantic_context";
    interface Kernel { JSONObject call(JSONObject request)throws Exception; }
    private final ControlCognitiveStore store;
    ControlNativeCognition(ControlCognitiveStore store){this.store=store;}
    static void requirePublicRecord(JSONObject row){
        if(CONTEXT.equals(row.optString("predicate")))throw new SecurityException("native_semantic_context_is_host_owned");
    }
    private static String hash(String value)throws Exception{
        byte[] bytes=MessageDigest.getInstance("SHA-256").digest(value.getBytes(StandardCharsets.UTF_8));
        StringBuilder out=new StringBuilder();for(byte b:bytes)out.append(String.format(java.util.Locale.ROOT,"%02x",b&255));return out.toString();
    }
    private static JSONObject copy(JSONObject value)throws Exception{return new JSONObject(value.toString());}
    private static boolean differentGrant(Object value)throws Exception{
        if(value instanceof String)return java.util.Set.of("memory","memory-grant","primitive-grant","measurement-work","diagnostic-work","native-verification-resource","native-realization-resource","cancelled","interrupted").contains(value);
        if(value instanceof JSONObject){JSONObject object=(JSONObject)value;
            for(String key:new String[]{"kind","detail","suspension","suspensionReason","reason","blocker"})if(object.has(key)&&differentGrant(object.get(key)))return true;}
        return false;
    }
    private static JSONObject policyBoundary(Object value)throws Exception{
        if(!(value instanceof JSONObject))return null;JSONObject object=(JSONObject)value,boundary=object.optJSONObject("policyBoundary");
        if(boundary!=null&&Boolean.FALSE.equals(boundary.opt("renewableByPrimitiveGrant")))return boundary;
        if(java.util.Set.of("frozen-comparison-memory","frozen-comparison-primitive").contains(object.optString("kind")))return object;
        for(String key:new String[]{"blocker","detail","source","translation"}){JSONObject found=policyBoundary(object.opt(key));if(found!=null)return found;}
        return null;
    }
    private static String required(JSONObject value,String name){String s=value.optString(name,"");if(s.isBlank())throw new IllegalArgumentException(name+"_required");return s;}
    private static String requestIdentity(JSONObject q)throws Exception{
        // Invocation IDs and renewable grants change between execution attempts.
        return hash(new JSONArray().put(required(q,"objectiveId")).put(required(q,"conversation_id"))
            .put(q.optString("project","General")).put(required(q,"text")).put(q.optString("language","en")).toString());
    }
    static String sourceIdentity(JSONObject request)throws Exception{return "utterance:"+requestIdentity(request);}
    private JSONObject prepare(JSONObject request,Kernel kernel)throws Exception{
        for(String forbidden:new String[]{"checkpoint","rebaseContext","knowledge","selfModel","discourseContext","sourceId","facts","rules","operators","model"})
            if(request.has(forbidden))throw new SecurityException("conversation_context_is_host_owned:"+forbidden);
        String conversation=required(request,"conversation_id"),project=request.optString("project","General");
        JSONObject bootstrap=kernel.call(new JSONObject().put("operation","cognition.language.bootstrap").put("requestId",request.getString("requestId")));
        JSONObject model=bootstrap.getJSONObject("model");String modelRevision=model.getString("revision"),deviceSource="control-language:"+modelRevision;
        TreeSet<String> grammarSources=new TreeSet<>();for(String key:new String[]{"evidence","sourceWorks"}){
            JSONArray rows=model.optJSONArray(key);if(rows!=null)for(int i=0;i<rows.length();i++)grammarSources.add(rows.getString(i));}
        store.apply("source.put",new JSONObject().put("id",deviceSource).put("kind","device").put("project","Control").put("revision",modelRevision)
            .put("text",new JSONObject().put("modelRevision",modelRevision).put("originalSources",bootstrap.getJSONArray("originalSources"))
                .put("annotationProducer",bootstrap.getString("annotationProducer")).put("grammarSources",new JSONArray(grammarSources)).toString()),"device:control");
        String text=required(request,"text"),identity=requestIdentity(request),sourceId="utterance:"+identity;
        store.apply("source.put",new JSONObject().put("id",sourceId).put("kind","conversation").put("project",project)
            .put("conversation_id",conversation).put("text",text).put("sha256",hash(text)),"conversation:"+conversation);
        JSONObject snapshot=store.metadataSnapshot(),records=snapshot.getJSONObject("records"),prior=null;String priorId="";
        for(java.util.Iterator<String> it=records.keys();it.hasNext();){String id=it.next();JSONObject row=records.getJSONObject(id);
            if(row.optBoolean("active",true)&&row.optString("subject").equals(conversation)&&row.optString("predicate").equals(CONTEXT)&&
               row.optString("project").equals(project)&&row.optString("scope").equals("conversation:"+conversation)){
                if(prior!=null)throw new IllegalStateException("ambiguous_conversation_context");prior=row;priorId=id;}}
        if(prior!=null&&(!SCHEMA.equals(prior.optString("native_origin"))||!"memory".equals(prior.optString("category"))))
            throw new SecurityException("untrusted_native_context_record");
        JSONObject nativeRequest=new JSONObject().put("operation","cognition.interact").put("objectiveId",request.getString("objectiveId"))
            .put("text",text).put("sourceId",sourceId).put("language",request.optString("language","en")).put("model",model);
        TreeSet<String> dependencies=new TreeSet<>();dependencies.add(sourceId);dependencies.add(deviceSource);
        if(prior!=null){JSONObject value=prior.getJSONObject("value");
            if(!modelRevision.equals(value.optString("modelRevision")))throw new IllegalStateException("native_language_revision_changed_reacquisition_required");
            nativeRequest.put("knowledge",value.getJSONObject("knowledge")).put("selfModel",value.getJSONObject("selfModel"));
            if(value.has("discourseContext"))nativeRequest.put("discourseContext",value.getJSONObject("discourseContext"));
            JSONArray sources=value.getJSONArray("sourceDependencies");for(int i=0;i<sources.length();i++)dependencies.add(sources.getString(i));}
        JSONObject state=new JSONObject().put("schema",SCHEMA).put("requestIdentity",identity).put("conversation",conversation).put("project",project)
            .put("deviceSource",deviceSource).put("modelRevision",modelRevision).put("grammarSources",new JSONArray(grammarSources))
            .put("sourceId",sourceId).put("sourceDependencies",new JSONArray(dependencies)).put("priorRecord",priorId).put("nativeRequest",nativeRequest);
        if(prior!=null)state.put("localClaims",prior.getJSONObject("value").optJSONObject("localClaims"));
        validateSources(state,snapshot);return state;
    }
    private void validateSources(JSONObject state,JSONObject snapshot)throws Exception{
        String prior=state.optString("priorRecord","");if(!prior.isEmpty()&&!snapshot.getJSONObject("records").has(prior))
            throw new SecurityException("cognitive_memory_revoked");
        JSONObject sources=snapshot.getJSONObject("sources");JSONArray ids=state.getJSONArray("sourceDependencies");
        for(int i=0;i<ids.length();i++){JSONObject source=sources.optJSONObject(ids.getString(i));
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
    private boolean sameContext(JSONObject state,JSONObject snapshot)throws Exception{
        JSONObject head=contextHead(state,snapshot);String current=head==null?"":head.getString("id");
        return current.equals(state.optString("priorRecord",""))||(!current.isEmpty()&&current.equals(state.optString("contextRecordId","")));
    }
    private void retainContext(JSONObject state,JSONObject result)throws Exception{
        JSONObject context=result.optJSONObject("context");if(context==null)return;
        TreeSet<String> sources=new TreeSet<>();JSONArray original=state.getJSONArray("sourceDependencies"),derived=context.getJSONArray("sourceDependencies");
        TreeSet<String> grammarSources=new TreeSet<>();JSONArray grammar=state.getJSONArray("grammarSources");for(int i=0;i<grammar.length();i++)grammarSources.add(grammar.getString(i));
        context.put("nativeSourceDependencies",new JSONArray(derived.toString()));
        context.put("predecessorContextRecord",state.optString("priorRecord",""));
        for(int i=0;i<original.length();i++)sources.add(original.getString(i));for(int i=0;i<derived.length();i++)sources.add(grammarSources.contains(derived.getString(i))?state.getString("deviceSource"):derived.getString(i));
        context.put("sourceDependencies",new JSONArray(sources));state.put("sourceDependencies",new JSONArray(sources));
        JSONObject snapshot=store.metadataSnapshot();validateSources(state,snapshot);
        String id="native-context:"+state.getString("requestIdentity")+":"+hash(context.toString());
        state.put("contextRecordId",id);result.put("contextRecordId",id);
        JSONObject records=snapshot.getJSONObject("records");if(records.has(id))return; // restart after committed context, before task receipt
        JSONArray supersedes=new JSONArray();String prior=state.optString("priorRecord","");if(!prior.isEmpty()&&records.has(prior))supersedes.put(prior);
        store.apply("memory.put",new JSONObject().put("id",id).put("project",state.getString("project"))
            .put("native_origin",SCHEMA)
            .put("subject",state.getString("conversation")).put("predicate",CONTEXT).put("value",context)
            .put("epistemic","inference").put("source_ids",new JSONArray(sources))
            .put("supersedes",supersedes),"conversation:"+state.getString("conversation"));
    }
    static JSONArray dependentRecords(JSONObject snapshot,String root)throws Exception{
        java.util.LinkedHashSet<String> ids=new java.util.LinkedHashSet<>();ids.add(root);JSONObject rows=snapshot.getJSONObject("records");boolean more;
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
            if(java.util.Set.of("sourceId","source_id","source","sourceRoot","sources","source_ids","sourceRoots","sourceDependencies","sourceWork","sourceWorks","source_roots","source_works","trainingRoots","sourceLineage","evidence","utteranceSource","native_evidence_records","priorRecord","contextRecordId","predecessorContextRecord","record_ids","recordIds").contains(key)){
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
    JSONObject run(JSONObject request,ControlCognitiveTasks.Execution execution,Kernel kernel)throws Exception{
        if(execution==null)throw new IllegalStateException("durable_cognitive_task_required");
        JSONObject envelope=execution.checkpoint(),state=envelope.optJSONObject("nativeCognition");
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
            execution.checkCancelled();JSONObject observed=store.metadataSnapshot();validateSources(state,observed);
            if(!sameContext(state,observed)){
                JSONObject head=contextHead(state,observed);
                if(head==null)throw new SecurityException("cognitive_context_removed");
                nativeRequest.put("rebaseContext",copy(head.getJSONObject("value")));
                state.put("localClaims",head.getJSONObject("value").optJSONObject("localClaims"));
                state.put("priorRecord",head.getString("id"));state.remove("contextRecordId");
                TreeSet<String> sources=new TreeSet<>();sources.add(state.getString("sourceId"));sources.add(state.getString("deviceSource"));
                JSONArray dependencies=head.getJSONObject("value").getJSONArray("sourceDependencies");for(int i=0;i<dependencies.length();i++)sources.add(dependencies.getString(i));
                state.put("sourceDependencies",new JSONArray(sources));
                // Register newly consumed evidence before entering JNI. Source
                // deletion must see this active reader, and a durable deletion
                // fence rejects a snapshot read just before its source vanished.
                envelope.put("nativeCognition",state);execution.checkpoint(envelope);
            }
            JSONObject result=kernel.call(nativeRequest);JSONObject checkpoint=result.optJSONObject("checkpoint");
            if(checkpoint==null)throw new IllegalStateException("native_interaction_continuation_missing");
            String previous=nativeRequest.optJSONObject("checkpoint")==null?"":nativeRequest.getJSONObject("checkpoint").optString("digest");
            nativeRequest.put("checkpoint",checkpoint);state.put("nativeRequest",nativeRequest);
            nativeRequest.remove("rebaseContext");nativeRequest.remove("knowledge");nativeRequest.remove("selfModel");nativeRequest.remove("discourseContext");nativeRequest.remove("model");
            JSONObject progress=result.optJSONObject("progress");boolean suspended="suspended".equals(result.optString("state"));
            boolean unchanged=previous.equals(checkpoint.optString("digest"))||(progress!=null&&progress.optBoolean("zeroProgress",false))||differentGrant(result)||policyBoundary(result)!=null;
            if(!suspended)ControlClaimGraph.supplement(result,state.optJSONObject("localClaims"),request.getString("text"),
                state.getString("sourceId"),request.optString("language","en"),grant.getLong("memoryBytes"),execution::cancelled);
            state.put("presentation",new JSONObject().put("state",result.optString("state")).put("phase",result.optString("phase"))
                .put("answer",result.opt("answer")).put("objectiveComplete",result.optBoolean("objectiveComplete",false)).put("progress",progress));
            // A completed native quantum is saved even if the host requests a pause
            // while JNI is returning; deletion still forbids resurrecting a cursor.
            envelope.put("nativeCognition",state);execution.checkpointCompletedQuantum(envelope);
            if(!suspended||unchanged){
                execution.checkCancelled();if(!sameContext(state,store.metadataSnapshot()))continue;retainContext(state,result);
                envelope.put("nativeCognition",state);execution.checkpointCompletedQuantum(envelope);
                result.remove("checkpoint");result.put("continuationInTaskCheckpoint",true).put("hostSchema",SCHEMA);
                if(unchanged&&suspended)result.put("objectiveComplete",false).put("blocked",true).put("blockKind","resource-admission")
                    .put("reason","A different resource grant is required to advance the retained cursor");
                if(suspended&&policyBoundary(result)!=null)result.put("blocked",true).put("blockKind","native-profile").put("policyBoundary",policyBoundary(result))
                    .put("reason","A compatible acquired profile is required; physical grant renewal cannot change it");
                return result;
            }
            execution.yieldNativeQuantum();
            result.remove("checkpoint");
            return result.put("objectiveComplete",false).put("continuationInTaskCheckpoint",true).put("hostSchema",SCHEMA);
        }
    }
    /** A typed operation continuation is protocol dispatch, not text interpretation. */
    static JSONObject runComputation(JSONObject original,ControlCognitiveTasks.Execution execution,Kernel kernel)throws Exception{
        JSONObject envelope=execution.checkpoint(),request=envelope.optJSONObject("nativeComputation");
        if(request==null){
            if(original.has("checkpoint")||original.has("generationCheckpoint")||original.has("rebaseContext"))throw new SecurityException("caller_cannot_supply_authenticated_continuation");
            request=copy(original);}
        request.put("requestId",original.getString("requestId"));
        long reservation=original.optLong("memory_bytes",32L<<20);
        JSONObject grant=request.optJSONObject("grant");grant=grant==null?new JSONObject():copy(grant);
        JSONObject renewed=original.optJSONObject("grant");if(renewed!=null)for(java.util.Iterator<String> it=renewed.keys();it.hasNext();){String key=it.next();grant.put(key,renewed.get(key));}
        grant.put("memoryBytes",Math.min(grant.optLong("memoryBytes",reservation/4),reservation/4));
        request.put("grant",grant).put("memory_bytes",reservation).put("memoryBytes",grant.getLong("memoryBytes"));
        if(grant.has("work")&&(request.getString("operation").startsWith("cognition.semantic.")||request.getString("operation").startsWith("cognition.plan.")||
            request.getString("operation").equals("reasoning.analyze_binary")))request.put("workGrant",grant.getLong("work"));
        while(true){
            execution.checkCancelled();JSONObject result=kernel.call(request);
            String operation=request.getString("operation"),state=result.optString("state","");
            boolean unfinished="suspended".equals(state)||(!result.optBoolean("complete",true)&&state.isEmpty());
            String field="cognition.language.realize".equals(operation)?"generationCheckpoint":"checkpoint";
            JSONObject checkpoint=result.optJSONObject(field);JSONObject next=copy(request);
            if(checkpoint!=null){next.put(field,checkpoint);
                if(operation.equals("cognition.program.run")||operation.equals("cognition.program.start"))next.put("operation","cognition.program.resume");
                if(operation.equals("cognition.engineering.construct")||operation.equals("cognition.engineering.repair")||operation.equals("cognition.engineering.refine"))next.put("operation","cognition.engineering.resume");
                if(operation.equals("cognition.engineering.evaluate"))next.put("operation","cognition.engineering.evaluate.resume");
                if(operation.equals("cognition.engineering.compare"))next.put("operation","cognition.engineering.compare.resume");
                if(java.util.Set.of("cognition.development.discover","cognition.development.discover.next","cognition.development.discover.refine").contains(operation)
                    &&!Boolean.FALSE.equals(result.opt("transitionApplied")))
                    next.put("operation","cognition.development.discover.resume");
                if(operation.equals("cognition.development.compare"))next.put("operation","cognition.development.compare.resume");
                if(operation.equals("cognition.development.interaction.compare"))next.put("operation","cognition.development.interaction.resume");
                if(operation.equals("cognition.development.mechanism.execute"))next.put("operation","cognition.development.mechanism.resume");
                if(operation.equals("cognition.development.numerical.fit"))next.put("operation","cognition.development.numerical.fit.resume");
                if(operation.equals("cognition.engineering.repair.investigate"))
                    for(String fresh:new String[]{"sourceRoot","sourceRevision","sourceSha256","sourceText","grammar","observations","cases","inputTypes","repairScope","absoluteTolerances"})next.remove(fresh);
                if(operation.equals("cognition.language.document.acquire"))
                    for(String fresh:new String[]{"sourceRoot","sourceRevision","sourceSha256","sourceText","language","model"})next.remove(fresh);
                if(operation.equals("cognition.language.document.question"))
                    for(String fresh:new String[]{"sourceRoot","sourceRevision","sourceSha256","sourceText","language","model","question","questionLanguage","questionSource","time"})next.remove(fresh);
                if(operation.equals("cognition.development.numerical.sequence.compare"))next.put("operation","cognition.development.numerical.sequence.compare.resume");
                if(next.optString("operation").equals("cognition.development.numerical.sequence.compare.resume"))
                    for(String fresh:new String[]{"baseline","candidate","cases","absoluteTolerances"})next.remove(fresh);
                if(operation.equals("cognition.development.numerical.sequence.fit"))next.put("operation","cognition.development.numerical.sequence.fit.resume");
                if(next.optString("operation").equals("cognition.development.numerical.sequence.fit.resume"))
                    for(String fresh:new String[]{"model","observations","selectedParameters","objective","outputScales","window","epochs"})next.remove(fresh);
                if(operation.equals("cognition.development.numerical.compose"))next.put("operation","cognition.development.numerical.compose.resume");
                if(next.optString("operation").equals("cognition.development.numerical.fit.resume"))
                    for(String fresh:new String[]{"model","observations","selectedParameters","epochs"})next.remove(fresh);
                if(next.optString("operation").equals("cognition.development.numerical.compose.resume"))
                    for(String fresh:new String[]{"model","consumer","input"})next.remove(fresh);
                if(next.optString("operation").equals("cognition.development.compare.resume"))
                    for(String fresh:new String[]{"baseline","mechanisms","cases","qualityContract","downstream","contrasts"})next.remove(fresh);
                if(next.optString("operation").equals("cognition.development.interaction.resume"))
                    for(String fresh:new String[]{"baseline","mechanisms","consumers","baselineConsumer","cases","qualityContract","inputSlot","withoutValue","executionGrant"})next.remove(fresh);
                if(next.optString("operation").equals("cognition.development.mechanism.resume"))
                    for(String fresh:new String[]{"mechanism","input"})next.remove(fresh);
                if(next.optString("operation").equals("cognition.development.discover.resume"))
                    for(String fresh:new String[]{"grammar","observations","contract","absoluteTolerances","reuseRevisions"})next.remove(fresh);
                if(operation.equals("cognition.engineering.repository.graph")||operation.equals("cognition.engineering.repository.graph.resume")){
                    next.put("operation","cognition.engineering.repository.graph.resume");
                    for(String fresh:new String[]{"files","changes","links","traces","prior"})next.remove(fresh);
                }
                if(operation.equals("cognition.plan.replan"))
                    for(String fresh:new String[]{"previousCheckpoint","observedState","observationSources","completedSteps","receipts","operators","removeSources","pendingOutcome"})next.remove(fresh);
                if(operation.equals("reasoning.analyze_binary"))next.remove("objects");
                if(operation.equals("cognition.science.start")||operation.equals("cognition.science.extend")||operation.equals("cognition.science.revise"))next.put("operation","cognition.science.resume");
                if(operation.equals("cognition.induction.start")||operation.equals("cognition.induction.refine"))next.put("operation","cognition.induction.resume");
                if(java.util.Set.of("cognition.acquire.start","cognition.acquire.assess","cognition.acquire.alternative","cognition.acquire.experiment","cognition.acquire.observe","cognition.acquire.sources").contains(operation))next.put("operation","cognition.acquire.resume");
                if(operation.equals("cognition.acquire.scientific_models"))next.put("operation","cognition.science.resume");
                if(operation.equals("cognition.acquire.reuse"))next.put("operation","cognition.engineering.acquire");
            }
            JSONObject progress=result.optJSONObject("progress");
            boolean advanced=checkpoint!=null&&!differentGrant(result)&&policyBoundary(result)==null
                &&!(progress!=null&&Boolean.TRUE.equals(progress.opt("zeroProgress")))&&!String.valueOf(request.opt(field)).equals(checkpoint.toString());
            envelope.put("nativeComputation",next).put("nativeProgress",result.opt("progress"));
            execution.checkpointCompletedQuantum(envelope);
            if(!unfinished||!advanced){
                if(!result.has("objectiveComplete"))result.put("objectiveComplete",false).put("computationReturned",true);
                if(!result.optBoolean("objectiveComplete",false))result.put("blocked",true)
                    .put("blockKind",result.optString("blockKind",unfinished?"resource-admission":"independent-evidence-or-competence"));
                if(unfinished&&policyBoundary(result)!=null)result.put("blocked",true).put("blockKind","native-profile");
                result.remove(field);return result.put("continuationInTaskCheckpoint",next.optJSONObject(field)!=null).put("hostSchema",SCHEMA);
            }
            execution.yieldNativeQuantum();
            result.remove(field);
            return result.put("objectiveComplete",false).put("continuationInTaskCheckpoint",true).put("hostSchema",SCHEMA);
        }
    }
    /** History-off conversations retain only the caller's live in-memory context. */
    static JSONObject runTransient(JSONObject original,JSONObject context,Kernel kernel,java.util.function.BooleanSupplier cancelled)throws Exception{
        JSONObject request=new JSONObject().put("operation","cognition.interact").put("text",required(original,"text"))
            .put("sourceId","transient:"+requestIdentity(original)).put("objectiveId",original.getString("objectiveId"))
            .put("language",original.optString("language","en")).put("requestId",original.getString("requestId"));
        if(context!=null){request.put("knowledge",context.getJSONObject("knowledge")).put("selfModel",context.getJSONObject("selfModel"));
            if(context.has("discourseContext"))request.put("discourseContext",context.getJSONObject("discourseContext"));}
        long reservation=original.optLong("memory_bytes",32L<<20);
        request.put("grant",new JSONObject().put("work",20000).put("transitions",8).put("memoryBytes",reservation/4));
        while(true){
            if(cancelled.getAsBoolean())throw new InterruptedException("conversation_cancelled");
            JSONObject result=kernel.call(request);JSONObject checkpoint=result.getJSONObject("checkpoint");
            JSONObject progress=result.optJSONObject("progress");boolean stop=differentGrant(result)||policyBoundary(result)!=null||(progress!=null&&progress.optBoolean("zeroProgress",false));
            if(!"suspended".equals(result.optString("state"))||stop){
                ControlClaimGraph.supplement(result,context==null?null:context.optJSONObject("localClaims"),original.getString("text"),
                    request.getString("sourceId"),original.optString("language","en"),reservation/4,cancelled);
                return result.put("retention","volatile-history-disabled");
            }
            request.put("checkpoint",checkpoint);
        }
    }
}
