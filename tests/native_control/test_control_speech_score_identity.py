#!/usr/bin/env python3
"""Synthetic metadata-only checks for the held-out scorer's provenance gate."""
import copy
import importlib.util
from pathlib import Path
import unittest

ROOT = Path(__file__).resolve().parents[2]
SPEC = importlib.util.spec_from_file_location("control_speech_score_identity", ROOT / "scripts/score_control_speech_jni.py")
SCORE = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(SCORE)


def identities():
    native = {
        "controlSourceRevision": "1" * 40,
        "controlSourceTree": "2" * 40,
        "controlSharedTree": "3" * 40,
        "sourceDirtyAtBuild": "false",
        "explicitSourceIdentityPin": True,
        "controlNativeInputs": {"schema": "asterion.control.native-inputs/1", "sha256": "4" * 64, "files": 17},
    }
    java = {"synthetic-only.java": "5" * 64}
    freeze = {"nativeSourceRevision": native["controlSourceRevision"], "nativeBuildIdentity": copy.deepcopy(native),
              "javaSourceRevision": "6" * 40, "javaAndHarnessSha256": java}
    observation = {"nativeBuild": native,
                   "sourceIdentity": {"commit": "6" * 40, "trackedWorkingTreeDirty": False, "javaAndHarnessSha256": java},
                   "ok": True, "fittingPerformed": False, "referenceTextAccepted": False, "humanRecognitionQualified": False}
    return observation, freeze


class FrozenIdentityTests(unittest.TestCase):
    def test_exact_metadata_is_accepted_without_audio_or_reference_inputs(self):
        observation, freeze = identities()
        SCORE.verify_execution_identity(observation, freeze)

    def test_stale_revision_remains_a_hard_failure(self):
        observation, freeze = identities()
        observation["nativeBuild"]["controlSourceRevision"] = "7" * 40
        with self.assertRaisesRegex(ValueError, "different source revision"):
            SCORE.verify_execution_identity(observation, freeze)

    def test_same_revision_cannot_hide_different_tree_or_input_bytes(self):
        for field in ("controlSourceTree", "controlSharedTree", "controlNativeInputs"):
            with self.subTest(field=field):
                observation, freeze = identities()
                observation["nativeBuild"][field] = {} if field == "controlNativeInputs" else "7" * 40
                with self.assertRaisesRegex(ValueError, "differs from frozen identity"):
                    SCORE.verify_execution_identity(observation, freeze)

    def test_dirty_source_or_unverified_old_freeze_cannot_be_scored(self):
        observation, freeze = identities()
        observation["nativeBuild"]["sourceDirtyAtBuild"] = "true"
        with self.assertRaisesRegex(ValueError, "clean native source"):
            SCORE.verify_execution_identity(observation, freeze)
        observation, freeze = identities()
        del freeze["nativeBuildIdentity"]
        with self.assertRaisesRegex(ValueError, "no-audio-verified"):
            SCORE.verify_execution_identity(observation, freeze)
        observation, freeze = identities()
        observation["nativeBuild"]["explicitSourceIdentityPin"] = False
        with self.assertRaisesRegex(ValueError, "explicit source identity pins"):
            SCORE.verify_execution_identity(observation, freeze)

    def test_java_harness_changes_cannot_hide_behind_native_identity(self):
        for field, value in (("commit", "7" * 40), ("trackedWorkingTreeDirty", True), ("javaAndHarnessSha256", {})):
            with self.subTest(field=field):
                observation, freeze = identities()
                observation["sourceIdentity"][field] = value
                with self.assertRaisesRegex(ValueError, "Java/JNI harness differs"):
                    SCORE.verify_execution_identity(observation, freeze)

    def test_protocol_reference_and_recognition_fences_remain_mandatory(self):
        for field in ("ok", "fittingPerformed", "referenceTextAccepted", "humanRecognitionQualified"):
            with self.subTest(field=field):
                observation, freeze = identities()
                observation[field] = not observation[field]
                with self.assertRaisesRegex(ValueError, "qualification fence"):
                    SCORE.verify_execution_identity(observation, freeze)


if __name__ == "__main__":
    unittest.main()
