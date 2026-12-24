#!/usr/bin/env python3
"""Independent source-fidelity evaluation when a minimal parameter token
changes byte offsets of a later called original method in the same file."""
import argparse,pathlib,json
from verify_control_native_source_autodiscovery import native,sha
from verify_control_source_dataflow_objective import compile_java,STRINGS
SOURCE="""package documents;

public final class DocumentLocation {
    public static String select(String requested, String fallback, boolean enabled) {
        // Keep the lexical structure, caller and later source declaration.
        return preserve(enabled ? fallback : fallback);
    }

    private static String preserve(String value) {
        return value;
    }
}
"""
FILES={"documents/DocumentLocation.java":SOURCE,"documents/DocumentViewer.java":"""package documents;
public final class DocumentViewer {
    public static String open(String requested,String fallback,boolean enabled) {
        return DocumentLocation.select(requested,fallback,enabled);
    }
}
"""}
OBJECTIVE="The document location must return requested when enabled is true. The document location must return fallback when enabled is false."
EXPECTED=SOURCE.replace("enabled ? fallback : fallback","enabled ? requested : fallback")
DRIVER="""import documents.DocumentLocation;
import documents.DocumentViewer;
public class IndependentDataflow {
 public static void main(String[] args) {
 int checks=0,failures=0;
 for(String a:VALUES) for(String b:VALUES) for(boolean enabled:new boolean[]{false,true}) {
  String wanted=enabled?a:b;
  for(String actual:new String[]{DocumentLocation.select(a,b,enabled),DocumentViewer.open(a,b,enabled)}) {
   checks++; if(!wanted.equals(actual)) failures++;
  }
 }
 System.out.println(checks+","+failures);
 }
}""".replace("VALUES","new String[]"+STRINGS)
def main():
 p=argparse.ArgumentParser();p.add_argument("--kernel",type=pathlib.Path,required=True);p.add_argument("--java",required=True);p.add_argument("--javac",required=True);p.add_argument("--out",type=pathlib.Path,required=True);a=p.parse_args()
 result=native(a.kernel,FILES,OBJECTIVE,"owner/original-document-source-relocation")
 candidate=result.get("nativeResult",{}).get("candidate")or {}
 checks={"original":compile_java(FILES,a.java,a.javac,DRIVER)}
 if candidate.get("sourcePath")in FILES and isinstance(candidate.get("replacementSource"),str):
  assert candidate["beforeSha256"]==sha(FILES[candidate["sourcePath"]].encode())
  checks["nativeCandidate"]=compile_java({**FILES,candidate["sourcePath"]:candidate["replacementSource"]},a.java,a.javac,DRIVER)
 exact=candidate.get("replacementSource")==EXPECTED
 report={"schema":"asterion.control.minimal-source-relocation-assessment/1","originalFixtureDevelopmentAuthored":True,"independentDriverNotProvidedToNative":True,"independentDriverSha256":sha(DRIVER.encode()),"actualNative":result,"independentExecution":checks,"exactExpectedSourceBytes":exact,"androidDeviceExecuted":False,"generalEngineeringQualified":False}
 a.out.write_text(json.dumps(report,indent=2)+"\n")
 print(json.dumps({"state":result.get("nativeResult",{}).get("state"),"exactSource":exact,"sourceTokenPatches":candidate.get("sourceTokenPatches"),"relocations":candidate.get("minimalSourceIdentityRelocations"),"alphaEquivalent":candidate.get("minimalSourceRelinkAlphaEquivalent"),"actualCompilerResults":{k:{f:v for f,v in x.items()if f!="sourcePins"}for k,x in checks.items()}}))
 if not exact or checks.get("nativeCandidate",{}).get("failures")!=0 or candidate.get("minimalSourceIdentityRelocations",0)<1 or not candidate.get("minimalSourceRelinkAlphaEquivalent"):raise SystemExit(1)
if __name__=="__main__":main()
