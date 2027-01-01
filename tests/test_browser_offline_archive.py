"""WebView offline capture provenance and complete archive/destination evidence."""
from pathlib import Path
import tempfile,shutil,subprocess,unittest

SRC=Path(__file__).resolve().parents[1]/"android/app/src/main/java/com/asterion/control"

class BrowserOfflineArchiveTest(unittest.TestCase):
    def test_native_mhtml_identity_and_complete_capture(self):
        java,javac=shutil.which("java"),shutil.which("javac")
        if not java or not javac:self.skipTest("JDK required")
        with tempfile.TemporaryDirectory() as work:
            runner=Path(work)/"ArchiveProof.java"
            runner.write_text(r'''
package com.asterion.control;
import java.io.*;import java.nio.file.*;import java.nio.charset.StandardCharsets;import java.security.MessageDigest;
class ArchiveProof {
 static final String PAGE="https://example.test/article?q=selected",BOUNDARY="ArchiveBoundary";
 static void check(boolean b){if(!b)throw new AssertionError();}
 static String archive(String source){
  return "From: <Saved by Blink>\r\nSnapshot-Content-Location: "+source+
    "\r\nSubject: selected page\r\nMIME-Version: 1.0\r\nContent-Type: multipart/related;\r\n\ttype=\"text/html\";\r\n\tboundary=\""+BOUNDARY+
    "\"\r\n\r\n\r\n--"+BOUNDARY+"\r\nContent-Type: text/html\r\nContent-Location: "+source+
    "\r\nContent-Transfer-Encoding: quoted-printable\r\n\r\n<html><body>Offline page</body></html>\r\n--"+BOUNDARY+"--\r\n";
 }
 static void fails(File p,String path,String source)throws Exception{
  try{BrowserMhtmlArchive.verify(p,path,source,()->false);throw new AssertionError("Invalid archive admitted");}
  catch(IOException expected){}
 }
 public static void main(String[] args)throws Exception{
  File archive=new File(args[0],"page.mhtml"),other=new File(args[0],"another.mhtml");
  String good=archive(PAGE);byte[] bytes=good.getBytes(StandardCharsets.UTF_8);Files.write(archive.toPath(),bytes);
  var capture=BrowserMhtmlArchive.verify(archive,archive.getAbsolutePath(),PAGE,()->false);
  check(capture.evidence().bytes==bytes.length);
  check(capture.evidence().sha256.equals(java.util.HexFormat.of().formatHex(MessageDigest.getInstance("SHA-256").digest(bytes))));
  check(BrowserMhtmlArchive.verify(archive,archive.getAbsolutePath(),PAGE+"#anchor",()->false).evidence().bytes==bytes.length);
  fails(archive,other.getAbsolutePath(),PAGE);
  fails(archive,archive.getAbsolutePath(),"https://example.test/article?q=wrong");
  Files.writeString(archive.toPath(),good.replace("--"+BOUNDARY+"--\r\n",""));fails(archive,archive.getAbsolutePath(),PAGE);
  Files.writeString(archive.toPath(),good.replace("Snapshot-Content-Location: "+PAGE,"Snapshot-Content-Location: https://elsewhere.test/"));fails(archive,archive.getAbsolutePath(),PAGE);
  Files.writeString(archive.toPath(),good.replace("<html><body>Offline page</body></html>",""));fails(archive,archive.getAbsolutePath(),PAGE);
  Files.writeString(archive.toPath(),good.substring(0,good.indexOf("\r\n\r\n--"+BOUNDARY+"\r\n"))+"\r\n\r\n--"+BOUNDARY+"--\r\n");fails(archive,archive.getAbsolutePath(),PAGE);
  Files.write(archive.toPath(),bytes);
  try{BrowserMhtmlArchive.verify(archive,archive.getAbsolutePath(),PAGE,()->true);throw new AssertionError("Ignored cancellation");}
  catch(java.util.concurrent.CancellationException expected){}
 }
}
''')
            sources=[SRC/name for name in ("BrowserMhtmlArchive.java","BrowserDownloadContract.java","BrowserNavigationPolicy.java","TorRoutePolicy.java","TorAddressPolicy.java")]
            subprocess.run([javac,"-d",work,runner,*sources],check=True,timeout=30)
            subprocess.run([java,"-cp",work,"com.asterion.control.ArchiveProof",work],check=True,timeout=15)

    def test_real_export_bytes_and_destination_readback(self):
        java,javac=shutil.which("java"),shutil.which("javac")
        if not java or not javac:self.skipTest("JDK required")
        doubles={
            "android/net/Uri.java":'''package android.net;public class Uri{
                public String getScheme(){return "content";}public String getAuthority(){return "owner.picker";}
            }''',
            "android/os/Process.java":"package android.os;public class Process{public static int myPid(){return 1;}public static int myUid(){return 1;}}",
            "android/content/pm/PackageManager.java":"package android.content.pm;public class PackageManager{public static final int PERMISSION_GRANTED=0;}",
            "android/content/Intent.java":'''package android.content;public class Intent{
                public static final String ACTION_CREATE_DOCUMENT="create",CATEGORY_OPENABLE="openable",EXTRA_TITLE="title",EXTRA_LOCAL_ONLY="local";
                public static final int FLAG_GRANT_READ_URI_PERMISSION=1,FLAG_GRANT_WRITE_URI_PERMISSION=2;
                public Intent(String a){}public Intent addCategory(String s){return this;}public Intent setType(String s){return this;}
                public Intent putExtra(String k,String v){return this;}public Intent putExtra(String k,boolean v){return this;}public Intent addFlags(int n){return this;}
            }''',
            "android/content/ContentResolver.java":'''package android.content;import java.io.*;import android.net.Uri;
                public class ContentResolver{
                    public int writes;public byte[] stored;public boolean corrupt;
                    public OutputStream openOutputStream(Uri uri,String mode){writes++;return new ByteArrayOutputStream(){
                        @Override public void close(){stored=toByteArray();}
                    };}
                    public InputStream openInputStream(Uri uri){byte[] data=stored.clone();if(corrupt)data[0]^=1;return new ByteArrayInputStream(data);}
                }''',
            "android/content/Context.java":'''package android.content;import java.io.*;import android.net.Uri;
                public class Context {public File cache;public int grant;public ContentResolver resolver=new ContentResolver();
                    public File getCacheDir(){return cache;}public int checkUriPermission(Uri uri,int pid,int uid,int flags){return grant;}
                    public ContentResolver getContentResolver(){return resolver;}
                }''',
        }
        fixture='''package com.asterion.control;
import java.io.*;import java.nio.file.*;import java.util.*;import android.content.Context;import android.net.Uri;
class ExportProof{
    static void check(boolean value){if(!value)throw new AssertionError();}
    public static void main(String[] args)throws Exception{
        Context owner=new Context();owner.cache=new File(args[0],"cache");owner.cache.mkdirs();
        File dir=new File(owner.cache,"browser-offline-stage");dir.mkdirs();
        File orphan=new File(dir,"page-old.mhtml"),unrelated=new File(dir,"keep.txt");
        Files.writeString(orphan.toPath(),"old capture");Files.writeString(unrelated.toPath(),"untouched");
        File staged=BrowserOfflineArchive.stage(owner);
        check(!orphan.exists()&&unrelated.exists()&&staged.isFile());
        byte[] source="captured bytes which were already independently verified".getBytes(java.nio.charset.StandardCharsets.UTF_8);
        Files.write(staged.toPath(),source);
        BrowserDownloadContract.DestinationEvidence expected;
        try(InputStream in=new FileInputStream(staged)){expected=BrowserDownloadContract.readDestination(in,source.length,()->false);}
        var capture=new BrowserMhtmlArchive.Capture(staged,expected);Uri destination=new Uri();
        owner.grant=-1;
        try{BrowserOfflineArchive.export(owner,destination,capture,()->false);throw new AssertionError("Ungrantable destination");}catch(IOException expectedFailure){}
        check(owner.resolver.writes==0);
        owner.grant=0;
        var receipt=BrowserOfflineArchive.export(owner,destination,capture,()->false);
        check(receipt.bytes==expected.bytes&&receipt.sha256.equals(expected.sha256)&&Arrays.equals(source,owner.resolver.stored));
        owner.resolver.corrupt=true;
        try{BrowserOfflineArchive.export(owner,destination,capture,()->false);throw new AssertionError("Corrupt provider readback admitted");}catch(IOException expectedFailure){}
        owner.resolver.corrupt=false;
        int previousWrites=owner.resolver.writes;
        source[0]^=1;Files.write(staged.toPath(),source);
        try{BrowserOfflineArchive.export(owner,destination,capture,()->false);throw new AssertionError("Changed source exported");}catch(IOException expectedFailure){}
        check(owner.resolver.writes==previousWrites);
        BrowserOfflineArchive.discard(staged);check(!staged.exists()&&unrelated.exists());
    }
}
'''
        with tempfile.TemporaryDirectory() as work:
            root=Path(work);files=[]
            for name,data in doubles.items():
                target=root/name;target.parent.mkdir(parents=True,exist_ok=True);target.write_text(data);files.append(target)
            runner=root/"ExportProof.java";runner.write_text(fixture)
            sources=[SRC/name for name in ("BrowserMhtmlArchive.java","BrowserOfflineArchive.java","BrowserDownloadContract.java","BrowserNavigationPolicy.java","TorRoutePolicy.java","TorAddressPolicy.java")]
            subprocess.run([javac,"-d",work,runner,*files,*sources],check=True,timeout=30)
            subprocess.run([java,"-cp",work,"com.asterion.control.ExportProof",work],check=True,timeout=15)

    def test_production_owner_capture_export_and_readback(self):
        s=(SRC/"BrowserActivity.java").read_text()
        api=(SRC/"BrowserOfflineArchive.java").read_text()
        start=s.index("private static final class OfflineArchiveRequest")
        workflow=s[start:s.index("private boolean selectedDownloadStillCurrent(",start)]
        self.assertIn("tab.privateProfile==null&&!normalWebsiteDataClearing",workflow)
        self.assertIn("tab.navigationEpoch==epoch",workflow)
        self.assertIn("document.equals(currentCommittedPageLink())",workflow)
        self.assertIn('setTitle("Save an offline copy?")',workflow)
        self.assertIn("tab.web.saveWebArchive(captured.stage.getAbsolutePath(),false",workflow)
        self.assertLess(workflow.index("BrowserMhtmlArchive.verify"),workflow.index("BrowserOfflineArchive.destination"))
        self.assertIn("request.exportCode!=requestCode",workflow)
        self.assertIn("BrowserOfflineArchive.export(this,destination,request.capture",workflow)
        self.assertIn("receipt==null",workflow)
        self.assertIn("BrowserOfflineArchive.discard(request.stage)",workflow)
        self.assertIn('if(!privateTab)page("storage","Save offline page"',s)
        self.assertIn("Intent.ACTION_CREATE_DOCUMENT",api)
        self.assertIn("Intent.EXTRA_LOCAL_ONLY,true",api)
        self.assertIn("checkUriPermission(destination",api)
        self.assertIn("BrowserDownloadContract.copyTo",api)
        self.assertIn("BrowserDownloadContract.verifyCopy",api)
        self.assertNotIn("takePersistableUriPermission",api)
        self.assertNotIn("deleteDocument",api)
        self.assertNotIn("setAllowFileAccess(true)",api)

if __name__=="__main__":unittest.main()
