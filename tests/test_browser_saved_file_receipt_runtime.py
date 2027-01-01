"""Run shipping Downloads preview / chooser / copy code on real local bytes.
Only Android descriptors, image decoding and the document picker are doubled.
This is not a Samsung, MediaStore or physical Android acceptance receipt.
"""
from pathlib import Path
import shutil
import subprocess
import pytest

ROOT = Path(__file__).resolve().parents[1]
JAVA = ROOT / "android/app/src/main/java/com/asterion/control"

BOUNDARY = {
    "android/net/Uri": """public record Uri(String value){public String getScheme(){return "content";}}""",
    "android/graphics/Bitmap": """public class Bitmap{public enum Config{ARGB_8888}
      public int getWidth(){return 1;}public int getHeight(){return 1;}public void recycle(){}}""",
    "android/graphics/BitmapFactory": """public class BitmapFactory{
      public static int decodeCalls;
      public static class Options{public boolean inJustDecodeBounds;public int outWidth,outHeight,inSampleSize;
        public Bitmap.Config inPreferredConfig;}
      public static Bitmap decodeFileDescriptor(java.io.FileDescriptor fd,Object ignored,Options opt){
        decodeCalls++;try{if(android.os.ParcelFileDescriptor.owner(fd).getFilePointer()!=0)
          throw new AssertionError("Decoder received exhausted stream");}catch(java.io.IOException e){throw new AssertionError(e);}
        opt.outWidth=opt.outHeight=1;return opt.inJustDecodeBounds?null:new Bitmap();}}""",
    "android/os/ParcelFileDescriptor": """import java.io.*;import java.nio.file.*;import java.util.*;
      public class ParcelFileDescriptor implements AutoCloseable{
        private static final Map<FileDescriptor,RandomAccessFile> f=new IdentityHashMap<>();
        private static final Map<FileDescriptor,Path> paths=new IdentityHashMap<>();
        public static Path path(FileDescriptor fd){return paths.get(fd);}
        public static RandomAccessFile owner(FileDescriptor fd){return f.get(fd);}
        private final FileDescriptor fd;private final boolean dup;
        public ParcelFileDescriptor(Path p,String mode)throws IOException{
          RandomAccessFile raf=new RandomAccessFile(p.toFile(),mode);fd=raf.getFD();f.put(fd,raf);paths.put(fd,p);dup=false;}
        private ParcelFileDescriptor(FileDescriptor fd){this.fd=fd;dup=true;}
        public FileDescriptor getFileDescriptor(){return fd;}
        public static ParcelFileDescriptor dup(FileDescriptor fd){return new ParcelFileDescriptor(fd);}
        public void close()throws IOException{if(!dup){paths.remove(fd);f.remove(fd).close();}}
        public static class AutoCloseInputStream extends InputStream{
          private final ParcelFileDescriptor p;public AutoCloseInputStream(ParcelFileDescriptor p){this.p=p;}
          public int read(byte[] b,int at,int len)throws IOException{return owner(p.fd).read(b,at,len);}
          public int read()throws IOException{return owner(p.fd).read();}
          public void close()throws IOException{p.close();}}
        public static class AutoCloseOutputStream extends OutputStream{
          private final ParcelFileDescriptor p;public AutoCloseOutputStream(ParcelFileDescriptor p){this.p=p;}
          public void write(byte[] b,int at,int len)throws IOException{owner(p.fd).write(b,at,len);}
          public void write(int val)throws IOException{owner(p.fd).write(val);}
          public void close()throws IOException{p.close();}}}""",
    "android/system/StructStat": """public class StructStat{public long st_dev,st_ino,st_size,st_mtime,st_ctime;public int st_mode;}""",
    "android/system/OsConstants": """public class OsConstants{public static int SEEK_SET=0;
        public static boolean S_ISREG(int mode){return mode==1;}}""",
    "android/system/Os": """import java.io.*;import java.nio.file.*;import android.os.ParcelFileDescriptor;
      public class Os{public static StructStat fstat(FileDescriptor fd)throws IOException{
          Path path=ParcelFileDescriptor.path(fd);StructStat s=new StructStat();
          s.st_ino=(long)Files.getAttribute(path,"unix:ino");s.st_dev=(long)Files.getAttribute(path,"unix:dev");
          s.st_size=Files.size(path);s.st_mode=Files.isRegularFile(path)?1:0;
          // Force indistinguishable timestamp granularity for same-length edits.
          s.st_mtime=s.st_ctime=1;return s;}
        public static void lseek(FileDescriptor fd,long off,int whence)throws IOException{
          if(whence!=OsConstants.SEEK_SET)throw new AssertionError();ParcelFileDescriptor.owner(fd).seek(off);}}""",
    "android/content/ContentResolver": """public abstract class ContentResolver{
        public abstract android.os.ParcelFileDescriptor openFileDescriptor(android.net.Uri uri,String mode)throws Exception;}""",
}

RUN = """
import android.net.Uri;import android.os.ParcelFileDescriptor;import android.graphics.BitmapFactory;
import java.io.IOException;import java.nio.file.*;import java.util.concurrent.CancellationException;
class ReceiptReview{
  interface Call{void run()throws Exception;}
  static int checks;
  static void check(boolean value){checks++;if(!value)throw new AssertionError("Case "+checks);}
  static void rejects(Call call)throws Exception{try{call.run();throw new AssertionError("Changed file accepted");}
    catch(IOException rejected){checks++;}}
  public static void main(String[] args)throws Exception{
    Path src=Path.of(args[0],"published"),dst=Path.of(args[0],"chosen");Files.writeString(src,"abc");Files.createFile(dst);
    Uri uri=new Uri("published"),dest=new Uri("chosen");
    String hash="ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
    class Source implements BrowserSavedFileReview.Source{
      int count;int changeAt=-1; public BrowserSavedFileReview.Identity identity(){
        return new BrowserSavedFileReview.Identity(uri,"image/png",3,hash);}
      public ParcelFileDescriptor open()throws Exception{
        if(++count==changeAt)Files.writeString(src,"abd");return new ParcelFileDescriptor(src,"r");}}
    Source source=new Source();
    var resolver=new android.content.ContentResolver(){
      public ParcelFileDescriptor openFileDescriptor(Uri target,String mode)throws Exception{
        if(!dest.equals(target))throw new AssertionError();return new ParcelFileDescriptor(dst,mode);}};
    var reviewed=BrowserSavedFileReview.inspect(source,()->false);
    check(reviewed.preview()!=null&&BitmapFactory.decodeCalls==2);
    check(uri.equals(BrowserSavedFileReview.reviewHandoff(source,reviewed,()->false)));
    var copy=BrowserSavedFileReview.copyToDocument(resolver,dest,source,reviewed,()->false);
    check(copy.sha256.equals(hash)&&Files.readString(dst).equals("abc"));Files.writeString(dst,"");
    Files.writeString(src,"abd");
    rejects(()->BrowserSavedFileReview.inspect(source,()->false));
    check(BitmapFactory.decodeCalls==2);
    rejects(()->BrowserSavedFileReview.reviewHandoff(source,reviewed,()->false));
    rejects(()->BrowserSavedFileReview.copyToDocument(resolver,dest,source,reviewed,()->false));
    check(Files.size(dst)==0);
    // Even when the original changes between the preflight and the writer, a matching
    // reopened destination is not proof of a match to the signed-in publication.
    Files.writeString(src,"abc");source.changeAt=source.count+2;
    rejects(()->BrowserSavedFileReview.copyToDocument(resolver,dest,source,reviewed,()->false));
    check(Files.readString(dst).equals("abd"));
    try{BrowserSavedFileReview.inspect(source,()->true);throw new AssertionError("Cancelled view");}
    catch(CancellationException stop){checks++;}
    var managed=new BrowserSavedFileReview.Source(){
      public BrowserSavedFileReview.Identity identity(){return new BrowserSavedFileReview.Identity(uri,"text/plain",3);}
      public ParcelFileDescriptor open()throws Exception{return new ParcelFileDescriptor(src,"r");}};
    check(BrowserSavedFileReview.inspect(managed,()->false).identity().sha256()==null);
    System.out.println("Downloads publication receipt: "+checks+" assertions");
  }
}"""


def test_published_bytes_not_merely_the_same_local_path_and_length(tmp_path):
    javac, java = shutil.which("javac"), shutil.which("java")
    if not javac or not java:
        pytest.skip("JDK required")
    files = []
    for name, body in BOUNDARY.items():
        dest = tmp_path / (name + ".java")
        dest.parent.mkdir(parents=True, exist_ok=True)
        dest.write_text("package " + name.rsplit("/", 1)[0].replace("/", ".") + ";\n" + body)
        files.append(str(dest))
    runner = tmp_path / "ReceiptReview.java"
    runner.write_text("package com.asterion.control;\n" + RUN)
    src = ["BrowserSavedFileReview", "BrowserDownloadRisk", "BrowserDownloadContract", "BrowserNavigationPolicy", "TorAddressPolicy", "TorRoutePolicy"]
    subprocess.run([javac, "-d", str(tmp_path), *files, str(runner), *(str(JAVA / (n+".java")) for n in src)], check=True)
    subprocess.run([java, "-cp", str(tmp_path), "com.asterion.control.ReceiptReview", str(tmp_path)], check=True)
