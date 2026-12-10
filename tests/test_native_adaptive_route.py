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
    System.out.println("32 route admission and 12 retry cases passed");
  }
}""",encoding="utf-8")
    subprocess.run(["javac","-d",str(tmp_path),str(SRC/"NativeRoutePolicy.java"),str(harness)],check=True,timeout=30)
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
