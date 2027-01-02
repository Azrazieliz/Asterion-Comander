package com.asterion.control;

import java.nio.ByteBuffer;
import java.security.MessageDigest;
import java.util.HashSet;
import java.util.Set;
import java.util.function.BooleanSupplier;
import org.json.JSONArray;
import org.json.JSONObject;

/** Shared original-working-raster re-observation for both still camera and
 * frozen screen sources. No capture, file reopen, external model or presumed
 * recognized text. Local observers remain reusable evidence resources. */
final class ElysiumFrozenSourceReobservation {
    private ElysiumFrozenSourceReobservation(){}
    record Outcome(Set<String> observed,boolean deferred){Outcome{observed=Set.copyOf(observed);}}
    private static void check(BooleanSupplier stop)throws InterruptedException{if(stop.getAsBoolean())throw new InterruptedException("original_visual_reobservation_retired");}
    private static boolean observed(JSONObject source,String predicate){
        JSONArray facts=source.optJSONArray("facts");for(int i=0;facts!=null&&i<facts.length();i++){JSONObject fact=facts.optJSONObject(i),atom=fact==null?null:fact.optJSONObject("atom");if(atom!=null&&predicate.equals(atom.optString("predicate")))return true;}return false;
    }
    private static boolean admittedOcr(JSONObject source){JSONArray facts=source.optJSONArray("facts");for(int i=0;facts!=null&&i<facts.length();i++){JSONObject fact=facts.optJSONObject(i),atom=fact==null?null:fact.optJSONObject("atom");if(atom==null)continue;JSONArray args=atom.optJSONArray("arguments");String predicate=atom.optString("predicate");if("local_ocr_original_raster_reobservation_scope".equals(predicate)&&args!=null&&args.length()==4&&source.optString("sourceRoot").equals(args.optString(0)))return true;if("local_ocr_resource_admitted".equals(predicate)&&args!=null&&args.length()==2&&source.optString("sourceRoot").equals(args.optString(0))&&Boolean.TRUE.equals(args.opt(1)))return true;}return false;}
    static String textKey(String objective){return "original-ocr-reobservation:"+(ControlVisualTableRefinement.applicable(objective)?"contextual-regions":"global")+":"+ControlImageTextRecognition.loadedModelRevision();}
    static boolean needed(JSONObject source,String objective,Set<String> prior)throws Exception{
        return (!prior.contains(textKey(objective))&&(ControlVisualTableRefinement.applicable(objective)||!admittedOcr(source)))||
            (ControlVisualInterfaceEvidence.applicable(objective)&&!prior.contains("interface")&&!observed(source,"image_interface_raster_audit_scope"))||
            (ControlVisualSceneEvidence.applicable(null,objective)&&!prior.contains("scene")&&!observed(source,"image_consistent_scene_graph_hypothesis"));
    }
    static Outcome observe(JSONObject source,int originalWidth,int originalHeight,int width,int height,byte[] rgb,String objective,Set<String> prior,BooleanSupplier stop)throws Exception{
        check(stop);if(width<1||height<1||(long)width*height*3!=rgb.length)throw new SecurityException("visual_reobservation_raster_extent");
        MessageDigest hash=MessageDigest.getInstance("SHA-256");hash.update(ByteBuffer.allocate(8).putInt(width).putInt(height).array());StringBuilder pin=new StringBuilder(64);for(byte b:hash.digest(rgb)){pin.append(Character.forDigit((b>>>4)&15,16));pin.append(Character.forDigit(b&15,16));}
        if(!pin.toString().equals(source.getString("sourceRevision"))||!("reviewed-image:"+pin).equals(source.getString("sourceRoot")))throw new SecurityException("visual_reobservation_original_changed");
        Set<String> done=new HashSet<>();boolean deferred=false;String text=textKey(objective);
        if(!prior.contains(text)&&(ControlVisualTableRefinement.applicable(objective)||!admittedOcr(source))){try{
            var base=ControlImageTextRecognition.inspect(width,height,rgb,stop);
            if(base==null||!base.resourceAdmitted())deferred=true;
            else{var refined=ControlImageTextRecognition.refineTable(width,height,rgb,base,objective,stop);check(stop);
                if(refined==null||!refined.resourceAdmitted())deferred=true;
                else{ControlImageEvidence.appendReobservedText(source,width,height,refined,ControlReviewedEvidence.sha(objective));done.add(text);done.add(textKey(objective));}
            }
        }catch(InterruptedException stopped){throw stopped;}catch(Exception|OutOfMemoryError unavailable){deferred=true;}}
        if(ControlVisualInterfaceEvidence.applicable(objective)&&!prior.contains("interface")&&!observed(source,"image_interface_raster_audit_scope"))try{
            var measurements=ControlImageMeasurements.inspect(ControlImageMeasurements.DEFAULT_QUESTION,originalWidth,originalHeight,width,height,rgb,stop);
            ControlVisualInterfaceEvidence.append(source,width,height,rgb,measurements,stop);done.add("interface");
        }catch(InterruptedException stopped){throw stopped;}catch(Exception|OutOfMemoryError unavailable){deferred=true;}
        if(ControlVisualSceneEvidence.applicable(null,objective)&&!prior.contains("scene")&&!observed(source,"image_consistent_scene_graph_hypothesis"))try{
            // Preserve a previously admitted structural hypothesis as its own
            // exact observation. Add only genuinely new facts from this pass.
            JSONObject candidate=new JSONObject(source.toString()).put("facts",new JSONArray());ControlVisualSceneEvidence.appendToReviewedSource(candidate,ControlVisualSceneEvidence.inspect(width,height,rgb,stop));
            JSONArray facts=source.getJSONArray("facts"),newFacts=candidate.getJSONArray("facts");Set<String> used=new HashSet<>();for(int i=0;i<facts.length();i++)used.add(facts.getJSONObject(i).getString("id"));
            for(int i=0;i<newFacts.length();i++){JSONObject fact=newFacts.getJSONObject(i);if(used.add(fact.getString("id")))facts.put(fact);}
            if(newFacts.length()>0)done.add("scene");else deferred=true;
        }catch(InterruptedException stopped){throw stopped;}catch(Exception|OutOfMemoryError unavailable){deferred=true;}
        check(stop);return new Outcome(done,deferred);
    }
}
