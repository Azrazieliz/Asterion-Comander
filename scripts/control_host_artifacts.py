"""Isolate the exact host artifacts consumed by the Java native loader.

This is host evidence tooling, not an Android loader or a substitute runtime.
"""
from dataclasses import dataclass
import hashlib
from pathlib import Path
import shutil
import sys


def sha256(path):
    with Path(path).open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def host_library_name(platform=None):
    platform = sys.platform if platform is None else platform
    if platform == "win32":
        return "control_intelligence.dll"
    if platform == "darwin":
        return "libcontrol_intelligence.dylib"
    if platform.startswith("linux"):
        return "libcontrol_intelligence.so"
    raise ValueError(f"Unsupported Control JNI host platform: {platform}")


@dataclass(frozen=True)
class StagedArtifact:
    original: Path
    staged: Path
    sha256: str

    def unchanged(self):
        try:
            return sha256(self.original) == self.sha256 == sha256(self.staged)
        except OSError:
            return False


def stage_artifact(source, destination):
    source = Path(source).resolve(strict=True)
    destination = Path(destination)
    if not source.is_file():
        raise ValueError(f"Host artifact must be a regular file: {source}")
    digest = sha256(source)
    # The caller provides a private fresh temporary directory. Never replace
    # an existing path, and never search another directory for a substitute.
    with source.open("rb") as incoming, destination.open("xb") as outgoing:
        shutil.copyfileobj(incoming, outgoing)
    artifact = StagedArtifact(source, destination, digest)
    if not artifact.unchanged():
        raise ValueError("Host artifact changed while preparing the isolated copy")
    return artifact
