package com.asterion.control;

import android.Manifest;
import android.content.Context;
import android.content.pm.PackageManager;
import android.media.AudioDeviceInfo;
import android.media.AudioFormat;
import android.media.AudioManager;
import android.media.AudioRecord;
import android.media.AudioRecordingConfiguration;
import android.media.AudioTimestamp;
import android.media.MediaRecorder;
import java.util.concurrent.Executors;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.atomic.AtomicReference;
import java.util.function.BooleanSupplier;

/** Owner-initiated foreground capture for the already accepted native
 * recognition path. No platform recognizer, background capture, audio file,
 * permission prompt, voice clone or automatic listening is introduced. */
final class NativeVoiceMicrophone implements AutoCloseable {
    private static final AtomicReference<NativeVoiceMicrophone> DEVICE=new AtomicReference<>();
    private final Context context;
    private final AudioManager audio;
    private final Object gate=new Object();
    private final ExecutorService worker=Executors.newSingleThreadExecutor(r->{
        Thread t=new Thread(r,"Control accepted native microphone");t.setDaemon(true);return t;
    });
    private Session session;
    private boolean closed,uncertain;
    /** One runtime may have many strictly increasing utterance epochs. A
     * different runtime starts at epoch one again; its callbacks must never
     * acquire or stop a newer runtime's microphone reservation. */
    /** Optional exact accepted input metadata only. The sample digest is
     * computed on the already admitted PCM chunks, not on a retained audio
     * recording. Elapsed timestamps bracket host capture/acceptance rather
     * than claim a per-word acoustic clock. */
    record AcceptedAcousticSpan(long startFrame,long endExclusiveFrame,long sumSquaredPcm16Samples,int absolutePeakPcm16){}
    /** Actual device clock witness and conservative host-clock sampling bracket.
     * This is metadata only, not a retained recording or word timing. */
    record AcceptedDeviceClockAnchor(long readFrameCount,long deviceFramePosition,long deviceMonotonicNs,long hostMonotonicBeforeNs,long hostMonotonicAfterNs,long hostElapsedBeforeNs,long hostElapsedAfterNs,int deviceBufferFrames){}
    record AcceptedPcmReceipt(long epoch,String pcm16LeSha256,long frames,int rate,int channels,long openedElapsedMs,long firstAcceptedElapsedMs,long lastAcceptedElapsedMs,long closedElapsedMs,long deviceClockWitnessCount,long lastDeviceFrame,long lastDeviceMonotonicNs,String acceptanceId,String artifactSha256,String language,long bindingGeneration,java.util.List<AcceptedAcousticSpan> acousticSpans,java.util.List<AcceptedDeviceClockAnchor> deviceClockAnchors,String completionReason,String nativeTurnBoundaryReceipt){AcceptedPcmReceipt{acousticSpans=java.util.List.copyOf(acousticSpans);deviceClockAnchors=java.util.List.copyOf(deviceClockAnchors);}}
    final class TurnCapture implements NativeVoiceRuntime.Capture{
        private long retiredThrough,lastBegun;
        private final boolean sourceReceiptEnabled;
        private final NativeVoiceDeviceRoute.Selection routes;
        private AcceptedPcmReceipt sourceReceipt;
        private TurnCapture(boolean sourceReceiptEnabled,NativeVoiceDeviceRoute.Selection routes){this.sourceReceiptEnabled=sourceReceiptEnabled;this.routes=java.util.Objects.requireNonNull(routes);}
        NativeVoiceDeviceRoute.Selection routes(){return routes;}
        AcceptedPcmReceipt takeSourceReceipt(long epoch){synchronized(gate){if(sourceReceipt==null||sourceReceipt.epoch()!=epoch)return null;AcceptedPcmReceipt exact=sourceReceipt;sourceReceipt=null;return exact;}}
        void retireSourceReceipt(){synchronized(gate){sourceReceipt=null;}}
        @Override public void stop(long epoch){
            synchronized(gate){
                retiredThrough=Math.max(retiredThrough,epoch);
                if(session!=null&&session.capture==this&&session.epoch==epoch)stopLocked(session);
            }
        }
        @Override public void sourceTurnTiming(long epoch,NativeVoiceRuntime.NativeTurnTiming observation){
            synchronized(gate){Session s=session;if(s==null||s.capture!=this||s.epoch!=epoch||s.retired||s.finish||!s.nativeBoundary)return;
                s.latestNativeTiming=observation;if(observation.boundaryProposed())s.applyNativeBoundary();
                else s.pendingNativeBoundary=null;
            }
        }
        private boolean belongsTo(NativeVoiceMicrophone owner){return NativeVoiceMicrophone.this==owner;}
    }
    TurnCapture turnCapture(){return turnCapture(false);}
    TurnCapture turnCapture(boolean includeAcceptedSourceReceipt){return turnCapture(includeAcceptedSourceReceipt,NativeVoiceDeviceRoute.Selection.SYSTEM);}
    TurnCapture turnCapture(boolean includeAcceptedSourceReceipt,NativeVoiceDeviceRoute.Selection routes){routes.validate(context);return new TurnCapture(includeAcceptedSourceReceipt,routes);}
    private static final class Session{
        final NativeVoiceRuntime runtime;final long epoch;final TurnCapture capture;
        final NativeVoiceKernelEngine.ActiveBinding binding;final BooleanSupplier owner;final NativeWakeGate.Endpoint endpoint;final boolean nativeBoundary;
        volatile boolean retired,finish;
        NativeVoiceRuntime.NativeTurnTiming latestNativeTiming,pendingNativeBoundary;String completionReason,nativeTurnBoundaryReceipt;
        AudioRecord record;int route=-1,bufferFrames;long readFrames,lastDeviceFrame=-1,lastDeviceTime=-1;
        final java.security.MessageDigest acceptedDigest;long acceptedFrames,openedElapsed=-1,firstAcceptedElapsed=-1,lastAcceptedElapsed=-1,deviceClockWitnesses;String completedSourceDigest;
        final java.util.ArrayList<AcceptedAcousticSpan> acousticSpans=new java.util.ArrayList<>();final java.util.ArrayList<AcceptedDeviceClockAnchor> acousticClockAnchors=new java.util.ArrayList<>();AcceptedDeviceClockAnchor latestAcousticAnchor;long spanStart,spanFrames,spanSquared;int spanPeak;
        private static java.security.MessageDigest digest(){try{return java.security.MessageDigest.getInstance("SHA-256");}catch(java.security.NoSuchAlgorithmException unavailable){throw new IllegalStateException(unavailable);}}
        void observeAccepted(long first,short[] pcm){if(acceptedDigest==null)return;if(first!=acceptedFrames||pcm.length%binding.channels()!=0)throw new IllegalStateException("accepted_pcm_source_clock_changed");long elapsed=android.os.SystemClock.elapsedRealtime();if(firstAcceptedElapsed<0)firstAcceptedElapsed=elapsed;lastAcceptedElapsed=elapsed;int channels=binding.channels(),extent=Math.max(1,binding.rate()/5);for(int i=0;i<pcm.length;i+=channels){for(int k=0;k<channels;k++){short v=pcm[i+k];acceptedDigest.update((byte)v);acceptedDigest.update((byte)(v>>>8));int magnitude=Math.abs((int)v);spanSquared+=(long)v*v;spanPeak=Math.max(spanPeak,magnitude);}spanFrames++;if(spanFrames==extent)sealAcousticSpan();}acceptedFrames=Math.addExact(acceptedFrames,pcm.length/channels);if(pendingNativeBoundary!=null)applyNativeBoundary();}
        void applyNativeBoundary(){
            NativeVoiceRuntime.NativeTurnTiming candidate=latestNativeTiming;if(candidate==null||!candidate.boundaryProposed()||finish)return;
            long through=candidate.acceptedSourceFrames();
            if(through>acceptedFrames){pendingNativeBoundary=candidate;return;}
            // A queued old proposal cannot close a substantially newer
            // capture. Native continues observing and emits fresh proposals.
            if(acceptedFrames-through>Math.max(1,binding.rate()/12)){pendingNativeBoundary=null;return;}
            pendingNativeBoundary=null;completionReason="native-acoustic-boundary-proposal";nativeTurnBoundaryReceipt=candidate.exactReceipt();finish=true;
        }
        void sealAcousticSpan(){if(spanFrames==0)return;acousticSpans.add(new AcceptedAcousticSpan(spanStart,spanStart+spanFrames,spanSquared,spanPeak));spanStart+=spanFrames;spanFrames=0;spanSquared=0;spanPeak=0;}
        void observeClockAnchor(AcceptedDeviceClockAnchor a){if(acceptedDigest==null)return;if(latestAcousticAnchor!=null&&(a.deviceFramePosition()<=latestAcousticAnchor.deviceFramePosition()||a.deviceMonotonicNs()<=latestAcousticAnchor.deviceMonotonicNs()||a.readFrameCount()<latestAcousticAnchor.readFrameCount()))return;latestAcousticAnchor=a;if(acousticClockAnchors.isEmpty()||a.deviceFramePosition()>acousticClockAnchors.get(acousticClockAnchors.size()-1).deviceFramePosition()+Math.max(1,binding.rate()/2)){if(acousticClockAnchors.size()>=30)acousticClockAnchors.remove(1);acousticClockAnchors.add(a);}}
        java.util.List<AcceptedDeviceClockAnchor> finalClockAnchors(long count){var out=new java.util.ArrayList<AcceptedDeviceClockAnchor>();for(var a:acousticClockAnchors)if(a.readFrameCount()<=count)out.add(a);var x=latestAcousticAnchor;if(x!=null&&x.readFrameCount()<=count&&(out.isEmpty()||x.deviceFramePosition()>out.get(out.size()-1).deviceFramePosition()))out.add(x);return out;}
        void completeSource(long frames){if(acceptedDigest==null||frames<=0||frames!=acceptedFrames||openedElapsed<0||firstAcceptedElapsed<openedElapsed||lastAcceptedElapsed<firstAcceptedElapsed)return;sealAcousticSpan();StringBuilder hex=new StringBuilder();for(byte b:acceptedDigest.digest())hex.append(String.format(java.util.Locale.ROOT,"%02x",b&255));completedSourceDigest=hex.toString();}
        Session(TurnCapture capture,NativeVoiceRuntime runtime,long epoch,NativeVoiceKernelEngine.ActiveBinding binding,BooleanSupplier owner,boolean detectEnd){
            nativeBoundary=detectEnd&&capture.sourceReceiptEnabled&&runtime.sourceTurnTimingSupported();endpoint=detectEnd&&!nativeBoundary?new NativeWakeGate.Endpoint(binding.rate(),binding.channels()):null;
            this.capture=capture;this.runtime=runtime;this.epoch=epoch;this.binding=binding;this.owner=owner;acceptedDigest=capture.sourceReceiptEnabled?digest():null;
        }
    }
    NativeVoiceMicrophone(Context owner){context=owner.getApplicationContext();audio=context.getSystemService(AudioManager.class);}
    static boolean permission(Context owner){
        return owner.checkSelfPermission(Manifest.permission.RECORD_AUDIO)==PackageManager.PERMISSION_GRANTED;
    }
    private static final String MIC_OFF="native_foreground_microphone_off";
    static boolean ownerEnabled(Context owner){
        try{return !owner.getSharedPreferences(ElysiumOverlayService.PREFERENCES,Context.MODE_PRIVATE).getBoolean(MIC_OFF,true);}
        catch(RuntimeException unavailable){return false;}
    }
    static boolean setOwnerEnabled(Context owner,boolean enabled){
        try{return owner.getSharedPreferences(ElysiumOverlayService.PREFERENCES,Context.MODE_PRIVATE)
            .edit().putBoolean(MIC_OFF,!enabled).commit();}
        catch(RuntimeException unavailable){return false;}
    }
    static boolean available(Context owner){
        try{
            AudioManager audio=owner.getSystemService(AudioManager.class);
            return ownerEnabled(owner)&&permission(owner)&&audio!=null&&!audio.isMicrophoneMute()&&VoiceDialogueService.active==null&&
                VoiceDialogueService.nativeOwnerRoute(owner);
        }catch(RuntimeException unavailable){return false;}
    }
    private void ownerCheck(Session s){
        if(s.retired||!s.owner.getAsBoolean()||!available(context))
            throw new SecurityException("Microphone authority or owner voice route ended");
    }
    void begin(TurnCapture capture,NativeVoiceRuntime runtime,long epoch,NativeVoiceKernelEngine.ActiveBinding binding,BooleanSupplier owner,boolean detectEnd){
        if(capture==null||!capture.belongsTo(this))throw new SecurityException("Capture runtime identity required");
        capture.routes.validate(context);
        Session s=new Session(capture,runtime,epoch,binding,owner,detectEnd);
        synchronized(gate){
            if(epoch<=capture.retiredThrough||epoch<=capture.lastBegun||closed||uncertain||session!=null||!DEVICE.compareAndSet(null,this))
                throw new IllegalStateException("Another microphone generation or an unconfirmed stop is present");
            capture.lastBegun=epoch;capture.sourceReceipt=null;session=s;
            try{worker.execute(()->run(s));}
            catch(RuntimeException rejected){session=null;DEVICE.compareAndSet(this,null);throw rejected;}
        }
    }
    boolean canBegin(){synchronized(gate){return !closed&&!uncertain&&session==null&&DEVICE.get()==null;}}
    boolean stopUnconfirmed(){synchronized(gate){return uncertain;}}
    void finish(long epoch){
        synchronized(gate){if(session!=null&&session.epoch==epoch&&!session.retired&&session.record!=null){session.completionReason="explicit-owner-finish";session.nativeTurnBoundaryReceipt=null;session.finish=true;}}
    }
    private void open(Session s)throws Exception{
        ownerCheck(s);
        int rate=s.binding.rate(),channels=s.binding.channels(),mask=channels==1?AudioFormat.CHANNEL_IN_MONO:AudioFormat.CHANNEL_IN_STEREO;
        int minimum=AudioRecord.getMinBufferSize(rate,mask,AudioFormat.ENCODING_PCM_16BIT);
        if(minimum<=0)throw new IllegalStateException("Exact accepted microphone profile unavailable");
        int bytes=Math.max(minimum,Math.multiplyExact(Math.multiplyExact(rate,channels),2)/5);
        AudioRecord created=new AudioRecord.Builder().setAudioSource(MediaRecorder.AudioSource.VOICE_RECOGNITION)
            .setAudioFormat(new AudioFormat.Builder().setSampleRate(rate).setEncoding(AudioFormat.ENCODING_PCM_16BIT).setChannelMask(mask).build())
            .setBufferSizeInBytes(bytes).build();
        boolean handedOff=false;
        try{
            synchronized(gate){
                // Stop during device construction must win before recording.
                ownerCheck(s);if(closed||session!=s||s.retired)throw new SecurityException("Capture generation retired");
                if(created.getState()!=AudioRecord.STATE_INITIALIZED||created.getSampleRate()!=rate||
                    created.getChannelCount()!=channels||created.getAudioFormat()!=AudioFormat.ENCODING_PCM_16BIT)
                    throw new IllegalStateException("Android changed the admitted source PCM profile");
                AudioDeviceInfo preferred=NativeVoiceDeviceRoute.resolve(context,s.capture.routes.input());
                if(preferred!=null&&!created.setPreferredDevice(preferred))throw new IllegalStateException("Selected microphone unavailable");
                s.record=created;handedOff=true;
                s.bufferFrames=created.getBufferSizeInFrames();
                if(s.bufferFrames<=0)throw new IllegalStateException("Unknown microphone buffer extent");
                created.startRecording();
                if(created.getRecordingState()!=AudioRecord.RECORDSTATE_RECORDING)
                    throw new IllegalStateException("Microphone did not enter recording state");
                s.openedElapsed=android.os.SystemClock.elapsedRealtime();
            }
        }finally{if(!handedOff)created.release();}
    }
    private void verifyLocked(Session s,boolean requireRoute){
        AudioRecord r=s.record;
        if(session!=s||s.retired||r==null||r.getRecordingState()!=AudioRecord.RECORDSTATE_RECORDING)
            throw new IllegalStateException("Microphone generation ended");
        AudioRecordingConfiguration config=r.getActiveRecordingConfiguration();
        if(config!=null&&config.isClientSilenced())throw new SecurityException("Android silenced this recording");
        AudioDeviceInfo device=r.getRoutedDevice();
        if(device==null){
            if(requireRoute||s.route!=-1)throw new IllegalStateException("Microphone route unavailable");
        }else{
            if(s.capture.routes.input()!=null&&!s.capture.routes.input().matches(device))throw new IllegalStateException("Selected microphone route changed");
            int id=device.getId();
            if(s.route!=-1&&s.route!=id)throw new IllegalStateException("Microphone route changed");
            s.route=id;
        }
    }
    private void clockLocked(Session s){
        AudioTimestamp timestamp=new AudioTimestamp();
        long monoBefore=System.nanoTime(),elapsedBefore=android.os.SystemClock.elapsedRealtimeNanos();
        if(s.record.getTimestamp(timestamp,AudioTimestamp.TIMEBASE_MONOTONIC)!=AudioRecord.SUCCESS)
            return; // unavailable clock is not measured completeness
        long elapsedAfter=android.os.SystemClock.elapsedRealtimeNanos(),monoAfter=System.nanoTime();
        long frame=timestamp.framePosition,nanos=timestamp.nanoTime;
        if(frame<0||nanos<=0||s.lastDeviceFrame>frame||s.lastDeviceTime>nanos)
            throw new IllegalStateException("Microphone device clock reset");
        // When Android reports a frame clock, a lead exceeding its entire
        // buffer indicates that the received source frames cannot be claimed
        // contiguous. Missing timestamps never become synthetic PCM.
        if(frame-s.readFrames>s.bufferFrames)
            throw new IllegalStateException("Microphone source clock exceeded its retained device buffer");
        s.lastDeviceFrame=frame;s.lastDeviceTime=nanos;s.deviceClockWitnesses++;
        if(s.acceptedDigest!=null&&monoAfter>=monoBefore&&elapsedAfter>=elapsedBefore&&nanos<=monoAfter&&s.bufferFrames>0&&s.bufferFrames<=s.binding.rate()*2L&&Math.abs(frame-s.readFrames)<=s.bufferFrames)s.observeClockAnchor(new AcceptedDeviceClockAnchor(s.readFrames,frame,nanos,monoBefore,monoAfter,elapsedBefore,elapsedAfter,s.bufferFrames));
    }
    private void run(Session s){
        try{
            while(!s.retired&&!s.runtime.captureReady(s.epoch)){
                ownerCheck(s);
                NativeVoiceRuntime.Status status=s.runtime.status();
                if(status.epoch()!=s.epoch||status.state()!=NativeVoiceRuntime.State.LISTENING)return;
                Thread.sleep(5);
            }
            if(s.retired)return;
            ownerCheck(s);open(s);
            if(s.capture.routes.input()!=null){
                // No PCM is admitted while Android settles the explicitly selected device.
                long until=android.os.SystemClock.elapsedRealtime()+350;
                while(true){ownerCheck(s);synchronized(gate){verifyLocked(s,false);if(s.route!=-1)break;}
                    if(android.os.SystemClock.elapsedRealtime()>=until)throw new IllegalStateException("Selected microphone route not established");Thread.sleep(10);}
            }
            if(!s.runtime.captureStarted(s.epoch))return;
            NativeVoiceInputPump.Result result=NativeVoiceInputPump.run(new NativeVoiceInputPump.Source(){
                @Override public void verify(){
                    ownerCheck(s);synchronized(gate){verifyLocked(s,false);}
                }
                @Override public int read(short[] out,int count){
                    ownerCheck(s);
                    synchronized(gate){
                        verifyLocked(s,false);
                        int read=s.record.read(out,0,count,AudioRecord.READ_NON_BLOCKING);
                        if(read>0){
                            verifyLocked(s,true);
                            if(read%s.binding.channels()!=0)throw new IllegalStateException("Partial device PCM frame");
                            s.readFrames=Math.addExact(s.readFrames,read/s.binding.channels());clockLocked(s);
                        }
                        return read;
                    }
                }
            },(first,pcm)->{
                if(!s.runtime.input(s.epoch,first,pcm))return false;
                if(s.acceptedDigest!=null){synchronized(gate){if(session!=s||s.retired)return false;s.observeAccepted(first,pcm);}}
                // Inspect original samples only after this exact chunk was
                // accepted. Backpressure retries never double-count time.
                if(s.endpoint!=null&&s.endpoint.accept(pcm)){s.completionReason="existing-host-utterance-endpoint";s.finish=true;}
                return true;
            },s.binding.rate(),s.binding.channels(),
                Math.multiplyExact(s.endpoint==null&&!s.nativeBoundary?s.binding.maximumSeconds():Math.min(30L,s.binding.maximumSeconds()),s.binding.rate()),s.bufferFrames,
                ()->s.retired,()->s.finish,System::nanoTime,()->Thread.sleep(2));
            if(result.outcome()!=NativeVoiceInputPump.Outcome.RETIRED&&!s.retired){
                ownerCheck(s);
                // End from an owner gesture or the explicitly armed utterance
                // detector. The model's absolute source extent remains binding.
                if(result.outcome()==NativeVoiceInputPump.Outcome.OWNER_FINISHED){synchronized(gate){if(session==s&&!s.retired)s.completeSource(result.frames());}}
                s.runtime.finishInput(s.epoch,result.outcome()!=NativeVoiceInputPump.Outcome.OWNER_FINISHED);
            }
        }catch(InterruptedException stopped){
            Thread.currentThread().interrupt();if(!s.retired)s.runtime.captureAborted(s.epoch,"capture_interrupted");
        }catch(Exception|LinkageError failure){
            if(!s.retired)s.runtime.captureAborted(s.epoch,failure instanceof SecurityException?"capture_authority_ended":
                "capture_device_or_clock_failed");
        }finally{
            try{synchronized(gate){if(session==s)stopLocked(s);}}
            catch(RuntimeException failure){s.runtime.captureAborted(s.epoch,"capture_stop_failed");}
        }
    }
    private void stopLocked(Session s){
            if(session!=s)return;s.retired=true;
            s.capture.retiredThrough=Math.max(s.capture.retiredThrough,s.epoch);
            AudioRecord record=s.record;
            if(record!=null){
                try{
                    if(record.getRecordingState()==AudioRecord.RECORDSTATE_RECORDING)record.stop();
                    if(record.getRecordingState()!=AudioRecord.RECORDSTATE_STOPPED)
                        throw new IllegalStateException("Microphone stop unconfirmed");
                    record.release();s.record=null;
                }catch(RuntimeException failure){
                    // Keep the reservation and exact device reference for
                    // a later explicit Stop retry; do not allow another open.
                    uncertain=true;throw new IllegalStateException("Microphone stop unconfirmed",failure);
                }
            }
            if(s.completedSourceDigest!=null&&s.capture.sourceReceiptEnabled){long closedAt=android.os.SystemClock.elapsedRealtime();if(closedAt>=s.lastAcceptedElapsed){
                s.capture.sourceReceipt=new AcceptedPcmReceipt(s.epoch,s.completedSourceDigest,s.acceptedFrames,s.binding.rate(),s.binding.channels(),s.openedElapsed,s.firstAcceptedElapsed,s.lastAcceptedElapsed,closedAt,s.deviceClockWitnesses,s.lastDeviceFrame,s.lastDeviceTime,s.binding.id(),s.binding.artifact(),s.binding.language(),s.binding.generation(),s.acousticSpans,s.finalClockAnchors(s.acceptedFrames),s.completionReason==null?"explicit-owner-finish":s.completionReason,s.nativeTurnBoundaryReceipt);}}
            uncertain=false;session=null;DEVICE.compareAndSet(this,null);
    }
    @Override public void close(){
        try{synchronized(gate){closed=true;if(session!=null)stopLocked(session);}}
        finally{worker.shutdownNow();}
    }
}
