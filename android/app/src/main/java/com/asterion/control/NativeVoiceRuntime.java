package com.asterion.control;

import java.util.concurrent.Executor;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;
import java.util.concurrent.locks.LockSupport;

/**
 * Product voice orchestration. PCM input, native computation, canonical dialogue
 * and PCM playback have separate ownership and cancellation. The current native
 * engine can report missing recognition; that is never converted into text.
 * Nothing in this class opens a microphone automatically or retains recording.
 */
public final class NativeVoiceRuntime implements AutoCloseable {
    public enum State { LISTENING, PROCESSING, SPEAKING, INTERRUPTED, STOPPED, FAILED }
    public enum Input { AUTHORIZED_RECORDING, OWNER_MICROPHONE }
    public record NativeId(long handle, long epoch) {}
    public record Format(int sampleRate, int channels,String exactPhraseClock) {public Format(int sampleRate,int channels){this(sampleRate,channels,null);}}
    public record Recognition(String transcript, String language, boolean acquired,
                              boolean finalSegment, String status,String acousticRevisionReceipt,NativeId nativeSource,String unacceptedFinalLexicalReceipt,String untranscribedAcousticObservationReceipt) {
        public Recognition(String transcript,String language,boolean acquired,boolean finalSegment,String status,String acousticRevisionReceipt,NativeId nativeSource,String unacceptedFinalLexicalReceipt){this(transcript,language,acquired,finalSegment,status,acousticRevisionReceipt,nativeSource,unacceptedFinalLexicalReceipt,null);}
        public Recognition(String transcript,String language,boolean acquired,boolean finalSegment,String status,String acousticRevisionReceipt,NativeId nativeSource){this(transcript,language,acquired,finalSegment,status,acousticRevisionReceipt,nativeSource,null);}
        public Recognition(String transcript,String language,boolean acquired,boolean finalSegment,String status,String acousticRevisionReceipt){this(transcript,language,acquired,finalSegment,status,acousticRevisionReceipt,null);}
        public Recognition(String transcript,String language,boolean acquired,boolean finalSegment,String status){this(transcript,language,acquired,finalSegment,status,null);}
    }
    public record ProvisionalHypothesis(String leadingCandidate,long acceptedSourceFrames,String receipt,NativeId nativeSource) {
        public ProvisionalHypothesis(String leadingCandidate,long acceptedSourceFrames,String receipt){this(leadingCandidate,acceptedSourceFrames,receipt,null);}
    }
    public record NativeTurnTiming(long acceptedSourceFrames,boolean boundaryProposed,String exactReceipt) {}
    /** firstSample is the zero-based per-channel frame clock, not a byte offset. */
    public record Chunk(long firstSample, short[] pcm, int sampleRate, int channels, boolean finished,java.util.List<NativeVoicePlayback.PhoneSpan> phones) {
        public Chunk(long firstSample,short[] pcm,int sampleRate,int channels,boolean finished){this(firstSample,pcm,sampleRate,channels,finished,java.util.List.of());}
        public Chunk{phones=java.util.List.copyOf(phones);}
    }
    public record Status(long epoch, State state, boolean microphonePermission,
                         boolean microphoneMuted, boolean microphoneActive,
                         boolean microphoneStateUncertain, String language, String replyOrigin, String reason) {}
    public interface Engine {
        NativeId open(int sampleRate, int channels, String language) throws Exception;
        default NativeId openSynthesis(String language) throws Exception { return open(16000, 1, language); }
        void input(NativeId id, long firstSample, short[] pcm) throws Exception;
        default NativeTurnTiming inputProgress(NativeId id,long firstSample,short[] pcm)throws Exception{input(id,firstSample,pcm);return null;}
        default boolean sourceTurnTimingSupported(){return false;}

        default ProvisionalHypothesis observeHypothesis(NativeId id)throws Exception{return null;}
        Recognition finish(NativeId id, boolean truncated) throws Exception;
        /** Native accepted-model engines revalidate their signed recognition lease
         * at callback and dialogue dispatch, after the runtime epoch fence. */
        default void validateRecognitionForDispatch(NativeId id, Recognition recognition) throws Exception {}
        default void validatePlayback(NativeId id) throws Exception {}
        Format beginSpeech(NativeId id, String text, String language, String voiceId,
                           boolean experimentalAuthorized) throws Exception;
        default Format beginDialogueSpeech(NativeId id,String text,String language,String voiceId,boolean experimentalAuthorized)throws Exception{return beginSpeech(id,text,language,voiceId,experimentalAuthorized);}
        default Format beginDialogueSpeech(NativeId id,String text,String language,String voiceId,boolean experimentalAuthorized,String exactExpression)throws Exception{return beginDialogueSpeech(id,text,language,voiceId,experimentalAuthorized);}
        Chunk readSpeech(NativeId id, int maximumSamples) throws Exception;
        void stop(NativeId id, String reason) throws Exception;
        void close(NativeId id) throws Exception;
    }
    public interface Dialogue {
        interface Reply {
            void complete(String text);
            default void complete(String text,String nativeLanguage,String exactExpression){complete(text);}
            default void complete(String text,String nativeLanguage,String exactExpression,boolean objectiveFulfilled){complete(text,nativeLanguage,exactExpression);}
            void failed(String reason);
            default void reviewRequired(){failed("owner_review_required");}
        }
        boolean submit(long epoch, String text, String language, Reply reply);
        default boolean submit(long epoch,Recognition recognition,Reply reply){return submit(epoch,recognition.transcript(),recognition.language(),reply);}
        void cancel(long epoch);
    }
    public interface Capture {
        /** Stop the exact capture generation, including an opening device. */
        void stop(long epoch);
        default void sourceTurnTiming(long epoch,NativeTurnTiming observation){}
    }
    public interface Listener {
        void changed(Status status);
        void recognized(long epoch, Recognition result);
        default boolean wantsProvisionalHypotheses(){return false;}
        default void provisional(long epoch,ProvisionalHypothesis result){}
    }
    private final Object gate = new Object();
    private final Engine engine;
    private final Dialogue dialogue;
    private final Capture capture;
    private final Listener listener;
    private final Executor callbacks;
    private final ExecutorService work;
    private final ExecutorService cancellation;
    private final NativeVoicePlayback playback;
    // Source receipts can survive replacement of a particular runtime inside
    // one authorized dialogue. Turn identity must not restart at one when a
    // selected input language or audio route changes.
    private static final java.util.concurrent.atomic.AtomicLong HOST_TURN_EPOCH=new java.util.concurrent.atomic.AtomicLong();
    private long epoch, playbackEpoch, queuedInputSamples, notification, retiringEpoch;
    private int inputChannels,inputRate;
    private long observedPrefixFrames;
    private long expressionEpoch;private String expressionPhraseClock;
    private long completedExpressionEpoch;private String completedExpressionReceipt;
    private Input inputSource;
    private NativeId nativeId;
    private State state = State.STOPPED;
    private boolean permission, muted, activeCapture, closed, ended;
    private boolean captureUncertain, listenerFailed;
    private boolean pendingReply;
    private String language = "und", reason = "", replyOrigin = "none";
    private String voiceId = "";
    private boolean experimentalAuthorized;
    private static final long MAX_QUEUED_INPUT_SAMPLES = 96000;

    public NativeVoiceRuntime(Engine engine, Dialogue dialogue, Capture capture,
            NativeVoicePlayback.Factory audio, Listener listener, Executor callbacks) {
        this.engine = engine; this.dialogue = dialogue; this.capture = capture;
        this.listener = listener; this.callbacks = callbacks;
        work = Executors.newSingleThreadExecutor(r -> {
            Thread t = new Thread(r, "control-native-voice"); t.setDaemon(true); return t;
        });
        cancellation = Executors.newSingleThreadExecutor(r -> {
            Thread t = new Thread(r, "control-native-voice-stop"); t.setDaemon(true); return t;
        });
        playback = new NativeVoicePlayback(audio, new NativeVoicePlayback.Listener() {
            @Override public void firstAudio(long token, long time) {
                synchronized (gate) {
                    if (token != playbackEpoch || !live(epoch)) return;
                    state = State.SPEAKING; publish(epoch);
                }
            }
            @Override public void drained(long token) {
                long turn;
                synchronized (gate) {
                    if (token != playbackEpoch || !live(epoch)) return;
                    turn = epoch;
                    rememberCompletedExpression(turn,token);
                }
                terminate(turn, State.STOPPED, "completed");
            }
            @Override public void failed(long token, String problem) {
                long turn;
                synchronized (gate) { if (token != playbackEpoch) return; turn = epoch; }
                terminate(turn, State.FAILED, problem);
            }
        }, 500);
    }

    /** Permission is observation supplied by the actual host, never listening consent. */
    public void microphonePermission(boolean granted) {
        long turn;
        synchronized (gate) { permission = granted; turn = epoch; }
        if (!granted) {
            boolean microphone;
            synchronized(gate){microphone=turn==epoch&&inputSource==Input.OWNER_MICROPHONE;}
            if(microphone)terminate(turn,State.STOPPED,"permission_revoked");
        }
        synchronized (gate) { publish(epoch); }
    }
    public void microphoneMuted(boolean value) {
        long turn; boolean stop;
        synchronized (gate) {
            muted = value; turn = epoch;
            // Muting also retires a transcript/reply still in flight. Otherwise a
            // late result could speak after the owner disabled this microphone turn.
            stop = value && inputSource == Input.OWNER_MICROPHONE && live(turn);
        }
        if (stop) terminate(turn, State.INTERRUPTED, "microphone_muted");
        else synchronized (gate) { publish(epoch); }
    }

    /** Explicit selection; unavailable or unauthorized voices fail at native admission. */
    public void selectVoice(String selectedVoiceId, boolean allowExperimental) {
        synchronized (gate) {
            if (live(epoch)) throw new IllegalStateException("Stop before replacing voice");
            voiceId = selectedVoiceId; experimentalAuthorized = allowExperimental;
        }
    }

    public long beginInput(int sampleRate, int channels, String selectedLanguage, Input source) {
        if (source == null) throw new NullPointerException();
        if (sampleRate < 8000 || sampleRate > 96000 || (channels != 1 && channels != 2))
            throw new IllegalArgumentException("Unsupported PCM format");
        synchronized (gate) {
            long turn = replace(selectedLanguage);
            if (source == Input.OWNER_MICROPHONE && (!permission || muted)) {
                state = State.FAILED; reason = "microphone_not_authorized"; publish(turn); return turn;
            }
            inputSource = source; inputChannels = channels;inputRate=sampleRate;observedPrefixFrames=0; state = State.LISTENING; publish(turn);
            enqueueWork(turn, () -> open(turn, sampleRate, channels, selectedLanguage));
            return turn;
        }
    }

    /** Host must not open the microphone until native admission succeeded.
     * A LISTENING state alone may mean the accepted model is still opening. */
    boolean sourceTurnTimingSupported(){return engine.sourceTurnTimingSupported();}
    public boolean captureReady(long turn){
        synchronized(gate){
            return live(turn)&&state==State.LISTENING&&inputSource==Input.OWNER_MICROPHONE&&nativeId!=null&&permission&&!muted&&!ended;
        }
    }
    /** An actual capture device/clock/backpressure failure cannot be turned
     * into a complete recognized utterance. This retires the exact turn. */
    public void captureAborted(long turn,String reason){
        terminate(turn,State.FAILED,reason==null?"capture_failed":reason);
    }
    /** Called only after the actual capture device reports that it started. */
    public boolean captureStarted(long turn) {
        boolean accepted;
        synchronized (gate) {
            accepted = live(turn) && state == State.LISTENING && inputSource == Input.OWNER_MICROPHONE && nativeId!=null && permission && !muted;
            if (accepted) {
                activeCapture = true; captureUncertain = false; publish(turn);
                // A direct executor can synchronously fail or Stop/revoke in
                // the listener. Never report that retired device as admitted.
                accepted = live(turn) && state == State.LISTENING && activeCapture && permission && !muted;
            }
        }
        if (!accepted && !stopCapture(turn)) captureFailure(turn);
        return accepted;
    }

    /** Input frames are copied before returning and processed off the UI thread. */
    public boolean input(long turn, long firstSample, short[] pcm) {
        if (pcm == null) throw new NullPointerException();
        synchronized (gate) {
            if (!live(turn) || state != State.LISTENING || ended) return false;
            if (inputSource == Input.OWNER_MICROPHONE && (!activeCapture || !permission || muted)) return false;
            if (inputChannels < 1 || pcm.length % inputChannels != 0)
                throw new IllegalArgumentException("Truncated PCM frame");
            if (pcm.length > 9600 || queuedInputSamples + pcm.length > MAX_QUEUED_INPUT_SAMPLES) return false;
            final short[] copy = pcm.clone(); queuedInputSamples += pcm.length;
            // Admission and scheduling share one lock. EOF or another accepted
            // chunk cannot overtake the PCM whose acceptance was just recorded.
            work.execute(() -> {
                try {
                    NativeId id = currentId(turn);
                    if (id != null) {
                        NativeTurnTiming timing=engine.inputProgress(id,firstSample,copy);
                        boolean timingCurrent; synchronized(gate){timingCurrent=live(turn)&&state==State.LISTENING&&!ended;}
                        if(timingCurrent&&timing!=null)capture.sourceTurnTiming(turn,timing);
                        boolean observe=false;
                        synchronized(gate){if(live(turn)&&state==State.LISTENING&&!ended&&listener.wantsProvisionalHypotheses()){
                            long through=firstSample+copy.length/inputChannels;
                            if(through-observedPrefixFrames>=Math.max(1,inputRate/4)){observedPrefixFrames=through;observe=true;}
                        }}
                        if(observe){ProvisionalHypothesis candidate=null;try{candidate=engine.observeHypothesis(id);}catch(Exception unavailable){/* optional non-final observation; final native admission remains authoritative */}final ProvisionalHypothesis provisional=candidate;
                            if(provisional!=null)callbacks.execute(()->{synchronized(gate){if(live(turn)&&state==State.LISTENING&&!ended){try{listener.provisional(turn,provisional);}catch(RuntimeException failure){listenerFailure(turn);}}}});
                        }
                    }
                } catch (Exception problem) { terminate(turn, State.FAILED, engineFailure("native_input_failed", problem)); }
                finally {
                    java.util.Arrays.fill(copy, (short) 0);
                    synchronized (gate) { if (turn == epoch) queuedInputSamples -= copy.length; }
                }
            });
            return true;
        }
    }

    public boolean finishInput(long turn, boolean truncated) {
        synchronized (gate) {
            if (!live(turn) || state != State.LISTENING || ended) return false;
            ended = true; state = State.PROCESSING;
        }
        if (!stopCapture(turn)) { captureFailure(turn); return false; }
        synchronized(gate){if(!live(turn))return false;publish(turn);}
        return enqueueWork(turn, () -> {
            try {
                NativeId id = currentId(turn); if (id == null) return;
                Recognition result = engine.finish(id, truncated);
                final String expectedLanguage;
                synchronized (gate) { if (!live(turn)) return; expectedLanguage = language; }
                validateRecognition(result, expectedLanguage, truncated);
                callbacks.execute(() -> {
                    synchronized (gate) {
                        if (!live(turn)) return;
                        if(result.acquired()&&result.finalSegment()&&result.transcript()!=null&&!result.transcript().isBlank()){
                            try { engine.validateRecognitionForDispatch(id, result); }
                            catch (Exception problem) { terminate(turn, State.FAILED, engineFailure("recognition_authority_retired", problem)); return; }
                        }
                        try { listener.recognized(turn, result); }
                        catch (RuntimeException failed) { listenerFailure(turn); return; }
                        if (!live(turn)) return;
                    }
                    if (!result.acquired() || !result.finalSegment() || result.transcript() == null
                            || result.transcript().isBlank()) {
                        terminate(turn, State.FAILED, result.status()); return;
                    }
                    // This fence is deliberately checked on the actual dialogue
                    // executor, after scheduling, so Stop cannot dispatch later.
                    synchronized (gate) {
                        if (!live(turn)) return;
                        try { engine.validateRecognitionForDispatch(id, result); }
                        catch (Exception problem) { terminate(turn, State.FAILED, engineFailure("recognition_authority_retired", problem)); return; }
                        pendingReply = true;
                        final boolean accepted;
                        try { accepted = dialogue.submit(turn, result, new Dialogue.Reply() {
                            @Override public void complete(String text) {complete(text,result.language(),null);}
                            @Override public void complete(String text,String nativeLanguage,String exactExpression) {complete(text,nativeLanguage,exactExpression,true);}
                            @Override public void complete(String text,String nativeLanguage,String exactExpression,boolean objectiveFulfilled) {
                                synchronized (gate) {
                                    if (!live(turn) || !pendingReply) return;
                                    try { engine.validateRecognitionForDispatch(id, result); }
                                    catch (Exception problem) { pendingReply = false; terminate(turn, State.FAILED, engineFailure("recognition_authority_retired", problem)); return; }
                                    pendingReply = false;
                                    replyOrigin = objectiveFulfilled?"canonical_control_dialogue":"canonical_control_dialogue_partial"; publish(turn);
                                }
                                String locale=canonicalLanguage(nativeLanguage);if(locale.isEmpty()||"und".equals(locale))locale=result.language();final String selectedLocale=locale;enqueueWork(turn, () -> synthesize(turn, text, selectedLocale,exactExpression));
                            }
                            @Override public void reviewRequired(){
                                synchronized(gate){
                                    if(!live(turn)||!pendingReply)return;
                                    try{engine.validateRecognitionForDispatch(id,result);}
                                    catch(Exception problem){pendingReply=false;terminate(turn,State.FAILED,engineFailure("recognition_authority_retired",problem));return;}
                                    pendingReply=false;replyOrigin="review_only";
                                    terminate(turn,State.STOPPED,"owner_review_required");
                                }
                            }
                            @Override public void failed(String problem) {
                                synchronized (gate) {
                                    if (!live(turn) || !pendingReply) return;
                                    pendingReply = false;
                                    terminate(turn, State.FAILED, problem);
                                }
                            }
                        }); } catch (RuntimeException failed) { terminate(turn, State.FAILED, "dialogue_dispatch_failed"); return; }
                        if (!accepted) terminate(turn, State.FAILED, "dialogue_busy");
                    }
                });
            } catch (Exception problem) { terminate(turn, State.FAILED, engineFailure("native_recognition_failed", problem)); }
        });
    }

    /** Explicit text-to-audio path; this does not imply recognition or dialogue occurred. */
    public long speak(String text, String selectedLanguage) {
        synchronized (gate) {
            long turn = replace(selectedLanguage);
            state = State.PROCESSING; replyOrigin = "explicit_text"; publish(turn);
            enqueueWork(turn, () -> {
                if (open(turn, 16000, 1, selectedLanguage, true)) synthesize(turn, text, selectedLanguage);
            });
            return turn;
        }
    }

    private boolean open(long turn, int rate, int channels, String selectedLanguage) {
        return open(turn, rate, channels, selectedLanguage, false);
    }
    private boolean open(long turn, int rate, int channels, String selectedLanguage, boolean synthesisOnly) {
        try {
            synchronized (gate) { if (!live(turn)) return false; }
            NativeId opened = synthesisOnly ? engine.openSynthesis(selectedLanguage) : engine.open(rate, channels, selectedLanguage);
            synchronized (gate) {
                if (live(turn)) { nativeId = opened; publish(turn); return true; }
            }
            cancelNative(opened, "superseded_while_opening");
        } catch (Exception problem) { terminate(turn, State.FAILED, engineFailure("native_open_failed", problem)); }
        return false;
    }

    private void synthesize(long turn,String text,String selectedLanguage){synthesize(turn,text,selectedLanguage,null);}
    private void synthesize(long turn, String text, String selectedLanguage,String exactExpression) {
        NativeId id = currentId(turn); if (id == null) return;
        try {
            final String selected; final boolean experimental,dialogue;
            synchronized (gate) { selected = voiceId; experimental = experimentalAuthorized;dialogue=replyOrigin.startsWith("canonical_control_dialogue"); }
            Format format = dialogue?engine.beginDialogueSpeech(id,text,selectedLanguage,selected,experimental,exactExpression):engine.beginSpeech(id,text,selectedLanguage,selected,experimental);
            long output;
            synchronized (gate) {
                if (!live(turn)) return;
                output = playback.begin(format.sampleRate(), format.channels(), () -> engine.validatePlayback(id)); playbackEpoch = output;expressionEpoch=turn;expressionPhraseClock=format.exactPhraseClock();
            }
            long expectedSample = 0;
            while (currentId(turn) != null) {
                int maximum=expectedSample==0?Math.max(format.channels(),format.sampleRate()/50*format.channels()):Math.min(8192,format.sampleRate()/8*format.channels());
                Chunk chunk = engine.readSpeech(id, maximum);
                try {
                    long nextSample = validateChunk(chunk, format, expectedSample, maximum);
                    while (currentId(turn) != null) {
                        NativeVoicePlayback.Offer offered = playback.offer(output, chunk.pcm(),chunk.phones());
                        if (offered == NativeVoicePlayback.Offer.ACCEPTED) break;
                        if (offered != NativeVoicePlayback.Offer.BACKPRESSURE) return;
                        LockSupport.parkNanos(2_000_000L);
                    }
                    if (currentId(turn) == null) return;
                    expectedSample = nextSample;
                    if (chunk.finished()) { playback.finish(output); return; }
                } finally {
                    if (chunk != null && chunk.pcm() != null) java.util.Arrays.fill(chunk.pcm(), (short) 0);
                }
            }
        } catch (Exception problem) { terminate(turn, State.FAILED, engineFailure("native_synthesis_failed", problem)); }
    }

    /** Reject an invalid chunk before it can enter any device queue. */
    static long validateChunk(Chunk chunk, Format format, long expectedSample, int maximumSamples) {
        if (chunk == null || chunk.pcm() == null) throw new IllegalStateException("E_PROTOCOL: native PCM field missing");
        if (chunk.sampleRate() != format.sampleRate() || chunk.channels() != format.channels()
                || chunk.channels() < 1 || chunk.channels() > 2)
            throw new IllegalStateException("E_PROTOCOL: PCM format changed during speech");
        if (expectedSample < 0 || chunk.firstSample() < 0 || chunk.firstSample() != expectedSample)
            throw new IllegalStateException("E_PROTOCOL: noncontiguous native PCM clock");
        if (maximumSamples <= 0 || chunk.pcm().length > maximumSamples || chunk.pcm().length % chunk.channels() != 0)
            throw new IllegalStateException("E_PROTOCOL: invalid native PCM chunk extent");
        if (chunk.pcm().length == 0 && !chunk.finished())
            throw new IllegalStateException("E_PROTOCOL: native synthesis made no progress");
        try { return Math.addExact(expectedSample, (long) chunk.pcm().length / chunk.channels()); }
        catch (ArithmeticException overflow) { throw new IllegalStateException("E_PROTOCOL: native PCM clock overflow", overflow); }
    }

    private static String canonicalLanguage(String value) {
        if (value == null) return "";
        return switch (value) {
            case "en", "en-US", "en-GB" -> "en";
            case "fr", "fr-FR" -> "fr";
            case "de", "de-DE", "de-AT", "de-CH" -> "de";
            case "ja", "ja-JP" -> "ja";
            case "und" -> "und";
            default -> "";
        };
    }

    /** Validate before either UI publication or dialogue admission. A native
     * final cannot overrule the source's truncation or declared language. */
    static void validateRecognition(Recognition result, String expectedLanguage, boolean truncated) {
        if (result == null) throw new IllegalStateException("E_PROTOCOL: recognition result missing");
        String actual = canonicalLanguage(result.language());
        String expected = canonicalLanguage(expectedLanguage);
        if (actual.isEmpty() || expected.isEmpty() || !actual.equals(expected)
                || (result.acquired() && actual.equals("und")))
            throw new IllegalStateException("E_PROTOCOL: recognition language changed or is unsupported");
        if (result.status() == null || result.status().isBlank() || result.status().length() > 512)
            throw new IllegalStateException("E_PROTOCOL: recognition status missing or unbounded");
        if (truncated && (result.finalSegment() || result.transcript() != null))
            throw new IllegalStateException("E_PROTOCOL: truncated input cannot produce a final transcript");
        if ((!result.acquired() && (result.transcript() != null || result.finalSegment()))
                || (result.finalSegment() && (result.transcript() == null || result.transcript().isBlank())))
            throw new IllegalStateException("E_PROTOCOL: recognition acquisition and finality disagree");
        if(result.untranscribedAcousticObservationReceipt()!=null&&(truncated||result.acquired()||result.finalSegment()||result.transcript()!=null||result.nativeSource()==null||result.untranscribedAcousticObservationReceipt().length()>256000))
            throw new IllegalStateException("E_PROTOCOL: untranscribed acoustic observation changed its non-dispatch authority");
        if (result.transcript() != null && (result.transcript().length() > 16384
                || result.transcript().indexOf('\0') >= 0))
            throw new IllegalStateException("E_PROTOCOL: invalid transcript extent");
    }

    private static String engineFailure(String context, Exception problem) {
        String message = problem.getMessage();
        return context + ":" + (message != null && message.startsWith("E_")
            ? message.substring(0, Math.min(512, message.length())) : problem.getClass().getSimpleName());
    }

    /** Barge-in requires an external, authorized owner observation, not output VAD. */
    public boolean ownerInterruption(long expectedEpoch, boolean independentlyConfirmedOwner,
                                     boolean outputEchoExcluded) {
        synchronized (gate) {
            if (!live(expectedEpoch) || (state != State.SPEAKING && !(state == State.PROCESSING && (pendingReply || replyOrigin.startsWith("canonical_control_dialogue")))) || !permission || muted
                    || !independentlyConfirmedOwner || !outputEchoExcluded) return false;
        }
        terminate(expectedEpoch, State.INTERRUPTED, "owner_interruption");
        return true;
    }
    public void audioDeviceChanged() { long turn; synchronized (gate) { turn = epoch; } terminate(turn, State.INTERRUPTED, "audio_device_changed"); }
    public void stop() {
        long turn; synchronized (gate) { turn = epoch; }
        terminate(turn, State.STOPPED, "owner_stop");
        synchronized (gate) {
            if (turn == epoch && retiringEpoch!=turn && captureUncertain && stopCapture(turn)) {
                state = State.STOPPED; reason = "owner_stop"; publish(turn);
            }
        }
    }
    public Status status() { synchronized (gate) { return snapshot(); } }
    /** Actual device frame position compared against the immutable native
     * expression plan. A rendered phrase is not proof of heard words. */
    public org.json.JSONObject expressionDelivery(long turn){
        synchronized(gate){try{
            if(turn!=epoch||turn!=expressionEpoch||state!=State.SPEAKING||expressionPhraseClock==null)return null;
            NativeVoicePlayback.Presentation p=playback.presentation();if(p.epoch()!=playbackEpoch)return null;
            org.json.JSONObject clock=new org.json.JSONObject(expressionPhraseClock);if(!"asterion.control.native-expression-phrase-clock/1".equals(clock.optString("schema"))||clock.optInt("actualOutputSampleRateHz")!=p.sampleRate())return null;
            org.json.JSONArray rows=clock.getJSONArray("actualPlannedPhrasePcmExtents");long played=p.playedFrames(),through=0;int completed=0;
            for(int i=0;i<rows.length();i++){org.json.JSONObject row=rows.getJSONObject(i);if(row.getLong("actualPlannedEndExclusivePcmFrame")<=played){completed++;through=Math.max(through,row.getLong("actualSourceEndByte"));}}
            return new org.json.JSONObject().put("actualNativeExpressionReceiptSha256",clock.getString("actualExpressionReceiptSha256")).put("actualSpeakableTextSha256",clock.getString("actualSpeakableTextSha256")).put("actualPlaybackFramePosition",played).put("actualCompletePlannedPhraseFrameCount",completed).put("actualRenderedSourceByteBoundary",through).put("heardWordsOrUnderstandingEstablished",false);
        }catch(Exception invalid){return null;}}
    }
    /** Only the actual native expression plan and fully drained existing
     * device stream can create a completed delivery witness. No acoustic
     * perception, word alignment or owner understanding is assumed. */
    private void rememberCompletedExpression(long turn,long output){
        completedExpressionEpoch=0;completedExpressionReceipt=null;
        if(turn!=epoch||turn!=expressionEpoch||output!=playbackEpoch||expressionPhraseClock==null)return;
        try{
            NativeVoicePlayback.Snapshot actual=playback.snapshot();NativeVoicePlayback.Presentation p=playback.presentation();
            if(actual.epoch()!=output||p.epoch()!=output||!"drained".equals(actual.state())||actual.acceptedFrames()<=0||
                actual.acceptedFrames()!=actual.writtenFrames()||actual.writtenFrames()!=actual.playedFrames()||actual.droppedFrames()!=0||p.playedFrames()!=actual.playedFrames())return;
            org.json.JSONObject clock=new org.json.JSONObject(expressionPhraseClock);
            if(!"asterion.control.native-expression-phrase-clock/1".equals(clock.optString("schema"))||
                !Boolean.FALSE.equals(clock.opt("actualPlaybackOrSpeechComprehensionEstablished"))||clock.getInt("actualOutputSampleRateHz")!=p.sampleRate()||
                clock.getLong("actualOutputTotalPcmFrames")!=actual.playedFrames())return;
            org.json.JSONArray planned=clock.getJSONArray("actualPlannedPhrasePcmExtents"),extents=new org.json.JSONArray();long end=0;
            if(planned.length()==0||clock.getInt("actualAppliedSemanticPhraseCount")!=planned.length())return;
            for(int i=0;i<planned.length();i++){
                org.json.JSONObject row=planned.getJSONObject(i);long a=row.getLong("actualSourceStartByte"),b=row.getLong("actualSourceEndByte"),
                    fa=row.getLong("actualPlannedFirstPcmFrame"),fb=row.getLong("actualPlannedEndExclusivePcmFrame");
                if(a<0||b<=a||a<end||fa<0||fb<=fa||fb>actual.playedFrames())return;
                end=b;extents.put(new org.json.JSONArray().put(a).put(b));
            }
            completedExpressionReceipt=new org.json.JSONObject().put("schema","asterion.control.native-observed-complete-expression-device-delivery/1")
                .put("actualNativeExpressionReceiptSha256",clock.getString("actualExpressionReceiptSha256")).put("actualSpeakableTextSha256",clock.getString("actualSpeakableTextSha256"))
                .put("actualPlaybackSourceHostTurnEpoch",turn).put("actualPlaybackSampleRateHz",p.sampleRate()).put("actualAcceptedPcmFrames",actual.acceptedFrames())
                .put("actualWrittenPcmFrames",actual.writtenFrames()).put("actualPlayedPcmFrames",actual.playedFrames()).put("actualDroppedPcmFrames",actual.droppedFrames())
                .put("actualCompletedPlannedPhraseSourceByteSpans",extents).put("actualRenderedSourceByteBoundary",end)
                .put("actualNativePlannedDeviceStreamDrained",true).put("actualPlaybackDeviceClosed",true).put("heardWordsOrUnderstandingEstablished",false)
                .put("rawPcmOrAnswerRetained",false).put("newCaptureOrExternalExecutionAuthorized",false).toString();
            completedExpressionEpoch=turn;
        }catch(Exception invalid){completedExpressionEpoch=0;completedExpressionReceipt=null;}
    }
    public org.json.JSONObject completedExpressionDelivery(long expectedEpoch){
        synchronized(gate){try{
            if(expectedEpoch!=epoch||expectedEpoch!=completedExpressionEpoch||state!=State.STOPPED||!"completed".equals(reason)||
                activeCapture||captureUncertain||completedExpressionReceipt==null)return null;
            return new org.json.JSONObject(completedExpressionReceipt);
        }catch(Exception invalid){return null;}}
    }
    public NativeVoicePlayback.Snapshot playbackStatus() { return playback.snapshot(); }
    public NativeVoicePlayback.Presentation presentation(long expectedEpoch) {
        synchronized (gate) {
            NativeVoicePlayback.Presentation frame = playback.presentation();
            if (expectedEpoch == epoch && playbackEpoch != 0 && frame.epoch() == playbackEpoch && state == State.SPEAKING)
                return frame;
            return new NativeVoicePlayback.Presentation(0, false, 0, 0);
        }
    }

    private long replace(String selectedLanguage) {
        stop();
        synchronized (gate) {
            if (closed) throw new IllegalStateException("Voice runtime closed");
            if(retiringEpoch!=0)throw new IllegalStateException("Previous audio device teardown is still in progress");
            if (listenerFailed) throw new IllegalStateException("Voice callback delivery unavailable; recreate the host binding before restarting");
            if (captureUncertain) throw new IllegalStateException("Microphone stop is unverified; device recovery required");
            epoch=HOST_TURN_EPOCH.updateAndGet(value->Math.addExact(value,1L)); completedExpressionEpoch=0;completedExpressionReceipt=null; language = selectedLanguage; reason = ""; replyOrigin = "none";
            ended = false; pendingReply = false; queuedInputSamples = 0; nativeId = null; playbackEpoch = 0; inputSource = null;
            return epoch;
        }
    }
    private boolean live(long turn) {
        return !closed && turn == epoch && (state == State.LISTENING || state == State.PROCESSING || state == State.SPEAKING);
    }
    private NativeId currentId(long turn) { synchronized (gate) { return live(turn) ? nativeId : null; } }
    private boolean enqueueWork(long turn, Runnable task) {
        synchronized (gate) {
            if (!live(turn)) return false;
            work.execute(task); return true;
        }
    }
    private boolean stopCapture(long turn) {
        try {
            capture.stop(turn);
            synchronized (gate) { if (turn == epoch) { activeCapture = false; captureUncertain = false; } }
            return true;
        } catch (RuntimeException failed) {
            synchronized(gate){if(turn==epoch)captureUncertain=true;}
            return false;
        }
    }
    private void captureFailure(long turn) {
        boolean live;
        synchronized(gate){
            if(turn!=epoch)return;
            captureUncertain=true;live=live(turn);
        }
        if(live)terminate(turn,State.FAILED,"capture_stop_failed");
        else synchronized(gate){
            if(turn==epoch){
                state=State.FAILED;reason="capture_stop_failed";publish(turn);
            }
        }
    }
    private void listenerFailure(long turn) {
        synchronized (gate) { listenerFailed = true; }
        terminate(turn, State.FAILED, "voice_listener_failed");
    }
    private Status snapshot() {
        // The internal terminal fence prevents late PCM immediately, but the
        // physical device or dialogue cancellation can still be in progress.
        // Pollers must observe the same settlement boundary as listeners.
        boolean retiring=retiringEpoch!=0&&retiringEpoch==epoch;
        return new Status(epoch,retiring?State.PROCESSING:state,permission,muted,activeCapture,captureUncertain,
            language,replyOrigin,retiring?"device_teardown_in_progress":reason);
    }
    private void publish(long turn) {
        if (listenerFailed || retiringEpoch!=0&&retiringEpoch==turn) return;
        Status value = snapshot();
        long sequence = ++notification;
        try {
            callbacks.execute(() -> {
                synchronized (gate) {
                    if (turn != epoch || sequence != notification) return;
                    try { listener.changed(value); }
                    catch (RuntimeException failed) { listenerFailure(turn); }
                }
            });
        } catch (RuntimeException rejected) {
            // UI executor failure cannot interrupt capture/native/device teardown.
            // Mark it before termination so a rejected terminal notification does
            // not recurse. No callback is moved onto the wrong Android thread.
            listenerFailed = true;
            terminate(turn, State.FAILED, "voice_callback_dispatch_failed");
        }
    }
    private void terminate(long turn, State terminal, String why) {
        final NativeId retired; final long output;
        synchronized (gate) {
            if (!live(turn)) return;
            retired = nativeId; nativeId = null; output = playbackEpoch; playbackEpoch = 0;expressionEpoch=0;expressionPhraseClock=null;
            state = terminal; reason = why; ended = true; pendingReply = false;retiringEpoch=turn;
            // Do not publish a terminal state with a fictional closed mic or
            // drained speaker. The epoch is already fenced; retain the last
            // observed device state until the physical stop returns.
            if (retired != null) cancellation.execute(() -> cancelNative(retired, why));
        }
        try {
            if (!stopCapture(turn)) {
                synchronized (gate) {
                    if (turn == epoch) { state = State.FAILED; reason = "capture_stop_failed"; captureUncertain = true; }
                }
            }
        }
        finally {
            playback.stop(output);
            NativeVoicePlayback.Snapshot audio = playback.snapshot();
            if (audio.epoch() == output && audio.state().equals("failed")) {
                synchronized (gate) {
                    if (turn == epoch) { state = State.FAILED; reason = audio.failure(); }
                }
            }
        }
        try {
            callbacks.execute(() -> {
                try { dialogue.cancel(turn); }
                catch (RuntimeException failed) {
                    synchronized (gate) {
                        if (turn == epoch) { state = State.FAILED; reason = "dialogue_cancel_failed"; publish(turn); }
                    }
                }
            });
        } catch (RuntimeException rejected) {
            synchronized (gate) {
                if (turn == epoch) {
                    state = State.FAILED; reason = "dialogue_cancel_dispatch_failed"; listenerFailed = true;
                }
            }
        }finally{
            synchronized(gate){
                if(retiringEpoch==turn)retiringEpoch=0;
                if(turn==epoch)publish(turn);
            }
        }
        // Native cancellation remains independently scheduled, rather than
        // waiting behind an in-flight recognition or synthesis computation.
    }
    private void cancelNative(NativeId id, String why) {
        try { engine.stop(id, why); } catch (Exception ignored) {}
        try { engine.close(id); } catch (Exception ignored) {}
    }
    @Override public void close() {
        synchronized (gate) {
            if (closed) return;
            stop(); closed = true;
            playback.close(); work.shutdown(); cancellation.shutdown();
        }
    }
}
