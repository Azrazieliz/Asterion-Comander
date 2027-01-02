package com.asterion.control;

import android.content.Context;
import android.content.Intent;
import android.content.pm.PackageManager;
import android.graphics.Rect;
import android.media.Image;
import android.media.MediaCodec;
import android.media.MediaCodecInfo;
import android.media.MediaExtractor;
import android.media.MediaFormat;
import android.net.Uri;
import android.os.ParcelFileDescriptor;
import android.system.Os;
import android.system.OsConstants;
import org.json.JSONArray;
import org.json.JSONObject;
import java.nio.ByteBuffer;
import java.security.MessageDigest;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.Locale;
import java.util.function.BooleanSupplier;

/** Actual owner-selected local video-file decode, never a camera or microphone
 * capture. Every decoder-delivered frame is submitted in presentation order.
 * Original file identity and decoded RGB sample identities are distinct. */
final class ControlVideoRecordingEvidence {
    private static void permit(Context app,Uri uri,BooleanSupplier cancelled)throws Exception{
        if(cancelled.getAsBoolean()||Thread.currentThread().isInterrupted())throw new InterruptedException("video_analysis_cancelled");
        if(uri==null||!"content".equals(uri.getScheme())||app.checkUriPermission(uri,android.os.Process.myPid(),android.os.Process.myUid(),Intent.FLAG_GRANT_READ_URI_PERMISSION)!=PackageManager.PERMISSION_GRANTED)
            throw new SecurityException("video_source_grant_revoked");
    }
    private static String hex(byte[] value){StringBuilder out=new StringBuilder(64);for(byte b:value)out.append(String.format(Locale.ROOT,"%02x",b&255));return out.toString();}
    private static String digest(byte[] raw)throws Exception{return hex(MessageDigest.getInstance("SHA-256").digest(raw));}
    private static String fileDigest(Context app,Uri uri,ParcelFileDescriptor source,BooleanSupplier cancelled)throws Exception{
        Os.lseek(source.getFileDescriptor(),0,OsConstants.SEEK_SET);
        MessageDigest sha=MessageDigest.getInstance("SHA-256");byte[] bytes=new byte[65536];
        try(ParcelFileDescriptor.AutoCloseInputStream input=new ParcelFileDescriptor.AutoCloseInputStream(ParcelFileDescriptor.dup(source.getFileDescriptor()))){
            for(int n;(n=input.read(bytes))!=-1;){permit(app,uri,cancelled);if(n>0)sha.update(bytes,0,n);}
        }finally{Arrays.fill(bytes,(byte)0);}
        Os.lseek(source.getFileDescriptor(),0,OsConstants.SEEK_SET);return hex(sha.digest());
    }
    private record Sample(int width,int height,long timestampUs,byte[] rgb,String sha){}
    private static boolean sameSourceSample(Sample before,Sample after){return before.width==after.width&&before.height==after.height&&before.timestampUs==after.timestampUs&&before.sha.equals(after.sha);}

    private static int clamp(double x){return (int)Math.round(Math.max(0,Math.min(255,x)));}
    private static int pixel(Image.Plane plane,int x,int y){
        ByteBuffer b=plane.getBuffer();int index=b.position()+y*plane.getRowStride()+x*plane.getPixelStride();
        if(index<0||index>=b.limit())throw new IllegalArgumentException("video_plane_layout_invalid");
        return b.get(index)&255;
    }
    private static Sample sample(Image image,long pts,MediaFormat format,int rotation,BooleanSupplier cancelled)throws Exception{
        return sample(image,pts,format,rotation,112,cancelled);
    }
    private static Sample sample(Image image,long pts,MediaFormat format,int rotation,int maxSide,BooleanSupplier cancelled)throws Exception{
        if(image.getFormat()!=android.graphics.ImageFormat.YUV_420_888||image.getPlanes().length!=3)
            throw new IllegalArgumentException("decoder_did_not_return_yuv420_raster");
        Rect crop=image.getCropRect();int width=crop.width(),height=crop.height();
        if(width<1||height<1)throw new IllegalArgumentException("empty_original_video_frame");
        double factor=Math.min(1.0,(double)maxSide/Math.max(width,height));int w=Math.max(1,(int)Math.round(width*factor)),h=Math.max(1,(int)Math.round(height*factor));
        int ow=rotation==90||rotation==270?h:w,oh=rotation==90||rotation==270?w:h;
        if(Math.min(ow,oh)<24)throw new IllegalArgumentException("recording_frame_aspect_not_supported");
        byte[] rgb=new byte[ow*oh*3];Image.Plane[] planes=image.getPlanes();
        int standard=format.containsKey(MediaFormat.KEY_COLOR_STANDARD)?format.getInteger(MediaFormat.KEY_COLOR_STANDARD):MediaFormat.COLOR_STANDARD_BT601_NTSC;
        boolean full=format.containsKey(MediaFormat.KEY_COLOR_RANGE)&&format.getInteger(MediaFormat.KEY_COLOR_RANGE)==MediaFormat.COLOR_RANGE_FULL;
        double kr=standard==MediaFormat.COLOR_STANDARD_BT709?.2126:standard==MediaFormat.COLOR_STANDARD_BT2020?.2627:.299;
        double kb=standard==MediaFormat.COLOR_STANDARD_BT709?.0722:standard==MediaFormat.COLOR_STANDARD_BT2020?.0593:.114;double kg=1-kr-kb;
        boolean finished=false;
        try{
            for(int y=0;y<h;y++){if(cancelled.getAsBoolean())throw new InterruptedException("video_analysis_cancelled");
                int py=crop.top+Math.min(height-1,(int)(((long)y*height+height/2)/h));
                for(int x=0;x<w;x++){
                    int px=crop.left+Math.min(width-1,(int)(((long)x*width+width/2)/w));
                    double luminance=pixel(planes[0],px,py),u=pixel(planes[1],px/2,py/2)-128,v=pixel(planes[2],px/2,py/2)-128;
                    if(!full){luminance=(luminance-16)*255/219;u*=255./224;v*=255./224;}
                    double r=luminance+2*(1-kr)*v,b=luminance+2*(1-kb)*u,g=luminance-2*kb*(1-kb)/kg*u-2*kr*(1-kr)/kg*v;
                    int ox=x,oy=y;if(rotation==90){ox=h-1-y;oy=x;}else if(rotation==180){ox=w-1-x;oy=h-1-y;}else if(rotation==270){ox=y;oy=w-1-x;}
                    int at=(oy*ow+ox)*3;rgb[at]=(byte)clamp(r);rgb[at+1]=(byte)clamp(g);rgb[at+2]=(byte)clamp(b);
                }
            }
            Sample result=new Sample(ow,oh,pts,rgb,digest(rgb));finished=true;return result;
        }finally{if(!finished)Arrays.fill(rgb,(byte)0);}
    }
    private static JSONObject submit(String root,long first,ArrayList<Sample> frames,JSONObject checkpoint,boolean last,long decoded,BooleanSupplier cancelled)throws Exception{
        if(cancelled.getAsBoolean())throw new InterruptedException("video_analysis_cancelled");
        JSONArray raster=new JSONArray();
        for(Sample sample:frames){JSONArray bytes=new JSONArray();for(byte b:sample.rgb)bytes.put(b&255);raster.put(new JSONObject().put("width",sample.width).put("height",sample.height).put("rgb",bytes));}
        JSONObject request=new JSONObject().put("operation","cognition.vision.temporal.sequence_compact").put("recordingSourceRoot",root).put("firstOrdinal",first).put("frames",raster)
            .put("grant",new JSONObject().put("memoryBytes",224L<<20).put("patchSearchRadius",12).put("patchComparisons",1800000));
        if(checkpoint!=null)request.put("checkpoint",checkpoint);
        if(last)request.put("endOfDecodedRecording",true).put("actualDecodedFrameCount",decoded);
        JSONObject result=NativeControlKernel.callAuthenticatedContinuation(request);
        if(cancelled.getAsBoolean())throw new InterruptedException("video_analysis_cancelled");
        if(!"asterion.control.compact-temporal-recording-analysis/1".equals(result.opt("schema"))||!root.equals(result.optString("recordingSourceRoot"))||
            !Boolean.FALSE.equals(result.opt("externalModel"))||!Boolean.FALSE.equals(result.opt("externalEffectsAuthorized"))||
            result.optLong("comparedOriginalFrameCount")!=first+frames.size()||result.optBoolean("allDeclaredFramesCompared")!=last)
            throw new IllegalStateException("native_recording_extent_not_verified");
        JSONObject receipt=result.getJSONObject("segmentReceipt");JSONArray hashes=receipt.getJSONArray("originalFrameHashes");
        if(receipt.getLong("firstOrdinal")!=first||receipt.getLong("lastOrdinal")!=first+frames.size()-1||hashes.length()!=frames.size()||
            !result.optString("segmentReceiptSha256").matches("[a-f0-9]{64}")||!result.optString("traceDigest").matches("[a-f0-9]{64}"))throw new SecurityException("native_recording_segment_receipt_changed");
        for(int i=0;i<frames.size();i++)if(!frames.get(i).sha.equals(hashes.optString(i)))throw new SecurityException("native_recording_raster_pin_mismatch");
        return result;
    }
    private static void collect(JSONObject result,ArrayList<JSONObject> tracks,JSONArray receipts)throws Exception{
        JSONObject segment=result.getJSONObject("segmentReceipt");
        receipts.put(new JSONObject().put("firstOrdinal",segment.getLong("firstOrdinal")).put("lastOrdinal",segment.getLong("lastOrdinal"))
            .put("segmentReceiptSha256",result.getString("segmentReceiptSha256")).put("traceDigest",result.getString("traceDigest")));
        JSONArray closed=segment.getJSONArray("closedTracks");
        for(int i=0;i<closed.length();i++){
            JSONObject row=closed.getJSONObject(i);
            // Adapt immediately materialized trajectory detail to the real
            // process memory grant. Counts and exact segment-chain receipts
            // still cover all frames, including unmaterialized details.
            long available=Runtime.getRuntime().maxMemory()-(Runtime.getRuntime().totalMemory()-Runtime.getRuntime().freeMemory());
            if(available>16L*1024*1024)tracks.add(row);
        }
    }
    /** Keep a few actual decoded high-detail source windows without retaining
     * the whole recording or re-decoding it. The original all-frame temporal
     * path remains independent and covers the entire decoder stream. */
    private static final class SemanticSamples implements AutoCloseable{
        private static final class Window{
            final long triggerOrdinal,triggerPts;
            final String lowerRasterPin,priorLowerRasterPin,reason;final long priorLowerOrdinal;
            final ControlVideoSourceAttention.Signal signal;
            double priority;final boolean anchor;boolean focused;int attempts;JSONObject terminalReceipt;
            final ArrayList<ControlSourceVisualObjectiveEvidence.Frame> frames=new ArrayList<>();
            Window(long ordinal,long pts,String rasterPin,String priorPin,long priorOrdinal,String reason,ControlVideoSourceAttention.Signal signal,double priority,boolean anchor){triggerOrdinal=ordinal;triggerPts=pts;lowerRasterPin=rasterPin;priorLowerRasterPin=priorPin;priorLowerOrdinal=priorOrdinal;this.reason=reason;this.signal=signal;this.priority=priority;this.anchor=anchor;}
            void clear(){for(var f:frames)Arrays.fill(f.rgb(),(byte)0);frames.clear();}
        }
        final ArrayList<Window> windows=new ArrayList<>();
        private final ControlVideoSourceAttention attention=new ControlVideoSourceAttention();
        final boolean enabled;
        final Long objectiveTimeUs,objectiveFrame;
        long firstPts=Long.MIN_VALUE,duration=-1,nextUnknownWindow=16;
        int knownWindow=0;String lastLowerPin=null;long lastLowerOrdinal=-1;
        private record Eye(long ordinal,long pts,String lowerPin,String priorPin,long priorOrdinal,ControlVideoSourceAttention.Signal signal){}
        private final java.util.ArrayDeque<Eye> recent=new java.util.ArrayDeque<>();
        Window active;
        SemanticSamples(String objective){enabled=objective!=null&&!objective.isBlank();String q=enabled?objective.toLowerCase(java.util.Locale.ROOT):"";
            Long time=null,frame=null;try{java.util.regex.Matcher m=java.util.regex.Pattern.compile("(?:at|around|near)\\s+(\\d{1,5})(?::(\\d{2})|(\\s*(?:s|sec|seconds)\\b))").matcher(q);if(m.find())time=(m.group(2)==null?Long.parseLong(m.group(1)):Long.parseLong(m.group(1))*60+Long.parseLong(m.group(2)))*1000000L;
                m=java.util.regex.Pattern.compile("\\bframe\\s+(\\d{1,9})\\b").matcher(q);if(m.find())frame=Long.parseLong(m.group(1));}catch(NumberFormatException ignored){}
            objectiveTimeUs=time;objectiveFrame=frame;
        }
        void duration(long duration){this.duration=duration;}
        boolean select(long ordinal,long pts,Sample lower){if(!enabled)return false;if(firstPts==Long.MIN_VALUE)firstPts=pts;
            String priorPin=lastLowerPin;long priorOrdinal=lastLowerOrdinal;ControlVideoSourceAttention.Signal signal=attention.observe(lower.rgb,lower.width,lower.height);lastLowerPin=lower.sha;lastLowerOrdinal=ordinal;
            recent.addLast(new Eye(ordinal,pts,lower.sha,priorPin,priorOrdinal,signal));while(recent.size()>4)recent.removeFirst();
            if(active!=null&&active.attempts<4){active.attempts++;return true;}if(active!=null&&active.frames.isEmpty())windows.remove(active);active=null;
            boolean first=windows.isEmpty()&&ordinal<4;
            // Do not mark a time request as satisfied by selection alone:
            // actual high-detail acquisition may fail or later be displaced.
            boolean explicit=!focusRetained()&&focusMatches(ordinal,pts);
            String reason="";double priority=0;
            if(first){reason="initial-original-source-context";priority=3.;}
            else if(explicit){reason="explicit-original-objective-source-time-focus";priority=2.;}
            else if(signal.salient()){reason="actual-source-appearance-change-attention-candidate";priority=0.75+signal.composite();}
            else if(duration>0){double[] targets={.33,.75};if(knownWindow<targets.length&&pts-firstPts>=duration*targets[knownWindow]){knownWindow++;reason="bounded-chronological-source-coverage";priority=0.25+0.03*knownWindow;}}
            else if(ordinal>=nextUnknownWindow){nextUnknownWindow=Math.max(ordinal+8,nextUnknownWindow>Long.MAX_VALUE/2?Long.MAX_VALUE:nextUnknownWindow*2);reason="bounded-adaptive-chronological-source-coverage";priority=0.25;}
            if(reason.isEmpty())return false;
            if(windows.size()>=3){Window weakest=null;for(Window w:windows)if(!w.anchor&&!w.focused&&(weakest==null||w.priority<weakest.priority))weakest=w;if(weakest==null||!explicit&&priority<=weakest.priority)return false;windows.remove(weakest);weakest.clear();}
            Window next=new Window(ordinal,pts,lower.sha,priorPin,priorOrdinal,reason,signal,priority,first);next.attempts=1;windows.add(next);active=next;return true;
        }
        private boolean focusMatches(long ordinal,long pts){
            return objectiveFrame!=null&&ordinal==objectiveFrame||objectiveTimeUs!=null&&pts>=firstPts&&pts-firstPts>=objectiveTimeUs&&pts-firstPts-objectiveTimeUs<=500000L;
        }
        void add(long ordinal,Sample sample){if(active==null){Arrays.fill(sample.rgb,(byte)0);return;}active.frames.add(new ControlSourceVisualObjectiveEvidence.Frame(ordinal,sample.timestampUs,sample.width,sample.height,sample.rgb,sample.sha));
            if(focusMatches(ordinal,sample.timestampUs)){active.focused=true;active.priority=Math.max(active.priority,2.);}}
        boolean contains(long ordinal){for(Window w:windows)for(var f:w.frames)if(f.ordinal()==ordinal)return true;return false;}
        long preferredTextOrdinal(){long best=-1,delta=Long.MAX_VALUE;for(Window w:windows)for(var f:w.frames)if(focusMatches(f.ordinal(),f.presentationUs())){
            long d=objectiveFrame!=null&&f.ordinal()==objectiveFrame?0:Math.abs(f.presentationUs()-firstPts-objectiveTimeUs);if(d<delta){delta=d;best=f.ordinal();}}return best;}
        /** A fourth bounded window is reserved for actual terminal source
         * coverage, irrespective of how much earlier appearance changes. */
        boolean terminal(ArrayList<ControlSourceVisualObjectiveEvidence.Frame> frames,ArrayList<Sample> exactLow,long first,String original)throws Exception{
            if(frames.size()!=exactLow.size()||frames.size()<2)return false;
            Eye trigger=null;for(Eye e:recent)if(e.ordinal()==first){trigger=e;break;}
            if(trigger==null||!trigger.lowerPin().equals(exactLow.get(0).sha))return false;
            JSONArray matched=new JSONArray();ArrayList<ControlSourceVisualObjectiveEvidence.Frame> missing=new ArrayList<>();
            for(int i=0;i<frames.size();i++){var f=frames.get(i);Sample low=exactLow.get(i);if(f.ordinal()!=first+i||f.presentationUs()!=low.timestampUs)return false;
                matched.put(new JSONObject().put("originalDecodedFrameOrdinal",first+i).put("originalPresentationTimeUs",low.timestampUs).put("actualFirstPassLowDetailRasterSha256",low.sha).put("actualFirstPassLowDetailWidth",low.width).put("actualFirstPassLowDetailHeight",low.height));
                if(!contains(f.ordinal()))missing.add(f);}
            if(missing.isEmpty())return false;
            Window tail=new Window(trigger.ordinal(),trigger.pts(),trigger.lowerPin(),trigger.priorPin(),trigger.priorOrdinal(),"actual-original-terminal-source-window",trigger.signal(),3.,true);
            tail.terminalReceipt=new JSONObject().put("schema","asterion.control.exact-terminal-recording-source-reobservation/1").put("actualReopenedOriginalEncodedFileSha256",original).put("actualReobservedDecoderEndOfStream",true)
                .put("actualReobservedOriginalLowDetailSuffixMatched",matched).put("newCaptureOrExternalExecutionAuthorized",false);
            tail.frames.addAll(missing);windows.add(tail);for(var f:missing)frames.remove(f);return true;
        }
        ArrayList<ControlSourceVisualObjectiveEvidence.Frame> frames(){ArrayList<ControlSourceVisualObjectiveEvidence.Frame> out=new ArrayList<>();for(Window w:windows)out.addAll(w.frames);out.sort(java.util.Comparator.comparingLong(ControlSourceVisualObjectiveEvidence.Frame::ordinal));return out;}
        long preferredAudioStart(long fallback,String objective){String q=objective.toLowerCase(java.util.Locale.ROOT);if(objectiveTimeUs!=null||objectiveFrame!=null||q.matches("(?s).*\\b(end|ending|last|later|final)\\b.*"))return fallback;Window best=null;for(Window w:windows)if(w.signal.salient()&&!w.frames.isEmpty()&&(best==null||w.priority>best.priority))best=w;return best==null?fallback:Math.max(firstPts,best.triggerPts-8000000L);}
        boolean focusRetained(){if(objectiveTimeUs==null&&objectiveFrame==null)return false;for(Window w:windows)for(var f:w.frames)if(focusMatches(f.ordinal(),f.presentationUs()))return true;return false;}
        JSONArray attentionReceipts()throws Exception{JSONArray rows=new JSONArray();ArrayList<Window> ordered=new ArrayList<>(windows);ordered.sort(java.util.Comparator.comparingLong(w->w.triggerOrdinal));for(Window w:ordered)if(!w.frames.isEmpty()){JSONArray high=workingReceipts(w.frames);rows.put(new JSONObject().put("actualOriginalDecodedTriggerOrdinal",w.triggerOrdinal).put("actualOriginalDecodedTriggerPresentationTimeUs",w.triggerPts)
                .put("actualOriginalLowDetailTriggerRasterSha256",w.lowerRasterPin).put("actualPreviousLowDetailSourceRasterSha256",w.priorLowerRasterPin==null?JSONObject.NULL:w.priorLowerRasterPin).put("actualPreviousLowDetailSourceOrdinal",w.priorLowerOrdinal<0?JSONObject.NULL:w.priorLowerOrdinal).put("actualSourceAppearanceChangeEvidence",w.signal.evidence()).put("sourceAttentionSelectionReason",w.reason)
                .put("uncalibratedSourceAttentionPriority",w.priority).put("actualSelectedHigherDetailWindowFrameReceipts",high)
                .put("sourceSalienceNotSemanticRelevanceOrPhysicalEventEstablished",true));if(w.terminalReceipt!=null)rows.getJSONObject(rows.length()-1).put("actualTerminalOriginalSourceReobservation",w.terminalReceipt);}return rows;}
        @Override public void close(){for(Window w:windows)w.clear();windows.clear();active=null;}
    }
    /** Re-observe the actual final bounded suffix after decoder EOS.
     * Seeking to the previous synchronization point is only a way to acquire
     * pixels efficiently. Ordinals come exclusively from matching the exact
     * first-pass final low-detail raster/hash/time suffix through a new EOS.
     * A different decode, dropped frame, or changed source is not admitted. */
    private static ArrayList<ControlSourceVisualObjectiveEvidence.Frame> reobserveTerminal(Context app,Uri uri,ParcelFileDescriptor file,int track,int rotation,ArrayList<Sample> expected,long first,BooleanSupplier cancelled)throws Exception{
        record Pair(Sample low,Sample high){void clear(){Arrays.fill(low.rgb,(byte)0);Arrays.fill(high.rgb,(byte)0);}}
        ArrayList<ControlSourceVisualObjectiveEvidence.Frame> accepted=new ArrayList<>();java.util.ArrayDeque<Pair> tail=new java.util.ArrayDeque<>();
        if(expected.size()<2||(long)expected.size()*576*576*3>ProjectSourceText.availableHeap()/8)return accepted;MediaExtractor decoderSource=new MediaExtractor();MediaCodec decoder=null;boolean started=false,committed=false;
        try{
            permit(app,uri,cancelled);Os.lseek(file.getFileDescriptor(),0,OsConstants.SEEK_SET);decoderSource.setDataSource(file.getFileDescriptor());decoderSource.selectTrack(track);
            MediaFormat format=decoderSource.getTrackFormat(track);String mime=format.getString(MediaFormat.KEY_MIME);if(mime==null||!mime.startsWith("video/"))return accepted;
            long target=expected.get(0).timestampUs;decoderSource.seekTo(Math.max(0,target),MediaExtractor.SEEK_TO_PREVIOUS_SYNC);
            format.setInteger(MediaFormat.KEY_ROTATION,0);format.setInteger(MediaFormat.KEY_COLOR_FORMAT,MediaCodecInfo.CodecCapabilities.COLOR_FormatYUV420Flexible);
            decoder=MediaCodec.createDecoderByType(mime);decoder.configure(format,null,null,0);decoder.start();started=true;
            MediaFormat outputFormat=format;MediaCodec.BufferInfo info=new MediaCodec.BufferInfo();boolean inputDone=false,outputDone=false;long lastPts=Long.MIN_VALUE,lastProgress=android.os.SystemClock.elapsedRealtime();
            while(!outputDone){permit(app,uri,cancelled);
                if(!inputDone){int inputIndex=decoder.dequeueInputBuffer(10000);if(inputIndex>=0){ByteBuffer input=decoder.getInputBuffer(inputIndex);if(input==null)throw new IllegalStateException("terminal_decoder_input_unavailable");input.clear();int read=decoderSource.readSampleData(input,0);
                    if(read<0){decoder.queueInputBuffer(inputIndex,0,0,0,MediaCodec.BUFFER_FLAG_END_OF_STREAM);inputDone=true;}else{decoder.queueInputBuffer(inputIndex,0,read,decoderSource.getSampleTime(),0);decoderSource.advance();}lastProgress=android.os.SystemClock.elapsedRealtime();}}
                int out=decoder.dequeueOutputBuffer(info,10000);
                if(out==MediaCodec.INFO_OUTPUT_FORMAT_CHANGED){outputFormat=decoder.getOutputFormat();lastProgress=android.os.SystemClock.elapsedRealtime();}
                else if(out>=0){lastProgress=android.os.SystemClock.elapsedRealtime();try(Image image=decoder.getOutputImage(out)){
                    if(image!=null&&(info.flags&MediaCodec.BUFFER_FLAG_CODEC_CONFIG)==0){long pts=info.presentationTimeUs;if(pts<lastPts)return accepted;lastPts=pts;
                        if(pts>=target){
                            if(tail.size()==expected.size())tail.removeFirst().clear();
                            Sample low=sample(image,pts,outputFormat,rotation,cancelled),high=null;boolean kept=false;
                            try{high=sample(image,pts,outputFormat,rotation,576,cancelled);tail.addLast(new Pair(low,high));kept=true;}
                            finally{if(!kept){Arrays.fill(low.rgb,(byte)0);if(high!=null)Arrays.fill(high.rgb,(byte)0);}}
                        }
                    }else if(info.size>0&&(info.flags&MediaCodec.BUFFER_FLAG_CODEC_CONFIG)==0)return accepted;
                }finally{decoder.releaseOutputBuffer(out,false);}
                outputDone=(info.flags&MediaCodec.BUFFER_FLAG_END_OF_STREAM)!=0;}
                if(android.os.SystemClock.elapsedRealtime()-lastProgress>15000)throw new IllegalStateException("terminal_decoder_no_progress");
            }
            permit(app,uri,cancelled);if(tail.size()!=expected.size())return accepted;
            int index=0;for(Pair pair:tail){Sample before=expected.get(index++),after=pair.low();if(!sameSourceSample(before,after))return accepted;}
            index=0;for(Pair pair:tail){Sample h=pair.high();accepted.add(new ControlSourceVisualObjectiveEvidence.Frame(first+index++,h.timestampUs,h.width,h.height,h.rgb,h.sha));}
            committed=true;return accepted;
        }finally{
            for(Pair pair:tail){Arrays.fill(pair.low().rgb,(byte)0);if(!committed)Arrays.fill(pair.high().rgb,(byte)0);}
            if(!committed)accepted.clear();if(decoder!=null){if(started)try{decoder.stop();}catch(Exception ignored){}decoder.release();}decoderSource.release();
        }
    }
    private static JSONArray workingReceipts(java.util.List<ControlSourceVisualObjectiveEvidence.Frame> frames)throws Exception{JSONArray rows=new JSONArray();for(var f:frames)rows.put(new JSONObject().put("originalDecodedFrameOrdinal",f.ordinal()).put("originalPresentationTimeUs",f.presentationUs()).put("actualSelectedDecodedRasterWidth",f.width()).put("actualSelectedDecodedRasterHeight",f.height()).put("actualSelectedDecodedRasterSha256",f.sha()));return rows;}
    private static boolean audioObjective(String objective){if(objective==null)return false;String q=objective.toLowerCase(java.util.Locale.ROOT);return q.matches("(?s).*\\b(audio|sound|sounds|voice|voices|speech|speak|speaking|spoken|says|said|talking|dialogue|conversation|transcript|transcribe|words|heard|hear|noise|music|listen|listening|describe|summarize|happens|happened|meaning|context)\\b.*");}
    private static long audioStart(String objective,long first,long last){String q=objective.toLowerCase(java.util.Locale.ROOT);java.util.regex.Matcher m=java.util.regex.Pattern.compile("(?:at|around|near)\\s+(\\d{1,5})\\s*(?:s|sec|seconds)\\b").matcher(q);if(m.find()){try{return Math.max(first,Math.min(last,first+Long.parseLong(m.group(1))*1000000L-4000000L));}catch(NumberFormatException ignored){}}
        return q.matches("(?s).*\\b(end|ending|last|later|final)\\b.*")?Math.max(first,last-12000000L):first;
    }
    static JSONObject analyze(Context app,Uri uri,BooleanSupplier cancelled)throws Exception{return analyze(app,uri,"",cancelled);}
    static JSONObject analyze(Context app,Uri uri,String objective,BooleanSupplier cancelled)throws Exception{
        permit(app,uri,cancelled);MediaExtractor extractor=new MediaExtractor();MediaCodec codec=null;
        ArrayList<Sample> batch=new ArrayList<>();ArrayList<Long> timestamps=new ArrayList<>();ArrayList<JSONObject> tracks=new ArrayList<>();JSONArray receipts=new JSONArray();boolean started=false;SemanticSamples semantic=new SemanticSamples(objective);
        try(ParcelFileDescriptor file=app.getContentResolver().openFileDescriptor(uri,"r")){
            if(file==null)throw new IllegalArgumentException("video_source_unavailable");
            String original=fileDigest(app,uri,file,cancelled);String root="reviewed-recording:"+original;
            extractor.setDataSource(file.getFileDescriptor());int track=-1;
            for(int i=0;i<extractor.getTrackCount();i++){String mime=extractor.getTrackFormat(i).getString(MediaFormat.KEY_MIME);if(mime!=null&&mime.startsWith("video/")){if(track!=-1)throw new IllegalArgumentException("select_a_recording_with_one_video_track");track=i;}}
            if(track<0)throw new IllegalArgumentException("selected_source_has_no_video_track");
            extractor.selectTrack(track);MediaFormat source=extractor.getTrackFormat(track);String mime=source.getString(MediaFormat.KEY_MIME);if(source.containsKey(MediaFormat.KEY_DURATION))semantic.duration(source.getLong(MediaFormat.KEY_DURATION));
            int rotation=source.containsKey(MediaFormat.KEY_ROTATION)?source.getInteger(MediaFormat.KEY_ROTATION):0;
            if(rotation!=0&&rotation!=90&&rotation!=180&&rotation!=270)throw new IllegalArgumentException("unknown_video_orientation");
            source.setInteger(MediaFormat.KEY_ROTATION,0);source.setInteger(MediaFormat.KEY_COLOR_FORMAT,MediaCodecInfo.CodecCapabilities.COLOR_FormatYUV420Flexible);
            codec=MediaCodec.createDecoderByType(mime);codec.configure(source,null,null,0);codec.start();started=true;
            MediaFormat outputFormat=source;MediaCodec.BufferInfo info=new MediaCodec.BufferInfo();boolean inputDone=false,outputDone=false;
            long decoded=0,first=0,lastPts=Long.MIN_VALUE;JSONObject checkpoint=null,result=null;long lastProgress=android.os.SystemClock.elapsedRealtime();
            while(!outputDone){
                permit(app,uri,cancelled);
                if(!inputDone){int inputIndex=codec.dequeueInputBuffer(10000);if(inputIndex>=0){
                    ByteBuffer input=codec.getInputBuffer(inputIndex);if(input==null)throw new IllegalStateException("decoder_input_unavailable");
                    input.clear();int read=extractor.readSampleData(input,0);
                    if(read<0){codec.queueInputBuffer(inputIndex,0,0,0,MediaCodec.BUFFER_FLAG_END_OF_STREAM);inputDone=true;}
                    else{codec.queueInputBuffer(inputIndex,0,read,extractor.getSampleTime(),0);extractor.advance();}
                    lastProgress=android.os.SystemClock.elapsedRealtime();
                }}
                int out=codec.dequeueOutputBuffer(info,10000);
                if(out==MediaCodec.INFO_OUTPUT_FORMAT_CHANGED){outputFormat=codec.getOutputFormat();lastProgress=android.os.SystemClock.elapsedRealtime();}
                else if(out>=0){
                    lastProgress=android.os.SystemClock.elapsedRealtime();
                    try(Image image=codec.getOutputImage(out)){
                        if(image!=null&&(info.flags&MediaCodec.BUFFER_FLAG_CODEC_CONFIG)==0){
                            if(info.presentationTimeUs<lastPts)throw new IllegalStateException("decoder_presentation_order_unverified");lastPts=info.presentationTimeUs;
                            // Keep the boundary frame until a later decoded frame
                            // proves this is not the final segment.
                            if(batch.size()==4){result=submit(root,first,batch,checkpoint,false,decoded,cancelled);collect(result,tracks,receipts);checkpoint=result.getJSONObject("checkpoint");Sample carry=batch.get(batch.size()-1);for(int i=0;i<batch.size()-1;i++)Arrays.fill(batch.get(i).rgb,(byte)0);first+=batch.size()-1;batch.clear();batch.add(carry);}
                            Sample next=sample(image,info.presentationTimeUs,outputFormat,rotation,cancelled);batch.add(next);timestamps.add(info.presentationTimeUs);
                            if(semantic.select(decoded,info.presentationTimeUs,next))try{semantic.add(decoded,sample(image,info.presentationTimeUs,outputFormat,rotation,576,cancelled));}
                            catch(InterruptedException stopped){throw stopped;}catch(Exception|OutOfMemoryError unavailable){/* Independent lower-resolution all-frame source trajectory remains intact. */}
                            decoded++;
                        }else if(info.size>0&&(info.flags&MediaCodec.BUFFER_FLAG_CODEC_CONFIG)==0)throw new IllegalStateException("nonempty_decoded_frame_has_no_readable_raster");
                    }finally{codec.releaseOutputBuffer(out,false);}
                    outputDone=(info.flags&MediaCodec.BUFFER_FLAG_END_OF_STREAM)!=0;
                }
                if(android.os.SystemClock.elapsedRealtime()-lastProgress>15000)throw new IllegalStateException("video_decoder_no_progress");
            }
            if(decoded<2||batch.size()<2)throw new IllegalArgumentException("insufficient_decoded_original_frames");
            result=submit(root,first,batch,checkpoint,true,decoded,cancelled);collect(result,tracks,receipts);
            permit(app,uri,cancelled);
            JSONArray time=new JSONArray();for(Long pts:timestamps)time.put(pts);
            JSONObject summary=result.getJSONObject("temporalSummary");JSONArray materialized=new JSONArray();for(JSONObject row:tracks)materialized.put(row);
            result.put("temporalContinuity",new JSONObject().put("trackCount",summary.getLong("trackCount")).put("multiPairTrackCount",summary.getLong("multiPairTrackCount"))
                .put("ambiguousLinkCount",summary.getLong("ambiguousLinkCount")).put("directionReversalCount",summary.getLong("directionReversalCount"))
                .put("tracks",materialized).put("materializedTrackCount",materialized.length()).put("allTrackDetailMaterialized",materialized.length()==summary.getLong("trackCount"))
                .put("physicalIdentityEstablished",false).put("semanticWorldEventEstablished",false)).put("sourceSegmentReceipts",receipts);
            result.remove("checkpoint");result.remove("segmentReceipt");
            // The final actual decoded ordinal was previously not a
            // guaranteed high-detail source. Revisit only the selected file,
            // on demand when this exact final source was not already retained.
            if(semantic.enabled&&!semantic.contains(decoded-1))try{
                if(codec!=null){if(started)codec.stop();codec.release();codec=null;started=false;}
                ArrayList<ControlSourceVisualObjectiveEvidence.Frame> suffix=reobserveTerminal(app,uri,file,track,rotation,batch,first,cancelled);
                try{if(!suffix.isEmpty())semantic.terminal(suffix,batch,first,original);}
                finally{for(var f:suffix)Arrays.fill(f.rgb(),(byte)0);}
            }catch(InterruptedException stopped){throw stopped;}catch(Exception|OutOfMemoryError unavailable){/* Terminal detail remains unobserved, not substituted with a different frame. */}
            boolean audioAnalyzed=false;ArrayList<ControlSourceVisualObjectiveEvidence.Frame> selectedHighDetail=semantic.frames();
            if(selectedHighDetail.size()>=2||audioObjective(objective)&&batch.size()>=2)try{
                ArrayList<ControlSourceVisualObjectiveEvidence.Frame> chosen=new ArrayList<>(selectedHighDetail);
                if(chosen.size()<2){chosen.clear();for(int i=0;i<batch.size();i++){Sample f=batch.get(i);chosen.add(new ControlSourceVisualObjectiveEvidence.Frame(first+i,f.timestampUs,f.width,f.height,f.rgb,f.sha));}}
                // Release the already-completed video decoder before any
                // optional same-recording PCM decoding.
                if(codec!=null){if(started)codec.stop();codec.release();codec=null;started=false;}
                // OCR the actual selected source rasters before the more expensive
                // optional native semantic observer. Preserve independent source
                // text evidence if native semantic inference later abstains.
                result.put("nativeVisualObjectiveActualWorkingRasterReceipts",workingReceipts(chosen));
                if(selectedHighDetail.size()>=2)result.put("nativeVisualObjectiveSourceAttentionReceipts",semantic.attentionReceipts()).put("explicitSourceTimeFocusWindowRetained",semantic.focusRetained());
                try{JSONObject visualText=ControlRecordingVisualTextEvidence.inspect(chosen,objective,semantic.preferredTextOrdinal(),cancelled);if(visualText!=null){ControlRecordingVisualTextEvidence.validate(visualText,result.getJSONArray("nativeVisualObjectiveActualWorkingRasterReceipts"));result.put("nativeActualRecordingVisualTextCandidates",visualText);}}
                catch(InterruptedException stopped){throw stopped;}catch(Exception|OutOfMemoryError unavailable){/* No fabricated visual text; preserve independently decoded source context. */}
                ControlRecordingAudioSource.Evidence selectedAudio=null;if(audioObjective(objective))try{selectedAudio=ControlRecordingAudioSource.decode(app,uri,file,semantic.preferredAudioStart(audioStart(objective,timestamps.get(0),timestamps.get(timestamps.size()-1)),objective),cancelled);}
                catch(InterruptedException stopped){throw stopped;}catch(Exception|OutOfMemoryError unavailable){/* Preserve actual original visual source evidence. */}
                try(ControlRecordingAudioSource.Evidence audio=selectedAudio){
                    if(audio!=null&&ControlRecordingSpeechEvidence.requested(objective))try{JSONObject spoken=ControlRecordingSpeechEvidence.inspect(audio,objective,cancelled);if(spoken!=null){result.put("nativeActualRecordingSpeechCandidates",spoken).put("nativeActualRecordingAudioReceipt",audio.receipt());}}
                    catch(InterruptedException stopped){throw stopped;}catch(Exception|OutOfMemoryError unavailable){/* No fabricated transcript; preserve coarse visual/audio evidence. */}
                    ControlSourceVisualObjectiveEvidence.Result detailed=ControlSourceVisualObjectiveEvidence.inspect(chosen,root,objective,audio,cancelled);
                    JSONArray validated=new JSONArray();for(JSONObject p:detailed.sources()){validated.put(p);if(p.optString("sourceRoot").startsWith("reviewed-audiovisual-source-context:"))audioAnalyzed=true;}
                    result.put("nativeVisualObjectiveSourceProjections",validated).put("nativeVisualObjectiveProvisionalSummary",detailed.provisionalSummary())
                        .put("nativeVisualObjectiveActualWorkingRasterReceipts",workingReceipts(chosen)).put("nativeVisualObjectiveCoverage","selected actual decoded visual windows only; all-frame lower-detail trajectory remains separate")
                        .put("allFrameSemanticInterpretationEstablished",false);
                    if(audioAnalyzed&&audio!=null)result.put("nativeActualRecordingAudioReceipt",audio.receipt()).put("nativeRecordingAudioCoverage","bounded contiguous actual decoded source PCM16; coarse acoustic changes only; separately qualified native recognition candidates, if any, remain source-scoped and conditional; no music identity or causation established");
                }
            }catch(InterruptedException stopped){throw stopped;}catch(Exception|OutOfMemoryError unavailable){/* Preserve independent all-frame native temporal observations. */}
            permit(app,uri,cancelled);
            if(!original.equals(fileDigest(app,uri,file,cancelled)))throw new SecurityException("original_recording_changed_during_decode");
            return result.put("originalEncodedFileSha256",original).put("originalVideoTrack",track).put("declaredRotation",rotation)
                .put("actualDecoderEndOfStream",true).put("actualDecodedOriginalFrameCount",decoded).put("originalPresentationTimeUs",time)
                .put("rasterMethod","center-sampled-upright-yuv420-rgb; native temporal inference").put("audioAnalyzed",audioAnalyzed).put("externalEffectsAuthorized",false);
        }finally{semantic.close();for(Sample frame:batch)Arrays.fill(frame.rgb,(byte)0);if(codec!=null){if(started)try{codec.stop();}catch(Exception ignored){}codec.release();}extractor.release();}
    }
    static String describe(JSONObject result)throws Exception{
        if(!Boolean.TRUE.equals(result.opt("actualDecoderEndOfStream"))||!Boolean.TRUE.equals(result.opt("allDeclaredFramesCompared"))||
            result.optLong("actualDecodedOriginalFrameCount")!=result.optLong("comparedOriginalFrameCount"))throw new IllegalStateException("video_receipt_incomplete");
        JSONObject graph=result.getJSONObject("temporalContinuity");return "I decoded and compared "+result.getLong("actualDecodedOriginalFrameCount")+" frames from the selected recording. "+
            graph.optInt("multiPairTrackCount")+" local visual movement trajectories were supported across multiple consecutive frame pairs. "+
            graph.optLong("ambiguousLinkCount")+" competing associations remain unresolved. These are source-pixel observations and movement hypotheses, not established physical identities or interpreted real-world acts."+(result.optBoolean("audioAnalyzed",false)?" A bounded actual original decoded audio interval was analyzed for coarse source-clock acoustic changes, distinct from speech or source identity.":" Audio was not analyzed.")+(result.optJSONObject("nativeActualRecordingSpeechCandidates")!=null?" A compatible accepted native acoustic binding was considered for bounded actual recording speech spans; recognized text candidates, if any, are separate source hypotheses.":"")+(graph.optBoolean("allTrackDetailMaterialized")?"":" Detailed trajectories are partially materialized; all frame comparisons are included in the source trace.");
    }
}
