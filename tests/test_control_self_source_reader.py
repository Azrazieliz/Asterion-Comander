"""Run Control's real source reader against local build assets and a disposable cache."""
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import zipfile

import pytest

ROOT = Path(__file__).resolve().parents[1]
NAME = "android/app/src/main/java/com/asterion/control/ControlCognitionActivity.java"
IDENTITY = "a" * 64
SOURCE = b"final class ControlCognitionActivity {}\n"
CONTEXT = """
package android.content;
import java.io.*;
public final class Context {
    final File assets,cache;
    public Context(File assets,File cache){this.assets=assets;this.cache=cache;}
    public Context getAssets(){return this;}
    public File getCodeCacheDir(){return cache;}
    public InputStream open(String name)throws IOException{return new FileInputStream(new File(assets,name));}
}
"""
HOST = """
package com.asterion.control;
import android.content.Context;
import java.io.File;
final class SelfSourceHost {
    public static void main(String[] args)throws Exception{
        Context context=new Context(new File(args[0]),new File(args[1]));
        try{System.out.print(ControlSelfSource.source(context,args[2]).toString());}
        catch(java.io.IOException|SecurityException failure){
            System.err.print(failure.getMessage());System.exit(1);
        }
    }
}
"""


@pytest.fixture(scope="module")
def self_source_runner(tmp_path_factory):
    java = shutil.which("java")
    jar = os.environ.get("CONTROL_JSON_JAR")
    if not java or not jar or not Path(jar).is_file():
        pytest.skip("JDK and CONTROL_JSON_JAR required")
    target = tmp_path_factory.mktemp("self_source_classes")
    (target / "Context.java").write_text(CONTEXT)
    (target / "SelfSourceHost.java").write_text(HOST)
    source = ROOT / "android/app/src/main/java/com/asterion/control/ControlSelfSource.java"
    subprocess.run([java, "-m", "jdk.compiler/com.sun.tools.javac.Main", "-source", "17", "-target", "17",
                    "-cp", jar, "-d", str(target), str(source), str(target / "Context.java"),
                    str(target / "SelfSourceHost.java")], check=True, timeout=30)
    return [java, "-cp", str(target) + os.pathsep + jar, "com.asterion.control.SelfSourceHost"]


def pack(path, data):
    with zipfile.ZipFile(path, "w") as archive:
        archive.writestr(NAME, data)


@pytest.mark.parametrize("old,fresh,succeeds", [
    ("missing", "valid", True),
    ("truncated", "valid", True),
    ("wrong-digest", "valid", True),
    ("valid", "missing", True),
    ("truncated", "wrong-digest", False),
    ("missing", "wrong-digest", False),
])
def test_built_source_cache_recovers_only_using_verified_packaged_bytes(
        self_source_runner, tmp_path, old, fresh, succeeds):
    assets, cache = tmp_path / "assets", tmp_path / "cache"
    (assets / "control").mkdir(parents=True)
    cache.mkdir()
    index = {"identity": IDENTITY, "sources": [{"path": NAME, "bytes": len(SOURCE),
             "sha256": hashlib.sha256(SOURCE).hexdigest()}]}
    (assets / "control/self-source-index.json").write_text(json.dumps(index))
    packaged = assets / "control/self-source.zip"
    cached = cache / f"control-self-source-{IDENTITY}.zip"
    bad = b"!" * len(SOURCE)
    if old == "truncated":
        cached.write_bytes(b"unfinished cache")
    elif old != "missing":
        pack(cached, SOURCE if old == "valid" else bad)
    if fresh != "missing":
        pack(packaged, SOURCE if fresh == "valid" else bad)
    before = cached.read_bytes() if cached.exists() else None
    run = subprocess.run([*self_source_runner, str(assets), str(cache), NAME],
                         capture_output=True, text=True, timeout=15)
    assert (run.returncode == 0) is succeeds, run.stderr
    if succeeds:
        response = json.loads(run.stdout)
        assert response["identity"] == IDENTITY == response["revision"]
        assert response["content"].encode() == SOURCE
        with zipfile.ZipFile(cached) as archive:
            assert archive.read(NAME) == SOURCE
    else:
        assert not run.stdout
        assert (cached.read_bytes() if cached.exists() else None) == before
    assert {p for p in cache.iterdir()} <= {cached}
