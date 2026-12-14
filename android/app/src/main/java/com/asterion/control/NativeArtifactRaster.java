package com.asterion.control;

import java.nio.ByteBuffer;
import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;
import java.util.Arrays;

/** The native PNG codec's straight RGBA result, checked independently before
 * an Android display conversion. No signature, permission or color-managed
 * appearance is inferred from digest equality. */
final class NativeArtifactRaster implements AutoCloseable {
    static final int MAX_PIXELS=262_144,MAX_DIMENSION=4096;
    private final int width,height;
    private final String digest;
    private int[] argb;
    private NativeArtifactRaster(int width,int height,String digest,int[] argb){
        this.width=width;this.height=height;this.digest=digest;this.argb=argb;
    }
    static int pixelCount(int width,int height){
        long pixels=(long)width*height;
        if(width<1||height<1||width>MAX_DIMENSION||height>MAX_DIMENSION||pixels>MAX_PIXELS)
            throw new IllegalArgumentException("Invalid admitted PNG raster extent");
        return (int)pixels;
    }
    static NativeArtifactRaster verified(int width,int height,byte[] rgba,String expected)throws Exception{
        int count=pixelCount(width,height);
        if(rgba==null||rgba.length!=count*4||expected==null||!expected.matches("[0-9a-f]{64}"))
            throw new IllegalArgumentException("Exact RGBA samples and digest required");
        MessageDigest hash=MessageDigest.getInstance("SHA-256");
        hash.update("asterion.control.rgba8/1\0".getBytes(StandardCharsets.US_ASCII));
        hash.update(ByteBuffer.allocate(8).putInt(width).putInt(height).array());
        hash.update(rgba);
        byte[] digest=hash.digest();StringBuilder encoded=new StringBuilder(64);
        for(byte value:digest)encoded.append("0123456789abcdef".charAt((value&255)>>>4)).append("0123456789abcdef".charAt(value&15));
        String actual=encoded.toString();
        if(!MessageDigest.isEqual(actual.getBytes(StandardCharsets.US_ASCII),expected.getBytes(StandardCharsets.US_ASCII)))
            throw new SecurityException("Native PNG raster digest mismatch");
        int[] pixels=new int[count];
        for(int i=0;i<count;i++){
            int p=i*4;
            pixels[i]=((rgba[p+3]&255)<<24)|((rgba[p]&255)<<16)|((rgba[p+1]&255)<<8)|(rgba[p+2]&255);
        }
        return new NativeArtifactRaster(width,height,actual,pixels);
    }
    int width(){return width;}
    int height(){return height;}
    String digest(){return digest;}
    synchronized int[] copyArgb(){if(argb==null)throw new IllegalStateException("PNG raster retired");return argb.clone();}
    @Override public synchronized void close(){if(argb!=null){Arrays.fill(argb,0);argb=null;}}
}
