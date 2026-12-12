#!/usr/bin/env python3
"""Exercise real application cognition/store/workers with the actual native JNI.
Only Android services/KeyStore and unused partner surfaces are host doubles.
"""
import argparse
import ast
import hashlib
import os
import pathlib
import subprocess
import tempfile
ROOT=pathlib.Path(__file__).resolve().parents[1]
def run(library,javac,java,json_jar):
    library=library.resolve(strict=True)
    definitions=ast.parse((ROOT/"tests/native_control/test_ControlRuntimeIntegration.py").read_text())
    stubs=next(ast.literal_eval(node.value) for node in definitions.body if isinstance(node,ast.Assign) and any(isinstance(t,ast.Name) and t.id=="STUBS" for t in node.targets))
    del stubs["com/asterion/control/NativeControlKernel.java"]
    with tempfile.TemporaryDirectory(prefix="control-runtime-jni-") as temp:
        directory=pathlib.Path(temp);sources=[]
        for name,text in stubs.items():
            path=directory/"stubs"/name;path.parent.mkdir(parents=True,exist_ok=True);path.write_text(text);sources.append(str(path))
        base=ROOT/"android/app/src/main/java/com/asterion/control"
        runtime_source=base/"ControlCognitionRuntime.java"
        runtime_source_sha=hashlib.sha256(runtime_source.read_bytes()).hexdigest()
        sources.extend(str(base/(name+".java")) for name in ("ControlCognitionRuntime","ControlCognitiveStore","ControlAffect","ControlCognitiveTasks","ControlAttentionPolicy","NativeControlKernel"))
        sources.append(str(ROOT/"tests/native_control/ControlRuntimeNativeJniTest.java"));classes=directory/"classes"
        subprocess.run([str(javac),"-J-XX:-UsePerfData","-cp",str(json_jar),"-d",str(classes),*sources],check=True)
        if hashlib.sha256(runtime_source.read_bytes()).hexdigest()!=runtime_source_sha:
            raise RuntimeError("Host runtime source changed during compilation")
        subprocess.run([str(java),"--enable-native-access=ALL-UNNAMED","-XX:-UsePerfData",
                        "-Dasterion.control.test.runtime-source-sha256="+runtime_source_sha,"-Djava.library.path="+str(library.parent),"-cp",str(classes)+os.pathsep+str(json_jar),"com.asterion.control.ControlRuntimeNativeJniTest"],check=True)
if __name__=="__main__":
    p=argparse.ArgumentParser(description=__doc__)
    for name in ("library","javac","java","json-jar"):p.add_argument("--"+name,type=pathlib.Path,required=True)
    a=p.parse_args();run(a.library,a.javac,a.java,a.json_jar)
