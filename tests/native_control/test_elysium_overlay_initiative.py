"""Source routing guards for native-selected private overlay initiative."""
from pathlib import Path
import unittest

SRC = Path(__file__).resolve().parents[2] / "android/app/src/main/java/com/asterion/control"
SERVICE = (SRC / "ElysiumOverlayService.java").read_text(encoding="utf-8")
FLOATING = (SRC / "ElysiumFloatingView.java").read_text(encoding="utf-8")


def section(start, end):
    begin = SERVICE.index(start)
    return SERVICE[begin:SERVICE.index(end, begin)]


class InitiativeOverlayTests(unittest.TestCase):
    def test_existing_native_deliberation_drives_silent_overlay_cue(self):
        read = section("private PresenceRead readPresence(", "private void reviewInitiative()")
        self.assertIn("runtime.snapshot()", read)
        self.assertIn("readerInitiative.current(snapshot)", read)
        self.assertIn("ElysiumInitiative.selectAdaptive(snapshot,reviewed,false,runtime::selectPresenceInitiative)", read)
        self.assertIn("now>=nextInitiativeScan", read)
        self.assertIn("setInitiativeCue(initiativeEligible()?captured.initiative():null)", SERVICE)
        self.assertIn("avatar.setInitiativeAvailable(proposal!=null)", SERVICE)
        self.assertIn("A suggestion is available to review.", FLOATING)
        self.assertNotIn("Proposal", FLOATING)
        self.assertIn("avatar.initiativeHit(event.getX(),event.getY())", SERVICE)
        self.assertIn("Review Elysium's suggestion", SERVICE)

    def test_private_result_requires_owner_review_and_exact_source_validation(self):
        review = section("private void reviewInitiative()", "private void settleInitiative(")
        self.assertIn("selected.current(snapshot)", review)
        self.assertIn("!selected.digest().equals(reviewedInitiatives().opt(selected.id()))", review)
        self.assertIn("review!=initiativeReviewEpoch", review)
        self.assertIn("getJSONObject(selected.index()).getJSONObject(\"result\")", review)
        self.assertIn("FLAG_SECURE", review)
        self.assertIn('setNeutralButton("Later",null)', review)
        self.assertNotIn("runtime.recordInitiativeFeedback", review)
        settle = section("private void settleInitiative(", "private void refresh()")
        self.assertIn("selected.rebind(snapshot)", settle)
        self.assertIn("runtime.recordInitiativeFeedback(exact,false)", settle)
        self.assertIn("ElysiumInitiativeHandoff.open(selected",settle)
        self.assertIn("putExtra(ElysiumInitiativeHandoff.EXTRA,handoff.id)",settle)
        self.assertNotIn("openWorkspace()",settle)
        self.assertIn("exact.reviewed(reviewedInitiatives())", settle)

    def test_quiet_dnd_or_revocation_retires_cue_and_review(self):
        eligible = section("private boolean initiativeEligible()", "private JSONObject reviewedInitiatives()")
        self.assertIn("!translationVisible()||passive", eligible)
        self.assertIn('settings.getBoolean("quiet",false)', eligible)
        self.assertIn("screenTranslationDialog!=null", eligible)
        self.assertIn("INTERRUPTION_FILTER_ALL", eligible)
        self.assertIn("!power.isPowerSaveMode()", eligible)
        cue = section("private void setInitiativeCue(", "private record PresenceRead(")
        self.assertIn("old.dismiss()", cue)
        self.assertIn("initiativeReviewEpoch++", cue)
        self.assertIn("setInitiativeCue(null)", cue)
        display = section("private boolean setScreenAvailable(", "@Override public void onCreate()")
        self.assertIn("clearInitiative()", display)
        cold = section("@Override public int onStartCommand(", "private boolean applyPassive(")
        self.assertNotIn("reviewInitiative()", cold)


if __name__ == "__main__":
    unittest.main()
