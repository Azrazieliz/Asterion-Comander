#!/usr/bin/env python3
"""Actual independent Java source repair for input-dependent result relations.
No function names, labeled cases or independent test code are supplied to native discovery."""
import argparse,pathlib,json,subprocess,tempfile
from verify_control_native_source_autodiscovery import native,sha
WORKSPACE={
 "routing/WorkspaceDestination.java":"""package routing;
public final class WorkspaceDestination {
 public static String resolve(String requested,String fallback,boolean enabled) {
  return enabled ? fallback : fallback;
 }
}
""",
 "view/WorkspaceView.java":"""package view;
import routing.WorkspaceDestination;
public final class WorkspaceView {
 public static String screen(String requested,String fallback,boolean enabled) {
  return WorkspaceDestination.resolve(requested,fallback,enabled);
 }
}
""",
 "storage/WorkspaceHistory.java":"""package storage;
import routing.WorkspaceDestination;
public final class WorkspaceHistory {
 public static String record(String requested,String fallback,boolean enabled) {
  return WorkspaceDestination.resolve(requested,fallback,enabled);
 }
}
"""
}
WORKSPACE_OBJECTIVE="""The workspace destination must return requested when enabled is true.
The workspace destination must return fallback when enabled is false."""
ARCHIVE={
 "archive/ArchiveSelection.java":"""package archive;
public final class ArchiveSelection {
 public static String preferred(String chosen,String stale) { return stale; }
}
""",
 "reader/ArchiveReader.java":"""package reader;
import archive.ArchiveSelection;
public final class ArchiveReader {
 public static String open(String chosen,String stale) { return ArchiveSelection.preferred(chosen,stale); }
}
"""
}
ARCHIVE_OBJECTIVE="The archive selection must return chosen."
STRINGS='{"","a","A"," ", "other","path/to/file","résumé","日本語","line\\nbreak"," punctuation! ","0123","🚀","second","\\\"quoted\\\"","file with spaces"}'
DRIVERS={
 "workspace":"""import routing.WorkspaceDestination;
import view.WorkspaceView;
import storage.WorkspaceHistory;
public class IndependentDataflow {
 public static void main(String[] args) {
 int checks=0,failures=0;
 for(String a:VALUES) for(String b:VALUES) for(boolean enabled:new boolean[]{false,true}) {
  String wanted=enabled?a:b;
  for(String actual:new String[]{WorkspaceDestination.resolve(a,b,enabled),WorkspaceView.screen(a,b,enabled),WorkspaceHistory.record(a,b,enabled)}) {
   checks++; if(!wanted.equals(actual)) failures++;
  }
 }
 System.out.println(checks+","+failures);
 }
}""".replace("VALUES","new String[]"+STRINGS),
 "archive":"""import archive.ArchiveSelection;
import reader.ArchiveReader;
public class IndependentDataflow {
 public static void main(String[] args) {
 int checks=0,failures=0;
 for(String a:VALUES) for(String b:VALUES) {
  for(String actual:new String[]{ArchiveSelection.preferred(a,b),ArchiveReader.open(a,b)}) {
   checks++; if(!a.equals(actual)) failures++;
  }
 }
 System.out.println(checks+","+failures);
 }
}""".replace("VALUES","new String[]"+STRINGS)
}
def compile_java(files,java,javac,driver):
 with tempfile.TemporaryDirectory(prefix="control-independent-dataflow-")as tmp:
  root=pathlib.Path(tmp);sources=[]
  for path,source in {**files,"IndependentDataflow.java":driver}.items():
   f=root/path;f.parent.mkdir(parents=True,exist_ok=True);f.write_text(source);sources.append(str(f))
  build=subprocess.run([javac,"--release","17","-d",str(root/"classes"),*sources],text=True,capture_output=True)
  if build.returncode:return {"compiled":False,"error":build.stderr}
  run=subprocess.run([java,"-cp",str(root/"classes"),"IndependentDataflow"],text=True,capture_output=True,check=True)
  checks,failures=map(int,run.stdout.strip().split(","))
  return {"compiled":True,"executed":True,"checks":checks,"failures":failures,"sourcePins":{p:sha(v.encode())for p,v in files.items()}}
def main():
 p=argparse.ArgumentParser();p.add_argument("--kernel",type=pathlib.Path,required=True);p.add_argument("--java",required=True);p.add_argument("--javac",required=True);p.add_argument("--out",type=pathlib.Path,required=True);a=p.parse_args()
 results={}
 for name,files,objective in [("workspace",WORKSPACE,WORKSPACE_OBJECTIVE),("archive",ARCHIVE,ARCHIVE_OBJECTIVE)]:
  driver=DRIVERS[name]
  result=native(a.kernel,files,objective,"owner/original-"+name+"-dataflow")
  candidate=result.get("nativeResult",{}).get("candidate")or {}
  checks={"original":compile_java(files,a.java,a.javac,driver)}
  if candidate.get("sourcePath")in files and isinstance(candidate.get("replacementSource"),str):
   assert candidate["beforeSha256"]==sha(files[candidate["sourcePath"]].encode())
   checks["nativeCandidate"]=compile_java({**files,candidate["sourcePath"]:candidate["replacementSource"]},a.java,a.javac,driver)
  results[name]={"actualNative":result,"independentExecution":checks,"independentDriverSha256":sha(driver.encode())}
 report={"schema":"asterion.control.source-dataflow-objective-assessment/1","originalFixturesDevelopmentAuthored":True,"independentDriversNotProvidedToNative":True,"generalEngineeringQualified":False,"androidDeviceExecuted":False,"cases":results}
 a.out.write_text(json.dumps(report,indent=2)+"\n")
 print(json.dumps({k:{"state":v["actualNative"].get("nativeResult",{}).get("state"),"checks":{n:{f:x for f,x in row.items()if f!="sourcePins"}for n,row in v["independentExecution"].items()}}for k,v in results.items()}))
 if any(v["independentExecution"].get("original",{}).get("failures",0)==0 or v["independentExecution"].get("nativeCandidate",{}).get("failures")!=0 for v in results.values()):raise SystemExit(1)
if __name__=="__main__":main()
