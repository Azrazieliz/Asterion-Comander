#!/usr/bin/env python3
"""Original lexical candidate inventory for contextual shared-concept fit."""
import argparse,collections,hashlib,json,pathlib,zipfile
PIN="126d271824ccfb57a991bbdfdf4d73b2662bda54b461a010b1aed83eb2a04597"
def norm(s):return " ".join(s.lower().replace("_"," ").split())
def main():
 p=argparse.ArgumentParser();p.add_argument("archive",type=pathlib.Path);p.add_argument("output",type=pathlib.Path);a=p.parse_args()
 if hashlib.sha256(a.archive.read_bytes()).hexdigest()!=PIN:raise SystemExit("original lexical identity changed")
 rows=collections.defaultdict(dict)
 with zipfile.ZipFile(a.archive) as z:
  for name in sorted(z.namelist()):
   if not name.rsplit("/",1)[-1].startswith("entries-") or not name.endswith(".json"):continue
   for lemma,entry in json.loads(z.read(name)).items():
    for pos,value in entry.items():
     if pos not in ("v","n","a","s","r") or not isinstance(value,dict):continue
     pos="a" if pos=="s" else pos
     key=norm(lemma)+"\x1f"+pos
     for i,sense in enumerate(value.get("sense",[])):
      if "synset" in sense:rows[key][sense["synset"]]=min(i,rows[key].get(sense["synset"],i))
 a.output.write_text(json.dumps(rows,ensure_ascii=False,sort_keys=True,separators=(',',':')));print(len(rows))
if __name__=="__main__":main()
