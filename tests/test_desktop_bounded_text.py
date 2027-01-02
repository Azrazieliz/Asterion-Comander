"""Actual strict phone UTF-8 streaming under small heap, no remote effects."""
import pathlib
import shutil
import subprocess
import tempfile
import unittest

SRC=pathlib.Path(__file__).resolve().parents[1]/"android/app/src/main/java/com/asterion/control"

class DesktopBoundedText(unittest.TestCase):
    @unittest.skipUnless(shutil.which("javac") and shutil.which("java"),"JVM required")
    def test_exact_unicode_large_draft_and_cancellation(self):
        with tempfile.TemporaryDirectory() as d:
            root=pathlib.Path(d);harness=root/"BoundedDraftCheck.java"
            harness.write_text(r'''
package com.asterion.control;
import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;
import java.io.IOException;
import java.util.concurrent.atomic.AtomicInteger;
public class BoundedDraftCheck {
  static void check(boolean yes,String why){if(!yes)throw new AssertionError(why);}
  static String hex(byte[] bytes){return java.util.HexFormat.of().formatHex(bytes);}
  public static void main(String[] args)throws Exception{
    // At -Xmx32m this 8M-UTF16-unit draft fits as a single immutable
    // String. Another full encoded buffer plus byte[] is not required.
    String pattern="!§é漢📁\r\n";int repeats=1_000_000;
    String large=pattern.repeat(repeats);
    byte[] unit=pattern.getBytes(StandardCharsets.UTF_8);
    MessageDigest expected=MessageDigest.getInstance("SHA-256");
    for(int i=0;i<repeats;i++)expected.update(unit);
    var extent=DesktopUtf8Draft.inspect(large,()->true);
    check(extent.bytes()==(long)unit.length*repeats,"exact byte extent");
    check(extent.characters()==(long)pattern.codePointCount(0,pattern.length())*repeats,"exact code points");
    check(extent.sha256().equals(hex(expected.digest()))&&!extent.containsNul(),"original digest");
    MessageDigest actual=MessageDigest.getInstance("SHA-256");long[] sent={0};byte[][] buffer={null};
    DesktopUtf8Draft.stream(large,()->true,(bytes,count)->{
      check(count>0&&count<=DesktopUtf8Draft.CHUNK_BYTES,"bounded transfer chunk");
      if(buffer[0]==null)buffer[0]=bytes;else check(buffer[0]==bytes,"no per-chunk full encoding allocation");
      actual.update(bytes,0,count);sent[0]+=count;
    });
    check(sent[0]==extent.bytes()&&hex(actual.digest()).equals(extent.sha256()),"same exact streamed bytes");
    String boundary="a".repeat(65535)+"📁!§\0";
    var small=DesktopUtf8Draft.inspect(boundary,()->true);
    check(small.containsNul()&&small.bytes()==boundary.getBytes(StandardCharsets.UTF_8).length,"Unicode boundary and NUL");
    check(small.characters()==boundary.codePointCount(0,boundary.length()),"boundary character count");
    boolean malformed=false;
    try{DesktopUtf8Draft.inspect("\ud800",()->true);}catch(java.nio.charset.CharacterCodingException expectedBad){malformed=true;}
    check(malformed,"malformed Unicode not silently replaced");
    AtomicInteger chunks=new AtomicInteger();boolean cancelled=false;
    try{DesktopUtf8Draft.stream(boundary,()->chunks.get()<1,(bytes,count)->chunks.incrementAndGet());}
    catch(IOException stopped){cancelled=true;}
    check(cancelled&&chunks.get()==1,"withdrawn revision stops further encoding");
    CharSequence original=new CharSequence(){
      public int length(){return 3;}public char charAt(int i){return "abc".charAt(i);}
      public CharSequence subSequence(int a,int b){return "abc".subSequence(a,b);}
      public String toString(){throw new AssertionError("should not allocate another full draft");}
    };
    DesktopTextDraft draft=new DesktopTextDraft("abc",7);
    check(draft.consume(original,7,true),"no materialized duplicate for acknowledgement");
    check(!draft.consume(original,8,true)&&!draft.consume(original,7,false),"revision and receipt required");
  }
}
''',encoding="utf-8")
            subprocess.run(["javac","-d",d,str(SRC/"DesktopUtf8Draft.java"),str(SRC/"DesktopTextDraft.java"),str(harness)],check=True)
            subprocess.run(["java","-Xmx32m","-cp",d,"com.asterion.control.BoundedDraftCheck"],check=True,timeout=30)

    def test_production_preparation_is_before_explicit_staged_dispatch(self):
        source=(SRC/"WindowsRemoteActivity.java").read_text()
        dispatch=source[source.index("    void dispatchTextStream(DesktopTextDraft draft,long frame,long received,boolean clipboard)"):source.index("    void dispatch(JSONObject payload,long frameId,long received)")]
        self.assertIn("PreparedDraft prepared=currentPreparedDraft()",dispatch)
        self.assertLess(dispatch.index('"text_stage"'),dispatch.index("DesktopUtf8Draft.stream("))
        self.assertNotIn("ByteBuffer encoded",dispatch)
        self.assertIn("extent.sha256()",dispatch)
        self.assertIn("id.equals(pending)",dispatch)
        self.assertIn("pendingTextCharacters==event.optLong",source)
        self.assertIn("old.cancel(true)",source)
        self.assertIn("submitted.consume(quickText.getText(),draftRevision,true)",source)
        self.assertIn("original.dispatchTextStream(draft,displayed.id,displayed.received,true)",source)
