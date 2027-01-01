"""Phone-head source contract. A server-side status is not a phone model."""
from pathlib import Path
import json, re, unittest

ROOT=Path(__file__).resolve().parents[1]
MAIN=(ROOT/"android/app/src/main/java/com/asterion/control/MainActivity.java").read_text("utf8")
LOCAL=(ROOT/"android/app/src/main/java/com/asterion/control/OnDeviceLlm.java").read_text("utf8")
NATIVE=(ROOT/"android/app/src/main/cpp/on_device_llm.cpp").read_text("utf8")
CMAKE=(ROOT/"android/app/src/main/cpp/CMakeLists.txt").read_text("utf8")
GRADLE=(ROOT/"android/app/build.gradle").read_text("utf8")

JAVA=ROOT/"android/app/src/main/java/com/asterion/control"
WORKSPACE=(JAVA/"AssistantActivity.java").read_text("utf8")
SESSION=(JAVA/"AssistantSession.java").read_text("utf8")
JOBS=(JAVA/"OnDeviceAiJobs.java").read_text("utf8")
GATE=(JAVA/"InferenceGate.java").read_text("utf8")
PROFILE=json.loads((ROOT/"android/app/src/main/assets/models/control-model.json").read_text("utf8"))

class PhoneHeadTests(unittest.TestCase):
    def test_model_runs_only_in_phone(self):
        self.assertIn('new Intent(this,AssistantActivity.class)',MAIN)
        self.assertIn('session.sendDraft(this,owner,exactDraft)',WORKSPACE)
        self.assertIn('runtime.converseTransient(computation,previousContext,request::isCancelled,liveReceipts)',SESSION)
        self.assertNotIn('OnDeviceLlm.generate(app,project,messages,',SESSION)
        # Keep the previous local model integrity checks as historical
        # source checks, not as requirements for the native release.
        self.assertIn("LIBRARY_LOADED=false",LOCAL)
        self.assertIn('throw new IllegalStateException("legacy_external_model_disabled")',LOCAL)
        self.assertNotIn('System.loadLibrary("asterion_llm")',LOCAL)
        self.assertNotIn('OnDeviceLlm.generate',JOBS)
        self.assertIn('answerTextJob(request,()->job.cancelled)',JOBS)
        self.assertIn('byte[] output=nativeGenerate(systemText.getBytes(StandardCharsets.UTF_8),roles,content,',LOCAL)
        self.assertIn('outputBudget,contextBudget,stream,references.toArray(new byte[0][]))',LOCAL)
        self.assertGreater(PROFILE["max_new_tokens"],192)
        self.assertIn("llama_model_load_from_file",NATIVE)
        self.assertIn("llama_process",NATIVE)
        self.assertIn("LLAMA_SOURCE_DIR",CMAKE)
        self.assertIn('stageArtifact(context,folder,profile.file,profile.bytes,profile.sha256,request,!profile.externalModelPack)',LOCAL)
        self.assertIn('received!=length||!sha.equals(hex(digest.digest()))',LOCAL)
        self.assertEqual(PROFILE["bytes"],484220288)
        self.assertEqual(PROFILE["sha256"],"373db06783953f0981572d008f183eb2167b93304f5adbf7c4ce6ed6a91ee437")
        self.assertIn('"external_server_required",false',LOCAL)
        self.assertIn('"paid_cloud_api_required",false',LOCAL)
        self.assertNotIn('http://',LOCAL)
        self.assertNotIn('https://',LOCAL)
        self.assertIn("androidResources { noCompress += ['gguf'] }",GRADLE)
    def test_native_diagnostics_do_not_require_windows(self):
        block=MAIN.split("private void showCrossAppDiagnostics()",1)[1].split(
           "private void showPermissionDetails()",1)[0]
        self.assertIn("AppBridge.list(this)",block)
        self.assertIn("AppCatalog.launchable(this)",block)
        self.assertIn("showAppIntegrationActions(pkg,label,available,authorized)",block)
        self.assertNotIn('prefs.getString("url"',block)
        self.assertNotIn('prefs.getString("token"',block)
        self.assertIn('showRemoteSection("diagnostics")',block)
    def test_historical_0941_model_builder_checks_exact_payloads(self):
        code=int(re.search(r"versionCode (\d+)",GRADLE).group(1))
        version=re.search(r"versionName '([0-9.]+)'",GRADLE).group(1)
        self.assertGreaterEqual(code,938)
        import hashlib, os, tempfile, zipfile
        from unittest.mock import patch
        with tempfile.TemporaryDirectory() as folder, patch.dict(os.environ,LOCALAPPDATA=folder):
            from scripts import build_owner_corrective_0941 as builder
            build=Path(builder.__file__).read_text("utf8")
            self.assertIn(f"versionCode='{code}'",build)
            self.assertIn(f"versionName='{version}'",build)
            self.assertEqual(builder.MODEL,"assets/models/"+PROFILE["file"])
            self.assertEqual(builder.MODEL_SHA,PROFILE["sha256"])
            self.assertIn("verify_packaged_runtime(apk,profile,native_sha,endpoint_sha)",build)
            # Exercise the actual streaming gate without a signing key or device.
            parts={builder.MODEL:b"GGUF fixture",builder.ENDPOINT:b"endpoint fixture",
                   "lib/arm64-v8a/libasterion_llm.so":b"native fixture"}
            digest=lambda value:hashlib.sha256(value).hexdigest()
            native=digest(parts["lib/arm64-v8a/libasterion_llm.so"])
            endpoint=digest(parts[builder.ENDPOINT])
            model=digest(parts[builder.MODEL]);apk=Path(folder)/"test.apk"
            profile={**PROFILE,"bytes":len(parts[builder.MODEL]),"sha256":model}
            def write(entries):
                with zipfile.ZipFile(apk,"w") as archive:
                    for name,data in entries.items():archive.writestr(name,data)
            with patch.object(builder,"MODEL_SHA",model):
                write(parts);builder.verify_packaged_runtime(apk,profile,native,endpoint)
                for name in parts:
                    write({k:v for k,v in parts.items() if k!=name})
                    with self.assertRaises(RuntimeError):builder.verify_packaged_runtime(apk,profile,native,endpoint)
                    write({**parts,name:b"x"*len(parts[name])})
                    with self.assertRaises(RuntimeError):builder.verify_packaged_runtime(apk,profile,native,endpoint)
                write(parts)
                with self.assertRaises(RuntimeError):builder.verify_packaged_runtime(apk,{**profile,"bytes":1},native,endpoint)
    def test_real_vpn_measurement(self):
        net=(ROOT/"android/app/src/main/java/com/asterion/control/ControlVpnVerification.java").read_text("utf8")
        self.assertIn("https://api.ipify.org?format=json",net)
        self.assertIn("https://speed.cloudflare.com/__down?bytes=",net)
        self.assertIn("ControlPrivateVpn.status(context)",net)
        self.assertIn('"ip_replacement_verified",different',net)
        self.assertIn('"short_sample_within_25_percent_loss"',net)
        self.assertIn('"sustained_25_percent_loss_verified",false',net)
        self.assertIn('"provider_country_verified",false',net)
        self.assertIn("test_scope",net)
        self.assertIn("private void showVpnVerification()",MAIN)
        self.assertIn("ControlVpnVerification.measure(",MAIN)
        self.assertIn("25% loss sample threshold",MAIN)
        self.assertIn("short_sample_within_25_percent_loss",MAIN)
        self.assertIn("External DNS leakage, leak-free IPv6 routing, provider trust, exit country, IP rotation and sustained throughput are NOT certified.",MAIN)
        self.assertNotIn("ControlVpnVerification.measure(",(ROOT/
            "android/app/src/main/java/com/asterion/control/ControlPrivateVpn.java"
            ).read_text("utf8"))

    def test_vpn_defaults_are_owner_consent_only_with_no_profile_picker(self):
        self.assertNotIn("VPN_IMPORT_REQUEST",MAIN)
        self.assertNotIn("showVpnImportType",MAIN)
        self.assertIn("ControlPrivateVpn.prepareRegionalDefault(this,",MAIN)
        self.assertIn("ControlPrivateVpn.consentIntent(this)",MAIN)
        self.assertIn("startActivityForResult(permission,VPN_REQUEST)",MAIN)

    def test_phone_ai_can_cancel_expensive_decode(self):
        self.assertIn("session.cancel()",WORKSPACE)
        self.assertIn('session.conversation.running()||session.importingModel()',WORKSPACE)
        self.assertIn('session.importingModel()?"Stop import":stopping?"Stop response":"Send message"',WORKSPACE)
        self.assertIn("nativeRequests.cancel(activeRequest)",SESSION)
        self.assertIn("runtime.cancelInvocation(activeNativeInvocation)",SESSION)
        runtime=(JAVA/"ControlCognitionRuntime.java").read_text("utf8")
        self.assertIn('"foundation.cancel"',runtime)
        self.assertIn("nativeCancel()",LOCAL)
        self.assertIn("nativeResetCancel()",LOCAL)
        self.assertIn("on_device_inference_already_running",GATE)
        self.assertIn("GATE.begin(request)",LOCAL)
        self.assertIn("GATE.end(request)",LOCAL)
        self.assertIn("Java_com_asterion_control_OnDeviceLlm_nativeCancel",NATIVE)
        self.assertIn("cancel_generation.load",NATIVE)
        self.assertIn("cp.abort_callback=",NATIVE)

    def test_new_native_ui_choices_visible(self):
        app=MAIN.split("private void showAppIntegrationActions(",1)[1].split(
            "private void showPartnerEvidence(",1)[0]
        part=app.split(".setItems(actions,",1)[0].split(
            "new AlertDialog.Builder(this)")[-1]
        self.assertNotIn(".setMessage(",part)
        permissions=MAIN.split("private void showPermissionsHub()",1)[1].split(
            "private void openPermissionStep(",1)[0]
        chooser=permissions.split(".setItems(rows,",1)[0].split(
            "new AlertDialog.Builder(this)")[-1]
        self.assertNotIn(".setMessage(",chooser)

if __name__ == "__main__":
    unittest.main()
