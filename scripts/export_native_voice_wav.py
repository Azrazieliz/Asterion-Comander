#!/usr/bin/env python3
"""Export actual Control native synthesis through its streaming WAV operation.

Example (explicit experimental selection; output must not already exist):
  python3 scripts/export_native_voice_wav.py --kernel /path/control-kernel \
    --language fr --text 'Le total est 91.' --output /path/reply-fr.wav \
    --allow-experimental

This program does not capture audio, recognize speech, select a Character voice,
or establish intelligibility. Only the supplied native kernel produces samples.
It prints one JSON receipt; it retains no additional files or raw text report.
"""
from __future__ import annotations

import argparse
import hashlib
import json
import math
import os
from pathlib import Path
import queue
import subprocess
import sys
import threading
import time
import wave
from collections import deque
from typing import Any, BinaryIO

VOICE_ID = "asterion.experimental.formant"
MAX_REPLY_BYTES = 16 << 20


class ExportError(RuntimeError):
    pass


def integer(value: Any, name: str, minimum: int = 0, maximum: int | None = None) -> int:
    if isinstance(value, bool) or not isinstance(value, int) or value < minimum or (maximum is not None and value > maximum):
        raise ExportError(f"Invalid native {name}")
    return value


def digest_file(path: Path) -> tuple[str, int]:
    with path.open("rb") as source:
        return digest_stream(source)


def digest_stream(source: BinaryIO) -> tuple[str, int]:
    digest = hashlib.sha256()
    count = 0
    while block := source.read(1 << 20):
        digest.update(block)
        count += len(block)
    return digest.hexdigest(), count


class Kernel:
    """One sequential native protocol stream with bounded transport buffers."""
    def __init__(self, path: Path, timeout: float):
        self.timeout = timeout
        self.process = subprocess.Popen([str(path), "--voice-host"], stdin=subprocess.PIPE,
                                        stdout=subprocess.PIPE, stderr=subprocess.PIPE)
        self.messages: queue.Queue[bytes | Exception] = queue.Queue(maxsize=1)
        self.stopping = threading.Event()
        self.stderr_tail: deque[bytes] = deque(maxlen=16)
        self.calls = 0
        self.reader = threading.Thread(target=self._read, daemon=True)
        self.stderr_reader = threading.Thread(target=self._stderr, daemon=True)
        try:
            self.reader.start()
            self.stderr_reader.start()
        except BaseException:
            self.stopping.set()
            self.process.kill()
            self.process.wait(timeout=2)
            for stream in (self.process.stdin, self.process.stdout, self.process.stderr):
                if stream is not None:
                    stream.close()
            raise

    def _read(self) -> None:
        assert self.process.stdout is not None
        try:
            while not self.stopping.is_set():
                line = self.process.stdout.readline(MAX_REPLY_BYTES + 1)
                item: bytes | Exception = line
                if not line:
                    item = ExportError("Native kernel ended before a complete response")
                elif len(line) > MAX_REPLY_BYTES or not line.endswith(b"\n"):
                    item = ExportError("Native response exceeds the bounded JSON-line protocol")
                while not self.stopping.is_set():
                    try:
                        self.messages.put(item, timeout=0.1)
                        break
                    except queue.Full:
                        continue
                if isinstance(item, Exception):
                    break
        except Exception as error:
            if not self.stopping.is_set():
                try:
                    self.messages.put_nowait(ExportError(f"Native response transport failed: {type(error).__name__}"))
                except queue.Full:
                    pass

    def _stderr(self) -> None:
        assert self.process.stderr is not None
        try:
            while block := self.process.stderr.read(1024):
                self.stderr_tail.append(block)
        except (OSError, ValueError):
            pass

    def call(self, request: dict[str, Any], timeout: float | None = None) -> dict[str, Any]:
        if self.process.poll() is not None:
            raise ExportError(f"Native kernel exited with status {self.process.returncode}")
        assert self.process.stdin is not None
        payload = json.dumps(request, ensure_ascii=False, allow_nan=False, separators=(",", ":")).encode("utf-8") + b"\n"
        try:
            self.process.stdin.write(payload)
            self.process.stdin.flush()
            self.calls += 1
            reply = self.messages.get(timeout=self.timeout if timeout is None else timeout)
        except queue.Empty as error:
            raise ExportError("Native kernel response timed out") from error
        except (OSError, ValueError) as error:
            raise ExportError(f"Native request transport failed: {type(error).__name__}") from error
        if isinstance(reply, Exception):
            raise reply
        try:
            value = json.loads(reply)
        except (UnicodeDecodeError, json.JSONDecodeError) as error:
            raise ExportError("Native kernel did not return valid UTF-8 JSON") from error
        if not isinstance(value, dict) or value.get("ok") is not True or not isinstance(value.get("result"), dict):
            detail = value.get("error", "Invalid result envelope") if isinstance(value, dict) else "Invalid result envelope"
            raise ExportError(f"Native operation failed: {str(detail)[:1024]}")
        return value["result"]

    def close(self) -> dict[str, Any]:
        self.stopping.set()
        if self.process.stdin is not None:
            try:
                self.process.stdin.close()
            except (OSError, ValueError):
                pass
        terminated = False
        try:
            try:
                self.process.wait(timeout=2)
            except subprocess.TimeoutExpired:
                terminated = True
                self.process.terminate()
                try:
                    self.process.wait(timeout=2)
                except subprocess.TimeoutExpired:
                    self.process.kill()
                    self.process.wait(timeout=2)
        finally:
            # A second interruption during cleanup must not strand the child.
            if self.process.poll() is None:
                terminated = True
                self.process.kill()
                self.process.wait(timeout=2)
            self.reader.join(timeout=1)
            self.stderr_reader.join(timeout=1)
            for stream in (self.process.stdout, self.process.stderr):
                if stream is not None:
                    stream.close()
        return {"processExitCode": self.process.returncode, "processTerminationRequired": terminated,
                "nativeCalls": self.calls, "stderrTail": b"".join(self.stderr_tail).decode("utf-8", "replace")[-4096:]}


def owned_path(path: Path, identity: tuple[int, int]) -> bool:
    try:
        current = path.lstat()
        return (current.st_dev, current.st_ino) == identity
    except FileNotFoundError:
        return False


def verify_wave(stream: BinaryIO, frames: int, rate: int, expected_bytes: int) -> None:
    stream.seek(0)
    header = stream.read(44)
    if len(header) != 44 or header[:4] != b"RIFF" or header[8:12] != b"WAVE" or header[36:40] != b"data":
        raise ExportError("Native output is not the selected canonical RIFF PCM container")
    if int.from_bytes(header[4:8], "little") + 8 != expected_bytes or int.from_bytes(header[40:44], "little") != frames * 2:
        raise ExportError("RIFF byte lengths disagree with native frame accounting")
    stream.seek(0)
    with wave.open(stream, "rb") as decoded:
        if (decoded.getnchannels(), decoded.getsampwidth(), decoded.getframerate(), decoded.getnframes(), decoded.getcomptype()) != (1, 2, rate, frames, "NONE"):
            raise ExportError("Independent Python wave decoder disagrees with native PCM metadata")
        actual = 0
        while raw := decoded.readframes(8192):
            if len(raw) % 2:
                raise ExportError("Independent decoder returned an incomplete PCM16 sample")
            actual += len(raw) // 2
        if actual != frames:
            raise ExportError("Independent decoder observed truncated PCM data")


def export(args: argparse.Namespace) -> dict[str, Any]:
    if args.allow_experimental is not True:
        raise ExportError("Explicit --allow-experimental selection is required")
    if not args.text.strip() or len(args.text.encode("utf-8")) > 16384:
        raise ExportError("Text must contain 1..16384 UTF-8 bytes of native-supported pronunciation")
    if args.language not in ("en", "fr") or not 8000 <= args.sample_rate <= 48000:
        raise ExportError("An explicit en/fr language and 8–48kHz rate are required")
    if not 1 <= args.chunk_samples <= min(8192, args.sample_rate // 5):
        raise ExportError("Read chunk must fit the native 200ms sample bound")
    if not math.isfinite(args.timeout) or args.timeout <= 0:
        raise ExportError("Request timeout must be a positive finite number")
    kernel_path = Path(args.kernel).resolve(strict=True)
    if not kernel_path.is_file():
        raise ExportError("Kernel path must identify the already-built native executable")
    binary_hash, binary_bytes = digest_file(kernel_path)
    # Do not resolve the final component: x+b rejects even a dangling symlink.
    destination = Path(os.path.abspath(os.fspath(args.output)))
    output = destination.open("x+b")
    opened = os.fstat(output.fileno())
    identity = (opened.st_dev, opened.st_ino)
    kernel: Kernel | None = None
    session: dict[str, Any] | None = None
    complete = False
    receipt: dict[str, Any] = {}
    cleanup: dict[str, Any] = {"nativeStopSucceeded": False, "nativeCloseSucceeded": False, "errors": []}
    try:
        launched = time.monotonic_ns()
        kernel = Kernel(kernel_path, args.timeout)
        opened_session = kernel.call({"operation": "voice.open", "sampleRate": args.sample_rate,
                                      "channels": 1, "language": args.language})
        session = {"handle": integer(opened_session.get("handle"), "session handle", 1),
                   "epoch": integer(opened_session.get("epoch"), "session epoch", 1)}
        opened_at = time.monotonic_ns()
        generation_started = time.monotonic_ns()
        start = kernel.call({**session, "operation": "voice.synthesis.start", "text": args.text,
                             "language": args.language, "sampleRate": args.sample_rate,
                             "voiceId": VOICE_ID, "allowExperimental": True, "outputFormat": "wav_pcm16"})
        if integer(start.get("handle"), "synthesis handle", 1) != session["handle"] or integer(start.get("epoch"), "synthesis epoch", 1) != session["epoch"]:
            raise ExportError("Synthesis start returned a stale or replaced session")
        if start.get("outputFormat") != "wav_pcm16" or start.get("characterVoice") is not False:
            raise ExportError("Kernel did not select the explicit experimental WAV output")
        if integer(start.get("sampleRate"), "sample rate") != args.sample_rate or integer(start.get("channels"), "channel count") != 1:
            raise ExportError("Kernel synthesis format differs from the requested format")
        frames = integer(start.get("totalSamples"), "total sample count", 1)
        extent = integer(start.get("containerBytes"), "container byte count", 44)
        if integer(start.get("headerBytes"), "header length") != 44 or extent != 44 + frames * 2:
            raise ExportError("Kernel header/PCM extent accounting is inconsistent")
        byte_clock = sample_clock = reads = 0
        first_bytes_at: int | None = None
        first_native_audio_us: int | None = None
        digest = hashlib.sha256()
        while True:
            block = kernel.call({**session, "operation": "voice.synthesis.read", "maxSamples": args.chunk_samples,
                                 "outputFormat": "wav_pcm16"})
            if integer(block.get("handle"), "chunk handle", 1) != session["handle"] or integer(block.get("epoch"), "chunk epoch", 1) != session["epoch"]:
                raise ExportError("Stale or replaced native voice session returned audio")
            if block.get("outputFormat") != "wav_pcm16" or "pcm" in block:
                raise ExportError("Native response changed output format or duplicated the PCM payload")
            if integer(block.get("sampleRate"), "chunk sample rate") != args.sample_rate or integer(block.get("channels"), "chunk channel count") != 1:
                raise ExportError("Native output format changed midstream")
            if integer(block.get("firstByte"), "first byte") != byte_clock or integer(block.get("firstSample"), "first sample") != sample_clock:
                raise ExportError("Native container byte/sample clock is discontinuous")
            count = integer(block.get("sampleCount"), "sample count", 0, args.chunk_samples)
            raw = block.get("wavBytes")
            if not isinstance(raw, list) or len(raw) != count * 2 + (44 if reads == 0 else 0):
                raise ExportError("Native WAV chunk extent does not match its PCM sample count")
            encoded = bytes(integer(value, "WAV byte", 0, 255) for value in raw)
            finished = block.get("finished")
            if not isinstance(finished, bool) or block.get("wavComplete") is not finished:
                raise ExportError("Native generator and container finalization disagree")
            if not finished and count == 0:
                raise ExportError("Native generation stalled without reaching container completion")
            if byte_clock + len(encoded) > extent or sample_clock + count > frames:
                raise ExportError("Native output exceeds its declared container extent")
            if reads == 0:
                first_bytes_at = time.monotonic_ns()
                native_time = block.get("generation", {}).get("firstAudioMicros")
                first_native_audio_us = integer(native_time, "first audio timing")
            output.write(encoded)
            digest.update(encoded)
            byte_clock += len(encoded)
            sample_clock += count
            reads += 1
            if finished:
                break
        finished_at = time.monotonic_ns()
        if byte_clock != extent or sample_clock != frames:
            raise ExportError("Native finalization occurred before the complete declared container")
        output.flush()
        os.fsync(output.fileno())
        verify_wave(output, frames, args.sample_rate, extent)
        output.seek(0)
        verified_hash, verified_bytes = digest_stream(output)
        if verified_hash != digest.hexdigest() or verified_bytes != extent:
            raise ExportError("Read-back output differs from native streamed bytes")
        if not owned_path(destination, identity):
            raise ExportError("Destination identity changed during export")
        if digest_file(kernel_path) != (binary_hash, binary_bytes):
            raise ExportError("Native executable changed during export; binary provenance is not stable")
        assert first_bytes_at is not None
        generation_ms = (finished_at - generation_started) / 1_000_000
        receipt = {
            "schema": "asterion.control.native-voice-wav-export/1",
            "kernel": {"path": str(kernel_path), "sha256": binary_hash, "bytes": binary_bytes},
            "audio": {"path": str(destination), "sha256": verified_hash, "bytes": extent, "sampleRate": args.sample_rate,
                      "channels": 1, "sampleWidthBytes": 2, "frames": frames, "durationSeconds": frames / args.sample_rate},
            "request": {"language": args.language, "textSha256": hashlib.sha256(args.text.encode("utf-8")).hexdigest(),
                        "utf8Bytes": len(args.text.encode("utf-8")), "voiceId": VOICE_ID, "outputFormat": "wav_pcm16",
                        "maximumReadSamples": args.chunk_samples},
            "verification": {"nativeContainerComplete": True, "independentDecoder": "Python standard-library wave",
                             "exactByteAndSampleClocks": True, "readBackSha256Matched": True, "chunks": reads},
            "timing": {"processLaunchToOpenMilliseconds": (opened_at - launched) / 1_000_000,
                       "startToFirstBytesMilliseconds": (first_bytes_at - generation_started) / 1_000_000,
                       "startToFinalBytesMilliseconds": generation_ms, "kernelFirstAudioMicroseconds": first_native_audio_us,
                       "generationRealTimeFactorIncludingJsonAndFileWrites": generation_ms / 1000 / (frames / args.sample_rate)},
            "scope": {"nativeGeneratedPcm": True, "experimentalGenericVoice": True, "characterVoice": False,
                      "intelligibilityVerified": False, "recognitionExecuted": False, "playbackExecuted": False,
                      "microphoneCaptured": False, "targetDeviceTested": False},
        }
        complete = True
    finally:
        try:
            if kernel is not None:
                try:
                    if session is not None:
                        for operation, field, expected in [("voice.stop", "nativeStopSucceeded", "stopped"),
                                                           ("voice.close", "nativeCloseSucceeded", "closed")]:
                            try:
                                result = kernel.call({**session, "operation": operation, "reason": "export_complete" if complete else "export_failed"},
                                                     timeout=min(args.timeout, 3.0))
                                if result.get(expected) is not True:
                                    raise ExportError("Native cleanup acknowledgement did not match its operation")
                                cleanup[field] = True
                            except Exception as error:
                                cleanup["errors"].append(f"{operation}: {error}")
                finally:
                    cleanup.update(kernel.close())
        finally:
            output.close()
            if not complete and owned_path(destination, identity):
                destination.unlink()
    receipt["cleanup"] = cleanup
    return receipt


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--kernel", type=Path, required=True, help="Already-built Control native executable")
    parser.add_argument("--output", type=Path, required=True, help="New WAV file; existing files are never overwritten")
    parser.add_argument("--language", choices=("en", "fr"), required=True)
    parser.add_argument("--text", required=True, help="Literal text supported by the native pronunciation engine")
    parser.add_argument("--allow-experimental", action="store_true", required=True,
                        help="Explicitly select the original generic experimental voice; no Character substitution")
    parser.add_argument("--sample-rate", type=int, default=16000)
    parser.add_argument("--chunk-samples", type=int, default=320)
    parser.add_argument("--timeout", type=float, default=30.0, help="Maximum seconds for each native response")
    args = parser.parse_args()
    try:
        result = export(args)
    except (Exception, KeyboardInterrupt) as error:
        print(f"Native WAV export failed: {error}", file=sys.stderr)
        return 1
    print(json.dumps(result, ensure_ascii=False, allow_nan=False, indent=2))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
