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
