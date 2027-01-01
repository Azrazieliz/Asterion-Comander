package com.asterion.control;
import android.content.Context;
import android.graphics.Bitmap;
import android.graphics.BitmapFactory;
import android.os.CancellationSignal;
import java.io.File;
import java.io.FileInputStream;
import java.nio.ByteBuffer;
import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;
import java.util.Arrays;
import java.util.UUID;
import java.util.function.BooleanSupplier;
import org.json.JSONArray;
import org.json.JSONObject;

/** Exact owner-selected Nexus conventional original -> same Control visual
 * and native document mechanisms, transiently; no second source store. */
final class NexusObservedOriginalMedia {
    static final String DOCX="application/vnd.openxmlformats-officedocument.wordprocessingml.document";
    static boolean supports(String mime){return DOCX.equals(mime)||ControlOfficeSourceProjection.supports(mime)||java.util.Set.of("image/png","image/jpeg","image/webp","image/gif","image/bmp","image/x-ms-bmp","image/heif","image/heic","image/avif","image/vnd.wap.wbmp").contains(mime);}
    private NexusObservedOriginalMedia(){}
    static JSONObject ask(Context app,NexusOperationalLibraryClient.ReadLease scope,String itemId,String revision,String question,CancellationSignal stop,
                          NexusOperationalAcquisition.Reasoner reasoner,ControlNativeCognition.Kernel nativeKernel)throws Exception{
        if(question==null||question.isBlank())throw new IllegalArgumentException("exact_original_question_required");
        try(var verified=scope.read(itemId,revision,stop)){
            if(!supports(verified.item.mime))throw new SecurityException("unsupported_reviewed_original_media");JSONObject receipt=verified.evidence();BooleanSupplier cancelled=()->!scope.current(stop);
            if(ControlOfficeSourceProjection.XLSX.equals(verified.item.mime)){
                byte[] raw;try(FileInputStream in=new FileInputStream(verified.exactFile())){raw=ProjectSourceText.read(in);}try{NexusLibraryProtocol.require(raw.length==verified.item.bytes&&NexusLibraryProtocol.hash(raw).equals(verified.item.sha),"Verified original workbook changed");JSONObject actual=ControlOfficeSourceProjection.analyzeSpreadsheet(receipt.getString("sourceRoot"),raw,question,nativeKernel,cancelled);scope.requireCurrent(stop);
                    if(actual!=null)return new JSONObject().put("schema","asterion.control.nexus-source-understanding/1").put("sourceReceipt",receipt).put("officeAnalysis",actual).put("sourceReadEstablished",true).put("separateRetentionAuthorized",false).put("externalEffectsAuthorized",false);
                }finally{Arrays.fill(raw,(byte)0);}
            }
            JSONObject source=DOCX.equals(verified.item.mime)||ControlOfficeSourceProjection.supports(verified.item.mime)?document(verified,receipt,nativeKernel,cancelled):image(app,verified,question,receipt,cancelled);
            scope.requireCurrent(stop);String identity="nexus-original-media:"+UUID.randomUUID();
            JSONObject request=new JSONObject().put("text",question).put("language","auto").put("objectiveId",identity).put("requestId",identity).put("conversation_id",identity).put("project","Control").put("reviewedSources",new JSONArray().put(source));
            JSONObject result=reasoner.ask(request,cancelled);scope.requireCurrent(stop);
            JSONObject reviewed=result.optJSONObject("reviewedEvidence"),grounding=result.optJSONObject("grounding");JSONArray integrated=reviewed==null?null:reviewed.optJSONArray("sourceReceipts");JSONObject nativeReceipt=integrated==null||integrated.length()!=1?null:integrated.optJSONObject(0);
            if(!"volatile-history-disabled".equals(result.opt("retention"))||nativeReceipt==null||!source.getString("sourceRoot").equals(nativeReceipt.opt("sourceRoot"))||!source.getString("sourceRevision").equals(nativeReceipt.opt("sourceRevision"))||!source.getString("sourceSha256").equals(nativeReceipt.opt("sourceSha256"))||grounding==null||!Boolean.FALSE.equals(grounding.opt("worldEffectsExecuted")))throw new SecurityException("actual_nexus_media_reasoning_receipt_required");
            return new JSONObject().put("schema","asterion.control.nexus-source-understanding/1").put("sourceReceipt",receipt).put("actualNativeSourceReceipt",nativeReceipt).put("nativeResult",result).put("sourceReadEstablished",true).put("separateRetentionAuthorized",false).put("externalEffectsAuthorized",false);
        }
    }
    private static void check(BooleanSupplier stop)throws InterruptedException{if(stop.getAsBoolean())throw new InterruptedException("nexus_original_media_revoked");}
    private static JSONObject document(NexusOperationalLibraryClient.VerifiedSource original,JSONObject receipt,ControlNativeCognition.Kernel nativeKernel,BooleanSupplier stop)throws Exception{
        long available=ProjectSourceText.availableHeap(),grant=available/3,extent=original.item.bytes;check(stop);
        if(extent>Integer.MAX_VALUE-1||grant<Math.multiplyExact(extent,32L))throw new ProjectSourceText.ResourceLimit("original_document_projection_resource_not_admitted");
        byte[] raw;try(FileInputStream input=new FileInputStream(original.exactFile())){raw=input.readNBytes((int)extent+1);}
        try{NexusLibraryProtocol.require(raw.length==extent&&NexusLibraryProtocol.hash(raw).equals(original.item.sha),"Verified original document changed");
            if(ControlOfficeSourceProjection.supports(original.item.mime)){var observed=ControlOfficeSourceProjection.observe(receipt.getString("sourceRoot"),original.item.mime,raw,nativeKernel,stop);NexusLibraryProtocol.require(original.item.sha.equals(observed.originalSha256()),"Exact original Office projection required");receipt.put("nativeProjectionSha256",observed.textSha256()).put("fullOriginalPackageInterpreted",false);
                return new JSONObject().put("sourceRoot",receipt.getString("sourceRoot")).put("sourceRevision",original.item.revision).put("sourceSha256",observed.textSha256()).put("kind","document").put("text",observed.text()).put("label","Nexus original Office structural projection");}
            JSONArray bytes=new JSONArray();for(int i=0;i<raw.length;i++){if((i&4095)==0)check(stop);bytes.put(raw[i]&255);}
            JSONObject decoded=nativeKernel.call(new JSONObject().put("operation","cognition.integration.document.read").put("mime",DOCX).put("bytes",bytes).put("sourceRoot",receipt.getString("sourceRoot")).put("sha256",original.item.sha).put("grant",new JSONObject().put("memoryBytes",grant).put("work",Math.max(10000000L,Math.multiplyExact(extent,1024L)))));
            check(stop);JSONObject projection=decoded.getJSONObject("documentSource");String text=projection.getString("sourceText"),projectionSha=NexusLibraryProtocol.hash(text.getBytes(StandardCharsets.UTF_8));
            NexusLibraryProtocol.require("observed".equals(decoded.opt("state"))&&original.item.sha.equals(decoded.opt("originalArtifactSha256"))&&projectionSha.equals(projection.opt("sourceSha256"))&&Boolean.FALSE.equals(decoded.opt("externalEffectsAuthorized")),"Exact native original document projection required");
            receipt.put("nativeProjectionSha256",projectionSha).put("nativeProjectionCoverage",projection.opt("coverage")).put("fullOriginalPackageInterpreted",false);
            return new JSONObject().put("sourceRoot",receipt.getString("sourceRoot")).put("sourceRevision",original.item.revision).put("sourceSha256",projectionSha).put("kind","document").put("text",text).put("label","Nexus original DOCX native main-body projection");
        }finally{Arrays.fill(raw,(byte)0);}
    }
    private static JSONObject image(Context app,NexusOperationalLibraryClient.VerifiedSource original,String question,JSONObject receipt,BooleanSupplier stop)throws Exception{
        File file=original.exactFile();check(stop);try(FileInputStream input=new FileInputStream(file)){NexusVerifiedStream.verify(input,original.item.bytes,original.item.sha,()->check(stop));}
        BitmapFactory.Options bounds=new BitmapFactory.Options();bounds.inJustDecodeBounds=true;BitmapFactory.decodeFile(file.getAbsolutePath(),bounds);int ow=bounds.outWidth,oh=bounds.outHeight;
        if(ow<1||oh<1)throw new IllegalStateException("unknown_original_image_dimensions");int sampling=1;
        long budget=ProjectSourceText.availableHeap()/3;
        for(;;){long sw=(ow+(long)sampling-1)/sampling,sh=(oh+(long)sampling-1)/sampling;
            if(sw<=ControlImageMeasurements.MAX_SIDE&&sh<=ControlImageMeasurements.MAX_SIDE&&sw*sh<=budget/12)break;
            if(sampling>=Math.max(ow,oh)||sampling>Integer.MAX_VALUE/2)throw new ProjectSourceText.ResourceLimit("original_image_sample_resource_not_admitted");
            sampling*=2;
        }
        BitmapFactory.Options options=new BitmapFactory.Options();options.inSampleSize=sampling;options.inPreferredConfig=Bitmap.Config.ARGB_8888;Bitmap bitmap=BitmapFactory.decodeFile(file.getAbsolutePath(),options);if(bitmap==null)throw new IllegalStateException("verified_image_decode_unavailable");byte[] rgb=null;int[] row=null;
        try{int w=bitmap.getWidth(),h=bitmap.getHeight();if(w<1||h<1||w>ow||h>oh||w>ControlImageMeasurements.MAX_SIDE||h>ControlImageMeasurements.MAX_SIDE)throw new SecurityException("sample_dimensions_invalid");rgb=new byte[Math.multiplyExact(Math.multiplyExact(w,h),3)];row=new int[w];
            for(int y=0;y<h;y++){check(stop);bitmap.getPixels(row,0,w,0,y,w,1);for(int x=0;x<w;x++){int pixel=row[x],at=(y*w+x)*3;rgb[at]=(byte)(pixel>>>16);rgb[at+1]=(byte)(pixel>>>8);rgb[at+2]=(byte)pixel;}}
            MessageDigest hash=MessageDigest.getInstance("SHA-256");hash.update(ByteBuffer.allocate(8).putInt(w).putInt(h).array());String pin=NexusLibraryProtocol.hex(hash.digest(rgb));ControlImageMeasurements.Result measurements=ControlImageMeasurements.inspect(question,ow,oh,w,h,rgb,stop);
            ControlVisualTextLines.Result text=null;ControlVisualIconRecognition.Result icons=null;ControlVisualLayoutModel.Result layout=null;
            try{text=ControlImageTextRecognition.inspect(w,h,rgb,stop);}catch(InterruptedException stopped){throw stopped;}catch(RuntimeException|OutOfMemoryError unavailable){}
            try{icons=ControlVisualIconAsset.inspect(app,w,h,rgb,text,stop);}catch(InterruptedException stopped){throw stopped;}catch(Exception|OutOfMemoryError unavailable){}
            try{layout=ControlVisualLayoutAsset.inspect(app,w,h,rgb,measurements,text,stop);}catch(InterruptedException stopped){throw stopped;}catch(Exception|OutOfMemoryError unavailable){}
            try{text=ControlImageTextRecognition.refineDiagramNodes(w,h,rgb,layout,text,stop);}catch(InterruptedException stopped){throw stopped;}catch(RuntimeException|OutOfMemoryError unavailable){}
            try{text=ControlImageTextRecognition.refineTable(w,h,rgb,text,question,stop);}catch(InterruptedException stopped){throw stopped;}catch(Exception|OutOfMemoryError unavailable){}
            JSONObject evidence=ControlImageEvidence.source(pin,ow,oh,w,h,measurements,text,icons,layout);
            if(ControlVisualInterfaceEvidence.applicable(question))try{ControlVisualInterfaceEvidence.append(evidence,w,h,rgb,measurements,stop);}catch(InterruptedException stopped){throw stopped;}catch(Exception|OutOfMemoryError unavailable){}
            if(ControlVisualSceneEvidence.applicable(layout,question))try{ControlVisualSceneEvidence.appendToReviewedSource(evidence,ControlVisualSceneEvidence.inspect(w,h,rgb,stop));}catch(InterruptedException stopped){throw stopped;}catch(Exception|OutOfMemoryError unavailable){}
            check(stop);try(FileInputStream input=new FileInputStream(file)){NexusVerifiedStream.verify(input,original.item.bytes,original.item.sha,()->check(stop));}receipt.put("nativeRasterSha256",pin).put("nativeRasterSourceRoot",evidence.getString("sourceRoot")).put("sampledWidth",w).put("sampledHeight",h).put("originalWidth",ow).put("originalHeight",oh).put("rasterObservationOnly",true).put("temporalCoverageEstablished",false);return evidence;
        }finally{if(rgb!=null)Arrays.fill(rgb,(byte)0);if(row!=null)Arrays.fill(row,0);bitmap.recycle();}
    }
}
