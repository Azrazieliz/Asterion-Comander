package com.asterion.control;

import android.graphics.Bitmap;
import android.graphics.BitmapFactory;
import android.graphics.Rect;
import android.os.Build;
import android.os.Handler;
import android.os.Looper;
import android.os.SystemClock;
import android.view.accessibility.AccessibilityNodeInfo;
import android.view.accessibility.AccessibilityWindowInfo;
import org.json.JSONArray;
import org.json.JSONObject;
import java.security.MessageDigest;
import java.util.Arrays;
import java.util.concurrent.CancellationException;
import java.util.concurrent.ExecutionException;
import java.util.concurrent.FutureTask;
import java.util.concurrent.TimeUnit;
import java.util.concurrent.TimeoutException;
import java.util.function.BooleanSupplier;

/** Local measurements only. No OCR, identification, translation or pixel uploads. */
final class ControlScreenContext {
    static final long FRESH_MS=2500, NOTICE_LEASE_MS=1500;
    private static final int GRID=8, TILES=GRID*GRID, TRACK_SIDE=64;
    private static final double CHANGE=.08;
    private ControlScreenContext(){}

    /** One grant AND raster generation. Discarded by CaptureService on stop/resize.
     * Access to previous is serialized by observe(); a tracker has a single capture
     * thread writer and publishes immutable measurements to that reader. Neither
     * retains a Frame, Bitmap, accessibility tree, text, or a chain of samples. */
    static final class Session {
        final long generation;
        private Sample previous;
        private volatile Tracker tracker;

        Session(long generation){this.generation=generation;}
        // The visibility heartbeat runs on the main thread. A stalled/lost
        // callback cannot silently keep the capture worker observing forever.
        private volatile long visibleUntil;
        private Tracker authorized(){
            Tracker current=tracker;
            return current!=null&&SystemClock.elapsedRealtime()<visibleUntil&&current==tracker?current:null;
        }
        boolean tracking(){return authorized()!=null;}
        void setTracking(boolean enable,long now){
            if(!enable){visibleUntil=0;tracker=null;return;}
            if(tracker==null||now>=visibleUntil)tracker=new Tracker(now);
            visibleUntil=now+NOTICE_LEASE_MS;
        }
        void preview(Bitmap preview,CaptureService.Frame frame,int captureIntervalMs){
            Tracker current=authorized();
            if(current!=null&&frame.generation==generation&&frame.fresh(SystemClock.elapsedRealtime(),FRESH_MS))
                current.offer(preview,frame,captureIntervalMs);
        }
    }

    /** Mean channels plus signed half-tile luminance moments. A hue change
     * needn't change brightness, and motion needn't change a tile's mean. */
    private static final class Sample {
        final long elapsed,wall;
        final int nativeWidth,nativeHeight,width,height,columns,rows;
        final String digest;
        final double[] red=new double[TILES],green=new double[TILES],blue=new double[TILES];
        final double[] horizontal=new double[TILES],vertical=new double[TILES];
        final double meanR,meanG,meanB;
        final boolean nearBlack;
        // One bounded derived layout result, never the RGB input. A repeated
        // publication retains this result's ORIGINAL observation clock.
        JSONObject nativeObservation;
        CaptureService.ObservationLease lease;

        Sample(Bitmap image,CaptureService.Frame frame,String digest,boolean sparse){
            this(image,frame,digest,sparse,null);
        }
        Sample(Bitmap image,CaptureService.Frame frame,String digest,boolean sparse,BooleanSupplier stopped){
            elapsed=frame.capturedElapsedMs;wall=frame.capturedAtMs;this.digest=digest;
            nativeWidth=frame.nativeWidth;nativeHeight=frame.nativeHeight;
            width=image.getWidth();height=image.getHeight();
            columns=sparse?Math.min(TRACK_SIDE,width):width;
            rows=sparse?Math.min(TRACK_SIDE,height):height;
            int[] counts=new int[TILES],row=new int[width];
            long rTotal=0,gTotal=0,bTotal=0;int peak=0;
            try{
                for(int iy=0;iy<rows;iy++){
                    requireRunning(stopped);
                    int y=sparse?(2*iy+1)*height/(2*rows):iy;
                    image.getPixels(row,0,width,0,y,width,1);
                    for(int ix=0;ix<columns;ix++){
                        int x=sparse?(2*ix+1)*width/(2*columns):ix;
                        int color=row[x],r=(color>>16)&255,g=(color>>8)&255,b=color&255;
                        rTotal+=r;gTotal+=g;bTotal+=b;
                        peak=Math.max(peak,Math.max(r,Math.max(g,b)));
                        int halfX=x*GRID*2/width,halfY=y*GRID*2/height;
                        int tile=(halfY/2)*GRID+halfX/2;
                        counts[tile]++;red[tile]+=r;green[tile]+=g;blue[tile]+=b;
                        double light=.2126*r+.7152*g+.0722*b;
                        horizontal[tile]+=(halfX&1)==0?-light:light;
                        vertical[tile]+=(halfY&1)==0?-light:light;
                    }
                }
            }finally{Arrays.fill(row,0);}
            for(int i=0;i<TILES;i++){
                double scale=255.0*Math.max(counts[i],1);
                red[i]/=scale;green[i]/=scale;blue[i]/=scale;
                horizontal[i]/=scale;vertical[i]/=scale;
            }
            double n=(double)columns*rows;
            meanR=rTotal/n;meanG=gTotal/n;meanB=bTotal/n;nearBlack=peak<=3;
        }
        boolean comparable(Sample prior){
            return prior!=null&&elapsed>prior.elapsed&&nativeWidth==prior.nativeWidth&&nativeHeight==prior.nativeHeight
                &&width==prior.width&&height==prior.height&&columns==prior.columns&&rows==prior.rows;
        }
        double colorDelta(Sample p,int i){
            return Math.max(Math.abs(red[i]-p.red[i]),Math.max(Math.abs(green[i]-p.green[i]),Math.abs(blue[i]-p.blue[i])));
        }
        double motionDelta(Sample p,int i){
            return Math.max(Math.abs(horizontal[i]-p.horizontal[i]),Math.abs(vertical[i]-p.vertical[i]));
        }
        long changes(Sample prior){
            long mask=0;
            if(comparable(prior))for(int i=0;i<TILES;i++)
                if(Math.max(colorDelta(prior,i),motionDelta(prior,i))>CHANGE)mask|=1L<<i;
            return mask;
        }
        JSONArray regions(long changes,Sample prior)throws Exception{
            JSONArray out=new JSONArray();
            for(int i=0;i<TILES;i++)if((changes&(1L<<i))!=0){
                int x=i%GRID,y=i/GRID;
                JSONObject tile=new JSONObject().put("column",x).put("row",y)
                    .put("native_bounds",new JSONArray().put(edge(x,nativeWidth)).put(edge(y,nativeHeight))
                        .put(edge(x+1,nativeWidth)).put(edge(y+1,nativeHeight)));
                if(prior!=null)tile.put("max_channel_change",colorDelta(prior,i))
                    .put("spatial_luminance_change",motionDelta(prior,i))
                    .put("absolute_luminance_change",Math.abs(.2126*(red[i]-prior.red[i])
                        +.7152*(green[i]-prior.green[i])+.0722*(blue[i]-prior.blue[i])));
                out.put(tile);
            }
            return out;
        }
        private static int edge(int tile,int size){return (tile*size+GRID-1)/GRID;}
    }

    /** Bounded continuous channel. It observes only the preview borrowed by the
     * existing capture callback, never accessibility, and never starts a capture. */
    private static final class Tracker {
        final long started;
        private volatile Update latest;
        Tracker(long now){started=now;}
        void offer(Bitmap preview,CaptureService.Frame frame,int intervalMs){
            if(frame.capturedElapsedMs<=started)return; // never process a pre-consent raster
            Update old=latest;
            long cadence=Math.max(2L*intervalMs,old!=null&&old.stable>=3?1000:250);
            if(old!=null&&frame.capturedElapsedMs-old.sample.elapsed<cadence)return;
            long begin=System.nanoTime();
            Sample sample=new Sample(preview,frame,"",true);
            // Only successful extraction wall time, not CPU, energy or end-to-end latency.
            latest=new Update(sample,old,System.nanoTime()-begin);
        }
        JSONObject summary(long now,long explicitFrameElapsed)throws Exception{
            Update u=latest;
            JSONObject result=new JSONObject().put("enabled",true).put("source","sampled_preview_pixels")
                .put("continuous_accessibility",false).put("persistent_recording",false);
            if(u==null)return result.put("available",false).put("reason","awaiting_post_consent_frame");
            Sample s=u.sample;long age=now-s.elapsed;
            if(age<0||age>=FRESH_MS)return result.put("available",false).put("reason","no_recent_measurement");
            result.put("available",true).put("measured_frames",u.count).put("changed_intervals",u.changes)
                .put("captured_at_ms",s.wall).put("age_ms",age).put("sample_columns",s.columns).put("sample_rows",s.rows)
                .put("measurement_offset_ms",s.elapsed-explicitFrameElapsed)
                .put("latest_sampling_ns",u.samplingNs).put("total_sampling_ns",u.totalSamplingNs)
                .put("timing_scope","successful_preview_extraction_wall_time")
                .put("temporal_comparison_available",u.count>1&&u.interval<FRESH_MS)
                .put("measurement_gaps",u.gaps).put("latest_interval_ms",u.interval)
                .put("near_black",s.nearBlack).put("latest_changed_tiles",Long.bitCount(u.mask));
            if(u.lastMask!=0)result.put("last_change_at_ms",u.lastChange)
                .put("last_changed_regions",s.regions(u.lastMask,null));
            return result;
        }
    }

    private static final class Update {
        final Sample sample;
        final long count,changes,mask,lastMask,lastChange,interval,gaps,samplingNs,totalSamplingNs;
        final int stable;
        Update(Sample sample,Update old,long cost){
            this.sample=sample;
            if(old!=null&&!sample.comparable(old.sample))old=null;
            samplingNs=cost;
            totalSamplingNs=(old==null?0:old.totalSamplingNs)+cost;
            interval=old==null?0:sample.elapsed-old.sample.elapsed;
            boolean gap=interval>=FRESH_MS;
            // Keep aggregate work counts, but no motion claim or changed tile
            // crosses a period in which the source ceased to be fresh.
            gaps=(old==null?0:old.gaps)+(gap?1:0);
            count=old==null?1:old.count+1;
            mask=old==null||gap?0:sample.changes(old.sample);
            changes=(old==null?0:old.changes)+(mask==0?0:1);
            lastMask=mask!=0?mask:old==null||gap?0:old.lastMask;
            lastChange=mask!=0?sample.wall:old==null||gap?0:old.lastChange;
            stable=mask!=0||old==null||gap?0:Math.min(3,old.stable+1);
        }
    }

    private static Sample decode(CaptureService.Frame frame,String digest,Session session,Sample prior,BooleanSupplier stopped)throws Exception{
        requireRunning(stopped);
        BitmapFactory.Options options=new BitmapFactory.Options();options.inJustDecodeBounds=true;
        BitmapFactory.decodeByteArray(frame.jpeg,0,frame.jpeg.length,options);
        if(options.outWidth<1||options.outHeight<1||options.outWidth!=frame.width||options.outHeight!=frame.height
                ||(long)options.outWidth*options.outHeight>64000000L)throw new IllegalStateException("invalid_screen_extent");
        options.inJustDecodeBounds=false;
        options.inSampleSize=1;
        // Decode from the existing authorized frame under current process
        // headroom. Native perception pages this raster in bounded tiles;
        // a single 65k-pixel thumbnail is no longer the whole visual working set.
        Runtime runtime=Runtime.getRuntime();
        long available=Math.max(0,runtime.maxMemory()-(runtime.totalMemory()-runtime.freeMemory()));
        long admittedPixels=Math.max(16,available/32);
        while((long)((options.outWidth+options.inSampleSize-1)/options.inSampleSize)
                *((options.outHeight+options.inSampleSize-1)/options.inSampleSize)>admittedPixels)options.inSampleSize*=2;
        requireRunning(stopped);
        // Pin original pixels before preview decoding. The capture callback
        // continues using its own buffers; this explicit observation owns
        // at most one temporary snapshot, admitted against current headroom.
        int[] original=null;Bitmap pixels=null;
        try{
            long grant=Math.min(64L<<20,Math.max(0,available-(40L<<20))/2);
            if(grant>0)original=CaptureService.copyObservationRaster(frame,grant);
            requireRunning(stopped);
            pixels=BitmapFactory.decodeByteArray(frame.jpeg,0,frame.jpeg.length,options);
            if(pixels==null)throw new IllegalStateException("screen_decode_failed");
            Sample sample=new Sample(pixels,frame,digest,false,stopped);
            sample.nativeObservation=nativeObservation(pixels,original,frame,digest,session,prior,stopped);
            return sample;
        }finally{
            if(original!=null)Arrays.fill(original,0);
            if(pixels!=null)pixels.recycle();
        }
    }

    /** Borrow the existing authorized decode; do not capture another raster.
     * Rational cell centers preserve the actual sample/native coordinate map. */
    private static JSONObject nativeObservation(Bitmap pixels,int[] original,CaptureService.Frame frame,String digest,Session session,Sample prior,BooleanSupplier stopped)throws Exception{
        int width=pixels.getWidth(),height=pixels.getHeight(),divisor=1;
        while((long)((width+divisor-1)/divisor)*((height+divisor-1)/divisor)>NativeObservationTransport.MAX_PIXELS
            ||(width+divisor-1)/divisor>4096||(height+divisor-1)/divisor>4096)divisor++;
        int columns=(width+divisor-1)/divisor,rows=(height+divisor-1)/divisor;
        int[] rgb=new int[Math.multiplyExact(Math.multiplyExact(columns,rows),3)],line=new int[width];
        try{
            for(int y=0;y<rows;y++){
                if(!current(frame,session,stopped))return NativeObservationTransport.unavailable("observation_authority_revoked");
                int sourceY=(int)((2L*y+1)*height/(2L*rows));
                pixels.getPixels(line,0,width,0,sourceY,width,1);
                for(int x=0;x<columns;x++){
                    int sourceX=(int)((2L*x+1)*width/(2L*columns)),color=line[sourceX],at=(y*columns+x)*3;
                    rgb[at]=(color>>>16)&255;rgb[at+1]=(color>>>8)&255;rgb[at+2]=color&255;
                }
            }
            NativeObservationTransport.Source source=new NativeObservationTransport.Source(digest,frame.generation,
                frame.capturedElapsedMs,columns,rows,frame.nativeWidth,frame.nativeHeight);
            JSONObject previous=prior==null||prior.nativeObservation==null?null:prior.nativeObservation.optJSONObject("descriptor");
            JSONObject coarse=NativeObservationTransport.observe(source,rgb,null,previous,()->current(frame,session,stopped),
                SystemClock::elapsedRealtime,NativeControlKernel::callPerceptionHost)
                .put("captureRaster",new JSONObject().put("decodedWidth",width).put("decodedHeight",height)
                    .put("sampleWidth",columns).put("sampleHeight",rows).put("selection","rational_cell_centers")
                    .put("pixelSource","decoded_jpeg_preview"));
            if(!current(frame,session,stopped))return NativeObservationTransport.unavailable("observation_authority_revoked");
            NativeObservationTransport.Source detailed=new NativeObservationTransport.Source(digest,frame.generation,
                frame.capturedElapsedMs,frame.nativeWidth,frame.nativeHeight,frame.nativeWidth,frame.nativeHeight);
            Runtime runtime=Runtime.getRuntime();long headroom=Math.max(0,runtime.maxMemory()-(runtime.totalMemory()-runtime.freeMemory()));
            if(frame.nativeWidth>=4&&frame.nativeHeight>=4&&headroom>=(40L<<20)){
                JSONObject scene=NativeObservationTransport.observeTiles(detailed,(left,top,tileWidth,tileHeight)->{
                    if(!current(frame,session,stopped))throw new SecurityException("observation_authority_revoked");
                    int[] colors=null,channels=new int[Math.multiplyExact(Math.multiplyExact(tileWidth,tileHeight),3)];
                    try{
                        if(original==null)colors=CaptureService.copyObservationTile(frame,left,top,tileWidth,tileHeight);
                        for(int y=0;y<tileHeight;y++){
                            requireRunning(stopped);
                            int offset=original==null?y*tileWidth:(top+y)*frame.nativeWidth+left;
                            int[] src=original==null?colors:original;
                            for(int x=0;x<tileWidth;x++){
                                int color=src[offset+x],i=(y*tileWidth+x)*3;
                                channels[i]=(color>>>16)&255;channels[i+1]=(color>>>8)&255;channels[i+2]=color&255;
                            }
                        }
                        return channels;
                    }catch(Exception failure){Arrays.fill(channels,0);throw failure;}
                    finally{if(colors!=null)Arrays.fill(colors,0);}
                },()->current(frame,session,stopped),SystemClock::elapsedRealtime,NativeControlKernel::callPerceptionHost,
                    Math.min(headroom/2,64L<<20));
                scene.put("pixelSource","capture_native_raster").put("sourceIdEncoding","preview_sha256_plus_capture_clock_and_generation")
                    .put("borrowMode",original==null?"publication_bound_tiles":"one_shot_owned_snapshot");
                coarse.put("multiscaleScene",scene);
            }else coarse.put("multiscaleScene",new JSONObject().put("available",false).put("complete",false)
                .put("pixelSource","capture_native_raster").put("blocker","current_visual_memory_grant"));
            if(!current(frame,session,stopped))return NativeObservationTransport.unavailable("observation_authority_revoked");
            return coarse;
        }finally{Arrays.fill(rgb,0);Arrays.fill(line,0);}
    }

    private static JSONObject base()throws Exception{
        return new JSONObject().put("observed_at_ms",System.currentTimeMillis()).put("semantic_understanding",false)
            .put("translation_available",false).put("recording",false).put("public_upload",false)
            .put("accessible_text_is_pixel_ocr",false).put("text_regions",new JSONArray())
            .put("accessibility",new JSONObject().put("available",false));
    }
    private static JSONObject unavailable()throws Exception{
        return base().put("ok",false).put("error","A fresh, authorized screen-sharing session is required.")
            .put("pixels",new JSONObject().put("available",false).put("reason","no_fresh_authorized_capture"));
    }

    /** Only the immediately previous explicitly measured native scene may
     * enter temporal computation. Its original authority and clock remain
     * separate from the current frame; no background collection is started. */
    record PriorScene(JSONObject scene,CaptureService.ObservationLease lease){}
    static synchronized PriorScene previousScene(CaptureService.Frame frame,BooleanSupplier stopped)throws Exception{
        requireRunning(stopped);
        Session session=CaptureService.observationSession(frame);
        if(session==null)return null;
        Sample sample=session.previous;
        if(sample==null||sample.elapsed>=frame.capturedElapsedMs||sample.lease==null||!sample.lease.current()||
            sample.nativeWidth!=frame.nativeWidth||sample.nativeHeight!=frame.nativeHeight||sample.nativeObservation==null)
            return null;
        JSONObject scene=sample.nativeObservation.optJSONObject("multiscaleScene");
        if(scene==null||!scene.optBoolean("available")||!"capture_native_raster".equals(scene.optString("pixelSource")))return null;
        JSONObject copy=new JSONObject(scene.toString());
        requireRunning(stopped);
        return sample.lease.current()&&current(frame,session,stopped)?new PriorScene(copy,sample.lease):null;
    }

    /** Explicit single sample. Never upgrade a one-shot request into tracking.
     * Re-check both grants after the asynchronous Accessibility read, including
     * duplicate frames, and never return the raw hierarchy, keyboard or identity. */
    static synchronized JSONObject observe()throws Exception{
        return observe(CaptureService.currentFrame(FRESH_MS));
    }
    /** Use the caller's already authorized publication so a host-only receipt
     * can bind later interpretation to exactly the frame measured here. */
    static synchronized JSONObject observe(CaptureService.Frame frame)throws Exception{
        return observe(frame,null);
    }
    static synchronized JSONObject observe(CaptureService.Frame frame,BooleanSupplier stopped)throws Exception{
        requireRunning(stopped);
        if(frame==null)return unavailable();
        Session session=CaptureService.observationSession(frame);
        if(session==null)return unavailable();
        StringBuilder hex=new StringBuilder();
        for(byte b:MessageDigest.getInstance("SHA-256").digest(frame.jpeg))
            hex.append(String.format(java.util.Locale.ROOT,"%02x",b&255));
        String digest=hex.toString();
        Sample prior=session.previous;
        // The one-shot path has the same freshness boundary as preview
        // tracking. A new baseline must not imply changes or byte equality
        // across a delivery gap, even if the sharing generation is unchanged.
        if(prior!=null&&(prior.lease==null||!prior.lease.current()||frame.capturedElapsedMs<prior.elapsed||frame.capturedElapsedMs-prior.elapsed>=FRESH_MS))
            prior=null;
        boolean repeat=prior!=null&&frame.capturedElapsedMs==prior.elapsed&&digest.equals(prior.digest);
        Sample sample=repeat?prior:decode(frame,digest,session,prior,stopped);
        if(!current(frame,session,stopped))return unavailable();

        ControlAccessibilityService access=ControlAccessibilityService.active;
        JSONObject page=access==null||sample.nearBlack?null:access.visibleScreen(frame,stopped);
        if(!current(frame,session,stopped))return unavailable();
        JSONObject result=base();
        if(page!=null&&access==ControlAccessibilityService.active)
            result.put("text_regions",page.remove("regions")).put("accessibility",page);
        // Accessibility and decoding can outlast the first sample's separate grant.
        if(prior!=null&&(prior.lease==null||!prior.lease.current()))return unavailable();
        boolean comparable=sample.comparable(prior);
        JSONObject measured=new JSONObject().put("available",true).put("same_observation",repeat).put("sha256",digest)
            .put("captured_at_ms",sample.wall).put("generation",frame.generation)
            .put("frame_width",frame.width).put("frame_height",frame.height)
            .put("native_width",sample.nativeWidth).put("native_height",sample.nativeHeight)
            .put("sample_width",sample.width).put("sample_height",sample.height)
            .put("native_bounds_are_tile_extents",true).put("near_black",sample.nearBlack)
            .put("protected_content_status","unknown")
            .put("mean_rgb",new JSONArray().put(sample.meanR).put(sample.meanG).put(sample.meanB))
            .put("temporal_comparison_available",comparable)
            .put("changed_regions",sample.regions(sample.changes(prior),prior))
            .put("identical_encoded_bytes",prior!=null&&digest.equals(prior.digest));
        if(comparable)measured.put("comparison_interval_ms",sample.elapsed-prior.elapsed);
        result.put("ok",true).put("pixels",measured);
        if(sample.nativeObservation!=null)result.put("native_observation",new JSONObject(sample.nativeObservation.toString()))
            .put("native_observation_reused",repeat);
        Tracker tracker=session.authorized();
        JSONObject tracking=tracker==null?null:tracker.summary(SystemClock.elapsedRealtime(),sample.elapsed);
        if(!current(frame,session,stopped))return unavailable();
        if(access!=ControlAccessibilityService.active)result.put("text_regions",new JSONArray())
            .put("accessibility",new JSONObject().put("available",false));
        if(prior!=null&&!prior.lease.current())return unavailable();
        if(!repeat)sample.lease=CaptureService.observationLease(frame);
        if(sample.lease==null||!sample.lease.current())return unavailable();
        session.previous=sample;
        return result.put("change_tracking",tracker!=null&&tracker==session.authorized()?
            tracking:new JSONObject().put("enabled",false));
    }
    /** A queued read can outlive either authorization. Re-check on the UI
     * thread before touching the window and during traversal, not just before
     * posting. A timeout cannot leave a delayed task reading a later screen. */
    static JSONObject visibleScreen(ControlAccessibilityService service,Handler main,CaptureService.Frame frame){
        return visibleScreen(service,main,frame,null);
    }
    static JSONObject visibleScreen(ControlAccessibilityService service,Handler main,CaptureService.Frame frame,BooleanSupplier stopped){
        AccessibleRead read=new AccessibleRead(service,frame,stopped);
        FutureTask<JSONObject> task=new FutureTask<>(read::inspect);
        try{
            if(Looper.myLooper()==main.getLooper())task.run();
            else if(!main.post(task))return null;
            return task.get(Math.max(0,read.deadline-SystemClock.elapsedRealtime()),TimeUnit.MILLISECONDS);
        }catch(InterruptedException interrupted){
            Thread.currentThread().interrupt();return null;
        }catch(ExecutionException|TimeoutException|CancellationException unavailable){
            return null;
        }finally{
            read.cancelled=true;
            task.cancel(false);
            main.removeCallbacks(task);
        }
    }

    private static boolean stopped(BooleanSupplier stopped){
        try{return Thread.currentThread().isInterrupted()||(stopped!=null&&stopped.getAsBoolean());}
        catch(RuntimeException unavailable){return true;}
    }
    private static void requireRunning(BooleanSupplier stopped){
        if(stopped(stopped))throw new CancellationException("screen_observation_cancelled");
    }
    private static boolean current(CaptureService.Frame frame,Session session,BooleanSupplier stopped){
        return !stopped(stopped)&&CaptureService.observationSession(frame)==session;
    }

    private static final class AccessibleRead {
        final ControlAccessibilityService service;
        final CaptureService.Frame frame;
        final long deadline;
        final BooleanSupplier stopped;
        final JSONArray regions=new JSONArray();
        volatile boolean cancelled;
        int visited,window,remaining=16384;
        String pkg;
        boolean truncated;

        AccessibleRead(ControlAccessibilityService service,CaptureService.Frame frame,BooleanSupplier stopped){
            this.service=service;this.frame=frame;this.stopped=stopped;
            deadline=Math.min(frame.capturedElapsedMs+FRESH_MS,SystemClock.elapsedRealtime()+400L);
        }
        void check(){
            if(cancelled||stopped(stopped)||SystemClock.elapsedRealtime()>=deadline||ControlAccessibilityService.active!=service||
                    CaptureService.observationSession(frame)==null)throw new CancellationException();
        }
        boolean belongs(AccessibilityNodeInfo node){
            return node!=null&&node.getWindowId()==window&&node.getPackageName()!=null&&pkg.contentEquals(node.getPackageName());
        }
        boolean focused(AccessibilityNodeInfo root){
            if(!belongs(root))return false;
            AccessibilityWindowInfo active=root.getWindow();
            return active!=null&&active.getType()==AccessibilityWindowInfo.TYPE_APPLICATION&&active.isActive()&&active.isFocused();
        }
        JSONObject inspect()throws Exception{
            check();
            AccessibilityNodeInfo root=service.getRootInActiveWindow();
            check();
            if(root==null||root.getPackageName()==null)return null;
            window=root.getWindowId();pkg=root.getPackageName().toString();
            if(window<0||pkg.isEmpty()||!focused(root))return null;
            collect(root,0);
            check();
            if(!focused(service.getRootInActiveWindow()))return null;
            check();
            return new JSONObject().put("available",true).put("foreground_package",pkg).put("window_id",window)
                .put("coordinate_space","accessibility_screen").put("pixel_alignment_verified",false)
                .put("truncated",truncated).put("regions",regions);
        }
        String copy(CharSequence value){
            if(value==null)return "";
            int length=Math.min(Math.min(value.length(),2048),remaining);
            if(length<value.length()){
                truncated=true;
                if(length>0&&Character.isHighSurrogate(value.charAt(length-1)))length--;
            }
            remaining-=length;
            return value.subSequence(0,length).toString();
        }
        /** Suppress a parent's merged text too if any descendant is private,
         * invisible, from another window, or omitted by the traversal budget. */
        boolean collect(AccessibilityNodeInfo node,int depth)throws Exception{
            check();visited++;
            if(!belongs(node)||!node.isVisibleToUser()||node.isPassword()||node.isEditable()||
                    node.getInputType()!=0||(Build.VERSION.SDK_INT>=34&&node.isAccessibilityDataSensitive()))return false;
            boolean safe=true;
            for(int i=0;i<node.getChildCount();i++){
                if(visited>=250||depth>=12||remaining==0){truncated=true;return false;}
                check();
                if(!collect(node.getChild(i),depth+1))safe=false;
            }
            if(!safe)return false;
            check();
            Rect bounds=new Rect();node.getBoundsInScreen(bounds);
            if(bounds.isEmpty())return false;
            String text=copy(node.getText()),description=copy(node.getContentDescription());
            if(!text.isEmpty()||!description.isEmpty())regions.put(new JSONObject()
                .put("text",text).put("description",description).put("clickable",node.isClickable())
                .put("id",copy(node.getViewIdResourceName())).put("bounds",new JSONArray()
                    .put(bounds.left).put(bounds.top).put(bounds.right).put(bounds.bottom)));
            return true;
        }
    }
}
