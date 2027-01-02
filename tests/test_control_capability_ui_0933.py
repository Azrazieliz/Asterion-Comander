"""Control capability surface: status remains truthful and native navigation is unified."""
from __future__ import annotations

import os
from pathlib import Path
from unittest.mock import patch
import unittest

from fastapi import FastAPI
from fastapi.testclient import TestClient

from asterion_remote.control_ai_routes import router as intelligence

ROOT = Path(__file__).resolve().parents[1]
JAVA = (ROOT/"android/app/src/main/java/com/asterion/control/MainActivity.java")


class CapabilitySurfaceTests(unittest.TestCase):
    def test_unconfigured_local_inference_is_not_marked_running(self):
        with patch.dict(os.environ, {
            "ASTERION_LOCAL_MODEL_ENDPOINT": "",
            "ASTERION_LOCAL_MODEL_ID": "",
            "ASTERION_API_TOKEN": "B"*40,
        }):
            app=FastAPI()
            app.include_router(intelligence)
            with TestClient(app) as client:
                noauth=client.get("/api/v1/intelligence/capabilities")
                self.assertIn(noauth.status_code,(401,403))
                r=client.get("/api/v1/intelligence/capabilities",
                             headers={"Authorization": "Bearer " + "B"*40})
                self.assertEqual(r.status_code,200)
                data=r.json()
                self.assertTrue(data["ok"])
                self.assertFalse(data["local_model_configured"])
                self.assertFalse(data["local_model_reachable_verified"])
                self.assertFalse(data["work_executor_bound"])
                self.assertFalse(data["automatic_project_work_running"])
                self.assertFalse(data["paid_cloud_fallback"])
                self.assertNotIn("endpoint",str(data).lower())

    def test_invalid_local_endpoint_does_not_claim_ready(self):
        with patch.dict(os.environ, {
            "ASTERION_LOCAL_MODEL_ENDPOINT": "https://example.com/v1/chat/completions",
            "ASTERION_LOCAL_MODEL_ID": "local",
        }):
            from asterion_remote.control_ai_routes import capabilities
            result=capabilities()
            self.assertFalse(result["local_model_configured"])

    def test_all_previous_native_features_have_one_owner_screen(self):
        source=JAVA.read_text("utf8")
        self.assertIn('private final View[] pages=new View[5]',source)
        self.assertIn('pages[4]=scrollTools()',source)
        self.assertIn('String[] names={"Home","Screen","Health","Connect","Tools"}',source)
        self.assertIn('private View scrollTools()',source)
        tools=source.split('private View scrollTools()',1)[1].split(
            'private void showWindowsIntelligence()',1)[0]
        connect=source.split('private View scrollDevices()',1)[1].split(
            'private View scrollTools()',1)[0]
        # The primary workspace is grouped by owner tasks, while diagnosis
        # and model state have their own contextual subpages.
        main_tools=tools.split("private void showWorkflowWorkspace()",1)[0]
        for item in ('"Voice"','"Applications"','"Check for updates"','"Network & privacy"'):
            self.assertIn(item,main_tools)
        for route in ("this::showAssistantSettingsWorkspace",
                      "this::showAppBridgeApprovals","this::showVpnDetails",
                      "this::showWorkflowWorkspace"):
            self.assertIn(route,main_tools)
        home=source.split("private View scrollHome()",1)[1].split("private TextView smallMetric(",1)[0]
        self.assertIn("this::showPhoneAiChat",home)
        self.assertIn("this::showPhoneAiWork",home)
        self.assertNotIn("this::showPhoneAiChat",main_tools)
        self.assertNotIn("this::showPhoneAiWork",main_tools)
        protection=source.split("private void showVpnDetails()",1)[1].split("private void beginAccountFreeProtection()",1)[0]
        self.assertIn("page.dialog.dismiss();showVpnVerification();",protection)
        # Development controls belong in their task context, not primary navigation.
        self.assertNotIn("showCycleStatus",main_tools)
        task_workspace=tools.split("private void showWorkflowWorkspace()",1)[1].split(
            "private void showRemoteWorkspaces()",1)[0]
        self.assertIn('"Development cycles"',task_workspace)
        self.assertIn('page.dialog.dismiss();showCycleStatus();',task_workspace)
        for internal in ('showRemoteSection("nexus")','showRemoteSection("transfers")',
                         "this::promptWifiTransfer","this::promptPhoneExport"):
            self.assertNotIn(internal,main_tools)
        # UI removal must not remove the transfer implementation.
        self.assertIn("private void promptWifiTransfer()",source)
        self.assertIn("private void promptPhoneExport()",source)
        self.assertIn("WorkflowRunnerUi.show(this)",tools)
        self.assertIn('showRemoteSection("workflows")',tools)
        self.assertIn("showPhoneAiStatus()",tools)
        self.assertIn("this::showSupportWorkspace",source)
        self.assertNotIn("Test speaker and microphone now",main_tools)
        self.assertNotIn("Check app diagnostic coverage",main_tools)
        self.assertIn('private void showWindowsIntelligence()',source)
        self.assertIn('"/api/v1/intelligence/capabilities"',source)
        self.assertIn('new Intent(this,AssistantActivity.class)',source)
        workspace=(ROOT/"android/app/src/main/java/com/asterion/control/AssistantActivity.java").read_text("utf8")
        session=(ROOT/"android/app/src/main/java/com/asterion/control/AssistantSession.java").read_text("utf8")
        self.assertIn('session.sendDraft(this,owner,exactDraft)',workspace)
        self.assertIn('runtime.converseTransient(computation,previousContext,request::isCancelled,liveReceipts)',session)
        self.assertNotIn('OnDeviceLlm.generate(app,project,messages,',session)

    def test_embedded_windows_navigation_not_duplicated(self):
        text=JAVA.read_text("utf8")
        self.assertIn(".authbar,.notice,.tabs{display:none!important}",text)
        for item in ('showRemoteSection("desktop")',
                     'showRemoteSection("android")',
                     'showRemoteSection("diagnostics")',
                     'showRemoteSection("workflows")'):
            self.assertIn(item,text)
        self.assertNotIn('showRemoteSection("nexus")',text)
        self.assertNotIn('showRemoteSection("transfers")',text)
        html=(ROOT/"asterion_remote/static/index.html").read_text("utf8")
        self.assertIn('data-page="nexus" hidden',html)
        self.assertIn('data-page="transfers" hidden',html)
        self.assertIn("showPage(",text)
        self.assertIn("JSONObject.quote(pendingRemoteSection)",text)


if __name__ == "__main__":
    unittest.main()
