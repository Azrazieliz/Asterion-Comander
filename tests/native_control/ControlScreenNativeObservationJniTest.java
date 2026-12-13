package com.asterion.control;

import android.graphics.BitmapFactory;
import android.os.SystemClock;
import java.awt.Color;
import java.awt.Graphics2D;
import java.awt.image.BufferedImage;
import java.io.ByteArrayOutputStream;
import javax.imageio.ImageIO;
import org.json.JSONArray;
import org.json.JSONObject;

/** Actual ControlScreenContext -> bounded transport -> production JNI/native
 * geometry, against generated JPEGs and explicit Android boundary doubles. */
public final class ControlScreenNativeObservationJniTest {
    private static int checks;
    private static final JSONArray measurements=new JSONArray();
    private static void require(boolean value,String reason) {
        checks++;if(!value)throw new AssertionError(reason);
    }
    private static BufferedImage layout(int width,int height,int shift,boolean empty) {
        BufferedImage image=new BufferedImage(width,height,BufferedImage.TYPE_INT_RGB);
        Graphics2D paint=image.createGraphics();
        try {
            paint.setColor(Color.WHITE);paint.fillRect(0,0,width,height);
            if(!empty) {
                paint.setColor(new Color(24,56,152));
                paint.fillRect(width/8+shift,height/8,Math.max(8,width*3/16),Math.max(8,height/8));
                paint.setColor(new Color(184,40,32));
                paint.fillRect(width*5/8,height*5/8,Math.max(8,width*3/16),Math.max(8,height*3/16));
            }
        } finally {paint.dispose();}
        return image;
    }
    private static CaptureService.Frame publish(BufferedImage image,long elapsed,long generation)throws Exception {
        ByteArrayOutputStream encoded=new ByteArrayOutputStream();
        require(ImageIO.write(image,"jpg",encoded),"Generated JPEG could not be encoded");
        SystemClock.now=elapsed;
        return CaptureService.posted=new CaptureService.Frame(encoded.toByteArray(),elapsed,generation,
            image.getWidth(),image.getHeight(),image.getWidth()*4,image.getHeight()*4);
    }
    private static JSONObject visible()throws Exception {
        JSONObject observed=ControlScreenContext.observe();
        require(observed.getBoolean("ok")&&observed.getJSONObject("pixels").getBoolean("available"),"Existing authorized frame transport failed");
        require(!observed.getBoolean("accessible_text_is_pixel_ocr")&&!observed.getBoolean("semantic_understanding"),"Bounded geometry promoted broad perception");
        JSONObject nativeResult=observed.getJSONObject("native_observation");
        require(nativeResult.getBoolean("available"),"Native layout unavailable on generated fixture: "+nativeResult);
        require(!nativeResult.getBoolean("ocrAvailable")&&!nativeResult.getBoolean("generalVisualSemantics"),"Pixel geometry claimed text/object understanding");
        require(nativeResult.getJSONObject("source").getString("sourceId").equals(observed.getJSONObject("pixels").getString("sha256")),
            "Native observation lost actual JPEG source identity");
        return observed;
    }
    private static void initialAndRepeat()throws Exception {
        publish(layout(128,128,0,false),1000,7);
        long start=System.nanoTime();JSONObject first=visible();long elapsed=(System.nanoTime()-start)/1000;
        JSONObject nativeResult=first.getJSONObject("native_observation");
        require(nativeResult.getJSONArray("regions").length()==2&&nativeResult.getJSONObject("query").getInt("count")==2,
            "Product observation summary did not derive both contrast regions");
        require(nativeResult.getJSONObject("query").getBoolean("available")&&!nativeResult.getJSONObject("query").getBoolean("textContentRead"),
            "Product summary is not explicitly pixel geometry");
        require(first.getJSONArray("text_regions").length()==1&&!nativeResult.toString().contains("accessible-fixture-label"),
            "Accessibility label was mixed into native pixel recognition");
        measurements.put(new JSONObject().put("case","product_path_native_summary").put("elapsedMicros",elapsed)
            .put("source",new JSONObject(nativeResult.getJSONObject("source").toString()))
            .put("query",new JSONObject(nativeResult.getJSONObject("query").toString())));
        int decodes=BitmapFactory.decodes;
        // Returned data is not the cached derived result held by the session.
        nativeResult.getJSONArray("regions").remove(0);
        SystemClock.now=1100;
        JSONObject repeated=visible();JSONObject cached=repeated.getJSONObject("native_observation");
        require(repeated.getBoolean("native_observation_reused")&&BitmapFactory.decodes==decodes,"Repeated publication decoded native pixels again");
        require(cached.getJSONArray("regions").length()==2,"Caller changed retained derived observation");
        require(cached.getJSONObject("source").getLong("capturedElapsedMs")==1000
            &&cached.getJSONObject("source").getLong("nowElapsedMs")==1000,"Repeated derived result silently refreshed its clock");
    }
    private static void changedAndReplaced()throws Exception {
        publish(layout(128,128,16,false),1200,7);
        JSONObject changed=visible().getJSONObject("native_observation");
        JSONObject comparison=changed.getJSONObject("changes");
        require(comparison.getBoolean("available")&&comparison.getBoolean("sourcePixelsChanged"),"Product path did not reuse previous derived descriptor");
        require(comparison.getLong("intervalMs")==200&&!comparison.getBoolean("objectIdentityEstablished"),"Temporal geometry crossed its evidence boundary");
        int moved=0;JSONArray matches=comparison.getJSONArray("matched");
        for(int i=0;i<matches.length();i++)if(matches.getJSONObject(i).getString("state").equals("moved_geometry"))moved++;
        require(moved==1,"Exactly one translated component should have geometric correspondence");
        measurements.put(new JSONObject().put("case","product_path_changed_jpeg").put("changes",comparison));
        publish(layout(128,128,0,false),1300,8);
        JSONObject fresh=visible().getJSONObject("native_observation");
        require(!fresh.getJSONObject("changes").getBoolean("available"),"New sharing generation inherited old descriptor");
    }
    private static void rationalSampling()throws Exception {
        publish(layout(513,257,0,false),1500,9);
        JSONObject nativeResult=visible().getJSONObject("native_observation");
        JSONObject raster=nativeResult.getJSONObject("captureRaster"),source=nativeResult.getJSONObject("source");
        require(raster.getInt("decodedWidth")==513&&raster.getInt("decodedHeight")==257,"Unexpected existing JPEG decode geometry");
        require(source.getInt("width")==257&&source.getInt("height")==129&&source.getInt("width")*source.getInt("height")<=65536,
            "Native raster exceeded sampling budget or distorted declared grid");
        require(source.getInt("nativeWidth")==2052&&source.getInt("nativeHeight")==1028
            &&raster.getString("selection").equals("rational_cell_centers"),"Native coordinate mapping lost original extent");
        require(nativeResult.getJSONArray("regions").length()==2,"Changed raster geometry lost either component");
    }
    private static void abstentionAndRevocation(ControlAccessibilityService access)throws Exception {
        publish(layout(128,128,0,true),1700,10);
        JSONObject blank=ControlScreenContext.observe();JSONObject none=blank.getJSONObject("native_observation");
        require(blank.getBoolean("ok")&&!none.getBoolean("available")&&none.getJSONArray("regions").length()==0,
            "Uniform JPEG invented a confident scene");
        require(!none.getJSONObject("query").getBoolean("available")&&none.getJSONObject("query").isNull("text"),
            "Uniform JPEG invented an answer");
        publish(layout(128,128,0,false),2000,11);
        access.duringRead=()->CaptureService.posted=null;
        JSONObject revoked=ControlScreenContext.observe();
        require(!revoked.getBoolean("ok")&&!revoked.has("native_observation"),"After-compute grant revocation leaked native facts");
        access.duringRead=()->{};
        publish(layout(128,128,0,false),2300,12);
        access.duringRead=()->SystemClock.now+=2500;
        JSONObject expiredDuring=ControlScreenContext.observe();
        require(!expiredDuring.getBoolean("ok")&&!expiredDuring.has("native_observation"),"After-compute expiry leaked native facts");
        access.duringRead=()->{};
        publish(layout(128,128,0,false),5000,13);SystemClock.now=7500;
        int decoded=BitmapFactory.decodes;
        JSONObject expired=ControlScreenContext.observe();
        require(!expired.getBoolean("ok")&&!expired.has("native_observation")&&BitmapFactory.decodes==decoded,
            "Stale source entered pixel decode/native computation");
        CaptureService.posted=null;
        JSONObject absent=ControlScreenContext.observe();
        require(!absent.getBoolean("ok")&&!absent.has("native_observation"),"Missing grant returned retained native facts");
    }
    public static void main(String[] args)throws Exception {
        ImageIO.setUseCache(false);
        require(NativeControlKernel.available(),"Actual native shared library unavailable");
        JSONObject identity=NativeControlKernel.call(new JSONObject().put("operation","foundation.inspect"));
        ControlAccessibilityService access=ControlAccessibilityService.active=new ControlAccessibilityService();
        JSONObject label=new JSONObject().put("text","accessible-fixture-label")
            .put("bounds",new JSONArray().put(4).put(4).put(20).put(12));
        access.page=new JSONObject().put("root",new JSONObject().put("children",new JSONArray().put(label)));
        initialAndRepeat();changedAndReplaced();rationalSampling();abstentionAndRevocation(access);
        System.out.println(new JSONObject().put("schema","asterion.control.screen-native-perception-jni/1")
            .put("ok",true).put("checks",checks).put("actualProductionScreenContext",true).put("actualProductionJni",true)
            .put("nativeEngineDouble",false).put("androidFrameworkBoundaryDoubles",true).put("physicalCapture",false)
            .put("fixtures","host-authored generated JPEG layouts with separate synthetic accessibility label")
            .put("nativeBuild",new JSONObject().put("controlSourceRevision",identity.get("controlSourceRevision"))
                .put("sourceDirtyAtBuild",identity.get("sourceDirtyAtBuild")).put("host",identity.get("host")))
            .put("measurements",measurements).put("nativeOcrVerified",false).put("generalVisualUnderstanding",false)
            .put("androidBuilt",false).put("targetDeviceTested",false));
    }
}
