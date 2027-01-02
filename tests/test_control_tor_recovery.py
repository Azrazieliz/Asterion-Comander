"""Actual authorization/attachment recovery policy. No VPN, Tor or network is started."""
from pathlib import Path
import tempfile,subprocess,unittest,shutil
ROOT=Path(__file__).resolve().parents[1]
SRC=ROOT/"android/app/src/main/java/com/asterion/control"
JAVA="""
package com.asterion.control;
class TorRecoveryProof{
 static void check(boolean yes){if(!yes)throw new AssertionError();}
 public static void main(String[] args){
  check(ControlTorRecoveryPolicy.initialBaseline(true,false,false));
  check(!ControlTorRecoveryPolicy.initialBaseline(true,true,false));
  check(!ControlTorRecoveryPolicy.initialBaseline(false,true,false));
  check(!ControlTorRecoveryPolicy.initialBaseline(true,false,true));
  check(ControlTorRecoveryPolicy.bootstrapCurrent(false,true,true,4,4,false));
  check(!ControlTorRecoveryPolicy.bootstrapCurrent(true,true,true,4,4,false));
  check(!ControlTorRecoveryPolicy.bootstrapCurrent(false,false,true,4,4,false));
  check(!ControlTorRecoveryPolicy.bootstrapCurrent(false,true,false,4,4,false));
  check(!ControlTorRecoveryPolicy.bootstrapCurrent(false,true,true,4,5,false));
  check(!ControlTorRecoveryPolicy.bootstrapCurrent(false,true,true,4,4,true));
  check(ControlTorRecoveryPolicy.statusCurrent(5,5,1000,1001));
  check(!ControlTorRecoveryPolicy.statusCurrent(5,4,1000,1001));
  check(!ControlTorRecoveryPolicy.statusCurrent(5,5,1002,1001));
  check(!ControlTorRecoveryPolicy.statusCurrent(5,5,1000,11001));
  check(ControlTorRecoveryPolicy.liveAttachment("new","new",false,-1,9050));
  check(!ControlTorRecoveryPolicy.liveAttachment("new","old",true,9050,9050));
  check(!ControlTorRecoveryPolicy.liveAttachment("new",null,false,-1,9050));
  check(ControlTorRecoveryPolicy.liveAttachment("new",null,true,9050,9050));
  check(!ControlTorRecoveryPolicy.liveAttachment("new",null,true,9050,9051));
  check(!ControlTorRecoveryPolicy.liveAttachment("new","",true,9050,9050)); // explicit absent identity, not legacy
  check(!ControlTorRecoveryPolicy.liveAttachment("new","new",true,9050,9051));
  check(!ControlTorRecoveryPolicy.liveAttachment("new","new",true,9050,-1));
  System.out.println("22 route restore, stale bootstrap/probe, attachment and port assertions passed");
 }
}
"""
class TorRecoveryTest(unittest.TestCase):
 def test_actual_recovery_policy(self):
  java=shutil.which("java");javac=shutil.which("javac")
  if not java:self.skipTest("JVM required")
  compiler=[javac] if javac else [java,"-m","jdk.compiler/com.sun.tools.javac.Main"]
  with tempfile.TemporaryDirectory() as work:
   h=Path(work)/"TorRecoveryProof.java";h.write_text(JAVA)
   subprocess.run([*compiler,"-source","17","-target","17","-d",work,str(h),str(SRC/"ControlTorRecoveryPolicy.java")],check=True)
   subprocess.run([java,"-cp",work,"com.asterion.control.TorRecoveryProof"],check=True)
 def test_actual_service_and_signed_companion_bindings(self):
  service=(SRC/"ControlTorRouteService.java").read_text()
  companion=(ROOT/"android/tor-egress/src/main/java/com/asterion/control/egress/EgressService.java").read_text()
  self.assertIn("initialBaseline(explicit,previouslyRequested,isLockdownEnabled())",service)
  self.assertIn("});else restoreHeldRoute();",service)
  restore=service[service.index("private void restoreHeldRoute("):service.index("private void connectRelay(")]
  self.assertLess(restore.index("establishHeldRoute()"),restore.index("connectRelay()"))
  self.assertIn("ui.postDelayed(heldRouteRetry,10000)",restore)
  self.assertNotIn("trace(",restore)
  self.assertIn("bootstrapCurrent(closing,ownerEnabled(),relay==source",service)
  self.assertIn("statusCurrent(statusProbe",service)
  self.assertIn("liveAttachment(tunAttachmentId,attached,attachmentAcknowledged,attachedSocksPort,observedSocksPort)",service)
  self.assertIn("attachedSocksPort!=observedSocksPort",service)
  self.assertIn('data.putLong("attach_attempt",attempt)',service)
  self.assertIn("ui.removeCallbacksAndMessages(null)",service)
  self.assertIn('result.putString("tun_attachment",protectedAttachment)',companion)
  self.assertIn("port==protectedSocksPort",companion)
  self.assertIn("expectedPort>0&&expectedPort!=port",companion)
  self.assertIn("if(msg.what==STOP){closed=true;",companion)
  self.assertIn("for(ParcelFileDescriptor queued:queuedTuns)",companion)
  self.assertNotIn("allowBypass()",service)
if __name__=="__main__":unittest.main()
