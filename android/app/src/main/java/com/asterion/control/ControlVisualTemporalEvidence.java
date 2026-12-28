package com.asterion.control;
import android.graphics.Bitmap;import android.graphics.BitmapFactory;
import org.json.JSONArray;import org.json.JSONObject;
import java.security.MessageDigest;import java.util.Arrays;import java.util.Locale;
import java.util.function.BooleanSupplier;
/** Source-scoped temporal perception on two explicitly authorized original
 * screen previews. No capture, file access, persistence, or external action. */
final class ControlVisualTemporalEvidence {
    private static void stop(BooleanSupplier cancelled)throws InterruptedException{if(cancelled.getAsBoolean())throw new InterruptedException("visual_temporal_observation_revoked");}
    private record Sample(int width,int height,byte[] rgb,String hash){}
    private static String hash(byte[] rgb)throws Exception{StringBuilder out=new StringBuilder(64);for(byte b:MessageDigest.getInstance("SHA-256").digest(rgb))out.append(String.format(Locale.ROOT,"%02x",b&255));return out.toString();}
    private static Sample sample(byte[] encoded,int expectedWidth,int expectedHeight,BooleanSupplier cancelled)throws Exception{
        Bitmap image=BitmapFactory.decodeByteArray(encoded,0,encoded.length);if(image==null)throw new IllegalArgumentException("invalid_temporal_preview");
        byte[] rgb=null;int[] row=null;boolean success=false;try{
            if(image.getWidth()!=expectedWidth||image.getHeight()!=expectedHeight||expectedWidth<1||expectedHeight<1||(long)expectedWidth*expectedHeight>4194304L)throw new IllegalArgumentException("temporal_preview_extent");
            double factor=Math.min(1.0,320.0/Math.max(expectedWidth,expectedHeight));int w=Math.max(1,(int)Math.round(expectedWidth*factor)),h=Math.max(1,(int)Math.round(expectedHeight*factor));rgb=new byte[w*h*3];row=new int[expectedWidth];int peak=0;
            for(int y=0;y<h;y++){stop(cancelled);int top=y*expectedHeight/h,bottom=Math.max(top+1,(y+1)*expectedHeight/h);long[][] sums=new long[w][3];int[] counts=new int[w];
                for(int sy=top;sy<bottom;sy++){image.getPixels(row,0,expectedWidth,0,sy,expectedWidth,1);for(int x=0;x<w;x++){int left=x*expectedWidth/w,right=Math.max(left+1,(x+1)*expectedWidth/w);for(int sx=left;sx<right;sx++){int p=row[sx];sums[x][0]+=(p>>>16)&255;sums[x][1]+=(p>>>8)&255;sums[x][2]+=p&255;counts[x]++;}}}
                for(int x=0;x<w;x++){int at=(y*w+x)*3;for(int k=0;k<3;k++){int v=(int)Math.round((double)sums[x][k]/counts[x]);rgb[at+k]=(byte)v;peak=Math.max(peak,v);}}
            }
            if(peak<=3)throw new IllegalArgumentException("temporal_preview_has_no_visible_raster");
            Sample value=new Sample(w,h,rgb,hash(rgb));success=true;return value;
        }finally{if(!success&&rgb!=null)Arrays.fill(rgb,(byte)0);if(row!=null)Arrays.fill(row,0);image.recycle();}
    }
    record Comparison(JSONObject originalMeasurement,java.util.List<JSONObject> semanticProjections){}
    static JSONObject compare(byte[] first,byte[] second,int width,int height,BooleanSupplier cancelled)throws Exception{return compare(first,second,width,height,0,null,null,cancelled).originalMeasurement();}
    static Comparison compare(byte[] first,byte[] second,int width,int height,long elapsedUs,String objective,JSONObject leaseClock,BooleanSupplier cancelled)throws Exception{return compare(first,second,width,height,elapsedUs,objective,leaseClock,null,null,cancelled);}
    static Comparison compare(byte[] first,byte[] second,int width,int height,long elapsedUs,String objective,JSONObject leaseClock,JSONObject priorDelta,JSONObject priorOcr,BooleanSupplier cancelled)throws Exception{return compare(first,second,width,height,elapsedUs,objective,leaseClock,priorDelta,priorOcr,null,false,cancelled);}
    static Comparison compare(byte[] first,byte[] second,int width,int height,long elapsedUs,String objective,JSONObject leaseClock,JSONObject priorDelta,JSONObject priorOcr,java.util.Set<String> retainedPriorRegionOrigins,boolean retainedPriorBroaderObserverEvidence,BooleanSupplier cancelled)throws Exception{
        Sample a=null,b=null;try{a=sample(first,width,height,cancelled);b=sample(second,width,height,cancelled);stop(cancelled);
            JSONArray frames=new JSONArray();for(Sample s:new Sample[]{a,b}){JSONArray bytes=new JSONArray();for(byte pixel:s.rgb)bytes.put(pixel&255);frames.put(new JSONObject().put("width",s.width).put("height",s.height).put("rgb",bytes));}
            JSONObject result=NativeControlKernel.call(new JSONObject().put("operation","cognition.vision.temporal.compare").put("frames",frames).put("grant",new JSONObject().put("memoryBytes",192L<<20).put("patchSearchRadius",12).put("patchComparisons",800000)));
            stop(cancelled);JSONArray hashes=result.optJSONArray("sourceFrameHashes");
            if(!"asterion.control.original-temporal-visual-evidence/1".equals(result.opt("schema"))||hashes==null||hashes.length()!=2||!a.hash.equals(hashes.optString(0))||!b.hash.equals(hashes.optString(1))||!Boolean.FALSE.equals(result.opt("externalEffectsAuthorized"))||!Boolean.FALSE.equals(result.opt("semanticWorldEventEstablished")))throw new SecurityException("temporal_source_identity_or_scope");
            result.put("comparedConsentBoundPreviews",true).put("originalPreviewExtent",new JSONArray().put(width).put(height)).put("sampledPreviewExtent",new JSONArray().put(a.width).put(a.height));if(leaseClock!=null){if(leaseClock.getLong("actualLaterPreviewElapsedMs")-leaseClock.getLong("actualEarlierPreviewElapsedMs")!=elapsedUs/1000L||leaseClock.getLong("actualCaptureGeneration")<0||leaseClock.optInt("actualNativeWidth",0)<1||leaseClock.optInt("actualNativeHeight",0)<1||!Boolean.TRUE.equals(leaseClock.opt("bothPreviewRastersMapEntireSameNativeSourceViewport"))||!leaseClock.getString("reviewedFrozenOriginalRasterRoot").matches("reviewed-image:[a-f0-9]{64}"))throw new SecurityException("consented_preview_pair_clock_scope");if(leaseClock.has("actualEarlierEndpointAuthority")){
                String authority=leaseClock.getString("actualEarlierEndpointAuthority");long frozen=leaseClock.getLong("actualFrozenPreviewElapsedMs"),earlier=leaseClock.getLong("actualEarlierPreviewElapsedMs");
                if(frozen<0||earlier<frozen||!Boolean.TRUE.equals(leaseClock.opt("noUnrequestedNewCaptureOrDurableHistoryAuthorized")))throw new SecurityException("consented_preview_endpoint_authority");
                if("previous-explicitly-reviewed-pair-endpoint".equals(authority)){if(earlier<=frozen||!leaseClock.getString("actualPriorReviewedPreviewPairRoot").matches("reviewed-preview:[a-f0-9]{64}")||!a.hash.equals(leaseClock.getString("actualPriorReviewedEndpointSampledRgbSha256")))throw new SecurityException("previous_preview_endpoint_raster_changed");}
                else if(!"frozen-original-reviewed-preview".equals(authority)||earlier!=frozen||!leaseClock.isNull("actualPriorReviewedPreviewPairRoot")||!leaseClock.isNull("actualPriorReviewedEndpointSampledRgbSha256"))throw new SecurityException("frozen_preview_endpoint_authority");
                leaseClock.put("actualEarlierSampledRgbSha256",a.hash).put("actualLaterSampledRgbSha256",b.hash).put("actualSampledPreviewWidth",a.width).put("actualSampledPreviewHeight",a.height);
            }result.put("actualSameLeasePreviewClockReceipt",leaseClock);}
            // Exactly the legacy pair's already reviewed sampled RGB values.
            // OCR candidates remain source-scoped and provisional, rather
            // than asserting that UI elements appeared or disappeared.
            if(objective!=null&&elapsedUs>0){try{JSONObject text=ControlPreviewTextTransitions.inspect(a.width,a.height,a.rgb,b.rgb,a.hash,b.hash,priorOcr,leaseClock==null?null:leaseClock.optString("actualPriorReviewedPreviewPairRoot",null),cancelled);if(text!=null)result.put("actualOriginalPreviewTextTransitions",text);}catch(InterruptedException stopped){throw stopped;}catch(Exception|OutOfMemoryError unavailable){}}
            boolean selectiveReuse=false;
            if(objective!=null&&elapsedUs>0&&leaseClock!=null){try{
                Runtime rt=Runtime.getRuntime();long free=Math.max(0,rt.maxMemory()-(rt.totalMemory()-rt.freeMemory()));long memory=Math.min(192L<<20,free/2);
                JSONObject request=new JSONObject().put("operation","cognition.vision.preview_delta").put("frames",frames).put("objective",objective).put("grant",new JSONObject().put("memoryBytes",memory).put("changedRegionObservationWork",memory/1024L).put("changedRegionStructureSampleWork",memory/8192L));
                String predecessor=leaseClock.optString("actualPriorReviewedPreviewPairRoot","");if(priorDelta!=null&&predecessor.matches("reviewed-preview:[a-f0-9]{64}")&&a.hash.equals(priorDelta.optString("actualLaterSampledRgbSha256")))request.put("priorPairRoot",predecessor).put("priorDelta",priorDelta);
                if(retainedPriorRegionOrigins!=null){JSONArray exact=new JSONArray();for(String id:new java.util.TreeSet<>(retainedPriorRegionOrigins)){if(!id.matches("[a-f0-9]{64}"))throw new SecurityException("native_preview_prior_region_origin_id");exact.put(id);}request.put("actualRetainedPriorSourceRegionReceiptIds",exact);}
                JSONObject delta=NativeControlKernel.call(request);stop(cancelled);JSONArray extent=delta.optJSONArray("actualSampledSourceExtent");
                if(!"asterion.control.selective-source-preview-delta/1".equals(delta.optString("schema"))||!a.hash.equals(delta.optString("actualEarlierSampledRgbSha256"))||!b.hash.equals(delta.optString("actualLaterSampledRgbSha256"))||extent==null||extent.length()!=2||extent.optInt(0)!=a.width||extent.optInt(1)!=a.height||!Boolean.FALSE.equals(delta.opt("sourceCaptureOrPersistenceAuthorized"))||!Boolean.FALSE.equals(delta.opt("newExecutionAuthorized")))throw new SecurityException("native_preview_selective_delta_source_scope");
                if(Boolean.TRUE.equals(delta.opt("actualPriorSameEndpointAndViewportReceiptAdmitted"))&&(priorDelta==null||!predecessor.matches("reviewed-preview:[a-f0-9]{64}")))throw new SecurityException("native_preview_prior_delta_scope");
                if(retainedPriorRegionOrigins!=null&&!Boolean.TRUE.equals(delta.opt("actualHostRetainedPriorRegionOriginInventorySupplied")))throw new SecurityException("native_preview_prior_region_origin_inventory_not_applied");
                result.put("actualSelectiveOriginalPreviewRegionDelta",delta);
                selectiveReuse=Boolean.TRUE.equals(delta.opt("selectiveRegionObservationCanAvoidRepeatedFullObjectiveObserver"))
                    &&Boolean.TRUE.equals(delta.opt("actualCurrentMaterialChangedSourceGroupsAndAffectedPriorRolesAllObserved"))
                    &&delta.optLong("actualUnavailableRetiredPriorRegionOrigins",-1)==0&&retainedPriorBroaderObserverEvidence;
            }catch(InterruptedException stopped){throw stopped;}catch(Exception|OutOfMemoryError unavailable){/* Broader existing observation remains available. */}}
            if(leaseClock!=null){result.put("actualPriorBroaderNativeObserverSourcePacketRetained",retainedPriorBroaderObserverEvidence);result.put("actualRepeatedBroaderNativeObserverAvoidedWithExactCurrentSourceCoverage",selectiveReuse);}
            java.util.List<JSONObject> projections=java.util.List.of();
            if(objective!=null&&elapsedUs>0&&!selectiveReuse){try{
                String root="reviewed-preview:"+ControlCognitiveTasks.requestSha256(result);
                var semantic=ControlSourceVisualObjectiveEvidence.inspect(java.util.List.of(
                    new ControlSourceVisualObjectiveEvidence.Frame(0,0,a.width,a.height,a.rgb,a.hash),
                    new ControlSourceVisualObjectiveEvidence.Frame(1,elapsedUs,b.width,b.height,b.rgb,b.hash)),root,objective,cancelled);
                var admitted=new java.util.ArrayList<JSONObject>();long size=0;Runtime rt=Runtime.getRuntime();
                long free=Math.max(0L,rt.maxMemory()-(rt.totalMemory()-rt.freeMemory()));long evidenceBudget=Math.min(rt.maxMemory()/12L,free/8L);
                for(JSONObject projection:semantic.sources()){long n=projection.toString().length()*2L;if(n>evidenceBudget-size)continue;admitted.add(projection);size+=n;}
                projections=java.util.List.copyOf(admitted);
            }catch(InterruptedException stopped){throw stopped;}catch(Exception|OutOfMemoryError unavailable){/* Existing reviewed pair remains intact. */}}
            stop(cancelled);return new Comparison(result,projections);
        }finally{if(a!=null)Arrays.fill(a.rgb,(byte)0);if(b!=null)Arrays.fill(b.rgb,(byte)0);}
    }
    /** Project the native measured pair into the SAME reviewed visual evidence
     * used by ordinary Control cognition. The identity pins the exact native
     * receipt; neither preview observations nor motion hypotheses authorize
     * actions or assert physical object/camera identity. */
    static JSONObject reviewedSource(JSONObject result)throws Exception{
        JSONArray hashes=result.getJSONArray("sourceFrameHashes"),pairs=result.getJSONArray("pairComparisons");
        if(!"asterion.control.original-temporal-visual-evidence/1".equals(result.optString("schema"))||
           !Boolean.TRUE.equals(result.opt("comparedConsentBoundPreviews"))||hashes.length()!=2||pairs.length()!=1||
           !Boolean.FALSE.equals(result.opt("semanticWorldEventEstablished"))||!Boolean.FALSE.equals(result.opt("externalEffectsAuthorized")))
            throw new SecurityException("exact_scoped_temporal_preview_required");
        String first=hashes.getString(0),second=hashes.getString(1);
        JSONObject pair=pairs.getJSONObject(0);
        if(!first.matches("[a-f0-9]{64}")||!second.matches("[a-f0-9]{64}")||
           !first.equals(pair.optString("firstRasterSha256"))||!second.equals(pair.optString("secondRasterSha256"))||
           pair.getInt("firstOrdinal")!=0||pair.getInt("secondOrdinal")!=1||
           !Boolean.FALSE.equals(pair.opt("physicalObjectIdentityEstablished"))||!Boolean.FALSE.equals(pair.opt("cameraMovementEstablished")))
            throw new SecurityException("temporal_preview_pair_identity");
        String revision=ControlCognitiveTasks.requestSha256(result),root="reviewed-preview:"+revision;
        JSONArray facts=new JSONArray();
        long changed=pair.getLong("changedGridCells"),comparable=pair.getLong("alignedComparableGridCells");
        if(changed<0||comparable<changed)throw new SecurityException("temporal_preview_measured_cells");
        previewFact(facts,root,"cells","preview_changed_comparable_cells",new JSONArray().put(root).put(changed).put(comparable),false);
        if(pair.optBoolean("globalAlignmentEstablished",false)){
            JSONObject alignment=pair.getJSONObject("globalRasterAlignment");
            previewFact(facts,root,"alignment","preview_raster_alignment_hypothesis",new JSONArray().put(root).put(alignment.getString("kind")),true);
        }
        JSONArray tracks=result.getJSONObject("temporalContinuity").getJSONArray("tracks");
        for(int i=0;i<tracks.length();i++){
            JSONObject row=tracks.getJSONObject(i);
            if(!Boolean.FALSE.equals(row.opt("physicalIdentityEstablished"))||
               row.getInt("firstOrdinal")!=0||row.getInt("lastOrdinal")!=1||row.getInt("sourcePairCount")!=1)
                throw new SecurityException("temporal_preview_track_scope");
            JSONArray d=row.getJSONArray("normalizedResidualDisplacement");
            double x=d.getDouble(0),y=d.getDouble(1);
            if(!Double.isFinite(x)||!Double.isFinite(y))throw new SecurityException("temporal_preview_track_vector");
            String entity=root+":motion:"+row.getLong("trackIndex");
            previewFact(facts,root,"motion:"+row.getLong("trackIndex"),"preview_local_motion_hypothesis",
                new JSONArray().put(root).put(entity).put(x).put(y),true);
        }
        JSONObject clock=result.optJSONObject("actualSameLeasePreviewClockReceipt");if(clock!=null)previewFact(facts,root,"same-lease-source-clock","preview_original_same_lease_clock_receipt",new JSONArray().put(root).put(clock),false);
        JSONObject textTransitions=result.optJSONObject("actualOriginalPreviewTextTransitions");if(textTransitions!=null){
            if(!"asterion.control.actual-preview-ocr-transitions/1".equals(textTransitions.optString("schema"))||!first.equals(textTransitions.optString("actualEarlierSampledRgbSha256"))||!second.equals(textTransitions.optString("actualLaterSampledRgbSha256"))||!Boolean.FALSE.equals(textTransitions.opt("physicalControlIdentityConfirmed"))||!Boolean.FALSE.equals(textTransitions.opt("unmatchedCandidateMeansConfirmedAppearanceOrDisappearance")))throw new SecurityException("temporal_preview_text_source_scope");
            previewFact(facts,root,"text-transition","preview_original_ocr_transition_hypothesis",new JSONArray().put(root).put(textTransitions),true);
        }
        JSONObject delta=result.optJSONObject("actualSelectiveOriginalPreviewRegionDelta");if(delta!=null){if(!"asterion.control.selective-source-preview-delta/1".equals(delta.optString("schema"))||!first.equals(delta.optString("actualEarlierSampledRgbSha256"))||!second.equals(delta.optString("actualLaterSampledRgbSha256"))||!Boolean.FALSE.equals(delta.opt("sourceCaptureOrPersistenceAuthorized"))||!Boolean.FALSE.equals(delta.opt("newExecutionAuthorized")))throw new SecurityException("preview_selective_delta_scope");previewFact(facts,root,"selective-source-region-delta","preview_original_selective_region_delta_hypothesis",new JSONArray().put(root).put(delta),true);}
        String text=result.getString("answer");
        return new JSONObject().put("sourceRoot",root).put("sourceRevision",revision)
            .put("sourceSha256",hash(text.getBytes(java.nio.charset.StandardCharsets.UTF_8)))
            .put("kind","local-preview-temporal-measurement").put("text",text).put("facts",facts);
    }
    private static void previewFact(JSONArray facts,String root,String id,String name,JSONArray args,boolean hypothesis)throws Exception{
        facts.put(new JSONObject().put("id",root+":"+id).put("atom",new JSONObject().put("predicate",name).put("arguments",args).put("negative",false))
            .put("epistemic",hypothesis?"hypothesis":"observed").put("sources",new JSONArray().put(root)));
    }

}
