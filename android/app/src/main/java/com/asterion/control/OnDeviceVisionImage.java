package com.asterion.control;

import android.content.Context;
import android.graphics.Bitmap;
import android.graphics.ImageDecoder;
import android.net.Uri;
import java.io.InputStream;
import java.nio.ByteBuffer;
import java.security.MessageDigest;
import java.util.Arrays;

final class OnDeviceVisionImage implements AutoCloseable {
    final int width,height,originalWidth,originalHeight;
    final byte[] rgb;
    final String sha256,encodedSha256;
    private OnDeviceVisionImage(int w,int h,int originalWidth,int originalHeight,byte[] rgb,String encodedSha256)throws Exception{
        this.encodedSha256=encodedSha256;
        this.originalWidth=originalWidth;this.originalHeight=originalHeight;
        this.width=w;this.height=h;this.rgb=rgb;
        MessageDigest hash=MessageDigest.getInstance("SHA-256");
        hash.update(ByteBuffer.allocate(8).putInt(w).putInt(h).array());
        StringBuilder hex=new StringBuilder(64);
        for(byte v:hash.digest(rgb))hex.append(String.format(java.util.Locale.ROOT,"%02x",v&255));
        sha256=hex.toString();
    }
    static OnDeviceVisionImage read(Context c,Uri uri,int maxSide,InferenceGate.Request request)throws Exception{return read(c,uri,maxSide,request::isCancelled);}
    static OnDeviceVisionImage read(Context c,Uri uri,int maxSide,java.util.function.BooleanSupplier cancelled)throws Exception{
        if(uri==null||!"content".equals(uri.getScheme()))throw new SecurityException("document_provider_required");
        if(cancelled.getAsBoolean())throw new InterruptedException("user_cancelled");
        // A provider can return an unknown length or a short read. Keep
        // the compressed bytes bounded and wipe each replaced buffer too.
        final int limit=32<<20;
        byte[] source=new byte[65536];
        try{
            int used=0;
            try(InputStream input=c.getContentResolver().openInputStream(uri)){
                if(input==null)throw new java.io.IOException("no_image_stream");
                while(true){
                    if(cancelled.getAsBoolean())throw new InterruptedException("user_cancelled");
                    if(used==source.length){
                        if(used==limit){
                            if(input.read()!=-1)throw new IllegalArgumentException("image_input_budget");
                            break;
                        }
                        byte[] larger=Arrays.copyOf(source,used*2);
                        Arrays.fill(source,(byte)0);source=larger;
                    }
                    int read=input.read(source,used,source.length-used);
                    if(read<0)break;
                    if(read==0)throw new java.io.IOException("image_stream_stalled");
                    used+=read;
                }
            }
            if(used==0)throw new IllegalArgumentException("image_input_budget");
            return decodeOriginal(source,used,maxSide,cancelled);
        }finally{Arrays.fill(source,(byte)0);}
    }
    /** Already owner-selected exact embedded image part; no URI, file or
     * additional access. Same decoder and pixel identity as ordinary image. */
    static OnDeviceVisionImage decodeEmbedded(byte[] original,int maxSide,java.util.function.BooleanSupplier cancelled)throws Exception{
        if(original==null||original.length==0||original.length>32<<20)throw new IllegalArgumentException("image_input_budget");return decodeOriginal(original,original.length,maxSide,cancelled);
    }
    private static OnDeviceVisionImage decodeOriginal(byte[] source,int used,int maxSide,java.util.function.BooleanSupplier cancelled)throws Exception{
        Bitmap bitmap=null;try{
            MessageDigest encoded=MessageDigest.getInstance("SHA-256");encoded.update(source,0,used);StringBuilder encodedPin=new StringBuilder(64);for(byte b:encoded.digest())encodedPin.append(String.format(java.util.Locale.ROOT,"%02x",b&255));
            int[] original=new int[2];
            if(cancelled.getAsBoolean())throw new InterruptedException("user_cancelled");
            bitmap=ImageDecoder.decodeBitmap(ImageDecoder.createSource(ByteBuffer.wrap(source,0,used).slice()),(decoder,info,src)->{
                int w=info.getSize().getWidth(),h=info.getSize().getHeight();
                if(w<1||h<1||(long)w*h>64000000L)throw new IllegalArgumentException("image_dimension_budget");
                if(info.isAnimated())throw new IllegalArgumentException("animated_image_requires_frame_selection");
                original[0]=w;original[1]=h;
                double scale=Math.min(1.0,(double)maxSide/Math.max(w,h));
                decoder.setTargetSize(Math.max(1,(int)Math.round(w*scale)),Math.max(1,(int)Math.round(h*scale)));
                decoder.setAllocator(ImageDecoder.ALLOCATOR_SOFTWARE);
                decoder.setTargetColorSpace(android.graphics.ColorSpace.get(android.graphics.ColorSpace.Named.SRGB));
                decoder.setOnPartialImageListener(error->false);
            });
            int w=bitmap.getWidth(),h=bitmap.getHeight();
            if(w<1||h<1||w>maxSide||h>maxSide)throw new IllegalStateException("decoded_image_budget");
            int[] row=new int[w];byte[] rgb=new byte[w*h*3];boolean complete=false;
            try{
                for(int y=0;y<h;y++){
                    if(cancelled.getAsBoolean())throw new InterruptedException("user_cancelled");
                    bitmap.getPixels(row,0,w,0,y,w,1);
                    for(int x=0;x<w;x++){
                        int p=row[x],a=p>>>24,at=(y*w+x)*3;
                        rgb[at]=(byte)((((p>>>16)&255)*a+255*(255-a)+127)/255);
                        rgb[at+1]=(byte)((((p>>>8)&255)*a+255*(255-a)+127)/255);
                        rgb[at+2]=(byte)(((p&255)*a+255*(255-a)+127)/255);
                    }
                }
                OnDeviceVisionImage image=new OnDeviceVisionImage(w,h,original[0],original[1],rgb,encodedPin.toString());complete=true;return image;
            }finally{Arrays.fill(row,0);if(!complete)Arrays.fill(rgb,(byte)0);}
        }finally{if(bitmap!=null)bitmap.recycle();}
    }
    @Override public void close(){Arrays.fill(rgb,(byte)0);}
}
