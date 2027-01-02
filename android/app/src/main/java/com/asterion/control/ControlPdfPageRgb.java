package com.asterion.control;

import java.io.ByteArrayOutputStream;
import java.nio.ByteBuffer;
import java.security.MessageDigest;
import java.util.Arrays;
import java.util.Base64;
import java.util.zip.DeflaterOutputStream;
import java.util.zip.Inflater;

/** The same actual rendered PDF page's RGB and derived luminance samples.
 * No inferred color, no independent re-render, no encoded source retention. */
final class ControlPdfPageRgb {
    private ControlPdfPageRgb(){}
    static String sha(byte[] bytes)throws Exception{return hex(MessageDigest.getInstance("SHA-256").digest(bytes));}
    static String shaped(byte[] rgb,int w,int h)throws Exception{
        extent(rgb,w,h);MessageDigest digest=MessageDigest.getInstance("SHA-256");
        digest.update(ByteBuffer.allocate(8).putInt(w).putInt(h).array());return hex(digest.digest(rgb));
    }
    static String hex(byte[] b){final char[] alphabet="0123456789abcdef".toCharArray(),out=new char[b.length*2];for(int i=0;i<b.length;i++){int v=b[i]&255;out[i*2]=alphabet[v>>>4];out[i*2+1]=alphabet[v&15];}String value=new String(out);Arrays.fill(out,'\0');return value;}
    private static void extent(byte[] rgb,int w,int h){if(w<1||h<1||w>2048||h>2048||rgb.length!=(long)w*h*3)throw new SecurityException("Original PDF RGB extent");}
    static void composite(int argb,byte[] rgb,int offset){
        int a=argb>>>24;
        rgb[offset]=(byte)((a*((argb>>>16)&255)+255*(255-a)+127)/255);
        rgb[offset+1]=(byte)((a*((argb>>>8)&255)+255*(255-a)+127)/255);
        rgb[offset+2]=(byte)((a*(argb&255)+255*(255-a)+127)/255);
    }
    static byte[] gray(byte[] rgb,int w,int h){extent(rgb,w,h);byte[] gray=new byte[w*h];for(int i=0;i<gray.length;i++)gray[i]=(byte)(((rgb[i*3]&255)*54+(rgb[i*3+1]&255)*183+(rgb[i*3+2]&255)*19+128)/256);return gray;}
    static String pack(byte[] rgb,int w,int h)throws Exception{
        extent(rgb,w,h);ByteArrayOutputStream bytes=new ByteArrayOutputStream();
        try(DeflaterOutputStream zip=new DeflaterOutputStream(bytes)){zip.write(rgb);}
        return Base64.getEncoder().encodeToString(bytes.toByteArray());
    }
    static byte[] unpack(String packed,String expected,int w,int h)throws Exception{
        if(w<1||h<1||w>2048||h>2048||packed==null||expected==null||!expected.matches("[a-f0-9]{64}")||packed.length()>(long)w*h*5+1024)throw new SecurityException("Original PDF RGB extent");
        byte[] compressed=Base64.getDecoder().decode(packed),rgb=new byte[Math.multiplyExact(Math.multiplyExact(w,h),3)];Inflater inflater=new Inflater();boolean valid=false;
        try{inflater.setInput(compressed);int at=0;while(at<rgb.length){int n=inflater.inflate(rgb,at,rgb.length-at);if(n<=0)throw new SecurityException("Original PDF RGB compressed extent");at+=n;}
            // Consume the deflate trailer, but reject even one extra raw byte,
            // a second compressed stream or unconsumed encoded payload.
            byte[] extra=new byte[1];if(inflater.inflate(extra)!=0||!inflater.finished()||inflater.getRemaining()!=0||!expected.equals(sha(rgb)))throw new SecurityException("Original PDF RGB identity");
            valid=true;return rgb;
        }finally{inflater.end();Arrays.fill(compressed,(byte)0);if(!valid)Arrays.fill(rgb,(byte)0);}
    }
}
