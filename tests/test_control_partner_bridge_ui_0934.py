"""Regression: partner UI actions are real, owner-gated, and never fake engine health.

The generic Accessibility control fallback must remain usable without a bridge.
"""
from pathlib import Path
import unittest
ROOT=Path(__file__).resolve().parents[1]
MAIN=ROOT/"android/app/src/main/java/com/asterion/control/MainActivity.java"
BRIDGE=ROOT/"android/app/src/main/java/com/asterion/control/AppBridge.java"

class PartnerOwnerUiTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.main=MAIN.read_text("utf8")
        cls.bridge=BRIDGE.read_text("utf8")

    def test_owner_can_get_actual_bridge_evidence(self):
        s=self.main
        self.assertIn('private void showPartnerEvidence(',s)
        self.assertIn('AppBridge.invoke(this,request)',s)
        self.assertIn('"diagnostics.summary"',s)
        self.assertIn('"models.status"',s)
        self.assertIn('process_pss_kb',s)
        self.assertIn('android_historical_exits',s)
        self.assertIn('installed_gguf_count',s)
        self.assertIn('stored_queue_counts_verified',s)
        self.assertIn('stored_work_counts_verified',s)
        self.assertIn('The actual worker count is not verified',s)
        self.assertIn('Control has not loaded or',s)
        self.assertIn('No result is fabricated',s)

    def test_bridge_requires_local_owner_approval_and_signer_pinning(self):
        s=self.bridge
        self.assertIn('MainActivity.foregroundActivity()==null',s)
        self.assertIn('"approved:"+pkg',s)
        self.assertIn('signer(ctx,pkg)',s)
        self.assertIn('request_id_collision',s)
        self.assertIn('outcome_unknown',s)
        self.assertIn('AppBridge.invoke', self.main)

    def test_plain_ui_control_does_not_require_native_provider(self):
        s=self.main
        self.assertIn('generic Accessibility control',s)
        self.assertIn('No Asterion native bridge provided by this installed version',s)
        self.assertIn('The shortcut already works ',s)
        self.assertIn('AppCatalog.requestLaunch(this,pkg)',s)
        self.assertIn('this::showAppBridgeApprovals',s)

    def test_location_default_never_enrolls_a_provider_and_retains_android_consent(self):
        s=self.main
        snippet=s.split('private void beginDefaultRegionalExit()',1)[1].split(
            'private void clearPendingExitCheck()',1)[0]
        self.assertIn('ipify and Cloudflare before and after connecting',s)
        preflight=snippet.split("private void prepareManagedRegionalExit",1)[0]
        self.assertNotIn('.setPositiveButton(',preflight)
        self.assertIn('confirmImportedProviderWithoutBaseline(imported);return;',preflight)
        fallback=snippet.split("private void confirmImportedProviderWithoutBaseline",1)[1].split(
            "private void continueDefaultRegionalExit",1)[0]
        self.assertIn('cannot prove a country change or IP replacement',fallback)
        self.assertIn('.setNegativeButton("Cancel"',fallback)
        self.assertLess(fallback.index('.setPositiveButton("Connect"'),fallback.index("requestVpnConsentAndConnect();"))
        self.assertIn('ControlPrivateVpn.prepareRegionalDefault',snippet)
        self.assertNotIn('ControlFreeVpnProvisioner.enroll',s)
        consent=s.split('private void requestVpnConsentAndConnect()',1)[1].split('private TextView serviceLine',1)[0]
        self.assertIn('ControlPrivateVpn.consentIntent(this)',consent)
        self.assertIn('startActivityForResult(permission,VPN_REQUEST)',consent)
        self.assertIn('if(permission!=null)',consent)
        controller=(ROOT/"android/app/src/main/java/com/asterion/control/ControlPrivateVpn.java").read_text("utf8")
        self.assertIn('return VpnService.prepare(owner)',controller)
        self.assertIn('if(VpnService.prepare(owner)!=null)',controller)
        self.assertNotIn('ControlPrivateVpn.connect(',snippet)
        self.assertNotIn('ControlPrivateVpn.importLocally(',snippet)


if __name__=="__main__":unittest.main()
