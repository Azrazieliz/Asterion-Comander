package com.asterion.control;

import android.Manifest;
import android.content.Context;
import android.content.pm.PackageManager;
import android.os.SystemClock;
import org.json.JSONArray;
import org.json.JSONObject;
import java.nio.charset.StandardCharsets;
import java.util.*;
import java.util.function.BooleanSupplier;

/** Exact owner-reviewed still-camera evidence. This is not a continuous
 * capture, a screen preview, a shutter-time witness or a grant to act. */
final class ElysiumCameraSource {
    private ElysiumCameraSource(){}
    record Pin(String conversation,String anchor,String attachment,String image,Map<String,String> sourceDigests){
        boolean matches(JSONObject source)throws Exception{
            String expected=sourceDigests.get(source.getString("sourceRoot"));
            return expected!=null&&expected.equals(ControlCognitiveTasks.requestSha256(source));
        }
    }
    /** Bounded decoded original, never encoded camera output or durable data.
     * Live lease owns and wipes it; native observers borrow an exact copy. */
    static final class WorkingRaster implements AutoCloseable{
        final String pin;final int originalWidth,originalHeight,width,height;private byte[] rgb;
        WorkingRaster(OnDeviceVisionImage original){pin=original.sha256;originalWidth=original.originalWidth;originalHeight=original.originalHeight;width=original.width;height=original.height;rgb=original.rgb.clone();}
        synchronized byte[] copy(){if(rgb==null||rgb.length>ProjectSourceText.availableHeap()/8L)return null;try{return rgb.clone();}catch(OutOfMemoryError unavailable){return null;}}
        @Override public synchronized void close(){if(rgb!=null){Arrays.fill(rgb,(byte)0);rgb=null;}}
    }
    record Admission(Pin pin,List<JSONObject> sources,WorkingRaster workingRaster) implements AutoCloseable{
        public void close(){if(workingRaster!=null)workingRaster.close();}
    }
    static boolean permission(Context app){return app.checkSelfPermission(Manifest.permission.CAMERA)==PackageManager.PERMISSION_GRANTED;}
    static Admission collect(Context app,ElysiumCameraHandoff.Photo photo,String conversation,String anchor,long opened,BooleanSupplier cancelled)throws Exception{
        BooleanSupplier stop=()->cancelled.getAsBoolean()||!permission(app);
        if(stop.getAsBoolean()||photo==null||!ControlCameraCaptureProvider.sealedReady(app,photo.uri())||photo.requestedElapsed()<opened||photo.launchElapsed()<photo.requestedElapsed()||photo.resultElapsed()<photo.launchElapsed()||photo.reviewedElapsed()<photo.resultElapsed()||photo.reviewedElapsed()>SystemClock.elapsedRealtime()||photo.preview()==null||!photo.preview().valid(photo.resultElapsed(),photo.reviewedElapsed()))return null;
        ControlReviewedEvidence evidence=new ControlReviewedEvidence(app);
        java.util.concurrent.atomic.AtomicReference<WorkingRaster> working=new java.util.concurrent.atomic.AtomicReference<>();
        try{
        AssistantSession.CollectedImage actual;
        try{actual=AssistantSession.collectReviewedImageSource(app,photo.uri(),photo.question(),stop,evidence,null,null,null,frame->{
            if(!stop.getAsBoolean()&&frame.rgb.length<=ProjectSourceText.availableHeap()/8L)try{working.set(new WorkingRaster(frame));}catch(OutOfMemoryError unavailable){}
        });}finally{ControlCameraCaptureProvider.discard(app,photo.uri());}
        if(actual==null||stop.getAsBoolean())return null;
        ElysiumCameraHandoff.PreviewProof preview=photo.preview();
        if(!actual.encodedSha256().equals(preview.encodedSha256())||!actual.rasterSha256().equals(preview.decodedSha256())||actual.width()!=preview.sampledWidth()||actual.height()!=preview.sampledHeight())throw new SecurityException("elysium_camera_preview_original_changed");
        String image="reviewed-image:"+actual.rasterSha256();JSONArray measured=evidence.sources();JSONObject raster=null;
        for(int i=0;i<measured.length();i++){JSONObject source=measured.getJSONObject(i);if(image.equals(source.getString("sourceRoot")))raster=source;}
        if(raster==null)return null;
        var binding=ControlSourceVisualObjectiveEvidence.screenBinding(raster);
        ArrayList<JSONObject> selected=new ArrayList<>();selected.add(raster);Set<String> peers=new HashSet<>();
        for(int i=0;i<measured.length();i++){JSONObject source=measured.getJSONObject(i);if(ControlSourceVisualObjectiveEvidence.verifyBoundScreenProjection(source,binding)){selected.add(source);peers.add(source.getString("sourceRoot"));}}
        if(!peers.equals(binding.projectionRoots()))return null;
        JSONObject body=new JSONObject().put("schema","asterion.control.elysium-foreground-camera-photo/2")
            .put("actualForegroundConversation",conversation).put("actualForegroundConversationSourceRoot",anchor)
            .put("actualReviewedCameraRasterRoot",image).put("actualEncodedCameraOutputSha256",actual.encodedSha256()).put("actualDecodedRasterSha256",actual.rasterSha256())
            .put("actualOriginalWidth",actual.originalWidth()).put("actualOriginalHeight",actual.originalHeight()).put("actualSampledWidth",actual.width()).put("actualSampledHeight",actual.height())
            .put("actualOwnerCameraRequestSha256",NexusLibraryProtocol.hash(photo.requestId().getBytes(StandardCharsets.UTF_8))).put("actualOwnerRequestElapsedMs",photo.requestedElapsed())
            .put("actualCameraLaunchElapsedMs",photo.launchElapsed()).put("actualCameraResultElapsedMs",photo.resultElapsed()).put("actualOwnerReviewElapsedMs",photo.reviewedElapsed())
            .put("actualSealedImageAnalyzedElapsedMs",SystemClock.elapsedRealtime()).put("actualCameraPermissionRevalidated",true).put("actualExternalCameraResultAccepted",true)
            .put("actualOwnerExplicitPhotoReview",true).put("actualExactSealedPhotoPreviewDisplayed",true).put("actualPreviewPresentedElapsedMs",preview.presentedElapsed())
            .put("actualPreviewEncodedSourceSha256",preview.encodedSha256()).put("actualPreviewDecodedSourceSha256",preview.decodedSha256())
            .put("actualPreviewWidth",preview.previewWidth()).put("actualPreviewHeight",preview.previewHeight()).put("ownerSawOrUnderstoodPhotoEstablished",false)
            .put("actualExactShutterTimeEstablished",false).put("rawPhotoRetained",false).put("actualRawEncodedCameraOutputRetained",false)
            .put("actualInitialBoundedDecodedWorkingRasterAdmitted",working.get()!=null).put("actualDecodedWorkingRasterVolatileForegroundOnly",true)
            .put("newCaptureOrExternalExecutionAuthorized",false).put("durableSensorRetentionAuthorized",false).put("externalEffectsAuthorized",false);
        String raw=body.toString(),pin=NexusLibraryProtocol.hash(raw.getBytes(StandardCharsets.UTF_8)),root="reviewed-elysium-camera:"+pin;
        JSONObject fact=new JSONObject().put("id",root+":source:fact").put("epistemic","observed").put("sources",new JSONArray().put(root)).put("atom",new JSONObject().put("predicate","elysium_actual_owner_attached_reviewed_camera_photo").put("arguments",new JSONArray().put(root).put(body)).put("negative",false));
        selected.add(new JSONObject().put("sourceRoot",root).put("sourceRevision",pin).put("sourceSha256",pin).put("kind","typed-observation").put("text",raw).put("facts",new JSONArray().put(fact)).put("rules",new JSONArray()));
        Map<String,String> digests=new LinkedHashMap<>();
        for(JSONObject source:selected)if(digests.put(source.getString("sourceRoot"),ControlCognitiveTasks.requestSha256(source))!=null)return null;
        if(stop.getAsBoolean())return null;
        return new Admission(new Pin(conversation,anchor,root,image,Map.copyOf(digests)),List.copyOf(selected),working.getAndSet(null));
        }finally{WorkingRaster leftover=working.getAndSet(null);if(leftover!=null)leftover.close();}
    }
}
