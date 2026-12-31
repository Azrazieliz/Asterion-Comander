#!/usr/bin/env python3
"""Original Tatoeba human translation pairs: source-connected partitioning.
No external model-generated translations or publisher evaluation files. The
parallel relation is explicit source metadata, not a fabricated conversation.
"""
import argparse,collections,hashlib,json,pathlib,struct,zipfile
V='v2026-07-08';PIN='aa84650ff529e8debe094596eba6437af28d087605a5aa97c2e2a5c33bf18698';H=lambda b:hashlib.sha256(b).hexdigest();S=lambda s:H(s.encode('utf-8'))

def inventory(row):
 a,b=row['prefix'].encode(),row['text'].encode();return {H(a),H(b),H(struct.pack('<Q',len(a))+a+struct.pack('<Q',len(b))+b)}

def pairs(z):
 with z.open('Tatoeba.en-fr.en')as a,z.open('Tatoeba.en-fr.fr')as b:
  for i,(x,y)in enumerate(zip(a,b,strict=True),1):
   en=x.decode('utf-8').rstrip('\r\n');fr=y.decode('utf-8').rstrip('\r\n');
   if en.strip()and fr.strip():yield i,en,fr,S(en),S(fr)

def main():
 p=argparse.ArgumentParser(description=__doc__);p.add_argument('source',type=pathlib.Path);p.add_argument('output',type=pathlib.Path);p.add_argument('--fit-target-bytes',type=int,required=True);p.add_argument('--selection-target-bytes',type=int,required=True);p.add_argument('--prior-study',type=pathlib.Path,action='append',default=[]);a=p.parse_args();assert min(a.fit_target_bytes,a.selection_target_bytes)>0 and hashlib.file_digest(a.source.open('rb'),'sha256').hexdigest()==PIN
 prior=set();previous=set();manifests=[]
 for study in a.prior_study:
  raw=(study/'manifest.json').read_bytes();m=json.loads(raw);manifests.append(H(raw))
  for part in ('fit','selection'):
   data=(study/(part+'.json')).read_bytes();assert H(data)==m['partitions'][part]['sha256']
   for r in json.loads(data):prior.update(inventory(r));previous.add(r['source'])
 with zipfile.ZipFile(a.source)as z:
  parent={}
  def find(x):
   root=parent.setdefault(x,x)
   while parent[root]!=root:root=parent[root]
   while parent[x]!=x:old=parent[x];parent[x]=root;x=old
   return root
  def join(x,y):
   a,b=find(x),find(y)
   if a!=b:parent[max(a,b)]=min(a,b)
  for _,_,_,x,y in pairs(z):join(x,y)
  catalog=collections.defaultdict(list);excluded=collections.Counter();original=0
  # Hash connected components, not individual aligned sentences. Opposite
  # translations and alternate translations cannot cross fitting/selection.
  for i,en,fr,x,y in pairs(z):
   original+=1;group=find(x);source='tatoeba-en-fr:'+V+':'+group
   if source in previous or x in prior or y in prior:excluded['prior_exact_content_or_component']+=1;continue
   rank=S(group+'|'+str(i));part='selection'if int(S(group)[:8],16)%11==0 else 'fit';catalog[part].append((rank,i,en,fr,source))
  attrs={k:H(z.read(k))for k in ('README','LICENSE')}
  a.output.mkdir(exist_ok=False);(a.output/'SOURCE-README').write_bytes(z.read('README'));(a.output/'SOURCE-LICENSE').write_bytes(z.read('LICENSE'))
 partitions={};seen=set(prior);groups={}
 for part,limit in [('fit',a.fit_target_bytes),('selection',a.selection_target_bytes)]:
  admitted=[];extent=0;local=set();actual_groups=set()
  for _,i,en,fr,source in sorted(catalog[part],key=lambda r:r[0]):
   cost=len(en.encode())+len(fr.encode());
   if extent+cost>limit:continue
   rows=[]
   for lang,original_lang,original,target in [('fr','en',en,fr),('en','fr',fr,en)]:
    prefix='\n[parallel-source:'+original_lang+']\n'+original+'\n[parallel-target:'+lang+']\n[assistant]\n'
    rows.append({'source':source,'record':str(i)+':'+original_lang+'-'+lang,'prefix':prefix,'text':target,'language':lang,'context_kind':'human-original-parallel-sentence|parallel-original-context/1|matched-current-role-baseline/1'})
   keys=set.union(*(inventory(r)for r in rows));dupe=S(en+'\0'+fr)
   if keys&seen or dupe in local:excluded['exact_partition_or_pair_overlap']+=1;continue
   admitted.extend(rows);extent+=cost;local.add(dupe);actual_groups.add(source)
  for r in admitted:seen.update(inventory(r))
  groups[part]=actual_groups;raw=json.dumps(admitted,ensure_ascii=False,separators=(',',':')).encode();(a.output/(part+'.json')).write_bytes(raw)
  partitions[part]={'sha256':H(raw),'rows':len(admitted),'targetBytes':extent,'sourceTrees':len(actual_groups),'languages':dict(collections.Counter(r['language']for r in admitted))}
 assert groups['fit'].isdisjoint(groups['selection'])and all(partitions[k]['rows'] for k in partitions)
 manifest={'schema':'asterion.control.original-bilingual-context-acquisition/1','originalSource':'https://object.pouta.csc.fi/OPUS-Tatoeba/'+V+'/moses/en-fr.txt.zip','originalSourceSha256':PIN,'publisher':'Tatoeba community; OPUS, J. Tiedemann 2012','license':'CC-BY 2.0 FR','sourceAttributionFiles':attrs,'originalAlignedPairs':original,'priorStudyManifestSha256':manifests,'partitions':partitions,'exactOriginalConnectedComponentsDisjoint':True,'actualPublisherEvaluationPartitionsOpened':False,'actualPriorEvaluationOutcomesOpened':False,'actualHumanTranslationPairNotInventedConversation':True,'actualOriginalAlignmentNotGeneralConversationCompetence':True,'excluded':dict(excluded)}
 (a.output/'manifest.json').write_text(json.dumps(manifest,ensure_ascii=False,indent=2));print(json.dumps(manifest,ensure_ascii=False,indent=2))

if __name__=='__main__':main()
