"""M4: native model jobs reuse signed phone WSS and fail closed.

These are real Windows backend regression tests, not Android inference tests;
actual GGUF+JNI+installed Samsung inference is required separately.
"""
from pathlib import Path
import httpx
import pytest
from fastapi import HTTPException

from asterion_remote import phone_bridge
from asterion_remote.native_phone_rpc import resolved_tool

ROOT=Path(__file__).resolve().parents[1]
SRC=ROOT/"android/app/src/main/java/com/asterion/control"
JOB=(SRC/"OnDeviceAiJobs.java").read_text("utf8")
MCP=(SRC/"AndroidMcp.java").read_text("utf8")
ROUTE=(ROOT/"asterion_remote/native_routes.py").read_text("utf8")


@pytest.mark.parametrize("method,path,name",[
    ("GET","/ai/model/status","control_phone_ai_model_status"),
    ("POST","/ai/jobs/submit","control_phone_ai_submit"),
    ("POST","/ai/jobs/status","control_phone_ai_job"),
    ("POST","/ai/jobs/cancel","control_phone_ai_cancel"),
])
def test_native_ai_only_explicitly_typed_wss_tools(method,path,name):
    payload={} if method=="GET" else {"request_id":"native-model-job-0001"}
    tool,data=resolved_tool(method,path,payload)
    assert tool==name
    assert data==payload
    assert name in MCP


def test_native_model_operation_uses_original_pairing_once(monkeypatch):
    events=[]
    monkeypatch.setattr(phone_bridge,"load",
                        lambda:{"token":"z"*40,"base_url":"http://192.168.1.20:8973"})
    class Direct:
        def request(self,method,url,json,headers,timeout):
            events.append((method,url,json["request_id"],headers))
            return httpx.Response(200,json={"request_id":json["request_id"],
                                           "state":"queued","reused":False})
        def post(self,*args,**kwargs):
            pytest.fail("External relay must not be used")
    monkeypatch.setattr(phone_bridge,"_phone_http",Direct())
    result=phone_bridge.request_native_only("/ai/jobs/submit","POST",
                  {"request_id":"native-job-1111","prompt":"Explain this"}).json()
    assert result["state"]=="queued"
    assert events==[("POST","http://192.168.1.20:8973/ai/jobs/submit",
                     "native-job-1111",{"Authorization":"Bearer "+"z"*40})]


def test_native_model_failure_never_replays(monkeypatch):
    events=[]
    monkeypatch.setattr(phone_bridge,"load",
                        lambda:{"token":"z"*40,"base_url":"http://192.168.1.20:8973"})
    class Lost:
        def request(self,method,url,**kwargs):
            events.append((method,url))
            raise httpx.ReadTimeout("uncertain")
        def post(self,*args,**kwargs):
            pytest.fail("No alternate transport")
    monkeypatch.setattr(phone_bridge,"_phone_http",Lost())
    with pytest.raises(HTTPException,match="outcome unknown"):
        phone_bridge.request_native_only("/ai/jobs/submit","POST",
                 {"request_id":"native-job-1111","prompt":"Hello"})
    assert len(events)==1


@pytest.mark.parametrize("path,method",[
    ("/any/command","POST"),
    ("/ai/jobs/submit","GET"),
    ("/ai/model/status","POST"),
    ("/apps/launch","POST"),
])
def test_model_wrapper_rejects_arbitrary_tools(path,method):
    with pytest.raises(HTTPException) as error:
        phone_bridge.request_native_only(path,method)
    assert error.value.status_code in (404,405)


def test_model_jobs_have_real_offline_execution_and_private_journal():
    assert "OnDeviceLlm.generate(ctx,prompt,job.request)" in JOB
    assert "OnDeviceLlm.cancel(job.request)" in JOB
    assert "Executors.newSingleThreadExecutor" in JOB
    assert "SharedPreferences" in JOB
    assert "prompt_sha256" in JOB
    assert "previous_process_outcome_unavailable" in JOB
    assert "retry_safe" in JOB
    assert 'putString(job.id,receipt.toString())' in JOB
    assert 'put("prompt",prompt)' not in JOB
    assert "newSingleThreadExecutor" in JOB
    assert "request_native_only('/ai/jobs/submit'" in ROUTE
    assert "request_native_only('/ai/jobs/status'" in ROUTE
    assert "request_native_only('/ai/jobs/cancel'" in ROUTE
