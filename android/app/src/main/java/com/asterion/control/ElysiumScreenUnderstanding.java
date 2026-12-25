package com.asterion.control;

import android.content.Context;
import android.graphics.Bitmap;
import android.graphics.BitmapFactory;
import org.json.JSONArray;
import org.json.JSONObject;

import java.nio.ByteBuffer;
import java.security.MessageDigest;
import java.util.Arrays;
import java.util.UUID;
import java.util.function.BooleanSupplier;

/** One explicitly frozen, consent-bound screen preview. Elysium uses Control's
 * actual visual evidence pipeline and transient native cognition, never a
 * separate engine, saved conversation, arbitrary connector or action resolver.
 * The raster and derived source are destroyed when the overlay dialog retires. */
final class ElysiumScreenUnderstanding {
    private ElysiumScreenUnderstanding(){}
    interface Engine {JSONObject ask(JSONObject request,BooleanSupplier cancelled)throws Exception;}
    static final class Lease implements AutoCloseable {
        private final Context app;
        private final long captureSession,generation,frozenElapsed;
        private final ControlScreenContext.Session capture;
        private final int originalWidth,originalHeight,expectedWidth,expectedHeight;
        private final String frameIdentity;
        private byte[] encoded;
        private volatile boolean closed;
        private JSONObject reviewed;
        private Lease(Context app,CaptureService.Frame frame,ControlScreenContext.Session capture,long captureSession){
            this.app=app.getApplicationContext();this.capture=capture;this.captureSession=captureSession;generation=frame.generation;frozenElapsed=frame.capturedElapsedMs;
            originalWidth=frame.nativeWidth;originalHeight=frame.nativeHeight;expectedWidth=frame.width;expectedHeight=frame.height;
            frameIdentity=UUID.randomUUID().toString();encoded=frame.jpeg.clone();
        }
        boolean current(){
            if(closed||CaptureService.activeSession()!=captureSession)return false;
            CaptureService.Frame frame=CaptureService.currentFrame(ControlScreenContext.FRESH_MS);
            return frame!=null&&frame.generation==generation&&CaptureService.observationSession(frame)==capture&&!closed;
        }
        @Override public synchronized void close(){
            closed=true;if(encoded!=null){Arrays.fill(encoded,(byte)0);encoded=null;}reviewed=null;
        }
        private void check(BooleanSupplier cancelled)throws InterruptedException{
            if(cancelled.getAsBoolean()||!current())throw new InterruptedException("elysium_screen_observation_revoked");
        }
        private synchronized byte[] copyFrame(BooleanSupplier cancelled)throws InterruptedException{
            check(cancelled);if(encoded==null)throw new InterruptedException("elysium_screen_frame_retired");return encoded.clone();
        }
        private JSONObject inspect(String question,BooleanSupplier cancelled)throws Exception{
            byte[] jpeg=copyFrame(cancelled);Bitmap bitmap=null;byte[] rgb=null;int[] row=null;
            try{
                bitmap=BitmapFactory.decodeByteArray(jpeg,0,jpeg.length);
                if(bitmap==null||bitmap.getWidth()!=expectedWidth||bitmap.getHeight()!=expectedHeight||expectedWidth>ControlImageMeasurements.MAX_SIDE||expectedHeight>ControlImageMeasurements.MAX_SIDE)
                    throw new IllegalStateException("elysium_screen_preview_dimensions");
                final int w=bitmap.getWidth(),h=bitmap.getHeight();if(w<1||h<1||(long)w*h>4194304L)throw new IllegalStateException("elysium_screen_pixel_budget");
                rgb=new byte[w*h*3];row=new int[w];int peak=0;
                for(int y=0;y<h;y++){check(cancelled);bitmap.getPixels(row,0,w,0,y,w,1);for(int x=0;x<w;x++){
                    int p=row[x],at=(y*w+x)*3,r=(p>>>16)&255,g=(p>>>8)&255,b=p&255;rgb[at]=(byte)r;rgb[at+1]=(byte)g;rgb[at+2]=(byte)b;peak=Math.max(peak,Math.max(r,Math.max(g,b)));
                }}
                if(peak<=3)throw new IllegalStateException("elysium_no_visible_raster_evidence");
                MessageDigest hash=MessageDigest.getInstance("SHA-256");hash.update(ByteBuffer.allocate(8).putInt(w).putInt(h).array());
                StringBuilder hex=new StringBuilder(64);for(byte b:hash.digest(rgb))hex.append(String.format(java.util.Locale.ROOT,"%02x",b&255));
                BooleanSupplier stop=()->cancelled.getAsBoolean()||!current();
                ControlImageMeasurements.Result measurements=ControlImageMeasurements.inspect(question,originalWidth,originalHeight,w,h,rgb,stop);
                ControlVisualTextLines.Result text=null;ControlVisualIconRecognition.Result icons=null;ControlVisualLayoutModel.Result layout=null;
                try{text=ControlImageTextRecognition.inspect(w,h,rgb,stop);}catch(InterruptedException stopped){throw stopped;}catch(RuntimeException|OutOfMemoryError unavailable){}
                try{icons=ControlVisualIconAsset.inspect(app,w,h,rgb,text,stop);}catch(InterruptedException stopped){throw stopped;}catch(Exception|OutOfMemoryError unavailable){}
                try{layout=ControlVisualLayoutAsset.inspect(app,w,h,rgb,measurements,text,stop);}catch(InterruptedException stopped){throw stopped;}catch(Exception|OutOfMemoryError unavailable){}
                try{text=ControlImageTextRecognition.refineDiagramNodes(w,h,rgb,layout,text,stop);}catch(InterruptedException stopped){throw stopped;}catch(RuntimeException|OutOfMemoryError unavailable){}
                try{text=ControlImageTextRecognition.refineTable(w,h,rgb,text,question,stop);}catch(InterruptedException stopped){throw stopped;}catch(Exception|OutOfMemoryError unavailable){}
                JSONObject source=ControlImageEvidence.source(hex.toString(),originalWidth,originalHeight,w,h,measurements,text,icons,layout);
                if(ControlVisualInterfaceEvidence.applicable(question))try{ControlVisualInterfaceEvidence.append(source,w,h,rgb,measurements,stop);}
                catch(InterruptedException stopped){throw stopped;}catch(Exception|OutOfMemoryError unavailable){}
                // The same observed scene graph as Chat supplies geometric
                // relationships and bounded, source-attributed hypotheses.
                if(ControlVisualSceneEvidence.applicable(layout,question))try{
                    ControlVisualSceneEvidence.appendToReviewedSource(source,ControlVisualSceneEvidence.inspect(w,h,rgb,stop));
                }catch(InterruptedException stopped){throw stopped;}catch(Exception|OutOfMemoryError unavailable){}
                check(cancelled);return source;
            }finally{Arrays.fill(jpeg,(byte)0);if(rgb!=null)Arrays.fill(rgb,(byte)0);if(row!=null)Arrays.fill(row,0);if(bitmap!=null)bitmap.recycle();}
        }
        private JSONObject compareCurrent(BooleanSupplier cancelled)throws Exception{
            check(cancelled);CaptureService.Frame current=CaptureService.currentFrame(ControlScreenContext.FRESH_MS);
            if(current==null||current.capturedElapsedMs<=frozenElapsed||current.generation!=generation||CaptureService.observationSession(current)!=capture||CaptureService.activeSession()!=captureSession||current.width!=expectedWidth||current.height!=expectedHeight||current.jpeg==null||current.jpeg.length==0||current.jpeg.length>4*1024*1024)throw new InterruptedException("elysium_temporal_preview_unavailable");
            byte[] first=copyFrame(cancelled),second=current.jpeg.clone();
            try{check(cancelled);return ControlVisualTemporalEvidence.compare(first,second,expectedWidth,expectedHeight,()->cancelled.getAsBoolean()||!current());}
            finally{Arrays.fill(first,(byte)0);Arrays.fill(second,(byte)0);}
        }
        JSONObject ask(String question,BooleanSupplier cancelled,Engine engine)throws Exception{
            if(question==null||question.isBlank()||question.length()>6000)throw new IllegalArgumentException("elysium_screen_question");
            check(cancelled);JSONObject source;JSONArray sources=new JSONArray();
            synchronized(this){source=reviewed;}
            if(temporalObjective(question)){
                // The exact authorized original preview pair is evidence for
                // the shared native reasoner, not a separate fixed-answer path.
                JSONObject pair=compareCurrent(cancelled);check(cancelled);
                sources.put(ControlVisualTemporalEvidence.reviewedSource(pair));
                if(source!=null)sources.put(source);
            }else{
                // Analyze the actual frozen pixels, not the current dialog.
                if(source==null){source=inspect(question,cancelled);synchronized(this){check(cancelled);reviewed=source;}}
                sources.put(source);
            }
            String invocation="elysium-screen-"+UUID.randomUUID();
            JSONObject request=new JSONObject().put("operation","cognition.interact").put("objectiveId",invocation).put("requestId",invocation)
                .put("text",question).put("language","auto").put("project","Control")
                .put("conversation_id","elysium-screen:"+frameIdentity).put("reviewedSources",sources);
            JSONObject result=engine.ask(request,()->cancelled.getAsBoolean()||!current());check(cancelled);
            // The transient engine has no action resolver. A hypothesis about
            // an operation is not an observed action or a world effect.
            if(result==null||"awaiting-action".equals(result.opt("state")))return null;
            return result;
        }
    }
    static boolean temporalObjective(String question){
        String q=question==null?"":question.toLowerCase(java.util.Locale.ROOT);
        return (q.contains("changed")||q.contains("moved")||q.contains("compare"))&&(q.contains("screen")||q.contains("preview"))&&(q.contains("since")||q.contains("previous")||q.contains("current"));
    }
    static Lease capture(Context app){
        CaptureService.Frame frame=CaptureService.currentFrame(ControlScreenContext.FRESH_MS);
        if(frame==null||frame.jpeg==null||frame.jpeg.length==0||frame.jpeg.length>4*1024*1024)return null;
        long session=CaptureService.activeSession();ControlScreenContext.Session capture=CaptureService.observationSession(frame);
        if(session<=0||capture==null)return null;Lease lease=new Lease(app,frame,capture,session);
        if(!lease.current()){lease.close();return null;}return lease;
    }
}
