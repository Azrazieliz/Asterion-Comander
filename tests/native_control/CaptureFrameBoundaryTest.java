package com.asterion.control;

import android.content.Intent;
import android.graphics.Bitmap;
import android.graphics.BitmapFactory;
import android.media.ImageReader;
import android.os.Handler;
import android.os.SystemClock;
import org.json.JSONObject;

/** Synthetic RGBA queue -> production capture publication -> local measurements.
 * No projection, device, application surface, real imagery or storage. */
public final class CaptureFrameBoundaryTest {
    private static final int RED=0xff0000,GREEN=0x00ff00,BLUE=0x0000ff;
    private static final CaptureService service=new CaptureService();
    private static void require(boolean value,String reason){if(!value)throw new AssertionError(reason);}
    private static void send(Intent i){service.onStartCommand(i,0,1);}
    private static void action(int n){send(service.notices.posted.actions[n].actionIntent.intent);}
    private static void frame(int rgb,long delay){
        SystemClock.now+=delay;ImageReader.current.emit(rgb,0,0);
    }
    private static JSONObject observe()throws Exception{
        JSONObject r=ControlScreenContext.observe();
        require(r.getBoolean("ok")&&r.getJSONObject("pixels").getBoolean("available")
            &&!r.getBoolean("recording")&&!r.getBoolean("public_upload")&&!r.getBoolean("semantic_understanding")
            &&!r.getBoolean("translation_available")&&!r.getJSONObject("accessibility").getBoolean("available")
            &&r.getJSONArray("text_regions").length()==0,"Pixel measurements claimed unsupported perception");
        return r;
    }
    private static JSONObject pixels()throws Exception{return observe().getJSONObject("pixels");}
    private static JSONObject tracking()throws Exception{return observe().getJSONObject("change_tracking");}
    private static void denied()throws Exception{
        JSONObject r=ControlScreenContext.observe();
        require(!r.getBoolean("ok")&&!r.getJSONObject("pixels").getBoolean("available")
            &&!r.has("change_tracking")&&!r.toString().contains("sha256"),"Revoked observation released data");
    }
    private static void optIn(){action(1);Handler.tick(250);}
    private static void noPrior(JSONObject p)throws Exception{
        require(!p.getBoolean("temporal_comparison_available")&&!p.has("comparison_interval_ms")
            &&p.getJSONArray("changed_regions").length()==0&&!p.getBoolean("identical_encoded_bytes"),
            "A stale sample entered a fresh observation");
    }
    private static void freshDetail(int expected)throws Exception{
        byte[] png=CaptureService.detailPng(510,509,2,3);
        try(var stream=new javax.imageio.stream.MemoryCacheImageInputStream(new java.io.ByteArrayInputStream(png))){
            var reader=javax.imageio.ImageIO.getImageReaders(stream).next();
            java.awt.image.BufferedImage image;
            try{
                require("png".equalsIgnoreCase(reader.getFormatName()),"Detail was not lossless PNG");
                reader.setInput(stream);image=reader.read(0);
            }finally{reader.dispose();}
            require(image!=null&&image.getWidth()==2&&image.getHeight()==3,"Not the requested detail extent");
            for(int y=0;y<3;y++)for(int x=0;x<2;x++)
                require((image.getRGB(x,y)&0xffffff)==expected,"Detail changed source during encoding");
        }
    }
    private static void refusedDetail()throws Exception{
        try{CaptureService.detailPng(510,509,2,3);}
        catch(IllegalStateException unavailable){return;}
        throw new AssertionError("Detail returned pixels from an expired or revoked source");
    }
    public static void main(String[] args)throws Exception{
        String mode=args[0];
        send(new Intent(service,CaptureService.class).putExtra("data",new Intent(service,CaptureService.class))
            .putExtra("result",1));
        try{
            denied(); // An active simulated grant is not a frame.
            switch(mode){
                case "opt_in":
                    frame(RED,0);require(!tracking().getBoolean("enabled"),"Implicit tracking");
                    action(1);frame(GREEN,80);require(!tracking().getBoolean("enabled"),"Confirmation skipped");
                    Handler.tick(250);frame(BLUE,0);
                    require(!tracking().getBoolean("available"),"Pre-consent frame was sampled");
                    frame(RED,80);require(tracking().getInt("measured_frames")==1,"No first post-consent sample");
                    action(1);frame(GREEN,300);
                    require(CaptureService.active&&!tracking().getBoolean("enabled"),"Untrack ended sharing or kept tracking");break;
                case "cadence":{
                    optIn();frame(RED,70);frame(GREEN,249);frame(BLUE,65);
                    require(BitmapFactory.decodes==0,"Continuous observations decoded JPEGs");
                    JSONObject t=tracking();
                    require(t.getInt("measured_frames")==2&&t.getLong("latest_interval_ms")==314
                        &&t.getInt("latest_changed_tiles")==64&&t.getInt("changed_intervals")==1
                        &&!t.getBoolean("persistent_recording")&&!t.getBoolean("continuous_accessibility"),
                        "Borrowed previews lost cadence or provenance");break;
                }
                case "lease_expiry":
                    optIn();frame(RED,100);frame(GREEN,1400);
                    require(!tracking().getBoolean("enabled"),"Capture worker sampled after proof expiry");
                    Handler.tick(1);require(!tracking().getBoolean("enabled"),"Late heartbeat resumed tracking");
                    optIn();frame(RED,100);
                    require(tracking().getInt("measured_frames")==1,"New notice inherited old measurements");break;
                case "visibility":
                    optIn();frame(RED,100);pixels();
                    service.grants.current.events.onCapturedContentVisibilityChanged(false);
                    frame(GREEN,300);denied();
                    service.grants.current.events.onCapturedContentVisibilityChanged(true);denied();
                    frame(BLUE,80);noPrior(pixels());
                    require(!tracking().getBoolean("enabled"),"Visibility alone resumed observation");break;
                case "resize":{
                    optIn();frame(RED,100);long generation=pixels().getLong("generation");
                    ImageReader old=ImageReader.current;
                    service.grants.current.events.onCapturedContentResize(1024,512);
                    require(old.closed,"Old synthetic reader not released");
                    old.emit(GREEN,0,0);denied();frame(BLUE,70);
                    JSONObject p=pixels();noPrior(p);
                    require(p.getInt("frame_width")==900&&p.getInt("frame_height")==450
                        &&p.getInt("native_width")==1024&&p.getInt("native_height")==512
                        &&generation!=p.getLong("generation")&&!tracking().getBoolean("enabled"),
                        "Resize retained stale preview or geometry");break;
                }
                case "throttle":
                    frame(RED,0);pixels();frame(GREEN,64);
                    require(CaptureService.framesSkipped==1&&pixels().getBoolean("same_observation"),"Throttle missed");
                    frame(GREEN,1);require(pixels().getJSONArray("changed_regions").length()==64,"Lost valid frame");break;
                case "padded":
                    ImageReader.current.emit(RED,5,5);
                    require(pixels().getJSONArray("mean_rgb").getDouble(0)>250&&pixels().getInt("native_width")==512,
                        "Row padding was counted as visible pixels");break;
                case "truncated":
                    ImageReader.current.emit(RED,5,6);denied();
                    frame(GREEN,65);require(pixels().getJSONArray("mean_rgb").getDouble(1)>250,
                        "Truncated row poisoned the next publication");break;
                case "detail_expiry":case "detail_last_fresh":
                    frame(RED,0);SystemClock.now+=4998;
                    Bitmap.duringCompress=()->SystemClock.now+=mode.equals("detail_expiry")?2:1;
                    if(mode.equals("detail_expiry"))refusedDetail();else freshDetail(RED);
                    Bitmap.duringCompress=()->{};frame(BLUE,65);freshDetail(BLUE);break;
                case "detail_concurrent_expiry":case "detail_concurrent_fresh":
                    ImageReader.current.emit(RED,5,5);
                    Bitmap.duringCompress=()->{
                        Bitmap.duringCompress=()->{};
                        frame(GREEN,mode.equals("detail_concurrent_expiry")?5000:65);
                    };
                    if(mode.equals("detail_concurrent_expiry"))refusedDetail();else freshDetail(RED);
                    freshDetail(GREEN);break;
                case "detail_revoke":
                    frame(RED,0);Bitmap.duringCompress=()->service.grants.current.events.onStop();
                    refusedDetail();denied();break;
                case "detail_resize":
                    frame(RED,0);Bitmap.duringCompress=()->service.grants.current.events.onCapturedContentResize(1024,512);
                    refusedDetail();denied();Bitmap.duringCompress=()->{};frame(BLUE,65);freshDetail(BLUE);break;
                case "revoke_encode":
                    Bitmap.duringCompress=()->service.grants.current.events.onStop();
                    frame(RED,0);denied();require(CaptureService.lastFrameMetadata()==null,"Post-revoke publication");break;
                case "revoke_decode":
                    frame(RED,0);BitmapFactory.duringDecode=()->service.grants.current.events.onStop();denied();break;
                case "expiry_decode":
                    frame(RED,0);BitmapFactory.duringDecode=()->SystemClock.now+=2500;denied();break;
                case "sharing_stop":
                    optIn();frame(RED,70);pixels();action(0);denied();
                    require(!CaptureService.active&&CaptureService.latest==null,"Stopping retained synthetic raster");break;
                case "repeat":
                    frame(RED,0);pixels();require(pixels().getBoolean("same_observation")
                        &&BitmapFactory.decodes==1,"Unchanged JPEG decoded twice");break;
                case "last_fresh":
                    frame(RED,0);pixels();frame(BLUE,2499);
                    require(pixels().getLong("comparison_interval_ms")==2499,"Fresh interval excluded");break;
                case "gap_changed":case "gap_equal":case "gap_resume":
                    frame(RED,0);pixels();frame(mode.equals("gap_equal")?RED:GREEN,mode.equals("gap_resume")?60000:2500);
                    noPrior(pixels());frame(BLUE,250);
                    require(pixels().getLong("comparison_interval_ms")==250,"New baseline failed to resume");break;
                default:throw new AssertionError("Unknown synthetic boundary");
            }
        }finally{
            service.onDestroy();
            require(Bitmap.live==0&&ImageReader.current.closed&&CaptureService.lastFrameMetadata()==null,
                "Fixture leaked a raster, reader or publication");
        }
    }
}
