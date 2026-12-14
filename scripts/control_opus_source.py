#!/usr/bin/env python3
"""Local Ogg/Opus source decoding provenance; not a corpus admission gate.

This intentionally never calls the historical lossless FLAC adapter or labels
lossy-decoded PCM as original PCM. Publisher rights and partitions remain a
separate prerequisite; no acquisition or network access occurs here.
"""
from __future__ import annotations

import argparse
import hashlib
import json
from pathlib import Path
import shutil
import struct
import subprocess
import tempfile

SCHEMA = 'asterion.control.ogg-opus-decoded-source/1'
MAX_SOURCE = 2 * 1024 * 1024
MAX_SAMPLES = 30 * 48000
ROOT = Path(__file__).resolve().parents[1]


def require(condition, reason):
    if not condition:
        raise ValueError(reason)


def sha(raw):
    return hashlib.sha256(raw).hexdigest()


def pinned(path, digest, maximum):
    path = path.resolve(strict=True)
    require(path.is_file() and 0 < path.stat().st_size <= maximum, 'invalid bounded source')
    with path.open('rb') as stream:
        raw = stream.read(maximum + 1)
    require(len(raw) <= maximum and sha(raw) == digest, 'exact content pin mismatch')
    return raw


def crc_table():
    table = []
    for i in range(256):
        c = i << 24
        for _ in range(8):
            c = ((c << 1) ^ (0x04c11db7 if c & 0x80000000 else 0)) & 0xffffffff
        table.append(c)
    return table


CRC = crc_table()


def ogg_crc(raw):
    c = 0
    for b in raw:
        c = ((c << 8) & 0xffffffff) ^ CRC[((c >> 24) ^ b) & 255]
    return c


def inspect_ogg(raw):
    require(0 < len(raw) <= MAX_SOURCE, 'invalid compressed byte extent')
    offset = 0
    serial = None
    pages = 0
    packets = 0
    head = None
    packet = bytearray()
    last_granule = None
    ended = False
    while offset < len(raw):
        require(not ended and offset + 27 <= len(raw), 'truncated or chained Ogg stream')
        capture, version, flags, granule, page_serial, sequence, checksum, segments = struct.unpack_from('<4sBBQIIIB', raw, offset)
        require(capture == b'OggS' and version == 0 and flags & ~7 == 0, 'unsupported Ogg page')
        require(bool(flags & 1) == bool(packet), 'invalid continuation flag')
        if pages == 0:
            serial = page_serial
            require(flags == 2 and sequence == 0, 'missing initial BOS page')
        else:
            require(not flags & 2 and page_serial == serial and sequence == pages, 'chaining, page loss or multiplexing refused')
        table_start = offset + 27
        data_start = table_start + segments
        require(data_start <= len(raw), 'truncated segment table')
        sizes = raw[table_start:data_start]
        end = data_start + sum(sizes)
        require(end <= len(raw), 'truncated Ogg packet')
        page = bytearray(raw[offset:end])
        page[22:26] = b'\x00' * 4
        require(ogg_crc(page) == checksum, 'Ogg checksum mismatch')
        position = data_start
        for size in sizes:
            packet.extend(raw[position:position + size]); position += size
            require(len(packet) <= MAX_SOURCE, 'packet bound exceeded')
            if size < 255:
                if packets == 0:
                    require(len(packet) == 19 and packet[:8] == b'OpusHead', 'unsupported Opus mapping')
                    version, channels, preskip, input_rate, gain, mapping = struct.unpack_from('<BBHIhB', packet, 8)
                    require(version == 1 and channels == 1 and mapping == 0, 'only version-one mono mapping-family-zero Opus admitted')
                    head = {'version': version, 'channels': channels, 'preSkip48kSamples': preskip,
                            'declaredInputRateHz': input_rate, 'headerGainQ8Db': gain, 'mappingFamily': mapping}
                elif packets == 1:
                    require(packet[:8] == b'OpusTags', 'missing OpusTags')
                else:
                    require(bool(packet), 'empty audio packet')
                packets += 1
                packet.clear()
        if granule != 0xffffffffffffffff:
            require(last_granule is None or granule >= last_granule, 'nonmonotonic granule clock')
            last_granule = granule
        if flags & 4:
            require(not packet and granule != 0xffffffffffffffff, 'invalid EOS extent')
            ended = True
        pages += 1
        offset = end
    require(ended and packets > 2 and head is not None and last_granule is not None, 'incomplete Opus stream')
    expected = last_granule - head['preSkip48kSamples']
    require(0 < expected <= MAX_SAMPLES, 'invalid decoded sample extent')
    return dict(head, streamSerial=serial, pages=pages, audioPackets=packets - 2,
                finalGranule48kSamples=last_granule, expectedDecodedSamples=expected)


def decode(source, source_sha, transcript, transcript_sha, output, ffmpeg):
    # Corpus artifacts must remain outside the checked-out project.
    output = output.resolve()
    require(not (output == ROOT or ROOT in output.parents), 'output must remain outside checkout')
    raw = pinned(source, source_sha, MAX_SOURCE)
    text = pinned(transcript, transcript_sha, 4096)
    text.decode('utf-8', 'strict')
    header = inspect_ogg(raw)
    decoder = shutil.which(ffmpeg)
    require(decoder is not None, 'existing decoder executable required; no installation')
    decoder = Path(decoder).resolve(strict=True)
    decoder_pin = sha(decoder.read_bytes())
    version = subprocess.run([str(decoder), '-version'], capture_output=True, check=True, timeout=10).stdout.decode('utf-8', 'strict')
    with tempfile.TemporaryDirectory() as tmp:
        original = Path(tmp) / 'source.opus'
        pcm_file = Path(tmp) / 'decoded.pcm'
        original.write_bytes(raw)
        command = ['-v', 'error', '-nostdin', '-protocol_whitelist', 'file,pipe', '-i', str(original),
                   '-map', '0:a:0', '-vn', '-sn', '-dn', '-acodec', 'pcm_s16le', '-ar', '48000', '-ac', '1',
                   '-f', 's16le', str(pcm_file)]
        subprocess.run([str(decoder), *command], capture_output=True, check=True, timeout=30)
        require(pcm_file.stat().st_size == 2 * header['expectedDecodedSamples'], 'decoder disagrees with exact pre-skip/EOS extent')
        pcm = pcm_file.read_bytes()
    require(sha(decoder.read_bytes()) == decoder_pin, 'decoder executable changed')
    receipt = {'schema': SCHEMA, 'sourceSha256': source_sha, 'sourceBytes': len(raw),
               'transcriptSha256': transcript_sha, 'codec': 'ogg/opus', 'losslessOriginalPcm': False,
               'decoderExecutableSha256': decoder_pin, 'decoderVersionSha256': sha(version.encode()),
               'decoderVersion': version.splitlines()[0], 'container': header,
               'decodedPcmSha256': sha(pcm), 'decodedSampleRate': 48000, 'decodedChannels': 1,
               'decodedSampleFormat': 'signed-16-bit-little-endian', 'decodedSamples': len(pcm) // 2,
               'extentTransform': 'decoder applies Opus pre-skip and final granule; no additional trim or resampling',
               'resampledToNativeAnalysisClock': False, 'admission': 'codec-provenance-only; separate publisher rights, source-work identity, partition and native profile qualification required',
               'recognitionAcquired': False}
    output.mkdir(parents=True, exist_ok=False)
    (output / 'decoded.pcm').write_bytes(pcm)
    (output / 'receipt.json').write_text(json.dumps(receipt, sort_keys=True, indent=2) + '\n', encoding='utf-8')
    return receipt


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument('--source', required=True, type=Path)
    p.add_argument('--source-sha256', required=True)
    p.add_argument('--transcript', required=True, type=Path)
    p.add_argument('--transcript-sha256', required=True)
    p.add_argument('--output-dir', required=True, type=Path)
    p.add_argument('--ffmpeg', default='ffmpeg')
    a = p.parse_args()
    try:
        print(json.dumps(decode(a.source, a.source_sha256, a.transcript, a.transcript_sha256, a.output_dir, a.ffmpeg)))
    except (ValueError, OSError, UnicodeError, subprocess.SubprocessError) as error:
        p.exit(2, 'codec provenance refused: ' + str(error) + '\n')


if __name__ == '__main__':
    main()
