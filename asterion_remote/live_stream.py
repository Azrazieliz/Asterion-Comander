"""Authenticated full-duplex LAN video + input WebSocket for Asterion Control.

Android is the controller, Windows is a worker. This transport does not use GitHub,
ADB, Work, or Desktop Commander. Private LAN only unless an encrypted authenticated
VPN is provisioned. The WebSocket handshake requires a previously paired token.
"""
from __future__ import annotations

import asyncio
import base64
import contextlib
import secrets
import struct
import threading
import time
import httpx
from fastapi import WebSocket, WebSocketDisconnect

from .frame_admission import FrameAdmission, TimedMJPEGBuffer
from .security import configured_token
from .pairing import is_authorized
from .phone_bridge import (load as load_phone_pairing, request as phone_request,
                           require_current_pairing)
from fastapi import HTTPException


_monotonic=time.monotonic
BOUND_FRAME_MAX_AGE=2.5
PHONE_LAN_RETRY_SECONDS=10.0
PHONE_RELAY_RETRY_SECONDS=3.0
PHONE_VIDEO_IDLE_SECONDS=6.0
PHONE_FIRST_ROUTE_GRACE=.35
PHONE_SNAPSHOT_RETRY_UNIT_SECONDS=1.0
PHONE_DISPLAY_FEED="http://127.0.0.1:8995/phone/display/feed"
PHONE_VIDEO_TRANSIENT={404,408,429,500,502,503,504}
PHONE_SNAPSHOT_TRANSIENT={408,429,500,502,503,504}
PHONE_COORDINATE_ACTIONS={"tap","swipe","long_press"}


def _frame_current(captured):
    age=_monotonic()-captured
    return 0<=age<=BOUND_FRAME_MAX_AGE


def _take_mjpeg_frame(buffer: bytearray) -> bytes | None:
    """Return a complete fresh JPEG from one native authenticated MJPEG stream."""
    import re
    marker=b'--asterionframe\r\n'
    start=buffer.find(marker)
    if start<0:
        if len(buffer)>len(marker):del buffer[:-len(marker)]
        return None
    if start:del buffer[:start]
    end=buffer.find(b'\r\n\r\n',len(marker))
    if end<0:
        if len(buffer)>4096:raise ValueError('Invalid MJPEG frame headers')
        return None
    if end-len(marker)>4096:raise ValueError('Native MJPEG frame headers exceed limit')
    headers={}
    for line in bytes(buffer[len(marker):end]).split(b'\r\n'):
        name,colon,value=line.partition(b':')
        name=name.lower()
        if (not colon or not re.fullmatch(rb'[a-z0-9-]+',name) or name in headers or
            any(c<32 and c!=9 or c>126 for c in value)):
            raise ValueError('Ambiguous native MJPEG frame header')
        headers[name]=value.strip(b' \t')
    extent=headers.get(b'content-length',b'')
    if headers.get(b'content-type',b'').lower()!=b'image/jpeg' or not re.fullmatch(rb'[0-9]{1,7}',extent):
        raise ValueError('Invalid native MJPEG frame media type or extent')
    length=int(extent)
    if not 4<=length<=4_000_000:raise ValueError('MJPEG frame size exceeded')
    done=end+4+length+2
    if len(buffer)<done:return None
    frame=bytes(buffer[end+4:end+4+length])
    if buffer[done-2:done]!=b'\r\n' or not frame.startswith(b'\xff\xd8') or not frame.endswith(b'\xff\xd9'):
        raise ValueError('Malformed JPEG frame')
    del buffer[:done]
    return frame


from .worker_restart_admission import admission as restart_admission


def install_stream(app, desktop_capture, desktop_input, desktop_monitors=None, *, desktop_capture_bound=None,
                   desktop_input_bound=None,desktop_text_upload=None,desktop_clipboard_upload=None,desktop_cursor_frame=False):
    @app.websocket('/api/v1/stream/{source}')
    async def stream(websocket: WebSocket, source: str):
        if source not in ('desktop', 'phone'):
            await websocket.close(code=1008)
            return

        origin=websocket.headers.get('origin','')
        allowed_origin=f"{'https' if websocket.url.scheme == 'wss' else 'http'}://{websocket.headers.get('host','')}"
        if origin and origin != allowed_origin:
            await websocket.close(code=1008)
            return

        await websocket.accept()
        try:
            initial=await asyncio.wait_for(websocket.receive_json(),timeout=5)
            key=initial.get('token') if isinstance(initial,dict) else ''
            if not isinstance(key,str) or not (secrets.compare_digest(key,configured_token()) or is_authorized(key)):
                await websocket.close(code=1008)
                return
            monitor=max(0,min(16,int(initial.get('monitor',1))))
            fps=max(1,min(20,int(initial.get('fps',12))))
        except (ValueError,TypeError,asyncio.TimeoutError,WebSocketDisconnect):
            with contextlib.suppress(Exception): await websocket.close(code=1008)
            return

        phone_frame_input=source=='phone' and initial.get('frame_input_v1') is True
        binding=initial.get('monitor_binding')
        if binding is not None:
            if (source!='desktop' or desktop_monitors is None or
                    type(binding) is not dict or set(binding)!={'index','left','top','width','height'} or
                    any(type(v) is not int for v in binding.values()) or binding['index']!=monitor or
                    not 1<=binding['width']<=16384 or not 1<=binding['height']<=16384 or
                    binding['width']*binding['height']>32_000_000):
                await websocket.close(code=1008)
                return

        cursor_enabled=bool(binding is not None and desktop_cursor_frame and desktop_capture_bound is not None)
        phone=load_phone_pairing() if source=='phone' else None
        if source=='phone' and phone is None:
            await websocket.send_json({'type':'error','error':'Phone agent is not paired'})
            await websocket.close(code=1011)
            return

        headers={'Authorization':'Bearer '+phone['token']} if phone else None
        outgoing=asyncio.Lock()
        closed=threading.Event()
        last_action=0.0
        # Bound per-session input IDs; when exhausted, a new authenticated
        # stream is required. Never replay a command after an uncertain ACK.
        seen_inputs=set()
        recent_frames={}
        recent_cursors={}
        desktop_admission=FrameAdmission(_monotonic)
        frame_sequence=0
        text_upload=None
        text_upload_id=None
        text_upload_purpose=None
        text_upload_scope=None
        text_upload_clipboard_pair=None
        phone_route_epoch=0
        phone_frame_stamp=None
        phone_frame_tickets={}
        phone_admission=FrameAdmission(_monotonic)
        next_phone_frame_id=0

        def retire_phone_pixels():
            nonlocal phone_route_epoch,phone_frame_stamp
            phone_route_epoch+=1
            phone_frame_stamp=None
            phone_frame_tickets.clear()

        def require_phone_pixels(epoch,frame_id):
            stamp=(phone_frame_tickets.get(frame_id) if type(frame_id) is int else None) if phone_frame_input else phone_frame_stamp
            if (stamp is None or stamp[0]!=epoch or epoch!=phone_route_epoch or
                    not _frame_current(stamp[1])):
                raise HTTPException(409,'Wait for fresh Android screen pixels before touching the preview')
            return stamp

        async def send_phone_frame(frame,admission):
            nonlocal phone_frame_stamp,next_phone_frame_id
            if not phone_admission.current(admission) or not _frame_current(admission[1]):
                return False
            captured=admission[1]
            epoch=phone_route_epoch
            frame_id=None
            if phone_frame_input:
                next_phone_frame_id+=1
                frame_id=next_phone_frame_id
                # These consecutive messages are serialized with route
                # changes and input acknowledgements by the outgoing lock.
                await websocket.send_json({'type':'stream_frame','frame_id':frame_id})
            await websocket.send_bytes(frame)
            # If a route retired while this write awaited the socket, its
            # old image can never establish a fresh input window again.
            if epoch==phone_route_epoch and phone_admission.current(admission) and _frame_current(captured):
                stamp=(epoch,captured)
                phone_frame_stamp=stamp
                if frame_id is not None:
                    for expired,(_,at) in list(phone_frame_tickets.items()):
                        if not _frame_current(at):phone_frame_tickets.pop(expired,None)
                    if len(phone_frame_tickets)>=64:
                        phone_frame_tickets.pop(next(iter(phone_frame_tickets)))
                    phone_frame_tickets[frame_id]=stamp
            return True

        def verify_session():
            if closed.is_set():
                raise HTTPException(409,'Display session closed before dispatch')
            if not (secrets.compare_digest(key,configured_token()) or is_authorized(key)):
                raise HTTPException(401,'Stream authorization revoked')
            if phone is not None:
                require_current_pairing(phone)

        async def verify_monitor():
            if binding is not None:
                rows=await asyncio.to_thread(restart_admission.call,"stream_monitors",desktop_monitors)
                if binding not in rows.get('items',[]):
                    raise HTTPException(409,'Selected Windows monitor changed; reopen the display')

        async def report(payload):
            async with outgoing:
                await websocket.send_json(payload)

        async def push_frames():
            nonlocal frame_sequence
            interval=1/fps
            if source=='phone':
                # Keep the paired LAN, authenticated continuous relay and
                # legacy snapshot RPC separate. Prefer actual LAN video when
                # it returns; no display transition repeats an input action.
                video_live=False
                transport_epoch=0
                transport=""
                lan="private_lan_mjpeg"
                relay="native_wss_mjpeg"
                lan_admitted_or_unreachable=asyncio.Event()

                async def wait_for_route_admission():
                    # Give LAN a short lead to report explicit authorization
                    # denial. A path that never answers must not block cellular
                    # or the separately authenticated snapshot route.
                    try:
                        await asyncio.wait_for(lan_admitted_or_unreachable.wait(),PHONE_FIRST_ROUTE_GRACE)
                    except asyncio.TimeoutError:
                        pass

                async def set_transport(name,continuous):
                    nonlocal transport,transport_epoch,video_live
                    if transport!=name or video_live!=continuous:
                        retire_phone_pixels()
                        transport=name
                        transport_epoch+=1
                        video_live=continuous
                        await websocket.send_json({'type':'stream_transport',
                                                   'transport':name,'continuous':continuous})

                async def video_once(name,url):
                    nonlocal video_live,transport_epoch
                    verify_session()
                    if name==relay and transport==lan and video_live:return
                    try:
                        async with httpx.AsyncClient(timeout=httpx.Timeout(6.0,connect=2.5),
                                                      trust_env=False,follow_redirects=False) as stream_client:
                            async with stream_client.stream('GET',url,headers=headers) as response:
                                if response.status_code in (401,403):
                                    raise HTTPException(response.status_code,'Phone stream denied')
                                if response.status_code in PHONE_VIDEO_TRANSIENT or (name==relay and response.status_code==409):
                                    if name==lan:lan_admitted_or_unreachable.set()
                                    return
                                response.raise_for_status()
                                if name==lan:lan_admitted_or_unreachable.set()
                                if not response.headers.get('content-type','').lower().startswith('multipart/x-mixed-replace'):
                                    raise ValueError('Invalid native stream media type')
                                buf=TimedMJPEGBuffer(_take_mjpeg_frame)
                                chunks=response.aiter_bytes()
                                deadline=time.perf_counter()+PHONE_VIDEO_IDLE_SECONDS
                                last_push=0.0
                                while not closed.is_set():
                                    remaining=deadline-time.perf_counter()
                                    if remaining<=0:return
                                    try:
                                        read_admission=phone_admission.capture()
                                        chunk=await asyncio.wait_for(anext(chunks),remaining)
                                    except (StopAsyncIteration,asyncio.TimeoutError):
                                        return
                                    if closed.is_set() or name==relay and transport==lan and video_live:return
                                    verify_session()
                                    for offset in range(0,len(chunk),65536):
                                        buf.append(chunk[offset:offset+65536],read_admission)
                                        if len(buf)>4_100_000:raise ValueError('Native stream buffer exceeded')
                                        while True:
                                            item=buf.take()
                                            if item is None:break
                                            frame,admission=item
                                            now=time.perf_counter()
                                            deadline=now+PHONE_VIDEO_IDLE_SECONDS
                                            if now-last_push>=interval*0.95 and phone_admission.current(admission):
                                                async with outgoing:
                                                    verify_session()
                                                    if name==relay and transport==lan and video_live:return
                                                    if not phone_admission.current(admission) or not _frame_current(admission[1]):continue
                                                    await set_transport(name,True)
                                                    if await send_phone_frame(frame,admission):last_push=now
                    except (httpx.TransportError,ValueError):
                        # A broken display transport does not terminate other
                        # independently authorized routes. Explicit denial is
                        # HTTPException and intentionally not caught here.
                        if name==lan:lan_admitted_or_unreachable.set()
                    finally:
                        if video_live and transport==name:
                            retire_phone_pixels()
                            video_live=False
                            transport_epoch+=1

                async def snapshots():
                    await wait_for_route_admission()
                    snapshot_interval=max(.5,interval)
                    transient_failures=0
                    while not closed.is_set():
                        started=time.perf_counter()
                        verify_session()
                        if not video_live:
                            async with outgoing:
                                if video_live:continue
                                verify_session()
                                epoch=transport_epoch
                                admission=phone_admission.capture()
                            try:
                                response=await asyncio.to_thread(restart_admission.call,'stream_phone_capture',phone_request,'/screen',timeout=5,
                                                                  expected_pairing=phone)
                            except HTTPException as error:
                                # Authorization denial stays terminal. A read
                                # from a retired transport cannot end a newer
                                # currently authenticated live stream.
                                if error.status_code in (401,403):raise
                                if epoch==transport_epoch:
                                    # A display relay can be completing its
                                    # handshake while the older snapshot RPC
                                    # is unavailable. Leave live recovery a
                                    # bounded chance, without replaying input.
                                    transient_failures=min(4,transient_failures+1)
                                    if error.status_code not in PHONE_SNAPSHOT_TRANSIENT:raise
                                    await asyncio.sleep(PHONE_SNAPSHOT_RETRY_UNIT_SECONDS*transient_failures)
                                    continue
                            else:
                                transient_failures=0
                                async with outgoing:
                                    verify_session()
                                    if (epoch==transport_epoch and not video_live and
                                            phone_admission.current(admission) and _frame_current(admission[1])):
                                        frame=response.content
                                        if (response.headers.get('content-type','').split(';',1)[0]!='image/jpeg' or
                                            not 4<=len(frame)<=4_000_000 or
                                            not frame.startswith(b'\xff\xd8') or not frame.endswith(b'\xff\xd9')):
                                            raise ValueError('Invalid authenticated phone screen pixels')
                                        await set_transport('authenticated_snapshot_rpc',False)
                                        await send_phone_frame(frame,admission)
                        else:
                            transient_failures=0
                        await asyncio.sleep(max(.005,snapshot_interval-(time.perf_counter()-started)))

                async def recover_lan(url):
                    while not closed.is_set():
                        await video_once(lan,url)
                        await asyncio.sleep(PHONE_LAN_RETRY_SECONDS)

                async def recover_relay():
                    await wait_for_route_admission()
                    while not closed.is_set():
                        await video_once(relay,PHONE_DISPLAY_FEED)
                        await asyncio.sleep(PHONE_RELAY_RETRY_SECONDS)

                lan_url=phone['base_url']+'/stream'
                routes={asyncio.create_task(snapshots()),asyncio.create_task(recover_lan(lan_url)),
                        asyncio.create_task(recover_relay())}
                try:
                    done,_=await asyncio.wait(routes,return_when=asyncio.FIRST_COMPLETED)
                    for route in done:await route
                finally:
                    for route in routes:route.cancel()
                    await asyncio.gather(*routes,return_exceptions=True)
                return
            if binding is not None:
                verify_session();await verify_monitor()
                await report({'type':'stream_binding','monitor':binding,'post_input_frame_v1':True,
                              **({'cursor_frame_v1':True} if cursor_enabled else {}),
                              **({'text_stream_v1':True} if desktop_text_upload is not None else {}),
                              **({'clipboard_write_v1':True} if desktop_text_upload is not None and desktop_clipboard_upload is not None else {})})
            while not closed.is_set():
                verify_session()
                start=time.perf_counter()
                if binding is not None and desktop_capture_bound is not None:
                    admission=desktop_admission.capture_display()
                    captured=admission[1]
                    frame=await asyncio.to_thread(restart_admission.call,"stream_desktop_capture",desktop_capture_bound,monitor,dict(binding))
                else:
                    await verify_monitor()
                    admission=desktop_admission.capture_display()
                    captured=admission[1]
                    frame=await asyncio.to_thread(restart_admission.call,"stream_desktop_capture",desktop_capture,monitor)
                # Revalidate separately after encoding: matching capture
                # bounds alone cannot establish that the monitor remains bound.
                await verify_monitor()
                verify_session()
                if not frame or len(frame)>4_000_000:
                    raise ValueError('Invalid frame payload')
                cursor=None
                if cursor_enabled:
                    from .windows_cursor_frame import position
                    cursor=position(frame,binding['width'],binding['height'])
                async with outgoing:
                    if binding is None:
                        await websocket.send_bytes(frame)
                    else:
                        # Freshness starts at capture admission, not after
                        # encoding, monitor revalidation, or socket queuing.
                        for key_ in list(recent_frames):
                            if not _frame_current(recent_frames[key_]):
                                recent_frames.pop(key_);recent_cursors.pop(key_,None)
                        if desktop_admission.display_current(admission) and _frame_current(captured):
                            frame_sequence+=1
                            # Pixels acquired during a long mutation keep the
                            # view alive but cannot authorize another input.
                            if desktop_admission.current(admission):
                                recent_frames[frame_sequence]=captured
                                if cursor_enabled:recent_cursors[frame_sequence]=cursor
                            await websocket.send_bytes(struct.pack('>Q',frame_sequence)+frame)
                await asyncio.sleep(max(.005,interval-(time.perf_counter()-start)))

        async def pull_actions():
            nonlocal last_action,phone_frame_stamp,text_upload,text_upload_id,text_upload_purpose,text_upload_scope,text_upload_clipboard_pair
            while not closed.is_set():
                request=await websocket.receive_json()
                if not isinstance(request,dict) or request.get('type')!='input':
                    await report({'type':'error','error':'Expected input message'})
                    continue
                ident=request.get('id')
                if not isinstance(ident,str) or not 1<=len(ident)<=64:
                    await report({'type':'error','error':'Invalid input request ID'})
                    continue
                payload=request.get('payload')
                action=payload.get('action') if isinstance(payload,dict) else None
                if source=='desktop' and action in ('text_stage','text_part'):
                    try:
                        verify_session()
                        if desktop_text_upload is None or binding is None or payload.get('monitor')!=monitor:
                            raise ValueError('Bound text streaming unavailable')
                        if action=='text_stage':
                            purpose=payload.get('purpose','type')
                            if purpose not in ('type','clipboard') or purpose=='clipboard' and desktop_clipboard_upload is None:
                                raise ValueError('Selected text purpose unavailable')
                            scope=None;clipboard_pair=None
                            if purpose=='clipboard':
                                from .windows_clipboard_write import scope_pin
                                clipboard_pair=load_phone_pairing()
                                scope=payload.get('scope_pin')
                                if not clipboard_pair or not isinstance(scope,str) or not secrets.compare_digest(
                                        scope,scope_pin(ident,clipboard_pair['token'],key)):
                                    raise HTTPException(409,'Original reviewed clipboard pairing unavailable')
                            if ident in seen_inputs or text_upload is not None:
                                raise ValueError('Text upload already active')
                            frame=request.get('frame_id')
                            if type(frame) is not int or frame not in recent_frames or not _frame_current(recent_frames[frame]):
                                raise HTTPException(409,'Fresh displayed frame required to stage text')
                            await verify_monitor()
                            from .desktop_text_stream import DesktopTextUpload
                            from .windows_text_input import capture_focus
                            if type(payload.get('bytes')) is not int or not isinstance(payload.get('sha256'),str):
                                raise ValueError('Declared text extent and digest required')
                            text_upload=DesktopTextUpload(await asyncio.to_thread(restart_admission.call,"stream_desktop_focus",capture_focus),expected_bytes=payload.get('bytes'),expected_sha=payload.get('sha256'))
                            text_upload_id=ident;text_upload_purpose=purpose
                            text_upload_scope=scope;text_upload_clipboard_pair=clipboard_pair
                        else:
                            if (text_upload is None or text_upload_id!=ident or payload.get('purpose','type')!=text_upload_purpose or
                                    text_upload_purpose=='clipboard' and payload.get('scope_pin')!=text_upload_scope):
                                raise ValueError('No matching text upload')
                            if text_upload_clipboard_pair is not None:require_current_pairing(text_upload_clipboard_pair)
                            data=payload.get('data')
                            if not isinstance(data,str) or len(data)>90000 or type(payload.get('sequence')) is not int:
                                raise ValueError('Invalid text chunk transport extent')
                            text_upload.add(base64.b64decode(data,validate=True),payload.get('sequence'))
                        continue
                    except Exception as exc:
                        await report({'type':'input_ack','id':ident,'ok':False,'error':str(exc)[:160]})
                        return
                if source=='desktop' and text_upload is not None and (action!='text_apply' or ident!=text_upload_id or
                        payload.get('purpose','type')!=text_upload_purpose or
                        text_upload_purpose=='clipboard' and payload.get('scope_pin')!=text_upload_scope):
                    await report({'type':'input_ack','id':ident,'ok':False,'error':'A text upload is staged; no other input was dispatched'})
                    return
                if ident in seen_inputs:
                    await report({'type':'input_ack','id':ident,'ok':False,'error':'Duplicate input ID; not dispatched'})
                    continue
                if len(seen_inputs)>=16384:
                    raise ValueError('Input ID ledger full; reconnect explicitly')
                seen_inputs.add(ident)
                started=time.perf_counter()
                now=time.monotonic()
                if now-last_action<0.025:
                    await report({'type':'input_ack','id':ident,'ok':False,'error':'Input rate limited'})
                    continue
                last_action=now
                phone_dispatched=False
                admitted_input=None
                admitted_desktop=None
                try:
                    verify_session()
                    payload=request.get('payload')
                    if not isinstance(payload,dict):
                        raise ValueError('Input payload must be an object')
                    if source=='desktop':
                        if binding is not None:
                            frame_id=request.get('frame_id')
                            async with outgoing:
                                if (type(frame_id) is not int or frame_id not in recent_frames or
                                        not _frame_current(recent_frames[frame_id]) or
                                        payload.get('monitor')!=monitor or payload.get('action') in ('mouse_down','mouse_up')):
                                    raise HTTPException(409,'Fresh displayed frame and selected monitor required')
                                if 'expected_cursor' in payload:
                                    expected=payload['expected_cursor'];observed=recent_cursors.get(frame_id)
                                    if (not cursor_enabled or observed is None or type(expected) is not dict or
                                        set(expected)!={'x','y'} or any(type(v) is not int for v in expected.values()) or
                                        (expected['x'],expected['y'])!=observed or payload.get('action') not in ('move','click') or
                                        payload.get('action')=='click' and (payload.get('x'),payload.get('y'))!=observed):
                                        raise HTTPException(409,'Exact observed Windows pointer required')
                                captured=recent_frames[frame_id]
                                # Retire every pre-mutation frame before any OS
                                # dispatch. In-flight captures belong to an old
                                # generation even if encoding finishes later.
                                admitted_desktop=desktop_admission.begin_input()
                                recent_frames.clear();recent_cursors.clear()
                            await verify_monitor()
                            payload=dict(payload,expected_monitor=binding)
                            def preflight():
                                verify_session()
                                if not desktop_admission.input_current(admitted_desktop) or not _frame_current(captured):
                                    raise HTTPException(409,'Displayed frame expired before input dispatch')
                            applying_upload=None
                            applying_purpose=None
                            applying_clipboard_pair=None
                            if payload.get('action')=='text_apply':
                                if text_upload is None or text_upload_id!=ident or desktop_text_upload is None:
                                    raise HTTPException(409,'No original staged text')
                                applying_upload=text_upload
                                applying_purpose=text_upload_purpose
                                applying_clipboard_pair=text_upload_clipboard_pair
                                text_upload=None;text_upload_id=None;text_upload_purpose=None
                                text_upload_scope=None;text_upload_clipboard_pair=None
                            def continue_text():
                                verify_session()
                                if applying_clipboard_pair is not None:require_current_pairing(applying_clipboard_pair)
                            def dispatch_bound():
                                if applying_upload is not None:
                                    try:
                                        with restart_admission.activity("stream_desktop_input"):
                                            applying_upload.finish()
                                            apply=desktop_clipboard_upload if applying_purpose=='clipboard' else desktop_text_upload
                                            return apply(applying_upload,preflight,continue_text)
                                    finally:applying_upload.close()
                                with restart_admission.activity("stream_desktop_input"):
                                    if desktop_input_bound is not None:
                                        return desktop_input_bound(payload,preflight,verify_session)
                                    preflight()
                                    return desktop_input(payload)
                            task=asyncio.create_task(asyncio.to_thread(dispatch_bound))
                            # Shutdown may cancel the waiter repeatedly. The
                            # worker owns its staged file and its exception is
                            # retrieved even if no live peer remains to ACK.
                            task.add_done_callback(lambda finished:None if finished.cancelled() else finished.exception())
                            peer=None
                            async def watch_input_peer():
                                # One unacknowledged input at a time. Every
                                # bound sequence, including drag and chords,
                                # must observe disconnect independent of frame capture.
                                await websocket.receive()
                                closed.set()
                            try:
                                peer=asyncio.create_task(watch_input_peer())
                                await asyncio.wait({task,peer},return_when=asyncio.FIRST_COMPLETED)
                                # Propagate transport failure and withdraw
                                # authority before waiting for OS dispatch.
                                if peer.done():
                                    closed.set()
                                    await peer
                                result=await asyncio.shield(task)
                            except BaseException:
                                closed.set()
                                # Withdraw further physical steps; wait for
                                # the exact sequence's held-control/file cleanup.
                                with contextlib.suppress(Exception,asyncio.CancelledError):await asyncio.shield(task)
                                raise
                            finally:
                                if peer is not None:
                                    peer.cancel()
                                    with contextlib.suppress(Exception,asyncio.CancelledError):await peer
                        else:
                            result=await asyncio.to_thread(restart_admission.call,"stream_desktop_input",desktop_input,payload)
                    else:
                        from .phone_bridge import PhoneInput
                        action=PhoneInput(**payload)
                        frame_id=request.get('frame_id')
                        # Serialize admission with frame publication. The selected
                        # stamp is checked again on the worker, but no other input
                        # may use any frame from before this mutation.
                        async with outgoing:
                            verify_session()
                            epoch=phone_route_epoch
                            stamp=(require_phone_pixels(epoch,frame_id)
                                   if action.action in PHONE_COORDINATE_ACTIONS else None)
                            admitted_input=phone_admission.begin_input()
                            phone_frame_stamp=None
                            phone_frame_tickets.clear()
                        def dispatch_phone_input():
                            nonlocal phone_dispatched
                            verify_session()
                            if (not phone_admission.input_current(admitted_input) or epoch!=phone_route_epoch or
                                    (stamp is not None and not _frame_current(stamp[1]))):
                                raise HTTPException(409,'Input authority changed before dispatch')
                            phone_dispatched=True
                            return phone_request('/input','POST',action.model_dump(exclude_none=True),9,
                                                 expected_pairing=phone)
                        result=(await asyncio.to_thread(restart_admission.call,"stream_phone_input",dispatch_phone_input)).json()
                    verify_session()
                    if not isinstance(result,dict) or result.get('ok') is not True:
                        raise ValueError('Device did not confirm the requested input')
                    receipt={k:result[k] for k in ('text_bytes','text_sha256','requested_characters') if k in result} if source=='desktop' and action=='text_apply' else {}
                    if source=='desktop' and action=='text_apply' and payload.get('purpose','type')=='clipboard':
                        continue_text()
                        if result.get('clipboard_write_admitted') is not True or result.get('clipboard_readback_verified') is not False:
                            raise ValueError('Exact clipboard admission not confirmed')
                        receipt.update(clipboard_write_admitted=True,clipboard_readback_verified=False,
                                       clipboard_utf16_units=result.get('clipboard_utf16_units'))
                    ack={'type':'input_ack','id':ident,'ok':True,
                         'device_ms':round((time.perf_counter()-started)*1000,1),**receipt}
                    if admitted_desktop is not None:
                        # Commit the causal frame floor in the same outgoing
                        # sequence as displayed frames. A later valid frame
                        # must have begun acquisition after OS acknowledgement.
                        async with outgoing:
                            verify_session()
                            if not desktop_admission.end_input(admitted_desktop):
                                raise ValueError('Original desktop input admission changed')
                            recent_frames.clear();recent_cursors.clear()
                            ack['after_frame_id']=frame_sequence
                            await websocket.send_json(ack)
                    else:await report(ack)
                except Exception as exc:
                    await report({'type':'input_ack','id':ident,'ok':False,
                                  'error':type(exc).__name__+': '+str(exc)[:160]})
                    if binding is not None or phone_dispatched:
                        # An uncertain dispatch cannot be followed by queued
                        # gestures intended for the screen before that action.
                        # Require a fresh stream; never send those inputs again.
                        closed.set()
                        return
                finally:
                    if admitted_input is not None:
                        # Reads begun during dispatch or before its ACK are
                        # never allowed to mint a new input ticket.
                        phone_admission.end_input(admitted_input)

        first=None
        second=None
        try:
            first=asyncio.create_task(push_frames())
            second=asyncio.create_task(pull_actions())
            done,pending=await asyncio.wait({first,second},return_when=asyncio.FIRST_COMPLETED)
            closed.set()
            for task in done:
                try: await task
                except (WebSocketDisconnect,asyncio.CancelledError): pass
                except Exception as exc:
                    with contextlib.suppress(Exception):
                        await report({'type':'error','error':type(exc).__name__+': '+str(exc)[:140]})
        finally:
            closed.set()
            for task in (first,second):
                if task and not task.done():task.cancel()
            for task in (first,second):
                if task:
                    with contextlib.suppress(Exception,asyncio.CancelledError):await task
            if text_upload is not None:text_upload.close()
            with contextlib.suppress(Exception):await websocket.close()
