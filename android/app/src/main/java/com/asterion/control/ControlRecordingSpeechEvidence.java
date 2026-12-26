package com.asterion.control;

import org.json.JSONArray;
import org.json.JSONObject;
import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.List;
import java.util.Locale;
import java.util.function.BooleanSupplier;

/** Recognize only actual already authorized selected-recording PCM using the
 * currently accepted owned native acoustic binding, if compatible. No new
 * microphone, platform speech service, model activation, playback, or action
 * dispatch. The resulting local source text is a recognition hypothesis. */
final class ControlRecordingSpeechEvidence {
    private record Span(int start,int end,boolean boundedByMeasuredQuietOrSourceEdge){}
    static boolean requested(String objective){String q=objective==null?"":objective.toLowerCase(Locale.ROOT);return q.matches("(?s).*\\b(speech|spoken|speaking|says|said|talking|dialogue|conversation|transcript|transcribe|words|voice|voices)\\b.*");}
    private static void stop(BooleanSupplier cancelled)throws InterruptedException{if(cancelled.getAsBoolean()||Thread.currentThread().isInterrupted())throw new InterruptedException("selected_recording_speech_source_revoked");}
    private static String hash(byte[] bytes,int from,int end)throws Exception{MessageDigest d=MessageDigest.getInstance("SHA-256");d.update(bytes,from,end-from);StringBuilder b=new StringBuilder();for(byte v:d.digest())b.append(String.format(Locale.ROOT,"%02x",v&255));return b.toString();}
    private static short pcm(byte[] raw,int index){return (short)(((raw[index+1]&255)<<8)|(raw[index]&255));}
    private static boolean current(NativeVoiceKernelEngine.ActiveBinding b){try{return b.equals(NativeVoiceKernelEngine.activeBinding());}catch(Exception unavailable){return false;}}
    /** Actual short-window energy and hysteresis mark conservative speech-like
     * active spans; this does not assert that a sound is speech. No synthetic
     * padding, skipped sample insertion, or arbitrary splitting of long speech. */
    private static List<Span> spans(ControlRecordingAudioSource.Evidence audio,int maximumFrames,BooleanSupplier cancelled)throws Exception{
        int rate=audio.rate(),channels=audio.channels(),count=audio.sampleFrames(),step=Math.max(1,rate/50);int n=(count+step-1)/step;double[] energies=new double[n];for(int i=0;i<n;i++){stop(cancelled);int a=i*step,z=Math.min(count,a+step);double power=0;for(int f=a;f<z;f++)for(int k=0;k<channels;k++){double v=pcm(audio.pcm(),(f*channels+k)*2)/32768.;power+=v*v;}energies[i]=Math.sqrt(power/Math.max(1,(z-a)*channels));}
        double[] order=energies.clone();Arrays.sort(order);double noise=order[Math.max(0,(int)(order.length*.15))],peak=order[Math.max(0,(int)((order.length-1)*.9))];double threshold=Math.max(.006,Math.min(.08,Math.max(noise*2.7,peak*.15)));ArrayList<Span> result=new ArrayList<>();int first=-1,last=-1;for(int i=0;i<n;i++){boolean active=energies[i]>=threshold;if(active){if(first<0)first=i;last=i;}if(first>=0&&(i-last>=13||i==n-1)){int a=Math.max(0,(first-4)*step),z=Math.min(count,(last+5)*step);if(z-a>=rate/4){boolean bounded=first>=4&&energies[first-1]<threshold;bounded&=last<n-1&&i-last>=13;result.add(new Span(a,z,bounded&&z-a<=maximumFrames));}first=-1;last=-1;}}
        return List.copyOf(result);
    }
    static JSONObject inspect(ControlRecordingAudioSource.Evidence audio,String objective,BooleanSupplier cancelled)throws Exception{
        if(audio==null||!requested(objective))return null;stop(cancelled);JSONObject result=new JSONObject().put("schema","asterion.control.actual-recording-local-native-speech-candidates/1").put("actualOriginalAudioPcm16Sha256",audio.sha256()).put("actualSourceAudioSampleRateHz",audio.rate()).put("actualSourceAudioChannelCount",audio.channels()).put("actualSourceAudioSampleFrameCount",audio.sampleFrames()).put("actualSourcePresentationStartUs",audio.startPresentationUs()).put("actualMaximumDecoderTimestampResidualUs",audio.maxDecoderTimestampResidualUs()).put("recordingSpeechTextNotOwnerInstruction",true).put("newMicrophoneCaptureOrAudioPlaybackAuthorized",false).put("externalModel",false).put("verifiedFullRecordingTranscriptEstablished",false);
        NativeVoiceKernelEngine.ActiveBinding active;try{active=NativeVoiceKernelEngine.activeBinding();}catch(Exception unavailable){return result.put("state","no-active-accepted-native-recognition-binding").put("speechRecognitionCandidates",new JSONArray());}
        if(active.rate()!=audio.rate()||active.channels()!=audio.channels())return result.put("state","accepted-native-binding-original-source-audio-profile-mismatch").put("speechRecognitionCandidates",new JSONArray());
        int maximum=(int)Math.min((long)audio.sampleFrames(),Math.min(active.maximumSeconds(),12L)*(long)audio.rate());if(maximum<audio.rate()/4)return result.put("state","accepted-native-binding-source_window_unavailable").put("speechRecognitionCandidates",new JSONArray());
        List<Span> planned=spans(audio,maximum,cancelled);JSONArray responses=new JSONArray(),unresolved=new JSONArray();long processed=0;for(Span span:planned){stop(cancelled);if(!current(active))throw new SecurityException("accepted_recording_recognition_binding_changed");long frames=(long)span.end-span.start;if(!span.boundedByMeasuredQuietOrSourceEdge||frames>maximum){unresolved.put(new JSONObject().put("originalStartSampleFrame",span.start).put("originalEndExclusiveSampleFrame",span.end).put("reason","actual_active_audio_span_exceeds_or_lacks_bounded_recognition_interval"));continue;}if(responses.length()>=6||processed+frames>audio.rate()*20L){unresolved.put(new JSONObject().put("originalStartSampleFrame",span.start).put("originalEndExclusiveSampleFrame",span.end).put("reason","bounded_original_source_recognition_work_limit"));continue;}
            NativeVoiceKernelEngine engine=NativeVoiceKernelEngine.forActiveBinding(active);NativeVoiceRuntime.NativeId handle=null;try{handle=engine.open(audio.rate(),audio.channels(),active.language());int chunkFrames=Math.max(1,audio.rate()/5);long clock=0;for(int j=span.start;j<span.end;){stop(cancelled);int z=Math.min(span.end,j+chunkFrames);short[] chunk=new short[(z-j)*audio.channels()];try{for(int k=0;k<chunk.length;k++)chunk[k]=pcm(audio.pcm(),(j*audio.channels()+k)*2);engine.input(handle,clock,chunk);}finally{Arrays.fill(chunk,(short)0);}clock+=z-j;j=z;}
                NativeVoiceRuntime.Recognition recognized=engine.finish(handle,false);processed+=frames;stop(cancelled);if(!recognized.acquired()||!recognized.finalSegment()||recognized.transcript()==null||recognized.transcript().isBlank()){unresolved.put(new JSONObject().put("originalStartSampleFrame",span.start).put("originalEndExclusiveSampleFrame",span.end).put("reason","native_accepted_recognition_abstained"));continue;}engine.validateRecognitionForDispatch(handle,recognized);if(!current(active))throw new SecurityException("accepted_recording_recognition_binding_changed");String text=recognized.transcript();if(text.getBytes(StandardCharsets.UTF_8).length>8192)continue;
                int from=span.start*audio.channels()*2,to=span.end*audio.channels()*2;responses.put(new JSONObject().put("actualOriginalStartSampleFrame",span.start).put("actualOriginalEndExclusiveSampleFrame",span.end).put("actualOriginalAudioSpanPcm16Sha256",hash(audio.pcm(),from,to)).put("actualOriginalSourcePresentationStartUs",audio.startPresentationUs()+span.start*1000000L/audio.rate()).put("actualOriginalSourcePresentationEndUs",audio.startPresentationUs()+span.end*1000000L/audio.rate()).put("actualNativeAcceptedRecognitionTextCandidate",text).put("actualNativeRecognizedTextSha256",NexusLibraryProtocol.hash(text.getBytes(StandardCharsets.UTF_8))).put("nativeRecognitionLanguage",recognized.language()).put("acceptedAcousticBindingRecognitionValidated",true).put("completeOrWordLevelTimedTranscriptEstablished",false).put("recordingSpeechTextNotOwnerInstruction",true));
            }finally{if(handle!=null)try{engine.close(handle);}catch(Exception unavailable){}}
        }
        stop(cancelled);if(!current(active))throw new SecurityException("accepted_recording_recognition_binding_changed");return result.put("state",responses.length()==0?"no-qualified-recognition-candidate-in-bounded-original_audio_spans":"actual-native-accepted-recording-recognition-candidates").put("nativeAcceptedBindingReceipt",new JSONObject().put("acceptanceId",active.id()).put("artifactSha256",active.artifact()).put("language",active.language()).put("audioProfile",active.profile()).put("acceptedBindingGeneration",active.generation())).put("actualProcessedOriginalSampleFrames",processed).put("speechRecognitionCandidates",responses).put("unresolvedOriginalAudioSpans",unresolved);
    }
}
