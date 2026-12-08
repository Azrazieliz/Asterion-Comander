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
