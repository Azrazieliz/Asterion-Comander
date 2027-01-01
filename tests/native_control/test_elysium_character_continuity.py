"""Source guards for exact Character switching inside the active native lease."""
from pathlib import Path
import unittest

SRC = Path(__file__).resolve().parents[2] / "android/app/src/main/java/com/asterion/control"


def section(name, start, end):
    text = (SRC / name).read_text(encoding="utf-8")
    begin = text.index(start)
    return text[begin:text.index(end, begin)]


class CharacterContinuityTests(unittest.TestCase):
    def test_exact_saved_character_knowledge_reopens_on_actual_switch_only(self):
        reconcile = section("ElysiumOverlayService.java", "private void reconcileCharacterPresentation(", "private void showScreenUnderstandingChoices(")
        self.assertIn("if(displayed==null)return", reconcile)
        self.assertIn("previous.current().getAsBoolean()", reconcile)
        self.assertIn("lease.hasIndependentCharacterKnowledge()", reconcile)
        self.assertIn("ElysiumCharacterKnowledgeReference.exists(this,displayed)", reconcile)
        self.assertIn("sourceGeneration==lease.characterSelectionGeneration()", reconcile)
        self.assertIn("displayed.current().getAsBoolean()", reconcile)
        self.assertIn("ElysiumCharacterKnowledgeReference.reopen(this,displayed,valid)", reconcile)
        self.assertIn("lease.selectCharacterKnowledge(exact.original(),displayed)", reconcile)
        self.assertIn("lease.bindPersistentCharacterReference(exact.lease())", reconcile)
        self.assertIn("exact.lease().close()", reconcile)
        self.assertNotIn("selectScreenUnderstanding(", reconcile)
        self.assertNotIn("retireScreenTranslation()", reconcile)

    def test_reviewed_character_voice_recovers_only_exact_profile_and_live_lease(self):
        cache = section("ElysiumScreenUnderstanding.java", "private record CharacterVoiceKey(", "private JSONObject characterKnowledge,characterRepresentation;")
        self.assertIn("value.namespace(),value.identity(),value.revision(),value.representation(),value.form()", cache)
        self.assertIn("selected.characterScope()==null||!selected.current()", cache)
        self.assertIn("selected.copyForCharacterRecovery()", cache)
        self.assertIn("ProjectSourceText.availableHeap()/16", cache)
        self.assertIn("!current()||displayed==null||!displayed.current().getAsBoolean()", cache)
        self.assertIn("characterVoices.get(CharacterVoiceKey.of(displayed))", cache)
        self.assertIn("selected.forCharacter(displayed)", cache)
        self.assertIn("old.close()", cache)
        self.assertIn("characterVoices.clear()", cache)
        source = section("ElysiumVoiceCandidate.java", "ElysiumVoiceCandidate copyForCharacterRecovery()", "ElysiumFloatingCharacter.ReviewedPresentation characterScope()")
        self.assertIn("characterScope==null", source)
        self.assertIn("snapshot()", source)
        self.assertIn("new ElysiumVoiceCandidate(exact.profile(),exact.calibration(),exact.articulation())", source)
        closed = section("ElysiumScreenUnderstanding.java", "@Override public synchronized void close()", "private void check(BooleanSupplier cancelled)")
        self.assertIn("clearCharacterVoices()", closed)

    def test_character_switch_retires_output_without_forgetting_accepted_input_or_starting_mic(self):
        binding = section("ElysiumVisualVoiceSession.java", "void bindCurrentCharacter(", "private void monitor()")
        self.assertIn("lease.recoverCharacterVoice(displayed)", binding)
        self.assertIn("if(active())stopInternal(false)", binding)
        self.assertIn("old!=null&&!old.current()", binding)
        self.assertIn("bindCurrentCharacter(displayed)", binding)
        self.assertNotIn("begin()", binding)
        self.assertNotIn("start()", binding)
        explicit = section("ElysiumVisualVoiceSession.java", "void selectSynthesisCandidate(", "private final Runnable monitor=")
        self.assertIn("lease.rememberCharacterVoice(selected)", explicit)
        self.assertIn("lease.forgetCharacterVoice(currentCharacter)", explicit)
        self.assertIn("lease.rememberCharacterVoice(composed)", explicit)
        monitor = section("ElysiumVisualVoiceSession.java", "private void monitor()", "private void cancelPending()")
        self.assertIn("voice.characterScope()!=null&&!voice.current()", monitor)
        self.assertIn("NativeVoiceMicrophone.available(app)", monitor)
        self.assertIn("onCharacterPresentationChanged(null)", monitor)


if __name__ == "__main__":
    unittest.main()
