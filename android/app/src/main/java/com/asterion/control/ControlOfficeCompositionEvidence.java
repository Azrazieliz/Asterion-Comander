package com.asterion.control;

import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.HashSet;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;
import java.util.Set;
import org.json.JSONArray;
import org.json.JSONObject;

/** Exact native OOXML slide composition facts, independent from sampled
 * picture pixels. No manufactured slide raster or installed Office engine. */
final class ControlOfficeCompositionEvidence {
    static final String PREFIX="reviewed-selected-office-composition:";
    record Result(List<JSONObject> sources,int observed,int partial,int deferred,long retainedBytes){}
    private ControlOfficeCompositionEvidence(){}
    static Result reviewed(JSONObject model,String original,String documentRoot,Set<Integer> requested,long grant)throws Exception{
        JSONArray originalSlides=model.getJSONArray("slides");JSONObject compositions=model.getJSONObject("actualOriginalSlideCompositions");
        if(!"asterion.control.original-presentation-slide-compositions/1".equals(compositions.opt("schema"))||!Boolean.FALSE.equals(compositions.opt("actualRenderedAppearanceEstablished"))||!Boolean.FALSE.equals(compositions.opt("externalEffectsAuthorized"))||!Boolean.FALSE.equals(compositions.opt("externalRetrievalPerformed")) )throw new SecurityException("original slide composition source contract");
        if("original-composition-unresolved".equals(compositions.opt("state")))return new Result(List.of(),0,0,originalSlides.length(),0);
        if(!NexusLibraryProtocol.sha(compositions.optString("actualOriginalPresentationMainPartSha256")))throw new SecurityException("original presentation main part identity missing");
        JSONArray actualSlides=compositions.getJSONArray("actualSlides");if(actualSlides.length()!=originalSlides.length())throw new SecurityException("original slide composition inventory differs");
        ArrayList<JSONObject> ordered=new ArrayList<>();for(int i=0;i<actualSlides.length();i++){
            JSONObject row=actualSlides.getJSONObject(i),slide=originalSlides.getJSONObject(i);if(row.getInt("slideOrdinal")!=i+1||!slide.getString("slideId").equals(row.opt("slideId"))||!slide.getString("part").equals(row.opt("slidePart"))||!slide.getString("partSha256").equals(row.opt("slidePartSha256"))||!NexusLibraryProtocol.sha(row.optString("slidePartSha256"))||!Boolean.FALSE.equals(row.opt("actualRenderedAppearanceEstablished")))throw new SecurityException("original slide composition provenance changed");
            verifyElements(row,slide);ordered.add(row);
        }
        ordered.sort(java.util.Comparator.comparingInt(r->requested.contains(r.optInt("slideOrdinal"))?0:1));
        ArrayList<JSONObject> sources=new ArrayList<>();long retained=0;int complete=0,partial=0,deferred=0;
        for(JSONObject slide:ordered){
            JSONObject body=new JSONObject().put("schema","asterion.control.actual-selected-presentation-slide-composition/1").put("actualOriginalPresentationSha256",original).put("actualOriginalDocumentSourceRoot",documentRoot)
                .put("actualOriginalPresentationMainPart",compositions.getString("actualOriginalPresentationMainPart")).put("actualOriginalPresentationMainPartSha256",compositions.getString("actualOriginalPresentationMainPartSha256")).put("slide",slide)
                .put("actualRenderedAppearanceEstablished",false).put("externalEffectsAuthorized",false);
            String text=body.toString(),pin=NexusLibraryProtocol.hash(text.getBytes(StandardCharsets.UTF_8)),root=PREFIX+pin;
            JSONObject header=new JSONObject(body.toString()),headerSlide=header.getJSONObject("slide");JSONArray elements=headerSlide.getJSONArray("actualSourceElements");headerSlide.remove("actualSourceElements");
            JSONArray facts=new JSONArray().put(fact(root,"slide","image_original_office_slide_composition",new JSONArray().put(root).put(header)));
            // Every fact is separately admissible under the shared adaptive
            // graph budget. Exact shape identity is kept, not text equality.
            for(int i=0;i<elements.length();i++){
                JSONObject element=elements.getJSONObject(i);facts.put(fact(root,"element:"+element.getString("occurrencePath"),"image_original_office_slide_element",new JSONArray().put(root).put(header).put(element)));
            }
            JSONObject source=new JSONObject().put("sourceRoot",root).put("sourceRevision",pin).put("sourceSha256",pin).put("kind","typed-observation").put("text",text).put("facts",facts);
            long cost=source.toString().length()*2L;if(cost>grant-retained){deferred++;continue;}
            retained+=cost;sources.add(source);if(Boolean.TRUE.equals(slide.opt("actualSourceElementTreeInventoryComplete")))complete++;else partial++;
        }
        return new Result(List.copyOf(sources),complete,partial,deferred,retained);
    }
    private static JSONObject fact(String root,String id,String predicate,JSONArray args)throws Exception{return new JSONObject().put("id",root+":"+id).put("atom",new JSONObject().put("predicate",predicate).put("arguments",args).put("negative",false)).put("epistemic","observed").put("sources",new JSONArray().put(root));}
    static void verifyElements(JSONObject composition,JSONObject slide)throws Exception{
        JSONArray elements=composition.getJSONArray("actualSourceElements"),shapes=slide.getJSONArray("shapes");Map<String,Integer> next=new LinkedHashMap<>();Set<String> seen=new HashSet<>();Map<String,String> kinds=new LinkedHashMap<>();
        for(int i=0;i<elements.length();i++){
            JSONObject x=elements.getJSONObject(i);String occurrence=x.getString("occurrencePath"),parent=x.isNull("parentOccurrencePath")?"":x.getString("parentOccurrencePath"),kind=x.getString("actualSourceElementKind");int ordinal=x.getInt("sourceSiblingOrdinal");
            if(!Set.of("sp","pic","grpSp","graphicFrame","cxnSp","unsupported-original-element").contains(kind)||ordinal<=0||!occurrence.equals(parent.isEmpty()?Integer.toString(ordinal):parent+"."+ordinal)||ordinal!=next.getOrDefault(parent,1)||!seen.add(occurrence)||!parent.isEmpty()&&!"grpSp".equals(kinds.get(parent))||!NexusLibraryProtocol.sha(x.optString("originalSlideElementSha256"))||!Boolean.FALSE.equals(x.opt("actualRenderedAppearanceEstablished")))throw new SecurityException("original slide element inventory differs");
            next.put(parent,ordinal+1);kinds.put(occurrence,kind);JSONArray span=x.getJSONArray("originalSlideXmlByteSpan");if(span.length()!=2||span.getLong(0)<0||span.getLong(1)<=span.getLong(0))throw new SecurityException("original slide element span invalid");
            JSONArray rect=x.optJSONArray("actualDeclaredAbsoluteSlideBoundsEmu");if(rect!=null&&(rect.length()!=4||!Double.isFinite(rect.getDouble(0))||!Double.isFinite(rect.getDouble(1))||!Double.isFinite(rect.getDouble(2))||!Double.isFinite(rect.getDouble(3))||rect.getDouble(0)>=rect.getDouble(2)||rect.getDouble(1)>=rect.getDouble(3)))throw new SecurityException("declared original slide bounds invalid");
            if(!x.isNull("originalTextFromExistingNativeShapeObservation")){boolean matched=false;for(int j=0;j<shapes.length();j++){
                JSONObject existing=shapes.getJSONObject(j);if(existing.getString("shapeId").equals(x.opt("originalShapeId"))&&existing.getString("text").equals(x.opt("originalTextFromExistingNativeShapeObservation")))matched=true;}
                if(!"sp".equals(kind)||!matched)throw new SecurityException("original slide shape text witness changed");
            }
        }
    }
}
