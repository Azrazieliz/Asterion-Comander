#!/usr/bin/env python3
"""Verify the complete immutable WP09 baseline plus explicit Control corrections."""
import argparse
import hashlib
import json
import pathlib
import subprocess
ROOT=pathlib.Path(__file__).resolve().parents[1]
MANIFEST=ROOT/"native/control-intelligence/wp09-integration.json"
def git(*args):return subprocess.check_output(["git","-C",str(ROOT),*args])
def verify():
    raw=MANIFEST.read_bytes();manifest=json.loads(raw);revision=manifest["upstreamRevision"]
    actual_tree=git("rev-parse",revision+"^{tree}").decode().strip()
    if actual_tree!=manifest["upstreamTree"]:raise ValueError("Exact imported WP09 commit/tree mismatch")
    patched={p["path"]:p for p in manifest["sourceCorrections"]}
    if len(patched)!=len(manifest["sourceCorrections"]):raise ValueError("Duplicate integration correction")
    prefix=ROOT/manifest["integrationPath"];checked=0;found=set()
    for row in git("ls-tree","-rz","--full-tree",revision).split(b"\0"):
        if not row:continue
        metadata,name=row.split(b"\t",1);mode,kind,expected=metadata.decode().split();relative=name.decode("utf-8");path=prefix/relative
        if kind!="blob" or mode not in ("100644","100755") or path.is_symlink():raise ValueError("Unsupported upstream source entry: "+relative)
        if (mode=="100755")!=bool(path.stat().st_mode&0o111):raise ValueError("Changed imported source executable mode: "+relative)
        content=path.read_bytes()
        if relative in patched:
            correction=patched[relative];original=git("cat-file","blob",expected)
            if hashlib.sha256(original).hexdigest()!=correction["originalSha256"]:raise ValueError("Original correction anchor differs: "+relative)
            if hashlib.sha256(content).hexdigest()!=correction["integratedSha256"]:raise ValueError("Integrated correction differs: "+relative)
            found.add(relative)
        elif hashlib.sha1(b"blob "+str(len(content)).encode()+b"\0"+content).hexdigest()!=expected:raise ValueError("Unexpected shared source change: "+relative)
        checked+=1
    if found!=set(patched):raise ValueError("Correction is absent from immutable baseline")
    for ref in ("refs/remotes/origin/upstream/asterion-files-wp09-20261212","refs/heads/upstream/asterion-files-wp09-20261212"):
        observed=subprocess.run(["git","-C",str(ROOT),"rev-parse","--verify",ref],text=True,capture_output=True)
        if observed.returncode==0 and observed.stdout.strip()!=revision:raise ValueError("Immutable upstream reference was moved: "+ref)
    return {"ok":True,"upstreamRevision":revision,"upstreamTree":actual_tree,"checkedFiles":checked,"explicitCorrections":len(found),"integrationManifestSha256":hashlib.sha256(raw).hexdigest()}
if __name__=="__main__":
    argparse.ArgumentParser(description=__doc__).parse_args();print(json.dumps(verify(),sort_keys=True))
