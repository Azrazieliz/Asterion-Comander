#!/usr/bin/env python3
"""Reproduce the exact native source fingerprint recorded by the serial gates.

Hash each selected relative UTF-8 path, a NUL byte, its complete raw contents,
and another NUL byte, in the recorded order. Rust files are sorted by path
components (Python pathlib.Path ordering) first;
the four manifest/build inputs are appended in their fixed historical order.
Run without --revision for the working tree, or select a Git commit to map a
published source tree to a previously executed gate without rebuilding it.
"""
import argparse
import hashlib
import json
import subprocess
from pathlib import Path, PurePosixPath

ROOT = Path(__file__).resolve().parents[2]
RUST_ROOTS = (
    "native/control-intelligence/src/",
    "shared/asterion-files/native/src/",
    "native/control-intelligence/tests/",
)
TRAILING_INPUTS = (
    "native/control-intelligence/Cargo.toml",
    "native/control-intelligence/Cargo.lock",
    "native/control-intelligence/build.rs",
    "shared/asterion-files/native/Cargo.toml",
)


def git(*args):
    return subprocess.check_output(["git", *args], cwd=ROOT)


def snapshot(revision=None):
    resolved = None
    if revision:
        resolved = git("rev-parse", "--verify", "--end-of-options", revision + "^{commit}").decode().strip()
        names = git("ls-tree", "-r", "--name-only", "-z", resolved).decode().split("\0")
        paths = sorted((p for p in names if p.endswith(".rs") and p.startswith(RUST_ROOTS)), key=PurePosixPath)
        read = lambda p: git("show", resolved + ":" + p)
    else:
        paths = sorted((p.relative_to(ROOT).as_posix() for base in RUST_ROOTS for p in (ROOT / base).rglob("*.rs")), key=PurePosixPath)
        read = lambda p: (ROOT / p).read_bytes()
    paths.extend(TRAILING_INPUTS)
    aggregate = hashlib.sha256()
    entries = []
    for index, path in enumerate(paths):
        contents = read(path)
        aggregate.update(path.encode("utf-8") + b"\0" + contents + b"\0")
        entries.append({"index": index, "path": path, "bytes": len(contents), "sha256": hashlib.sha256(contents).hexdigest()})
    result = {
        "schema": "asterion.control.native-source-snapshot/1",
        "sourceSnapshot": aggregate.hexdigest(),
        "mode": "git-commit" if resolved else "working-tree",
        "algorithm": "SHA-256 of concatenated UTF-8 relative path + NUL + complete raw file bytes + NUL, in entries order",
        "ordering": "All .rs paths recursively under rustRoots, sorted lexicographically by POSIX path components (Python pathlib.Path ordering); then trailingInputs in their listed order",
        "rustRoots": list(RUST_ROOTS),
        "trailingInputs": list(TRAILING_INPUTS),
        "fileCount": len(entries),
        "totalFileBytes": sum(row["bytes"] for row in entries),
        "entries": entries,
        "sourceRevisionBoundary": "This fingerprint identifies native source, tests and the listed build inputs. It does not relabel an executable's embedded build revision, or include unrelated host sources and reports.",
    }
    if resolved:
        result["commit"] = resolved
        result["tree"] = git("rev-parse", resolved + "^{tree}").decode().strip()
    else:
        result["baseCommit"] = git("rev-parse", "HEAD").decode().strip()
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--revision", help="Git commit to inspect instead of the working tree")
    parser.add_argument("--expected", help="Previously recorded source snapshot to verify")
    parser.add_argument("--output", type=Path, help="Write the complete ordered per-file manifest")
    args = parser.parse_args()
    result = snapshot(args.revision)
    if args.expected:
        result["expectedSnapshot"] = args.expected
        result["matchesExpected"] = result["sourceSnapshot"] == args.expected
    encoded = json.dumps(result, indent=2) + "\n"
    if args.output:
        args.output.write_text(encoded)
        print(json.dumps({key: value for key, value in result.items() if key != "entries"}, indent=2))
    else:
        print(encoded, end="")
    return 0 if result.get("matchesExpected", True) else 1


if __name__ == "__main__":
    raise SystemExit(main())
