package com.asterion.control;

import java.nio.charset.StandardCharsets;
import org.json.JSONArray;
import org.json.JSONObject;

/** Explicitly reviewed, volatile synthesis-source snapshots. Independent
 * calibrated generic prosody and aggregate articulatory sources can compose
 * into one native speech mechanism, not a speaker identity or activation. */
final class ElysiumVoiceCandidate implements AutoCloseable {
    private static final String PROSODY="asterion.experimental.source-prosody",ARTICULATION="asterion.experimental.source-articulation",COMPOSITE="asterion.experimental.source-composite";
    private final String voice,prosodyPin,calibrationPin,articulationPin;
    private String profile,calibration,articulation;
    private boolean closed;
    private record Sources(String profile,String calibration,String articulation){}
    private ElysiumVoiceCandidate(String profile,String calibration,String articulation)throws Exception{
        if(profile==null&&articulation==null||profile!=null&&calibration==null)throw new SecurityException("exact native synthesis source required");
        voice=profile!=null&&articulation!=null?COMPOSITE:profile!=null?PROSODY:ARTICULATION;
        this.profile=profile;this.calibration=calibration;this.articulation=articulation;
        prosodyPin=profile==null?null:digest(profile);calibrationPin=calibration==null?null:digest(calibration);articulationPin=articulation==null?null:digest(articulation);
    }
    static String digest(String text)throws Exception{return NexusLibraryProtocol.hash(text.getBytes(StandardCharsets.UTF_8));}
    static String schema(String original)throws Exception{return new JSONObject(original).getString("schema");}
    static ElysiumVoiceCandidate articulation(String source)throws Exception{
        JSONObject a=new JSONObject(source);
        if(!"asterion.control.source-articulation/1".equals(a.opt("schema"))||source.getBytes(StandardCharsets.UTF_8).length>Math.min(800_000L,ProjectSourceText.availableHeap()/16))throw new SecurityException("exact native aggregate articulation artifact required");
        return new ElysiumVoiceCandidate(null,null,source);
    }
    static ElysiumVoiceCandidate prosody(String source,String calibration)throws Exception{
        if(source.getBytes(StandardCharsets.UTF_8).length>=48*1024||calibration.getBytes(StandardCharsets.UTF_8).length>=48*1024||
            !"asterion.control.original-source-relative-prosody/1".equals(schema(source))||!"asterion.control.source-relative-prosody-independent-calibration/1".equals(schema(calibration)))throw new SecurityException("exact native prosody profile and independent calibration required");
        JSONObject c=new JSONObject(calibration);
        if(!digest(source).equals(c.opt("candidateProfileSha256"))||!Boolean.TRUE.equals(c.opt("exactFitGroupDisjoint"))||!Boolean.FALSE.equals(c.opt("activationAuthorized"))||!Boolean.FALSE.equals(c.opt("heldEvaluationOpened")))throw new SecurityException("prosody calibration does not bind this source");
        return new ElysiumVoiceCandidate(source,calibration,null);
    }
    private synchronized Sources snapshot(){if(!current())throw new SecurityException("selected source synthesis candidate retired");return new Sources(profile,calibration,articulation);}
    static ElysiumVoiceCandidate combine(ElysiumVoiceCandidate first,ElysiumVoiceCandidate second)throws Exception{
        if(first==null||second==null)throw new IllegalArgumentException("two independently reviewed source candidates required");
        Sources a=first.snapshot(),b=second.snapshot();
        if((a.profile()!=null)==(b.profile()!=null)||(a.articulation()!=null)==(b.articulation()!=null))throw new SecurityException("select the complementary native prosody or articulation source");
        Sources prosody=a.profile()!=null?a:b;Sources articulation=a.articulation()!=null?a:b;
        return new ElysiumVoiceCandidate(prosody.profile(),prosody.calibration(),articulation.articulation());
    }
    String voice(){return voice;}
    boolean complementarySourceCanBeAdded(){return !COMPOSITE.equals(voice)&&current();}
    String label(){return (COMPOSITE.equals(voice)?"Composed source prosody, articulation and conditional phoneme cadence":PROSODY.equals(voice)?"Source-relative prosody":"Source-acquired articulation and conditional phoneme cadence")+" · experimental generic voice candidate";}
    String sourcePin(){return prosodyPin!=null?prosodyPin:articulationPin;}
    String independentCalibrationPin(){return calibrationPin;}
    synchronized boolean current(){return !closed&&(profile!=null||articulation!=null);}
    synchronized void apply(JSONObject speech,String requested)throws Exception{
        if(!current()||!voice.equals(requested))throw new SecurityException("selected source synthesis candidate retired or changed");
        if(profile!=null)speech.put("explicitSourceProsodyCandidate",true).put("profileJson",profile).put("profileSha256",prosodyPin)
            .put("calibrationJson",calibration).put("calibrationSha256",calibrationPin);
        if(articulation!=null){
            long grant=ProjectSourceText.availableHeap()/4;
            if(articulation.getBytes(StandardCharsets.UTF_8).length*8L>grant)throw new ProjectSourceText.ResourceLimit("articulation candidate exceeds actual current memory");
            speech.put("explicitSourceArticulationCandidate",true).put("artifactJson",articulation).put("artifactSha256",articulationPin)
                .put("explicitSourceRelativeTimingCandidate",true).put("grant",new JSONObject().put("memoryBytes",grant));
        }
        if(COMPOSITE.equals(voice))speech.put("explicitSourceCompositeCandidate",true);
        if(speech.toString().getBytes(StandardCharsets.UTF_8).length>1_048_576)throw new ProjectSourceText.ResourceLimit("exact candidate exceeds native streaming transport extent");
    }
    synchronized void verify(JSONObject returned)throws Exception{
        if(!current()||!voice.equals(returned.opt("voiceId"))||!Boolean.FALSE.equals(returned.opt("characterVoice")))throw new SecurityException("native synthesis candidate source changed");
        boolean prosodyApplied=false,articulationApplied=false,timingApplied=false;
        if(profile!=null){
            JSONObject receipt=returned.getJSONObject("actualStreamingSourceProsodyCandidate");
            if(!"asterion.control.native-streaming-source-relative-prosody-candidate/1".equals(receipt.opt("schema"))||!prosodyPin.equals(receipt.opt("actualOriginalFitProfileSha256"))||
                !calibrationPin.equals(receipt.opt("actualIndependentCalibrationSha256"))||!Boolean.FALSE.equals(receipt.opt("speakerIdentityEstablished"))||!Boolean.FALSE.equals(receipt.opt("productActivationAuthorized"))||
                !Boolean.FALSE.equals(receipt.opt("speechIntelligibilityEstablished")))throw new SecurityException("source prosody application changed");
            prosodyApplied=Boolean.TRUE.equals(receipt.opt("actualSourceRelativePitchApplied"))||Boolean.TRUE.equals(receipt.opt("actualSourceRelativeGainApplied"));
            if(!prosodyApplied&&(!COMPOSITE.equals(voice)||receipt.optString("actualSourceProsodyNotApplicableToCurrentPhrase","").isBlank()))throw new SecurityException("source prosody did not apply to this utterance");
        }
        if(articulation!=null){
            JSONObject receipt=returned.getJSONObject("actualStreamingSourceArticulationCandidate");
            if(!"asterion.control.native-streaming-source-articulation-candidate/1".equals(receipt.opt("schema"))||!articulationPin.equals(receipt.opt("actualOriginalAggregateArtifactSha256"))||
                !Boolean.FALSE.equals(receipt.opt("characterVoiceAccepted"))||!Boolean.FALSE.equals(receipt.opt("productActivationAuthorized"))||
                !Boolean.FALSE.equals(receipt.opt("actualSpeechIntelligibilityEstablished"))||!Boolean.FALSE.equals(receipt.opt("actualSourceAudioReplayed")))throw new SecurityException("source articulation application changed");
            JSONArray supported=receipt.getJSONArray("actualSourceSupportedPhones");articulationApplied=supported.length()>0;
            if(!articulationApplied&&(!COMPOSITE.equals(voice)||receipt.optString("actualSourceArticulationNotApplicableToCurrentPhones","").isBlank()))throw new SecurityException("source articulation did not apply to this utterance");
            JSONObject timing=receipt.getJSONObject("actualSourceRelativeTimingCandidate");
            if(!"asterion.control.source-relative-phoneme-cadence/1".equals(timing.opt("schema"))||!articulationPin.equals(timing.opt("actualOriginalAggregateArtifactSha256"))||
                !Boolean.FALSE.equals(timing.opt("speakerTimingReconstructed"))||!Boolean.FALSE.equals(timing.opt("independentDurationQualityQualified")))throw new SecurityException("source cadence scope changed");
            timingApplied=Boolean.TRUE.equals(timing.opt("actualSourceRelativeTimingApplied"));
        }
        if(COMPOSITE.equals(voice)){
            JSONObject receipt=returned.getJSONObject("actualStreamingSourceCompositeCandidate");
            if(!"asterion.control.native-composed-source-synthesis-candidate/1".equals(receipt.opt("schema"))||!prosodyPin.equals(receipt.opt("actualOriginalFitProfileSha256"))||
                !calibrationPin.equals(receipt.opt("actualIndependentCalibrationSha256"))||!articulationPin.equals(receipt.opt("actualOriginalAggregateArtifactSha256"))||
                !Boolean.TRUE.equals(receipt.opt("actualSingleContinuousSynthesisClock"))||!Boolean.FALSE.equals(receipt.opt("speakerIdentityEstablished"))||
                !Boolean.FALSE.equals(receipt.opt("productActivationAuthorized"))||!Boolean.FALSE.equals(receipt.opt("speechIntelligibilityEstablished"))||(!prosodyApplied&&!articulationApplied&&!timingApplied))throw new SecurityException("actual composed source synthesis not established");
        }
    }
    @Override public synchronized void close(){closed=true;profile=null;calibration=null;articulation=null;}
}
