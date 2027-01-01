package com.asterion.control;
import org.json.JSONArray;
import org.json.JSONObject;
import java.nio.charset.StandardCharsets;
import java.util.function.BooleanSupplier;
/** Same native conventional Office observer, used by owner-selected local
 * document source intake and transient owner-scoped Nexus. Does not read
 * external links, run formulas, retain the archive or execute a revision. */
final class ControlOfficeSourceProjection {
    static final String XLSX="application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",PPTX="application/vnd.openxmlformats-officedocument.presentationml.presentation";
    static boolean supports(String mime){return XLSX.equals(mime)||PPTX.equals(mime);}
    record Projection(String text,String originalSha256,String textSha256,JSONObject model){}
    static JSONObject analyzeSpreadsheet(String root,byte[] raw,String objective,ControlNativeCognition.Kernel kernel,BooleanSupplier cancelled)throws Exception{
        if(root==null||root.isBlank()||raw==null||raw.length==0||objective==null||objective.isBlank())throw new IllegalArgumentException("exact_original_workbook_objective_required");
        long grant=ProjectSourceText.availableHeap()/3,required=Math.multiplyExact((long)raw.length,32L);if(grant<required)throw new ProjectSourceText.ResourceLimit("original_workbook_analysis_resource_not_admitted");
        String hash=NexusLibraryProtocol.hash(raw);JSONArray bytes=new JSONArray();for(int i=0;i<raw.length;i++){if((i&4095)==0&&cancelled.getAsBoolean())throw new InterruptedException("office_source_retired");bytes.put(raw[i]&255);}
        JSONObject result=kernel.call(new JSONObject().put("operation","cognition.integration.office.analyze").put("sourceRoot",root).put("mime",XLSX).put("sha256",hash).put("bytes",bytes).put("objective",objective)
            .put("grant",new JSONObject().put("memoryBytes",grant).put("work",Math.max(10000000L,Math.multiplyExact((long)raw.length,1024L)))));
        if(cancelled.getAsBoolean())throw new InterruptedException("office_source_retired");
        if("unresolved".equals(result.opt("state"))&&Boolean.FALSE.equals(result.opt("externalEffectsAuthorized")))return null;
        if(!"asterion.control.original-office-relational-answer/1".equals(result.opt("schema"))||!"answered".equals(result.opt("state"))||!hash.equals(result.opt("originalSha256"))||!root.equals(result.opt("originalSource"))||!objective.equals(result.opt("originalObjective"))||!Boolean.FALSE.equals(result.opt("formulaExecutionEstablished"))||!Boolean.FALSE.equals(result.opt("externalRetrievalPerformed"))||!Boolean.FALSE.equals(result.opt("externalEffectsAuthorized")))throw new SecurityException("actual_original_workbook_analysis_required");
        JSONArray witnesses=result.getJSONArray("observationWitnesses");if(witnesses.length()<1)throw new SecurityException("no exact workbook analysis witnesses");
        for(int i=0;i<witnesses.length();i++){JSONObject source=witnesses.getJSONObject(i).getJSONObject("originalCellOrRowEvidence");if(!NexusLibraryProtocol.sha(source.optString("partSha256"))||!source.has("sheet")||!source.has("value"))throw new SecurityException("invalid original workbook witness");}
        return result;
    }
    static Projection observe(String root,String mime,byte[] raw,ControlNativeCognition.Kernel kernel,BooleanSupplier cancelled)throws Exception{return observe(root,mime,raw,kernel,cancelled,false);}
    static Projection observe(String root,String mime,byte[] raw,ControlNativeCognition.Kernel kernel,BooleanSupplier cancelled,boolean embeddedRasters)throws Exception{
        if(!supports(mime)||root==null||root.isBlank()||raw==null||raw.length==0)throw new IllegalArgumentException("exact_original_office_source_required");
        long grant=ProjectSourceText.availableHeap()/3,required=Math.multiplyExact((long)raw.length,32L);if(grant<required)throw new ProjectSourceText.ResourceLimit("original_office_projection_resource_not_admitted");
        String hash=NexusLibraryProtocol.hash(raw);if(cancelled.getAsBoolean())throw new InterruptedException("office_source_retired");
        JSONArray bytes=new JSONArray();for(int i=0;i<raw.length;i++){if((i&4095)==0&&cancelled.getAsBoolean())throw new InterruptedException("office_source_retired");bytes.put(raw[i]&255);}
        JSONObject result=kernel.call(new JSONObject().put("operation","cognition.integration.office.observe").put("includeEmbeddedRasterSources",embeddedRasters).put("includeSlideCompositions",embeddedRasters).put("sourceRoot",root).put("mime",mime).put("sha256",hash).put("bytes",bytes)
            .put("grant",new JSONObject().put("memoryBytes",grant).put("work",Math.max(10000000L,Math.multiplyExact((long)raw.length,1024L)))));
        if(cancelled.getAsBoolean())throw new InterruptedException("office_source_retired");
        if(!"asterion.control.conventional-office-observation/1".equals(result.opt("schema"))||!"observed".equals(result.opt("state"))||!hash.equals(result.opt("originalSha256"))||!root.equals(result.opt("originalSource"))||!mime.equals(result.opt("mime"))||!Boolean.FALSE.equals(result.opt("externalRetrievalPerformed"))||!Boolean.FALSE.equals(result.opt("externalEffectsAuthorized")))throw new SecurityException("actual_original_office_observation_required");
        JSONObject model=result.getJSONObject("model");StringBuilder projection=new StringBuilder("Exact owner-reviewed Office package structural observation. Original SHA-256: "+hash+"\n");
        if("spreadsheet".equals(model.opt("kind"))&&XLSX.equals(mime)){
            JSONArray sheets=model.getJSONArray("worksheets");for(int i=0;i<sheets.length();i++){JSONObject sheet=sheets.getJSONObject(i);projection.append("\nWorksheet ").append(sheet.getString("name")).append(" (exact part SHA-256 ").append(sheet.getString("partSha256")).append(").\n");
                JSONArray cells=sheet.getJSONArray("cells");for(int j=0;j<cells.length();j++){if(cancelled.getAsBoolean())throw new InterruptedException("office_source_retired");if(projection.length()*2L>grant/4)throw new ProjectSourceText.ResourceLimit("original_office_text_projection_resource_not_admitted");JSONObject cell=cells.getJSONObject(j);if(!Boolean.FALSE.equals(cell.opt("formulaEvaluated")))throw new SecurityException("unexpected_formula_execution");projection.append("Cell ").append(cell.getString("address")).append(" has ").append(cell.getString("kind")).append(" value ").append((cell.get("value") instanceof String text?JSONObject.quote(text):String.valueOf(cell.get("value")))).append('.');if(!cell.isNull("formula"))projection.append(" Original formula text: ").append(JSONObject.quote(cell.getString("formula"))).append("; cached value only, not evaluated.");projection.append('\n');}}
        }else if("presentation".equals(model.opt("kind"))&&PPTX.equals(mime)){
            JSONArray slides=model.getJSONArray("slides");for(int i=0;i<slides.length();i++){JSONObject slide=slides.getJSONObject(i);projection.append("\nSlide ").append(i+1).append(" (id ").append(slide.getString("slideId")).append(", exact part SHA-256 ").append(slide.getString("partSha256")).append(").\n");JSONArray shapes=slide.getJSONArray("shapes");for(int j=0;j<shapes.length();j++){if(cancelled.getAsBoolean())throw new InterruptedException("office_source_retired");if(projection.length()*2L>grant/4)throw new ProjectSourceText.ResourceLimit("original_office_text_projection_resource_not_admitted");JSONObject shape=shapes.getJSONObject(j);projection.append("Shape ").append(shape.getString("shapeId")).append(" ").append(shape.optString("name")).append(" contains ").append(JSONObject.quote(shape.getString("text")));JSONObject geometry=shape.optJSONObject("geometryEmu");if(geometry!=null)projection.append("; original package geometry EMU ").append(geometry);projection.append(".\n");}}
        }else throw new SecurityException("Office structural model changed");
        if(cancelled.getAsBoolean())throw new InterruptedException("office_source_retired");
        projection.append("\nThis structural projection does not establish formula results, rendered appearance, animation, external links or complete package interpretation.");String text=projection.toString();return new Projection(text,hash,NexusLibraryProtocol.hash(text.getBytes(StandardCharsets.UTF_8)),model);
    }
}
