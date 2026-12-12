"""Actual image bytes through the owner-only Nexus inspection API.
The Nexus provider is an isolated contract fixture; no owner's media or grant.
"""
import hashlib
import io
import threading

import pytest
from PIL import Image
from fastapi import FastAPI, HTTPException
from fastapi.testclient import TestClient

from asterion_remote import nexus_inspection as n

TOKEN="owner-fixture-"+("x"*40)
ACCOUNT="fixture-account"
ASSET="terabox:"+ACCOUNT+":42"
REV="a"*64
PATH="/approved/original.png"


class Backend:
    def __init__(self):
        self.original=Image.new("RGB",(93,87))
        self.original.putdata([(x*17%256,y*13%256,(x+y)*3%256)
                                for y in range(87) for x in range(93)])
        buffer=io.BytesIO();self.original.save(buffer,format="PNG")
        self.raw=buffer.getvalue()
        self.grant="grant-v1";self.revoked=False;self.deny=False;self.bad_range=False
        self.bad_digest=False;self.no_checksum=False;self.registry=False;self.calls=[]
        self.asset={"account":ACCOUNT,"asset_id":ASSET,"path":PATH,"revision":REV,
            "provider":"terabox","object_id":"42","modified_at_ms":1700000000000,
            "verification":"provider_metadata_only","size_bytes":len(self.raw),"folder":False,"mime":"image/png",
            "provider_md5":hashlib.md5(self.raw,usedforsecurity=False).hexdigest(),
            "sha256":None,"knowledge":{"knowledge_status":"not_authorized"}}
    def token(self):return "fixture-machine-token"
    def authorize(self,token,asset=None):
        assert token==self.token()
        if self.revoked:raise HTTPException(401,"revoked fixture grant")
        if asset is not None and (self.deny or asset["account"]!=ACCOUNT or asset["path"]!=PATH):
            raise HTTPException(403,"outside authorized fixture")
        return self.grant
    def identity(self,asset):
        assert asset["asset_id"]==ASSET and asset["account"]==ACCOUNT and asset["revision"]==REV
        return {k:asset[k] for k in ("account","asset_id","revision","size_bytes","provider_md5","sha256")}
    def run(self,token,route,body):
        self.authorize(token);self.calls.append((route,dict(body)))
        if route=="/v1/scopes":
            return {"roots":[{"account":ACCOUNT,"path":"/approved","permissions":["read"]}],
                    "knowledge_revision":None,"grant_expires_at":123456789}
        if route=="/v1/list":
            if body["root"]!="/approved":raise HTTPException(403,"outside approved fixture")
            # Pinned remote_corpus v1 live page, not an indexed Knowledge snapshot.
            rows=[self.asset,dict(self.asset,path="/approved/sub",folder=True,asset_id="terabox:"+ACCOUNT+":43",
                                 object_id="43",mime=None,size_bytes=0),
                  dict(self.asset,path="/approved/movie.mp4",asset_id="terabox:"+ACCOUNT+":44",
                       object_id="44",mime="video/mp4",size_bytes=128)]
            if body["media"]!="all":
                rows=[r for r in rows if not r["folder"] and r["mime"].startswith(body["media"]+"/")]
            return {"version":"1","consistency":"live_page_checked_not_global_snapshot","items":rows,
                    "next_cursor":"signed-cursor","state":"page","retry_after_seconds":None,
                    "knowledge_revision":None}
        self.authorize(token,body)
        if any(body.get(k)!=self.asset[k] for k in ("account","asset_id","path","revision")):
            raise HTTPException(409,"identity changed")
        row=dict(self.asset)
        if self.bad_digest:row["provider_md5"]="f"*32
        if self.no_checksum:row["provider_md5"]=None
        # remote_corpus v1 enriches /asset via Knowledge.asset, not the
        # fresh provider entry returned alongside bytes by /original.
        if self.registry and route=="/v1/asset":
            row["sha256"]=hashlib.sha256(self.raw).hexdigest()
            row["verification"]="existing_verified_remote_sha256"
            row["verified_at_ms"]=1700000000100
            row["knowledge"]={"knowledge_status":"indexed_binding","knowledge_revision":"actual-fixture-revision",
                "ratings":{"owner":{"score":0,"source":"fixture.owner"},"status":"rated"},
                "canonical_tags":[{"tag_id":"fixture-tag","tag_name":"fixture","source":"fixture.owner"}]}
        if route=="/v1/asset":return row
        assert route=="/v1/original"
        row.pop("knowledge",None)
        offset,length=body["offset"],body["length"]
        return self.raw[offset:offset+length],row,offset+1 if self.bad_range else offset


@pytest.fixture
def env(monkeypatch):
    backend=Backend()
    inspector=n.Inspector(lambda:backend)
    monkeypatch.setattr(n,"inspector",inspector)
    monkeypatch.setenv("ASTERION_API_TOKEN",TOKEN)
    app=FastAPI();app.include_router(n.router)
    with TestClient(app,client=("127.0.0.1",12345),headers={"Authorization":"Bearer "+TOKEN}) as client:
        yield backend,inspector,client
    with inspector.lock:inspector._clear()


def open_original(client):
    return client.post("/api/v1/nexus-inspection/open",json={"account":ACCOUNT,"asset_id":ASSET,"path":PATH,"revision":REV})


def pixels(client,ident,**kw):
    return client.post("/api/v1/nexus-inspection/pixels",json={"inspection_id":ident,**kw})


def test_actual_original_and_exact_native_crop_over_authenticated_routes(env):
    backend,inspector,client=env
    scopes=client.post("/api/v1/nexus-inspection/scopes").json()
    assert scopes["read_only"] is True and scopes["knowledge_revision"] is None
    page=client.post("/api/v1/nexus-inspection/list",json={"account":ACCOUNT,"root":"/approved"}).json()
    assert page["next_cursor"]=="signed-cursor" and len(page["items"])==3
    assert page["items"][2]["mime"]=="video/mp4"
    opened=open_original(client)
    assert opened.status_code==200,opened.text
    r=opened.json()
    assert r["provider_checksum_verified"] and not r["registry_checksum_verified"]
    assert r["bytes"]==len(backend.raw) and r["sha256"]==hashlib.sha256(backend.raw).hexdigest()
    assert (r["width"],r["height"])==backend.original.size
    assert opened.headers["cache-control"]=="no-store" and r["phone_relay_used"] is False
    assert r["knowledge"]=={"knowledge_status":"not_authorized"}
    result=pixels(client,r["inspection_id"],mode="detail",left=7,top=9,width=51,height=33)
    assert result.status_code==200,result.text
    assert result.headers["content-type"]=="image/png"
    assert result.headers["x-nexus-inspection"]==r["inspection_id"]
    assert result.headers["x-nexus-pixel-width"]=="51" and result.headers["cache-control"]=="no-store"
    assert result.headers["x-nexus-source-revision"]==REV
    assert result.headers["x-nexus-sha256"]==r["sha256"]
    assert result.headers["x-nexus-pixel-sha256"]==hashlib.sha256(result.content).hexdigest()
    assert result.headers["x-nexus-pixel-left"]=="7" and result.headers["x-nexus-pixel-top"]=="9"
    assert result.headers["x-nexus-source-width"]==str(r["width"])
    assert result.headers["x-nexus-source-height"]==str(r["height"])
    with Image.open(io.BytesIO(result.content)) as actual:
        assert actual.size==(51,33)
        assert actual.tobytes()==backend.original.crop((7,9,58,42)).tobytes()
    overview=pixels(client,r["inspection_id"],mode="overview")
    with Image.open(io.BytesIO(overview.content)) as actual:
        assert actual.tobytes()==backend.original.tobytes()
    # Crop navigation performs no new provider reads.
    assert sum(route=="/v1/original" for route,_ in backend.calls)==1
    assert pixels(client,r["inspection_id"],mode="detail",left=92,top=1,width=2,height=2).status_code==422
    assert client.post("/api/v1/nexus-inspection/close",json={"inspection_id":r["inspection_id"]}).json()["closed"]
    assert pixels(client,r["inspection_id"]).status_code==404


@pytest.mark.parametrize("defect",["bad_range","bad_digest"])
def test_failed_original_integrity_never_admits_pixel_session(env,defect):
    backend,inspector,client=env
    setattr(backend,defect,True)
    result=open_original(client)
    assert result.status_code==502,result.text
    assert inspector.selected is None


def test_unknown_checksum_and_knowledge_are_not_fabricated(env):
    backend,inspector,client=env
    backend.no_checksum=True
    result=open_original(client).json()
    assert not result["provider_checksum_verified"] and not result["registry_checksum_verified"]
    assert not result["independent_checksum_verified"]
    assert result["knowledge"]["knowledge_status"]=="not_authorized"


def test_real_registry_verification_and_explicit_zero_preserved(env):
    backend,inspector,client=env
    backend.registry=True
    response=open_original(client)
    assert response.status_code==200,response.text
    r=response.json()
    assert r["sha256"]==hashlib.sha256(backend.raw).hexdigest() and r["provider_checksum_verified"]
    assert r["registry_checksum_verified"] and r["knowledge"]["ratings"]["owner"]["score"]==0
    assert r["knowledge"]["canonical_tags"][0]["tag_id"]=="fixture-tag"


def test_registry_backed_staged_original_requires_whole_verified_readback(env,monkeypatch):
    backend,inspector,client=env
    backend.registry=True
    monkeypatch.setattr(n,"MAX_ORIGINAL",8)
    chunk=len(backend.raw)//2+1
    monkeypatch.setattr(n,"ORIGINAL_RANGE",chunk)
    monkeypatch.setattr(n,"STAGED_STEP_BYTES",chunk)
    body={"account":ACCOUNT,"asset_id":ASSET,"path":PATH,"revision":REV}
    part=client.post("/api/v1/nexus-inspection/open-large",json=body)
    assert part.status_code==202,part.text
    pending=part.json()
    assert not pending["original_ready"] and not pending["registry_checksum_verified"] and pending["sha256"] is None
    assert inspector.selected is None
    finish=client.post("/api/v1/nexus-inspection/open-large",json=body)
    assert finish.status_code==200,finish.text
    receipt=finish.json()
    assert receipt["resumed_from_bytes"]==chunk and receipt["registry_checksum_verified"]
    assert receipt["provider_checksum_verified"] and receipt["sha256"]==hashlib.sha256(backend.raw).hexdigest()
    got=client.post("/api/v1/nexus-inspection/original-range",json={
        "inspection_id":receipt["inspection_id"],"offset":0,"length":len(backend.raw)})
    assert got.status_code==200 and got.content==backend.raw
    assert [b["offset"] for r,b in backend.calls if r=="/v1/original"]==[0,chunk]


@pytest.mark.parametrize("field,value",[
    ("sha256","b"*64),("verification","unspecified"),("object_id","43"),("modified_at_ms",1700000001000),
    ("provider_md5","f"*32),("provider","different"),("folder",True),
])
def test_registry_backed_original_still_requires_exact_range_receipts(env,monkeypatch,field,value):
    backend,inspector,client=env
    backend.registry=True
    actual=backend.run
    def changed(token,route,body):
        result=actual(token,route,body)
        if route=="/v1/original":result[1][field]=value
        return result
    monkeypatch.setattr(backend,"run",changed)
    failed=open_original(client)
    assert failed.status_code==502 and failed.json()["detail"]=="Original range identity or extent mismatch"
    assert inspector.selected is None and inspector.partial is None


@pytest.mark.parametrize("field",["sha256","provider_md5"])
def test_declared_registry_proof_requires_both_pins_before_any_range(env,monkeypatch,field):
    backend,inspector,client=env
    backend.registry=True
    actual=backend.run
    def incomplete(token,route,body):
        result=actual(token,route,body)
        if route=="/v1/asset":result[field]=None
        return result
    monkeypatch.setattr(backend,"run",incomplete)
    failed=open_original(client)
    assert failed.status_code==502 and [r for r,_ in backend.calls]==["/v1/asset"]
    assert inspector.selected is None and inspector.partial is None


@pytest.mark.parametrize("staged",[False,True])
def test_registry_sha_mismatch_cannot_be_substituted_by_a_matching_provider_md5(env,monkeypatch,staged):
    backend,inspector,client=env
    backend.registry=True
    actual=backend.run
    def stale_registry(token,route,body):
        result=actual(token,route,body)
        if route=="/v1/asset":result["sha256"]="d"*64
        return result
    monkeypatch.setattr(backend,"run",stale_registry)
    if staged:
        monkeypatch.setattr(n,"MAX_ORIGINAL",8)
        monkeypatch.setattr(n,"ORIGINAL_RANGE",len(backend.raw)//2+1)
        monkeypatch.setattr(n,"STAGED_STEP_BYTES",1)
        body={"account":ACCOUNT,"asset_id":ASSET,"path":PATH,"revision":REV}
        assert client.post("/api/v1/nexus-inspection/open-large",json=body).status_code==202
        raw=inspector.partial["raw"]
        failed=client.post("/api/v1/nexus-inspection/open-large",json=body)
        assert raw.file.closed
    else:
        failed=open_original(client)
    assert failed.status_code==502 and failed.json()["detail"]=="Original checksum mismatch"
    assert inspector.selected is None and inspector.partial is None


@pytest.mark.parametrize("change",["revoked","grant","deny"])
def test_every_pixel_delivery_rechecks_grant_and_scope(env,change):
    backend,inspector,client=env
    result=open_original(client).json()
    if change=="grant":backend.grant="grant-v2"
    else:setattr(backend,change,True)
    response=pixels(client,result["inspection_id"])
    assert response.status_code in (401,403,404)
    assert inspector.selected is None
    assert response.headers["content-type"].startswith("application/json")


def test_owner_only_rejects_pairing_keys_and_unencrypted_lan(env):
    backend,inspector,client=env
    assert client.post("/api/v1/nexus-inspection/scopes",headers={"Authorization":"Bearer pair-fixture"}).status_code==401
    with TestClient(client.app,client=("192.168.10.2",10000),headers={"Authorization":"Bearer "+TOKEN}) as lan:
        assert lan.post("/api/v1/nexus-inspection/scopes").status_code==403
    assert not backend.calls
    assert client.post("/api/v1/nexus-inspection/list",json={"account":ACCOUNT,"root":"/other"}).status_code==403


def test_expiry_never_serves_cached_pixels(env):
    backend,inspector,client=env
    r=open_original(client).json()
    with inspector.lock:inspector.selected["expires"]=inspector.clock()-1
    assert pixels(client,r["inspection_id"]).status_code==404
    assert inspector.selected is None


def test_throttled_original_resumes_exact_prefix_and_honors_provider_deadline(env,monkeypatch):
    backend,inspector,client=env
    chunk=max(1,len(backend.raw)//3)
    monkeypatch.setattr(n,"ORIGINAL_RANGE",chunk)
    clock=[100.]
    inspector.clock=lambda:clock[0]
    actual=backend.run;offsets=[];interrupted=False
    def run(token,route,body):
        nonlocal interrupted
        if route=="/v1/original":
            offsets.append(body["offset"])
            if body["offset"]==chunk and not interrupted:
                interrupted=True
                raise HTTPException(429,"provider rate limit",headers={"Retry-After":"5"})
        return actual(token,route,body)
    monkeypatch.setattr(backend,"run",run)
    first=open_original(client)
    assert first.status_code==429 and first.headers["retry-after"]=="5"
    assert inspector.selected is None and len(inspector.partial["raw"])==chunk
    assert offsets==[0,chunk]
    before=len(backend.calls)
    assert open_original(client).status_code==429
    assert len(backend.calls)==before and offsets==[0,chunk]
    clock[0]+=6
    result=open_original(client)
    assert result.status_code==200,result.text
    r=result.json()
    assert r["resumed_from_bytes"]==chunk and r["provider_checksum_verified"]
    assert offsets.count(0)==1 and offsets.count(chunk)==2
    assert r["sha256"]==hashlib.sha256(backend.raw).hexdigest()
    with Image.open(io.BytesIO(pixels(client,r["inspection_id"]).content)) as image:
        assert image.tobytes()==backend.original.tobytes()
    assert inspector.partial is None


@pytest.mark.parametrize("change",["grant","digest","scope","no_checksum"])
def test_original_resume_cannot_mix_source_or_authorization(env,monkeypatch,change):
    backend,inspector,client=env
    chunk=max(1,len(backend.raw)//3)
    monkeypatch.setattr(n,"ORIGINAL_RANGE",chunk)
    if change=="no_checksum":backend.no_checksum=True
    clock=[100.]
    inspector.clock=lambda:clock[0]
    actual=backend.run;offsets=[];interrupted=False
    def run(token,route,body):
        nonlocal interrupted
        if route=="/v1/original":
            offsets.append(body["offset"])
            if body["offset"]==chunk and not interrupted:
                interrupted=True
                raise HTTPException(503,"provider read interrupted")
        return actual(token,route,body)
    monkeypatch.setattr(backend,"run",run)
    assert open_original(client).status_code==503
    assert inspector.partial is not None
    if change=="grant":backend.grant="new-grant"
    if change=="digest":backend.bad_digest=True
    if change=="scope":backend.deny=True
    clock[0]+=2
    result=open_original(client)
    if change in ("grant","no_checksum"):
        assert result.status_code==200 and result.json()["resumed_from_bytes"]==0
        assert offsets.count(0)==2
    else:
        assert result.status_code in (403,409)
        assert inspector.partial is None and inspector.selected is None
        assert offsets==[0,chunk]


@pytest.mark.parametrize("mime,kind", [("audio/wav","audio"),("video/mp4","video"),
                                      ("application/pdf","attachment"),("text/html","attachment"),
                                      ("image/svg+xml","attachment")])
def test_nonraster_original_bytes_delivered_inertly_and_exactly(env,mime,kind):
    backend,inspector,client=env
    # The fixture tests original bytes, not a claim that arbitrary bytes are
    # playable. A browser media decoder must independently open the container.
    backend.raw=b"fixture-original-content"
    backend.asset.update(mime=mime,size_bytes=len(backend.raw),
                         provider_md5=hashlib.md5(backend.raw,usedforsecurity=False).hexdigest())
    r=open_original(client)
    assert r.status_code==200,r.text
    result=r.json()
    assert result["preview_kind"]==kind and result["original_ready"]
    assert result["width"] is None and result["height"] is None
    assert result["provider_checksum_verified"] and result["sha256"]==hashlib.sha256(backend.raw).hexdigest()
    got=client.post("/api/v1/nexus-inspection/original",json={"inspection_id":result["inspection_id"]})
    assert got.status_code==200 and got.content==backend.raw
    assert got.headers["content-type"]=="application/octet-stream"
    assert got.headers["content-disposition"]=="attachment"
    assert got.headers["x-nexus-sha256"]==result["sha256"]
    assert got.headers["x-nexus-source-revision"]==REV
    assert got.headers["cache-control"]=="no-store"
    assert pixels(client,result["inspection_id"]).status_code==422
    backend.revoked=True
    assert client.post("/api/v1/nexus-inspection/original",json={"inspection_id":result["inspection_id"]}).status_code==401
    assert inspector.selected is None


def test_large_original_metadata_does_not_read_or_certify_unretrieved_bytes(env):
    backend,inspector,client=env
    backend.asset.update(mime="video/mp4",size_bytes=n.MAX_ORIGINAL+1)
    backend.registry=True
    response=open_original(client)
    assert response.status_code==200,response.text
    row=response.json()
    assert row["preview_kind"]=="metadata" and not row["original_ready"]
    assert row["sha256"] is None and not row["provider_checksum_verified"]
    assert not row["registry_checksum_verified"] and not row["independent_checksum_verified"]
    assert row["knowledge"]["ratings"]["owner"]["score"]==0
    assert all(route!="/v1/original" for route,_ in backend.calls)
    assert client.post("/api/v1/nexus-inspection/original",json={"inspection_id":row["inspection_id"]}).status_code==413
    assert pixels(client,row["inspection_id"]).status_code==422


def test_original_download_cannot_reuse_closed_inspection(env):
    backend,inspector,client=env
    row=open_original(client).json()
    ident={"inspection_id":row["inspection_id"]}
    client.post("/api/v1/nexus-inspection/close",json=ident)
    assert client.post("/api/v1/nexus-inspection/original",json=ident).status_code==404


def test_explicit_large_original_uses_temporary_handle_and_verified_ranges(env,monkeypatch):
    backend,inspector,client=env
    monkeypatch.setattr(n,"MAX_ORIGINAL",8)
    monkeypatch.setattr(n,"ORIGINAL_RANGE",7)
    backend.raw=b"actual staged fixture original bytes"
    backend.asset.update(mime="video/mp4",size_bytes=len(backend.raw),
        provider_md5=hashlib.md5(backend.raw,usedforsecurity=False).hexdigest())
    meta=open_original(client).json()
    assert meta["delivery_mode"]=="metadata" and meta["staged_original_available"]
    assert not any(route=="/v1/original" for route,_ in backend.calls)
    response=client.post("/api/v1/nexus-inspection/open-large",json={"account":ACCOUNT,"asset_id":ASSET,"path":PATH,"revision":REV})
    assert response.status_code==200,response.text
    r=response.json()
    assert r["delivery_mode"]=="bounded_ranges" and r["provider_checksum_verified"]
    assert r["sha256"]==hashlib.sha256(backend.raw).hexdigest()
    retained=inspector.selected["raw"]
    assert retained.file is not None and retained.memory is None
    ident={"inspection_id":r["inspection_id"]}
    assert client.post("/api/v1/nexus-inspection/original",json=ident).status_code==413
    parts=[]
    for offset in range(0,len(backend.raw),5):
        length=min(5,len(backend.raw)-offset)
        part=client.post("/api/v1/nexus-inspection/original-range",json={**ident,"offset":offset,"length":length})
        assert part.status_code==200,part.text
        assert part.headers["x-nexus-range-offset"]==str(offset)
        assert part.headers["x-nexus-source-revision"]==REV
        assert part.headers["x-nexus-range-sha256"]==hashlib.sha256(part.content).hexdigest()
        assert part.headers["x-nexus-sha256"]==r["sha256"]
        parts.append(part.content)
    assert b"".join(parts)==backend.raw
    assert client.post("/api/v1/nexus-inspection/original-range",json={**ident,"offset":len(backend.raw),"length":1}).status_code==416
    backend.revoked=True
    assert client.post("/api/v1/nexus-inspection/original-range",json={**ident,"offset":0,"length":1}).status_code==401
    assert retained.file.closed and inspector.selected is None


def test_staged_prefix_resumes_and_closes_on_replacement(env,monkeypatch):
    backend,inspector,client=env
    monkeypatch.setattr(n,"MAX_ORIGINAL",8)
    monkeypatch.setattr(n,"ORIGINAL_RANGE",7)
    backend.raw=b"private complete original fixture bytes"
    backend.asset.update(mime="audio/wav",size_bytes=len(backend.raw),
        provider_md5=hashlib.md5(backend.raw,usedforsecurity=False).hexdigest())
    actual=backend.run;offsets=[]
    def run(token,route,body):
        if route=="/v1/original":
            offsets.append(body["offset"])
            if offsets==[0,7]:raise HTTPException(503,"temporary provider interruption")
        return actual(token,route,body)
    monkeypatch.setattr(backend,"run",run)
    clock=[100.]
    inspector.clock=lambda:clock[0]
    body={"account":ACCOUNT,"asset_id":ASSET,"path":PATH,"revision":REV}
    assert client.post("/api/v1/nexus-inspection/open-large",json=body).status_code==503
    retained=inspector.partial["raw"]
    assert retained.file is not None and len(retained)==7
    clock[0]+=2
    response=client.post("/api/v1/nexus-inspection/open-large",json=body)
    assert response.status_code==200,response.text
    r=response.json()
    assert r["resumed_from_bytes"]==7 and offsets.count(0)==1
    assert inspector.selected["raw"] is retained
    assert client.post("/api/v1/nexus-inspection/close",json={"inspection_id":r["inspection_id"]}).status_code==200
    assert retained.file.closed


def test_acquisition_above_old_256_mib_ceiling_uses_real_bounded_disk_ranges(env,monkeypatch):
    backend,inspector,client=env
    # Exercise the former production boundary without allocating a complete
    # original in fixture memory. Every real provider chunk is at most 8 MiB.
    size=257*1024*1024
    block=b"R"*n.ORIGINAL_RANGE
    digest=hashlib.sha256();md5=hashlib.md5(usedforsecurity=False)
    for offset in range(0,size,n.ORIGINAL_RANGE):
        data=block[:min(len(block),size-offset)]
        digest.update(data);md5.update(data)
    backend.asset.update(mime="video/mp4",size_bytes=size,provider_md5=md5.hexdigest(),sha256=digest.hexdigest())
    actual=backend.run;offsets=[]
    def run(token,route,body):
        if route!="/v1/original":return actual(token,route,body)
        backend.authorize(token,body)
        offsets.append(body["offset"])
        assert body["length"]<=n.ORIGINAL_RANGE
        return block[:body["length"]],dict(backend.asset),body["offset"]
    monkeypatch.setattr(backend,"run",run)
    monkeypatch.setattr(n,"staging_space",lambda:size+1)
    body={"account":ACCOUNT,"asset_id":ASSET,"path":PATH,"revision":REV}
    meta=open_original(client).json()
    assert meta["staged_original_available"] and not meta["original_ready"]
    pending_ids=[];received=0
    for _ in range(16):
        response=client.post("/api/v1/nexus-inspection/open-large",json=body)
        assert response.status_code in (200,202),response.text
        row=response.json()
        assert {k:row[k] for k in body}==body
        if response.status_code==200:break
        assert row["delivery_mode"]=="acquiring" and not row["original_ready"]
        assert row["sha256"] is None and not row["independent_checksum_verified"]
        assert received<row["acquired_bytes"]<size
        received=row["acquired_bytes"];pending_ids.append(row["inspection_id"])
        assert inspector.partial["raw"].memory is None
        assert client.post("/api/v1/nexus-inspection/original-range",json={
            "inspection_id":row["inspection_id"],"offset":0,"length":1}).status_code==404
    else:pytest.fail("Large original did not reach verified admission")
    assert len(pending_ids)>=1 and len(set(pending_ids))==1
    assert row["original_ready"] and row["independent_checksum_verified"]
    assert row["sha256"]==digest.hexdigest()
    assert offsets==list(range(0,size,n.ORIGINAL_RANGE))
    offset=256*1024*1024+100
    got=client.post("/api/v1/nexus-inspection/original-range",json={
        "inspection_id":row["inspection_id"],"offset":offset,"length":47})
    assert got.status_code==200 and got.content==b"R"*47
    assert got.headers["x-nexus-range-offset"]==str(offset)
    assert got.headers["x-nexus-sha256"]==digest.hexdigest()
    handle=inspector.selected["raw"].file
    assert client.post("/api/v1/nexus-inspection/close",json={"inspection_id":row["inspection_id"]}).status_code==200
    assert handle.closed


def test_partial_large_acquisition_cancels_and_checks_space_before_provider_reads(env,monkeypatch):
    backend,inspector,client=env
    monkeypatch.setattr(n,"MAX_ORIGINAL",8)
    monkeypatch.setattr(n,"ORIGINAL_RANGE",7)
    monkeypatch.setattr(n,"STAGED_STEP_BYTES",7)
    backend.raw=b"private range fixture"
    backend.asset.update(mime="audio/wav",size_bytes=len(backend.raw),
        provider_md5=hashlib.md5(backend.raw,usedforsecurity=False).hexdigest())
    body={"account":ACCOUNT,"asset_id":ASSET,"path":PATH,"revision":REV}
    monkeypatch.setattr(n,"staging_space",lambda:0)
    assert not open_original(client).json()["staged_original_available"]
    assert client.post("/api/v1/nexus-inspection/open-large",json=body).status_code==507
    assert not any(route=="/v1/original" for route,_ in backend.calls)
    monkeypatch.setattr(n,"staging_space",lambda:1024)
    pending=client.post("/api/v1/nexus-inspection/open-large",json=body)
    assert pending.status_code==202 and pending.json()["acquired_bytes"]==7
    handle=inspector.partial["raw"].file
    assert client.post("/api/v1/nexus-inspection/close",json={"inspection_id":pending.json()["inspection_id"]}).status_code==200
    assert handle.closed and inspector.partial is None
    pending=client.post("/api/v1/nexus-inspection/open-large",json=body)
    assert pending.status_code==202 and pending.json()["acquired_bytes"]==7
    handle=inspector.partial["raw"].file
    backend.revoked=True
    assert client.post("/api/v1/nexus-inspection/open-large",json=body).status_code==401
    assert handle.closed and inspector.partial is None


def _staged_stream_fixture(env,monkeypatch,mime="video/mp4"):
    backend,inspector,client=env
    monkeypatch.setattr(n,"MAX_ORIGINAL",8)
    monkeypatch.setattr(n,"ORIGINAL_RANGE",7)
    monkeypatch.setattr(n,"STREAM_BLOCK",5)
    backend.raw=b"fixture staged original for range media"
    backend.asset.update(mime=mime,size_bytes=len(backend.raw),
        provider_md5=hashlib.md5(backend.raw,usedforsecurity=False).hexdigest())
    response=client.post("/api/v1/nexus-inspection/open-large",
        json={"account":ACCOUNT,"asset_id":ASSET,"path":PATH,"revision":REV})
    assert response.status_code==200,response.text
    return backend,inspector,client,response.json()


def test_private_stream_range_and_complete_download(env,monkeypatch):
    backend,inspector,client,record=_staged_stream_fixture(env,monkeypatch)
    body={"inspection_id":record["inspection_id"],"mode":"media"}
    assert client.post("/api/v1/nexus-inspection/stream-open",json=body,
        headers={"Authorization":"Bearer not-owner"}).status_code==401
    opened=client.post("/api/v1/nexus-inspection/stream-open",json=body)
    assert opened.status_code==200,opened.text
    row=opened.json();url=row["url"]
    assert row["sha256"]==record["sha256"] and row["bytes"]==len(backend.raw)
    assert row["revision"]==REV
    assert "httponly" in opened.headers["set-cookie"].lower()
    assert "samesite=strict" in opened.headers["set-cookie"].lower()
    assert "path="+url in opened.headers["set-cookie"].lower()
    assert client.get(url,headers={"Sec-Fetch-Site":"cross-site"}).status_code==403
    assert client.get(url,headers={"Origin":"https://unrelated.example"}).status_code==403
    assert client.head(url).headers["content-length"]==str(len(backend.raw))
    for value,expected in [("bytes=3-17",backend.raw[3:18]),("bytes=-6",backend.raw[-6:]),
                           ("bytes=4-",backend.raw[4:]),("bytes=0-999",backend.raw)]:
        got=client.get(url,headers={"Range":value,"Authorization":""})
        assert got.status_code==206 and got.content==expected
        assert got.headers["content-type"]=="video/mp4"
        assert int(got.headers["content-length"])==len(expected)
        assert got.headers["x-nexus-sha256"]==record["sha256"]
        assert got.headers["x-nexus-source-revision"]==REV
    for value in ("bytes=999-","bytes=4-2","bytes=0-1,4-5","bytes=-0","items=1-2"):
        got=client.get(url,headers={"Range":value})
        assert got.status_code==416 and got.headers["content-range"]=="bytes */"+str(len(backend.raw))
    full=client.get(url,headers={"Range":"bytes=0-1","If-Range":'"old"'})
    assert full.status_code==200 and full.content==backend.raw
    download=client.post("/api/v1/nexus-inspection/stream-open",json={**body,"mode":"download"}).json()
    got=client.get(download["url"],headers={"Authorization":""})
    assert got.status_code==200 and got.content==backend.raw
    assert hashlib.sha256(got.content).hexdigest()==record["sha256"]
    assert got.headers["content-type"]=="application/octet-stream"
    assert got.headers["content-disposition"].startswith("attachment;")
    client.cookies.clear()
    assert client.get(url).status_code==401


def test_private_stream_revokes_on_replacement_scope_owner_and_close(env,monkeypatch):
    backend,inspector,client,record=_staged_stream_fixture(env,monkeypatch)
    body={"inspection_id":record["inspection_id"],"mode":"media"}
    old=client.post("/api/v1/nexus-inspection/stream-open",json=body).json()["url"]
    url=client.post("/api/v1/nexus-inspection/stream-open",json=body).json()["url"]
    assert client.get(old).status_code==401
    secret=client.cookies.get(n.STREAM_COOKIE,path=url)
    chunks=inspector.stream_chunks(url.rsplit("/",1)[1],secret,0,len(backend.raw)-1,record["inspection_id"])
    assert next(chunks)==backend.raw[:5]
    backend.deny=True
    with pytest.raises(HTTPException):next(chunks)
    assert inspector.selected is None
    backend.deny=False
    assert client.get(url).status_code==404
    # Renew the original only via the owner-authorized acquisition path.
    renewed=client.post("/api/v1/nexus-inspection/open-large",
        json={"account":ACCOUNT,"asset_id":ASSET,"path":PATH,"revision":REV}).json()
    new_body={"inspection_id":renewed["inspection_id"],"mode":"media"}
    url=client.post("/api/v1/nexus-inspection/stream-open",json=new_body).json()["url"]
    monkeypatch.setenv("ASTERION_API_TOKEN","changed-owner-"+("x"*40))
    assert client.get(url).status_code==401
    monkeypatch.setenv("ASTERION_API_TOKEN",TOKEN)
    client.post("/api/v1/nexus-inspection/close",json={"inspection_id":renewed["inspection_id"]})
    assert client.get(url).status_code==404


def test_stream_never_embeds_active_document(env,monkeypatch):
    backend,inspector,client,record=_staged_stream_fixture(env,monkeypatch,"text/html")
    body={"inspection_id":record["inspection_id"],"mode":"media"}
    assert client.post("/api/v1/nexus-inspection/stream-open",json=body).status_code==415
    url=client.post("/api/v1/nexus-inspection/stream-open",json={**body,"mode":"download"}).json()["url"]
    got=client.get(url)
    assert got.status_code==200 and got.content==backend.raw
    assert got.headers["content-type"]=="application/octet-stream"
    assert got.headers["content-security-policy"]=="default-src 'none'; sandbox"


@pytest.mark.parametrize("endpoint",["scopes","list"])
@pytest.mark.parametrize("change",["replacement","revocation"])
def test_discovery_must_finish_under_the_same_grant(env,monkeypatch,endpoint,change):
    backend,inspector,client=env
    assert open_original(client).status_code==200
    actual=backend.run
    def during(token,route,body):
        response=actual(token,route,body)
        if change=="replacement":backend.grant="grant-v2"
        else:backend.revoked=True
        return response
    monkeypatch.setattr(backend,"run",during)
    response=client.post("/api/v1/nexus-inspection/"+endpoint,json={"account":ACCOUNT,"root":"/approved"})
    assert response.status_code==401
    assert inspector.selected is None and inspector.partial is None
    assert ACCOUNT not in response.text and PATH not in response.text


@pytest.mark.parametrize("fault",["account","root","traversal","extent","cursor"])
def test_listing_receipt_is_bounded_to_requested_page(env,monkeypatch,fault):
    backend,inspector,client=env
    actual=backend.run
    def changed(token,route,body):
        response=actual(token,route,body)
        item=dict(response["items"][0])
        if fault=="account":item["account"]="another-account"
        if fault=="root":item["path"]="/approved-other/elsewhere"
        if fault=="traversal":item["path"]="/approved/../other"
        if fault=="cursor":response["next_cursor"]=123
        response["items"]=[item]*(3 if fault=="extent" else 1)
        return response
    monkeypatch.setattr(backend,"run",changed)
    response=client.post("/api/v1/nexus-inspection/list",json={"account":ACCOUNT,"root":"/approved","limit":2})
    assert response.status_code==502
    assert "items" not in response.json() and "next_cursor" not in response.json()
    assert [route for route,_ in backend.calls]==["/v1/list"]


@pytest.mark.parametrize("field,value",[
    ("account","different"),("asset_id","wrong-original"),("revision","b"*64),
    ("path","/other"),("size_bytes",0),("sha256",""),("provider_md5",False),
])
def test_original_requires_matching_normalized_identity_before_ranges(env,monkeypatch,field,value):
    backend,inspector,client=env
    actual=backend.identity
    monkeypatch.setattr(backend,"identity",lambda row:{**actual(row),field:value})
    response=open_original(client)
    assert response.status_code==502
    assert inspector.selected is None and inspector.partial is None
    assert [route for route,_ in backend.calls]==["/v1/asset"]


@pytest.mark.parametrize("digest",["sha256","provider_md5"])
def test_empty_checksum_cannot_be_reported_as_verified(env,digest):
    backend,inspector,client=env
    backend.asset[digest]=""
    response=open_original(client)
    assert response.status_code==502
    assert inspector.selected is None


@pytest.mark.parametrize("endpoint",["original","stream-open"])
def test_grant_check_cannot_revive_expired_original(env,monkeypatch,endpoint):
    backend,inspector,client=env
    if endpoint=="stream-open":
        _,_,_,record=_staged_stream_fixture(env,monkeypatch)
    else:record=open_original(client).json()
    original_authorize=backend.authorize
    def delayed(token,asset=None):
        answer=original_authorize(token,asset)
        if asset is not None:inspector.selected["expires"]=inspector.clock()-1
        return answer
    monkeypatch.setattr(backend,"authorize",delayed)
    args={"inspection_id":record["inspection_id"]}
    if endpoint=="stream-open":args["mode"]="media"
    response=client.post("/api/v1/nexus-inspection/"+endpoint,json=args)
    assert response.status_code==404
    assert inspector.selected is None and "set-cookie" not in response.headers


def test_expired_partial_is_not_reused_after_a_slow_identity_refresh(env,monkeypatch):
    backend,inspector,client=env
    monkeypatch.setattr(n,"ORIGINAL_RANGE",20)
    clock=[100.]
    inspector.clock=lambda:clock[0]
    actual=backend.run
    offsets=[]
    def slow_refresh(token,route,body):
        if route=="/v1/original":
            offsets.append(body["offset"])
            if offsets==[0,20]:raise HTTPException(503,"temporary provider interruption")
        if route=="/v1/asset" and offsets:clock[0]+=n.TTL
        return actual(token,route,body)
    monkeypatch.setattr(backend,"run",slow_refresh)
    assert open_original(client).status_code==503
    clock[0]+=2
    assert open_original(client).status_code==408
    assert offsets==[0,20]
    assert inspector.partial is None and inspector.selected is None


def test_scopes_require_an_exact_read_permission_not_text_substrings(env,monkeypatch):
    backend,_,client=env
    actual=backend.run
    def scopes(token,route,body):
        response=actual(token,route,body)
        response["roots"].append({"account":ACCOUNT,"path":"/not-selected","permissions":"not_read"})
        return response
    monkeypatch.setattr(backend,"run",scopes)
    result=client.post("/api/v1/nexus-inspection/scopes")
    assert result.status_code==200 and [row["path"] for row in result.json()["roots"]]==["/approved"]


def test_collection_pages_resume_exact_live_filter_then_open_verified_original(env,monkeypatch):
    backend,_,client=env
    actual=backend.run
    def paged(token,route,body):
        response=actual(token,route,body)
        if route=="/v1/list":
            if "cursor" not in body:
                # A live traversal can consume its provider budget with no matches.
                response.update(items=[],state="rate_limited",retry_after_seconds=30)
            else:
                response.update(next_cursor=None)
        return response
    monkeypatch.setattr(backend,"run",paged)
    query={"account":ACCOUNT,"root":"/approved","recursive":True,"media":"image"}
    first=client.post("/api/v1/nexus-inspection/list",json={**query,"limit":1})
    assert first.status_code==200,first.text
    page=first.json()
    assert page["scope"]==query and page["consistency"]=="live_page_checked_not_global_snapshot"
    assert page["items"]==[] and page["state"]=="rate_limited" and page["retry_after_seconds"]==30
    assert page["next_cursor"]=="signed-cursor" and len(backend.calls)==1
    resumed={**query,"limit":1,"cursor":page["next_cursor"]}
    second=client.post("/api/v1/nexus-inspection/list",json=resumed)
    assert second.status_code==200 and second.headers["cache-control"]=="no-store"
    page=second.json()
    assert page["scope"]==query and page["next_cursor"] is None and page["state"]=="page"
    assert backend.calls==[("/v1/list",{**query,"limit":1,"mode":"live"}),
                           ("/v1/list",{**resumed,"mode":"live"})]
    item,=page["items"]
    assert item["mime"]=="image/png" and "knowledge" not in item and "provider_md5" not in item
    selection={k:item[k] for k in ("account","asset_id","path","revision")}
    opened=client.post("/api/v1/nexus-inspection/open",json=selection)
    assert opened.status_code==200
    receipt=opened.json()
    assert {k:receipt[k] for k in selection}==selection and receipt["original_ready"]
    original=client.post("/api/v1/nexus-inspection/original",json={"inspection_id":receipt["inspection_id"]})
    assert original.status_code==200 and original.content==backend.raw
    assert hashlib.sha256(original.content).hexdigest()==receipt["sha256"]
    assert [r for r,_ in backend.calls]==["/v1/list","/v1/list","/v1/asset","/v1/original"]


def test_collection_media_query_preserves_existing_flat_default_and_never_opens_unselected_files(env):
    backend,_,client=env
    query={"account":ACCOUNT,"root":"/approved"}
    all_rows=client.post("/api/v1/nexus-inspection/list",json=query).json()
    assert all_rows["scope"]=={**query,"media":"all","recursive":False} and len(all_rows["items"])==3
    videos=client.post("/api/v1/nexus-inspection/list",json={**query,"media":"video"})
    assert videos.status_code==200
    item,=videos.json()["items"]
    assert item["path"]=="/approved/movie.mp4" and item["mime"]=="video/mp4"
    assert client.post("/api/v1/nexus-inspection/list",json={**query,"media":"audio"}).status_code==422
    assert [r for r,_ in backend.calls]==["/v1/list","/v1/list"]


@pytest.mark.parametrize("fault",["snapshot","missing_rows","missing_cursor","rate_limit_without_cursor",
                                  "wrong_media","folder","missing_revision"])
def test_collection_rejects_receipts_not_matching_the_live_query(env,monkeypatch,fault):
    backend,_,client=env
    actual=backend.run
    def inconsistent(token,route,body):
        response=actual(token,route,body)
        row=dict(response["items"][0])
        response["items"]=[row]
        if fault=="snapshot":response["consistency"]="existing_catalogue_snapshot"
        if fault=="missing_rows":response.pop("items")
        if fault=="missing_cursor":response.pop("next_cursor")
        if fault=="rate_limit_without_cursor":response.update(state="rate_limited",retry_after_seconds=30,next_cursor=None)
        if fault=="wrong_media":row["mime"]="video/mp4"
        if fault=="folder":row["folder"]=True
        if fault=="missing_revision":row.pop("revision")
        return response
    monkeypatch.setattr(backend,"run",inconsistent)
    response=client.post("/api/v1/nexus-inspection/list",json={"account":ACCOUNT,"root":"/approved","media":"image"})
    assert response.status_code==502 and "items" not in response.json() and "next_cursor" not in response.json()
    assert [r for r,_ in backend.calls]==["/v1/list"]


def test_collection_retains_partial_results_and_does_not_restart_a_stale_cursor(env,monkeypatch):
    backend,_,client=env
    actual=backend.run
    def page(token,route,body):
        response=actual(token,route,body)
        if body.get("cursor"):
            raise HTTPException(409,"cursor_scope_or_revision_changed")
        response.update(state="rate_limited",retry_after_seconds=30)
        return response
    monkeypatch.setattr(backend,"run",page)
    query={"account":ACCOUNT,"root":"/approved","recursive":True,"media":"image"}
    first=client.post("/api/v1/nexus-inspection/list",json=query).json()
    assert first["items"][0]["asset_id"]==ASSET and first["retry_after_seconds"]==30
    stale=client.post("/api/v1/nexus-inspection/list",json={**query,"cursor":first["next_cursor"]})
    assert stale.status_code==409 and "items" not in stale.json()
    assert len(backend.calls)==2 and backend.calls[-1][1]["cursor"]=="signed-cursor"


def _rated_live_page(backend,monkeypatch,source):
    # Synthetic Knowledge.asset result from a live list, with independently
    # authorized manual evidence and unrelated fields that must stay private.
    revision="3"*64
    owner={"manual":True,"score":0,"source":source,"revision":1700000000100}
    registry=source=="nexus.file_ratings"
    ratings={"status":"rated","owner":owner,"registry" if registry else "core":dict(owner),
             "technical_quality":{"raw_score":95},"predicted_preference":{"score":98}}
    knowledge={"knowledge_status":"registry_only" if registry else "indexed_binding",
               "knowledge_revision":revision,"ratings":ratings,"subjects":["fixture-only"]}
    row=dict(backend.asset,knowledge=knowledge)
    if registry:
        row.update(verification="existing_verified_remote_sha256",sha256=hashlib.sha256(backend.raw).hexdigest())
        knowledge["source_provenance"]={"provider":"terabox","account":ACCOUNT,"asset_id":ASSET,
                                        "verified_at_ms":1700000000000,"proof":"nexus.remote_content_proofs"}
    actual=backend.run
    def listing(token,route,body):
        assert route=="/v1/list" and "include_owner_rating" not in body
        response=actual(token,route,body)
        response.update(items=[row],knowledge_revision=revision)
        return response
    monkeypatch.setattr(backend,"run",listing)
    return row


@pytest.mark.parametrize("source",["nexus.file_ratings","fusion.precision_overall"])
def test_optional_owner_rating_preserves_zero_source_and_publication_without_fetching_originals(env,monkeypatch,source):
    backend,inspector,client=env
    row=_rated_live_page(backend,monkeypatch,source)
    query={"account":ACCOUNT,"root":"/approved","recursive":True,"media":"image"}
    default=client.post("/api/v1/nexus-inspection/list",json=query)
    assert default.status_code==200 and "rating_evidence" not in default.json()["items"][0]
    assert client.post("/api/v1/nexus-inspection/list",json={**query,"include_owner_rating":"true"}).status_code==422
    response=client.post("/api/v1/nexus-inspection/list",json={**query,"include_owner_rating":True})
    assert response.status_code==200,response.text
    page=response.json()
    item,=page["items"]
    assert item["asset_id"]==ASSET and item["revision"]==REV and item["path"]==PATH
    assert item["rating_evidence"]=={"knowledge_status":row["knowledge"]["knowledge_status"],
        "knowledge_revision":page["knowledge_revision"],"ratings":{"status":"rated","owner":{
            "score":0,"manual":True,"source":source,"revision":1700000000100}}}
    assert all(value not in response.text for value in ("fixture-only","technical_quality","predicted_preference",
                                                        "source_provenance","provider_md5","sha256"))
    assert backend.calls==[("/v1/list",{**query,"mode":"live","limit":30})]*2
    assert inspector.selected is None and inspector.partial is None


@pytest.mark.parametrize("fault",["denied","stale_binding","changed_publication","conflict","automatic",
                                  "wrong_asset","wrong_source","missing_revision","invalid_score",
                                  "missing_manifest_pin","missing_provider_pin","publication_unavailable"])
def test_rating_projection_never_promotes_unavailable_ambiguous_or_automatic_scores(env,monkeypatch,fault):
    backend,_,client=env
    row=_rated_live_page(backend,monkeypatch,"nexus.file_ratings")
    k=row["knowledge"]
    ratings=k["ratings"]
    if fault=="denied":k["knowledge_status"]="not_authorized"
    if fault=="stale_binding":k["knowledge_status"]="stale_or_unverified_binding"
    if fault=="changed_publication":k["knowledge_revision"]="b"*64
    if fault=="conflict":ratings.update(status="owner_rating_conflict",owner=None)
    if fault=="automatic":ratings["owner"]["manual"]=False
    if fault=="wrong_asset":k["source_provenance"]["asset_id"]="other"
    if fault=="wrong_source":ratings["owner"]["source"]="technical_quality"
    if fault=="missing_revision":ratings["owner"]["revision"]=None
    if fault=="invalid_score":ratings["owner"]["score"]=False
    if fault=="missing_manifest_pin":row["sha256"]=None
    if fault=="missing_provider_pin":row["provider_md5"]=None
    if fault=="publication_unavailable":k["knowledge_revision"]=None
    response=client.post("/api/v1/nexus-inspection/list",json={
        "account":ACCOUNT,"root":"/approved","include_owner_rating":True})
    assert response.status_code==200,response.text
    item,=response.json()["items"]
    assert item["asset_id"]==ASSET and "score" not in response.text and "fixture-only" not in response.text
    if fault=="denied":assert item["rating_evidence"]=={"knowledge_status":"not_authorized"}
    if fault=="conflict":assert item["rating_evidence"]["ratings"]=={"status":"owner_rating_conflict","owner":None}
    assert len(backend.calls)==1


def test_opt_in_rating_page_is_discarded_if_the_machine_grant_changes(env,monkeypatch):
    backend,_,client=env
    _rated_live_page(backend,monkeypatch,"fusion.precision_overall")
    actual=backend.run
    def changed(token,route,body):
        response=actual(token,route,body)
        backend.grant="new-grant"
        return response
    monkeypatch.setattr(backend,"run",changed)
    failed=client.post("/api/v1/nexus-inspection/list",json={
        "account":ACCOUNT,"root":"/approved","include_owner_rating":True})
    assert failed.status_code==401 and len(backend.calls)==1
    assert "rating_evidence" not in failed.text and ASSET not in failed.text


def test_recursive_listing_preserves_non_ascii_paths_and_does_not_expand_flat_pages(env,monkeypatch):
    backend,_,client=env
    actual=backend.run
    nested="/approved/Projet/日本語.png"
    def listing(token,route,body):
        response=actual(token,route,body)
        response["items"]=[dict(response["items"][0],path=nested)]
        return response
    monkeypatch.setattr(backend,"run",listing)
    body={"account":ACCOUNT,"root":"/approved","limit":1}
    assert client.post("/api/v1/nexus-inspection/list",json=body).status_code==502
    page=client.post("/api/v1/nexus-inspection/list",json={**body,"recursive":True})
    assert page.status_code==200 and page.json()["items"][0]["path"]==nested
    assert page.json()["next_cursor"]=="signed-cursor"
    assert all(route=="/v1/list" for route,_ in backend.calls)


@pytest.mark.parametrize("bad_revision",[None,"",False])
def test_unbound_machine_grant_cannot_admit_an_original(env,bad_revision):
    backend,inspector,client=env
    backend.grant=bad_revision
    response=open_original(client)
    assert response.status_code==401 and not backend.calls
    assert inspector.selected is None and inspector.partial is None


def test_original_range_receipt_requires_an_exact_integer_extent(env,monkeypatch):
    backend,inspector,client=env
    actual=backend.run
    def invalid_extent(token,route,body):
        response=actual(token,route,body)
        if route!="/v1/original":return response
        data,row,offset=response
        return data,dict(row,size_bytes=float(row["size_bytes"])),offset
    monkeypatch.setattr(backend,"run",invalid_extent)
    assert open_original(client).status_code==502
    assert inspector.selected is None and inspector.partial is None


@pytest.mark.parametrize("change",["replacement","truncate","append"])
def test_staged_range_requires_the_admitted_bytes_and_extent(env,monkeypatch,change):
    backend,inspector,client,record=_staged_stream_fixture(env,monkeypatch)
    raw=inspector.selected["raw"]
    count=len(backend.calls)
    with inspector.lock:
        if change=="replacement":raw.file.seek(8);raw.file.write(b"!")
        if change=="truncate":raw.file.truncate(10)
        if change=="append":raw.file.seek(0,2);raw.file.write(b"!")
        raw.file.flush()
    request={"inspection_id":record["inspection_id"],"offset":3,"length":10}
    result=client.post("/api/v1/nexus-inspection/original-range",json=request)
    assert result.status_code==409
    assert "x-nexus-range-sha256" not in result.headers
    assert raw.file.closed and inspector.selected is None
    assert len(backend.calls)==count
    assert client.post("/api/v1/nexus-inspection/original-range",json=request).status_code==404


def test_staged_stream_stops_before_a_changed_block_is_yielded(env,monkeypatch):
    backend,inspector,client,record=_staged_stream_fixture(env,monkeypatch)
    request={"inspection_id":record["inspection_id"],"mode":"media"}
    url=client.post("/api/v1/nexus-inspection/stream-open",json=request).json()["url"]
    chunks=inspector.stream_chunks(url.rsplit("/",1)[1],client.cookies.get(n.STREAM_COOKIE,path=url),
                                   0,len(backend.raw)-1,record["inspection_id"])
    assert next(chunks)==backend.raw[:5]
    raw=inspector.selected["raw"]
    with inspector.lock:
        raw.file.seek(6);raw.file.write(b"?");raw.file.flush()
    with pytest.raises(HTTPException) as error:next(chunks)
    assert error.value.status_code==409
    assert raw.file.closed and inspector.selected is None
    assert client.head(url).status_code==404


def test_staged_raster_is_verified_before_each_new_decoder_session(env,monkeypatch):
    backend,inspector,client=env
    monkeypatch.setattr(n,"MAX_ORIGINAL",8)
    monkeypatch.setattr(n,"STREAM_BLOCK",17)
    response=client.post("/api/v1/nexus-inspection/open-large",
        json={"account":ACCOUNT,"asset_id":ASSET,"path":PATH,"revision":REV})
    assert response.status_code==200,response.text
    ident=response.json()["inspection_id"];raw=inspector.selected["raw"]
    for _ in range(2):
        crop=pixels(client,ident,mode="detail",left=5,top=3,width=10,height=6)
        assert crop.status_code==200,crop.text
        with Image.open(io.BytesIO(crop.content)) as image:
            assert image.tobytes()==backend.original.crop((5,3,15,9)).tobytes()
        assert not raw.file.closed
    with inspector.lock:
        raw.file.seek(0);raw.file.write(b"!");raw.file.flush()
    failed=pixels(client,ident,mode="overview")
    assert failed.status_code==409
    assert raw.file.closed and inspector.selected is None
    assert "x-nexus-pixel-sha256" not in failed.headers


def test_verified_random_access_reads_only_touched_blocks(env,monkeypatch):
    backend,inspector,client,record=_staged_stream_fixture(env,monkeypatch)
    raw=inspector.selected["raw"]
    read=raw.file.read;sizes=[]
    def count(length):
        sizes.append(length)
        return read(length)
    monkeypatch.setattr(raw.file,"read",count)
    calls=len(backend.calls)
    result=client.post("/api/v1/nexus-inspection/original-range",
        json={"inspection_id":record["inspection_id"],"offset":3,"length":8})
    assert result.status_code==200 and result.content==backend.raw[3:11]
    assert sizes==[5,5,5] and len(backend.calls)==calls


def test_sealed_index_spills_and_closes_without_replacing_the_original(env,monkeypatch):
    backend,inspector,client=env
    # Shrink blocks to exercise the actual 1 MiB index rollover on a small fixture.
    monkeypatch.setattr(n,"MAX_ORIGINAL",128)
    monkeypatch.setattr(n,"STREAM_BLOCK",4)
    backend.raw=bytes(range(256))*513
    backend.asset.update(mime="application/octet-stream",size_bytes=len(backend.raw),
        provider_md5=hashlib.md5(backend.raw,usedforsecurity=False).hexdigest())
    response=client.post("/api/v1/nexus-inspection/open-large",
        json={"account":ACCOUNT,"asset_id":ASSET,"path":PATH,"revision":REV})
    assert response.status_code==200,response.text
    raw=inspector.selected["raw"]
    assert raw.commitments.tell()>1024*1024 and raw.commitments._rolled
    assert raw.memory is None
    with pytest.raises(ValueError):raw.extend(b"extra")
    original_size=len(backend.raw)
    assert raw.read(original_size-23,23)==backend.raw[-23:]
    ident={"inspection_id":response.json()["inspection_id"]}
    assert client.post("/api/v1/nexus-inspection/close",json=ident).status_code==200
    assert raw.file.closed and raw.commitments.closed


def test_missing_block_commitment_never_releases_bytes_or_leaks_handles(env,monkeypatch):
    _,inspector,client,record=_staged_stream_fixture(env,monkeypatch)
    raw=inspector.selected["raw"]
    with inspector.lock:raw.commitments.truncate(31)
    response=client.post("/api/v1/nexus-inspection/original-range",
        json={"inspection_id":record["inspection_id"],"offset":1,"length":1})
    assert response.status_code==409 and inspector.selected is None
    assert raw.file.closed and raw.commitments.closed


@pytest.mark.parametrize("mime",["image/jpeg","image/bmp","image/gif","image/webp"])
def test_staged_decoder_view_keeps_supported_formats_seekable(env,monkeypatch,mime):
    backend,inspector,client=env
    monkeypatch.setattr(n,"MAX_ORIGINAL",8)
    monkeypatch.setattr(n,"STREAM_BLOCK",113)
    buffer=io.BytesIO()
    backend.original.save(buffer,format=n.FORMAT[mime])
    backend.raw=buffer.getvalue()
    backend.asset.update(mime=mime,size_bytes=len(backend.raw),
        provider_md5=hashlib.md5(backend.raw,usedforsecurity=False).hexdigest())
    opened=client.post("/api/v1/nexus-inspection/open-large",
        json={"account":ACCOUNT,"asset_id":ASSET,"path":PATH,"revision":REV})
    assert opened.status_code==200,opened.text
    ident=opened.json()["inspection_id"]
    result=pixels(client,ident,mode="detail",left=0,top=1,width=5,height=9)
    assert result.status_code==200,result.text
    with Image.open(io.BytesIO(result.content)) as crop,Image.open(io.BytesIO(backend.raw)) as source:
        assert crop.convert("RGB").tobytes()==source.convert("RGB").crop((0,1,5,10)).tobytes()
    assert not inspector.selected["raw"].file.closed
