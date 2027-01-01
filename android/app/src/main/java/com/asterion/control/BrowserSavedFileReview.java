package com.asterion.control;

import android.graphics.Bitmap;
import android.graphics.BitmapFactory;
import android.net.Uri;
import android.os.ParcelFileDescriptor;
import android.system.Os;
import android.system.OsConstants;
import android.system.StructStat;

import java.io.IOException;
import java.util.Locale;
import java.util.Set;

/** Owner-selected, local Downloads inspection. No network, writes, WebView
 * execution, or sharing until a separate explicit chooser action. */
final class BrowserSavedFileReview {
    private static final long IMAGE_BYTES=48L*1024*1024;
    private static final Set<String> BITMAP_TYPES=Set.of("image/jpeg","image/png","image/webp","image/gif",
        "image/bmp","image/x-ms-bmp","image/avif","image/heif","image/heic");
    // A managed download may have a prior local readback checksum, never a
    // claimed server digest. A signed-in save has its publication receipt.
    record Identity(Uri uri,String mime,long expectedBytes,String sha256){
        Identity(Uri uri,String mime,long expectedBytes){this(uri,mime,expectedBytes,null);}
        Identity{
            if(sha256!=null&&(expectedBytes<0||!sha256.matches("[0-9a-f]{64}")))
                throw new IllegalArgumentException("Invalid saved-file checksum receipt.");
        }
    }
    record Reviewed(Identity identity,StructStat stat,Bitmap preview,BrowserDownloadRisk.Kind kind){}
    interface Source {
        Identity identity() throws Exception;
        ParcelFileDescriptor open() throws Exception;
    }
    private BrowserSavedFileReview(){}
    static String mime(String provider){
        String value=provider==null?"":provider.strip().toLowerCase(Locale.ROOT);
        return value.matches("[a-z0-9][a-z0-9.+_-]{0,63}/[a-z0-9][a-z0-9.+_-]{0,63}")?
            value:"application/octet-stream";
    }
    static Reviewed inspect(Source source,java.util.function.BooleanSupplier cancelled)throws Exception{
        Identity before=source.identity();
        try(ParcelFileDescriptor file=source.open()){
            StructStat stat=readStat(file,before);
            verifyOriginal(file,before,cancelled);
            BrowserDownloadRisk.Kind kind=headerKind(file,cancelled);
            Bitmap preview=null;
            try{
                if(!BrowserDownloadRisk.active(kind)&&stat.st_size>0&&stat.st_size<=IMAGE_BYTES&&BITMAP_TYPES.contains(before.mime()))
                    preview=preview(file);
                if(!same(stat,readStat(file,before))||!before.equals(source.identity()))
                    throw new IOException("The saved file changed while opening.");
                try(ParcelFileDescriptor reopened=source.open()){
                    if(!same(stat,readStat(reopened,before)))throw new IOException("The saved file was replaced.");
                }
                return new Reviewed(before,stat,preview,kind);
            }catch(Exception changed){
                if(preview!=null)preview.recycle();
                throw changed;
            }
        }
    }
    private static BrowserDownloadRisk.Kind headerKind(ParcelFileDescriptor file,
            java.util.function.BooleanSupplier cancelled)throws Exception{
        if(cancelled.getAsBoolean())throw new java.util.concurrent.CancellationException();
        Os.lseek(file.getFileDescriptor(),0,OsConstants.SEEK_SET);
        byte[] prefix;
        try(java.io.InputStream in=new ParcelFileDescriptor.AutoCloseInputStream(ParcelFileDescriptor.dup(file.getFileDescriptor()))){
            prefix=in.readNBytes(4096);
        }finally{Os.lseek(file.getFileDescriptor(),0,OsConstants.SEEK_SET);}
        return BrowserDownloadRisk.kind(prefix);
    }
    // A public Downloads row can be edited in place without changing its size;
    // row/descriptor identity alone cannot authenticate its publication contents.
    private static void verifyOriginal(ParcelFileDescriptor file,Identity original,
            java.util.function.BooleanSupplier cancelled)throws Exception{
        if(cancelled.getAsBoolean())throw new java.util.concurrent.CancellationException();
        if(original.sha256()==null)return;
        // A dup shares the original seek position. Rewind it before bitmap decoding.
        try(java.io.InputStream in=new ParcelFileDescriptor.AutoCloseInputStream(ParcelFileDescriptor.dup(file.getFileDescriptor()))){
            BrowserDownloadContract.verifyCopy(in,new BrowserDownloadContract.DestinationEvidence(
                original.expectedBytes(),original.sha256()),cancelled);
        }
        Os.lseek(file.getFileDescriptor(),0,OsConstants.SEEK_SET);
    }
    static Uri reviewHandoff(Source source,Reviewed reviewed,java.util.function.BooleanSupplier cancelled)throws Exception{
        return checkBinding(source,reviewed,cancelled,true);
    }
    private static Uri checkBinding(Source source,Reviewed reviewed,java.util.function.BooleanSupplier cancelled,
            boolean checkContent)throws Exception{
        Identity before=source.identity();
        if(!reviewed.identity().equals(before))throw new IOException("The saved download record changed.");
        try(ParcelFileDescriptor file=source.open()){
            if(!same(reviewed.stat(),readStat(file,before)))throw new IOException("The reviewed file changed.");
            if(checkContent){
                verifyOriginal(file,before,cancelled);
                if(headerKind(file,cancelled)!=reviewed.kind())
                    throw new IOException("File format changed after review.");
            }
            if(cancelled.getAsBoolean())throw new java.util.concurrent.CancellationException();
            if(!same(reviewed.stat(),readStat(file,before))||!before.equals(source.identity()))
                throw new IOException("The saved file changed. Review it again before opening.");
        }
        // Public Downloads can still change after Android's chooser takes
        // over. This is a scoped read of the rechecked URI, never a promise
        // that the selected app later reopened identical bytes.
        return before.uri();
    }
    /** Copy one reviewed file into an explicitly chosen *empty* local document.
     * Never truncate, replace, clean up or retry a provider row after an error.
     * A result exists only after a different descriptor reopens the destination. */
    static BrowserDownloadContract.DestinationEvidence copyToDocument(android.content.ContentResolver resolver,
            Uri target,Source source,Reviewed reviewed,java.util.function.BooleanSupplier cancelled)throws Exception{
        if(target==null||!"content".equals(target.getScheme())||target.equals(checkBinding(source,reviewed,cancelled,true)))
            throw new IOException("Select a different, new local file.");
        BrowserDownloadContract.DestinationEvidence written;
        StructStat closedWriter;
        try(ParcelFileDescriptor original=source.open()){
            StructStat before=readStat(original,reviewed.identity());
            if(!same(reviewed.stat(),before))throw new IOException("The source changed after review.");
            try(ParcelFileDescriptor dest=resolver.openFileDescriptor(target,"rw")){
                if(dest==null)throw new IOException("Destination unavailable.");
                StructStat empty=Os.fstat(dest.getFileDescriptor());
                if(!OsConstants.S_ISREG(empty.st_mode)||empty.st_size!=0||
                    (empty.st_dev==before.st_dev&&empty.st_ino==before.st_ino))
                    throw new IOException("Choose a new, empty local document.");
                // Duplicate descriptors so closing the streams does not close
                // the originals before the post-write identity checks.
                try(java.io.InputStream in=new ParcelFileDescriptor.AutoCloseInputStream(ParcelFileDescriptor.dup(original.getFileDescriptor()));
                    java.io.OutputStream out=new ParcelFileDescriptor.AutoCloseOutputStream(ParcelFileDescriptor.dup(dest.getFileDescriptor()))){
                    written=BrowserDownloadContract.copyTo(in,out,before.st_size,cancelled);
                    String receipt=reviewed.identity().sha256();
                    if(receipt!=null&&!receipt.equals(written.sha256))
                        throw new IOException("The copied bytes differ from the saved-file checksum receipt.");
                    out.flush();dest.getFileDescriptor().sync();
                }
                closedWriter=Os.fstat(dest.getFileDescriptor());
                if(closedWriter.st_size!=written.bytes||!same(before,readStat(original,reviewed.identity())))
                    throw new IOException("File changed during the copy.");
            }
        }
        try(ParcelFileDescriptor dest=resolver.openFileDescriptor(target,"r")){
            if(dest==null||!same(closedWriter,Os.fstat(dest.getFileDescriptor())))
                throw new IOException("The selected destination changed.");
            try(java.io.InputStream in=new ParcelFileDescriptor.AutoCloseInputStream(ParcelFileDescriptor.dup(dest.getFileDescriptor()))){
                BrowserDownloadContract.DestinationEvidence checked=BrowserDownloadContract.verifyCopy(in,written,cancelled);
                if(!same(closedWriter,Os.fstat(dest.getFileDescriptor())))throw new IOException("File changed during verification.");
                checkBinding(source,reviewed,cancelled,false);
                try(ParcelFileDescriptor finalTarget=resolver.openFileDescriptor(target,"r")){
                    if(finalTarget==null||!same(closedWriter,Os.fstat(finalTarget.getFileDescriptor())))
                        throw new IOException("The chosen file was replaced during readback.");
                }
                return checked;
            }
        }
    }
    private static StructStat readStat(ParcelFileDescriptor file,Identity identity)throws Exception{
        if(file==null||identity.uri()==null||!"content".equals(identity.uri().getScheme()))
            throw new IOException("The saved file is not available.");
        StructStat stat=Os.fstat(file.getFileDescriptor());
        if(!OsConstants.S_ISREG(stat.st_mode)||stat.st_size<0||
            (identity.expectedBytes()>=0&&stat.st_size!=identity.expectedBytes()))
            throw new IOException("The destination does not match the saved download record.");
        return stat;
    }
    private static boolean same(StructStat first,StructStat later){
        return first.st_dev==later.st_dev&&first.st_ino==later.st_ino&&first.st_size==later.st_size&&
            first.st_mtime==later.st_mtime&&first.st_ctime==later.st_ctime;
    }
    private static Bitmap preview(ParcelFileDescriptor file){
        BitmapFactory.Options bounds=new BitmapFactory.Options();
        bounds.inJustDecodeBounds=true;
        BitmapFactory.decodeFileDescriptor(file.getFileDescriptor(),null,bounds);
        int sample=BrowserDownloadContract.previewSampleSize(bounds.outWidth,bounds.outHeight);
        if(sample==0)return null;
        BitmapFactory.Options pixels=new BitmapFactory.Options();
        pixels.inSampleSize=sample;
        pixels.inPreferredConfig=Bitmap.Config.ARGB_8888;
        Bitmap result=BitmapFactory.decodeFileDescriptor(file.getFileDescriptor(),null,pixels);
        if(result!=null&&(result.getWidth()>1280||result.getHeight()>1280)){
            result.recycle();return null;
        }
        return result;
    }
}
