"""Actual local admission/late receipt scope without any worker operation."""
from pathlib import Path
import shutil,subprocess,tempfile,unittest

ROOT=Path(__file__).resolve().parents[1]
MAIN=ROOT/"android/app/src/main/java/com/asterion/control/MainActivity.java"

class ForwardTransferAttemptFenceTests(unittest.TestCase):
    def test_exact_attempt_and_durable_claim(self):
        if not shutil.which("javac") or not shutil.which("java"):self.skipTest("JVM toolchain unavailable")
        source=MAIN.read_text()
        methods=source[source.index('  private boolean transferClaimed(){'):source.index('  private boolean transferReady(){')]
        with tempfile.TemporaryDirectory() as temp:
            harness=Path(temp)/"AttemptHost.java"
            harness.write_text('''import java.util.*;
class AttemptHost{
 static class Prefs extends HashMap<String,String>{String getString(String k,String d){return getOrDefault(k,d);}}
 final Prefs prefs=new Prefs();String activeTransferId;boolean currentPair=true;
 boolean phoneReceivePinCurrent(String id){return currentPair;}
'''+methods+'''
 static void check(boolean value){if(!value)throw new AssertionError();}
 public static void main(String[] args){
   AttemptHost host=new AttemptHost();String id="a".repeat(32),first="b".repeat(32),next="c".repeat(32);
   host.prefs.put("active_transfer_id",id);host.prefs.put("last_transfer_id",id);
   host.prefs.put("last_transfer_direction","pc_to_phone");host.prefs.put("active_transfer_attempt_v1",first);
   check(host.transferClaimed());check(host.forwardAttemptCurrent(id,first));
   host.prefs.put("active_transfer_attempt_v1",next); // explicit same-receipt resume supersedes delayed start ACK
   check(!host.forwardAttemptCurrent(id,first));check(host.forwardAttemptCurrent(id,next));
   host.prefs.put("active_transfer_id","d".repeat(32));check(!host.forwardAttemptCurrent(id,next));
   host.prefs.put("active_transfer_id",id);host.currentPair=false;check(!host.forwardAttemptCurrent(id,next));
   host.currentPair=true;host.prefs.put("last_transfer_direction","phone_to_pc");check(!host.forwardAttemptCurrent(id,next));
   host.prefs.remove("active_transfer_id");check(!host.transferClaimed()&&!host.forwardAttemptCurrent(id,next));
   host.activeTransferId=id;check(host.transferClaimed());
 }
}
''')
            subprocess.run(["javac","-d",temp,str(harness)],check=True,timeout=30)
            subprocess.run(["java","-cp",temp,"AttemptHost"],check=True,timeout=20)
        start=source[source.index("private void submitWifiTransfer("):source.index("private void pollWifiTransfer(")]
        resume=source[source.index("private void submitWifiResume("):source.index("private boolean transferRequestBindingCurrent(")]
        for actual in (start,resume):
            self.assertIn('if(destroyed||!id.equals(activeTransferId)||!forwardAttemptCurrent(id,attempt))return;',actual)
            self.assertNotIn('rememberTransfer(id)',actual)
        self.assertIn('if(transferSubmitting||transferClaimed())',source)
        self.assertIn('!transferSubmitting&&!transferClaimed()',source)

if __name__=='__main__':unittest.main()
