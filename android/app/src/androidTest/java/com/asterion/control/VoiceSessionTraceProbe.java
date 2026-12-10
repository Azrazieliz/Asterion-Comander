package com.asterion.control;

import org.json.JSONObject;

/** Exercise the actual trace implementation with deterministic callback times.
 * No generated timestamps are represented as physical audio evidence. */
final class VoiceSessionTraceProbe {
    private static void require(boolean value,String label){if(!value)throw new AssertionError(label);}
    static void verifyDispatchClaims(android.content.Context owner)throws Exception{
        String prefix="voice_probe_"+java.util.UUID.randomUUID()+"_";
        android.content.Context context=new android.content.ContextWrapper(owner){
            @Override public android.content.SharedPreferences getSharedPreferences(String name,int mode){
                return super.getSharedPreferences(prefix+name,mode);
            }
        };
        try{
            android.content.SharedPreferences record=context.getSharedPreferences("pending_voice_owner_v1",android.content.Context.MODE_PRIVATE);
            PendingVoiceStore.save(context,"fixture command","en-US","chatgpt");
            require("chatgpt".equals(PendingVoiceStore.restoreRoute(context)),"original recipient restored");
            require(PendingVoiceStore.claimForDispatch(context,"fixture command","en-US","native").isEmpty(),"cannot retarget before either route claims");
            require(PendingVoiceStore.claimForDispatch(context,"different command","en-US","chatgpt").isEmpty(),"wrong text refused");
            require(PendingVoiceStore.claimForDispatch(context,"fixture command","fr-FR","chatgpt").isEmpty(),"wrong locale refused");
            String first=PendingVoiceStore.claimForDispatch(context,"fixture command","en-US","chatgpt");
            require(!first.isEmpty()&&PendingVoiceStore.claimCurrent(context,first),"actual encrypted chat dispatch claim");
            require(PendingVoiceStore.restore(context).isEmpty(),"claimed command cannot replay");
            require(PendingVoiceStore.claimForDispatch(context,"fixture command","en-US","native").isEmpty(),"second route cannot claim");
            require(!PendingVoiceStore.releaseClaim(context,"unrelated")&&PendingVoiceStore.claimCurrent(context,first),"wrong release refused");
            require(PendingVoiceStore.releaseClaim(context,first),"exact not-dispatched release");
            require(PendingVoiceStore.restore(context).equals("fixture command"),"explicit release restores only original");
            require(PendingVoiceStore.claimForDispatch(context,"fixture command","en-US","native").isEmpty(),"explicit release does not change recipient");
            String second=PendingVoiceStore.claimForDispatch(context,"fixture command","en-US","chatgpt");
            require(!second.isEmpty()&&!second.equals(first),"fresh exact route claim");
            require(record.edit().putLong("created",1L).commit(),"simulate clock expiry");
            require(PendingVoiceStore.restore(context).isEmpty()&&PendingVoiceStore.claimCurrent(context,second),"uncertain receipt does not expire or replay");
            require(!PendingVoiceStore.clearClaim(context,first)&&PendingVoiceStore.claimCurrent(context,second),"late callback cannot clear later claim");
            require(PendingVoiceStore.clearClaim(context,second)&&!PendingVoiceStore.hasSaved(context),"exact finalization");

            PendingVoiceStore.save(context,"private fixture","en-US","native");
            require(record.edit().putString("saved_route","chatgpt").commit(),"simulate modifying route metadata");
            require(PendingVoiceStore.claimForDispatch(context,"private fixture","en-US","chatgpt").isEmpty(),"encrypted text rejects changed recipient metadata");
            require(!PendingVoiceStore.hasSaved(context),"tampered data retired without dispatch");

            PendingVoiceStore.save(context,"legacy fixture","en-US","native");
            require(record.edit().putInt("format",2).remove("saved_route").commit(),"simulate legacy metadata");
            require(PendingVoiceStore.restore(context).isEmpty()&&PendingVoiceStore.requiresReview(context),"unbound legacy record retained for explicit review only");
            require(PendingVoiceStore.claimForDispatch(context,"legacy fixture","en-US","native").isEmpty(),"legacy cannot acquire guessed recipient");
            PendingVoiceStore.clear(context);
            PendingVoiceStore.save(context,"expired fixture","en-US","native");
            require(record.edit().putLong("created",1L).commit(),"simulate pending expiry");
            require(PendingVoiceStore.restore(context).isEmpty()&&!PendingVoiceStore.hasSaved(context),"expired unclaimed data cannot be dispatched");
        }finally{PendingVoiceStore.clear(context);}
    }
    static void verifyExactOwnerReview(android.content.Context owner)throws Exception{
        String prefix="voice_owner_review_probe_"+java.util.UUID.randomUUID()+"_";
        android.content.Context context=new android.content.ContextWrapper(owner){
            @Override public android.content.SharedPreferences getSharedPreferences(String name,int mode){
                return super.getSharedPreferences(prefix+name,mode);
            }
        };
        try{
            PendingVoiceStore.save(context,"first unsent fixture","en-US","native");
            PendingVoiceStore.ReviewSnapshot unsent=PendingVoiceStore.reviewSnapshot(context);
            require(unsent!=null&&unsent.kind==PendingVoiceStore.ReviewSnapshot.Kind.UNSENT,
                "review presents an unclaimed record without exposing its contents");
            String claim=PendingVoiceStore.claimForDispatch(context,"first unsent fixture","en-US","native");
            require(!claim.isEmpty(),"intervening send obtains an exact claim");
            require(PendingVoiceStore.removeReviewedRecord(context,unsent)==PendingVoiceStore.ReviewRemoval.REPLACED&&
                PendingVoiceStore.claimCurrent(context,claim),"stale unsent confirmation cannot erase new submission evidence");
            PendingVoiceStore.ReviewSnapshot uncertain=PendingVoiceStore.reviewSnapshot(context);
            require(uncertain.kind==PendingVoiceStore.ReviewSnapshot.Kind.CLAIMED&&uncertain.route.equals("native"),
                "uncertainty belongs to the original destination");
            require(PendingVoiceStore.removeReviewedRecord(context,uncertain)==PendingVoiceStore.ReviewRemoval.REMOVED&&
                PendingVoiceStore.reviewSnapshot(context)==null,"exact owner review clears the local record only");
            PendingVoiceStore.save(context,"later unsent fixture","en-US","native");
            require(PendingVoiceStore.removeReviewedRecord(context,uncertain)==PendingVoiceStore.ReviewRemoval.REPLACED&&
                "later unsent fixture".equals(PendingVoiceStore.restore(context)),"old review cannot clear a replacement record");
            PendingVoiceStore.ReviewSnapshot beforeStop=PendingVoiceStore.reviewSnapshot(context);
            require(PendingVoiceStore.holdForOwnerStop(context),"owner stop persisted the review hold");
            PendingVoiceStore.ReviewSnapshot held=PendingVoiceStore.reviewSnapshot(context);
            require(held!=null&&held.kind==PendingVoiceStore.ReviewSnapshot.Kind.HELD&&held.route.equals("native"),
                "stop preserves the exact original destination for review");
            require(PendingVoiceStore.restore(context).isEmpty()&&PendingVoiceStore.requiresReview(context),
                "service restart cannot restore and send the stopped command");
            require(PendingVoiceStore.claimForDispatch(context,"later unsent fixture","en-US","native").isEmpty(),
                "a held request cannot cross the dispatch boundary");
            require(PendingVoiceStore.removeReviewedRecord(context,beforeStop)==PendingVoiceStore.ReviewRemoval.REPLACED,
                "review confirmation taken before stop cannot remove the held record");
            require(PendingVoiceStore.removeReviewedRecord(context,held)==PendingVoiceStore.ReviewRemoval.REMOVED,
                "the owner may remove an exact held record");
            PendingVoiceStore.save(context,"pending claim fixture","en-US","native");
            String inFlight=PendingVoiceStore.claimForDispatch(context,"pending claim fixture","en-US","native");
            require(!inFlight.isEmpty()&&PendingVoiceStore.holdForOwnerStop(context)&&
                PendingVoiceStore.claimCurrent(context,inFlight),"stop preserves an uncertain exact claim");
            require(PendingVoiceStore.releaseClaim(context,inFlight)&&PendingVoiceStore.restore(context).isEmpty(),
                "even a later confirmed non-dispatch cannot automatically requeue after stop");

        }finally{PendingVoiceStore.clear(context);}
    }
    private static void verifyAnswerReadbackBinding(){
        AssistantAnswerSpeech playback=new AssistantAnswerSpeech();
        AssistantConversation original=new AssistantConversation(),replacement=new AssistantConversation();
        AssistantConversation.Message answer=new AssistantConversation.Message("in-original","assistant","Privately read this", "completed");
        String first=playback.begin(original,answer,0);
        require(playback.belongsTo(original,0)&&playback.isFor(original,answer),"readback is bound to the exact visible answer");
        require(!playback.belongsTo(replacement,0)&&!playback.belongsTo(original,1),"navigation or revision retires readback authority");
        playback.stop();
        require(!playback.started(first),"owner interruption suppresses delayed Android start");
        String restarted=playback.begin(original,answer,0);
        require(playback.finish(first,VoiceTransportPolicy.Playback.Event.STOP)==VoiceTransportPolicy.Playback.End.STALE&&
            playback.current(restarted),"provider stop for old playback cannot cancel the replacement");
        require(playback.started(restarted),"observed new playback start");
        require(playback.finish(restarted,VoiceTransportPolicy.Playback.Event.DONE)==VoiceTransportPolicy.Playback.End.COMPLETED&&
            !playback.active(),"observed completion retires the native stop control");
    }
    private static void verifyExactDictationFinal(){
        AssistantDictation dictation=new AssistantDictation();
        Object draft=new Object(),otherDraft=new Object();
        AssistantDictation.Attempt first=dictation.open(draft,4,8,"fr-FR",false);
        require(dictation.requestFinal(first)&&dictation.finishing(),"Finish waits for a final provider result");
        require(!dictation.requestFinal(first),"duplicate Finish cannot call the provider twice");
        require(dictation.takeFinal(first,draft,4,8,"fr-FR",true)==AssistantDictation.Outcome.INSERT,
            "final result admitted only into its original composer");
        require(dictation.takeFinal(first,draft,4,8,"fr-FR",true)==AssistantDictation.Outcome.STALE,
            "duplicate final result cannot be inserted twice");
        AssistantDictation.Attempt second=dictation.open(draft,4,8,"fr-FR",false);
        require(dictation.takeFinal(second,draft,4,9,"fr-FR",true)==AssistantDictation.Outcome.DISCARD,
            "locally edited draft must not receive stale speech");
        AssistantDictation.Attempt picker=dictation.open(draft,4,8,"fr-FR",true);
        require(dictation.forPicker(picker.requestCode)==picker,"Android picker result binds to exact request");
        dictation.cancel();
        AssistantDictation.Attempt next=dictation.open(otherDraft,4,8,"en-US",true);
        require(dictation.forPicker(picker.requestCode)==null&&dictation.forPicker(next.requestCode)==next,
            "late Android activity result cannot consume another draft's request");
        require(dictation.takeFinal(next,otherDraft,4,8,"en-US",false)==AssistantDictation.Outcome.DISCARD,
            "authorization failure or deadline refuses final insertion");
    }
    private static void verifyExactVoiceStartup(){
        VoiceTransportPolicy.Startup startup=new VoiceTransportPolicy.Startup();
        VoiceTransportPolicy.Startup.Attempt talk=startup.admit(VoiceTransportPolicy.Startup.Kind.TALK,"",100);
        require(startup.admit(VoiceTransportPolicy.Startup.Kind.TEST,"queued-over-talk",150)==null,
            "a self-test cannot replace a starting Talk");
        require(startup.finish(talk,false,false,3000)==VoiceTransportPolicy.Startup.Outcome.WAIT,
            "optional speaker gets its bounded admission window");
        require(startup.finish(talk,false,false,3100)==VoiceTransportPolicy.Startup.Outcome.MICROPHONE_ONLY,
            "manual request goes directly to microphone after missing speaker callback");
        require(startup.finish(talk,true,true,3101)==VoiceTransportPolicy.Startup.Outcome.STALE,
            "late initialization cannot replay that Talk");
        VoiceTransportPolicy.Startup.Attempt test=startup.admit(VoiceTransportPolicy.Startup.Kind.TEST,"exact-test",4000);
        require(startup.finish(test,false,false,19000)==VoiceTransportPolicy.Startup.Outcome.SPEAKER_FAILED,
            "self-test without speaker initialization cannot proceed to microphone or report success");
        VoiceTransportPolicy.Startup.Attempt removed=startup.admit(VoiceTransportPolicy.Startup.Kind.TALK,"",21000);
        require(startup.cancel()==removed,"owner interruption retires waiting startup");
        VoiceTransportPolicy.Startup.Attempt replacement=startup.admit(VoiceTransportPolicy.Startup.Kind.TEST,"later-test",21001);
        require(startup.finish(removed,true,true,21002)==VoiceTransportPolicy.Startup.Outcome.STALE&&
            startup.finish(replacement,true,true,21002)==VoiceTransportPolicy.Startup.Outcome.SPEAK,
            "an old completion cannot consume the later test");
        VoiceTransportPolicy.Startup.Attempt unavailable=startup.admit(VoiceTransportPolicy.Startup.Kind.TALK,"",22000);
        require(startup.finish(unavailable,true,false,22001)==VoiceTransportPolicy.Startup.Outcome.MICROPHONE_ONLY,
            "confirmed TTS failure does not delay a microphone-only Talk");
    }
    static void run()throws Exception{
        verifyAnswerReadbackBinding();
        verifyExactDictationFinal();
        verifyExactVoiceStartup();
        VoiceSessionTrace trace=new VoiceSessionTrace();
        trace.admit("first",100);
        JSONObject row=trace.report("first",105);
        require(row.isNull("speaker_start_ms")&&row.isNull("speaker_playback_ms"),"no invented playback");
        trace.observe("first","speaker_finished",110);
        require(trace.report("first",111).isNull("speaker_playback_ms"),"end without start not qualified");
        trace.observe("first","speaker_started",120);
        trace.observe("first","speaker_finished",300);
        trace.observe("first","recognition_requested",305);
        trace.observe("first","microphone_ready",330);
        trace.observe("first","speech_started",400);
        trace.observe("first","speech_ended",800);
        trace.observe("first","recognized",900);
        row=trace.report("first",950);
        require(row.getLong("speaker_start_ms")==20&&row.getLong("speaker_playback_ms")==180,"actual event differences");
        require(row.getLong("microphone_ready_ms")==230&&row.getLong("speech_duration_ms")==400,"microphone timings");
        require(row.getLong("final_recognition_after_speech_ms")==100,"recognition latency");
        trace.observe("first","recognition_requested",1000);
        require(trace.report("first",1001).isNull("final_recognition_ms"),"fallback clears obsolete recognition evidence");
        trace.admit("second",1100);
        trace.observe("first","recognized",1200);
        trace.observe("first","speaker_started",1200);
        trace.observe("second","microphone_ready",1000);
        row=trace.report("second",1250);
        require(row.isNull("final_recognition_ms")&&row.isNull("speaker_start_ms")&&row.isNull("microphone_ready_ms"),"stale and impossible callbacks rejected");
        require(!trace.report("first",1250).getBoolean("observed"),"old exchange no longer active");
    }
}
