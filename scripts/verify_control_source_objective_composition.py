#!/usr/bin/env python3
"""Independent linked source cases where the requested computation did not
exist in the original function or downstream modules. Native receives only
the original natural objective and source bytes, not evaluation drivers."""
import argparse,pathlib,json
from verify_control_native_source_autodiscovery import native,sha
from verify_control_source_dataflow_objective import compile_java,STRINGS
PATH_FILES={"navigation/PathDisplay.java":"""package navigation;
public final class PathDisplay {
 public static String text(String directory,String filename) { return filename; }
}
""","navigation/PathViewer.java":"""package navigation;
public final class PathViewer {
 public static String show(String directory,String filename) { return PathDisplay.text(directory,filename); }
}
""","navigation/PathHistory.java":"""package navigation;
public final class PathHistory {
 public static String save(String directory,String filename) { return PathDisplay.text(directory,filename); }
}
"""}
PATH_OBJECTIVE='The path display must return directory followed by "/" followed by filename.'
BADGE_FILES={"badge/NameBadge.java":"""package badge;
public final class NameBadge {
 public static String label(String first,String last,String code) { return first; }
}
""","badge/BadgePrinter.java":"""package badge;
public final class BadgePrinter {
 public static String print(String first,String last,String code) { return NameBadge.label(first,last,code); }
}
"""}
BADGE_OBJECTIVE='The name badge must return "[" followed by code followed by "] " followed by first followed by " " followed by last.'
DRIVERS={
 "path":"""import navigation.PathDisplay;
import navigation.PathViewer;
import navigation.PathHistory;
public class IndependentDataflow {
 public static void main(String[] args) {
 int checks=0,failures=0;
 for(String a:VALUES) for(String b:VALUES) {
  String wanted=a+"/"+b;
  for(String actual:new String[]{PathDisplay.text(a,b),PathViewer.show(a,b),PathHistory.save(a,b)}) {
   checks++; if(!wanted.equals(actual)) failures++;
  }
 }
 System.out.println(checks+","+failures);
 }
}""".replace("VALUES","new String[]"+STRINGS),
 "badge":"""import badge.NameBadge;
import badge.BadgePrinter;
public class IndependentDataflow {
 public static void main(String[] args) {
 int checks=0,failures=0;
 for(String a:VALUES) for(String b:VALUES) for(String c:VALUES) {
  String wanted="["+c+"] "+a+" "+b;
  for(String actual:new String[]{NameBadge.label(a,b,c),BadgePrinter.print(a,b,c)}) {
   checks++; if(!wanted.equals(actual)) failures++;
  }
 }
 System.out.println(checks+","+failures);
 }
}""".replace("VALUES","new String[]"+STRINGS)
}
def main():
 p=argparse.ArgumentParser();p.add_argument("--kernel",type=pathlib.Path,required=True);p.add_argument("--java",required=True);p.add_argument("--javac",required=True);p.add_argument("--out",type=pathlib.Path,required=True);a=p.parse_args()
 results={}
 for name,files,objective in [("path",PATH_FILES,PATH_OBJECTIVE),("badge",BADGE_FILES,BADGE_OBJECTIVE)]:
  driver=DRIVERS[name];result=native(a.kernel,files,objective,"owner/original-"+name+"-composition");candidate=result.get("nativeResult",{}).get("candidate")or {}
  checks={"original":compile_java(files,a.java,a.javac,driver)}
  if candidate.get("sourcePath")in files and isinstance(candidate.get("replacementSource"),str):
   assert candidate["beforeSha256"]==sha(files[candidate["sourcePath"]].encode())
   checks["nativeCandidate"]=compile_java({**files,candidate["sourcePath"]:candidate["replacementSource"]},a.java,a.javac,driver)
  results[name]={"actualNative":result,"independentExecution":checks,"independentDriverSha256":sha(driver.encode())}
 report={"schema":"asterion.control.source-objective-composition-assessment/1","originalFixturesDevelopmentAuthored":True,"independentDriversNotProvidedToNative":True,"originalComputationAbsent":True,"generalEngineeringQualified":False,"androidDeviceExecuted":False,"cases":results}
 a.out.write_text(json.dumps(report,indent=2)+"\n")
 print(json.dumps({k:{"state":v["actualNative"].get("nativeResult",{}).get("state"),"checks":{n:{f:x for f,x in row.items()if f!="sourcePins"}for n,row in v["independentExecution"].items()}}for k,v in results.items()}))
 if any(v["independentExecution"].get("original",{}).get("failures",0)==0 or v["independentExecution"].get("nativeCandidate",{}).get("failures")!=0 or not any(e.get("sourceNodeOperation")=="original-objective-expression-construction"for e in v["actualNative"].get("nativeResult",{}).get("selectedEdits",[]))for v in results.values()):raise SystemExit(1)
if __name__=="__main__":main()
