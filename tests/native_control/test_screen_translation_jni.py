"""Actual native translation of one selected text region, with capture permission doubles."""
import os
from pathlib import Path
import shutil
import subprocess
import pytest

ROOT=Path(__file__).resolve().parents[2]
SRC=ROOT/"android/app/src/main/java/com/asterion/control"

def test_selected_screen_translation_is_transient_and_revocable(tmp_path):
    javac=os.environ.get("JAVAC") or shutil.which("javac")
    java=os.environ.get("JAVA") or shutil.which("java")
    jar=os.environ.get("CONTROL_JSON_JAR")
    library=Path(os.environ.get("CONTROL_NATIVE_LIBRARY",ROOT/"native/control-intelligence/target/debug/libcontrol_intelligence.so"))
    if not javac or not java or not jar or not Path(jar).is_file() or not library.is_file():
        pytest.skip("JDK, JSON and actual native shared library required")
    fixture=tmp_path/"ScreenAuthority.java"
    fixture.write_text("""package com.asterion.control;
class ControlScreenContext { static final long FRESH_MS=2500; static final class Session {} }
class ControlAccessibilityService {static ControlAccessibilityService active=new ControlAccessibilityService();}
class CaptureService {static final class Frame {long generation=42;}
    static final Frame frame=new Frame();static final ControlScreenContext.Session session=new ControlScreenContext.Session();
    static Frame currentFrame(long fresh){return frame;}
    static ControlScreenContext.Session observationSession(Frame f){return f==frame?session:null;}
}
""")
    from cognitive_host_sources import presentation_sources
    files=presentation_sources(tmp_path)+[SRC/"ElysiumInitiative.java",SRC/"ControlScreenTranslation.java",
        SRC/"ControlScreenSearch.java",SRC/"ControlScreenTemporal.java",ROOT/"tests/native_control/ControlScreenTemporalHost.java",ROOT/"tests/native_control/ControlScreenTemporalJniTest.java",ROOT/"tests/native_control/ControlViewportHost.java"]
    files.extend([fixture,ROOT/"tests/native_control/ControlScreenTranslationJniTest.java"])
    compiled=subprocess.run([javac,"--release","17","-encoding","UTF-8","-cp",jar,"-d",str(tmp_path),*map(str,files)],
                   capture_output=True,text=True,timeout=60)
    assert compiled.returncode==0,compiled.stderr
    result=subprocess.run([java,"--enable-native-access=ALL-UNNAMED","-Djava.library.path="+str(library.resolve().parent),
                           "-cp",str(tmp_path)+os.pathsep+jar,"com.asterion.control.ControlScreenTranslationJniTest"],
                          capture_output=True,text=True,timeout=120)
    assert result.returncode==0,result.stderr
    print(result.stdout)
    assert "Actual native screen text translation and revocation boundary passed" in result.stdout
    for main, marker in (("ControlScreenTemporalHost","Temporal host contract passed"),("ControlScreenTemporalJniTest","Actual native temporal bridge passed")):
        temporal=subprocess.run([java,"--enable-native-access=ALL-UNNAMED","-Djava.library.path="+str(library.resolve().parent),"-cp",str(tmp_path)+os.pathsep+jar,"com.asterion.control."+main],capture_output=True,text=True,timeout=120)
        assert temporal.returncode==0,temporal.stderr
        assert marker in temporal.stdout
