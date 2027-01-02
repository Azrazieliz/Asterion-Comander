package com.asterion.control;

import org.json.JSONArray;
import org.json.JSONObject;
import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;
import java.util.function.BooleanSupplier;

/** Actual owner-selected decoded visual source -> shared native interpretation.
 * The native answer is provisional. The Android host admits only exact source
 * projections tied to the selected source raster and passes them through the
 * established reviewed native conversation boundary, not a second chat mode.
 */
final class ControlSourceVisualObjectiveEvidence {
    record Frame(long ordinal,long presentationUs,int width,int height,byte[] rgb,String sha){}
    record Result(List<JSONObject> sources,String provisionalSummary,JSONObject sameDecodedRaster,JSONObject ephemeralMemoryCandidate,boolean sourceObservationDeferred){
        Result(List<JSONObject> sources,String provisionalSummary){this(sources,provisionalSummary,null,null,false);}
        Result(List<JSONObject> sources,String provisionalSummary,JSONObject sameDecodedRaster){this(sources,provisionalSummary,sameDecodedRaster,null,false);}
        Result(List<JSONObject> sources,String provisionalSummary,JSONObject sameDecodedRaster,JSONObject ephemeralMemoryCandidate){this(sources,provisionalSummary,sameDecodedRaster,ephemeralMemoryCandidate,false);}
    }
    /** Holds only the exact opaque transport identity, not pixels or prior
     * semantic answers. Native immutable pixels remain within this one
     * foreground source lease and are retired with it. */
    static final class FrozenTransport {
        private String scope;
        private JSONObject reference;
        synchronized void retire(){scope=null;reference=null;}
        private static boolean same(JSONObject a,JSONObject b){
            return a!=null&&b!=null&&a.length()==6&&b.length()==6&&a.optString("sourceId").equals(b.optString("sourceId"))&&a.optString("rgbSha256").equals(b.optString("rgbSha256"))&&
                a.optLong("width",-1)==b.optLong("width",-2)&&a.optLong("height",-1)==b.optLong("height",-2)&&a.optLong("ordinal",-1)==b.optLong("ordinal",-2)&&a.optLong("presentationTimeUs",-1)==b.optLong("presentationTimeUs",-2);
        }
        synchronized JSONObject current(String lease,JSONObject exact){return lease!=null&&lease.equals(scope)&&same(reference,exact)?reference:null;}
        synchronized void observe(String lease,JSONObject exact,JSONObject result)throws Exception{
            JSONObject receipt=result.optJSONObject("ephemeralOriginalRasterTransport");retire();
            if(receipt==null)return;
            require("asterion.control.ephemeral-original-frozen-raster-transport/1".equals(receipt.opt("schema"))&&lease.equals(receipt.opt("sourceVisualLease"))&&same(exact,receipt.optJSONObject("originalSourceReference"))&&
                Boolean.FALSE.equals(receipt.opt("newCaptureAuthorized"))&&Boolean.FALSE.equals(receipt.opt("newSourceOrExternalEffectAuthorized")),"native_frozen_raster_transport_identity_changed");
            if(Boolean.TRUE.equals(receipt.opt("exactOriginalSourceRetainedInCurrentLease"))){scope=lease;reference=new JSONObject(exact.toString());}
        }
    }
    static boolean transientSourceRoot(String root){return root!=null&&(root.startsWith("reviewed-image:")||root.startsWith("reviewed-pdf-page-image:")||root.startsWith("reviewed-recording:")||root.startsWith("reviewed-preview:")||root.startsWith("reviewed-screen-tracker:")||root.startsWith("reviewed-visual-language:")||root.startsWith("reviewed-scene-continuity:")||root.startsWith("reviewed-highres-projected-video:")||root.startsWith("reviewed-source-visibility:")||root.startsWith("reviewed-source-articulated-motion:")||root.startsWith("reviewed-source-occlusion:")||root.startsWith("reviewed-source-reflection:")||root.startsWith("reviewed-source-perspective:")||root.startsWith("reviewed-source-layout-affordance:")||root.startsWith("reviewed-source-oriented-glyph:")||root.startsWith("reviewed-source-labelled-diagram:")||root.startsWith("reviewed-stereo-visual-odometry:")||root.startsWith("reviewed-stereo-source-depth:")||root.startsWith("reviewed-audiovisual-source-context:")||root.startsWith("reviewed-document-visual-panels:")||root.startsWith("reviewed-document-diagram:")||root.startsWith("reviewed-original-document-layout:")||root.startsWith("reviewed-selected-pdf-text:")||root.startsWith("reviewed-selected-office-document:")||root.startsWith("reviewed-selected-office-composition:")||root.startsWith("reviewed-open-visual-concepts:")||root.startsWith("reviewed-visual-source-memory:")||root.startsWith("reviewed-visual-memory-analogy:"));}
    private ControlSourceVisualObjectiveEvidence(){}
    private static void check(BooleanSupplier stop)throws InterruptedException{if(stop.getAsBoolean())throw new InterruptedException("visual_objective_cancelled");}
    private static String hex(byte[] b){final char[] alphabet="0123456789abcdef".toCharArray(),out=new char[b.length*2];for(int i=0;i<b.length;i++){int v=b[i]&255;out[i*2]=alphabet[v>>>4];out[i*2+1]=alphabet[v&15];}String value=new String(out);Arrays.fill(out,'\0');return value;}
    private static String digest(byte[] b)throws Exception{return hex(MessageDigest.getInstance("SHA-256").digest(b));}
    private static boolean pin(String x){return x!=null&&x.matches("[0-9a-f]{64}");}
    private static void require(boolean ok,String message){if(!ok)throw new SecurityException(message);}
    private static boolean raster(JSONObject row,String ordinal,String key,Map<Long,String> actual){
        if(row==null||!row.has(ordinal)||!row.has(key))return false;
        String expected=actual.get(row.optLong(ordinal,Long.MIN_VALUE));
        return expected!=null&&expected.equals(row.optString(key));
    }
    private static boolean rasters(JSONArray rows,String ordinal,String key,Map<Long,String> actual){
        if(rows==null||rows.length()==0)return false;for(int i=0;i<rows.length();i++)if(!raster(rows.optJSONObject(i),ordinal,key,actual))return false;return true;
    }
    private static boolean currentObserverEffectivenessCandidate(JSONObject memory,JSONObject candidate,String objective,List<JSONObject> admitted)throws Exception{
        if(candidate==null)return true;JSONObject profile=candidate.optJSONObject("sourceObserverEffectivenessProfile"),source=memory.optJSONObject("sourceMemory");String digest=candidate.optString("sourceObserverEffectivenessProfileDigest");if(profile==null||source==null||!pin(digest)||!digest.equals(ControlCognitiveTasks.requestSha256(profile))||!"asterion.control.ephemeral-visual-observer-strategy-source-profile/1".equals(profile.optString("schema"))||!digest(objective.getBytes(StandardCharsets.UTF_8)).equals(profile.optString("originalObjectiveSha256"))||!source.optString("sourceId").equals(profile.optString("actualOriginalSourceId"))||!source.optString("originalRasterSha256").equals(profile.optString("actualOriginalRasterSha256"))||!memory.optString("sourceMemoryDigest").equals(profile.optString("actualAuthorizedSourceMemoryDigest"))||!Boolean.TRUE.equals(profile.opt("currentAuthorizedComparisonOnly"))||!Boolean.TRUE.equals(profile.opt("ownerOrHostRetentionAuthorityNotGranted"))||!Boolean.TRUE.equals(profile.opt("nativeObserverContributionNotPhysicalTruthOrIndependentQualification")))return false;
        java.util.HashMap<String,String> actual=new java.util.HashMap<>();for(JSONObject p:admitted)actual.put(p.optString("sourceRoot"),p.optString("sourceSha256"));JSONArray rows=profile.optJSONArray("actualPriorSourceObserverEffectivenessRows");if(rows==null||rows.length()>6)return false;for(int i=0;i<rows.length();i++){JSONObject row=rows.optJSONObject(i);if(row==null||!row.optString("nativeObserver").startsWith("native-")||!Boolean.TRUE.equals(row.opt("observerContributionNotIndependentSourceTruth")))return false;JSONArray roots=row.optJSONArray("exactRetainedNativeSourceRoots");if(roots==null||roots.length()>3)return false;for(int j=0;j<roots.length();j++){JSONObject r=roots.optJSONObject(j);if(r==null||!r.optString("sourceSha256").equals(actual.get(r.optString("sourceRoot"))))return false;}}return true;
    }
    private static boolean verifyPriorMotifTransfer(JSONObject body,JSONObject current,List<JSONObject> prior){
        JSONObject transfer=body.optJSONObject("ephemeralPriorSourceInducedMotifTransfer");if(transfer==null)return true;
        if(!"asterion.control.ephemeral-prior-source-motif-transfer/1".equals(transfer.optString("schema"))||!Boolean.TRUE.equals(transfer.opt("currentSourceExcludedFromFit"))||!Boolean.FALSE.equals(transfer.opt("retentionAuthorized")))return false;
        JSONArray motifs=transfer.optJSONArray("anonymousPriorSourceMotifReceipts"),currentRows=transfer.optJSONArray("conditionalCurrentOriginalSourceMotifComparisons");if(motifs==null||currentRows==null)return motifs==null&&currentRows==null;
        if(motifs.length()>12||currentRows.length()>16||!current.optString("originalRasterSha256").equals(transfer.optString("actualCurrentOriginalSourceRasterSha256"))||!current.optString("sourceMemoryDigest").equals(transfer.optString("actualCurrentSourceMemoryDigest"))||!Boolean.FALSE.equals(transfer.opt("verifiedSemanticClassOrPhysicalIdentityEstablished")))return false;
        JSONObject metric=transfer.optJSONObject("priorOnlyLearnedDiagonalMetricReceipt");if(metric==null||!pin(metric.optString("exactLearnedDiagonalMetricSha256"))||!Boolean.TRUE.equals(metric.opt("currentSourceExcludedFromFitAndDistanceCeiling"))||!Boolean.TRUE.equals(metric.opt("fitOnlyMotifPseudoMembershipNotIndependentClassTruth")))return false;
        JSONArray weights=metric.optJSONArray("provisionalLearnedNativeFeatureWeights");if(weights==null||weights.length()!=420||metric.optInt("actualEarlierSourceSeparatedPositiveNegativeFitPairCount",-1)<0)return false;for(int z=0;z<weights.length();z++){double v=weights.optDouble(z,Double.NaN);if(!Double.isFinite(v)||v<=0||v>8)return false;}
        java.util.HashSet<String> motifIds=new java.util.HashSet<>();for(int i=0;i<motifs.length();i++){JSONObject m=motifs.optJSONObject(i);if(m==null||!pin(m.optString("anonymousPriorSourceMotifId"))||!motifIds.add(m.optString("anonymousPriorSourceMotifId")))return false;JSONArray members=m.optJSONArray("priorActualSourceMotifMembers");if(members==null||members.length()<3||members.length()>24)return false;java.util.HashSet<String> sourcePins=new java.util.HashSet<>();
            for(int j=0;j<members.length();j++){JSONObject r=members.optJSONObject(j);if(r==null||current.optString("originalRasterSha256").equals(r.optString("priorOriginalRasterSha256")))return false;boolean exact=false;for(JSONObject p:prior){JSONObject source=p.optJSONObject("sourceMemory");if(source==null||!p.optString("sourceMemoryDigest").equals(r.optString("priorSourceMemoryDigest"))||!source.optString("sourceId").equals(r.optString("priorOriginalSourceId"))||!source.optString("originalRasterSha256").equals(r.optString("priorOriginalRasterSha256")))continue;
                JSONArray rr=source.optJSONArray("regions");if(rr==null)continue;for(int k=0;k<rr.length();k++){JSONObject x=rr.optJSONObject(k);if(x!=null&&x.optInt("id",-1)==r.optInt("priorSourceRegionId",-2)&&x.optString("actualOriginalCropSha256").equals(r.optString("actualPriorSourceCropSha256"))&&x.optString("nativeFeatureSha256").equals(r.optString("actualPriorNativeFeatureSha256"))){exact=true;break;}}if(exact)break;}if(!exact)return false;sourcePins.add(r.optString("priorOriginalRasterSha256"));}if(sourcePins.size()<2)return false;}
        JSONArray compact=current.optJSONArray("sourceRegionReceipts");if(compact==null)return false;
        for(int i=0;i<currentRows.length();i++){JSONObject row=currentRows.optJSONObject(i);if(row==null||!Boolean.TRUE.equals(row.opt("currentSourceExcludedFromMotifInduction")))return false;boolean exact=false;for(int j=0;j<compact.length();j++){JSONObject p=compact.optJSONObject(j);if(p!=null&&p.optInt("regionId",-1)==row.optInt("currentActualOriginalSourceRegionId",-2)&&p.optString("actualOriginalCropSha256").equals(row.optString("currentActualOriginalSourceCropSha256"))&&p.optString("nativeFeatureSha256").equals(row.optString("currentActualNativeFeatureSha256"))){exact=true;break;}}if(!exact)return false;JSONArray options=row.optJSONArray("conditionalPreviouslyInducedMotifAlternatives");if(options==null||options.length()>4)return false;for(int j=0;j<options.length();j++){JSONObject v=options.optJSONObject(j);if(v==null||!motifIds.contains(v.optString("conditionalAnonymousPriorMotifId"))||!Boolean.FALSE.equals(v.opt("physicalIdentityOrVerifiedSemanticClassEstablished")))return false;}}
        return true;
    }
    /** Recompute every retained layout crop directly from a selected exact
     * raster, without allocating a cropped image or trusting an OCR label.
     * This validates source correspondence, not control identity or action. */
    private static boolean exactLayoutCrop(Frame frame,JSONObject row,String bounds,String hash)throws Exception{
        if(row==null||!pin(row.optString(hash)))return false;JSONArray box=row.optJSONArray(bounds);
        if(box==null||box.length()!=4)return false;
        int x0=box.optInt(0,-1),y0=box.optInt(1,-1),x1=box.optInt(2,-1),y1=box.optInt(3,-1);
        if(x0<0||y0<0||x0>=x1||y0>=y1||x1>frame.width||y1>frame.height)return false;
        MessageDigest md=MessageDigest.getInstance("SHA-256");int span=(x1-x0)*3;
        for(int y=y0;y<y1;y++)md.update(frame.rgb,(y*frame.width+x0)*3,span);
        return row.optString(hash).equals(hex(md.digest()));
    }
    private static boolean exactLayoutSources(JSONObject body,List<Frame> selected,BooleanSupplier stop)throws Exception{
        Frame source=null;JSONArray extent=body.optJSONArray("sourceDimensions");
        if(extent==null||extent.length()!=2)return false;
        for(Frame f:selected)if(f.sha.equals(body.optString("originalRasterSha256"))&&extent.optInt(0,-1)==f.width&&extent.optInt(1,-1)==f.height){source=f;break;}
        if(source==null)return false;
        JSONArray labels=body.optJSONArray("actualObservedLabelRegions"),partitions=body.optJSONArray("actualCrossScaleStructuralPartitions"),targets=body.optJSONArray("conditionalVisibleTargetAlternatives");
        if(labels==null||partitions==null||targets==null)return false;
        for(int i=0;i<labels.length();i++){check(stop);JSONObject r=labels.optJSONObject(i);if(!exactLayoutCrop(source,r,"actualBounds","actualRgbSha256"))return false;JSONObject enclosure=r.optJSONObject("actualEnclosingPerimeter");if(enclosure!=null&&!exactLayoutCrop(source,enclosure,"bounds","exactOriginalEnclosingRegionSha256"))return false;}
        for(int i=0;i<partitions.length();i++){check(stop);if(!exactLayoutCrop(source,partitions.optJSONObject(i),"actualBounds","exactOriginalRegionSha256"))return false;}
        for(int i=0;i<targets.length();i++){check(stop);JSONObject r=targets.optJSONObject(i);if(!exactLayoutCrop(source,r,"actualCandidateTargetBounds","exactOriginalTargetRgbSha256")||!exactLayoutCrop(source,r,"actualOriginalLabelBounds","exactOriginalLabelRgbSha256"))return false;}
        return true;
    }
    private static boolean bodyMatches(JSONObject b,String root,String revision,Map<Long,String> actual,String sourceId){return bodyMatches(b,root,revision,actual,sourceId,null,List.of());}
    private static boolean bodyMatches(JSONObject b,String root,String revision,Map<Long,String> actual,String sourceId,ControlRecordingAudioSource.Evidence audio,List<JSONObject> previousMemory){
        String schema=b.optString("schema"),expectedPrefix;boolean confirmed;
        switch(schema){
            case "asterion.control.source-visual-memory-evidence/1":
                expectedPrefix="reviewed-visual-source-memory:";confirmed=sourceId.equals(b.optString("originalSourceId"))&&actual.containsValue(b.optString("originalRasterSha256"))&&pin(b.optString("sourceMemoryDigest"));break;
            case "asterion.control.original-visual-source-memory-analogy/1":
                expectedPrefix="reviewed-visual-memory-analogy:";JSONObject current=b.optJSONObject("currentSourceEvidence");JSONArray alternatives=b.optJSONArray("priorAuthorizedCandidateMemoryAnalogies");
                confirmed=current!=null&&sourceId.equals(current.optString("originalSourceId"))&&actual.containsValue(current.optString("originalRasterSha256"))&&alternatives!=null&&!previousMemory.isEmpty();
                if(confirmed)for(int j=0;j<alternatives.length();j++){JSONObject relation=alternatives.optJSONObject(j),prior=relation==null?null:relation.optJSONObject("priorSourceEvidence");boolean exact=false;
                    if(prior!=null)for(JSONObject earlier:previousMemory){JSONObject memory=earlier.optJSONObject("sourceMemory");if(memory!=null&&earlier.optString("sourceMemoryDigest").equals(relation.optString("priorSourceMemoryDigest"))
                        &&earlier.optString("sourceMemoryDigest").equals(prior.optString("sourceMemoryDigest"))&&memory.optString("originalRasterSha256").equals(prior.optString("originalRasterSha256"))&&memory.optString("sourceId").equals(prior.optString("originalSourceId"))){exact=true;break;}}
                    if(!exact){confirmed=false;break;}}if(confirmed)confirmed=verifyPriorMotifTransfer(b,current,previousMemory);break;
            case "asterion.control.open-source-visual-language-context/1":
                expectedPrefix="reviewed-visual-language:";confirmed=rasters(b.optJSONArray("sourceViewReceipts"),"sourceOrdinal","originalSourceRasterSha256",actual);break;
            case "asterion.control.original-source-monocular-perspective-context/1":
                expectedPrefix="reviewed-source-perspective:";confirmed=actual.containsValue(b.optString("originalRasterSha256"))&&Boolean.FALSE.equals(b.opt("physicalCameraCalibrationDepthOrGroundPlaneEstablished"))&&Boolean.FALSE.equals(b.opt("unseenContentOrNavigationAuthorized"))&&Boolean.FALSE.equals(b.opt("newCaptureOrExecutionAuthorized"));break;
            case "asterion.control.original-source-reflection-symmetry-context/1":
                expectedPrefix="reviewed-source-reflection:";confirmed=actual.containsValue(b.optString("originalRasterSha256"))&&Boolean.TRUE.equals(b.opt("noSyntheticOcclusionOrUnseenContentReconstruction"))&&Boolean.FALSE.equals(b.opt("physicalReflectorOrObjectIdentityEstablished"));break;
            case "asterion.control.original-source-layout-affordance/1":
                expectedPrefix="reviewed-source-layout-affordance:";confirmed=actual.containsValue(b.optString("originalRasterSha256"))&&Boolean.FALSE.equals(b.opt("newCaptureOrExecutionAuthorized"))&&Boolean.FALSE.equals(b.opt("liveInterfaceStateObserved"))&&Boolean.FALSE.equals(b.opt("actionExecuted"))&&Boolean.FALSE.equals(b.opt("actionSuccessEstablished"))&&Boolean.FALSE.equals(b.opt("hiddenWorkflowOrNavigationDestinationEstablished"))&&Boolean.FALSE.equals(b.opt("externalModel"));break;
            case "asterion.control.original-source-contour-layering-context/1":
                expectedPrefix="reviewed-source-occlusion:";confirmed=actual.containsValue(b.optString("originalRasterSha256"))&&Boolean.TRUE.equals(b.opt("sourceContourTerminationNotVerifiedPhysicalOcclusion"))&&Boolean.FALSE.equals(b.opt("unseenContentPhysicalObjectIdentityOrMetricDepthEstablished"));break;
            case "asterion.control.original-pixel-oriented-text-region-context/1":
                expectedPrefix="reviewed-source-oriented-glyph:";confirmed=actual.containsValue(b.optString("originalRasterSha256"))&&Boolean.TRUE.equals(b.opt("actualAbsenceOfSourceTextNotEstablished"))&&Boolean.FALSE.equals(b.opt("actualSourceLabelsOrTextLayerSupplied"))&&Boolean.TRUE.equals(b.opt("actualLineGeometryNotDocumentMeaningEstablished"))&&Boolean.FALSE.equals(b.opt("externalModelUsed"));break;
            case "asterion.control.original-pixel-labelled-diagram/1":
                expectedPrefix="reviewed-source-labelled-diagram:";confirmed=actual.containsValue(b.optString("originalRasterSha256"))&&("conditional-original-framed-labelled-source-topology".equals(b.optString("state"))||"insufficient-original-framed-source-connectivity".equals(b.optString("state")))&&Boolean.FALSE.equals(b.opt("actualOriginalTextLayerSupplied"))&&Boolean.FALSE.equals(b.opt("actualDiagramMeaningOrCausalDependencyEstablished"))&&Boolean.FALSE.equals(b.opt("externalModelUsed"));break;
            case "asterion.control.owned-automatic-consistent-scene-graph/1":
            case "asterion.control.automatic-original-scene-hypotheses/1":
            case "asterion.control.native-objective-visual-relevance/1":
                expectedPrefix="reviewed-image:";confirmed=actual.containsValue(b.optString("originalRasterSha256"));break;
            case "asterion.control.original-source-scene-continuity/1":
                expectedPrefix="reviewed-scene-continuity:";confirmed=sourceId.equals(b.optString("originalSourceId"))&&rasters(b.optJSONArray("actualSourceFramePins"),"ordinal","rasterSha256",actual);break;
            case "asterion.control.original-highres-projected-video-semantics/1":
                expectedPrefix="reviewed-highres-projected-video:";confirmed=sourceId.equals(b.optString("originalSourceId"))&&rasters(b.optJSONArray("actualOriginalToDerivedSourceFrameProjections"),"sourceOrdinal","actualOriginalHighResolutionRasterSha256",actual);break;
            case "asterion.control.reviewed-source-semantic-scene/2":
                expectedPrefix="reviewed-recording:";JSONObject narrative=b.optJSONObject("temporalNarrative");confirmed=sourceId.equals(b.optString("originalSourceId"))&&actual.containsValue(b.optString("actualInitialOriginalFrameSha256"))&&narrative!=null&&rasters(narrative.optJSONArray("actualSourceFramePins"),"ordinal","rasterSha256",actual)&&revision.equals(b.optString("semanticSourceRevision"));break;
            case "asterion.control.original-multimodal-source-event-context/1":
                expectedPrefix="reviewed-audiovisual-source-context:";JSONObject clock=b.optJSONObject("actualSourceTimelineReceipt"),acoustic=b.optJSONObject("actualOriginalCoarseAcousticEvidence");
                confirmed=audio!=null&&sourceId.equals(b.optString("originalSourceId"))&&clock!=null&&acoustic!=null&&
                    rasters(clock.optJSONArray("originalVisualPresentationSampleReceipts"),"ordinal","actualOriginalRasterSha256",actual)&&
                    audio.sha256().equals(clock.optString("originalAudioPcm16Sha256"))&&audio.sha256().equals(acoustic.optString("actualOriginalPcm16Sha256"))&&
                    audio.rate()==clock.optInt("sourceAudioSampleRateHz")&&audio.sampleFrames()==clock.optInt("sourceAudioSampleFrameCount")&&
                    audio.startPresentationUs()==clock.optLong("sourceAudioPresentationStartUs",Long.MIN_VALUE)&&audio.channels()==acoustic.optInt("originalInterleavedChannelCount")&&
                    Boolean.TRUE.equals(acoustic.opt("noAudioOrMelodyReconstruction"));break;
            case "asterion.control.original-source-articulated-part-context/1":
                expectedPrefix="reviewed-source-articulated-motion:";JSONArray windows=b.optJSONArray("actualSourcePartObservationWindows");confirmed=sourceId.equals(b.optString("originalSourceId"))&&windows!=null&&windows.length()>0&&windows.length()<=3;
                if(confirmed)for(int j=0;j<windows.length();j++){JSONObject window=windows.optJSONObject(j);if(window==null||!rasters(window.optJSONArray("actualOriginalSourceWindowFramePins"),"ordinal","actualOriginalRasterSha256",actual)){confirmed=false;break;}}break;
            case "asterion.control.original-source-visibility-photometric-context/1":
                expectedPrefix="reviewed-source-visibility:";confirmed=raster(b,"earlierOrdinal","originalEarlierRasterSha256",actual)&&raster(b,"laterOrdinal","originalLaterRasterSha256",actual);break;
            default:return false;
        }
        return confirmed&&root.equals(expectedPrefix+revision);
    }
    static Result inspectStill(OnDeviceVisionImage source,String objective,BooleanSupplier stop)throws Exception{
        return inspectDecoded(source.rgb,source.width,source.height,source.sha256,objective,stop);
    }
    static Result inspectStillComparison(OnDeviceVisionImage source,String objective,List<JSONObject> prior,BooleanSupplier stop)throws Exception{
        return inspectDecoded(source.rgb,source.width,source.height,source.sha256,objective,prior,true,stop);
    }
    static Result inspectDecoded(byte[] rgb,int width,int height,String shapedPin,String objective,BooleanSupplier stop)throws Exception{return inspectDecoded(rgb,width,height,shapedPin,objective,List.of(),false,stop);}
    static Result inspectFrozen(byte[] rgb,int width,int height,String shapedPin,String objective,FrozenTransport transport,String lease,String invocation,BooleanSupplier stop)throws Exception{
        return inspectDecoded(rgb,width,height,shapedPin,objective,List.of(),false,transport,lease,invocation,stop);
    }
    private static Result inspectDecoded(byte[] rgb,int width,int height,String shapedPin,String objective,List<JSONObject> prior,boolean comparison,BooleanSupplier stop)throws Exception{return inspectDecoded(rgb,width,height,shapedPin,objective,prior,comparison,null,null,null,stop);}
    private static Result inspectDecoded(byte[] rgb,int width,int height,String shapedPin,String objective,List<JSONObject> prior,boolean comparison,FrozenTransport transport,String lease,String invocation,BooleanSupplier stop)throws Exception{
        MessageDigest shaped=MessageDigest.getInstance("SHA-256");shaped.update(java.nio.ByteBuffer.allocate(8).putInt(width).putInt(height).array());
        require(shapedPin.equals(hex(shaped.digest(rgb))),"native_visual_original_working_raster_changed");
        String raw=digest(rgb);Result result=inspect(List.of(new Frame(0,0,width,height,rgb,raw)),"reviewed-image:"+shapedPin,objective,null,prior,comparison,transport,lease,invocation,stop);
        return new Result(result.sources,result.provisionalSummary,new JSONObject().put("reviewedShapeBoundRasterRoot","reviewed-image:"+shapedPin).put("actualNativeRawRasterSha256",raw).put("exactDecodedWidth",width).put("exactDecodedHeight",height),result.ephemeralMemoryCandidate,result.sourceObservationDeferred);
    }
    static void bindSameRaster(JSONObject original,JSONObject sameRaster,java.util.Collection<JSONObject> projections)throws Exception{
        if(sameRaster==null||projections.isEmpty())return;
        String root=original.getString("sourceRoot");require(root.equals(sameRaster.getString("reviewedShapeBoundRasterRoot")),"native_visual_original_review_coordinate_scope");
        JSONArray linked=new JSONArray();java.util.TreeSet<String> roots=new java.util.TreeSet<>();long referenceBytes=0L,referenceBudget=projectionReferenceBudget();for(JSONObject p:projections)referenceBytes=addProjectionReference(root,p.getString("sourceRoot"),roots,referenceBytes,referenceBudget);for(String r:roots)linked.put(r);
        String id=root+":actual-native-decoded-raster-equivalence:"+digest(linked.toString().getBytes(StandardCharsets.UTF_8));JSONArray facts=original.getJSONArray("facts");for(int i=0;i<facts.length();i++)if(id.equals(facts.getJSONObject(i).optString("id")))return;
        facts.put(new JSONObject().put("id",id).put("atom",new JSONObject().put("predicate","image_original_source_same_decoded_raster_projection_receipt")
            .put("arguments",new JSONArray().put(root).put(sameRaster.getString("actualNativeRawRasterSha256"))
                .put(sameRaster.getInt("exactDecodedWidth")).put(sameRaster.getInt("exactDecodedHeight")).put(linked)).put("negative",false))
            .put("epistemic","observed").put("sources",new JSONArray().put(root)));
    }
    /** Projection references are exact current reviewed source identities,
     * not a fixed number of native observer capabilities. Charge their
     * actual retained identity metadata to the current process lease. */
    private static long projectionReferenceBudget(){
        Runtime runtime=Runtime.getRuntime();long free=Math.max(0L,runtime.maxMemory()-(runtime.totalMemory()-runtime.freeMemory()));
        return Math.min(runtime.maxMemory()/128L,free/16L);
    }
    private static long addProjectionReference(String sourceRoot,String peer,java.util.Set<String> seen,long used,long budget)throws Exception{
        int split=peer==null?-1:peer.lastIndexOf(':');require(split>=0&&!sourceRoot.equals(peer)&&transientSourceRoot(peer)&&pin(peer.substring(split+1))&&seen.add(peer),"screen_native_projection_reference_identity");
        long cost=160L+peer.length()*2L;require(cost<=budget-used,"screen_native_projection_reference_resource");return used+cost;
    }
    record Binding(String originalRoot,String rawPin,int width,int height,java.util.Set<String> projectionRoots){}
    static Binding screenBinding(JSONObject original)throws Exception{
        String root=original.getString("sourceRoot"),raw=null;int width=0,height=0;java.util.HashSet<String> linked=new java.util.HashSet<>();JSONArray facts=original.getJSONArray("facts");long referenceBytes=0L,referenceBudget=projectionReferenceBudget();
        for(int i=0;i<facts.length();i++){JSONObject f=facts.getJSONObject(i),atom=f.getJSONObject("atom");if(!"image_original_source_same_decoded_raster_projection_receipt".equals(atom.optString("predicate")))continue;
            JSONArray args=atom.getJSONArray("arguments"),sources=f.getJSONArray("sources");
            require("observed".equals(f.optString("epistemic"))&&Boolean.FALSE.equals(atom.opt("negative"))&&sources.length()==1&&root.equals(sources.optString(0))&&args.length()==5&&root.equals(args.optString(0)),"screen_native_original_raster_receipt");
            String p=args.getString(1);int w=args.getInt(2),h=args.getInt(3);require(pin(p)&&w>=64&&h>=64&&w<=2048&&h<=2048&&(raw==null||raw.equals(p)&&width==w&&height==h),"screen_native_mixed_original_raster");
            raw=p;width=w;height=h;JSONArray refs=args.getJSONArray(4);require(refs.length()>0,"screen_native_projection_scope");
            String id=root+":actual-native-decoded-raster-equivalence:"+digest(refs.toString().getBytes(StandardCharsets.UTF_8));require(id.equals(f.getString("id")),"screen_native_projection_receipt_changed");
            for(int j=0;j<refs.length();j++)referenceBytes=addProjectionReference(root,refs.getString(j),linked,referenceBytes,referenceBudget);
        }
        return new Binding(root,raw,width,height,java.util.Set.copyOf(linked));
    }
    static boolean verifyBoundScreenProjection(JSONObject projection,Binding binding)throws Exception{
        String root=projection.getString("sourceRoot"),revision=projection.getString("sourceRevision"),hash=projection.getString("sourceSha256"),content=projection.getString("text");
        if(binding.rawPin==null||!binding.projectionRoots.contains(root)||!"local-image-measurement".equals(projection.optString("kind"))||!pin(revision)||!pin(hash)||!hash.equals(digest(content.getBytes(StandardCharsets.UTF_8))))return false;
        JSONObject b=new JSONObject(content);if(!bodyMatches(b,root,revision,Map.of(0L,binding.rawPin),binding.originalRoot))return false;
        JSONArray facts=projection.getJSONArray("facts");if(facts.length()==0||facts.length()>256||projection.has("rules")&&projection.getJSONArray("rules").length()!=0)return false;for(int j=0;j<facts.length();j++){JSONObject f=facts.getJSONObject(j),atom=f.getJSONObject("atom");JSONArray sources=f.getJSONArray("sources"),args=atom.getJSONArray("arguments");if(!"hypothesis".equals(f.optString("epistemic"))||!Boolean.FALSE.equals(atom.opt("negative"))||sources.length()!=1||!root.equals(sources.optString(0))||!root.equals(args.optString(0))||!f.optString("id").startsWith(root+":"))return false;}return true;
    }
    record PairBinding(String root,String first,String second,java.util.Set<String> projectionRoots){}
    static void bindPreviewPair(JSONObject pair,JSONObject measured,java.util.Collection<JSONObject> semantic)throws Exception{
        if(semantic.isEmpty())return;
        String root=pair.getString("sourceRoot");JSONArray frame=measured.getJSONArray("sourceFrameHashes");JSONArray extent=measured.getJSONArray("sampledPreviewExtent");
        require(root.equals("reviewed-preview:"+ControlCognitiveTasks.requestSha256(measured))&&frame.length()==2&&extent.length()==2&&pin(frame.getString(0))&&pin(frame.getString(1)),"screen_semantic_pair_original_receipt");
        require(extent.getInt(0)>=64&&extent.getInt(1)>=64&&extent.getInt(0)<=320&&extent.getInt(1)<=320,"screen_semantic_pair_original_extent");
        java.util.TreeSet<String> roots=new java.util.TreeSet<>();long referenceBytes=0L,referenceBudget=projectionReferenceBudget();for(JSONObject q:semantic)referenceBytes=addProjectionReference(root,q.getString("sourceRoot"),roots,referenceBytes,referenceBudget);JSONArray linked=new JSONArray();for(String r:roots)linked.put(r);
        pair.getJSONArray("facts").put(new JSONObject().put("id",root+":actual-native-pair-projections:"+digest(linked.toString().getBytes(StandardCharsets.UTF_8)))
            .put("atom",new JSONObject().put("predicate","preview_original_sample_pair_projection_receipt").put("arguments",new JSONArray().put(root).put(frame.getString(0)).put(frame.getString(1)).put(extent.getInt(0)).put(extent.getInt(1)).put(linked)).put("negative",false))
            .put("epistemic","observed").put("sources",new JSONArray().put(root)));
    }
    static PairBinding previewPairBinding(JSONObject pair)throws Exception{
        String root=pair.getString("sourceRoot"),a=null,b=null;java.util.HashSet<String> roots=new java.util.HashSet<>();JSONArray facts=pair.getJSONArray("facts");long referenceBytes=0L,referenceBudget=projectionReferenceBudget();
        for(int i=0;i<facts.length();i++){JSONObject f=facts.getJSONObject(i),atom=f.getJSONObject("atom");if(!"preview_original_sample_pair_projection_receipt".equals(atom.optString("predicate")))continue;
            JSONArray args=atom.getJSONArray("arguments"),sources=f.getJSONArray("sources");require(a==null&&args.length()==6&&root.equals(args.optString(0))&&"observed".equals(f.optString("epistemic"))&&Boolean.FALSE.equals(atom.opt("negative"))&&sources.length()==1&&root.equals(sources.optString(0)),"screen_native_pair_receipt_authority");
            a=args.getString(1);b=args.getString(2);int w=args.getInt(3),h=args.getInt(4);JSONArray linked=args.getJSONArray(5);require(pin(a)&&pin(b)&&w>=64&&h>=64&&w<=320&&h<=320&&linked.length()>0&&f.getString("id").equals(root+":actual-native-pair-projections:"+digest(linked.toString().getBytes(StandardCharsets.UTF_8))),"screen_native_pair_receipt_changed");
            for(int j=0;j<linked.length();j++)referenceBytes=addProjectionReference(root,linked.getString(j),roots,referenceBytes,referenceBudget);
        }return new PairBinding(root,a,b,java.util.Set.copyOf(roots));
    }
    static boolean verifyBoundPreviewProjection(JSONObject projection,PairBinding pair)throws Exception{
        String root=projection.getString("sourceRoot"),revision=projection.getString("sourceRevision"),content=projection.getString("text"),hash=projection.getString("sourceSha256"),kind=projection.getString("kind");
        if(pair.first==null||!pair.projectionRoots.contains(root)||!pin(revision)||!pin(hash)||!hash.equals(digest(content.getBytes(StandardCharsets.UTF_8)))||!("local-image-measurement".equals(kind)||"local-video-measurement".equals(kind)))return false;
        JSONObject body=new JSONObject(content);if(!content.contains(pair.first)||!content.contains(pair.second)||!bodyMatches(body,root,revision,Map.of(0L,pair.first,1L,pair.second),pair.root))return false;
        // Never allow a still-only claim to masquerade as pair interpretation.
        if(!java.util.Set.of("asterion.control.open-source-visual-language-context/1","asterion.control.original-source-scene-continuity/1","asterion.control.original-highres-projected-video-semantics/1","asterion.control.reviewed-source-semantic-scene/2","asterion.control.original-source-visibility-photometric-context/1","asterion.control.original-source-articulated-part-context/1").contains(body.optString("schema")))return false;
        JSONArray facts=projection.getJSONArray("facts");if(facts.length()==0||facts.length()>256||projection.has("rules")&&projection.getJSONArray("rules").length()!=0)return false;
        for(int j=0;j<facts.length();j++){JSONObject f=facts.getJSONObject(j),atom=f.getJSONObject("atom");JSONArray sources=f.getJSONArray("sources"),args=atom.getJSONArray("arguments");if(!"hypothesis".equals(f.optString("epistemic"))||!Boolean.FALSE.equals(atom.opt("negative"))||sources.length()!=1||!root.equals(sources.optString(0))||!root.equals(args.optString(0))||!f.optString("id").startsWith(root+":"))return false;}
        return true;
    }
    static Result inspect(List<Frame> selected,String sourceId,String objective,BooleanSupplier stop)throws Exception{return inspect(selected,sourceId,objective,null,stop);}
    static Result inspect(List<Frame> selected,String sourceId,String objective,ControlRecordingAudioSource.Evidence audio,BooleanSupplier stop)throws Exception{return inspect(selected,sourceId,objective,audio,List.of(),false,stop);}
    private static Result inspect(List<Frame> selected,String sourceId,String objective,ControlRecordingAudioSource.Evidence audio,List<JSONObject> previousMemory,boolean comparison,BooleanSupplier stop)throws Exception{return inspect(selected,sourceId,objective,audio,previousMemory,comparison,null,null,null,stop);}
    private static JSONObject invokeSource(JSONObject request,String invocation,boolean authenticated,BooleanSupplier stop)throws Exception{
        if(invocation==null)return authenticated?NativeControlKernel.callAuthenticatedContinuation(request):NativeControlKernel.call(request);
        request.put("requestId",invocation);
        NativeControlKernel.call(new JSONObject().put("operation","foundation.prepare").put("requestId",invocation));
        try{check(stop);return authenticated?NativeControlKernel.callAuthenticatedContinuation(request):NativeControlKernel.call(request);}
        catch(IllegalStateException unavailable){if(stop.getAsBoolean()||unavailable.getMessage()!=null&&unavailable.getMessage().startsWith("E_CANCELLED:"))throw new InterruptedException("visual_native_objective_cancelled");throw unavailable;}
        finally{try{NativeControlKernel.call(new JSONObject().put("operation","foundation.release").put("requestId",invocation));}catch(Exception|LinkageError unavailable){}}
    }
    private static JSONObject fullVisualSource(List<Frame> selected,String sourceId,ControlRecordingAudioSource.Evidence audio,BooleanSupplier stop)throws Exception{
        Frame first=selected.get(0);JSONArray frames=new JSONArray();for(Frame f:selected){check(stop);frames.put(new JSONObject().put("ordinal",f.ordinal).put("presentationTimeUs",f.presentationUs).put("rgb",hex(f.rgb)).put("rgbSha256",f.sha));}
        JSONObject source=new JSONObject().put("sourceId",sourceId).put("width",first.width).put("height",first.height).put("frames",frames);
        if(audio!=null)source.put("audioSource",audio.source());return source;
    }
    private static Result inspect(List<Frame> selected,String sourceId,String objective,ControlRecordingAudioSource.Evidence audio,List<JSONObject> previousMemory,boolean comparison,FrozenTransport transport,String lease,String invocation,BooleanSupplier stop)throws Exception{
        check(stop);if(selected.isEmpty()||objective==null||objective.isBlank())return new Result(List.of(),"");
        Frame first=selected.get(0);if(first.width<64||first.height<64)return new Result(List.of(),"");
        long inputBytes=0,last=-1;Map<Long,String> actual=new LinkedHashMap<>();Map<Long,Long> actualTimes=new LinkedHashMap<>();
        for(Frame f:selected){check(stop);if(f.ordinal<=last||f.width!=first.width||f.height!=first.height||f.rgb.length!=(long)f.width*f.height*3||!pin(f.sha)||!f.sha.equals(digest(f.rgb)))throw new SecurityException("native_visual_exact_decoded_source_changed");last=f.ordinal;inputBytes+=f.rgb.length;actual.put(f.ordinal,f.sha);actualTimes.put(f.ordinal,f.presentationUs);}
        Runtime runtime=Runtime.getRuntime();long free=Math.max(0,runtime.maxMemory()-(runtime.totalMemory()-runtime.freeMemory()));
        boolean scoped=transport!=null&&lease!=null&&selected.size()==1&&audio==null&&!comparison;
        JSONObject exactReference=scoped?new JSONObject().put("sourceId",sourceId).put("rgbSha256",first.sha).put("width",first.width).put("height",first.height).put("ordinal",first.ordinal).put("presentationTimeUs",first.presentationUs):null;
        JSONObject reference=scoped?transport.current(lease,exactReference):null;
        boolean fullFits=inputBytes<=24L<<20&&free>=inputBytes*7+(40L<<20);
        if(reference==null&&!fullFits||reference!=null&&free<inputBytes*2+(40L<<20))return new Result(List.of(),"Current original source observation requires additional memory.",null,null,true);
        long grant=free>(180L<<20)?512L<<20:free>(100L<<20)?384L<<20:256L<<20;
        if(inputBytes*4>grant/2)return new Result(List.of(),"Current original source observation requires additional native memory.",null,null,true);
        if(audio!=null&&(free<(inputBytes+audio.pcm().length)*7+(40L<<20)||(long)audio.pcm().length*6>grant/2))audio=null;
        String prompt=objective; // The original objective stays intact; native resource handling may defer it, never silently change its meaning.
        JSONObject request=new JSONObject().put("operation","cognition.vision.resolve_source_objective").put("objective",prompt).put("compactReviewedSourceBodies",true).put("hostWillInterpretReviewedSourceScene",true)
            .put("grant",new JSONObject().put("memoryBytes",grant)
                .put("sourceFrameSampleLimit",selected.size()).put("work",10000));
        ArrayList<JSONObject> forwardedMemory=new ArrayList<>();if(comparison){request.put("inSessionVisualSourceMemoryRequested",true);JSONArray prior=new JSONArray();long bytes=0;for(JSONObject candidate:previousMemory){if(!Boolean.TRUE.equals(candidate.opt("currentAuthorizedComparisonOnly"))||!Boolean.TRUE.equals(candidate.opt("ownerOrHostRetentionAuthorityNotGranted"))||candidate.optJSONObject("sourceMemory")==null||!pin(candidate.optString("sourceMemoryDigest")))throw new SecurityException("selected_comparison_memory_scope");bytes+=candidate.toString().length()*2L;if(bytes>8L<<20||prior.length()>=7)break;prior.put(candidate);forwardedMemory.add(candidate);}if(prior.length()>0)request.put("sourceMemoryCandidates",prior);}
        if(scoped)request.put("sourceVisualLease",lease);
        if(reference!=null)request.put("sourceVisualReference",reference);else request.put("source",fullVisualSource(selected,sourceId,audio,stop));
        JSONObject result;
        try{result=invokeSource(request,invocation,scoped,stop);}
        catch(IllegalStateException missing){
            if(reference==null||missing.getMessage()==null||!missing.getMessage().startsWith("E_SOURCE_CACHE_MISS:"))throw missing;
            transport.retire();check(stop);
            if(!fullFits)return new Result(List.of(),"Current original source transport needs renewed memory.",null,null,true);
            request.remove("sourceVisualReference");request.put("source",fullVisualSource(selected,sourceId,audio,stop));
            result=invokeSource(request,invocation,scoped,stop);
        }
        check(stop);
        if(scoped)transport.observe(lease,exactReference,result);
        require("asterion.control.native-source-visual-objective-resolution/1".equals(result.optString("schema"))&&prompt.equals(result.optString("originalObjective"))
                &&Boolean.TRUE.equals(result.opt("existingHostSourceReviewRequiredBeforeSharedGoalDialogueAdmission"))
                &&Boolean.FALSE.equals(result.opt("newCaptureRetentionOrExternalExecutionAuthorized"))&&Boolean.FALSE.equals(result.opt("externalModel")),"native_visual_source_objective_scope");
        JSONArray candidates=result.getJSONArray("candidateReviewedSourceProjections");long executed=result.getLong("nativeActualObservationCount");require(executed>=0&&candidates.length()<=executed*2L,"native_visual_projection_scope");long admittedBytes=0L;long retainedBudget=Math.max(0L,free/3L);boolean retentionDeferred=false;
        ArrayList<JSONObject> admitted=new ArrayList<>();java.util.HashSet<String> roots=new java.util.HashSet<>();
        for(int i=0;i<candidates.length();i++){
            check(stop);JSONObject projection=candidates.getJSONObject(i);String root=projection.getString("sourceRoot"),revision=projection.getString("sourceRevision"),hash=projection.getString("sourceSha256"),content=projection.getString("text");
            // Exact source-body transport sends the pinned original JSON text
            // once; duplicate nested fact bodies are reconstructed only by
            // the native evidence authority after current source review.
            JSONArray transportFacts=projection.getJSONArray("facts");boolean compactAll=transportFacts.length()>0;
            for(int j=0;j<transportFacts.length();j++){JSONObject f=transportFacts.getJSONObject(j),atom=f.getJSONObject("atom");JSONArray args=atom.getJSONArray("arguments");JSONObject compactReference=args.length()==2?args.optJSONObject(1):null;
                if(compactReference!=null&&compactReference.has("actualExactOriginalSourceBodyReferenceSha256")){require(compactReference.length()==1&&hash.equals(compactReference.optString("actualExactOriginalSourceBodyReferenceSha256"))&&revision.equals(hash)&&root.endsWith(":"+hash)&&f.getString("id").equals(root+":source:fact")&&root.equals(args.optString(0)),"native_visual_compact_body_reference_authority");}
                else compactAll=false;
            }
            long candidateBytes=(long)content.getBytes(StandardCharsets.UTF_8).length*(compactAll?4L:6L);if(candidateBytes>retainedBudget-admittedBytes){retentionDeferred=true;continue;}
            require(pin(revision)&&pin(hash)&&hash.equals(digest(content.getBytes(StandardCharsets.UTF_8)))&&roots.add(root),"native_visual_projection_revision");
            JSONObject body=new JSONObject(content);if(!bodyMatches(body,root,revision,actual,sourceId,audio,forwardedMemory))continue;String observerSchema=body.optString("schema");if(observerSchema.equals("asterion.control.original-source-layout-affordance/1")&&!exactLayoutSources(body,selected,stop))continue;if(observerSchema.equals("asterion.control.original-pixel-oriented-text-region-context/1")||observerSchema.equals("asterion.control.original-pixel-labelled-diagram/1")){JSONArray extent=body.optJSONArray(observerSchema.contains("oriented-text")?"actualOriginalRasterDimensions":"actualSourceRasterDimensions");if(!revision.equals(hash)||extent==null||extent.length()!=2||extent.optInt(0)!=first.width||extent.optInt(1)!=first.height)continue;}if("asterion.control.original-source-articulated-part-context/1".equals(body.optString("schema"))&&body.has("actualOriginalRasterExtent")){JSONArray extent=body.optJSONArray("actualOriginalRasterExtent");if(extent==null||extent.length()!=2||extent.optInt(0)!=first.width||extent.optInt(1)!=first.height)continue;}if("asterion.control.original-multimodal-source-event-context/1".equals(body.optString("schema"))){JSONArray timed=body.getJSONObject("actualSourceTimelineReceipt").getJSONArray("originalVisualPresentationSampleReceipts");for(int j=0;j<timed.length();j++){JSONObject t=timed.getJSONObject(j);Long pts=actualTimes.get(t.getLong("ordinal"));require(pts!=null&&pts==t.getLong("sourcePresentationTimeUs"),"native_visual_original_presentation_clock_changed");}}
            String kind=projection.getString("kind");require(kind.equals("local-image-measurement")||kind.equals("local-video-measurement"),"native_visual_projection_kind");
            JSONArray facts=projection.getJSONArray("facts");require(facts.length()>0&&facts.length()<=256,"native_visual_projection_fact_scope");
            for(int j=0;j<facts.length();j++){JSONObject f=facts.getJSONObject(j),atom=f.getJSONObject("atom");JSONArray sources=f.getJSONArray("sources"),args=atom.getJSONArray("arguments");require("hypothesis".equals(f.optString("epistemic"))&&Boolean.FALSE.equals(atom.opt("negative"))&&sources.length()==1&&root.equals(sources.optString(0))&&root.equals(args.optString(0))&&f.optString("id").startsWith(root+":"),"native_visual_projection_fact_authority");}
            if(projection.has("rules")&&projection.getJSONArray("rules").length()!=0)throw new SecurityException("native_visual_projection_rule_authority");
            admitted.add(projection);admittedBytes+=candidateBytes;
        }
        // The provisional native summary is for local degraded-display context
        // only; ordinary reasoning receives the exact admitted source facts.
        JSONObject interpretation=result.optJSONObject("provisionalSharedNativeSourceInterpretation");
        String summary=interpretation!=null&&Boolean.TRUE.equals(interpretation.opt("existingHostSourceReviewRequiredBeforeSharedGoalDialogueAdmission"))?interpretation.optString("answerText",""):"";
        if(admitted.size()!=candidates.length())summary=retentionDeferred?"Additional original source observations exceeded the current retained-evidence memory grant. The remaining source scope has not been evaluated.":"";
        JSONObject memoryCandidate=comparison?result.optJSONObject("ephemeralInSessionVisualMemoryCandidate"):null;
        if(memoryCandidate!=null){JSONObject m=memoryCandidate.optJSONObject("sourceMemory");String md=memoryCandidate.optString("sourceMemoryDigest");boolean bound=false;
            if(m!=null&&pin(md)&&sourceId.equals(m.optString("sourceId"))&&actual.containsValue(m.optString("originalRasterSha256"))&&Boolean.TRUE.equals(memoryCandidate.opt("ownerOrHostRetentionAuthorityNotGranted"))&&Boolean.TRUE.equals(memoryCandidate.opt("currentAuthorizedComparisonOnly"))&&Boolean.FALSE.equals(result.opt("ephemeralVisualMemoryPersistenceAuthorized")))for(JSONObject p:admitted){JSONObject b=new JSONObject(p.getString("text"));JSONObject current=b.optJSONObject("currentSourceEvidence");if(current==null)current=b;if(md.equals(current.optString("sourceMemoryDigest"))){bound=true;break;}}
            if(!bound)memoryCandidate=null;else{JSONObject strategy=memoryCandidate.optJSONObject("ephemeralSourceObserverEffectivenessCandidate");if(strategy!=null&&!currentObserverEffectivenessCandidate(memoryCandidate,strategy,prompt,admitted))memoryCandidate.remove("ephemeralSourceObserverEffectivenessCandidate");}
        }
        JSONArray unretained=result.optJSONArray("unretainedNativeSourceProjectionReceipts"),observations=result.optJSONArray("actualNativeObservationReceipts");
        boolean incomplete=executed==0||admitted.size()!=candidates.length()||retentionDeferred||unretained!=null&&unretained.length()>0;
        for(int i=0;observations!=null&&i<observations.length();i++){JSONObject observed=observations.optJSONObject(i);if(observed!=null&&!"executed-native-source-observation".equals(observed.opt("state"))){incomplete=true;break;}}
        return new Result(List.copyOf(admitted),summary,null,memoryCandidate,incomplete);
    }
}
