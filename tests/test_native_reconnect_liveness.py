"""Exercise the actual native relay coroutine; no replacement transport."""
import asyncio
import json

import pytest
from starlette.websockets import WebSocketDisconnect

from asterion_remote import native_phone_live as relay

TOKEN="p"*64


class Socket:
    def __init__(self, token=TOKEN, responds=False, stall_send=False):
        self.headers={"authorization":"Bearer "+token}
        self.responds=responds
        self.stall_send=stall_send
        self.incoming=asyncio.Queue()
        self.accepted=asyncio.Event()
        self.closed=asyncio.Event()
        self.sent=[]
        self.code=None

    async def accept(self):
        self.accepted.set()

    async def close(self,code=1000):
        self.code=code
        self.closed.set()
        self.incoming.put_nowait(None)

    async def receive_text(self):
        value=await self.incoming.get()
        if value is None:
            raise WebSocketDisconnect(1000)
        return value

    async def send_text(self,raw):
        item=json.loads(raw)
        self.sent.append(item)
        if self.stall_send:
            await asyncio.Event().wait()
        if self.responds:
            self.incoming.put_nowait(json.dumps({
                "id":item["id"],"rpc":{"jsonrpc":"2.0","id":item["rpc"]["id"],"result":{}}
            }))


def setup_relay(monkeypatch):
    monkeypatch.setattr(relay,"_active",None)
    monkeypatch.setattr(relay,"_active_registration",None)
    monkeypatch.setattr(relay,"_pending",{})
    monkeypatch.setattr(relay,"_send_lock",asyncio.Lock())
    monkeypatch.setattr(relay,"load_registered_phone",lambda:{"token":TOKEN})
    monkeypatch.setattr(relay,"paired_device_is_authorized",lambda _:False)
    monkeypatch.setattr(relay,"try_record",lambda *a,**k:None)


async def start(socket):
    task=asyncio.create_task(relay.phone_live(socket))
    await asyncio.wait_for(socket.accepted.wait(),1)
    return task


def test_healthy_same_pairing_is_not_replaced(monkeypatch):
    async def scenario():
        setup_relay(monkeypatch)
        old=Socket(responds=True)
        task=await start(old)
        other=Socket()
        await asyncio.wait_for(relay.phone_live(other),3)
        assert other.code==1008 and not other.accepted.is_set()
        assert relay._active is old and relay.connected()
        assert [x["rpc"]["method"] for x in old.sent]==["ping"]
        assert not relay._pending
        await old.close()
        await task
    asyncio.run(scenario())


def test_idle_stale_same_pairing_recovers_without_replaying(monkeypatch):
    async def scenario():
        setup_relay(monkeypatch)
        old=Socket()
        old_task=await start(old)
        new=Socket(responds=True)
        new_task=asyncio.create_task(relay.phone_live(new))
        await asyncio.wait_for(new.accepted.wait(),4)
        await asyncio.wait_for(old_task,1)
        assert old.closed.is_set() and relay._active is new
        assert [x["rpc"]["method"] for x in old.sent]==["ping"]
        answer=await relay.invoke({"jsonrpc":"2.0","method":"ping","id":"fresh"},timeout=1)
        assert answer["id"]=="fresh"
        assert not relay._pending
        await new.close()
        await new_task
    asyncio.run(scenario())


def test_busy_session_is_not_interrupted_or_replayed(monkeypatch):
    async def scenario():
        setup_relay(monkeypatch)
        old=Socket()
        task=await start(old)
        action=asyncio.create_task(relay.invoke({
            "jsonrpc":"2.0","method":"tools/call","id":"once",
            "params":{"name":"control_phone_input","arguments":{"action":"back"}}
        },timeout=3))
        for _ in range(50):
            if old.sent:break
            await asyncio.sleep(.01)
        assert len(old.sent)==1
        duplicate=Socket()
        await asyncio.wait_for(relay.phone_live(duplicate),1)
        assert duplicate.code==1008
        assert len(old.sent)==1 and relay._active is old
        item=old.sent[0]
        old.incoming.put_nowait(json.dumps({
            "id":item["id"],"rpc":{"jsonrpc":"2.0","id":"once","result":{}}
        }))
        assert (await action)["id"]=="once"
        await old.close()
        await task
    asyncio.run(scenario())


def test_stalled_send_consumes_total_rpc_deadline(monkeypatch):
    async def scenario():
        setup_relay(monkeypatch)
        old=Socket(stall_send=True)
        task=await start(old)
        with pytest.raises(relay.DirectPhoneUncertain):
            await asyncio.wait_for(relay.invoke({
                "jsonrpc":"2.0","method":"ping","id":"never"
            },timeout=.05),1)
        assert len(old.sent)==1
        assert not relay._pending and not relay._send_lock.locked()
        await old.close()
        await task
    asyncio.run(scenario())


def test_native_read_timeout_recovers_lan_but_writes_and_denials_do_not(monkeypatch):
    import httpx
    from fastapi import HTTPException
    from asterion_remote import phone_bridge
    reply={"status":504,"state":"outcome_unknown","dispatched":True}
    class LocalRelay:
        def post(self,*args,**kwargs):
            return httpx.Response(reply["status"],json={
                "detail":{"state":reply["state"],"dispatched":reply["dispatched"]}})
    monkeypatch.setattr(phone_bridge,"_phone_http",LocalRelay())
    assert phone_bridge._request_via_outbound_wss("/health","GET",None,2,TOKEN) is None
    with pytest.raises(HTTPException):
        phone_bridge._request_via_outbound_wss("/input","POST",{"action":"back"},2,TOKEN)
    reply.update(status=503,state="no_session",dispatched=False)
    assert phone_bridge._request_via_outbound_wss("/input","POST",{"action":"back"},2,TOKEN) is None
    for status,state in ((424,"phone_tool_error"),(401,"unauthorized"),(503,"owner_policy_denied")):
        reply.update(status=status,state=state,dispatched=False)
        with pytest.raises(HTTPException):
            phone_bridge._request_via_outbound_wss("/health","GET",None,2,TOKEN)


@pytest.mark.parametrize("status",[401,403])
def test_control_screen_denial_stays_authorization_failure_on_native_and_direct_routes(monkeypatch,status):
    import httpx
    from fastapi import HTTPException
    from asterion_remote import phone_bridge

    class Transport:
        native_available=True
        direct_reads=0
        def post(self,*args,**kwargs):
            if self.native_available:
                return httpx.Response(status,json={"detail":{"state":"unauthorized","dispatched":False}})
            return httpx.Response(503,json={"detail":{"state":"no_session","dispatched":False}})
        def request(self,*args,**kwargs):
            self.direct_reads+=1
            return httpx.Response(status)

    transport=Transport()
    monkeypatch.setattr(phone_bridge,"_phone_http",transport)
    monkeypatch.setattr(phone_bridge,"load",lambda:{"token":TOKEN,"base_url":"http://192.168.1.13:8973"})
    with pytest.raises(HTTPException) as native:
        phone_bridge.request("/screen")
    assert native.value.status_code==status and transport.direct_reads==0
    transport.native_available=False
    with pytest.raises(HTTPException) as direct:
        phone_bridge.request("/screen")
    assert direct.value.status_code==status and transport.direct_reads==1


def test_exact_partner_status_can_change_routes_but_cancellation_never_replays(monkeypatch):
    from fastapi import HTTPException
    import httpx
    from asterion_remote import phone_bridge
    calls=[]
    result={"response":httpx.Response(504,json={"detail":{"state":"outcome_unknown","dispatched":True}})}
    class Relay:
        def post(self,*a,**kw):
            calls.append(kw["json"]["payload"])
            return result["response"]
    monkeypatch.setattr(phone_bridge,"_phone_http",Relay())
    path="/app-bridge/operation"
    observation={"package":"com.asterion.nexus","request_id":"operation-001","cancel":False}
    assert phone_bridge._request_via_outbound_wss(path,"POST",observation,2,TOKEN) is None
    with pytest.raises(HTTPException,match="outcome unknown"):
        phone_bridge._request_via_outbound_wss(path,"POST",{**observation,"cancel":True},2,TOKEN)
    for malformed in ({**observation,"cancel":0},{**observation,"irrelevant":1},
                      {"package":observation["package"],"request_id":observation["request_id"]}):
        with pytest.raises(HTTPException,match="outcome unknown"):
            phone_bridge._request_via_outbound_wss(path,"POST",malformed,2,TOKEN)
    result["response"]=httpx.Response(403,json={"detail":{"dispatched":False,"state":"unauthorized"}})
    with pytest.raises(HTTPException) as denied:
        phone_bridge._request_via_outbound_wss(path,"POST",observation,2,TOKEN)
    assert denied.value.status_code==403 and len(calls)==6
