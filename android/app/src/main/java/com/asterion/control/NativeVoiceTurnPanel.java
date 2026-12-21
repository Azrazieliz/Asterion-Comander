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

/** Visible, one-turn native voice experience. Current signed acceptance is
 * queried before enabling the owner's explicit Start gesture. A missing
 * acceptance never starts Android speech or the microphone. */
final class NativeVoiceTurnPanel implements AutoCloseable {
    private final Activity owner;
    private final Handler ui=new Handler(Looper.getMainLooper());
    private final ExecutorService query=Executors.newSingleThreadExecutor(r->{
        Thread t=new Thread(r,"Control speech acceptance readiness");t.setDaemon(true);return t;
    });
    private final AlertDialog dialog;
    private final TextView readiness,state,heard;
    private final Button start,wakeButton,finish,stop,grant,review;
    private final android.widget.EditText wakeWord;
    private NativeWakeGate wake;
    private final android.widget.CheckBox micEnabled,animateReply;
    private final Object offeredClip;
    private final NativeVoiceReplyMotion replyMotion=new NativeVoiceReplyMotion();
    private final NativeVoiceMicrophone microphone;
    private volatile boolean closed;
    private NativeVoiceKernelEngine.ActiveBinding binding;
    private NativeVoiceRuntime runtime;
    private OwnerTurn ownerTurn;
    // Each created runtime can start again at epoch 1. Its listener identity,
    // not the numeric epoch alone, fences terminal or PCM callbacks from a
    // retired recorder when a new one is already speaking.
    private final class OwnerTurn implements NativeVoiceRuntime.Listener {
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
    NativeVoiceTurnPanel(Activity owner){
        this.owner=owner;microphone=new NativeVoiceMicrophone(owner);
        LinearLayout content=DesignSystem.vertical(owner);content.setPadding(24,16,24,16);
        content.addView(DesignSystem.text(owner,"One foreground conversation",18,DesignSystem.TEXT,true));
        content.addView(DesignSystem.text(owner,"Requires an independently accepted local speech model. Start explicitly enables this microphone turn. Finish submits only a current accepted final to the existing conversation. Any response uses experimental generic local PCM, not a Character voice. Unfamiliar words may be pronounced approximately. No system speech fallback or automatic listening.",14,DesignSystem.MUTED,false));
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
        offeredClip=ElysiumOverlayService.selectedReadbackClip();
        animateReply=new android.widget.CheckBox(owner);animateReply.setSaveEnabled(false);
        animateReply.setText("Animate the selected Elysium clip during this reply");
        animateReply.setContentDescription("Animate the current signed Elysium clip once using device playback frames, not a Character voice or lip sync");
        animateReply.setVisibility(offeredClip==null?android.view.View.GONE:android.view.View.VISIBLE);
        content.addView(animateReply);
        start=new Button(owner);start.setText("Start native turn");start.setEnabled(false);content.addView(start);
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
        dialog=new AlertDialog.Builder(owner).setTitle("Native speech").setView(scroll).setNegativeButton("Close",null).create();
        dialog.setOnDismissListener(d->close());
        micEnabled.setOnCheckedChangeListener((v,enabled)->{
            if(restoringMicPreference)return;
            // A failed preference write must not prolong an active turn.
            if(!enabled&&runtime!=null)runtime.microphoneMuted(true);
            if(!NativeVoiceMicrophone.setOwnerEnabled(owner,enabled)){
                restoringMicPreference=true;
                try{micEnabled.setChecked(NativeVoiceMicrophone.ownerEnabled(owner));}
                finally{restoringMicPreference=false;}
                updateStart();state.setText("Microphone preference could not be saved. Stop was requested for any active turn.");return;
            }
            updateStart();
        });
        start.setOnClickListener(v->start(null));
        wakeButton.setOnClickListener(v->{
            try{start(new NativeWakeGate(wakeWord.getText().toString()));}
            catch(IllegalArgumentException invalid){state.setText("Choose one to three words for the wake phrase.");}
        });
        finish.setOnClickListener(v->{if(runtime!=null){microphone.finish(epoch);finish.setEnabled(false);state.setText("Closing the owner utterance…");}});
        stop.setOnClickListener(v->{if(runtime!=null)runtime.stop();});
        content.setFocusableInTouchMode(true);content.requestFocus();dialog.show();refreshBinding();
    }
    private void refreshBinding(){
        if(closed)return;
        try{query.execute(()->{
            NativeVoiceKernelEngine.ActiveBinding found=null;String reason="";
            try{
                found=NativeVoiceKernelEngine.activeBinding();
                String selected=VoiceReplyPolicy.language(VoiceLanguageSettings.locale(owner));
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
    private boolean voiceAllowed(){return !closed&&NativeVoiceMicrophone.available(owner);}
    private void updateStart(){
        boolean allowed=voiceAllowed()&&binding!=null&&runtime==null&&microphone.canBegin();
        start.setEnabled(allowed);wakeButton.setEnabled(allowed&&binding.language().equals("en"));
        wakeWord.setEnabled(runtime==null);
        animateReply.setEnabled(runtime==null&&offeredClip!=null);
        grant.setVisibility(!closed&&binding!=null&&!NativeVoiceMicrophone.permission(owner)?android.view.View.VISIBLE:android.view.View.GONE);
        if(binding!=null&&runtime==null&&!allowed)
            state.setText("Microphone permission, mute state, native route or another voice session prevents recording. Review sensor permissions and stop other voice sessions.");
    }
    private void start(NativeWakeGate requestedWake){
        if(closed||runtime!=null||binding==null||!voiceAllowed()||!microphone.canBegin())return;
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
            OwnerTurn listener=new OwnerTurn();ownerTurn=listener;
            NativeVoiceRuntime next=wake==null?NativeVoiceControl.accepted(owner,binding,microphone,listener):
                NativeVoiceControl.acceptedWake(owner,binding,microphone,listener,wake);
            runtime=next;
            next.selectVoice("asterion.experimental.formant",true);
            epoch=next.beginInput(binding.rate(),binding.channels(),binding.language(),NativeVoiceRuntime.Input.OWNER_MICROPHONE);
            replyMotion.bind(epoch,approvedClip);
            animateReply.setChecked(false);animateReply.setEnabled(false);
            start.setEnabled(false);wakeButton.setEnabled(false);wakeWord.setEnabled(false);stop.setEnabled(true);heard.setText("");state.setText("Opening exact accepted native speech session…");
            microphone.begin(next,epoch,binding,this::voiceAllowed,wake!=null);
            ui.post(monitor);
        }catch(RuntimeException failed){retireRuntime();state.setText("Native voice turn could not open. No fallback was used.");refreshBinding();}
    }
    private void monitor(){
        if(closed||runtime==null)return;
        if(!voiceAllowed()){
            if(!NativeVoiceMicrophone.permission(owner))runtime.microphonePermission(false);
            else runtime.microphoneMuted(true);
            return;
        }
        try{
            if(!binding.language().equals(VoiceReplyPolicy.language(VoiceLanguageSettings.locale(owner)))){runtime.stop();return;}
        }catch(RuntimeException changed){runtime.stop();return;}
        ui.postDelayed(monitor,150);
    }
    private void recognized(long turn,NativeVoiceRuntime.Recognition result){
        if(closed||runtime==null||turn!=epoch)return;
        // The runtime has already rechecked the current accepted lease.
        if(wake!=null){
            String command=result.acquired()&&result.finalSegment()?wake.command(result.transcript()):null;
            heard.setText(command==null||command.isEmpty()?"":"Accepted wake request: "+command);return;
        }
        heard.setText(result.acquired()&&result.finalSegment()&&result.transcript()!=null?
            "Accepted candidate transcript: "+result.transcript():"No accepted complete transcript. No dialogue submitted.");
    }
    private void changed(NativeVoiceRuntime.Status status){
        if(closed||runtime==null||status.epoch()!=epoch)return;
        switch(status.state()){
            case LISTENING -> {
                state.setText(status.microphoneActive()?(wake==null?"Listening locally. Finish when you have spoken.":
                    "Listening once. Say “"+wake.cue+"” and your request, then pause.") :"Waiting for native model and exact microphone route.");
                finish.setEnabled(status.microphoneActive());stop.setEnabled(true);
            }
            case PROCESSING -> {state.setText(status.microphoneStateUncertain()?"Microphone closure unconfirmed.":
                status.microphoneActive()?"Closing the microphone…":"Microphone closed. Native recognition or canonical conversation processing…");finish.setEnabled(false);}
            case SPEAKING -> {
                NativeVoiceRuntime exact=runtime;
                NativeVoiceReplyMotion.State linked=replyMotion.speaking(status.epoch(),
                    selection->ElysiumOverlayService.linkReadback(selection,exact,status.epoch()));
                String display=switch(linked){
                    case LINKED -> " Selected authored motion uses device playback frames.";
                    case UNAVAILABLE -> " The selected clip is unavailable; audio only.";
                    case NONE -> "";
                };
                state.setText("Device-reported native PCM playback. Intelligibility remains unqualified."+display);finish.setEnabled(false);
            }
            case FAILED,STOPPED,INTERRUPTED -> {
                String reason=status.reason();
                boolean uncertain=status.microphoneStateUncertain();
                boolean needsReview=!uncertain&&status.state()==NativeVoiceRuntime.State.STOPPED&&"owner_review_required".equals(reason);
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
    private void retireRuntime(){
        ui.removeCallbacks(monitor);finish.setEnabled(false);stop.setEnabled(false);
        NativeVoiceRuntime old=runtime;runtime=null;ownerTurn=null;epoch=0;wake=null;
        replyMotion.retire();
        if(old!=null)old.close();
    }
    @Override public void close(){
        if(closed)return;closed=true;ui.removeCallbacksAndMessages(null);heard.setText("");
        try{retireRuntime();}finally{
            try{microphone.close();}catch(RuntimeException unconfirmed){
                android.widget.Toast.makeText(owner,"Microphone closure could not be confirmed. Review Android microphone access.",android.widget.Toast.LENGTH_LONG).show();
            }
            query.shutdownNow();dialog.dismiss();}
    }
}
