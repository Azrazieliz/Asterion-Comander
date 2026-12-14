package com.asterion.control;
import java.io.EOFException;
import java.io.IOException;
import java.io.InputStream;
import java.io.OutputStream;
import java.security.MessageDigest;
import java.util.Arrays;

/** Actual byte verification for the scoped Nexus read and create paths.
 * Byte identity is not native signature qualification or permission. */
final class NexusVerifiedStream {
    static final int BUFFER=64*1024;
    interface Gate {void check()throws Exception;}
    interface Progress {void bytes(long complete,long total);}
    private NexusVerifiedStream(){}
    static long verify(InputStream input,long extent,String expected,Gate gate,Progress progress)throws Exception{
        return copy(input,null,extent,expected,gate,progress);
    }
    /** The destination is provisional. The caller must not expose it unless
     * this returns successfully and the source authority is still current. */
    static long copy(InputStream input,OutputStream provisional,long extent,String expected,Gate gate,Progress progress)throws Exception{
        if(extent<=0||expected==null||!expected.matches("[0-9a-f]{64}"))
            throw new IllegalArgumentException("Invalid verified stream pin");
        MessageDigest digest=MessageDigest.getInstance("SHA-256");
        byte[] block=new byte[BUFFER];long read=0;
        try{
            while(read<extent){
                gate.check();
                int count=input.read(block,0,(int)Math.min(block.length,extent-read));
                gate.check();
                if(count<0)throw new EOFException("Nexus source ended early");
                if(count==0)throw new IOException("Nexus source made no progress");
                digest.update(block,0,count);
                if(provisional!=null)provisional.write(block,0,count);
                gate.check();read+=count;
                Arrays.fill(block,0,count,(byte)0);
                if(progress!=null)progress.bytes(read,extent);
            }
            gate.check();if(input.read()!=-1)throw new IOException("Nexus source grew");gate.check();
            byte[] wanted=new byte[32];
            for(int i=0;i<wanted.length;i++)wanted[i]=(byte)Integer.parseInt(expected.substring(i*2,i*2+2),16);
            if(!MessageDigest.isEqual(digest.digest(),wanted))throw new SecurityException("Nexus source digest changed");
            gate.check();return read;
        }finally{Arrays.fill(block,(byte)0);}
    }
}
