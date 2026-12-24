package com.asterion.control;

import java.util.ArrayList;
import java.util.List;
import java.util.UUID;
import java.util.function.BooleanSupplier;
import org.json.JSONArray;
import org.json.JSONObject;

/** One explicitly requested, already-authorized screen sample. No new
 * capture, OCR, external provider, durable task or accessibility action. */
final class ControlScreenTranslation {
    private ControlScreenTranslation(){}
    record Pin(ControlScreenContext.Session capture,ControlAccessibilityService access,long generation){
        boolean current(){
            CaptureService.Frame frame=CaptureService.currentFrame(ControlScreenContext.FRESH_MS);
            return frame!=null&&frame.generation==generation&&access==ControlAccessibilityService.active&&
                CaptureService.observationSession(frame)==capture;
        }
    }
    static Pin pin(){
        CaptureService.Frame frame=CaptureService.currentFrame(ControlScreenContext.FRESH_MS);
        ControlAccessibilityService access=ControlAccessibilityService.active;
        if(frame==null||access==null)return null;
        ControlScreenContext.Session capture=CaptureService.observationSession(frame);
        return capture==null?null:new Pin(capture,access,frame.generation);
    }
    record Region(String text,String label,boolean layout){
        Region(String text,String label){this(text,label,false);}
    }
    /** Explicit selection of the whole sampled layout. Serialize only filtered
     * labels, geometry and pixel deltas. No package names, view IDs or JPEGs. */
    static Region layout(JSONObject receipt,Pin pin){
        if(pin==null||!pin.current()||receipt==null||!Boolean.TRUE.equals(receipt.opt("ok")))return null;
        try{
            JSONObject pixels=receipt.getJSONObject("pixels"),access=receipt.getJSONObject("accessibility");
            if(!Boolean.TRUE.equals(pixels.opt("available"))||pixels.getLong("generation")!=pin.generation()||
                !Boolean.FALSE.equals(pixels.opt("near_black"))||!Boolean.TRUE.equals(access.opt("available"))||
                !"accessibility_screen".equals(access.opt("coordinate_space")))return null;
            JSONArray rows=receipt.getJSONArray("text_regions"),nodes=new JSONArray();
            for(int i=0;i<rows.length();i++){
                JSONObject row=rows.getJSONObject(i);
                String label=row.optString("text","").strip();
                if(label.isEmpty())label=row.optString("description","").strip();
                if(!label.isEmpty())nodes.put(new JSONObject().put("text",label)
                    .put("bounds",row.getJSONArray("bounds")).put("clickable",row.getBoolean("clickable")));
            }
            JSONObject scene=new JSONObject().put("nodes",nodes).put("truncated",access.getBoolean("truncated"))
                .put("extent",new JSONArray().put(pixels.getInt("native_width")).put(pixels.getInt("native_height")));
            if(Boolean.TRUE.equals(pixels.opt("temporal_comparison_available"))){
                JSONArray changes=pixels.getJSONArray("changed_regions"),tiles=new JSONArray();
                for(int i=0;i<changes.length();i++)tiles.put(changes.getJSONObject(i).getJSONArray("native_bounds"));
                scene.put("changed",tiles);
            }
            return pin.current()?new Region(scene.toString(),"Sampled layout",true):null;
        }catch(Exception invalid){return null;}
    }
    static List<Region> regions(JSONObject receipt,Pin pin){
        if(pin==null||!pin.current()||receipt==null||!Boolean.TRUE.equals(receipt.opt("ok")))return List.of();
        JSONObject pixels=receipt.optJSONObject("pixels"),accessibility=receipt.optJSONObject("accessibility");
        if(pixels==null||!Boolean.TRUE.equals(pixels.opt("available"))||pixels.optLong("generation",-1)!=pin.generation()||
            !Boolean.FALSE.equals(pixels.opt("near_black"))||accessibility==null||!Boolean.TRUE.equals(accessibility.opt("available")))return List.of();
        JSONArray rows=receipt.optJSONArray("text_regions");
        if(rows==null)return List.of();
        List<Region> result=new ArrayList<>();
        for(int i=0;i<rows.length();i++){
            JSONObject row=rows.optJSONObject(i);if(row==null)continue;
            String value=row.optString("text","").strip();
            String label="Text";
            if(value.isEmpty()){value=row.optString("description","").strip();label="Accessible description";}
            if(value.isEmpty())continue;
            Region region=new Region(value,label);
            if(!result.contains(region))result.add(region);
        }
        return pin.current()?List.copyOf(result):List.of();
    }
    interface Worker{JSONObject run(JSONObject request,BooleanSupplier cancelled)throws Exception;}
    static String translate(Region region,String target,Pin pin,BooleanSupplier cancelled,Worker worker)throws Exception{
        if(region==null||region.layout()||region.text().isBlank()||!List.of("en","fr","de","ja","es","it","pt","zh","ko").contains(target)||
            pin==null||!pin.current()||cancelled.getAsBoolean())throw new InterruptedException("screen_translation_retired");
        BooleanSupplier stop=()->cancelled.getAsBoolean()||!pin.current();
        String id="screen-translation:"+UUID.randomUUID();
        // Quotes delimit the exact selected accessibility text. The local
        // text-only job has no action resolver, conversation memory or retention.
        JSONObject request=new JSONObject().put("text","Translate to "+target+": \""+region.text()+"\"")
            .put("language","auto").put("objectiveId",id).put("requestId",id)
            .put("conversation_id",id).put("project","Control");
        JSONObject result=worker.run(request,stop);
        if(stop.getAsBoolean())throw new InterruptedException("screen_translation_retired");
        JSONObject meaning=result.optJSONObject("meaning"),answer=result.optJSONObject("answers"),grounding=result.optJSONObject("grounding");
        if(!"answered".equals(result.opt("state"))||!Boolean.TRUE.equals(result.opt("objectiveComplete"))||
            !"volatile-history-disabled".equals(result.opt("retention"))||meaning==null||!"translate".equals(meaning.opt("act"))||
            !region.text().equals(meaning.opt("sourceText"))||!target.equals(meaning.opt("targetLanguage"))||
            !target.equals(result.opt("responseLanguage"))||answer==null||!"translated".equals(answer.opt("status"))||
            !Boolean.TRUE.equals(answer.opt("semanticTransfer"))||!Boolean.FALSE.equals(answer.opt("worldFactsAsserted"))||
            grounding==null||!Boolean.FALSE.equals(grounding.opt("worldEffectsExecuted")))return null;
        return result.opt("answer") instanceof String text&&!text.isBlank()?text:null;
    }
    interface DialogueWorker{JSONObject run(JSONObject request,JSONObject context,BooleanSupplier cancelled)throws Exception;}
    /** One selected sample, one volatile cognitive conversation. The grant
     * owns its entire lifetime: retirement erases the retained context and
     * prevents a late native return from restoring it. */
    static final class Dialogue{
        private final String conversation="screen-dialogue:"+UUID.randomUUID();
        private Region region;private Pin pin;private JSONObject context;
        private boolean retired,busy;
        Dialogue(Region region,Pin pin){
            if(region==null||pin==null||!pin.current())throw new IllegalArgumentException("screen_question_retired");
            this.region=region;this.pin=pin;
        }
        synchronized boolean current(){
            if(!retired&&(pin==null||!pin.current()))retire();
            return !retired;
        }
        synchronized boolean layout(){return current()&&region.layout();}
        synchronized boolean hasContext(){return current()&&context!=null;}
        synchronized void retire(){retired=true;region=null;pin=null;context=null;}
        JSONObject ask(String question,BooleanSupplier cancelled,DialogueWorker worker)throws Exception{
            final Region original;final Pin grant;final JSONObject prior;
            synchronized(this){
                if(!current()||busy||cancelled.getAsBoolean())throw new InterruptedException("screen_question_retired");
                original=region;grant=pin;prior=context==null?null:new JSONObject(context.toString());busy=true;
            }
            try{
                BooleanSupplier stop=()->cancelled.getAsBoolean()||!current();
                JSONObject result=askExact(original,question,grant,conversation,prior,stop,worker);
                synchronized(this){
                    if(stop.getAsBoolean()||retired)throw new InterruptedException("screen_question_retired");
                    JSONObject next=result==null?null:result.optJSONObject("context");
                    if(next!=null&&!"suspended".equals(result.opt("state"))&&ControlNativeCognition.validScreenDialogueContext(next,sourceRoot(original.text())))
                        context=new JSONObject(next.toString());
                }
                return result;
            }finally{synchronized(this){busy=false;if(!current())retire();}}
        }
    }
    private static String sourceRoot(String text)throws Exception{
        byte[] digest=java.security.MessageDigest.getInstance("SHA-256").digest(text.getBytes(java.nio.charset.StandardCharsets.UTF_8));
        StringBuilder hex=new StringBuilder(64);for(byte b:digest)hex.append(String.format(java.util.Locale.ROOT,"%02x",b&255));
        return "reviewed-screen:"+hex.toString();
    }
    /** A question about one selected, already sampled region. The sampled
     * text is separate reviewed evidence, never interpolated into the command. */
    static JSONObject ask(Region region,String question,Pin pin,BooleanSupplier cancelled,Worker worker)throws Exception{
        return askExact(region,question,pin,"screen-question:"+UUID.randomUUID(),null,cancelled,
            (request,prior,stop)->worker.run(request,stop));
    }
    private static JSONObject askExact(Region region,String question,Pin pin,String conversation,JSONObject prior,
                                       BooleanSupplier cancelled,DialogueWorker worker)throws Exception{
        if(region==null||region.text().isBlank()||question==null||question.isBlank()||
            pin==null||!pin.current()||cancelled.getAsBoolean())throw new InterruptedException("screen_question_retired");
        BooleanSupplier stop=()->cancelled.getAsBoolean()||!pin.current();
        String id="screen-question:"+UUID.randomUUID(),root=sourceRoot(region.text()),sha=root.substring("reviewed-screen:".length());
        if(!ControlNativeCognition.validScreenDialogueContext(prior,root))throw new SecurityException("screen_dialogue_scope");
        JSONObject source=new JSONObject().put("sourceRoot",root).put("sourceRevision",sha).put("sourceSha256",sha)
            .put("kind",region.layout()?"transient-screen-layout":"document").put("text",region.text());
        JSONObject request=new JSONObject().put("text",question.strip()).put("language","auto")
            .put("objectiveId",id).put("requestId",id).put("conversation_id",conversation).put("project","Control")
            .put("reviewedSources",new JSONArray().put(source));
        JSONObject result=worker.run(request,prior,stop);
        if(stop.getAsBoolean())throw new InterruptedException("screen_question_retired");
        if(result==null||!"volatile-history-disabled".equals(result.opt("retention"))||
            !ControlNativeCognition.validScreenDialogueContext(result.optJSONObject("context"),root))return null;
        JSONObject evidence=result.optJSONObject("reviewedEvidence"),grounding=result.optJSONObject("grounding");
        JSONArray receipts=evidence==null?null:evidence.optJSONArray("sourceReceipts");
        JSONObject entry=receipts==null?null:receipts.optJSONObject(0);
        if(evidence==null||evidence.optInt("sourcesIntegrated")!=1||receipts==null||receipts.length()!=1||
            entry==null||!root.equals(entry.opt("sourceRoot"))||!sha.equals(entry.opt("sourceSha256"))||
            !Boolean.FALSE.equals(evidence.opt("externalEffectsAuthorized"))||
            grounding==null||!Boolean.FALSE.equals(grounding.opt("worldEffectsExecuted")))return null;
        return result;
    }
}
