package com.asterion.control;

import java.io.IOException;
import java.nio.ByteBuffer;
import java.nio.CharBuffer;
import java.nio.charset.CoderResult;
import java.nio.charset.CodingErrorAction;
import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;
import java.util.function.BooleanSupplier;

/** Exact strict UTF-8 over one immutable owner-selected draft. Both metadata
 * inspection and later transfer use bounded scratch bytes, not a second full
 * encoded or Base64 copy. No file, clipboard or remote operation here. */
final class DesktopUtf8Draft {
  static final int CHUNK_BYTES=64*1024;
  record Extent(long bytes,String sha256,long characters,boolean containsNul){}
  interface Chunk {void accept(byte[] bytes,int count)throws Exception;}
  private DesktopUtf8Draft(){}
  private static void require(BooleanSupplier current)throws IOException{
    if(!current.getAsBoolean()||Thread.currentThread().isInterrupted())throw new IOException("Original text preparation ended");
  }
  static void stream(String value,BooleanSupplier current,Chunk output)throws Exception{
    if(value==null)throw new IllegalArgumentException("Original text required");
    require(current);
    var encoder=StandardCharsets.UTF_8.newEncoder().onMalformedInput(CodingErrorAction.REPORT)
      .onUnmappableCharacter(CodingErrorAction.REPORT);
    CharBuffer input=CharBuffer.wrap(value);
    int size=(int)Math.min(CHUNK_BYTES,Math.max(256,(long)value.length()*3));
    ByteBuffer scratch=ByteBuffer.allocate(size);
    for(;;){
      require(current);
      CoderResult result=encoder.encode(input,scratch,true);
      if(result.isError())result.throwException();
      if(scratch.position()>0){require(current);output.accept(scratch.array(),scratch.position());scratch.clear();}
      if(result.isUnderflow())break;
    }
    for(;;){
      require(current);
      CoderResult result=encoder.flush(scratch);
      if(result.isError())result.throwException();
      if(scratch.position()>0){require(current);output.accept(scratch.array(),scratch.position());scratch.clear();}
      if(result.isUnderflow())break;
    }
    require(current);
  }
  static Extent inspect(String value,BooleanSupplier current)throws Exception{
    MessageDigest digest=MessageDigest.getInstance("SHA-256");
    long[] counts={0,0};boolean[] nul={false};
    stream(value,current,(chunk,size)->{
      digest.update(chunk,0,size);counts[0]=Math.addExact(counts[0],size);
      for(int i=0;i<size;i++){
        int b=chunk[i]&255;
        if((b&0xc0)!=0x80)counts[1]++;
        if(b==0)nul[0]=true;
      }
    });
    StringBuilder sha=new StringBuilder(64);
    for(byte b:digest.digest()){sha.append(Character.forDigit((b&255)>>>4,16));sha.append(Character.forDigit(b&15,16));}
    return new Extent(counts[0],sha.toString(),counts[1],nul[0]);
  }
}
