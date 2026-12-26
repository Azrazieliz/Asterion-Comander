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
    static long parameterCount(JSONObject cfg)throws Exception{
        long d=cfg.getLong("width"),depth=cfg.getLong("depth"),vocab=cfg.getLong("vocabulary"),heads=cfg.getLong("attention_heads"),ctx=cfg.getLong("context");
        if(d<8||d>2048||depth<1||depth>24||vocab<258||vocab>65536||heads<0||heads>64||heads>0&&d%heads!=0||ctx<2||ctx>4096)throw new IllegalArgumentException("Invalid native sequence dimensions.");
        return vocab*d+depth*(2*d*d+d)+vocab+(heads>0?4*d*d:0);
    }
    static long reservation(JSONObject cfg,long sourceBytes)throws Exception{
        long d=cfg.getLong("width"),ctx=cfg.getLong("context"),depth=cfg.getLong("depth"),heads=cfg.getLong("attention_heads");
        long params=parameterCount(cfg);long contextual=ctx*depth*d*32L+ctx*d*128L+ctx*ctx*heads*16L;
        // Four native memory shares include training state, private checkpoint
        // transport and temporary host JSON, rather than counting weights only.
        return Math.max(128*MIB,Math.addExact(Math.addExact(params*64L,sourceBytes*64L),contextual));
    }
    static JSONObject recommendedConfiguration(Context app)throws Exception{
        long available=physicalModelBudget(app,true);JSONObject best=null;double score=-1;
        for(int d:new int[]{32,64,96,128,192,256,384,512,768,1024,1536,2048})for(int depth:new int[]{2,4,6,8,12,16,24})for(int context:new int[]{64,128,256,512,1024,2048,4096})for(int vocab:new int[]{1024,2048,4096,8192,16384,32768,65536}){
            int heads=Math.max(1,d/32);if(d%heads!=0)heads=4;if(d%heads!=0||heads>64)continue;
            JSONObject c=new JSONObject().put("width",d).put("depth",depth).put("attention_heads",heads).put("context",context).put("vocabulary",vocab);
            long required=reservation(c,512L<<10);if(required>available)continue;
            // Do not rank huge output lexicons above actual contextual capacity.
            double merit=Math.log1p(d)*Math.log1p(depth)*Math.log1p(context)*Math.log1p(vocab);
            if(merit>score){best=c;score=merit;}
        }
        if(best==null)best=new JSONObject().put("width",64).put("depth",2).put("attention_heads",4).put("context",64).put("vocabulary",1024);
        return new JSONObject().put("configuration",best).put("parameterCountAtVocabularyLimit",parameterCount(best)).put("estimatedReservationBytes",reservation(best,512L<<10)).put("currentlyAvailablePlanningBudgetBytes",available).put("fitsCurrentlyEstimatedBudget",reservation(best,512L<<10)<=available).put("runtimeThroughputQualified",false);
    }
    private static long adaptiveQuantum(JSONObject cfg,boolean fit)throws Exception{
        long d=cfg.getLong("width"),depth=cfg.getLong("depth"),vocab=cfg.getLong("vocabulary"),heads=cfg.getLong("attention_heads");
        long perToken=(vocab*d+2*depth*d*d+(heads>0?8*d*d+2*d:0))*(fit?4:1);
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
    static JSONObject request(Context app,ControlCognitiveStore store,String project,String language,List<String> fit,List<String> selection,List<String> heldout,JSONObject configuration)throws Exception{
        if(project.isBlank()||language.isBlank()||fit.isEmpty()||selection.isEmpty()||heldout.isEmpty())throw new IllegalArgumentException("Select separate fitting, selection and held-out sources.");
        int width=configuration.getInt("width"),depth=configuration.getInt("depth"),heads=configuration.getInt("attention_heads"),context=configuration.getInt("context"),vocabulary=configuration.getInt("vocabulary");if(width<8||width>2048||depth<1||depth>24||heads<0||heads>64||(heads>0&&width%heads!=0)||context<2||context>4096||vocabulary<258||vocabulary>65536)throw new IllegalArgumentException("Sequence dimensions or attention-head division are outside the supported native range.");
        long sourceLimit=Math.max(0,(physicalModelBudget(app,false)-reservation(configuration,0))/64L);
        if(sourceLimit<4096)throw new IllegalArgumentException("This configuration does not leave enough physical local memory for original sources. Reduce dimensions or use a larger authorized worker.");
        JSONArray refs=new JSONArray(),dependencies=new JSONArray();Set<String> groups=new HashSet<>(),ids=new HashSet<>();long bytes=0,eval=0;
        List<List<String>> partitions=List.of(fit,selection,heldout);String[] names={"train","selection","heldout"};
        for(int p=0;p<3;p++)for(String id:partitions.get(p)){JSONObject source=store.sourceSnapshot(id);if(source==null||!project.equals(source.opt("project"))||!ids.add(id)||!groups.add(group(source)))throw new SecurityException("Use one original source per source group and keep groups disjoint.");
            JSONObject row=original(app,source,language,names[p],sourceLimit);long size=row.toString().getBytes(StandardCharsets.UTF_8).length;bytes+=size;if(p>0)eval+=size;if(bytes>sourceLimit)throw new IllegalArgumentException("Selected original corpus and the requested model exceed available physical local memory.");
            refs.put(new JSONObject().put("id",id).put("revision",source.optString("revision")).put("sha256",source.getString("sha256")).put("sourceGroup",group(source)).put("partition",names[p]).put("language",language).put("originalDigest",hash(row.toString())).put("originalBytes",size));dependencies.put(id);}
        JSONObject scope=new JSONObject().put("project",project).put("references",refs).put("configuration",configuration).put("sourceBytes",bytes).put("originalSourceBudgetBytes",sourceLimit).put("originalEvaluationBytes",eval).put("sourceDependencies",dependencies).put("epochs",1).put("learningRate",0.01).put("activationAuthorized",false);
        return new JSONObject().put("operation",OP).put("project",project).put("ownerSequenceAdmission",true).put("sequenceScope",scope).put("sequenceScopeDigest",hash(scope.toString())).put("sourceDependencies",dependencies);
    }
    static JSONArray hydrate(Context app,ControlCognitiveStore store,JSONObject request)throws Exception{
        JSONObject scope=request.getJSONObject("sequenceScope");if(!Boolean.TRUE.equals(request.opt("ownerSequenceAdmission"))||!Boolean.FALSE.equals(scope.opt("activationAuthorized"))||!hash(scope.toString()).equals(request.optString("sequenceScopeDigest")))throw new SecurityException("Exact owner sequence admission required.");
        JSONArray refs=scope.getJSONArray("references"),rows=new JSONArray();Set<String> groups=new HashSet<>();long bytes=0;long sourceLimit=scope.optLong("originalSourceBudgetBytes",1L<<20);
        for(int i=0;i<refs.length();i++){JSONObject ref=refs.getJSONObject(i),source=store.sourceSnapshot(ref.getString("id"));if(source==null||!scope.getString("project").equals(source.opt("project"))||!ref.getString("revision").equals(source.optString("revision"))||!ref.getString("sha256").equals(source.opt("sha256"))||!ref.getString("sourceGroup").equals(group(source))||!groups.add(group(source)))throw new SecurityException("Selected local source revoked or changed.");
            JSONObject row=original(app,source,ref.getString("language"),ref.getString("partition"),sourceLimit);long size=row.toString().getBytes(StandardCharsets.UTF_8).length;if(size!=ref.getLong("originalBytes")||!hash(row.toString()).equals(ref.getString("originalDigest")))throw new SecurityException("Selected conversation or document changed since approval.");bytes+=size;rows.put(row);}
        if(bytes!=scope.getLong("sourceBytes")||bytes>sourceLimit)throw new SecurityException("Selected source extent changed.");return rows;
    }
    private static JSONObject call(ControlNativeCognition.Kernel kernel,JSONObject request,JSONObject body,String operation,long memory,long work)throws Exception{
        body.put("operation",PREFIX+operation).put("requestId",request.getString("requestId")).put("grant",new JSONObject().put("memoryBytes",memory).put("work",work));JSONObject result=kernel.call(body);if(Boolean.FALSE.equals(result.opt("ok"))||result.has("error"))throw new IllegalStateException("Native sequence "+operation+" did not complete: "+result.optString("error",result.optString("message","resource or source issue")));return result;
    }
    static JSONObject run(Context app,ControlCognitiveStore store,JSONObject request,ControlCognitiveTasks.Execution execution,ControlNativeCognition.Kernel kernel)throws Exception{
        long memory=request.optLong("memory_bytes",128L<<20)/4;if(memory<16L<<20)throw new IllegalStateException("Insufficient admitted native memory for sequence Work.");
        JSONArray sources=hydrate(app,store,request);JSONObject scope=request.getJSONObject("sequenceScope"),envelope=execution.checkpoint(),nativeWork=envelope.optJSONObject("nativeComputation");JSONObject checkpoint=nativeWork==null?new JSONObject():nativeWork.getJSONObject("checkpoint");
        JSONObject corpus=call(kernel,request,new JSONObject().put("sources",sources),"corpus",memory,Math.max(64_000_000L,Math.multiplyExact(scope.getLong("sourceBytes"),128L)));if(!Boolean.TRUE.equals(corpus.opt("sourceGroupDisjoint"))||!Boolean.TRUE.equals(corpus.opt("independentPartitionsPresent")))throw new IllegalStateException("Selected original sources did not produce three independent partitions.");
        String corpusPin=ControlCognitiveTasks.requestSha256(new JSONObject().put("train",corpus.getJSONArray("train")).put("selection",corpus.getJSONArray("selection")).put("heldout",corpus.getJSONArray("heldout")));
        if(checkpoint.has("corpusPin")&&!corpusPin.equals(checkpoint.opt("corpusPin")))throw new SecurityException("Exact selected corpus changed.");
        if(!checkpoint.optBoolean("fitComplete")){
            JSONObject fit=new JSONObject().put("rows",corpus.getJSONArray("train")).put("config",scope.getJSONObject("configuration")).put("epochs",scope.getLong("epochs")).put("learningRate",scope.getDouble("learningRate")).put("checkpointFormat","packed-f32");
            if(checkpoint.has("checkpointPacked"))fit.put("checkpointPacked",checkpoint.getString("checkpointPacked")).put("checkpointSha256",checkpoint.getString("checkpointSha256"));
            JSONObject result=call(kernel,request,fit,"fit",memory,adaptiveQuantum(scope.getJSONObject("configuration"),true));if(!Boolean.FALSE.equals(result.opt("candidateActivated"))||result.optLong("consumedTokensThisRun")<=0)throw new SecurityException("Native fit lacks actual progress or attempted activation.");
            hydrate(app,store,request);checkpoint.put("corpusPin",corpusPin).put("checkpointPacked",result.getString("checkpointPacked")).put("checkpointSha256",result.getString("checkpointSha256")).put("parameterCount",result.getLong("parameterCount")).put("fitComplete",!result.optBoolean("trainingInterruptedByWorkGrant")).put("trainedTokens",checkpoint.optLong("trainedTokens")+result.optLong("trainedTokensThisRun"));
            envelope.put("nativeComputation",new JSONObject().put("checkpoint",checkpoint));execution.checkpointCompletedQuantum(envelope);execution.yieldNativeQuantum();return new JSONObject().put("objectiveComplete",false).put("continuationInTaskCheckpoint",true).put("state",checkpoint.optBoolean("fitComplete")?"fit-complete-awaiting-evaluation":"fit-checkpointed").put("trainedTokens",checkpoint.getLong("trainedTokens")).put("parameterCount",checkpoint.getLong("parameterCount")).put("candidateActivated",false);
        }
        for(String partition:List.of("selection","heldout"))if(!checkpoint.has(partition+"Assessment")){
            String cursorKey=partition+"Cursor",cursorPin=partition+"CursorSha256",workKey=partition+"MinimumNextWork";JSONObject query=new JSONObject().put("rows",corpus.getJSONArray(partition)).put("checkpointPacked",checkpoint.getString("checkpointPacked")).put("checkpointSha256",checkpoint.getString("checkpointSha256"));
            if(checkpoint.has(cursorKey))query.put("assessmentCursor",checkpoint.getJSONObject(cursorKey)).put("assessmentCursorSha256",checkpoint.getString(cursorPin));
            long work=Math.max(adaptiveQuantum(scope.getJSONObject("configuration"),false),checkpoint.optLong(workKey,0));
            JSONObject assessment=call(kernel,request,query,"assess",memory,work);
            if(!Boolean.FALSE.equals(assessment.opt("weightsUpdated"))||!Boolean.FALSE.equals(assessment.opt("candidateActivated")))throw new SecurityException("Frozen candidate assessment changed weights or activation.");
            hydrate(app,store,request);boolean complete=Boolean.TRUE.equals(assessment.opt("assessmentComplete"));
            if(complete){checkpoint.put(partition+"Assessment",assessment);checkpoint.remove(cursorKey);checkpoint.remove(cursorPin);checkpoint.remove(workKey);}
            else{
                long minimum=assessment.optLong("minimumNextWork",0);String digest=assessment.getString("assessmentCursorSha256");
                if(minimum<1||digest.length()!=64||assessment.optLong("assessmentTokensProcessedThisGrant",0)<=0&&minimum<=work)throw new SecurityException("Frozen assessment cursor did not make progress or establish the next actual operation extent.");
                checkpoint.put(cursorKey,assessment.getJSONObject("assessmentCursor")).put(cursorPin,digest).put(workKey,minimum);
            }
            envelope.put("nativeComputation",new JSONObject().put("checkpoint",checkpoint));execution.checkpointCompletedQuantum(envelope);execution.yieldNativeQuantum();return new JSONObject().put("objectiveComplete",false).put("continuationInTaskCheckpoint",true).put("state",partition+(complete?"-assessment-complete":"-assessment-checkpointed")).put("candidateActivated",false);
        }
        hydrate(app,store,request);return new JSONObject().put("objectiveComplete",true).put("state","native-candidate-study-complete").put("checkpointSha256",checkpoint.getString("checkpointSha256")).put("candidateRetainedInPrivateWorkCheckpoint",true).put("parameterCount",checkpoint.getLong("parameterCount")).put("trainedTokens",checkpoint.getLong("trainedTokens")).put("selectionAssessment",checkpoint.getJSONObject("selectionAssessment")).put("heldoutAssessment",checkpoint.getJSONObject("heldoutAssessment")).put("sourceDependencies",request.getJSONArray("sourceDependencies")).put("candidateActivated",false).put("generalLanguageQualified",false);
    }
}
