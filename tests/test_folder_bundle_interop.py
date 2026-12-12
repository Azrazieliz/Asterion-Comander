"""Both production folder codecs, in both directions. No SAF, network or owner data."""
import hashlib
import os
from pathlib import Path
import shutil
import subprocess
import zipfile

import pytest

from asterion_remote import folder_bundle as bundle
from test_folder_bundle import snapshot, tree


@pytest.fixture(scope="module")
def android_roundtrip(tmp_path_factory):
    java = os.environ.get("JAVA") or shutil.which("java")
    jar = os.environ.get("CONTROL_JSON_JAR")
    if not java or not jar or not Path(jar).is_file():
        pytest.skip("JDK and CONTROL_JSON_JAR required")
    root = Path(__file__).resolve().parents[1] / "android/app/src"
    package = Path("java/com/asterion/control")
    codec = root / "main" / package / "FolderBundle.java"
    probe = (root / "androidTest" / package / "FolderBundleProbe.java").read_text(encoding="utf-8")
    # Use the same confined, real-file adapter as the Android probe, without its Context.
    start = probe.index("    private static final class LocalTree implements FolderBundle.Destination {")
    adapter = probe[start:probe.index("\n    }\n", start) + len("\n    }")]
    out = tmp_path_factory.mktemp("folder_codec")
    runner = out / "FolderExchange.java"
    runner.write_text("""package com.asterion.control;
import java.io.*;
import java.util.*;
final class FolderExchange {
""" + adapter + """
    public static void main(String[] args) throws Exception {
        File parent=new File(args[1]).getCanonicalFile(), result=new File(args[2]);
        var receipt=FolderBundle.restore(new File(args[0]),new LocalTree(parent),parent.getPath(),null);
        File source=new File(parent,receipt.root).getCanonicalFile();
        if(!result.createNewFile())throw new AssertionError("Expected new private archive");
        var packed=FolderBundle.pack(new LocalTree(source),source.getPath(),result,null);
        if(!receipt.same(packed))throw new AssertionError("Folder summary changed");
    }
}
""", encoding="utf-8")
    subprocess.run([java, "-m", "jdk.compiler/com.sun.tools.javac.Main", "-source", "17", "-target", "17",
                    "-encoding", "UTF-8", "-proc:none", "-cp", jar, "-d", str(out), str(codec), str(runner)],
                   check=True, timeout=30)
    return [java, "-cp", str(out) + os.pathsep + jar, "com.asterion.control.FolderExchange"]


@pytest.mark.parametrize("shape", ["ordinary", "early-zip64", "empty-root"])
def test_current_windows_android_folder_exchange(android_roundtrip, tmp_path, monkeypatch, shape):
    source, staging, destination, safe = tree(tmp_path)
    if shape == "empty-root":
        source = tmp_path / "Projet vide"
        source.mkdir()
    original = snapshot(source)
    windows = staging / ("windows" + bundle.SUFFIX)
    android = staging / ("android" + bundle.SUFFIX)
    java_tree = tmp_path / "java-tree"
    java_tree.mkdir()
    with monkeypatch.context() as limits:
        if shape == "early-zip64":
            limits.setattr(zipfile, "ZIP64_LIMIT", 128)
        prepared = bundle.prepare(source, windows, safe)
    assert prepared["verified"] is True
    if shape == "early-zip64":
        assert b"PK\x06\x06" in windows.read_bytes()[-200:]
    subprocess.run([*android_roundtrip, str(windows), str(java_tree), str(android)], check=True, timeout=30)
    assert hashlib.sha256(windows.read_bytes()).hexdigest() == prepared["bundle_sha256"]
    assert snapshot(java_tree / source.name) == original
    assert bundle.inspect(android) == {k: prepared[k] for k in ("root", "files", "directories", "bytes")}
    assert bundle.restore(android, destination, safe)["verified"] is True
    for parent in (java_tree, destination):
        assert list(parent.iterdir()) == [parent / source.name] and (parent / source.name).is_dir()
    assert snapshot(destination / source.name) == original == snapshot(source)
