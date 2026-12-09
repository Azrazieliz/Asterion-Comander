"""Future isolated receiver fixture. No public host, upload, or real VPN."""
import asyncio
import hashlib

import httpx
import pytest

from asterion_remote.vpn_upload_observer import CONTRACT, PATH, SAMPLE_BYTES, create_observer


@pytest.mark.parametrize("peer,tls,extra,actual,expected", [
    ("1.1.1.1", True, {}, SAMPLE_BYTES, 200),
    ("2606:4700:4700::1111", True, {}, SAMPLE_BYTES, 200),
    ("192.168.1.9", True, {}, SAMPLE_BYTES, 400),
    ("1.1.1.1", False, {}, SAMPLE_BYTES, 400),
    ("1.1.1.1", True, {"X-Forwarded-For": "9.9.9.9"}, SAMPLE_BYTES, 400),
    ("1.1.1.1", True, {"Authorization": "Bearer " + "b"*43}, SAMPLE_BYTES, 401),
    ("1.1.1.1", True, {}, SAMPLE_BYTES-1, 400),
    ("1.1.1.1", True, {}, SAMPLE_BYTES+1, 413),
])
def test_exact_authenticated_receipt(peer, tls, extra, actual, expected):
    async def probe():
        nonce="c"*32
        payload=b"z"*actual
        headers={"Authorization":"Bearer "+"a"*43,"Content-Type":"application/octet-stream",
                 "Content-Length":str(SAMPLE_BYTES),"X-Asterion-Sample":nonce,**extra}
        transport=httpx.ASGITransport(app=create_observer("a"*43),client=(peer,443))
        async with httpx.AsyncClient(transport=transport,base_url=("https" if tls else "http")+"://observer.test") as client:
            response=await client.post(PATH,headers=headers,content=payload)
        assert response.status_code==expected
        assert response.headers["cache-control"]=="no-store"
        if expected==200:
            assert response.json()=={"contract":CONTRACT,"sample":nonce,"received_bytes":SAMPLE_BYTES,
                "sha256":hashlib.sha256(payload).hexdigest(),"observed_peer":peer}
        else:
            assert "sha256" not in response.json()
    asyncio.run(probe())
