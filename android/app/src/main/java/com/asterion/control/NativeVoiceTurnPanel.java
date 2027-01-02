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
    private final TextView readiness,state,heard;
    private final Button start,continuousStart,wakeButton,finish,stop,grant,review,voiceSource;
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
    private OwnerTurn ownerTurn;
    // Each created runtime can start again at epoch 1. Its listener identity,
    // not the numeric epoch alone, fences terminal or PCM callbacks from a
    // retired recorder when a new one is already speaking.
    private final class OwnerTurn implements NativeVoiceRuntime.Listener {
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
    NativeVoiceTurnPanel(Activity owner,ElysiumPresenceView workspacePresence,java.util.function.Supplier<ElysiumRoomPanel.Resident> roomResident){
        this.roomResident=roomResident;
        this.owner=owner;this.workspacePresence=workspacePresence;canonicalOwner=AssistantSession.INSTANCE.conversation;canonicalProject=canonicalOwner.project;canonicalConversation=canonicalOwner.id;microphone=new NativeVoiceMicrophone(owner);
        LinearLayout content=DesignSystem.vertical(owner);content.setPadding(24,16,24,16);
        content.addView(DesignSystem.text(owner,"Foreground native conversation",18,DesignSystem.TEXT,true));
        content.addView(DesignSystem.text(owner,"Requires an independently accepted local speech model. Start explicitly enables this microphone turn. Finish submits only a current accepted final to the existing conversation. Responses use local experimental PCM. A current reviewed source may be explicitly selected for the displayed Character; character fidelity remains unqualified. Unfamiliar words may be pronounced approximately. No system speech fallback. Continuous mode is a separate explicit choice.",14,DesignSystem.MUTED,false));
        readiness=DesignSystem.text(owner,"Checking signed native recognition…",14,DesignSystem.MUTED,false);content.addView(readiness);
        state=DesignSystem.text(owner,"Microphone closed.",15,DesignSystem.TEXT,true);content.addView(state);
        state.setAccessibilityLiveRegion(android.view.View.ACCESSIBILITY_LIVE_REGION_POLITE);
        heard=DesignSystem.text(owner,"",14,DesignSystem.TEXT,false);heard.setSaveEnabled(false);content.addView(heard);
        micEnabled=new android.widget.CheckBox(owner);micEnabled.setText("Allow microphone for explicit native turns");
        micEnabled.setChecked(NativeVoiceMicrophone.ownerEnabled(owner));content.addView(micEnabled);
        grant=new Button(owner);grant.setText("Grant Android microphone access");
        grant.setVisibility(android.view.View.GONE);content.addView(grant);
        grant.setOnClickListener(v->{
            if(closed||binding==null||NativeVoiceMicrophone.permission(owner))return;
            close(); // Neither a permission result nor returning to Control opens a turn.
            owner.requestPermissions(new String[]{android.Manifest.permission.RECORD_AUDIO},21707);
            android.widget.Toast.makeText(owner,"After granting access, reopen Native conversation and choose Start.",android.widget.Toast.LENGTH_LONG).show();
        });
        offeredClip=roomResident==null?ElysiumOverlayService.selectedReadbackClip():null;
        animateReply=new android.widget.CheckBox(owner);animateReply.setSaveEnabled(false);
        animateReply.setText("Animate the selected Elysium clip during this reply");
        animateReply.setContentDescription("Animate the current signed Elysium clip once using device playback frames, not a Character voice or lip sync");
        animateReply.setVisibility(offeredClip==null?android.view.View.GONE:android.view.View.VISIBLE);
        content.addView(animateReply);
        voiceSource=new Button(owner);content.addView(voiceSource);updateVoiceSourceLabel();
        voiceSource.setOnClickListener(v->chooseVoiceSource());
        start=new Button(owner);start.setText("Start native turn");start.setEnabled(false);content.addView(start);
        continuousStart=new Button(owner);continuousStart.setText("Start continuous conversation");continuousStart.setEnabled(false);content.addView(continuousStart);
        content.addView(DesignSystem.text(owner,"Continuous mode listens for one utterance at a time, closes the microphone during the reply, then reopens it only after confirmed playback and a fresh check of the same accepted model and conversation. Stop, close, leave this screen, or disable microphone access to end the session. No background listening.",14,DesignSystem.MUTED,false));
        content.addView(DesignSystem.text(owner,"Optional one-utterance wake: start with this phrase and your request, then pause. Recording stops after one utterance, at 30 seconds, or at the model's earlier limit. Unknown phrases may not be recognized. No background listening, speaker authentication or automatic re-arm.",14,DesignSystem.MUTED,false));
        wakeWord=new android.widget.EditText(owner);wakeWord.setSingleLine(true);wakeWord.setSaveEnabled(false);
        wakeWord.setFilters(new android.text.InputFilter[]{new android.text.InputFilter.LengthFilter(96)});
        wakeWord.setContentDescription("Wake phrase, one to three words");wakeWord.setText("Asterion");content.addView(wakeWord);
        wakeButton=new Button(owner);wakeButton.setText("Listen for wake phrase once");wakeButton.setEnabled(false);content.addView(wakeButton);
        finish=new Button(owner);finish.setText("Finish listening");finish.setEnabled(false);content.addView(finish);
        stop=new Button(owner);stop.setText("Stop / interrupt");stop.setEnabled(false);content.addView(stop);
        review=new Button(owner);review.setText("Open Chat to review");review.setVisibility(android.view.View.GONE);
        content.addView(review);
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
        android.widget.ScrollView scroll=new android.widget.ScrollView(owner);scroll.addView(content);
        dialog=new AlertDialog.Builder(owner).setTitle("Native speech").setView(scroll).setNegativeButton(roomResident!=null?"Close · return to room":"Close",null).create();
        dialog.setOnDismissListener(d->close());
        micEnabled.setOnCheckedChangeListener((v,enabled)->{
            if(restoringMicPreference)return;
            // A failed preference write must not prolong an active turn.
            if(!enabled&&runtime!=null){
                if(continuity.waiting()){retireRuntime();state.setText("Continuous conversation ended.");}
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
        content.setFocusableInTouchMode(true);content.requestFocus();dialog.show();refreshBinding();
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
                readiness.setText(result==null?notice:("Accepted model "+result.id().substring(0,12)+" · "+
                    result.language()+" · "+result.rate()+" Hz / "+result.channels()+" channel(s) · up to "+result.maximumSeconds()+" seconds"));
                updateStart();
            });
        });}catch(RuntimeException unavailable){readiness.setText("Speech readiness unavailable.");}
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
            return selected!=null&&source.current().getAsBoolean()&&selected.namespace().equals(source.namespace())&&
                selected.identity().equals(source.identity())&&selected.revision().equals(source.revision())&&
                selected.representation().equals(source.representation())&&selected.form().equals(source.form());
        }catch(RuntimeException revoked){return false;}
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
    private void updateStart(){
        boolean withdrawn=NativeConversationVoiceSource.requiresReview(canonicalOwner);
        boolean sameRoomVoice=roomSourceCurrent(NativeConversationVoiceSource.current(canonicalOwner));
        boolean allowed=voiceAllowed()&&binding!=null&&runtime==null&&!voiceSourceLoading&&!withdrawn&&sameRoomVoice&&microphone.canBegin();
        start.setEnabled(allowed);continuousStart.setEnabled(allowed);wakeButton.setEnabled(allowed&&binding.language().equals("en"));
        wakeWord.setEnabled(runtime==null);
        animateReply.setEnabled(runtime==null&&offeredClip!=null);voiceSource.setEnabled(runtime==null&&!voiceSourceLoading&&canonicalScopeCurrent());updateVoiceSourceLabel();
        grant.setVisibility(!closed&&binding!=null&&!NativeVoiceMicrophone.permission(owner)?android.view.View.VISIBLE:android.view.View.GONE);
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
            OwnerTurn listener=new OwnerTurn();ownerTurn=listener;capture=microphone.turnCapture(requestedWake==null);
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
        epoch=runtime.beginInput(binding.rate(),binding.channels(),binding.language(),NativeVoiceRuntime.Input.OWNER_MICROPHONE);
        replyMotion.bind(epoch,approvedClip);
        animateReply.setChecked(false);animateReply.setEnabled(false);
        start.setEnabled(false);continuousStart.setEnabled(false);wakeButton.setEnabled(false);wakeWord.setEnabled(false);voiceSource.setEnabled(false);
        stop.setEnabled(true);heard.setText("");state.setText("Opening exact accepted native speech session…");
        microphone.begin(capture,runtime,epoch,binding,this::voiceAllowed,wake!=null||continuity.armed());
        ui.removeCallbacks(monitor);ui.post(monitor);
    }
    private void stopRequested(){
        if(runtime==null)return;
        boolean waiting=continuity.waiting();continuity.stop();
        if(waiting){retireRuntime();state.setText("Continuous conversation ended. Microphone closed.");refreshBinding();}
        else runtime.stop();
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
        switch(status.state()){
            case LISTENING -> {
                state.setText(status.microphoneActive()?(wake==null?(continuity.armed()?"Continuous session: listening locally. Speak and pause, or press Stop.":"Listening locally. Finish when you have spoken.") :
                    "Listening once. Say “"+wake.cue+"” and your request, then pause.") :"Waiting for native model and exact microphone route.");
                finish.setEnabled(status.microphoneActive());stop.setEnabled(true);
            }
            case PROCESSING -> {prefixUnderstanding.reset();state.setText(status.microphoneStateUncertain()?"Microphone closure unconfirmed.":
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
                state.setText(("canonical_control_dialogue_partial".equals(status.replyOrigin())?"Speaking a useful partial answer; objective remains unresolved. ":"")+"Device-reported native PCM playback. Intelligibility remains unqualified."+display);finish.setEnabled(false);
            }
            case FAILED,STOPPED,INTERRUPTED -> {
                String reason=status.reason();
                boolean uncertain=status.microphoneStateUncertain();
                boolean needsReview=!uncertain&&status.state()==NativeVoiceRuntime.State.STOPPED&&"owner_review_required".equals(reason);
                if(continuity.armed()&&!uncertain&&status.state()==NativeVoiceRuntime.State.STOPPED&&"completed".equals(reason)){
                    if(!continuity.waiting())continueAfterPlayback(status);
                    return;
                }
                retireRuntime();review.setVisibility(needsReview?android.view.View.VISIBLE:android.view.View.GONE);
                state.setText(uncertain?"Microphone stop unconfirmed. Stop and review device access before another turn.":
                    ("completed".equals(reason)?"Device-reported playback drained.":
                      "wake_not_matched".equals(reason)?"Wake phrase not recognized. No request submitted.":
                      "wake_without_command".equals(reason)?"Heard the wake phrase but no request. Microphone closed.":
                      needsReview?"Review the proposed action in Chat. No action was authorized by voice.":"Native turn ended: "+reason));
                if(!"completed".equals(reason))heard.setText("");
                refreshBinding();
            }
        }
    }
    private void retireSpeechPresentation(){
        Runnable old=unlinkSpeechWorkspace;unlinkSpeechWorkspace=null;if(old!=null)old.run();
        old=unlinkSpeechOverlay;unlinkSpeechOverlay=null;if(old!=null)old.run();
    }
    private void retireRuntime(){
        prefixUnderstanding.reset();continuity.stop();ui.removeCallbacks(monitor);finish.setEnabled(false);stop.setEnabled(false);
        NativeVoiceRuntime old=runtime;NativeVoiceMicrophone.TurnCapture oldCapture=capture;runtime=null;activeSynthesis=null;ownerTurn=null;capture=null;epoch=0;wake=null;if(oldCapture!=null)oldCapture.retireSourceReceipt();
        replyMotion.retire();retireSpeechPresentation();
        if(old!=null)old.close();if(oldCapture!=null)oldCapture.retireSourceReceipt();
    }
    boolean closed(){return closed;}
    @Override public void close(){
        if(closed)return;closed=true;ElysiumVoiceCandidate pendingSource=pendingCharacterSource.getAndSet(null);if(pendingSource!=null)pendingSource.close();prefixUnderstanding.close();ui.removeCallbacksAndMessages(null);heard.setText("");
        try{retireRuntime();}finally{
            try{microphone.close();}catch(RuntimeException unconfirmed){
                android.widget.Toast.makeText(owner,"Microphone closure could not be confirmed. Review Android microphone access.",android.widget.Toast.LENGTH_LONG).show();
            }
            query.shutdownNow();dialog.dismiss();}
    }
}
