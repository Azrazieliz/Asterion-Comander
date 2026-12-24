#!/usr/bin/env python3
"""Prospectively fixed original repository objectives and separately authored
compiled drivers for typed order-constraint source construction. No function
entry, input examples or driver is supplied to Control."""
import argparse, json, pathlib
from verify_control_native_source_autodiscovery import native,sha
from verify_control_source_dataflow_objective import compile_java

CASES={
 "capacity":({
 "capacity/CapacityDisposition.java":'''package capacity;
public final class CapacityDisposition {
 public static String classify(int requested,int limit) { return "exact"; }
}
''',
 "capacity/CapacityReport.java":'''package capacity;
public final class CapacityReport {
 public static String report(int requested,int limit) { return CapacityDisposition.classify(requested,limit); }
}
'''},
 """The capacity disposition must return "under" when requested is less than limit.
The capacity disposition must return "over" when requested is greater than limit.
The capacity disposition must return "exact" when requested is equal to limit.""",
 '''import capacity.CapacityDisposition;
import capacity.CapacityReport;
public class IndependentDataflow {
 public static void main(String[] args) {
 int checks=0,failures=0;
 int[] values={Integer.MIN_VALUE,Integer.MIN_VALUE+1,-65536,-2,-1,0,1,2,65536,Integer.MAX_VALUE-1,Integer.MAX_VALUE};
 for(int a:values)for(int b:values){
  String expected=a<b?"under":a>b?"over":"exact";
  for(String value:new String[]{CapacityDisposition.classify(a,b),CapacityReport.report(a,b)}){checks++;if(!expected.equals(value))failures++;}
 }
 java.util.Random rand=new java.util.Random(43);
 for(int i=0;i<10000;i++){int a=rand.nextInt(),b=rand.nextInt();if(i%3==0)b=a;String expected=Integer.compare(a,b)<0?"under":a==b?"exact":"over";
  for(String value:new String[]{CapacityDisposition.classify(a,b),CapacityReport.report(a,b)}){checks++;if(!expected.equals(value))failures++;}
 }
 System.out.println(checks+","+failures);
 }
}'''),
 "interval":({
 "interval/IntervalMembership.java":'''package interval;
public final class IntervalMembership {
 public static String classify(int value,int lower,int upper) { return "invalid"; }
}
''',
 "interval/IntervalView.java":'''package interval;
public final class IntervalView {
 public static String describe(int value,int lower,int upper) { return IntervalMembership.classify(value,lower,upper); }
}
'''},
 """The interval membership must return "invalid" when lower is greater than upper.
The interval membership must return "below" when lower is at most upper and value is less than lower.
The interval membership must return "above" when lower is at most upper and value is greater than upper.
The interval membership must return "inside" when lower is at most value and value is at most upper.""",
 '''import interval.IntervalMembership;
import interval.IntervalView;
public class IndependentDataflow {
 public static void main(String[] args) {
 int checks=0,failures=0;
 int[] values={Integer.MIN_VALUE,-65536,-2,-1,0,1,2,65536,Integer.MAX_VALUE};
 for(int v:values)for(int l:values)for(int u:values){
  String expected=l>u?"invalid":v<l?"below":v>u?"above":"inside";
  for(String value:new String[]{IntervalMembership.classify(v,l,u),IntervalView.describe(v,l,u)}){checks++;if(!expected.equals(value))failures++;}
 }
 java.util.Random rand=new java.util.Random(97);
 for(int i=0;i<10000;i++){int v=rand.nextInt(),l=rand.nextInt(),u=rand.nextInt();if(i%4==0)l=u;if(i%5==0)v=l;
  String expected=l>u?"invalid":v<l?"below":v>u?"above":"inside";
  for(String value:new String[]{IntervalMembership.classify(v,l,u),IntervalView.describe(v,l,u)}){checks++;if(!expected.equals(value))failures++;}
 }
 System.out.println(checks+","+failures);
 }
}''')
}
def main():
 p=argparse.ArgumentParser();p.add_argument("--kernel",type=pathlib.Path,required=True);p.add_argument("--java",required=True);p.add_argument("--javac",required=True);p.add_argument("--out",type=pathlib.Path,required=True);p.add_argument("--case",choices=CASES);a=p.parse_args()
 results={}
 for name,(files,objective,driver) in CASES.items():
  if a.case and a.case!=name:continue
  result=native(a.kernel,files,objective,"owner/original-"+name+"-ordered-relationship");candidate=result.get("nativeResult",{}).get("candidate")or {}
  checks={"original":compile_java(files,a.java,a.javac,driver)}
  if candidate.get("sourcePath")in files and isinstance(candidate.get("replacementSource"),str):
   assert candidate["beforeSha256"]==sha(files[candidate["sourcePath"]].encode())
   checks["nativeCandidate"]=compile_java({**files,candidate["sourcePath"]:candidate["replacementSource"]},a.java,a.javac,driver)
  results[name]={"actualNative":result,"independentExecution":checks,"independentDriverSha256":sha(driver.encode())}
  print(json.dumps({"case":name,"state":result.get("nativeResult",{}).get("state"),"checks":{n:{f:x for f,x in row.items()if f!="sourcePins"}for n,row in checks.items()}}),flush=True)
 a.out.write_text(json.dumps({"schema":"asterion.control.ordered-source-construction-assessment/1","originalFixturesDevelopmentAuthored":True,"independentDriversNotProvidedToNative":True,"generalEngineeringQualified":False,"androidDeviceExecuted":False,"cases":results},indent=2)+"\n")
 if any(v["independentExecution"].get("original",{}).get("failures",0)==0 or v["independentExecution"].get("nativeCandidate",{}).get("failures")!=0 or not any(e.get("sourceNodeOperation")=="original-objective-guarded-construction"for e in v["actualNative"].get("nativeResult",{}).get("selectedEdits",[]))for v in results.values()):raise SystemExit(1)
if __name__=="__main__":main()
