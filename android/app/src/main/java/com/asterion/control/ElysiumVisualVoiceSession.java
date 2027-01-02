package com.asterion.control;

import android.content.Context;
import android.os.Handler;
import android.os.Looper;
import org.json.JSONObject;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;
import java.util.concurrent.Future;
import java.util.concurrent.atomic.AtomicLong;
import java.util.function.BooleanSupplier;

/** One explicitly opened visual conversation, with the same live source
 * lease and native dialogue that the Elysium screen text UI uses. Native
 * microphone and speech runtime are the existing accepted routes. No
 * automatic screen capture, background microphone, separate intelligence,
 * durable conversation or connector/action dispatch. */
final class ElysiumVisualVoiceSession implements AutoCloseable {
    interface View {void state(String text);void heard(String text);void reply(String text);default void presencePlan(JSONObject plan){}default void resumable(boolean available){}default void languageAlternatives(boolean available){}default void ordinaryVoiceExchange(ElysiumOrdinaryHandoff.Exchange exchange){}default void nativeVisual(ElysiumDialogueVisual.Presentation visual){}}
    private final Context app;
    private final Handler ui=new Handler(Looper.getMainLooper());
    private final ElysiumScreenUnderstanding.Lease lease;
    private final ElysiumScreenUnderstanding.Engine engine;
    private final BooleanSupplier ownerVisible;
    private final View view;
    private final NativeVoiceMicrophone microphone;
    private final NativeVoiceContinuity continuity=new NativeVoiceContinuity();
    private final NativeVoicePrefixUnderstanding prefixUnderstanding=new NativeVoicePrefixUnderstanding();
    private final ExecutorService work=Executors.newSingleThreadExecutor(r->{Thread t=new Thread(r,"Elysium visual conversation");t.setDaemon(true);return t;});
    private final AtomicLong dialogueGeneration=new AtomicLong();
    private volatile boolean closed;
    private NativeVoiceRuntime runtime;
    private NativeVoiceMicrophone.TurnCapture capture;
    private NativeVoiceKernelEngine.ActiveBinding binding;
    private Future<?> pending;
    private long epoch;
    private String acceptedAcousticRevision;
    private NativeVoiceRuntime.Recognition acceptedAcousticRecognition;
    private long ownerInterruptedEpoch,ownerInterruptionWithoutSourceEpoch;
    private volatile NativeWakeGate wakeGate;
    private long wakeOnlyEpoch;
    private long continuationDeliveryEpoch;private long visualOnlyEpoch;
    private long recoverableAcousticAbstentionEpoch,untranscribedObservationEpoch;
    private boolean acousticRetryUsed;
    private java.util.List<NativeVoicePrefixUnderstanding.ReviewedLanguageCandidate> reviewedLanguageCandidates=java.util.List.of();
    private long reviewedLanguageHostEpoch;
    java.util.List<NativeVoicePrefixUnderstanding.ReviewedLanguageCandidate> reviewedLanguageCandidates(){return reviewedLanguageCandidates;}
    private void retireReviewedLanguageCandidates(){reviewedLanguageHostEpoch=0;reviewedLanguageCandidates=java.util.List.of();presentation(()->view.languageAlternatives(false));}
    ElysiumVoiceTextCorrection.Draft consumeReviewedLanguageCandidate(NativeVoicePrefixUnderstanding.ReviewedLanguageCandidate selected){
        if(closed||runtime!=null||pending!=null||!lease.current()||selected==null||!reviewedLanguageCandidates.contains(selected))return null;
        // The owner chooses editable text, not an accepted acoustic
        // interpretation or automatic submission. Native dialogue sees the
        // eventual explicitly submitted text as a new ordinary source.
        try{NativeVoiceKernelEngine.ActiveBinding binding=NativeVoiceKernelEngine.activeBinding(selected.language());if(binding.generation()!=selected.generation()||!binding.id().equals(selected.acceptance())||!binding.artifact().equals(selected.artifact())){retireReviewedLanguageCandidates();view.state("That alternate recognition source is no longer current.");return null;}}
        catch(Exception|LinkageError revoked){retireReviewedLanguageCandidates();view.state("That alternate recognition source is no longer current.");return null;}
        ElysiumVoiceTextCorrection.Draft draft=lease.reviewAlternateVoiceText(selected,reviewedLanguageHostEpoch);retireReviewedLanguageCandidates();return draft;
    }
    private record PausedReply(long turn,long generation,NativeVoiceRuntime.Dialogue.Reply reply){}
    private PausedReply pausedReply;

    private Runnable unlink;
    private volatile ElysiumVoiceCandidate synthesisCandidate;
    private final java.util.concurrent.atomic.AtomicReference<ElysiumCharacterVoiceReference.Lease> pendingSavedVoiceReference=new java.util.concurrent.atomic.AtomicReference<>();
    private final java.util.concurrent.atomic.AtomicReference<ElysiumVoiceCandidate> pendingRecoveredVoiceReference=new java.util.concurrent.atomic.AtomicReference<>();
    private void retirePendingVoiceReferences(){
        var saved=pendingSavedVoiceReference.getAndSet(null);if(saved!=null)saved.close();
        var recovered=pendingRecoveredVoiceReference.getAndSet(null);if(recovered!=null)recovered.close();
    }

    private ElysiumFloatingCharacter.ReviewedPresentation currentCharacter;
    private volatile ControlCognitionRuntime.ReadingPin dialogueReadingPin;
    boolean dialogueReadingsSelected(){return dialogueReadingPin!=null;}
    void selectDialogueReadings(ControlCognitionRuntime.ReadingPin pin){
        if(closed)return;
        if(pin!=null&&!pin.equals(ControlCognitionRuntime.selectedReadingPin(app))){view.state("The reviewed Japanese reading source changed. Select a current source first.");return;}
        retireReviewedLanguageCandidates();stopInternal(false);dialogueReadingPin=pin;
        view.state(pin==null?"Dialogue uses its existing local pronunciation.":"Reviewed Japanese readings selected for this foreground conversation only. Pronunciation quality remains unverified.");
    }
    private NativeVoiceKernelEngine.ReadingSource foregroundReadingSource(){
        final ControlCognitionRuntime.ReadingPin pin=dialogueReadingPin;if(pin==null)return null;
        return new NativeVoiceKernelEngine.ReadingSource(){
            private ControlCognitionRuntime.ReadingLease source;
            private synchronized ControlCognitionRuntime.ReadingLease current()throws Exception{
                if(!visible()||!pin.equals(dialogueReadingPin)||!pin.equals(ControlCognitionRuntime.selectedReadingPin(app)))throw new SecurityException("foreground_dialogue_reading_scope_retired");
                if(source==null)source=ControlCognitionRuntime.get(app).readingLease(pin);source.validate();return source;
            }
            @Override public JSONObject project(String text)throws Exception{JSONObject result=current().project(text);current();return result;}
            @Override public void validate()throws Exception{current();}
        };
    }
    void selectSynthesisCandidate(ElysiumVoiceCandidate selected){
        if(closed||selected!=null&&!selected.current()){if(selected!=null)selected.close();return;}
        retireReviewedLanguageCandidates();stopInternal(false);if(synthesisCandidate!=null)synthesisCandidate.close();synthesisCandidate=selected;
        if(selected!=null&&selected.characterScope()!=null){currentCharacter=selected.characterScope();lease.rememberCharacterVoice(selected);}
        else lease.forgetCharacterVoice(currentCharacter);
        if(selected!=null)view.state(selected.label()+" selected. Source applicability will be checked natively for every answer; not a qualified character voice."+(selected.characterScope()!=null&&!ElysiumCharacterVoiceReference.grantsCurrent(app,selected.originalReferences())?" This selection remains current-dialogue only; future references require existing persistent document read grants.":""));
        else view.state("Generic experimental local synthesis selected.");
    }
    void selectCharacterSynthesisCandidate(ElysiumVoiceCandidate selected,ElysiumFloatingCharacter.ReviewedPresentation displayed){
        if(selected==null||closed){if(selected!=null)selected.close();return;}
        try{ElysiumVoiceCandidate scoped=selected.forCharacter(displayed);selected.close();selectSynthesisCandidate(scoped);}
        catch(Exception|OutOfMemoryError unavailable){selected.close();view.state("The selected character representation changed; the prior voice selection was retained.");}
    }
    boolean canRememberCharacterVoice(ElysiumFloatingCharacter.ReviewedPresentation displayed){
        ElysiumVoiceCandidate candidate=synthesisCandidate;
        return !closed&&candidate!=null&&candidate.current()&&candidate.characterScope()!=null&&ElysiumVoiceCandidate.sameScope(candidate.characterScope(),displayed)&&candidate.exactOriginalReferences()&&ElysiumCharacterVoiceReference.grantsCurrent(app,candidate.originalReferences());
    }
    String rememberedVoiceDescription(ElysiumFloatingCharacter.ReviewedPresentation displayed){
        if(!canRememberCharacterVoice(displayed))return "";
        StringBuilder text=new StringBuilder();for(var s:synthesisCandidate.originalReferences())text.append(s.role()).append(" · ").append(s.sha()).append('\n');return text.toString();
    }
    /** The owner reviewed these exact source pins and explicitly elected a
     * future reference. Revalidate original bytes on the worker; no capture
     * or microphone is started by remembering a presentation. */
    void rememberCharacterVoice(ElysiumFloatingCharacter.ReviewedPresentation displayed){
        if(!canRememberCharacterVoice(displayed)||runtime!=null||pending!=null)return;
        ElysiumVoiceCandidate candidate=synthesisCandidate;long token=dialogueGeneration.incrementAndGet();
        BooleanSupplier retired=()->closed||dialogueGeneration.get()!=token||synthesisCandidate!=candidate||!lease.current()||!displayed.current().getAsBoolean();
        view.state("Revalidating the exact original Character voice references…");
        try{pending=work.submit(()->{
            ElysiumCharacterVoiceReference.Lease saved=null;
            try{saved=ElysiumCharacterVoiceReference.remember(app,displayed,candidate,retired);}catch(Exception|OutOfMemoryError unavailable){}
            final ElysiumCharacterVoiceReference.Lease exact=saved;
            if(exact!=null){if(retired.getAsBoolean()){exact.close();ui.post(()->{if(!closed&&dialogueGeneration.get()==token)pending=null;});return;}pendingSavedVoiceReference.set(exact);if(retired.getAsBoolean()){if(pendingSavedVoiceReference.compareAndSet(exact,null))exact.close();ui.post(()->{if(!closed&&dialogueGeneration.get()==token)pending=null;});return;}}
            boolean posted=ui.post(()->{
                if(exact!=null&&!pendingSavedVoiceReference.compareAndSet(exact,null))return;
                if(dialogueGeneration.get()!=token||closed){if(exact!=null)exact.close();return;}
                pending=null;if(retired.getAsBoolean()){if(exact!=null)exact.close();return;}
                if(exact==null){view.state("The exact source or existing read grant changed. No new reference was admitted.");return;}
                try{candidate.attachVoiceReferenceLease(exact);lease.rememberCharacterVoice(candidate);view.state("Exact Character voice source references remembered for future conversations. No raw audio, voice qualification or microphone activation.");}
                catch(Exception unavailable){exact.close();view.state("The saved reference could not bind to the current Character. Reselect the exact source before using it.");}
            });
            if(!posted&&exact!=null&&pendingSavedVoiceReference.compareAndSet(exact,null))exact.close();
        });}catch(java.util.concurrent.RejectedExecutionException destroyed){view.state("Character source reference worker unavailable.");}
    }
    void forgetRememberedCharacterVoice(ElysiumFloatingCharacter.ReviewedPresentation displayed){
        if(closed||displayed==null||!displayed.current().getAsBoolean())return;
        stopInternal(false);ElysiumCharacterVoiceReference.forget(app,displayed);lease.forgetCharacterVoice(displayed);
        ElysiumVoiceCandidate candidate=synthesisCandidate;
        if(candidate!=null&&candidate.hasRetainedVoiceReference()&&candidate.characterScope()!=null&&ElysiumVoiceCandidate.sameScope(candidate.characterScope(),displayed)){candidate.close();synthesisCandidate=null;}
        view.state("Saved Character voice references removed. No Android read grant was changed. Start talking or select a reviewed source.");
    }
    boolean sourceCandidateCurrent(){return synthesisCandidate!=null&&synthesisCandidate.current();}
    boolean complementaryVoiceSourceAvailable(){return synthesisCandidate!=null&&synthesisCandidate.complementarySourceCanBeAdded();}
    void addSynthesisCandidate(ElysiumVoiceCandidate additional){
        if(closed||additional==null){if(additional!=null)additional.close();return;}
        retireReviewedLanguageCandidates();stopInternal(false);ElysiumVoiceCandidate current=synthesisCandidate;
        ElysiumVoiceCandidate scoped=null;
        try{
            if(current!=null&&current.characterScope()!=null){scoped=additional.forCharacter(current.characterScope());}
            ElysiumVoiceCandidate composed=ElysiumVoiceCandidate.combine(current,scoped==null?additional:scoped);
            if(current!=null)current.close();additional.close();synthesisCandidate=composed;
            if(composed.characterScope()!=null)lease.rememberCharacterVoice(composed);
            view.state(composed.label()+" selected. Each applicable original source component is applied in the same native synthesis; no character-voice qualification.");
        }catch(Exception|OutOfMemoryError unavailable){additional.close();view.state("Select the complementary native source type. The current reviewed voice candidate was retained.");}
        finally{if(scoped!=null)scoped.close();}
    }


    private final Runnable monitor=this::monitor;
    ElysiumVisualVoiceSession(Context owner,ElysiumScreenUnderstanding.Lease lease,ElysiumScreenUnderstanding.Engine engine,BooleanSupplier ownerVisible,View view){
        app=owner.getApplicationContext();this.lease=lease;this.engine=engine;this.ownerVisible=ownerVisible;this.view=view;microphone=new NativeVoiceMicrophone(app);
        ElysiumScreenUnderstanding.Lease.VoicePresentation restored=lease.takeVoicePresentation();
        if(restored!=null){synthesisCandidate=restored.candidate();dialogueReadingPin=restored.readings();}
    }
    String retainedPresentationDescription(){
        String voice=sourceCandidateCurrent()?synthesisCandidate.label():"Generic experimental local synthesis";
        return voice+(dialogueReadingsSelected()?" · reviewed Japanese readings":"");
    }
    private boolean visible(){
        ElysiumVoiceCandidate selected=synthesisCandidate;
        if(closed||!lease.current()||lease.sourceChangeInProgress()||!ownerVisible.getAsBoolean()||selected!=null&&!selected.current()||dialogueReadingPin!=null&&!dialogueReadingPin.equals(ControlCognitionRuntime.selectedReadingPin(app)))return false;
        try{
            android.os.PowerManager power=app.getSystemService(android.os.PowerManager.class);
            android.app.KeyguardManager keys=app.getSystemService(android.app.KeyguardManager.class);
            return power!=null&&power.isInteractive()&&keys!=null&&!keys.isDeviceLocked()&&!keys.isKeyguardLocked()&&NativeVoiceMicrophone.available(app);
        }catch(RuntimeException unavailable){return false;}
    }
    private void post(Runnable action){ui.post(()->{if(!closed)action.run();});}
    private NativeVoiceDeviceRoute.Selection routes=NativeVoiceDeviceRoute.Selection.SYSTEM;
    boolean active(){return runtime!=null||pending!=null;}
    String selectedRouteLabel(boolean input){return routes.label(input);}
    void chooseAudioRoute(boolean input,NativeVoiceDeviceRoute.Pin chosen){
        if(closed||active()||!lease.current())return;try{NativeVoiceDeviceRoute.resolve(app,chosen);routes=routes.with(input,chosen);view.state((input?"Microphone":"Reply output")+": "+routes.label(input)+". Start talking when ready; no audio route opened.");}
        catch(RuntimeException unavailable){view.state("Selected audio device is no longer available. Review the current devices.");}
    }
    String selectedInputLanguage(){return lease.foregroundInputLanguage(VoiceReplyPolicy.language(VoiceLanguageSettings.locale(app)));}
    void chooseInputLanguage(NativeVoiceKernelEngine.ActiveBinding selected){
        if(closed||selected==null||!lease.current()||runtime!=null||pending!=null||!lease.chooseForegroundInputLanguage(selected.language()))return;
        // Choosing a locale is not microphone consent. Start talking again
        // only after the owner explicitly presses the existing control;
        // start() independently reopens the exact current signed binding.
        view.state("Input language: "+java.util.Locale.forLanguageTag(selected.language()).getDisplayName()+". The same conversation remains available. Start talking when ready.");
    }
    void start(){startWithWake(null);}
    void startWake(String phrase){
        try{startWithWake(new NativeWakeGate(phrase));}catch(IllegalArgumentException invalid){view.state("Choose one to three words for the wake phrase.");}
    }
    private void startWithWake(NativeWakeGate requestedWake){
        if(closed||runtime!=null||pending!=null)return;retireReviewedLanguageCandidates();
        if(synthesisCandidate!=null&&!synthesisCandidate.current()){synthesisCandidate.close();synthesisCandidate=null;view.state("The character voice source changed. Select a current source or explicitly start with generic voice.");return;}
        if(!visible()||!microphone.canBegin()){view.state("Native microphone permission or the foreground conversation is unavailable.");return;}
        wakeGate=requestedWake;wakeOnlyEpoch=0;
        view.state("Checking the exact accepted local speech model…");
        long startToken=dialogueGeneration.incrementAndGet();
        pending=work.submit(()->{
            NativeVoiceKernelEngine.ActiveBinding current=null;
            try{current=NativeVoiceKernelEngine.activeBinding(selectedInputLanguage());}catch(Exception|LinkageError unavailable){}
            NativeVoiceKernelEngine.ActiveBinding selected=current;
            post(()->{
                if(dialogueGeneration.get()!=startToken)return;
                pending=null;if(!visible()||!microphone.canBegin())return;
                if(selected!=null&&!selected.language().equals(selectedInputLanguage())){startWithWake(requestedWake);return;}
                if(selected==null){wakeGate=null;view.state("No accepted local speech model is available for this language. Continue with text.");return;}
                try{
                    binding=selected;capture=microphone.turnCapture(true,routes);continuity.arm(lease,binding);
                    runtime=NativeVoiceControl.accepted(app,binding,capture,new NativeVoiceRuntime.Listener(){
                        public void changed(NativeVoiceRuntime.Status status){onStatus(status);}
                        public boolean wantsProvisionalHypotheses(){return wakeGate==null;}
                        public void provisional(long turn,NativeVoiceRuntime.ProvisionalHypothesis result){
                            if(closed||runtime==null||turn!=epoch||!visible()||wakeGate!=null)return;
                            view.heard("Provisional: "+result.leadingCandidate());
                            final long generation=dialogueGeneration.get();final JSONObject context=lease.currentVoicePrefixContext();
                            boolean changed=prefixUnderstanding.offer(result,(source,invocation,cancelled)->engine.observeVoicePrefix(source,invocation,context,cancelled),
                                ()->!closed&&runtime!=null&&turn==epoch&&visible()&&dialogueGeneration.get()==generation&&lease.currentVoicePrefixContext()==context&&runtime.status().state()==NativeVoiceRuntime.State.LISTENING,
                                actual->{view.state(NativeVoicePrefixUnderstanding.label(actual));String conditional=NativeVoicePrefixUnderstanding.candidatePreview(actual);if(!conditional.isEmpty())view.heard("Provisional: "+result.leadingCandidate()+"\n"+conditional);});
                            if(changed)view.state("Listening; interpreting the revised current acoustic candidate conditionally.");
                        }
                        public void recognized(long turn,NativeVoiceRuntime.Recognition result){
                            if(closed||runtime==null||turn!=epoch)return;
                            prefixUnderstanding.reset();
                            NativeWakeGate cue=wakeGate;
                            if(cue!=null){
                                // Before the exact accepted wake cue, never
                                // publish provisional/ambient text or admit it
                                // as experience in the common intelligence.
                                NativeWakeGate.ForegroundMatch match=cue.foreground(result.acquired()&&result.finalSegment()?result.transcript():null);
                                acceptedAcousticRevision=match.exactRequest()!=null?result.acousticRevisionReceipt():null;
                                acceptedAcousticRecognition=match.exactRequest()!=null?result:null;
                                view.heard(!match.matched()?"":match.cueOnly()?"Wake phrase accepted.":match.exactRequest());
                                return;
                            }
                            // A complete accepted transcript resets the repair
                            // opportunity. A native abstention with exact
                            // lexical evidence may request one fresh utterance,
                            // but never send its candidate text to cognition.
                            if(result.acquired()&&result.finalSegment())acousticRetryUsed=false;
                            recoverableAcousticAbstentionEpoch=!result.acquired()&&!result.finalSegment()&&"accepted_model_abstained".equals(result.status())&&result.unacceptedFinalLexicalReceipt()!=null?turn:0;
                            NativeVoiceMicrophone.AcceptedPcmReceipt untranscribedPcm=!result.acquired()&&!result.finalSegment()&&capture!=null?capture.takeSourceReceipt(turn):null;
                            if(untranscribedPcm!=null&&result.untranscribedAcousticObservationReceipt()!=null&&lease.recordUntranscribedAcousticObservation(untranscribedPcm,result.untranscribedAcousticObservationReceipt()))untranscribedObservationEpoch=turn;
                            if(recoverableAcousticAbstentionEpoch==turn&&result.unacceptedFinalLexicalReceipt().contains("actualConditionalSelectedLanguageRecovery")&&untranscribedPcm!=null){
                                reviewedLanguageCandidates=NativeVoicePrefixUnderstanding.sameOriginalLanguageCandidates(result,untranscribedPcm);
                                if(!reviewedLanguageCandidates.isEmpty()){reviewedLanguageHostEpoch=untranscribedPcm.epoch();recoverableAcousticAbstentionEpoch=0;view.languageAlternatives(true);}
                            }
                            acceptedAcousticRevision=result.acquired()&&result.finalSegment()?result.acousticRevisionReceipt():null;
                            acceptedAcousticRecognition=result.acquired()&&result.finalSegment()?result:null;
                            String alternatives=NativeVoicePrefixUnderstanding.finalAlternatives(result);if(!reviewedLanguageCandidates.isEmpty())alternatives+=(alternatives.isEmpty()?"":"\n\n")+"The same actual audio also yielded conditional candidates in other selected languages. Review them as editable text.";
                            view.heard(result.acquired()&&result.finalSegment()&&result.transcript()!=null?result.transcript():alternatives.isEmpty()?(untranscribedObservationEpoch==turn?"No accepted transcript. The actual sound measurement remains available in this foreground conversation.":"No accepted complete transcript."):alternatives+"\nNo dialogue submitted.");
                        }
                    },new NativeVoiceRuntime.Dialogue(){
                        @Override public boolean submit(long turn,String text,String language,Reply reply){
                            if(!visible()||turn!=epoch)return false;
                            NativeWakeGate cue=wakeGate;
                            if(cue!=null){
                                NativeWakeGate.ForegroundMatch match=cue.foreground(text);
                                if(match.exactRequest()==null){
                                    if(capture!=null)capture.retireSourceReceipt();acceptedAcousticRevision=null;acceptedAcousticRecognition=null;
                                    if(!match.matched()){reply.failed("wake_not_matched");return true;}
                                    // A cue without a request is not a failed
                                    // cognitive task: only this explicitly armed
                                    // foreground turn may open the next utterance.
                                    wakeGate=null;wakeOnlyEpoch=turn;reply.failed("wake_cue_only");return true;
                                }
                                wakeGate=null;text=match.exactRequest();
                                // The cue only gates dispatch. Keep the exact
                                // full native transcript and PCM receipt for
                                // cognition; never claim the stripped tail was
                                // the accepted original acoustic source.
                            }
                            long token=dialogueGeneration.incrementAndGet();NativeVoiceMicrophone.AcceptedPcmReceipt actualPcm=capture==null?null:capture.takeSourceReceipt(turn);String acousticRevision=acceptedAcousticRevision;acceptedAcousticRevision=null;JSONObject interruption=lease.pendingOwnerInterruption(actualPcm);
                            NativeVoiceRuntime.Recognition accepted=acceptedAcousticRecognition;acceptedAcousticRecognition=null;
                            lease.prepareVoiceInput(text,actualPcm,acousticRevision,interruption);
                            return runDialogue(turn,token,reply,text,actualPcm,acousticRevision,interruption,accepted,false);
                        }
                        @Override public void cancel(long turn){if(turn==epoch)cancelPending();}
                    },synthesisCandidate,true,foregroundReadingSource());
                    runtime.selectVoice(synthesisCandidate==null?"asterion.experimental.formant":synthesisCandidate.voice(),true);begin();
                }catch(RuntimeException denied){stop();view.state("The exact local microphone or playback session could not open.");}
            });
        });
    }
    private boolean runDialogue(long turn,long token,NativeVoiceRuntime.Dialogue.Reply reply,String input,NativeVoiceMicrophone.AcceptedPcmReceipt actualPcm,
                                String acousticRevision,JSONObject interruption,NativeVoiceRuntime.Recognition accepted,boolean resume){
        try{pending=work.submit(()->{
            String answer=null,nativeLocale="",expression=null,objectiveState="",contextualNote="",progressiveFinal=null,failureReason="visual_meaning_unresolved";JSONObject presencePlan=null,acousticClarification=null,frontier=null;boolean waiting=false,fulfilled=false,continuationDelivery=false;
            BooleanSupplier stop=()->closed||dialogueGeneration.get()!=token||!lease.current();
            java.util.function.Consumer<ElysiumScreenUnderstanding.ProgressPresentation> observer=actual->post(()->{
                if(dialogueGeneration.get()!=token||runtime==null||turn!=epoch||!visible())return;
                if(actual.nativeProgressiveSpeechOffer()!=null&&reply.progressive(actual.nativeProgressiveSpeechOffer())){
                    try{JSONObject offer=new JSONObject(actual.nativeProgressiveSpeechOffer());view.reply(offer.getJSONObject("actualExactNativeProofPrefix").getJSONObject("body").getString("actualExactPrefixText"));}catch(Exception ignored){}
                }else if(!actual.nativePreview().isBlank())view.reply("Provisional source answer:\n"+actual.nativePreview());
                view.state(actual.awaitingResources()?"Original source analysis awaits a current resource grant.":actual.label().isBlank()?"Understanding the original utterance and scene…":actual.label());
            });
            try{
                if(resume&&!binding.equals(NativeVoiceKernelEngine.activeBinding(binding.language())))throw new SecurityException("accepted speech binding changed before source resume");
                JSONObject result=resume?lease.resume(stop,engine,observer):lease.askVoice(input,actualPcm,acousticRevision,interruption,stop,engine,observer,accepted);
                // Continue genuine computation, not an exhausted grant or
                // a waiting external action. Preserve the accepted utterance
                // and exact source packet across each native checkpoint.
                // Interruption invalidates the token and is checked before
                // every renewal; no newer screen capture is admitted here.
                long previousWork=-1;String previousCheckpoint="";
                while(result!=null&&"suspended".equals(result.optString("state"))&&!stop.getAsBoolean()){
                    ElysiumScreenUnderstanding.ProgressPresentation actual=lease.pendingPresentation();
                    JSONObject progress=result.optJSONObject("progress"),checkpoint=result.optJSONObject("checkpoint");
                    long total=progress==null?-1:progress.optLong("workTotal",-1);String pin=checkpoint==null?"":checkpoint.optString("digest");
                    if(actual==null||!actual.resumable()||actual.awaitingResources()||total<=previousWork||total<0||pin.isEmpty()||pin.equals(previousCheckpoint)||progress.optBoolean("zeroProgress")||!lease.resumeAvailable())break;
                    if(!binding.equals(NativeVoiceKernelEngine.activeBinding(binding.language())))throw new SecurityException("accepted speech binding changed before source continuation");
                    previousWork=total;previousCheckpoint=pin;
                    result=lease.resumeExact(stop,engine,observer);
                }
                if(stop.getAsBoolean())return;
                if(result!=null){
                    ControlCognitivePresentation.Reply shown=ControlCognitivePresentation.interaction(result);objectiveState=shown.completionLabel();contextualNote=ElysiumScreenUnderstanding.contextualPreviewNote(result);if(!contextualNote.isBlank())objectiveState+=(objectiveState.isBlank()?"":" · ")+contextualNote;fulfilled=shown.objectiveComplete();if(result.optJSONObject("actualResumedLiveObservationRevision")!=null)objectiveState+=(objectiveState.isBlank()?"":" · ")+"Re-evaluated the original question using the newer authorized preview.";if(AssistantNativeSpeech.distinctConditionalAcousticMeaning(result))objectiveState+=(objectiveState.isBlank()?"":" · ")+"Distinct conditional acoustic readings; answering the accepted transcript.";
                    waiting="suspended".equals(result.optString("state"));
                    if(waiting){
                        ElysiumScreenUnderstanding.ProgressPresentation actual=lease.pendingPresentation();
                        answer=actual!=null&&!actual.nativePreview().isBlank()?actual.nativePreview():shown.meaningful()?shown.text():null;
                    }else{
                        if(shown.exactActionProposal())answer="That requires a separate authorized review outside this foreground conversation.";
                        else{
                            String exactNative=result.optString("answer","");
                            // Keep UI qualification in the visible state, not
                            // injected into the source-native spoken sentence.
                            // The common typed outcome still controls whether
                            // this was a completed objective.
                            answer=NativeReadbackText.prose(shown.communicative()&&!exactNative.isBlank()?exactNative:shown.text());
                        }
                        // A qualified unresolved source-role question is an
                        // actual conversation turn, never objective success.
                        // Preserve the complete exact native alternatives.
                        frontier=shown.exactActionProposal()?null:ElysiumScreenUnderstanding.semanticFrontierPrompt(result);
                        if(frontier!=null)answer=frontier.optString("exactPrompt");
                        if((shown.communicative()||frontier!=null)&&!shown.exactActionProposal()){
                            nativeLocale=AssistantNativeSpeech.language(result,result.optString("answer",""));
                            expression=AssistantNativeSpeech.expression(result,answer);presencePlan=ControlAffect.nativePresencePlan(result);JSONObject nativeProgressive=result.optJSONObject("nativeProgressiveSpeechDelivery");if(nativeProgressive!=null&&"asterion.control.native-progressive-proof-speech-final/1".equals(nativeProgressive.optString("schema")))progressiveFinal=nativeProgressive.toString();
                            JSONObject nativeAnswers=result.optJSONObject("answers");
                            if(nativeAnswers!=null&&answer.equals(result.optString("answer","")))acousticClarification=nativeAnswers.optJSONObject("actualNativeConditionalAcousticClarification");
                            continuationDelivery=nativeAnswers!=null&&expression!=null&&answer.equals(result.optString("answer",""))&&Boolean.TRUE.equals(nativeAnswers.opt("actualRetainedProofUnitsReRealized"))&&nativeAnswers.optJSONObject("actualNativeInterruptedDeliveryContinuation")!=null;
                        }
                    }
                }
                else {failureReason="native_dialogue_result_unavailable";waiting=lease.resumeAvailable();}
            }catch(InterruptedException interrupted){Thread.currentThread().interrupt();if(stop.getAsBoolean())return;failureReason="native_dialogue_interrupted";waiting=lease.resumeAvailable();}
            catch(SecurityException revoked){failureReason="native_dialogue_source_revoked";waiting=false;}
            catch(Exception unavailable){failureReason="native_dialogue_transport_unavailable";waiting=lease.resumeAvailable();}
            if(!"visual_meaning_unresolved".equals(failureReason)){answer=null;fulfilled=false;expression=null;progressiveFinal=null;presencePlan=null;frontier=null;acousticClarification=null;continuationDelivery=false;}
            if(waiting&&answer==null){ElysiumScreenUnderstanding.ProgressPresentation retained=lease.resumableFailurePresentation();if(retained!=null&&!retained.nativePreview().isBlank())answer=retained.nativePreview();}
            String exact=answer,exactLocale=nativeLocale,exactExpression=expression,exactObjectiveState=objectiveState,exactContextualNote=contextualNote,exactProgressiveFinal=progressiveFinal,exactFailure=failureReason;JSONObject exactPresence=presencePlan,exactAcousticClarification=acousticClarification,exactFrontier=frontier;
            boolean paused=waiting,exactFulfilled=fulfilled,exactContinuationDelivery=continuationDelivery;
            post(()->{
                if(dialogueGeneration.get()!=token||runtime==null||turn!=epoch||!visible())return;
                pending=null;
                ElysiumDialogueVisual.Presentation actualVisual=paused||!"visual_meaning_unresolved".equals(exactFailure)?null:lease.dialogueVisual();
                presentation(()->view.nativeVisual(actualVisual));
                if(paused){
                    view.presencePlan(null);if(exact!=null&&!exact.isBlank())view.reply("Provisional source answer:\n"+exact);
                    if(lease.resumeAvailable()){
                        // Keep the *same* pending accepted native dialogue
                        // reply, never synthesize a provisional answer or
                        // reopen the microphone to resume an exact cursor.
                        pausedReply=new PausedReply(turn,token,reply);view.resumable(true);view.state("Original objective paused. Resume its exact source analysis when ready.");return;
                    }
                    view.resumable(false);reply.failed("no_current_resumable_source_checkpoint");return;
                }
                pausedReply=null;view.resumable(false);
                if(!VoiceReplyPolicy.hasSpeechText(exact)){
                    if(actualVisual!=null&&lease.dialogueVisualCurrent(actualVisual)){
                        continuity.stop();visualOnlyEpoch=turn;view.reply("");view.ordinaryVoiceExchange(null);view.state("Native visual answer available; no reply audio was produced. Settling the current voice route.");
                        // Settles the exact accepted voice route without
                        // inventing a spoken sentence or re-opening capture.
                        reply.reviewRequired();
                    }else reply.failed(exactFailure);
                    return;
                }
                view.reply(exact+(exactContextualNote.isBlank()?"":"\n\n"+exactContextualNote));
                view.ordinaryVoiceExchange(exactContextualNote.isBlank()?lease.voiceExchangePresented(exact):null);if(exactAcousticClarification!=null)lease.recordPresentedAcousticClarification(exactAcousticClarification,exact);if(exactFrontier!=null)lease.recordPresentedSemanticFrontier(exactFrontier,exact);
                if(!exactObjectiveState.isBlank())view.state(exactObjectiveState);view.presencePlan(exactPresence);
                continuationDeliveryEpoch=exactContinuationDelivery?turn:0;
                reply.completeProgressive(exact,exactLocale,exactExpression,exactFulfilled,exactProgressiveFinal);
            });
        });return true;}catch(RuntimeException rejected){return false;}
    }
    void resumePrevious(){
        PausedReply paused=pausedReply;
        if(closed||paused==null||runtime==null||pending!=null||paused.turn()!=epoch||paused.generation()!=dialogueGeneration.get()||
            runtime.status().state()!=NativeVoiceRuntime.State.PROCESSING||!visible())return;
        if(!lease.resumeAvailable()){pausedReply=null;view.resumable(false);paused.reply().failed("original_source_checkpoint_revoked");return;}
        pausedReply=null;view.resumable(false);view.state("Resuming the exact original native objective…");
        long token=dialogueGeneration.incrementAndGet();
        if(!runDialogue(paused.turn(),token,paused.reply(),null,null,null,null,null,true))paused.reply().failed("resume_worker_unavailable");
    }
    private void begin(){
        if(runtime==null||!visible()||!microphone.canBegin())throw new IllegalStateException("Local foreground voice route not available");
        acceptedAcousticRevision=null;acceptedAcousticRecognition=null;untranscribedObservationEpoch=0;epoch=runtime.beginInput(binding.rate(),binding.channels(),binding.language(),NativeVoiceRuntime.Input.OWNER_MICROPHONE);
        view.heard("");view.state(lease.hasVisualObservation()?"Opening the local microphone for the selected screen…":"Opening the local microphone for this foreground conversation…");
        microphone.begin(capture,runtime,epoch,binding,this::visible,true);
        ui.removeCallbacks(monitor);ui.post(monitor);
    }
    private void onStatus(NativeVoiceRuntime.Status status){
        if(closed||runtime==null||status.epoch()!=epoch)return;
        switch(status.state()){
            case LISTENING -> view.state(status.microphoneActive()?(wakeGate==null?"Listening locally. Speak and pause.":"Listening once for “"+wakeGate.cue+"”. Say the phrase and your request, or just the phrase."): "Opening the exact accepted microphone route.");
            case PROCESSING -> {prefixUnderstanding.reset();view.state(wakeGate!=null?"Microphone closing; checking the accepted local wake phrase.":lease.hasVisualObservation()?"Microphone closing; understanding this screen and the utterance together.":"Microphone closing; understanding the original utterance and conversation.");}
            case SPEAKING -> {
                if(unlink==null)unlink=ElysiumOverlayService.linkSpeechArticulation(runtime,epoch);
                view.state(synthesisCandidate==null?"Speaking the native answer. Voice quality remains unqualified.":"Speaking the source-grounded answer with "+synthesisCandidate.label()+". Voice quality remains unqualified.");
            }
            case FAILED,INTERRUPTED,STOPPED -> {
                retireArticulation();
                if(visualOnlyEpoch==epoch){visualOnlyEpoch=0;
                    if(status.state()==NativeVoiceRuntime.State.STOPPED&&"owner_review_required".equals(status.reason())&&!status.microphoneActive()&&!status.microphoneStateUncertain()){
                        stopInternal(false);view.state("Native visual answer remains available. No speech was produced. Start talking again when ready.");return;}
                }
                if(continuity.waiting())return;
                boolean wakeOnly=status.state()==NativeVoiceRuntime.State.FAILED&&wakeOnlyEpoch==epoch&&"wake_cue_only".equals(status.reason());wakeOnlyEpoch=0;
                if(wakeGate!=null){String reason=status.reason();stopInternal(false);view.state(status.microphoneStateUncertain()?"Microphone closure unconfirmed. Review Android microphone access.":"wake_not_matched".equals(reason)?"Wake phrase not recognized. No request submitted; microphone closed.":"No accepted wake request. Microphone closed.");return;}
                if(status.state()==NativeVoiceRuntime.State.STOPPED&&"completed".equals(status.reason())&&visible()){JSONObject progressive=runtime.completedProgressiveDelivery(epoch);if(progressive!=null)lease.recordCompletedProgressiveVoiceDelivery(progressive,epoch);}
                if(continuationDeliveryEpoch==epoch&&status.state()==NativeVoiceRuntime.State.STOPPED&&"completed".equals(status.reason())&&visible()){
                    JSONObject completed=runtime.completedExpressionDelivery(epoch);if(completed!=null)lease.recordCompletedVoiceDelivery(completed,epoch);
                }
                continuationDeliveryEpoch=0;
                boolean explicitInterrupted=status.state()==NativeVoiceRuntime.State.INTERRUPTED&&"owner_interruption".equals(status.reason())&&ownerInterruptedEpoch==epoch;
                boolean interruptedWithoutSource=explicitInterrupted&&ownerInterruptionWithoutSourceEpoch==epoch;ownerInterruptedEpoch=0;ownerInterruptionWithoutSourceEpoch=0;
                if(status.state()==NativeVoiceRuntime.State.FAILED&&"accepted_model_abstained".equals(status.reason())&&!reviewedLanguageCandidates.isEmpty()){
                    stopInternal(false);view.state("The selected recognizer abstained. Review an alternate-language text from the same original audio, or speak again.");return;
                }
                boolean retryAcoustics=status.state()==NativeVoiceRuntime.State.FAILED&&"accepted_model_abstained".equals(status.reason())&&recoverableAcousticAbstentionEpoch==epoch&&!acousticRetryUsed;
                recoverableAcousticAbstentionEpoch=0;
                if(retryAcoustics){acousticRetryUsed=true;if(capture!=null)capture.retireSourceReceipt();}
                long ticket=continuity.settled(status.state()==NativeVoiceRuntime.State.STOPPED&&"completed".equals(status.reason())||explicitInterrupted||retryAcoustics||wakeOnly,
                    !status.microphoneActive()&&!status.microphoneStateUncertain()&&microphone.canBegin(),visible());
                if(ticket==0&&status.state()==NativeVoiceRuntime.State.FAILED&&"accepted_model_abstained".equals(status.reason())&&untranscribedObservationEpoch==epoch&&visible()&&!status.microphoneActive()&&!status.microphoneStateUncertain()){
                    stopInternal(false);view.state("No accepted speech; the microphone is closed. The actual acoustic measurement is retained only in this foreground conversation.");return;
                }
                if(ticket==0&&wakeOnly){stopInternal(false);view.state(status.microphoneStateUncertain()?"Microphone closure unconfirmed. Review Android microphone access.":"Wake phrase accepted; no new microphone turn could safely open. Start talking when ready.");return;}
                if(ticket==0){
                    ElysiumVoiceCandidate output=synthesisCandidate;
                    if(output!=null&&output.characterScope()!=null&&!output.current()&&!status.microphoneActive()&&!status.microphoneStateUncertain()&&status.microphonePermission()&&!status.microphoneMuted()&&lease.current()&&ownerVisible.getAsBoolean()&&NativeVoiceMicrophone.available(app)){
                        // Owner-selected output artifact withdrawal is not a
                        // withdrawal of separately accepted input history.
                        onCharacterPresentationChanged(null);return;
                    }
                    String why=status.reason();
                    // A device, synthesis or processing fault is not an owner
                    // instruction to erase all previously accepted speech.
                    // Retain already reviewed volatile sources only when the
                    // same foreground authority and closed microphone remain
                    // independently current; no automatic new microphone.
                    if(retainReviewedAfterRouteFailure(status,visible())){stopInternal(false);view.state("Voice route ended: "+why+". Previously accepted conversation is retained. Continue with text or Start talking.");}
                    else{stop();view.state(status.microphoneStateUncertain()?"Microphone closure unconfirmed. Review Android microphone access.":"Visual voice session ended: "+why);}
                    return;
                }
                // Actual native openAccepted is the authoritative generation
                // and artifact check, and captureReady is false until it
                // succeeds. Do not queue a redundant registry probe behind a
                // cancelled prior dialogue; the next microphone can otherwise
                // miss the owner's first words after an explicit interruption.
                // The preceding device teardown is already confirmed above.
                if(!continuity.claim(ticket,lease,binding,visible()&&microphone.canBegin())||synthesisCandidate!=null&&!synthesisCandidate.current()){stop();view.state("The selected source or character voice changed. Microphone closed.");return;}
                if(!binding.language().equals(selectedInputLanguage())){rebindSelectedInputLanguage();return;}
                try{begin();if(wakeOnly)view.heard("Wake phrase accepted; now say your request.");else if(retryAcoustics)view.heard("I didn’t catch that reliably. Please repeat it.");else if(interruptedWithoutSource)view.heard("Reply stopped. Exact previous delivery evidence was unavailable; you can continue.");}catch(RuntimeException changed){stop();view.state("The next local utterance could not open.");}
            }
        }
    }
    /** Route failure must not silently discard already reviewed dialogue.
     * Authority/permission/capture uncertainty and explicit stop are
     * independent retirement conditions, never recoverable voice faults. */
    static boolean retainReviewedAfterRouteFailure(NativeVoiceRuntime.Status status,boolean foregroundCurrent){
        if(!foregroundCurrent||!status.microphonePermission()||status.microphoneMuted()||status.microphoneActive()||status.microphoneStateUncertain())return false;
        if(status.state()==NativeVoiceRuntime.State.INTERRUPTED)return "audio_device_changed".equals(status.reason());
        if(status.state()!=NativeVoiceRuntime.State.FAILED)return false;
        String reason=status.reason()==null?"":status.reason().toLowerCase(java.util.Locale.ROOT);
        // Reasons are actual native/device status codes. Retire on source,
        // permission or authority loss, including detailed engine failures.
        return !reason.isBlank()&&!reason.contains("revoked")&&!reason.contains("retired")&&!reason.contains("permission")&&!reason.contains("consent")&&!reason.contains("authority")&&!reason.contains("capture_stop_failed");
    }
    /** An explicit change of the owner's input-language setting can change
     * the selected signed recognizer, not the identity of this conversation.
     * An already forming answer is allowed to finish; an uncompleted old
     * microphone turn is retired before asking the new accepted binding. */
    private void rebindSelectedInputLanguage(){
        if(closed||runtime==null||!visible())return;
        NativeWakeGate requestedWake=wakeGate;stopInternal(false);view.state("Switching to the owner-selected input language in this conversation…");
        if(visible()&&microphone.canBegin())startWithWake(requestedWake);else view.state("Previous microphone closure is not confirmed. Start only after Android microphone access is available.");
    }
    /** A representation change retires only that presentation's voice and
     * current physical turn. Previously reviewed owner speech remains part of
     * the same dialogue; no new audio capture starts from a character switch. */
    void bindCurrentCharacter(ElysiumFloatingCharacter.ReviewedPresentation displayed){
        if(closed||displayed==null||!displayed.current().getAsBoolean())return;
        currentCharacter=displayed;
        ElysiumVoiceCandidate old=synthesisCandidate;
        if(old!=null&&old.characterScope()!=null&&old.current()&&ElysiumVoiceCandidate.sameScope(old.characterScope(),displayed))return;
        if(old!=null&&old.characterScope()!=null){old.close();synthesisCandidate=null;old=null;}
        ElysiumVoiceCandidate recovered=lease.recoverCharacterVoice(displayed);
        if(recovered!=null){if(old!=null)old.close();synthesisCandidate=recovered;return;}
        if(pending!=null||!lease.rememberedVoiceReferenceAllowed(displayed)||!ElysiumCharacterVoiceReference.exists(app,displayed))return;
        // Restore only the exact independently remembered source for this
        // new current Character. Nothing is spoken until explicit Start.
        long token=dialogueGeneration.incrementAndGet();view.state("Reopening the previously reviewed exact Character voice source…");
        BooleanSupplier retired=()->closed||dialogueGeneration.get()!=token||currentCharacter!=displayed||!lease.current()||!displayed.current().getAsBoolean();
        try{pending=work.submit(()->{
            ElysiumVoiceCandidate restored=null;
            try{restored=ElysiumCharacterVoiceReference.reopen(app,displayed,retired);}catch(Exception|OutOfMemoryError unavailable){}
            final ElysiumVoiceCandidate exact=restored;
            if(exact!=null){if(retired.getAsBoolean()){exact.close();ui.post(()->{if(!closed&&dialogueGeneration.get()==token)pending=null;});return;}pendingRecoveredVoiceReference.set(exact);if(retired.getAsBoolean()){if(pendingRecoveredVoiceReference.compareAndSet(exact,null))exact.close();ui.post(()->{if(!closed&&dialogueGeneration.get()==token)pending=null;});return;}}
            boolean posted=ui.post(()->{
                if(exact!=null&&!pendingRecoveredVoiceReference.compareAndSet(exact,null))return;
                if(dialogueGeneration.get()!=token||closed){if(exact!=null)exact.close();return;}
                pending=null;if(retired.getAsBoolean()){if(exact!=null)exact.close();return;}
                if(exact==null||!exact.current()){if(exact!=null)exact.close();view.state("Remembered Character voice source is unavailable or changed. Select a current source or use generic local voice.");return;}
                ElysiumVoiceCandidate previous=synthesisCandidate;if(previous!=null)previous.close();synthesisCandidate=exact;lease.rememberCharacterVoice(exact);
                view.state(exact.label()+" recovered from the original reviewed references. Start talking when ready. Voice fidelity remains unqualified.");
            });
            if(!posted&&exact!=null&&pendingRecoveredVoiceReference.compareAndSet(exact,null))exact.close();
        });}catch(java.util.concurrent.RejectedExecutionException destroyed){view.state("Character source reference worker unavailable.");}
    }
    void onCharacterPresentationChanged(ElysiumFloatingCharacter.ReviewedPresentation displayed){
        if(closed)return;retireReviewedLanguageCandidates();if(active())stopInternal(false);
        ElysiumVoiceCandidate old=synthesisCandidate;
        if(old!=null&&!old.current()){old.close();synthesisCandidate=null;}
        bindCurrentCharacter(displayed);
        if(pending==null)view.state("Character presentation changed in this same conversation. "+retainedPresentationDescription()+". Start talking when ready.");
    }
    private void monitor(){
        if(closed||runtime==null)return;
        ElysiumVoiceCandidate voice=synthesisCandidate;
        // The character's exact appearance may retire before the next
        // overlay reconciliation. Preserve the conversation in that case,
        // but never confuse it with a revoked foreground/microphone grant.
        try{if(voice!=null&&voice.characterScope()!=null&&!voice.current()&&lease.current()&&ownerVisible.getAsBoolean()&&NativeVoiceMicrophone.available(app)){onCharacterPresentationChanged(null);return;}}catch(RuntimeException unavailable){}
        boolean current=false;try{current=visible();}catch(RuntimeException revoked){}
        if(!current||synthesisCandidate!=null&&!synthesisCandidate.current()){stop();view.state("Visual voice session retired with the foreground, source, or selected character voice.");return;}
        if(runtime.status().state()==NativeVoiceRuntime.State.LISTENING&&!binding.language().equals(selectedInputLanguage())){rebindSelectedInputLanguage();return;}
        if(runtime.status().state()==NativeVoiceRuntime.State.LISTENING&&runtime.status().microphoneActive())lease.observeVoicePreview(epoch);
        if(pausedReply!=null&&!lease.resumeAvailable()){PausedReply retired=pausedReply;pausedReply=null;view.resumable(false);retired.reply().failed("original_source_checkpoint_revoked");return;}
        ui.postDelayed(monitor,150);
    }
    private static void presentation(Runnable change){try{change.run();}catch(RuntimeException|LinkageError unavailable){/* a detached presentation is not audio authority */}}
    private void fencePending(){
        dialogueGeneration.incrementAndGet();pausedReply=null;Future<?> old=pending;pending=null;if(old!=null)old.cancel(true);
    }
    private void cancelPending(){
        fencePending();try{retirePendingVoiceReferences();}finally{lease.cancelActiveTurn();presentation(()->view.resumable(false));}
    }
    private void retireArticulation(){Runnable old=unlink;unlink=null;if(old!=null)presentation(old);}
    void finish(){if(!closed&&runtime!=null)microphone.finish(epoch);}
    /** Capture only the interruption that was actually observed at the
     * foreground device. Both speech and text successors use this same receipt;
     * neither assumes that the owner heard the remainder of the reply. */
    private long observeOwnerInterruption(NativeVoiceRuntime exact){
        if(closed||exact==null||!visible()||!(exact.status().state()==NativeVoiceRuntime.State.SPEAKING||exact.status().state()==NativeVoiceRuntime.State.PROCESSING))return 0;
        long turn=epoch;
        try{
            JSONObject progressive=exact.progressiveInterruption(turn);boolean forming=exact.status().state()==NativeVoiceRuntime.State.PROCESSING||progressive!=null;NativeVoicePlayback.Presentation played=exact.presentation(turn);
            JSONObject observed=new JSONObject().put("actualPreviousHostVoiceTurnEpoch",turn).put("actualOwnerInterruptionElapsedMs",android.os.SystemClock.elapsedRealtime()).put("actualPlayedFramesAtOwnerInterruption",Math.max(0,played.playedFrames())).put("actualPlaybackSampleRateHz",Math.max(0,played.sampleRate())).put("actualForegroundOwnerInterruptionTap",true).put("actualPreviousReplyFullyHeardEstablished",false).put("wordLevelPlaybackTimingEstablished",false);
            if(forming){
                String candidate=lease.markInterruptedVoiceInput(turn);if(candidate==null)return 0;
                observed.put("actualNativeInterruptedHostStage",progressive==null?"forming-response":"forming-with-progressive-delivery").put("actualInterruptedPriorCandidateInputSha256",candidate);
                if(progressive!=null){JSONObject boundary=progressive.optJSONObject("actualCurrentSegmentDeviceBoundary");observed.put("actualProgressiveProofDeliveryAtInterruption",progressive).put("actualPlayedFramesAtOwnerInterruption",boundary==null?0:boundary.getLong("actualPlaybackFramePosition")).put("actualPlaybackSampleRateHz",progressive.optInt("actualCurrentSegmentSampleRateHz",0));}
            }else{observed.put("actualNativeInterruptedHostStage","speaking");JSONObject delivery=exact.expressionDelivery(turn);if(delivery!=null)observed.put("actualNativeSemanticExpressionDelivery",delivery);}
            if(!lease.rememberOwnerInterruption(observed)){lease.unmarkInterruptedVoiceInput(turn);return 0;}return turn;
        }catch(Exception unavailable){lease.unmarkInterruptedVoiceInput(turn);return 0;}
    }
    /** A visible explicit owner tap, not acoustic barge-in inference. The
     * existing foreground voice consent remains active for the successor. */
    void interruptReplyAndContinue(){
        NativeVoiceRuntime exact=runtime;if(closed||exact==null||!visible())return;
        long turn=epoch;NativeVoiceRuntime.Status status=exact.status();
        if(status.epoch()!=turn||!(status.state()==NativeVoiceRuntime.State.PROCESSING||status.state()==NativeVoiceRuntime.State.SPEAKING))return;
        // The physical owner stop is independent of whether the exact
        // prior cognitive/delivery receipt could be retained. Forget any
        // tentative proof on failed admission; never manufacture one to
        // make interruption possible.
        boolean retained=observeOwnerInterruption(exact)==turn;
        if(!retained)lease.unmarkInterruptedVoiceInput(turn);
        try{
            ownerInterruptedEpoch=turn;ownerInterruptionWithoutSourceEpoch=retained?0:turn;view.presencePlan(null);
            if(!exact.ownerInterruption(turn,true,true)){
                ownerInterruptedEpoch=0;ownerInterruptionWithoutSourceEpoch=0;lease.unmarkInterruptedVoiceInput(turn);
                if(runtime==exact&&epoch==turn&&visible()&&exact.status().state()==NativeVoiceRuntime.State.PROCESSING)view.state("No reply is active yet. Use Stop microphone and speech to cancel recognition.");
            }
        }catch(Exception unavailable){ownerInterruptedEpoch=0;ownerInterruptionWithoutSourceEpoch=0;lease.unmarkInterruptedVoiceInput(turn);}
    }
    /** Switching input modality is an explicit interruption, not withdrawal
     * of the current conversation's already reviewed evidence. Close all
     * physical capture/playback now; the ordinary submitted text will bind
     * the pending exact interruption in the same source lease. Never rearm
     * the microphone from this transition. */
    boolean handoffToText(){return handoffToText(true);}
    boolean handoffToText(boolean permitPausedCheckpoint){
        // A paused native request is not an interrupted spoken answer.
        // Transfer only a settled, exact checkpoint with a confirmed closed
        // microphone and no progressive output. Active playback continues
        // through the existing actual interruption-receipt path instead.
        PausedReply paused=pausedReply;NativeVoiceRuntime exact=runtime;boolean checkpointTransferred=false;
        if(permitPausedCheckpoint&&paused!=null&&exact!=null&&pending==null&&paused.turn()==epoch&&paused.generation()==dialogueGeneration.get()&&visible()){
            NativeVoiceRuntime.Status status=exact.status();
            if(status.state()==NativeVoiceRuntime.State.PROCESSING&&!status.microphoneActive()&&!status.microphoneStateUncertain()&&!status.replyOrigin().startsWith("canonical_control_dialogue_progressive"))
                checkpointTransferred=lease.transferPausedVoiceCheckpointToText(paused.turn());
        }
        if(checkpointTransferred){closeInternal(false,true);return lease.pausedVoiceTextCheckpointCurrent();}
        try{observeOwnerInterruption(runtime);}finally{closeInternal(false);}
        return false;
    }
    void stop(){try{stopInternal(true);}finally{retireReviewedLanguageCandidates();}}
    /** An explicit source selection closes the active microphone and
     * synthesis, but this same foreground conversation retains its already
     * reviewed accepted source receipts and shared native meaning. */
    void pauseForSourceChange(){stopInternal(false);}
    boolean settleForVisualDocument(){stopInternal(false);boolean settled=!closed&&runtime==null&&microphone.canBegin()&&lease.current();if(settled)presentation(()->view.state("Voice route stopped for the local visual. Start talking again when ready."));return settled;}
    private void stopInternal(boolean retireReviewedSpeech){stopInternal(retireReviewedSpeech,false);}
    private void stopInternal(boolean retireReviewedSpeech,boolean retainPausedCheckpoint){
        // Stop is a physical I/O decision. First fence the host epoch and
        // pending result, then close device I/O before a native source-cache
        // retirement or optional UI callback can block it.
        wakeGate=null;wakeOnlyEpoch=0;ui.removeCallbacks(monitor);continuity.stop();fencePending();
        NativeVoiceRuntime old=runtime;runtime=null;NativeVoiceMicrophone.TurnCapture oldCapture=capture;capture=null;epoch=0;acceptedAcousticRevision=null;acceptedAcousticRecognition=null;ownerInterruptedEpoch=0;ownerInterruptionWithoutSourceEpoch=0;continuationDeliveryEpoch=0;visualOnlyEpoch=0;recoverableAcousticAbstentionEpoch=0;untranscribedObservationEpoch=0;acousticRetryUsed=false;
        try{
            if(old!=null){old.close();NativeVoiceRuntime.Status retired=old.status();if(retired.microphoneActive()||retired.microphoneStateUncertain())throw new IllegalStateException("native capture closure not confirmed");}
        }catch(RuntimeException|LinkageError uncertain){
            try{microphone.close();}catch(RuntimeException|LinkageError unavailable){}
            presentation(()->android.widget.Toast.makeText(app,"Native audio closure could not be confirmed. Review Android microphone access.",android.widget.Toast.LENGTH_LONG).show());
        }finally{
            try{
                if(oldCapture!=null)oldCapture.retireSourceReceipt();prefixUnderstanding.reset();retireArticulation();
                presentation(()->view.presencePlan(null));presentation(()->view.resumable(false));
            }finally{
                try{retirePendingVoiceReferences();}finally{
                    if(retireReviewedSpeech){lease.retireSpeechSources();presentation(()->view.nativeVisual(null));}else if(!retainPausedCheckpoint)lease.discardPendingSpeechInputRetainingReviewedSources();else lease.cancelActiveTurn();
                }
            }
        }
    }
    @Override public void close(){closeInternal(true);}
    void closeForReviewedTextFollowup(){closeInternal(false);}
    private void closeInternal(boolean retireReviewedSpeech){closeInternal(retireReviewedSpeech,false);}
    private void closeInternal(boolean retireReviewedSpeech,boolean retainPausedCheckpoint){
        if(closed)return;closed=true;
        try{
            stopInternal(retireReviewedSpeech,retainPausedCheckpoint);
            // A text-mode handoff retains only the selected presentation, never
            // the microphone, an engine handle or the old candidate's authority.
            if(!retireReviewedSpeech){
                ElysiumVoiceCandidate successor=null;
                try{if(synthesisCandidate!=null&&synthesisCandidate.current())successor=synthesisCandidate.copyForForegroundHandoff();}catch(Exception|OutOfMemoryError unavailable){/* revoked or unavailable source is not carried */}
                lease.retainVoicePresentation(successor,dialogueReadingPin);
            }
        }finally{
            retireReviewedLanguageCandidates();ElysiumVoiceCandidate old=synthesisCandidate;synthesisCandidate=null;dialogueReadingPin=null;
            try{if(old!=null)old.close();}finally{
                try{microphone.close();}catch(RuntimeException|LinkageError uncertain){android.widget.Toast.makeText(app,"Microphone closure could not be confirmed. Review Android microphone access.",android.widget.Toast.LENGTH_LONG).show();}
                finally{try{prefixUnderstanding.close();}finally{ui.removeCallbacksAndMessages(null);work.shutdownNow();}}
            }
        }
    }
}
