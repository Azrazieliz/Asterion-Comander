"""Run the actual Java route admission policy and ensure all channels reuse it."""
import pathlib
import shutil
import subprocess
import pytest

ROOT=pathlib.Path(__file__).resolve().parents[1]
SRC=ROOT/"android/app/src/main/java/com/asterion/control"

def test_adaptive_route_admission_jvm(tmp_path):
    if not shutil.which("javac") or not shutil.which("java"):
        pytest.skip("JVM toolchain unavailable")
    harness=tmp_path/"RouteCheck.java"
    harness.write_text("""package com.asterion.control;
public class RouteCheck {
  public static void main(String[] args) {
    for(int bits=0;bits<32;bits++){
      boolean d=(bits&1)!=0,v=(bits&2)!=0,p=(bits&4)!=0,c=(bits&8)!=0,n=(bits&16)!=0;
      boolean expected=bits==29;
      if(NativeRoutePolicy.alternativeAllowed(d,v,p,c,n)!=expected)
        throw new AssertionError("admission "+bits);
    }
    for(String stage:new String[]{"dns","tcp","tls_handshake","endpoint","wss_upgrade","connected"}){
      if(NativeRoutePolicy.retryAlternate(stage,true))throw new AssertionError("replay "+stage);
      if(NativeRoutePolicy.retryAlternate(stage,false)!=("dns".equals(stage)||"tcp".equals(stage)))
        throw new AssertionError("failure "+stage);
    }
    DirectWireHealth wire=new DirectWireHealth();
    Object first=new Object(),second=new Object();
    wire.authenticated(first,1000,100);
    if(!wire.snapshot().fresh(65100,65000)||wire.snapshot().fresh(65101,65000))throw new AssertionError("monotonic freshness");
    if(!wire.ping(first,1100,200)||wire.snapshot().pingExpired(35200,35000)||!wire.snapshot().pingExpired(35201,35000))
      throw new AssertionError("exact heartbeat grace");
    if(!wire.frame(first,1200,201,true,true)||wire.snapshot().awaitingPing()||wire.snapshot().pongWall()!=1200)throw new AssertionError("actual pong");
    wire.authenticated(second,1201,202);
    if(wire.snapshot().identity()!=second||wire.snapshot().pongWall()!=0||wire.snapshot().awaitingPing())throw new AssertionError("old epoch contamination");
    if(wire.frame(first,1300,203,true,true)||wire.ping(first,1300,203))throw new AssertionError("stale socket refreshed");
    wire.retire(first);
    if(!wire.active(second))throw new AssertionError("old socket retirement erased successor");
    if(!wire.ping(second,1301,204)||!wire.frame(second,1302,205,false,false)||!wire.snapshot().awaitingPing())
      throw new AssertionError("inbound ping is wire evidence, not matching outstanding pong");
    if(!wire.frame(second,1303,206,false,true)||wire.snapshot().awaitingPing())throw new AssertionError("actual text traffic acknowledged liveness");
    wire.clear();
    if(wire.snapshot()!=null||wire.frame(second,1304,207,true,true))throw new AssertionError("retired evidence revived");
    System.out.println("32 route admission, 12 retry and exact wire session cases passed");
  }
}""",encoding="utf-8")
    subprocess.run(["javac","-d",str(tmp_path),str(SRC/"NativeRoutePolicy.java"),str(SRC/"VpnEvidencePolicy.java"),str(SRC/"VpnRouteScope.java"),str(SRC/"DirectWireHealth.java"),str(harness)],check=True,timeout=30)
    subprocess.run(["java","-cp",str(tmp_path),"com.asterion.control.RouteCheck"],check=True,timeout=15)

def test_native_channels_share_admitted_route():
    rpc=(SRC/"PhoneDirectMcp.java").read_text(encoding="utf-8")
    display=(SRC/"PhoneDisplayRelay.java").read_text(encoding="utf-8")
    desktop=(SRC/"WindowsRemoteActivity.java").read_text(encoding="utf-8")
    assert "NativeRoutePolicy.retryAlternate(lastStage,established)" in rpc
    assert "ControlPrivateVpn.nativePhysicalFailoverAllowed()" in rpc
    assert "network.getSocketFactory().createSocket()" in rpc
    assert "setEndpointIdentificationAlgorithm" in rpc
    assert "PhoneDirectMcp.authenticatedNetwork(owner)" in display
    assert "PhoneDirectMcp.authenticatedNetwork(this)" in desktop
    assert "requestNetwork(" not in rpc and "bindProcessToNetwork(" not in rpc
