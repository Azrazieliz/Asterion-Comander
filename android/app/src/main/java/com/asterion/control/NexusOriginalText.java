package com.asterion.control;

import java.io.InputStream;
import java.io.OutputStream;
import java.io.IOException;
import java.nio.ByteBuffer;
import java.nio.charset.CodingErrorAction;
import java.nio.charset.StandardCharsets;
import java.util.Arrays;

/** Transient inert text from an explicitly scoped related original.
 * The display bound is not a provider extent limit or an executable format. */
final class NexusOriginalText {
    static final int MAX_BYTES=128*1024;
    private NexusOriginalText(){}
    static boolean supports(String mime,long extent){
        return extent>0&&extent<=MAX_BYTES&&("text/plain".equals(mime)||
            "text/markdown".equals(mime)||"text/csv".equals(mime));
    }
    static String read(InputStream source,String mime,long extent,String digest,
                       NexusVerifiedStream.Gate gate,NexusVerifiedStream.Progress progress)throws Exception{
        if(!supports(mime,extent))throw new IOException("Original text preview unavailable for this format or extent");
        byte[] bytes=new byte[(int)extent];
        int[] at={0};
        try{
            OutputStream destination=new OutputStream(){
                @Override public void write(int value)throws IOException{
                    if(at[0]>=bytes.length)throw new IOException("Unexpected source extent");
                    bytes[at[0]++]=(byte)value;
                }
                @Override public void write(byte[] buffer,int offset,int count)throws IOException{
                    if(count<0||count>bytes.length-at[0])throw new IOException("Unexpected source extent");
                    System.arraycopy(buffer,offset,bytes,at[0],count);at[0]+=count;
                }
            };
            NexusVerifiedStream.copy(source,destination,extent,digest,gate,progress);
            String decoded=StandardCharsets.UTF_8.newDecoder()
                .onMalformedInput(CodingErrorAction.REPORT).onUnmappableCharacter(CodingErrorAction.REPORT)
                .decode(ByteBuffer.wrap(bytes)).toString();
            for(int i=0;i<decoded.length();i++){
                if((i&4095)==0)gate.check();
                char c=decoded.charAt(i);
                if(Character.isISOControl(c)&&c!='\t'&&c!='\r'&&c!='\n')
                    throw new IOException("Non-text control byte");
            }
            gate.check();return decoded;
        }finally{Arrays.fill(bytes,(byte)0);}
    }
}
