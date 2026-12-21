"""Verify the original Tor and WireGuard Android engines in a local owner package.

Pins come from the API/runtime variants of the two Maven Central .module files;
per-library pins are over uncompressed bytes in the corresponding pinned AAR.
This verifies package contents, not VPN egress, Tor routing, or installation.
"""
import argparse
import hashlib
import json
from pathlib import Path
from zipfile import ZipFile


ENGINES = {
    'tor': ('info.guardianproject:tor-android:0.4.9.17',
            '9ffd3a8dab490733e1b29c7966922a9078989cd4ee386201a57d6c39d1403ddc',
            {
                'arm64-v8a': {'libtor.so': (7588320, 'c8ebb23b3814a16e5763649e1eefec7725720b9dbf3e24a32508a807b8461937')},
                'x86_64': {'libtor.so': (8450112, 'bb9ea3e598c10645feed23babb8ef9c5b9b648121bc9c30229563fd67b70de20')},
            }),
    'wireguard': ('com.wireguard.android:tunnel:1.0.20260102',
                  '2b9c16db026496123e4db695d26d03d1958a201096c7c4c89b21077dc70f3119',
                  {
                      'arm64-v8a': {
                          'libwg-go.so': (3365264, '68730e8c81b613113249574e22838fd6ce9b1c4da2be2f5fe7c71d651e32b005'),
                          'libwg-quick.so': (29952, 'a032456fbd3b8e577f6b4026ae049c4e7c9056cb7511f77c059e059394cb9092'),
                          'libwg.so': (81704, 'f68dfc2c95e0326e04bf427b055f729f3a51e840f78c8ad177259d42ab2722bc'),
                      },
                      'x86_64': {
                          'libwg-go.so': (3606928, '2793e254ac34ec4df86450866fd924a26b9b9e96cc7ba5f6379badd432da1e76'),
                          'libwg-quick.so': (31504, '980dcb7125ba08787643a466daaf862113f7338e679bf336da2515fefea85ccd'),
                          'libwg.so': (93248, '3852466c726ffe7e0da0d575d3c5f38309ec49c4877b40600e406c5c644b0c9d'),
                      },
                  }),
}


def _members(archive, engine, abis, root):
    coordinate, digest, pins = ENGINES[engine]
    if not abis or len(abis) != len(set(abis)) or not set(abis).issubset(pins):
        raise ValueError(f'Unsupported owner package ABI roster for {coordinate}')
    members = {}
    for abi in sorted(abis):
        for name, (size, expected) in pins[abi].items():
            path = f'{root}/{abi}/{name}'
            try:
                info = archive.getinfo(path)
            except KeyError:
                raise ValueError(f'Missing original {engine} engine member: {path}') from None
            if info.file_size != size:
                raise ValueError(f'Changed {engine} engine member size: {path}')
            with archive.open(info) as stream:
                actual = hashlib.file_digest(stream, 'sha256').hexdigest()
            if actual != expected:
                raise ValueError(f'Changed {engine} engine member bytes: {path}')
            members[path] = actual
    return {'coordinate': coordinate, 'publisherAarSha256': digest, 'members': members}


def verify_packaged_engines(archive, abis):
    # The caller validates the whole ZIP member inventory before invoking this.
    return {engine: _members(archive, engine, abis, 'lib') for engine in ENGINES}


def verify_publisher_aar(path, engine):
    with Path(path).open('rb') as source:
        if hashlib.file_digest(source, 'sha256').hexdigest() != ENGINES[engine][1]:
            raise ValueError(f'Not the pinned {engine} AAR')
        source.seek(0)
        with ZipFile(source) as archive:
            return _members(archive, engine, list(ENGINES[engine][2]), 'jni')


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    for engine in ENGINES:
        parser.add_argument(f'--{engine}-aar', type=Path, required=True)
    args = vars(parser.parse_args())
    print(json.dumps({e: verify_publisher_aar(args[f'{e}_aar'], e) for e in ENGINES}, sort_keys=True))
