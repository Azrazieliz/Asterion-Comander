package com.asterion.control;
public final class PhoneDisplayPolicyTest{
  public static void main(String[] args){
    if(!java.util.Arrays.equals(PhoneDisplayPolicy.previewSize(1440,3200),new int[]{900,2000})||
       !java.util.Arrays.equals(PhoneDisplayPolicy.previewSize(1200,4000),new int[]{614,2048})||
       !java.util.Arrays.equals(PhoneDisplayPolicy.previewSize(800,600),new int[]{800,600}))
      throw new AssertionError("bounded previews preserve aspect without upscaling native captures");
    byte[] demand={'f','r','a','m','e'};
    if(!PhoneDisplayPolicy.frameDemand(1,demand)||PhoneDisplayPolicy.frameDemand(2,demand)||
       PhoneDisplayPolicy.frameDemand(1,new byte[]{'f'}))throw new AssertionError("literal pull only");
    if(!PhoneDisplayPolicy.admit(12,101,100,900,1950,90000)||
       PhoneDisplayPolicy.admit(2500,102,100,900,1950,90000)||
       PhoneDisplayPolicy.admit(-1,103,100,900,1950,90000)||
       PhoneDisplayPolicy.admit(12,100,100,900,1950,90000)||
       PhoneDisplayPolicy.admit(12,101,100,900,2500,90000)||
       PhoneDisplayPolicy.admit(12,101,100,2048,2048,90000)||
       PhoneDisplayPolicy.admit(12,101,100,900,1950,2*1024*1024+1))
      throw new AssertionError("fresh bounded monotonic display data");
    System.out.println("PhoneDisplayPolicy: demand, age, sequence, raster and byte bounds passed");
  }
}
