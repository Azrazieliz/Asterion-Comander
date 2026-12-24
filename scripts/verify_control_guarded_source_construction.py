#!/usr/bin/env python3
"""Independent linked original repository objectives requiring field-to-field
conditions and construction of an absent guarded decision mechanism. Native
gets no entry point, manually authored behavioral example or compiler driver."""
import argparse,pathlib,json
from verify_control_native_source_autodiscovery import native,sha
from verify_control_source_dataflow_objective import compile_java,STRINGS
MERGE={
 "reconcile/VersionMerge.java":"""package reconcile;
public final class VersionMerge {
 public static String resolve(String base,String local,String remote) { return local; }
}
""",
 "reconcile/VersionView.java":"""package reconcile;
public final class VersionView {
 public static String display(String base,String local,String remote) { return VersionMerge.resolve(base,local,remote); }
}
""",
 "reconcile/VersionJournal.java":"""package reconcile;
public final class VersionJournal {
 public static String record(String base,String local,String remote) { return VersionMerge.resolve(base,local,remote); }
}
"""
}
MERGE_OBJECTIVE="""The version merge must return remote when local is equal to base and remote is not equal to base.
The version merge must return local when remote is equal to base and local is not equal to base.
The version merge must return local when local is equal to remote.
The version merge must return "conflict" when local is not equal to base and remote is not equal to base and local is not equal to remote."""
PREVIEW={
 "preview/PreviewSelection.java":"""package preview;
public final class PreviewSelection {
 public static String choose(String requested,String preferred,String fallback,String placeholder) { return preferred; }
}
""",
 "preview/PreviewViewer.java":"""package preview;
public final class PreviewViewer {
 public static String display(String requested,String preferred,String fallback,String placeholder) { return PreviewSelection.choose(requested,preferred,fallback,placeholder); }
}
"""
}
PREVIEW_OBJECTIVE="""The preview selection must return preferred when requested is equal to preferred.
The preview selection must return fallback when requested is not equal to preferred and requested is equal to fallback.
The preview selection must return placeholder when requested is not equal to preferred and requested is not equal to fallback."""
DRIVERS={
 "merge":"""import reconcile.VersionMerge;
import reconcile.VersionView;
import reconcile.VersionJournal;
public class IndependentDataflow {
 public static void main(String[] args) {
 int checks=0,failures=0;
 for(String base:VALUES) for(String local:VALUES) for(String remote:VALUES) {
  String wanted=local.equals(remote)?local:local.equals(base)?remote:remote.equals(base)?local:"conflict";
  for(String value:new String[]{VersionMerge.resolve(base,local,remote),VersionView.display(base,local,remote),VersionJournal.record(base,local,remote)}){
   checks++;if(!wanted.equals(value))failures++;
  }
 }
 System.out.println(checks+","+failures);
 }
}""".replace("VALUES","new String[]"+STRINGS),
 "preview":"""import preview.PreviewSelection;
import preview.PreviewViewer;
public class IndependentDataflow {
 public static void main(String[] args) {
 int checks=0,failures=0;
 String[] values={"","a","A","other","日本語","🚀","path/to/file","unavailable"};
 for(String requested:values)for(String preferred:values)for(String fallback:values)for(String placeholder:values){
  String wanted=requested.equals(preferred)?preferred:requested.equals(fallback)?fallback:placeholder;
  for(String value:new String[]{PreviewSelection.choose(requested,preferred,fallback,placeholder),PreviewViewer.display(requested,preferred,fallback,placeholder)}){
   checks++;if(!wanted.equals(value))failures++;
  }
 }
 System.out.println(checks+","+failures);
 }
}"""
}
def main():
 p=argparse.ArgumentParser();p.add_argument("--kernel",type=pathlib.Path,required=True);p.add_argument("--java",required=True);p.add_argument("--javac",required=True);p.add_argument("--out",type=pathlib.Path,required=True);a=p.parse_args()
 results={}
 for name,files,objective in [("merge",MERGE,MERGE_OBJECTIVE),("preview",PREVIEW,PREVIEW_OBJECTIVE)]:
  driver=DRIVERS[name];result=native(a.kernel,files,objective,"owner/original-"+name+"-guarded-relationship");candidate=result.get("nativeResult",{}).get("candidate")or {}
  checks={"original":compile_java(files,a.java,a.javac,driver)}
  if candidate.get("sourcePath")in files and isinstance(candidate.get("replacementSource"),str):
   assert candidate["beforeSha256"]==sha(files[candidate["sourcePath"]].encode())
   checks["nativeCandidate"]=compile_java({**files,candidate["sourcePath"]:candidate["replacementSource"]},a.java,a.javac,driver)
  results[name]={"actualNative":result,"independentExecution":checks,"independentDriverSha256":sha(driver.encode())}
  print(json.dumps({"case":name,"state":result.get("nativeResult",{}).get("state"),"checks":{n:{f:x for f,x in row.items()if f!="sourcePins"}for n,row in checks.items()}}),flush=True)
 report={"schema":"asterion.control.guarded-source-construction-assessment/1","originalFixturesDevelopmentAuthored":True,"independentDriversNotProvidedToNative":True,"originalGuardedComputationAbsent":True,"generalEngineeringQualified":False,"androidDeviceExecuted":False,"cases":results}
 a.out.write_text(json.dumps(report,indent=2)+"\n")
 if any(v["independentExecution"].get("original",{}).get("failures",0)==0 or v["independentExecution"].get("nativeCandidate",{}).get("failures")!=0 or not any(e.get("sourceNodeOperation")=="original-objective-guarded-construction"for e in v["actualNative"].get("nativeResult",{}).get("selectedEdits",[]))for v in results.values()):raise SystemExit(1)
if __name__=="__main__":main()
