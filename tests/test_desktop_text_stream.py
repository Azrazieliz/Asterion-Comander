import hashlib
import pytest
from asterion_remote.desktop_text_stream import DesktopTextUpload
from asterion_remote.windows_text_input import _utf16_units,_send_batches

def test_long_unicode_stream_is_exact_and_unbounded_by_legacy_limit():
    original="! § / \\ é 日本語 😀\n"*16000
    raw=original.encode("utf-8")
    upload=DesktopTextUpload((1,2,3,4),expected_bytes=len(raw),expected_sha=hashlib.sha256(raw).hexdigest())
    try:
        for i,offset in enumerate(range(0,len(raw),257)):upload.add(raw[offset:offset+257],i)
        upload.finish()
        assert "".join(upload.chunks())==original
        assert upload.receipt()["requested_characters"]==len(original)>131072
        recorded=[]
        def sender(n,events,abi):
            recorded.extend(events[i].u.ki.wScan for i in range(0,n,2))
            return n
        assert _send_batches(map(_utf16_units,upload.chunks()),sender,lambda:(1,2,3,4),pause=lambda _:None)==len(_utf16_units(original))
        assert recorded==_utf16_units(original)
    finally:upload.close()

def test_incomplete_or_corrupt_stream_never_exposes_text():
    upload=DesktopTextUpload((1,2,3,4),expected_bytes=3,expected_sha="0"*64)
    try:
        with pytest.raises(ValueError):upload.add(b"abc",1)
        upload.add(b"ab",0)
        with pytest.raises(ValueError):upload.finish()
        with pytest.raises(ValueError):list(upload.chunks())
    finally:upload.close()
