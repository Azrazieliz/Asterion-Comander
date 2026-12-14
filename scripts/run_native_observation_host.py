#!/usr/bin/env python3
"""Run bounded native-observation transport and optional retained screen host tests.

No real capture, sensor, Android service or native semantic engine is started.
The retained fixtures use generated JPEGs and explicit Android boundary doubles.
The transport fixtures use controlled native responses, independently checking
authority, frame identity, pixel digest, freshness and raw-array destruction.
"""
import argparse
import ast
import os
from pathlib import Path
import shutil
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[1]
HARNESS_NAMES = (
    "NativeObservationTransportTest",
    "NativeObservationTilesTest",
    "EH01ObservationPublicationTest",
)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--json-jar", type=Path, required=True, help="Existing approved org.json jar")
    parser.add_argument("--java", default=shutil.which("java"))
    parser.add_argument("--javac", help="Optional installed javac; defaults to installed compiler module")
    parser.add_argument("--strict-release", action="store_true", help="Require --release 17 (full JDK with ct.sym)")
    parser.add_argument("--retained-screen", action="store_true", help="Also execute retained generated-JPEG screen fixtures")
    args = parser.parse_args()
    jar = args.json_jar.resolve(strict=True)
    if not args.java:
        parser.error("Installed Java with compiler module is required")
    compiler = [args.javac] if args.javac else [args.java, "-m", "jdk.compiler/com.sun.tools.javac.Main"]
    language = ["--release", "17"] if args.strict_release else ["-source", "17", "-target", "17"]
    sources = [ROOT / "android/app/src/main/java/com/asterion/control/NativeObservationTransport.java",
               *(ROOT / "tests/native_control" / (name + ".java") for name in HARNESS_NAMES)]
    with tempfile.TemporaryDirectory(prefix="asterion-observation-host-") as temporary:
        cases = []
        if args.retained_screen:
            path = ROOT / "tests/native_control/test_control_screen_context.py"
            tree = ast.parse(path.read_text(encoding="utf-8"))
            host = next(ast.literal_eval(node.value) for node in tree.body
                        if isinstance(node, ast.Assign)
                        and any(isinstance(target, ast.Name) and target.id == "HOST" for target in node.targets))
            for name, text in host.items():
                target = Path(temporary) / name
                target.parent.mkdir(parents=True, exist_ok=True)
                target.write_text(text, encoding="utf-8")
                sources.append(target)
            sources += [ROOT / "android/app/src/main/java/com/asterion/control/ControlScreenContext.java",
                        ROOT / "android/app/src/main/java/com/asterion/control/PhoneDisplayPolicy.java",
                        ROOT / "tests/native_control/ControlScreenContextTest.java"]
            function = next(node for node in tree.body if isinstance(node, ast.FunctionDef)
                            and node.name == "test_screen_observation")
            for mark in function.decorator_list:
                if (isinstance(mark, ast.Call) and isinstance(mark.func, ast.Attribute)
                        and mark.func.attr == "parametrize" and ast.literal_eval(mark.args[0]) == "case"):
                    cases = ast.literal_eval(mark.args[1])
            if not cases:
                raise RuntimeError("Retained screen fixture cases were not found")
        print("Host Java compile: " + " ".join(language) + "; Android=false", flush=True)
        subprocess.run(compiler + language + ["-encoding", "UTF-8", "-cp", str(jar), "-d", temporary,
                                             *map(str, sources)], check=True, timeout=60)
        java = [args.java, "-Djava.awt.headless=true", "-cp", temporary + os.pathsep + str(jar)]
        for name in HARNESS_NAMES:
            subprocess.run(java + ["com.asterion.control." + name], check=True, timeout=30)
        for case in cases:
            subprocess.run(java + ["com.asterion.control.ControlScreenContextTest", case], check=True, timeout=15)
        if cases:
            print(f"PASS retained_screen_observation cases={len(cases)}; fixtures=generated_JPEG; native_semantics=unavailable_double; Android=false")


if __name__ == "__main__":
    main()
