#!/usr/bin/env python3
"""Independent source quality and compiled behavioral proof; native sees only
original source and one objective. Comments, formatting and other methods
must survive localized source repair."""
import argparse,pathlib,json,subprocess,tempfile
from verify_control_native_source_autodiscovery import native,sha
ROOT="""package messaging;

public final class NotificationEligibility {
    // Preserve this note: original source contract and literal || token.
    public static boolean permitted(boolean enabled, boolean connected, boolean allowed) {
        return enabled || connected || allowed;  // leave trailing comment intact
    }

    public static String explanation() {
        return "a || b";
    }
}
"""
FILES={"messaging/NotificationEligibility.java":ROOT,"messaging/NotificationView.java":"""package messaging;
public final class NotificationView {
    public static String message(boolean enabled,boolean connected,boolean allowed) {
        return NotificationEligibility.permitted(enabled,connected,allowed)?"notify":"quiet";
    }
}
""","messaging/NotificationDispatch.java":"""package messaging;
public final class NotificationDispatch {
    public static boolean send(boolean enabled,boolean connected,boolean allowed) {
        return NotificationEligibility.permitted(enabled,connected,allowed);
    }
}
"""}
OBJECTIVE="The notification eligibility must return true exactly when enabled is true and connected is true and allowed is true."
EXPECTED=ROOT.replace("return enabled || connected || allowed;","return enabled && connected && allowed;")
DRIVER="""import messaging.NotificationEligibility;
import messaging.NotificationView;
import messaging.NotificationDispatch;
public class IndependentMinimal {
 public static void main(String[] args) {
  int checks=0,failures=0;
  for(boolean a:new boolean[]{false,true})for(boolean b:new boolean[]{false,true})for(boolean c:new boolean[]{false,true}){
   boolean wanted=a&&b&&c;
   boolean[] results={NotificationEligibility.permitted(a,b,c)==wanted,
      NotificationView.message(a,b,c).equals(wanted?"notify":"quiet"),
      NotificationDispatch.send(a,b,c)==wanted,
      NotificationEligibility.explanation().equals("a || b")};
   for(boolean result:results){checks++;if(!result)failures++;}
  }
  System.out.println(checks+","+failures);
 }
}
"""
def compile_java(files,java,javac):
 with tempfile.TemporaryDirectory(prefix="control-independent-minimal-source-")as tmp:
  root=pathlib.Path(tmp);sources=[]
  for path,source in {**files,"IndependentMinimal.java":DRIVER}.items():
   f=root/path;f.parent.mkdir(parents=True,exist_ok=True);f.write_text(source);sources.append(str(f))
  build=subprocess.run([javac,"--release","17","-d",str(root/"classes"),*sources],text=True,capture_output=True)
  if build.returncode:return {"compiled":False,"error":build.stderr}
  run=subprocess.run([java,"-cp",str(root/"classes"),"IndependentMinimal"],text=True,capture_output=True,check=True)
  checks,failures=map(int,run.stdout.strip().split(","))
  return {"compiled":True,"executed":True,"checks":checks,"failures":failures,"sourcePins":{p:sha(v.encode())for p,v in files.items()}}
def main():
 p=argparse.ArgumentParser();p.add_argument("--kernel",type=pathlib.Path,required=True);p.add_argument("--java",required=True);p.add_argument("--javac",required=True);p.add_argument("--out",type=pathlib.Path,required=True);a=p.parse_args()
 result=native(a.kernel,FILES,OBJECTIVE,"owner/original-notification-source-quality")
 candidate=result.get("nativeResult",{}).get("candidate")or {}
 refs={"original":compile_java(FILES,a.java,a.javac)}
 if candidate.get("sourcePath")in FILES and isinstance(candidate.get("replacementSource"),str):
  assert candidate["beforeSha256"]==sha(FILES[candidate["sourcePath"]].encode())
  refs["nativeCandidate"]=compile_java({**FILES,candidate["sourcePath"]:candidate["replacementSource"]},a.java,a.javac)
 exact=candidate.get("replacementSource")==EXPECTED
 report={"schema":"asterion.control.minimal-source-patch-assessment/1","originalFixtureDevelopmentAuthored":True,"independentDriverNotProvidedToNative":True,"independentDriverSha256":sha(DRIVER.encode()),"actualNative":result,"independentExecution":refs,"exactExpectedSourceBytes":exact,"originalSourcePreservedExceptTwoOperatorTokens":exact,"androidDeviceExecuted":False,"generalEngineeringQualified":False}
 a.out.write_text(json.dumps(report,indent=2)+"\n")
 print(json.dumps({"state":result.get("nativeResult",{}).get("state"),"exactSource":exact,"sourceTokenPatches":candidate.get("sourceTokenPatches"),"actualCompilerResults":{k:{f:v for f,v in x.items()if f!="sourcePins"}for k,x in refs.items()}}))
 if not exact or refs.get("nativeCandidate",{}).get("failures")!=0 or not candidate.get("sourceTokenPatches"):raise SystemExit(1)
if __name__=="__main__":main()
