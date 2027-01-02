package com.asterion.control;

import java.io.IOException;
import java.io.InputStream;
import java.io.OutputStream;
import java.security.MessageDigest;
import java.util.concurrent.CancellationException;
import java.util.function.BooleanSupplier;
import java.util.regex.Pattern;

/** Actual stream continuation for one admitted in-flight GET. No route,
 * credentials, URI, network client or persistent partial state here. */
final class BrowserRangeResume {
    private static final Pattern RANGE=Pattern.compile("bytes ([0-9]+)-([0-9]+)/([0-9]+)");
    private static final int NO_PROGRESS_ATTEMPTS=2;
    private BrowserRangeResume(){}
    record Validator(long length,String strongEtag){}
    static final class Failure extends IOException{Failure(String reason){super(reason);}}
    interface Guard{void check()throws Exception;}
    interface Open{Segment open(long offset,Validator validator)throws Exception;}
    interface Progress{void bytes(long actual,long expected,int continuations,boolean reopening);}
    record Segment(InputStream stream,long endExclusive,Runnable disconnect) implements AutoCloseable{
        @Override public void close(){try{stream.close();}catch(IOException ignored){/* read/extent evidence decides completion */}finally{disconnect.run();}}
    }
    static Validator validator(long length,String tag){
        if(length<=0||tag==null||tag.length()<2||tag.charAt(0)!='"'||tag.charAt(tag.length()-1)!='"')return null;
        for(int i=1;i<tag.length()-1;i++){char ch=tag.charAt(i);if(ch<0x21||ch=='"'||ch==0x7f||ch>0xff)return null;}
        return new Validator(length,tag);
    }
    /** A 200 response, a weak/missing/changed validator, redirect, different
     * total or start, multipart encoding, or contradictory segment length
     * never becomes an append operation. */
    static long resumeEnd(int status,String range,String tag,String encoding,String type,long length,long offset,Validator original)throws Failure{
        if(status!=206||original==null||!original.strongEtag().equals(tag)||
            encoding!=null&&!"identity".equalsIgnoreCase(encoding)||
            type!=null&&type.toLowerCase(java.util.Locale.ROOT).startsWith("multipart/byteranges")||
            range==null)throw new Failure("The site could not resume the exact original file.");
        var match=RANGE.matcher(range);
        if(!match.matches())throw new Failure("The site returned an invalid byte range.");
        try{
            long start=Long.parseLong(match.group(1)),end=Long.parseLong(match.group(2)),total=Long.parseLong(match.group(3));
            if(start!=offset||start<0||end<start||end>=total||total!=original.length()||
                length>=0&&length!=end-start+1)throw new Failure("The resumed bytes do not match the original file extent.");
            return end+1;
        }catch(NumberFormatException invalid){throw new Failure("The site returned an invalid byte range.");}
    }
    private static void continuing(BooleanSupplier cancelled)throws Exception{
        if(cancelled.getAsBoolean()||Thread.currentThread().isInterrupted())throw new CancellationException();
    }
    /** Retain one output byte position and one running hash. Only transport
     * interruption/premature EOF can request a continuation; destination
     * write failures, changed route, invalid response or cancellation cannot. */
    static long copy(Segment first,long expected,long maximum,Validator original,Open reopen,
                     OutputStream out,MessageDigest digest,Guard guard,Progress progress,BooleanSupplier cancelled)throws Exception{
        long bytes=0;int continuations=0,stalled=0;
        Segment current=first;byte[] buffer=new byte[128*1024];
        while(true){
            long before=bytes,end=current.endExclusive();boolean broken=false;
            try(Segment segment=current){
                continuing(cancelled);guard.check();
                if(end>=0&&(end<before||expected>=0&&end>expected))throw new Failure("Invalid admitted download extent.");
                progress.bytes(bytes,expected,continuations,false);
                for(;;){
                    continuing(cancelled);
                    int n;try{n=segment.stream().read(buffer);}catch(IOException interrupted){broken=true;break;}
                    if(n==-1)break;
                    continuing(cancelled);guard.check();
                    if(n<=0||n>maximum-bytes||expected>=0&&n>expected-bytes||end>=0&&n>end-bytes)
                        throw new Failure("Downloaded bytes exceed the admitted extent.");
                    out.write(buffer,0,n);digest.update(buffer,0,n);bytes+=n;
                    progress.bytes(bytes,expected,continuations,false);
                }
            }
            continuing(cancelled);guard.check();
            if(!broken&&end<0)return bytes;
            if(!broken&&end==bytes&&expected==bytes)return bytes;
            if(original==null||bytes<=0||bytes>=expected||reopen==null)
                throw new Failure("Site ended before the complete file arrived; no verified continuation was available.");
            // A legal partial response can end before the total. If the
            // stream repeatedly fails without progress, stop rather than
            // repeatedly issuing the same request indefinitely.
            if(bytes==before){if(++stalled>=NO_PROGRESS_ATTEMPTS)throw new Failure("The site stopped making download progress.");}
            else stalled=0;
            progress.bytes(bytes,expected,++continuations,true);
            continuing(cancelled);guard.check();
            current=reopen.open(bytes,original);
        }
    }
}
