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
    private final ElysiumFloatingCharacter.ReviewedPresentation characterScope;
    private String profile,calibration,articulation;
    private boolean closed;
    private java.util.List<ElysiumCharacterVoiceReference.Source> referenceOrigins=java.util.List.of();
    private java.util.List<ElysiumCharacterVoiceReference.Lease> referenceLeases=java.util.List.of();
    synchronized java.util.List<ElysiumCharacterVoiceReference.Source> originalReferences(){return referenceOrigins;}
    synchronized boolean exactOriginalReferences(){
        if(closed)return false;
        java.util.Map<String,ElysiumCharacterVoiceReference.Source> byRole=new java.util.HashMap<>();
        for(var source:referenceOrigins)if(byRole.put(source.role(),source)!=null)return false;
        return matchesReference(byRole,"prosody",profile,prosodyPin)&&matchesReference(byRole,"calibration",calibration,calibrationPin)&&matchesReference(byRole,"articulation",articulation,articulationPin)&&byRole.isEmpty();
    }
    private static boolean matchesReference(java.util.Map<String,ElysiumCharacterVoiceReference.Source> refs,String role,String value,String pin){
        var source=refs.remove(role);return value==null?source==null:source!=null&&pin.equals(source.sha())&&value.getBytes(StandardCharsets.UTF_8).length==source.bytes();
    }
    synchronized void bindOriginalReferences(java.util.List<ElysiumCharacterVoiceReference.Source> origins){
        if(closed||!referenceOrigins.isEmpty())throw new SecurityException("original voice references already bound");
        referenceOrigins=java.util.List.copyOf(origins);
        if(!exactOriginalReferences()){referenceOrigins=java.util.List.of();throw new SecurityException("exact native voice source reference changed");}
    }
    synchronized void bindSelectedDocumentOrigins(android.net.Uri profileUri,android.net.Uri calibrationUri,android.net.Uri articulationUri){
        java.util.ArrayList<ElysiumCharacterVoiceReference.Source> refs=new java.util.ArrayList<>();
        if(profile!=null)refs.add(new ElysiumCharacterVoiceReference.Source("prosody",profileUri,prosodyPin,profile.getBytes(StandardCharsets.UTF_8).length));
        if(calibration!=null)refs.add(new ElysiumCharacterVoiceReference.Source("calibration",calibrationUri,calibrationPin,calibration.getBytes(StandardCharsets.UTF_8).length));
        if(articulation!=null)refs.add(new ElysiumCharacterVoiceReference.Source("articulation",articulationUri,articulationPin,articulation.getBytes(StandardCharsets.UTF_8).length));
        bindOriginalReferences(refs);
    }
    synchronized void attachVoiceReferenceLease(ElysiumCharacterVoiceReference.Lease lease){
        if(closed||lease==null||characterScope==null||!lease.matches(characterScope)||!lease.matchesSources(referenceOrigins)||!exactOriginalReferences())throw new SecurityException("saved exact Character voice reference changed");
        // A newly owner-reviewed complete composition replaces the earlier
        // original reference leases only after its full source set binds.
        for(var old:referenceLeases)old.close();referenceLeases=java.util.List.of(lease);
    }
    synchronized boolean hasRetainedVoiceReference(){return !referenceLeases.isEmpty();}
    private synchronized ElysiumVoiceCandidate copyReferences(ElysiumVoiceCandidate next)throws Exception{
        if(!current()){next.close();throw new SecurityException("selected source synthesis candidate retired");}
        java.util.ArrayList<ElysiumCharacterVoiceReference.Lease> copies=new java.util.ArrayList<>();
        try{for(var source:referenceLeases){if(next.characterScope!=null&&!source.matches(next.characterScope))throw new SecurityException("different saved Character voice scope");copies.add(source.retain());}
            next.referenceOrigins=referenceOrigins;next.referenceLeases=java.util.List.copyOf(copies);return next;
        }catch(Exception|OutOfMemoryError unavailable){for(var copy:copies)copy.close();next.close();throw unavailable;}
    }

    private record Sources(String profile,String calibration,String articulation){}
    private ElysiumVoiceCandidate(String profile,String calibration,String articulation)throws Exception{this(profile,calibration,articulation,null);}
    private ElysiumVoiceCandidate(String profile,String calibration,String articulation,ElysiumFloatingCharacter.ReviewedPresentation characterScope)throws Exception{
        if(characterScope!=null&&!characterScope.current().getAsBoolean())throw new SecurityException("owner-selected character source retired");
        this.characterScope=characterScope;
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
    /** The owner may explicitly associate a reviewed source-relative voice
     * with the exact displayed character. This is a presentation selection,
     * not acoustic speaker matching, character identity or model activation. */
    ElysiumVoiceCandidate forCharacter(ElysiumFloatingCharacter.ReviewedPresentation displayed)throws Exception{
        if(displayed==null||characterScope!=null||!displayed.current().getAsBoolean())throw new SecurityException("exact current character selection required");
        Sources exact=snapshot();return copyReferences(new ElysiumVoiceCandidate(exact.profile(),exact.calibration(),exact.articulation(),displayed));
    }
    /** New volatile ownership for a same-lease modality handoff. Closing the
     * preceding runtime's candidate still invalidates its outstanding work. */
    ElysiumVoiceCandidate copyForForegroundHandoff()throws Exception{
        Sources exact=snapshot();return copyReferences(new ElysiumVoiceCandidate(exact.profile(),exact.calibration(),exact.articulation(),characterScope));
    }
    /** Save only the already reviewed, immutable candidate source while the
     * selected Character is still current. The enclosing live Lease binds it
     * back to the same exact Character key, never another presentation. */
    ElysiumVoiceCandidate copyForCharacterRecovery()throws Exception{
        if(characterScope==null)throw new SecurityException("no explicitly scoped character voice");
        Sources exact=snapshot();return copyReferences(new ElysiumVoiceCandidate(exact.profile(),exact.calibration(),exact.articulation()));
    }
    synchronized long retainedBytes(){return 128L+2L*((profile==null?0:profile.length())+(calibration==null?0:calibration.length())+(articulation==null?0:articulation.length()));}
    ElysiumFloatingCharacter.ReviewedPresentation characterScope(){return characterScope;}
    static boolean sameScope(ElysiumFloatingCharacter.ReviewedPresentation a,ElysiumFloatingCharacter.ReviewedPresentation b){
        return a==null?b==null:b!=null&&a.current().getAsBoolean()&&b.current().getAsBoolean()&&java.util.Objects.equals(a.namespace(),b.namespace())&&java.util.Objects.equals(a.identity(),b.identity())&&java.util.Objects.equals(a.revision(),b.revision())&&java.util.Objects.equals(a.representation(),b.representation())&&java.util.Objects.equals(a.form(),b.form());
    }
    static ElysiumVoiceCandidate combine(ElysiumVoiceCandidate first,ElysiumVoiceCandidate second)throws Exception{
        if(first==null||second==null)throw new IllegalArgumentException("two independently reviewed source candidates required");
        Sources a=first.snapshot(),b=second.snapshot();if(!sameScope(first.characterScope,second.characterScope))throw new SecurityException("same current character presentation scope required");
        if((a.profile()!=null)==(b.profile()!=null)||(a.articulation()!=null)==(b.articulation()!=null))throw new SecurityException("select the complementary native prosody or articulation source");
        Sources prosody=a.profile()!=null?a:b;Sources articulation=a.articulation()!=null?a:b;
        ElysiumVoiceCandidate composed=new ElysiumVoiceCandidate(prosody.profile(),prosody.calibration(),articulation.articulation(),first.characterScope);
        java.util.ArrayList<ElysiumCharacterVoiceReference.Lease> leases=new java.util.ArrayList<>();
        try{
            java.util.ArrayList<ElysiumCharacterVoiceReference.Source> origins=new java.util.ArrayList<>(first.originalReferences());origins.addAll(second.originalReferences());composed.referenceOrigins=java.util.List.copyOf(origins);
            synchronized(first){if(!first.current())throw new SecurityException("first source retired");for(var source:first.referenceLeases)leases.add(source.retain());}
            synchronized(second){if(!second.current())throw new SecurityException("second source retired");for(var source:second.referenceLeases)if(!leases.contains(source))leases.add(source.retain());}
            composed.referenceLeases=java.util.List.copyOf(leases);return composed;
        }catch(Exception|OutOfMemoryError unavailable){for(var lease:leases)lease.close();composed.close();throw unavailable;}
    }
    String voice(){return voice;}
    boolean complementarySourceCanBeAdded(){return !COMPOSITE.equals(voice)&&current();}
    String label(){return (COMPOSITE.equals(voice)?"Composed source prosody, articulation and conditional phoneme cadence":PROSODY.equals(voice)?"Source-relative prosody":"Source-acquired articulation and conditional phoneme cadence")+(characterScope==null?" · experimental generic voice candidate":" · owner-selected source voice for "+characterScope.displayName()+" (fidelity unqualified)");}
    String sourcePin(){return prosodyPin!=null?prosodyPin:articulationPin;}
    String independentCalibrationPin(){return calibrationPin;}
    synchronized boolean current(){if(closed||profile==null&&articulation==null)return false;try{return (characterScope==null||characterScope.current().getAsBoolean())&&referenceLeases.stream().allMatch(ElysiumCharacterVoiceReference.Lease::current);}catch(RuntimeException revoked){return false;}}
    synchronized void apply(JSONObject speech,String requested)throws Exception{
        if(!current()||!voice.equals(requested))throw new SecurityException("selected source synthesis candidate retired or changed");
        for(var source:referenceLeases)source.verifyBytes();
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
    @Override public synchronized void close(){if(closed)return;closed=true;profile=null;calibration=null;articulation=null;referenceOrigins=java.util.List.of();for(var source:referenceLeases)source.close();referenceLeases=java.util.List.of();}
}
