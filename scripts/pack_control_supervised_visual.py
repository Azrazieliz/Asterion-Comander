#!/usr/bin/env python3
"""Pack exact original native crop descriptors for native trainable classifier."""
import argparse,pathlib,json,hashlib,numpy as np
p=argparse.ArgumentParser();p.add_argument("--phase",choices=["fit","held"],required=True)
for k in ("out","old","expanded","held"):p.add_argument("--"+k,type=pathlib.Path,required=True)
a=p.parse_args();a.out.mkdir(exist_ok=True,parents=True)
sha=lambda b:hashlib.sha256(b).hexdigest()
def read(p):return json.loads(p.read_text())
def pack(name,sources):
 metadata=[];features=[];source_pins=[]
 classes=read(a.old/"manifest.json")["classIds"]
 for source,key in sources:
  desc=source/(key+"-descriptors.json");npz=source/(key+"-features.npz");rows=read(desc);raw=np.load(npz)
  assert len(rows)==len(raw["pooled"])==len(raw["local"])==len(raw["baselineLogits"])
  assert all(r["baselineClassIds"]==classes for r in rows)
  features.append(np.concatenate([raw["pooled"],raw["local"],raw["baselineLogits"]],axis=1).astype("<f4"))
  metadata.extend(rows);source_pins.append({"descriptorSha256":sha(desc.read_bytes()),"featureSha256":sha(npz.read_bytes())})
 payload=np.concatenate(features,axis=0);assert payload.shape==(len(metadata),780);assert np.isfinite(payload).all()
 packed=a.out/(name+".bin");packed.write_bytes(payload.tobytes())
 meta={"classIds":classes,"rows":[r["rowId"]for r in metadata],"groups":[r["sourceGroup"]for r in metadata],"classIndices":[classes.index(r["classId"])for r in metadata],"packedSha256":sha(packed.read_bytes()),"descriptorSourceSha256":sha(json.dumps(source_pins,sort_keys=True).encode()),"sourcePins":source_pins}
 (a.out/(name+".json")).write_text(json.dumps(meta,sort_keys=True,indent=2)+"\n")
 print(name,len(metadata),len(set(meta["groups"])),meta["packedSha256"],flush=True);return set(meta["groups"])
if a.phase=="fit":
 f=pack("fit",[(a.old,"fit"),(a.expanded,"fit")]);s=pack("selection",[(a.old,"selection"),(a.expanded,"selection")]);assert not(f&s)
else:
 h=pack("held",[(a.held,"held")]);assert not(h&set(read(a.out/"fit.json")["groups"])or h&set(read(a.out/"selection.json")["groups"]))
