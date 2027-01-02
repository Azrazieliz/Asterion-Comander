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
    static final String DOCX="application/vnd.openxmlformats-officedocument.wordprocessingml.document";
    static boolean visualSupports(String mime){return PPTX.equals(mime)||DOCX.equals(mime);}
    static boolean ordinaryDocumentSupports(String mime){return visualSupports(mime)||XLSX.equals(mime);}
    /** The ordinary native DOCX text codec and exact embedded raster observer
     * share the original selected bytes; neither claims original pagination. */
    static Projection observeVisualDocument(String root,String mime,byte[] raw,ControlNativeCognition.Kernel kernel,BooleanSupplier cancelled)throws Exception{
        if(PPTX.equals(mime))return observe(root,mime,raw,kernel,cancelled,true);
        if(!DOCX.equals(mime)||root==null||root.isBlank()||raw==null||raw.length==0)throw new IllegalArgumentException("exact_original_docx_source_required");
        long grant=ProjectSourceText.availableHeap()/3,required=Math.multiplyExact((long)raw.length,32L);if(grant<required)throw new ProjectSourceText.ResourceLimit("original_docx_source_resource_not_admitted");
        String hash=NexusLibraryProtocol.hash(raw);JSONArray bytes=new JSONArray();for(int i=0;i<raw.length;i++){if((i&4095)==0&&cancelled.getAsBoolean())throw new InterruptedException("docx_source_retired");bytes.put(raw[i]&255);}
        JSONObject budget=new JSONObject().put("memoryBytes",grant).put("work",Math.max(10000000L,Math.multiplyExact((long)raw.length,1024L)));
        JSONObject decoded=kernel.call(new JSONObject().put("operation","cognition.integration.document.read").put("sourceRoot",root).put("mime",mime).put("sha256",hash).put("bytes",bytes).put("grant",budget));
        if(cancelled.getAsBoolean())throw new InterruptedException("docx_source_retired");JSONObject doc=decoded.getJSONObject("documentSource");String text=doc.getString("sourceText"),textSha=NexusLibraryProtocol.hash(text.getBytes(StandardCharsets.UTF_8));
        if(!"asterion.control.native-document-projection/1".equals(decoded.opt("schema"))||!"observed".equals(decoded.opt("state"))||!root.equals(decoded.opt("originalSource"))||!hash.equals(decoded.opt("originalArtifactSha256"))||!root.equals(doc.opt("sourceRoot"))||!hash.equals(doc.opt("sourceRevision"))||!textSha.equals(doc.opt("sourceSha256"))||!Boolean.FALSE.equals(decoded.opt("originalPackageFullyInterpreted"))||!Boolean.FALSE.equals(decoded.opt("externalEffectsAuthorized")))throw new SecurityException("actual_original_docx_text_observation_required");
        JSONObject media;try{media=kernel.call(new JSONObject().put("operation","cognition.integration.office.observe").put("sourceRoot",root).put("mime",mime).put("sha256",hash).put("bytes",bytes).put("includeEmbeddedRasterSources",true).put("grant",budget));}
        catch(InterruptedException stopped){throw stopped;}catch(Exception|OutOfMemoryError unavailable){if(cancelled.getAsBoolean())throw new InterruptedException("docx_source_retired");JSONObject unresolved=new JSONObject().put("schema","asterion.control.original-docx-embedded-raster-sources/1").put("actualEmbeddedMediaInventoryEstablished",false).put("actualSourceMedia",new JSONArray()).put("actualUnresolvedPictureReferences",new JSONArray().put(new JSONObject().put("reason","Original internal drawing inventory unavailable under native resource or format support"))).put("fullDocumentRendered",false).put("externalRetrievalPerformed",false).put("externalEffectsAuthorized",false);return new Projection(text,hash,textSha,new JSONObject().put("kind","document").put("actualOriginalEmbeddedRasterSources",unresolved).put("nativeMainBodyTextCoverage",doc.getJSONObject("coverage")));}
        if(cancelled.getAsBoolean())throw new InterruptedException("docx_source_retired");
        if(!"asterion.control.conventional-office-observation/1".equals(media.opt("schema"))||!"observed".equals(media.opt("state"))||!root.equals(media.opt("originalSource"))||!mime.equals(media.opt("mime"))||!hash.equals(media.opt("originalSha256"))||!Boolean.FALSE.equals(media.opt("externalEffectsAuthorized"))||!Boolean.FALSE.equals(media.opt("externalRetrievalPerformed"))||!Boolean.FALSE.equals(media.opt("fullPackageInterpretationEstablished")))throw new SecurityException("actual_original_docx_raster_observation_required");
        JSONObject model=media.getJSONObject("model");if(!"document".equals(model.opt("kind")))throw new SecurityException("original_docx_model_changed");
        return new Projection(text,hash,textSha,model.put("nativeMainBodyTextCoverage",doc.getJSONObject("coverage")));
    }
    record Projection(String text,String originalSha256,String textSha256,JSONObject model){}
    static JSONObject analyzeSpreadsheet(String root,byte[] raw,String objective,ControlNativeCognition.Kernel kernel,BooleanSupplier cancelled)throws Exception{
        if(root==null||root.isBlank()||raw==null||raw.length==0||objective==null||objective.isBlank())throw new IllegalArgumentException("exact_original_workbook_objective_required");
        long grant=ProjectSourceText.availableHeap()/3,required=Math.multiplyExact((long)raw.length,32L);if(grant<required)throw new ProjectSourceText.ResourceLimit("original_workbook_analysis_resource_not_admitted");
        String hash=NexusLibraryProtocol.hash(raw);JSONArray bytes=new JSONArray();for(int i=0;i<raw.length;i++){if((i&4095)==0&&cancelled.getAsBoolean())throw new InterruptedException("office_source_retired");bytes.put(raw[i]&255);}
        JSONObject result=kernel.call(new JSONObject().put("operation","cognition.integration.office.analyze").put("sourceRoot",root).put("mime",XLSX).put("sha256",hash).put("bytes",bytes).put("objective",objective)
            .put("grant",new JSONObject().put("memoryBytes",grant).put("work",Math.max(10000000L,Math.multiplyExact((long)raw.length,1024L)))));
        if(cancelled.getAsBoolean())throw new InterruptedException("office_source_retired");
        if("unresolved".equals(result.opt("state"))&&Boolean.FALSE.equals(result.opt("externalEffectsAuthorized")))return null;
        if(!"asterion.control.original-office-relational-answer/1".equals(result.opt("schema"))||!"answered".equals(result.opt("state"))||!hash.equals(result.opt("originalSha256"))||!root.equals(result.opt("originalSource"))||!objective.equals(result.opt("originalObjective"))||!Boolean.FALSE.equals(result.opt("externalRetrievalPerformed"))||!Boolean.FALSE.equals(result.opt("externalEffectsAuthorized")))throw new SecurityException("actual_original_workbook_analysis_required");
        ControlOfficeFormulaEvidence.validateAnalysis(result);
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
            var derived=ControlOfficeFormulaEvidence.projection(model);
            JSONArray sheets=model.getJSONArray("worksheets");for(int i=0;i<sheets.length();i++){JSONObject sheet=sheets.getJSONObject(i);projection.append("\nWorksheet ").append(sheet.getString("name")).append(" (exact part SHA-256 ").append(sheet.getString("partSha256")).append(").\n");
                JSONArray cells=sheet.getJSONArray("cells");for(int j=0;j<cells.length();j++){if(cancelled.getAsBoolean())throw new InterruptedException("office_source_retired");if(projection.length()*2L>grant/4)throw new ProjectSourceText.ResourceLimit("original_office_text_projection_resource_not_admitted");JSONObject cell=cells.getJSONObject(j);if(!Boolean.FALSE.equals(cell.opt("formulaEvaluated")))throw new SecurityException("unexpected_formula_execution");projection.append("Cell ").append(cell.getString("address")).append(" has ").append(cell.getString("kind")).append(cell.isNull("formula")?" original nonformula value ":" saved formula cache (not validated result) ").append((cell.get("value") instanceof String text?JSONObject.quote(text):String.valueOf(cell.get("value")))).append('.');if(!cell.isNull("formula"))projection.append(" Original formula text: ").append(JSONObject.quote(cell.getString("formula"))).append("; saved cached value is not a recomputed result.");JSONObject formula=derived.getOrDefault(sheet.getString("name"),java.util.Map.of()).get(cell.getString("address"));if(formula!=null){if("derived".equals(formula.opt("state")))projection.append(" Independently recomputed native pure formula value: ").append((formula.get("derivedValue") instanceof String value?JSONObject.quote(value):String.valueOf(formula.get("derivedValue")))).append("; cached value not used to derive result; direct original dependencies: ").append(formula.getJSONArray("directOriginalDependencies")).append(".");else projection.append(" Native formula unresolved: ").append(JSONObject.quote(formula.getString("unresolvedReason"))).append(".");}projection.append('\n');}}
        }else if("presentation".equals(model.opt("kind"))&&PPTX.equals(mime)){
            JSONArray slides=model.getJSONArray("slides");for(int i=0;i<slides.length();i++){JSONObject slide=slides.getJSONObject(i);projection.append("\nSlide ").append(i+1).append(" (id ").append(slide.getString("slideId")).append(", exact part SHA-256 ").append(slide.getString("partSha256")).append(").\n");JSONArray shapes=slide.getJSONArray("shapes");for(int j=0;j<shapes.length();j++){if(cancelled.getAsBoolean())throw new InterruptedException("office_source_retired");if(projection.length()*2L>grant/4)throw new ProjectSourceText.ResourceLimit("original_office_text_projection_resource_not_admitted");JSONObject shape=shapes.getJSONObject(j);projection.append("Shape ").append(shape.getString("shapeId")).append(" ").append(shape.optString("name")).append(" contains ").append(JSONObject.quote(shape.getString("text")));JSONObject geometry=shape.optJSONObject("geometryEmu");if(geometry!=null)projection.append("; original package geometry EMU ").append(geometry);projection.append(".\n");}}
        }else throw new SecurityException("Office structural model changed");
        if(cancelled.getAsBoolean())throw new InterruptedException("office_source_retired");
        projection.append("\nThis structural projection distinguishes saved formula caches from any separately identified native pure derivation; it does not establish unreported formula results, rendered appearance, animation, external links or complete package interpretation.");String text=projection.toString();return new Projection(text,hash,NexusLibraryProtocol.hash(text.getBytes(StandardCharsets.UTF_8)),model);
    }
}
