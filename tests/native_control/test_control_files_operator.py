"""Control typed forms against real WP09 C ABI (opt-in), with separate admission checks.

The C ABI test exchanges actual requests between the production Java policy
and two fresh read-only handles. No Android picker, native JNI or device claim.
"""
import contextlib
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
from threading import Timer

import pytest

from test_control_files_roundtrip import runtime  # noqa: F401 - optional native host fixture

HERE = Path(__file__).resolve().parent
SRC = HERE.parents[1] / "android/app/src/nativeFiles/java/com/asterion/control"


@pytest.fixture(scope="module")
def driver(tmp_path_factory):
    home = os.environ.get("ASTERION_JAVA_HOME", os.environ.get("JAVA_HOME", ""))
    def binary(cmd):
        return str(Path(home) / "bin" / cmd) if home else shutil.which(cmd)
    java, javac = binary("java"), binary("javac")
    jar = os.environ.get("CONTROL_JSON_JAR") or os.environ.get("ASTERION_JSON_JAR")
    if not all(item and Path(item).is_file() for item in (java, javac, jar)):
        pytest.skip("Set CONTROL_JSON_JAR and provide a JDK for operator host checks")
    classes = tmp_path_factory.mktemp("typed-java")
    subprocess.run([javac, "-encoding", "UTF-8", "-d", str(classes), "-cp", jar,
                    str(SRC / "ControlFilesOperator.java"), str(HERE / "ControlFilesOperatorTest.java")],
                   check=True, timeout=30)
    return [java, "-Dfile.encoding=UTF-8", "-cp", os.pathsep.join((str(classes), jar)),
            "com.asterion.control.ControlFilesOperatorTest"]


def test_read_only_operator_admission(driver):
    assert subprocess.check_output(driver, text=True, timeout=15).strip() == "passed"


def drive(driver, runtime, file, name, form, before_reopen=None):
    command = [*driver, name, json.dumps(form, ensure_ascii=True)]
    with subprocess.Popen(command, stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                          text=True, encoding="utf-8") as jvm, contextlib.ExitStack() as opened:
        timer = Timer(20, jvm.kill)
        timer.start()
        phase = None
        runs = []
        try:
            for line in jvm.stdout:
                message = json.loads(line)
                if "done" in message:
                    assert phase == "run" and jvm.wait(timeout=5) == 0
                    return message["done"], runs
                if phase != message["phase"]:
                    assert message["phase"] == ("catalog" if phase is None else "run")
                    phase = message["phase"]
                    opened.close()
                    if phase == "run" and before_reopen:
                        before_reopen()
                    doc = opened.enter_context(runtime(file))
                q = message["q"]
                method = q.pop("method")
                if method in ("inspect", "capabilities"):
                    assert not q
                elif method == "object":
                    assert set(q) == {"id"}
                else:
                    assert phase == "run" and not runs and method == "run"
                    assert set(q) == {"entry", "inputs"} and q["entry"] == "Estimate/" + name
                    runs.append(q["inputs"])
                reply = doc(method, **q)
                jvm.stdin.write(json.dumps(reply, ensure_ascii=True) + "\n")
                jvm.stdin.flush()
            raise AssertionError("Java form ended before validating the native result")
        finally:
            timer.cancel()
            if jvm.poll() is None:
                jvm.kill()


def test_calculations_with_two_real_read_only_handles(driver, runtime, tmp_path):
    file = tmp_path / "Estimate.astk"
    with runtime(file, edit=True, create={"id": "Estimate", "profile": "knowledge"}) as doc:
        rev = doc("inspect")["revision"]
        for code in (
            "lineTotal(price:int,units:int,tax:int) -> int = price * units + tax",
            "within(value:int,limit:int) -> bool = value < limit",
            "label(title:string) -> string = title",
            "active(enabled:bool) -> bool = enabled",
            "constant() -> int = 42",
            # Exported but deliberately outside the standalone subset.
            "indirect() -> int = call(Estimate/constant)",
        ):
            rev = doc("compileAdd", expected=rev, source=f"asterion 2; package Estimate knowledge; export fn {code};")["revision"]
        objects = doc("inspect")["manifest"]["objects"]
    fingerprint = hashlib.sha256(file.read_bytes()).digest()
    for name, inputs, expected in (
        ("lineTotal", {"price": 13, "units": 4, "tax": -3}, 49),
        ("lineTotal", {"price": 7, "units": 9, "tax": 0}, 63),
        ("within", {"value": 8, "limit": 8}, False),
        ("label", {"title": "Été 🐕\n測定 3"}, "Été 🐕\n測定 3"),
        ("active", {"enabled": True}, True),
        ("constant", {}, 42),
    ):
        form = {k: str(v).lower() if isinstance(v, bool) else str(v) for k, v in inputs.items()}
        result, calls = drive(driver, runtime, file, name, form)
        assert set(result["offered"]) == {"lineTotal", "within", "label", "active", "constant"}
        assert calls == [inputs] and result["steps"] > 0
        assert type(result["result"]) is type(expected) and result["result"] == expected
        assert result["revision"] == rev and result["hash"] == objects[name] and result["address"] == "Estimate/" + name
        assert hashlib.sha256(file.read_bytes()).digest() == fingerprint

    def change():
        with runtime(file, edit=True) as edited:
            assert edited("compileAdd", expected=rev,
                          source="asterion 2; package Estimate knowledge; export fn other() -> int = 3;")["revision"] != rev
    result, calls = drive(driver, runtime, file, "constant", {}, change)
    assert result["changed"] and not calls and "result" not in result


@pytest.mark.skipif(not Path("/proc/self/fd").is_dir() or not hasattr(os, "O_NOFOLLOW"), reason="Linux host descriptors")
def test_private_native_descriptor_reopening(driver, runtime, tmp_path):
    folder = tmp_path / "asterion-documents"
    folder.mkdir()
    path = folder / "Estimate.astk"
    with runtime(path, edit=True, create={"id": "Estimate", "profile": "knowledge"}) as doc:
        rev = doc("compileAdd", expected=doc("inspect")["revision"], source=(
            "asterion 2; package Estimate knowledge; "
            "export fn remaining(capacity:int,used:int) -> int = capacity - used;"
        ))["revision"]
    identity = hashlib.sha256(path.read_bytes()).digest()
    descriptors = []

    @contextlib.contextmanager
    def opened(selected):
        assert selected == path
        parent = os.open(folder, os.O_RDONLY | os.O_NOFOLLOW)
        try:
            fd = os.open(f"/proc/self/fd/{parent}/{selected.name}", os.O_RDONLY | os.O_NOFOLLOW)
            try:
                descriptors.append(os.fstat(fd).st_ino)
                with runtime(Path(f"/proc/self/fd/{fd}"), presentation=False) as read:
                    yield read
            finally:
                os.close(fd)
        finally:
            os.close(parent)

    report, calls = drive(driver, opened, path, "remaining", {"capacity": "625", "used": "83"})
    assert report["result"] == 542 and report["revision"] == rev and calls == [{"capacity": 625, "used": 83}]
    assert descriptors == [path.stat().st_ino] * 2 and list(folder.iterdir()) == [path]
    assert hashlib.sha256(path.read_bytes()).digest() == identity
