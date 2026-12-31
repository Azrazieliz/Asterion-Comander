#!/usr/bin/env python3
"""Extend independently sourced conversation with original OASST2 trees.
The whole OASST1 tree inventory, prior acquired and selection cohorts, and
exact target/prefix overlap are excluded. Both training and future selection
are assigned before model execution, with no protected evaluation answers.
"""
import argparse,collections,hashlib,json,pathlib,sys
import pyarrow.parquet as pq
from build_public_dialogue_corpus import eligible,parent_chain,exact_prefix,section,original_inventory,sha_bytes,sha_text,TRAIN_PIN,COLUMNS

REV='179dd21fc55192153d94adb0e0ce8f69e222bf75'
PIN='9638227b41b0a4fb69afa5d5c4b52e3fb6abfd56c9870d81bae32c9981e769b1'
PATH='data/train-00000-of-00001-88ba0162028a73fc.parquet'

def file_pin(path):
    with path.open('rb') as f:return hashlib.file_digest(f,'sha256').hexdigest()

def records(folder):
    manifest=folder/'manifest.json'; raw=manifest.read_bytes(); j=json.loads(raw); out=[]
    for key in ('fit','selection'):
        data=(folder/(key+'.json')).read_bytes()
        if sha_bytes(data)!=j['partitions'][key]['sha256']:raise ValueError('prior source inventory changed')
        out.extend(json.loads(data))
    return out,sha_bytes(raw)

def main():
    p=argparse.ArgumentParser();p.add_argument('source',type=pathlib.Path);p.add_argument('previous_public_source',type=pathlib.Path);p.add_argument('output',type=pathlib.Path);p.add_argument('--prior-study',type=pathlib.Path,action='append',required=True);p.add_argument('--languages',nargs='+',default=['en','fr','de','ja']);p.add_argument('--target-bytes',type=int,required=True);p.add_argument('--prefix-bytes',type=int,default=16384);a=p.parse_args()
    if a.target_bytes<=0 or a.prefix_bytes<=0:raise ValueError('positive physical acquisition grant required')
    if file_pin(a.source)!=PIN or file_pin(a.previous_public_source)!=TRAIN_PIN:raise ValueError('original public source identity changed')
    old=pq.read_table(a.previous_public_source,columns=['message_tree_id','message_id']).to_pylist();trees={r['message_tree_id'] for r in old};messages_seen={r['message_id'] for r in old};del old
    known=set();groups=set();prior=[]
    for f in a.prior_study:
        rows,pin=records(f);prior.append(pin)
        for row in rows:known.update(original_inventory(row));groups.add(row['source'])
    data=pq.read_table(a.source,columns=COLUMNS).to_pylist();messages={r['message_id']:r for r in data}
    if len(messages)!=len(data):raise ValueError('duplicate original message ID')
    candidate=collections.defaultdict(list);counts=collections.Counter();lengths=collections.Counter()
    for r in data:
        tree=r['message_tree_id']; mid=r['message_id']
        if tree in trees or mid in messages_seen:counts['prior-public-source-tree-or-message']+=1;continue
        if not tree or not eligible(r) or r['role']!='assistant' or r['lang'] not in a.languages:continue
        chain=parent_chain(r,messages)
        if not chain or any(x['message_id'] in messages_seen for x in chain):counts['unavailable-original-parent-chain']+=1;continue
        source='oasst2:'+REV+':'+tree
        if source in groups:counts['prior-study-group']+=1;continue
        prefix=exact_prefix(chain,a.prefix_bytes)+'\n[assistant]\n'; row={'source':source,'record':mid,'prefix':prefix,'text':r['text'],'language':r['lang'],'context_kind':('public-human-original-multiturn-conversation' if len(chain)>1 else 'public-human-original-dialogue')+'|matched-current-role-baseline/1'}
        # Bind the actual latest user message from the observed source chain.
        # A marker-looking string inside source text cannot invent a boundary.
        current=section(chain[-1])+'\n[assistant]\n'
        if len(chain)>1 and chain[-1]['role']=='prompter' and prefix.endswith(current) and len(prefix)>len(current):
            at=len(prefix[:-len(current)].encode('utf-8'));row['record']=mid+'#original-history-boundary:'+str(at)
            row['context_kind']=row['context_kind'].replace('|matched-current-role-baseline/1','|original-history-current-boundary/1|matched-current-role-baseline/1')
        if original_inventory(row)&known:counts['exact-original-prior-inventory-overlap']+=1;continue
        candidate[source].append((len(chain),row));lengths[len(chain)]+=1
    # Prefer retaining source groups containing genuine continued exchanges.
    # Within each depth tier use immutable source identity, not model score.
    ordered=sorted(candidate,key=lambda source:(-int(any(n>=3 for n,_ in candidate[source])),sha_text(source)))
    output={'fit':[],'selection':[]};cost={'fit':0,'selection':0};budget={'fit':a.target_bytes,'selection':max(1,a.target_bytes//8)};deferred={'fit':[],'selection':[]}
    for part in ('fit','selection'):
        seen=set(); other=known if part=='fit' else known|{key for row in output['fit'] for key in original_inventory(row)}
        for source in ordered:
            assign='selection' if int(sha_text(source)[:8],16)%9==0 else 'fit'
            if assign!=part:continue
            rows=[]
            for depth,row in candidate[source]:
                inv=original_inventory(row); exact=sha_text(row['prefix']+'\0'+row['text'])
                if inv&other or exact in seen:counts['exact-cross-cohort-or-record-overlap']+=1;continue
                seen.add(exact);rows.append(row)
            n=sum(len(row['text'].encode()) for row in rows)
            if not rows:continue
            if cost[part]+n>budget[part]:deferred[part].append(source);continue
            cost[part]+=n;output[part].extend(rows)
        # Deterministic original record interleaving across source domains.
        output[part].sort(key=lambda row:sha_text(row['source']+'|'+row['record'].split('#original-history-boundary:',1)[0]))
    assert {r['source'] for r in output['fit']}.isdisjoint(r['source'] for r in output['selection'])
    a.output.mkdir(exist_ok=False);parts={}
    for part,rows in output.items():
        raw=json.dumps(rows,ensure_ascii=False,separators=(',',':')).encode();(a.output/(part+'.json')).write_bytes(raw)
        parts[part]={'sha256':sha_bytes(raw),'rows':len(rows),'targetBytes':cost[part],'sourceTrees':len(set(r['source'] for r in rows)),'multiTurnRows':sum('multiturn' in r['context_kind'] for r in rows),'actualOriginalHistoryBoundaries':sum('|original-history-current-boundary/1|' in r['context_kind'] for r in rows),'languages':dict(collections.Counter(r['language'] for r in rows)),'deferredSourceGroups':len(deferred[part])}
    manifest={'schema':'asterion.control.original-human-conversation-extension/1','sources':[{'dataset':'OpenAssistant/oasst2','revision':REV,'license':'Apache-2.0','officialTrainingFile':PATH,'sourceSha256':PIN},{'dataset':'OpenAssistant/oasst1','role':'source-tree-and-message-identity-exclusion-only','sourceSha256':TRAIN_PIN}],'priorStudyManifestSha256':prior,'actualAllOriginalPriorPublicTreesExcluded':True,'actualExactPriorSourceAndTextExcluded':True,'actualHumanOriginalOnly':True,'actualHistoryBoundariesFromOriginalParentMessages':True,'actualPublisherValidationNotOpened':True,'actualProtectedEvaluationNotOpened':True,'actualSourceIndependentSelectionFrozen':True,'originalCandidateTurnDepths':dict(lengths),'excluded':dict(counts),'partitions':parts}
    (a.output/'manifest.json').write_text(json.dumps(manifest,indent=2));(a.output/'deferred-source-identities.json').write_text(json.dumps(deferred));print(json.dumps(manifest,indent=2))
if __name__=='__main__':main()
