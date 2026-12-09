"""Native phone-only authenticated WSS relay.

The owner-provisioned cellular TLS listener forwards the authenticated
/phone/live upgrade to this relay. Windows RPC remains loopback-only.
"""
from __future__ import annotations

import asyncio
from contextlib import asynccontextmanager, suppress

from fastapi import FastAPI

from .cellular_ingress import maintain_listener
from .native_phone_live import router as phone_router, connected
from .native_desktop_relay import router as desktop_router
from .native_phone_display import router as display_router


@asynccontextmanager
async def lifespan(app):
    app.state.cellular = {"state": "starting"}
    listener = asyncio.create_task(maintain_listener(app.state.cellular))
    try:
        yield
    finally:
        listener.cancel()
        with suppress(asyncio.CancelledError):
            await listener


app=FastAPI(title="Asterion native phone WSS relay",
            docs_url=None, redoc_url=None, openapi_url=None, lifespan=lifespan)
app.include_router(phone_router)
app.include_router(desktop_router)
app.include_router(display_router)

# Authenticated Windows-local control of the existing phone-outbound WSS.
# Not an MCP gateway; the listener still binds only to 127.0.0.1:8995.
from .native_phone_rpc import router as local_rpc_router
app.include_router(local_rpc_router)

@app.get("/healthz")
def health():
    return {"service":"asterion-native-phone-wss","ok":True,
            "phone_connected":connected(),
            "cellular":getattr(app.state, "cellular", {"state":"unprovisioned"})}
