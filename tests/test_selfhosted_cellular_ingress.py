import asyncio
import base64
import json
import pathlib
import ssl
import tempfile
import unittest
from unittest.mock import AsyncMock, Mock, patch

from asterion_remote import cellular_ingress as ingress
HOST = "2001:4860:abcd::1"
TOKEN = "a" * 64
NONCE = base64.b64encode(b"0123456789abcdef").decode("ascii")


def request(path="/phone/live", token=TOKEN, authority=None, extra=""):
    return (
        "GET " + path + " HTTP/1.1\r\n"
        "Host: " + (authority or "[" + HOST + "]:8996") + "\r\n"
        "Upgrade: websocket\r\n"
        "Connection: Upgrade\r\n"
        "Sec-WebSocket-Key: " + NONCE + "\r\n"
        "Sec-WebSocket-Version: 13\r\n"
        "Authorization: Bearer " + token + "\r\n" + extra + "\r\n"
    ).encode("ascii")


class Validation(unittest.TestCase):
    def test_exact_native_upgrade(self):
        actual = ingress.allowed_upgrade(request(), TOKEN, HOST)
        self.assertIn(b"GET /phone/live HTTP/1.1\r\n", actual)
        self.assertIn(b"Host: 127.0.0.1:8995\r\n", actual)
        self.assertIn(b"Authorization: Bearer " + TOKEN.encode(), actual)

    def test_exact_phone_display_upgrade_not_public_feed(self):
        actual=ingress.allowed_upgrade(request("/phone/display"),TOKEN,HOST)
        self.assertIn(b"GET /phone/display HTTP/1.1\r\n",actual)
        for path in ("/phone/display/feed","/phone/display/","/phone/display?mode=push"):
            with self.subTest(path=path),self.assertRaises(ValueError):
                ingress.allowed_upgrade(request(path),TOKEN,HOST)

    def test_no_public_rpc_or_general_proxy(self):
        for path in ["/phone/rpc", "/healthz", "/docs", "/phone/live?foo=bar", "/phone/live/"]:
            with self.subTest(path=path), self.assertRaises(ValueError):
                ingress.allowed_upgrade(request(path=path), TOKEN, HOST)

    def test_wrong_token_fails(self):
        with self.assertRaises(PermissionError):
            ingress.allowed_upgrade(request(token="b" * 64), TOKEN, HOST)

    def test_bad_authority(self):
        for host in ["[2001:4860:abcd::2]:8996", "[::1]:8996", "localhost:8996", "[2001:4860:abcd::1]:443"]:
            with self.subTest(host=host), self.assertRaises(ValueError):
                ingress.allowed_upgrade(request(authority=host), TOKEN, HOST)

    def test_owner_hostname_is_bound_to_exact_upgrade_authority(self):
        hostname = "control.owner.example"
        self.assertIn(b"Host: 127.0.0.1:8995",
                      ingress.allowed_upgrade(request(authority=hostname + ":8996"), TOKEN, hostname))
        with self.assertRaises(ValueError):
            ingress.allowed_upgrade(request(authority=hostname + ".invalid:8996"), TOKEN, hostname)

    def test_reject_smuggling_and_duplicate_headers(self):
        for extra in ["Content-Length: 4\r\n", "Transfer-Encoding: chunked\r\n",
                      "Authorization: Bearer " + TOKEN + "\r\n",
                      "X-Forwarded-For: 127.0.0.1\r\n", " Host: another\r\n"]:
            with self.subTest(extra=extra), self.assertRaises(ValueError):
                ingress.allowed_upgrade(request(extra=extra), TOKEN, HOST)

    def test_only_global_v6(self):
        for value in ["::1", "::", "fe80::1", "fd00::1", "127.0.0.1", "2001:db8::1", "ff01::1", "2001:4860::1%12"]:
            with self.subTest(value=value), self.assertRaises(ValueError):
                ingress.global_v6(value)


class EndpointRecovery(unittest.IsolatedAsyncioTestCase):
    async def test_owner_dns_change_rebinds_original_listener(self):
        state = {}
        first = Mock(wait_closed=AsyncMock(), is_serving=Mock(return_value=True))
        second = Mock(wait_closed=AsyncMock(), is_serving=Mock(return_value=True))
        resolve = AsyncMock(side_effect=[("2001:4860:abcd::1",), ("2001:4860:abcd::2",),
                                        asyncio.CancelledError()])
        bind = AsyncMock(side_effect=[first, second])
        with tempfile.TemporaryDirectory() as work:
            identity = pathlib.Path(work) / "identity"
            asset = pathlib.Path(work) / "control-cellular-endpoint.json"
            # Exercise the actual persisted identity and pin loader. The old
            # test supplied only endpoint.json; the newer fail-closed loader
            # correctly waited forever for the absent certificate/key.
            with patch.object(ingress, "IDENTITY", identity), patch.object(ingress, "pairing_token", lambda: TOKEN):
                ingress.provision("control.owner.example", asset, hostname=True)
                observed=[]
                async def tick(seconds):
                    self.assertEqual(seconds,10)
                    observed.append(dict(state))
                    if len(observed)>2:
                        self.fail("Supervisor did not reach the bounded DNS fixture")
                with (patch.object(ingress, "resolve_addresses", resolve),
                      patch.object(ingress, "_address_assigned", return_value=True),
                      patch.object(ingress, "_probe_listener", new=AsyncMock(return_value=True)),
                      patch.object(ingress.asyncio, "start_server", bind),
                      patch.object(ingress.asyncio, "sleep", tick)):
                    with self.assertRaises(asyncio.CancelledError):
                        await asyncio.wait_for(ingress.maintain_listener(state),timeout=10)
        self.assertEqual(observed,[{"state":"listening","listener_active":True}]*2)
        self.assertEqual(state,{"state":"stopped","listener_active":False})
        self.assertEqual([x.kwargs["host"] for x in bind.await_args_list],
                         ["2001:4860:abcd::1", "2001:4860:abcd::2"])
        first.close.assert_called_once()
        second.close.assert_called_once()


class Tunnel(unittest.IsolatedAsyncioTestCase):
    async def asyncSetUp(self):
        self.upstream_calls = []
        self.token = TOKEN
        async def original_relay(reader, writer):
            try:
                raw = await reader.readuntil(b"\r\n\r\n")
                self.upstream_calls.append(raw)
                writer.write(b"HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\nConnection: Upgrade\r\n\r\n")
                await writer.drain()
                data = await reader.readexactly(4)
                writer.write(data[::-1])
                await writer.drain()
            except (OSError, asyncio.IncompleteReadError):
                pass
            finally:
                await ingress.close(writer)

        self.relay = await asyncio.start_server(original_relay, "127.0.0.1", 0)
        port = self.relay.sockets[0].getsockname()[1]
        handler = ingress.make_handler(HOST, token_reader=lambda: self.token, upstream=("127.0.0.1", port))
        self.proxy = await asyncio.start_server(handler, "127.0.0.1", 0, limit=ingress.LIMIT)
        self.port = self.proxy.sockets[0].getsockname()[1]

    async def asyncTearDown(self):
        self.proxy.close()
        self.relay.close()
        await self.proxy.wait_closed()
        await self.relay.wait_closed()

    async def connect(self, raw):
        reader, writer = await asyncio.open_connection("127.0.0.1", self.port)
        writer.write(raw)
        await writer.drain()
        return reader, writer

    async def test_native_data_roundtrip(self):
        reader, writer = await self.connect(request())
        try:
            self.assertTrue((await asyncio.wait_for(reader.readuntil(b"\r\n\r\n"), 5)).startswith(b"HTTP/1.1 101 "))
            writer.write(b"abcd")
            await writer.drain()
            self.assertEqual(await asyncio.wait_for(reader.readexactly(4), 5), b"dcba")
            self.assertEqual(len(self.upstream_calls), 1)
        finally:
            await ingress.close(writer)

    async def test_paired_phone_display_passes_private_upgrade_but_never_public_feed(self):
        forbidden, rejected=await self.connect(request(path="/phone/display/feed"))
        try:
            self.assertEqual(await asyncio.wait_for(forbidden.read(),5),b"")
            self.assertEqual(self.upstream_calls,[])
        finally:
            await ingress.close(rejected)
        reader,writer=await self.connect(request(path="/phone/display"))
        try:
            self.assertTrue((await asyncio.wait_for(reader.readuntil(b"\r\n\r\n"),5)).startswith(b"HTTP/1.1 101 "))
            self.assertIn(b"GET /phone/display HTTP/1.1\r\n",self.upstream_calls[0])
            writer.write(b"abcd")
            await writer.drain()
            self.assertEqual(await asyncio.wait_for(reader.readexactly(4),5),b"dcba")
        finally:
            await ingress.close(writer)

    async def test_pinned_tls_carries_the_unchanged_native_stream(self):
        hostname = "control.owner.example"
        with tempfile.TemporaryDirectory() as work:
            identity = pathlib.Path(work) / "identity"
            asset = pathlib.Path(work) / "control-cellular-endpoint.json"
            with patch.object(ingress, "IDENTITY", identity), patch.object(ingress, "pairing_token", lambda: TOKEN):
                ingress.provision(hostname, asset, hostname=True)
                provisioned = asset.read_bytes()
                ingress.provision(hostname, asset, hostname=True)
                self.assertEqual(asset.read_bytes(), provisioned)
                with self.assertRaises(RuntimeError):
                    ingress.provision("other.owner.example", asset, hostname=True)
            trusted = ssl.create_default_context(cafile=str(identity / "server.pem"))
            handler = ingress.make_handler(hostname, token_reader=lambda: self.token,
                                           upstream=("127.0.0.1", self.relay.sockets[0].getsockname()[1]))
            server = await asyncio.start_server(handler, "::1", 0, ssl=ingress.tls_context(identity))
            try:
                port = server.sockets[0].getsockname()[1]
                with self.assertRaises(ssl.SSLCertVerificationError):
                    await asyncio.open_connection("::1", port, ssl=trusted, server_hostname="wrong.owner.example")
                with self.assertRaises(ssl.SSLCertVerificationError):
                    await asyncio.open_connection("::1", port, ssl=ssl.SSLContext(ssl.PROTOCOL_TLS_CLIENT),
                                                  server_hostname=hostname)
                reader, writer = await asyncio.open_connection("::1", port, ssl=trusted, server_hostname=hostname)
                try:
                    writer.write(request(authority=hostname + ":8996"))
                    await writer.drain()
                    self.assertTrue((await asyncio.wait_for(reader.readuntil(b"\r\n\r\n"), 5))
                                    .startswith(b"HTTP/1.1 101 "))
                    writer.write(b"abcd")
                    await writer.drain()
                    self.assertEqual(await asyncio.wait_for(reader.readexactly(4), 5), b"dcba")
                    self.assertEqual(len(self.upstream_calls), 1)
                finally:
                    await ingress.close(writer)
            finally:
                server.close()
                await server.wait_closed()

    async def test_revoked_pairing_does_not_reach_relay(self):
        self.token = "b" * 64
        reader, writer = await self.connect(request())
        try:
            self.assertEqual(await asyncio.wait_for(reader.read(), 5), b"")
            self.assertEqual(self.upstream_calls, [])
        finally:
            await ingress.close(writer)

    async def test_public_rpc_does_not_reach_relay(self):
        reader, writer = await self.connect(request(path="/phone/rpc"))
        try:
            self.assertEqual(await asyncio.wait_for(reader.read(), 5), b"")
            self.assertEqual(self.upstream_calls, [])
        finally:
            await ingress.close(writer)


if __name__ == "__main__":
    unittest.main(verbosity=2)
