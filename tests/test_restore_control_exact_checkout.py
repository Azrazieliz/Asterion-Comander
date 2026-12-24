import pathlib,subprocess,sys
import pytest
sys.path.insert(0,str(pathlib.Path(__file__).resolve().parents[1]/"scripts"))
from restore_control_exact_checkout import materialize
def test_clean_crlf_checkout_materializes_raw_commit_bytes(tmp_path):
    origin=tmp_path/"original";checkout=tmp_path/"checkout";origin.mkdir()
    def git(root,*args):return subprocess.check_output(["git","-C",str(root),*args])
    git(origin,"init","-q")
    (origin/"source.txt").write_bytes(b"first\nsecond\n")
    git(origin,"add",".");git(origin,"-c","user.name=Test","-c","user.email=test@example.invalid","commit","-qm","fixture")
    subprocess.run(["git","clone","-q","--config","core.autocrlf=true",str(origin),str(checkout)],check=True)
    f=checkout/"source.txt";rev=git(checkout,"rev-parse","HEAD").decode().strip()
    assert f.read_bytes()==b"first\r\nsecond\r\n" and not git(checkout,"status","--porcelain").strip()
    report=materialize(checkout,rev)
    assert report["materializedFiles"]==1 and report["allRawWorkingBlobsMatch"]
    assert f.read_bytes()==b"first\nsecond\n"
    assert materialize(checkout,rev)["materializedFiles"]==0
    f.write_bytes(b"uncommitted owner edit\n")
    with pytest.raises(ValueError,match="clean exact"):
        materialize(checkout,rev)
