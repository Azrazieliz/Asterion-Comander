package com.asterion.control;

/** Admission for the display-only, owner-pulled phone relay. */
final class PhoneDisplayPolicy {
  private PhoneDisplayPolicy(){}
  static int[] previewSize(int width,int height){
    if(width<1||height<1)throw new IllegalArgumentException("Invalid capture geometry");
    double scale=Math.min(1.0,Math.min(900.0/width,2048.0/height));
    return new int[]{Math.max(1,Math.min(900,(int)Math.round(width*scale))),
                     Math.max(1,Math.min(2048,(int)Math.round(height*scale)))};
  }
  static boolean frameDemand(int opcode,byte[] payload){
    return opcode==1&&java.util.Arrays.equals(payload,new byte[]{'f','r','a','m','e'});
  }
  static boolean admit(long age,long captured,long lastSent,int width,int height,int bytes){
    return age>=0&&age<2500L&&captured>=0&&captured>lastSent&&width>0&&height>0&&
        width<=2048&&height<=2048&&(long)width*height<=2_073_600L&&bytes>=4&&bytes<=2*1024*1024;
  }
}
