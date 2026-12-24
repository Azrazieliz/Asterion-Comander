#!/usr/bin/env python3
"""Verify the complete immutable WP09 baseline plus explicit Control corrections."""
import argparse
import hashlib
import json
import pathlib
import subprocess
import os
ROOT=pathlib.Path(__file__).resolve().parents[1]
MANIFEST=ROOT/"native/control-intelligence/wp09-integration.json"
def git(*args):return subprocess.check_output(["git","-C",str(ROOT),*args])
def verified_mode(path,relative,mode,indexed,windows):
    if indexed.get(relative)!=mode:raise ValueError("Changed imported source Git index mode: "+relative)
    # NTFS checkout does not expose a POSIX executable bit. The exact Git
    # index mode remains mandatory on Windows; POSIX additionally verifies
    # the materialized executable attribute.
    if not windows and (mode=="100755")!=bool(path.stat().st_mode&0o111):raise ValueError("Changed imported source executable mode: "+relative)
def verify(windows=None):
    if windows is None:windows=os.name=="nt"
    raw=MANIFEST.read_bytes();manifest=json.loads(raw);revision=manifest["upstreamRevision"]
    actual_tree=git("rev-parse",revision+"^{tree}").decode().strip()
    if actual_tree!=manifest["upstreamTree"]:raise ValueError("Exact imported WP09 commit/tree mismatch")
    patched={p["path"]:p for p in manifest["sourceCorrections"]}
    if len(patched)!=len(manifest["sourceCorrections"]):raise ValueError("Duplicate integration correction")
    prefix=ROOT/manifest["integrationPath"];checked=0;found=set();baseline=set()
    integration=manifest["integrationPath"].rstrip("/")+"/"
    indexed={}
    for entry in git("ls-files","--stage","-z","--",integration).split(b"\0"):
        if not entry:continue
        info,name=entry.split(b"\t",1);mode,digest,stage=info.decode().split();name=name.decode("utf-8")
        if not name.startswith(integration) or stage!="0" or mode not in ("100644","100755"):raise ValueError("Invalid shared source Git index input")
        relative=name[len(integration):]
        if relative in indexed:raise ValueError("Duplicate shared source Git index input")
        indexed[relative]=mode
    for row in git("ls-tree","-rz","--full-tree",revision).split(b"\0"):
        if not row:continue
        metadata,name=row.split(b"\t",1);mode,kind,expected=metadata.decode().split();relative=name.decode("utf-8");path=prefix/relative
        baseline.add(relative)
        if kind!="blob" or mode not in ("100644","100755") or path.is_symlink():raise ValueError("Unsupported upstream source entry: "+relative)
        verified_mode(path,relative,mode,indexed,windows)
        content=path.read_bytes()
        if relative in patched:
            correction=patched[relative];original=git("cat-file","blob",expected)
            if hashlib.sha256(original).hexdigest()!=correction["originalSha256"]:raise ValueError("Original correction anchor differs: "+relative)
            if hashlib.sha256(content).hexdigest()!=correction["integratedSha256"]:raise ValueError("Integrated correction differs: "+relative)
            found.add(relative)
        elif hashlib.sha1(b"blob "+str(len(content)).encode()+b"\0"+content).hexdigest()!=expected:raise ValueError("Unexpected shared source change: "+relative)
        checked+=1
    if found!=set(patched):raise ValueError("Correction is absent from immutable baseline")
    # New shared mechanisms are not members of the immutable upstream tree.
    # Their declaration alone cannot bind a build to their actual source bytes.
    additions=manifest.get("sourceAdditions",manifest.get("pro02Integration",{}).get("addedFiles",[]))
    declared=set()
    for addition in additions:
        relative=addition["path"];parts=pathlib.PurePosixPath(relative)
        if parts.is_absolute() or ".." in parts.parts or "\\" in relative or parts.as_posix()!=relative:
            raise ValueError("Invalid shared source addition path: "+relative)
        if relative in declared or relative in baseline:raise ValueError("Duplicate or upstream source addition: "+relative)
        declared.add(relative);path=prefix/relative
        if path.is_symlink() or not path.is_file() or not path.resolve().is_relative_to(prefix.resolve()):
            raise ValueError("Missing regular shared source addition: "+relative)
        mode=addition.get("mode","100644")
        if mode not in ("100644","100755"):raise ValueError("Changed shared source addition executable mode: "+relative)
        verified_mode(path,relative,mode,indexed,windows)
        if hashlib.sha256(path.read_bytes()).hexdigest()!=addition["integratedSha256"]:
            raise ValueError("Shared source addition differs: "+relative)
    # Build inputs tracked alongside the reference must be either original
    # files or explicitly bound additions. Generated, ignored build caches are
    # not source entries and do not weaken either byte-level verification.
    tracked=set(indexed)
    if tracked!=baseline|declared:raise ValueError("Unrecorded or missing tracked shared sources: "+str(sorted(tracked^(baseline|declared))))
    for ref in ("refs/remotes/origin/upstream/asterion-files-wp09-20261212","refs/heads/upstream/asterion-files-wp09-20261212"):
        observed=subprocess.run(["git","-C",str(ROOT),"rev-parse","--verify",ref],text=True,capture_output=True)
        if observed.returncode==0 and observed.stdout.strip()!=revision:raise ValueError("Immutable upstream reference was moved: "+ref)
    return {"ok":True,"upstreamRevision":revision,"upstreamTree":actual_tree,"checkedFiles":checked,"explicitCorrections":len(found),"explicitAdditions":len(declared),"integrationManifestSha256":hashlib.sha256(raw).hexdigest()}
if __name__=="__main__":
    argparse.ArgumentParser(description=__doc__).parse_args();print(json.dumps(verify(),sort_keys=True))
