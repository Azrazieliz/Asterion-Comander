#!/usr/bin/env python3
"""Run the actual Android application's JNI wrapper in an isolated host JVM."""
import argparse
import pathlib
import subprocess
import tempfile
ROOT=pathlib.Path(__file__).resolve().parents[1]
def run(library,javac,java,json_jar):
    library=library.resolve(strict=True)
    if library.name!="libcontrol_intelligence.so":raise ValueError("Exact built native Control shared library required")
    with tempfile.TemporaryDirectory(prefix="control-native-jni-") as temp:
        subprocess.run([str(javac),"-J-XX:-UsePerfData","--release","17","-cp",str(json_jar),"-d",temp,str(ROOT/"android/app/src/main/java/com/asterion/control/NativeControlKernel.java"),str(ROOT/"tests/native_control/ControlNativeJniTest.java")],check=True)
        subprocess.run([str(java),"--enable-native-access=ALL-UNNAMED","-XX:-UsePerfData","-Djava.library.path="+str(library.parent),"-cp",temp+":"+str(json_jar),"com.asterion.control.ControlNativeJniTest"],check=True)
if __name__=="__main__":
    parser=argparse.ArgumentParser(description=__doc__);parser.add_argument("--library",type=pathlib.Path,required=True);parser.add_argument("--javac",type=pathlib.Path,required=True)
    parser.add_argument("--java",type=pathlib.Path,required=True);parser.add_argument("--json-jar",type=pathlib.Path,required=True);args=parser.parse_args();run(args.library,args.javac,args.java,args.json_jar)
