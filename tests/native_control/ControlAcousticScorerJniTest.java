package com.asterion.control;

import java.nio.ByteBuffer;
import java.nio.ByteOrder;
import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;
import java.util.Arrays;
import java.util.HexFormat;
import java.util.concurrent.TimeUnit;
import java.util.concurrent.atomic.AtomicInteger;
import org.json.JSONArray;
import org.json.JSONObject;

/** Actual fitting, PCM acquisition, scoring and CTC through product Java/JNI.
 * Every signal here is an engineering oscillator. No human ASR, spoken exchange,
 * language detection, intelligibility or physical audio claim is made. */
public final class ControlAcousticScorerJniTest {
    static int checks;
    static final JSONArray measurements = new JSONArray();
    interface Checked { void run() throws Exception; }
    static void require(boolean value,String why){checks++;if(!value)throw new AssertionError(why);}
    static void rejects(String code,Checked action)throws Exception{
        try{action.run();throw new AssertionError("Expected "+code);}
        catch(IllegalArgumentException|IllegalStateException expected){require(expected.getMessage().contains(code),expected.toString());}
    }
    static String sha(byte[] bytes)throws Exception{return HexFormat.of().formatHex(MessageDigest.getInstance("SHA-256").digest(bytes));}
    static String sha(String text)throws Exception{return sha(text.getBytes(StandardCharsets.UTF_8));}
    static short[] signal(int[] labels){
        short[] pcm=new short[labels.length*320];
        for(int frame=0;frame<labels.length;frame++)for(int i=0;i<320;i++){
            double frequency=switch(labels[frame]){case 1->500;case 2->1500;case 3->3000;default->0;};
            pcm[frame*320+i]=(short)(Math.sin((frame*320+i)*frequency*Math.PI*2/16000)*8000);
        }
        return pcm;
    }
    static String pcmSha(short[] pcm)throws Exception{
        ByteBuffer bytes=ByteBuffer.allocate(pcm.length*2).order(ByteOrder.LITTLE_ENDIAN);
        for(short sample:pcm)bytes.putShort(sample);return sha(bytes.array());
    }
    static JSONObject fit(String language)throws Exception{
        int[] labels={0,0,1,1,1,0,0,2,2,2,0,0,3,3,3,0,0};
        short[] pcm=signal(labels);JSONArray alignment=new JSONArray(labels);
        JSONObject evidence=new JSONObject().put("id","jni-engineering-fit-"+language)
            .put("sourceRoot","authored-oscillator-fit-"+language).put("sourceSha256",sha("original oscillator spec "+language))
            .put("pcmSha256",pcmSha(pcm)).put("transcriptSha256",sha("abé")).put("alignmentSha256",sha(alignment.toString()))
            .put("speakerId","engineering-no-human-speaker").put("sourceGroup","jni-oscillators-fit")
            .put("permissionId","owner-campaign-engineering-tests-only").put("permittedUse","fit")
            .put("kind","synthetic_engineering").put("startSample",0).put("endSample",pcm.length);
        JSONObject recording=new JSONObject().put("evidence",evidence).put("pcm",new JSONArray(pcm))
            .put("labels",alignment).put("transcript","abé");
        JSONObject result=NativeControlKernel.callVoiceHost(new JSONObject().put("operation","voice.scorer.fit")
            .put("fit",new JSONObject().put("language",language).put("vocabulary",new JSONArray(new String[]{"","a","b","é"}))
                .put("recording",recording)));
        require(result.getString("state").equals("fitted_unaccepted"),"Native fitter silently qualified a model");
        require(!result.getBoolean("recognitionAcquired"),"Synthetic fit became recognition");
        require(sha(result.getString("artifactJson")).equals(result.getString("artifactSha256")),"Exact artifact pin changed");
        Arrays.fill(pcm,(short)0);return result;
    }
    static NativeVoiceKernelEngine engine(JSONObject artifact)throws Exception{
        return new NativeVoiceKernelEngine(artifact.getString("artifactJson"),artifact.getString("artifactSha256"));
    }
    static JSONObject evaluate(JSONObject artifact,String language,int[] labels,String expected,boolean truncated,int chunk)throws Exception{
        NativeVoiceKernelEngine engine=engine(artifact);long started=System.nanoTime();
        NativeVoiceRuntime.NativeId id=engine.open(16000,1,language);short[] pcm=signal(labels);long firstPartial=0;
        try{
            for(int offset=0;offset<pcm.length;offset+=chunk){
                engine.input(id,offset,Arrays.copyOfRange(pcm,offset,Math.min(pcm.length,offset+chunk)));
                JSONObject partial=engine.candidateObservation(id);
                if(firstPartial==0&&!partial.isNull("partialHypothesis")&&!partial.getString("partialHypothesis").isEmpty())
                    firstPartial=System.nanoTime()-started;
            }
            NativeVoiceRuntime.Recognition result=engine.finish(id,truncated);
            JSONObject candidate=engine.candidateObservation(id);
            require(!result.acquired()&&!result.finalSegment()&&result.transcript()==null,"Candidate entered qualified Recognition");
            if(expected==null)require(candidate.isNull("finalHypothesis"),"Negative acquired a final hypothesis");
            else require(candidate.getString("finalHypothesis").equals(expected),"PCM-derived Unicode candidate differs");
            require(candidate.getString("language").equals(language),"Declared candidate language changed");
            require(candidate.getString("artifactSha256").equals(artifact.getString("artifactSha256")),"Scorer artifact substituted");
            require(candidate.getString("evidenceKind").equals("synthetic_engineering"),"Engineering evidence relabelled human");
            double elapsed=(System.nanoTime()-started)/1e9;
            measurements.put(new JSONObject().put("language",language).put("engineeringExpected",expected==null?JSONObject.NULL:expected)
                .put("candidate",candidate).put("sourceSamples",pcm.length).put("elapsedSeconds",elapsed)
                .put("firstPartialMicros",firstPartial==0?JSONObject.NULL:firstPartial/1000)
                .put("processingRealTimeFactor",elapsed/(pcm.length/16000.0)).put("physicalAudio",false));
            if(language.equals("en")&&expected!=null){
                engine.beginSpeech(id,"The total is 42.","en","asterion.experimental.formant",true);
                require(engine.candidateObservation(id)==null,"Synthesis retained the prior diagnostic hypothesis");
            }
            engine.stop(id,"independent-candidate-stop");
            require(engine.candidateObservation(id)==null,"Stop retained a publishable candidate");
            rejects("E_CANCELLED",()->engine.input(id,pcm.length,new short[320]));
            require(engine.candidateObservation(id)==null,"Late reply republished retired candidate");
            return candidate;
        }finally{Arrays.fill(pcm,(short)0);engine.close(id);}
    }
    static void runtimeDoesNotSpeakCandidate(JSONObject artifact)throws Exception{
        AtomicInteger dialogue=new AtomicInteger(),sinks=new AtomicInteger(),recognitions=new AtomicInteger();
        NativeVoiceRuntime runtime=new NativeVoiceRuntime(engine(artifact),new NativeVoiceRuntime.Dialogue(){
            public boolean submit(long epoch,String text,String language,Reply reply){dialogue.incrementAndGet();return true;}
            public void cancel(long epoch){}
        },epoch->{},(rate,channels,maximum)->{sinks.incrementAndGet();throw new AssertionError("Unqualified candidate requested audio");},
        new NativeVoiceRuntime.Listener(){public void changed(NativeVoiceRuntime.Status status){}
            public void recognized(long epoch,NativeVoiceRuntime.Recognition result){recognitions.incrementAndGet();}},Runnable::run);
        try{
            long turn=runtime.beginInput(16000,1,"en",NativeVoiceRuntime.Input.AUTHORIZED_RECORDING);
            require(runtime.input(turn,0,signal(new int[]{0,0,3,3,3,0,0,2,2,2,0,0,1,1,1,0,0})),"PCM admission failed");
            require(runtime.finishInput(turn,false),"EOF rejected");
            long deadline=System.nanoTime()+TimeUnit.SECONDS.toNanos(5);
            while(runtime.status().state()!=NativeVoiceRuntime.State.FAILED&&System.nanoTime()<deadline)Thread.sleep(2);
            require(runtime.status().state()==NativeVoiceRuntime.State.FAILED,"Unqualified model did not resolve with explicit failure");
            require(dialogue.get()==0&&sinks.get()==0&&recognitions.get()==1,"Unqualified candidate escaped into dialogue or playback");
            require(runtime.status().reason().equals("acoustic_candidate_unqualified"),"Qualification gap hidden");
        }finally{runtime.close();}
    }
    public static void main(String[] args)throws Exception{
        require(NativeControlKernel.available(),"Actual native library unavailable");
        JSONObject build=NativeControlKernel.call(new JSONObject().put("operation","foundation.inspect"));
        JSONObject en=fit("en"),fr=fit("fr");
        rejects("E_ACOUSTIC_HASH",()->new NativeVoiceKernelEngine(en.getString("artifactJson")+" ",en.getString("artifactSha256")));
        rejects("E_ACOUSTIC_PROFILE",()->engine(en).open(44100,1,"en"));
        rejects("E_ACOUSTIC_PROFILE",()->engine(en).open(16000,1,"fr"));
        rejects("E_PERMISSION",()->NativeControlKernel.call(new JSONObject().put("operation","voice.scorer.fit")));
        evaluate(en,"en",new int[]{0,0,3,3,3,0,0,2,2,2,0,0,1,1,1,0,0},"éba",false,173);
        evaluate(en,"en",new int[]{0,0,2,2,2,0,0,1,1,1,0,0,1,1,1,0,0},"baa",false,641);
        evaluate(fr,"fr",new int[]{0,0,2,2,2,0,0,3,3,3,0,0,1,1,1,0,0},"béa",false,257);
        evaluate(en,"en",new int[]{0,0,0,0},null,false,137);
        evaluate(fr,"fr",new int[]{3,3,3},null,true,223);
        runtimeDoesNotSpeakCandidate(en);
        NativeVoiceKernelEngine defaults=new NativeVoiceKernelEngine();var id=defaults.open(16000,1,"en");
        require(defaults.candidateObservation(id)==null,"Default engine activated scorer");defaults.close(id);
        System.out.println(new JSONObject().put("schema","asterion.control.acoustic-scorer-jni/1").put("ok",true)
            .put("checks",checks).put("nativeBuild",build).put("measurements",measurements)
            .put("fixtureBoundary","synthetic oscillator fitting and fresh symbol orders; no human speech")
            .put("humanRecognitionQualified",false).put("audioTextAudioMilestonePassed",false).put("androidExecuted",false));
    }
}
