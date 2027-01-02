package com.asterion.control;

import android.Manifest;
import android.content.Context;
import android.content.pm.PackageManager;
import android.media.AudioDeviceInfo;
import android.os.Handler;
import android.os.Looper;

/**
 * Product binding for the native voice runtime. The caller owns visible capture
 * consent, actual microphone acquisition, foreground policy and device-change
 * observation. Merely creating this binding does not capture or play anything.
 * CI-040 is incomplete while native recognition/intelligibility are unqualified.
 */
final class NativeVoiceControl {
    private NativeVoiceControl() {}
    static NativeVoiceRuntime create(Context context, AudioDeviceInfo output,
            NativeVoiceRuntime.Capture capture, NativeVoiceRuntime.Listener listener) {
        Context owner = context.getApplicationContext();
        Handler main = new Handler(Looper.getMainLooper());
        NativeVoiceRuntime runtime = new NativeVoiceRuntime(new NativeVoiceKernelEngine(),
            new CanonicalDialogue(owner,null,capture,listener), capture,
            (rate, channels, maximumFrames) -> new NativeVoiceAudioTrack(rate, channels, maximumFrames, output),
            listener, action -> {
                if (!main.post(action)) throw new java.util.concurrent.RejectedExecutionException("Voice callback looper stopped");
            });
        refreshMicrophonePermission(owner, runtime);
        return runtime;
    }
    static NativeVoiceRuntime accepted(Context context,NativeVoiceKernelEngine.ActiveBinding binding,
            NativeVoiceRuntime.Capture capture,NativeVoiceRuntime.Listener listener){
        return accepted(context,binding,capture,listener,new CanonicalDialogue(context.getApplicationContext(),null,capture,listener));
    }
    static NativeVoiceRuntime accepted(Context context,NativeVoiceKernelEngine.ActiveBinding binding,
            NativeVoiceRuntime.Capture capture,NativeVoiceRuntime.Listener listener,ElysiumVoiceCandidate selected){
        return accepted(context,binding,capture,listener,new CanonicalDialogue(context.getApplicationContext(),AssistantSession.INSTANCE.conversation,capture,listener),selected);
    }
    static NativeVoiceRuntime accepted(Context context,NativeVoiceKernelEngine.ActiveBinding binding,
            NativeVoiceRuntime.Capture capture,NativeVoiceRuntime.Listener listener,NativeVoiceRuntime.Dialogue dialogue){
        return accepted(context,binding,capture,listener,dialogue,null);
    }
    static NativeVoiceRuntime accepted(Context context,NativeVoiceKernelEngine.ActiveBinding binding,
            NativeVoiceRuntime.Capture capture,NativeVoiceRuntime.Listener listener,NativeVoiceRuntime.Dialogue dialogue,ElysiumVoiceCandidate source){
        return accepted(context,binding,capture,listener,dialogue,source,false);
    }
    static NativeVoiceRuntime accepted(Context context,NativeVoiceKernelEngine.ActiveBinding binding,
            NativeVoiceRuntime.Capture capture,NativeVoiceRuntime.Listener listener,NativeVoiceRuntime.Dialogue dialogue,ElysiumVoiceCandidate source,boolean continuous){
        return accepted(context,binding,capture,listener,dialogue,source,continuous,null);
    }
    static NativeVoiceRuntime accepted(Context context,NativeVoiceKernelEngine.ActiveBinding binding,
            NativeVoiceRuntime.Capture capture,NativeVoiceRuntime.Listener listener,NativeVoiceRuntime.Dialogue dialogue,ElysiumVoiceCandidate source,boolean continuous,NativeVoiceKernelEngine.ReadingSource readings){
        Context owner=context.getApplicationContext();
        Handler main=new Handler(Looper.getMainLooper());
        NativeVoiceKernelEngine engine=NativeVoiceKernelEngine.forActiveBinding(binding).withForegroundPronunciationConsent();
        if(continuous)engine.withForegroundContinuousTiming();
        if(source!=null)engine.withExplicitSynthesisCandidate(source);
        if(readings!=null)engine.withForegroundDialogueReadings(readings);
        NativeVoiceDeviceRoute.Selection routes=capture instanceof NativeVoiceMicrophone.TurnCapture exact?exact.routes():NativeVoiceDeviceRoute.Selection.SYSTEM;routes.validate(owner);
        NativeVoiceRuntime runtime=new NativeVoiceRuntime(engine,
            dialogue,capture,(rate,channels,frames)->new NativeVoiceAudioTrack(rate,channels,frames,NativeVoiceDeviceRoute.resolve(owner,routes.output())),
            listener,action->{if(!main.post(action))throw new java.util.concurrent.RejectedExecutionException("Voice callback looper stopped");});
        refreshMicrophonePermission(owner,runtime);
        return runtime;
    }
    static NativeVoiceRuntime acceptedContinuous(Context context,NativeVoiceKernelEngine.ActiveBinding binding,
            NativeVoiceRuntime.Capture capture,NativeVoiceRuntime.Listener listener,AssistantConversation expected){
        return acceptedContinuous(context,binding,capture,listener,expected,null);
    }
    static NativeVoiceRuntime acceptedContinuous(Context context,NativeVoiceKernelEngine.ActiveBinding binding,
            NativeVoiceRuntime.Capture capture,NativeVoiceRuntime.Listener listener,AssistantConversation expected,ElysiumVoiceCandidate selected){
        if(expected==null)throw new IllegalArgumentException("Continuous voice requires one exact canonical conversation");
        return accepted(context,binding,capture,listener,new CanonicalDialogue(context.getApplicationContext(),expected,capture,listener),selected,true);
    }
    static NativeVoiceRuntime acceptedWake(Context context,NativeVoiceKernelEngine.ActiveBinding binding,
            NativeVoiceRuntime.Capture capture,NativeVoiceRuntime.Listener listener,NativeWakeGate wake){
        return acceptedWake(context,binding,capture,listener,wake,null);
    }
    static NativeVoiceRuntime acceptedWake(Context context,NativeVoiceKernelEngine.ActiveBinding binding,
            NativeVoiceRuntime.Capture capture,NativeVoiceRuntime.Listener listener,NativeWakeGate wake,ElysiumVoiceCandidate selected){
        return accepted(context,binding,capture,listener,wake.guard(new CanonicalDialogue(context.getApplicationContext(),AssistantSession.INSTANCE.conversation,null,listener)),selected);
    }
    /** Separate synthesis-only host. It cannot admit recording, microphone
     * access or a canonical dialogue; it does not request audio focus. */
    static NativeVoiceRuntime readback(NativeVoiceRuntime.Listener listener){return readback(null,null,listener);}
    static NativeVoiceRuntime readback(Context context,ControlCognitionRuntime.ReadingPin pin,NativeVoiceRuntime.Listener listener){
        return readback(context,pin,null,listener);
    }
    static NativeVoiceRuntime readback(Context context,ControlCognitionRuntime.ReadingPin pin,ElysiumVoiceCandidate selected,NativeVoiceRuntime.Listener listener){
        return readback(context,pin,selected,listener,null);
    }
    static NativeVoiceRuntime readback(Context context,ControlCognitionRuntime.ReadingPin pin,ElysiumVoiceCandidate selected,NativeVoiceRuntime.Listener listener,NativeVoiceDeviceRoute.Pin output){
        if(output!=null)NativeVoiceDeviceRoute.resolve(java.util.Objects.requireNonNull(context),output);
        Handler main=new Handler(Looper.getMainLooper());
        NativeVoiceKernelEngine engine=new NativeVoiceKernelEngine().withForegroundPronunciationConsent();
        if(selected!=null)engine.withExplicitSynthesisCandidate(selected);
        if(pin!=null){
            Context owner=java.util.Objects.requireNonNull(context).getApplicationContext();
            engine.withExplicitReadbackReadings(new NativeVoiceKernelEngine.ReadingSource(){
                private volatile ControlCognitionRuntime.ReadingLease lease;
                public org.json.JSONObject project(String text)throws Exception{
                    ControlCognitionRuntime.ReadingLease active=ControlCognitionRuntime.get(owner).readingLease(pin);
                    org.json.JSONObject projection=active.project(text);lease=active;return projection;
                }
                public void validate()throws Exception{
                    ControlCognitionRuntime.ReadingLease active=lease;
                    if(active!=null)active.validate();
                    else if(!pin.equals(ControlCognitionRuntime.selectedReadingPin(owner)))throw new SecurityException("reading_candidate_revoked");
                }
            });
        }
        return new NativeVoiceRuntime(engine,new NativeVoiceRuntime.Dialogue(){
            @Override public boolean submit(long epoch,String text,String language,Reply reply){return false;}
            @Override public void cancel(long epoch){}
        },epoch->{},(rate,channels,frames)->new NativeVoiceAudioTrack(rate,channels,frames,output==null?null:NativeVoiceDeviceRoute.resolve(context,output)),
            listener,action->{if(!main.post(action))throw new java.util.concurrent.RejectedExecutionException("Voice callback looper stopped");});
    }
    /** Call on permission result, foreground return, and observed revocation. */
    static void refreshMicrophonePermission(Context owner, NativeVoiceRuntime runtime) {
        runtime.microphonePermission(owner.checkSelfPermission(Manifest.permission.RECORD_AUDIO)
            == PackageManager.PERMISSION_GRANTED);
    }
    private static final class CanonicalDialogue implements NativeVoiceRuntime.Dialogue {
        private final VoiceNativeAssistant assistant = new VoiceNativeAssistant();
        private final Context context;
        private final AssistantConversation expected;
        private final NativeVoiceMicrophone.TurnCapture capture;
        private final CanonicalVoiceDelivery.Surface presentation;
        private NativeConversationAcousticSource.Lease acceptedSource;
        private long currentEpoch;
        private void retireAcoustic(){NativeConversationAcousticSource.Lease old=acceptedSource;acceptedSource=null;if(old!=null)old.close();}

        CanonicalDialogue(Context context,AssistantConversation expected,NativeVoiceRuntime.Capture capture,NativeVoiceRuntime.Listener listener){this.context=context;this.expected=expected;this.capture=capture instanceof NativeVoiceMicrophone.TurnCapture exact?exact:null;this.presentation=listener instanceof CanonicalVoiceDelivery.Surface visible?visible:null;}
        @Override public boolean submit(long epoch,NativeVoiceRuntime.Recognition recognition,Reply reply){
            retireAcoustic();NativeVoiceMicrophone.AcceptedPcmReceipt pcm=capture==null?null:capture.takeSourceReceipt(epoch);
            if(pcm!=null&&recognition.acquired()&&recognition.finalSegment()&&recognition.nativeSource()!=null)acceptedSource=new NativeConversationAcousticSource.Lease(pcm,recognition);
            return submit(epoch,recognition.transcript(),recognition.language(),reply);
        }
        @Override public boolean submit(long epoch,String text,String language,Reply reply){
            if (Looper.myLooper() != Looper.getMainLooper()) throw new IllegalStateException("Dialogue main thread required");
            if(expected!=null&&AssistantSession.INSTANCE.conversation!=expected){retireAcoustic();reply.failed("conversation_changed");return true;}
            currentEpoch = epoch;
            boolean submitted=assistant.submit(context,text,language,acceptedSource,new VoiceNativeAssistant.Listener() {
                @Override public void accepted() {}
                @Override public boolean wantsPresentation(){return presentation!=null;}
                @Override public boolean presented(CanonicalVoiceDelivery.Presentation actual){return currentEpoch==epoch&&presentation!=null&&presentation.presentCanonical(epoch,actual);}
                @Override public void presentationOnly(){if(currentEpoch!=epoch)return;currentEpoch=0;retireAcoustic();reply.presentationOnly();}
                @Override public void completed(String answer, boolean reviewRequired) {
                    completed(answer,reviewRequired,"",null,false);
                }
                @Override public void completed(String answer,boolean reviewRequired,String nativeLanguage,String exactExpression,boolean objectiveFulfilled){
                    if (currentEpoch != epoch) return;
                    currentEpoch = 0;retireAcoustic();
                    // This is an ordinary canonical proposal awaiting owner review,
                    // not a transport failure and never permission to execute it.
                    if (reviewRequired) reply.reviewRequired();
                    else {
                        // VoiceNativeAssistant has already selected the
                        // exact current speakable native surface. Rewriting
                        // it here would break its semantic expression pin.
                        String prose=answer;
                        if(VoiceReplyPolicy.hasSpeechText(prose))reply.complete(prose,nativeLanguage,AssistantNativeSpeech.expressionForText(exactExpression,prose),objectiveFulfilled);
                        else reply.failed("no_speakable_response");
                    }
                }
                @Override public void failed(String reason) {
                    if (currentEpoch != epoch) return;
                    currentEpoch = 0;retireAcoustic();reply.failed(reason);
                }
            });
            if(!submitted){currentEpoch=0;retireAcoustic();}return submitted;
        }
        @Override public void cancel(long epoch) {
            if (currentEpoch != epoch) return;
            currentEpoch = 0;retireAcoustic();assistant.interrupt();
        }
    }
}
