package com.asterion.control;

import android.graphics.Bitmap;
import android.graphics.BitmapFactory;
import android.os.SystemClock;
import android.view.accessibility.AccessibilityNodeInfo;
import java.awt.image.BufferedImage;
import java.io.ByteArrayOutputStream;
import javax.imageio.ImageIO;
import org.json.JSONArray;
import org.json.JSONObject;

/** Host-only, production observation against deterministic Android boundaries. */
public final class ControlScreenContextTest {
    private static void require(boolean ok,String message){
        if(!ok)throw new AssertionError(message);
    }
    private static BufferedImage pattern(int color,int x0,int y0,int w,int h,int fill){
        BufferedImage image=new BufferedImage(128,128,BufferedImage.TYPE_INT_RGB);
        for(int y=0;y<128;y++)for(int x=0;x<128;x++)
            image.setRGB(x,y,x>=x0&&y>=y0&&x<x0+w&&y<y0+h?fill:color);
        return image;
    }
    private static CaptureService.Frame publish(BufferedImage image,long elapsed,long epoch)throws Exception{
        ByteArrayOutputStream encoded=new ByteArrayOutputStream();
        require(ImageIO.write(image,"jpg",encoded),"Could not create fixture JPEG");
        SystemClock.now=elapsed;
        return CaptureService.posted=new CaptureService.Frame(encoded.toByteArray(),elapsed,epoch);
    }
    private static JSONObject visible()throws Exception{
        JSONObject result=ControlScreenContext.observe();
        require(result.getJSONObject("pixels").getBoolean("available"),"Authorized sample missing");
        require(!result.getBoolean("semantic_understanding")&&!result.getBoolean("translation_available")
            &&!result.getBoolean("accessible_text_is_pixel_ocr"),"Unqualified visual capability");
        return result;
    }
    private static void denied()throws Exception{
        JSONObject result=ControlScreenContext.observe();
        require(!result.toString().contains("private-"),"Unpermitted accessibility text escaped");
        require(!result.optBoolean("ok",true)&&!result.getJSONObject("pixels").getBoolean("available"),
            "Unavailable capture claimed successful");
    }
    private static void preview(ControlScreenContext.Session session,BufferedImage image,long elapsed,int cadence)throws Exception{
        CaptureService.Frame frame=publish(image,elapsed,session.generation);
        Bitmap borrowed=new Bitmap(image);
        try{session.preview(borrowed,frame,cadence);}
        finally{borrowed.recycle();}
    }
    private static JSONObject tracking()throws Exception{
        return visible().getJSONObject("change_tracking");
    }
    private static void fullPreview(int nativeWidth,int nativeHeight,int sampledWidth,int sampledHeight)throws Exception{
        int[] size=PhoneDisplayPolicy.previewSize(nativeWidth,nativeHeight);
        BufferedImage image=new BufferedImage(size[0],size[1],BufferedImage.TYPE_INT_RGB);
        java.awt.Graphics2D paint=image.createGraphics();
        try{
            paint.setColor(java.awt.Color.RED);paint.fillRect(0,0,size[0],size[1]);
            for(int step=0;step<2;step++){
                if(step==1){
                    paint.setColor(java.awt.Color.BLUE);
                    paint.fillRect(size[0]*7/8,size[1]*7/8,size[0],size[1]);
                }
                CaptureService.Frame fixture=publish(image,1300+step*300,7);
                CaptureService.posted=new CaptureService.Frame(fixture.jpeg,SystemClock.now,7,size[0],size[1],nativeWidth,nativeHeight);
                JSONObject px=visible().getJSONObject("pixels");
                require(px.getInt("sample_width")==sampledWidth&&px.getInt("sample_height")==sampledHeight
                    &&sampledWidth*sampledHeight<=262144,"JPEG decoding exceeded sample budget");
                if(step==0)continue;
                JSONArray regions=px.getJSONArray("changed_regions");
                require(regions.length()==1,"Far-corner change not localized");
                JSONArray bounds=regions.getJSONObject(0).getJSONArray("native_bounds");
                require(bounds.getInt(0)==nativeWidth*7/8&&bounds.getInt(1)==nativeHeight*7/8
                    &&bounds.getInt(2)==nativeWidth&&bounds.getInt(3)==nativeHeight,"Native tile outside raster");
            }
        }finally{paint.dispose();}
    }
    public static void main(String[] args)throws Exception{
        ImageIO.setUseCache(false);
        ControlAccessibilityService access=ControlAccessibilityService.active=new ControlAccessibilityService();
        JSONObject child=new JSONObject().put("text","private-descendant");
        JSONObject secret=new JSONObject().put("password",true).put("text","private-password")
            .put("children",new JSONArray().put(child));
        JSONObject label=new JSONObject().put("text","private-label").put("clickable",true)
            .put("bounds",new JSONArray().put(1).put(2).put(3).put(4));
        JSONObject root=new JSONObject().put("children",new JSONArray().put(label).put(secret));
        access.page=new JSONObject().put("available",true).put("foreground_package",access.pkg)
            .put("keyboard","private-keyboard").put("root",root);
        BufferedImage red=pattern(0xff0000,0,0,0,0,0);
        publish(red,1000,7);
        switch(args[0]){
            case "no_grant":
                CaptureService.posted=null;denied();require(access.dumps==0,"Hierarchy read without sharing");break;
            case "expired":
                SystemClock.now+=2500;denied();require(access.dumps==0,"Stale frame initiated a read");break;
            case "revoke_during_read":
                access.duringRead=()->CaptureService.posted=null;denied();break;
            case "revoke_repeat":
                visible();CaptureService.onRead=()->CaptureService.posted=null;denied();break;
            case "stale_during_read":
                access.duringRead=()->SystemClock.now+=2500;denied();break;
            case "revoke_accessibility":
                access.duringRead=()->ControlAccessibilityService.active=null;
                require(!visible().toString().contains("private-"),"Revoked accessibility data escaped");break;
            case "foreground_switch":
                access.duringRead=()->access.pkg="fixture.other";
                require(!visible().toString().contains("private-"),"Mixed two app contexts");break;
            case "private_subtree":{
                JSONObject sample=visible();
                require(!sample.toString().contains("private-password")&&!sample.toString().contains("private-descendant")
                    &&!sample.toString().contains("private-keyboard"),"Password subtree or keyboard state leaked");
                JSONArray regions=sample.getJSONArray("text_regions");
                require(regions.length()==1&&"private-label".equals(regions.getJSONObject(0).getString("text")),
                    "Authorized accessible region not preserved");break;
            }
            case "equal_luminance":
                visible();publish(pattern(0x004c00,0,0,0,0,0),1350,7);
                require(visible().getJSONObject("pixels").getJSONArray("changed_regions").length()==64,
                    "Red to near-isoluminant green change missed");break;
            case "local_change":{
                visible();publish(pattern(0xff0000,48,80,16,16,0),1300,7);
                JSONArray changes=visible().getJSONObject("pixels").getJSONArray("changed_regions");
                require(changes.length()==1,"Change must be local");
                JSONObject region=changes.getJSONObject(0);
                require(region.getInt("column")==3&&region.getInt("row")==5
                    &&"[192,320,256,384]".equals(region.getJSONArray("native_bounds").toString()),"Native bounds");
                break;
            }
            case "new_clock_same_raster":{
                BufferedImage still=pattern(0x555555,20,20,70,30,0x33cc55);
                publish(still,1200,7);visible();int dumps=access.dumps;
                publish(still,1600,7);
                JSONObject pixels=visible().getJSONObject("pixels");
                require(BitmapFactory.decodes==1&&pixels.getLong("elapsed_ms")==1600&&
                    !pixels.getBoolean("same_observation")&&pixels.getBoolean("identical_encoded_bytes")&&
                    pixels.getJSONArray("changed_regions").length()==0&&access.dumps>dumps,
                    "Repeated raster reused stale semantic evidence or lost observation time");break;
            }
            case "no_redecode":
                visible();require(visible().getJSONObject("pixels").getBoolean("same_observation")
                    &&BitmapFactory.decodes==1,"Unchanged publication decoded twice");break;
            case "masked_frame":{
                publish(pattern(0,0,0,0,0,0),1200,7);
                JSONObject result=visible();
                require(result.getJSONObject("pixels").getBoolean("near_black")&&access.dumps==0,
                    "No text read through an ambiguous black frame");break;
            }
            case "motion":{
                publish(pattern(0,16,16,8,16,0xffffff),1100,7);visible();
                publish(pattern(0,24,16,8,16,0xffffff),1400,7);
                JSONArray changes=visible().getJSONObject("pixels").getJSONArray("changed_regions");
                require(changes.length()==1&&changes.getJSONObject(0).getDouble("absolute_luminance_change")<.01
                    &&changes.getJSONObject(0).getDouble("spatial_luminance_change")>.9,
                    "Intra-tile movement at fixed average brightness lost");break;
            }
            case "opt_in":{
                require(!tracking().getBoolean("enabled"),"One-shot enabled tracking");
                ControlScreenContext.Session s=CaptureService.session;
                preview(s,red,1100,65);require(!tracking().getBoolean("enabled"),"Implicit tracking");
                s.setTracking(true,1100);preview(s,red,1100,65);
                require(!tracking().getBoolean("available"),"Pre-consent frame processed");
                int before=access.dumps;
                preview(s,red,1110,65);
                preview(s,pattern(0x004c00,0,0,0,0,0),1400,65);
                require(access.dumps==before,"Tracking touched accessibility");
                JSONObject summary=tracking();
                require(summary.getLong("measured_frames")==2&&summary.getLong("changed_intervals")==1
                    &&summary.getLong("latest_changed_tiles")==64&&summary.getJSONArray("last_changed_regions").length()==64,
                    "Initial, repeated or high-bit tile lost");
                require(!summary.toString().contains("private-")&&!summary.has("sha256")&&!summary.has("mean_rgb")
                    &&!summary.getBoolean("continuous_accessibility")&&!summary.getBoolean("persistent_recording"),
                    "Tracking retained raw observations");
                s.setTracking(false,1500);preview(s,red,1600,65);
                JSONObject stopped=tracking();
                require(!stopped.getBoolean("enabled")&&!stopped.has("last_changed_regions"),"Stop retained history");
                s.setTracking(true,1700);preview(s,red,1750,65);
                require(tracking().getLong("measured_frames")==1,"New grant inherited an old measurement");break;
            }
            case "cadence":{
                visible();ControlScreenContext.Session s=CaptureService.session;s.setTracking(true,1000);
                for(long now:new long[]{1010,1260,1510,1760,2010})preview(s,red,now,65);
                require(tracking().getLong("measured_frames")==4,"Idle cadence did not slow");
                s.setTracking(true,2010);
                preview(s,pattern(0xff0000,48,80,16,16,0),2760,65);
                JSONObject summary=tracking();
                require(summary.getLong("measured_frames")==5&&summary.getInt("latest_changed_tiles")==1
                    &&summary.getLong("latest_interval_ms")==1000,"Motion after static period lost");
                preview(s,red,3010,65);require(tracking().getLong("measured_frames")==6,"Active cadence not restored");
                s.setTracking(true,3010);preview(s,red,3600,950);
                require(tracking().getLong("measured_frames")==6,"Governor interval ignored");break;
            }
            case "expired_notice":{
                visible();ControlScreenContext.Session s=CaptureService.session;s.setTracking(true,1000);
                preview(s,red,1020,65);require(tracking().getBoolean("available"),"Visible session missing");
                preview(s,red,2500,65);require(!tracking().getBoolean("enabled"),"Lost notice did not stop observation");break;
            }
            case "new_grant":{
                visible();ControlScreenContext.Session s=CaptureService.session;s.setTracking(true,1000);
                preview(s,red,1020,65);
                publish(pattern(0x004c00,0,0,0,0,0),1400,8);
                JSONObject next=visible();
                require(!next.getJSONObject("pixels").getBoolean("temporal_comparison_available")
                    &&!next.getJSONObject("change_tracking").getBoolean("enabled"),"Grant/rotation inherited state");break;
            }
            case "replace_during_read":{
                access.duringRead=()->CaptureService.posted=new CaptureService.Frame(new byte[]{1,2,3},1000,8);
                denied();break;
            }
            case "concurrent_stop":{
                visible();ControlScreenContext.Session s=CaptureService.session;s.setTracking(true,1000);
                preview(s,red,1020,65);access.duringRead=()->s.setTracking(false,1030);
                require(!tracking().getBoolean("enabled"),"Stop raced with observation receipt");break;
            }
            case "restricted_fields":{
                for(String property:new String[]{"editable","sensitive","hidden","foreign","other_window","input_field"})
                    root.getJSONArray("children").put(new JSONObject().put(property,true).put("text","private-"+property));
                root.put("description","private-merged-content");
                JSONArray regions=visible().getJSONArray("text_regions");
                require(regions.length()==1&&"private-label".equals(regions.getJSONObject(0).getString("text"))
                    &&AccessibilityNodeInfo.labels==1,"Sensitive, merged, invisible or unscoped field read");break;
            }
            case "unfocused":
                root.put("unfocused",true);require(!visible().toString().contains("private-"),"Unfocused app returned");break;
            case "system_ui":
                root.put("system",true);require(!visible().toString().contains("private-"),"System UI returned");break;
            case "bounded_labels":{
                label.put("text","X".repeat(22000));
                JSONObject observed=visible();
                require(observed.getJSONObject("accessibility").optBoolean("truncated")
                    &&observed.getJSONArray("text_regions").getJSONObject(0).getString("text").length()<=2048,
                    "Unbounded or silently truncated accessible text");break;
            }
            case "queued_revoke":
                access.main.beforeDispatch=()->CaptureService.posted=null;
                denied();require(access.dumps==0,"Revoked projection later read a window");break;
            case "timed_out":
                access.main.deferred=true;
                require(!visible().toString().contains("private-"),"Timed out tree leaked");
                require(access.main.removed,"Timed out read left queued");
                access.main.pending.run();require(access.dumps==0,"Late dispatch read a subsequent window");break;
            case "tree_revocation":
                AccessibilityNodeInfo.beforeChild=()->CaptureService.posted=null;
                denied();require(AccessibilityNodeInfo.labels==0,"Read labels after projection ended");break;
            case "wide_tree":{
                for(int i=0;i<500;i++)root.getJSONArray("children").put(new JSONObject().put("text","row"+i));
                JSONObject observed=visible();
                require(observed.getJSONObject("accessibility").getBoolean("truncated")
                    &&observed.getJSONArray("text_regions").length()<250,"Node budget exceeded");break;
            }
            case "main_caller":
                android.os.Looper.current=access.main.getLooper();access.main.deferred=true;
                require(visible().getJSONArray("text_regions").length()==1&&access.main.pending==null,
                    "Main looper blocked on its own queue");break;
            case "delivery_gap":{
                visible();ControlScreenContext.Session s=CaptureService.session;s.setTracking(true,1000);
                preview(s,red,1010,65);preview(s,pattern(0x004c00,0,0,0,0,0),1400,65);
                for(long now:new long[]{1900,2800,3700}){SystemClock.now=now;s.setTracking(true,now);}
                preview(s,red,4010,65);
                JSONObject summary=tracking();
                require(!summary.getBoolean("temporal_comparison_available")
                    &&summary.getLong("changed_intervals")==1&&!summary.has("last_changed_regions")
                    &&summary.getLong("measurement_gaps")==1&&summary.getLong("measured_frames")==3,
                    "Stale interval treated as uninterrupted tracking");
                preview(s,pattern(0x004c00,0,0,0,0,0),4300,65);
                require(tracking().getLong("changed_intervals")==2,"First valid comparison after gap missing");break;
            }
            case "measurement_cost":{
                visible();ControlScreenContext.Session s=CaptureService.session;s.setTracking(true,1000);
                preview(s,red,1100,65);preview(s,red,1150,65);preview(s,red,1500,65);
                JSONObject summary=tracking();
                require(summary.getLong("measured_frames")==2&&summary.getLong("latest_sampling_ns")>=0
                    &&summary.getLong("total_sampling_ns")>=summary.getLong("latest_sampling_ns"),
                    "Elapsed extraction cost missing or inconsistent");break;
            }
            case "frame_skew":{
                visible();ControlScreenContext.Session s=CaptureService.session;s.setTracking(true,1000);
                preview(s,red,1100,65);
                access.duringRead=()->{
                    try{preview(s,red,1400,65);}catch(Exception failed){throw new AssertionError(failed);}
                };
                JSONObject snapshot=visible();
                require(snapshot.getJSONObject("pixels").getLong("captured_at_ms")==101100
                    &&snapshot.getJSONObject("change_tracking").getLong("measurement_offset_ms")==300,
                    "Tracker and explicit read described different samples without disclosing skew");break;
            }
            case "portrait":fullPreview(1440,3200,225,500);break;
            case "landscape":fullPreview(3200,1440,450,203);break;
            case "wrong_geometry":{
                CaptureService.posted=new CaptureService.Frame(CaptureService.posted.jpeg,1000,7,130,128,512,512);
                try{visible();throw new AssertionError("Accepted mismatched preview dimensions");}
                catch(IllegalStateException expected){
                    require("invalid_screen_extent".equals(expected.getMessage())&&access.dumps==0,
                        "Malformed preview initiated accessibility work");
                }break;
            }
            default:throw new AssertionError("Unrecognized fixture");
        }
    }
}
