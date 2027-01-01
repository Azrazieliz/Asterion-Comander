"""Actual journal transition/summary semantics with no Android or worker access."""
from pathlib import Path
import tempfile,subprocess,unittest
SRC=Path(__file__).resolve().parents[1]/"android/app/src/main/java/com/asterion/control"
STUBS={
"android.content.Context":"""public class Context{public static final int MODE_PRIVATE=0;
 public final SharedPreferences p=new SharedPreferences();public SharedPreferences getSharedPreferences(String k,int m){return p;}}""",
"android.content.SharedPreferences":"""public class SharedPreferences{
 java.util.Map<String,Object> data=new java.util.HashMap<>();
 public String getString(String k,String d){return (String)data.getOrDefault(k,d);}
 public long getLong(String k,long d){return (long)data.getOrDefault(k,d);}
 public Editor edit(){return new Editor();}
 public class Editor{
 java.util.Map<String,Object> changes=new java.util.HashMap<>();
 public Editor putString(String k,String v){changes.put(k,v);return this;}
 public Editor putLong(String k,long v){changes.put(k,v);return this;}
 public void apply(){data.putAll(changes);}
 }}""",
"com.asterion.control.ControlEventJournal":"""class ControlEventJournal{
 static final java.util.List<String> records=new java.util.ArrayList<>();
 static void write(android.content.Context c,String kind,String stage,String state,String reason,long duration){
 records.add(kind+"|"+stage+"|"+state+"|"+reason);}
 }"""
}
RUN="""
package com.asterion.control;
import android.content.Context;
class ScopeProof{
 static void check(boolean yes){if(!yes)throw new AssertionError();}
 public static void main(String[] args){
  Context c=new Context();
  ConnectionDiagnostics.failure(c,"capture_failed","private https://account.invalid/reset?token=123");
  check(ControlEventJournal.records.size()==1&&ControlEventJournal.records.get(0).startsWith("screen_capture_failure|"));
  ConnectionDiagnostics.success(c);
  check(ControlEventJournal.records.size()==1&&c.p.getString("screen_capture:state","").equals("open"));
  check(!ConnectionDiagnostics.lastFailure(c).contains("capture"));
  ConnectionDiagnostics.failure(c,"windows_http_403","raw provider password");
  ConnectionDiagnostics.failure(c,"windows_http_403","new raw data");
  check(ControlEventJournal.records.size()==2&&c.p.getLong("windows_link:count",0)==2);
  check(ConnectionDiagnostics.lastFailure(c).contains("HTTP 403"));
  check(ConnectionDiagnostics.lastFailure(c).contains("Repeated 2"));
  ConnectionDiagnostics.failure(c,"listener_error","private IP 10.1.1.1");
  ConnectionDiagnostics.success(c);
  check(ControlEventJournal.records.size()==4&&ControlEventJournal.records.get(3).startsWith("windows_link_recovered|"));
  check(ConnectionDiagnostics.lastFailure(c).contains("listener is unavailable")&&!ConnectionDiagnostics.lastFailure(c).contains("verified"));
  ConnectionDiagnostics.success(c,"phone_agent");
  check(ControlEventJournal.records.size()==5&&ControlEventJournal.records.get(4).startsWith("phone_agent_recovered|"));
  check(ConnectionDiagnostics.lastFailure(c).contains("later verified"));
  ConnectionDiagnostics.failure(c,"windows_http_403","new recurrence");
  check(ControlEventJournal.records.size()==6&&c.p.getLong("windows_link:count",0)==1);
  check(c.p.getString("screen_capture:state","").equals("open"));
  ConnectionDiagnostics.failure(c,"capture_permission_denied","consent unavailable");
  check(ControlEventJournal.records.get(6).equals("screen_capture_access|screen_capture|blocked|owner_policy_denied"));
  check(ConnectionDiagnostics.eventDetail("screen_capture_access","screen_capture","owner_policy_denied","blocked").contains("Android consent"));
  check(ConnectionDiagnostics.eventDetail("windows_link_recovered","windows_link","windows_http_403","completed").contains("same component"));
  check(!String.join("",ControlEventJournal.records).contains("password")&&!String.join("",ControlEventJournal.records).contains("10.1.1.1"));
  System.out.println("16 scoped incident and recovery assertions passed");
 }
}
"""
class ConnectionDiagnosticScopeTest(unittest.TestCase):
 def test_actual_scope_and_repeat_semantics(self):
  with tempfile.TemporaryDirectory() as work:
   files=[]
   for name,body in STUBS.items():
    path=Path(work)/(name.replace(".","/")+".java");path.parent.mkdir(parents=True,exist_ok=True)
    path.write_text("package "+name.rsplit(".",1)[0]+";\n"+body);files.append(path)
   runner=Path(work)/"ScopeProof.java";runner.write_text(RUN)
   subprocess.run(["javac","-d",work,*map(str,files),str(runner),str(SRC/"ConnectionDiagnostics.java")],check=True)
   subprocess.run(["java","-cp",work,"com.asterion.control.ScopeProof"],check=True)
 def test_accepted_probe_is_only_write_binding(self):
  main=(SRC/"MainActivity.java").read_text()
  check=main[main.index("private void checkHost()"):main.index("private void startAgent()")]
  worker=check[:check.index("runOnUiThread(()->")]
  self.assertNotIn("ConnectionDiagnostics.",worker)
  accepted=check[check.index("runOnUiThread(()->"):]
  self.assertLess(accepted.index("checkedPairing!=hostPairingGeneration"),accepted.index("ConnectionDiagnostics.success(this)"))
  self.assertLess(accepted.index("!freshHostObservation(receivedAt)"),accepted.index("ConnectionDiagnostics.failure(this,incidentCode,phoneStatus)"))
  self.assertIn('if(checkedPhone)ConnectionDiagnostics.success(this)',accepted)
  self.assertIn("ConnectionDiagnostics.eventDetail(",main)
if __name__=="__main__":unittest.main()
