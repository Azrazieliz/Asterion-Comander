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
    assert 'while(lease.current())' in AGENT
    assert 'session==CaptureService.activeSession()&&!socket.isClosed()' in AGENT
    assert 'owner.requestAuthorized(auth,"GET",path)' in AGENT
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
    assert "watchdogScreenOutputs()" in AGENT
    assert "lease.stalled(now)" in AGENT
    assert "lease.session==session" in AGENT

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


def test_exact_lan_capture_output_session_and_stalled_write(tmp_path):
    """Run actual production lease, admission, retirement and watchdog code
    with inert sockets and simulated exact capture/owner transitions."""
    import os
    import shutil
    import subprocess
    jdk=os.environ.get("CONTROL_JDK")
    java=str(Path(jdk)/"bin/java") if jdk else shutil.which("java")
    javac=str(Path(jdk)/"bin/javac") if jdk else shutil.which("javac")
    if not java or not javac:
        import pytest
        pytest.skip("JDK required")
    leases=AGENT[AGENT.index("  // These are actual admitted output sockets"):AGENT.index("  // A restored journal")]
    retirement=AGENT[AGENT.index("  static void retirePhoneDisplayCapture("):AGENT.index("  private android.net.ConnectivityManager.NetworkCallback")]
    source=tmp_path/"AgentService.java"
    source.write_text(r'''
import java.net.Socket;
class CaptureService{
    static long session;
    static long activeSession(){return session;}
}
class PhoneDisplayRelay{
    long retired;
    void retireCapture(long session){retired=session;}
}
public class AgentService{
    static AgentService listenerOwner;
    PhoneDisplayRelay displayRelay=new PhoneDisplayRelay();
    boolean permission=true;
    String key="original";
    boolean requestAuthorized(String auth,String method,String path){
        return listenerOwner==this&&permission&&key.equals(auth)&&"GET".equals(method);
    }
''' + leases + retirement + r'''
    static void require(boolean value){if(!value)throw new AssertionError();}
    public static void main(String[] args)throws Exception{
        AgentService a=new AgentService();listenerOwner=a;
        CaptureService.session=81;
        Socket old=new Socket(),ordinaryCommand=new Socket();
        ScreenOutputLease first=a.admitScreenOutput(old,81,"original","/stream");
        require(first.current());first.beginWrite();first.endWrite();
        // Replacement consent is a distinct grant, not merely a new raster.
        CaptureService.session=82;
        require(!first.current());
        Socket next=new Socket();
        ScreenOutputLease second=a.admitScreenOutput(next,82,"original","/stream");
        retirePhoneDisplayCapture(81);
        require(old.isClosed()&&!next.isClosed()&&!ordinaryCommand.isClosed()&&second.current());
        require(a.displayRelay.retired==81);
        try{a.admitScreenOutput(new Socket(),81,"original","/stream");throw new AssertionError();}
        catch(java.io.IOException expected){}
        second.beginWrite();
        android.os.SystemClock.now=3000;
        a.watchdogScreenOutputs();
        require(next.isClosed()&&!ordinaryCommand.isClosed());
        Socket revoked=new Socket();
        ScreenOutputLease third=a.admitScreenOutput(revoked,82,"original","/screen");
        a.permission=false;a.watchdogScreenOutputs();
        require(revoked.isClosed()&&!third.current());
        a.permission=true;
        Socket stalePair=new Socket();
        ScreenOutputLease fourth=a.admitScreenOutput(stalePair,82,"original","/stream");
        a.key="replacement";a.watchdogScreenOutputs();
        require(stalePair.isClosed()&&!fourth.current());
        a.key="original";
        Socket staleOwner=new Socket();
        ScreenOutputLease fifth=a.admitScreenOutput(staleOwner,82,"original","/stream");
        listenerOwner=new AgentService();a.watchdogScreenOutputs();
        require(staleOwner.isClosed()&&!fifth.current()&&!ordinaryCommand.isClosed());
        ordinaryCommand.close();
        System.out.println("Exact capture retirement, replacement grant isolation, stalled write, policy, pairing and owner revocation passed");
    }
}
''',encoding="utf-8")
    clock=tmp_path/"android/os/SystemClock.java"
    clock.parent.mkdir(parents=True)
    clock.write_text("package android.os; public class SystemClock{public static long now;public static long elapsedRealtime(){return now;}}")
    subprocess.run([javac,"-d",str(tmp_path),str(source),str(clock)],check=True,timeout=30)
    subprocess.run([java,"-cp",str(tmp_path),"AgentService"],check=True,timeout=15)
