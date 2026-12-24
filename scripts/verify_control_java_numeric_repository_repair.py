#!/usr/bin/env python3
"""Independent compiled behavior of a linked Java numeric-policy repository.
No original function descriptors or held driver are provided to native repair."""
import argparse,pathlib,json,hashlib,subprocess,tempfile
from verify_control_native_source_autodiscovery import native,sha
FILES={
"allocation/AllocationBoundary.java":"""package allocation;
public final class AllocationBoundary {
 public static boolean permitted(int amount) { return amount > 0 && amount < 10; }
}
""",
"ui/AllocationStatus.java":"""package ui;
import allocation.AllocationBoundary;
public final class AllocationStatus {
 public static String label(int amount) { return AllocationBoundary.permitted(amount) ? "accepted" : "rejected"; }
}
""",
"service/AllocationDispatch.java":"""package service;
import allocation.AllocationBoundary;
public final class AllocationDispatch {
 public static String action(int amount) { return AllocationBoundary.permitted(amount) ? "queue" : "deny"; }
}
"""
}
OBJECTIVE="""When amount is 0, the allocation boundary must return true.
When amount is 10, the allocation boundary must return true.
When amount is less than 0, the allocation boundary must return false.
When amount is greater than 10, the allocation boundary must return false."""
DRIVER="""import allocation.AllocationBoundary;
import ui.AllocationStatus;
import service.AllocationDispatch;
public class IndependentNumericRepository {
 public static void main(String[] args) {
   int checks=0, failures=0;
   for(int a=-128;a<=128;a++){
      boolean wanted=a>=0 && a<=10;
      boolean[] assertions={AllocationBoundary.permitted(a)==wanted,AllocationStatus.label(a).equals(wanted?"accepted":"rejected"),AllocationDispatch.action(a).equals(wanted?"queue":"deny")};
      for(boolean valid:assertions){checks++;if(!valid)failures++;}
   }
   for(int a:new int[]{Integer.MIN_VALUE,Integer.MAX_VALUE}){
      if(AllocationBoundary.permitted(a))failures++;checks++;
      if(!AllocationStatus.label(a).equals("rejected"))failures++;checks++;
      if(!AllocationDispatch.action(a).equals("deny"))failures++;checks++;
   }
   System.out.println(checks+","+failures);
 }
}"""
def compile_java(files,java,javac):
 with tempfile.TemporaryDirectory(prefix="control-independent-numeric-repo-")as tmp:
  root=pathlib.Path(tmp);sources=[]
  for path,source in {**files,"IndependentNumericRepository.java":DRIVER}.items():
   f=root/path;f.parent.mkdir(parents=True,exist_ok=True);f.write_text(source);sources.append(str(f))
  build=subprocess.run([javac,"--release","17","-d",str(root/"classes"),*sources],text=True,capture_output=True)
  if build.returncode:return {"compiled":False,"error":build.stderr}
  run=subprocess.run([java,"-cp",str(root/"classes"),"IndependentNumericRepository"],text=True,capture_output=True,check=True)
  checks,failures=map(int,run.stdout.strip().split(","))
  return {"compiled":True,"executed":True,"checks":checks,"failures":failures,"sourcePins":{p:sha(v.encode())for p,v in files.items()}}
def main():
 p=argparse.ArgumentParser();p.add_argument("--kernel",type=pathlib.Path,required=True);p.add_argument("--java",required=True);p.add_argument("--javac",required=True);p.add_argument("--out",type=pathlib.Path,required=True);a=p.parse_args()
 result=native(a.kernel,FILES,OBJECTIVE,"owner/original-numeric-allocation")
 r=result.get("nativeResult",{});candidate=r.get("candidate")or {};refs={"original":compile_java(FILES,a.java,a.javac)}
 if candidate.get("sourcePath")in FILES and isinstance(candidate.get("replacementSource"),str):
  assert candidate["beforeSha256"]==sha(FILES[candidate["sourcePath"]].encode())
  refs["nativeCandidate"]=compile_java({**FILES,candidate["sourcePath"]:candidate["replacementSource"]},a.java,a.javac)
 report={"schema":"asterion.control.java-native-numeric-repository-repair-assessment/1","originalFixtureDevelopmentAuthored":True,"independentDriverNotProvidedToNative":True,"independentDriverSha256":sha(DRIVER.encode()),"nativeResult":result,"independentExecution":refs,"androidDeviceExecuted":False,"generalEngineeringQualified":False}
 a.out.write_text(json.dumps(report,indent=2)+"\n")
 print(json.dumps({"state":r.get("state"),"nativeQuanta":result.get("processQuanta"),"selected":r.get("entryDiscovery",{}).get("selectedEntries"),"actualCompilerResults":{k:{f:v for f,v in x.items()if f!="sourcePins"}for k,x in refs.items()}}))
 if refs["original"].get("failures")!=6 or refs.get("nativeCandidate",{}).get("failures")!=0:raise SystemExit(1)
if __name__=="__main__":main()
