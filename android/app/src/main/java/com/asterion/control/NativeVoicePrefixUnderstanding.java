package com.asterion.control;

import android.os.Handler;
import android.os.Looper;
import org.json.JSONArray;
import org.json.JSONObject;
import java.util.TreeSet;
import java.util.UUID;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;
import java.util.function.BooleanSupplier;
import java.util.function.Consumer;

/** A latest-only, read-only semantic observer of actual accepted native PCM
 * prefixes. Separate from audio scoring, conversation work and playback. It
 * never submits a partial, creates a Work task, or retains raw audio. */
final class NativeVoicePrefixUnderstanding implements AutoCloseable {
    interface Read {JSONObject observe(NativeVoiceRuntime.ProvisionalHypothesis source,String invocation,BooleanSupplier cancelled)throws Exception;}
    private record Request(long generation,String key,NativeVoiceRuntime.ProvisionalHypothesis source,String invocation,Read read,BooleanSupplier current,Consumer<JSONObject> delivered){}
    private final Handler ui=new Handler(Looper.getMainLooper());
    private final ExecutorService worker=Executors.newSingleThreadExecutor(r->{Thread t=new Thread(r,"Control live acoustic meaning");t.setDaemon(true);return t;});
    private static final ExecutorService RETIRE=Executors.newSingleThreadExecutor(r->{Thread t=new Thread(r,"Control acoustic meaning retirement");t.setDaemon(true);return t;});
    private Request pending,running;private String currentKey="";private long generation;private boolean closed;
    private static String key(NativeVoiceRuntime.ProvisionalHypothesis value)throws Exception{
        if(value.nativeSource()==null)return "";
        JSONArray alternatives=new JSONObject(value.receipt()).getJSONArray("actualRetainedBeamAlternatives");
        TreeSet<String> surfaces=new TreeSet<>();boolean nonempty=false;
        for(int i=0;i<alternatives.length();i++){
            JSONObject row=alternatives.getJSONObject(i);String prefix=row.getString("conditionalCompletedLexicalPrefixText"),phone=row.optString("actualNativeClosedSourcePhoneTokenSequenceSha256","");
            boolean exactPhone=phone.matches("[a-f0-9]{64}");surfaces.add(prefix+":"+(exactPhone?phone:""));nonempty|=!prefix.isBlank()||exactPhone;
        }
        return nonempty?value.nativeSource().handle()+":"+value.nativeSource().epoch()+":"+new JSONArray(surfaces).toString():"";
    }
    synchronized boolean offer(NativeVoiceRuntime.ProvisionalHypothesis source,Read read,BooleanSupplier current,Consumer<JSONObject> delivered){
        if(closed)return false;String exact;
        try{exact=key(source);}catch(Exception unavailable){return false;}
        if(exact.equals(currentKey))return false;
        generation++;currentKey=exact;pending=null;
        if(running!=null)signal(running.invocation());
        // If a later acoustic observation no longer has a completed lexical
        // candidate, invalidate the old preview instead of reusing it.
        if(exact.isEmpty())return true;
        pending=new Request(generation,exact,source,"live-voice-meaning:"+UUID.randomUUID(),read,current,delivered);
        if(running==null)launch();return true;
    }
    private void launch(){
        if(closed||running!=null||pending==null)return;Request request=pending;pending=null;running=request;
        try{worker.execute(()->{
            JSONObject answer=null;
            try{if(current(request))answer=request.read().observe(request.source(),request.invocation(),()->!current(request));}
            catch(Exception|LinkageError unavailable){/* conditional preview not available; final route unchanged */}
            final JSONObject delivered=answer;
            ui.post(()->{if(delivered!=null&&current(request)&&request.current().getAsBoolean())request.delivered().accept(delivered);});
            synchronized(this){if(running==request)running=null;launch();}
        });}catch(RuntimeException rejected){running=null;}
    }
    private synchronized boolean current(Request request){return !closed&&request.generation()==generation&&request.key().equals(currentKey);}
    private static void signal(String invocation){
        try{RETIRE.execute(()->{try{NativeControlKernel.call(new JSONObject().put("operation","foundation.cancel").put("requestId",invocation));}catch(Exception|LinkageError ignored){}});}catch(RuntimeException ignored){}
    }
    synchronized void reset(){generation++;currentKey="";pending=null;if(running!=null)signal(running.invocation());}
    @Override public synchronized void close(){if(closed)return;reset();closed=true;worker.shutdownNow();ui.removeCallbacksAndMessages(null);}
    record ReviewedLanguageCandidate(String language,String text,String textSha256,String sourceSha256,long sourceFrames,long generation,String acceptance,String artifact,String exactAlternateRow){}
    static java.util.List<ReviewedLanguageCandidate> sameOriginalLanguageCandidates(NativeVoiceRuntime.Recognition recognition,NativeVoiceMicrophone.AcceptedPcmReceipt pcm){
        if(recognition.acquired()||recognition.unacceptedFinalLexicalReceipt()==null||pcm==null)return java.util.List.of();
        try{JSONObject receipt=new JSONObject(recognition.unacceptedFinalLexicalReceipt()).getJSONObject("actualConditionalSelectedLanguageRecovery"),source=receipt.getJSONObject("actualOriginalPrimaryAcceptedAcousticSource");
            if(!pcm.pcm16LeSha256().equals(receipt.getString("actualOriginalAcceptedPcmSha256"))||pcm.frames()!=receipt.getLong("actualOriginalAcceptedPcmSourceFrames")||pcm.bindingGeneration()!=receipt.getLong("actualSelectedBindingGeneration")||!pcm.language().equals(receipt.optString("actualPrimaryLanguage"))||!pcm.acceptanceId().equals(source.optString("actualSpeechAcceptanceId"))||!pcm.artifactSha256().equals(source.optString("actualAcceptedModelArtifactSha256")))return java.util.List.of();
            JSONArray rows=receipt.getJSONArray("actualConditionalLanguageCandidates");java.util.ArrayList<ReviewedLanguageCandidate> choices=new java.util.ArrayList<>();
            for(int i=0;i<rows.length();i++){JSONObject row=rows.getJSONObject(i);String text=row.getString("actualConditionalCandidateText"),pin=row.getString("actualConditionalCandidateSha256");if(!text.isBlank()&&NexusLibraryProtocol.hash(text.getBytes(java.nio.charset.StandardCharsets.UTF_8)).equals(pin)&&Boolean.FALSE.equals(row.opt("speechRecognitionAcquired"))&&Boolean.FALSE.equals(row.opt("automaticDialogueDispatchAuthorized"))&&Boolean.FALSE.equals(row.opt("ownerIntentEstablished")))choices.add(new ReviewedLanguageCandidate(row.getString("actualAlternateSelectedLanguage"),text,pin,pcm.pcm16LeSha256(),pcm.frames(),pcm.bindingGeneration(),row.getString("actualAlternateAcceptanceId"),row.getString("actualAlternateArtifactSha256"),row.toString()));}
            return java.util.List.copyOf(choices);
        }catch(Exception unavailable){return java.util.List.of();}
    }
    static String finalAlternatives(NativeVoiceRuntime.Recognition recognition){
        if(recognition.acquired()||recognition.unacceptedFinalLexicalReceipt()==null)return "";
        try{JSONObject receipt=new JSONObject(recognition.unacceptedFinalLexicalReceipt());
            JSONArray rows=receipt.getJSONObject("lattice").getJSONArray("conditionalLexicalAlternatives");
            java.util.LinkedHashSet<String> choices=new java.util.LinkedHashSet<>();
            for(int i=0;i<rows.length()&&choices.size()<3;i++){JSONObject row=rows.getJSONObject(i);String candidate=row.optString("conditionalExactSourceLexicalCandidate");if(!candidate.isBlank()&&Boolean.FALSE.equals(row.opt("speechRecognitionAcquired"))&&Boolean.FALSE.equals(row.opt("ownerIntentEstablished")))choices.add(candidate);}
            return choices.isEmpty()?"":"Native phonetic alternatives (not accepted; enter the intended text yourself):\n"+String.join("\n",choices);
        }catch(Exception unavailable){return "";}
    }
    static String candidatePreview(JSONObject result){
        JSONArray rows=result.optJSONArray("actualNativeConditionalReadings");if(rows==null)return "";
        java.util.LinkedHashSet<String> choices=new java.util.LinkedHashSet<>();
        for(int i=0;i<rows.length()&&choices.size()<3;i++){JSONObject row=rows.optJSONObject(i);if(row==null)continue;JSONArray meanings=row.optJSONArray("exactNativeMeaningCandidates");String candidate=row.optString("exactClosedLexicalCandidate");JSONObject contextual=row.optJSONObject("actualConditionalContextualNativeReading");if(!candidate.isBlank()&&(meanings!=null&&meanings.length()>0||contextual!=null&&contextual.optBoolean("actualContextRoleMeaningComplete")))choices.add(candidate);}
        return choices.isEmpty()?"":"Possible meaning-bearing lexical reading"+(choices.size()>1?"s":"")+": "+String.join(" / ",choices);
    }
    static String label(JSONObject result){
        JSONArray common=result.optJSONArray("conditionalMeaningsSharedByEveryAcousticAlternative");
        JSONArray atoms=result.optJSONArray("conditionalAtomsSharedByEveryNativeReadingOfEveryAlternative");
        if(common!=null&&common.length()>0&&result.optBoolean("allRetainedAlternativeSearchesComplete",false))return "Conditional meaning available; waiting for the accepted final utterance.";
        if(atoms!=null&&atoms.length()>0)return "Partial meaning agrees across the current acoustic candidates; final understanding is pending.";
        JSONArray rows=result.optJSONArray("actualNativeConditionalReadings");for(int i=0;rows!=null&&i<rows.length();i++){JSONObject row=rows.optJSONObject(i),contextual=row==null?null:row.optJSONObject("actualConditionalContextualNativeReading");if(contextual!=null&&contextual.optBoolean("actualContextRoleMeaningComplete"))return "A conditional reading fits the current conversation; the final utterance is still pending.";}
        return "Acoustic candidates remain semantically unresolved; continue speaking.";
    }
}
