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
    private static long managedModelBudget(){
        Runtime runtime=Runtime.getRuntime();
        return Math.max(0,runtime.maxMemory()-(runtime.totalMemory()-runtime.freeMemory()));
    }
    private static long physicalModelBudget(Context app,boolean useAvailable){
        try{
            android.app.ActivityManager manager=app.getSystemService(android.app.ActivityManager.class);android.app.ActivityManager.MemoryInfo memory=new android.app.ActivityManager.MemoryInfo();
            if(manager!=null){manager.getMemoryInfo(memory);return Math.max(0,(useAvailable?memory.availMem:memory.totalMem)-memory.threshold);}
        }catch(RuntimeException unavailable){}
        return managedModelBudget();
    }
    private static long mul(long a,long b){return Math.multiplyExact(a,b);}
    private static long add(long... values){long out=0;for(long v:values)out=Math.addExact(out,v);return out;}
    private static long outputGroupWidth(long vocab){long width=Math.max(1L,(long)Math.sqrt(vocab));return width*width<vocab?width+1:width;}
    private static long outputGroupCount(long vocab){long width=outputGroupWidth(vocab);return vocab/width+(vocab%width==0?0:1);}
    private static long outputGroupWidth(JSONObject cfg,long vocab)throws Exception{long retained=cfg.optLong("factored_group_width",0);if(retained==0)return outputGroupWidth(vocab);if(!cfg.optBoolean("factored_output",false)||retained<1||retained>outputGroupWidth(vocab))throw new IllegalArgumentException("Invalid retained native output group width.");return retained;}
    private static long outputGroupCount(JSONObject cfg,long vocab)throws Exception{long width=outputGroupWidth(cfg,vocab);return vocab/width+(vocab%width==0?0:1);}
    private static long gradientExtent(JSONObject cfg,long params,long vocab,long width,long steps)throws Exception{
        long dense=mul(params,4);if(!cfg.optBoolean("factored_output",false))return dense;
        long body=params-mul(vocab,width)-vocab,touched=Math.min(vocab,timesSat(steps,add(outputGroupWidth(vocab),1)));
        return Math.min(dense,add(mul(body,4),mul(touched,add(mul(width,4),192))));
    }
    private static boolean transformer(JSONObject cfg){return "owned-causal-transformer".equals(cfg.optString("nativeArchitectureKind"));}
    private static long consolidationTargets(JSONObject cfg)throws Exception{Object raw=cfg.opt("original_consolidation_targets");if(raw==null||raw==JSONObject.NULL)return 0;if(!(raw instanceof Number))throw new IllegalArgumentException("Invalid original numerical consolidation extent.");long n=((Number)raw).longValue();if(n<0||((Number)raw).doubleValue()!=n)throw new IllegalArgumentException("Invalid original numerical consolidation extent.");return n;}
    private static double consolidationRate(JSONObject cfg)throws Exception{Object raw=cfg.opt("original_consolidation_rate_scale");if(raw==null||raw==JSONObject.NULL)return 0.25;if(!(raw instanceof Number))throw new IllegalArgumentException("Invalid original numerical consolidation learning rate.");double n=((Number)raw).doubleValue();if(!Double.isFinite(n)||n<=0||n>1)throw new IllegalArgumentException("Invalid original numerical consolidation learning rate.");return n;}
    private static double contextAlignmentWeight(JSONObject cfg)throws Exception{Object raw=cfg.opt("context_alignment_weight");if(raw==null||raw==JSONObject.NULL)return 0; if(!(raw instanceof Number))throw new IllegalArgumentException("Invalid native original context alignment weight.");double value=((Number)raw).doubleValue();if(!Double.isFinite(value)||value<0||!Float.isFinite((float)value))throw new IllegalArgumentException("Invalid native original context alignment weight.");return value;}
    private static double independentLearnedLanguageWeight(JSONObject cfg)throws Exception{Object raw=cfg.opt("independent_learned_language_weight");if(raw==null||raw==JSONObject.NULL)return 0;if(!(raw instanceof Number))throw new IllegalArgumentException("Invalid independent learned language acquisition weight.");double value=((Number)raw).doubleValue();if(!Double.isFinite(value)||value<0||value>1)throw new IllegalArgumentException("Invalid independent learned language acquisition weight.");return value;}
    static long parameterCount(JSONObject cfg)throws Exception{
        long d=cfg.getLong("width"),depth=cfg.getLong("depth"),vocab=cfg.getLong("vocabulary"),heads=cfg.getLong("attention_heads"),ctx=cfg.getLong("context"),roles=cfg.optLong("structural_role_classes",0);
        if(d<8||depth<1||vocab<258||heads<0||heads>d||heads>0&&d%heads!=0||ctx<2||roles<0)throw new IllegalArgumentException("Invalid native sequence dimensions.");
        long square=mul(d,d);if(transformer(cfg)){contextAlignmentWeight(cfg);independentLearnedLanguageWeight(cfg);consolidationTargets(cfg);consolidationRate(cfg);if(cfg.has("adaptive_original_batch_span")&&!(cfg.opt("adaptive_original_batch_span") instanceof Boolean))throw new IllegalArgumentException("Invalid native original supervised batch span configuration.");if(cfg.has("balanced_original_source_order")&&!(cfg.opt("balanced_original_source_order") instanceof Boolean))throw new IllegalArgumentException("Invalid native original source order configuration.");if(cfg.has("exact_retained_context_training")&&!(cfg.opt("exact_retained_context_training") instanceof Boolean))throw new IllegalArgumentException("Invalid native retained context training configuration.");if(cfg.has("hierarchical_output")&&!(cfg.opt("hierarchical_output") instanceof Boolean))throw new IllegalArgumentException("Invalid native hierarchical output configuration.");if(cfg.has("adaptive_source_prior")&&!(cfg.opt("adaptive_source_prior") instanceof Boolean))throw new IllegalArgumentException("Invalid native adaptive source prior configuration.");long ff=cfg.getLong("feed_forward"),batch=cfg.getLong("batch_target_tokens");if(heads<1||d/heads<2||ff<d||batch<1||roles!=0)throw new IllegalArgumentException("Invalid native transformer architecture.");return add(mul(vocab,d),mul(depth,add(mul(4,square),mul(mul(2,d),ff))),vocab,cfg.optBoolean("adaptive_source_prior",false)?add(d,1):0,cfg.optBoolean("hierarchical_output",false)?mul(outputGroupCount(vocab),add(d,1)):0);}
        long layer=add(mul(2,square),d,cfg.optBoolean("gated_memory",false)?mul(3,d):0);
        return add(mul(vocab,d),mul(depth,layer),vocab,heads>0?mul(4,square):0,cfg.optBoolean("factored_output",false)?mul(outputGroupCount(cfg,vocab),add(d,1)):0,mul(roles,add(d,1)));
    }
    // Account separately for the actual native model, source rows, detached
    // original attention prefix/current window, optimizer, and the peak
    // authenticated packed transport. No fixed parameter or context ceiling.
    static long nativeReservation(JSONObject cfg,long sourceBytes)throws Exception{
        if(sourceBytes<0)throw new IllegalArgumentException("Invalid source extent.");
        long d=cfg.getLong("width"),ctx=cfg.getLong("context"),depth=cfg.getLong("depth"),heads=cfg.getLong("attention_heads"),vocab=cfg.getLong("vocabulary"),roles=cfg.optLong("structural_role_classes",0),params=parameterCount(cfg);
        if(transformer(cfg)){long ff=cfg.getLong("feed_forward");long steps=cfg.optBoolean("exact_retained_context_training",false)||consolidationTargets(cfg)>0?add(mul(depth,ctx-1),1,cfg.optBoolean("adaptive_original_batch_span",false)?cfg.getLong("batch_target_tokens"):Math.max(1,ctx/2)):ctx;long activations=mul(4,mul(depth,add(mul(steps,add(mul(d,16),mul(ff,4))),mul(mul(steps,ctx),heads))));long source=mul(sourceBytes,6),packed=add(mul(params,16),mul(sourceBytes,4),mul(vocab,160),4*MIB);return Math.max(32*MIB,add(mul(params,contextAlignmentWeight(cfg)>0?32:16),mul(activations,contextAlignmentWeight(cfg)>0?4:1),mul(packed,2),source,mul(sourceBytes,48),8*MIB));}
        long cache=add(mul(mul(add(ctx,1),depth),add(mul(d,8),48)),mul(ctx,add(mul(d,16),96)),cfg.optBoolean("gated_memory",false)?mul(mul(ctx,depth),add(mul(d,8),96)):0,cfg.optBoolean("normalized_recurrent",false)?mul(mul(ctx,depth),add(mul(d,4),96)):0,heads>0?add(mul(mul(ctx,2),add(mul(d,24),mul(heads,8),192)),mul(mul(ctx,d),8),mul(d,64)):0);
        long optimizer=cfg.optBoolean("adaptive_optimizer",false)?mul((params/256+(params%256==0?0:1)),112):0;
        long sourceResident=add(mul(sourceBytes,4),2*MIB),metadata=add(mul(vocab,160),mul(roles,256),mul(sourceBytes,3),mul(add(mul(ctx,d),mul(depth,d)),20),optimizer,2*MIB);
        long binary=add(mul(params,4),metadata,64),transport=add(mul(binary/3,4),binary%3==0?0:4);
        long fit=add(mul(params,8),gradientExtent(cfg,params,vocab,d,ctx),cache,mul(vocab,24),mul(roles,180),optimizer,sourceResident,transport);
        long pack=add(mul(params,4),mul(transport,2),sourceResident,optimizer,metadata);
        long reference=add(mul(params,4),transport,mul(sourceBytes,48),metadata);
        return Math.max(32*MIB,add(Math.max(Math.max(fit,pack),reference),8*MIB));
    }
    // The JNI boundary and durable encrypted checkpoint are presently managed
    // allocations, unlike native model weights. Account for the actual packed
    // shape instead of multiplying the Java heap limit to invent native capacity.
    private static long managedReservation(JSONObject cfg,long sourceBytes)throws Exception{
        long params=parameterCount(cfg),d=cfg.getLong("width"),ctx=cfg.getLong("context"),depth=cfg.getLong("depth"),
            vocab=cfg.getLong("vocabulary"),roles=cfg.optLong("structural_role_classes",0);
        if(transformer(cfg)){long packed=add(mul(params,16),mul(sourceBytes,4),mul(vocab,160),4*MIB);return Math.max(32*MIB,add(mul(packed,4),mul(sourceBytes,12),8*MIB));}
        long optimizer=cfg.optBoolean("adaptive_optimizer",false)?mul(params/256+(params%256==0?0:1),112):0;
        long metadata=add(mul(vocab,160),mul(roles,256),mul(sourceBytes,3),mul(add(mul(ctx,d),mul(depth,d)),20),optimizer,2*MIB);
        long packed=add(mul(params,4),metadata,64),encoded=add(mul(packed/3,4),packed%3==0?0:4);
        // Current and returned checkpoint strings, encrypted serialization and
        // hydrated source JSON can coexist at the transition.
        return add(mul(encoded,6),mul(packed,2),mul(sourceBytes,12),16*MIB);
    }
    static long reservation(JSONObject cfg,long sourceBytes)throws Exception{
        return add(nativeReservation(cfg,sourceBytes),managedReservation(cfg,sourceBytes));
    }
    private static boolean fits(JSONObject cfg,long sourceBytes,long physical,long managed){
        try{return reservation(cfg,sourceBytes)<=physical&&managedReservation(cfg,sourceBytes)<=managed;}
        catch(ArithmeticException overflow){return false;}catch(Exception invalid){return false;}
    }
    private static JSONObject configuration(long width,long depth,long context,long vocab)throws Exception{
        long heads=Math.max(1,width/32);
        while(width%heads!=0)heads--;
        return new JSONObject().put("width",width).put("depth",depth).put("attention_heads",heads).put("context",context).put("vocabulary",vocab).put("gated_memory",true).put("normalized_recurrent",true).put("factored_output",true).put("adaptive_optimizer",true);
    }
    // A recommendation is provisional, not a qualified numerical capability.
    // Grow one axis at a time until real memory or the available teaching
    // material makes further growth unjustified; do not reward empty slots.
    private static double planningMerit(JSONObject cfg,long fitBytes,long maxSourceContextBytes)throws Exception{
        double parameters=parameterCount(cfg),estimatedTargets=Math.max(1,fitBytes/3.0);
        double supported=estimatedTargets/(parameters+estimatedTargets);
        return (Math.log1p(cfg.getLong("width"))+Math.log1p(cfg.getLong("depth"))+
            Math.log1p(Math.min(cfg.getLong("context"),Math.max(2,maxSourceContextBytes/3)))+Math.log1p(cfg.getLong("vocabulary")))*supported;
    }
    static JSONObject recommendedConfiguration(Context app)throws Exception{return recommendedConfiguration(app,512L<<10,512L<<10,8192,true);}
    static JSONObject recommendedConfiguration(Context app,ControlCognitiveStore store,String project,List<String> fit,List<String> selection,List<String> heldout)throws Exception{
        long raw=0,expanded=0,targets=0,context=0;
        Set<String> groups=new HashSet<>();List<List<String>> partitions=List.of(fit,selection,heldout);
        for(int p=0;p<partitions.size();p++)for(String id:partitions.get(p)){
            JSONObject source=store.sourceSnapshot(id);if(source==null||!project.equals(source.opt("project"))||!groups.add(group(source)))throw new SecurityException("Original selected source groups changed.");
            JSONObject row=original(app,source,"und",p==0?"train":p==1?"selection":"heldout",Math.max(1,managedModelBudget()/4),true);
            raw=add(raw,row.toString().getBytes(StandardCharsets.UTF_8).length);expanded=add(expanded,normalizedCorpusUpperBound(row));
            if(p==0&&"document".equals(row.optString("kind"))){long bytes=row.getString("text").getBytes(StandardCharsets.UTF_8).length;targets=add(targets,bytes);context=Math.max(context,Math.min(bytes,8192));}
            else if(p==0){JSONArray turns=row.getJSONArray("turns");long history=0;for(int i=0;i<turns.length();i++){JSONObject turn=turns.getJSONObject(i);long bytes=turn.getString("text").getBytes(StandardCharsets.UTF_8).length;
                if("user".equals(turn.optString("role"))){targets=add(targets,bytes);context=Math.max(context,add(history,bytes));}history=bytes+64>16384?0:Math.min(16384L,add(history,bytes+64));}}
        }
        return recommendedConfiguration(app,Math.max(raw,expanded),targets,context,false);
    }
    private static JSONObject recommendedConfiguration(Context app,long provisional,long fitTargets,long sourceContext,boolean provisionalExtent)throws Exception{
        long physical=physicalModelBudget(app,true),managed=managedModelBudget();
        JSONObject best=configuration(32,1,32,258);
        double score=planningMerit(best,fitTargets,sourceContext);
        if(fits(best,provisional,physical,managed))for(;;){
            long[] shape={best.getLong("width"),best.getLong("depth"),best.getLong("context"),best.getLong("vocabulary")};
            JSONObject next=null;double nextScore=score;
            for(int axis=0;axis<shape.length;axis++){
                long[] candidate=shape.clone();
                long value=candidate[axis];
                candidate[axis]=axis==0?add(value,Math.max(8,value/2/8*8)):axis==1?add(value,Math.max(1,value/2)):add(value,Math.max(1,value/2));
                if(candidate[axis]>Integer.MAX_VALUE)continue;
                JSONObject proposed=configuration(candidate[0],candidate[1],candidate[2],candidate[3]);
                if(!fits(proposed,provisional,physical,managed))continue;
                double merit=planningMerit(proposed,fitTargets,sourceContext);
                if(merit>nextScore){next=proposed;nextScore=merit;}
            }
            if(next==null)break;best=next;score=nextScore;
        }
        return new JSONObject().put("configuration",best).put("parameterCountAtVocabularyLimit",parameterCount(best)).put("estimatedReservationBytes",reservation(best,provisional)).put("currentlyAvailablePlanningBudgetBytes",physical).put("currentlyAvailableManagedHeapBytes",managed).put("provisionalSourceExtentBytes",provisionalExtent?provisional:0).put("actualSelectedSourceExtentBytes",provisionalExtent?0:provisional).put("actualOriginalFitTargetBytes",provisionalExtent?0:fitTargets).put("actualOriginalContextExtentBytes",provisionalExtent?0:sourceContext).put("numericalCompetencyNotQualifiedByParameterCount",true).put("fitsCurrentlyEstimatedBudget",fits(best,provisional,physical,managed)).put("runtimeThroughputQualified",false).put("inputAndStateConditionedGatedMemory",best.optBoolean("gated_memory",false)).put("exactFactorizedVocabularyDistribution",best.optBoolean("factored_output",false)).put("newArchitectureCapabilityQualified",false);
    }
    private static long adaptiveQuantum(JSONObject cfg,boolean fit)throws Exception{
        long d=cfg.getLong("width"),depth=cfg.getLong("depth"),vocab=cfg.getLong("vocabulary"),heads=cfg.getLong("attention_heads"),ctx=cfg.getLong("context"),roles=cfg.optLong("structural_role_classes",0),params=parameterCount(cfg);
        if(transformer(cfg)){long ff=cfg.getLong("feed_forward"),square=mul(d,d);long core=mul(depth,add(mul(ctx,add(mul(4,square),mul(mul(2,d),ff))),mul(mul(ctx,ctx),d)));long output=mul(mul(ctx,vocab),d);return Math.max(120_000_000L,add(mul(add(core,output),fit?16:4),mul(params,32)));}
        long output=cfg.optBoolean("factored_output",false)?(fit?add(outputGroupCount(cfg,vocab),outputGroupWidth(cfg,vocab)):add(vocab,outputGroupCount(cfg,vocab))):vocab,square=mul(d,d);
        long base=add(mul(output,d),mul(roles,d),mul(mul(2,depth),square),cfg.optBoolean("gated_memory",false)?mul(mul(12,depth),d):0,cfg.optBoolean("normalized_recurrent",false)?mul(mul(12,depth),d):0);
        long perToken=mul(add(base,heads>0?add(mul(8,square),mul(add(mul(4,d),heads),ctx)):0),fit?4:1);
        if(fit&&cfg.optBoolean("factored_output",false))perToken=add(perToken,gradientExtent(cfg,params,vocab,d,1));if(fit&&cfg.optBoolean("adaptive_optimizer",false))perToken=add(perToken,mul(params,18));
        long prefix=fit&&heads>0?mul(add(mul(mul(ctx,square),8),mul(ctx,add(mul(d,4),heads))),4):0;
        return Math.max(120_000_000L,add(mul(perToken,4),prefix));
    }
    private ControlSequenceWork(){}
    static boolean operation(String op){return OP.equals(op);}
    private static String hash(String s)throws Exception{byte[] bytes=MessageDigest.getInstance("SHA-256").digest(s.getBytes(StandardCharsets.UTF_8));StringBuilder out=new StringBuilder(64);for(byte b:bytes)out.append(String.format(java.util.Locale.ROOT,"%02x",b&255));return out.toString();}
    private static String group(JSONObject source){String conversation=source.optString("conversation_id","");return conversation.isEmpty()?"document:"+source.optString("id"):"conversation:"+conversation;}
    private static JSONObject original(Context app,JSONObject source,String language,String partition,long sourceLimit,boolean ownerLanguage)throws Exception{return original(app,source,language,partition,sourceLimit,ownerLanguage,false);}
    private static JSONObject original(Context app,JSONObject source,String language,String partition,long sourceLimit,boolean ownerLanguage,boolean originalAnnotation)throws Exception{return original(app,source,language,partition,sourceLimit,ownerLanguage,originalAnnotation,false);}
    private static JSONObject original(Context app,JSONObject source,String language,String partition,long sourceLimit,boolean ownerLanguage,boolean originalAnnotation,boolean originalCorrectionMetadata)throws Exception{
        String id=source.getString("id"),project=source.getString("project"),group=group(source);
        JSONObject out=new JSONObject().put("sourceId",id).put("sourceGroup",group).put("language",language).put("partition",partition);
        if("conversation".equals(source.opt("kind"))){
            if(originalAnnotation)throw new SecurityException("Conversation is not an admitted original grammatical annotation file.");
            String conversation=source.getString("conversation_id");AssistantConversation chat=ControlAssistantMemory.loadConversation(app,conversation);
            if(chat==null||!project.equals(chat.project))throw new SecurityException("Selected local conversation no longer available.");
            JSONArray turns=new JSONArray();Set<String> included=new HashSet<>();long bytes=0;
            for(AssistantConversation.Message m:chat.messages){if(m.text==null||m.text.isBlank()||Set.of("running","interrupted","failed","cancelled").contains(m.state))continue;
                if(!Set.of("user","assistant").contains(m.role))continue;
                bytes+=m.text.getBytes(StandardCharsets.UTF_8).length;if(bytes>sourceLimit)throw new IllegalArgumentException("Selected conversation exceeds the available local source memory.");
                JSONObject turn=new JSONObject().put("id",m.id).put("role",m.role).put("text",m.text);if(originalCorrectionMetadata&&"user".equals(m.role)){JSONObject identity=AssistantConversation.currentOriginalOwnerSourceIdentity(m.nativeOriginalOwnerSourceIdentity,m.text);if(identity!=null)turn.put("actualOriginalOwnerSourceIdentity",identity);JSONObject observation=AssistantConversation.currentOwnerCorrectionLanguage(m.nativeOriginalOwnerCorrectionLanguage,m.text);if(observation!=null)turn.put("actualOriginalOwnerCorrectionLanguageObservation",observation);}turns.put(turn);included.add(m.id);}
            if(turns.length()<2)throw new IllegalArgumentException("Select a saved conversation containing completed turns.");
            out.put("kind","conversation").put("turns",turns);if(ownerLanguage)out.put("ownerLanguageStructureAuthorized",true);if(originalCorrectionMetadata){JSONArray all=chat.currentExplicitOwnerReplyReviews(),reviews=new JSONArray();for(int i=0;i<all.length();i++){JSONObject row=all.getJSONObject(i);if(included.contains(row.getString("targetTurnId"))&&included.contains(row.getString("reviewTurnId")))reviews.put(row);}if(reviews.length()>0)out.put("turnOutcomes",reviews);}return out;
        }
        if(!"project".equals(source.opt("kind"))||!source.optString("conversation_id","").isEmpty())throw new SecurityException("Only selected local documents and conversations are eligible.");
        String text=source.getString("text");if(!hash(text).equals(source.optString("sha256")))throw new SecurityException("Selected document bytes changed.");
        if(originalAnnotation)return out.put("kind","annotated-conllu").put("text",text).put("originalAnnotationAuthorized",true).put("originalAnnotationSha256",source.getString("sha256"));
        return out.put("kind","document").put("text",text);
    }
    private static long normalizedCorpusUpperBound(JSONObject original)throws Exception{
        if("annotated-conllu".equals(original.getString("kind"))){long bytes=original.getString("text").getBytes(StandardCharsets.UTF_8).length;return Math.addExact(Math.multiplyExact(bytes,8L),Math.multiplyExact(bytes/12+1,256L));}
        if("document".equals(original.getString("kind"))){
            long bytes=original.getString("text").getBytes(StandardCharsets.UTF_8).length;
            // Profile 2 cuts original targets at a source boundary no earlier
            // than one third of the 1024-byte target; reserve previous
            // contiguous prefix plus row storage even on dense punctuation.
            return Math.addExact(bytes,Math.multiplyExact((bytes+319)/320+1,4096L));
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
            if("user".equals(turn.getString("role"))&&original.optBoolean("ownerLanguageStructureAuthorized",false)||"assistant".equals(turn.getString("role"))&&positive.contains(turn.getString("id"))&&!negative.contains(turn.getString("id")))
                expanded=Math.addExact(expanded,Math.addExact(turn.has("actualOriginalOwnerCorrectionLanguageObservation")?Math.max(history,16384L+256):history,bytes+512));
            history=bytes+64>16384?0:Math.min(16384L,Math.addExact(history,bytes+64));
        }
        return expanded;
    }
    static JSONObject request(Context app,ControlCognitiveStore store,String project,String language,List<String> fit,List<String> selection,List<String> heldout,JSONObject configuration)throws Exception{
        if(project.isBlank()||language.isBlank()||fit.isEmpty()||selection.isEmpty()||heldout.isEmpty())throw new IllegalArgumentException("Select separate fitting, selection and held-out sources.");
        configuration=new JSONObject(configuration.toString());JSONObject sourceLanguages=configuration.optJSONObject("ownerOriginalLanguageBySource");if(sourceLanguages==null)sourceLanguages=new JSONObject();JSONArray sourceAnnotationIds=configuration.optJSONArray("ownerOriginalAnnotatedSourceIds");if(sourceAnnotationIds==null)sourceAnnotationIds=new JSONArray();configuration.remove("ownerOriginalLanguageBySource");configuration.remove("ownerOriginalAnnotatedSourceIds");
        Set<String> selectedIds=new HashSet<>();selectedIds.addAll(fit);selectedIds.addAll(selection);selectedIds.addAll(heldout);Set<String> annotated=new HashSet<>();for(int i=0;i<sourceAnnotationIds.length();i++){String id=sourceAnnotationIds.getString(i);if(!selectedIds.contains(id)||!annotated.add(id))throw new SecurityException("Original annotation source not within reviewed source selection.");}
        for(java.util.Iterator<String> it=sourceLanguages.keys();it.hasNext();){String id=it.next();if(!selectedIds.contains(id)||!sourceLanguages.getString(id).matches("[a-zA-Z]{2,3}"))throw new SecurityException("Invalid original source language scope.");}
        if(!language.matches("[a-zA-Z]{2,3}"))throw new IllegalArgumentException("Enter a source language code or und.");boolean derivedRoles=!annotated.isEmpty();if(derivedRoles&&(configuration.optInt("structural_role_classes",0)<=0||fit.stream().noneMatch(annotated::contains)))throw new IllegalArgumentException("Original annotated fitting source and positive role capacity required.");
        for(String key:List.of("width","depth","attention_heads","context","vocabulary","structural_role_classes","factored_group_width")){
            if(Set.of("structural_role_classes","factored_group_width").contains(key)&&!configuration.has(key))continue;
            Object number=configuration.get(key);
            if(!(number instanceof Number)||configuration.getLong(key)>Integer.MAX_VALUE||configuration.getLong(key)<0||((Number)number).doubleValue()!=configuration.getLong(key))throw new IllegalArgumentException("Invalid native sequence dimension "+key+".");
        }
        if(configuration.has("nativeArchitectureKind")&&!transformer(configuration)&&!"owned-recurrent-attention".equals(configuration.optString("nativeArchitectureKind")))throw new IllegalArgumentException("Unknown native sequence architecture.");
        if(transformer(configuration)&&!configuration.has("original_source_residual_prior"))configuration.put("original_source_residual_prior",true);
        if(transformer(configuration)&&(!(configuration.opt("original_source_residual_prior") instanceof Boolean)||configuration.optBoolean("gated_memory")||configuration.optBoolean("normalized_recurrent")||configuration.optBoolean("factored_output")))throw new IllegalArgumentException("The selected native transformer uses its own exact residual and output architecture.");
        if(transformer(configuration)){for(String key:List.of("feed_forward","batch_target_tokens")){Object value=configuration.get(key);if(!(value instanceof Number)||configuration.getLong(key)<1||configuration.getLong(key)>Integer.MAX_VALUE||((Number)value).doubleValue()!=configuration.getLong(key))throw new IllegalArgumentException("Invalid transformer physical extent "+key);}}
        parameterCount(configuration);
        for(String flag:List.of("gated_memory","normalized_recurrent","factored_output","adaptive_optimizer"))if(configuration.has(flag)&&!(configuration.opt(flag) instanceof Boolean))throw new IllegalArgumentException("Invalid native architecture flag.");
        long budget=physicalModelBudget(app,false),managed=managedModelBudget();
        long sourceLimit=0,upper=Math.min(budget,managed);
        while(sourceLimit<upper){long mid=sourceLimit+(upper-sourceLimit)/2+1;if(fits(configuration,mid,budget,managed))sourceLimit=mid;else upper=mid-1;}
        if(sourceLimit==0)throw new IllegalArgumentException("This configuration does not leave enough physical or managed memory for original sources. Reduce dimensions or use a larger authorized worker.");
        JSONArray refs=new JSONArray(),dependencies=new JSONArray();Set<String> groups=new HashSet<>(),ids=new HashSet<>();long bytes=0,eval=0,normalizedExtent=0;
        List<List<String>> partitions=List.of(fit,selection,heldout);String[] names={"train","selection","heldout"};
        for(int p=0;p<3;p++)for(String id:partitions.get(p)){JSONObject source=store.sourceSnapshot(id);if(source==null||!project.equals(source.opt("project"))||!ids.add(id)||!groups.add(group(source)))throw new SecurityException("Use one original source per source group and keep groups disjoint.");
            String sourceLanguage=sourceLanguages.optString(id,language).toLowerCase(java.util.Locale.ROOT);JSONObject row=original(app,source,sourceLanguage,names[p],sourceLimit,true,annotated.contains(id),true);long size=row.toString().getBytes(StandardCharsets.UTF_8).length;bytes=Math.addExact(bytes,size);normalizedExtent=Math.addExact(normalizedExtent,normalizedCorpusUpperBound(row));if(p>0)eval+=size;if(Math.max(bytes,normalizedExtent)>sourceLimit)throw new IllegalArgumentException("Selected originals or expanded context rows exceed available physical local learning memory.");
            refs.put(new JSONObject().put("id",id).put("revision",source.optString("revision")).put("sha256",source.getString("sha256")).put("sourceGroup",group(source)).put("partition",names[p]).put("language",sourceLanguage).put("originalAnnotationAuthorized",annotated.contains(id)).put("originalDigest",hash(row.toString())).put("originalBytes",size));dependencies.put(id);}
        JSONObject scope=new JSONObject().put("project",project).put("references",refs).put("configuration",configuration).put("sourceBytes",bytes).put("resourceSourceBytes",Math.max(bytes,normalizedExtent)).put("ownerSelectedLanguageSourceProfile",3).put("contextualDocumentSourceProfile",9).put("contextualTargetBytes",1024).put("contextualPrefixBytes",1024).put("conversationPrefixBytes",16384).put("originalStructuralRoleCapacityAdmitted",derivedRoles).put("balanceOriginalLanguageContribution",true).put("learnObservedBidirectionalContext",true).put("balanceOriginalSourceContextContribution",true).put("locallyStableSourceLearningSteps",true).put("adaptiveActiveGradientTrust",configuration.optBoolean("adaptive_optimizer",false)).put("normalizedCorpusUpperBoundBytes",normalizedExtent).put("originalSourceBudgetBytes",sourceLimit).put("originalEvaluationBytes",eval).put("sourceDependencies",dependencies).put("epochs",1).put("learningRate",transformer(configuration)?0.001:configuration.optBoolean("adaptive_optimizer",false)?0.003:0.01).put("empiricalReferenceRequired",true).put("activationAuthorized",false);
        return new JSONObject().put("operation",OP).put("project",project).put("ownerSequenceAdmission",true).put("sequenceScope",scope).put("sequenceScopeDigest",hash(scope.toString())).put("sourceDependencies",dependencies);
    }
    /** Explicitly reviewed predecessor plus new disjoint original source
     * groups. The predecessor stays in its own exact Work checkpoint. */
    static JSONObject requestFromPredecessor(Context app,ControlCognitiveStore store,ControlCognitiveTasks tasks,String project,String language,List<String> fit,List<String> selection,List<String> heldout,String priorTask,String priorDigest)throws Exception{
        return requestFromPredecessor(app,store,tasks,project,language,fit,selection,heldout,priorTask,priorDigest,new JSONObject());
    }
    static JSONObject requestFromPredecessor(Context app,ControlCognitiveStore store,ControlCognitiveTasks tasks,String project,String language,List<String> fit,List<String> selection,List<String> heldout,String priorTask,String priorDigest,JSONObject reviewedSourceOptions)throws Exception{
        JSONObject prior=tasks.reviewedSequencePredecessor(priorTask,priorDigest,project,false);
        JSONObject configuration=new JSONObject(prior.getJSONObject("configuration").toString());
        JSONArray annotations=reviewedSourceOptions.optJSONArray("ownerOriginalAnnotatedSourceIds");
        boolean annotated=annotations!=null&&annotations.length()>0;
        String upgradeKind=transformer(configuration)?"transformer-selective-source-acquisition":annotated?"selective-source-acquisition":!configuration.optBoolean("gated_memory",false)?"gated-memory":
            !configuration.optBoolean("adaptive_optimizer",false)?"adaptive-optimizer":!configuration.optBoolean("normalized_recurrent",false)?"normalized-recurrence":"selective-source-acquisition";
        if("adaptive-optimizer".equals(upgradeKind))configuration.put("adaptive_optimizer",true);else if("gated-memory".equals(upgradeKind))configuration.put("gated_memory",true);
        else if("normalized-recurrence".equals(upgradeKind))configuration.put("normalized_recurrent",true);
        if(annotated&&transformer(configuration))throw new SecurityException("Original structural-role acquisition uses the retained qualified structural learner.");
        if(annotated){int capacity=reviewedSourceOptions.getInt("structural_role_classes");if(capacity<Math.max(1,configuration.optInt("structural_role_classes",0)))throw new SecurityException("Reviewed structural capacity cannot discard incumbent roles.");configuration.put("structural_role_classes",capacity).put("ownerOriginalAnnotatedSourceIds",annotations);}
        if(transformer(configuration)&&reviewedSourceOptions.optBoolean("adaptive_source_prior",false))configuration.put("adaptive_source_prior",true);
        if(transformer(configuration)&&reviewedSourceOptions.optBoolean("hierarchical_output",false))configuration.put("hierarchical_output",true);
        if(transformer(configuration)&&reviewedSourceOptions.has("context")){Object raw=reviewedSourceOptions.get("context");long context=reviewedSourceOptions.getLong("context");if(!(raw instanceof Number)||((Number)raw).doubleValue()!=context||context<configuration.getLong("context")||context>Integer.MAX_VALUE)throw new IllegalArgumentException("Compatible transformer growth cannot discard the incumbent attention field.");configuration.put("context",context);}
        if(transformer(configuration)&&reviewedSourceOptions.has("depth")){Object raw=reviewedSourceOptions.get("depth");long depth=reviewedSourceOptions.getLong("depth");if(!(raw instanceof Number)||((Number)raw).doubleValue()!=depth||depth<configuration.getLong("depth")||depth>Integer.MAX_VALUE)throw new IllegalArgumentException("Compatible transformer growth cannot discard existing residual layers.");configuration.put("depth",depth);}
        if(transformer(configuration)&&(reviewedSourceOptions.has("width")||reviewedSourceOptions.has("attention_heads"))){
            // Every previous attention head retains its exact coordinate
            // dimension. Larger state is a reviewed recoverable challenger;
            // physical admission and independent selection still apply.
            long oldWidth=configuration.getLong("width"),oldHeads=configuration.getLong("attention_heads"),width=reviewedSourceOptions.optLong("width",oldWidth),heads=reviewedSourceOptions.optLong("attention_heads",oldHeads);
            for(String key:List.of("width","attention_heads"))if(reviewedSourceOptions.has(key)){Object raw=reviewedSourceOptions.get(key);if(!(raw instanceof Number)||((Number)raw).doubleValue()!=reviewedSourceOptions.getLong(key))throw new IllegalArgumentException("Invalid native state growth coordinate.");}
            if(width<oldWidth||heads<oldHeads||width>Integer.MAX_VALUE||heads>Integer.MAX_VALUE||heads==0||width%heads!=0||oldWidth/oldHeads!=width/heads)throw new IllegalArgumentException("Compatible model growth must preserve original attention head width.");
            configuration.put("width",width).put("attention_heads",heads);
        }
        if(transformer(configuration)&&reviewedSourceOptions.has("feed_forward")){Object raw=reviewedSourceOptions.get("feed_forward");long width=reviewedSourceOptions.getLong("feed_forward");if(!(raw instanceof Number)||((Number)raw).doubleValue()!=width||width<configuration.getLong("feed_forward")||width>Integer.MAX_VALUE)throw new IllegalArgumentException("Compatible native transformer growth cannot discard existing learned hidden channels.");configuration.put("feed_forward",width);}
        if(transformer(configuration)&&reviewedSourceOptions.has("balanced_original_source_order")){Object policy=reviewedSourceOptions.get("balanced_original_source_order");if(!(policy instanceof Boolean))throw new IllegalArgumentException("Invalid native original source order configuration.");configuration.put("balanced_original_source_order",policy);}
        if(transformer(configuration)&&reviewedSourceOptions.has("adaptive_original_batch_span")){Object policy=reviewedSourceOptions.get("adaptive_original_batch_span");if(!(policy instanceof Boolean))throw new IllegalArgumentException("Invalid native original supervised batch span configuration.");configuration.put("adaptive_original_batch_span",policy);}
        if(transformer(configuration)&&reviewedSourceOptions.has("exact_retained_context_training")){Object policy=reviewedSourceOptions.get("exact_retained_context_training");if(!(policy instanceof Boolean))throw new IllegalArgumentException("Invalid native retained context training configuration.");configuration.put("exact_retained_context_training",policy);}
        if(transformer(configuration)&&reviewedSourceOptions.has("original_consolidation_targets")){configuration.put("original_consolidation_targets",reviewedSourceOptions.get("original_consolidation_targets"));consolidationTargets(configuration);}
        if(transformer(configuration)&&reviewedSourceOptions.has("original_consolidation_rate_scale")){configuration.put("original_consolidation_rate_scale",reviewedSourceOptions.get("original_consolidation_rate_scale"));consolidationRate(configuration);}
        if(transformer(configuration)&&reviewedSourceOptions.has("context_alignment_weight")){configuration.put("context_alignment_weight",reviewedSourceOptions.get("context_alignment_weight"));contextAlignmentWeight(configuration);}
        if(transformer(configuration)&&reviewedSourceOptions.has("independent_learned_language_weight")){configuration.put("independent_learned_language_weight",reviewedSourceOptions.get("independent_learned_language_weight"));independentLearnedLanguageWeight(configuration);}
        if(reviewedSourceOptions.optJSONObject("ownerOriginalLanguageBySource")!=null)configuration.put("ownerOriginalLanguageBySource",reviewedSourceOptions.getJSONObject("ownerOriginalLanguageBySource"));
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
        if(!authority.has("actualOriginalStructuralRoleInventory"))fresh.remove("actualOriginalStructuralRoleInventory");
        if(!authority.has("actualIndependentlyQualifiedStructuralRoles"))fresh.remove("actualIndependentlyQualifiedStructuralRoles");
        if(!authority.has("actualIndependentlyQualifiedOriginalContextKinds"))fresh.remove("actualIndependentlyQualifiedOriginalContextKinds");
        if(!hash(fresh.toString()).equals(hash(authority.toString())))throw new SecurityException("Reviewed sequence predecessor changed.");
        if(packed)fresh.put("checkpointPacked",raw);return fresh;
    }
    static JSONArray hydrate(Context app,ControlCognitiveStore store,JSONObject request)throws Exception{
        return hydrateSelected(app,store,request,null,false);
    }
    static void verifySources(Context app,ControlCognitiveStore store,JSONObject request)throws Exception{
        // Revalidate all admitted originals, but do not keep another entire
        // hydrated source array in memory during post-call verification.
        hydrateSelected(app,store,request,null,true);
    }
    private static JSONArray hydrateSelected(Context app,ControlCognitiveStore store,JSONObject request,String partition,boolean discard)throws Exception{
        JSONObject scope=request.getJSONObject("sequenceScope");if(!Boolean.TRUE.equals(request.opt("ownerSequenceAdmission"))||!Boolean.FALSE.equals(scope.opt("activationAuthorized"))||!hash(scope.toString()).equals(request.optString("sequenceScopeDigest")))throw new SecurityException("Exact owner sequence admission required.");
        JSONArray refs=scope.getJSONArray("references"),rows=new JSONArray();Set<String> groups=new HashSet<>();long bytes=0;long sourceLimit=scope.optLong("originalSourceBudgetBytes",1L<<20);
        for(int i=0;i<refs.length();i++){JSONObject ref=refs.getJSONObject(i),source=store.sourceSnapshot(ref.getString("id"));if(source==null||!scope.getString("project").equals(source.opt("project"))||!ref.getString("revision").equals(source.optString("revision"))||!ref.getString("sha256").equals(source.opt("sha256"))||!ref.getString("sourceGroup").equals(group(source))||!groups.add(group(source)))throw new SecurityException("Selected local source revoked or changed.");
            JSONObject row=original(app,source,ref.getString("language"),ref.getString("partition"),sourceLimit,scope.optInt("ownerSelectedLanguageSourceProfile",1)>=2,ref.optBoolean("originalAnnotationAuthorized",false),scope.optInt("ownerSelectedLanguageSourceProfile",1)>=3);String exactRow=row.toString();long size=exactRow.getBytes(StandardCharsets.UTF_8).length;if(size!=ref.getLong("originalBytes")||!hash(exactRow).equals(ref.getString("originalDigest")))throw new SecurityException("Selected conversation or document changed since approval.");bytes+=size;if(!discard&&(partition==null||partition.equals(ref.getString("partition"))))rows.put(row);}
        if(bytes!=scope.getLong("sourceBytes")||bytes>sourceLimit)throw new SecurityException("Selected source extent changed.");return rows;
    }
    private static JSONObject call(ControlNativeCognition.Kernel kernel,JSONObject request,JSONObject body,String operation,long memory,long work)throws Exception{
        body.put("operation",PREFIX+operation).put("requestId",request.getString("requestId")).put("grant",new JSONObject().put("memoryBytes",memory).put("work",work));JSONObject result=kernel.call(body);if(Boolean.FALSE.equals(result.opt("ok"))||result.has("error"))throw new IllegalStateException("Native sequence "+operation+" did not complete: "+result.optString("error",result.optString("message","resource or source issue")));return result;
    }
    private static final List<String> PARTITIONS=List.of("train","selection","heldout");
    private static String partitionFor(JSONObject checkpoint){
        if(!checkpoint.optBoolean("fitComplete"))return "train";
        if(checkpoint.optBoolean("originalConsolidationRequired")&&!checkpoint.optBoolean("originalConsolidationComplete"))return "";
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
    /** Optional exact reviewed role projection, never a new candidate fit or
     * active language generator. Reserve current physical memory and one
     * ordinary inference grant; absence of useful qualified spans is honest. */
    static void verifyRoleSourceMetadata(ControlCognitiveStore store,JSONObject request)throws Exception{
        JSONArray refs=request.getJSONObject("sequenceScope").getJSONArray("references");java.util.List<String> ids=new java.util.ArrayList<>();for(int i=0;i<refs.length();i++)ids.add(refs.getJSONObject(i).getString("id"));JSONObject current=store.sourceMetadataFor(ids);
        for(int i=0;i<refs.length();i++){JSONObject ref=refs.getJSONObject(i),row=current.optJSONObject(ref.getString("id"));if(row==null||!ref.getString("revision").equals(row.optString("revision"))||!ref.getString("sha256").equals(row.optString("sha256"))||!ref.getString("sourceGroup").equals(group(row)))throw new SecurityException("Reviewed structural role original source pin revoked.");}
    }
    static JSONObject inferReviewedRoleContext(Context app,ControlCognitiveStore store,JSONObject candidate,String text,ControlNativeCognition.Kernel kernel)throws Exception{
        return inferReviewedRoleContext(app,store,candidate,text,null,kernel);
    }
    private record OriginalRoleContext(String prefix,JSONArray pins){}
    /** Use only original owner utterance fragments from the already admitted
     * conversation context, in their original order. Missing intervening
     * answers are explicitly marked (not fabricated, repeated or learned).
     * This is a local inference view aligned with the candidate's actual
     * source training prefix extent; the ordinary semantic context is not
     * shortened or replaced. */
    private static OriginalRoleContext originalRoleContext(JSONObject context,JSONObject request)throws Exception{
        JSONArray pins=new JSONArray();if(context==null)return new OriginalRoleContext("",pins);
        JSONObject discourse=context.optJSONObject("discourse");JSONArray rows=discourse==null?null:discourse.optJSONArray("sourceConversationIntentGraph"),dependencies=context.optJSONArray("sourceDependencies");
        JSONObject canonical=discourse==null?null:discourse.optJSONObject("sourceNativeSemanticMeaningContext"),graph=canonical==null?null:canonical.optJSONObject("graph"),sourcePins=graph==null?null:graph.optJSONObject("sources");
        if(rows==null||dependencies==null||sourcePins==null)return new OriginalRoleContext("",pins);
        JSONObject sequenceScope=request.getJSONObject("sequenceScope");
        // Document segment context and prior conversation context are
        // different original training geometries. Older frozen scopes
        // used the native corpus constructor's exact 16 KiB conversation
        // default, not their 1 KiB document continuation prefix.
        int limit=sequenceScope.optInt("conversationPrefixBytes",16384);
        if(limit<=0)return new OriginalRoleContext("",pins);
        java.util.Set<String> live=new java.util.HashSet<>(),seen=new java.util.HashSet<>();for(int i=0;i<dependencies.length();i++)live.add(dependencies.getString(i));
        java.util.List<JSONObject> latest=new java.util.ArrayList<>();String boundary="\n[omitted-intervening-conversation-context]\n",marker="\n[owner-language]\n";
        // Index the exact already-admitted owner-source pins once. Previously
        // every retained turn rescanned the entire canonical source graph.
        java.util.Map<String,String> exactPins=new java.util.HashMap<>();
        for(java.util.Iterator<String> it=sourcePins.keys();it.hasNext();){String id=it.next();JSONObject pin=sourcePins.optJSONObject(id);JSONArray span=pin==null?null:pin.optJSONArray("originalByteSpan");
            if(pin==null||span==null||!"owner-utterance".equals(pin.optString("modality"))||!live.contains(pin.optString("root")))continue;
            String key=pin.optString("root")+":"+span+":"+pin.optString("sha256");exactPins.merge(key,id,(left,right)->left.compareTo(right)<=0?left:right);}
        // Prefer earlier original sources belonging to the currently
        // selected native intents, not arbitrary lexical or recency guesses.
        // This is a separate conditional numerical input; the current-only
        // interpretation continues to compete and no recalled meaning is
        // accepted as true on account of this prefix.
        java.util.Set<String> activeSources=new java.util.HashSet<>();
        JSONObject intents=discourse.optJSONObject("sourceSharedIntentContext");JSONArray active=intents==null?null:intents.optJSONArray("currentIntentIdentities"),nodes=intents==null?null:intents.optJSONArray("nodes");
        java.util.Set<String> activeIds=new java.util.HashSet<>();for(int i=0;active!=null&&i<active.length();i++)activeIds.add(active.optString(i));
        for(int i=0;nodes!=null&&i<nodes.length();i++){JSONObject node=nodes.optJSONObject(i);if(node!=null&&activeIds.contains(node.optString("identity"))&&live.contains(node.optString("originalSource")))activeSources.add(node.optString("originalSource"));}
        // Follow actual retained intent-source dependencies, not all older
        // text indiscriminately. A new topic should not force the model to
        // ingest the entire prior conversation, while a live project may
        // have evidence well beyond the immediately preceding turn.
        java.util.Map<String,java.util.LinkedHashSet<String>> dependenciesBySource=new java.util.HashMap<>();
        String immediate="";
        for(int i=0;i<rows.length();i++){JSONObject row=rows.optJSONObject(i);if(row==null)continue;String root=row.optString("originalSource");if(!live.contains(root))continue;if(immediate.isEmpty())immediate=root;
            JSONArray dependenciesForTurn=row.optJSONArray("actualOriginalIntentSourceRoots");
            java.util.LinkedHashSet<String> links=dependenciesBySource.computeIfAbsent(root,k->new java.util.LinkedHashSet<>());
            for(int j=0;dependenciesForTurn!=null&&j<dependenciesForTurn.length();j++){String link=dependenciesForTurn.optString(j,"");if(live.contains(link)&&!root.equals(link))links.add(link);}
        }
        java.util.Set<String> supportingSources=new java.util.HashSet<>(activeSources);if(!immediate.isEmpty())supportingSources.add(immediate);
        java.util.ArrayDeque<String> frontier=new java.util.ArrayDeque<>(supportingSources);
        while(!frontier.isEmpty()){String root=frontier.removeFirst();java.util.Set<String> links=dependenciesBySource.get(root);if(links!=null)for(String linked:links)if(supportingSources.add(linked))frontier.addLast(linked);}
        int used=marker.getBytes(StandardCharsets.UTF_8).length;
        for(int pass=0;pass<3;pass++)for(int i=0;i<rows.length();i++){
            JSONObject row=rows.optJSONObject(i);if(row==null||!"asterion.control.source-conversation-intent-graph/1".equals(row.optString("schema")))continue;
            String root=row.optString("originalSource",""),text=row.optString("originalText",""),receipt=row.optString("digest","");
            if(pass==1&&!activeSources.contains(root)||pass==0&&!latest.isEmpty()||pass==2&&!supportingSources.contains(root))continue;
            if(!live.contains(root)||!root.matches("(?:utterance|transient):[a-fA-F0-9]{64}")||receipt.isEmpty()||text.isEmpty())continue;
            JSONArray span=row.optJSONArray("originalUtteranceByteSpan");byte[] bytes=text.getBytes(StandardCharsets.UTF_8);
            if(span==null||span.length()!=2||span.optLong(0,-1)<0||span.optLong(1,-1)-span.optLong(0,-1)!=bytes.length||seen.contains(root+":"+span))continue;
            String textSha=hash(text),pinId=exactPins.get(root+":"+span+":"+textSha);
            int overhead=("\n[user]\n\n"+boundary).getBytes(StandardCharsets.UTF_8).length;
            int cost=Math.addExact(bytes.length,overhead);boolean completeTurn=true;
            if(pinId==null||cost>limit-used||overlappingContext(latest,root,span)){
                // A long prior owner turn need not disappear merely because
                // the entire turn cannot fit this independently acquired
                // inference window. Consider only actual complete native
                // independent clauses of that exact source and its live
                // canonical pin; never take an arbitrary token substring.
                JSONArray clauses=row.optJSONArray("independentClauseActs");JSONObject best=null;String bestPin=null;int bestCost=0;long bestStart=-1;
                for(int j=0;clauses!=null&&j<clauses.length();j++){
                    JSONObject clause=clauses.optJSONObject(j);if(clause==null||!clause.optBoolean("sourceScopedOnly")||clause.optString("admittedAct","").isEmpty())continue;
                    JSONArray sub=clause.optJSONArray("sourceSpan");String original=clause.optString("originalText","");
                    if(sub==null||sub.length()!=2||original.isEmpty()||sub.optLong(0,-1)<span.getLong(0)||sub.optLong(1,-1)>span.getLong(1)||sub.optLong(1,-1)<=sub.optLong(0,-1)||overlappingContext(latest,root,sub))continue;
                    int a=Math.toIntExact(sub.getLong(0)-span.getLong(0)),b=Math.toIntExact(sub.getLong(1)-span.getLong(0));byte[] clauseBytes=original.getBytes(StandardCharsets.UTF_8);
                    if(b-a!=clauseBytes.length||!java.util.Arrays.equals(clauseBytes,java.util.Arrays.copyOfRange(bytes,a,b)))continue;
                    int charge=Math.addExact(clauseBytes.length,overhead);String candidatePin=exactPins.get(root+":"+sub+":"+hash(original));
                    if(candidatePin==null||charge>limit-used)continue;
                    if(best==null||sub.getLong(0)>bestStart){best=clause;bestPin=candidatePin;bestCost=charge;bestStart=sub.getLong(0);}
                }
                if(best==null)continue;span=best.getJSONArray("sourceSpan");text=best.getString("originalText");textSha=hash(text);pinId=bestPin;cost=bestCost;completeTurn=false;
            }
            used+=cost;seen.add(root+":"+span);
            latest.add(new JSONObject().put("sourceRoot",root).put("originalSourceSpan",span).put("originalText",text).put("originalTextSha256",textSha).put("originalTurnReceiptDigest",receipt).put("actualCanonicalSourcePinIdentity",pinId)
                .put("actualOriginalContextAdmissionBasis",activeSources.contains(root)?"current-native-intent-source":supportingSources.contains(root)&&!root.equals(immediate)?"exact-original-intent-dependency":"recent-exact-owner-source").put("actualOriginalTurnOrdinal",i).put("actualCompleteOriginalTurnSelected",completeTurn).put("actualExactIndependentOriginalClauseSelected",!completeTurn));
        }
        if(latest.isEmpty())return new OriginalRoleContext("",pins);
        latest.sort((left,right)->{int turn=Integer.compare(right.optInt("actualOriginalTurnOrdinal"),left.optInt("actualOriginalTurnOrdinal"));return turn!=0?turn:Long.compare(left.optJSONArray("originalSourceSpan").optLong(0),right.optJSONArray("originalSourceSpan").optLong(0));});
        StringBuilder out=new StringBuilder();for(JSONObject row:latest){pins.put(row);out.append("\n[user]\n").append(row.getString("originalText")).append("\n").append(boundary);}out.append(marker);
        return new OriginalRoleContext(out.toString(),pins);
    }
    private static boolean overlappingContext(java.util.List<JSONObject> selected,String root,JSONArray span){
        long a=span.optLong(0,-1),b=span.optLong(1,-1);if(a<0||b<=a)return true;
        for(JSONObject prior:selected){if(!root.equals(prior.optString("sourceRoot")))continue;JSONArray old=prior.optJSONArray("originalSourceSpan");if(old!=null&&a<old.optLong(1,-1)&&old.optLong(0,Long.MAX_VALUE)<b)return true;}return false;
    }
    static JSONObject inferReviewedRoleContext(Context app,ControlCognitiveStore store,JSONObject candidate,String text,JSONObject context,ControlNativeCognition.Kernel kernel)throws Exception{
        JSONObject request=candidate.getJSONObject("request");verifySources(app,store,request);long memory=physicalModelBudget(app,true);String packed=candidate.getString("checkpointPacked");
        if(memory<=0||packed.length()>(managedModelBudget()/4)||packed.length()>memory/4)return null;
        JSONObject cfg=candidate.getJSONObject("configuration");OriginalRoleContext originalContext=originalRoleContext(context,request);boolean roleReviewed=candidate.optBoolean("actualReviewedStructuralRoleComponent",candidate.optJSONObject("selectionRoleAssessment")!=null);if(!roleReviewed&&originalContext.prefix().isEmpty())return null;long work=adaptiveQuantum(cfg,false);
        long d=cfg.getLong("width"),depth=cfg.getLong("depth"),sourceBytes=text.getBytes(StandardCharsets.UTF_8).length;
        long prefixBytes=originalContext.prefix().getBytes(StandardCharsets.UTF_8).length;
        long recurrent=plusSat(timesSat(timesSat(4,depth),timesSat(d,d)),timesSat(timesSat(32,depth),d));
        if(prefixBytes>0)work=plusSat(plusSat(work,work),timesSat(prefixBytes,recurrent));
        // Reserve actual current original input work for both conditional
        // branches instead of a fixed four-token quantum. The native
        // implementation independently accounts the exact consumption.
        long output=timesSat(plusSat(cfg.getLong("vocabulary"),cfg.optLong("structural_role_classes",0)),d);
        work=plusSat(work,timesSat(timesSat(sourceBytes,plusSat(recurrent,output)),prefixBytes==0?1:2));
        JSONObject roleAssessment=candidate.optJSONObject("selectionRoleAssessment");if((roleAssessment!=null&&roleAssessment.optBoolean("actualLearnedObservedContextRoleRepresentation"))||candidate.optJSONObject("actualReviewedObservedContextQualification")!=null){
            work=plusSat(work,timesSat(timesSat(sourceBytes,recurrent),originalContext.prefix().isEmpty()?3:6));
        }
        JSONObject q=new JSONObject().put("operation",PREFIX+"infer_structural_roles").put("requestId","reviewed-role-"+java.util.UUID.randomUUID()).put("checkpointPacked",packed).put("checkpointSha256",candidate.getString("checkpointSha256")).put("exactOwnerReviewedStructuralQualificationRevalidated",roleReviewed).put("activationAuthorized",false).put("externalEffectsAuthorized",false).put("language","auto").put("text",text).put("prefix",originalContext.prefix()).put("actualOriginalContextSourcePins",originalContext.pins()).put("actualExactOwnerContextPrefixRevalidated",!originalContext.prefix().isEmpty()).put("grant",new JSONObject().put("memoryBytes",memory).put("work",work)).put("memory_bytes",memory);
        if(roleReviewed)q.put("selectionRoleAssessment",candidate.getJSONObject("selectionRoleAssessment")).put("heldoutRoleAssessment",candidate.getJSONObject("heldoutRoleAssessment"));
        if(candidate.optBoolean("actualIndependentlyReviewedContextComponent")){JSONObject a=candidate.getJSONObject("selectionContextAssessment"),b=candidate.getJSONObject("heldoutContextAssessment");String ap=ControlCognitiveTasks.requestSha256(a),bp=ControlCognitiveTasks.requestSha256(b);if(!ap.equals(candidate.optString("selectionContextAssessmentDigest"))||!bp.equals(candidate.optString("heldoutContextAssessmentDigest")))return null;q.put("selectionContextAssessment",compactContextAssessment(a)).put("heldoutContextAssessment",compactContextAssessment(b)).put("selectionContextAssessmentDigest",ap).put("heldoutContextAssessmentDigest",bp).put("actualOriginalContextCorpusPlanSha256",candidate.getString("actualOriginalContextCorpusPlanSha256")).put("actualOriginalContextSelectionOrderedRowsPin",candidate.getString("actualOriginalContextSelectionOrderedRowsPin")).put("actualOriginalContextHeldoutOrderedRowsPin",candidate.getString("actualOriginalContextHeldoutOrderedRowsPin")).put("exactOwnerReviewedContextQualificationRevalidated",true);}
        JSONObject causal=candidate.optJSONObject("actualReviewedCausalContextQualification");if(causal!=null)q.put("actualReviewedCausalContextQualification",causal).put("exactOwnerReviewedCausalContextQualificationRevalidated",true);
        JSONObject latent=candidate.optJSONObject("actualReviewedLatentContextQualification");
        if(latent!=null)q.put("actualReviewedLatentContextQualification",latent).put("exactOwnerReviewedLatentQualificationRevalidated",true);
        JSONObject observed=candidate.optJSONObject("actualReviewedObservedContextQualification");
        if(observed!=null)q.put("actualReviewedObservedContextQualification",observed).put("selectionObservedContextAssessment",candidate.getJSONObject("selectionObservedContextAssessment")).put("heldoutObservedContextAssessment",candidate.getJSONObject("heldoutObservedContextAssessment")).put("exactOwnerReviewedObservedContextQualificationRevalidated",true);
        JSONObject result=kernel.call(q);if(!"asterion.control.native-qualified-source-role-priors/1".equals(result.optString("schema"))||!candidate.getString("checkpointSha256").equals(result.opt("exactCheckpointSha256"))||!hash(text).equals(result.opt("currentOriginalTextSha256"))||!hash(originalContext.prefix()).equals(result.opt("currentOriginalPrefixSha256"))||result.optBoolean("candidateActivated",true)||result.optBoolean("weightsUpdated",true)||result.optBoolean("worldFactsAsserted",true)||result.optBoolean("externalEffectsAuthorized",true))return null;
        JSONObject projectedLatent=result.optJSONObject("actualReviewedLatentContextQualification");
        if(projectedLatent!=null&&(latent==null||!ControlCognitiveTasks.requestSha256(latent).equals(ControlCognitiveTasks.requestSha256(projectedLatent)))){
            // Competing structural role evidence remains useful even when
            // this optional learned context claim cannot reopen its
            // independently reviewed source receipt.
            result.remove("actualReviewedLatentContextQualification");
            JSONArray branches=result.optJSONArray("actualOriginalNumericalContextBranches");
            if(branches!=null)for(int i=0;i<branches.length();i++){JSONObject branch=branches.optJSONObject(i);if(branch!=null)branch.remove("actualFrozenLatentCurrentTextEvidence");}
        }
        JSONObject projectedObserved=result.optJSONObject("actualReviewedObservedContextQualification");
        if(projectedObserved!=null&&(observed==null||!ControlCognitiveTasks.requestSha256(observed).equals(ControlCognitiveTasks.requestSha256(projectedObserved)))){
            result.remove("actualReviewedObservedContextQualification");JSONArray branches=result.optJSONArray("actualOriginalNumericalContextBranches");
            if(branches!=null)for(int i=0;i<branches.length();i++){JSONObject branch=branches.optJSONObject(i);if(branch!=null)branch.remove("actualFrozenObservedContextCurrentTextEvidence");}
        }
        JSONObject projectedCausal=result.optJSONObject("actualReviewedCausalContextQualification");if(projectedCausal!=null&&(causal==null||!ControlCognitiveTasks.requestSha256(causal).equals(ControlCognitiveTasks.requestSha256(projectedCausal)))){result.remove("actualReviewedCausalContextQualification");JSONArray branches=result.optJSONArray("actualOriginalNumericalContextBranches");if(branches!=null)for(int i=0;i<branches.length();i++){JSONObject branch=branches.optJSONObject(i);if(branch!=null)branch.remove("actualFrozenCausalCurrentTextEvidence");}}
        JSONArray priors=result.optJSONArray("actualQualifiedNativeRolePriors");boolean roleEvidence=priors!=null&&priors.length()>0;if(!roleEvidence&&(!candidate.optString("selectionContextAssessmentDigest").equals(result.optString("selectionContextAssessmentDigest"))||!candidate.optString("heldoutContextAssessmentDigest").equals(result.optString("heldoutContextAssessmentDigest"))||!candidate.optString("actualOriginalContextCorpusPlanSha256").equals(result.optString("actualOriginalContextCorpusPlanSha256"))||!candidate.optString("actualOriginalContextSelectionOrderedRowsPin").equals(result.optString("actualOriginalContextSelectionOrderedRowsPin"))||!candidate.optString("actualOriginalContextHeldoutOrderedRowsPin").equals(result.optString("actualOriginalContextHeldoutOrderedRowsPin"))||!reviewedContextPair(result,originalContext)))return null;verifySources(app,store,request);return result;
    }
    /** Exact outer assessment hashes are revalidated before projection.
     * Only the original fields needed for independent native context
     * qualification are transferred; don't duplicate nested full numerical
     * predecessor/latent outcome measurements on every ordinary turn. */
    private static JSONObject compactContextAssessment(JSONObject original)throws Exception{
        JSONObject out=new JSONObject();for(String field:new String[]{"checkpointSha256","evaluationSourceDigest","assessmentComplete","exactSourceAndTextDisjoint","weightsUpdated","candidateActivated","actualMatchedCurrentRoleContextAblation","perLanguage","actualContextKindMeasuresByLanguage"})if(original.has(field))out.put(field,original.get(field));
        JSONObject latent=original.optJSONObject("latentContextExpertCompetition");if(latent!=null){JSONObject evidence=new JSONObject();for(String field:new String[]{"independentlyQualifiedForThisPartition","actualSameOriginalTokenAndContextComparisons","candidateActivated","actualLatentContextualAppliedTargets","actualExactSuffixCheckpointSha256","actualLatentAppliedIndependentSourceGroups"})if(latent.has(field))evidence.put(field,latent.get(field));out.put("latentContextExpertCompetition",evidence);}return out;
    }
    /** A zero-role projection is useful only when an independently reviewed
     * context method actually emits matching full/current original cohorts.
     * Marker-matched current-only is distinct from the old structural path. */
    private static boolean reviewedContextPair(JSONObject result,OriginalRoleContext originalContext)throws Exception{
        if(originalContext.prefix().isEmpty()||!result.optBoolean("actualIndependentlyReviewedContextOnlyProjection"))return false;
        String baseline=hash("\n[owner-language]\n"),full=hash(originalContext.prefix());if(!baseline.equals(result.optString("actualMatchedCurrentRoleBaselinePrefixSha256")))return false;
        JSONArray branches=result.optJSONArray("actualOriginalNumericalContextBranches");if(branches==null||branches.length()!=2)return false;JSONObject before=null,after=null;for(int i=0;i<branches.length();i++){JSONObject b=branches.getJSONObject(i);if(!b.optBoolean("complete"))return false;if("current-original-only".equals(b.optString("branch")))before=b;else if("exact-context-conditioned".equals(b.optString("branch")))after=b;}
        if(before==null||after==null||!baseline.equals(before.optString("actualInferencePrefixSha256"))||!full.equals(after.optString("actualInferencePrefixSha256"))||before.optJSONArray("actualOriginalContextSourcePins")==null||before.getJSONArray("actualOriginalContextSourcePins").length()!=0||after.optJSONArray("actualOriginalContextSourcePins")==null||after.getJSONArray("actualOriginalContextSourcePins").length()!=originalContext.pins().length())return false;
        JSONArray pins=after.getJSONArray("actualOriginalContextSourcePins");for(int i=0;i<pins.length();i++){JSONObject expected=new JSONObject(originalContext.pins().getJSONObject(i).toString());expected.remove("originalText");if(!ControlCognitiveTasks.requestSha256(expected).equals(ControlCognitiveTasks.requestSha256(pins.getJSONObject(i))))return false;}
        for(String[] kind:new String[][]{{"actualReviewedCausalContextQualification","actualFrozenCausalCurrentTextEvidence","actualComparableOriginalTokenCohortDigest","actualIndependentlyReviewedCausalContextCompetence"},{"actualReviewedLatentContextQualification","actualFrozenLatentCurrentTextEvidence","actualComparableOriginalTokenCohortDigest","actualIndependentlyReviewedLatentCompetence"},{"actualReviewedObservedContextQualification","actualFrozenObservedContextCurrentTextEvidence","actualComparableOriginalTokenAndRightContextCohortDigest","actualIndependentlyReviewedOriginalContextCompetence"}}){
            JSONObject a=before.optJSONObject(kind[1]),b=after.optJSONObject(kind[1]);if(result.optJSONObject(kind[0])!=null&&a!=null&&b!=null&&a.optBoolean(kind[3])&&b.optBoolean(kind[3])&&a.optString(kind[2]).matches("[a-f0-9]{64}")&&a.optString(kind[2]).equals(b.optString(kind[2]))&&a.optLong("actualCurrentOriginalTargetTokensRanked",0)>0&&a.optLong("actualCurrentOriginalTargetTokensRanked")==b.optLong("actualCurrentOriginalTargetTokensRanked")&&"all-current-original-numerical-targets".equals(a.optString("actualCurrentNumericalTargetCohortKind"))&&"all-current-original-numerical-targets".equals(b.optString("actualCurrentNumericalTargetCohortKind"))&&a.optBoolean("actualContextAssociationOnlyNotSemanticMeaning")&&b.optBoolean("actualContextAssociationOnlyNotSemanticMeaning"))return true;
        }return false;
    }
    private static JSONObject corpusSourceRequest(JSONObject scope,JSONArray sources)throws Exception{
        int profile=scope.optInt("contextualDocumentSourceProfile",1);
        JSONObject out=new JSONObject().put("sources",sources).put("contextualDocumentSourceProfile",profile);
        if(profile>=2&&profile<=9)out.put("contextualTargetBytes",scope.getInt("contextualTargetBytes")).put("contextualPrefixBytes",scope.getInt("contextualPrefixBytes"));
        else if(profile!=1)throw new SecurityException("Unknown pinned original context construction profile.");
        if(scope.has("conversationPrefixBytes"))out.put("conversationPrefixBytes",scope.getInt("conversationPrefixBytes"));
        return out;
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
            JSONObject corpus=call(kernel,request,corpusSourceRequest(scope,all),"corpus",memory,Math.max(64_000_000L,Math.multiplyExact(scope.getLong("sourceBytes"),128L)));
            if(!Boolean.TRUE.equals(corpus.opt("sourceGroupDisjoint"))||!Boolean.TRUE.equals(corpus.opt("independentPartitionsPresent")))throw new IllegalStateException("Selected sources did not yield three independent eligible partitions; unreviewed assistant turns remain context, not training targets ("+corpus.optLong("unreviewedAssistantContextOnly",0)+" omitted).");
            String pin=ControlCognitiveTasks.requestSha256(new JSONObject().put("train",corpus.getJSONArray("train")).put("selection",corpus.getJSONArray("selection")).put("heldout",corpus.getJSONArray("heldout")));
            if(checkpoint.has("corpusPin")&&!pin.equals(checkpoint.opt("corpusPin")))throw new SecurityException("Exact selected corpus changed.");
            plan=corpusPlan(corpus);
            checkpoint.put("actualOwnerLanguageSourceTargets",corpus.optLong("actualOwnerLanguageTargets",0)).put("corroboratedAssistantSourceTargets",corpus.optLong("corroboratedAssistantTargets",0)).put("actualOriginalContextualDocumentTargets",corpus.optLong("actualOriginalContextualDocumentTargets",0)).put("actualLanguagePartitionExposure",corpus.opt("actualLanguagePartitionExposure")).put("actualOriginalFitStructuralRoleLabels",corpus.opt("actualOriginalFitStructuralRoleLabels")).put("actualOriginalContextKindCountsByLanguageAndPartition",corpus.opt("actualOriginalContextKindCountsByLanguageAndPartition")).put("actualOwnerSourceCorrectionLanguageTargetsBeforeDedup",corpus.optLong("actualOwnerSourceCorrectionLanguageTargetsBeforeDedup",0)).put("actualOriginalOwnerCorrectionTargetLanguageCounts",corpus.opt("actualOriginalOwnerCorrectionTargetLanguageCounts")).put("actualOriginalOwnerCorrectionReferencesRetainedInContext",corpus.optLong("actualOriginalOwnerCorrectionReferencesRetainedInContext",0)).put("actualOriginalOwnerCorrectionReferencesDeferredByContextExtent",corpus.optLong("actualOriginalOwnerCorrectionReferencesDeferredByContextExtent",0)).put("corpusPin",pin).put("corpusPlan",plan).put("corpusPlanSha256",ControlCognitiveTasks.requestSha256(plan));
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
    private record FittingLedger(JSONArray rows,JSONArray cohortCounts){}
    /** Reopen the exact original fitting partitions of the selected native
     * succession. Selection and reserved outcomes never enter this ledger.
     * A missing historical source is an actual unresolved acquisition
     * dependency, not an opportunity to silently compare a weaker subset. */
    private static FittingLedger restoreCompleteFittingLedger(Context app,ControlCognitiveStore store,ControlCognitiveTasks tasks,ControlNativeCognition.Kernel kernel,JSONObject request,JSONObject scope,JSONObject plan,long memory)throws Exception{
        java.util.ArrayList<JSONObject[]> chain=new java.util.ArrayList<>();java.util.HashSet<String> seen=new java.util.HashSet<>();
        JSONObject currentRequest=request,currentScope=scope,currentPlan=plan;
        while(true){
            chain.add(new JSONObject[]{currentRequest,currentScope,currentPlan});JSONObject ancestor=currentScope.optJSONObject("architecturePredecessor");if(ancestor==null)break;
            String taskId=ancestor.getString("taskId");if(!seen.add(taskId))throw new SecurityException("Cumulative native fitting source lineage cycle.");
            JSONObject checked=currentPredecessor(tasks,currentScope,false),prior=tasks.task(taskId);if(checked==null||!checked.getString("checkpointSha256").equals(ancestor.opt("checkpointSha256")))throw new SecurityException("Cumulative native source predecessor changed.");
            currentRequest=prior.getJSONObject("request");currentScope=currentRequest.getJSONObject("sequenceScope");
            JSONObject stored=prior.optJSONObject("checkpoint"),nativeComputation=stored==null?null:stored.optJSONObject("nativeComputation"),checkpoint=nativeComputation==null?null:nativeComputation.optJSONObject("checkpoint");
            currentPlan=checkpoint==null?null:checkpoint.optJSONObject("corpusPlan");if(currentPlan==null)throw new IllegalStateException("E_SCOPE: original predecessor fitting ledger is no longer available");
            verifySources(app,store,currentRequest);
        }
        java.util.Collections.reverse(chain);JSONArray all=new JSONArray(),cohorts=new JSONArray();long bytes=0;
        for(JSONObject[] node:chain){JSONArray restored=restorePartition(app,store,node[0],kernel,node[1],node[2],"train",memory);if(restored.length()==0)throw new IllegalStateException("E_SCOPE: original fitting cohort empty");
            for(int i=0;i<restored.length();i++){JSONObject row=restored.getJSONObject(i);bytes=plusSat(bytes,row.toString().getBytes(StandardCharsets.UTF_8).length);if(bytes>memory/8)throw new IllegalStateException("E_RESOURCE: complete retained fitting ledger needs expanded physical memory");all.put(row);}
            cohorts.put(restored.length());
        }
        return new FittingLedger(all,cohorts);
    }
    private static JSONArray restorePartition(Context app,ControlCognitiveStore store,JSONObject request,ControlNativeCognition.Kernel kernel,JSONObject scope,JSONObject plan,String p,long memory)throws Exception{
        // Every source pin is checked, but only the currently active partition
        // enters native construction. Enforce the originally qualified ordered
        // row inventory so cross-partition duplicate exclusions remain exact.
        JSONArray selected=hydrateSelected(app,store,request,p,false);
        JSONObject partial=call(kernel,request,corpusSourceRequest(scope,selected),"corpus",memory,Math.max(16_000_000L,Math.multiplyExact(scope.getLong("sourceBytes"),128L)));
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
            row.optBoolean("contextualCandidateEvidenceQualified")&&row.optBoolean("actualAllAssessedLanguagesContextQualified",true)&&!row.optBoolean("weightsUpdated",true)&&
            !row.optBoolean("candidateActivated",true)&&row.optLong("tokens")>0;
    }
    /** A contextual ablation gain alone cannot qualify a generally weak language model. Compare a frozen candidate to a cheap source-matched statistical reference on exactly the same original target tokens. */
    private static void retainLanguageUpdateExposure(JSONObject checkpoint,JSONObject result)throws Exception{
        Object counts=result.opt("actualOriginalLanguageEncodedTargetCountsPerEpoch");if(counts instanceof JSONObject){if(checkpoint.has("actualOriginalLanguageEncodedTargetCountsPerEpoch")&&!ControlCognitiveTasks.requestSha256(checkpoint.getJSONObject("actualOriginalLanguageEncodedTargetCountsPerEpoch")).equals(ControlCognitiveTasks.requestSha256((JSONObject)counts)))throw new SecurityException("Original encoded language target inventory changed during native fitting.");checkpoint.put("actualOriginalLanguageEncodedTargetCountsPerEpoch",counts);}
        JSONArray rows=result.optJSONArray("actualEffectiveLanguageUpdateStepsThisRun");if(rows==null)return;JSONObject aggregates=checkpoint.optJSONObject("actualLanguageUpdateExposure");if(aggregates==null)aggregates=new JSONObject();
        for(int i=0;i<rows.length();i++){JSONObject row=rows.getJSONObject(i);String language=row.getString("language");JSONObject prior=aggregates.optJSONObject(language);if(prior==null)prior=new JSONObject();prior.put("supervisedTargets",Math.addExact(prior.optLong("supervisedTargets"),row.getLong("supervisedTargets"))).put("scheduledEffectiveStepSum",prior.optDouble("scheduledEffectiveStepSum",0)+row.getDouble("scheduledEffectiveStepSum")).put("actualNonzeroUpdateChunks",Math.addExact(prior.optLong("actualNonzeroUpdateChunks"),row.getLong("actualNonzeroUpdateChunks"))).put("actualAppliedEffectiveStepSum",prior.optDouble("actualAppliedEffectiveStepSum",0)+row.getDouble("actualAppliedEffectiveStepSum"));aggregates.put(language,prior);}
        checkpoint.put("actualLanguageUpdateExposure",aggregates).put("actualBalancedOriginalLanguageContribution",result.optBoolean("actualBalancedOriginalLanguageContribution"));
        JSONObject localSteps=result.optJSONObject("actualLocalSourceLearningStepAllocation");
        if(localSteps!=null){JSONObject priorLocal=checkpoint.optJSONObject("actualLocalSourceLearningStepAllocation");if(priorLocal!=null&&!ControlCognitiveTasks.requestSha256(priorLocal).equals(ControlCognitiveTasks.requestSha256(localSteps)))throw new SecurityException("Original fit-only local learning-step allocation changed during numerical learning.");checkpoint.put("actualLocalSourceLearningStepAllocation",localSteps);}
        JSONObject plan=result.optJSONObject("actualFitOnlySourceContextCurriculum");if(plan!=null){JSONObject priorPlan=checkpoint.optJSONObject("actualFitOnlySourceContextCurriculum");if(priorPlan!=null&&!ControlCognitiveTasks.requestSha256(priorPlan).equals(ControlCognitiveTasks.requestSha256(plan)))throw new SecurityException("Original fit-only source/context contribution changed during numerical learning.");checkpoint.put("actualFitOnlySourceContextCurriculum",plan);}
        JSONArray sourceContext=result.optJSONArray("actualEffectiveSourceContextStepsThisRun");JSONObject byContext=checkpoint.optJSONObject("actualSourceContextUpdateExposure");if(byContext==null)byContext=new JSONObject();if(sourceContext!=null)for(int i=0;i<sourceContext.length();i++){JSONObject row=sourceContext.getJSONObject(i);String language=row.getString("language"),kind=row.getString("contextKind");JSONObject groups=byContext.optJSONObject(language);if(groups==null)groups=new JSONObject();JSONObject prior=groups.optJSONObject(kind);if(prior==null)prior=new JSONObject();for(String metric:List.of("actualSupervisedTargets","actualNonzeroUpdateChunks"))prior.put(metric,Math.addExact(prior.optLong(metric),row.getLong(metric)));for(String metric:List.of("actualScheduledStepSum","actualAppliedStepSum"))prior.put(metric,prior.optDouble(metric,0)+row.getDouble(metric));groups.put(kind,prior);byContext.put(language,groups);}checkpoint.put("actualSourceContextUpdateExposure",byContext);
        if(result.has("actualActiveGradientTrustOptimizer")){boolean current=result.getBoolean("actualActiveGradientTrustOptimizer");if(checkpoint.has("actualActiveGradientTrustOptimizer")&&checkpoint.getBoolean("actualActiveGradientTrustOptimizer")!=current)throw new SecurityException("Native optimizer numerical policy changed during fitting.");checkpoint.put("actualActiveGradientTrustOptimizer",current);if(result.optBoolean("actualLegacyGradientMomentEstimatorRestarted"))checkpoint.put("actualLegacyGradientMomentEstimatorRestartedInCandidate",true);}
    }
    private static JSONObject compareEmpiricalReference(JSONObject candidate,JSONObject reference)throws Exception{
        JSONObject score=reference.getJSONObject("actualReferenceScore");boolean paired=reference.optBoolean("exactFrozenVocabulary")&&reference.optBoolean("exactOriginalFitInventoryRevalidated")&&reference.optBoolean("exactIndependentSourceAndTextDisjoint")&&!reference.optBoolean("candidateWeightsUsedForPrediction",true)&&candidate.getString("evaluationSourceDigest").equals(reference.getString("evaluationSourceDigest"))&&candidate.getLong("tokens")==score.getLong("tokens");
        boolean noRegression=paired&&candidate.getDouble("meanCrossEntropy")<=score.getDouble("meanCrossEntropy")&&candidate.getDouble("nextTokenAccuracy")>=score.getDouble("nextTokenAccuracy");
        boolean improved=paired&&(candidate.getDouble("meanCrossEntropy")+0.005<score.getDouble("meanCrossEntropy")||candidate.getDouble("nextTokenAccuracy")>score.getDouble("nextTokenAccuracy")+0.001);JSONArray byLanguage=new JSONArray();JSONArray a=candidate.getJSONArray("perLanguage"),b=reference.getJSONArray("perLanguage");
        for(int i=0;i<a.length();i++){JSONObject left=a.getJSONObject(i),right=null;for(int j=0;j<b.length();j++)if(left.getString("language").equals(b.getJSONObject(j).getString("language")))right=b.getJSONObject(j).getJSONObject("score");boolean qualified=right!=null&&left.getLong("tokens")==right.getLong("tokens")&&left.getDouble("meanCrossEntropy")<=right.getDouble("meanCrossEntropy")&&left.getDouble("nextTokenAccuracy")>=right.getDouble("nextTokenAccuracy");noRegression&=qualified;byLanguage.put(new JSONObject().put("language",left.getString("language")).put("measuredNonRegression",qualified).put("actualLanguageContextEvidenceQualified",left.optBoolean("actualLanguageContextEvidenceQualified",false)).put("actualContextualTargetTokens",left.optLong("contextualTargetTokens",0)));}
        return new JSONObject().put("sameOriginalTargetTokensEstablished",paired).put("allEmpiricalNonRegressionCriteriaPassed",noRegression).put("actualPredictiveImprovementOverReference",improved).put("referenceComparisonQualified",numericalEvidence(candidate)&&noRegression&&improved).put("actualPerLanguageComparison",byLanguage).put("actualReference",reference).put("ordinaryCommunicationQualified",false).put("candidateActivated",false);
    }
    /** Exact source-disjoint measured observed-context language cohorts of
     * an already reviewed model. No general understanding or activation
     * claim is derived from these masked-source likelihood measures. */
    /** Independent causal transformer preceding-context competence is
     * measured through the exact current-role ablation in both previously
     * separated original partitions. This is read-only language admission,
     * not a claim of freeform communication or observed right-context learning. */
    static JSONArray reviewedTransformerPrecedingContextQualification(JSONObject selection,JSONObject held,String pin)throws Exception{
        if(!numericalEvidence(selection)||!numericalEvidence(held)||!pin.equals(selection.optString("checkpointSha256"))||!pin.equals(held.optString("checkpointSha256"))||selection.getString("evaluationSourceDigest").equals(held.getString("evaluationSourceDigest")))return null;
        java.util.Set<String> selected=new java.util.TreeSet<>(),reserved=new java.util.TreeSet<>(),selectedGroups=new java.util.HashSet<>(),reservedGroups=new java.util.HashSet<>();
        for(int i=0;i<2;i++){
            JSONObject row=i==0?selection:held,proof=row.optJSONObject("actualCausalTransformerPrecedingContextAssessment");if(proof==null||!"asterion.control.native-transformer-preceding-context-assessment/1".equals(proof.optString("schema"))||!pin.equals(proof.optString("checkpointSha256"))||!row.getString("evaluationSourceDigest").equals(proof.optString("evaluationSourceDigest"))||!proof.optBoolean("actualMatchedOriginalPrecedingContextAndCurrentRoleAblation")||!proof.optBoolean("actualExactIndependentSourceEvidence")||!proof.optBoolean("actualCompletedAssessment")||proof.optBoolean("externalEffectsAuthorized",true)||proof.optBoolean("actualFreeformConversationEstablished",true))return null;
            JSONArray nativeQualified=proof.getJSONArray("actualQualifiedOriginalPrecedingContextLanguages"),languages=row.getJSONArray("perLanguage");java.util.Set<String> claims=new java.util.HashSet<>();for(int j=0;j<nativeQualified.length();j++)if(!claims.add(nativeQualified.getString(j)))return null;java.util.Set<String> seen=new java.util.HashSet<>();
            for(int j=0;j<languages.length();j++){JSONObject language=languages.getJSONObject(j);String code=language.getString("language");if(!seen.add(code))return null;JSONArray groups=language.getJSONArray("actualOriginalContextSourceGroups");java.util.Set<String> actual=new java.util.HashSet<>();for(int k=0;k<groups.length();k++){String group=groups.getString(k);if(!group.matches("[a-f0-9]{64}")||!actual.add(group))return null;}(i==0?selectedGroups:reservedGroups).addAll(actual);
                boolean qualified=language.optBoolean("originalSourceLanguageSpecificallyIdentified")&&language.optBoolean("actualLanguageContextEvidenceQualified")&&language.optLong("tokens",0)>=1024&&language.optLong("contextualTargetTokens",0)>=512&&actual.size()>=3&&actual.size()==language.optLong("actualIndependentContextSourceGroupCount")&&language.optLong("contextAblationTargetTokens") == language.optLong("contextualTargetTokens")&&language.optDouble("contextualCrossEntropyGain",0)>=0.05&&language.optBoolean("actualLanguageContextMetricsComplete");
                if(qualified!=claims.contains(code))return null;if(qualified)(i==0?selected:reserved).add(code);
            }
            if(!seen.containsAll(claims))return null;
        }
        if(!java.util.Collections.disjoint(selectedGroups,reservedGroups))return null;selected.retainAll(reserved);return new JSONArray(selected);
    }
    static JSONObject reviewedObservedContextQualification(JSONObject selection,JSONObject held,String pin)throws Exception{
        if(selection==null||held==null)return null;
        JSONObject a=selection.optJSONObject("actualOriginalObservedContextAssessment"),b=held.optJSONObject("actualOriginalObservedContextAssessment");
        if(a==null||b==null)return null;
        java.util.Set<String> allFit=new java.util.TreeSet<>(),allHeld=new java.util.TreeSet<>(),sa=new java.util.TreeSet<>(),sb=new java.util.TreeSet<>(),ca=new java.util.TreeSet<>(),cb=new java.util.TreeSet<>();
        for(int i=0;i<2;i++){
            JSONObject outer=i==0?selection:held,row=i==0?a:b;String partition=i==0?"selection":"heldout";
            if(!"asterion.control.frozen-original-observed-context-assessment/1".equals(row.optString("schema"))||!partition.equals(row.optString("originalPartition"))||
                !pin.equals(row.optString("exactCheckpointSha256"))||!pin.equals(outer.optString("checkpointSha256"))||!row.optString("actualObservedContextAssessmentDigest").matches("[a-f0-9]{64}")||
                !row.optString("originalEvaluationSourceDigest").equals(outer.optString("evaluationSourceDigest"))||!row.optBoolean("assessmentComplete")||!row.optBoolean("exactSourceAndTextDisjoint")||
                !row.optBoolean("actualCheckpointReceivedNativeObservedContextDerivatives")||!row.optBoolean("actualTargetWithheldFromBothDirections")||!row.optBoolean("sameFrozenNumericalDecoder")||
                row.optBoolean("weightsUpdated",true)||row.optBoolean("candidateActivated",true))return null;
            JSONArray languages=row.getJSONArray("actualPerLanguageObservedContext");java.util.Set<String> seen=new java.util.HashSet<>();for(int j=0;j<languages.length();j++){
                JSONObject language=languages.getJSONObject(j);String code=language.getString("language");if(!seen.add(code))return null;
                JSONArray groups=language.getJSONArray("actualIndependentSourceGroups");java.util.Set<String> local=new java.util.HashSet<>();for(int k=0;k<groups.length();k++){String group=groups.getString(k);if(!group.matches("[a-f0-9]{64}")||!local.add(group))return null;}
                (i==0?allFit:allHeld).addAll(local);
                if(language.optBoolean("actualOriginalObservedContextLanguageEvidenceQualified")&&language.optLong("actualObservedMaskedTargetTokens",0)>0&&local.size()>=3&&language.optDouble("actualObservedContextGain",0)>0&&!code.equals("und")&&!code.isEmpty()){
                    (i==0?sa:sb).add(code);
                    // Current retained-prefix association requires actual
                    // original preceding-context cohorts in BOTH partitions.
                    // Ordinary monolingual document continuation cannot stand
                    // in for that source evidence.
                    JSONArray contexts=outer.optJSONArray("perLanguage");boolean causal=false;if(contexts!=null)for(int k=0;k<contexts.length();k++){JSONObject context=contexts.getJSONObject(k);if(code.equals(context.optString("language"))&&context.optBoolean("actualLanguageContextEvidenceQualified")&&context.optLong("contextualTargetTokens",0)>=512)causal=true;}
                    if(causal&&language.optLong("actualOriginalPrecedingContextTargetTokens",0)>=512&&language.getJSONArray("actualOriginalPrecedingContextSourceGroups").length()>=3&&language.optDouble("actualOriginalPrecedingContextGain",0)>=0.05)(i==0?ca:cb).add(code);
                }
            }
        }
        if(a.getString("originalEvaluationSourceDigest").equals(b.getString("originalEvaluationSourceDigest"))||!java.util.Collections.disjoint(allFit,allHeld)||!a.optString("actualExactOriginalTokenAndRightContextBoundaryProfile").equals(b.optString("actualExactOriginalTokenAndRightContextBoundaryProfile")))return null;
        sa.retainAll(sb);if(sa.isEmpty())return null;ca.retainAll(cb);ca.retainAll(sa);
        return new JSONObject().put("schema","asterion.control.reviewed-observed-context-qualification/1").put("exactCheckpointSha256",pin).put("actualQualifiedOriginalLanguages",new JSONArray(sa)).put("actualQualifiedOriginalPrecedingContextLanguages",new JSONArray(ca))
            .put("selectionAssessmentDigest",a.getString("actualObservedContextAssessmentDigest")).put("heldoutAssessmentDigest",b.getString("actualObservedContextAssessmentDigest"))
            .put("selectionEvaluationSourceDigest",a.getString("originalEvaluationSourceDigest")).put("heldoutEvaluationSourceDigest",b.getString("originalEvaluationSourceDigest"))
            .put("actualOriginalSelectionAndHeldSourceDisjoint",true).put("actualOriginalMaskedTargetEvidenceOnly",true).put("candidateActivated",false).put("externalEffectsAuthorized",false);
    }
    /** Independent matched-current-role causal context competence. Keep
     * actual preceding owner-turn cohorts separate from document carry,
     * masked right context, latent experts and structural role labels. */
    static JSONObject reviewedCausalContextQualification(JSONObject selection,JSONObject held,String pin)throws Exception{
        if(selection==null||held==null||selection.optString("evaluationSourceDigest").equals(held.optString("evaluationSourceDigest")))return null;
        for(JSONObject assessment:new JSONObject[]{selection,held})if(!pin.equals(assessment.optString("checkpointSha256"))||!assessment.optBoolean("assessmentComplete")||!assessment.optBoolean("exactSourceAndTextDisjoint")||!assessment.optBoolean("actualMatchedCurrentRoleContextAblation")||!Boolean.FALSE.equals(assessment.opt("weightsUpdated"))||!Boolean.FALSE.equals(assessment.opt("candidateActivated"))||!assessment.optString("evaluationSourceDigest").matches("[a-f0-9]{64}"))return null;
        java.util.Map<String,JSONObject> a=contextKinds(selection),b=contextKinds(held);java.util.Set<String> ga=new java.util.TreeSet<>(),gb=new java.util.TreeSet<>();for(JSONObject row:a.values())ga.addAll(kindGroups(row));for(JSONObject row:b.values())gb.addAll(kindGroups(row));if(!java.util.Collections.disjoint(ga,gb))return null;
        JSONArray qualifications=new JSONArray();java.util.Set<String> languages=new java.util.TreeSet<>();for(String key:a.keySet()){
            JSONObject x=a.get(key),y=b.get(key);String kind=x.getString("contextKind");if(y==null||!kind.endsWith("|matched-current-role-baseline/1")||!(kind.startsWith("owner-utterance-in-context|")||kind.startsWith("owner-explicit-correction-in-context|")||kind.startsWith("owner-explicit-correction-with-exact-prior-owner-context|")))continue;
            java.util.Set<String> gx=kindGroups(x),gy=kindGroups(y);if(gx.size()<3||gy.size()<3||!java.util.Collections.disjoint(gx,gy)||!qualifiedCausalKind(x)||!qualifiedCausalKind(y))continue;
            String language=key.substring(0,key.indexOf(':'));languages.add(language);qualifications.put(new JSONObject().put("language",language).put("contextKind",kind).put("selectionOriginalContextSourceGroups",new JSONArray(gx)).put("heldoutOriginalContextSourceGroups",new JSONArray(gy)).put("selectionContextualTargetTokens",x.getLong("contextualTargetTokens")).put("heldoutContextualTargetTokens",y.getLong("contextualTargetTokens")).put("selectionContextualCrossEntropyGain",x.getDouble("contextualCrossEntropyGain")).put("heldoutContextualCrossEntropyGain",y.getDouble("contextualCrossEntropyGain")));
        }
        if(qualifications.length()==0)return null;
        return new JSONObject().put("schema","asterion.control.reviewed-causal-context-qualification/1").put("exactCheckpointSha256",pin).put("selectionAssessmentDigest",ControlCognitiveTasks.requestSha256(selection)).put("heldoutAssessmentDigest",ControlCognitiveTasks.requestSha256(held)).put("selectionEvaluationSourceDigest",selection.getString("evaluationSourceDigest")).put("heldoutEvaluationSourceDigest",held.getString("evaluationSourceDigest")).put("actualQualifiedOriginalPrecedingContextLanguages",new JSONArray(languages)).put("actualQualifiedOriginalMatchedContextKinds",qualifications).put("actualOriginalSelectionAndHeldSourceDisjoint",true).put("actualMatchedCurrentRoleBaseline",true).put("candidateActivated",false).put("externalEffectsAuthorized",false);
    }
    private static boolean qualifiedCausalKind(JSONObject row){long tokens=row.optLong("contextualTargetTokens",0);double gain=row.optDouble("contextualCrossEntropyGain",Double.NaN);return row.optBoolean("actualContextKindEvidenceQualified")&&tokens>=512&&row.optLong("ablatedTargetTokens",-1)==tokens&&Double.isFinite(gain)&&gain>=0.05;}
    private static java.util.Set<String> protectedObservedContextLanguages(JSONObject selection,JSONObject held,String pin)throws Exception{
        JSONObject authority=reviewedObservedContextQualification(selection,held,pin);java.util.Set<String> languages=new java.util.TreeSet<>();if(authority!=null){JSONArray rows=authority.getJSONArray("actualQualifiedOriginalLanguages");for(int i=0;i<rows.length();i++)languages.add(rows.getString(i));}return languages;
    }
    /** The observed-context objective is a distinct source understanding
     * measure, not a substitute for causal or original role competence.
     * Match exact language/source cohorts and retain every previously
     * qualified contextual representation before successor selection. */
    private static JSONObject observedContextComparison(JSONObject baseline,JSONObject challenger)throws Exception{
        JSONObject a=baseline.optJSONObject("actualOriginalObservedContextAssessment"),b=challenger.optJSONObject("actualOriginalObservedContextAssessment");
        if(a==null)return new JSONObject().put("actualObservedContextComparisonAvailable",false).put("actualObservedContextNonRegression",true).put("actualObservedContextImproved",false);
        boolean exact=b!=null&&"asterion.control.frozen-original-observed-context-assessment/1".equals(a.optString("schema"))&&a.optString("schema").equals(b.optString("schema"))&&
            a.optBoolean("assessmentComplete")&&b.optBoolean("assessmentComplete")&&a.optBoolean("exactSourceAndTextDisjoint")&&b.optBoolean("exactSourceAndTextDisjoint")&&
            !a.optBoolean("weightsUpdated",true)&&!b.optBoolean("weightsUpdated",true)&&!a.optBoolean("candidateActivated",true)&&!b.optBoolean("candidateActivated",true)&&
            baseline.getString("checkpointSha256").equals(a.optString("exactCheckpointSha256"))&&challenger.getString("checkpointSha256").equals(b.optString("exactCheckpointSha256"))&&
            a.optString("originalEvaluationSourceDigest").equals(b.optString("originalEvaluationSourceDigest"))&&baseline.getString("evaluationSourceDigest").equals(a.optString("originalEvaluationSourceDigest"))&&
            a.optString("originalPartition","").equals(b.optString("originalPartition",""))&&a.optString("actualExactOriginalTokenAndRightContextBoundaryProfile").matches("[a-f0-9]{64}")&&a.optString("actualExactOriginalTokenAndRightContextBoundaryProfile").equals(b.optString("actualExactOriginalTokenAndRightContextBoundaryProfile"))&&a.optBoolean("actualTargetWithheldFromBothDirections")&&b.optBoolean("actualTargetWithheldFromBothDirections")&&
            a.optBoolean("sameFrozenNumericalDecoder")&&b.optBoolean("sameFrozenNumericalDecoder");
        if(!exact)return new JSONObject().put("actualObservedContextComparisonAvailable",false).put("actualObservedContextNonRegression",false).put("actualObservedContextImproved",false);
        JSONArray previous=a.getJSONArray("actualPerLanguageObservedContext"),next=b.getJSONArray("actualPerLanguageObservedContext"),comparisons=new JSONArray();
        boolean preserved=previous.length()==next.length(),improved=false;java.util.Set<String> improvedLanguages=new java.util.TreeSet<>();
        for(int i=0;i<previous.length();i++){
            JSONObject old=previous.getJSONObject(i),current=null;for(int j=0;j<next.length();j++)if(old.getString("language").equals(next.getJSONObject(j).getString("language")))current=next.getJSONObject(j);
            boolean same=current!=null&&old.getLong("actualObservedMaskedTargetTokens")==current.getLong("actualObservedMaskedTargetTokens")&&
                old.getJSONArray("actualIndependentSourceGroups").toString().equals(current.getJSONArray("actualIndependentSourceGroups").toString())&&
                old.getLong("actualOriginalPrecedingContextTargetTokens")==current.getLong("actualOriginalPrecedingContextTargetTokens")&&
                old.getJSONArray("actualOriginalPrecedingContextSourceGroups").toString().equals(current.getJSONArray("actualOriginalPrecedingContextSourceGroups").toString());
            boolean oldQualified=old.optBoolean("actualOriginalObservedContextLanguageEvidenceQualified"),newQualified=same&&current.optBoolean("actualOriginalObservedContextLanguageEvidenceQualified");
            boolean precedingQualified=oldQualified&&old.optLong("actualOriginalPrecedingContextTargetTokens",0)>=512&&old.getJSONArray("actualOriginalPrecedingContextSourceGroups").length()>=3&&old.optDouble("actualOriginalPrecedingContextGain",0)>=0.05;
            boolean precedingRetained=!precedingQualified||same&&current.optDouble("actualOriginalPrecedingContextGain",Double.NEGATIVE_INFINITY)+0.005>=old.getDouble("actualOriginalPrecedingContextGain");
            boolean kept=same&&precedingRetained&&(!oldQualified||newQualified&&current.getDouble("actualObservedBidirectionalMeanCrossEntropy")<=old.getDouble("actualObservedBidirectionalMeanCrossEntropy")+0.005&&current.getDouble("actualObservedContextGain")+0.005>=old.getDouble("actualObservedContextGain"));
            boolean stronger=newQualified&&current.getDouble("actualObservedBidirectionalMeanCrossEntropy")+0.005<old.getDouble("actualObservedBidirectionalMeanCrossEntropy")&&current.getDouble("actualObservedContextGain")>old.getDouble("actualObservedContextGain")+0.005;
            preserved&=kept;improved|=stronger;if(stronger)improvedLanguages.add(old.getString("language"));comparisons.put(new JSONObject().put("language",old.getString("language")).put("sameOriginalObservedSourceCohort",same).put("actualPriorQualifiedObservedContextPreserved",kept).put("actualObservedContextImproved",stronger));
        }
        return new JSONObject().put("actualObservedContextComparisonAvailable",true).put("actualObservedContextNonRegression",preserved).put("actualObservedContextImproved",preserved&&improved).put("actualImprovedOriginalLanguages",new JSONArray(improvedLanguages)).put("perOriginalLanguage",comparisons);
    }
    private static java.util.Map<String,JSONObject> contextKinds(JSONObject assessment)throws Exception{
        java.util.Map<String,JSONObject> out=new java.util.TreeMap<>();if(assessment==null)return out;JSONArray languages=assessment.optJSONArray("actualContextKindMeasuresByLanguage");if(languages==null)return out;
        for(int i=0;i<languages.length();i++){JSONObject language=languages.getJSONObject(i);if(!language.optBoolean("originalSourceLanguageSpecificallyIdentified"))continue;JSONArray rows=language.getJSONArray("actualOriginalContextKinds");for(int j=0;j<rows.length();j++){JSONObject row=rows.getJSONObject(j);String kind=row.getString("contextKind"),key=language.getString("language")+":"+kind;if(out.put(key,row)!=null)throw new SecurityException("Repeated original context provenance scope.");}}
        return out;
    }
    private static java.util.Set<String> kindGroups(JSONObject row)throws Exception{
        java.util.Set<String> groups=new java.util.TreeSet<>();JSONArray original=row.optJSONArray("actualOriginalContextSourceGroups");if(original!=null)for(int i=0;i<original.length();i++){String v=original.getString(i);if(!v.matches("[a-f0-9]{64}")||!groups.add(v))throw new SecurityException("Invalid native original context source identity.");}if(original!=null&&groups.size()!=row.optLong("actualIndependentContextSourceGroupCount",-1))throw new SecurityException("Original context group extent changed.");return groups;
    }
    static java.util.Set<String> protectedOriginalContextKinds(JSONObject selection,JSONObject held,String pin)throws Exception{
        java.util.Set<String> out=new java.util.TreeSet<>();if(!numericalEvidence(selection)||!numericalEvidence(held)||!pin.equals(selection.optString("checkpointSha256"))||!pin.equals(held.optString("checkpointSha256"))||selection.getString("evaluationSourceDigest").equals(held.getString("evaluationSourceDigest")))return out;
        java.util.Map<String,JSONObject> a=contextKinds(selection),b=contextKinds(held);for(String key:a.keySet()){JSONObject x=a.get(key),y=b.get(key);if(y==null||!x.optBoolean("actualContextKindEvidenceQualified")||!y.optBoolean("actualContextKindEvidenceQualified"))continue;java.util.Set<String> gx=kindGroups(x),gy=kindGroups(y);if(!java.util.Collections.disjoint(gx,gy))continue;
            // Legacy exact Work assessments did not expose per-kind group
            // hashes. Their independently admitted partition scopes remain
            // protected, but may not establish a new scoped successor.
            out.add(key);
        }return out;
    }
    private static JSONObject compareOriginalContextKinds(JSONObject base,JSONObject candidate)throws Exception{
        java.util.Map<String,JSONObject> a=contextKinds(base),b=contextKinds(candidate);java.util.Set<String> coverage=new java.util.TreeSet<>(),improvements=new java.util.TreeSet<>(),regressions=new java.util.TreeSet<>();
        for(String key:a.keySet()){JSONObject x=a.get(key),y=b.get(key);boolean same=y!=null&&x.optLong("contextualTargetTokens",-1)==y.optLong("contextualTargetTokens",-2)&&x.optLong("ablatedTargetTokens",-1)==y.optLong("ablatedTargetTokens",-2)&&x.optLong("actualIndependentContextSourceGroupCount",-1)==y.optLong("actualIndependentContextSourceGroupCount",-2);
            java.util.Set<String> gx=kindGroups(x),gy=y==null?java.util.Collections.emptySet():kindGroups(y);same&=gx.isEmpty()||gy.isEmpty()||gx.equals(gy);if(same)coverage.add(key);boolean old=x.optBoolean("actualContextKindEvidenceQualified"),now=y!=null&&y.optBoolean("actualContextKindEvidenceQualified");if(old&&(!same||!now||y.optDouble("contextualCrossEntropyGain",Double.NEGATIVE_INFINITY)+0.005<x.optDouble("contextualCrossEntropyGain",Double.POSITIVE_INFINITY)))regressions.add(key);
            if(same&&now&&!gx.isEmpty()&&gx.equals(gy)&&(!old||y.optDouble("contextualCrossEntropyGain",Double.NEGATIVE_INFINITY)>x.optDouble("contextualCrossEntropyGain",Double.POSITIVE_INFINITY)+0.005))improvements.add(key);
        }return new JSONObject().put("actualMatchedOriginalContextKinds",new JSONArray(coverage)).put("actualNewlyQualifiedOrImprovedContextKinds",new JSONArray(improvements)).put("actualOriginalContextKindRegressions",new JSONArray(regressions)).put("actualMeasuredContextKindNonRegression",regressions.isEmpty());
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
        return observedContextComparison(baseline,challenger).optBoolean("actualObservedContextNonRegression")&&compareOriginalContextKinds(baseline,challenger).optBoolean("actualMeasuredContextKindNonRegression");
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
    private static String denseFormat(JSONObject checkpoint){return checkpoint.optString("checkpointFormat","ASTSEQ01-f32");}
    /** A recoverable Transformer preference revision uses its own exact wire
     * format. Reopen the admitted dense model identity instead of relabeling
     * its bytes as a historical checkpoint format. */
    private static String exactTransformerDenseFormat(String packed){
        if(packed==null||packed.length()<12)throw new SecurityException("Missing exact native transformer checkpoint header.");
        byte[] prefix=android.util.Base64.decode(packed.substring(0,12),android.util.Base64.DEFAULT);
        String magic=new String(prefix,0,8,java.nio.charset.StandardCharsets.US_ASCII);
        if(!magic.equals("ASTTRF01")&&!magic.equals("ASTTRF02")&&!magic.equals("ASTTRF03")&&!magic.equals("ASTTRF06")&&!magic.equals("ASTTRF07")&&!magic.equals("ASTTRF08"))throw new SecurityException("Unrecognized exact native transformer checkpoint format.");
        return magic+"-f32";
    }
    private static String precisionFormat(JSONObject checkpoint,boolean mixed){String dense=denseFormat(checkpoint);if(!dense.endsWith("-f32"))throw new SecurityException("Frozen dense candidate packed format changed.");return dense.substring(0,dense.length()-4)+(mixed?"-mixed-int8-f32-block64":"-int8-block64");}
    private static long mixedPrecisionWork(JSONObject configuration,JSONArray rows)throws Exception{
        long d=configuration.getLong("width"),depth=configuration.getLong("depth"),vocab=configuration.getLong("vocabulary"),heads=configuration.getLong("attention_heads"),ctx=configuration.getLong("context");
        long output=vocab+(configuration.optBoolean("factored_output")?outputGroupCount(configuration,vocab):0),token=plusSat(timesSat(output,d),timesSat(2*depth,d*d));
        if(configuration.optBoolean("gated_memory"))token=plusSat(token,timesSat(12*depth,d));
        if(configuration.optBoolean("normalized_recurrent"))token=plusSat(token,timesSat(12*depth,d));
        if(heads>0)token=plusSat(token,plusSat(4*d*d,plusSat(timesSat(4*ctx,d),timesSat(4*ctx,heads))));
        token=plusSat(token,d+timesSat(32,d));long bytes=0;
        for(int i=0;i<rows.length();i++){JSONObject row=rows.getJSONObject(i);bytes=plusSat(bytes,2L+row.optString("prefix").getBytes(StandardCharsets.UTF_8).length+row.optString("text").getBytes(StandardCharsets.UTF_8).length);}
        return Math.max(adaptiveQuantum(configuration,false),plusSat(timesSat(timesSat(bytes,Math.max(1,token)),4),plusSat(timesSat(parameterCount(configuration),32),timesSat(timesSat(bytes,Math.max(1,vocab)),4))));
    }
    private static JSONObject precisionRetainDense(ControlCognitiveTasks.Execution execution,JSONObject envelope,JSONObject checkpoint,String reason)throws Exception{
        checkpoint.remove("precisionPacked");checkpoint.remove("precisionMixedPending");checkpoint.remove("precisionSha256");
        checkpoint.put("precisionDecision",new JSONObject().put("state",reason).put("selectedFormat",denseFormat(checkpoint)).put("selectedCheckpointSha256",checkpoint.getString("checkpointSha256")).put("candidateActivated",false));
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
            if(!precisionFormat(checkpoint,true).equals(result.optString("checkpointFormat"))||!result.optBoolean("inferenceOnly")||pin.length()!=64||payload.length()>=checkpoint.getString("checkpointPacked").length()||!checkpoint.getString("checkpointSha256").equals(result.optString("predecessorCheckpointSha256")))throw new SecurityException("Mixed precision candidate identity or memory benefit changed.");
            result.remove("checkpointPacked");checkpoint.put("precisionMixedCalibration",result).put("precisionPacked",payload).put("precisionSha256",pin).put("precisionFormat",result.getString("checkpointFormat"));checkpoint.remove("precisionMixedPending");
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
            if(scope.optBoolean("learnObservedBidirectionalContext"))query.put("compareObservedContextRepresentation",true).put("originalPartition","heldout");
            if(checkpoint.has(key+"Cursor"))query.put("assessmentCursor",checkpoint.getJSONObject(key+"Cursor")).put("assessmentCursorSha256",checkpoint.getString(key+"CursorSha256"));
            long work=Math.max(adaptiveQuantum(cfg,false),checkpoint.optLong(key+"MinimumNextWork",0));JSONObject result=call(kernel,request,query,"assess",memory,work);
            if(result.optBoolean("weightsUpdated",true)||result.optBoolean("candidateActivated",true))throw new SecurityException("Frozen mixed context assessment altered candidate.");verifySources(app,store,request);
            if(!result.optBoolean("assessmentComplete")){long minimum=result.optLong("minimumNextWork",0);String digest=result.getString("assessmentCursorSha256");if(minimum<1||digest.length()!=64||result.optLong("assessmentTokensProcessedThisGrant",0)<=0&&minimum<=work)throw new SecurityException("Mixed context assessment made no progress.");checkpoint.put(key+"Cursor",result.getJSONObject("assessmentCursor")).put(key+"CursorSha256",digest).put(key+"MinimumNextWork",minimum);return precisionYield(execution,envelope,checkpoint,"mixed-precision-held-context-assessment-checkpointed");}
            checkpoint.put(key+"Assessment",result);checkpoint.remove(key+"Cursor");checkpoint.remove(key+"CursorSha256");checkpoint.remove(key+"MinimumNextWork");
            if(!noPrecisionRegression(checkpoint.getJSONObject("heldoutAssessment"),result))return precisionRetainDense(execution,envelope,checkpoint,"dense-retained-mixed-context-gain-regression");
            return precisionYield(execution,envelope,checkpoint,"mixed-precision-held-context-assessment-completed");
        }
        checkpoint.put("precisionDecision",new JSONObject().put("state","mixed-precision-independently-qualified-compact-candidate-selected").put("selectedFormat",checkpoint.optString("precisionFormat",precisionFormat(checkpoint,true))).put("selectedCheckpointSha256",checkpoint.getString("precisionSha256")).put("recoverableDensePredecessorSha256",checkpoint.getString("checkpointSha256")).put("retainedPredecessorCount",1).put("actualIndependentExactBehaviorCompetition",checkpoint.getJSONObject("precisionMixedIndependentComparison")).put("packedTransportReductionBytes",checkpoint.getString("checkpointPacked").length()-checkpoint.getString("precisionPacked").length()).put("numericalAssessmentOnly",true).put("candidateActivated",false));
        return precisionYield(execution,envelope,checkpoint,"mixed-precision-selection-complete");
    }
    private static JSONObject precisionTrial(Context app,ControlCognitiveStore store,JSONObject request,ControlCognitiveTasks.Execution execution,ControlNativeCognition.Kernel kernel,JSONObject scope,JSONObject corpus,JSONObject envelope,JSONObject checkpoint,long memory)throws Exception{
        if(checkpoint.has("precisionDecision"))return null;
        if(!numericalEvidence(checkpoint.optJSONObject("selectionAssessment"))||!numericalEvidence(checkpoint.optJSONObject("heldoutAssessment"))){
            checkpoint.put("precisionDecision",new JSONObject().put("state","skipped-unqualified-dense-baseline").put("selectedFormat",denseFormat(checkpoint)).put("selectedCheckpointSha256",checkpoint.getString("checkpointSha256")));
            return precisionYield(execution,envelope,checkpoint,"precision-not-warranted");
        }
        if(checkpoint.optBoolean("precisionMixedPending")||checkpoint.has("precisionMixedCalibration"))return mixedPrecisionTrial(app,store,request,execution,kernel,scope,corpus,envelope,checkpoint,memory);
        if(!checkpoint.has("precisionPacked")){
            JSONObject packed=call(kernel,request,new JSONObject().put("checkpointPacked",checkpoint.getString("checkpointPacked")).put("checkpointSha256",checkpoint.getString("checkpointSha256")).put("quantizeInt8",true),"pack",memory,adaptiveQuantum(scope.getJSONObject("configuration"),false));
            if(!precisionFormat(checkpoint,false).equals(packed.optString("checkpointFormat"))||!packed.optBoolean("inferenceOnly")||packed.optBoolean("candidateActivated",true)||
                packed.getLong("parameterCount")!=checkpoint.getLong("parameterCount"))throw new SecurityException("Precision trial did not produce the same frozen candidate.");
            if(packed.getString("checkpointPacked").length()>=checkpoint.getString("checkpointPacked").length()){
                checkpoint.put("precisionDecision",new JSONObject().put("state","skipped-no-storage-benefit").put("selectedFormat",denseFormat(checkpoint)).put("selectedCheckpointSha256",checkpoint.getString("checkpointSha256")));
                return precisionYield(execution,envelope,checkpoint,"precision-no-benefit");
            }
            verifySources(app,store,request);checkpoint.put("precisionPacked",packed.getString("checkpointPacked")).put("precisionSha256",packed.getString("checkpointSha256")).put("precisionFormat",packed.getString("checkpointFormat"));
            return precisionYield(execution,envelope,checkpoint,"precision-candidate-awaiting-selection");
        }
        for(String partition:List.of("selection","heldout")){
            String key="precision"+partition;
            if(checkpoint.has(key+"Assessment"))continue;
            JSONObject query=new JSONObject().put("rows",corpus.getJSONArray(partition)).put("checkpointPacked",checkpoint.getString("precisionPacked")).put("checkpointSha256",checkpoint.getString("precisionSha256"));
            if(scope.optBoolean("learnObservedBidirectionalContext"))query.put("compareObservedContextRepresentation",true).put("originalPartition",partition);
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
                checkpoint.put("precisionDecision",new JSONObject().put("state","dense-retained-precision-regression").put("failedPartition",partition).put("selectedFormat",denseFormat(checkpoint)).put("selectedCheckpointSha256",checkpoint.getString("checkpointSha256")));
                return precisionYield(execution,envelope,checkpoint,"precision-rejected");
            }
            return precisionYield(execution,envelope,checkpoint,key+"-completed");
        }
        checkpoint.put("precisionDecision",new JSONObject().put("state","compact-inference-candidate-selected").put("selectedFormat",checkpoint.optString("precisionFormat",precisionFormat(checkpoint,false))).put("selectedCheckpointSha256",checkpoint.getString("precisionSha256")).put("recoverableDensePredecessorSha256",checkpoint.getString("checkpointSha256")).put("retainedPredecessorCount",1).put("packedTransportReductionBytes",checkpoint.getString("checkpointPacked").length()-checkpoint.getString("precisionPacked").length()).put("numericalAssessmentOnly",true).put("candidateActivated",false));
        return precisionYield(execution,envelope,checkpoint,"precision-selection-complete");
    }
    static JSONObject run(Context app,ControlCognitiveStore store,ControlCognitiveTasks tasks,JSONObject request,ControlCognitiveTasks.Execution execution,ControlNativeCognition.Kernel kernel)throws Exception{
        JSONObject admittedScope=request.getJSONObject("sequenceScope");long admittedBytes=Math.max(admittedScope.getLong("sourceBytes"),admittedScope.optLong("resourceSourceBytes",0));JSONObject admittedConfig=admittedScope.getJSONObject("configuration");
        long memory=nativeReservation(admittedConfig,admittedBytes),managed=managedReservation(admittedConfig,admittedBytes),total=add(memory,managed);
        long ownerAdmitted=request.optLong("memory_bytes",0);
        if(ownerAdmitted<total)throw new IllegalStateException("Insufficient admitted native and transport memory for sequence Work.");
        JSONObject scope=request.getJSONObject("sequenceScope"),envelope=execution.checkpoint(),nativeWork=envelope.optJSONObject("nativeComputation");JSONObject checkpoint=nativeWork==null?new JSONObject():nativeWork.getJSONObject("checkpoint");
        // A real native allocation blocker is not a request for more
        // compute. Preserve the completed durable cursor and grow only
        // the needed native reservation within the already reviewed
        // physical and managed envelope. Cached model memory is not
        // counted a second time against the currently available growth.
        long minimumFitMemory=checkpoint.optBoolean("fitComplete")?checkpoint.optBoolean("originalConsolidationRequired")&&!checkpoint.optBoolean("originalConsolidationComplete")?Math.max(0,checkpoint.optLong("actualOriginalConsolidationMinimumMemory",0)):0:Math.max(0,checkpoint.optLong("actualNativeFitMinimumNextMemory",0));
        if(minimumFitMemory>memory){
            long admittedNativeLimit=ownerAdmitted-managed,extra=minimumFitMemory-memory;
            if(minimumFitMemory>admittedNativeLimit||extra>physicalModelBudget(app,true))throw new IllegalStateException("Native adaptive fit requires "+minimumFitMemory+" bytes for its next actual source span; the completed original checkpoint remains retained. Renew the physical memory reservation rather than increasing work.");
            memory=minimumFitMemory;
        }
        JSONObject predecessor=currentPredecessor(tasks,scope,false);checkpoint.put("architecturePredecessorRequired",predecessor!=null);checkpoint.put("empiricalReferenceRequired",scope.optBoolean("empiricalReferenceRequired",false));checkpoint.put("originalConsolidationRequired",transformer(admittedConfig)&&consolidationTargets(admittedConfig)>0);
        JSONObject corpus=restoreCorpus(app,store,request,kernel,scope,checkpoint,memory);
        String corpusPin=checkpoint.getString("corpusPin");
        if(predecessor!=null&&!checkpoint.has("architectureUpgradeReceipt")){
            JSONObject prior=currentPredecessor(tasks,scope,true);
            long work=Math.max(adaptiveQuantum(scope.getJSONObject("configuration"),true),parameterCount(scope.getJSONObject("configuration"))*3);
            if("transformer-selective-source-acquisition".equals(scope.optString("architectureUpgradeKind"))){
                String priorSha=prior.getString("checkpointSha256");checkpoint.put("checkpointPacked",prior.getString("checkpointPacked")).put("checkpointSha256",priorSha).put("checkpointFormat",exactTransformerDenseFormat(prior.getString("checkpointPacked")));
                checkpoint.put("architectureUpgradeReceipt",new JSONObject().put("state","exact-incumbent-opened-for-isolated-transformer-source-acquisition").put("predecessorCheckpointSha256",priorSha).put("priorValidatedRevisionUnchanged",true).put("candidateActivated",false));verifySources(app,store,request);currentPredecessor(tasks,scope,false);envelope.put("nativeComputation",new JSONObject().put("checkpoint",checkpoint));execution.checkpointCompletedQuantum(envelope);execution.yieldNativeQuantum();return new JSONObject().put("objectiveComplete",false).put("continuationInTaskCheckpoint",true).put("state","exact-transformer-incumbent-preserved-for-selective-acquisition").put("candidateActivated",false);
            }
            if("selective-source-acquisition".equals(scope.optString("architectureUpgradeKind"))){
                String priorPacked=prior.getString("checkpointPacked"),priorSha=prior.getString("checkpointSha256");
                byte[] magic=android.util.Base64.decode(priorPacked.substring(0,Math.min(priorPacked.length(),16)),android.util.Base64.DEFAULT);
                boolean sourceExpert=magic.length>8&&(magic[8]&255)>=6;JSONObject extraction=null;
                if(sourceExpert){extraction=call(kernel,request,new JSONObject().put("checkpointPacked",priorPacked).put("checkpointSha256",priorSha).put("exactCurrentNumericalComponentWithoutExpertRequested",true),"discard_context_expert",memory,work);
                    if(!java.util.Set.of("exact-numerical-predecessor-restored","exact-current-numerical-component-without-expert").contains(extraction.optString("state"))||extraction.optBoolean("candidateActivated",true))throw new SecurityException("Native cumulative numerical acquisition could not preserve the source expert predecessor.");
                    checkpoint.put("checkpointPacked",extraction.getString("checkpointPacked")).put("checkpointSha256",extraction.getString("checkpointSha256"));extraction.remove("checkpointPacked");
                }else checkpoint.put("checkpointPacked",priorPacked).put("checkpointSha256",priorSha);
                checkpoint.put("architectureUpgradeReceipt",new JSONObject().put("state","exact-incumbent-opened-for-isolated-selective-source-acquisition").put("predecessorCheckpointSha256",priorSha).put("actualPriorSourceExpertRetainedInExactIncumbent",sourceExpert).put("actualExactNumericalComponentExtraction",extraction).put("priorValidatedRevisionUnchanged",true).put("candidateActivated",false));
                verifySources(app,store,request);currentPredecessor(tasks,scope,false);envelope.put("nativeComputation",new JSONObject().put("checkpoint",checkpoint));execution.checkpointCompletedQuantum(envelope);execution.yieldNativeQuantum();
                return new JSONObject().put("objectiveComplete",false).put("continuationInTaskCheckpoint",true).put("state","exact-incumbent-preserved-for-selective-acquisition").put("candidateActivated",false);
            }
            boolean adaptive="adaptive-optimizer".equals(scope.optString("architectureUpgradeKind")),normalized="normalized-recurrence".equals(scope.optString("architectureUpgradeKind"));
            JSONObject evolved=call(kernel,request,new JSONObject().put("checkpointPacked",prior.getString("checkpointPacked")).put("checkpointSha256",prior.getString("checkpointSha256")).put("checkpointFormat","packed-f32"),normalized?"prepare_normalized_recurrent_upgrade":adaptive?"prepare_optimizer_upgrade":"prepare_memory_upgrade",memory,work);
            JSONObject actualPriorConfiguration=new JSONObject(prior.getJSONObject("configuration").toString());long observedVocabulary=evolved.optLong("actualNativeVocabularyPieces",0);
            boolean vocabularyBound=observedVocabulary>0&&observedVocabulary<=actualPriorConfiguration.optLong("vocabulary");if(vocabularyBound)actualPriorConfiguration.put("vocabulary",observedVocabulary);
            boolean exactKind=normalized?"predecessor-preserving-normalized-recurrent-candidate".equals(evolved.optString("state"))&&evolved.optBoolean("actualRecurrentActivationNormalizationEnabled")&&evolved.optBoolean("actualNormalizedCausalAndObservedContextDerivativeShared")&&vocabularyBound&&evolved.optLong("originalLearnedCoefficientsPreserved")==parameterCount(actualPriorConfiguration):adaptive?"predecessor-preserving-adaptive-optimizer-candidate".equals(evolved.optString("state"))&&evolved.optBoolean("newAdaptivePreconditionerHistoryInitialized")&&evolved.optLong("originalLearnedCoefficientsPreserved")==parameterCount(prior.getJSONObject("configuration")):"native-memory-architecture-upgrade-candidate".equals(evolved.optString("state"))&&evolved.optLong("newUntrainedGateCoefficients")>0;
            if(!exactKind||!predecessor.getString("checkpointSha256").equals(evolved.optString("predecessorCheckpointSha256"))||!evolved.optBoolean("priorValidatedRevisionUnchanged")||evolved.optBoolean("candidateActivated",true))throw new SecurityException("Native architecture upgrade did not preserve the exact predecessor.");
            verifySources(app,store,request);currentPredecessor(tasks,scope,false);
            checkpoint.put("checkpointPacked",evolved.getString("checkpointPacked")).put("checkpointSha256",evolved.getString("checkpointSha256"));
            evolved.remove("checkpointPacked");checkpoint.put("architectureUpgradeReceipt",evolved);
            envelope.put("nativeComputation",new JSONObject().put("checkpoint",checkpoint));execution.checkpointCompletedQuantum(envelope);execution.yieldNativeQuantum();
            return new JSONObject().put("objectiveComplete",false).put("continuationInTaskCheckpoint",true).put("state","predecessor-preserving-memory-architecture-prepared").put("candidateActivated",false);
        }
        if(!checkpoint.optBoolean("fitComplete")){
            JSONObject fitConfig=new JSONObject(scope.getJSONObject("configuration").toString());if(scope.optBoolean("originalStructuralRoleCapacityAdmitted")){
                JSONArray labels=checkpoint.getJSONArray("actualOriginalFitStructuralRoleLabels");java.util.TreeSet<String> union=new java.util.TreeSet<>();
                for(int i=0;i<labels.length();i++)union.add(labels.getString(i));
                if(predecessor!=null){JSONArray old=predecessor.optJSONArray("actualOriginalStructuralRoleInventory");if(old!=null)for(int i=0;i<old.length();i++)union.add(old.getString(i));}
                int capacity=fitConfig.getInt("structural_role_classes");if(labels.length()==0||union.size()>capacity)throw new IllegalStateException("Exact original fitting and incumbent structural role union does not fit the reviewed physical capacity.");
                fitConfig.put("structural_role_classes",union.size());checkpoint.put("actualOriginalStructuralRoleConfiguration",fitConfig).put("actualOriginalStructuralRoleInventory",new JSONArray(union));
            }else if(predecessor!=null&&predecessor.optJSONArray("actualOriginalStructuralRoleInventory")!=null){checkpoint.put("actualOriginalStructuralRoleConfiguration",fitConfig).put("actualOriginalStructuralRoleInventory",predecessor.getJSONArray("actualOriginalStructuralRoleInventory"));}
            JSONObject fit=new JSONObject().put("rows",corpus.getJSONArray("train")).put("config",fitConfig).put("balanceOriginalLanguageContribution",scope.optBoolean("balanceOriginalLanguageContribution",false)).put("epochs",scope.getLong("epochs")).put("learningRate",scope.getDouble("learningRate")).put("checkpointFormat","packed-f32");
            if(transformer(fitConfig)&&predecessor!=null)fit.put("beginFreshOriginalAcquisition",true);
            if(scope.has("adaptiveContiguousTrainingSpan"))fit.put("adaptiveContiguousTrainingSpan",scope.getBoolean("adaptiveContiguousTrainingSpan"));
            if(scope.has("learnObservedBidirectionalContext"))fit.put("learnObservedBidirectionalContext",scope.getBoolean("learnObservedBidirectionalContext"));
            for(String field:List.of("balanceOriginalSourceContextContribution","adaptiveActiveGradientTrust","locallyStableSourceLearningSteps"))if(scope.has(field))fit.put(field,scope.getBoolean(field));
            if(checkpoint.has("checkpointPacked"))fit.put("checkpointPacked",checkpoint.getString("checkpointPacked")).put("checkpointSha256",checkpoint.getString("checkpointSha256"));
            long quantum=Math.max(Math.max(adaptiveQuantum(scope.getJSONObject("configuration"),true),checkpoint.optLong("actualNativeFitMinimumNextWork",0)),checkpoint.optLong("actualNativeFitSuggestedNextWork",0));if(!checkpoint.has("checkpointPacked")){long bytes=Math.max(scope.getLong("sourceBytes"),scope.optLong("resourceSourceBytes",0));quantum=Math.max(quantum,add(mul(bytes,320),mul(parameterCount(admittedConfig),8),mul(admittedConfig.getLong("vocabulary"),96)));}JSONObject result=null;
            if(checkpoint.optBoolean("actualNativeFitStateCacheRetained")&&checkpoint.has("checkpointSha256")&&checkpoint.has("nativeFitSourceRowsPin")&&checkpoint.has("nativeFitTransportCachePin")){
                // The exact host Work checkpoint remains encrypted/durable. A
                // trusted current source review can reuse its native resident
                // state without sending the entire prior/corpus across JNI.
                JSONObject compact=new JSONObject().put("config",fit.getJSONObject("config")).put("balanceOriginalLanguageContribution",fit.getBoolean("balanceOriginalLanguageContribution")).put("epochs",fit.getLong("epochs")).put("learningRate",fit.getDouble("learningRate")).put("checkpointFormat","packed-f32").put("checkpointSha256",checkpoint.getString("checkpointSha256")).put("nativeFitSourceRowsPin",checkpoint.getString("nativeFitSourceRowsPin")).put("nativeFitTransportCachePin",checkpoint.getString("nativeFitTransportCachePin"));
                if(fit.has("adaptiveContiguousTrainingSpan"))compact.put("adaptiveContiguousTrainingSpan",fit.getBoolean("adaptiveContiguousTrainingSpan"));
                if(fit.has("learnObservedBidirectionalContext"))compact.put("learnObservedBidirectionalContext",fit.getBoolean("learnObservedBidirectionalContext"));
                for(String field:List.of("balanceOriginalSourceContextContribution","adaptiveActiveGradientTrust","locallyStableSourceLearningSteps"))if(fit.has(field))compact.put(field,fit.getBoolean(field));
                try{result=call(kernel,request,compact,"fit_cached",memory,quantum);}catch(IllegalStateException error){if(error.getMessage()==null||!error.getMessage().contains("E_CURSOR_CACHE_MISS:"))throw error;}
            }
            if(result==null)result=call(kernel,request,fit,"fit_cached",memory,quantum);
            long replayed=result.optLong("actualOriginalSourcePrefixReplayTokensThisRun",0),rebased=result.optLong("actualOriginalSourcePrefixRebasesThisRun",0),minimum=result.optLong("actualNativeFitMinimumNextWork",0);
            long requiredMemory=Math.max(0,result.optLong("actualNativeFitMinimumNextMemory",0)),suggestedWork=Math.max(0,result.optLong("actualNativeFitSuggestedNextWork",0));
            boolean memoryBlocked=requiredMemory>memory;
            boolean actualProgress=result.optLong("consumedTokensThisRun")>0||replayed>0;
            boolean renewable=!actualProgress&&result.optBoolean("trainingInterruptedByWorkGrant")&&result.optBoolean("actualWeightConsistentSourceCarryThisRun")&&(minimum>0||memoryBlocked);
            if(!Boolean.FALSE.equals(result.opt("candidateActivated"))||(!actualProgress&&!renewable))throw new SecurityException("Native fit lacks actual progress, a renewable source-prefix grant, or attempted activation.");
            if(renewable&&!memoryBlocked)minimum=Math.max(minimum,plusSat(quantum,Math.max(1,minimum)));
            checkpoint.put("actualNativeFitMinimumNextWork",minimum)
                .put("actualNativeFitMinimumNextMemory",requiredMemory)
                .put("actualNativeFitSuggestedNextWork",suggestedWork)
                .put("actualNativeFitCurrentReservationBytes",memory)
                .put("actualAdaptiveContiguousTrainingSpan",result.optBoolean("actualAdaptiveContiguousTrainingSpan"))
                .put("actualLongestDifferentiableSourceSpan",Math.max(checkpoint.optLong("actualLongestDifferentiableSourceSpan"),result.optLong("actualLongestDifferentiableSourceSpanThisRun")))
                .put("actualSpansLongerThanAttentionWindow",plusSat(checkpoint.optLong("actualSpansLongerThanAttentionWindow"),result.optLong("actualSpansLongerThanAttentionWindowThisRun")))
                .put("actualForwardOnlyOriginalPrefixTokens",plusSat(checkpoint.optLong("actualForwardOnlyOriginalPrefixTokens"),result.optLong("actualForwardOnlyOriginalPrefixTokensThisRun")))
                .put("actualWeightConsistentSourceCarry",result.optBoolean("actualWeightConsistentSourceCarryThisRun"))
                .put("actualOriginalSourcePrefixReplayTokens",plusSat(checkpoint.optLong("actualOriginalSourcePrefixReplayTokens"),replayed))
                .put("actualOriginalSourcePrefixRebases",plusSat(checkpoint.optLong("actualOriginalSourcePrefixRebases"),rebased));
            verifySources(app,store,request);retainLanguageUpdateExposure(checkpoint,result);
            if(result.has("actualLearnObservedBidirectionalContextObjective")){
                checkpoint.put("actualLearnObservedBidirectionalContextObjective",result.optBoolean("actualLearnObservedBidirectionalContextObjective"));
                for(String metric:List.of("actualObservedContextTargets","actualObservedContextDerivativeTargets","actualObservedContextRecurrentReverseSteps","actualObservedContextRoleDerivativeTargets"))
                    checkpoint.put(metric,Math.addExact(checkpoint.optLong(metric,0),result.optLong(metric+"ThisRun",0)));
                JSONArray exposure=result.optJSONArray("actualObservedContextFitExposureByOriginalLanguageThisRun");JSONObject retained=checkpoint.optJSONObject("actualObservedContextFitExposureByOriginalLanguage");if(retained==null)retained=new JSONObject();
                if(exposure!=null)for(int i=0;i<exposure.length();i++){JSONObject row=exposure.getJSONObject(i);String language=row.getString("language");JSONObject prior=retained.optJSONObject(language);if(prior==null)prior=new JSONObject();for(String metric:List.of("actualObservedContextTargets","actualDerivativeTargets","actualRecurrentReverseSteps","actualRoleDerivativeTargets","actualOriginalPrecedingContextTargets","actualOriginalPrecedingContextDerivativeTargets"))prior.put(metric,Math.addExact(prior.optLong(metric,0),row.getLong(metric)));prior.put("actualObservedTargetLossSum",prior.optDouble("actualObservedTargetLossSum",0)+row.getDouble("actualObservedTargetLossSum"));retained.put(language,prior);}
                checkpoint.put("actualObservedContextFitExposureByOriginalLanguage",retained);
            }
            checkpoint.put("corpusPin",corpusPin).put("checkpointPacked",result.getString("checkpointPacked")).put("checkpointSha256",result.getString("checkpointSha256")).put("checkpointFormat",result.optString("checkpointFormat","ASTSEQ01-f32")).put("parameterCount",result.getLong("parameterCount")).put("fitComplete",!result.optBoolean("trainingInterruptedByWorkGrant")).put("trainedTokens",checkpoint.optLong("trainedTokens")+result.optLong("trainedTokensThisRun")).put("evaluatedTargetTokens",checkpoint.optLong("evaluatedTargetTokens")+result.optLong("evaluatedTargetTokensThisRun",result.optLong("trainedTokensThisRun"))).put("confidentTargetsWithoutGradient",checkpoint.optLong("confidentTargetsWithoutGradient")+result.optLong("confidentTargetsWithoutGradientThisRun")).put("zeroGradientReverseStepsSkipped",checkpoint.optLong("zeroGradientReverseStepsSkipped")+result.optLong("zeroGradientReverseStepsSkipped")).put("selectiveTargetProbability",result.optDouble("selectiveTargetProbability",0.0)).put("actualExactNativeFitStateReuseQuanta",checkpoint.optLong("actualExactNativeFitStateReuseQuanta")+(result.optBoolean("actualExactNativeFitStateReusedWithoutCheckpointDecodeOrSourceReparse")?1:0)).put("actualNativeFitStateCacheRetained",result.optBoolean("actualNativeFitStateCacheRetained"));if(result.has("nativeFitSourceRowsPin"))checkpoint.put("nativeFitSourceRowsPin",result.getString("nativeFitSourceRowsPin"));if(result.has("nativeFitTransportCachePin"))checkpoint.put("nativeFitTransportCachePin",result.getString("nativeFitTransportCachePin"));
            envelope.put("nativeComputation",new JSONObject().put("checkpoint",checkpoint));execution.checkpointCompletedQuantum(envelope);execution.yieldNativeQuantum();return new JSONObject().put("objectiveComplete",false).put("continuationInTaskCheckpoint",true).put("state",checkpoint.optBoolean("fitComplete")?"fit-complete-awaiting-evaluation":memoryBlocked?"fit-checkpointed-awaiting-native-memory":"fit-checkpointed").put("trainedTokens",checkpoint.getLong("trainedTokens")).put("parameterCount",checkpoint.getLong("parameterCount")).put("actualNativeMinimumNextMemory",requiredMemory).put("actualNativeSuggestedNextWork",suggestedWork).put("actualLongestDifferentiableSourceSpan",checkpoint.optLong("actualLongestDifferentiableSourceSpan")).put("candidateActivated",false);
        }
        // Original numerical consolidation is an acquisition quantum, not
        // qualification. Reopen only the exact cumulative training ledger;
        // never hydrate selection or held material while weights may change.
        if(checkpoint.optBoolean("originalConsolidationRequired")&&!checkpoint.optBoolean("originalConsolidationComplete")){
            if(checkpoint.has("selectionAssessment")||checkpoint.has("heldoutAssessment"))throw new SecurityException("Original replay cannot alter a candidate after independent selection began.");
            FittingLedger ledger=restoreCompleteFittingLedger(app,store,tasks,kernel,request,scope,checkpoint.getJSONObject("corpusPlan"),memory);
            long quantum=Math.max(adaptiveQuantum(admittedConfig,true),checkpoint.optLong("actualOriginalConsolidationMinimumWork",0));
            long targets=consolidationTargets(admittedConfig);JSONObject result=call(kernel,request,new JSONObject().put("referenceFitRows",ledger.rows()).put("originalFitCohortRowCounts",ledger.cohortCounts()).put("originalConsolidationTargets",targets).put("originalConsolidationRateScale",consolidationRate(admittedConfig)).put("checkpointPacked",checkpoint.getString("checkpointPacked")).put("checkpointSha256",checkpoint.getString("checkpointSha256")),"consolidate_original",memory,quantum);
            if(result.optBoolean("candidateActivated",true)||!"asterion.control.original-native-cumulative-consolidation/1".equals(result.optString("schema")))throw new SecurityException("Original replay changed the independent candidate boundary.");
            long replayed=result.optLong("actualReplayTargetsThisGrant",0),minimum=result.optLong("actualNativeFitMinimumNextWork",0);boolean complete=result.optBoolean("actualConsolidationComplete",false);
            if(replayed==0&&!complete)minimum=Math.max(minimum,plusSat(quantum,Math.max(1,minimum)));
            checkpoint.put("checkpointPacked",result.getString("checkpointPacked")).put("checkpointSha256",result.getString("checkpointSha256")).put("actualOriginalConsolidationMinimumWork",minimum).put("actualOriginalConsolidationMinimumMemory",result.optLong("actualNativeFitMinimumNextMemory",0)).put("originalConsolidationComplete",complete).put("actualOriginalReplayedTargets",plusSat(checkpoint.optLong("actualOriginalReplayedTargets",0),replayed));
            result.remove("checkpointPacked");checkpoint.put("actualOriginalConsolidationReceipt",result);
            verifySources(app,store,request);currentPredecessor(tasks,scope,false);envelope.put("nativeComputation",new JSONObject().put("checkpoint",checkpoint));execution.checkpointCompletedQuantum(envelope);execution.yieldNativeQuantum();
            return new JSONObject().put("objectiveComplete",false).put("continuationInTaskCheckpoint",true).put("state",complete?"original-consolidation-frozen-awaiting-independent-evaluation":"original-consolidation-checkpointed").put("actualOriginalReplayedTargets",checkpoint.getLong("actualOriginalReplayedTargets")).put("candidateActivated",false);
        }
        if(!transformer(scope.getJSONObject("configuration"))&&checkpoint.optBoolean("empiricalReferenceRequired")&&!checkpoint.has("sparseContextExpertConstruction")&&!checkpoint.has("selectionAssessment")){
            // Acquire reusable conditional token statistics exclusively from
            // the exact original fitting partition, before reading any
            // selection or held outcome. No second neural fit is required.
            String priorPin=checkpoint.getString("checkpointSha256");JSONObject acquired;
            try{
                FittingLedger ledger=restoreCompleteFittingLedger(app,store,tasks,kernel,request,scope,checkpoint.getJSONObject("corpusPlan"),memory);JSONArray fitRows=ledger.rows();
                long bytes=0;for(int i=0;i<fitRows.length();i++){JSONObject row=fitRows.getJSONObject(i);bytes=plusSat(bytes,row.getString("text").getBytes(StandardCharsets.UTF_8).length+row.optString("prefix","").getBytes(StandardCharsets.UTF_8).length);}
                long exactWork=Math.max(adaptiveQuantum(scope.getJSONObject("configuration"),false),timesSat(Math.max(1,bytes),Math.max(32L,scope.getJSONObject("configuration").getLong("context"))));
                long latentWork=timesSat(adaptiveQuantum(scope.getJSONObject("configuration"),false),2);long work=plusSat(exactWork,latentWork);
                acquired=call(kernel,request,new JSONObject().put("rows",fitRows).put("originalFitCohortRowCounts",ledger.cohortCounts()).put("checkpointPacked",checkpoint.getString("checkpointPacked")).put("checkpointSha256",priorPin).put("additionalLatentContextWork",latentWork),"prepare_context_expert",memory,work);
                if(!"frozen-sparse-context-expert-awaits-independent-competition".equals(acquired.optString("state"))||!priorPin.equals(acquired.optString("exactRecoverableNumericalPredecessorSha256"))||!acquired.optBoolean("actualCompleteOriginalFitLedgerRevalidated")||acquired.optBoolean("candidateActivated",true))throw new SecurityException("Native sparse language candidate changed the original fitting scope.");
                checkpoint.put("checkpointPacked",acquired.getString("checkpointPacked")).put("checkpointSha256",acquired.getString("checkpointSha256")).put("checkpointFormat",acquired.getString("checkpointFormat")).put("sparseContextExpertCandidate",true).put("latentContextExpertCandidate",acquired.optBoolean("actualLatentContextCandidateAdmitted",false));acquired.remove("checkpointPacked");
            }catch(IllegalStateException error){
                String why=error.getMessage();if(why==null||!(why.contains("E_RESOURCE:")||why.contains("E_SCOPE:")))throw error;
                acquired=new JSONObject().put("state","source-context-acquisition-not-admitted").put("reason",why).put("candidateActivated",false).put("exactRecoverableNumericalPredecessorSha256",priorPin);
            }
            verifySources(app,store,request);checkpoint.put("sparseContextExpertConstruction",acquired);envelope.put("nativeComputation",new JSONObject().put("checkpoint",checkpoint));execution.checkpointCompletedQuantum(envelope);execution.yieldNativeQuantum();
            return new JSONObject().put("objectiveComplete",false).put("continuationInTaskCheckpoint",true).put("state",acquired.optString("state")).put("candidateActivated",false);
        }
        if(checkpoint.optBoolean("latentContextExpertCandidate")&&checkpoint.has("selectionAssessment")&&!checkpoint.has("latentContextExpertSelection")){
            JSONObject competition=checkpoint.getJSONObject("selectionAssessment").getJSONObject("latentContextExpertCompetition");
            boolean selected=competition.optBoolean("independentlyQualifiedForThisPartition");
            if(!selected){
                // Reopen the exact same suffix-only model measured in the
                // paired original selection distribution, not a rival
                // chosen with held outcomes and not another fit/build.
                JSONObject prior=competition.getJSONObject("actualExactSuffixAssessment");
                String suffixPin=competition.getString("actualExactSuffixCheckpointSha256");
                JSONObject restored=call(kernel,request,new JSONObject().put("checkpointPacked",checkpoint.getString("checkpointPacked")).put("checkpointSha256",checkpoint.getString("checkpointSha256")).put("exactSelectedSuffixCheckpointSha256",suffixPin),"discard_latent_context_expert",memory,adaptiveQuantum(scope.getJSONObject("configuration"),false));
                if(!"exact-original-suffix-component-without-latent".equals(restored.optString("state"))||!suffixPin.equals(restored.optString("checkpointSha256"))||!suffixPin.equals(prior.optString("checkpointSha256"))||restored.optBoolean("candidateActivated",true))throw new SecurityException("The exact independently measured suffix-only alternative was not recoverable.");
                checkpoint.put("checkpointPacked",restored.getString("checkpointPacked")).put("checkpointSha256",restored.getString("checkpointSha256")).put("checkpointFormat",restored.getString("checkpointFormat")).put("selectionAssessment",prior).put("latentContextExpertCandidate",false);
            }
            verifySources(app,store,request);checkpoint.put("latentContextExpertSelection",new JSONObject().put("selected",selected).put("actualPairedSelectionEvidence",competition).put("heldOutcomesConsulted",false).put("candidateActivated",false));envelope.put("nativeComputation",new JSONObject().put("checkpoint",checkpoint));execution.checkpointCompletedQuantum(envelope);execution.yieldNativeQuantum();
            return new JSONObject().put("objectiveComplete",false).put("continuationInTaskCheckpoint",true).put("state",selected?"source-latent-context-mixture-frozen-before-held":"exact-original-suffix-component-retained-from-selection").put("candidateActivated",false);
        }
        if(checkpoint.optBoolean("latentContextExpertCandidate")&&checkpoint.has("heldoutAssessment")){
            JSONObject comparison=checkpoint.getJSONObject("heldoutAssessment").getJSONObject("latentContextExpertCompetition");
            if(!comparison.optBoolean("independentlyQualifiedForThisPartition")){verifySources(app,store,request);return new JSONObject().put("objectiveComplete",true).put("state","frozen-source-latent-candidate-unqualified-on-independent-held").put("actualPairedHeldEvidence",comparison).put("exactRecoverableSuffixComponentSha256",comparison.getString("actualExactSuffixCheckpointSha256")).put("exactRecoverableNumericalPredecessorSha256",checkpoint.getJSONObject("heldoutAssessment").getJSONObject("sparseContextExpertCompetition").getString("exactNumericalPredecessorCheckpointSha256")).put("unqualifiedCandidatePreservedForReviewedRepair",true).put("candidateActivated",false).put("noRivalSelectedUsingHeldOutcomes",true).put("generalLanguageQualified",false).put("sourceDependencies",request.getJSONArray("sourceDependencies"));}
        }
        if(checkpoint.optBoolean("sparseContextExpertCandidate")&&checkpoint.has("selectionAssessment")&&!checkpoint.has("sparseContextExpertSelection")){
            JSONObject competition=checkpoint.getJSONObject("selectionAssessment").getJSONObject("sparseContextExpertCompetition");boolean selected=competition.optBoolean("independentlyQualifiedForThisPartition");
            if(!selected){
                JSONObject prior=competition.getJSONObject("actualNumericalPredecessorAssessment");
                JSONObject restored=call(kernel,request,new JSONObject().put("checkpointPacked",checkpoint.getString("checkpointPacked")).put("checkpointSha256",checkpoint.getString("checkpointSha256")),"discard_context_expert",memory,adaptiveQuantum(scope.getJSONObject("configuration"),false));
                if(!"exact-numerical-predecessor-restored".equals(restored.optString("state"))||!competition.getString("exactNumericalPredecessorCheckpointSha256").equals(restored.optString("checkpointSha256"))||!prior.getString("checkpointSha256").equals(restored.optString("checkpointSha256")))throw new SecurityException("Exact numerical alternative was not recoverable.");
                checkpoint.put("checkpointPacked",restored.getString("checkpointPacked")).put("checkpointSha256",restored.getString("checkpointSha256")).put("checkpointFormat",restored.getString("checkpointFormat")).put("selectionAssessment",prior).put("sparseContextExpertCandidate",false).put("latentContextExpertCandidate",false);
            }
            verifySources(app,store,request);checkpoint.put("sparseContextExpertSelection",new JSONObject().put("selected",selected).put("actualPairedSelectionEvidence",competition).put("heldOutcomesConsulted",false).put("candidateActivated",false));envelope.put("nativeComputation",new JSONObject().put("checkpoint",checkpoint));execution.checkpointCompletedQuantum(envelope);execution.yieldNativeQuantum();
            return new JSONObject().put("objectiveComplete",false).put("continuationInTaskCheckpoint",true).put("state",selected?"source-context-mixture-frozen-before-held":"exact-numerical-component-retained-from-selection").put("candidateActivated",false);
        }
        if(checkpoint.optBoolean("sparseContextExpertCandidate")&&checkpoint.has("heldoutAssessment")){
            JSONObject comparison=checkpoint.getJSONObject("heldoutAssessment").getJSONObject("sparseContextExpertCompetition");
            if(!comparison.optBoolean("independentlyQualifiedForThisPartition")){verifySources(app,store,request);return new JSONObject().put("objectiveComplete",true).put("state","frozen-source-context-candidate-unqualified-on-independent-held").put("actualPairedHeldEvidence",comparison).put("exactRecoverableNumericalPredecessorSha256",comparison.getString("exactNumericalPredecessorCheckpointSha256")).put("unqualifiedCandidatePreservedForReviewedRepair",true).put("candidateActivated",false).put("noRivalSelectedUsingHeldOutcomes",true).put("generalLanguageQualified",false).put("sourceDependencies",request.getJSONArray("sourceDependencies"));}
        }
        if(checkpoint.optBoolean("empiricalReferenceRequired"))for(String partition:List.of("selection","heldout"))if(checkpoint.has(partition+"Assessment")&&!checkpoint.has(partition+"EmpiricalReferenceComparison")){
            FittingLedger referenceLedger;String completeLedgerUnavailable="";
            try{referenceLedger=restoreCompleteFittingLedger(app,store,tasks,kernel,request,scope,checkpoint.getJSONObject("corpusPlan"),memory);}
            catch(IllegalStateException unavailable){String why=unavailable.getMessage();if(why==null||!(why.contains("E_RESOURCE:")||why.contains("E_SCOPE:")))throw unavailable;completeLedgerUnavailable=why;JSONArray latest=restorePartition(app,store,request,kernel,scope,checkpoint.getJSONObject("corpusPlan"),"train",memory);referenceLedger=new FittingLedger(latest,new JSONArray().put(latest.length()));}
            JSONArray referenceFit=referenceLedger.rows(),reserved=corpus.getJSONArray(partition);long bytes=0;
            for(JSONArray rows:List.of(referenceFit,reserved))for(int i=0;i<rows.length();i++){JSONObject row=rows.getJSONObject(i);bytes=Math.addExact(bytes,row.getString("text").getBytes(java.nio.charset.StandardCharsets.UTF_8).length+row.optString("prefix","").getBytes(java.nio.charset.StandardCharsets.UTF_8).length);}
            long work=Math.max(150_000_000L,Math.multiplyExact(Math.max(1,bytes),Math.max(2048,scope.getJSONObject("configuration").getLong("vocabulary")+1)));
            JSONObject reference=call(kernel,request,new JSONObject().put("referenceFitRows",referenceFit).put("originalFitCohortRowCounts",referenceLedger.cohortCounts()).put("rows",reserved).put("checkpointPacked",checkpoint.getString("checkpointPacked")).put("checkpointSha256",checkpoint.getString("checkpointSha256")),"assess_reference",memory,work);
            verifySources(app,store,request);JSONObject comparison=compareEmpiricalReference(checkpoint.getJSONObject(partition+"Assessment"),reference).put("actualCompleteCandidateFitDigestMatchesReference",reference.optBoolean("completeCandidateFitDigestMatchesReference"));if(!completeLedgerUnavailable.isEmpty())comparison.put("actualCompleteOriginalFittingLedgerUnresolved",completeLedgerUnavailable);checkpoint.put(partition+"EmpiricalReferenceComparison",comparison);envelope.put("nativeComputation",new JSONObject().put("checkpoint",checkpoint));execution.checkpointCompletedQuantum(envelope);
            boolean roleCompetitionWorthCompleting=predecessor!=null&&scope.optBoolean("originalStructuralRoleCapacityAdmitted")&&ControlSequenceRoleCompetition.hasQualifiedRolePartition(checkpoint.getJSONObject(partition+"Assessment"),partition,checkpoint.getString("checkpointSha256"));
            if(!comparison.optBoolean("referenceComparisonQualified")&&!roleCompetitionWorthCompleting){return new JSONObject().put("objectiveComplete",true).put("state","native-candidate-below-source-derived-reference").put("actualAssessmentPartition",partition).put("actualCandidateAssessment",checkpoint.getJSONObject(partition+"Assessment")).put("actualIndependentEmpiricalComparison",comparison).put("independentHeldoutNumericalAssessmentNotOpened",partition.equals("selection")).put("candidateRetainedInPrivateWorkCheckpoint",false).put("unqualifiedCandidatePreservedForReviewedRepair",true).put("priorValidatedRevisionUnchanged",predecessor!=null).put("checkpointSha256",checkpoint.getString("checkpointSha256")).put("sourceDependencies",request.getJSONArray("sourceDependencies")).put("candidateActivated",false).put("generalLanguageQualified",false);}
            execution.yieldNativeQuantum();return new JSONObject().put("objectiveComplete",false).put("continuationInTaskCheckpoint",true).put("state",partition+(comparison.optBoolean("referenceComparisonQualified")?"-independent-empirical-reference-qualified":"-numerical-reference-deficiency-retained-for-structural-specialist-comparison")).put("candidateActivated",false);
        }
        for(String partition:List.of("selection","heldout"))if(!checkpoint.has(partition+"Assessment")){
            String cursorKey=partition+"Cursor",cursorPin=partition+"CursorSha256",workKey=partition+"MinimumNextWork";JSONObject query=new JSONObject().put("rows",corpus.getJSONArray(partition)).put("checkpointPacked",checkpoint.getString("checkpointPacked")).put("checkpointSha256",checkpoint.getString("checkpointSha256"));if(scope.optBoolean("originalStructuralRoleCapacityAdmitted"))query.put("originalPartition",partition);
            if(scope.optBoolean("learnObservedBidirectionalContext"))query.put("compareObservedContextRepresentation",true).put("originalPartition",partition);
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
                if(scope.optBoolean("originalStructuralRoleCapacityAdmitted")&&prior.getJSONObject("configuration").optInt("structural_role_classes",0)>0)query.put("originalPartition",partition);
                if(scope.optBoolean("learnObservedBidirectionalContext"))query.put("compareObservedContextRepresentation",true).put("originalPartition",partition);
                if(checkpoint.has(key+"Cursor"))query.put("assessmentCursor",checkpoint.getJSONObject(key+"Cursor")).put("assessmentCursorSha256",checkpoint.getString(key+"CursorSha256"));
                long work=Math.max(adaptiveQuantum(prior.getJSONObject("configuration"),false),checkpoint.optLong(key+"MinimumNextWork",0));
                JSONObject assessment=call(kernel,request,query,"assess",memory,work);
                if(assessment.optBoolean("weightsUpdated",true)||assessment.optBoolean("candidateActivated",true))throw new SecurityException("Predecessor changed during comparative assessment.");
                verifySources(app,store,request);currentPredecessor(tasks,scope,false);
                if(assessment.optBoolean("assessmentComplete")){checkpoint.put(key+"Assessment",assessment);checkpoint.remove(key+"Cursor");checkpoint.remove(key+"CursorSha256");checkpoint.remove(key+"MinimumNextWork");}
                else{long minimum=assessment.optLong("minimumNextWork",0);String digest=assessment.getString("assessmentCursorSha256");if(minimum<1||digest.length()!=64||assessment.optLong("assessmentTokensProcessedThisGrant",0)<=0&&minimum<=work)throw new SecurityException("Comparative assessment made no progress.");checkpoint.put(key+"Cursor",assessment.getJSONObject("assessmentCursor")).put(key+"CursorSha256",digest).put(key+"MinimumNextWork",minimum);}
                envelope.put("nativeComputation",new JSONObject().put("checkpoint",checkpoint));execution.checkpointCompletedQuantum(envelope);execution.yieldNativeQuantum();
                return new JSONObject().put("objectiveComplete",false).put("continuationInTaskCheckpoint",true).put("state",key+"-comparative-assessment").put("candidateActivated",false);
            }
            boolean qualified=true,improved=false,sameFresh=true;java.util.Set<String> observedImprovedLanguages=null,contextKindImprovedBoth=null;JSONArray comparisons=new JSONArray();
            for(String partition:List.of("selection","heldout")){
                JSONObject base=checkpoint.getJSONObject("predecessor"+partition+"Assessment"),challenger=checkpoint.getJSONObject(partition+"Assessment");
                boolean samePartition=base.optBoolean("assessmentComplete")&&challenger.optBoolean("assessmentComplete")&&
                    base.getString("evaluationSourceDigest").equals(challenger.getString("evaluationSourceDigest"))&&base.optLong("tokens",-1)==challenger.optLong("tokens",-2)&&base.optLong("contextualTargetTokens",-1)==challenger.optLong("contextualTargetTokens",-2);
                sameFresh&=samePartition;boolean noRegression=noPrecisionRegression(base,challenger);qualified&=noRegression;
                boolean improvement=challenger.optDouble("nextTokenAccuracy")>base.optDouble("nextTokenAccuracy")||challenger.optDouble("meanCrossEntropy")+0.005<base.optDouble("meanCrossEntropy")||challenger.optDouble("contextualCrossEntropyGain")>base.optDouble("contextualCrossEntropyGain")+0.005;
                improved|=improvement;JSONObject observed=observedContextComparison(base,challenger);java.util.Set<String> measured=new java.util.TreeSet<>();JSONArray improvedLanguageRows=observed.optJSONArray("actualImprovedOriginalLanguages");if(observed.optBoolean("actualObservedContextImproved")&&improvedLanguageRows!=null)for(int j=0;j<improvedLanguageRows.length();j++)measured.add(improvedLanguageRows.getString(j));if(observedImprovedLanguages==null)observedImprovedLanguages=measured;else observedImprovedLanguages.retainAll(measured);
                JSONObject kindComparison=compareOriginalContextKinds(base,challenger);java.util.Set<String> gainedKinds=new java.util.TreeSet<>();JSONArray gained=kindComparison.getJSONArray("actualNewlyQualifiedOrImprovedContextKinds");for(int j=0;j<gained.length();j++)gainedKinds.add(gained.getString(j));if(contextKindImprovedBoth==null)contextKindImprovedBoth=gainedKinds;else contextKindImprovedBoth.retainAll(gainedKinds);
                comparisons.put(new JSONObject().put("actualOriginalContextKindComparison",kindComparison).put("actualOriginalObservedContextComparison",observed).put("partition",partition).put("sameFreshSourceAndTokenScope",samePartition).put("predecessorAssessmentPin",ControlCognitiveTasks.requestSha256(base)).put("challengerAssessmentPin",ControlCognitiveTasks.requestSha256(challenger)).put("predecessorNextTokenAccuracy",base.opt("nextTokenAccuracy")).put("challengerNextTokenAccuracy",challenger.opt("nextTokenAccuracy")).put("predecessorMeanCrossEntropy",base.opt("meanCrossEntropy")).put("challengerMeanCrossEntropy",challenger.opt("meanCrossEntropy")).put("noNumericalRegression",noRegression).put("actualMeasuredImprovement",improvement));
            }
            JSONObject livePriorAuthority=tasks.reviewedSequencePredecessor(predecessor.getString("taskId"),predecessor.getString("resultDigest"),scope.getString("project"),false);
            java.util.Set<String> priorContextLanguages=new java.util.TreeSet<>();JSONArray protectedContext=livePriorAuthority.optJSONArray("actualIndependentlyQualifiedObservedContextLanguages");if(protectedContext!=null)for(int i=0;i<protectedContext.length();i++)priorContextLanguages.add(protectedContext.getString(i));
            java.util.Set<String> freshPriorContext=protectedObservedContextLanguages(checkpoint.getJSONObject("predecessorselectionAssessment"),checkpoint.getJSONObject("predecessorheldoutAssessment"),predecessor.getString("checkpointSha256"));
            java.util.Set<String> freshCandidateContext=protectedObservedContextLanguages(checkpoint.getJSONObject("selectionAssessment"),checkpoint.getJSONObject("heldoutAssessment"),checkpoint.getString("checkpointSha256"));
            java.util.Set<String> priorPrecedingContext=new java.util.TreeSet<>();JSONArray precedingProtected=livePriorAuthority.optJSONArray("actualIndependentlyQualifiedOriginalPrecedingContextLanguages");if(precedingProtected!=null)for(int i=0;i<precedingProtected.length();i++)priorPrecedingContext.add(precedingProtected.getString(i));
            JSONObject freshPriorObserved=reviewedObservedContextQualification(checkpoint.getJSONObject("predecessorselectionAssessment"),checkpoint.getJSONObject("predecessorheldoutAssessment"),predecessor.getString("checkpointSha256")),freshCandidateObserved=reviewedObservedContextQualification(checkpoint.getJSONObject("selectionAssessment"),checkpoint.getJSONObject("heldoutAssessment"),checkpoint.getString("checkpointSha256"));
            java.util.Set<String> freshPriorPreceding=new java.util.TreeSet<>(),freshCandidatePreceding=new java.util.TreeSet<>();
            if(freshPriorObserved!=null){JSONArray rows=freshPriorObserved.getJSONArray("actualQualifiedOriginalPrecedingContextLanguages");for(int i=0;i<rows.length();i++)freshPriorPreceding.add(rows.getString(i));}
            if(freshCandidateObserved!=null){JSONArray rows=freshCandidateObserved.getJSONArray("actualQualifiedOriginalPrecedingContextLanguages");for(int i=0;i<rows.length();i++)freshCandidatePreceding.add(rows.getString(i));}
            java.util.Set<String> protectedKinds=new java.util.TreeSet<>();JSONArray priorKinds=livePriorAuthority.optJSONArray("actualIndependentlyQualifiedOriginalContextKinds");if(priorKinds!=null)for(int i=0;i<priorKinds.length();i++)protectedKinds.add(priorKinds.getString(i));
            java.util.Set<String> priorFreshKinds=protectedOriginalContextKinds(checkpoint.getJSONObject("predecessorselectionAssessment"),checkpoint.getJSONObject("predecessorheldoutAssessment"),predecessor.getString("checkpointSha256")),candidateFreshKinds=protectedOriginalContextKinds(checkpoint.getJSONObject("selectionAssessment"),checkpoint.getJSONObject("heldoutAssessment"),checkpoint.getString("checkpointSha256"));
            java.util.Set<String> missingKinds=new java.util.TreeSet<>(protectedKinds);missingKinds.removeAll(priorFreshKinds);java.util.Set<String> lostKinds=new java.util.TreeSet<>(protectedKinds);lostKinds.retainAll(priorFreshKinds);lostKinds.removeAll(candidateFreshKinds);
            boolean retainedContextKinds=missingKinds.isEmpty()&&lostKinds.isEmpty()&&candidateFreshKinds.containsAll(protectedKinds);if(contextKindImprovedBoth!=null)contextKindImprovedBoth.retainAll(candidateFreshKinds);
            boolean actualNewContextKindImprovement=contextKindImprovedBoth!=null&&!contextKindImprovedBoth.isEmpty();boolean matchedNumericalNonRegression=qualified;
            boolean retainedContextLanguages=freshPriorContext.containsAll(priorContextLanguages)&&freshCandidateContext.containsAll(priorContextLanguages)&&freshPriorPreceding.containsAll(priorPrecedingContext)&&freshCandidatePreceding.containsAll(priorPrecedingContext);
            boolean observedImprovedBoth=observedImprovedLanguages!=null&&!observedImprovedLanguages.isEmpty();
            qualified&=retainedContextLanguages&&retainedContextKinds;
            JSONObject roleCompetition=ControlSequenceRoleCompetition.compare(livePriorAuthority,checkpoint.getJSONObject("selectionAssessment"),checkpoint.getJSONObject("heldoutAssessment"),checkpoint.getJSONObject("predecessorselectionAssessment"),checkpoint.getJSONObject("predecessorheldoutAssessment"),checkpoint.getString("checkpointSha256"));
            boolean numericalNonRegression=qualified;
            if(checkpoint.optBoolean("empiricalReferenceRequired"))for(String partition:List.of("selection","heldout")){JSONObject reference=checkpoint.optJSONObject(partition+"EmpiricalReferenceComparison");qualified&=reference!=null&&reference.optBoolean("referenceComparisonQualified");}
            boolean empiricalQualified=true;if(checkpoint.optBoolean("empiricalReferenceRequired"))for(String partition:List.of("selection","heldout")){JSONObject reference=checkpoint.optJSONObject(partition+"EmpiricalReferenceComparison");empiricalQualified&=reference!=null&&reference.optBoolean("referenceComparisonQualified");}
            qualified&=roleCompetition.optBoolean("actualPriorQualifiedRolesPreserved");improved|=roleCompetition.optBoolean("actualQualifiedRoleImprovement")||observedImprovedBoth||actualNewContextKindImprovement;
            boolean selected=sameFresh&&qualified&&improved;boolean specialist=!selected&&roleCompetition.optBoolean("actualRoleSpecialistCanBeRetainedSeparately");
            boolean contextSpecialist=!selected&&sameFresh&&matchedNumericalNonRegression&&empiricalQualified&&lostKinds.isEmpty()&&actualNewContextKindImprovement;
            JSONObject decision=new JSONObject().put("state",selected?"native-architecture-candidate-selected":"predecessor-retained-architecture-unqualified").put("selectedCheckpointSha256",selected?checkpoint.getString("checkpointSha256"):predecessor.getString("checkpointSha256"))
                .put("actualPriorQualifiedOriginalContextKindsRetained",retainedContextKinds).put("actualProtectedOriginalContextKinds",new JSONArray(protectedKinds)).put("actualPriorContextKindsMissingFreshCoverage",new JSONArray(missingKinds)).put("actualMeasuredPriorContextKindsLost",new JSONArray(lostKinds)).put("actualSameImprovedOriginalContextKinds",new JSONArray(contextKindImprovedBoth==null?java.util.Collections.emptySet():contextKindImprovedBoth)).put("actualSeparateContextSpecialistRetained",contextSpecialist).put("actualObservedContextImprovedOnSelectionAndHeld",observedImprovedBoth).put("actualSameImprovedObservedContextLanguages",new JSONArray(observedImprovedLanguages==null?java.util.Collections.emptySet():observedImprovedLanguages)).put("actualPriorQualifiedObservedContextLanguagesRetained",retainedContextLanguages).put("actualProtectedObservedContextLanguages",new JSONArray(priorContextLanguages)).put("actualProtectedOriginalPrecedingContextLanguages",new JSONArray(priorPrecedingContext)).put("challengerCheckpointSha256",checkpoint.getString("checkpointSha256")).put("exactPriorArchitectureWork",predecessor).put("sameFreshSourceComparisonsEstablished",sameFresh).put("allNumericalNonRegressionCriteriaPassed",numericalNonRegression).put("actualOriginalStructuralRoleCompetition",roleCompetition).put("actualSeparateRoleSpecialistRetained",specialist).put("originalComparisonReceipts",comparisons).put("recoverablePredecessorCount",selected?1:0).put("candidateActivated",false);
            checkpoint.put("architectureDecision",decision);if(!selected&&!specialist&&!contextSpecialist)checkpoint.remove("checkpointPacked");
            checkpoint.put("precisionDecision",new JSONObject().put("state","architecture-trial-retains-only-one-predecessor").put("selectedFormat",transformer(scope.getJSONObject("configuration"))?(selected?denseFormat(checkpoint):exactTransformerDenseFormat(currentPredecessor(tasks,scope,true).getString("checkpointPacked"))):"ASTSEQ01-f32").put("selectedCheckpointSha256",decision.getString("selectedCheckpointSha256")));
            envelope.put("nativeComputation",new JSONObject().put("checkpoint",checkpoint));execution.checkpointCompletedQuantum(envelope);execution.yieldNativeQuantum();
            return new JSONObject().put("objectiveComplete",false).put("continuationInTaskCheckpoint",true).put("state","architecture-competition-settled").put("candidateActivated",false);
        }
        if(predecessor!=null&&"predecessor-retained-architecture-unqualified".equals(checkpoint.getJSONObject("architectureDecision").optString("state"))){
            verifySources(app,store,request);currentPredecessor(tasks,scope,false);JSONObject decision=checkpoint.getJSONObject("architectureDecision");boolean specialist=decision.optBoolean("actualSeparateRoleSpecialistRetained"),contextSpecialist=decision.optBoolean("actualSeparateContextSpecialistRetained");
            JSONObject outcome=new JSONObject().put("objectiveComplete",true).put("state",specialist?"native-structural-specialist-candidate-retained":contextSpecialist?"native-context-specialist-candidate-retained":"native-architecture-study-predecessor-retained").put("architectureDecision",decision).put("sourceDependencies",request.getJSONArray("sourceDependencies")).put("candidateRetainedInPrivateWorkCheckpoint",specialist||contextSpecialist).put("candidateActivated",false).put("generalLanguageQualified",false);
            if(specialist||contextSpecialist)outcome.put("actualIncumbentRemainsSelected",true).put("actualOriginalStructuralRoleCompetition",decision.getJSONObject("actualOriginalStructuralRoleCompetition")).put("checkpointSha256",checkpoint.getString("checkpointSha256")).put("selectionAssessment",checkpoint.getJSONObject("selectionAssessment")).put("heldoutAssessment",checkpoint.getJSONObject("heldoutAssessment"));
            return outcome;
        }
        if(transformer(scope.getJSONObject("configuration"))&&!checkpoint.has("precisionDecision")){
            verifySources(app,store,request);checkpoint.put("precisionDecision",new JSONObject().put("state","native-transformer-exact-fp32-retained-for-independent-study").put("selectedFormat",exactTransformerDenseFormat(checkpoint.getString("checkpointPacked"))).put("selectedCheckpointSha256",checkpoint.getString("checkpointSha256")).put("actualTransformerMixedPrecisionNotYetIndependentlyQualified",true).put("candidateActivated",false));envelope.put("nativeComputation",new JSONObject().put("checkpoint",checkpoint));execution.checkpointCompletedQuantum(envelope);execution.yieldNativeQuantum();return new JSONObject().put("objectiveComplete",false).put("continuationInTaskCheckpoint",true).put("state","native-transformer-exact-precision-retained").put("candidateActivated",false);
        }
        JSONObject precision=transformer(scope.getJSONObject("configuration"))?null:precisionTrial(app,store,request,execution,kernel,scope,corpus,envelope,checkpoint,memory);if(precision!=null)return precision;
        verifySources(app,store,request);return new JSONObject().put("architectureDecision",checkpoint.optJSONObject("architectureDecision")).put("precisionDecision",checkpoint.getJSONObject("precisionDecision")).put("objectiveComplete",true).put("state","native-candidate-study-complete").put("externalEffectsAuthorized",false).put("actualOwnerLanguageSourceTargets",checkpoint.optLong("actualOwnerLanguageSourceTargets",0)).put("actualOriginalLanguageEncodedTargetCountsPerEpoch",checkpoint.opt("actualOriginalLanguageEncodedTargetCountsPerEpoch")).put("actualLanguageUpdateExposure",checkpoint.opt("actualLanguageUpdateExposure")).put("actualBalancedOriginalLanguageContribution",checkpoint.optBoolean("actualBalancedOriginalLanguageContribution")).put("actualFitOnlySourceContextCurriculum",checkpoint.optJSONObject("actualFitOnlySourceContextCurriculum")).put("actualLocalSourceLearningStepAllocation",checkpoint.optJSONObject("actualLocalSourceLearningStepAllocation")).put("actualSourceContextUpdateExposure",checkpoint.optJSONObject("actualSourceContextUpdateExposure")).put("actualActiveGradientTrustOptimizer",checkpoint.optBoolean("actualActiveGradientTrustOptimizer")).put("actualObservedContextFitExposureByOriginalLanguage",checkpoint.optJSONObject("actualObservedContextFitExposureByOriginalLanguage")).put("actualLearnObservedBidirectionalContextObjective",checkpoint.optBoolean("actualLearnObservedBidirectionalContextObjective")).put("actualOriginalContextKindCountsByLanguageAndPartition",checkpoint.opt("actualOriginalContextKindCountsByLanguageAndPartition")).put("actualOwnerSourceCorrectionLanguageTargetsBeforeDedup",checkpoint.optLong("actualOwnerSourceCorrectionLanguageTargetsBeforeDedup",0)).put("actualOriginalOwnerCorrectionTargetLanguageCounts",checkpoint.opt("actualOriginalOwnerCorrectionTargetLanguageCounts")).put("actualOriginalOwnerCorrectionReferencesRetainedInContext",checkpoint.optLong("actualOriginalOwnerCorrectionReferencesRetainedInContext",0)).put("actualOriginalOwnerCorrectionReferencesDeferredByContextExtent",checkpoint.optLong("actualOriginalOwnerCorrectionReferencesDeferredByContextExtent",0)).put("corroboratedAssistantSourceTargets",checkpoint.optLong("corroboratedAssistantSourceTargets",0)).put("actualGeneralCommunicationCompetencyEstablished",false).put("checkpointSha256",checkpoint.getString("checkpointSha256")).put("candidateRetainedInPrivateWorkCheckpoint",true).put("inputAndStateConditionedGatedMemory",scope.getJSONObject("configuration").optBoolean("gated_memory",false)).put("exactFactorizedVocabularyDistribution",scope.getJSONObject("configuration").optBoolean("factored_output",false)).put("parameterCount",checkpoint.getLong("parameterCount")).put("trainedTokens",checkpoint.getLong("trainedTokens")).put("evaluatedTargetTokens",checkpoint.optLong("evaluatedTargetTokens",checkpoint.getLong("trainedTokens"))).put("confidentTargetsWithoutGradient",checkpoint.optLong("confidentTargetsWithoutGradient")).put("zeroGradientReverseStepsSkipped",checkpoint.optLong("zeroGradientReverseStepsSkipped")).put("numericalTokenSelectionNotGeneralCapabilityQualification",true).put("selectionAssessment",checkpoint.getJSONObject("selectionAssessment")).put("heldoutAssessment",checkpoint.getJSONObject("heldoutAssessment")).put("selectionEmpiricalReferenceComparison",checkpoint.optJSONObject("selectionEmpiricalReferenceComparison")).put("heldoutEmpiricalReferenceComparison",checkpoint.optJSONObject("heldoutEmpiricalReferenceComparison")).put("sourceDependencies",request.getJSONArray("sourceDependencies")).put("candidateActivated",false).put("generalLanguageQualified",false);
    }
}
