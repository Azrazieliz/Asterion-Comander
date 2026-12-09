"""Actual staged-tree and opt-in real local container acceptance."""
import os
from pathlib import Path
import subprocess
import pytest
from asterion_remote.isolated_test_runner import _snapshot,IsolatedContainerTests

def git(root,*args):
    return subprocess.run(["git","-C",str(root),*args],check=True,capture_output=True,text=True).stdout.strip()

def fixture(root):
    root.mkdir()
    git(root,"init","-q")
    (root/"tests").mkdir()
    (root/"value.py").write_text("value=2\n",encoding="utf-8")
    (root/"tests"/"test_value.py").write_text(
        "from pathlib import Path\nfrom value import value\n"
        "def test_fixture():\n"
        "    assert value == 2\n"
        "    assert not Path('/src/.git').exists()\n"
        "    assert not Path('/src/local-secret.txt').exists()\n",encoding="utf-8")
    git(root,"add",".")

def test_snapshot_contains_exact_index_not_live_or_untracked(tmp_path):
    root=tmp_path/"work";fixture(root)
    (root/"value.py").write_text("value=999\n",encoding="utf-8")
    (root/"local-secret.txt").write_text("synthetic private data",encoding="utf-8")
    destination=tmp_path/"snapshot";destination.mkdir()
    tree=_snapshot(root,destination)
    assert tree==git(root,"write-tree")
    assert (destination/"value.py").read_text()=="value=2\n"
    assert not (destination/".git").exists()
    assert not (destination/"local-secret.txt").exists()

def test_real_container_accepts_pass_and_rejects_failure(tmp_path):
    image=os.environ.get("ASTERION_TEST_CONTAINER_IMAGE")
    if not image:pytest.skip("explicit pinned local test image not configured")
    root=tmp_path/"work";fixture(root)
    (root/"local-secret.txt").write_text("synthetic private data",encoding="utf-8")
    runner=IsolatedContainerTests(image,{"fixture1":["tests/test_value.py"]})
    passed=runner(root,"fixture1")
    assert passed["exit_code"]==0,passed
    assert passed["tree_sha"]==git(root,"write-tree")
    (root/"value.py").write_text("value=3\n",encoding="utf-8");git(root,"add","value.py")
    failed=runner(root,"fixture1")
    assert failed["exit_code"]==1,failed
    assert passed["receipt_sha256"]!=failed["receipt_sha256"]


def test_snapshot_does_not_apply_checkout_archival_rewrite_or_omit_tracked_files(tmp_path):
    root=tmp_path/"work";fixture(root)
    (root/".gitattributes").write_bytes(b"hidden.py export-ignore\nversion.txt export-subst\n")
    (root/"hidden.py").write_bytes(b"necessary_for_scope = True\n")
    (root/"version.txt").write_bytes(b"$Format:%H$\n")
    git(root,"add",".")
    destination=tmp_path/"snapshot";destination.mkdir()
    assert _snapshot(root,destination)==git(root,"write-tree")
    assert (destination/"hidden.py").read_bytes()==b"necessary_for_scope = True\n"
    assert (destination/"version.txt").read_bytes()==b"$Format:%H$\n"


def test_isolated_transcript_retains_only_tail_and_rejects_excess_output(monkeypatch):
    import hashlib
    import sys
    import asterion_remote.isolated_test_runner as runner
    monkeypatch.setattr(runner,"TEST_OUTPUT_TAIL",16)
    monkeypatch.setattr(runner,"TEST_OUTPUT_LIMIT",1024)
    code,records=runner._run_bounded_gate([sys.executable,"-c",
        "import sys; sys.stdout.buffer.write(b'x'*80); sys.stderr.buffer.write(b'y'*40)"],os.environ.copy(),5)
    assert code==0
    assert records["stdout"]==(b"x"*16,80,hashlib.sha256(b"x"*80).hexdigest())
    assert records["stderr"]==(b"y"*16,40,hashlib.sha256(b"y"*40).hexdigest())
    with pytest.raises(RuntimeError,match="isolated_test_output_limit_exceeded"):
        runner._run_bounded_gate([sys.executable,"-c","print('x'*2048)"],os.environ.copy(),5)


def test_container_retirement_requires_positive_exact_local_daemon_readback(monkeypatch):
    from types import SimpleNamespace
    import asterion_remote.isolated_test_runner as runner
    name="asterion-test-"+"a"*32
    calls=[]
    observed={"returncode":0,"stdout":b""}
    def execute(argv,**_):
        calls.append(argv)
        if argv[3]=="rm":return SimpleNamespace(returncode=1,stdout=b"")
        return SimpleNamespace(**observed)
    monkeypatch.setattr(runner.subprocess,"run",execute)
    runner._retire_gate_container(name,{})
    assert calls[0][-1]==name and "name=^/"+name+"$" in calls[1]
    observed["stdout"]=name.encode()
    with pytest.raises(RuntimeError,match="retirement_not_verified"):
        runner._retire_gate_container(name,{})
    observed.update(returncode=1,stdout=b"")
    with pytest.raises(RuntimeError,match="retirement_not_verified"):
        runner._retire_gate_container(name,{})
