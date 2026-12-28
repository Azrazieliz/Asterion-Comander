package com.asterion.control;

import java.nio.charset.StandardCharsets;
import org.json.JSONObject;

/** One explicitly reviewed, volatile synthesis-source snapshot. This is
 * never an accepted speaker identity, a microphone model or a product
 * model activation. Native source and calibration admission remain final. */
final class ElysiumVoiceCandidate implements AutoCloseable {
    private static final String PROSODY="asterion.experimental.source-prosody", ARTICULATION="asterion.experimental.source-articulation";
    private final String voice,pin,calibrationPin;
    private String original,calibration;
    private boolean closed;
    private ElysiumVoiceCandidate(String voice,String original,String calibration)throws Exception{
        this.voice=voice;this.original=original;this.calibration=calibration;
        pin=digest(original);calibrationPin=calibration==null?null:digest(calibration);
    }
    static String digest(String text)throws Exception{return NexusLibraryProtocol.hash(text.getBytes(StandardCharsets.UTF_8));}
    static String schema(String original)throws Exception{return new JSONObject(original).getString("schema");}
    static ElysiumVoiceCandidate articulation(String source)throws Exception{
        JSONObject a=new JSONObject(source);
        if(!"asterion.control.source-articulation/1".equals(a.opt("schema"))||source.getBytes(StandardCharsets.UTF_8).length>Math.min(800_000L,ProjectSourceText.availableHeap()/16))throw new SecurityException("exact native aggregate articulation artifact required");
        return new ElysiumVoiceCandidate(ARTICULATION,source,null);
    }
    static ElysiumVoiceCandidate prosody(String source,String calibration)throws Exception{
        if(source.getBytes(StandardCharsets.UTF_8).length>=48*1024||calibration.getBytes(StandardCharsets.UTF_8).length>=48*1024||
            !"asterion.control.original-source-relative-prosody/1".equals(schema(source))||!"asterion.control.source-relative-prosody-independent-calibration/1".equals(schema(calibration)))throw new SecurityException("exact native prosody profile and independent calibration required");
        JSONObject c=new JSONObject(calibration);
        if(!digest(source).equals(c.opt("candidateProfileSha256"))||!Boolean.TRUE.equals(c.opt("exactFitGroupDisjoint"))||!Boolean.FALSE.equals(c.opt("activationAuthorized"))||!Boolean.FALSE.equals(c.opt("heldEvaluationOpened")))throw new SecurityException("prosody calibration does not bind this source");
        return new ElysiumVoiceCandidate(PROSODY,source,calibration);
    }
    String voice(){return voice;}
    String label(){return (PROSODY.equals(voice)?"Source-relative prosody":"Source-acquired articulation")+" · experimental generic voice candidate";}
    String sourcePin(){return pin;}
    String independentCalibrationPin(){return calibrationPin;}
    synchronized boolean current(){return !closed&&original!=null;}
    synchronized void apply(JSONObject speech,String requested)throws Exception{
        if(!current()||!voice.equals(requested))throw new SecurityException("selected source synthesis candidate retired or changed");
        if(PROSODY.equals(voice))speech.put("explicitSourceProsodyCandidate",true).put("profileJson",original).put("profileSha256",pin)
            .put("calibrationJson",calibration).put("calibrationSha256",calibrationPin);
        else{
            long grant=ProjectSourceText.availableHeap()/4;
            if(original.getBytes(StandardCharsets.UTF_8).length*8L>grant)throw new ProjectSourceText.ResourceLimit("articulation candidate exceeds actual current memory");
            speech.put("explicitSourceArticulationCandidate",true).put("artifactJson",original).put("artifactSha256",pin)
                .put("grant",new JSONObject().put("memoryBytes",grant));
        }
        if(speech.toString().getBytes(StandardCharsets.UTF_8).length>1_048_576)throw new ProjectSourceText.ResourceLimit("exact candidate exceeds native streaming transport extent");
    }
    synchronized void verify(JSONObject returned)throws Exception{
        if(!current()||!voice.equals(returned.opt("voiceId"))||!Boolean.FALSE.equals(returned.opt("characterVoice")))throw new SecurityException("native synthesis candidate source changed");
        JSONObject receipt=returned.getJSONObject(PROSODY.equals(voice)?"actualStreamingSourceProsodyCandidate":"actualStreamingSourceArticulationCandidate");
        if(!Boolean.FALSE.equals(receipt.opt("productActivationAuthorized")))throw new SecurityException("candidate unexpectedly asserted product activation");
        if(PROSODY.equals(voice)){
            if(!"asterion.control.native-streaming-source-relative-prosody-candidate/1".equals(receipt.opt("schema"))||!pin.equals(receipt.opt("actualOriginalFitProfileSha256"))||
                !calibrationPin.equals(receipt.opt("actualIndependentCalibrationSha256"))||!Boolean.FALSE.equals(receipt.opt("speakerIdentityEstablished"))||
                !Boolean.FALSE.equals(receipt.opt("speechIntelligibilityEstablished"))||!Boolean.TRUE.equals(receipt.opt("actualSourceRelativePitchApplied"))&&!Boolean.TRUE.equals(receipt.opt("actualSourceRelativeGainApplied")))throw new SecurityException("source prosody application not established");
        }else if(!"asterion.control.native-streaming-source-articulation-candidate/1".equals(receipt.opt("schema"))||!pin.equals(receipt.opt("actualOriginalAggregateArtifactSha256"))||
            !Boolean.FALSE.equals(receipt.opt("characterVoiceAccepted"))||!Boolean.FALSE.equals(receipt.opt("actualSpeechIntelligibilityEstablished"))||!Boolean.FALSE.equals(receipt.opt("actualSourceAudioReplayed")))throw new SecurityException("source articulation application changed");
    }
    @Override public synchronized void close(){closed=true;original=null;calibration=null;}
}
