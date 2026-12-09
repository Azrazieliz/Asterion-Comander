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


def test_internal_route_and_relay_preserve_authority(tmp_path,monkeypatch):
    from fastapi import FastAPI,HTTPException
    from fastapi.testclient import TestClient
    from asterion_remote.control_v2_routes import router
    from asterion_remote import control_v2_routes,github_bridge
    monkeypatch.setenv("ASTERION_API_TOKEN","A"*40)
    path=tmp_path/"fixture.bin";path.write_bytes(b"fixture")
    digest=hashlib.sha256(path.read_bytes()).hexdigest()
    def authorized(value):
        if value!=str(path):raise HTTPException(403,"Outside approved fixture scope")
        return path
    monkeypatch.setattr(control_v2_routes,"_authorized_path",authorized)
    app=FastAPI();app.include_router(router)
    endpoint="/api/v1/v2/laboratory/artifacts/inspect"
    auth={"Authorization":"Bearer "+"A"*40}
    body={"path":str(path),"expected_sha256":digest}
    with TestClient(app) as client:
        assert client.post(endpoint,json=body).status_code==401
        assert client.post(endpoint,headers=auth,json={**body,"path":"outside"}).status_code==403
        assert client.post(endpoint,headers=auth,json={**body,"expected_sha256":"0"*64}).status_code==422
        result=client.post(endpoint,headers=auth,json=body)
        assert result.status_code==200 and result.json()["sha256"]==digest
        calls=[]
        def local(route,key,method="GET",body=None,binary=False):
            calls.append((route,method,body))
            return client.request(method,route,headers=auth,json=body).json()
        monkeypatch.setattr(github_bridge,"pc",local)
        output=github_bridge.run({"op":"pc_artifact_inspect","params":body},"A"*40)
        assert output["sha256"]==digest and calls==[(endpoint,"POST",body)]
        with pytest.raises(ValueError):
            github_bridge.run({"op":"pc_artifact_inspect","params":{"path":str(path)}},"A"*40)
        assert len(calls)==1

def test_pe_declared_imports_exports(tmp_path):
    data=bytearray(1024);data[:2]=b"MZ";struct.pack_into("<I",data,60,64)
    struct.pack_into("<4sHHIIIHH",data,64,b"PE\0\0",0x8664,1,0,0,0,240,0)
    opt=88;struct.pack_into("<H",data,opt,0x20b)
    struct.pack_into("<I",data,opt+60,352)
    struct.pack_into("<I",data,opt+108,16)
    struct.pack_into("<IIII",data,opt+112,0x1000,64,0x1040,40)
    struct.pack_into("<IIII",data,328+8,512,0x1000,512,512)
    # One named export at RVA 0x1100.
    struct.pack_into("<IIHHIIIIIII",data,512,0,0,0,0,0,1,1,1,0x1028,0x102c,0x1030)
    struct.pack_into("<IIH",data,552,0x1100,0x1032,0)
    data[562:570]=b"ExportA\0"
    # Two import thunks (name, ordinal) followed by terminator.
    struct.pack_into("<IIIII",data,576,0x10a0,0,0,0x1080,0x10a0)
    data[640:652]=b"fixture.dll\0"
    struct.pack_into("<QQQ",data,672,0x10c0,(1<<63)|7,0)
    data[706:714]=b"ImportA\0"
    path=tmp_path/"fixture.exe";path.write_bytes(data)
    result=inspect(path,hashlib.sha256(data).hexdigest())
    interface=result["interfaces"]
    assert interface["state"]=="declared_tables",interface
    assert interface["dependencies"]==["fixture.dll"]
    assert interface["imports"]==[{"module":"fixture.dll","name":"ImportA"},{"module":"fixture.dll","ordinal":7}]
    assert interface["exports"]==[{"name":"ExportA","ordinal":1,"rva":0x1100}]
    # Re-point the import directory outside the file-backed section.
    struct.pack_into("<I",data,opt+120,0x5000);path.write_bytes(data)
    changed=inspect(path,hashlib.sha256(data).hexdigest())
    assert changed["interfaces"]["state"]=="unavailable"
    assert "imports" not in changed["interfaces"]

def test_elf_declared_interfaces(tmp_path):
    data=bytearray(640);data[:6]=b"\x7fELF\x02\x01"
    struct.pack_into("<HHIQQQIHHHHHH",data,16,3,183,1,0,0,64,0,64,0,0,64,4,0)
    strings=b"\0libfixture.so\0incoming\0outgoing\0"
    data[320:320+len(strings)]=strings
    struct.pack_into("<IIQQQQIIQQ",data,128,0,3,0,0,320,len(strings),0,0,1,0)
    struct.pack_into("<IIQQQQIIQQ",data,192,0,6,0,0,384,32,1,0,8,16)
    struct.pack_into("<IIQQQQIIQQ",data,256,0,11,0,0,416,72,1,0,8,24)
    struct.pack_into("<qQqQ",data,384,1,1,0,0)
    struct.pack_into("<IBBHQQ",data,440,strings.index(b"incoming"),0x12,0,0,0,0)
    struct.pack_into("<IBBHQQ",data,464,strings.index(b"outgoing"),0x12,0,2,0x1000,16)
    path=tmp_path/"fixture.so";path.write_bytes(data)
    report=inspect(path,hashlib.sha256(data).hexdigest())["interfaces"]
    assert report["state"]=="declared_tables",report
    assert report["dependencies"]==["libfixture.so"]
    assert report["imports"]==[{"name":"incoming","binding":"global","type":2}]
    assert report["exports"]==[{"name":"outgoing","binding":"global","type":2,"value":0x1000,"size":16,"section":2}]


def test_actual_native_decoder_and_exact_window(tmp_path):
    from asterion_remote.artifact_inspection import disassemble
    data=bytearray(512);data[:2]=b"MZ";struct.pack_into("<I",data,60,64)
    struct.pack_into("<4sHHIIIHH",data,64,b"PE\\0\\0",0x8664,1,0,0,0,112,0)
    struct.pack_into("<H",data,88,0x20b)
    struct.pack_into("<IIII",data,208,64,4096,32,256)
    struct.pack_into("<I",data,200+36,0x20000000)
    # A harmless local fixture: nop; mov eax, 42; ret.
    code=bytes.fromhex("90b82a000000c3")
    data[256:256+len(code)]=code
    path=tmp_path/"fixture.exe";path.write_bytes(data);digest=hashlib.sha256(data).hexdigest()
    report=disassemble(path,digest,0,0,len(code))
    assert report["decoder"]=="Capstone" and report["complete_window"]
    assert report["architecture"]=="x86_64" and report["address_kind"]=="pe_rva"
    assert [i["mnemonic"] for i in report["instructions"]]==["nop","mov","ret"]
    assert report["decoded_bytes"]==len(code) and report["window_sha256"]==hashlib.sha256(code).hexdigest()
    assert report["target_executed"] is False and report["source_recovered"] is False
    assert disassemble(path,digest,0,0,len(code))["receipt_sha256"]==report["receipt_sha256"]
    assert path.read_bytes()==data
    with pytest.raises(ValueError,match="digest_mismatch"):disassemble(path,"0"*64,0,0,len(code))
    with pytest.raises(ValueError,match="outside_executable"):disassemble(path,digest,0,31,2)
    struct.pack_into("<I",data,236,0);path.write_bytes(data)
    with pytest.raises(ValueError,match="not_declared_executable"):
        disassemble(path,hashlib.sha256(data).hexdigest(),0,0,len(code))


def test_aarch64_executable_section_decode(tmp_path):
    from asterion_remote.artifact_inspection import disassemble
    data=bytearray(512);data[:6]=b"\\x7fELF\\x02\\x01"
    struct.pack_into("<HHIQQQIHHHHHH",data,16,3,183,1,0,0,64,0,64,0,0,64,2,0)
    struct.pack_into("<IIQQQQIIQQ",data,128,0,1,6,0x1000,256,8,0,0,4,0)
    data[256:264]=bytes.fromhex("1f2003d5c0035fd6")
    path=tmp_path/"fixture.so";path.write_bytes(data);digest=hashlib.sha256(data).hexdigest()
    result=disassemble(path,digest,1,0,8)
    assert [i["mnemonic"] for i in result["instructions"]]==["nop","ret"]
    assert result["complete_window"] and result["architecture"]=="aarch64"
    with pytest.raises(ValueError,match="unaligned"):disassemble(path,digest,1,1,4)
