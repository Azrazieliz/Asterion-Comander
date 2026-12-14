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
final class NativeVoiceTurnPanel implements AutoCloseable,NativeVoiceRuntime.Listener {
    private final Activity owner;
    private final Handler ui=new Handler(Looper.getMainLooper());
    private final ExecutorService query=Executors.newSingleThreadExecutor(r->{
        Thread t=new Thread(r,"Control speech acceptance readiness");t.setDaemon(true);return t;
    });
    private final AlertDialog dialog;
    private final TextView readiness,state,heard;
    private final Button start,finish,stop,openWorkflow;
    private final android.widget.CheckBox micEnabled,linkedClip,workflowMode;
    private VoiceWorkflowIntent workflowCandidate;
    private long workflowEpoch;
    private final NativeVoiceMicrophone microphone;
    private volatile boolean closed;
    private NativeVoiceKernelEngine.ActiveBinding binding;
    private NativeVoiceRuntime runtime;
    private long epoch;
    private boolean restoringMicPreference;
    private final Runnable monitor=this::monitor;
    NativeVoiceTurnPanel(Activity owner){
        this.owner=owner;microphone=new NativeVoiceMicrophone(owner);
        LinearLayout content=DesignSystem.vertical(owner);content.setPadding(24,16,24,16);
        content.addView(DesignSystem.text(owner,"One foreground conversation",18,DesignSystem.TEXT,true));
        content.addView(DesignSystem.text(owner,"Requires an independently accepted local speech model. Start explicitly enables this microphone turn. Finish submits only a current accepted final to the existing conversation. Any response uses experimental generic local PCM, not a Character voice. No system speech fallback or automatic listening.",14,DesignSystem.MUTED,false));
        readiness=DesignSystem.text(owner,"Checking signed native recognition…",14,DesignSystem.MUTED,false);content.addView(readiness);
        state=DesignSystem.text(owner,"Microphone closed.",15,DesignSystem.TEXT,true);content.addView(state);
        state.setAccessibilityLiveRegion(android.view.View.ACCESSIBILITY_LIVE_REGION_POLITE);
        heard=DesignSystem.text(owner,"",14,DesignSystem.TEXT,false);heard.setSaveEnabled(false);content.addView(heard);
        micEnabled=new android.widget.CheckBox(owner);micEnabled.setText("Allow microphone for explicit native turns");
        micEnabled.setChecked(NativeVoiceMicrophone.ownerEnabled(owner));content.addView(micEnabled);
        linkedClip=new android.widget.CheckBox(owner);
        linkedClip.setText("Drive the selected signed Character clip with played PCM (not lip synchronization)");
        linkedClip.setChecked(false);content.addView(linkedClip);
        workflowMode=new android.widget.CheckBox(owner);workflowMode.setText("Review an existing approved workflow by its exact spoken identifier");
        workflowMode.setChecked(false);content.addView(workflowMode);
        openWorkflow=new Button(owner);openWorkflow.setText("Open workflow for owner review");openWorkflow.setVisibility(android.view.View.GONE);content.addView(openWorkflow);
        start=new Button(owner);start.setText("Start native turn");start.setEnabled(false);content.addView(start);
        finish=new Button(owner);finish.setText("Finish listening");finish.setEnabled(false);content.addView(finish);
        stop=new Button(owner);stop.setText("Stop / interrupt");stop.setEnabled(false);content.addView(stop);
        dialog=new AlertDialog.Builder(owner).setTitle("Native speech").setView(content).setNegativeButton("Close",null).create();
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
        workflowMode.setOnCheckedChangeListener((v,enabled)->{
            if(enabled)linkedClip.setChecked(false);
            linkedClip.setEnabled(!enabled&&runtime==null);clearWorkflow();
        });
        openWorkflow.setOnClickListener(v->{
            if(closed||runtime!=null||workflowCandidate==null)return;
            VoiceWorkflowIntent exact=workflowCandidate;
            clearWorkflow();close();
            WorkflowRunnerUi.show(owner,exact);
        });
        start.setOnClickListener(v->start());
        finish.setOnClickListener(v->{if(runtime!=null){microphone.finish(epoch);finish.setEnabled(false);state.setText("Closing the owner utterance…");}});
        stop.setOnClickListener(v->{if(runtime!=null)runtime.stop();});
        dialog.show();refreshBinding();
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
        start.setEnabled(allowed);
        if(binding!=null&&runtime==null&&!allowed)
            state.setText("Microphone permission, mute state, native route or another voice session prevents recording. Review sensor permissions and stop other voice sessions.");
    }
    private void start(){
        if(closed||runtime!=null||binding==null||!voiceAllowed()||!microphone.canBegin())return;
        try{
            if(!binding.language().equals(VoiceReplyPolicy.language(VoiceLanguageSettings.locale(owner))))
                throw new SecurityException("Voice language changed");
            clearWorkflow();
            boolean reviewOnly=workflowMode.isChecked();
            NativeVoiceRuntime next=reviewOnly?
                NativeVoiceControl.accepted(owner,binding,microphone,this,workflowDialogue()):
                NativeVoiceControl.accepted(owner,binding,microphone,this);
            runtime=next;
            if(!reviewOnly)next.selectVoice("asterion.experimental.formant",true);
            epoch=next.beginInput(binding.rate(),binding.channels(),binding.language(),NativeVoiceRuntime.Input.OWNER_MICROPHONE);
            start.setEnabled(false);stop.setEnabled(true);heard.setText("");state.setText("Opening exact accepted native speech session…");
            ElysiumVoicePresentation.bind(next,epoch);
            if(linkedClip.isChecked())ElysiumManifestation.get(owner).playWithVoice();
            linkedClip.setEnabled(false);workflowMode.setEnabled(false);
            microphone.begin(next,epoch,binding,this::voiceAllowed);
            ui.post(monitor);
        }catch(RuntimeException failed){retireRuntime();state.setText("Native voice turn could not open. No fallback was used.");refreshBinding();}
    }
    private void clearWorkflow(){
        workflowCandidate=null;workflowEpoch=0;openWorkflow.setVisibility(android.view.View.GONE);
    }
    private NativeVoiceRuntime.Dialogue workflowDialogue(){
        return new NativeVoiceRuntime.Dialogue(){
            @Override public boolean submit(long turn,String text,String language,Reply reply){
                // NativeVoiceRuntime calls this only after a current accepted
                // final, exact epoch and independently checked recognition lease.
                if(closed||runtime==null||turn!=epoch||!voiceAllowed()||!workflowMode.isChecked())return false;
                try{
                    workflowCandidate=VoiceWorkflowIntent.fromAccepted(text);workflowEpoch=turn;
                    reply.reviewRequired();
                }catch(IllegalArgumentException invalid){clearWorkflow();reply.failed("workflow_identifier_not_exact");}
                return true;
            }
            @Override public void cancel(long turn){
                // Terminal review-ready notification alone may expose the
                // candidate; all other terminal reasons clear it below.
            }
        };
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
    @Override public void recognized(long turn,NativeVoiceRuntime.Recognition result){
        if(closed||runtime==null||turn!=epoch)return;
        // The runtime has already rechecked the current accepted lease.
        heard.setText(result.acquired()&&result.finalSegment()&&result.transcript()!=null?
            "Accepted candidate transcript: "+result.transcript():"No accepted complete transcript. No dialogue submitted.");
    }
    @Override public void changed(NativeVoiceRuntime.Status status){
        if(closed||runtime==null||status.epoch()!=epoch)return;
        switch(status.state()){
            case LISTENING -> {
                state.setText(status.microphoneActive()?"Listening locally. Finish when you have spoken.":"Waiting for native model and exact microphone route.");
                finish.setEnabled(status.microphoneActive());stop.setEnabled(true);
            }
            case PROCESSING -> {state.setText(status.microphoneStateUncertain()?"Microphone closure unconfirmed.":
                status.microphoneActive()?"Closing the microphone…":"Microphone closed. Native recognition or canonical conversation processing…");finish.setEnabled(false);}
            case SPEAKING -> {state.setText("Device-reported native PCM playback. Intelligibility remains unqualified.");finish.setEnabled(false);}
            case FAILED,STOPPED,INTERRUPTED -> {
                String reason=status.reason();
                boolean uncertain=status.microphoneStateUncertain();
                boolean reviewReady=!uncertain&&status.state()==NativeVoiceRuntime.State.STOPPED&&
                    "owner_review_required".equals(reason)&&workflowCandidate!=null&&workflowEpoch==epoch;
                retireRuntime();
                if(reviewReady){
                    state.setText("Microphone closed. The exact workflow reference is ready for separate review. No workflow was executed.");
                    heard.setText("Review candidate: "+workflowCandidate.workflowId());openWorkflow.setVisibility(android.view.View.VISIBLE);
                }else{
                    clearWorkflow();
                    state.setText(uncertain?"Microphone stop unconfirmed. Stop and review device access before another turn.":
                        ("completed".equals(reason)?"Device-reported playback drained.":"Native turn ended: "+reason));
                    if(!"completed".equals(reason))heard.setText("");
                }
                refreshBinding();
            }
        }
    }
    private void retireRuntime(){
        ui.removeCallbacks(monitor);finish.setEnabled(false);stop.setEnabled(false);
        workflowMode.setEnabled(true);linkedClip.setEnabled(!workflowMode.isChecked());
        NativeVoiceRuntime old=runtime;runtime=null;epoch=0;
        if(old!=null){ElysiumVoicePresentation.clear(old);old.close();}
    }
    @Override public void close(){
        if(closed)return;closed=true;ui.removeCallbacksAndMessages(null);heard.setText("");clearWorkflow();
        try{retireRuntime();}finally{
            try{microphone.close();}catch(RuntimeException unconfirmed){
                android.widget.Toast.makeText(owner,"Microphone closure could not be confirmed. Review Android microphone access.",android.widget.Toast.LENGTH_LONG).show();
            }
            query.shutdownNow();dialog.dismiss();}
    }
}
