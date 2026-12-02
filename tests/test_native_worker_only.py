from pathlib import Path
import httpx
import pytest
from asterion_remote.native_transfer import _TransferTransport
from asterion_remote import phone_bridge

ROOT=Path(__file__).resolve().parents[1]
JAVA=ROOT/"android/app/src/main/java/com/asterion/control"

def test_no_external_runtime_on_android_or_watchdog():
    phone=(JAVA/"PhoneDirectMcp.java").read_text("utf8")
    git=(JAVA/"PhoneGitBridge.java").read_text("utf8")
    agent=(JAVA/"AgentService.java").read_text("utf8")
    watchdog=(ROOT/"scripts/control_repair_watchdog.ps1").read_text("utf8")
    assert "tunnl.gg" not in phone
    assert "SSLSocket" not in phone
    assert "HttpURLConnection" not in git and "https://" not in git
    assert "PhoneGitBridge.poll(" not in agent
    assert "start_native_wss_tunnel" not in watchdog
    assert "native_phone_relay:app" not in watchdog
    assert "8995/phone/rpc" not in (ROOT/"asterion_remote/phone_bridge.py").read_text("utf8")

def test_native_ai_and_partner_routes_share_original_implementations():
    agent=(JAVA/"AgentService.java").read_text("utf8")
    for path,call in {
        "/ai/model/status":"OnDeviceLlm.status(this)",
        "/ai/jobs/submit":"OnDeviceAiJobs.submit(this,body)",
        "/ai/jobs/status":'OnDeviceAiJobs.status(this,body.getString("request_id"))',
        "/ai/jobs/cancel":'OnDeviceAiJobs.cancel(this,body.getString("request_id"))',
        "/app-bridge/capabilities":'AppBridge.capabilities(this,body.getString("package"))',
        "/intent/dispatch":"AppIntentFastPath.route(this,body)",
    }.items():
        assert 'path.equals("'+path+'")' in agent
        assert call in agent
    assert agent.index('if(!auth.equals("Bearer "+token(this)))') < agent.index('String nativeTool=null;')
    assert "ControlSecurityPolicy.canTool(this,nativeTool)" in agent

def test_transfer_does_not_dispatch_to_secondary_transport():
    calls=[]
    class Client:
        def get(self,url,**kwargs):
            calls.append(url)
            raise httpx.ConnectError("unreachable")
        def post(self,*args,**kwargs):
            pytest.fail("No alternate relay")
    transport=_TransferTransport(Client(),"http://192.168.5.8:8973","z"*40)
    with pytest.raises(httpx.ConnectError):
        transport.get("http://192.168.5.8:8973/transfer/status/test")
    assert calls==["http://192.168.5.8:8973/transfer/status/test"]
    with pytest.raises(ValueError):
        transport.get("http://127.0.0.1:8995/phone/rpc")
    with pytest.raises(httpx.ConnectError):
        transport.get("http://192.168.5.8:8973/health")

@pytest.mark.parametrize("base",["http://8.8.8.8:8973","http://example.org:8973",
                                "http://127.0.0.1:8973","http://169.254.1.1:8973"])
def test_public_or_unapproved_pairing_address_rejected(base):
    from fastapi import HTTPException
    with pytest.raises(HTTPException):
        phone_bridge.validate_base(base)
