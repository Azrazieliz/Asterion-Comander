#!/usr/bin/env python3
"""Deterministically acquire original Open English WordNet 2026 lexical evidence.

No model weights. Preserve original synset and sense IDs, original glosses,
lexical forms, semantic links and source attribution. Example sentences are
excluded from ranking statistics and exported as separate assessment inputs.
"""
import argparse, collections, gzip, hashlib, json, pathlib, re, zipfile

PIN="126d271824ccfb57a991bbdfdf4d73b2662bda54b461a010b1aed83eb2a04597"
BUCKETS=64
PART_LIMIT=960*1024
def sha(data): return hashlib.sha256(data).hexdigest()
def stable(value): return json.dumps(value,ensure_ascii=False,sort_keys=True,separators=(',',':')).encode()
def norm(value): return " ".join(value.lower().replace("_"," ").split())
def terms(values):
    return {t.lower() for value in values for t in re.findall(r"[^\W\d_]+",value,re.UNICODE)}
def bucket(key): return hashlib.sha256(key.encode()).digest()[0] % BUCKETS

def main():
    p=argparse.ArgumentParser()
    p.add_argument("archive",type=pathlib.Path);p.add_argument("out",type=pathlib.Path);p.add_argument("--held",type=pathlib.Path,required=True)
    a=p.parse_args();a.out.mkdir(parents=True,exist_ok=True)
    if sha(a.archive.read_bytes())!=PIN: raise SystemExit("original archive identity changed")
    lexemes=collections.defaultdict(list);synsets={};df=collections.Counter();held=[];files={}
    with zipfile.ZipFile(a.archive) as z:
        for name in sorted(z.namelist()):
            if not name.startswith("src/yaml/") or not name.endswith(".json"):continue
            base=name.rsplit("/",1)[1]
            raw=z.read(name);data=json.loads(raw);files[name]=sha(raw)
            if base.startswith("entries-"):
                for lemma,entry in data.items():
                    for pos,value in entry.items():
                        if not isinstance(value,dict) or not isinstance(value.get("sense"),list):continue
                        for ordinal,sense in enumerate(value["sense"]):
                            sid=sense.get("synset")
                            if not isinstance(sid,str) or not isinstance(sense.get("id"),str):continue
                            row={"lemma":lemma,"pos":pos,"sense":sense["id"],"synset":sid,"originalSenseOrdinal":ordinal,"sourceFile":name}
                            if "subcat" in sense:row["subcat"]=sense["subcat"]
                            for form in [lemma]+[v for v in value.get("form",[]) if isinstance(v,str)]:
                                lexemes[norm(form)].append(row)
                            for example in sense.get("sent",[]):
                                if isinstance(example,str):held.append({"lemma":lemma,"pos":pos,"synset":sid,"sentence":example,"sourceFile":name,"sense":sense["id"]})
            elif base.startswith(("noun.","verb.","adj.","adv.")):
                for sid,entry in data.items():
                    if not isinstance(entry,dict) or not isinstance(entry.get("definition"),list) or not entry.get("partOfSpeech"):continue
                    record={k:v for k,v in entry.items() if k not in ("example","source")}
                    record["sourceFile"]=name
                    if sid in synsets and synsets[sid]!=record:raise ValueError("duplicate original synset "+sid)
                    synsets[sid]=record
                    for t in terms([*record.get("definition",[]),*record.get("members",[])]):df[t]+=1
    # Some original entries may name proper-noun or supplemental source banks.
    # Record every omitted reference rather than inventing a missing concept.
    dangling=sorted({r["synset"] for rows in lexemes.values() for r in rows if r["synset"] not in synsets})
    for key,rows in list(lexemes.items()):
        unique={stable(r):r for r in rows if r["synset"] in synsets};lexemes[key]=[unique[x] for x in sorted(unique)]
    lex={key:{"senses":rows,"documentFrequency":df.get(key,0)} for key,rows in lexemes.items() if rows}
    for key,count in df.items():lex.setdefault(key,{"senses":[],"documentFrequency":count})
    held=[r for r in held if r["synset"] in synsets]
    index={"schema":"asterion.control.original-lexical-source-bank/1","originalArchiveSha256":PIN,"originalSource":"https://en-word.net/static/english-wordnet-2026-json.zip","originalLicense":"CC BY 4.0 and Princeton WordNet license","originalAttribution":"Open English WordNet Team and Princeton WordNet","sourceFiles":files,"lexicalKeys":len(lex),"synsets":len(synsets),"heldOriginalSentences":len(held),"unresolvedOriginalSynsetIds":dangling,"exampleSentencesUsedToRank":False,"externalModel":False,"bucketCount":BUCKETS,"buckets":{},"parts":[]}
    part=bytearray()
    def flush():
        nonlocal part
        if not part:return
        filename=f"original-lexical-bank-{len(index['parts']):03d}.bin"
        (a.out/filename).write_bytes(part);index["parts"].append({"file":filename,"bytes":len(part),"sha256":sha(part)});part=bytearray()
    for kind,values in [("lexemes",lex),("synsets",synsets)]:
        buckets=[{} for _ in range(BUCKETS)]
        for key,value in values.items():buckets[bucket(key)][key]=value
        for i,rows in enumerate(buckets):
            raw=stable(rows);compressed=gzip.compress(raw,compresslevel=9,mtime=0)
            if len(part)+len(compressed)>PART_LIMIT:flush()
            if len(compressed)>PART_LIMIT:raise ValueError("source shard too large")
            index["buckets"][f"{kind}:{i}"]={"part":len(index["parts"]),"offset":len(part),"bytes":len(compressed),"decodedBytes":len(raw),"sha256":sha(compressed)}
            part.extend(compressed)
    flush();(a.out/"original-lexical-bank-manifest.json").write_bytes(stable(index))
    (a.out/"original-lexical-bank-parts.rs").write_text("pub(super) static PARTS:&[&[u8]]=&[\n"+"".join(f'    include_bytes!("../assets/{row["file"]}"),\n' for row in index["parts"])+"];\n")
    a.held.write_bytes(stable(held));print(json.dumps({k:index[k] for k in ["lexicalKeys","synsets","heldOriginalSentences","exampleSentencesUsedToRank","externalModel","parts"]}))
if __name__=="__main__":main()
