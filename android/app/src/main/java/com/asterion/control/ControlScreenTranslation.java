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
    record Region(String text,String label){}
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
        if(region==null||region.text().isBlank()||!List.of("en","fr","de","ja","es","it","pt","zh","ko").contains(target)||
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
}
