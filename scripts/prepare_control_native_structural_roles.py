#!/usr/bin/env python3
"""Attach original UD grammatical role observations to exact pre-frozen text rows.

No labels come from the candidate or a hand-written answer. Skip ambiguous
multiword expansions and any record whose original surface cannot be replayed.
A new file is emitted; the original numerical partition remains unchanged.
"""
import argparse, hashlib, json
from pathlib import Path

def sha(raw): return hashlib.sha256(raw).hexdigest()

def observations(path):
    raw=Path(path).read_bytes()
    records={}
    for block in raw.decode('utf-8').split('\n\n'):
        record=text=None; tokens=[]; expansions=set()
        for line in block.splitlines():
            if line.startswith('# sent_id = '): record=line[len('# sent_id = '):]
            elif line.startswith('# text = '): text=line[len('# text = '):]
            elif not line.startswith('#') and line:
                cols=line.split('\t')
                if len(cols)!=10: continue
                tag=cols[0]
                if '-' in tag:
                    a,b=map(int,tag.split('-'));expansions.update(range(a,b+1))
                    tokens.append((None,cols[1],None))
                elif tag.isdigit() and int(tag) not in expansions:
                    tokens.append((int(tag),cols[1],cols[3]+'/'+cols[7] if cols[3]!='_' and cols[7]!='_' else None))
        if record is None or text is None: continue
        at=0; roles=[]
        for number,form,role in tokens:
            while at<len(text) and text[at].isspace(): at+=1
            if not text.startswith(form,at): roles=[]; break
            end=at+len(form)
            if role and number is not None:
                roles.append({'byte_start':len(text[:at].encode()),'byte_end':len(text[:end].encode()),'original_text':form,'role':role})
            at=end
        if at==len(text) or not text[at:].strip():
            if record in records: raise ValueError(f'duplicate original record: {record}')
            records[record]=(text,roles)
    return sha(raw),records

def main():
    p=argparse.ArgumentParser()
    p.add_argument('--rows',required=True,type=Path);p.add_argument('--rows-sha256',required=True)
    p.add_argument('--source',action='append',nargs=3,metavar=('URL','LOCAL_PATH','SHA256'),required=True)
    p.add_argument('--output',required=True,type=Path);a=p.parse_args()
    raw=a.rows.read_bytes()
    if sha(raw)!=a.rows_sha256: raise SystemExit('original partition identity changed')
    rows=json.loads(raw);sources={}
    for url,path,expected in a.source:
        digest,record=observations(path)
        if digest!=expected: raise SystemExit('original annotation source identity changed')
        sources[url]=record
    labels=set(); n=missing=0
    for row in rows:
        identity=row['source'].split('#',1)[0]
        if identity not in sources: raise SystemExit('row lacks exact annotation source')
        known=sources[identity].get(row['record'])
        roles=known[1] if known and known[0]==row['text'] else []
        if not roles: missing+=1
        row['structural_roles']=roles; n+=len(roles);labels.update(x['role'] for x in roles)
    if not n: raise SystemExit('no actual original role observations')
    packed=json.dumps(rows,ensure_ascii=False,separators=(',',':')).encode()
    with a.output.open('xb') as f: f.write(packed)
    print(json.dumps({'schema':'asterion.control.original-structural-source/1','originalTextPartitionSha256':a.rows_sha256,'annotationFiles':[{'source':u,'sha256':s}for u,_,s in a.source],'exactRoleRowsSha256':sha(packed),'originalRows':len(rows),'rowsWithoutExactRoleObservations':missing,'originalRoleTargets':n,'roleClasses':len(labels),'roleLabels':sorted(labels),'candidateActivated':False},ensure_ascii=False))
if __name__=='__main__': main()
