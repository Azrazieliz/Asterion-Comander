package com.asterion.control;

import android.app.Service;
import android.content.Intent;
import android.graphics.pdf.PdfRenderer;
import android.os.Build;
import android.os.Bundle;
import android.os.Handler;
import android.os.HandlerThread;
import android.os.IBinder;
import android.os.Message;
import android.os.Messenger;
import android.os.ParcelFileDescriptor;


/** Isolated, nonexported, permissionless process: only the selected read-only
 * document descriptor enters. No Control storage, credentials, or network. */
public final class AssistantPdfExtractionService extends Service {
    static final int REQUEST=1,RESULT=2,PROGRESS=3;
    static final int MAX_TEXT_BYTES=AssistantPdfTextStream.MAX_TEXT_BYTES;
    static final long MAX_PDF_BYTES=64L*1024*1024;
    private HandlerThread thread;
    private Messenger messenger;
    @Override public void onCreate(){
        super.onCreate();
        thread=new HandlerThread("pdf-extraction");
        thread.start();
        messenger=new Messenger(new Handler(thread.getLooper(),this::extract));
    }
    @Override public IBinder onBind(Intent intent){return messenger.getBinder();}
    @Override public void onDestroy(){if(thread!=null)thread.quitSafely();super.onDestroy();}
    private static void progress(Message request,String id,int page)throws Exception{
        Message update=Message.obtain(null,PROGRESS);Bundle data=new Bundle();
        data.putString("id",id);data.putInt("page",page);update.setData(data);
        request.replyTo.send(update);
    }
    private boolean extract(Message message){
        if(message.what!=REQUEST||message.replyTo==null)return true;
        Bundle args=message.getData();
        Bundle out=new Bundle();String id=args.getString("id","");
        out.putString("id",id);
        ParcelFileDescriptor fd=args.getParcelable("pdf"),target=args.getParcelable("output");
        try{
            int first=args.getInt("first"),last=args.getInt("last");boolean visual=args.getBoolean("visual");
            if(visual){
                if(fd==null||target==null||fd.getStatSize()<5||fd.getStatSize()>MAX_PDF_BYTES)throw new IllegalArgumentException("invalid_pdf_range_or_size");
                PdfRenderer opened=new PdfRenderer(fd);fd=null;
                try(PdfRenderer pdf=opened;ParcelFileDescriptor.AutoCloseOutputStream stream=new ParcelFileDescriptor.AutoCloseOutputStream(target)){
                    target=null;byte[] payload=ControlPdfVisualProjection.project(pdf,args.getString("documentSha256",""),args.getString("objective",""));
                    try{byte[] hash=java.security.MessageDigest.getInstance("SHA-256").digest(payload);StringBuilder digest=new StringBuilder();for(byte v:hash)digest.append(String.format(java.util.Locale.ROOT,"%02x",v&255));stream.write(payload);stream.flush();out.putBoolean("ok",true);out.putInt("visual_bytes",payload.length);out.putString("visual_sha256",digest.toString());}
                    finally{java.util.Arrays.fill(payload,(byte)0);}
                }
            }else{
            if(Build.VERSION.SDK_INT<35)throw new IllegalArgumentException("pdf_text_api_unavailable");
            if(fd==null||target==null||fd.getStatSize()<5||fd.getStatSize()>MAX_PDF_BYTES||
               first<1||(last!=0&&last<first))
                throw new IllegalArgumentException("invalid_pdf_range_or_size");
            // PdfRenderer owns the source descriptor after successful creation.
            PdfRenderer opened=new PdfRenderer(fd);fd=null;
            try(PdfRenderer pdf=opened;ParcelFileDescriptor.AutoCloseOutputStream stream=new ParcelFileDescriptor.AutoCloseOutputStream(target)){
                target=null;
                int total=pdf.getPageCount(),end=last==0?total:Math.min(last,total);
                if(first>total)throw new IllegalArgumentException("page_range_outside_document");
                AssistantPdfTextStream.Writer writer=new AssistantPdfTextStream.Writer(stream,first,id);
                progress(message,id,first-1);
                long lastProgress=android.os.SystemClock.elapsedRealtime();
                for(int n=first;;n++){
                    StringBuilder pageText=new StringBuilder();
                    try(PdfRenderer.Page page=pdf.openPage(n-1)){
                        for(android.graphics.pdf.content.PdfPageTextContent part:page.getTextContents()){
                            String value=part.getText();
                            if(value==null||value.isEmpty())continue;
                            if(value.length()>MAX_TEXT_BYTES||(long)pageText.length()+value.length()+1>MAX_TEXT_BYTES)
                                throw new IllegalArgumentException("pdf_text_budget");
                            pageText.append(value).append('\n');
                        }
                    }
                    writer.page(n,pageText.toString());
                    long now=android.os.SystemClock.elapsedRealtime();
                    if(n==end||(n-first)%16==15||now-lastProgress>=5000){progress(message,id,n);lastProgress=now;}
                    if(n==end)break;
                }
                AssistantPdfTextStream.Receipt receipt=writer.finish(end);
                out.putBoolean("ok",true);out.putInt("first",receipt.first());out.putInt("last",receipt.last());
                out.putInt("pages",total);out.putInt("empty_pages",receipt.empty());
                out.putInt("text_bytes",receipt.bytes());out.putString("text_sha256",receipt.sha256());
            }
            }
        }catch(Exception failure){
            String reason=failure.getMessage();
            if(reason==null||!java.util.Set.of("pdf_text_api_unavailable","invalid_pdf_range_or_size",
                "page_range_outside_document","pdf_text_budget","no_extractable_text","invalid_pdf_extraction_receipt","invalid_pdf_visual_objective","pdf_visual_no_rendered_source_page","pdf_visual_projection_budget").contains(reason))
                reason="pdf_unreadable_or_encrypted";
            out.putBoolean("ok",false);out.putString("reason",reason);
        }finally{
            if(fd!=null)try{fd.close();}catch(Exception ignored){}
            if(target!=null)try{target.close();}catch(Exception ignored){}
        }
        Message result=Message.obtain(null,RESULT);result.setData(out);
        try{message.replyTo.send(result);}catch(Exception disconnected){}
        return true;
    }
}
