#!/usr/bin/env python3
"""Materialize exact tracked blob bytes in a clean, explicitly selected checkout.

Windows Git may retain CRLF working bytes even after checkout configuration is
changed. This restores only tracked regular files whose raw bytes differ from
the exact index blob, after verifying the requested clean source revision.
No source changes, credentials, signing, or device operation are performed.
"""
import argparse,hashlib,os,pathlib,re,stat,subprocess,tempfile
def git(root,*args):
    return subprocess.check_output(["git","-C",str(root),*args])
def blob_bytes(data):
    return hashlib.sha1(b"blob "+str(len(data)).encode()+b"\0"+data).hexdigest()
def raw_blob(path):
    size=path.stat().st_size;h=hashlib.sha1(b"blob "+str(size).encode()+b"\0")
    with path.open("rb")as f:
        for chunk in iter(lambda:f.read(1<<20),b""):h.update(chunk)
    return h.hexdigest()
def materialize(root,revision):
    root=pathlib.Path(root).resolve()
    if not re.fullmatch("[a-f0-9]{40}",revision):raise ValueError("Exact source revision required")
    if git(root,"rev-parse","HEAD").decode().strip()!=revision or git(root,"status","--porcelain","--untracked-files=normal").strip():raise ValueError("Only a clean exact source checkout may be materialized")
    tree=git(root,"rev-parse","HEAD^{tree}").decode().strip()
    if git(root,"write-tree").decode().strip()!=tree:raise ValueError("Source index differs from the requested tree")
    rows=[];seen=set()
    for entry in git(root,"ls-files","--stage","-z").split(b"\0"):
        if not entry:continue
        info,name=entry.split(b"\t",1);mode,digest,stage=info.decode().split();rel=pathlib.PurePosixPath(name.decode("utf-8"))
        if mode not in ("100644","100755") or stage!="0" or rel.is_absolute() or ".." in rel.parts or "\\" in str(rel) or rel in seen:raise ValueError("Unsupported or noncanonical tracked source")
        seen.add(rel);path=root.joinpath(*rel.parts)
        if path.is_symlink() or not path.is_file() or not path.resolve().is_relative_to(root):raise ValueError("Tracked source is not a regular checkout file")
        rows.append((path,digest))
    changed=0
    with subprocess.Popen(["git","-C",str(root),"cat-file","--batch"],stdin=subprocess.PIPE,stdout=subprocess.PIPE)as batch:
        for path,digest in rows:
            if raw_blob(path)==digest:continue
            batch.stdin.write(digest.encode()+b"\n");batch.stdin.flush();observed,kind,size=batch.stdout.readline().decode().strip().split()
            if observed!=digest or kind!="blob":raise ValueError("Git returned the wrong source object")
            data=batch.stdout.read(int(size))
            if batch.stdout.read(1)!=b"\n" or blob_bytes(data)!=digest:raise ValueError("Returned source blob bytes failed verification")
            current=path.read_bytes()
            if current.replace(b"\r\n",b"\n")!=data:raise ValueError("Raw mismatch is not exclusively a Git CRLF conversion: "+str(path.relative_to(root)))
            mode=stat.S_IMODE(path.stat().st_mode);temp=None
            try:
                with tempfile.NamedTemporaryFile(dir=path.parent,prefix=".exact-source-",delete=False)as f:
                    temp=pathlib.Path(f.name);f.write(data);f.flush();os.fsync(f.fileno())
                if os.name!="nt":temp.chmod(mode)
                os.replace(temp,path)
            finally:
                if temp is not None and temp.exists():temp.unlink()
            if raw_blob(path)!=digest:raise ValueError("Working source bytes still differ")
            changed+=1
        batch.stdin.close()
        if batch.wait()!=0:raise ValueError("Git object stream failed")
    if any(raw_blob(path)!=digest for path,digest in rows):raise ValueError("Exact source verification failed")
    # The local conversion configuration and index stat data are refreshed only
    # after every tracked working byte independently matches its original blob.
    # Re-staging the identical tracked blobs must preserve the exact index tree.
    if changed:
        git(root,"config","--local","core.autocrlf","false");git(root,"config","--local","core.eol","lf")
        git(root,"add","-u","--",".")
    if git(root,"write-tree").decode().strip()!=tree or git(root,"rev-parse","HEAD").decode().strip()!=revision or git(root,"status","--porcelain","--untracked-files=normal").strip():raise ValueError("Exact source checkout or index changed during materialization")
    return {"ok":True,"revision":revision,"trackedFiles":len(rows),"materializedFiles":changed,"allRawWorkingBlobsMatch":True}
if __name__=="__main__":
    import json
    p=argparse.ArgumentParser(description=__doc__);p.add_argument("--root",type=pathlib.Path,required=True);p.add_argument("--revision",required=True);a=p.parse_args()
    print(json.dumps(materialize(a.root,a.revision),sort_keys=True))
