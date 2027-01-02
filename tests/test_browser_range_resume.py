"""Actual foreground byte-stream continuation under inert HTTP/body doubles."""
from pathlib import Path
import shutil
import subprocess
import tempfile
import unittest

ROOT=Path(__file__).resolve().parents[1]
SRC=ROOT/"android/app/src/main/java/com/asterion/control"

class BrowserRangeResumeTest(unittest.TestCase):
    def test_exact_continued_original_stream_and_rejection_paths(self):
        compiler,runtime=shutil.which("javac"),shutil.which("java")
        if not compiler or not runtime:
            self.skipTest("JDK required")
        with tempfile.TemporaryDirectory() as work:
            runner=Path(work)/"RangeProof.java"
            runner.write_text(r"""package com.asterion.control;
import java.io.*;
import java.util.*;
import java.security.*;
import java.util.function.BooleanSupplier;
class RangeProof{
    static final byte[] original="abcdefghij".getBytes(java.nio.charset.StandardCharsets.UTF_8);
    static final BrowserRangeResume.Validator identity=BrowserRangeResume.validator(original.length,"\"original-tag\"");
    static final BrowserRangeResume.Progress QUIET=(a,t,r,w)->{};
    static int checks;
    static void check(boolean value){if(!value)throw new AssertionError(checks);checks++;}
    static BrowserRangeResume.Segment piece(int start,int end,long declaredEnd,boolean broken,int[] closed){
        byte[] bytes=Arrays.copyOfRange(original,start,end);
        InputStream input=new InputStream(){
            int cursor=0;
            public int read(byte[] b,int at,int len)throws IOException{
                if(cursor==bytes.length){if(broken)throw new IOException("inert transport failure");return -1;}
                int n=Math.min(len,bytes.length-cursor);System.arraycopy(bytes,cursor,b,at,n);cursor+=n;return n;
            }
            public int read()throws IOException{throw new AssertionError("Unexpected single-byte read");}
        };
        return new BrowserRangeResume.Segment(input,declaredEnd,()->closed[0]++);
    }
    static void failure(Throwing action)throws Exception{try{action.run();throw new AssertionError("Invalid resume was accepted");}catch(BrowserRangeResume.Failure expected){checks++;}}
    interface Throwing{void run()throws Exception;}
    static MessageDigest hash()throws Exception{return MessageDigest.getInstance("SHA-256");}
    static void representationChecks()throws Exception{
        check(identity!=null&&BrowserRangeResume.validator(10,"W/\"weak\"")==null&&BrowserRangeResume.validator(-1,"\"x\"")==null&&BrowserRangeResume.validator(10,"\"bad\rvalue\"")==null);
        check(BrowserRangeResume.resumeEnd(206,"bytes 3-9/10",identity.strongEtag(),"identity","application/pdf",7,3,identity)==10);
        check(BrowserRangeResume.resumeEnd(206,"bytes 3-5/10",identity.strongEtag(),null,null,3,3,identity)==6);
        for(int status:new int[]{200,301,302,416})failure(()->BrowserRangeResume.resumeEnd(status,"bytes 3-9/10",identity.strongEtag(),null,null,7,3,identity));
        for(String range:new String[]{"bytes 2-9/10","bytes 3-10/10","bytes 3-9/11","bytes 3-9/*","bytes 3-2/10","bytes 3-9223372036854775808/10"})
            failure(()->BrowserRangeResume.resumeEnd(206,range,identity.strongEtag(),null,null,7,3,identity));
        for(String tag:new String[]{null,"\"other-tag\"","W/\"original-tag\""})
            failure(()->BrowserRangeResume.resumeEnd(206,"bytes 3-9/10",tag,null,null,7,3,identity));
        failure(()->BrowserRangeResume.resumeEnd(206,"bytes 3-9/10",identity.strongEtag(),"gzip",null,7,3,identity));
        failure(()->BrowserRangeResume.resumeEnd(206,"bytes 3-9/10",identity.strongEtag(),null,"multipart/byteranges; boundary=x",7,3,identity));
        failure(()->BrowserRangeResume.resumeEnd(206,"bytes 3-9/10",identity.strongEtag(),null,null,6,3,identity));
    }
    static void exactBytes()throws Exception{
        int[] closed={0};List<Long> offsets=new ArrayList<>();List<Long> waiting=new ArrayList<>();
        ByteArrayOutputStream saved=new ByteArrayOutputStream();MessageDigest digest=hash();
        long bytes=BrowserRangeResume.copy(piece(0,3,10,true,closed),10,10,identity,(offset,validator)->{
            offsets.add(offset);check(validator==identity);
            long end=BrowserRangeResume.resumeEnd(206,offset==3?"bytes 3-5/10":"bytes 6-9/10",validator.strongEtag(),null,null,offset==3?3:4,offset,validator);
            return piece((int)offset,(int)end,end,false,closed);
        },saved,digest,()->{},(actual,total,resumes,reopening)->{if(reopening)waiting.add(actual);},()->false);
        check(bytes==10&&Arrays.equals(saved.toByteArray(),original)&&Arrays.equals(digest.digest(),hash().digest(original)));
        check(offsets.equals(List.of(3L,6L))&&waiting.equals(offsets)&&closed[0]==3);
    }
    static void incompleteAndCancellation()throws Exception{
        int[] closed={0},dispatches={0};
        BrowserRangeResume.Open opener=(offset,v)->{dispatches[0]++;return piece((int)offset,(int)offset,10,true,closed);};
        failure(()->BrowserRangeResume.copy(piece(0,3,10,false,closed),10,10,null,opener,new ByteArrayOutputStream(),hash(),()->{},QUIET,()->false));
        check(dispatches[0]==0);
        failure(()->BrowserRangeResume.copy(piece(0,3,10,false,closed),10,10,identity,opener,new ByteArrayOutputStream(),hash(),()->{},QUIET,()->false));
        check(dispatches[0]==2);
        int prior=dispatches[0];ByteArrayOutputStream saved=new ByteArrayOutputStream();
        try{BrowserRangeResume.copy(piece(0,3,10,true,closed),10,10,identity,opener,saved,hash(),()->{if(saved.size()>0)throw new SecurityException("Route changed");},QUIET,()->false);throw new AssertionError("Changed route resumed");}
        catch(SecurityException expected){checks++;}
        check(dispatches[0]==prior);
        try{BrowserRangeResume.copy(piece(0,3,10,false,closed),10,10,identity,opener,new OutputStream(){public void write(int val)throws IOException{throw new IOException("Disk full");}},hash(),()->{},QUIET,()->false);throw new AssertionError("Destination failure ignored");}
        catch(IOException expected){checks++;}
        check(dispatches[0]==prior);
        try{BrowserRangeResume.copy(piece(0,3,10,false,closed),10,10,identity,opener,new ByteArrayOutputStream(),hash(),()->{},QUIET,()->true);throw new AssertionError("Cancelled save continued");}
        catch(java.util.concurrent.CancellationException expected){checks++;}
        check(dispatches[0]==prior);
        failure(()->BrowserRangeResume.copy(piece(0,3,10,true,closed),10,10,identity,(o,v)->piece(3,10,6,false,closed),new ByteArrayOutputStream(),hash(),()->{},QUIET,()->false));
    }
    public static void main(String[] args)throws Exception{
        representationChecks();exactBytes();incompleteAndCancellation();
        System.out.println(checks+" actual byte-continuation policy and original stream checks passed");
    }
}
""",encoding="utf-8")
            subprocess.run([compiler,"-d",work,str(SRC/"BrowserRangeResume.java"),str(runner)],check=True,timeout=30)
            subprocess.run([runtime,"-cp",work,"com.asterion.control.RangeProof"],check=True,timeout=20)

    def test_shipping_range_request_stays_inside_original_route_and_pending_file(self):
        source=(SRC/"BrowserOriginDownload.java").read_text()
        resume=source[source.index("private static BrowserRangeResume.Segment resume("):source.index("private static Saved stage(")]
        self.assertIn("network.openConnection(new URL(source),Proxy.NO_PROXY)",resume)
        self.assertIn('connection.setInstanceFollowRedirects(false)',resume)
        self.assertIn('connection.setRequestProperty("Range","bytes="+offset+"-")',resume)
        self.assertIn('connection.setRequestProperty("If-Range",identity.strongEtag())',resume)
        self.assertIn("CookieManager.getInstance().getCookie(source)",resume)
        self.assertIn("BrowserRangeResume.resumeEnd",resume)
        self.assertLess(source.index("BrowserRangeResume.copy"),source.index("readDestination(saved,bytes,cancelled)"))
        self.assertLess(source.index("readDestination(saved,bytes,cancelled)"),source.index("IS_PENDING,0"))
        self.assertIn("BrowserDownloadReceipts.dropStillPending(context,destination)",source)

if __name__=="__main__":unittest.main()
