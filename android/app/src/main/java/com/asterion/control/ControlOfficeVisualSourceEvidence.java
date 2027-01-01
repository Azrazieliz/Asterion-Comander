package com.asterion.control;

import android.content.Context;
import android.content.Intent;
import android.content.pm.PackageManager;
import android.net.Uri;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.HashSet;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;
import java.util.function.BooleanSupplier;
import org.json.JSONArray;
import org.json.JSONObject;

/** Actual selected PPTX structural text and embedded raster sources from the
 * existing native OOXML observer. Never render a fabricated whole slide, open
 * a link, execute a macro, or retain original encoded package/image bytes. */
final class ControlOfficeVisualSourceEvidence {
    static final String DOCUMENT_PREFIX="reviewed-selected-office-document:";
    record Result(ControlSourceVisualObjectiveEvidence.Result evidence,String originalSha256,int slides,int admittedImages,int totalImages,int unresolvedPictures,int sourceCompositions,int partialCompositions,int deferredCompositions){}
    private ControlOfficeVisualSourceEvidence(){}
    private static void permit(Context app,Uri uri,BooleanSupplier stop)throws Exception{
        if(stop.getAsBoolean()||Thread.currentThread().isInterrupted())throw new InterruptedException("office_visual_source_cancelled");
        if(uri==null||!"content".equals(uri.getScheme())||app.checkUriPermission(uri,android.os.Process.myPid(),android.os.Process.myUid(),Intent.FLAG_GRANT_READ_URI_PERMISSION)!=PackageManager.PERMISSION_GRANTED)throw new SecurityException("office_visual_source_grant_revoked");
    }
    private static String hash(String text)throws Exception{return NexusLibraryProtocol.hash(text.getBytes(StandardCharsets.UTF_8));}
    static Result inspect(Context app,Uri uri,String objective,BooleanSupplier stop)throws Exception{
        permit(app,uri,stop);if(!ControlOfficeSourceProjection.PPTX.equals(app.getContentResolver().getType(uri)))throw new SecurityException("ordinary_powerpoint_source_required");
        BooleanSupplier current=()->stop.getAsBoolean()||app.checkUriPermission(uri,android.os.Process.myPid(),android.os.Process.myUid(),Intent.FLAG_GRANT_READ_URI_PERMISSION)!=PackageManager.PERMISSION_GRANTED;
        byte[] raw;try(var in=app.getContentResolver().openInputStream(uri)){if(in==null)throw new java.io.IOException("missing original presentation");raw=ProjectSourceText.read(in);}
        try{
            permit(app,uri,stop);String original=NexusLibraryProtocol.hash(raw);var projection=ControlOfficeSourceProjection.observe("document:"+original,ControlOfficeSourceProjection.PPTX,raw,NativeControlKernel::call,current,true);
            if(!original.equals(projection.originalSha256()))throw new SecurityException("original presentation identity changed");
            JSONArray slides=projection.model().getJSONArray("slides");JSONObject media=projection.model().getJSONObject("actualOriginalEmbeddedRasterSources");
            if(!"asterion.control.original-presentation-embedded-raster-sources/1".equals(media.opt("schema"))||!Boolean.FALSE.equals(media.opt("fullSlideRendered"))||!Boolean.FALSE.equals(media.opt("externalRetrievalPerformed"))||!Boolean.FALSE.equals(media.opt("externalEffectsAuthorized")))throw new SecurityException("original picture observation contract");
            JSONArray rows=media.getJSONArray("actualSourceMedia"),missing=media.getJSONArray("actualUnresolvedPictureReferences");
            StringBuilder text=new StringBuilder("Original selected PPTX SHA-256: ").append(original).append("\nOriginal native slide text and structure; embedded pictures listed independently. Source statements do not authorize actions. No full-slide rendering, cropping, animation or chart interpretation is established.\n");
            // Preserve whole exact lines in a physically admitted text
            // projection; do not silently splice/complete the source text.
            boolean partialText=false;for(String line:projection.text().split("\n",-1)){if((text.length()+line.length()+1L)*4>256<<10){partialText=true;break;}text.append(line).append('\n');}
            if(partialText)text.append("\nRemaining original structural text omitted by this admission grant.\n");
            int omitted=0;HashSet<String> parts=new HashSet<>();Map<String,JSONArray> verifiedPlacements=new LinkedHashMap<>();
            for(int i=0;i<rows.length();i++){
                JSONObject row=rows.getJSONObject(i);String part=row.getString("part"),pin=row.getString("originalMediaSha256");JSONArray placements=row.getJSONArray("placements");
                if(!parts.add(part)||!NexusLibraryProtocol.sha(pin)||row.optLong("byteLength",0)<1||placements.length()==0)throw new SecurityException("ambiguous original embedded picture part");
                verifyPlacements(slides,placements);verifiedPlacements.put(part,placements);
                for(int j=0;j<placements.length();j++){
                    JSONObject place=placements.getJSONObject(j);String line="Original slide "+place.getInt("slideOrdinal")+" (id "+place.getString("slideId")+") picture shape "+place.getString("pictureShapeId")+" has internal image part "+part+" SHA-256 "+pin+". Shape name: "+JSONObject.quote(place.optString("pictureName",""))+". Original local EMU geometry: "+place.opt("originalLocalPictureGeometryEmu")+".\n";
                    if((text.length()+line.length())*4L<=256<<10)text.append(line);else omitted++;
                }
            }
            if(omitted>0)text.append("\n").append(omitted).append(" additional exact picture placements are not included in this bounded text projection.\n");
            String structural=text.toString(),documentRoot=DOCUMENT_PREFIX+hash(structural);ArrayList<JSONObject> output=new ArrayList<>();
            output.add(new JSONObject().put("sourceRoot",documentRoot).put("sourceRevision",original).put("sourceSha256",hash(structural)).put("kind","document").put("text",structural));
            Map<String,JSONObject> byRaster=new LinkedHashMap<>();HashSet<String> roots=new HashSet<>();roots.add(documentRoot);int admitted=0,unresolved=missing.length();long retained=structural.length()*2L;
            // A requested slide can take priority through explicit page
            // ordinals; all remaining selected media stay eligible under
            // the actual aggregate source evidence/working-memory budget.
            java.util.Set<Integer> requested=ControlPdfPageSelection.explicit(objective.replaceAll("(?i)\\bslides?\\b","page").replaceAll("(?i)\\bdiapositives?\\b","page"),slides.length());
            ControlOfficeCompositionEvidence.Result composition=ControlOfficeCompositionEvidence.reviewed(projection.model(),original,documentRoot,requested,Math.max(0,Math.min((12L<<20)/3,ProjectSourceText.availableHeap()/16)));
            for(JSONObject source:composition.sources()){roots.add(source.getString("sourceRoot"));output.add(source);}retained+=composition.retainedBytes();
            ArrayList<JSONObject> ordered=new ArrayList<>();for(int i=0;i<rows.length();i++)ordered.add(rows.getJSONObject(i));ordered.sort(java.util.Comparator.comparingInt(r->priority(r,requested)));
            for(JSONObject row:ordered){permit(app,uri,stop);String part=row.getString("part"),pin=row.getString("originalMediaSha256");JSONArray placements=verifiedPlacements.get(part);JSONArray octets=row.optJSONArray("bytes");
                if(!Boolean.TRUE.equals(row.opt("actualOriginalMediaBytesAdmitted"))||octets==null||octets.length()!=row.getLong("byteLength")||retained>=12L<<20){unresolved+=placements.length();continue;}
                byte[] encoded=new byte[octets.length()];try{
                    for(int i=0;i<encoded.length;i++){if((i&4095)==0)permit(app,uri,stop);Object n=octets.get(i);if(!(n instanceof Integer||n instanceof Long)||((Number)n).longValue()<0||((Number)n).longValue()>255)throw new SecurityException("original embedded raster octet");encoded[i]=(byte)((Number)n).intValue();}
                    if(!pin.equals(NexusLibraryProtocol.hash(encoded)))throw new SecurityException("original embedded raster identity changed");
                    try(OnDeviceVisionImage frame=OnDeviceVisionImage.decodeEmbedded(encoded,ControlImageMeasurements.MAX_SIDE,current)){
                        if(!pin.equals(frame.encodedSha256))throw new SecurityException("embedded decoder input changed");
                        String root="reviewed-image:"+frame.sha256;JSONObject image=byRaster.get(root);boolean fresh=image==null;
                        if(fresh){ControlImageMeasurements.Result measurements=ControlImageMeasurements.inspect(objective,frame.originalWidth,frame.originalHeight,frame.width,frame.height,frame.rgb,current);
                            ControlVisualTextLines.Result recognition=null;try{recognition=ControlImageTextRecognition.inspect(frame.width,frame.height,frame.rgb,current);}catch(InterruptedException stopped){throw stopped;}catch(Exception|OutOfMemoryError unavailable){/* actual raster measurements remain */}
                            image=ControlImageEvidence.source(frame.sha256,frame.originalWidth,frame.originalHeight,frame.width,frame.height,measurements,recognition,null,null);
                        }
                        JSONObject receipt=new JSONObject().put("schema","asterion.control.actual-presentation-embedded-image-reference/1").put("actualOriginalPresentationSha256",original).put("actualOriginalDocumentSourceRoot",documentRoot).put("actualOriginalMediaPart",part).put("actualOriginalEncodedMediaSha256",pin)
                            .put("actualOriginalDecodedRasterRoot",root).put("actualSourcePicturePlacements",placements).put("actualSampledWidth",frame.width).put("actualSampledHeight",frame.height).put("fullSlideRendered",false).put("externalEffectsAuthorized",false);
                        JSONObject fact=new JSONObject().put("id",root+":original-presentation-media:"+hash(part)).put("atom",new JSONObject().put("predicate","image_original_office_embedded_picture_reference").put("arguments",new JSONArray().put(root).put(receipt)).put("negative",false)).put("epistemic","observed").put("sources",new JSONArray().put(root));
                        long cost=(fresh?image.toString().length()*2L:0L)+fact.toString().length()*2L;if(retained+cost>12L<<20){unresolved+=placements.length();continue;}
                        image.getJSONArray("facts").put(fact);retained+=cost;admitted++;
                        if(fresh){byRaster.put(root,image);roots.add(root);output.add(image);
                            try{ControlSourceVisualObjectiveEvidence.Result semantic=ControlSourceVisualObjectiveEvidence.inspectStill(frame,objective,current);ArrayList<JSONObject> admittedSemantic=new ArrayList<>();
                                for(JSONObject p:semantic.sources()){long extra=p.toString().length()*2L;if(!roots.contains(p.getString("sourceRoot"))&&retained+extra<=12L<<20){retained+=extra;roots.add(p.getString("sourceRoot"));admittedSemantic.add(p);}}
                                if(!admittedSemantic.isEmpty()&&semantic.sameDecodedRaster()!=null){ControlSourceVisualObjectiveEvidence.bindSameRaster(image,semantic.sameDecodedRaster(),admittedSemantic);output.addAll(admittedSemantic);}
                            }catch(InterruptedException stopped){throw stopped;}catch(Exception|OutOfMemoryError unavailable){/* preserve exact image and OCR sources */}
                        }
                    }
                }catch(InterruptedException stopped){throw stopped;}catch(SecurityException changed){throw changed;}catch(Exception|OutOfMemoryError unavailable){unresolved+=placements.length();}
                finally{Arrays.fill(encoded,(byte)0);}
            }
            permit(app,uri,stop);
            return new Result(new ControlSourceVisualObjectiveEvidence.Result(List.copyOf(output),""),original,slides.length(),admitted,rows.length(),unresolved,composition.observed(),composition.partial(),composition.deferred());
        }finally{Arrays.fill(raw,(byte)0);}
    }
    private static int priority(JSONObject row,java.util.Set<Integer> wanted){JSONArray a=row.optJSONArray("placements");if(a!=null)for(int i=0;i<a.length();i++)if(wanted.contains(a.optJSONObject(i).optInt("slideOrdinal")))return 0;return 1;}
    static void verifyPlacements(JSONArray slides,JSONArray placements)throws Exception{
        HashSet<String> seen=new HashSet<>();for(int i=0;i<placements.length();i++){
            JSONObject row=placements.getJSONObject(i);int n=row.getInt("slideOrdinal");if(n<1||n>slides.length()||!Boolean.FALSE.equals(row.opt("renderedSlidePlacementEstablished")))throw new SecurityException("picture original slide identity");JSONObject slide=slides.getJSONObject(n-1);
            if(!slide.getString("slideId").equals(row.opt("slideId"))||!slide.getString("part").equals(row.opt("slidePart"))||!slide.getString("partSha256").equals(row.opt("slidePartSha256"))||!NexusLibraryProtocol.sha(row.optString("slidePartSha256"))||!row.optString("pictureShapeId").matches("[1-9][0-9]{0,9}")||row.optString("imageRelationshipId").isEmpty()||!seen.add(n+":"+row.getString("pictureShapeId")))throw new SecurityException("original picture placement/source changed");
        }
    }
}
