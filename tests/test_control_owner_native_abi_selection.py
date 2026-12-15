"""Owner ABI plan and stage pin only; no Gradle/SDK execution or signers."""
from contextlib import redirect_stderr, redirect_stdout
import io
import json
from pathlib import Path
import sys
import unittest
from unittest.mock import patch

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "scripts"))
import control_ai_release_pack as release_pack
import control_native_delivery as delivery
import control_owner_native_abi_plan as selection

DIGEST = "b" * 64
STAGE = Path("inert-runtime-stage")
SCHEMA = "asterion.control.owner-native-abi-plan/1"


def stage_receipt(abis=("arm64-v8a",), **changes):
    return {"ok": True, "compiledArtifactVerified": True, "qualificationFixtures": False,
            "deliverySha256": DIGEST, "abis": list(abis), **changes}


class OwnerNativeAbiSelectionTest(unittest.TestCase):
    def invoke(self, *args):
        out = io.StringIO()
        with redirect_stdout(out):
            selection.main(args)
        return json.loads(out.getvalue())

    def test_owner_abi_cli_selects_only_existing_verified_stage(self):
        for abis in (("arm64-v8a",), ("x86_64",), ("arm64-v8a", "x86_64")):
            with self.subTest(abis=abis), patch.object(
                    delivery, "verify_stage", return_value=stage_receipt(abis)) as verify:
                plan = self.invoke("plan", str(STAGE))
                verify.assert_called_once_with(STAGE, None, owner=True)
                self.assertEqual(plan, {"schema": SCHEMA, "abiFilters": list(abis), "deliverySha256": DIGEST})

    def test_owner_abi_cli_rejects_nonowner_or_invalid_verified_stage(self):
        with patch.object(delivery, "verify_stage") as verify, redirect_stderr(io.StringIO()):
            with self.assertRaises(SystemExit):
                self.invoke("verify-stage", str(STAGE))
            verify.assert_not_called()
        for bad in ({"qualificationFixtures": True}, {"compiledArtifactVerified": False},
                    {"abis": []}, {"abis": ["arm64-v8a", "arm64-v8a"]}, {"abis": ["armeabi-v7a"]},
                    {"deliverySha256": "bad"}):
            with self.subTest(bad=bad), patch.object(
                    delivery, "verify_stage", return_value=dict(stage_receipt(), **bad)):
                with self.assertRaisesRegex(ValueError, "owner native ABI plan"):
                    self.invoke("plan", str(STAGE))

    def test_prepackage_stage_cannot_drift_from_the_abi_plan(self):
        with patch.object(delivery, "verify_stage", return_value=stage_receipt()) as verify:
            result = self.invoke("verify-stage", str(STAGE), "--expect-delivery-sha256", DIGEST)
            self.assertEqual(result["deliverySha256"], DIGEST)
            verify.assert_called_once_with(STAGE, None, owner=True)
        with patch.object(delivery, "verify_stage", return_value=stage_receipt(deliverySha256="a"*64)):
            with self.assertRaisesRegex(ValueError, "stage changed"):
                self.invoke("verify-stage", str(STAGE), "--expect-delivery-sha256", DIGEST)

    def native_apk_args(self):
        return ("verify-apk", "inert.zip", str(STAGE), "--expect-delivery-sha256", DIGEST,
                "--apksigner", "unused", "--aapt", "never-executed-aapt", "--version-code", "999",
                "--version-name", "1.0.0", "--min-sdk", "29", "--target-sdk", "35")

    def test_final_package_refuses_a_changed_stage_before_signer_tools(self):
        with (patch.object(delivery, "sha", return_value="a"*64),
              patch.object(delivery, "verify_apk") as apk_verify,
              patch.object(release_pack, "_verify_owner_apk_identity") as signer):
            with self.assertRaisesRegex(ValueError, "stage changed"):
                self.invoke(*self.native_apk_args())
            apk_verify.assert_not_called()
            signer.assert_not_called()

    def test_final_package_checks_the_report_digest_again_after_the_existing_verifier(self):
        for observed in (DIGEST, "a"*64):
            report = {"deliverySha256": observed, "apkSha256": DIGEST, "apkMinSdkVersion": 29}
            with (self.subTest(observed=observed), patch.object(delivery, "sha", return_value=DIGEST),
                  patch.object(delivery, "verify_apk", return_value=report) as verify,
                  patch.object(release_pack, "_tool_output", return_value="targetSdkVersion:'35'\n") as badging):
                if observed == DIGEST:
                    self.assertEqual(self.invoke(*self.native_apk_args()), dict(report, apkTargetSdkVersion=35))
                    badging.assert_called_once_with("never-executed-aapt", "dump", "badging", Path("inert.zip"))
                else:
                    with self.assertRaisesRegex(ValueError, "stage changed"):
                        self.invoke(*self.native_apk_args())
                    badging.assert_not_called()
                verify.assert_called_once()

    def test_owner_receipt_refuses_a_stale_packaged_target_sdk(self):
        observations = {"deliverySha256": DIGEST, "apkSha256": DIGEST, "apkVerified": True, "apkMinSdkVersion": 29}
        fixtures = (("targetSdkVersion:'34'\n", "targetSdkVersion.*34.*35"),
                    ("targetSdkVersion:'36'\n", "targetSdkVersion.*36.*35"),
                    ("sdkVersion:'29'\n", "one numeric targetSdkVersion"),
                    ("targetSdkVersion:'AndroidPreview'\n", "one numeric targetSdkVersion"),
                    ("targetSdkVersion:'35'\ntargetSdkVersion:'35'\n", "one numeric targetSdkVersion"))
        for text, reason in fixtures:
            with (self.subTest(text=text), patch.object(delivery, "sha", return_value=DIGEST),
                  patch.object(delivery, "verify_apk", return_value=observations),
                  patch.object(release_pack, "_tool_output", return_value=text)):
                with self.assertRaisesRegex(ValueError, reason):
                    self.invoke(*self.native_apk_args())

    def test_owner_receipt_cannot_be_copied_to_changed_apk_bytes(self):
        observations = {"deliverySha256": DIGEST, "apkSha256": DIGEST, "apkVerified": True, "apkMinSdkVersion": 29}
        with (patch.object(delivery, "sha", side_effect=[DIGEST, "a"*64]),
              patch.object(delivery, "verify_apk", return_value=observations),
              patch.object(release_pack, "_tool_output", return_value="targetSdkVersion:'35'\n")):
            with self.assertRaisesRegex(ValueError, "APK changed.*targetSdkVersion"):
                self.invoke(*self.native_apk_args())

    def test_owner_gradle_has_no_legacy_model_delivery_path(self):
        app = (ROOT / "android/app/build.gradle").read_text(encoding="utf-8")
        settings, tasks = app.split("// Owner release packaging requires the owned native runtime.", 1) if "// Owner release packaging requires the owned native runtime." in app else (app, app)
        self.assertIn("if (System.getenv('ASTERION_CONTROL_AI_DELIVERY_ROOT'))", settings)
        self.assertIn("Legacy model delivery is disabled on the native Control branch", settings)
        self.assertNotIn("new File(aiDelivery", app)
        release = tasks.split("if (nativeDelivery != null) {\n  def verifyNativeSourceDelivery", 1)[0]
        self.assertNotIn("control_ai_release_pack.py", app)
        self.assertNotIn("'--purpose', 'production'", release)
        self.assertNotIn("native or legacy", release)
        self.assertIn("if (nativeDelivery == null || ownerVersionCode == null", release)

    def test_native_release_rejects_assigned_codes_before_computing_an_abi_plan(self):
        import control_owner_maintenance as maintenance

        app = (ROOT / "android/app/build.gradle").read_text(encoding="utf-8")
        before_plan = app.split("def nativeOwnerAbiPlan", 1)[0]
        self.assertIn("if (nativeDelivery != null && ownerVersionCode != null && "
                      f"ownerVersionCode.toInteger() <= {maintenance.TARGET_CODE})", before_plan)
        self.assertIn(f"output.versionCode.set({maintenance.TARGET_CODE})", app)

    def test_gradle_wiring_filters_only_the_explicit_native_owner_release(self):
        app = (ROOT / "android/app/build.gradle").read_text(encoding="utf-8")
        config, project = app.split("\nandroid {\n", 1)
        release, after_release = project.split("\n    release {\n", 1)[1].split("\n    }\n    if (maintenance", 1)
        self.assertIn("if (nativeDelivery != null && ownerVersionCode != null && ownerApkSigner && ownerAapt", config)
        self.assertIn("ownerNativeAbiTool.absolutePath, 'plan', nativeDelivery.absolutePath", config)
        self.assertIn("if (nativeOwnerAbiPlan != null)", release)
        self.assertIn("abiFilters.addAll(nativeOwnerAbiPlan.abiFilters)", release)
        self.assertEqual(app.count("abiFilters.addAll"), 1)
        self.assertIn("ownerNativeAbiTool.absolutePath, 'verify-stage', nativeDelivery.absolutePath] + ownerNativeStagePin",
                      after_release)
        self.assertIn("ownerNativeAbiTool.absolutePath, 'verify-apk', apkPath, nativeDelivery.absolutePath] +",
                      after_release)
        self.assertIn("def targetSdk = project.android.defaultConfig.targetSdk", after_release)
        self.assertIn("def minSdk = project.android.defaultConfig.minSdk", after_release)
        self.assertIn("common + ownerNativeStagePin + ['--min-sdk', minSdk.toString(), '--target-sdk', targetSdk.toString()]",
                      after_release)
        source_tasks = after_release.split("def verifyNativeSourceDelivery", 1)[1].split("if (maintenance", 1)[0]
        self.assertIn("'verify-stage', nativeDelivery.absolutePath", source_tasks)
        self.assertNotIn("'--owner'", source_tasks)
        self.assertNotIn("ownerNativeStagePin", source_tasks)


if __name__ == "__main__":
    unittest.main()
