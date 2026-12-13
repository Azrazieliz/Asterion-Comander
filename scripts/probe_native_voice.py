#!/usr/bin/env python3
"""Exercise the production native voice dispatcher with licensed PCM and new text.

No microphone, system speech, downloaded model, inference service or audio device
is used. The output is executable mechanism evidence; intelligibility, speech
recognition and physical playback remain separate qualification obligations.
"""
import argparse
import hashlib
import json
import pathlib
import resource
import struct
import subprocess
import time
import wave

ROOT = pathlib.Path(__file__).resolve().parents[1]
FIXTURES = ROOT / "native/control-intelligence/tests/fixtures/voice"


def sha(path):
    digest = hashlib.sha256()
    with path.open("rb") as source:
        for chunk in iter(lambda: source.read(1 << 20), b""):
            digest.update(chunk)
    return digest.hexdigest()


class Kernel:
    def __init__(self, path, voice=True):
        started = time.perf_counter_ns()
        self.process = subprocess.Popen([str(path)] + (["--voice-host"] if voice else []),
                                        stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                                        text=True, encoding="utf-8")
        self.inspection = self.call({"operation": "voice.inspect" if voice else "foundation.inspect"})
        self.cold_start_ms = (time.perf_counter_ns() - started) / 1e6

    def raw(self, request):
        self.process.stdin.write(json.dumps(request, ensure_ascii=False) + "\n")
        self.process.stdin.flush()
        encoded = self.process.stdout.readline()
        if not encoded:
            raise RuntimeError("Native kernel exited without a response")
        return json.loads(encoded)

    def call(self, request):
        result = self.raw(request)
        if not result.get("ok"):
            raise RuntimeError(result.get("error", "Missing native error"))
        return result["result"]

    def close(self):
        self.process.stdin.close()
        try:
            self.process.wait(timeout=10)
        except subprocess.TimeoutExpired:
            self.process.terminate()
            self.process.wait(timeout=5)
            raise RuntimeError("Native kernel did not retire")
        if self.process.returncode:
            raise RuntimeError(f"Native kernel exited {self.process.returncode}")


def query(session, operation, **fields):
    return {"operation": operation, "handle": session["handle"], "epoch": session["epoch"], **fields}


def read_pcm(path):
    with wave.open(str(path), "rb") as source:
        assert source.getsampwidth() == 2 and source.getnchannels() == 1
        rate = source.getframerate()
        raw = source.readframes(source.getnframes())
    return rate, list(struct.unpack(f"<{len(raw)//2}h", raw))


def observe_recording(kernel, name, rate, pcm, language):
    session = kernel.call({"operation": "voice.open", "sampleRate": rate, "channels": 1,
                           "language": language, "includeFeatures": True})
    events, frames = [], 0
    first_frame_ms = None
    start = time.perf_counter_ns()
    try:
        for offset in range(0, len(pcm), 257):
            received = kernel.call(query(session, "voice.input", firstSample=offset, pcm=pcm[offset:offset+257]))
            assert received["transcript"] is None and not received["recognitionAcquired"]
            frames += len(received["audio"]["frames"])
            events.extend(received["audio"]["events"])
            if first_frame_ms is None and received["audio"]["frames"]:
                first_frame_ms = (time.perf_counter_ns() - start) / 1e6
        finished = kernel.call(query(session, "voice.finish"))
        assert finished["input"]["acceptedSourceSamples"] == len(pcm)
        assert finished["transcript"] is None and finished["language"] == language
        events.extend(finished["audio"]["events"])
        return {"name": name, "declaredLanguage": language, "sampleRate": rate, "samples": len(pcm),
                "completeFrames": frames, "events": events, "firstAcousticFrameMs": first_frame_ms,
                "processingMs": (time.perf_counter_ns()-start)/1e6,
                "firstTranscriptMs": None, "transcript": None,
                "recognitionStatus": finished["recognitionStatus"], "recognitionPassed": False}
    finally:
        kernel.call(query(session, "voice.close"))


def synthesize(kernel, output, label, text, language):
    session = kernel.call({"operation": "voice.open", "language": language})
    start = time.perf_counter_ns()
    samples, first_ms, chunks = [], None, 0
    try:
        admitted = kernel.call(query(session, "voice.synthesis.start", text=text, language=language,
                                      voiceId="asterion.experimental.formant", allowExperimental=True))
        while True:
            chunk = kernel.call(query(session, "voice.synthesis.read", maxSamples=320))
            assert chunk["firstSample"] == len(samples) and chunk["sampleRate"] == 16000
            if first_ms is None:
                first_ms = (time.perf_counter_ns()-start)/1e6
            samples.extend(chunk["pcm"])
            chunks += 1
            if chunk["finished"]:
                break
        generation_ms = (time.perf_counter_ns()-start)/1e6
        assert len(samples) == admitted["totalSamples"]
        audio_seconds = len(samples)/16000
        target = output / f"{label}.wav"
        with wave.open(str(target), "wb") as destination:
            destination.setparams((1, 2, 16000, 0, "NONE", "not compressed"))
            destination.writeframes(struct.pack(f"<{len(samples)}h", *samples))
        kernel.call(query(session, "voice.stop", reason="probe_completed"))
        stale = kernel.raw(query(session, "voice.synthesis.read", maxSamples=320))
        assert not stale["ok"] and stale["error"].startswith("E_CANCELLED")
        return {"label": label, "text": text, "language": language, "samples": len(samples),
                "chunks": chunks, "audioSeconds": audio_seconds, "firstAudioMs": first_ms,
                "generationMs": generation_ms, "realTimeFactor": generation_ms/(audio_seconds*1000),
                "file": target.name, "sha256": sha(target), "staleReadRejected": True,
                "intelligibilityVerified": False, "characterVoice": False, "physicalPlayback": False}
    finally:
        kernel.call(query(session, "voice.close"))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--kernel", type=pathlib.Path, required=True)
    parser.add_argument("--output", type=pathlib.Path, required=True)
    args = parser.parse_args()
    kernel_path = args.kernel.resolve(strict=True)
    args.output.mkdir(parents=True, exist_ok=True)
    before = resource.getrusage(resource.RUSAGE_CHILDREN)
    normal = Kernel(kernel_path, voice=False)
    try:
        exact = normal.call({"operation": "foundation.evaluate", "source": "7 * 6"})
        assert exact["result"] == 42
        identity = normal.inspection
    finally:
        normal.close()
    native = Kernel(kernel_path)
    try:
        english_rate, english = read_pcm(FIXTURES / "en-us-hello-16000.wav")
        french_rate, french = read_pcm(FIXTURES / "fr-bonjour-16000.wav")
        observations = [observe_recording(native, "independent-English", english_rate, english, "en"),
                        observe_recording(native, "independent-French", french_rate, french, "fr"),
                        observe_recording(native, "silence", 16000, [0]*16000, "und"),
                        observe_recording(native, "empty", 16000, [], "und"),
                        observe_recording(native, "explicit-test-concatenation", 16000,
                                          english+[0]*4800+french, "und")]
        samples = [synthesize(native, args.output, "computed-English", f"The total is {exact['result']}.", "en"),
                   synthesize(native, args.output, "unseen-English", "The total is 137. Hello world.", "en"),
                   synthesize(native, args.output, "French", "Le total est 91.", "fr")]
    finally:
        native.close()
    usage = resource.getrusage(resource.RUSAGE_CHILDREN)
    voice_sources = sorted((ROOT / "native/control-intelligence/src/voice").glob("*.rs"))
    report = {"schema": "asterion.control.native-voice-host-probe/1",
              "kernelSha256": sha(kernel_path), "kernelBuildIdentity": identity,
              "voiceSourceSha256": {str(p.relative_to(ROOT)): sha(p) for p in voice_sources},
              "coldVoiceProcessStartupMs": native.cold_start_ms,
              "replyProducer": {"operation": "foundation.evaluate", "source": "7 * 6", "result": 42,
                                "presentation": "Authored literal sentence containing the computed result",
                                "generalDialogueClaimed": False},
              "recordings": observations, "synthesis": samples,
              "childCpuUserSeconds": usage.ru_utime-before.ru_utime,
              "childCpuSystemSeconds": usage.ru_stime-before.ru_stime,
              "maximumChildRssKiB": usage.ru_maxrss,
              "memoryScope": "Linux getrusage maximum RSS across the two native kernel subprocesses",
              "audioToTextToReplyMilestonePassed": False,
              "physicalSpeakerOrMicrophoneUsed": False,
              "androidBuilt": False, "targetDeviceTested": False}
    (args.output / "probe.json").write_text(json.dumps(report, ensure_ascii=False, indent=2)+"\n")
    print(json.dumps({"report": str(args.output/"probe.json"), "recordings": len(observations),
                      "synthesisSamples": len(samples), "recognitionAcquired": False,
                      "intelligibilityVerified": False, "physicalPlayback": False}))


if __name__ == "__main__":
    main()
