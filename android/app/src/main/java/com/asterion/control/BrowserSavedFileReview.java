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
    record Identity(Uri uri,String mime,long expectedBytes){}
    record Reviewed(Identity identity,StructStat stat,Bitmap preview){}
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
    static Reviewed inspect(Source source)throws Exception{
        Identity before=source.identity();
        try(ParcelFileDescriptor file=source.open()){
            StructStat stat=readStat(file,before);
            Bitmap preview=null;
            try{
                if(stat.st_size>0&&stat.st_size<=IMAGE_BYTES&&BITMAP_TYPES.contains(before.mime()))
                    preview=preview(file);
                if(!same(stat,readStat(file,before))||!before.equals(source.identity()))
                    throw new IOException("The saved file changed while opening.");
                try(ParcelFileDescriptor reopened=source.open()){
                    if(!same(stat,readStat(reopened,before)))throw new IOException("The saved file was replaced.");
                }
                return new Reviewed(before,stat,preview);
            }catch(Exception changed){
                if(preview!=null)preview.recycle();
                throw changed;
            }
        }
    }
    static Uri reviewHandoff(Source source,Reviewed reviewed)throws Exception{
        Identity before=source.identity();
        if(!reviewed.identity().equals(before))throw new IOException("The saved download record changed.");
        try(ParcelFileDescriptor file=source.open()){
            if(!same(reviewed.stat(),readStat(file,before))||!before.equals(source.identity()))
                throw new IOException("The saved file changed. Review it again before opening.");
        }
        // Public Downloads can still change after Android's chooser takes
        // over. This is a scoped read of the rechecked URI, never a promise
        // that the selected app later reopened identical bytes.
        return before.uri();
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
