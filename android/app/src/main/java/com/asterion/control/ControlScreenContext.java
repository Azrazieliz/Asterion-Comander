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
        record TrackingReview(Object scope,JSONObject timeline){}
        boolean trackingReviewCurrent(Object scope){return scope!=null&&authorized()==scope;}
        /** Read only the bounded aggregate intervals already extracted under
         * the separate visible tracking grant. No Accessibility/screenshot read. */
        TrackingReview reviewTracking(CaptureService.Frame exact)throws Exception{
            Tracker t=authorized();if(t==null||exact==null||CaptureService.observationSession(exact)!=this)return null;
            JSONObject v=t.timeline(SystemClock.elapsedRealtime(),exact);
            return v!=null&&authorized()==t&&CaptureService.observationSession(exact)==this?new TrackingReview(t,v):null;
        }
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
        final int nativeWidth,nativeHeight,width,height,columns,rows,encodedWidth,encodedHeight;
        final String digest;
        final double[] red=new double[TILES],green=new double[TILES],blue=new double[TILES];
        final double[] horizontal=new double[TILES],vertical=new double[TILES];
        final double meanR,meanG,meanB;
        final boolean nearBlack;

        // Same encoded raster, new clock. Copy only aggregate statistics;
        // retaining the previous sample itself would create an unbounded chain.
        Sample(Sample prior,CaptureService.Frame frame){
            encodedWidth=frame.width;encodedHeight=frame.height;
            elapsed=frame.capturedElapsedMs;wall=frame.capturedAtMs;digest=prior.digest;
            nativeWidth=prior.nativeWidth;nativeHeight=prior.nativeHeight;
            width=prior.width;height=prior.height;columns=prior.columns;rows=prior.rows;
            meanR=prior.meanR;meanG=prior.meanG;meanB=prior.meanB;nearBlack=prior.nearBlack;
            System.arraycopy(prior.red,0,red,0,TILES);
            System.arraycopy(prior.green,0,green,0,TILES);
            System.arraycopy(prior.blue,0,blue,0,TILES);
            System.arraycopy(prior.horizontal,0,horizontal,0,TILES);
            System.arraycopy(prior.vertical,0,vertical,0,TILES);
        }
        Sample(Bitmap image,CaptureService.Frame frame,String digest,boolean sparse){
            encodedWidth=frame.width;encodedHeight=frame.height;
            elapsed=frame.capturedElapsedMs;wall=frame.capturedAtMs;this.digest=digest;
            nativeWidth=frame.nativeWidth;nativeHeight=frame.nativeHeight;
            width=image.getWidth();height=image.getHeight();
            columns=sparse?Math.min(TRACK_SIDE,width):width;
            rows=sparse?Math.min(TRACK_SIDE,height):height;
            int[] counts=new int[TILES],row=new int[width];
            long rTotal=0,gTotal=0,bTotal=0;int peak=0;
            try{
                for(int iy=0;iy<rows;iy++){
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
        JSONObject timeline(long now,CaptureService.Frame explicit)throws Exception{
            Update u=latest;if(u==null||u.sample.elapsed>explicit.capturedElapsedMs||now-u.sample.elapsed<0||now-u.sample.elapsed>=FRESH_MS||u.sample.encodedWidth!=explicit.width||u.sample.encodedHeight!=explicit.height||u.sample.nativeWidth!=explicit.nativeWidth||u.sample.nativeHeight!=explicit.nativeHeight)return null;
            JSONArray intervals=new JSONArray();long first=Long.MAX_VALUE;for(Interval i:u.history){first=Math.min(first,i.start);JSONArray tiles=new JSONArray();for(int bit=0;bit<TILES;bit++)if((i.mask&(1L<<bit))!=0)tiles.put(bit);
                intervals.put(new JSONObject().put("earlierElapsedMs",i.start).put("laterElapsedMs",i.end).put("actualComparableSampleInterval",i.comparable).put("changedTileIndices",tiles).put("actualChangedTileCount",Long.bitCount(i.mask)).put("successfulExtractionWallNs",i.cost));}
            if(intervals.length()==0)return null;
            return new JSONObject().put("schema","asterion.control.consented-screen-aggregate-timeline/1").put("actualTrackingStartedElapsedMs",started).put("actualFirstRetainedIntervalElapsedMs",first).put("actualLastMeasuredElapsedMs",u.sample.elapsed).put("actualReviewedFrameElapsedMs",explicit.capturedElapsedMs).put("captureGeneration",explicit.generation).put("actualNativeWidth",explicit.nativeWidth).put("actualNativeHeight",explicit.nativeHeight).put("actualSampledGridColumns",GRID).put("actualSampledGridRows",GRID).put("actualTrackedSampleCount",u.count).put("actualSourceGapCount",u.gaps).put("retainedAggregateIntervals",intervals).put("rawRasterOrAccessibilityHistoryRetained",false).put("physicalWorldEventEstablished",false).put("newCaptureOrExternalExecutionAuthorized",false);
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

    /** No pixel values or sample chain: only already measured tile-change
     * flags and their source clocks, kept within the currently visible grant. */
    private record Interval(long start,long end,long mask,boolean comparable,long cost){}
    private static final class Update {
        final Sample sample;
        final long count,changes,mask,lastMask,lastChange,interval,gaps,samplingNs,totalSamplingNs;
        final int stable;
        final java.util.List<Interval> history;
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
            var retained=new java.util.ArrayList<Interval>();if(old!=null){int start=Math.max(0,old.history.size()-31);retained.addAll(old.history.subList(start,old.history.size()));retained.add(new Interval(old.sample.elapsed,sample.elapsed,mask,!gap,cost));}history=java.util.List.copyOf(retained);
        }
    }

    private static Sample decode(CaptureService.Frame frame,String digest){
        BitmapFactory.Options options=new BitmapFactory.Options();options.inJustDecodeBounds=true;
        BitmapFactory.decodeByteArray(frame.jpeg,0,frame.jpeg.length,options);
        if(options.outWidth<1||options.outHeight<1||options.outWidth!=frame.width||options.outHeight!=frame.height
                ||(long)options.outWidth*options.outHeight>64000000L)throw new IllegalStateException("invalid_screen_extent");
        options.inJustDecodeBounds=false;
        options.inSampleSize=1;
        while((long)((options.outWidth+options.inSampleSize-1)/options.inSampleSize)
                *((options.outHeight+options.inSampleSize-1)/options.inSampleSize)>262144)options.inSampleSize*=2;
        Bitmap pixels=BitmapFactory.decodeByteArray(frame.jpeg,0,frame.jpeg.length,options);
        if(pixels==null)throw new IllegalStateException("screen_decode_failed");
        try{return new Sample(pixels,frame,digest,false);}
        finally{pixels.recycle();}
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

    /** Explicit single sample. Never upgrade a one-shot request into tracking.
     * Re-check both grants after the asynchronous Accessibility read, including
     * duplicate frames, and never return the raw hierarchy, keyboard or identity. */
    static synchronized JSONObject observe()throws Exception{
        CaptureService.Frame frame=CaptureService.currentFrame(FRESH_MS);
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
        if(prior!=null&&(frame.capturedElapsedMs<prior.elapsed||frame.capturedElapsedMs-prior.elapsed>=FRESH_MS))
            prior=null;
        boolean identical=prior!=null&&digest.equals(prior.digest)&&prior.encodedWidth==frame.width&&
            prior.encodedHeight==frame.height&&prior.nativeWidth==frame.nativeWidth&&prior.nativeHeight==frame.nativeHeight;
        boolean repeat=identical&&frame.capturedElapsedMs==prior.elapsed;
        Sample sample=repeat?prior:identical?new Sample(prior,frame):decode(frame,digest);
        if(CaptureService.observationSession(frame)!=session)return unavailable();

        ControlAccessibilityService access=ControlAccessibilityService.active;
        JSONObject page=access==null||sample.nearBlack?null:access.visibleScreen(frame);
        if(CaptureService.observationSession(frame)!=session)return unavailable();
        JSONObject result=base();
        if(page!=null&&access==ControlAccessibilityService.active)
            result.put("text_regions",page.remove("regions")).put("accessibility",page);
        boolean comparable=sample.comparable(prior);
        JSONObject measured=new JSONObject().put("available",true).put("same_observation",repeat).put("sha256",digest)
            .put("captured_at_ms",sample.wall).put("elapsed_ms",sample.elapsed).put("generation",frame.generation)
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
        Tracker tracker=session.authorized();
        JSONObject tracking=tracker==null?null:tracker.summary(SystemClock.elapsedRealtime(),sample.elapsed);
        if(CaptureService.observationSession(frame)!=session)return unavailable();
        if(access!=ControlAccessibilityService.active)result.put("text_regions",new JSONArray())
            .put("accessibility",new JSONObject().put("available",false));
        session.previous=sample;
        return result.put("change_tracking",tracker!=null&&tracker==session.authorized()?
            tracking:new JSONObject().put("enabled",false));
    }
    /** A queued read can outlive either authorization. Re-check on the UI
     * thread before touching the window and during traversal, not just before
     * posting. A timeout cannot leave a delayed task reading a later screen. */
    static JSONObject visibleScreen(ControlAccessibilityService service,Handler main,CaptureService.Frame frame){
        AccessibleRead read=new AccessibleRead(service,frame);
        FutureTask<JSONObject> task=new FutureTask<>(read::inspect);
        try{
            if(Looper.myLooper()==main.getLooper())task.run();
            else if(!main.post(task))return null;
            return task.get(Math.max(0,read.deadline-SystemClock.elapsedRealtime()),TimeUnit.MILLISECONDS);
        }catch(InterruptedException stopped){
            Thread.currentThread().interrupt();return null;
        }catch(ExecutionException|TimeoutException|CancellationException unavailable){
            return null;
        }finally{
            read.cancelled=true;
            task.cancel(false);
            main.removeCallbacks(task);
        }
    }

    private static final class AccessibleRead {
        final ControlAccessibilityService service;
        final CaptureService.Frame frame;
        final long deadline;
        final JSONArray regions=new JSONArray();
        volatile boolean cancelled;
        int visited,window,remaining=16384;
        String pkg;
        boolean truncated;

        AccessibleRead(ControlAccessibilityService service,CaptureService.Frame frame){
            this.service=service;this.frame=frame;
            deadline=Math.min(frame.capturedElapsedMs+FRESH_MS,SystemClock.elapsedRealtime()+400L);
        }
        void check(){
            if(cancelled||SystemClock.elapsedRealtime()>=deadline||ControlAccessibilityService.active!=service||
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
