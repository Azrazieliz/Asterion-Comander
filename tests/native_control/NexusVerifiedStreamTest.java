package com.asterion.control;
import java.io.*;
import java.security.MessageDigest;
import java.util.concurrent.CancellationException;

public final class NexusVerifiedStreamTest{
    static int checks;
    static void check(boolean value){checks++;if(!value)throw new AssertionError();}
    interface Run{void run()throws Exception;}
    static void fails(Class<? extends Throwable> kind,Run run)throws Exception{
        checks++;try{run.run();throw new AssertionError("Expected "+kind);}
        catch(Exception actual){if(!kind.isInstance(actual))throw actual;}
    }
    static String hex(byte[] data)throws Exception{
        StringBuilder out=new StringBuilder();for(byte b:MessageDigest.getInstance("SHA-256").digest(data))out.append(String.format("%02x",b&255));return out.toString();
    }
    public static void main(String[] args)throws Exception{
        byte[] data=new byte[3*1024*1024+31];new java.util.Random(90).nextBytes(data);String digest=hex(data);
        long[] observed={0};int[] calls={0};
        check(NexusVerifiedStream.verify(new ByteArrayInputStream(data),data.length,digest,()->calls[0]++,(done,total)->{check(done>observed[0]&&total==data.length);observed[0]=done;})==data.length);
        check(observed[0]==data.length);check(calls[0]>data.length/NexusVerifiedStream.BUFFER);
        fails(EOFException.class,()->NexusVerifiedStream.verify(new ByteArrayInputStream(data),data.length+1,digest,()->{},null));
        fails(IOException.class,()->NexusVerifiedStream.verify(new ByteArrayInputStream(data),data.length-1,digest,()->{},null));
        fails(SecurityException.class,()->NexusVerifiedStream.verify(new ByteArrayInputStream(data),data.length,"0".repeat(64),()->{},null));
        int[] gate={0};fails(CancellationException.class,()->NexusVerifiedStream.verify(new ByteArrayInputStream(data),data.length,digest,()->{if(++gate[0]>6)throw new CancellationException();},null));
        fails(IOException.class,()->NexusVerifiedStream.verify(new InputStream(){public int read(){return 0;}public int read(byte[] b,int off,int len){return 0;}},data.length,digest,()->{},null));
        System.out.println("Nexus verified byte stream checks: "+checks);
    }
}
