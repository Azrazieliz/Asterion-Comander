"""Offline verifier fixtures only. No package is signed, executed, or installed."""
import hashlib
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

import check_control_owner_upgrade as check
from control_ai_release_pack import _OWNER_CERT

OTHER_CERT = "f" * 64


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


class OwnerUpgradePreflightTest(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.candidate = Path(temp.name) / "candidate.fixture"
        self.incumbent = Path(temp.name) / "incumbent.fixture"
        self.candidate.write_bytes(b"synthetic candidate fixture; not an APK")
        self.incumbent.write_bytes(b"synthetic offline donor fixture; not an APK")
        self.pins = (digest(self.candidate), digest(self.incumbent))
        self.versions = {self.candidate: (953, "0.9.53"), self.incumbent: (932, "0.9.32")}
        self.cert = {self.candidate: _OWNER_CERT, self.incumbent: _OWNER_CERT}
        self.overrides = {}
        self.actions = []
        self.after_read = None

    def fake_tools(self, tool, verb, action, *rest):
        path = Path(rest[0])
        which = tool, verb, action, path
        self.actions.append(which)
        code, name = self.versions[path]
        if tool == "signer":
            assert (verb, action) == ("verify", "--print-certs")
            value = "Signer #1 certificate SHA-256 digest: " + self.cert[path] + "\n"
        elif action == "badging":
            value = f"package: name='com.asterion.control' versionCode='{code}' versionName='{name}'\n"
        elif action == "xmltree":
            value = f"E: manifest\n  A: android:versionCode(0x0101021b)={code}\n  E: application\n"
        else:
            raise AssertionError(which)
        if self.after_read:
            self.after_read(which)
        return self.overrides.get(which, value)

    def verify(self):
        with patch.object(check, "_tool_output", side_effect=self.fake_tools):
            return check.verify_upgrade(self.candidate, self.pins[0], self.incumbent, self.pins[1],
                                        "signer", "aapt2")

    def test_signed_metadata_strictly_increases_from_an_older_offline_donor(self):
        receipt = self.verify()
        self.assertEqual(receipt["candidate"]["versionCode"], 953)
        self.assertEqual(receipt["incumbentArtifact"]["versionCode"], 932)
        self.assertEqual(receipt["candidate"]["sha256"], self.pins[0])
        self.assertEqual(receipt["incumbentArtifact"]["sha256"], self.pins[1])
        self.assertEqual(receipt["commonSignerSha256"], _OWNER_CERT)
        self.assertTrue(receipt["offlineComparisonPassed"])
        for flag in ("installedIncumbentVerified", "candidateReleaseQualified", "installAuthorized"):
            self.assertFalse(receipt[flag])
        self.assertEqual(len(self.actions), 6)

    def test_compiled_legacy_hex_code_and_explicit_zero_major_are_exact(self):
        self.overrides["aapt2", "dump", "xmltree", self.candidate] = (
            "N: android=http://schemas.android.com/apk/res/android\n"
            "  E: manifest (line=2)\n"
            "    A: android:versionCode(0x0101021b)=(type 0x10)0x3b9\n"
            "    A: android:versionCodeMajor(0x01010576)=(type 0x10)0x0\n"
            "    E: application\n")
        self.assertEqual(self.verify()["candidate"]["versionCode"], 953)
        self.overrides["aapt2", "dump", "xmltree", self.candidate] = (
            "E: manifest\n  A: android:versionCode(0x0101021b)=953\n"
            "  A: android:versionCodeMajor(something_unknown)=1\n")
        with self.assertRaisesRegex(ValueError, "Unknown compiled versionCode"):
            self.verify()

    def test_equal_or_newer_incumbent_blocks_upgrade(self):
        for code in (953, 954, 987654321):
            with self.subTest(code=code):
                self.versions[self.incumbent] = (code, "0.9.40")
                with self.assertRaisesRegex(ValueError, "strictly exceed"):
                    self.verify()

    def test_mismatch_or_unapproved_common_signer_is_not_continuity(self):
        self.cert[self.incumbent] = OTHER_CERT
        with self.assertRaisesRegex(ValueError, "original signing certificate"):
            self.verify()
        self.cert[self.candidate] = OTHER_CERT
        with self.assertRaisesRegex(ValueError, "original signing certificate"):
            self.verify()
        self.cert = {self.candidate: _OWNER_CERT, self.incumbent: _OWNER_CERT}
        self.overrides["signer", "verify", "--print-certs", self.incumbent] = (
            f"Signer #1 certificate SHA-256 digest: {_OWNER_CERT}\n"
            f"Signer #2 certificate SHA-256 digest: {OTHER_CERT}\n")
        with self.assertRaisesRegex(ValueError, "original signing certificate"):
            self.verify()

    def test_preexisting_substitution_refused_before_tools_for_either_artifact(self):
        for path in (self.candidate, self.incumbent):
            with self.subTest(path=path.name):
                original = path.read_bytes()
                path.write_bytes(b"x" * len(original))
                try:
                    with self.assertRaisesRegex(ValueError, "pinned SHA-256"):
                        self.verify()
                    self.assertFalse(self.actions)
                finally:
                    path.write_bytes(original)

    def test_substitution_while_inspecting_either_artifact_is_refused(self):
        for p in (self.candidate, self.incumbent):
            with self.subTest(which=p.name):
                old = p.read_bytes()
                def change(which):
                    if which == ("aapt2", "dump", "xmltree", p):
                        p.write_bytes(b"y" * len(old))
                self.after_read = change
                try:
                    with self.assertRaisesRegex(ValueError, "changed during"):
                        self.verify()
                finally:
                    p.write_bytes(old)

    def test_not_fooled_by_release_name_or_mismatched_compiled_code(self):
        self.overrides["aapt2", "dump", "xmltree", self.candidate] = (
            "E: manifest\n  A: android:versionCode(0x0101021b)=(type 0x10)0x3b8\n  E: application\n")
        with self.assertRaisesRegex(ValueError, "compiled versionCode"):
            self.verify()
        self.overrides.clear()
        self.versions[self.candidate] = (943, "100.999.999")
        with self.assertRaisesRegex(ValueError, "native release versionCode"):
            self.verify()

    def test_unrepresentable_version_major_or_split_does_not_pass(self):
        self.overrides["aapt2", "dump", "xmltree", self.incumbent] = (
            "E: manifest\n  A: android:versionCode(0x0101021b)=932\n"
            "  A: android:versionCodeMajor(0x01010576)=(type 0x10)0x1\n  E: application\n")
        with self.assertRaisesRegex(ValueError, "versionCodeMajor"):
            self.verify()
        self.overrides.clear()
        self.overrides["aapt2", "dump", "badging", self.candidate] = (
            "package: name='com.asterion.control' versionCode='953' versionName='0.9.53' split='config.arm64_v8a'\n")
        with self.assertRaisesRegex(ValueError, "nonsplit Control"):
            self.verify()


if __name__ == "__main__":
    unittest.main()
