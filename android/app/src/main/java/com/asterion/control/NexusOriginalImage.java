package com.asterion.control;

import java.io.InputStream;
import java.io.OutputStream;
import java.io.IOException;
import java.util.Arrays;
import org.json.JSONArray;
import org.json.JSONObject;

/** Explicitly selected, related original only. PNG interpretation uses the
 * existing native codec, not a second Android decoder or an executable file. */
final class NexusOriginalImage {
    static final int MAX_BYTES=2*1024*1024;
    private NexusOriginalImage(){}
    static boolean supports(String mime,long extent){return "image/png".equals(mime)&&extent>0&&extent<=MAX_BYTES;}
    static NativeArtifactRaster read(InputStream input,long extent,String sha,String sourceId,
            NexusVerifiedStream.Gate gate,NexusVerifiedStream.Progress progress)throws Exception{
        if(!supports("image/png",extent))throw new IOException("Original PNG outside native codec file extent");
        Runtime rt=Runtime.getRuntime();long headroom=rt.maxMemory()-(rt.totalMemory()-rt.freeMemory());
        // Charge boxed JSON channels, both JNI string representations and
        // admitted output pixels. A failed grant never silently downsamples.
        if(headroom<extent*64L+NativeArtifactRaster.MAX_PIXELS*96L+(8L<<20))
            throw new IOException("Native PNG preview needs more current working memory");
        byte[] raw=new byte[(int)extent],rgba=null;
        JSONArray encoded=new JSONArray(),samples=null;
        int[] at={0};
        JSONObject request=null;
        try{
            NexusVerifiedStream.copy(input,new OutputStream(){
                @Override public void write(int value)throws IOException{
                    if(at[0]>=raw.length)throw new IOException("Original extent changed");raw[at[0]++]=(byte)value;
                }
                @Override public void write(byte[] buffer,int offset,int count)throws IOException{
                    if(count<0||count>raw.length-at[0])throw new IOException("Original extent changed");
                    System.arraycopy(buffer,offset,raw,at[0],count);at[0]+=count;
                }
            },extent,sha,gate,progress);
            for(int i=0;i<raw.length;i++){
                if((i&4095)==0)gate.check();encoded.put(raw[i]&255);
            }
            request=new JSONObject().put("schema","asterion.control.artifact-request/1").put("operation","artifact.png.decode")
                .put("sourceId",sourceId).put("expectedSha256",sha).put("png",encoded);
            gate.check();
            JSONObject result=NativeControlKernel.callArtifactHost(request);
            gate.check();
            JSONObject source=result.getJSONObject("source");
            if(!"asterion.control.png-result/1".equals(result.optString("schema"))||
                !"artifact.png.decode".equals(result.optString("operation"))||!"rgba8-straight".equals(result.optString("format"))||
                !Boolean.TRUE.equals(result.opt("complete"))||!sourceId.equals(source.optString("id"))||
                !sha.equals(source.optString("sha256"))||!"png".equals(source.optString("format"))||
                !"sha256-equal".equals(source.optString("integrity"))||!Boolean.FALSE.equals(source.opt("authorityGranted")))
                throw new SecurityException("Native PNG source mismatch");
            int width=exactInt(result.get("width")),height=exactInt(result.get("height"));
            int count=NativeArtifactRaster.pixelCount(width,height);
            samples=result.getJSONArray("rgba");
            if(samples.length()!=count*4)throw new SecurityException("Native PNG sample extent mismatch");
            rgba=new byte[count*4];
            for(int i=0;i<rgba.length;i++){
                if((i&4095)==0)gate.check();
                int value=exactInt(samples.get(i));if(value<0||value>255)throw new SecurityException("Native PNG sample outside RGBA8");
                rgba[i]=(byte)value;
            }
            NativeArtifactRaster raster=NativeArtifactRaster.verified(width,height,rgba,result.getString("rasterSha256"));
            try{gate.check();return raster;}catch(Exception invalid){raster.close();throw invalid;}
        }finally{
            Arrays.fill(raw,(byte)0);if(rgba!=null)Arrays.fill(rgba,(byte)0);
            if(request!=null)request.remove("png");for(int i=encoded.length()-1;i>=0;i--)encoded.remove(i);
            if(samples!=null)for(int i=samples.length()-1;i>=0;i--)samples.remove(i);
        }
    }
    private static int exactInt(Object value){
        if(!(value instanceof Integer)&&!(value instanceof Long))throw new SecurityException("Native PNG integer required");
        return Math.toIntExact(((Number)value).longValue());
    }
}
