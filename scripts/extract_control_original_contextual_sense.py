#!/usr/bin/env python3
"""Extract original source annotations into disjoint document partitions.
No original text is redistributed in the resulting fitted model.
"""
import argparse,collections,hashlib,json,pathlib,tarfile,zipfile,yaml
PIN="9315f7bbd0515b7e75dc51c915ab05da736346968d4466f9e93bba9f1eaf5cac"
WN_PIN="126d271824ccfb57a991bbdfdf4d73b2662bda54b461a010b1aed83eb2a04597"
COMMIT="8512d600358e22e383a777d22872b42f4487bcaf"
def sha(b):return hashlib.sha256(b).hexdigest()
def norm(s):return " ".join(s.lower().replace("_"," ").split())
def main():
 p=argparse.ArgumentParser();p.add_argument("archive",type=pathlib.Path);p.add_argument("lexical",type=pathlib.Path);p.add_argument("out",type=pathlib.Path);a=p.parse_args()
 if sha(a.archive.read_bytes())!=PIN or sha(a.lexical.read_bytes())!=WN_PIN:raise SystemExit("original archive identity changed")
 a.out.mkdir(parents=True,exist_ok=True)
 valid=set()
 with zipfile.ZipFile(a.lexical) as z:
  for name in z.namelist():
   if name.rsplit("/",1)[-1].startswith(("noun.","verb.","adj.","adv.")) and name.endswith(".json"):valid.update(json.loads(z.read(name)))
 with tarfile.open(a.archive) as z:
  docs=collections.defaultdict(list)
  for m in z.getmembers():
   if m.isfile() and "/data/" in m.name and m.name.endswith(".yaml"):
    category=m.name.split("/data/",1)[1].split("/")[0];docs[category].append(m)
  partitions={};counts=collections.Counter();sources={};excluded=collections.Counter()
  handles={k:(a.out/(k+".jsonl")).open("w") for k in ("fit","selection","held")}
  try:
   for category,items in sorted(docs.items()):
    ordered=sorted(items,key=lambda m:sha(("control-source-sense-document-split/1:"+m.name).encode()))
    n=len(ordered);test=max(1,n//10) if n>=3 else 0;selection=max(1,n//10) if n>=3 else 0
    for i,m in enumerate(ordered):
     part="held" if i<test else "selection" if i<test+selection else "fit"
     raw=z.extractfile(m).read();sources[m.name]={"sha256":sha(raw),"partition":part,"category":category};counts[part+":documents"]+=1
     value=yaml.load(raw,Loader=yaml.CSafeLoader)
     for sid,row in value.items():
      if sid=="_meta" or not isinstance(row,dict):continue
      lemmas=row.get("lemmas",[]);spans=row.get("tokens",[]);tags=row.get("pos",[]);text=row.get("text","")
      if not isinstance(text,str) or len(lemmas)!=len(spans) or len(tags)!=len(spans):excluded["alignment"]+=1;continue
      words=[]
      try:
       for x,y in spans:
        if not (0<=x<y<=len(text)):raise ValueError()
        words.append(norm(text[x:y]))
      except (ValueError,TypeError):excluded["span"]+=1;continue
      if any(not isinstance(lemma,str) for lemma in lemmas):excluded["lemma"]+=1;continue
      counts[part+":sentences"]+=1
      for target,key in row.get("oewn_key",[]):
       if not isinstance(key,str) or not key.startswith("oewn-") or not isinstance(target,int) or not 0<=target<len(words):excluded["invalidSense"]+=1;continue
       synset=key[5:]
       if synset not in valid:excluded["notInOriginal2026"]+=1;continue
       pos=synset.rsplit("-",1)[-1];pos="a" if pos=="s" else pos
       if pos not in ("n","v","a","r"):excluded["pos"]+=1;continue
       lemma=norm(lemmas[target])
       if not lemma:excluded["emptyLemma"]+=1;continue
       item={"document":m.name,"sentence":sid,"target":target,"lemma":lemma,"pos":pos,"synset":synset,"words":words}
       handles[part].write(json.dumps(item,ensure_ascii=False,separators=(',',':'))+"\n");counts[part+":senseAnnotations"]+=1
  finally:
   for f in handles.values():f.close()
  license=next(m for m in z.getmembers() if m.name.endswith("/LICENSE.md"))
  (a.out/"original-semcor-LICENSE.md").write_bytes(z.extractfile(license).read())
 manifest={"schema":"asterion.control.original-contextual-sense-partition/1","originalSource":"https://github.com/globalwordnet/semcor","originalCommit":COMMIT,"originalArchiveSha256":PIN,"lexicalArchiveSha256":WN_PIN,"documents":sources,"counts":counts,"excluded":excluded,"partitionBy":"whole source documents within original genre, SHA-256 deterministic order","rawTextRedistributed":False,"externalModel":False}
 (a.out/"source-partitions.json").write_text(json.dumps(manifest,sort_keys=True,indent=2));print(json.dumps({"counts":counts,"excluded":excluded}))
if __name__=="__main__":main()
