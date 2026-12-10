"""True native Android MediaProjection stream is independent of screenshot tools."""
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
ANDROID = ROOT / "android/app/src/main/java/com/asterion/control"
AGENT = (ANDROID / "AgentService.java").read_text()
MCP = (ANDROID / "AndroidMcp.java").read_text()
BRIDGE = (ANDROID / "PhoneGitBridge.java").read_text()
CAPTURE = (ANDROID / "CaptureService.java").read_text()

def test_stream_is_live_mediaprojection_and_auth_gated():
    assert "projection.createVirtualDisplay(" in CAPTURE
    assert "ImageReader.newInstance(" in CAPTURE
    assert 'path.equals("/stream")' in AGENT
    assert "multipart/x-mixed-replace; boundary=asterionframe" in AGENT
    gate='if(!auth.startsWith("Bearer ")||!authenticatedSessionActive(auth.substring(7)))'
    assert gate in AGENT
    assert AGENT.index(gate) < AGENT.index('path.equals("/stream")')
    session=AGENT.split("boolean authenticatedSessionActive(String pairedToken)",1)[1].split("private boolean requestAuthorized",1)[0]
    assert 'alive&&listenerOwner==this&&p.getBoolean(PREF_REMOTE_ENABLED,false)' in session
    assert "MessageDigest.isEqual(" in session
    assert 'while(CaptureService.active&&!s.isClosed()&&requestAuthorized(auth,method,path))' in AGENT
    assert 'path.equals("/stream/status")' in AGENT

def test_live_viewers_cannot_exhaust_phone_command_workers():
    assert '6,6,0L,java.util.concurrent.TimeUnit.MILLISECONDS' in AGENT
    assert 'new java.util.concurrent.ArrayBlockingQueue<>(8)' in AGENT
    assert 'new java.util.concurrent.ThreadPoolExecutor.AbortPolicy()' in AGENT
    assert 'catch(java.util.concurrent.RejectedExecutionException saturated)' in AGENT
    assert 'openClients.remove(client);' in AGENT
    assert 'for(Socket client:openClients)try{client.close();}' in AGENT
    assert "liveStreamClients.incrementAndGet()>2" in AGENT
    assert "liveStreamClients.decrementAndGet();" in AGENT
    assert "Native MediaProjection stream is inactive or stale" in AGENT
    assert "CaptureService.active&&!s.isClosed()" in AGENT

def test_status_is_metadata_not_a_screenshot():
    assert "control_phone_stream_status" in MCP
    assert "owner.nativeStreamStatus()" in MCP
    assert '"stream_status"' in BRIDGE
    assert 'put("stream_format","multipart/x-mixed-replace")' in AGENT
    assert 'put("stream_clients",liveStreamClients.get())' in AGENT


def test_payload_admission_rechecks_deadline_and_authorization_before_transfer_lock():
    chunk=AGENT.split('if(method.equals("PUT")&&path.startsWith("/transfer/chunk/"))',1)[1].split('if(len<0||len>65536)',1)[0]
    assert chunk.index('byte[] chunk=in.readNBytes(len)') < chunk.index('if(chunk.length!=len)') < chunk.index('bounded.checkDeadline()') < chunk.index('if(!requestAuthorized(auth,method,path))') < chunk.index('transfers.append(id,offset,new java.io.ByteArrayInputStream(chunk),len)')
    body=AGENT.split('byte[] data=in.readNBytes(len);',1)[1].split('// No MCP HTTP endpoint.',1)[0]
    assert body.index('bounded.checkDeadline()') < body.index('if(!requestAuthorized(auth,method,path))')
    assert 'NativeRequestInput(s.getInputStream(),s::setSoTimeout,acceptedNanos,15000L)' in AGENT
