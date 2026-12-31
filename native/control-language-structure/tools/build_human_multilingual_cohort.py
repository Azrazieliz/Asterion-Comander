#!/usr/bin/env python3
"""Original human multilingual instruction and conversation sources.
No external model-generated reannotations, persona/demographic records, or
publisher evaluation/test files are admitted. Source/author identity is used
for independent partition assignment, never as a personal profile feature.
"""
import argparse,collections,hashlib,json,pathlib,re,struct,subprocess
import pyarrow.parquet as pq

AYA_REV='f9ea04583f02a8f86404ff6c58bf75fe637df8a2';AYA_SHA='51baa85043b569ba117f41516b32d1b0e4e2647fb203a08933f98a556fb1fb06'
RPC_REV='28d0b6b3865b29cabc26c230a2db37cdf315e937';CLAIRE_REV='a3bc5bb4799533dd748512e181475007a3bb4331'
LANG={'eng':'en','fra':'fr','deu':'de','jpn':'ja'}
QUOTAS={'aya:en':(393216,49152),'aya:fr':(524288,65536),'aya:de':(98304,12288),'aya:ja':(786432,98304),'real-persona:ja':(393216,65536),'claire:fr':(262144,49152)}
H=lambda b:hashlib.sha256(b).hexdigest()
S=lambda x:H(x.encode('utf-8'))

def inventory(row):
 a,b=row['prefix'].encode(),row['text'].encode(); keys={H(b),H(struct.pack('<Q',len(a))+a+struct.pack('<Q',len(b))+b)}
 for marker in ('\n[assistant]\n','\n[owner-language]\n'):
  if row['prefix'].endswith(marker):
   if row['prefix'][:-len(marker)].strip():keys.add(H(a))
   break
 return keys

def marker_prefix(history,role,budget):
 marker='\n[assistant]\n' if role=='assistant' else '\n[owner-language]\n'
 chosen=marker
 for speaker,text in reversed(history):
  part='\n['+speaker+']\n'+text+'\n'
  if len((part+chosen).encode('utf-8'))>budget:break
  chosen=part+chosen
 return chosen

def row(source,record,text,prefix,language,kind):
 return {'source':source,'record':record,'text':text,'prefix':prefix,'language':language,'context_kind':kind+'|matched-current-role-baseline/1'}

def verified_prior(studies):
 known=set();groups=set();pins=[]
 for folder in studies:
  raw=(folder/'manifest.json').read_bytes();m=json.loads(raw);pins.append(H(raw))
  for part in ('fit','selection'):
   data=(folder/(part+'.json')).read_bytes();assert H(data)==m['partitions'][part]['sha256']
   for r in json.loads(data):known.update(inventory(r));groups.add(r["source"])
 return known,groups,pins

def aya(root,catalog,excluded,prior_groups):
 path=root/'aya-original-train-f9ea0458.parquet';assert hashlib.file_digest(path.open('rb'),'sha256').hexdigest()==AYA_SHA
 columns=['inputs','targets','language_code','annotation_type','user_id']
 for i,r in enumerate(r for batch in pq.ParquetFile(path).iter_batches(batch_size=1024,columns=columns) for r in batch.to_pylist()):
  if r['annotation_type']!='original-annotations' or r['language_code'] not in LANG:continue
  q,t=r['inputs'],r['targets'];author=r['user_id']
  if not isinstance(q,str)or not isinstance(t,str)or not q.strip()or not t.strip()or not isinstance(author,str):excluded['unavailable-original-prompt-completion']+=1;continue
  if len(q.encode())>8192 or len(t.encode())>32768:excluded['deferred-longer-original-prompt-completion']+=1;continue
  language=LANG[r['language_code']];group=S(AYA_REV+'|'+author);source='aya:'+AYA_REV+':'+group
  if source in prior_groups:excluded['prior_original_author_group']+=1;continue
  part='selection'if int(group[:8],16)%11==0 else 'fit';prefix='\n[user]\n'+q+'\n\n[assistant]\n'
  value=row(source,str(i)+':'+S(q+'\0'+t),t,prefix,language,'public-human-original-instruction')
  catalog[('aya:'+language,part)][source].append(value)

def japanese(root,catalog,excluded,prior_groups):
 folder=root/'real-persona-chat-original-28d0b6b';assert subprocess.check_output(['git','rev-parse','HEAD'],cwd=folder,text=True).strip()==RPC_REV
 for path in sorted((folder/'real_persona_chat/dialogues').glob('*.json')):
  raw=path.read_bytes();data=json.loads(raw);people=data.get('interlocutors',[]);turns=data.get('utterances',[])
  if len(people)!=2 or len(set(people))!=2 or not turns:excluded['invalid-original-dialogue-shape']+=1;continue
  flags=[int(S(RPC_REV+'|'+x)[:8],16)%5==0 for x in people]
  if flags[0]!=flags[1]:excluded['deferred-cross-author-partition-dialogue']+=1;continue
  part='selection'if flags[0]else 'fit';key=str(data['dialogue_id']);target=people[int(S(key)[:8],16)%2];source='real-persona:'+RPC_REV+':'+key+':'+H(raw)
  if source in prior_groups:excluded['prior_original_dialogue_group']+=1;continue
  history=[]
  for i,t in enumerate(turns):
   who=t.get('interlocutor_id');text=t.get('text')
   if who not in people or not isinstance(text,str)or not text.strip():continue
   role='assistant'if who==target else 'user';prefix=marker_prefix(history,role,4096)
   if role=='assistant'and history:
    value=row(source,str(t.get('utterance_id',i)),text,prefix,'ja','public-human-original-dialogue');catalog[('real-persona:ja',part)][source].append(value)
   history.append((role,text))

def french(root,catalog,excluded,prior_groups):
 marker=re.compile(r'^\[([^\]]+?):\]\s?(.*)$')
 for path in sorted(root.glob('claire-french-*-train-a3bc5bb4.txt')):
  raw=path.read_bytes();pin=H(raw)
  # The publisher defines an original paragraph as a dialogue. Adjacent
  # unlabelled lines remain part of the preceding actual speaker turn.
  for idx,paragraph in enumerate(re.split(r'\n\s*\n',raw.decode('utf-8').strip())):
   turns=[]
   for line in paragraph.splitlines():
    m=marker.match(line)
    if m:turns.append((m.group(1),m.group(2)))
    elif turns:turns[-1]=(turns[-1][0],turns[-1][1]+'\n'+line)
   speakers=sorted({who for who,text in turns if text.strip()});
   if len(speakers)<2:excluded['unavailable_original_multispeaker_dialogue']+=1;continue
   original=path.name+':'+str(idx)+':'+S(paragraph);source='claire-fr:'+CLAIRE_REV+':'+S(original);target=speakers[int(S(original)[:8],16)%len(speakers)]
   if source in prior_groups:excluded['prior_original_dialogue_group']+=1;continue
   part='selection'if int(S(original)[8:16],16)%9==0 else 'fit';history=[]
   for i,(who,text) in enumerate(turns):
    if not text.strip():continue
    role='assistant'if who==target else 'user';prefix=marker_prefix(history,role,4096)
    if role=='assistant'and history:catalog[('claire:fr',part)][source].append(row(source,str(i),text,prefix,'fr','public-human-original-speaker-dialogue'))
    history.append((role,text if len(speakers)==2 or role=='assistant' else '['+who+':] '+text))

def choose(catalog,known,excluded,quotas):
 result={'fit':[],'selection':[]};deferred={};fit_inventory=set(known)
 for part in ('fit','selection'):
  other=fit_inventory if part=='selection' else known
  for kind,limits in quotas.items():
   budget=limits[part=='selection'];used=0;selected_count=0;rest=[];seen=set()
   for source,rows in sorted(catalog[(kind,part)].items(),key=lambda x:S(x[0])):
    filtered=[]
    for r in rows:
     inv=inventory(r);identity=S(r['prefix']+'\0'+r['text'])
     if inv&other or identity in seen:excluded['exact_prior_or_cross_partition_collision']+=1;continue
     seen.add(identity);filtered.append(r)
    size=sum(len(r['text'].encode())for r in filtered)
    if not filtered:continue
    if used+size>budget:rest.append(source);continue
    if part=='fit':
     for r in filtered:fit_inventory.update(inventory(r))
    result[part].extend(filtered);used+=size;selected_count+=len(filtered)
   deferred[kind+':'+part]=rest
   print(kind,part,selected_count,used,'deferred groups',len(rest),flush=True)
  # Interleave cohorts and original sources without changing any source turn.
  result[part].sort(key=lambda r:S(r['source']+'|'+r['record']))
 return result,deferred

def main():
 p=argparse.ArgumentParser();p.add_argument('source_root',type=pathlib.Path);p.add_argument('output',type=pathlib.Path);p.add_argument('--prior-study',type=pathlib.Path,action='append',default=[]);p.add_argument('--quota-scale',type=float,default=1.0);a=p.parse_args();assert 0<a.quota_scale<float('inf');quotas={k:tuple(max(1,round(v*a.quota_scale))for v in pair)for k,pair in QUOTAS.items()};a.output.mkdir(exist_ok=False)
 known,prior_groups,pins=verified_prior(a.prior_study);catalog=collections.defaultdict(lambda:collections.defaultdict(list));excluded=collections.Counter();aya(a.source_root,catalog,excluded,prior_groups);japanese(a.source_root,catalog,excluded,prior_groups);french(a.source_root,catalog,excluded,prior_groups);r,deferred=choose(catalog,known,excluded,quotas)
 partitions={}
 for part,rows in r.items():
  raw=json.dumps(rows,ensure_ascii=False,separators=(',',':')).encode();(a.output/(part+'.json')).write_bytes(raw);partitions[part]={'sha256':H(raw),'rows':len(rows),'targetBytes':sum(len(z['text'].encode())for z in rows),'sourceTrees':len(set(z['source']for z in rows)),'languages':dict(collections.Counter(z['language']for z in rows))}
 assert set(x['source']for x in r['fit']).isdisjoint(x['source']for x in r['selection']);assert not prior_groups.intersection(x['source']for part in r.values()for x in part);all_fit=set(known)
 for z in r['fit']:all_fit.update(inventory(z))
 assert all(not(inventory(z)&all_fit)for z in r['selection'])
 provenance={'schema':'asterion.control.original-human-multilingual-cohort/1','sources':[{'dataset':'CohereLabs/aya_dataset','revision':AYA_REV,'license':'Apache-2.0','sourcePin':AYA_SHA,'originalAnnotationsOnly':True},{'dataset':'https://github.com/nu-dialogue/real-persona-chat','revision':RPC_REV,'license':'CC-BY-SA-4.0','dialogueFilesOnly':True,'speakerMetadataUsedOnlyForPartition':True},{'dataset':'OpenLLM-France/Claire-Dialogue-French-CC-BY-SA','revision':CLAIRE_REV,'license':'CC-BY-SA-4.0','actualTrainFiles':json.loads((a.source_root/'additional-human-source-provenance.json').read_text())[1:]}], 'priorStudyManifestSha256':pins,'partitions':partitions,'actualOriginalHumanSourcesOnly':True,'actualPublisherEvaluationPartitionsOpened':False,'actualPriorEvaluationOutcomesOpened':False,'actualSourceAndTextDisjoint':True,'actualPriorSourceGroupExclusion':True,'studyQuotasNotPermanentCapabilityLimits':quotas,'excluded':dict(excluded)}
 (a.output/'manifest.json').write_text(json.dumps(provenance,indent=2,ensure_ascii=False));(a.output/'deferred-source-identities.json').write_text(json.dumps(deferred));print(json.dumps(provenance,indent=2,ensure_ascii=False))

if __name__=='__main__':main()
