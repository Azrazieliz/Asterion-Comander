#!/usr/bin/env python3
"""Shard independently assessed native original-source sense count model."""
import argparse,gzip,hashlib,json,pathlib
def sha(x):return hashlib.sha256(x).hexdigest()
def stable(v):return json.dumps(v,ensure_ascii=False,sort_keys=True,separators=(',',':')).encode()
def main():
 p=argparse.ArgumentParser();p.add_argument("fitted",type=pathlib.Path);p.add_argument("out",type=pathlib.Path);a=p.parse_args();a.out.mkdir(parents=True,exist_ok=True)
 receipt=json.loads((a.fitted/"assessment.json").read_bytes())
 if receipt["independentContextImprovement"] is not True or receipt["heldInputsUsedToFit"] is not False or receipt["heldParametersUpdated"] is not False:raise SystemExit("unqualified contextual candidate")
 source=a.fitted/"original-contextual-sense-counts.json.gz";model=json.loads(gzip.decompress(source.read_bytes()))
 idx={"schema":"asterion.control.original-contextual-sense-bank/1","originalArchiveSha256":receipt["originalArchiveSha256"],"originalCommit":receipt["originalCommit"],"lexicalArchiveSha256":receipt["lexicalArchiveSha256"],"partitionSha256":receipt["partitionSha256"],
      "modelSourceSha256":sha(source.read_bytes()),"assessmentSha256":sha((a.fitted/"assessment.json").read_bytes()),"chosen":receipt["chosen"],"independentContextImprovement":True,"held":[r["correct"] for r in receipt["held"]],"heldTotal":receipt["held"][0]["total"],"lemmaPosClasses":len(model),"rawTextRedistributed":False,"externalModel":False,"buckets":{},"parts":[]}
 buckets=[{} for _ in range(64)]
 for key,row in model.items():buckets[hashlib.sha256(key.encode()).digest()[0]%64][key]=row
 part=bytearray()
 def flush():
  nonlocal part
  if not part:return
  name=f"original-contextual-sense-{len(idx['parts']):03d}.bin"; (a.out/name).write_bytes(part);idx["parts"].append({"file":name,"bytes":len(part),"sha256":sha(part)});part=bytearray()
 for i,rows in enumerate(buckets):
  raw=stable(rows);compressed=gzip.compress(raw,compresslevel=9,mtime=0)
  if len(part)+len(compressed)>950*1024:flush()
  if len(compressed)>950*1024:raise ValueError("sense shard exceeds part")
  idx["buckets"][str(i)]={"part":len(idx["parts"]),"offset":len(part),"bytes":len(compressed),"decodedBytes":len(raw),"sha256":sha(compressed)}
  part.extend(compressed)
 flush();(a.out/"original-contextual-sense-manifest.json").write_bytes(stable(idx))
 (a.out/"original-contextual-sense-parts.rs").write_text("pub(super) static PARTS:&[&[u8]]=&[\n"+"".join(f'    include_bytes!("../assets/{row["file"]}"),\n' for row in idx["parts"])+"];\n")
 print(json.dumps({k:idx[k] for k in ["lemmaPosClasses","held","heldTotal","chosen","parts"]}))
if __name__=="__main__":main()
