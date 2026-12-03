from pathlib import Path
import shutil
import subprocess

import pytest


def test_vpn_fallback_preserves_the_working_private_path(tmp_path):
    javac, java = shutil.which("javac"), shutil.which("java")
    if not javac or not java:
        pytest.skip("JDK required")
    source = (Path(__file__).resolve().parents[1]
              / "android/app/src/main/java/com/asterion/control/PairedRoutePolicy.java")
    probe = tmp_path / "Probe.java"
    probe.write_text("""
package com.asterion.control;
final class Probe {
    static void expect(boolean cellular, boolean vpn, boolean probeFailed, String expected) {
        String actual = PairedRoutePolicy.mode(cellular, vpn, probeFailed);
        if (!expected.equals(actual)) throw new AssertionError(expected + " != " + actual);
    }
    public static void main(String[] args) {
        expect(false, false, false, "lan");
        expect(false, false, true, "lan");
        expect(false, true, false, "lan");
        expect(false, true, true, "vpn");
        expect(true, false, false, "cellular");
        expect(true, true, false, "vpn");
    }
}
""", encoding="utf-8")
    subprocess.run([javac, "-d", str(tmp_path), str(source), str(probe)], check=True)
    subprocess.run([java, "-cp", str(tmp_path), "com.asterion.control.Probe"], check=True)
