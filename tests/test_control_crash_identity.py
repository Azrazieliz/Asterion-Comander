"""Actual process/PID/time correlation policy; no crash or device is triggered."""
from pathlib import Path
import tempfile,subprocess,unittest
SRC=Path(__file__).resolve().parents[1]/"android/app/src/main/java/com/asterion/control"
JAVA="""
package com.asterion.control;
class CrashIdentityProof{
 static String pkg="com.asterion.control";
 static void check(boolean yes){if(!yes)throw new AssertionError();}
 public static void main(String[] args){
  check(ControlCrashIdentity.role(pkg,pkg).equals("main"));
  check(ControlCrashIdentity.role(pkg,pkg+":asterion_browser").equals("browser"));
  check(ControlCrashIdentity.role(pkg,pkg+":asterion_tor").equals("tor"));
  check(ControlCrashIdentity.role(pkg,pkg+":asterion_vpn_setup").equals("vpn_setup"));
  check(ControlCrashIdentity.role(pkg,pkg+":assistant_pdf").equals("assistant_pdf"));
  check(ControlCrashIdentity.role(pkg,pkg+":unknown").isEmpty());
  check(ControlCrashIdentity.role(pkg,"com.other:asterion_browser").isEmpty());
  String tor=pkg+":asterion_tor";
  check(ControlCrashIdentity.matchesJavaExit(pkg,4,tor,55,1040,"tor",tor,55,1000));
  check(!ControlCrashIdentity.matchesJavaExit(pkg,4,tor,55,1040,"main",pkg,55,1000));
  check(!ControlCrashIdentity.matchesJavaExit(pkg,4,tor,55,1040,"tor",tor,54,1000));
  check(!ControlCrashIdentity.matchesJavaExit(pkg,4,tor,55,1040,"tor",tor,55,1041));
  check(!ControlCrashIdentity.matchesJavaExit(pkg,4,tor,55,90000,"tor",tor,55,1000));
  check(!ControlCrashIdentity.matchesJavaExit(pkg,5,tor,55,1040,"tor",tor,55,1000));
  check(!ControlCrashIdentity.matchesJavaExit(pkg,4,pkg+":unknown",55,1040,"main",pkg,55,1000));
  check(ControlCrashIdentity.safeSymbol("com.asterion.control.TorActivity$1").equals("com.asterion.control.TorActivity$1"));
  check(ControlCrashIdentity.safeSymbol("https://secret.test/").isEmpty());
  check(ControlCrashIdentity.nextAction(4,true).contains("underlying cause may precede"));
  check(ControlCrashIdentity.nextAction(5,false).contains("cannot establish"));
  System.out.println("18 crash identity and non-causal attribution checks passed");
 }
}
"""
class CrashIdentityTest(unittest.TestCase):
 def test_process_identity_and_exact_match(self):
  with tempfile.TemporaryDirectory() as work:
   h=Path(work)/"CrashIdentityProof.java";h.write_text(JAVA)
   subprocess.run(["javac","-d",work,str(h),str(SRC/"ControlCrashIdentity.java")],check=True)
   subprocess.run(["java","-cp",work,"com.asterion.control.CrashIdentityProof"],check=True)
 def test_own_ui_and_legacy_boundary(self):
  recorder=(SRC/"ControlCrashRecorder.java").read_text()
  diag=(SRC/"ControlCrashDiagnostics.java").read_text()
  main=(SRC/"MainActivity.java").read_text()
  export=(SRC/"ControlIncidentSnapshotExport.java").read_text()
  self.assertIn('PREFIX+role+(legacy?"":"_v2")',recorder)
  self.assertIn('ControlCrashIdentity.role(owner.getPackageName(),process)',recorder)
  self.assertIn('if(role.isEmpty())return;',recorder)
  self.assertIn('put("pid",android.os.Process.myPid())',recorder)
  self.assertIn('file=destination(context,process,true)',recorder)
  self.assertNotIn("error.getMessage()",recorder)
  self.assertIn("return recentExitHistory(context,false)",diag)
  self.assertIn("return recentExitHistory(context,true)",diag)
  self.assertIn("if(ownerIncidentView)",diag)
  self.assertIn('record.optInt("schema_version")!=2',diag)
  self.assertIn("exit.getPid()",diag)
  self.assertIn('put("cause_established",false)',diag)
  self.assertIn('legacyView.remove("pid");legacyView.remove("process_name")',diag)
  self.assertIn("recentOwnerExitHistory(this)",main)
  self.assertIn('e.optJSONObject("matched_java_evidence")',main)
  self.assertNotIn('matched_java_evidence',export)
if __name__=="__main__":unittest.main()
