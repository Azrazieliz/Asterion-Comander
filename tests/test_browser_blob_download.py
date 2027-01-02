"""Host proof of selected Blob origin admission and unlinked byte staging."""
import os
from pathlib import Path
import tempfile
import subprocess
import unittest

ROOT=Path(__file__).resolve().parents[1]
SRC=ROOT/"android/app/src/main/java/com/asterion/control"

class BlobDownloadTest(unittest.TestCase):
    def test_exact_source_and_bounded_staging(self):
        jar=os.environ.get("CONTROL_ANDROID_JAR")
        if not jar or not Path(jar).is_file():
            self.skipTest("CONTROL_ANDROID_JAR required")
        with tempfile.TemporaryDirectory() as output:
            target=Path(output)
            cache=target/"cache";cache.mkdir()
            source=target/"BlobProof.java"
            source.write_text(r"""package com.asterion.control;
import java.io.*;
import java.util.Base64;
import java.security.MessageDigest;
import java.nio.file.*;
class BlobProof {
  static int checks;
  static void check(boolean ok){if(!ok)throw new AssertionError(checks);checks++;}
  interface Attempt{void run()throws Exception;}
  static void refused(Attempt a)throws Exception {
    try{a.run();throw new AssertionError("Unexpected success");}catch(IOException expected){checks++;}
  }
  static String b64(byte[] b){return Base64.getEncoder().encodeToString(b);}
  public static void main(String[] args)throws Exception {
    String doc="https://files.example:443/a";
    String id="/48c0f1ee-1826-4fdb-965b-27a4487cff21";
    check(BrowserBlobDownload.sameOriginBlob("blob:https://files.example"+id,doc));
    check(!BrowserBlobDownload.sameOriginBlob("blob:https://other.example"+id,doc));
    check(!BrowserBlobDownload.sameOriginBlob("blob:http://files.example"+id,doc));
    check(!BrowserBlobDownload.sameOriginBlob("blob:https://files.example:444"+id,doc));
    check(!BrowserBlobDownload.sameOriginBlob("blob:null"+id,doc));
    check(!BrowserBlobDownload.sameOriginBlob("blob:https://files.example"+id+"?token=x",doc));
    check(!BrowserBlobDownload.sameOriginBlob("blob:https://files.example"+id+"#x",doc));
    check(!BrowserBlobDownload.sameOriginBlob("https://files.example"+id,doc));
    check(!BrowserBlobDownload.sameOriginBlob("blob:https://files.example/not-blob",doc));
    File cache=new File(args[0]);
    byte[] a=new byte[BrowserBlobDownload.CHUNK],b=new byte[]{1,2,3};
    for(int i=0;i<a.length;i++)a[i]=(byte)i;
    try(var stage=new BrowserBlobDownload.Stage(cache,a.length+b.length)){
      check(cache.list().length==0); // no named private content survives
      refused(()->stage.append(20,b64(a),a.length));
      refused(()->stage.append(0,b64(b),a.length));
      refused(()->stage.append(0,b64(a),a.length+1));
      stage.append(0,b64(a),a.length);
      refused(()->stage.seal(()->false));
      refused(()->stage.append(0,b64(b),b.length));
      stage.append(a.length,b64(b),b.length);
      var receipt=stage.seal(()->false);
      MessageDigest digest=MessageDigest.getInstance("SHA-256");digest.update(a);digest.update(b);
      check(receipt.bytes==a.length+b.length&&receipt.sha256.equals(java.util.HexFormat.of().formatHex(digest.digest())));
      refused(()->stage.append(receipt.bytes,b64(b),b.length));
      check(cache.list().length==0);
    }
    try(var empty=new BrowserBlobDownload.Stage(cache,0)){check(empty.seal(()->false).bytes==0);}
    check(cache.list().length==0);
    System.out.println(checks+" Blob source and actual staged-byte checks");
  }
}""")
            sources=("BrowserBlobDownload","BrowserDownloadRisk","BrowserDownloadContract",
                "BrowserNavigationPolicy","TorAddressPolicy","TorRoutePolicy")
            subprocess.run(["javac","-cp",jar,"-d",output,str(source),
                *(str(SRC/f"{name}.java") for name in sources)],check=True)
            subprocess.run(["java","-cp",output+os.pathsep+jar,"com.asterion.control.BlobProof",str(cache)],check=True)

if __name__=="__main__":
    unittest.main()
