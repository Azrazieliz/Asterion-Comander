import os
from pathlib import Path
import shutil
import subprocess
import pytest
from native_control.cognitive_host_sources import presentation_sources
ROOT = Path(__file__).resolve().parents[1]

def test_native_presence_stays_inside_usable_frame_after_drag_rotation_and_scale(tmp_path):
    java_home = Path(os.environ.get("JAVA_HOME", "/unavailable"))
    javac = os.environ.get("JAVAC") or shutil.which("javac") or str(java_home / "bin" / "javac")
    java = os.environ.get("JAVA") or shutil.which("java") or str(java_home / "bin" / "java")
    if not Path(javac).is_file() or not Path(java).is_file(): pytest.skip("JDK required")
    source = ROOT / "android/app/src/main/java/com/asterion/control/ElysiumPlacement.java"
    harness = ROOT / "tests/java/com/asterion/control/ElysiumPlacementHarness.java"
    subprocess.run([javac,"--release","17","-d",str(tmp_path),str(source),str(harness)],check=True,timeout=30,capture_output=True,text=True)
    result = subprocess.run([java,"-cp",str(tmp_path),"com.asterion.control.ElysiumPlacementHarness"],check=True,timeout=30,capture_output=True,text=True)
    assert "elysium_placement_passed" in result.stdout

def test_result_presentation_preserves_exact_values_conflicts_and_verification_boundaries(tmp_path):
    javac = os.environ.get("JAVAC") or shutil.which("javac")
    java = os.environ.get("JAVA") or shutil.which("java")
    jar = os.environ.get("CONTROL_JSON_JAR")
    if not javac or not java or not jar or not Path(jar).is_file(): pytest.skip("JDK and CONTROL_JSON_JAR required")
    subprocess.run([javac,"--release","17","-cp",jar,"-d",str(tmp_path),*presentation_sources(tmp_path),ROOT / "tests/java/com/asterion/control/ControlCognitivePresentationHarness.java"],check=True,timeout=30,capture_output=True,text=True)
    result = subprocess.run([java,"-cp",str(tmp_path)+os.pathsep+jar,"com.asterion.control.ControlCognitivePresentationHarness"],check=True,timeout=30,capture_output=True,text=True)
    assert "cognitive_presentation_passed" in result.stdout
