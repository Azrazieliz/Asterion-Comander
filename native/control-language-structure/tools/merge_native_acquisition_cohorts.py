#!/usr/bin/env python3
"""Merge only exact, prepartitioned original native learning cohorts.

Whole source groups remain intact. Byte-proportional deterministic interleaving
avoids long monolingual/domain runs without duplicating examples or looking at
evaluation outcomes. Prior studies participate only in overlap validation.
"""
import argparse, collections, hashlib, heapq, json, pathlib, struct
from fractions import Fraction
H=lambda b:hashlib.sha256(b).hexdigest()

def inventory(row):
    prefix,target=row['prefix'].encode(),row['text'].encode()
    result={H(target),H(struct.pack('<Q',len(prefix))+prefix+struct.pack('<Q',len(target))+target)}
    for marker in ('\n[assistant]\n','\n[owner-language]\n'):
        if row['prefix'].endswith(marker):
            if row['prefix'][:-len(marker)].strip():result.add(H(prefix))
            break
    return result

def load(folder):
    raw=(folder/'manifest.json').read_bytes();manifest=json.loads(raw);partitions={}
    for part in ('fit','selection'):
        blob=(folder/(part+'.json')).read_bytes()
        if H(blob)!=manifest['partitions'][part]['sha256']:raise ValueError('source cohort changed: '+str(folder))
        partitions[part]=json.loads(blob)
    return H(raw),partitions

def interleave(rows,seed):
    groups=collections.defaultdict(list)
    for row in rows:groups[row['source']].append(row)
    bins=collections.defaultdict(list)
    for source,group in groups.items():
        langs=collections.Counter()
        for row in group:langs[row['language']]+=len(row['text'].encode())
        key=min(langs,key=lambda x:(-langs[x],x));weight=sum(langs.values())
        bins[key].append((H((seed+'|'+source).encode()),weight,group))
    queues={k:sorted(v) for k,v in bins.items()}
    total={k:sum(r[1] for r in v) for k,v in queues.items()}
    heap=[];position={};covered={}
    for k,queue in queues.items():
        if total[k]<=0:raise ValueError('empty source group extent')
        position[k]=0;covered[k]=0
        heapq.heappush(heap,(Fraction(queue[0][1],2*total[k]),k))
    result=[]
    while heap:
        _,k=heapq.heappop(heap);i=position[k];_,weight,group=queues[k][i]
        result.extend(group);covered[k]+=weight;i+=1;position[k]=i
        if i<len(queues[k]):
            heapq.heappush(heap,(Fraction(2*covered[k]+queues[k][i][1],2*total[k]),k))
    if len(result)!=len(rows):raise ValueError('source rows lost')
    return result

def main():
    p=argparse.ArgumentParser();p.add_argument('--prior',type=pathlib.Path,action='append',default=[])
    p.add_argument('--cohort',type=pathlib.Path,action='append',required=True)
    p.add_argument('--out',type=pathlib.Path,required=True);a=p.parse_args()
    prior_ids=set();prior_text=set();prior_pins=[];new_pins=[];fresh={'fit':[],'selection':[]}
    def inspect(parts):
        groups={part:{r['source'] for r in rows} for part,rows in parts.items()}
        texts={part:set().union(*(inventory(r) for r in rows)) for part,rows in parts.items()}
        if groups['fit']&groups['selection'] or texts['fit']&texts['selection']:raise ValueError('cross partition source or text leakage')
        union=groups['fit']|groups['selection'];content=texts['fit']|texts['selection']
        if union&prior_ids or content&prior_text:raise ValueError('prior or cross cohort source identity collision')
        prior_ids.update(union);prior_text.update(content)
    for folder in a.prior:
        pin,parts=load(folder);inspect(parts);prior_pins.append(pin)
    for folder in a.cohort:
        pin,parts=load(folder);inspect(parts);new_pins.append(pin)
        for part,rows in parts.items():fresh[part].extend(rows)
    seed=H('|'.join(new_pins).encode())
    a.out.mkdir(parents=True,exist_ok=False)
    manifest={'schema':'asterion.control.native-original-cohort-mixture/1','originalPriorManifestSha256':prior_pins,'originalFreshManifestSha256':new_pins,'actualGroupAndExactTextDisjoint':True,'actualSelectionAssignmentUnchanged':True,'actualSelectionOutcomesOpened':False,'actualDeterministicSourceGroupByteInterleaving':True,'partitions':{}}
    for part,rows in fresh.items():
        result=interleave(rows,seed+'|'+part)
        blob=json.dumps(result,ensure_ascii=False,separators=(',',':')).encode();(a.out/(part+'.json')).write_bytes(blob)
        manifest['partitions'][part]={'sha256':H(blob),'rows':len(result),'sourceTrees':len({r['source'] for r in result}),'targetBytes':sum(len(r['text'].encode()) for r in result),'languages':dict(collections.Counter(r['language'] for r in result))}
    (a.out/'manifest.json').write_text(json.dumps(manifest,ensure_ascii=False,indent=2)+'\n')
    print(json.dumps(manifest,indent=2))
if __name__=='__main__':main()
