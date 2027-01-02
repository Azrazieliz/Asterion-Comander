package com.asterion.control;

import android.app.Activity;
import android.app.AlertDialog;
import android.os.Handler;
import android.os.Looper;
import android.widget.Button;
import android.widget.LinearLayout;
import android.widget.TextView;
import java.util.concurrent.Executors;
import java.util.concurrent.ExecutorService;

/** Visible, owner-armed native speech turns and continuous dialogue. Current signed acceptance is
 * queried before enabling the owner's explicit Start gesture. A missing
 * acceptance never starts Android speech or the microphone. */
final class NativeVoiceTurnPanel implements AutoCloseable {
    private final Activity owner;
    private final ElysiumPresenceView workspacePresence;
    private final java.util.function.Supplier<ElysiumRoomPanel.Resident> roomResident;
    private Runnable unlinkSpeechWorkspace,unlinkSpeechOverlay;
    private final Handler ui=new Handler(Looper.getMainLooper());
    private final ExecutorService query=Executors.newSingleThreadExecutor(r->{
        Thread t=new Thread(r,"Control speech acceptance readiness");t.setDaemon(true);return t;
    });
    private final AlertDialog dialog;
    private final TextView readiness,readinessDetail,state,heard,voiceSummary;
    private final LinearLayout canonicalAnswer;
    private CanonicalVoiceDelivery.Presentation displayedAnswer;
    private final Runnable canonicalObserver=()->ui.post(this::refreshCanonicalAnswer);
    private final Runnable privateAnswerScopeCheck=new Runnable(){public void run(){refreshCanonicalAnswer();if(!closed&&displayedAnswer!=null&&canonicalOwner.privateWindows())ui.postDelayed(this,250);}};
    private final LinearLayout settingsPanel;
    private final Button settingsToggle;
    private boolean settingsExpanded,recoverySettingsNeeded;
    private final Button start,continuousStart,wakeButton,finish,stop,grant,review,voiceSource,resumeSpeech;
    private final Button inputDevice,outputDevice;
    private NativeVoiceDeviceRoute.Selection routes=NativeVoiceDeviceRoute.Selection.SYSTEM;
    private final AssistantConversation canonicalOwner;
    private final String canonicalProject,canonicalConversation;
    private ElysiumVoiceCandidate activeSynthesis;
    private boolean voiceSourceLoading;
    private final java.util.concurrent.atomic.AtomicReference<ElysiumVoiceCandidate> pendingCharacterSource=new java.util.concurrent.atomic.AtomicReference<>();
    private final android.widget.EditText wakeWord;
    private NativeWakeGate wake;
    private final android.widget.CheckBox micEnabled,animateReply;
    private final Object offeredClip;
    private final NativeVoiceReplyMotion replyMotion=new NativeVoiceReplyMotion();
    private final NativeVoiceMicrophone microphone;
    private final NativeVoiceContinuity continuity=new NativeVoiceContinuity();
    private final NativeVoicePrefixUnderstanding prefixUnderstanding=new NativeVoicePrefixUnderstanding();
    private NativeVoiceMicrophone.TurnCapture capture;
    private volatile boolean closed;
    private NativeVoiceKernelEngine.ActiveBinding binding;
    private NativeVoiceRuntime runtime;
    private long canonicalRevisionBeforeTurn;
    private record InterruptedAnswer(AssistantConversation.Message message,long revision,String originalMessageSha256,NativeSpeechResume.Boundary boundary,String language,ElysiumVoiceCandidate voice){}
    private InterruptedAnswer interruptedAnswer;
    private boolean replayingRemainder;
    private OwnerTurn ownerTurn;
    // Each created runtime can start again at epoch 1. Its listener identity,
    // not the numeric epoch alone, fences terminal or PCM callbacks from a
    // retired recorder when a new one is already speaking.
    private final class OwnerTurn implements NativeVoiceRuntime.Listener,CanonicalVoiceDelivery.Surface {
        @Override public boolean presentCanonical(long turn,CanonicalVoiceDelivery.Presentation actual){return ownerTurn==this&&turn==epoch&&runtime!=null&&NativeVoiceTurnPanel.this.presentCanonical(actual);}
        @Override public boolean wantsProvisionalHypotheses(){return wake==null;}
        @Override public void provisional(long turn,NativeVoiceRuntime.ProvisionalHypothesis candidate){
            if(ownerTurn!=this||closed||turn!=epoch||runtime==null||wake!=null||runtime.status().state()!=NativeVoiceRuntime.State.LISTENING)return;
            heard.setText("Provisional: "+candidate.leadingCandidate());
            final AssistantConversation expected=AssistantSession.INSTANCE.conversation;
            if(expected==null||expected!=canonicalOwner)return;
            final String project=expected.project,conversation=expected.id;
            final boolean saved=ControlAssistantPreferences.saveHistory(owner);
            final org.json.JSONObject context=saved?null:AssistantSession.INSTANCE.liveVoicePrefixContext(expected);
            final AssistantProjectSelection.WorkRef selected=expected.selectedNativeModel;
            boolean changed=prefixUnderstanding.offer(candidate,(source,invocation,cancelled)->ControlCognitionRuntime.get(owner).liveVoicePrefixUnderstanding(
                source,invocation,project,conversation,context,saved,selected,cancelled),
                ()->ownerTurn==this&&!closed&&turn==epoch&&runtime!=null&&runtime.status().state()==NativeVoiceRuntime.State.LISTENING&&
                    AssistantSession.INSTANCE.conversation==expected&&project.equals(expected.project)&&selected==expected.selectedNativeModel&&saved==ControlAssistantPreferences.saveHistory(owner)&&(saved||AssistantSession.INSTANCE.liveVoicePrefixContext(expected)==context),
                actual->{state.setText(NativeVoicePrefixUnderstanding.label(actual));String conditional=NativeVoicePrefixUnderstanding.candidatePreview(actual);if(!conditional.isEmpty())heard.setText("Provisional: "+candidate.leadingCandidate()+"\n"+conditional);});
            if(changed)state.setText("Listening; interpreting the current completed lexical candidate conditionally.");
        }
        @Override public void recognized(long turn,NativeVoiceRuntime.Recognition result){
            if(ownerTurn==this)NativeVoiceTurnPanel.this.recognized(turn,result);
        }
        @Override public void changed(NativeVoiceRuntime.Status status){
            if(ownerTurn==this)NativeVoiceTurnPanel.this.changed(status);
        }
    }
    private long epoch;
    private boolean restoringMicPreference;
    private final Runnable monitor=this::monitor;
    NativeVoiceTurnPanel(Activity owner){this(owner,null);}
    NativeVoiceTurnPanel(Activity owner,ElysiumPresenceView workspacePresence){this(owner,workspacePresence,null);}
    NativeVoiceTurnPanel(Activity owner,ElysiumPresenceView workspacePresence,java.util.function.Supplier<ElysiumRoomPanel.Resident> roomResident){this(owner,workspacePresence,roomResident,true);}
    NativeVoiceTurnPanel(Activity owner,ElysiumPresenceView workspacePresence,java.util.function.Supplier<ElysiumRoomPanel.Resident> roomResident,boolean fromRoom){
        this.roomResident=roomResident;
        this.owner=owner;this.workspacePresence=workspacePresence;canonicalOwner=AssistantSession.INSTANCE.conversation;canonicalProject=canonicalOwner.project;canonicalConversation=canonicalOwner.id;microphone=new NativeVoiceMicrophone(owner);
        LinearLayout content=DesignSystem.vertical(owner);int inset=DesignSystem.dp(owner,16);content.setPadding(inset,DesignSystem.dp(owner,8),inset,DesignSystem.dp(owner,10));
        // The conversation actions remain outside the scrolling settings and
        // transcript. Stop cannot be buried below a long candidate or wake form.
        readiness=DesignSystem.text(owner,"Checking local recognition…",13,DesignSystem.MUTED,false);content.addView(readiness);
        readiness.setAccessibilityLiveRegion(android.view.View.ACCESSIBILITY_LIVE_REGION_POLITE);
        LinearLayout actions=DesignSystem.vertical(owner);content.addView(actions,new LinearLayout.LayoutParams(-1,-2));
        review=conversationButton("Review request in Chat",true,false);review.setVisibility(android.view.View.GONE);addAction(actions,review);
        resumeSpeech=conversationButton("Replay remaining answer",true,false);resumeSpeech.setVisibility(android.view.View.GONE);addAction(actions,resumeSpeech);resumeSpeech.setOnClickListener(v->replayInterruptedAnswer());
        continuousStart=conversationButton("Start continuous conversation",true,false);continuousStart.setEnabled(false);addAction(actions,continuousStart);
        start=conversationButton("One turn",false,false);start.setEnabled(false);addAction(actions,start);
        finish=conversationButton("Finish listening",true,false);finish.setEnabled(false);finish.setVisibility(android.view.View.GONE);addAction(actions,finish);
        stop=conversationButton("Stop / interrupt",false,true);stop.setEnabled(false);stop.setVisibility(android.view.View.GONE);addAction(actions,stop);
        grant=conversationButton("Grant microphone access",false,false);grant.setVisibility(android.view.View.GONE);addAction(actions,grant);
        grant.setOnClickListener(v->{
            if(closed||binding==null||NativeVoiceMicrophone.permission(owner))return;
            close(); // Neither a permission result nor returning to Control opens a turn.
            owner.requestPermissions(new String[]{android.Manifest.permission.RECORD_AUDIO},21707);
            android.widget.Toast.makeText(owner,"After granting access, reopen Native conversation and choose Start.",android.widget.Toast.LENGTH_LONG).show();
        });
        // This is the only scrollable area; natural transcript size and large
        // font preferences do not push the active Stop action out of the sheet.
        LinearLayout detail=DesignSystem.vertical(owner);detail.setPadding(0,DesignSystem.dp(owner,12),0,DesignSystem.dp(owner,6));
        LinearLayout sessionCard=DesignSystem.card(owner);sessionCard.addView(DesignSystem.eyebrow(owner,"SESSION"));
        state=DesignSystem.text(owner,"Microphone closed.",15,DesignSystem.TEXT,true);state.setAccessibilityLiveRegion(android.view.View.ACCESSIBILITY_LIVE_REGION_POLITE);sessionCard.addView(state);
        heard=DesignSystem.text(owner,"",14,DesignSystem.TEXT,false);heard.setSaveEnabled(false);heard.setVisibility(android.view.View.GONE);heard.setPadding(0,DesignSystem.dp(owner,10),0,0);sessionCard.addView(heard);
        heard.addTextChangedListener(new android.text.TextWatcher(){public void beforeTextChanged(CharSequence value,int start,int count,int after){}public void onTextChanged(CharSequence value,int start,int before,int count){heard.setVisibility(value.length()==0?android.view.View.GONE:android.view.View.VISIBLE);}public void afterTextChanged(android.text.Editable value){}});
        voiceSummary=DesignSystem.text(owner,"Voice: local experimental synthesis",12,DesignSystem.MUTED,false);voiceSummary.setPadding(0,DesignSystem.dp(owner,8),0,0);sessionCard.addView(voiceSummary);detail.addView(sessionCard);
        canonicalAnswer=DesignSystem.card(owner);canonicalAnswer.setVisibility(android.view.View.GONE);canonicalAnswer.setSaveEnabled(false);detail.addView(canonicalAnswer);
        settingsToggle=conversationButton("Voice & source settings ▸",false,false);addAction(detail,settingsToggle);
        settingsPanel=DesignSystem.vertical(owner);settingsPanel.setPadding(DesignSystem.dp(owner,8),0,DesignSystem.dp(owner,8),0);detail.addView(settingsPanel);
        micEnabled=new android.widget.CheckBox(owner);micEnabled.setText("Allow microphone for explicit native turns");micEnabled.setMinHeight(DesignSystem.dp(owner,48));
        micEnabled.setChecked(NativeVoiceMicrophone.ownerEnabled(owner));settingsPanel.addView(micEnabled);
        voiceSource=conversationButton("Choose voice source",false,false);addAction(settingsPanel,voiceSource);updateVoiceSourceLabel();voiceSource.setOnClickListener(v->chooseVoiceSource());
        inputDevice=conversationButton("Microphone · System chosen",false,false);addAction(settingsPanel,inputDevice);inputDevice.setOnClickListener(v->chooseAudioRoute(true));
        outputDevice=conversationButton("Reply output · System chosen",false,false);addAction(settingsPanel,outputDevice);outputDevice.setOnClickListener(v->chooseAudioRoute(false));
        offeredClip=roomResident==null?ElysiumOverlayService.selectedReadbackClip():null;
        animateReply=new android.widget.CheckBox(owner);animateReply.setSaveEnabled(false);animateReply.setMinHeight(DesignSystem.dp(owner,48));
        animateReply.setText("Animate selected Elysium clip during reply");
        animateReply.setContentDescription("Animate the current signed Elysium clip once using device playback frames, not a Character voice or lip sync");
        animateReply.setVisibility(offeredClip==null?android.view.View.GONE:android.view.View.VISIBLE);settingsPanel.addView(animateReply);
        TextView wakeLabel=DesignSystem.text(owner,"Optional wake phrase (English only)",14,DesignSystem.TEXT,true);wakeLabel.setPadding(0,DesignSystem.dp(owner,12),0,0);settingsPanel.addView(wakeLabel);
        wakeWord=new android.widget.EditText(owner);wakeWord.setSingleLine(true);wakeWord.setSaveEnabled(false);wakeWord.setMinHeight(DesignSystem.dp(owner,48));
        wakeWord.setFilters(new android.text.InputFilter[]{new android.text.InputFilter.LengthFilter(96)});wakeWord.setContentDescription("Wake phrase, one to three words");wakeWord.setText("Asterion");settingsPanel.addView(wakeWord);
        wakeButton=conversationButton("Listen for wake phrase once",false,false);wakeButton.setEnabled(false);addAction(settingsPanel,wakeButton);
        settingsPanel.addView(DesignSystem.text(owner,"Say the phrase and your request, then pause. One utterance only (30 seconds or the accepted model's earlier limit). No background listening, speaker authentication or automatic re-arm.",12,DesignSystem.MUTED,false));
        readinessDetail=DesignSystem.text(owner,"Checking independently accepted recognition binding…",12,DesignSystem.MUTED,false);readinessDetail.setPadding(0,DesignSystem.dp(owner,12),0,0);settingsPanel.addView(readinessDetail);
        settingsPanel.addView(DesignSystem.text(owner,"Speech requires a current independently accepted local recognizer. Responses use experimental native PCM; Character fidelity and intelligibility are unqualified. No system speech fallback. Only an accepted final transcript is submitted to the existing conversation.",12,DesignSystem.MUTED,false));
        settingsToggle.setOnClickListener(v->setSettingsExpanded(!settingsExpanded));setSettingsExpanded(false);
        TextView hint=DesignSystem.text(owner,"Continuous conversation listens one turn at a time and reopens only after confirmed playback. One turn stops after one response. Stop or close ends listening; nothing records in the background.",12,DesignSystem.MUTED,false);hint.setPadding(0,DesignSystem.dp(owner,10),0,0);detail.addView(hint);
        review.setOnClickListener(v->{
            if(closed||runtime!=null)return;
            close();
            // Navigate only. The existing proposal and its exact approval live
            // in Chat; the microphone, wake cue and this button authorize nothing.
            if(!(owner instanceof AssistantActivity))try{
                owner.startActivity(new android.content.Intent(owner,AssistantActivity.class));
            }catch(RuntimeException unavailable){
                android.widget.Toast.makeText(owner,"Open Chat in Control to review the request.",android.widget.Toast.LENGTH_LONG).show();
            }
        });
        android.widget.ScrollView scroll=new android.widget.ScrollView(owner);scroll.setFillViewport(false);scroll.addView(detail);
        content.addView(scroll,new LinearLayout.LayoutParams(-1,0,1));
        dialog=new AlertDialog.Builder(owner).setTitle("Talk with Elysium").setView(content).setNegativeButton(fromRoom&&roomResident!=null?"Close · return to room":"Close",null).create();
        dialog.setOnDismissListener(d->close());
        micEnabled.setOnCheckedChangeListener((v,enabled)->{
            if(restoringMicPreference)return;
            // A failed preference write must not prolong an active turn.
            if(!enabled&&runtime!=null){
                if(continuity.waiting()){retireRuntime();state.setText("Continuous conversation ended.");}
                else if(replayingRemainder){runtime.stop();}
                else{continuity.stop();runtime.microphoneMuted(true);}
            }
            if(!NativeVoiceMicrophone.setOwnerEnabled(owner,enabled)){
                restoringMicPreference=true;
                try{micEnabled.setChecked(NativeVoiceMicrophone.ownerEnabled(owner));}
                finally{restoringMicPreference=false;}
                updateStart();state.setText("Microphone preference could not be saved. Stop was requested for any active turn.");return;
            }
            updateStart();
        });
        start.setOnClickListener(v->start(null));
        continuousStart.setOnClickListener(v->start(null,true));
        wakeButton.setOnClickListener(v->{
            try{start(new NativeWakeGate(wakeWord.getText().toString()));}
            catch(IllegalArgumentException invalid){state.setText("Choose one to three words for the wake phrase.");}
        });
        finish.setOnClickListener(v->{if(runtime!=null){microphone.finish(epoch);finish.setEnabled(false);state.setText("Closing the owner utterance…");}});
        stop.setOnClickListener(v->stopRequested());
        content.setFocusableInTouchMode(true);content.requestFocus();if(canonicalOwner.privateWindows()&&dialog.getWindow()!=null)dialog.getWindow().addFlags(android.view.WindowManager.LayoutParams.FLAG_SECURE);dialog.show();AssistantSession.INSTANCE.listeners.add(canonicalObserver);updateActionVisibility();refreshBinding();
    }
    private void clearCanonicalAnswer(){ui.removeCallbacks(privateAnswerScopeCheck);displayedAnswer=null;canonicalAnswer.removeAllViews();canonicalAnswer.setVisibility(android.view.View.GONE);}
    private void refreshCanonicalAnswer(){if(!closed&&displayedAnswer!=null&&!displayedAnswer.current())clearCanonicalAnswer();}
    private boolean presentCanonical(CanonicalVoiceDelivery.Presentation actual){
        if(closed||actual==null||actual.owner()!=canonicalOwner||!ownerVisible()||!actual.current())return false;
        clearCanonicalAnswer();boolean rendered=false;
        try{canonicalAnswer.addView(DesignSystem.eyebrow(owner,"ELYSIUM · CURRENT CHAT RESPONSE"));
            if(!actual.answerText().isBlank()){TextView prose=DesignSystem.text(owner,actual.answerText(),15,DesignSystem.TEXT,false);prose.setTextIsSelectable(!canonicalOwner.privateWindows());canonicalAnswer.addView(prose);rendered=true;}
            org.json.JSONObject visual=actual.visual();if(visual!=null){canonicalAnswer.addView(AssistantNativeVisualView.render(owner,visual,DesignSystem.TEXT,DesignSystem.MUTED,DesignSystem.SURFACE,null));rendered=true;}
            String qualification=actual.qualification();if(qualification.isBlank()&&"unresolved".equals(actual.state()))qualification="Objective unresolved";if(!qualification.isBlank())canonicalAnswer.addView(DesignSystem.text(owner,qualification,12,DesignSystem.MUTED,false));
            for(String note:new String[]{actual.warning(),actual.referenceNote(),actual.sourceNote()})if(!note.isBlank())canonicalAnswer.addView(DesignSystem.text(owner,note,12,DesignSystem.MUTED,false));
            if(actual.artifactAvailable()){canonicalAnswer.addView(DesignSystem.text(owner,"An exact native artifact is available in this same Chat response.",13,DesignSystem.TEXT,false));Button open=conversationButton("Open response in Chat",false,false);addAction(canonicalAnswer,open);open.setOnClickListener(v->{if(displayedAnswer!=actual||!actual.current())return;close();if(actual.current()&&!(owner instanceof AssistantActivity))try{owner.startActivity(new android.content.Intent(owner,AssistantActivity.class));}catch(RuntimeException unavailable){android.widget.Toast.makeText(owner,"Open the current response in Control Chat.",android.widget.Toast.LENGTH_LONG).show();}});rendered=true;}
            if(!rendered||!actual.current()){clearCanonicalAnswer();return false;}
            displayedAnswer=actual;canonicalAnswer.setVisibility(android.view.View.VISIBLE);if(canonicalOwner.privateWindows())ui.post(privateAnswerScopeCheck);return true;
        }catch(RuntimeException|LinkageError|OutOfMemoryError unavailable){clearCanonicalAnswer();return false;}
    }
    private Button conversationButton(String label,boolean primary,boolean stopAction){
        Button button=new Button(owner);button.setAllCaps(false);button.setText(label);button.setTextSize(primary?16:14);
        button.setTextColor(new android.content.res.ColorStateList(new int[][]{new int[]{-android.R.attr.state_enabled},new int[]{}},new int[]{DesignSystem.MUTED,DesignSystem.TEXT}));
        button.setMinWidth(0);button.setMinimumWidth(0);button.setMinHeight(DesignSystem.dp(owner,48));button.setMinimumHeight(DesignSystem.dp(owner,48));
        button.setSingleLine(false);button.setPadding(DesignSystem.dp(owner,12),DesignSystem.dp(owner,8),DesignSystem.dp(owner,12),DesignSystem.dp(owner,8));
        DesignSystem.clickable(button,owner,primary?DesignSystem.SURFACE2:DesignSystem.SURFACE,stopAction?DesignSystem.BAD:primary?DesignSystem.PURPLE:DesignSystem.EDGE,12);
        android.graphics.drawable.StateListDrawable availability=new android.graphics.drawable.StateListDrawable();
        availability.addState(new int[]{-android.R.attr.state_enabled},DesignSystem.shape(owner,DesignSystem.SURFACE,DesignSystem.EDGE,12));
        availability.addState(new int[]{},button.getBackground());button.setBackground(availability);
        return button;
    }
    private void addAction(LinearLayout parent,Button button){LinearLayout.LayoutParams lp=new LinearLayout.LayoutParams(-1,-2);lp.topMargin=DesignSystem.dp(owner,6);parent.addView(button,lp);}
    private void setSettingsExpanded(boolean expanded){
        settingsExpanded=expanded;settingsPanel.setVisibility(expanded?android.view.View.VISIBLE:android.view.View.GONE);
        settingsToggle.setText(expanded?"Voice & source settings ▾":"Voice & source settings ▸");settingsToggle.setContentDescription("Voice and source settings, "+(expanded?"expanded":"collapsed"));
    }
    private void updateActionVisibility(){
        boolean active=runtime!=null;
        start.setVisibility(active?android.view.View.GONE:android.view.View.VISIBLE);
        continuousStart.setVisibility(active?android.view.View.GONE:android.view.View.VISIBLE);
        boolean listening=active&&!replayingRemainder&&!continuity.waiting()&&runtime.status().state()==NativeVoiceRuntime.State.LISTENING;
        finish.setVisibility(listening?android.view.View.VISIBLE:android.view.View.GONE);
        stop.setVisibility(active?android.view.View.VISIBLE:android.view.View.GONE);
        if(active)resumeSpeech.setVisibility(android.view.View.GONE);
    }
    private void refreshBinding(){
        if(closed)return;
        try{query.execute(()->{
            NativeVoiceKernelEngine.ActiveBinding found=null;String reason="";
            try{
                String selected=VoiceReplyPolicy.language(VoiceLanguageSettings.locale(owner));
                found=NativeVoiceKernelEngine.activeBinding(selected);
                if(!selected.equals(found.language())){found=null;reason="Selected language has no matching active accepted model.";}
            }catch(Exception|LinkageError unavailable){reason="No current independently accepted native speech binding is available.";}
            final NativeVoiceKernelEngine.ActiveBinding result=found;final String notice=reason;
            ui.post(()->{
                if(closed)return;binding=result;
                readiness.setText(result==null?notice:("Accepted local recognition · "+java.util.Locale.forLanguageTag(result.language()).getDisplayLanguage()+" · up to "+result.maximumSeconds()+" s"));
                readinessDetail.setText(result==null?notice:("Accepted model "+result.id().substring(0,12)+" · "+result.language()+" · "+result.rate()+" Hz / "+result.channels()+" channel(s)"));
                updateStart();
            });
        });}catch(RuntimeException unavailable){readiness.setText("Speech readiness unavailable.");readinessDetail.setText("Reopen this conversation to retry the local recognition check.");}
    }
    private boolean canonicalScopeCurrent(){
        return AssistantSession.INSTANCE.conversation==canonicalOwner&&canonicalProject.equals(canonicalOwner.project)&&canonicalConversation.equals(canonicalOwner.id)&&!AssistantSession.INSTANCE.deletingConversation();
    }
    private boolean activeSynthesisCurrent(){
        return canonicalScopeCurrent()&&NativeConversationVoiceSource.matchesSelection(canonicalOwner,activeSynthesis)&&roomSourceCurrent(activeSynthesis);
    }
    /** The canonical synthesis selection may belong to a different floating
     * Character. A local room must not silently borrow that Character voice. */
    private boolean roomSourceCurrent(ElysiumVoiceCandidate source){
        return source==null||roomPresentationMatches(source.characterScope());
    }
    private boolean roomPresentationMatches(ElysiumFloatingCharacter.ReviewedPresentation source){
        if(roomResident==null||source==null)return true; // generic voice remains explicitly experimental
        try{
            ElysiumRoomPanel.Resident resident=roomResident.get();
            ElysiumCharacter.Selected selected=resident==null?null:resident.selected();
            return characterPresentationMatches(selected,source);
        }catch(RuntimeException revoked){return false;}
    }
    static boolean characterPresentationMatches(ElysiumCharacter.Selected selected,ElysiumFloatingCharacter.ReviewedPresentation source){
        try{return selected!=null&&source!=null&&source.current().getAsBoolean()&&selected.namespace().equals(source.namespace())&&
            selected.identity().equals(source.identity())&&selected.revision().equals(source.revision())&&
            selected.representation().equals(source.representation())&&selected.form().equals(source.form());}
        catch(RuntimeException revoked){return false;}
    }
    private boolean voiceAllowed(){
        if(closed||!canonicalScopeCurrent()||!NativeVoiceMicrophone.available(owner))return false;
        try{
            android.os.PowerManager power=owner.getSystemService(android.os.PowerManager.class);
            android.app.KeyguardManager lock=owner.getSystemService(android.app.KeyguardManager.class);
            return power!=null&&power.isInteractive()&&lock!=null&&!lock.isDeviceLocked()&&!lock.isKeyguardLocked();
        }catch(RuntimeException unavailable){return false;}
    }
    private void updateVoiceSourceLabel(){
        ElysiumVoiceCandidate source=NativeConversationVoiceSource.current(canonicalOwner);
        boolean withdrawn=NativeConversationVoiceSource.requiresReview(canonicalOwner);
        voiceSource.setText(voiceSourceLoading?"Checking remembered source…":withdrawn?"Speech source · review required":source==null?"Speech source…":source.characterScope()!=null?"Speech source · "+source.characterScope().displayName():"Speech source · reviewed candidate");
        voiceSource.setContentDescription(source==null?"Choose a current native synthesis source or explicitly use generic voice":source.label());
        voiceSummary.setText(voiceSourceLoading?"Voice: checking remembered source…":withdrawn?"Voice: selected source withdrawn; review required":source==null?"Voice: generic local experimental synthesis":source.label());
    }
    private void chooseVoiceSource(){
        if(closed||runtime!=null||voiceSourceLoading||!canonicalScopeCurrent())return;
        ElysiumVoiceCandidate current=NativeConversationVoiceSource.current(canonicalOwner);
        java.util.ArrayList<String> labels=new java.util.ArrayList<>();java.util.ArrayList<Runnable> actions=new java.util.ArrayList<>();
        labels.add(current==null?"Select source-fitted generic voice":"Replace reviewed source with generic voice");actions.add(()->openVoiceSourcePicker(false));
        if(current!=null&&current.characterScope()==null&&current.complementarySourceCanBeAdded()){labels.add("Combine complementary reviewed voice source");actions.add(()->openVoiceSourcePicker(true));}
        ElysiumFloatingCharacter.ReviewedPresentation displayed=ElysiumOverlayService.reviewedReadbackCharacter();
        if(displayed!=null&&roomPresentationMatches(displayed)&&ElysiumCharacterVoiceReference.exists(owner,displayed)){
            labels.add("Use remembered source for "+displayed.displayName());actions.add(()->chooseRememberedCharacterVoice(displayed));
        }
        if(current!=null||NativeConversationVoiceSource.requiresReview(canonicalOwner)){labels.add("Use generic local voice instead");actions.add(()->{NativeConversationVoiceSource.clear(canonicalOwner);updateStart();});}
        new AlertDialog.Builder(owner).setTitle("Native speech source · this conversation").setItems(labels.toArray(new String[0]),(d,i)->actions.get(i).run()).setNegativeButton("Close",null).show();
    }
    private void chooseRememberedCharacterVoice(ElysiumFloatingCharacter.ReviewedPresentation displayed){
        if(closed||runtime!=null||voiceSourceLoading||!canonicalScopeCurrent()||!displayed.current().getAsBoolean()||!roomPresentationMatches(displayed))return;
        voiceSourceLoading=true;updateStart();state.setText("Checking the original remembered Character source…");
        java.util.function.BooleanSupplier retired=()->closed||!canonicalScopeCurrent()||!displayed.current().getAsBoolean();
        try{query.execute(()->{
            ElysiumVoiceCandidate source=null;try{source=ElysiumCharacterVoiceReference.reopen(owner,displayed,retired);}catch(Exception|OutOfMemoryError unavailable){}
            final ElysiumVoiceCandidate exact=source;
            if(exact!=null){
                if(retired.getAsBoolean()){exact.close();ui.post(()->{if(!closed){voiceSourceLoading=false;updateStart();}});return;}
                pendingCharacterSource.set(exact);
                if(retired.getAsBoolean()){if(pendingCharacterSource.compareAndSet(exact,null))exact.close();ui.post(()->{if(!closed){voiceSourceLoading=false;updateStart();}});return;}
            }
            if(!ui.post(()->{
                if(exact!=null&&!pendingCharacterSource.compareAndSet(exact,null))return;
                voiceSourceLoading=false;
                if(retired.getAsBoolean()||!roomPresentationMatches(displayed)){if(exact!=null)exact.close();if(!closed)updateStart();return;}
                if(exact==null){state.setText("The remembered source or existing read grant changed. No source was selected.");updateStart();return;}
                if(NativeConversationVoiceSource.select(canonicalOwner,exact,false))state.setText("Exact remembered Character source selected for this conversation. Fidelity remains unqualified; recording is still closed.");
                else state.setText("The Character source or conversation changed. Nothing was activated.");
                updateStart();
            })&&exact!=null&&pendingCharacterSource.compareAndSet(exact,null))exact.close();
        });}catch(RuntimeException unavailable){voiceSourceLoading=false;state.setText("The original voice source could not be reopened.");updateStart();}
    }
    private void openVoiceSourcePicker(boolean combine){
        if(closed||runtime!=null)return;
        // The Activity deliberately closes this microphone panel on leaving
        // foreground. The explicit document selection remains tied only to
        // the same canonical conversation, never a microphone permission.
        Activity exactOwner=owner;AssistantConversation exactConversation=canonicalOwner;
        java.util.function.BooleanSupplier valid=()->!exactOwner.isFinishing()&&!exactOwner.isDestroyed()&&AssistantSession.INSTANCE.conversation==exactConversation&&canonicalProject.equals(exactConversation.project)&&canonicalConversation.equals(exactConversation.id)&&!AssistantSession.INSTANCE.deletingConversation();
        String token=ElysiumSourceSelectionActivity.chooseVoice(owner,valid,selected->{
            if(NativeConversationVoiceSource.select(exactConversation,selected,combine))android.widget.Toast.makeText(exactOwner,"Reviewed generic source selected for this live conversation. Reopen Native conversation and choose Start; no recording was started.",android.widget.Toast.LENGTH_LONG).show();
            else android.widget.Toast.makeText(exactOwner,"The source selection did not match the current conversation or complementary source.",android.widget.Toast.LENGTH_LONG).show();
        });
        if(token==null)state.setText("Local synthesis source selection is unavailable.");
        else close();
    }
    private void chooseAudioRoute(boolean input){
        if(closed||runtime!=null||!canonicalScopeCurrent())return;
        try{java.util.List<NativeVoiceDeviceRoute.Pin> exact=NativeVoiceDeviceRoute.available(owner,input);
            new AlertDialog.Builder(owner).setTitle(input?"Microphone for this voice session":"Reply output for this voice session").setItems(NativeVoiceDeviceRoute.labels(exact),(d,i)->{
                if(closed||runtime!=null||!dialog.isShowing()||!canonicalScopeCurrent())return;
                try{NativeVoiceDeviceRoute.Pin pin=i==0?null:exact.get(i-1);NativeVoiceDeviceRoute.resolve(owner,pin);routes=routes.with(input,pin);inputDevice.setText("Microphone · "+routes.label(true));outputDevice.setText("Reply output · "+routes.label(false));state.setText("Audio device selected for this foreground session. Start when ready.");}
                catch(RuntimeException unavailable){state.setText("Selected audio device disconnected. Review the current devices.");}
            }).setNegativeButton("Cancel",null).show();
        }catch(RuntimeException unavailable){state.setText("Connected audio device selection unavailable.");}
    }
    private void updateStart(){
        boolean withdrawn=NativeConversationVoiceSource.requiresReview(canonicalOwner);
        boolean sameRoomVoice=roomSourceCurrent(NativeConversationVoiceSource.current(canonicalOwner));
        boolean allowed=voiceAllowed()&&binding!=null&&runtime==null&&!voiceSourceLoading&&!withdrawn&&sameRoomVoice&&microphone.canBegin();
        start.setEnabled(allowed);continuousStart.setEnabled(allowed);wakeButton.setEnabled(allowed&&binding.language().equals("en"));
        wakeWord.setEnabled(runtime==null);inputDevice.setEnabled(runtime==null&&!closed);outputDevice.setEnabled(runtime==null&&!closed);
        animateReply.setEnabled(runtime==null&&offeredClip!=null);voiceSource.setEnabled(runtime==null&&!voiceSourceLoading&&canonicalScopeCurrent());updateVoiceSourceLabel();
        grant.setVisibility(!closed&&binding!=null&&!NativeVoiceMicrophone.permission(owner)?android.view.View.VISIBLE:android.view.View.GONE);updateResumeSpeech();updateActionVisibility();
        boolean recover=runtime==null&&(withdrawn||!sameRoomVoice||!NativeVoiceMicrophone.ownerEnabled(owner));
        if(recover&&!recoverySettingsNeeded)setSettingsExpanded(true);recoverySettingsNeeded=recover;
        if(withdrawn&&runtime==null)state.setText("The selected source was withdrawn. Choose a current source or explicitly select generic voice before recording.");
        else if(!sameRoomVoice&&runtime==null)state.setText("The selected voice belongs to another Character presentation. Explicitly select a current matching source or generic voice before recording.");
        else if(binding!=null&&runtime==null&&!allowed&&!voiceSourceLoading)
            state.setText("Microphone permission, mute state, native route or another voice session prevents recording. Review sensor permissions and stop other voice sessions.");
    }
    private void start(NativeWakeGate requestedWake){start(requestedWake,false);}
    private void start(NativeWakeGate requestedWake,boolean continuous){
        if(closed||runtime!=null||binding==null||voiceSourceLoading||!voiceAllowed()||!microphone.canBegin()||NativeConversationVoiceSource.requiresReview(canonicalOwner)||!roomSourceCurrent(NativeConversationVoiceSource.current(canonicalOwner)))return;
        if(continuous&&requestedWake!=null)return;
        Object approvedClip=animateReply.isChecked()?offeredClip:null;
        if(approvedClip!=null&&ElysiumOverlayService.selectedReadbackClip()!=approvedClip){
            animateReply.setChecked(false);
            state.setText("The selected Elysium clip changed. Reopen Native speech for the new clip, or start without animation.");
            return;
        }
        try{
            if(!binding.language().equals(VoiceReplyPolicy.language(VoiceLanguageSettings.locale(owner))))
                throw new SecurityException("Voice language changed");
            if(requestedWake!=null&&!"en".equals(binding.language()))return;
            review.setVisibility(android.view.View.GONE);wake=requestedWake;
            OwnerTurn listener=new OwnerTurn();ownerTurn=listener;capture=microphone.turnCapture(requestedWake==null,routes);
            ElysiumVoiceCandidate synthesis=NativeConversationVoiceSource.current(canonicalOwner);if(NativeConversationVoiceSource.requiresReview(canonicalOwner)||!roomSourceCurrent(synthesis))throw new SecurityException("Selected source withdrawn or room Character mismatch");activeSynthesis=synthesis;NativeVoiceRuntime next;
            if(!canonicalScopeCurrent())throw new SecurityException("Canonical conversation changed");
            if(continuous){
                AssistantConversation expected=AssistantSession.INSTANCE.conversation;
                continuity.arm(expected,binding);
                next=NativeVoiceControl.acceptedContinuous(owner,binding,capture,listener,expected,synthesis);
            }else next=wake==null?NativeVoiceControl.accepted(owner,binding,capture,listener,synthesis):
                NativeVoiceControl.acceptedWake(owner,binding,capture,listener,wake,synthesis);
            runtime=next;
            next.selectVoice(synthesis==null?"asterion.experimental.formant":synthesis.voice(),true);
            beginTurn(approvedClip);
        }catch(RuntimeException failed){retireRuntime();state.setText("Native voice turn could not open. No fallback was used.");refreshBinding();}
    }
    private void beginTurn(Object approvedClip){
        if(runtime==null||capture==null||!voiceAllowed()||!activeSynthesisCurrent()||!microphone.canBegin())throw new IllegalStateException("Native capture unavailable");
        interruptedAnswer=null;updateResumeSpeech();canonicalRevisionBeforeTurn=canonicalOwner.revision;
        epoch=runtime.beginInput(binding.rate(),binding.channels(),binding.language(),NativeVoiceRuntime.Input.OWNER_MICROPHONE);
        replyMotion.bind(epoch,approvedClip);
        animateReply.setChecked(false);animateReply.setEnabled(false);
        start.setEnabled(false);continuousStart.setEnabled(false);wakeButton.setEnabled(false);wakeWord.setEnabled(false);voiceSource.setEnabled(false);
        stop.setEnabled(true);heard.setText("");state.setText("Opening exact accepted native speech session…");updateActionVisibility();
        microphone.begin(capture,runtime,epoch,binding,this::voiceAllowed,wake!=null||continuity.armed());
        ui.removeCallbacks(monitor);ui.post(monitor);
    }
    private void stopRequested(){
        if(runtime==null)return;
        if(replayingRemainder){runtime.stop();return;}
        rememberInterruptedAnswer();
        boolean waiting=continuity.waiting();continuity.stop();
        if(waiting){retireRuntime();state.setText("Continuous conversation ended. Microphone closed.");refreshBinding();}
        else runtime.stop();
    }
    /** Capture only the actual device-mapped complete phrase boundary of the
     * most recent exact settled canonical reply. A Stop is not proof of heard words. */
    private void rememberInterruptedAnswer(){
        interruptedAnswer=null;
        if(runtime==null||!canonicalScopeCurrent()||canonicalOwner.privateWindows()||!activeSynthesisCurrent()||canonicalOwner.revision!=canonicalRevisionBeforeTurn+1||canonicalOwner.messages.isEmpty())return;
        NativeVoiceRuntime.Status status=runtime.status();
        if(status.epoch()!=epoch||status.state()!=NativeVoiceRuntime.State.SPEAKING||status.microphoneActive()||status.microphoneStateUncertain()||
            !("canonical_control_dialogue".equals(status.replyOrigin())||"canonical_control_dialogue_partial".equals(status.replyOrigin())))return;
        try{
            AssistantConversation.Message last=canonicalOwner.messages.get(canonicalOwner.messages.size()-1);
            if(!last.readableResponse()||!last.nativeActionProposalDigest.isEmpty()||AssistantCapabilities.proposal(last.text)!=null)return;
            String exact=NativeReadbackText.prose(last.text);String expression=AssistantNativeSpeech.expressionForText(last.nativeSpeechExpression,exact);
            NativeSpeechResume.Boundary boundary=NativeSpeechResume.observed(exact,expression,runtime.expressionDelivery(epoch));
            if(boundary==null)return;
            String language=NativeVoiceRuntime.canonicalLanguage(last.nativeResponseLanguage);
            if(language.isEmpty()||"und".equals(language))language=NativeVoiceRuntime.canonicalLanguage(status.language());
            if(language.isEmpty()||"und".equals(language))return;
            interruptedAnswer=new InterruptedAnswer(last,canonicalOwner.revision,NativeSpeechResume.sha(last.text),boundary,language,activeSynthesis);
        }catch(Exception unavailable){interruptedAnswer=null;}
    }
    private boolean interruptedCurrent(){
        InterruptedAnswer pin=interruptedAnswer;
        if(pin==null||closed||!canonicalScopeCurrent()||canonicalOwner.privateWindows()||canonicalOwner.revision!=pin.revision()||canonicalOwner.messages.isEmpty()||canonicalOwner.messages.get(canonicalOwner.messages.size()-1)!=pin.message()||!pin.message().readableResponse()||
            !NativeConversationVoiceSource.matchesSelection(canonicalOwner,pin.voice())||!roomSourceCurrent(pin.voice()))return false;
        try{return pin.originalMessageSha256().equals(NativeSpeechResume.sha(pin.message().text))&&pin.boundary().expressionSha256().equals(NativeSpeechResume.sha(pin.message().nativeSpeechExpression))&&pin.boundary().remaining(NativeReadbackText.prose(pin.message().text))!=null;}
        catch(RuntimeException changed){return false;}
    }
    private boolean replayVisible(){
        if(closed||!dialog.isShowing()||owner.isFinishing()||owner.isDestroyed()||dialog.getWindow()==null||!dialog.getWindow().getDecorView().hasWindowFocus()||!canonicalScopeCurrent())return false;
        try{android.os.PowerManager power=owner.getSystemService(android.os.PowerManager.class);android.app.KeyguardManager lock=owner.getSystemService(android.app.KeyguardManager.class);return power!=null&&power.isInteractive()&&lock!=null&&!lock.isDeviceLocked()&&!lock.isKeyguardLocked()&&microphone.canBegin();}catch(RuntimeException unavailable){return false;}
    }
    private void updateResumeSpeech(){
        if(interruptedAnswer!=null&&!interruptedCurrent())interruptedAnswer=null;
        boolean available=runtime==null&&interruptedAnswer!=null&&!voiceSourceLoading&&microphone.canBegin();
        if(available)resumeSpeech.setText(interruptedAnswer.boundary().throughByte()==0?"Replay original answer":"Replay remaining answer");
        resumeSpeech.setVisibility(available?android.view.View.VISIBLE:android.view.View.GONE);resumeSpeech.setEnabled(available);
    }
    private void replayInterruptedAnswer(){
        if(runtime!=null||!interruptedCurrent()||!replayVisible()||voiceSourceLoading)return;
        InterruptedAnswer pin=interruptedAnswer;String remaining=pin.boundary().remaining(NativeReadbackText.prose(pin.message().text));if(remaining==null)return;
        try{
            continuity.stop();prefixUnderstanding.reset();OwnerTurn listener=new OwnerTurn();ownerTurn=listener;
            activeSynthesis=pin.voice();NativeVoiceRuntime next=NativeVoiceControl.readback(owner,null,activeSynthesis,listener,routes.output());
            runtime=next;replayingRemainder=true;
            next.selectVoice(activeSynthesis==null?"asterion.experimental.formant":activeSynthesis.voice(),true);
            epoch=next.speak(remaining,pin.language());
            updateStart();stop.setEnabled(true);finish.setEnabled(false);state.setText("Replaying the original remainder after the last complete rendered phrase. No microphone or new dialogue.");
            ui.removeCallbacks(monitor);ui.post(monitor);
        }catch(RuntimeException failed){retireRuntime();updateResumeSpeech();state.setText("Exact remainder playback unavailable. No fallback or microphone was used.");}
    }
    private boolean ownerVisible(){return !closed&&dialog.isShowing()&&!owner.isFinishing()&&!owner.isDestroyed()&&
        dialog.getWindow()!=null&&dialog.getWindow().getDecorView().hasWindowFocus()&&voiceAllowed();}
    private void continueAfterPlayback(NativeVoiceRuntime.Status status){
        NativeVoiceRuntime expectedRuntime=runtime;
        long ticket=continuity.settled(status.state()==NativeVoiceRuntime.State.STOPPED&&"completed".equals(status.reason()),
            !status.microphoneActive()&&!status.microphoneStateUncertain()&&microphone.canBegin(),ownerVisible());
        if(ticket==0){retireRuntime();state.setText("Continuous conversation ended. No new microphone turn opened.");refreshBinding();return;}
        ui.removeCallbacks(monitor);finish.setEnabled(false);stop.setEnabled(true);replyMotion.retire();retireSpeechPresentation();
        state.setText("Playback drained. Checking the accepted model before the next utterance…");
        try{query.execute(()->{
            NativeVoiceKernelEngine.ActiveBinding found=null;
            try{
                found=NativeVoiceKernelEngine.activeBinding(VoiceReplyPolicy.language(VoiceLanguageSettings.locale(owner)));
            }catch(Exception|LinkageError unavailable){found=null;}
            NativeVoiceKernelEngine.ActiveBinding current=found;
            ui.post(()->{
                if(closed||runtime!=expectedRuntime||!continuity.waiting())return;
                if(!continuity.claim(ticket,AssistantSession.INSTANCE.conversation,current,ownerVisible()&&activeSynthesisCurrent()&&microphone.canBegin())){
                    retireRuntime();state.setText("Accepted model, conversation or foreground authority changed. Continuous conversation ended.");refreshBinding();return;
                }
                try{beginTurn(null);}catch(RuntimeException unavailable){
                    retireRuntime();state.setText("The next native turn could not open. Continuous conversation ended.");refreshBinding();
                }
            });
        });}catch(RuntimeException unavailable){
            retireRuntime();state.setText("The next native binding could not be checked. Continuous conversation ended.");refreshBinding();
        }
    }
    private void monitor(){
        if(closed||runtime==null)return;
        if(replayingRemainder){
            if(!interruptedCurrent()||!replayVisible()){interruptedAnswer=null;runtime.stop();return;}
            ui.postDelayed(monitor,150);return;
        }
        if(!activeSynthesisCurrent()){continuity.stop();runtime.stop();return;}
        if(continuity.armed()&&!ownerVisible()){continuity.stop();runtime.stop();return;}
        if(!voiceAllowed()){
            if(!NativeVoiceMicrophone.permission(owner))runtime.microphonePermission(false);
            else runtime.microphoneMuted(true);
            return;
        }
        try{
            if(!binding.language().equals(VoiceReplyPolicy.language(VoiceLanguageSettings.locale(owner)))||
                (continuity.armed()&&continuity.conversation()!=AssistantSession.INSTANCE.conversation)){continuity.stop();runtime.stop();return;}
        }catch(RuntimeException changed){runtime.stop();return;}
        ui.postDelayed(monitor,150);
    }
    private void recognized(long turn,NativeVoiceRuntime.Recognition result){
        if(closed||runtime==null||turn!=epoch)return;
        prefixUnderstanding.reset();
        // The runtime has already rechecked the current accepted lease.
        if(wake!=null){
            String command=result.acquired()&&result.finalSegment()?wake.command(result.transcript()):null;
            heard.setText(command==null||command.isEmpty()?"":"Accepted wake request: "+command);return;
        }
        String alternatives=NativeVoicePrefixUnderstanding.finalAlternatives(result);
        heard.setText(result.acquired()&&result.finalSegment()&&result.transcript()!=null?
            "Accepted candidate transcript: "+result.transcript():alternatives.isEmpty()?"No accepted complete transcript. No dialogue submitted.":alternatives+"\nNo dialogue submitted.");
    }
    private void changed(NativeVoiceRuntime.Status status){
        if(closed||runtime==null||status.epoch()!=epoch)return;
        try{switch(status.state()){
            case LISTENING -> {
                state.setText(status.microphoneActive()?(wake==null?(continuity.armed()?"Continuous session: listening locally. Speak and pause, or press Stop.":"Listening locally. Finish when you have spoken.") :
                    "Listening once. Say “"+wake.cue+"” and your request, then pause.") :"Waiting for native model and exact microphone route.");
                finish.setEnabled(status.microphoneActive());stop.setEnabled(true);
            }
            case PROCESSING -> {prefixUnderstanding.reset();if(replayingRemainder){state.setText("Preparing original remaining text locally. No microphone or new dialogue.");finish.setEnabled(false);return;}state.setText(status.microphoneStateUncertain()?"Microphone closure unconfirmed.":
                status.microphoneActive()?"Closing the microphone…":"Microphone closed. Native recognition or canonical conversation processing…");finish.setEnabled(false);}
            case SPEAKING -> {
                NativeVoiceRuntime exact=runtime;
                if(unlinkSpeechWorkspace==null&&workspacePresence!=null)unlinkSpeechWorkspace=workspacePresence.bindSpeechPresentation(()->exact.presentation(status.epoch()));
                if(unlinkSpeechOverlay==null)unlinkSpeechOverlay=ElysiumOverlayService.linkSpeechArticulation(exact,status.epoch());
                NativeVoiceReplyMotion.State linked=replyMotion.speaking(status.epoch(),
                    selection->ElysiumOverlayService.linkReadback(selection,exact,status.epoch()));
                String display=switch(linked){
                    case LINKED -> " Selected authored motion uses device playback frames.";
                    case UNAVAILABLE -> " The selected clip is unavailable; audio only.";
                    case NONE -> "";
                };
                state.setText(replayingRemainder?"Replaying original remainder from the verified phrase boundary. Heard words are not established.":("canonical_control_dialogue_partial".equals(status.replyOrigin())?"Speaking a useful partial answer; objective remains unresolved. ":"")+"Device-reported native PCM playback. Intelligibility remains unqualified."+display);finish.setEnabled(false);
            }
            case FAILED,STOPPED,INTERRUPTED -> {
                String reason=status.reason();
                boolean remainder=replayingRemainder;
                if(remainder&&status.state()==NativeVoiceRuntime.State.STOPPED&&"completed".equals(reason))interruptedAnswer=null;
                boolean uncertain=status.microphoneStateUncertain();
                boolean needsReview=!uncertain&&status.state()==NativeVoiceRuntime.State.STOPPED&&"owner_review_required".equals(reason);
                if(continuity.armed()&&!uncertain&&status.state()==NativeVoiceRuntime.State.STOPPED&&"completed".equals(reason)){
                    if(!continuity.waiting())continueAfterPlayback(status);
                    return;
                }
                retireRuntime();review.setVisibility(needsReview?android.view.View.VISIBLE:android.view.View.GONE);updateResumeSpeech();
                state.setText(interruptedAnswer!=null&&!uncertain?(interruptedAnswer.boundary().throughByte()==0?"Speech stopped before any complete rendered phrase was established. Replay the original response.":"Speech stopped. Replay the remaining original text from the last fully rendered phrase; this does not establish what you heard."):uncertain?"Microphone stop unconfirmed. Stop and review device access before another turn.":
                    ("completed".equals(reason)?"Device-reported playback drained.":
                      "wake_not_matched".equals(reason)?"Wake phrase not recognized. No request submitted.":
                      "canonical_response_without_speech".equals(reason)?(displayedAnswer!=null&&displayedAnswer.current()?"The actual Chat response is displayed. No reply audio was produced. Start talking again when ready.":"Original response ended without speech. Its displayed conversation scope changed."):
                      "wake_without_command".equals(reason)?"Heard the wake phrase but no request. Microphone closed.":
                      needsReview?"Review the proposed action in Chat. No action was authorized by voice.":"Native turn ended: "+reason));
                if(!"completed".equals(reason)&&!"canonical_response_without_speech".equals(reason))heard.setText("");
                refreshBinding();
            }
        }}finally{updateActionVisibility();}
    }
    private static void unlinkPresentation(Runnable old){if(old!=null)try{old.run();}catch(RuntimeException|LinkageError unavailable){/* optional view cannot impede physical audio closure */}}
    private void retireSpeechPresentation(){
        Runnable workspace=unlinkSpeechWorkspace,overlay=unlinkSpeechOverlay;unlinkSpeechWorkspace=null;unlinkSpeechOverlay=null;
        unlinkPresentation(workspace);unlinkPresentation(overlay);
    }
    private void retireRuntime(){
        // Fence the old listener/epoch before closing real I/O. Presentation
        // cleanup is optional and cannot strand the detached runtime.
        NativeVoiceRuntime old=runtime;NativeVoiceMicrophone.TurnCapture oldCapture=capture;runtime=null;replayingRemainder=false;activeSynthesis=null;ownerTurn=null;capture=null;epoch=0;wake=null;
        continuity.stop();ui.removeCallbacks(monitor);
        try{
            if(old!=null){old.close();NativeVoiceRuntime.Status retired=old.status();if(retired.microphoneActive()||retired.microphoneStateUncertain())throw new IllegalStateException("native capture closure not confirmed");}
        }catch(RuntimeException|LinkageError uncertain){
            // Fail closed rather than opening another recorder over an
            // unconfirmed device. The owner is told to review access.
            try{microphone.close();}catch(RuntimeException|LinkageError unavailable){}
            android.widget.Toast.makeText(owner,"Native audio closure could not be confirmed. Review Android microphone access.",android.widget.Toast.LENGTH_LONG).show();
        }finally{
            if(oldCapture!=null)oldCapture.retireSourceReceipt();prefixUnderstanding.reset();
            replyMotion.retire();retireSpeechPresentation();finish.setEnabled(false);stop.setEnabled(false);updateActionVisibility();
        }
    }
    boolean closed(){return closed;}
    @Override public void close(){
        if(closed)return;closed=true;interruptedAnswer=null;AssistantSession.INSTANCE.listeners.remove(canonicalObserver);
        try{retireRuntime();}finally{
            try{microphone.close();}catch(RuntimeException|LinkageError unconfirmed){
                android.widget.Toast.makeText(owner,"Microphone closure could not be confirmed. Review Android microphone access.",android.widget.Toast.LENGTH_LONG).show();
            }finally{
                ElysiumVoiceCandidate pendingSource=pendingCharacterSource.getAndSet(null);
                try{if(pendingSource!=null)pendingSource.close();}finally{
                    try{prefixUnderstanding.close();ui.removeCallbacksAndMessages(null);heard.setText("");clearCanonicalAnswer();}
                    finally{try{query.shutdownNow();}finally{dialog.dismiss();}}
                }
            }
        }
    }
}
