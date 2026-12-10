"""Verify actual native raster selection and decoded screen receipts, not an ACK."""
import base64
import hashlib
import io
import sys
import types
from urllib.parse import parse_qs,urlsplit

import pytest
from PIL import Image
from fastapi import HTTPException

from asterion_remote import github_bridge as bridge
from asterion_remote.app import screenshot


def test_native_region_grabs_exact_monitor_relative_coordinates(monkeypatch):
    captured=[]
    class Screen:
        monitors=[{"left":-500,"top":0,"width":1000,"height":600},
                  {"left":-500,"top":0,"width":500,"height":600}]
        def __enter__(self):return self
        def __exit__(self,*args):pass
        def grab(self,bounds):
            captured.append(dict(bounds))
            w,h=bounds["width"],bounds["height"]
            raw=Image.new("RGB",(w,h),(12,34,56)).tobytes()
            return types.SimpleNamespace(size=(w,h),rgb=raw)
    monkeypatch.setitem(sys.modules,"mss",types.SimpleNamespace(mss=Screen))
    response=screenshot(monitor=1,format="png",left=25,top=40,width=80,height=90)
    assert captured==[{"left":-475,"top":40,"width":80,"height":90}]
    receipt=bridge.pixel_receipt(response.body,response.media_type)
    assert receipt["mime"]=="image/png"
    assert (receipt["width"],receipt["height"])==(80,90)
    assert receipt["sha256"]==hashlib.sha256(response.body).hexdigest()
    decoded=base64.b64decode(receipt["image_b64"],validate=True)
    with Image.open(io.BytesIO(decoded)) as im:
        assert im.getpixel((37,59))==(12,34,56)
    with pytest.raises(HTTPException) as incomplete:
        screenshot(monitor=1,left=3,width=10)
    assert incomplete.value.status_code==422
    with pytest.raises(HTTPException) as outside:
        screenshot(monitor=1,left=480,top=0,width=50,height=10)
    assert outside.value.status_code==422
    assert len(captured)==1


def test_jpeg_receipt_compatibility_and_actual_decode():
    out=io.BytesIO()
    Image.new("RGB",(32,24),(12,45,220)).save(out,format="JPEG",quality=95)
    data=out.getvalue()
    receipt=bridge.pixel_receipt(data,"image/jpeg; charset=binary")
    assert receipt["decoded_pixels_verified"]
    assert (receipt["width"],receipt["height"])==(32,24)
    assert receipt["jpeg_b64"]==base64.b64encode(data).decode("ascii")
    assert "image_b64" not in receipt
    with pytest.raises(ValueError,match="Invalid or incomplete"):
        bridge.pixel_receipt(data[:30],"image/jpeg")
    with pytest.raises(ValueError,match="Invalid or incomplete"):
        bridge.pixel_receipt(data,"image/png")
    with pytest.raises(ValueError,match="content type"):
        bridge.pixel_receipt(b'{"ok":true}',"application/json")


def test_bridge_routes_exact_requested_region_and_existing_frame(monkeypatch):
    calls=[]
    def pc(path,key,method="GET",body=None,binary=False):
        calls.append((path,method,body,binary))
        return {"fixture":True}
    monkeypatch.setattr(bridge,"pc",pc)
    params={"monitor":2,"format":"png","left":10,"top":11,"width":25,"height":26}
    bridge.run({"op":"pc_screen","params":params},"local-key")
    query=parse_qs(urlsplit(calls[-1][0]).query)
    assert query=={k:[str(v)] for k,v in params.items()}
    assert calls[-1][1:]==("GET",None,True)
    with pytest.raises(ValueError):
        bridge.run({"op":"pc_screen","params":{"left":5}},"local-key")
    with pytest.raises(ValueError):
        bridge.run({"op":"pc_screen","params":{"monitor":True}},"local-key")
    bridge.run({"op":"phone_observation_get_frame","params":{"frame_id":"frame-1234567890123.jpg"}},"local-key")
    assert calls[-1]==("/api/v1/phone/observation/frames/frame-1234567890123.jpg","GET",None,True)
    with pytest.raises(ValueError):
        bridge.run({"op":"phone_observation_get_frame","params":{"frame_id":"../secret.jpg"}},"local-key")
    assert len(calls)==2


def test_native_phone_detail_end_to_end_route_and_actual_pixels(monkeypatch):
    from asterion_remote import native_phone_rpc as rpc, phone_bridge, native_routes
    from fastapi import FastAPI
    from fastapi.testclient import TestClient
    import httpx

    png=io.BytesIO()
    original=Image.new("RGB",(32,48))
    original.putdata([(x*7%256,y*5%256,(x+y)*3%256)
                      for y in range(48) for x in range(32)])
    original.save(png,format="PNG")
    exact=png.getvalue()
    token="pixel-test-"+"t"*40
    calls=[]
    async def invoke(record,timeout):
        calls.append(record)
        return {"jsonrpc":"2.0","id":record["id"],"result":{"content":[{
            "type":"image","mimeType":"image/png",
            "data":base64.b64encode(exact).decode()}]}}
    monkeypatch.setattr(rpc,"load_registered_phone",lambda:{"token":token})
    monkeypatch.setattr(rpc,"connected",lambda:True)
    monkeypatch.setattr(rpc,"invoke",invoke)
    paired={"base_url":"http://192.168.3.8:8973","token":token}
    monkeypatch.setattr(phone_bridge,"load",lambda:dict(paired))
    app=FastAPI()
    app.include_router(rpc.router)
    with TestClient(app,client=("127.0.0.1",8123)) as client:
        class Relay:
            def post(self,url,json,headers,timeout):
                return client.post("/phone/rpc",json=json,headers=headers)
            def request(self,*a,**k):
                pytest.fail("Native screen detail must use the authenticated relay")
        monkeypatch.setattr(phone_bridge,"_phone_http",Relay())
        response=native_routes.phone_screen_detail(100,120,32,48)
        assert response.body==exact
        assert response.media_type=="image/png"
        def pc(path,key,method="GET",body=None,binary=False):
            query=parse_qs(urlsplit(path).query)
            assert binary and method=="GET" and body is None
            answer=native_routes.phone_screen_detail(**{k:int(v[0]) for k,v in query.items()})
            return bridge.pixel_receipt(answer.body,answer.media_type)
        monkeypatch.setattr(bridge,"pc",pc)
        receipt=bridge.run({"op":"phone_screen_detail","params":{
            "left":100,"top":120,"width":32,"height":48}},"windows-fixture-key")
        assert receipt["sha256"]==hashlib.sha256(exact).hexdigest()
        assert base64.b64decode(receipt["image_b64"],validate=True)==exact
        with Image.open(io.BytesIO(base64.b64decode(receipt["image_b64"]))) as actual:
            assert list(actual.getdata())==list(original.getdata())
        assert len(calls)==2
        assert all(record["params"]=={"name":"control_phone_screen_detail","arguments":{
            "left":100,"top":120,"width":32,"height":48}} for record in calls)
        with pytest.raises(HTTPException,match="invalid_native_pixel_bounds"):
            native_routes.phone_screen_detail(0,0,1000,1000)
        with pytest.raises(HTTPException,match="pixels could not be decoded"):
            native_routes.phone_screen_detail(100,120,33,48)
        assert len(calls)==3


@pytest.mark.parametrize("bounds",[(0,0,0,1),(0,0,400,400),(8190,0,3,1),
                                  (-1,0,1,1),(0,0,True,1)])
def test_detail_rejects_invalid_native_bounds_before_dispatch(bounds):
    from asterion_remote.native_phone_rpc import screen_detail_path
    with pytest.raises(HTTPException) as invalid:
        screen_detail_path(*bounds)
    assert invalid.value.status_code==422
    assert invalid.value.detail["dispatched"] is False


def test_pairing_change_during_rpc_blocks_stale_pixels_and_lan_fallback(monkeypatch):
    from asterion_remote import phone_bridge
    import httpx
    paired={"base_url":"http://192.168.3.8:8973","token":"p"*40}
    monkeypatch.setattr(phone_bridge,"load",lambda:dict(paired))
    def replaced(*args):
        paired["token"]="q"*40
        return None
    monkeypatch.setattr(phone_bridge,"_request_via_outbound_wss",replaced)
    class DenyLan:
        def request(self,*a,**k):pytest.fail("Stale pairing must not dispatch")
    monkeypatch.setattr(phone_bridge,"_phone_http",DenyLan())
    with pytest.raises(HTTPException,match="pairing or private callback changed"):
        phone_bridge.request("/screen")
    def replaced_after(*args):
        paired["token"]="r"*40
        return httpx.Response(200,content=b"old response")
    monkeypatch.setattr(phone_bridge,"_request_via_outbound_wss",replaced_after)
    with pytest.raises(HTTPException,match="pairing or private callback changed"):
        phone_bridge.request("/screen")
