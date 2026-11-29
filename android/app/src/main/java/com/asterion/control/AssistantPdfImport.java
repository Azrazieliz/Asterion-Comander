package com.asterion.control;

import android.content.ComponentName;
import android.content.Context;
import android.content.Intent;
import android.content.ServiceConnection;
import android.graphics.Bitmap;
import android.net.Uri;
import android.os.Bundle;
import android.os.Handler;
import android.os.IBinder;
import android.os.Looper;
import android.os.Message;
import android.os.Messenger;
import android.os.ParcelFileDescriptor;
import android.os.SharedMemory;
import android.os.SystemClock;
import android.provider.OpenableColumns;
import java.io.File;
import java.io.FileOutputStream;
import java.io.InputStream;
import java.nio.ByteBuffer;
import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;
import java.util.Arrays;
import java.util.UUID;
import java.util.concurrent.CountDownLatch;
import java.util.concurrent.TimeUnit;

/** The existing isolated PDF parser accepts only a read-only descriptor. */
final class AssistantPdfImport {
    private AssistantPdfImport(){}

    static final class RenderedPage {
        final OnDeviceVisionImage image;
        final int page;
        final String sourceSha256;
        RenderedPage(OnDeviceVisionImage image,int page,String sourceSha256){
            this.image=image;this.page=page;this.sourceSha256=sourceSha256;
        }
    }
    private static final class Receipt {
        final String name,sha;
        final Bundle data;
        Receipt(String name,String sha,Bundle data){this.name=name;this.sha=sha;this.data=data;}
    }

    static ProjectSourceText extract(Context context,Uri uri,int first,int last)throws Exception{
        Receipt receipt=read(context,uri,first,last,0,null);
        Bundle reply=receipt.data;
        String text=reply.getString("text");
        int start=reply.getInt("first"),end=reply.getInt("last"),pages=reply.getInt("pages"),empty=reply.getInt("empty_pages");
        if(text==null||start!=first||end<start||end>last||pages<end||empty<0||empty>=end-start+1||
            text.getBytes(StandardCharsets.UTF_8).length>AssistantPdfExtractionService.MAX_TEXT_BYTES)
            throw new IllegalStateException("invalid_pdf_extraction_receipt");
        String header="PDF text extraction (not image or OCR analysis)\nOriginal PDF SHA-256: "+receipt.sha+
            "\nPages "+start+"–"+end+" of "+pages+"; pages without text: "+empty+
            "\nSource: "+receipt.name+"\n";
        return new ProjectSourceText(receipt.name+" · pages "+start+"–"+end,
            (header+text).getBytes(StandardCharsets.UTF_8));
    }

    static RenderedPage render(Context context,Uri uri,int page,int maxSide,InferenceGate.Request request)throws Exception{
        Receipt receipt=read(context,uri,page,page,maxSide,request);
        Bundle reply=receipt.data;
        try(SharedMemory data=reply.getParcelable("pixels")){
            int width=reply.getInt("width"),height=reply.getInt("height");
            if(data==null||width<1||height<1||width>maxSide||height>maxSide||
                reply.getInt("first")!=page||reply.getInt("pages")<page)
                throw new IllegalStateException("invalid_pdf_pixel_receipt");
            Bitmap bitmap=Bitmap.createBitmap(width,height,Bitmap.Config.ARGB_8888);
            try{
                if(data.getSize()!=bitmap.getByteCount())throw new IllegalStateException("invalid_pdf_pixel_receipt");
                ByteBuffer pixels=data.mapReadOnly();
                try{bitmap.copyPixelsFromBuffer(pixels);}finally{SharedMemory.unmap(pixels);}
                return new RenderedPage(OnDeviceVisionImage.fromBitmap(bitmap,maxSide,request),page,receipt.sha);
            }finally{bitmap.recycle();}
        }
    }

    private static Receipt read(Context context,Uri uri,int first,int last,int maxSide,InferenceGate.Request request)throws Exception{
        if(Looper.myLooper()==Looper.getMainLooper())throw new IllegalStateException("pdf_worker_required");
        if(uri==null||!"content".equals(uri.getScheme())||first<1||last<first||
            last-first>=AssistantPdfExtractionService.MAX_PAGES||last>100000)
            throw new IllegalArgumentException("invalid_pdf_range_or_size");
        checkCancelled(request);
        String name="Selected PDF";
        try(android.database.Cursor cursor=context.getContentResolver().query(uri,
            new String[]{OpenableColumns.DISPLAY_NAME},null,null,null)){
            if(cursor!=null&&cursor.moveToFirst()&&cursor.getString(0)!=null)name=cursor.getString(0);
        }
        name=name.replaceAll("[\\p{Cntrl}]"," ").strip();
        if(name.isEmpty())name="Selected PDF";
        if(name.length()>100)name=name.substring(0,100);
        File temp=File.createTempFile("assistant-pdf-",".tmp",context.getCacheDir());
        try(ParcelFileDescriptor file=ParcelFileDescriptor.open(temp,ParcelFileDescriptor.MODE_READ_ONLY)){
            MessageDigest digest=MessageDigest.getInstance("SHA-256");long size=0;
            byte[] buffer=new byte[65536];
            try(FileOutputStream out=new FileOutputStream(temp);
                InputStream in=context.getContentResolver().openInputStream(uri)){
                // Unlink before copying any plaintext and pass a read-only descriptor.
                if(!temp.delete())throw new IllegalStateException("pdf_temporary_unlink_failed");
                if(in==null)throw new IllegalArgumentException("pdf_unreadable_or_encrypted");
                for(int n;(n=in.read(buffer))!=-1;){
                    checkCancelled(request);
                    size+=n;if(size>AssistantPdfExtractionService.MAX_PDF_BYTES)
                        throw new IllegalArgumentException("invalid_pdf_range_or_size");
                    digest.update(buffer,0,n);out.write(buffer,0,n);
                }
            }finally{Arrays.fill(buffer,(byte)0);}
            if(size<5)throw new IllegalArgumentException("invalid_pdf_range_or_size");
            StringBuilder hash=new StringBuilder();
            for(byte value:digest.digest())hash.append(String.format(java.util.Locale.ROOT,"%02x",value&255));
            Bundle args=new Bundle();
            args.putParcelable("pdf",file);args.putString("id",UUID.randomUUID().toString());
            args.putInt("first",first);args.putInt("last",last);args.putInt("max_side",maxSide);
            Bundle reply=ask(context,args,maxSide==0?AssistantPdfExtractionService.REQUEST:AssistantPdfExtractionService.RENDER,request);
            return new Receipt(name,hash.toString(),reply);
        }finally{if(temp.exists())temp.delete();}
    }

    private static Bundle ask(Context context,Bundle args,int operation,InferenceGate.Request request)throws Exception{
        String id=args.getString("id");
        CountDownLatch finished=new CountDownLatch(1);
        Object replyLock=new Object();
        Bundle[] result=new Bundle[1];
        boolean[] closed={false};
        Handler handler=new Handler(Looper.getMainLooper(),reply->{
            if(reply.what!=AssistantPdfExtractionService.RESULT)return true;
            Bundle data=reply.getData();
            synchronized(replyLock){
                if(closed[0]||result[0]!=null||!id.equals(data.getString("id")))closePixels(data);
                else{result[0]=data;finished.countDown();}
            }
            return true;
        });
        ServiceConnection connection=new ServiceConnection(){
            @Override public void onServiceConnected(ComponentName n,IBinder binder){
                try{
                    Message message=Message.obtain(null,operation);
                    message.setData(args);message.replyTo=new Messenger(handler);
                    new Messenger(binder).send(message);
                }catch(Exception failure){finished.countDown();}
            }
            @Override public void onServiceDisconnected(ComponentName n){finished.countDown();}
            @Override public void onBindingDied(ComponentName n){finished.countDown();}
            @Override public void onNullBinding(ComponentName n){finished.countDown();}
        };
        boolean bound=context.bindService(new Intent(context,AssistantPdfExtractionService.class),connection,Context.BIND_AUTO_CREATE);
        if(!bound)throw new IllegalStateException("pdf_extractor_unavailable");
        boolean returned=false;
        try{
            long end=SystemClock.elapsedRealtime()+60_000L;
            while(!finished.await(200,TimeUnit.MILLISECONDS)){
                checkCancelled(request);
                if(SystemClock.elapsedRealtime()>=end)throw new IllegalStateException("pdf_extraction_timeout");
            }
            checkCancelled(request);
            synchronized(replyLock){
                Bundle reply=result[0];
                if(reply==null)throw new IllegalStateException("pdf_extractor_disconnected");
                if(!reply.getBoolean("ok"))throw new IllegalArgumentException(reply.getString("reason","pdf_unreadable_or_encrypted"));
                returned=true;
                return reply;
            }
        }finally{
            synchronized(replyLock){
                closed[0]=true;
                if(!returned&&result[0]!=null)closePixels(result[0]);
            }
            context.unbindService(connection);
        }
    }
    private static void checkCancelled(InferenceGate.Request request)throws InterruptedException{
        if(Thread.currentThread().isInterrupted()||(request!=null&&request.isCancelled()))
            throw new InterruptedException("user_cancelled");
    }
    private static void closePixels(Bundle data){
        SharedMemory pixels=data.getParcelable("pixels");
        if(pixels!=null)pixels.close();
    }
}
