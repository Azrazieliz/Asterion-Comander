#!/usr/bin/env python3
"""Independent source-objective logical scope cases. Native receives one
original requirement, not manually enumerated negative behavior cases."""
import argparse,pathlib,json,hashlib,subprocess,tempfile
from verify_control_native_source_autodiscovery import native,sha
from verify_control_java_numeric_repository_repair import FILES,compile_java as compile_numeric
IFF="The allocation boundary must return true exactly when amount is at least 0 and amount is at most 10."
ONLY_IF="The display signal must return true only if ready is true."
ONLY_IF_FILES={"view/DisplaySignal.java":"package view; public final class DisplaySignal { public static boolean visible(boolean ready){return false;} }"}
UNLESS="The telemetry state must return false unless live is true and connected is true."
UNLESS_FILES={"telemetry/TelemetryState.java":"package telemetry; public final class TelemetryState { public static boolean available(boolean live,boolean connected){return live || connected;} }"}
UNLESS_DRIVER="""import telemetry.TelemetryState;
public class IndependentTelemetry {
 public static void main(String[] args) {
  int checks=0,failures=0;
  for(boolean a:new boolean[]{false,true})for(boolean b:new boolean[]{false,true}){
    if(TelemetryState.available(a,b)!=(a&&b))failures++;
    checks++;
  }
  System.out.println(checks+","+failures);
 }
}"""
def compile_unless(files,java,javac):
 with tempfile.TemporaryDirectory(prefix="control-independent-telemetry-")as tmp:
  root=pathlib.Path(tmp);sources=[]
  for path,source in {**files,"IndependentTelemetry.java":UNLESS_DRIVER}.items():
   f=root/path;f.parent.mkdir(parents=True,exist_ok=True);f.write_text(source);sources.append(str(f))
  build=subprocess.run([javac,"--release","17","-d",str(root/"classes"),*sources],text=True,capture_output=True)
  if build.returncode:return {"compiled":False,"error":build.stderr}
  run=subprocess.run([java,"-cp",str(root/"classes"),"IndependentTelemetry"],text=True,capture_output=True,check=True)
  checks,failures=map(int,run.stdout.strip().split(","))
  return {"compiled":True,"executed":True,"checks":checks,"failures":failures,"sourcePins":{p:sha(v.encode())for p,v in files.items()}}
def actual_repair(kernel,java,javac,files,objective,repo,compile_func):
 execution=native(kernel,files,objective,repo);r=execution.get("nativeResult",{});c=r.get("candidate")or {}
 results={"original":compile_func(files,java,javac)}
 if c.get("sourcePath")in files and isinstance(c.get("replacementSource"),str):
  assert c["beforeSha256"]==sha(files[c["sourcePath"]].encode())
  results["nativeCandidate"]=compile_func({**files,c["sourcePath"]:c["replacementSource"]},java,javac)
 return {"actualNative":execution,"independentExecution":results}
def main():
 p=argparse.ArgumentParser();p.add_argument("--kernel",type=pathlib.Path,required=True);p.add_argument("--java",required=True);p.add_argument("--javac",required=True);p.add_argument("--out",type=pathlib.Path,required=True);a=p.parse_args()
 iff=actual_repair(a.kernel,a.java,a.javac,FILES,IFF,"owner/numeric-biconditional",compile_numeric)
 only=native(a.kernel,ONLY_IF_FILES,ONLY_IF,"owner/necessary-not-sufficient")
 unless=actual_repair(a.kernel,a.java,a.javac,UNLESS_FILES,UNLESS,"owner/implicit-negative-condition",compile_unless)
 r={"schema":"asterion.control.source-objective-logical-scope-assessment/1","originalObjectivesDevelopmentAuthored":True,"manuallyEnumeratedNegativeConditionsProvided":False,"independentDriverNotProvidedToNative":True,"iff":iff,"onlyIf":only,"unless":unless,"generalLanguageQualified":False,"generalEngineeringQualified":False,"androidDeviceExecuted":False}
 a.out.write_text(json.dumps(r,indent=2)+"\n")
 def summary(e):
  n=e["actualNative"].get("nativeResult",{});return {"state":n.get("state"),"nativeQuanta":e["actualNative"].get("processQuanta"),"actualCompilerResults":{k:{f:v for f,v in x.items()if f!="sourcePins"}for k,x in e["independentExecution"].items()}}
 print(json.dumps({"iff":summary(iff),"onlyIfState":only.get("nativeResult",{}).get("state"),"unless":summary(unless)}))
 if iff["independentExecution"].get("nativeCandidate",{}).get("failures")!=0 or only.get("nativeResult",{}).get("state")!="objective-repair-not-supported" or unless["independentExecution"].get("nativeCandidate",{}).get("failures")!=0:raise SystemExit(1)
if __name__=="__main__":main()
