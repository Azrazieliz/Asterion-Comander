import asyncio
import base64
import importlib.util
import pathlib
import unittest

SOURCE = pathlib.Path(__file__).resolve().parents[1] / "scripts" / "selfhosted_cellular_ingress.py"
spec = importlib.util.spec_from_file_location("cellular_ingress", SOURCE)
ingress = importlib.util.module_from_spec(spec)
spec.loader.exec_module(ingress)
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


class Tunnel(unittest.IsolatedAsyncioTestCase):
    async def asyncSetUp(self):
        self.upstream_calls = []
        self.pending = set()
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
