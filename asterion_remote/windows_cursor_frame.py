"""Actual Windows cursor observation embedded in an original monitor JPEG.

A JPEG APP15 marker keeps the existing bound binary frame and old relay/client
compatibility. The marker has no independent authority. Actual cursor data is
present only when the visible cursor and shape are stable across acquisition.
"""
from __future__ import annotations

import ctypes
from functools import lru_cache
from ctypes import wintypes
import os
import struct

MAGIC=b"ASTCUR1"
PAYLOAD=len(MAGIC)+9
MARKER_BYTES=PAYLOAD+4


class _CURSORINFO(ctypes.Structure):
    _fields_=[("cbSize",wintypes.DWORD),("flags",wintypes.DWORD),("hCursor",wintypes.HANDLE),
              ("ptScreenPos",wintypes.POINT)]


@lru_cache(maxsize=1)
def _query():
    user32=ctypes.WinDLL("user32",use_last_error=True)
    query=user32.GetCursorInfo
    query.argtypes=[ctypes.POINTER(_CURSORINFO)];query.restype=wintypes.BOOL
    return user32,query


def sample():
    """Actual visible cursor in physical desktop coordinates; the cursor
    handle stays local and is only compared between sampling instants."""
    if os.name!="nt":return None
    try:
        _,query=_query()
        info=_CURSORINFO();info.cbSize=ctypes.sizeof(info)
        if not query(ctypes.byref(info)) or not info.flags&1 or info.flags&2 or not info.hCursor:return None
        return info.ptScreenPos.x,info.ptScreenPos.y,int(info.hCursor)
    except (OSError,AttributeError,TypeError,ValueError):return None


def observe(bounds,displays=None):
    observed=sample()
    if observed is None:return None
    px,py,shape=observed
    x,y=px-bounds["left"],py-bounds["top"]
    if not (0<=x<bounds["width"] and 0<=y<bounds["height"]):return None
    if displays is not None and not any(m["left"]<=px<m["left"]+m["width"] and
        m["top"]<=py<m["top"]+m["height"] for m in displays):return None
    return x,y,shape


def stable(before,after):
    return before[:2] if before is not None and before==after else None


def _marker_offset(jpeg):
    if not isinstance(jpeg,bytes) or len(jpeg)<4 or jpeg[:2]!=b"\xff\xd8" or jpeg[-2:]!=b"\xff\xd9":
        raise ValueError("Original JPEG required")
    # Keep Pillow's existing JFIF APP0 immediately after SOI. Old native
    # clients and relays still see the unchanged valid JPEG envelope.
    if jpeg[2:4]==b"\xff\xe0":
        if len(jpeg)<6:raise ValueError("Invalid JFIF marker")
        extent=struct.unpack_from(">H",jpeg,4)[0]
        if extent<2 or 4+extent>len(jpeg)-2:raise ValueError("Invalid JFIF marker extent")
        return 4+extent
    return 2


def attach(jpeg,position):
    at=_marker_offset(jpeg)
    if position is None:payload=MAGIC+struct.pack(">Bii",0,0,0)
    else:
        x,y=position
        if type(x) is not int or type(y) is not int or not (0<=x<16384 and 0<=y<16384):
            raise ValueError("Invalid observed cursor coordinate")
        payload=MAGIC+struct.pack(">Bii",1,x,y)
    return jpeg[:at]+b"\xff\xef"+struct.pack(">H",len(payload)+2)+payload+jpeg[at:]


def position(jpeg,width,height):
    """Validate the negotiated marker; absent position is not (0,0)."""
    at=_marker_offset(jpeg)
    if (len(jpeg)<at+MARKER_BYTES+2 or jpeg[at:at+2]!=b"\xff\xef" or
        struct.unpack_from(">H",jpeg,at+2)[0]!=PAYLOAD+2 or jpeg[at+4:at+4+len(MAGIC)]!=MAGIC):
        raise ValueError("Bound cursor marker unavailable")
    flag,x,y=struct.unpack_from(">Bii",jpeg,at+4+len(MAGIC))
    if flag==0 and x==0 and y==0:return None
    if flag==1 and 0<=x<width and 0<=y<height:return x,y
    raise ValueError("Invalid bound cursor observation")
