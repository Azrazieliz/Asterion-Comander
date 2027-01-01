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
    record Admission(Pin pin,List<JSONObject> sources){}
    static boolean permission(Context app){return app.checkSelfPermission(Manifest.permission.CAMERA)==PackageManager.PERMISSION_GRANTED;}
    static Admission collect(Context app,ElysiumCameraHandoff.Photo photo,String conversation,String anchor,long opened,BooleanSupplier cancelled)throws Exception{
        BooleanSupplier stop=()->cancelled.getAsBoolean()||!permission(app);
        if(stop.getAsBoolean()||photo==null||!ControlCameraCaptureProvider.ready(app,photo.uri())||photo.requestedElapsed()<opened||photo.launchElapsed()<photo.requestedElapsed()||photo.resultElapsed()<photo.launchElapsed()||photo.reviewedElapsed()<photo.resultElapsed()||photo.reviewedElapsed()>SystemClock.elapsedRealtime())return null;
        ControlReviewedEvidence evidence=new ControlReviewedEvidence(app);
        AssistantSession.CollectedImage actual;
        try{actual=AssistantSession.collectReviewedImageSource(app,photo.uri(),photo.question(),stop,evidence,null,null,null);}
        finally{ControlCameraCaptureProvider.discard(app,photo.uri());}
        if(actual==null||stop.getAsBoolean())return null;
        String image="reviewed-image:"+actual.rasterSha256();JSONArray measured=evidence.sources();JSONObject raster=null;
        for(int i=0;i<measured.length();i++){JSONObject source=measured.getJSONObject(i);if(image.equals(source.getString("sourceRoot")))raster=source;}
        if(raster==null)return null;
        var binding=ControlSourceVisualObjectiveEvidence.screenBinding(raster);
        ArrayList<JSONObject> selected=new ArrayList<>();selected.add(raster);Set<String> peers=new HashSet<>();
        for(int i=0;i<measured.length();i++){JSONObject source=measured.getJSONObject(i);if(ControlSourceVisualObjectiveEvidence.verifyBoundScreenProjection(source,binding)){selected.add(source);peers.add(source.getString("sourceRoot"));}}
        if(!peers.equals(binding.projectionRoots()))return null;
        JSONObject body=new JSONObject().put("schema","asterion.control.elysium-foreground-camera-photo/1")
            .put("actualForegroundConversation",conversation).put("actualForegroundConversationSourceRoot",anchor)
            .put("actualReviewedCameraRasterRoot",image).put("actualEncodedCameraOutputSha256",actual.encodedSha256()).put("actualDecodedRasterSha256",actual.rasterSha256())
            .put("actualOriginalWidth",actual.originalWidth()).put("actualOriginalHeight",actual.originalHeight()).put("actualSampledWidth",actual.width()).put("actualSampledHeight",actual.height())
            .put("actualOwnerCameraRequestSha256",NexusLibraryProtocol.hash(photo.requestId().getBytes(StandardCharsets.UTF_8))).put("actualOwnerRequestElapsedMs",photo.requestedElapsed())
            .put("actualCameraLaunchElapsedMs",photo.launchElapsed()).put("actualCameraResultElapsedMs",photo.resultElapsed()).put("actualOwnerReviewElapsedMs",photo.reviewedElapsed())
            .put("actualSealedImageAnalyzedElapsedMs",SystemClock.elapsedRealtime()).put("actualCameraPermissionRevalidated",true).put("actualExternalCameraResultAccepted",true)
            .put("actualOwnerExplicitPhotoReview",true).put("actualExactShutterTimeEstablished",false).put("rawPhotoRetained",false)
            .put("newCaptureOrExternalExecutionAuthorized",false).put("durableSensorRetentionAuthorized",false).put("externalEffectsAuthorized",false);
        String raw=body.toString(),pin=NexusLibraryProtocol.hash(raw.getBytes(StandardCharsets.UTF_8)),root="reviewed-elysium-camera:"+pin;
        JSONObject fact=new JSONObject().put("id",root+":source:fact").put("epistemic","observed").put("sources",new JSONArray().put(root)).put("atom",new JSONObject().put("predicate","elysium_actual_owner_attached_reviewed_camera_photo").put("arguments",new JSONArray().put(root).put(body)).put("negative",false));
        selected.add(new JSONObject().put("sourceRoot",root).put("sourceRevision",pin).put("sourceSha256",pin).put("kind","typed-observation").put("text",raw).put("facts",new JSONArray().put(fact)).put("rules",new JSONArray()));
        Map<String,String> digests=new LinkedHashMap<>();
        for(JSONObject source:selected)if(digests.put(source.getString("sourceRoot"),ControlCognitiveTasks.requestSha256(source))!=null)return null;
        return stop.getAsBoolean()?null:new Admission(new Pin(conversation,anchor,root,image,Map.copyOf(digests)),List.copyOf(selected));
    }
}
