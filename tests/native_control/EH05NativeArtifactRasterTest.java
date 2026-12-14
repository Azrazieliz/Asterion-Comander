package com.asterion.control;

import java.nio.ByteBuffer;
import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;
import java.util.Arrays;

public final class EH05NativeArtifactRasterTest{
    private static int checks;
    private interface Checked{void run()throws Exception;}
    private static void check(boolean ok,String message){checks++;if(!ok)throw new AssertionError(message);}
    private static void reject(Checked work)throws Exception{
        checks++;try{work.run();throw new AssertionError("Unexpected success");}
        catch(IllegalArgumentException|SecurityException|IllegalStateException expected){}
    }
    private static String pin(int w,int h,byte[] raw)throws Exception{
        MessageDigest md=MessageDigest.getInstance("SHA-256");
        md.update("asterion.control.rgba8/1\0".getBytes(StandardCharsets.US_ASCII));
        md.update(ByteBuffer.allocate(8).putInt(w).putInt(h).array());md.update(raw);
        StringBuilder out=new StringBuilder();for(byte b:md.digest())out.append(String.format("%02x",b&255));return out.toString();
    }
    public static void main(String[] args)throws Exception{
        byte[] rgba={(byte)0x12,(byte)0x34,(byte)0x56,(byte)0xff,(byte)0x80,(byte)0xfe,1,0x10,
            1,2,3,0,9,10,11,12};
        String digest=pin(2,2,rgba);
        try(NativeArtifactRaster raster=NativeArtifactRaster.verified(2,2,rgba,digest)){
            check(raster.width()==2&&raster.height()==2&&raster.digest().equals(digest),"dimensions and digest");
            int[] argb=raster.copyArgb();
            check(Arrays.equals(argb,new int[]{0xff123456,0x1080fe01,0x00010203,0x0c090a0b}),"exact straight samples");
            argb[0]=0;check(raster.copyArgb()[0]==0xff123456,"caller cannot mutate verified buffer");
            reject(()->NativeArtifactRaster.verified(1,4,rgba,digest));
            rgba[7]++;
            reject(()->NativeArtifactRaster.verified(2,2,rgba,digest));rgba[7]--;
            reject(()->NativeArtifactRaster.verified(2,2,Arrays.copyOf(rgba,15),digest));
            reject(()->NativeArtifactRaster.verified(2,2,rgba,"a".repeat(63)));
            reject(()->NativeArtifactRaster.verified(4096,4096,rgba,digest));
            reject(()->NativeArtifactRaster.verified(Integer.MAX_VALUE,2,rgba,digest));
            raster.close();reject(raster::copyArgb);
        }
        byte[] large=new byte[512*512*4];new java.util.Random(405).nextBytes(large);
        try(NativeArtifactRaster raster=NativeArtifactRaster.verified(512,512,large,pin(512,512,large))){
            int[] copy=raster.copyArgb();
            check(copy.length==262144,"admitted native codec extent");
            for(int i=0;i<copy.length;i++){
                int p=i*4;
                check((copy[i]>>>24)==(large[p+3]&255)&&((copy[i]>>>16)&255)==(large[p]&255)
                    &&((copy[i]>>>8)&255)==(large[p+1]&255)&&(copy[i]&255)==(large[p+2]&255),"exact sample conversion");
            }
        }
        System.out.println("EH05NativeArtifactRasterTest: "+checks+" checks passed");
    }
}
