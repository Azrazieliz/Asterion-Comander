package com.asterion.control;

import android.graphics.Bitmap;
import android.graphics.BitmapFactory;
import org.json.JSONArray;
import org.json.JSONObject;
import java.security.MessageDigest;

/** Measured pixels and accessible controls, with no fabricated visual semantics or OCR. */
final class ControlScreenContext {
    private static String lastDigest="";private static long lastGeneration=-1,lastCapture=-1;private static double[] lastLuminance;
    private ControlScreenContext(){}
    static synchronized JSONObject observe()throws Exception{
        JSONObject result=new JSONObject().put("observed_at_ms",System.currentTimeMillis()).put("semantic_understanding",false)
            .put("translation_available",false).put("recording",false).put("public_upload",false);
        ControlAccessibilityService access=ControlAccessibilityService.active;
        JSONObject hierarchy=access==null?new JSONObject().put("available",false):access.dump();
        result.put("accessibility",hierarchy).put("accessible_text_is_pixel_ocr",false);
        JSONArray text=new JSONArray();JSONObject root=hierarchy.optJSONObject("root");if(root!=null)collectText(root,text);result.put("text_regions",text);
        CaptureService.Frame frame=CaptureService.currentFrame(2500L);
        if(frame==null)return result.put("pixels",new JSONObject().put("available",false).put("reason","no_fresh_authorized_capture"));
        StringBuilder hex=new StringBuilder();for(byte b:MessageDigest.getInstance("SHA-256").digest(frame.jpeg))hex.append(String.format(java.util.Locale.ROOT,"%02x",b&255));String current=hex.toString();
        if(frame.generation==lastGeneration&&frame.capturedElapsedMs==lastCapture)return result.put("pixels",new JSONObject().put("available",true)
            .put("same_observation",true).put("sha256",current).put("captured_at_ms",frame.capturedAtMs));
        BitmapFactory.Options options=new BitmapFactory.Options();options.inJustDecodeBounds=true;BitmapFactory.decodeByteArray(frame.jpeg,0,frame.jpeg.length,options);
        if(options.outWidth<1||options.outHeight<1||(long)options.outWidth*options.outHeight>64000000L)throw new IllegalStateException("invalid_screen_extent");
        options.inJustDecodeBounds=false;
        while((long)(options.outWidth/Math.max(1,options.inSampleSize))*(options.outHeight/Math.max(1,options.inSampleSize))>262144)options.inSampleSize=options.inSampleSize<1?2:options.inSampleSize*2;
        Bitmap pixels=BitmapFactory.decodeByteArray(frame.jpeg,0,frame.jpeg.length,options);if(pixels==null)throw new IllegalStateException("screen_decode_failed");
        double[] luminance=new double[64];int[] counts=new int[64];long r=0,g=0,b=0;int width=pixels.getWidth(),height=pixels.getHeight();int[] row=new int[width];
        try{for(int y=0;y<height;y++){pixels.getPixels(row,0,width,0,y,width,1);for(int x=0;x<width;x++){
            int color=row[x],red=(color>>16)&255,green=(color>>8)&255,blue=color&255;r+=red;g+=green;b+=blue;
            int cell=Math.min(7,y*8/height)*8+Math.min(7,x*8/width);luminance[cell]+=(.2126*red+.7152*green+.0722*blue)/255;counts[cell]++;}}
        }finally{pixels.recycle();java.util.Arrays.fill(row,0);}
        for(int i=0;i<64;i++)luminance[i]/=Math.max(1,counts[i]);boolean comparable=lastLuminance!=null&&lastGeneration==frame.generation;JSONArray changed=new JSONArray();
        if(comparable)for(int i=0;i<64;i++){double change=Math.abs(luminance[i]-lastLuminance[i]);if(change>.08)changed.put(new JSONObject().put("column",i%8).put("row",i/8).put("absolute_luminance_change",change));}
        if(!CaptureService.currentCaptureGeneration(frame))throw new SecurityException("screen_capture_revoked_during_observation");
        JSONObject measured=new JSONObject().put("available",true).put("sha256",current).put("captured_at_ms",frame.capturedAtMs).put("generation",frame.generation)
            .put("frame_width",frame.width).put("frame_height",frame.height).put("sample_width",width).put("sample_height",height)
            .put("mean_rgb",new JSONArray().put((double)r/(width*height)).put((double)g/(width*height)).put((double)b/(width*height)))
            .put("temporal_comparison_available",comparable).put("changed_regions",changed).put("identical_encoded_bytes",comparable&&current.equals(lastDigest));
        lastGeneration=frame.generation;lastCapture=frame.capturedElapsedMs;lastDigest=current;lastLuminance=luminance;return result.put("pixels",measured);
    }
    private static void collectText(JSONObject node,JSONArray out)throws Exception{
        if(!node.optBoolean("password",false)&&(!node.optString("text").isEmpty()||!node.optString("description").isEmpty()))out.put(new JSONObject()
            .put("text",node.optString("text")).put("description",node.optString("description")).put("bounds",node.optJSONArray("bounds"))
            .put("clickable",node.optBoolean("clickable")).put("id",node.optString("id")));
        JSONArray children=node.optJSONArray("children");if(children!=null)for(int i=0;i<children.length();i++){JSONObject child=children.optJSONObject(i);if(child!=null)collectText(child,out);}
    }
}
