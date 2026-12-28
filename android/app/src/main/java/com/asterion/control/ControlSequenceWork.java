package com.asterion.control;

import android.content.Context;
import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;
import java.util.ArrayList;
import java.util.HashSet;
import java.util.List;
import java.util.Set;
import org.json.JSONArray;
import org.json.JSONObject;

/** Owner-selected native language learning. Original material is rehydrated
 * from immutable local source pins each slice; only the private encrypted
 * Work checkpoint contains the exact candidate. No candidate activation. */
final class ControlSequenceWork {
    static final String OP="cognition.language.sequence_work", PREFIX="cognition.language.causal_sequence.";
    private static final long MIB=1L<<20;
    private static long physicalModelBudget(Context app,boolean useAvailable){
        try{
            android.app.ActivityManager manager=app.getSystemService(android.app.ActivityManager.class);android.app.ActivityManager.MemoryInfo memory=new android.app.ActivityManager.MemoryInfo();
            if(manager!=null){manager.getMemoryInfo(memory);long physical=Math.max(0,(useAvailable?memory.availMem:memory.totalMem)-memory.threshold);return Math.max(0,Math.min(physical/(useAvailable?3:2),Runtime.getRuntime().maxMemory()*4L));}
        }catch(RuntimeException unavailable){}
        return Runtime.getRuntime().maxMemory();
    }
    private static long outputGroupWidth(long vocab){return Math.max(1L,(long)Math.ceil(Math.sqrt(vocab)));}
    private static long outputGroupCount(long vocab){long width=outputGroupWidth(vocab);return (vocab+width-1)/width;}
    private static long gradientExtent(JSONObject cfg,long params,long vocab,long width,long steps)throws Exception{
        long dense=params*4L;if(!cfg.optBoolean("factored_output",false))return dense;
        long body=params-vocab*width-vocab,touched=Math.min(vocab,steps*(outputGroupWidth(vocab)+1));
        return Math.min(dense,body*4+touched*(width*4+192));
    }
    static long parameterCount(JSONObject cfg)throws Exception{
        long d=cfg.getLong("width"),depth=cfg.getLong("depth"),vocab=cfg.getLong("vocabulary"),heads=cfg.getLong("attention_heads"),ctx=cfg.getLong("context");
        if(d<8||d>2048||depth<1||depth>24||vocab<258||vocab>65536||heads<0||heads>64||heads>0&&d%heads!=0||ctx<2||ctx>4096)throw new IllegalArgumentException("Invalid native sequence dimensions.");
        return vocab*d+depth*(2*d*d+d+(cfg.optBoolean("gated_memory",false)?3*d:0))+vocab+(heads>0?4*d*d:0)+(cfg.optBoolean("factored_output",false)?outputGroupCount(vocab)*(d+1):0);
    }
    // Current native engine trains with f32 weights and gradients, a bounded
    // linear projection/gradient cache and one packed f32 checkpoint. Account
    // for the peak resume phase explicitly instead of multiplying the whole
    // resident training estimate by four.
    static long nativeReservation(JSONObject cfg,long sourceBytes)throws Exception{
        if(sourceBytes<0)throw new IllegalArgumentException("Invalid source extent.");
        long d=cfg.getLong("width"),ctx=cfg.getLong("context"),depth=cfg.getLong("depth"),heads=cfg.getLong("attention_heads"),vocab=cfg.getLong("vocabulary");
        long params=parameterCount(cfg);
        long cache=(ctx+1)*depth*(d*8+48)+ctx*(d*16+96)+(cfg.optBoolean("gated_memory",false)?ctx*depth*(d*8+64):0)+(heads>0?ctx*(d*24+heads*8+192)+d*64:0);
        // Include source/metadata copies plus base64 transport during both
        // resume and serialization; a native call may still reject a larger
        // actual payload rather than silently overrun its grant.
        long metadata=Math.addExact(vocab*160L,Math.multiplyExact(sourceBytes,16L));if(cfg.optBoolean("adaptive_optimizer",false))metadata=Math.addExact(metadata,((params+255)/256)*64);
        long transport=Math.addExact((params*16L+2)/3,Math.addExact(metadata*2L,2*MIB));
        long resume=Math.addExact(params*8L+gradientExtent(cfg,params,vocab,d,ctx),Math.addExact(cache+vocab*24L,transport));
        long output=Math.addExact(params*4L,Math.multiplyExact(transport,2));
        long referenceReserve=Math.addExact(params*4L,Math.addExact(transport,Math.multiplyExact(sourceBytes,48L)));return Math.max(32*MIB,Math.addExact(Math.max(Math.max(resume,output),referenceReserve),Math.addExact(metadata,8*MIB)));
    }
    static long reservation(JSONObject cfg,long sourceBytes)throws Exception{
        long params=parameterCount(cfg);
        // JNI strings, JSON serialization, encrypted checkpoint buffers and
        // the rehydrated corpus coexist outside native memory. Reserve these
        // independently. The native grant is no longer one quarter of this.
        long hostTransport=Math.addExact(params*24L,Math.addExact(Math.multiplyExact(sourceBytes,24L),32*MIB));
        return Math.max(96*MIB,Math.addExact(nativeReservation(cfg,sourceBytes),hostTransport));
    }
    static JSONObject recommendedConfiguration(Context app)throws Exception{
        long available=physicalModelBudget(app,true);JSONObject best=null;double score=-1;
        for(int d:new int[]{32,64,96,128,192,256,384,512,768,1024,1536,2048})for(int depth:new int[]{2,4,6,8,12,16,24})for(int context:new int[]{64,128,256,512,1024,2048,4096})for(int vocab:new int[]{1024,2048,4096,8192,16384,32768,65536}){
            int heads=Math.max(1,d/32);if(d%heads!=0)heads=4;if(d%heads!=0||heads>64)continue;
            JSONObject c=new JSONObject().put("width",d).put("depth",depth).put("attention_heads",heads).put("context",context).put("vocabulary",vocab).put("gated_memory",true).put("factored_output",true).put("adaptive_optimizer",true);
            long required=reservation(c,512L<<10);if(required>available)continue;
            // Do not rank huge output lexicons above actual contextual capacity.
            double merit=Math.log1p(d)*Math.log1p(depth)*Math.log1p(context)*Math.log1p(vocab);
            if(merit>score){best=c;score=merit;}
        }
        if(best==null)best=new JSONObject().put("width",64).put("depth",2).put("attention_heads",4).put("context",64).put("vocabulary",1024).put("gated_memory",true).put("factored_output",true).put("adaptive_optimizer",true);
        return new JSONObject().put("configuration",best).put("parameterCountAtVocabularyLimit",parameterCount(best)).put("estimatedReservationBytes",reservation(best,512L<<10)).put("currentlyAvailablePlanningBudgetBytes",available).put("fitsCurrentlyEstimatedBudget",reservation(best,512L<<10)<=available).put("runtimeThroughputQualified",false).put("inputAndStateConditionedGatedMemory",best.optBoolean("gated_memory",false)).put("exactFactorizedVocabularyDistribution",best.optBoolean("factored_output",false)).put("newArchitectureCapabilityQualified",false);
    }
    private static long adaptiveQuantum(JSONObject cfg,boolean fit)throws Exception{
        long d=cfg.getLong("width"),depth=cfg.getLong("depth"),vocab=cfg.getLong("vocabulary"),heads=cfg.getLong("attention_heads");
        long output=vocab;
        if(cfg.optBoolean("factored_output",false))output=fit?outputGroupCount(vocab)+outputGroupWidth(vocab):vocab+outputGroupCount(vocab);
        long perToken=(output*d+2*depth*d*d+(cfg.optBoolean("gated_memory",false)?12*depth*d:0)+(heads>0?8*d*d+2*d:0))*(fit?4:1);
        if(fit&&cfg.optBoolean("factored_output",false))perToken+=gradientExtent(cfg,parameterCount(cfg),vocab,d,1);if(fit&&cfg.optBoolean("adaptive_optimizer",false))perToken+=parameterCount(cfg)*10L;
        // Work quanta scale with one actual token update. The native cursor
        // determines how many whole tokens can be processed and retained.
        return Math.max(120_000_000L,Math.min(2_000_000_000L,Math.multiplyExact(perToken,4)));
    }
    private ControlSequenceWork(){}
    static boolean operation(String op){return OP.equals(op);}
    private static String hash(String s)throws Exception{byte[] bytes=MessageDigest.getInstance("SHA-256").digest(s.getBytes(StandardCharsets.UTF_8));StringBuilder out=new StringBuilder(64);for(byte b:bytes)out.append(String.format(java.util.Locale.ROOT,"%02x",b&255));return out.toString();}
    private static String group(JSONObject source){String conversation=source.optString("conversation_id","");return conversation.isEmpty()?"document:"+source.optString("id"):"conversation:"+conversation;}
    private static JSONObject original(Context app,JSONObject source,String language,String partition,long sourceLimit)throws Exception{
        String id=source.getString("id"),project=source.getString("project"),group=group(source);
        JSONObject out=new JSONObject().put("sourceId",id).put("sourceGroup",group).put("language",language).put("partition",partition);
        if("conversation".equals(source.opt("kind"))){
            String conversation=source.getString("conversation_id");AssistantConversation chat=ControlAssistantMemory.loadConversation(app,conversation);
            if(chat==null||!project.equals(chat.project))throw new SecurityException("Selected local conversation no longer available.");
            JSONArray turns=new JSONArray();long bytes=0;
            for(AssistantConversation.Message m:chat.messages){if(m.text==null||m.text.isBlank()||Set.of("running","interrupted","failed","cancelled").contains(m.state))continue;
                if(!Set.of("user","assistant").contains(m.role))continue;
                bytes+=m.text.getBytes(StandardCharsets.UTF_8).length;if(bytes>sourceLimit)throw new IllegalArgumentException("Selected conversation exceeds the available local source memory.");
                turns.put(new JSONObject().put("id",m.id).put("role",m.role).put("text",m.text));}
            if(turns.length()<2)throw new IllegalArgumentException("Select a saved conversation containing completed turns.");
            return out.put("kind","conversation").put("turns",turns);
        }
        if(!"project".equals(source.opt("kind"))||!source.optString("conversation_id","").isEmpty())throw new SecurityException("Only selected local documents and conversations are eligible.");
        String text=source.getString("text");if(!hash(text).equals(source.optString("sha256")))throw new SecurityException("Selected document bytes changed.");
        return out.put("kind","document").put("text",text);
    }
    private static long normalizedCorpusUpperBound(JSONObject original)throws Exception{
        if("document".equals(original.getString("kind"))){
            long bytes=original.getString("text").getBytes(StandardCharsets.UTF_8).length;
            return Math.addExact(bytes,Math.multiplyExact((bytes+4095)/4096+1,512L));
        }
        // Prefix construction can multiply the raw corpus size. Bound the exact
        // admitted target reviews only; ordinary assistant claims are context,
        // not numeric teaching examples.
        JSONArray turns=original.getJSONArray("turns"),reviews=original.optJSONArray("turnOutcomes");
        java.util.HashSet<String> positive=new java.util.HashSet<>(),negative=new java.util.HashSet<>();
        if(reviews!=null)for(int i=0;i<reviews.length();i++){
            JSONObject row=reviews.getJSONObject(i);String id=row.getString("targetTurnId"),disposition=row.getString("disposition");
            if("corroborated".equals(disposition))positive.add(id);else if("corrected".equals(disposition)||"rejected".equals(disposition))negative.add(id);
        }
        long history=0,expanded=0;
        for(int i=0;i<turns.length();i++){
            JSONObject turn=turns.getJSONObject(i);long bytes=turn.getString("text").getBytes(StandardCharsets.UTF_8).length;
            if("assistant".equals(turn.getString("role"))&&positive.contains(turn.getString("id"))&&!negative.contains(turn.getString("id")))
                expanded=Math.addExact(expanded,Math.addExact(history,bytes+512));
            history=bytes+64>16384?0:Math.min(16384L,Math.addExact(history,bytes+64));
        }
        return expanded;
    }
    static JSONObject request(Context app,ControlCognitiveStore store,String project,String language,List<String> fit,List<String> selection,List<String> heldout,JSONObject configuration)throws Exception{
        if(project.isBlank()||language.isBlank()||fit.isEmpty()||selection.isEmpty()||heldout.isEmpty())throw new IllegalArgumentException("Select separate fitting, selection and held-out sources.");
        int width=configuration.getInt("width"),depth=configuration.getInt("depth"),heads=configuration.getInt("attention_heads"),context=configuration.getInt("context"),vocabulary=configuration.getInt("vocabulary");if(width<8||width>2048||depth<1||depth>24||heads<0||heads>64||(heads>0&&width%heads!=0)||context<2||context>4096||vocabulary<258||vocabulary>65536)throw new IllegalArgumentException("Sequence dimensions or attention-head division are outside the supported native range.");
        if(configuration.has("gated_memory")&&!(configuration.opt("gated_memory") instanceof Boolean)||configuration.has("factored_output")&&!(configuration.opt("factored_output") instanceof Boolean))throw new IllegalArgumentException("Invalid gated memory architecture flag.");
        long budget=physicalModelBudget(app,false);
        long sourceLimit=0,upper=Math.max(0,(budget-reservation(configuration,0))/16L);
        while(sourceLimit<upper){long mid=sourceLimit+(upper-sourceLimit+1)/2;if(reservation(configuration,mid)<=budget)sourceLimit=mid;else upper=mid-1;}
        if(sourceLimit<4096)throw new IllegalArgumentException("This configuration does not leave enough physical local memory for original sources. Reduce dimensions or use a larger authorized worker.");
        JSONArray refs=new JSONArray(),dependencies=new JSONArray();Set<String> groups=new HashSet<>(),ids=new HashSet<>();long bytes=0,eval=0,normalizedExtent=0;
        List<List<String>> partitions=List.of(fit,selection,heldout);String[] names={"train","selection","heldout"};
        for(int p=0;p<3;p++)for(String id:partitions.get(p)){JSONObject source=store.sourceSnapshot(id);if(source==null||!project.equals(source.opt("project"))||!ids.add(id)||!groups.add(group(source)))throw new SecurityException("Use one original source per source group and keep groups disjoint.");
            JSONObject row=original(app,source,language,names[p],sourceLimit);long size=row.toString().getBytes(StandardCharsets.UTF_8).length;bytes=Math.addExact(bytes,size);normalizedExtent=Math.addExact(normalizedExtent,normalizedCorpusUpperBound(row));if(p>0)eval+=size;if(Math.max(bytes,normalizedExtent)>sourceLimit)throw new IllegalArgumentException("Selected originals or expanded context rows exceed available physical local learning memory.");
            refs.put(new JSONObject().put("id",id).put("revision",source.optString("revision")).put("sha256",source.getString("sha256")).put("sourceGroup",group(source)).put("partition",names[p]).put("language",language).put("originalDigest",hash(row.toString())).put("originalBytes",size));dependencies.put(id);}
        JSONObject scope=new JSONObject().put("project",project).put("references",refs).put("configuration",configuration).put("sourceBytes",bytes).put("resourceSourceBytes",Math.max(bytes,normalizedExtent)).put("normalizedCorpusUpperBoundBytes",normalizedExtent).put("originalSourceBudgetBytes",sourceLimit).put("originalEvaluationBytes",eval).put("sourceDependencies",dependencies).put("epochs",1).put("learningRate",configuration.optBoolean("adaptive_optimizer",false)?0.003:0.01).put("empiricalReferenceRequired",true).put("activationAuthorized",false);
        return new JSONObject().put("operation",OP).put("project",project).put("ownerSequenceAdmission",true).put("sequenceScope",scope).put("sequenceScopeDigest",hash(scope.toString())).put("sourceDependencies",dependencies);
    }
    /** Explicitly reviewed predecessor plus new disjoint original source
     * groups. The predecessor stays in its own exact Work checkpoint. */
    static JSONObject requestFromPredecessor(Context app,ControlCognitiveStore store,ControlCognitiveTasks tasks,String project,String language,List<String> fit,List<String> selection,List<String> heldout,String priorTask,String priorDigest)throws Exception{
        JSONObject prior=tasks.reviewedSequencePredecessor(priorTask,priorDigest,project,false);
        JSONObject configuration=new JSONObject(prior.getJSONObject("configuration").toString());String upgradeKind=configuration.optBoolean("gated_memory",false)?"adaptive-optimizer":"gated-memory";if("adaptive-optimizer".equals(upgradeKind))configuration.put("adaptive_optimizer",true);else configuration.put("gated_memory",true);
        JSONObject request=request(app,store,project,language,fit,selection,heldout,configuration),scope=request.getJSONObject("sequenceScope");
        Set<String> old=new HashSet<>();JSONArray originalGroups=prior.getJSONArray("originalSourceGroups");
        for(int i=0;i<originalGroups.length();i++)old.add(originalGroups.getString(i));
        JSONArray current=scope.getJSONArray("references");
        for(int i=0;i<current.length();i++)if(old.contains(current.getJSONObject(i).getString("sourceGroup")))throw new SecurityException("Architecture evolution requires genuinely fresh original fitting and assessment groups.");
        scope.put("architecturePredecessor",prior).put("architectureUpgradeKind",upgradeKind);
        JSONArray dependencies=request.getJSONArray("sourceDependencies"),oldSources=prior.getJSONArray("sourceDependencies");
        Set<String> used=new HashSet<>();for(int i=0;i<dependencies.length();i++)used.add(dependencies.getString(i));
        for(int i=0;i<oldSources.length();i++)if(used.add(oldSources.getString(i)))dependencies.put(oldSources.getString(i));
        request.put("hostEvidenceTaskDependencies",new JSONArray().put(priorTask)).put("sequenceScopeDigest",hash(scope.toString()));
        return request;
    }
    private static JSONObject currentPredecessor(ControlCognitiveTasks tasks,JSONObject scope,boolean packed)throws Exception{
        JSONObject authority=scope.optJSONObject("architecturePredecessor");if(authority==null)return null;
        JSONObject fresh=tasks.reviewedSequencePredecessor(authority.getString("taskId"),authority.getString("resultDigest"),scope.getString("project"),packed);
        Object raw=packed?fresh.remove("checkpointPacked"):null;
        if(!hash(fresh.toString()).equals(hash(authority.toString())))throw new SecurityException("Reviewed sequence predecessor changed.");
        if(packed)fresh.put("checkpointPacked",raw);return fresh;
    }
    static JSONArray hydrate(Context app,ControlCognitiveStore store,JSONObject request)throws Exception{
        return hydrateSelected(app,store,request,null,false);
    }
    private static void verifySources(Context app,ControlCognitiveStore store,JSONObject request)throws Exception{
        // Revalidate all admitted originals, but do not keep another entire
        // hydrated source array in memory during post-call verification.
        hydrateSelected(app,store,request,null,true);
    }
    private static JSONArray hydrateSelected(Context app,ControlCognitiveStore store,JSONObject request,String partition,boolean discard)throws Exception{
        JSONObject scope=request.getJSONObject("sequenceScope");if(!Boolean.TRUE.equals(request.opt("ownerSequenceAdmission"))||!Boolean.FALSE.equals(scope.opt("activationAuthorized"))||!hash(scope.toString()).equals(request.optString("sequenceScopeDigest")))throw new SecurityException("Exact owner sequence admission required.");
        JSONArray refs=scope.getJSONArray("references"),rows=new JSONArray();Set<String> groups=new HashSet<>();long bytes=0;long sourceLimit=scope.optLong("originalSourceBudgetBytes",1L<<20);
        for(int i=0;i<refs.length();i++){JSONObject ref=refs.getJSONObject(i),source=store.sourceSnapshot(ref.getString("id"));if(source==null||!scope.getString("project").equals(source.opt("project"))||!ref.getString("revision").equals(source.optString("revision"))||!ref.getString("sha256").equals(source.opt("sha256"))||!ref.getString("sourceGroup").equals(group(source))||!groups.add(group(source)))throw new SecurityException("Selected local source revoked or changed.");
            JSONObject row=original(app,source,ref.getString("language"),ref.getString("partition"),sourceLimit);long size=row.toString().getBytes(StandardCharsets.UTF_8).length;if(size!=ref.getLong("originalBytes")||!hash(row.toString()).equals(ref.getString("originalDigest")))throw new SecurityException("Selected conversation or document changed since approval.");bytes+=size;if(!discard&&(partition==null||partition.equals(ref.getString("partition"))))rows.put(row);}
        if(bytes!=scope.getLong("sourceBytes")||bytes>sourceLimit)throw new SecurityException("Selected source extent changed.");return rows;
    }
    private static JSONObject call(ControlNativeCognition.Kernel kernel,JSONObject request,JSONObject body,String operation,long memory,long work)throws Exception{
        body.put("operation",PREFIX+operation).put("requestId",request.getString("requestId")).put("grant",new JSONObject().put("memoryBytes",memory).put("work",work));JSONObject result=kernel.call(body);if(Boolean.FALSE.equals(result.opt("ok"))||result.has("error"))throw new IllegalStateException("Native sequence "+operation+" did not complete: "+result.optString("error",result.optString("message","resource or source issue")));return result;
    }
    private static final List<String> PARTITIONS=List.of("train","selection","heldout");
    private static String partitionFor(JSONObject checkpoint){
        if(!checkpoint.optBoolean("fitComplete"))return "train";
        for(String p:List.of("selection","heldout"))if(!checkpoint.has(p+"Assessment")||checkpoint.optBoolean("empiricalReferenceRequired")&&!checkpoint.has(p+"EmpiricalReferenceComparison"))return p;
        if(checkpoint.optBoolean("architecturePredecessorRequired")&&!checkpoint.has("architectureDecision"))
            for(String p:List.of("selection","heldout"))if(!checkpoint.has("predecessor"+p+"Assessment"))return p;
        if(!checkpoint.has("precisionDecision")){
            if(checkpoint.optBoolean("precisionMixedPending"))return "selection";
            if(checkpoint.has("precisionMixedCalibration"))return "heldout";
            if(checkpoint.has("precisionPacked"))for(String p:List.of("selection","heldout"))if(!checkpoint.has("precision"+p+"Assessment"))return p;
        }
        return "";
    }
    private static JSONObject corpusPlan(JSONObject corpus)throws Exception{
        JSONObject plan=new JSONObject();
        for(String p:PARTITIONS){
            JSONArray rows=corpus.getJSONArray(p),pins=new JSONArray();
            for(int i=0;i<rows.length();i++)pins.put(ControlCognitiveTasks.requestSha256(rows.getJSONObject(i)));
            plan.put(p,new JSONObject().put("rowPins",pins).put("orderedRowsPin",ControlCognitiveTasks.requestSha256(new JSONObject().put("rows",rows))));
        }
        return plan;
    }
    private static JSONObject restoreCorpus(Context app,ControlCognitiveStore store,JSONObject request,ControlNativeCognition.Kernel kernel,JSONObject scope,JSONObject checkpoint,long memory)throws Exception{
        JSONObject plan=checkpoint.optJSONObject("corpusPlan");
        if(plan==null){
            JSONArray all=hydrate(app,store,request);
            JSONObject corpus=call(kernel,request,new JSONObject().put("sources",all),"corpus",memory,Math.max(64_000_000L,Math.multiplyExact(scope.getLong("sourceBytes"),128L)));
            if(!Boolean.TRUE.equals(corpus.opt("sourceGroupDisjoint"))||!Boolean.TRUE.equals(corpus.opt("independentPartitionsPresent")))throw new IllegalStateException("Selected sources did not yield three independent eligible partitions; unreviewed assistant turns remain context, not training targets ("+corpus.optLong("unreviewedAssistantContextOnly",0)+" omitted).");
            String pin=ControlCognitiveTasks.requestSha256(new JSONObject().put("train",corpus.getJSONArray("train")).put("selection",corpus.getJSONArray("selection")).put("heldout",corpus.getJSONArray("heldout")));
            if(checkpoint.has("corpusPin")&&!pin.equals(checkpoint.opt("corpusPin")))throw new SecurityException("Exact selected corpus changed.");
            plan=corpusPlan(corpus);
            checkpoint.put("corpusPin",pin).put("corpusPlan",plan).put("corpusPlanSha256",ControlCognitiveTasks.requestSha256(plan));
            return corpus;
        }
        if(!ControlCognitiveTasks.requestSha256(plan).equals(checkpoint.optString("corpusPlanSha256")))throw new SecurityException("Original partition plan changed.");
        String p=partitionFor(checkpoint);
        if(p.isEmpty()){
            verifySources(app,store,request);
            return new JSONObject();
        }
        return new JSONObject().put(p,restorePartition(app,store,request,kernel,scope,plan,p,memory));
    }
    private static JSONArray restorePartition(Context app,ControlCognitiveStore store,JSONObject request,ControlNativeCognition.Kernel kernel,JSONObject scope,JSONObject plan,String p,long memory)throws Exception{
        // Every source pin is checked, but only the currently active partition
        // enters native construction. Enforce the originally qualified ordered
        // row inventory so cross-partition duplicate exclusions remain exact.
        JSONArray selected=hydrateSelected(app,store,request,p,false);
        JSONObject partial=call(kernel,request,new JSONObject().put("sources",selected),"corpus",memory,Math.max(16_000_000L,Math.multiplyExact(scope.getLong("sourceBytes"),128L)));
        if(!partial.optBoolean("sourceGroupDisjoint"))throw new SecurityException("Original partition source groups changed.");
        JSONArray rows=partial.getJSONArray(p),expected=plan.getJSONObject(p).getJSONArray("rowPins");
        java.util.HashMap<String,JSONObject> byPin=new java.util.HashMap<>();
        for(int i=0;i<rows.length();i++){
            JSONObject row=rows.getJSONObject(i);String pin=ControlCognitiveTasks.requestSha256(row);
            if(byPin.put(pin,row)!=null)throw new SecurityException("Duplicate exact corpus row.");
        }
        JSONArray restored=new JSONArray();
        for(int i=0;i<expected.length();i++){
            JSONObject row=byPin.remove(expected.getString(i));
            if(row==null)throw new SecurityException("A previously admitted training or evaluation row changed.");
            restored.put(row);
        }
        if(!ControlCognitiveTasks.requestSha256(new JSONObject().put("rows",restored)).equals(plan.getJSONObject(p).getString("orderedRowsPin")))throw new SecurityException("Exact corpus partition order changed.");
        return restored;
    }
    static boolean numericalEvidence(JSONObject row){
        return row!=null&&row.optBoolean("assessmentComplete")&&row.optBoolean("exactSourceAndTextDisjoint")&&
            row.optBoolean("contextualCandidateEvidenceQualified")&&!row.optBoolean("weightsUpdated",true)&&
            !row.optBoolean("candidateActivated",true)&&row.optLong("tokens")>0;
    }
    /** A contextual ablation gain alone cannot qualify a generally weak language model. Compare a frozen candidate to a cheap source-matched statistical reference on exactly the same original target tokens. */
    private static JSONObject compareEmpiricalReference(JSONObject candidate,JSONObject reference)throws Exception{
        JSONObject score=reference.getJSONObject("actualReferenceScore");boolean paired=reference.optBoolean("exactFrozenVocabulary")&&reference.optBoolean("exactOriginalFitInventoryRevalidated")&&reference.optBoolean("exactIndependentSourceAndTextDisjoint")&&!reference.optBoolean("candidateWeightsUsedForPrediction",true)&&candidate.getString("evaluationSourceDigest").equals(reference.getString("evaluationSourceDigest"))&&candidate.getLong("tokens")==score.getLong("tokens");
        boolean noRegression=paired&&candidate.getDouble("meanCrossEntropy")<=score.getDouble("meanCrossEntropy")&&candidate.getDouble("nextTokenAccuracy")>=score.getDouble("nextTokenAccuracy");
        boolean improved=paired&&(candidate.getDouble("meanCrossEntropy")+0.005<score.getDouble("meanCrossEntropy")||candidate.getDouble("nextTokenAccuracy")>score.getDouble("nextTokenAccuracy")+0.001);JSONArray byLanguage=new JSONArray();JSONArray a=candidate.getJSONArray("perLanguage"),b=reference.getJSONArray("perLanguage");
        for(int i=0;i<a.length();i++){JSONObject left=a.getJSONObject(i),right=null;for(int j=0;j<b.length();j++)if(left.getString("language").equals(b.getJSONObject(j).getString("language")))right=b.getJSONObject(j).getJSONObject("score");boolean qualified=right!=null&&left.getLong("tokens")==right.getLong("tokens")&&left.getDouble("meanCrossEntropy")<=right.getDouble("meanCrossEntropy")&&left.getDouble("nextTokenAccuracy")>=right.getDouble("nextTokenAccuracy");noRegression&=qualified;byLanguage.put(new JSONObject().put("language",left.getString("language")).put("measuredNonRegression",qualified));}
        return new JSONObject().put("sameOriginalTargetTokensEstablished",paired).put("allEmpiricalNonRegressionCriteriaPassed",noRegression).put("actualPredictiveImprovementOverReference",improved).put("referenceComparisonQualified",numericalEvidence(candidate)&&noRegression&&improved).put("actualPerLanguageComparison",byLanguage).put("actualReference",reference).put("ordinaryCommunicationQualified",false).put("candidateActivated",false);
    }
    private static boolean noPrecisionRegression(JSONObject baseline,JSONObject challenger)throws Exception{
        if(!numericalEvidence(baseline)||!numericalEvidence(challenger)||
            !baseline.getString("evaluationSourceDigest").equals(challenger.getString("evaluationSourceDigest"))||
            baseline.getLong("tokens")!=challenger.getLong("tokens")||
            baseline.getLong("contextualTargetTokens")!=challenger.getLong("contextualTargetTokens"))return false;
        // Exact token accuracy may not regress. Permit only a small numerical
        // cross-entropy drift, not a new competence or a communication verdict.
        if(challenger.getDouble("nextTokenAccuracy")<baseline.getDouble("nextTokenAccuracy")||
           challenger.getDouble("meanCrossEntropy")>baseline.getDouble("meanCrossEntropy")+0.005||
           challenger.getDouble("contextualCrossEntropyGain")+0.005<baseline.getDouble("contextualCrossEntropyGain"))return false;
        JSONArray original=baseline.getJSONArray("perLanguage"),candidate=challenger.getJSONArray("perLanguage");
        if(original.length()!=candidate.length())return false;
        for(int i=0;i<original.length();i++){
            JSONObject row=original.getJSONObject(i),match=null;
            for(int j=0;j<candidate.length();j++)if(row.getString("language").equals(candidate.getJSONObject(j).getString("language")))match=candidate.getJSONObject(j);
            if(match==null||row.getLong("tokens")!=match.getLong("tokens")||
                match.getDouble("nextTokenAccuracy")<row.getDouble("nextTokenAccuracy")||
                match.getDouble("meanCrossEntropy")>row.getDouble("meanCrossEntropy")+0.005)return false;
        }
        return true;
    }
    private static JSONObject precisionYield(ControlCognitiveTasks.Execution execution,JSONObject envelope,JSONObject checkpoint,String state)throws Exception{
        envelope.put("nativeComputation",new JSONObject().put("checkpoint",checkpoint));execution.checkpointCompletedQuantum(envelope);execution.yieldNativeQuantum();
        return new JSONObject().put("objectiveComplete",false).put("continuationInTaskCheckpoint",true).put("state",state).put("candidateActivated",false);
    }
    private static long plusSat(long a,long b){return a>Long.MAX_VALUE-b?Long.MAX_VALUE:a+b;}
    private static long timesSat(long a,long b){return a!=0&&b>Long.MAX_VALUE/a?Long.MAX_VALUE:a*b;}
    /** A comparative precision study has no model-sized gradient or repeated
     * fitting. Reserve measured native token/parameter work for the exact
     * selected original source extent, not the four-token fit quantum. */
    private static long mixedPrecisionWork(JSONObject configuration,JSONArray rows)throws Exception{
        long d=configuration.getLong("width"),depth=configuration.getLong("depth"),vocab=configuration.getLong("vocabulary"),heads=configuration.getLong("attention_heads"),ctx=configuration.getLong("context");
        long output=vocab+(configuration.optBoolean("factored_output")?outputGroupCount(vocab):0),token=plusSat(timesSat(output,d),timesSat(2*depth,d*d));
        if(configuration.optBoolean("gated_memory"))token=plusSat(token,timesSat(12*depth,d));
        if(heads>0)token=plusSat(token,plusSat(4*d*d,plusSat(timesSat(4*ctx,d),timesSat(4*ctx,heads))));
        token=plusSat(token,d+timesSat(32,d));long bytes=0;
        for(int i=0;i<rows.length();i++){JSONObject row=rows.getJSONObject(i);bytes=plusSat(bytes,2L+row.optString("prefix").getBytes(StandardCharsets.UTF_8).length+row.optString("text").getBytes(StandardCharsets.UTF_8).length);}
        return Math.max(adaptiveQuantum(configuration,false),plusSat(timesSat(timesSat(bytes,Math.max(1,token)),4),plusSat(timesSat(parameterCount(configuration),32),timesSat(timesSat(bytes,Math.max(1,vocab)),4))));
    }
    private static JSONObject precisionRetainDense(ControlCognitiveTasks.Execution execution,JSONObject envelope,JSONObject checkpoint,String reason)throws Exception{
        checkpoint.remove("precisionPacked");checkpoint.remove("precisionMixedPending");checkpoint.remove("precisionSha256");
        checkpoint.put("precisionDecision",new JSONObject().put("state",reason).put("selectedFormat","ASTSEQ01-f32").put("selectedCheckpointSha256",checkpoint.getString("checkpointSha256")).put("candidateActivated",false));
        return precisionYield(execution,envelope,checkpoint,"precision-dense-retained");
    }
    private static boolean precisionResourceOrUnqualifiedScope(IllegalStateException e){String m=e.getMessage();return m!=null&&(m.contains("E_RESOURCE")||m.contains("reviewed independently sourced original precision observations"));}
    private static JSONObject mixedPrecisionTrial(Context app,ControlCognitiveStore store,JSONObject request,ControlCognitiveTasks.Execution execution,ControlNativeCognition.Kernel kernel,JSONObject scope,JSONObject corpus,JSONObject envelope,JSONObject checkpoint,long memory)throws Exception{
        final double tolerance=0.005;JSONObject cfg=scope.getJSONObject("configuration");
        if(checkpoint.optBoolean("precisionMixedPending")){
            // No held-out rows enter this call. The exact original selection
            // partition alone was the uniform candidate's failing context.
            JSONArray rows=corpus.getJSONArray("selection");long params=checkpoint.getLong("parameterCount");
            // Reserve a meaningful coefficient saving while using the
            // physically admitted available memory; this is a trial budget,
            // not a lifetime capability or exception-count restriction.
            long uniform=params+(params+63)/64*4,extra=Math.min(Math.max(0,params*2-uniform),memory/8);
            if(extra<384)return precisionRetainDense(execution,envelope,checkpoint,"dense-retained-mixed-precision-budget-unresolved");
            JSONObject query=new JSONObject().put("checkpointPacked",checkpoint.getString("checkpointPacked")).put("checkpointSha256",checkpoint.getString("checkpointSha256")).put("rows",rows).put("precisionPartition","selection").put("exactOriginalPrecisionPartitionRevalidated",true).put("maximumExtraCoefficientBytes",extra).put("maximumMeanCrossEntropyIncrease",tolerance).put("externalEffectsAuthorized",false).put("activationAuthorized",false);
            JSONObject result;
            try{result=call(kernel,request,query,"prepare_mixed_precision",memory,mixedPrecisionWork(cfg,rows));}catch(IllegalStateException e){if(!precisionResourceOrUnqualifiedScope(e))throw e;checkpoint.put("precisionMixedCalibrationBlocker",e.getMessage());verifySources(app,store,request);return precisionRetainDense(execution,envelope,checkpoint,"dense-retained-mixed-precision-resource-or-source-unresolved");}
            verifySources(app,store,request);if(result.optBoolean("candidateActivated",true)||result.optBoolean("weightsTrained",false))throw new SecurityException("Mixed precision proposal changed training or activation authority.");
            if(!"frozen-mixed-precision-candidate-awaits-independent-comparison".equals(result.optString("state"))){checkpoint.put("precisionMixedCalibration",result);return precisionRetainDense(execution,envelope,checkpoint,"dense-retained-mixed-precision-calibration-unqualified");}
            String payload=result.getString("checkpointPacked"),pin=result.getString("frozenCandidateCheckpointSha256");
            if(!"ASTSEQ01-mixed-int8-f32-block64".equals(result.optString("checkpointFormat"))||!result.optBoolean("inferenceOnly")||pin.length()!=64||payload.length()>=checkpoint.getString("checkpointPacked").length()||!checkpoint.getString("checkpointSha256").equals(result.optString("predecessorCheckpointSha256")))throw new SecurityException("Mixed precision candidate identity or memory benefit changed.");
            result.remove("checkpointPacked");checkpoint.put("precisionMixedCalibration",result).put("precisionPacked",payload).put("precisionSha256",pin);checkpoint.remove("precisionMixedPending");
            return precisionYield(execution,envelope,checkpoint,"mixed-precision-frozen-before-independent-held-comparison");
        }
        if(!checkpoint.has("precisionMixedCalibration"))throw new SecurityException("Missing frozen mixed precision calibration.");
        if(!checkpoint.has("precisionMixedIndependentComparison")){
            JSONArray rows=corpus.getJSONArray("heldout");JSONObject query=new JSONObject().put("checkpointPacked",checkpoint.getString("checkpointPacked")).put("checkpointSha256",checkpoint.getString("checkpointSha256")).put("candidateCheckpointPacked",checkpoint.getString("precisionPacked")).put("candidateCheckpointSha256",checkpoint.getString("precisionSha256")).put("frozenCalibrationReceipt",checkpoint.getJSONObject("precisionMixedCalibration")).put("rows",rows).put("precisionPartition","heldout").put("exactOriginalPrecisionPartitionRevalidated",true).put("maximumMeanCrossEntropyIncrease",tolerance).put("externalEffectsAuthorized",false).put("activationAuthorized",false);
            JSONObject compared;
            try{compared=call(kernel,request,query,"qualify_mixed_precision",memory,mixedPrecisionWork(cfg,rows));}catch(IllegalStateException e){if(!precisionResourceOrUnqualifiedScope(e))throw e;checkpoint.put("precisionMixedIndependentBlocker",e.getMessage());verifySources(app,store,request);return precisionRetainDense(execution,envelope,checkpoint,"dense-retained-mixed-precision-independent-resource-unresolved");}
            verifySources(app,store,request);checkpoint.put("precisionMixedIndependentComparison",compared);
            if(compared.optBoolean("candidateActivated",true)||compared.optBoolean("weightsUpdated",true)||!checkpoint.getString("precisionSha256").equals(compared.optString("frozenCandidateCheckpointSha256"))||!checkpoint.getString("checkpointSha256").equals(compared.optString("exactRecoverablePredecessorCheckpointSha256")))throw new SecurityException("Mixed independent comparison changed source authority or candidate identity.");
            if(!compared.optBoolean("strictMeasuredBehaviorRecoveryAndMemoryImprovementQualified"))return precisionRetainDense(execution,envelope,checkpoint,"dense-retained-mixed-independent-comparison-unqualified");
            return precisionYield(execution,envelope,checkpoint,"mixed-precision-paired-held-comparison-qualified");
        }
        // The mixed competition qualifies exact original target behavior. The
        // existing Work gate additionally preserves native context-ablation
        // gain; use the same frozen candidate and keep its resumable cursor.
        String key="precisionmixedheldout";
        if(!checkpoint.has(key+"Assessment")){
            JSONObject query=new JSONObject().put("rows",corpus.getJSONArray("heldout")).put("checkpointPacked",checkpoint.getString("precisionPacked")).put("checkpointSha256",checkpoint.getString("precisionSha256"));
            if(checkpoint.has(key+"Cursor"))query.put("assessmentCursor",checkpoint.getJSONObject(key+"Cursor")).put("assessmentCursorSha256",checkpoint.getString(key+"CursorSha256"));
            long work=Math.max(adaptiveQuantum(cfg,false),checkpoint.optLong(key+"MinimumNextWork",0));JSONObject result=call(kernel,request,query,"assess",memory,work);
            if(result.optBoolean("weightsUpdated",true)||result.optBoolean("candidateActivated",true))throw new SecurityException("Frozen mixed context assessment altered candidate.");verifySources(app,store,request);
            if(!result.optBoolean("assessmentComplete")){long minimum=result.optLong("minimumNextWork",0);String digest=result.getString("assessmentCursorSha256");if(minimum<1||digest.length()!=64||result.optLong("assessmentTokensProcessedThisGrant",0)<=0&&minimum<=work)throw new SecurityException("Mixed context assessment made no progress.");checkpoint.put(key+"Cursor",result.getJSONObject("assessmentCursor")).put(key+"CursorSha256",digest).put(key+"MinimumNextWork",minimum);return precisionYield(execution,envelope,checkpoint,"mixed-precision-held-context-assessment-checkpointed");}
            checkpoint.put(key+"Assessment",result);checkpoint.remove(key+"Cursor");checkpoint.remove(key+"CursorSha256");checkpoint.remove(key+"MinimumNextWork");
            if(!noPrecisionRegression(checkpoint.getJSONObject("heldoutAssessment"),result))return precisionRetainDense(execution,envelope,checkpoint,"dense-retained-mixed-context-gain-regression");
            return precisionYield(execution,envelope,checkpoint,"mixed-precision-held-context-assessment-completed");
        }
        checkpoint.put("precisionDecision",new JSONObject().put("state","mixed-precision-independently-qualified-compact-candidate-selected").put("selectedFormat","ASTSEQ01-mixed-int8-f32-block64").put("selectedCheckpointSha256",checkpoint.getString("precisionSha256")).put("recoverableDensePredecessorSha256",checkpoint.getString("checkpointSha256")).put("retainedPredecessorCount",1).put("actualIndependentExactBehaviorCompetition",checkpoint.getJSONObject("precisionMixedIndependentComparison")).put("packedTransportReductionBytes",checkpoint.getString("checkpointPacked").length()-checkpoint.getString("precisionPacked").length()).put("numericalAssessmentOnly",true).put("candidateActivated",false));
        return precisionYield(execution,envelope,checkpoint,"mixed-precision-selection-complete");
    }
    private static JSONObject precisionTrial(Context app,ControlCognitiveStore store,JSONObject request,ControlCognitiveTasks.Execution execution,ControlNativeCognition.Kernel kernel,JSONObject scope,JSONObject corpus,JSONObject envelope,JSONObject checkpoint,long memory)throws Exception{
        if(checkpoint.has("precisionDecision"))return null;
        if(!numericalEvidence(checkpoint.optJSONObject("selectionAssessment"))||!numericalEvidence(checkpoint.optJSONObject("heldoutAssessment"))){
            checkpoint.put("precisionDecision",new JSONObject().put("state","skipped-unqualified-dense-baseline").put("selectedFormat","ASTSEQ01-f32").put("selectedCheckpointSha256",checkpoint.getString("checkpointSha256")));
            return precisionYield(execution,envelope,checkpoint,"precision-not-warranted");
        }
        if(checkpoint.optBoolean("precisionMixedPending")||checkpoint.has("precisionMixedCalibration"))return mixedPrecisionTrial(app,store,request,execution,kernel,scope,corpus,envelope,checkpoint,memory);
        if(!checkpoint.has("precisionPacked")){
            JSONObject packed=call(kernel,request,new JSONObject().put("checkpointPacked",checkpoint.getString("checkpointPacked")).put("checkpointSha256",checkpoint.getString("checkpointSha256")).put("quantizeInt8",true),"pack",memory,adaptiveQuantum(scope.getJSONObject("configuration"),false));
            if(!"ASTSEQ01-int8-block64".equals(packed.optString("checkpointFormat"))||!packed.optBoolean("inferenceOnly")||packed.optBoolean("candidateActivated",true)||
                packed.getLong("parameterCount")!=checkpoint.getLong("parameterCount"))throw new SecurityException("Precision trial did not produce the same frozen candidate.");
            if(packed.getString("checkpointPacked").length()>=checkpoint.getString("checkpointPacked").length()){
                checkpoint.put("precisionDecision",new JSONObject().put("state","skipped-no-storage-benefit").put("selectedFormat","ASTSEQ01-f32").put("selectedCheckpointSha256",checkpoint.getString("checkpointSha256")));
                return precisionYield(execution,envelope,checkpoint,"precision-no-benefit");
            }
            verifySources(app,store,request);checkpoint.put("precisionPacked",packed.getString("checkpointPacked")).put("precisionSha256",packed.getString("checkpointSha256"));
            return precisionYield(execution,envelope,checkpoint,"precision-candidate-awaiting-selection");
        }
        for(String partition:List.of("selection","heldout")){
            String key="precision"+partition;
            if(checkpoint.has(key+"Assessment"))continue;
            JSONObject query=new JSONObject().put("rows",corpus.getJSONArray(partition)).put("checkpointPacked",checkpoint.getString("precisionPacked")).put("checkpointSha256",checkpoint.getString("precisionSha256"));
            if(checkpoint.has(key+"Cursor"))query.put("assessmentCursor",checkpoint.getJSONObject(key+"Cursor")).put("assessmentCursorSha256",checkpoint.getString(key+"CursorSha256"));
            long work=Math.max(adaptiveQuantum(scope.getJSONObject("configuration"),false),checkpoint.optLong(key+"MinimumNextWork",0));
            JSONObject assessment=call(kernel,request,query,"assess",memory,work);
            if(assessment.optBoolean("weightsUpdated",true)||assessment.optBoolean("candidateActivated",true))throw new SecurityException("Precision assessment altered candidate.");
            verifySources(app,store,request);
            if(!assessment.optBoolean("assessmentComplete")){
                long minimum=assessment.optLong("minimumNextWork",0);String digest=assessment.getString("assessmentCursorSha256");
                if(minimum<1||digest.length()!=64||assessment.optLong("assessmentTokensProcessedThisGrant",0)<=0&&minimum<=work)throw new SecurityException("Precision assessment made no progress.");
                checkpoint.put(key+"Cursor",assessment.getJSONObject("assessmentCursor")).put(key+"CursorSha256",digest).put(key+"MinimumNextWork",minimum);
                return precisionYield(execution,envelope,checkpoint,key+"-checkpointed");
            }
            checkpoint.put(key+"Assessment",assessment);checkpoint.remove(key+"Cursor");checkpoint.remove(key+"CursorSha256");checkpoint.remove(key+"MinimumNextWork");
            if(!noPrecisionRegression(checkpoint.getJSONObject(partition+"Assessment"),assessment)){
                // A failed selection-only uniform trial can motivate one
                // calibrated exception candidate. If the uniform trial only
                // fails on heldout, retain dense: held labels must not guide
                // another candidate on that same protected source partition.
                checkpoint.remove("precisionPacked");
                if("selection".equals(partition)){
                    checkpoint.put("precisionMixedPending",true);
                    return precisionYield(execution,envelope,checkpoint,"uniform-precision-selection-regression-mixed-calibration-pending");
                }
                checkpoint.put("precisionDecision",new JSONObject().put("state","dense-retained-precision-regression").put("failedPartition",partition).put("selectedFormat","ASTSEQ01-f32").put("selectedCheckpointSha256",checkpoint.getString("checkpointSha256")));
                return precisionYield(execution,envelope,checkpoint,"precision-rejected");
            }
            return precisionYield(execution,envelope,checkpoint,key+"-completed");
        }
        checkpoint.put("precisionDecision",new JSONObject().put("state","compact-inference-candidate-selected").put("selectedFormat","ASTSEQ01-int8-block64").put("selectedCheckpointSha256",checkpoint.getString("precisionSha256")).put("recoverableDensePredecessorSha256",checkpoint.getString("checkpointSha256")).put("retainedPredecessorCount",1).put("packedTransportReductionBytes",checkpoint.getString("checkpointPacked").length()-checkpoint.getString("precisionPacked").length()).put("numericalAssessmentOnly",true).put("candidateActivated",false));
        return precisionYield(execution,envelope,checkpoint,"precision-selection-complete");
    }
    static JSONObject run(Context app,ControlCognitiveStore store,ControlCognitiveTasks tasks,JSONObject request,ControlCognitiveTasks.Execution execution,ControlNativeCognition.Kernel kernel)throws Exception{
        JSONObject admittedScope=request.getJSONObject("sequenceScope");long admittedBytes=Math.max(admittedScope.getLong("sourceBytes"),admittedScope.optLong("resourceSourceBytes",0));JSONObject admittedConfig=admittedScope.getJSONObject("configuration");
        long memory=nativeReservation(admittedConfig,admittedBytes),total=reservation(admittedConfig,admittedBytes);
        if(request.optLong("memory_bytes",0)<total)throw new IllegalStateException("Insufficient admitted native and transport memory for sequence Work.");
        JSONObject scope=request.getJSONObject("sequenceScope"),envelope=execution.checkpoint(),nativeWork=envelope.optJSONObject("nativeComputation");JSONObject checkpoint=nativeWork==null?new JSONObject():nativeWork.getJSONObject("checkpoint");
        JSONObject predecessor=currentPredecessor(tasks,scope,false);checkpoint.put("architecturePredecessorRequired",predecessor!=null);checkpoint.put("empiricalReferenceRequired",scope.optBoolean("empiricalReferenceRequired",false));
        JSONObject corpus=restoreCorpus(app,store,request,kernel,scope,checkpoint,memory);
        String corpusPin=checkpoint.getString("corpusPin");
        if(predecessor!=null&&!checkpoint.has("architectureUpgradeReceipt")){
            JSONObject prior=currentPredecessor(tasks,scope,true);
            long work=Math.max(adaptiveQuantum(scope.getJSONObject("configuration"),true),parameterCount(scope.getJSONObject("configuration"))*3);
            boolean adaptive="adaptive-optimizer".equals(scope.optString("architectureUpgradeKind"));
            JSONObject evolved=call(kernel,request,new JSONObject().put("checkpointPacked",prior.getString("checkpointPacked")).put("checkpointSha256",prior.getString("checkpointSha256")).put("checkpointFormat","packed-f32"),adaptive?"prepare_optimizer_upgrade":"prepare_memory_upgrade",memory,work);
            boolean exactKind=adaptive?"predecessor-preserving-adaptive-optimizer-candidate".equals(evolved.optString("state"))&&evolved.optBoolean("newAdaptivePreconditionerHistoryInitialized")&&evolved.optLong("originalLearnedCoefficientsPreserved")==parameterCount(prior.getJSONObject("configuration")):"native-memory-architecture-upgrade-candidate".equals(evolved.optString("state"))&&evolved.optLong("newUntrainedGateCoefficients")>0;
            if(!exactKind||!predecessor.getString("checkpointSha256").equals(evolved.optString("predecessorCheckpointSha256"))||!evolved.optBoolean("priorValidatedRevisionUnchanged")||evolved.optBoolean("candidateActivated",true))throw new SecurityException("Native architecture upgrade did not preserve the exact predecessor.");
            verifySources(app,store,request);currentPredecessor(tasks,scope,false);
            checkpoint.put("checkpointPacked",evolved.getString("checkpointPacked")).put("checkpointSha256",evolved.getString("checkpointSha256"));
            evolved.remove("checkpointPacked");checkpoint.put("architectureUpgradeReceipt",evolved);
            envelope.put("nativeComputation",new JSONObject().put("checkpoint",checkpoint));execution.checkpointCompletedQuantum(envelope);execution.yieldNativeQuantum();
            return new JSONObject().put("objectiveComplete",false).put("continuationInTaskCheckpoint",true).put("state","predecessor-preserving-memory-architecture-prepared").put("candidateActivated",false);
        }
        if(!checkpoint.optBoolean("fitComplete")){
            JSONObject fit=new JSONObject().put("rows",corpus.getJSONArray("train")).put("config",scope.getJSONObject("configuration")).put("epochs",scope.getLong("epochs")).put("learningRate",scope.getDouble("learningRate")).put("checkpointFormat","packed-f32");
            if(checkpoint.has("checkpointPacked"))fit.put("checkpointPacked",checkpoint.getString("checkpointPacked")).put("checkpointSha256",checkpoint.getString("checkpointSha256"));
            JSONObject result=call(kernel,request,fit,"fit",memory,adaptiveQuantum(scope.getJSONObject("configuration"),true));if(!Boolean.FALSE.equals(result.opt("candidateActivated"))||result.optLong("consumedTokensThisRun")<=0)throw new SecurityException("Native fit lacks actual progress or attempted activation.");
            verifySources(app,store,request);checkpoint.put("corpusPin",corpusPin).put("checkpointPacked",result.getString("checkpointPacked")).put("checkpointSha256",result.getString("checkpointSha256")).put("parameterCount",result.getLong("parameterCount")).put("fitComplete",!result.optBoolean("trainingInterruptedByWorkGrant")).put("trainedTokens",checkpoint.optLong("trainedTokens")+result.optLong("trainedTokensThisRun")).put("evaluatedTargetTokens",checkpoint.optLong("evaluatedTargetTokens")+result.optLong("evaluatedTargetTokensThisRun",result.optLong("trainedTokensThisRun"))).put("confidentTargetsWithoutGradient",checkpoint.optLong("confidentTargetsWithoutGradient")+result.optLong("confidentTargetsWithoutGradientThisRun")).put("zeroGradientReverseStepsSkipped",checkpoint.optLong("zeroGradientReverseStepsSkipped")+result.optLong("zeroGradientReverseStepsSkipped")).put("selectiveTargetProbability",result.optDouble("selectiveTargetProbability",0.0));
            envelope.put("nativeComputation",new JSONObject().put("checkpoint",checkpoint));execution.checkpointCompletedQuantum(envelope);execution.yieldNativeQuantum();return new JSONObject().put("objectiveComplete",false).put("continuationInTaskCheckpoint",true).put("state",checkpoint.optBoolean("fitComplete")?"fit-complete-awaiting-evaluation":"fit-checkpointed").put("trainedTokens",checkpoint.getLong("trainedTokens")).put("parameterCount",checkpoint.getLong("parameterCount")).put("candidateActivated",false);
        }
        if(checkpoint.optBoolean("empiricalReferenceRequired"))for(String partition:List.of("selection","heldout"))if(checkpoint.has(partition+"Assessment")&&!checkpoint.has(partition+"EmpiricalReferenceComparison")){
            JSONArray referenceFit=restorePartition(app,store,request,kernel,scope,checkpoint.getJSONObject("corpusPlan"),"train",memory),reserved=corpus.getJSONArray(partition);long bytes=0;
            for(JSONArray rows:List.of(referenceFit,reserved))for(int i=0;i<rows.length();i++){JSONObject row=rows.getJSONObject(i);bytes=Math.addExact(bytes,row.getString("text").getBytes(java.nio.charset.StandardCharsets.UTF_8).length+row.optString("prefix","").getBytes(java.nio.charset.StandardCharsets.UTF_8).length);}
            long work=Math.max(150_000_000L,Math.multiplyExact(Math.max(1,bytes),Math.max(2048,scope.getJSONObject("configuration").getLong("vocabulary")+1)));
            JSONObject reference=call(kernel,request,new JSONObject().put("referenceFitRows",referenceFit).put("rows",reserved).put("checkpointPacked",checkpoint.getString("checkpointPacked")).put("checkpointSha256",checkpoint.getString("checkpointSha256")),"assess_reference",memory,work);
            verifySources(app,store,request);JSONObject comparison=compareEmpiricalReference(checkpoint.getJSONObject(partition+"Assessment"),reference);checkpoint.put(partition+"EmpiricalReferenceComparison",comparison);envelope.put("nativeComputation",new JSONObject().put("checkpoint",checkpoint));execution.checkpointCompletedQuantum(envelope);
            if(!comparison.optBoolean("referenceComparisonQualified")){return new JSONObject().put("objectiveComplete",true).put("state","native-candidate-below-source-derived-reference").put("actualAssessmentPartition",partition).put("actualCandidateAssessment",checkpoint.getJSONObject(partition+"Assessment")).put("actualIndependentEmpiricalComparison",comparison).put("independentHeldoutNumericalAssessmentNotOpened",partition.equals("selection")).put("candidateRetainedInPrivateWorkCheckpoint",false).put("unqualifiedCandidatePreservedForReviewedRepair",true).put("priorValidatedRevisionUnchanged",predecessor!=null).put("checkpointSha256",checkpoint.getString("checkpointSha256")).put("sourceDependencies",request.getJSONArray("sourceDependencies")).put("candidateActivated",false).put("generalLanguageQualified",false);}
            execution.yieldNativeQuantum();return new JSONObject().put("objectiveComplete",false).put("continuationInTaskCheckpoint",true).put("state",partition+"-independent-empirical-reference-qualified").put("candidateActivated",false);
        }
        for(String partition:List.of("selection","heldout"))if(!checkpoint.has(partition+"Assessment")){
            String cursorKey=partition+"Cursor",cursorPin=partition+"CursorSha256",workKey=partition+"MinimumNextWork";JSONObject query=new JSONObject().put("rows",corpus.getJSONArray(partition)).put("checkpointPacked",checkpoint.getString("checkpointPacked")).put("checkpointSha256",checkpoint.getString("checkpointSha256"));
            if(checkpoint.has(cursorKey))query.put("assessmentCursor",checkpoint.getJSONObject(cursorKey)).put("assessmentCursorSha256",checkpoint.getString(cursorPin));
            long work=Math.max(adaptiveQuantum(scope.getJSONObject("configuration"),false),checkpoint.optLong(workKey,0));
            JSONObject assessment=call(kernel,request,query,"assess",memory,work);
            if(!Boolean.FALSE.equals(assessment.opt("weightsUpdated"))||!Boolean.FALSE.equals(assessment.opt("candidateActivated")))throw new SecurityException("Frozen candidate assessment changed weights or activation.");
            verifySources(app,store,request);boolean complete=Boolean.TRUE.equals(assessment.opt("assessmentComplete"));
            if(complete){checkpoint.put(partition+"Assessment",assessment);checkpoint.remove(cursorKey);checkpoint.remove(cursorPin);checkpoint.remove(workKey);}
            else{
                long minimum=assessment.optLong("minimumNextWork",0);String digest=assessment.getString("assessmentCursorSha256");
                if(minimum<1||digest.length()!=64||assessment.optLong("assessmentTokensProcessedThisGrant",0)<=0&&minimum<=work)throw new SecurityException("Frozen assessment cursor did not make progress or establish the next actual operation extent.");
                checkpoint.put(cursorKey,assessment.getJSONObject("assessmentCursor")).put(cursorPin,digest).put(workKey,minimum);
            }
            envelope.put("nativeComputation",new JSONObject().put("checkpoint",checkpoint));execution.checkpointCompletedQuantum(envelope);execution.yieldNativeQuantum();return new JSONObject().put("objectiveComplete",false).put("continuationInTaskCheckpoint",true).put("state",partition+(complete?"-assessment-complete":"-assessment-checkpointed")).put("candidateActivated",false);
        }
        if(predecessor!=null&&!checkpoint.has("architectureDecision")){
            for(String partition:List.of("selection","heldout")){
                String key="predecessor"+partition;if(checkpoint.has(key+"Assessment"))continue;
                JSONObject prior=currentPredecessor(tasks,scope,true),query=new JSONObject().put("rows",corpus.getJSONArray(partition)).put("checkpointPacked",prior.getString("checkpointPacked")).put("checkpointSha256",prior.getString("checkpointSha256"));
                if(checkpoint.has(key+"Cursor"))query.put("assessmentCursor",checkpoint.getJSONObject(key+"Cursor")).put("assessmentCursorSha256",checkpoint.getString(key+"CursorSha256"));
                long work=Math.max(adaptiveQuantum(prior.getJSONObject("configuration"),false),checkpoint.optLong(key+"MinimumNextWork",0));
                JSONObject assessment=call(kernel,request,query,"assess",memory,work);
                if(assessment.optBoolean("weightsUpdated",true)||assessment.optBoolean("candidateActivated",true))throw new SecurityException("Predecessor changed during comparative assessment.");
                verifySources(app,store,request);currentPredecessor(tasks,scope,false);
                if(assessment.optBoolean("assessmentComplete")){checkpoint.put(key+"Assessment",assessment);checkpoint.remove(key+"Cursor");checkpoint.remove(key+"CursorSha256");checkpoint.remove(key+"MinimumNextWork");}
                else{long minimum=assessment.optLong("minimumNextWork",0);String digest=assessment.getString("assessmentCursorSha256");if(minimum<1||digest.length()!=64||assessment.optLong("assessmentTokensProcessedThisGrant",0)<=0&&minimum<=work)throw new SecurityException("Comparative assessment made no progress.");checkpoint.put(key+"Cursor",assessment.getJSONObject(key+"Cursor")).put(key+"CursorSha256",digest).put(key+"MinimumNextWork",minimum);}
                envelope.put("nativeComputation",new JSONObject().put("checkpoint",checkpoint));execution.checkpointCompletedQuantum(envelope);execution.yieldNativeQuantum();
                return new JSONObject().put("objectiveComplete",false).put("continuationInTaskCheckpoint",true).put("state",key+"-comparative-assessment").put("candidateActivated",false);
            }
            boolean qualified=true,improved=false,sameFresh=true;JSONArray comparisons=new JSONArray();
            for(String partition:List.of("selection","heldout")){
                JSONObject base=checkpoint.getJSONObject("predecessor"+partition+"Assessment"),challenger=checkpoint.getJSONObject(partition+"Assessment");
                boolean samePartition=base.optBoolean("assessmentComplete")&&challenger.optBoolean("assessmentComplete")&&
                    base.getString("evaluationSourceDigest").equals(challenger.getString("evaluationSourceDigest"))&&base.optLong("tokens",-1)==challenger.optLong("tokens",-2)&&base.optLong("contextualTargetTokens",-1)==challenger.optLong("contextualTargetTokens",-2);
                sameFresh&=samePartition;boolean noRegression=noPrecisionRegression(base,challenger);qualified&=noRegression;
                boolean improvement=challenger.optDouble("nextTokenAccuracy")>base.optDouble("nextTokenAccuracy")||challenger.optDouble("meanCrossEntropy")+0.005<base.optDouble("meanCrossEntropy")||challenger.optDouble("contextualCrossEntropyGain")>base.optDouble("contextualCrossEntropyGain")+0.005;
                improved|=improvement;
                comparisons.put(new JSONObject().put("partition",partition).put("sameFreshSourceAndTokenScope",samePartition).put("predecessorAssessmentPin",ControlCognitiveTasks.requestSha256(base)).put("challengerAssessmentPin",ControlCognitiveTasks.requestSha256(challenger)).put("predecessorNextTokenAccuracy",base.opt("nextTokenAccuracy")).put("challengerNextTokenAccuracy",challenger.opt("nextTokenAccuracy")).put("predecessorMeanCrossEntropy",base.opt("meanCrossEntropy")).put("challengerMeanCrossEntropy",challenger.opt("meanCrossEntropy")).put("noNumericalRegression",noRegression).put("actualMeasuredImprovement",improvement));
            }
            boolean selected=qualified&&improved;JSONObject decision=new JSONObject().put("state",selected?"native-architecture-candidate-selected":"predecessor-retained-architecture-unqualified").put("selectedCheckpointSha256",selected?checkpoint.getString("checkpointSha256"):predecessor.getString("checkpointSha256"))
                .put("challengerCheckpointSha256",checkpoint.getString("checkpointSha256")).put("exactPriorArchitectureWork",predecessor).put("sameFreshSourceComparisonsEstablished",sameFresh).put("allNumericalNonRegressionCriteriaPassed",qualified).put("originalComparisonReceipts",comparisons).put("recoverablePredecessorCount",selected?1:0).put("candidateActivated",false);
            checkpoint.put("architectureDecision",decision);if(!selected)checkpoint.remove("checkpointPacked");
            checkpoint.put("precisionDecision",new JSONObject().put("state","architecture-trial-retains-only-one-predecessor").put("selectedFormat","ASTSEQ01-f32").put("selectedCheckpointSha256",decision.getString("selectedCheckpointSha256")));
            envelope.put("nativeComputation",new JSONObject().put("checkpoint",checkpoint));execution.checkpointCompletedQuantum(envelope);execution.yieldNativeQuantum();
            return new JSONObject().put("objectiveComplete",false).put("continuationInTaskCheckpoint",true).put("state","architecture-competition-settled").put("candidateActivated",false);
        }
        if(predecessor!=null&&"predecessor-retained-architecture-unqualified".equals(checkpoint.getJSONObject("architectureDecision").optString("state"))){
            verifySources(app,store,request);currentPredecessor(tasks,scope,false);return new JSONObject().put("objectiveComplete",true).put("state","native-architecture-study-predecessor-retained").put("architectureDecision",checkpoint.getJSONObject("architectureDecision")).put("sourceDependencies",request.getJSONArray("sourceDependencies")).put("candidateRetainedInPrivateWorkCheckpoint",false).put("candidateActivated",false).put("generalLanguageQualified",false);
        }
        JSONObject precision=precisionTrial(app,store,request,execution,kernel,scope,corpus,envelope,checkpoint,memory);if(precision!=null)return precision;
        verifySources(app,store,request);return new JSONObject().put("architectureDecision",checkpoint.optJSONObject("architectureDecision")).put("precisionDecision",checkpoint.getJSONObject("precisionDecision")).put("objectiveComplete",true).put("state","native-candidate-study-complete").put("checkpointSha256",checkpoint.getString("checkpointSha256")).put("candidateRetainedInPrivateWorkCheckpoint",true).put("inputAndStateConditionedGatedMemory",scope.getJSONObject("configuration").optBoolean("gated_memory",false)).put("exactFactorizedVocabularyDistribution",scope.getJSONObject("configuration").optBoolean("factored_output",false)).put("parameterCount",checkpoint.getLong("parameterCount")).put("trainedTokens",checkpoint.getLong("trainedTokens")).put("evaluatedTargetTokens",checkpoint.optLong("evaluatedTargetTokens",checkpoint.getLong("trainedTokens"))).put("confidentTargetsWithoutGradient",checkpoint.optLong("confidentTargetsWithoutGradient")).put("zeroGradientReverseStepsSkipped",checkpoint.optLong("zeroGradientReverseStepsSkipped")).put("numericalTokenSelectionNotGeneralCapabilityQualification",true).put("selectionAssessment",checkpoint.getJSONObject("selectionAssessment")).put("heldoutAssessment",checkpoint.getJSONObject("heldoutAssessment")).put("selectionEmpiricalReferenceComparison",checkpoint.optJSONObject("selectionEmpiricalReferenceComparison")).put("heldoutEmpiricalReferenceComparison",checkpoint.optJSONObject("heldoutEmpiricalReferenceComparison")).put("sourceDependencies",request.getJSONArray("sourceDependencies")).put("candidateActivated",false).put("generalLanguageQualified",false);
    }
}
