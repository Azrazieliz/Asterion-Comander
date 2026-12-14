import shutil
import subprocess
from pathlib import Path
import pytest

ROOT=Path(__file__).resolve().parents[2]

def test_nexus_verified_stream(tmp_path):
    if not shutil.which("javac") or not shutil.which("java"):
        pytest.skip("Java compiler/runtime unavailable")
    source=ROOT/"android/app/src/main/java/com/asterion/control/NexusVerifiedStream.java"
    test=ROOT/"tests/native_control/NexusVerifiedStreamTest.java"
    subprocess.run(["javac","-encoding","UTF-8","-d",str(tmp_path),str(source),str(test)],check=True,timeout=30)
    subprocess.run(["java","-cp",str(tmp_path),"com.asterion.control.NexusVerifiedStreamTest"],check=True,timeout=30)
