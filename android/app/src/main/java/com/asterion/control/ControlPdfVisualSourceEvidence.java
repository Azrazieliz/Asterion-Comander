package com.asterion.control;

import android.content.ComponentName;
import android.content.Context;
import android.content.Intent;
import android.content.ServiceConnection;
import android.content.pm.PackageManager;
import android.net.Uri;
import android.os.Bundle;
import android.os.Handler;
import android.os.IBinder;
import android.os.Looper;
import android.os.Message;
import android.os.Messenger;
import android.os.ParcelFileDescriptor;
import org.json.JSONArray;
import org.json.JSONObject;
import java.io.ByteArrayOutputStream;
import java.io.File;
import java.io.FileOutputStream;
import java.io.InputStream;
import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.HashMap;
import java.util.HashSet;
import java.util.List;
import java.util.UUID;
import java.util.concurrent.CountDownLatch;
import java.util.concurrent.TimeUnit;
import java.util.concurrent.atomic.AtomicReference;
import java.util.function.BooleanSupplier;

/** Explicitly selected original PDF -> existing isolated renderer -> native
 * original source objective -> ordinary reviewed local conversation.
 * No named plaintext file, PDF import, additional source retention, external
 * content execution, or unrequested camera/network access is added.
 */
final class ControlPdfVisualSourceEvidence {
    record Result(ControlSourceVisualObjectiveEvidence.Result evidence,String originalDocumentSha256,int renderedPages,int totalPages,boolean originalTextLayerAvailable,int originalRenderedPagePixelOcrCandidates,int retainedOriginalDocumentTextPages,long originalEncodedBytes){}
    private ControlPdfVisualSourceEvidence(){}
    private static void permit(Context app,Uri uri,BooleanSupplier stop)throws Exception{
        if(stop.getAsBoolean()||Thread.currentThread().isInterrupted())throw new InterruptedException("pdf_visual_cancelled");
        if(uri==null||!"content".equals(uri.getScheme())||app.checkUriPermission(uri,android.os.Process.myPid(),android.os.Process.myUid(),Intent.FLAG_GRANT_READ_URI_PERMISSION)!=PackageManager.PERMISSION_GRANTED)throw new SecurityException("pdf_visual_original_grant_revoked");
    }
    private static String hex(byte[] b){final char[] alphabet="0123456789abcdef".toCharArray(),out=new char[b.length*2];for(int i=0;i<b.length;i++){int v=b[i]&255;out[i*2]=alphabet[v>>>4];out[i*2+1]=alphabet[v&15];}String value=new String(out);Arrays.fill(out,'\0');return value;}
    private static String digest(byte[] raw)throws Exception{return hex(MessageDigest.getInstance("SHA-256").digest(raw));}
    private static String q(String s){StringBuilder b=new StringBuilder("\"");for(int i=0;i<s.length();i++){char ch=s.charAt(i);switch(ch){
        case '"':b.append("\\\"");break;case '\\':b.append("\\\\");break;case '\b':b.append("\\b");break;case '\f':b.append("\\f");break;case '\n':b.append("\\n");break;case '\r':b.append("\\r");break;case '\t':b.append("\\t");break;
        default:if(ch<32)b.append(String.format(java.util.Locale.ROOT,"\\u%04x",(int)ch));else b.append(ch);
    }}return b.append('"').toString();}
    static String textGeometryDigest(JSONArray lines)throws Exception{
        StringBuilder b=new StringBuilder("[");for(int i=0;i<lines.length();i++){if(i>0)b.append(',');JSONObject row=lines.getJSONObject(i);JSONArray bounds=row.getJSONArray("b");
            if(bounds.length()!=4||row.length()!=3)throw new SecurityException("original_pdf_text_geometry_scope");
            b.append("{\"b\":[").append(bounds.getInt(0)).append(',').append(bounds.getInt(1)).append(',').append(bounds.getInt(2)).append(',').append(bounds.getInt(3)).append("],\"geometryScope\":").append(q(row.getString("geometryScope"))).append(",\"text\":").append(q(row.getString("text"))).append('}');
        }return digest(b.append(']').toString().getBytes(StandardCharsets.UTF_8));
    }
    static String grayDigest(String data,int width,int height)throws Exception{
        if(data.length()!=(long)width*height*2)throw new SecurityException("original_pdf_render_extent");MessageDigest m=MessageDigest.getInstance("SHA-256");byte[] a=new byte[8192];int used=0;
        try{for(int i=0;i<data.length();i+=2){int h=Character.digit(data.charAt(i),16),l=Character.digit(data.charAt(i+1),16);if(h<0||l<0)throw new SecurityException("original_pdf_render_octets");a[used++]=(byte)(h*16+l);if(used==a.length){m.update(a);used=0;}}
            if(used>0)m.update(a,0,used);return hex(m.digest());}finally{Arrays.fill(a,(byte)0);}
    }
    private record PagePins(String gray,String text){}
    static Result inspect(Context app,Uri uri,String objective,BooleanSupplier stop)throws Exception{
        permit(app,uri,stop);if(Looper.myLooper()==Looper.getMainLooper())throw new IllegalStateException("pdf_visual_worker_required");
        if(objective==null||objective.isBlank())throw new IllegalArgumentException("invalid_pdf_visual_objective");String prompt=objective;
        File inputFile=File.createTempFile("assistant-visual-pdf-",".tmp",app.getCacheDir()),outputFile=null;
        try(ParcelFileDescriptor file=ParcelFileDescriptor.open(inputFile,ParcelFileDescriptor.MODE_READ_ONLY)){
            MessageDigest source=MessageDigest.getInstance("SHA-256");byte[] block=new byte[65536];long size=0;
            try(FileOutputStream dst=new FileOutputStream(inputFile);InputStream src=app.getContentResolver().openInputStream(uri)){
                if(!inputFile.delete())throw new IllegalStateException("pdf_temporary_unlink_failed");if(src==null)throw new IllegalStateException("pdf_original_unavailable");
                for(int n;(n=src.read(block))!=-1;){permit(app,uri,stop);if(n==0)throw new IllegalStateException("pdf_original_source_stalled");size+=n;if(size>AssistantPdfExtractionService.MAX_PDF_BYTES)throw new IllegalArgumentException("invalid_pdf_range_or_size");source.update(block,0,n);dst.write(block,0,n);}
            }finally{Arrays.fill(block,(byte)0);}
            if(size<5)throw new IllegalArgumentException("invalid_pdf_range_or_size");String original=hex(source.digest());
            outputFile=File.createTempFile("assistant-visual-pdf-projection-",".tmp",app.getCacheDir());
            try(ParcelFileDescriptor out=ParcelFileDescriptor.open(outputFile,ParcelFileDescriptor.MODE_WRITE_ONLY|ParcelFileDescriptor.MODE_TRUNCATE);ParcelFileDescriptor back=ParcelFileDescriptor.open(outputFile,ParcelFileDescriptor.MODE_READ_ONLY)){
                if(!outputFile.delete())throw new IllegalStateException("pdf_temporary_unlink_failed");String id=UUID.randomUUID().toString();CountDownLatch finished=new CountDownLatch(1);AtomicReference<Bundle> reply=new AtomicReference<>();
                Handler handler=new Handler(Looper.getMainLooper(),message->{if(message.what==AssistantPdfExtractionService.RESULT&&id.equals(message.getData().getString("id"))){reply.compareAndSet(null,message.getData());finished.countDown();}return true;});
                ServiceConnection connection=new ServiceConnection(){
                    @Override public void onServiceConnected(ComponentName n,IBinder binder){try{Message m=Message.obtain(null,AssistantPdfExtractionService.REQUEST);Bundle data=new Bundle();data.putParcelable("pdf",file);data.putParcelable("output",out);data.putString("id",id);data.putBoolean("visual",true);data.putString("objective",prompt);data.putString("documentSha256",original);m.setData(data);m.replyTo=new Messenger(handler);new Messenger(binder).send(m);}catch(Exception failed){finished.countDown();}}
                    @Override public void onServiceDisconnected(ComponentName n){finished.countDown();}
                    @Override public void onBindingDied(ComponentName n){finished.countDown();}
                    @Override public void onNullBinding(ComponentName n){finished.countDown();}
                };
                boolean bound=app.bindService(new Intent(app,AssistantPdfExtractionService.class),connection,Context.BIND_AUTO_CREATE);if(!bound)throw new IllegalStateException("pdf_visual_renderer_unavailable");
                try{
                    long deadline=System.nanoTime()+TimeUnit.MINUTES.toNanos(3);while(!finished.await(150,TimeUnit.MILLISECONDS)){permit(app,uri,stop);if(System.nanoTime()>=deadline)throw new IllegalStateException("pdf_visual_renderer_timeout");}
                    permit(app,uri,stop);Bundle r=reply.get();if(r==null||!r.getBoolean("ok"))throw new IllegalStateException(r==null?"pdf_visual_renderer_disconnected":r.getString("reason","pdf_visual_projection_failed"));
                    int expected=r.getInt("visual_bytes",0);String expectedPin=r.getString("visual_sha256","");if(expected<=0||expected>ControlPdfVisualProjection.MAX_BYTES||!expectedPin.matches("[0-9a-f]{64}"))throw new SecurityException("pdf_visual_projection_receipt");
                    byte[] data=new byte[expected];try(InputStream read=new ParcelFileDescriptor.AutoCloseInputStream(ParcelFileDescriptor.dup(back.getFileDescriptor()))){
                        int used=0;while(used<expected){permit(app,uri,stop);int n=read.read(data,used,expected-used);if(n<=0)throw new SecurityException("pdf_visual_projection_truncated");used+=n;}if(read.read()!=-1||!expectedPin.equals(digest(data)))throw new SecurityException("pdf_visual_projection_changed");
                    }
                    JSONObject extraction;try{extraction=new JSONObject(new String(data,StandardCharsets.UTF_8));}finally{Arrays.fill(data,(byte)0);}
                    return nativeInterpretation(extraction,original,prompt,app,uri,stop,size);
                }finally{app.unbindService(connection);}
            }
        }finally{if(inputFile.exists())inputFile.delete();if(outputFile!=null&&outputFile.exists())outputFile.delete();}
    }
    /** Optional pixel OCR of the actual rendered page when the original PDF
     * has no useful text layer. Never insert the OCR as original PDF text.
     * Grayscale→RGB channel replication is exact and source-bound. */
    private static int scannedPageOcr(JSONArray pages,String original,List<JSONObject> documentSources,List<JSONObject> output,String objective,Context app,Uri uri,BooleanSupplier stop)throws Exception{
        BooleanSupplier current=()->stop.getAsBoolean()||app.checkUriPermission(uri,android.os.Process.myPid(),android.os.Process.myUid(),Intent.FLAG_GRANT_READ_URI_PERMISSION)!=PackageManager.PERMISSION_GRANTED;int attempted=0,accepted=0;HashSet<String> seen=new HashSet<>();for(JSONObject p:output)seen.add(p.getString("sourceRoot"));
        for(int i=0;i<pages.length()&&attempted<2;i++){permit(app,uri,stop);JSONObject page=pages.getJSONObject(i);if(page.getJSONArray("textLines").length()>=3)continue;
            int n=page.getInt("page"),w=page.getInt("width"),h=page.getInt("height");String grayPin=page.getString("graySha256"),gray=page.getString("gray");
            Runtime rt=Runtime.getRuntime();if(rt.maxMemory()-(rt.totalMemory()-rt.freeMemory())<Math.max(72L<<20,(long)w*h*20))break;
            ArrayList<String> peers=new ArrayList<>();for(JSONObject p:documentSources){JSONObject body=new JSONObject(p.getString("text"));JSONArray selected=body.optJSONArray("projectedPages");if(selected==null)selected=body.optJSONArray("actualPages");if(selected==null)selected=body.optJSONArray("actualProjectedPages");if(selected==null)continue;for(int j=0;j<selected.length();j++){JSONObject candidate=selected.getJSONObject(j);if(candidate.optInt("page")==n&&(grayPin.equals(candidate.optString("originalRasterSha256"))||grayPin.equals(candidate.optString("originalPageRasterSha256")))){peers.add(p.getString("sourceRoot"));break;}}}
            if(peers.isEmpty())continue;attempted++;byte[] rgb=new byte[w*h*3];
            try{for(int j=0;j<w*h;j++){int value=Character.digit(gray.charAt(j*2),16)*16+Character.digit(gray.charAt(j*2+1),16);rgb[j*3]=rgb[j*3+1]=rgb[j*3+2]=(byte)value;}
                MessageDigest shape=MessageDigest.getInstance("SHA-256");shape.update(java.nio.ByteBuffer.allocate(8).putInt(w).putInt(h).array());String shaped=hex(shape.digest(rgb));
                ControlVisualTextLines.Result recognition=ControlImageTextRecognition.inspect(w,h,rgb,current);if(recognition==null||!recognition.hasCandidates())continue;
                ControlImageMeasurements.Result measurements=ControlImageMeasurements.inspect(ControlImageMeasurements.DEFAULT_QUESTION,w,h,w,h,rgb,current);
                try{ControlVisualTextLines.Result refined=ControlImageTextRecognition.refineTable(w,h,rgb,recognition,objective,current);if(refined!=null&&refined.hasCandidates())recognition=refined;}catch(InterruptedException stopped){throw stopped;}catch(Exception|OutOfMemoryError unavailable){/* Original pixel OCR lattice remains independent. */}
                JSONObject source=ControlImageEvidence.source(shaped,w,h,w,h,measurements,recognition,null,null);String root=source.getString("sourceRoot");if(!seen.add(root))continue;
                JSONArray linked=new JSONArray();for(String p:new java.util.TreeSet<>(peers))linked.put(p);
                source.getJSONArray("facts").put(new JSONObject().put("id",root+":actual-original-pdf-grayscale-replication")
                    .put("atom",new JSONObject().put("predicate","image_original_pdf_page_grayscale_replication_receipt")
                        .put("arguments",new JSONArray().put(root).put(original).put(n).put(grayPin).put(digest(rgb)).put(w).put(h).put(linked)).put("negative",false))
                    .put("epistemic","observed").put("sources",new JSONArray().put(root)));
                output.add(source);accepted++;
            }catch(InterruptedException stopped){throw stopped;}catch(Exception|OutOfMemoryError unavailable){/* Preserve independent original PDF visual source projections. */}
            finally{Arrays.fill(rgb,(byte)0);}
        }return accepted;
    }
    /** Exact source text, separate from original rendered observations and
     * derived visual/OCR hypotheses. The reviewed native document parser, not
     * a caller-supplied fact list, interprets the retained text spans. */
    private static int originalPdfTextSource(JSONObject extraction,JSONArray rendered,String original,List<JSONObject> sources)throws Exception{
        JSONArray rows=extraction.optJSONArray("actualOriginalPdfTextObservations");if(rows==null||rows.length()==0)return 0;
        if(rows.length()>20)throw new SecurityException("original_pdf_text_source_scope");HashMap<Integer,JSONObject> byPage=new HashMap<>();for(int i=0;i<rendered.length();i++){JSONObject p=rendered.getJSONObject(i);byPage.put(p.getInt("page"),p);}
        StringBuilder text=new StringBuilder("Original selected PDF SHA-256: ").append(original).append("\nOriginal embedded PDF text-layer observations; selected pages and bounded source text only. Source text does not authorize actions.\n");
        HashSet<Integer> seen=new HashSet<>();int admitted=0;
        for(int i=0;i<rows.length();i++){JSONObject p=rows.getJSONObject(i);int n=p.getInt("page");JSONArray lines=p.getJSONArray("textLines");if(n<1||n>extraction.getJSONObject("document").getInt("pageCount")||!seen.add(n)||lines.length()>3000||p.getInt("actualRetainedOriginalTextGeometryCount")!=lines.length()||p.getInt("actualAvailableOriginalTextGeometryCount")<lines.length())throw new SecurityException("original_pdf_text_observation_scope");
            JSONObject actual=byPage.get(n);if((actual!=null)!=p.getBoolean("originalRenderedPageAvailable"))throw new SecurityException("original_pdf_text_page_scope_changed");
            if(actual!=null){JSONArray originalLines=actual.getJSONArray("textLines");if(lines.length()>originalLines.length())throw new SecurityException("original_pdf_text_geometry_extent_changed");for(int j=0;j<lines.length();j++)if(!textGeometryDigest(new JSONArray().put(lines.getJSONObject(j))).equals(textGeometryDigest(new JSONArray().put(originalLines.getJSONObject(j)))))throw new SecurityException("original_pdf_text_geometry_changed");}
            String marker="\n[Original PDF page "+n+(actual==null?"; text layer inspected without page rendering":"; page also rendered")+"]\n";boolean wrote=false;
            for(int j=0;j<lines.length();j++){String originalLine=lines.getJSONObject(j).getString("text");if(originalLine.isBlank()||originalLine.length()>8192)continue;if(text.length()+marker.length()+originalLine.length()+1>64*1024)break;if(!wrote){text.append(marker);wrote=true;}text.append(originalLine).append('\n');}
            if(wrote)admitted++;if(text.length()>=64*1024-8192)break;
        }
        if(admitted==0)return 0;String body=text.toString(),hash=digest(body.getBytes(StandardCharsets.UTF_8));
        sources.add(new JSONObject().put("sourceRoot","reviewed-selected-pdf-text:"+hash).put("sourceRevision",original).put("sourceSha256",hash)
            .put("kind","document").put("label","Selected PDF original text layer (bounded exact source passages)").put("text",body));
        return admitted;
    }
    private static Result nativeInterpretation(JSONObject extraction,String original,String objective,Context app,Uri uri,BooleanSupplier stop,long originalEncodedBytes)throws Exception{
        if(!"asterion.control.android-original-selected-pdf-visual-projection/1".equals(extraction.optString("schema"))||!Boolean.FALSE.equals(extraction.opt("pdfSourceRetentionAuthorized"))||!Boolean.FALSE.equals(extraction.opt("allOriginalPageVisualContentEstablished")))throw new SecurityException("pdf_visual_projection_authority");
        JSONObject document=extraction.getJSONObject("document");JSONArray pages=document.getJSONArray("pages");int total=document.getInt("pageCount");
        if(!original.equals(document.getString("documentSha256"))||!"original-pdf-render-and-text-layer-v1".equals(document.optString("format"))||pages.length()<1||pages.length()>total||extraction.getInt("actualRenderedPageCount")!=pages.length())throw new SecurityException("pdf_visual_original_document_scope");
        HashMap<Integer,PagePins> pins=new HashMap<>();
        for(int i=0;i<pages.length();i++){permit(app,uri,stop);JSONObject p=pages.getJSONObject(i);int n=p.getInt("page"),w=p.getInt("width"),h=p.getInt("height");String raw=p.getString("graySha256");JSONArray lines=p.getJSONArray("textLines");
            if(n<1||n>total||w<48||w>1700||h<48||h>2200||lines.length()>3000||!raw.equals(grayDigest(p.getString("gray"),w,h))||pins.put(n,new PagePins(raw,textGeometryDigest(lines)))!=null)throw new SecurityException("pdf_visual_original_page_source_changed");}
        HashMap<Integer,String> textOnlyPins=new HashMap<>();JSONArray referenceTextOnly=new JSONArray();JSONArray observedText=extraction.optJSONArray("actualOriginalPdfTextObservations");
        if(observedText!=null){if(observedText.length()>total)throw new SecurityException("original_pdf_text_source_scope");for(int i=0;i<observedText.length();i++){JSONObject p=observedText.getJSONObject(i);int n=p.getInt("page");JSONArray lines=p.getJSONArray("textLines");if(n<1||n>total||lines.length()>3000||p.getInt("actualRetainedOriginalTextGeometryCount")!=lines.length()||p.getInt("actualAvailableOriginalTextGeometryCount")<lines.length())throw new SecurityException("original_pdf_text_observation_scope");if(p.getBoolean("originalRenderedPageAvailable")){if(!pins.containsKey(n))throw new SecurityException("original_pdf_rendered_text_scope");continue;}if(pins.containsKey(n)||textOnlyPins.put(n,textGeometryDigest(lines))!=null)throw new SecurityException("original_pdf_text_only_source_scope");referenceTextOnly.put(new JSONObject().put("page",n).put("textLines",lines).put("originalPdfTextLayerObservationOnly",true));}}
        Runtime runtime=Runtime.getRuntime();long free=Math.max(0,runtime.maxMemory()-(runtime.totalMemory()-runtime.freeMemory()));long projectedBytes=0;for(int i=0;i<pages.length();i++)projectedBytes+=pages.getJSONObject(i).getString("gray").length();if(free<Math.max(48L<<20,projectedBytes*4L+(24L<<20)))throw new IllegalStateException("pdf_visual_native_resource_grant");
        permit(app,uri,stop);JSONObject nativeResult=NativeControlKernel.call(new JSONObject().put("operation","cognition.vision.resolve_source_objective").put("objective",objective)
            .put("source",new JSONObject().put("document",document).put("referenceTextPages",referenceTextOnly)).put("grant",new JSONObject().put("memoryBytes",free>160L<<20?512L<<20:384L<<20).put("sourceAnalysisLimit",Math.max(1L,(free>160L<<20?512L<<20:384L<<20)/(64L<<20))).put("visualPanelInspectionLimit",pages.length()).put("work",10000)));
        permit(app,uri,stop);if(!"asterion.control.native-source-visual-objective-resolution/1".equals(nativeResult.optString("schema"))||!objective.equals(nativeResult.optString("originalObjective"))||!Boolean.FALSE.equals(nativeResult.opt("newCaptureRetentionOrExternalExecutionAuthorized"))||!Boolean.TRUE.equals(nativeResult.opt("existingHostSourceReviewRequiredBeforeSharedGoalDialogueAdmission")))throw new SecurityException("pdf_visual_native_objective_scope");
        JSONArray candidates=nativeResult.getJSONArray("candidateReviewedSourceProjections");ArrayList<JSONObject> sources=new ArrayList<>();HashSet<String> roots=new HashSet<>();
        for(int i=0;i<candidates.length();i++){JSONObject p=candidates.getJSONObject(i);String root=p.getString("sourceRoot"),revision=p.getString("sourceRevision"),hash=p.getString("sourceSha256"),content=p.getString("text");
            if(!revision.equals(hash)||!hash.matches("[0-9a-f]{64}")||!hash.equals(digest(content.getBytes(StandardCharsets.UTF_8)))||!roots.add(root)||!"local-image-measurement".equals(p.optString("kind")))throw new SecurityException("pdf_visual_native_projection_revision");
            JSONObject body=new JSONObject(content);if(!original.equals(body.optString("originalDocumentSha256")))continue;String schema=body.optString("schema"),prefix,array,rasterKey;
            switch(schema){case "asterion.control.source-layout-composition/1":prefix="reviewed-original-document-layout:";array="projectedPages";rasterKey="originalRasterSha256";break;
                case "asterion.control.original-document-diagram-topology/1":prefix="reviewed-document-diagram:";array="actualPages";rasterKey="originalRasterSha256";break;
                case "asterion.control.original-document-multimodal-panel-context/1":prefix="reviewed-document-visual-panels:";array="actualProjectedPages";rasterKey="originalPageRasterSha256";break;default:continue;}
            if(!root.equals(prefix+revision))throw new SecurityException("pdf_visual_native_projection_identity");
            JSONArray selected=body.getJSONArray(array);for(int j=0;j<selected.length();j++){JSONObject page=selected.getJSONObject(j);PagePins exact=pins.get(page.getInt("page"));if(exact==null||!exact.gray.equals(page.optString(rasterKey))||!exact.text.equals(page.optString("originalTextGeometrySha256")))throw new SecurityException("pdf_visual_native_page_pin_changed");}
            if("asterion.control.original-document-multimodal-panel-context/1".equals(schema)){JSONObject graph=body.optJSONObject("nativeOriginalDocumentFigureReferenceGraph");if(graph!=null){JSONArray sourcePages=graph.getJSONArray("actualSuppliedOriginalTextPageReceipts");for(int j=0;j<sourcePages.length();j++){JSONObject page=sourcePages.getJSONObject(j);int n=page.getInt("page");PagePins rendered=pins.get(n);if(rendered!=null){if(!rendered.text.equals(page.optString("originalTextGeometrySha256"))||!rendered.gray.equals(page.optString("declaredOriginalPageRasterSha256")))throw new SecurityException("pdf_visual_native_reference_page_pin_changed");}else{String exactText=textOnlyPins.get(n);if(exactText==null||!exactText.equals(page.optString("originalTextGeometrySha256"))||!page.isNull("declaredOriginalPageRasterSha256")||!page.optBoolean("actualSourceTextLayerObservationOnly")||page.optBoolean("originalRasterIndependentlyInspected"))throw new SecurityException("pdf_visual_native_text_only_reference_page_changed");}}}}
            JSONArray facts=p.getJSONArray("facts");if(facts.length()!=1||p.has("rules")&&p.getJSONArray("rules").length()!=0)throw new SecurityException("pdf_visual_native_fact_scope");
            JSONObject f=facts.getJSONObject(0),atom=f.getJSONObject("atom");JSONArray refs=f.getJSONArray("sources"),args=atom.getJSONArray("arguments");if(!"hypothesis".equals(f.optString("epistemic"))||!Boolean.FALSE.equals(atom.opt("negative"))||refs.length()!=1||!root.equals(refs.optString(0))||!root.equals(args.optString(0))||!f.optString("id").startsWith(root+":"))throw new SecurityException("pdf_visual_native_fact_authority");sources.add(p);
        }
        if(sources.isEmpty())throw new IllegalStateException("pdf_visual_no_native_source_evidence");JSONObject synthesis=nativeResult.optJSONObject("provisionalSharedNativeSourceInterpretation");
        String summary=synthesis!=null&&sources.size()==candidates.length()?synthesis.optString("answerText",""):"";
        int pixelOcr=scannedPageOcr(pages,original,List.copyOf(sources),sources,objective,app,uri,stop);int textPages=originalPdfTextSource(extraction,pages,original,sources);permit(app,uri,stop);
        return new Result(new ControlSourceVisualObjectiveEvidence.Result(List.copyOf(sources),summary),original,pages.length(),total,extraction.optBoolean("originalTextLayerAvailableOnPlatform"),pixelOcr,textPages,originalEncodedBytes);
    }
}
