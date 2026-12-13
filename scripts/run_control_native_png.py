#!/usr/bin/env python3
"""Qualify actual native PNG interoperability against independent Pillow decoding.

Uses inert authored PNG fixtures and unchanged tiny-skia 0.11.4 files. It never
captures a screen, opens an owner document, provisions a device or fits a model.
Supply either the exact built kernel or the native shared library plus JSON jar.
All assertions are semantic (exact RGBA samples, dimensions, metadata, refusal).
"""
from __future__ import annotations

import argparse
import hashlib
import io
import json
from pathlib import Path
import platform
import shutil
import struct
import subprocess
import tempfile
import time
import zlib

from PIL import Image, PngImagePlugin, __version__ as PILLOW_VERSION

ROOT = Path(__file__).resolve().parents[1]
FIXTURES = ROOT / "native/control-intelligence/tests/fixtures/png"
JAVA_SOURCES = ["android/app/src/main/java/com/asterion/control/NativeControlKernel.java",
                "tests/native_control/ControlNativeArtifactJniTest.java"]


def sha(raw: bytes) -> str:
    return hashlib.sha256(raw).hexdigest()


def raster_hash(width: int, height: int, rgba: bytes) -> str:
    return sha(b"asterion.control.rgba8/1\0" + struct.pack(">II", width, height) + rgba)


def read_pixels(raw: bytes) -> tuple[int, int, bytes]:
    with Image.open(io.BytesIO(raw)) as image:
        image.load()
        return image.width, image.height, image.convert("RGBA").tobytes()


def png_chunk(kind: bytes, raw: bytes) -> bytes:
    return struct.pack(">I", len(raw)) + kind + raw + struct.pack(">I", zlib.crc32(kind + raw))


def independent_fixtures() -> list[tuple[str, bytes, str]]:
    cases = [(p.name, p.read_bytes(), "unchanged independently authored tiny-skia 0.11.4 test fixture")
             for p in sorted(FIXTURES.glob("*.png"))]
    width, height = 37, 19
    rgba = bytes(value for y in range(height) for x in range(width)
                 for value in ((17*x+11*y) % 256, (13*x*x+9*y) % 256,
                               (5*x+23*y*y) % 256, [0, 1, 64, 128, 254, 255][(x+3*y) % 6]))
    source = Image.frombytes("RGBA", (width, height), rgba)
    for mode in ("RGBA", "RGB", "L", "LA", "1", "P"):
        image = source.convert(mode)
        target = io.BytesIO()
        metadata = PngImagePlugin.PngInfo()
        metadata.add_text("Source", "Agent-authored changing samples; interoperability only")
        image.save(target, format="PNG", pnginfo=metadata)
        cases.append((f"pillow-{mode}", target.getvalue(), "fresh agent-authored sample field encoded independently by Pillow"))
    return cases


def request(name: str, raw: bytes, operation: str = "decode") -> dict:
    return {"schema": "asterion.control.artifact-request/1", "operation": "artifact.png." + operation,
            "sourceId": name, "png": list(raw), "expectedSha256": sha(raw)}


def git(*args: str) -> str:
    return subprocess.check_output(["git", *args], cwd=ROOT, text=True).strip()


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    source = parser.add_mutually_exclusive_group(required=True)
    source.add_argument("--kernel", type=Path)
    source.add_argument("--library", type=Path)
    parser.add_argument("--json-jar", type=Path)
    parser.add_argument("--java", default=shutil.which("java"))
    parser.add_argument("--report", type=Path)
    args = parser.parse_args()
    if args.library and (not args.json_jar or not args.java):
        parser.error("The JNI path requires an installed JDK and --json-jar")
    executable = (args.library or args.kernel).resolve(strict=True)
    native_files = sorted((ROOT / "native/control-intelligence/src/compatibility").glob("*.rs"))
    sources = native_files + [ROOT / p for p in JAVA_SOURCES] + [ROOT / "native/control-intelligence/src/lib.rs",
        ROOT / "native/control-intelligence/src/bin/control-kernel.rs"]
    source_hashes = {str(p.relative_to(ROOT)): sha(p.read_bytes()) for p in sources}
    binary_hash = sha(executable.read_bytes())
    with tempfile.TemporaryDirectory(prefix="control-artifact-jni-") as temporary:
        if args.library:
            jar = args.json_jar.resolve(strict=True)
            compile_command = [args.java, "-XX:-UsePerfData", "-m", "jdk.compiler/com.sun.tools.javac.Main",
                "-source", "17", "-target", "17", "-encoding", "UTF-8", "-cp", str(jar), "-d", temporary,
                *(str(ROOT / p) for p in JAVA_SOURCES)]
            subprocess.run(compile_command, cwd=ROOT, check=True, timeout=60)
            command = [args.java, "--enable-native-access=ALL-UNNAMED", "-XX:-UsePerfData",
                "-Djava.library.path=" + str(executable.parent), "-cp", temporary + ":" + str(jar),
                "com.asterion.control.ControlNativeArtifactJniTest"]
        else:
            command = [str(executable), "--artifact-host"]

        calls = 0
        timings = []

        def batch(rows: list[dict], route: str = "artifact") -> list[dict]:
            nonlocal calls
            data = [({"request": row, "route": route} if args.library else row) for row in rows]
            start = time.monotonic()
            result = subprocess.run(command, input="".join(json.dumps(q, separators=(",", ":")) + "\n" for q in data),
                cwd=ROOT, text=True, capture_output=True, timeout=60, check=True)
            timings.append(time.monotonic() - start)
            replies = [json.loads(line) for line in result.stdout.splitlines()]
            assert len(replies) == len(rows), result.stderr
            calls += len(rows)
            return replies

        cases = independent_fixtures()
        decode_rows = [request(name, raw) for name, raw, _ in cases]
        decoded = batch(decode_rows)
        records = []
        for (name, raw, provenance), reply in zip(cases, decoded):
            assert reply["ok"], (name, reply)
            result = reply["result"]
            width, height, rgba = read_pixels(raw)
            assert (result["width"], result["height"]) == (width, height)
            assert bytes(result["rgba"]) == rgba, name
            assert result["rasterSha256"] == raster_hash(width, height, rgba)
            assert result["source"]["sha256"] == sha(raw)
            assert result["source"]["authorityGranted"] is False
            records.append({"name": name, "sourceSha256": sha(raw), "provenance": provenance,
                "width": width, "height": height, "sourceDepth": result["sourceBitDepth"],
                "sourceColorType": result["sourceColorType"], "rgbaSha256": sha(rgba),
                "nativeDecodeEqualsIndependentPillow": True})

        transcodes = batch([request(name, raw, "transcode") for name, raw, _ in cases])
        for original, reply, record in zip(cases, transcodes, records):
            assert reply["ok"], reply
            encoded = bytes(reply["result"]["png"])
            assert read_pixels(encoded) == read_pixels(original[1])
            assert sha(encoded) == reply["result"]["pngSha256"]
            assert reply["result"]["metadataPreserved"] is True
            with Image.open(io.BytesIO(original[1])) as a, Image.open(io.BytesIO(encoded)) as b:
                assert a.info.get("Source") == b.info.get("Source")
            record.update(nativeReencodePillowRoundtrip=True, nativeOutputSha256=sha(encoded))

        width, height, rgba = read_pixels(cases[2][1])
        encode_request = {"schema": "asterion.control.artifact-request/1", "operation": "artifact.png.encode",
            "sourceId": "fresh RGBA source", "format": "rgba8-straight", "width": width, "height": height,
            "rgba": list(rgba), "expectedRasterSha256": raster_hash(width, height, rgba), "colorEncoding": "srgb"}
        encoded = batch([encode_request])[0]
        assert encoded["ok"], encoded
        encoded_bytes = bytes(encoded["result"]["png"])
        assert read_pixels(encoded_bytes) == (width, height, rgba)
        with Image.open(io.BytesIO(encoded_bytes)) as image:
            assert image.info["srgb"] == 0
        canonical = batch([request("native canonical roundtrip", encoded_bytes, "transcode")])[0]
        assert canonical["ok"] and canonical["result"]["byteIdenticalToInput"] is True
        assert bytes(canonical["result"]["png"]) == encoded_bytes

        raw = cases[2][1]
        broken_crc = bytearray(raw); broken_crc[-1] ^= 1
        header16 = bytearray(raw); header16[24] = 16
        header16[29:33] = struct.pack(">I", zlib.crc32(header16[12:29]))
        interlace = bytearray(raw); interlace[28] = 1
        interlace[29:33] = struct.pack(">I", zlib.crc32(interlace[12:29]))
        invalid = {"CRC": bytes(broken_crc), "truncated": raw[:-1], "trailing": raw+b"x",
            "16bit": bytes(header16), "interlace": bytes(interlace),
            "unknown-critical": raw[:33]+png_chunk(b"ABCD", b"")+raw[33:],
            "animation": raw[:33]+png_chunk(b"acTL", struct.pack(">II", 1, 0))+raw[33:],
            "unsupported-profile": raw[:33]+png_chunk(b"iCCP", b"profile\0\0")+raw[33:]}
        negatives = [request(name, source) for name, source in invalid.items()]
        wrong_hash = request("wrong-digest", raw); wrong_hash["expectedSha256"] = "0" * 64
        wrong_bitmap = dict(encode_request, expectedRasterSha256="0" * 64)
        premultiplied = dict(encode_request, format="rgba8-premultiplied")
        negatives.extend([wrong_hash, wrong_bitmap, premultiplied])
        rejected = batch(negatives)
        assert all(r["ok"] is False and "result" not in r for r in rejected), rejected
        failures = [{"case": q["sourceId"], "error": r["error"]} for q, r in zip(negatives, rejected)]
        boundary = {"publicDenied": None, "continuationDenied": None}
        if args.library:
            for route in ("public", "continuation"):
                reply = batch([decode_rows[0]], route)[0]
                assert reply["ok"] is False and "PERMISSION" in reply["error"]
                boundary[route + "Denied"] = True

        for path, expected in source_hashes.items():
            assert sha((ROOT / path).read_bytes()) == expected, "Source changed during run: " + path
        assert sha(executable.read_bytes()) == binary_hash
        receipt = {"schema": "asterion.control.native-png-evidence/1", "ok": True,
            "source": {"commit": git("rev-parse", "HEAD"), "parent": git("rev-parse", "HEAD^"),
                "tree": git("rev-parse", "HEAD^{tree}"), "workingTreeDirty": bool(git("status", "--porcelain")),
                "files": source_hashes, "binarySha256": binary_hash},
            "environment": {"platform": platform.platform(), "python": platform.python_version(),
                "independentDecoder": "Pillow " + PILLOW_VERSION},
            "path": "production-Java-JNI" if args.library else "native-kernel-host",
            "executedCommand": command, "calls": calls, "cases": records, "negatives": failures,
            "sourceRgbaEncodeRoundtrip": True, "canonicalReencodeByteExact": True,
            "boundaries": boundary, "batchWallSecondsIncludingProcessStartup": timings,
            "limits": ["host codec execution only", "no Android build or device acceptance",
                "no sensor capture or visual understanding", "no Character asset qualification",
                "no 16-bit, interlaced, animated or unsupported-profile PNG conversion"]}
        encoded_receipt = json.dumps(receipt, indent=2) + "\n"
        if args.report:
            args.report.parent.mkdir(parents=True, exist_ok=True)
            args.report.write_text(encoded_receipt, encoding="utf-8")
        print(encoded_receipt, end="")


if __name__ == "__main__":
    main()
