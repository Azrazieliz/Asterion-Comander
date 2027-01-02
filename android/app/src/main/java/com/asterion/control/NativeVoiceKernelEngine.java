package com.asterion.control;

import org.json.JSONArray;
import org.json.JSONObject;

/** Exact transient voice JNI protocol; no platform or hosted speech fallback. */
final class NativeVoiceKernelEngine implements NativeVoiceRuntime.Engine {
    private final String candidateJson, candidateHash;
    private boolean allowApproximate;
    // Only the explicit continuous foreground route enables this. It ties
    // measured acoustic pause statistics to this engine, never to account,
    // character identity, recognized text or a new microphone permission.
    private String continuousTimingScope;
    private Long priorAcceptedTimingEpoch;
    NativeVoiceKernelEngine withForegroundContinuousTiming(){
        if(acceptedBinding==null||acceptedBinding.generation()==null||continuousTimingScope!=null)throw new IllegalStateException("Exact accepted foreground voice required");
        continuousTimingScope=java.util.UUID.randomUUID().toString().replace("-","")+java.util.UUID.randomUUID().toString().replace("-","");return this;
    }
    // Only the two foreground consent surfaces enable this on their own engine.
    NativeVoiceKernelEngine withForegroundPronunciationConsent(){allowApproximate=true;return this;}
    interface ReadingSource { JSONObject project(String text)throws Exception;void validate()throws Exception; }
    private ReadingSource readingSource;
    private boolean foregroundDialogueReadings;
    NativeVoiceKernelEngine withForegroundDialogueReadings(ReadingSource source){
        if(acceptedBinding==null||readingSource!=null||source==null)throw new IllegalArgumentException("Exact owner-selected foreground reading projection required");
        readingSource=source;foregroundDialogueReadings=true;return this;
    }
    private ElysiumVoiceCandidate synthesisCandidate;
    NativeVoiceKernelEngine withExplicitSynthesisCandidate(ElysiumVoiceCandidate source){
        if(candidateJson!=null||readingSource!=null||source==null||!source.current())throw new IllegalArgumentException("exact reviewed generic synthesis candidate required");
        synthesisCandidate=source;return this;
    }
    NativeVoiceKernelEngine withExplicitReadbackReadings(ReadingSource source){
        if(candidateJson!=null||acceptedBinding!=null||source==null)throw new IllegalArgumentException("Unbound synthesis-only reading source required");
        readingSource=source;return this;
    }

    private record AcceptedBinding(String id, String artifact, String language, String audioProfile, int rate, int channels, Long generation) {}
    record ActiveBinding(String id,String artifact,String language,String profile,int rate,int channels,long maximumSeconds,long generation,long validUntil) {}
    /** Dedicated read-only registry query. This does not select, install, or
     * make a model current. In particular there is no fallback to a candidate. */
    static ActiveBinding activeBinding()throws Exception{return activeBinding(null);}
    static ActiveBinding activeBinding(String selectedLanguage)throws Exception{
        NativeVoiceHostProvisioner.ensure();
        JSONObject query=new JSONObject().put("operation","voice.accepted.active");if(selectedLanguage!=null)query.put("language",selectedLanguage);
        return decodeActiveBinding(NativeControlKernel.callVoiceHost(query),selectedLanguage);
    }
    static java.util.List<ActiveBinding> selectedLanguageBindings()throws Exception{
        NativeVoiceHostProvisioner.ensure();
        JSONObject r=NativeControlKernel.callVoiceHost(new JSONObject().put("operation","voice.accepted.selectedLanguages"));
        if(!"asterion.control.voice-selected-language-bindings/1".equals(r.optString("schema"))||exactBoolean(r,"microphoneAuthorized")||exactBoolean(r,"productionActivationGranted"))throw new SecurityException("E_ACCEPTANCE_SCOPE: invalid selected language set");
        long generation=unsignedInteger(r,"generation");JSONArray rows=r.getJSONArray("bindings");if(rows.length()>16)throw new SecurityException("E_ACCEPTANCE_SCOPE: selected language set extent");
        java.util.ArrayList<ActiveBinding> selected=new java.util.ArrayList<>();java.util.HashSet<String> languages=new java.util.HashSet<>();
        for(int i=0;i<rows.length();i++){ActiveBinding binding=decodeActiveBinding(rows.getJSONObject(i),null);if(binding.generation()!=generation||!languages.add(binding.language()))throw new SecurityException("E_ACCEPTANCE_SCOPE: selected language set generation or identity differs");selected.add(binding);}
        return java.util.List.copyOf(selected);
    }
    private static ActiveBinding decodeActiveBinding(JSONObject r,String selectedLanguage)throws Exception{
        if(!"asterion.control.voice-active-binding/1".equals(r.getString("schema"))||
            exactBoolean(r,"microphoneAuthorized")||exactBoolean(r,"productionActivationGranted"))
            throw new SecurityException("E_ACCEPTANCE_SCOPE: invalid active binding");
        String id=r.getString("acceptanceId"),artifact=r.getString("artifactSha256"),language=r.getString("language"),profile=r.getString("audioProfile");
        NativeVoiceKernelEngine checked=forAcceptedModel(id,artifact,language,profile);
        long rate=unsignedInteger(r,"sampleRate"),channels=unsignedInteger(r,"channels"),seconds=unsignedInteger(r,"maximumSeconds"),
            generation=unsignedInteger(r,"generation"),validUntil=unsignedInteger(r,"validUntil");
        if(selectedLanguage!=null&&!selectedLanguage.equals(language)||rate!=checked.acceptedBinding.rate()||channels!=checked.acceptedBinding.channels()||seconds<=0||
            generation<=0||validUntil<=0||seconds>Long.MAX_VALUE/rate)
            throw new SecurityException("E_ACCEPTANCE_SCOPE: invalid active audio profile");
        return new ActiveBinding(id,artifact,language,profile,(int)rate,(int)channels,seconds,generation,validUntil);
    }
    static NativeVoiceKernelEngine forActiveBinding(ActiveBinding value){
        NativeVoiceKernelEngine checked=forAcceptedModel(value.id(),value.artifact(),value.language(),value.profile());
        AcceptedBinding b=checked.acceptedBinding;
        if(b.rate()!=value.rate()||b.channels()!=value.channels()||value.generation()<=0)
            throw new SecurityException("E_ACCEPTANCE_SCOPE: active binding changed");
        return new NativeVoiceKernelEngine(new AcceptedBinding(b.id(),b.artifact(),b.language(),b.audioProfile(),b.rate(),b.channels(),value.generation()));
    }
    private final AcceptedBinding acceptedBinding;
    private final java.util.Set<NativeVoiceRuntime.NativeId> acceptedSessions = new java.util.HashSet<>();
    private final java.util.Map<NativeVoiceRuntime.NativeId, String> candidates = new java.util.HashMap<>();
    NativeVoiceKernelEngine() { candidateJson = null; candidateHash = null; acceptedBinding = null; }
    private NativeVoiceKernelEngine(AcceptedBinding binding) { candidateJson = null; candidateHash = null; acceptedBinding = binding; }
    /** Select a previously admitted exact model. This does not install trust,
     * grant microphone permission, or promote any model. Native host admission
     * remains independently authoritative; absent registry fails closed. */
    static NativeVoiceKernelEngine forAcceptedModel(String acceptanceId, String artifactSha256, String language) {
        return forAcceptedModel(acceptanceId, artifactSha256, language, "pcm-s16le-mono-16000/1");
    }
    static NativeVoiceKernelEngine forAcceptedModel(String acceptanceId, String artifactSha256, String language, String audioProfile) {
        if (acceptanceId == null || !acceptanceId.matches("[0-9a-f]{64}") || artifactSha256 == null
                || !artifactSha256.matches("[0-9a-f]{64}") || !("en".equals(language) || "fr".equals(language) || "de".equals(language) || "ja".equals(language)))
            throw new IllegalArgumentException("E_ACCEPTANCE_SCOPE: exact accepted binding required");
        int[] format = switch (audioProfile) {
            case "pcm-s16le-mono-16000/1" -> new int[]{16000,1};
            case "pcm-s16le-stereo-16000-mean/1" -> new int[]{16000,2};
            case "pcm-s16le-mono-44100-rational16k/1" -> new int[]{44100,1};
            case "pcm-s16le-stereo-44100-rational16k/1" -> new int[]{44100,2};
            case "pcm-s16le-mono-48000-rational16k/1" -> new int[]{48000,1};
            case "pcm-s16le-stereo-48000-rational16k/1" -> new int[]{48000,2};
            default -> throw new IllegalArgumentException("E_ACCEPTANCE_SCOPE: unsupported source profile");
        };
        return new NativeVoiceKernelEngine(new AcceptedBinding(acceptanceId, artifactSha256, language, audioProfile, format[0], format[1], null));
    }
    /** Explicit isolated evaluation only. The product constructor above remains
     * unbound. An artifact hash authenticates selected bytes, not human competence
     * or permission; the caller must establish its evidence authority separately. */
    NativeVoiceKernelEngine(String artifactJson, String artifactSha256) throws Exception {
        if (artifactJson == null || artifactSha256 == null || artifactJson.length() > 524288
                || !artifactSha256.matches("[0-9a-f]{64}"))
            throw new IllegalArgumentException("E_ACOUSTIC_HASH: bounded candidate and exact SHA-256 required");
        byte[] raw = artifactJson.getBytes(java.nio.charset.StandardCharsets.UTF_8);
        byte[] hash = java.security.MessageDigest.getInstance("SHA-256").digest(raw);
        StringBuilder actual = new StringBuilder(64);
        for (byte value : hash) actual.append(String.format(java.util.Locale.ROOT, "%02x", value & 255));
        if (raw.length > 524288 || !actual.toString().equals(artifactSha256))
            throw new IllegalArgumentException("E_ACOUSTIC_HASH: selected artifact bytes changed");
        candidateJson = artifactJson; candidateHash = artifactSha256; acceptedBinding = null;
    }
    /** Detached diagnostic candidate, never NativeVoiceRuntime.Recognition.
     * Stop/close retire the ID before a concurrent JNI reply can publish it. */
    synchronized JSONObject candidateObservation(NativeVoiceRuntime.NativeId id) throws Exception {
        String encoded = candidates.get(id);
        return encoded == null ? null : new JSONObject(encoded);
    }
    private synchronized void observeCandidate(NativeVoiceRuntime.NativeId id, JSONObject result) throws Exception {
        if (candidateJson == null || !candidates.containsKey(id)) return;
        if (unsignedInteger(result, "handle") != id.handle() || unsignedInteger(result, "epoch") != id.epoch())
            throw new IllegalStateException("E_PROTOCOL: acoustic candidate session changed");
        JSONObject candidate = result.getJSONObject("recognitionCandidate");
        if (!candidate.getString("artifactSha256").equals(candidateHash)
                || !candidate.getString("purpose").equals("development_evaluation")
                || candidate.getBoolean("recognitionAcquired") || result.getBoolean("recognitionAcquired"))
            throw new IllegalStateException("E_PROTOCOL: unqualified acoustic candidate changed its binding or authority");
        candidates.put(id, candidate.toString());
    }
    private void verifyAccepted(NativeVoiceRuntime.NativeId id, JSONObject result) throws Exception {
        if (unsignedInteger(result, "handle") != id.handle() || unsignedInteger(result, "epoch") != id.epoch()
                || !acceptedBinding.language().equals(result.getString("language")))
            throw new IllegalStateException("E_PROTOCOL: accepted session identity changed");
        JSONObject binding = result.getJSONObject("acceptedModel");
        if (!acceptedBinding.id().equals(binding.getString("acceptanceId"))
                || !acceptedBinding.artifact().equals(binding.getString("artifactSha256"))
                || !acceptedBinding.audioProfile().equals(binding.getString("audioProfile")))
            throw new IllegalStateException("E_PROTOCOL: accepted acoustic binding changed");
    }
    private static String textDigest(String text) throws Exception {
        byte[] raw = java.security.MessageDigest.getInstance("SHA-256")
                .digest(text.getBytes(java.nio.charset.StandardCharsets.UTF_8));
        StringBuilder out = new StringBuilder(64);
        for (byte value : raw) out.append(String.format(java.util.Locale.ROOT, "%02x", value & 255));
        return out.toString();
    }
    private static boolean exactBoolean(JSONObject result, String key) throws Exception {
        Object value = result.get(key);
        if (!(value instanceof Boolean)) throw new IllegalStateException("E_PROTOCOL: native " + key + " must be boolean");
        return (Boolean) value;
    }
    private JSONObject request(String operation, NativeVoiceRuntime.NativeId id) throws Exception {
        JSONObject value = new JSONObject().put("operation", operation);
        if (id != null) value.put("handle", id.handle()).put("epoch", id.epoch());
        return value;
    }
    private JSONObject call(JSONObject request) throws Exception { return NativeControlKernel.callVoiceHost(request); }
    private static long unsignedInteger(JSONObject result, String key) throws Exception {
        Object value = result.get(key);
        if (!(value instanceof Integer) && !(value instanceof Long))
            throw new IllegalStateException("E_PROTOCOL: native " + key + " must be an integer");
        long exact = ((Number) value).longValue();
        if (exact < 0) throw new IllegalStateException("E_PROTOCOL: native " + key + " is negative");
        return exact;
    }
    @Override public NativeVoiceRuntime.NativeId open(int rate, int channels, String language) throws Exception {
        JSONObject request = request(acceptedBinding == null ? "voice.open" : "voice.openAccepted", null).put("sampleRate", rate)
            // Device PCM retains its original source clock at input(). Native
            // anti-alias conversion supplies the common 16 kHz analysis clock.
            .put("targetSampleRate", 16000).put("channels", channels).put("language", language);
        if (candidateJson != null) request.put("recognitionCandidate", new JSONObject()
            .put("artifactJson", candidateJson).put("artifactSha256", candidateHash).put("purpose", "development_evaluation"));
        if (acceptedBinding != null) {
            if (rate != acceptedBinding.rate() || channels != acceptedBinding.channels() || !acceptedBinding.language().equals(language))
                throw new IllegalStateException("E_ACCEPTANCE_SCOPE: incompatible audio profile or language");
            request.put("acceptanceId", acceptedBinding.id()).put("artifactSha256", acceptedBinding.artifact()).put("audioProfile", acceptedBinding.audioProfile());
            if(acceptedBinding.generation()!=null)request.put("acceptanceGeneration",acceptedBinding.generation());
            synchronized(this){if(continuousTimingScope!=null){request.put("foregroundContinuousTimingScope",continuousTimingScope).put("conditionalSelectedLanguageRecoveryOnAbstention",true);if(priorAcceptedTimingEpoch!=null)request.put("previousAcceptedTimingEpoch",priorAcceptedTimingEpoch);priorAcceptedTimingEpoch=null;}}
        }
        JSONObject result = call(request);
        NativeVoiceRuntime.NativeId id = new NativeVoiceRuntime.NativeId(unsignedInteger(result, "handle"), unsignedInteger(result, "epoch"));
        if (candidateJson != null) {
            synchronized (this) { candidates.put(id, null); }
            try { observeCandidate(id, result); }
            catch (Exception problem) { try { close(id); } catch (Exception ignored) {} throw problem; }
        }
        if (acceptedBinding != null) {
            try { verifyAccepted(id, result); synchronized (this) { acceptedSessions.add(id); } }
            catch (Exception problem) { try { close(id); } catch (Exception ignored) {} throw problem; }
        }
        return id;
    }
    @Override public NativeVoiceRuntime.NativeId openSynthesis(String language) throws Exception {
        JSONObject result = call(request("voice.open", null).put("sampleRate", 16000).put("targetSampleRate", 16000)
                .put("channels", 1).put("language", language));
        return new NativeVoiceRuntime.NativeId(unsignedInteger(result, "handle"), unsignedInteger(result, "epoch"));
    }
    @Override public boolean sourceTurnTimingSupported(){return acceptedBinding!=null;}
    @Override public void input(NativeVoiceRuntime.NativeId id,long firstSample,short[] samples)throws Exception{inputProgress(id,firstSample,samples);}
    @Override public NativeVoiceRuntime.NativeTurnTiming inputProgress(NativeVoiceRuntime.NativeId id, long firstSample, short[] samples) throws Exception {
        if(samples==null||samples.length>32768)throw new IllegalArgumentException("exact native PCM chunk extent");
        // Preserve the exact interleaved signed samples and source clock;
        // the microphone remains the only capture authority.
        byte[] pcm=new byte[samples.length*2];
        JSONObject result;
        try{
            for(int i=0;i<samples.length;i++){short value=samples[i];pcm[i*2]=(byte)value;pcm[i*2+1]=(byte)(value>>>8);}
            result=call(request("voice.input",id).put("firstSample",firstSample).put("pcmTransport","base64-le16").put("sampleCount",samples.length)
                .put("pcmBase64",android.util.Base64.encodeToString(pcm,android.util.Base64.NO_WRAP)));
        }finally{java.util.Arrays.fill(pcm,(byte)0);}
        observeCandidate(id, result);
        if (acceptedBinding == null)return null;
        verifyAccepted(id, result);JSONObject t=result.optJSONObject("actualNativeSourceTurnTimingObservation");if(t==null)return null;
        long source=unsignedInteger(t,"actualOriginalAcceptedPcmSourceFrames"),through=unsignedInteger(t,"actualCompleteNativeObservedSourceFrames");
        if(!"asterion.control.native-source-turn-timing/1".equals(t.optString("schema"))||unsignedInteger(t,"actualNativeSessionEpoch")!=id.epoch()||source!=firstSample+samples.length/acceptedBinding.channels()||through>source||unsignedInteger(t,"actualSourceSampleRateHz")!=acceptedBinding.rate()||!t.optString("actualOriginalAcceptedPcmPrefixSha256").matches("[a-f0-9]{64}")||!Boolean.TRUE.equals(t.opt("acousticActivityOrQuietNotSpeechOrMeaningCompletion"))||!Boolean.FALSE.equals(t.opt("newCaptureOrExecutionAuthorized")))throw new IllegalStateException("E_PROTOCOL: source turn timing changed its accepted clock");
        return new NativeVoiceRuntime.NativeTurnTiming(source,exactBoolean(t,"conditionalTurnBoundaryProposal"),t.toString());
    }
    @Override public NativeVoiceRuntime.ProvisionalHypothesis observeHypothesis(NativeVoiceRuntime.NativeId id)throws Exception{
        if(acceptedBinding==null)return null;
        synchronized(this){if(!acceptedSessions.contains(id))return null;}
        JSONObject r=call(request("voice.observeHypothesis",id).put("acceptanceId",acceptedBinding.id()).put("artifactSha256",acceptedBinding.artifact()));
        if(unsignedInteger(r,"handle")!=id.handle()||unsignedInteger(r,"epoch")!=id.epoch()||exactBoolean(r,"recognitionAcquired")||exactBoolean(r,"finalSegment"))throw new IllegalStateException("E_PROTOCOL: partial observation is not final recognition");
        JSONObject v=r.optJSONObject("conditionalPrefixObservation");if(v==null)return null;
        if(!"asterion.control.native-accepted-acoustic-prefix-observation/1".equals(v.getString("schema"))||!acceptedBinding.id().equals(v.getString("actualSpeechAcceptanceId"))||!acceptedBinding.artifact().equals(v.getString("actualAcceptedModelArtifactSha256"))||unsignedInteger(v,"actualNativeSessionEpoch")!=id.epoch()||exactBoolean(v,"speechRecognitionAcquired")||exactBoolean(v,"finalSegment")||!v.getString("actualOriginalAcceptedPcmPrefixSha256").matches("[a-f0-9]{64}"))throw new IllegalStateException("E_PROTOCOL: partial source or model changed");
        JSONArray alternatives=v.getJSONArray("actualRetainedBeamAlternatives");if(alternatives.length()==0||alternatives.length()>3)return null;
        String text=alternatives.getJSONObject(0).getString("conditionalPartialText");if(text.isBlank())return null;
        synchronized(this){if(!acceptedSessions.contains(id))return null;}
        return new NativeVoiceRuntime.ProvisionalHypothesis(text,unsignedInteger(v,"actualOriginalAcceptedPcmSourceFrames"),v.toString(),id);
    }
    private boolean validLanguageRecovery(NativeVoiceRuntime.NativeId id,JSONObject receipt)throws Exception{
        JSONObject source=receipt.getJSONObject("actualOriginalPrimaryAcceptedAcousticSource");
        if(!"asterion.control.native-original-selected-language-recovery/1".equals(receipt.optString("schema"))||!acceptedBinding.language().equals(receipt.optString("actualPrimaryLanguage"))||acceptedBinding.generation()==null||receipt.getLong("actualSelectedBindingGeneration")!=acceptedBinding.generation()||!acceptedBinding.audioProfile().equals(receipt.optString("actualOriginalEquivalentAudioProfile"))||!acceptedBinding.id().equals(source.optString("actualSpeechAcceptanceId"))||!acceptedBinding.artifact().equals(source.optString("actualAcceptedModelArtifactSha256"))||source.getLong("actualNativeSessionEpoch")!=id.epoch()||!source.optString("actualOriginalAcceptedPcmSha256").matches("[a-f0-9]{64}")||!source.optString("actualOriginalAcceptedPcmSha256").equals(receipt.optString("actualOriginalAcceptedPcmSha256"))||source.getLong("actualOriginalAcceptedPcmSourceFrames")!=receipt.getLong("actualOriginalAcceptedPcmSourceFrames")||!exactBoolean(receipt,"ownerMustConfirmCandidateText")||!exactBoolean(receipt,"differentLanguageScoresNotCalibrated")||exactBoolean(receipt,"automaticDialogueDispatchAuthorized")||exactBoolean(receipt,"newCaptureOrExecutionAuthorized")||exactBoolean(receipt,"rawAudioRetained"))return false;
        java.util.Map<String,ActiveBinding> bindings=new java.util.HashMap<>();for(ActiveBinding value:selectedLanguageBindings())bindings.put(value.language(),value);
        JSONArray candidates=receipt.getJSONArray("actualConditionalLanguageCandidates");if(candidates.length()==0||candidates.length()>bindings.size())return false;java.util.Set<String> used=new java.util.HashSet<>();
        for(int i=0;i<candidates.length();i++){JSONObject row=candidates.getJSONObject(i);String locale=row.getString("actualAlternateSelectedLanguage"),text=row.getString("actualConditionalCandidateText");ActiveBinding alternate=bindings.get(locale);
            if(alternate==null||locale.equals(acceptedBinding.language())||!used.add(locale)||alternate.generation()!=acceptedBinding.generation()||!alternate.profile().equals(acceptedBinding.audioProfile())||!alternate.id().equals(row.optString("actualAlternateAcceptanceId"))||!alternate.artifact().equals(row.optString("actualAlternateArtifactSha256"))||text.isBlank()||!NexusLibraryProtocol.hash(text.getBytes(java.nio.charset.StandardCharsets.UTF_8)).equals(row.optString("actualConditionalCandidateSha256"))||!exactBoolean(row,"actualIndependentModelGateProducedCandidate")||exactBoolean(row,"speechRecognitionAcquired")||exactBoolean(row,"ownerIntentEstablished")||exactBoolean(row,"automaticDialogueDispatchAuthorized"))return false;
        }return true;
    }
    @Override public NativeVoiceRuntime.Recognition finish(NativeVoiceRuntime.NativeId id, boolean truncated) throws Exception {
        JSONObject result = call(request("voice.finish", id).put("truncated", truncated));
        observeCandidate(id, result);
        boolean acquired = exactBoolean(result, "recognitionAcquired");
        boolean finalSegment = exactBoolean(result, "finalSegment");
        boolean pending = exactBoolean(result, "confirmationPending");
        if (acquired || finalSegment || !result.isNull("transcript"))
            throw new IllegalStateException("E_PROTOCOL: preliminary finish must not expose recognition");
        if (acceptedBinding == null) {
            if (pending) throw new IllegalStateException("E_PROTOCOL: unbound or development path cannot confirm recognition");
            return new NativeVoiceRuntime.Recognition(null, result.optString("language", "und"), false, false,
                result.optString("recognitionStatus", "recognition_unavailable"));
        }
        verifyAccepted(id, result);
        if (!pending) {
            synchronized (this) { acceptedSessions.remove(id); }
            JSONObject conditional=result.optJSONObject("actualUnacceptedFinalSourceLexicalAlternatives");String candidateReceipt=null;
            if(conditional!=null&&!truncated){JSONObject source=conditional.optJSONObject("actualFinalOriginalAcousticSource"),lattice=conditional.optJSONObject("lattice");
                if(source!=null&&lattice!=null&&source.optLong("actualNativeSessionEpoch",-1)==id.epoch()&&acceptedBinding.id().equals(source.optString("actualSpeechAcceptanceId"))&&acceptedBinding.artifact().equals(source.optString("actualAcceptedModelArtifactSha256"))&&source.optString("actualOriginalAcceptedPcmSha256").matches("[a-f0-9]{64}")&&
                    "asterion.control.native-source-phonetic-lexical-lattice/1".equals(lattice.optString("schema"))&&Boolean.FALSE.equals(conditional.opt("recognitionAcquired"))&&Boolean.FALSE.equals(conditional.opt("automaticDialogueDispatchAuthorized"))&&Boolean.TRUE.equals(conditional.opt("ownerMustConfirmCandidateText")))candidateReceipt=conditional.toString();}
            JSONObject languageRecovery=result.optJSONObject("actualConditionalSelectedLanguageRecovery");
            if(!truncated&&languageRecovery!=null)try{if(validLanguageRecovery(id,languageRecovery)){
                JSONObject combined=candidateReceipt==null?new JSONObject().put("lattice",new JSONObject().put("conditionalLexicalAlternatives",new JSONArray())):new JSONObject(candidateReceipt);
                candidateReceipt=combined.put("actualConditionalSelectedLanguageRecovery",languageRecovery).toString();
            }}catch(Exception revoked){/* a withdrawn alternate never changes the original abstention */}
            JSONObject acoustic=result.optJSONObject("actualOriginalUntranscribedAcousticObservation");String acousticReceipt=null;
            if(!truncated&&acoustic!=null&&"asterion.control.native-untranscribed-acoustic-observation/1".equals(acoustic.optString("schema"))&&Boolean.FALSE.equals(acoustic.opt("recognitionAcquired"))&&Boolean.FALSE.equals(acoustic.opt("ownerUtteranceOrExternalExecutionAuthorized"))&&Boolean.FALSE.equals(acoustic.opt("rawAudioRetained"))){
                JSONObject source=acoustic.optJSONObject("actualFinalSourceIdentity");JSONObject structure=acoustic.optJSONObject("actualOriginalAcousticStructureReceipt");
                if(source!=null&&structure!=null&&source.optLong("actualNativeSessionEpoch",-1)==id.epoch()&&acceptedBinding.id().equals(source.optString("actualSpeechAcceptanceId"))&&acceptedBinding.artifact().equals(source.optString("actualAcceptedModelArtifactSha256"))&&source.optString("actualOriginalAcceptedPcmSha256").matches("[a-f0-9]{64}")&&source.optString("actualOriginalAcceptedPcmSha256").equals(structure.optString("actualOriginalAcceptedPcmSha256"))&&acoustic.toString().length()<=256000)acousticReceipt=acoustic.toString();
            }
            return new NativeVoiceRuntime.Recognition(null,acceptedBinding.language(),false,false,result.optString("recognitionStatus","accepted_model_abstained"),null,id,candidateReceipt,acousticReceipt);
        }
        if (truncated || !"accepted_recognition_pending_confirmation".equals(result.getString("recognitionStatus")))
            throw new IllegalStateException("E_PROTOCOL: truncated or invalid pending recognition");
        synchronized (this) { if (!acceptedSessions.contains(id)) throw new IllegalStateException("E_STALE: accepted turn retired"); }
        JSONObject confirmed = call(request("voice.confirmRecognition", id).put("acceptanceId", acceptedBinding.id())
                .put("artifactSha256", acceptedBinding.artifact()));
        verifyAccepted(id, confirmed);
        if (!exactBoolean(confirmed, "recognitionAcquired") || !exactBoolean(confirmed, "finalSegment")
                || exactBoolean(confirmed, "confirmationPending") || confirmed.isNull("transcript")
                || !"accepted_recognition".equals(confirmed.getString("recognitionStatus")))
            throw new IllegalStateException("E_PROTOCOL: accepted final confirmation changed");
        String text = confirmed.getString("transcript");
        if (text.isBlank() || !textDigest(text).equals(confirmed.getString("transcriptSha256")))
            throw new IllegalStateException("E_PROTOCOL: confirmed transcript identity changed");
        synchronized (this) { if (!acceptedSessions.remove(id)) throw new IllegalStateException("E_STALE: accepted turn retired");
            if(continuousTimingScope!=null&&confirmed.has("actualContinuousTimingCarryEpoch")&&unsignedInteger(confirmed,"actualContinuousTimingCarryEpoch")==id.epoch())priorAcceptedTimingEpoch=id.epoch();
        }
        JSONObject revision=confirmed.optJSONObject("actualStreamingSourceRevisionReceipt");
        return new NativeVoiceRuntime.Recognition(text, acceptedBinding.language(), true, true, "accepted_recognition",revision==null?null:revision.toString(),id);
    }
    @Override public void validateRecognitionForDispatch(NativeVoiceRuntime.NativeId id, NativeVoiceRuntime.Recognition recognition) throws Exception {
        if (!recognition.acquired()) return;
        if (acceptedBinding == null || !recognition.finalSegment() || recognition.transcript() == null
                || recognition.transcript().isBlank() || !acceptedBinding.language().equals(recognition.language()))
            throw new IllegalStateException("E_ACCEPTANCE_SCOPE: invalid accepted dispatch");
        String digest = textDigest(recognition.transcript());
        JSONObject validated = call(request("voice.validateRecognition", id).put("acceptanceId", acceptedBinding.id())
                .put("artifactSha256", acceptedBinding.artifact()).put("transcriptSha256", digest));
        verifyAccepted(id, validated);
        if (!exactBoolean(validated, "recognitionCurrent") || !digest.equals(validated.getString("transcriptSha256")))
            throw new IllegalStateException("E_ACCEPTANCE_STALE: recognition retired or altered");
    }
    @Override public NativeVoiceRuntime.Format beginSpeech(NativeVoiceRuntime.NativeId id,String text,String language,String voiceId,boolean allowed)throws Exception{return beginSpeech(id,text,language,voiceId,allowed,false);}
    @Override public NativeVoiceRuntime.Format beginDialogueSpeech(NativeVoiceRuntime.NativeId id,String text,String language,String voiceId,boolean allowed)throws Exception{return beginSpeech(id,text,language,voiceId,allowed,true);}
    @Override public NativeVoiceRuntime.Format beginDialogueSpeech(NativeVoiceRuntime.NativeId id,String text,String language,String voiceId,boolean allowed,String exactExpression)throws Exception{return beginSpeech(id,text,language,voiceId,allowed,true,exactExpression);}
    private NativeVoiceRuntime.Format beginSpeech(NativeVoiceRuntime.NativeId id, String text,
            String language, String voiceId, boolean allowed,boolean canonicalDialogue) throws Exception {return beginSpeech(id,text,language,voiceId,allowed,canonicalDialogue,null);}
    private NativeVoiceRuntime.Format beginSpeech(NativeVoiceRuntime.NativeId id, String text, String language,String voiceId, boolean allowed,boolean canonicalDialogue,String exactExpression) throws Exception {
        // A synthesis transition retires diagnostic recognition publication as
        // well as the native input pipeline. A failed transition does not revive it.
        synchronized (this) { candidates.remove(id); acceptedSessions.remove(id); }
        JSONObject speech=request("voice.synthesis.start", id).put("text", text)
            .put("language", language).put("voiceId", voiceId).put("allowExperimental", allowed)
            .put("allowApproximatePronunciation", allowed && allowApproximate);
        if(canonicalDialogue&&allowed&&(readingSource==null||foregroundDialogueReadings))speech.put("allowSourceDialogueLanguageRouting",true).put("sourceDialogueLanguageMemoryBytes",96L<<20);
        JSONObject expressionPlan=null;String expressionEncoded=null;
        if(canonicalDialogue){String admitted=AssistantNativeSpeech.expressionForText(exactExpression,text);if(admitted!=null)try{expressionPlan=new JSONObject(admitted);expressionEncoded=admitted;}catch(Exception unavailable){/* exact text remains available to incumbent synthesis */}}

        if(readingSource!=null){
            if(!allowed||!allowApproximate||!foregroundDialogueReadings&&!"ja".equals(language)||foregroundDialogueReadings&&!canonicalDialogue)throw new SecurityException("Explicit experimental reading consent required");
            readingSource.validate();
            // A Latin-only answer never needs a Japanese reading projection.
            // Mixed replies may use it only in independently provided exact
            // canonical Japanese language spans, verified again by native.
            boolean han=text.codePoints().anyMatch(cp->Character.UnicodeScript.of(cp)==Character.UnicodeScript.HAN);
            JSONObject map=expressionPlan==null?null:expressionPlan.optJSONObject("actualCanonicalSpeechLanguageProjection");
            boolean exactMixed=map!=null&&(Boolean.TRUE.equals(map.opt("actualSourceLanguageSpansVerified"))||Boolean.TRUE.equals(map.opt("actualExactLanguageOrExplicitPronunciationContextCoverage")));
            if(!foregroundDialogueReadings||han&&("ja".equals(language)||exactMixed)){
                JSONObject projection=null;
                try{projection=readingSource.project(text);}catch(Exception unavailable){
                    if(!foregroundDialogueReadings||unavailable.getMessage()==null||!unavailable.getMessage().contains("E_PRONUNCIATION_UNACQUIRED: no original reading evidence in this utterance"))throw unavailable;
                }
                readingSource.validate();if(projection!=null){speech.put("readingCandidate",projection);if(foregroundDialogueReadings)speech.put("explicitForegroundDialogueReadings",true);}
            }
            if(speech.toString().getBytes(java.nio.charset.StandardCharsets.UTF_8).length>1_048_576)
                throw new IllegalArgumentException("Complete reading projection exceeds native voice request extent");
        }
        if(synthesisCandidate!=null){if(!allowed)throw new SecurityException("experimental synthesis candidate not selected");synthesisCandidate.apply(speech,voiceId);}
        if(expressionPlan!=null){
            speech.put("sourceDialogueExpressionPlanEncoded",expressionEncoded).put("sourceDialogueExpressionPlanEncodedSha256",textDigest(expressionEncoded));
            // The exact source candidate remains authoritative. Optional
            // expression cannot overrun the native audio transport extent;
            // the returned actual expression receipt is then absent rather
            // than claiming semantic control that was never admitted.
            if(speech.toString().getBytes(java.nio.charset.StandardCharsets.UTF_8).length>1_048_576){
                // A multilingual candidate requires the exact canonical
                // language map, not a single-language reinterpretation.
                if(foregroundDialogueReadings&&speech.has("readingCandidate")){speech.remove("readingCandidate");speech.remove("explicitForegroundDialogueReadings");}
                if(speech.toString().getBytes(java.nio.charset.StandardCharsets.UTF_8).length>1_048_576){speech.remove("sourceDialogueExpressionPlanEncoded");speech.remove("sourceDialogueExpressionPlanEncodedSha256");}
            }
        }
        JSONObject result=call(speech);
        if(synthesisCandidate!=null){try{synthesisCandidate.verify(result);}catch(Exception changed){try{call(request("voice.stop",id).put("reason","source-candidate-changed"));}catch(Exception ignored){}throw changed;}}
        JSONObject phraseClock=result.optJSONObject("actualNativeExpressionPhraseClock");
        String exactClock=phraseClock!=null&&"asterion.control.native-expression-phrase-clock/1".equals(phraseClock.optString("schema"))&&textDigest(text).equals(phraseClock.optString("actualSpeakableTextSha256"))?phraseClock.toString():null;
        return new NativeVoiceRuntime.Format(Math.toIntExact(unsignedInteger(result, "sampleRate")),Math.toIntExact(unsignedInteger(result, "channels")),exactClock);
    }
    @Override public void validatePlayback(NativeVoiceRuntime.NativeId id) throws Exception {
        if(readingSource!=null)readingSource.validate();if(synthesisCandidate!=null&&!synthesisCandidate.current())throw new SecurityException("synthesis_candidate_retired");
        JSONObject result = call(request("voice.synthesis.validatePlayback", id));
        if (unsignedInteger(result, "handle") != id.handle() || unsignedInteger(result, "epoch") != id.epoch()
                || !exactBoolean(result, "speechCurrent"))
            throw new IllegalStateException("E_ACCEPTANCE_STALE: playback lease changed");
    }
    @Override public NativeVoiceRuntime.Chunk readSpeech(NativeVoiceRuntime.NativeId id, int maximumSamples) throws Exception {
        if(readingSource!=null)readingSource.validate();if(synthesisCandidate!=null&&!synthesisCandidate.current())throw new SecurityException("synthesis_candidate_retired");
        JSONObject result = call(request("voice.synthesis.read", id).put("maxSamples", maximumSamples).put("pcmTransport","base64-le16"));
        long firstSample = unsignedInteger(result, "firstSample");
        int sampleRate = Math.toIntExact(unsignedInteger(result, "sampleRate"));
        int channels = Math.toIntExact(unsignedInteger(result, "channels"));
        Object finality = result.get("finished");
        if (!(finality instanceof Boolean)) throw new IllegalStateException("E_PROTOCOL: native PCM finality is not boolean");
        int count=result.has("sampleCount")?Math.toIntExact(unsignedInteger(result,"sampleCount")):result.getJSONArray("pcm").length();
        if(count>maximumSamples)throw new IllegalStateException("Native PCM output exceeds requested bound");
        short[] samples = new short[count];
        boolean accepted = false;
        try {
            if("base64-le16".equals(result.optString("pcmTransport"))){
                String encoded=result.getString("pcmBase64");int byteCount=Math.multiplyExact(count,2),encodedCount=Math.multiplyExact((byteCount+2)/3,4);
                if(encoded.length()!=encodedCount)throw new IllegalStateException("E_PROTOCOL: compact PCM extent changed");
                byte[] bytes=android.util.Base64.decode(encoded,android.util.Base64.NO_WRAP);
                try{if(bytes.length!=byteCount)throw new IllegalStateException("E_PROTOCOL: compact PCM byte count changed");
                    for(int i=0;i<count;i++)samples[i]=(short)((bytes[i*2]&255)|(bytes[i*2+1]<<8));
                }finally{java.util.Arrays.fill(bytes,(byte)0);}
            }else{
                JSONArray pcm=result.getJSONArray("pcm");if(pcm.length()!=count)throw new IllegalStateException("E_PROTOCOL: PCM sample count changed");
                for(int i=0;i<count;i++){Object value=pcm.get(i);if(!(value instanceof Number))throw new IllegalStateException("E_PROTOCOL: native PCM output is not numeric");
                    double exact=((Number)value).doubleValue();if(!Double.isFinite(exact)||exact<Short.MIN_VALUE||exact>Short.MAX_VALUE||exact!=Math.rint(exact))throw new IllegalStateException("E_PROTOCOL: native PCM output is not signed PCM16");samples[i]=(short)exact;}
            }
            java.util.ArrayList<NativeVoicePlayback.PhoneSpan> phones=new java.util.ArrayList<>();
            JSONArray timings=result.optJSONArray("phonemes");
            if(timings!=null){if(timings.length()>maximumSamples)throw new IllegalStateException("Native phoneme extent exceeds PCM work");
                for(int i=0;i<timings.length();i++){JSONObject span=timings.getJSONObject(i);
                    long first=unsignedInteger(span,"first_sample"),end=unsignedInteger(span,"end_sample");
                    String phone=span.getString("phone");
                    if(end<=first||!NativeVoicePlayback.Mouth.forPhone(phone).nativePhone())throw new IllegalStateException("Malformed native articulation");
                    phones.add(new NativeVoicePlayback.PhoneSpan(first,end,phone));
                }
            }
            NativeVoiceRuntime.Chunk chunk = new NativeVoiceRuntime.Chunk(firstSample, samples, sampleRate, channels, (Boolean) finality,phones);
            accepted = true; return chunk;
        } finally {
            if (!accepted) java.util.Arrays.fill(samples, (short) 0);
        }
    }
    @Override public void stop(NativeVoiceRuntime.NativeId id, String reason) throws Exception {
        synchronized (this) { candidates.remove(id); acceptedSessions.remove(id);if(priorAcceptedTimingEpoch!=null&&priorAcceptedTimingEpoch==id.epoch()&&!"completed".equals(reason)&&!"owner_interruption".equals(reason))priorAcceptedTimingEpoch=null; }
        call(request("voice.stop", id).put("reason", reason));
    }
    @Override public void close(NativeVoiceRuntime.NativeId id) throws Exception {
        synchronized (this) { candidates.remove(id); acceptedSessions.remove(id); }
        call(request("voice.close", id));
    }
}
