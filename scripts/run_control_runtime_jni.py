#!/usr/bin/env python3
"""Exercise real application cognition/store/workers with the actual native JNI.
Only Android services/KeyStore and unused partner surfaces are host doubles.
"""
import argparse
import ast
import hashlib
import json
import os
import pathlib
import subprocess
import tempfile
ROOT=pathlib.Path(__file__).resolve().parents[1]
def run(library,javac,java,json_jar,harness="ControlRuntimeNativeJniTest",report=None):
    library=library.resolve(strict=True)
    native_sha=hashlib.sha256(library.read_bytes()).hexdigest()
    fixture=ROOT/"tests/native_control/test_ControlRuntimeIntegration.py";fixture_bytes=fixture.read_bytes()
    definitions=ast.parse(fixture_bytes)
    stubs=next(ast.literal_eval(node.value) for node in definitions.body if isinstance(node,ast.Assign) and any(isinstance(t,ast.Name) and t.id=="STUBS" for t in node.targets))
    del stubs["com/asterion/control/NativeControlKernel.java"]
    with tempfile.TemporaryDirectory(prefix="control-runtime-jni-") as temp:
        directory=pathlib.Path(temp);sources=[]
        for name,text in stubs.items():
            path=directory/"stubs"/name;path.parent.mkdir(parents=True,exist_ok=True);path.write_text(text);sources.append(str(path))
        base=ROOT/"android/app/src/main/java/com/asterion/control"
        runtime_source=base/"ControlCognitionRuntime.java"
        runtime_source_sha=hashlib.sha256(runtime_source.read_bytes()).hexdigest()
        sources.extend(str(base/(name+".java")) for name in ("ControlCognitionRuntime","ControlResourcePulse","ControlRetainedSkill","ControlConnectionEvidence","AssistantMemorySearch","ProjectSourceIndex","ProjectSourceText","ControlNativeCognition","AssistantActionRecord","ControlCognitiveStore","ControlAffect","ControlImageMeasurements","ControlImageEvidence","ControlVisualGlyphModel","ControlVisualRaster","ControlVisualTextLines","ControlVisualIconRecognition","ControlVisualLayoutModel","ControlVisualChartAnalysis","ControlVisualDiagramAnalysis","ControlVisualDiagramPaths","ElysiumInitiative","ControlCognitiveTasks","ControlTaskIdentity","ControlAttentionPolicy","ControlCapabilityReadout","ControlDocumentAcquisition","ControlCorpusAcquisition","ControlRepositoryAcquisition","ControlRepositoryFocus","ControlRepositoryEvidence","ControlWorkEvidence","ControlReviewedContinuation","ControlReviewedLocalWork","ControlReviewedWorkProgress","ControlReviewedWorkflowLearning","ControlLanguageTrial","ControlProjectKnowledge","SourceStructureLookup","DocumentLookup","DocumentEvidence","ControlCognitivePresentation","ControlCognitiveResult","AssistantStructured","AssistantResearchPlan","AssistantPartnerEvidence","PartnerDispatchPolicy","NativeControlKernel"))
        sources.append(str(ROOT/"tests/native_control/ControlRuntimeNativeJniTest.java"))
        if harness!="ControlRuntimeNativeJniTest":sources.append(str(ROOT/"tests/native_control"/(harness+".java")))
        if harness=="ControlProjectKnowledgeJniTest":sources.append(str(ROOT/"tests/native_control/ControlVisualTextLinesTest.java"))
        production={str(pathlib.Path(path).relative_to(ROOT)):hashlib.sha256(pathlib.Path(path).read_bytes()).hexdigest()
                    for path in sources if pathlib.Path(path).is_relative_to(ROOT)}
        production[str(fixture.relative_to(ROOT))]=hashlib.sha256(fixture_bytes).hexdigest()
        classes=directory/"classes"
        subprocess.run([str(javac),"-J-XX:-UsePerfData","-cp",str(json_jar),"-d",str(classes),*sources],check=True)
        if hashlib.sha256(runtime_source.read_bytes()).hexdigest()!=runtime_source_sha:
            raise RuntimeError("Host runtime source changed during compilation")
        result=subprocess.run([str(java),"--enable-native-access=ALL-UNNAMED","-XX:-UsePerfData",
                        "-Dasterion.control.test.runtime-source-sha256="+runtime_source_sha,"-Djava.library.path="+str(library.parent),"-cp",str(classes)+os.pathsep+str(json_jar),"com.asterion.control."+harness],capture_output=True,text=True)
        print(result.stdout,end="");print(result.stderr,end="")
        unchanged=all(hashlib.sha256((ROOT/path).read_bytes()).hexdigest()==sha for path,sha in production.items())
        unchanged=unchanged and hashlib.sha256(library.read_bytes()).hexdigest()==native_sha
        receipt={"schema":"asterion.control.runtime-jni-evidence/1","harness":harness,"exitCode":result.returncode,
                 "nativeLibrarySha256":native_sha,"jsonDependencySha256":hashlib.sha256(json_jar.read_bytes()).hexdigest(),
                 "sourceFiles":production,"hostDoubleSourceSha256":hashlib.sha256(fixture_bytes).hexdigest(),
                 "sourcesUnchangedDuringExecution":unchanged,"stdout":result.stdout,"stderr":result.stderr,
                 "actualNativeKernel":True,"androidDeviceExecuted":False,"generalIntelligenceQualified":False}
        if report is not None:report.parent.mkdir(parents=True,exist_ok=True);report.write_text(json.dumps(receipt,indent=2)+"\n")
        result.check_returncode()
        if not unchanged:raise RuntimeError("Native library or application source changed during this verification; repeat against a stable checkpoint")
        return receipt
if __name__=="__main__":
    p=argparse.ArgumentParser(description=__doc__)
    for name in ("library","javac","java","json-jar"):p.add_argument("--"+name,type=pathlib.Path,required=True)
    p.add_argument("--harness",choices=["ControlRuntimeNativeJniTest","ControlCognitionContinuationJniTest","ControlCognitiveResourceRenewalTest","ControlCognitiveAdaptiveResourcesTest","ControlIntellectualAcquisitionJniTest","ControlDocumentAcquisitionJniTest","ControlRepositoryAcquisitionJniTest","ControlLanguageTrialJniTest","ControlProjectKnowledgeJniTest","ControlContextCopyEditJniTest","ControlProtocolRuntimeJniTest"],default="ControlRuntimeNativeJniTest")
    p.add_argument("--report",type=pathlib.Path)
    a=p.parse_args();run(a.library,a.javac,a.java,a.json_jar,a.harness,a.report)
