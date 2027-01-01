"""Regression guards for the production foreground voice/text handoff.

These check source routing and revocation boundaries, not the quality of a
native response or physical microphone teardown on an Android device.
"""
from pathlib import Path
import unittest

SRC = Path(__file__).resolve().parents[2] / "android/app/src/main/java/com/asterion/control"


def section(name, start, end):
    text = (SRC / name).read_text(encoding="utf-8")
    return text[text.index(start):text.index(end, text.index(start))]


class ModalityHandoffTests(unittest.TestCase):
    def test_explicit_foreground_text_successor_preserves_exact_interruption(self):
        route = section("ElysiumOverlayService.java", 'setNeutralButton("Text follow-up"', ".create();")
        self.assertIn("screenVisualLease!=lease||!lease.current()", route)
        self.assertIn("old.handoffToText()", route)
        self.assertIn("questionVisualScreen(ticket,lease)", route)
        self.assertNotIn("old.close()", route)
        handoff = section("ElysiumVisualVoiceSession.java", "boolean handoffToText()", "void stop()")
        self.assertIn("observeOwnerInterruption(runtime)", handoff)
        self.assertIn("finally{closeInternal(false);}", handoff)
        self.assertNotIn("ownerInterruption(turn", handoff)
        self.assertNotIn("begin()", handoff)
        observed = section("ElysiumVisualVoiceSession.java", "private long observeOwnerInterruption(", "void interruptReplyAndContinue()")
        self.assertIn("!visible()", observed)
        self.assertIn('lease.rememberOwnerInterruption(observed)', observed)
        self.assertIn('actualPreviousReplyFullyHeardEstablished",false', observed)
        self.assertIn('actualPlayedFramesAtOwnerInterruption', observed)
        successor = section("ElysiumScreenUnderstanding.java", "private void recordOwnerInterruptionForText(", "private void updateBoundInterruption(")
        self.assertIn("retainInterruptedVoice(event)", successor)
        self.assertIn('actualOrdinaryTextContinuationNotSpeech",true', successor)
        self.assertIn('externalEffectsAuthorized",false', successor)

    def test_paused_exact_accepted_voice_checkpoint_transfers_to_text(self):
        session = section("ElysiumVisualVoiceSession.java", "boolean handoffToText()", "void stop()")
        self.assertIn("paused.generation()==dialogueGeneration.get()", session)
        self.assertIn("!status.microphoneActive()&&!status.microphoneStateUncertain()", session)
        self.assertIn('!status.replyOrigin().startsWith("canonical_control_dialogue_progressive")', session)
        self.assertIn("lease.transferPausedVoiceCheckpointToText(paused.turn())", session)
        self.assertIn("closeInternal(false,true)", session)
        self.assertIn("lease.pausedVoiceTextCheckpointCurrent()", session)
        transferred = section("ElysiumScreenUnderstanding.java", "synchronized boolean transferPausedVoiceCheckpointToText(", "synchronized void discardPendingSpeechInputRetainingReviewedSources()")
        self.assertIn("!pending.nativeProgress().matches(pending.original())", transferred)
        self.assertIn("!pending.packetDigest().equals(packetPin(currentReviewedSources()))", transferred)
        self.assertIn('pcm.optLong("actualNativeVoiceTurnEpoch",-1)==hostEpoch', transferred)
        self.assertIn('actualAcceptedNativeRecognitionDispatch', transferred)
        self.assertNotIn("pendingDialogue=null", transferred)
        self.assertIn("pausedVoiceTextHandoffInvocation.equals(pendingDialogue.original()", transferred)
        resume = section("ElysiumScreenUnderstanding.java", "private JSONObject resumeInternal(", "private synchronized JSONObject currentNativeVisualContext()")
        self.assertIn("allowReviewedPreviewRefresh&&!exactTransferredVoice", resume)
        route = section("ElysiumOverlayService.java", 'setNeutralButton("Text follow-up"', ".create();")
        self.assertIn("lease.pausedVoiceTextCheckpointCurrent()", route)
        self.assertIn("showVisualAnswer(ticket,lease,lease.pendingQuestion()", route)
        self.assertIn("resumeAvailable()", (SRC/"ElysiumOverlayService.java").read_text())

    def test_text_to_voice_keeps_lease_without_implicit_microphone_consent(self):
        answer = section("ElysiumOverlayService.java", "private void showVisualAnswer(long ticket,ElysiumScreenUnderstanding.Lease lease,String question,String answer,JSONObject nativePlan,JSONObject", "private void reasonVisualScreen(")
        self.assertIn('setPositiveButton("Talk",(dialog,which)->talkVisualScreen(ticket,lease))', answer)
        self.assertIn('setNegativeButton("Close",null)', answer)
        voice = section("ElysiumOverlayService.java", "private void talkVisualScreen(", "private void questionVisualScreen(")
        self.assertIn('start.setText("Start talking")', voice)
        self.assertIn("session.start()", voice)
        self.assertIn("start.setOnClickListener", voice)

    def test_typed_conversation_can_attach_or_retire_screen_without_voice(self):
        editor = section("ElysiumOverlayService.java", "private void questionVisualScreen(long ticket,ElysiumScreenUnderstanding.Lease lease,String reviewedText)", "private void reasonVisualScreen(")
        self.assertIn('setNeutralButton("Dialogue sources…",null)', editor)
        self.assertIn("if(lease.anchoredForeground())", editor)
        self.assertIn("lease.detachVisualObservation();questionVisualScreen(ticket,lease,draft)", editor)
        self.assertIn("attachVisualToForeground(ticket,lease,null,status->", editor)
        self.assertIn("questionVisualScreen(ticket,lease,draft)", editor)
        self.assertIn("BUTTON_POSITIVE).setEnabled(false)", editor)
        self.assertIn("screenTranslationDialog==dialog&&dialog.isShowing()", editor)
        attach = section("ElysiumOverlayService.java", "private void attachVisualToForeground(", "private void observeScreen()")
        self.assertIn("screenVisualAttachmentTurn!=-1", attach)
        self.assertIn("turn!=screenVisualTurnEpoch.get()", attach)
        self.assertIn("lease.attachVisualObservation(retired)", attach)
        lease = section("ElysiumScreenUnderstanding.java", "boolean attachVisualObservation(BooleanSupplier cancelled)", "synchronized void detachVisualObservation()")
        self.assertIn("frame.capturedElapsedMs<foregroundOpened", lease)
        self.assertIn("actualExistingCaptureConsentRevalidated", lease)
        self.assertIn('newCaptureOrExternalExecutionAuthorized",false', lease)

    def test_same_lease_keeps_selected_voice_and_readings_without_old_runtime(self):
        handoff = section("ElysiumVisualVoiceSession.java", "private void closeInternal(boolean retireReviewedSpeech)", "    }\n}")
        self.assertIn("if(!retireReviewedSpeech)", handoff)
        self.assertIn("synthesisCandidate.copyForForegroundHandoff()", handoff)
        self.assertIn("lease.retainVoicePresentation(successor,dialogueReadingPin)", handoff)
        self.assertIn("synthesisCandidate.close()", handoff)
        self.assertIn("microphone.close()", handoff)
        restore = section("ElysiumVisualVoiceSession.java", "ElysiumVisualVoiceSession(Context owner", "private boolean visible()")
        self.assertIn("lease.takeVoicePresentation()", restore)
        self.assertIn("synthesisCandidate=restored.candidate()", restore)
        self.assertIn("dialogueReadingPin=restored.readings()", restore)
        self.assertNotIn("runtime.beginInput", restore)
        hold = section("ElysiumScreenUnderstanding.java", "record VoicePresentation(", "private JSONObject characterKnowledge,characterRepresentation")
        self.assertIn("candidate.current()", hold)
        self.assertIn("ControlCognitionRuntime.selectedReadingPin(app)", hold)
        self.assertIn("clearSuspendedVoicePresentation()", hold)
        closed = section("ElysiumScreenUnderstanding.java", "@Override public synchronized void close()", "private void check(BooleanSupplier cancelled)")
        self.assertIn("clearSuspendedVoicePresentation()", closed)
        copy = section("ElysiumVoiceCandidate.java", "ElysiumVoiceCandidate copyForForegroundHandoff()", "ElysiumFloatingCharacter.ReviewedPresentation characterScope()")
        self.assertIn("new ElysiumVoiceCandidate", copy)
        self.assertIn("characterScope", copy)

    def test_explicit_retirement_still_retires_reviewed_speech_and_capture(self):
        stop = section("ElysiumVisualVoiceSession.java", "private void stopInternal(", "private void closeInternal(")
        self.assertIn("if(retireReviewedSpeech)lease.retireSpeechSources();else if(!retainPausedCheckpoint)lease.discardPendingSpeechInputRetainingReviewedSources()", stop)
        self.assertIn("if(old!=null)old.close()", stop)
        self.assertIn("public void close(){closeInternal(true);}", stop)
        revoke = section("ElysiumOverlayService.java", "private void retireScreenTranslation()", "private boolean showTranslationDialog(")
        self.assertIn("voice.close()", revoke)
        self.assertIn("visual.close()", revoke)


if __name__ == "__main__":
    unittest.main()
