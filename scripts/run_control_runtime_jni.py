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
import sys
sys.dont_write_bytecode = True
from control_host_artifacts import host_library_name, stage_artifact
from verify_control_native_identity import source_identity, mismatches, verify_committed_checkout
ROOT=pathlib.Path(__file__).resolve().parents[1]
def run(library,javac,java,json_jar,harness="ControlRuntimeNativeJniTest",report=None,compile_only=False):
    if compile_only and report is not None:
        raise ValueError("Compile-only cannot produce JNI evidence")
    expected = None if compile_only else source_identity()
    if expected is not None and expected["sourceDirtyAtBuild"] != "false":
        raise ValueError("Real JNI verification requires a clean committed source checkout")
    if report is not None and report.exists():
        raise FileExistsError("Preserve earlier JNI evidence; choose a fresh report path")
    fixture=ROOT/"tests/native_control/test_ControlRuntimeIntegration.py";fixture_bytes=fixture.read_bytes()
    definitions=ast.parse(fixture_bytes)
    stubs=next(ast.literal_eval(node.value) for node in definitions.body if isinstance(node,ast.Assign) and any(isinstance(t,ast.Name) and t.id=="STUBS" for t in node.targets))
    del stubs["com/asterion/control/NativeControlKernel.java"]
    with tempfile.TemporaryDirectory(prefix="control-runtime-jni-") as temp:
        directory=pathlib.Path(temp);sources=[]
        dependency=stage_artifact(json_jar,directory/"json-java.jar")
        if not compile_only:
            libdir=directory/"lib";libdir.mkdir()
            native=stage_artifact(library,libdir/host_library_name())
        for name,text in stubs.items():
            path=directory/"stubs"/name;path.parent.mkdir(parents=True,exist_ok=True);path.write_text(text);sources.append(str(path))
        base=ROOT/"android/app/src/main/java/com/asterion/control"
        runtime_source=base/"ControlCognitionRuntime.java"
        sources.extend(str(base/(name+".java")) for name in ("ControlCognitionRuntime","ControlLawSearch","ControlClaimGraph","ControlNativeCognition","ControlCognitiveStore","ControlAcceptedMechanisms","ControlAffect","ControlCognitiveTasks","ControlAttentionPolicy","NativeControlKernel"))
        sources.append(str(ROOT/"tests/native_control/ControlRuntimeNativeJniTest.java"))
        if harness=="ControlRelationJniTest":sources.append(str(ROOT/"tests/native_control/ControlAcceptedStorageTest.java"))
        if harness!="ControlRuntimeNativeJniTest":sources.append(str(ROOT/"tests/native_control"/(harness+".java")))
        if not compile_only:
            sources.append(str(ROOT/"tests/native_control/ControlNativeBuildIdentityProbe.java"))
        production={pathlib.Path(path).relative_to(ROOT).as_posix():hashlib.sha256(pathlib.Path(path).read_bytes()).hexdigest()
                    for path in sources if pathlib.Path(path).is_relative_to(ROOT)}
        production[fixture.relative_to(ROOT).as_posix()]=hashlib.sha256(fixture_bytes).hexdigest()
        runtime_source_sha=production[runtime_source.relative_to(ROOT).as_posix()]
        committed=None if compile_only else verify_committed_checkout(
            ROOT,expected["controlSourceRevision"],sorted(production),production)
        classes=directory/"classes"
        subprocess.run([str(javac),"-J-XX:-UsePerfData","-encoding","UTF-8","--release","17",
                        "-cp",str(dependency.staged),"-d",str(classes),*sources],check=True)
        def unchanged_sources():
            return all(hashlib.sha256((ROOT/path).read_bytes()).hexdigest()==sha for path,sha in production.items())
        if not unchanged_sources() or not dependency.unchanged():
            raise RuntimeError("Host source or JSON dependency changed during compilation")
        if compile_only:
            print("Compiled Java harness only. No library loaded or JNI test executed.")
            return
        command=[str(java),"--enable-native-access=ALL-UNNAMED","-XX:-UsePerfData",
                 "-Dasterion.control.test.runtime-source-sha256="+runtime_source_sha,
                 "-Djava.library.path="+str(libdir),"-cp",str(classes)+os.pathsep+str(dependency.staged)]
        probe=subprocess.run(command+["com.asterion.control.ControlNativeBuildIdentityProbe"],
                             check=True,capture_output=True,text=True,timeout=30)
        observed=json.loads(probe.stdout.strip())
        errors=mismatches(observed,expected)
        if errors:
            raise ValueError("JNI source identity mismatch: "+json.dumps(errors))
        if not native.unchanged() or not dependency.unchanged() or not unchanged_sources() or source_identity()!=expected:
            raise RuntimeError("Source or host artifact changed before JNI execution")
        verify_committed_checkout(ROOT,expected["controlSourceRevision"],sorted(production),production)
        result=subprocess.run(command+["com.asterion.control."+harness],capture_output=True,text=True)
        print(result.stdout,end="");print(result.stderr,end="")
        unchanged=unchanged_sources() and native.unchanged() and dependency.unchanged() and source_identity()==expected
        verify_committed_checkout(ROOT,expected["controlSourceRevision"],sorted(production),production)
        receipt={"schema":"asterion.control.runtime-jni-evidence/1","harness":harness,"exitCode":result.returncode,
                 "nativeLibrarySha256":native.sha256,"jsonDependencySha256":dependency.sha256,
                 "nativeSourceIdentity":observed,"expectedSourceIdentity":expected,
                 "sourceFiles":production,"committedJavaAndFixtureCheckout":committed,"hostDoubleSourceSha256":hashlib.sha256(fixture_bytes).hexdigest(),
                 "sourcesUnchangedDuringExecution":unchanged,"stdout":result.stdout,"stderr":result.stderr,
                 "actualNativeKernel":True,"androidDeviceExecuted":False,"generalIntelligenceQualified":False}
        if report is not None:
            report.parent.mkdir(parents=True,exist_ok=True)
            with report.open("x",encoding="utf-8") as stream:
                json.dump(receipt,stream,indent=2);stream.write("\n")
        result.check_returncode()
        if not unchanged:raise RuntimeError("Native library or application source changed during this verification; repeat against a stable checkpoint")
        return receipt
if __name__=="__main__":
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("--compile-only",action="store_true",help="Check Java harness without emitting JNI evidence")
    p.add_argument("--library",type=pathlib.Path)
    for name in ("javac","java","json-jar"):p.add_argument("--"+name,type=pathlib.Path,required=True)
    p.add_argument("--harness",choices=["ControlRuntimeNativeJniTest","ControlRelationJniTest","ControlCognitionContinuationJniTest","ControlCognitiveResourceRenewalTest","ControlCognitiveAdaptiveResourcesTest","ControlIntellectualAcquisitionJniTest"],default="ControlRuntimeNativeJniTest")
    p.add_argument("--report",type=pathlib.Path)
    a=p.parse_args()
    if not a.compile_only and a.library is None:p.error("JNI execution requires --library")
    if a.compile_only and a.report is not None:p.error("Compile-only cannot produce JNI evidence")
    run(a.library,a.javac,a.java,a.json_jar,a.harness,a.report,a.compile_only)
