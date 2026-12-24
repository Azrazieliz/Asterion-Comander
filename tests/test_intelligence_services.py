import os
import pytest
from fastapi import HTTPException
from asterion_remote import intelligence_services as services, skill_studio, browser_crawler, windows_reverse_rpc

def test_actual_skill_catalog_and_view(monkeypatch,tmp_path):
    monkeypatch.setenv("ASTERION_SKILL_STUDIO_ROOT",str(tmp_path/"skills"))
    entry=skill_studio.create("example:skill","Read worker health","pc",[{"kind":"health"}])
    catalog=services.catalog()
    table={r["id"]:r for r in catalog["descriptors"]}
    row=table["skills.catalog"]
    result=services.read(services.ReadRequest(capability=row["id"],revision=row["revision"],inputs={},request_id="read-skill-catalog"))
    assert result["payload"]["items"][0]["id"]==entry["id"]
    row=table["skills.inspect"]
    detail=services.read(services.ReadRequest(capability=row["id"],revision=row["revision"],inputs={"skill_id":entry["id"]},request_id="read-skill-detail"))
    assert detail["payload"]["state"]=="draft" and detail["payload"]["sha256"]==entry["sha256"]
    assert detail["payloadSha256"]==services.pin(detail["payload"])
    assert all(not x["externalEffectsAuthorized"] for x in catalog["descriptors"])
    with pytest.raises(HTTPException) as e:
        services.read(services.ReadRequest(capability="skills.execute",revision=row["revision"],inputs={},request_id="forbidden-skill"))
    assert e.value.status_code==404

def test_crawler_routes_to_original_typed_source_adapter(monkeypatch):
    calls=[]
    def capture(url,text_limit):
        calls.append((url,text_limit))
        return {"ok":True,"original_url":url,"text":"Source evidence","content_sha256":"a"*64}
    monkeypatch.setattr(browser_crawler,"capture_public",capture)
    row=next(r for r in services.catalog()["descriptors"] if r["id"]=="crawler.capture")
    request=services.ReadRequest(capability=row["id"],revision=row["revision"],inputs={"url":"https://example.org/source"},request_id="capture-original")
    result=services.read(request)
    assert calls==[("https://example.org/source",20000)]
    assert result["payload"]["text"]=="Source evidence" and result["observedOnly"]
    with pytest.raises(HTTPException) as e:
        services.read(request.model_copy(update={"revision":"0"*64}))
    assert e.value.status_code==409 and len(calls)==1
    assert windows_reverse_rpc.allowed("GET","/api/v1/v2/intelligence/capabilities")
    assert windows_reverse_rpc.allowed("POST","/api/v1/v2/intelligence/read")
    assert not windows_reverse_rpc.allowed("POST","/api/v1/v2/intelligence/execute-anything")
