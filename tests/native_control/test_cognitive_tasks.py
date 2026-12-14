"""Exercise the real durable scheduler on a host; no Android runtime or native model."""
import os
from pathlib import Path
import shutil
import subprocess

import pytest


ROOT = Path(__file__).resolve().parents[2]


def run_host_cases(tmp_path, app_names, tests):
    home = os.environ.get("ASTERION_JAVA_HOME") or os.environ.get("JAVA_HOME")
    javac = str(Path(home) / "bin" / "javac") if home else shutil.which("javac")
    java = str(Path(home) / "bin" / "java") if home else shutil.which("java")
    jar = os.environ.get("ASTERION_JSON_JAR") or os.environ.get("CONTROL_JSON_JAR")
    if not all(item and Path(item).is_file() for item in (javac, java, jar)):
        pytest.skip("Set ASTERION_JAVA_HOME and ASTERION_JSON_JAR for scheduler JVM tests")
    app = ROOT / "android/app/src/main/java/com/asterion/control"
    suite = Path(__file__).resolve().parent
    classes = tmp_path / "classes"
    classes.mkdir()
    sources = [app / f"{name}.java" for name in app_names]
    sources.extend(suite / f"{name}.java" for name in tests)
    compiled = subprocess.run(
        [javac, "-encoding", "UTF-8", "-cp", jar, "-d", str(classes), *map(str, sources)],
        text=True, capture_output=True, timeout=60,
    )
    assert compiled.returncode == 0, compiled.stdout + compiled.stderr
    for name, marker in tests.items():
        result = subprocess.run(
            [java, f"-Djava.io.tmpdir={tmp_path}", "-cp", os.pathsep.join((str(classes), jar)),
             f"com.asterion.control.{name}"],
            text=True, capture_output=True, timeout=120,
        )
        assert result.returncode == 0, result.stdout + result.stderr
        assert marker in result.stdout, result.stdout + result.stderr
        print(result.stdout.strip())


def test_durable_tasks_and_grounded_continuations(tmp_path):
    run_host_cases(tmp_path, ("ControlAttentionPolicy", "ControlCognitiveTasks"), {
        "ControlCognitiveTasksTest": "durable worker behavior assertions passed",
        "ControlReasoningContinuationTest": "scheduler continuation assertions passed",
    })


def test_exact_resource_admission(tmp_path):
    run_host_cases(tmp_path, ("ControlAttentionPolicy",), {
        "EH01ResourceAdmissionRegressionTest": "18 actual production-class assertions passed",
    })
