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
    static JSONObject compare(byte[] first,byte[] second,int width,int height,BooleanSupplier cancelled)throws Exception{
        Sample a=null,b=null;try{a=sample(first,width,height,cancelled);b=sample(second,width,height,cancelled);stop(cancelled);
            JSONArray frames=new JSONArray();for(Sample s:new Sample[]{a,b}){JSONArray bytes=new JSONArray();for(byte pixel:s.rgb)bytes.put(pixel&255);frames.put(new JSONObject().put("width",s.width).put("height",s.height).put("rgb",bytes));}
            JSONObject result=NativeControlKernel.call(new JSONObject().put("operation","cognition.vision.temporal.compare").put("frames",frames).put("grant",new JSONObject().put("memoryBytes",192L<<20).put("patchSearchRadius",12).put("patchComparisons",800000)));
            stop(cancelled);JSONArray hashes=result.optJSONArray("sourceFrameHashes");
            if(!"asterion.control.original-temporal-visual-evidence/1".equals(result.opt("schema"))||hashes==null||hashes.length()!=2||!a.hash.equals(hashes.optString(0))||!b.hash.equals(hashes.optString(1))||!Boolean.FALSE.equals(result.opt("externalEffectsAuthorized"))||!Boolean.FALSE.equals(result.opt("semanticWorldEventEstablished")))throw new SecurityException("temporal_source_identity_or_scope");
            return result.put("comparedConsentBoundPreviews",true).put("originalPreviewExtent",new JSONArray().put(width).put(height)).put("sampledPreviewExtent",new JSONArray().put(a.width).put(a.height));
        }finally{if(a!=null)Arrays.fill(a.rgb,(byte)0);if(b!=null)Arrays.fill(b.rgb,(byte)0);}
    }
}
