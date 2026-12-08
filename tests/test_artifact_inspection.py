import hashlib,struct
import pytest
from asterion_remote.artifact_inspection import inspect

def test_exact_pe_structure_and_no_execution(tmp_path):
    data=bytearray(512);data[:2]=b"MZ";struct.pack_into("<I",data,60,64)
    struct.pack_into("<4sHHIIIHH",data,64,b"PE\0\0",0x8664,1,0,0,0,112,0)
    struct.pack_into("<H",data,88,0x20b)
    struct.pack_into("<IIII",data,208,64,4096,32,256)
    path=tmp_path/"fixture.exe";path.write_bytes(data)
    digest=hashlib.sha256(data).hexdigest()
    report=inspect(path,digest)
    assert report["format"]=="PE" and report["header"]["bits"]==64
    assert report["structures"][0]["file_offset"]==256
    assert report["target_executed"] is False and report["source_recovered"] is False
    assert path.read_bytes()==data
    with pytest.raises(ValueError,match="digest_mismatch"):inspect(path,"0"*64)

def test_malformed_header_rejected(tmp_path):
    data=b"MZ"+b"\0"*62;path=tmp_path/"broken.exe";path.write_bytes(data)
    with pytest.raises(ValueError):inspect(path,hashlib.sha256(data).hexdigest())

def test_elf_header(tmp_path):
    data=bytearray(64);data[:6]=b"\x7fELF\x02\x01"
    struct.pack_into("<HHIQQQIHHHHHH",data,16,2,183,1,0,0,0,0,64,0,0,0,0,0)
    path=tmp_path/"fixture.so";path.write_bytes(data)
    assert inspect(path,hashlib.sha256(data).hexdigest())["header"]["machine"]==183

def test_zip_no_extraction(tmp_path):
    import zipfile
    path=tmp_path/"fixture.apk"
    with zipfile.ZipFile(path,"w") as archive:archive.writestr("nested/asset.txt","fixture")
    report=inspect(path,hashlib.sha256(path.read_bytes()).hexdigest())
    assert report["header"]["declared_entries"]==1
    assert not (tmp_path/"nested").exists()
