#!/usr/bin/env python3
"""Original licensed human spoken French, with exact source-turn identities.
Only the publisher's training file is admitted. No benchmark or model output.
A speaker-role projection identifies dialogue participants, not factual roles
or a claim that a real human was the Asterion assistant.
"""
import argparse,collections,hashlib,json,pathlib,re,struct
H=lambda s:hashlib.sha256(s).hexdigest()
REV='5294111486de50bf55a5d3f56977996a07053ea2';PIN='3185529fc29f752c7a114ba95854b9e71564c996342ab06f826ca9f89d5cefb2';LICENSE='899b1804a12ebc090b96339614eede1b64b686721b650a71430b55b5235f7f79'
def inv(r):
 p,t=r['prefix'].encode(),r['text'].encode();x={H(t),H(struct.pack('<Q',len(p))+p+struct.pack('<Q',len(t))+t)}
 if p.strip():x.add(H(p))
 return x
def source_rows(text):
 groups=collections.defaultdict(list)
 for section in text.split('\n\n'):
  meta=dict((x[2:].split(' = ',1)[0],x.split(' = ',1)[1]) for x in section.splitlines() if x.startswith('# ') and ' = ' in x)
  sid=meta.get('sent_id');body=meta.get('text');
  if not sid or not body or not body.strip():continue
  group=re.sub(r'_\d+(?:bis|ter)?$','',sid);groups[group].append((sid,meta.get('speaker'),body))
 for group,rows in groups.items():
  src='ud-fr-parisstories:'+REV+':'+group
  # Only marked two-speaker passages receive dialogue-role projection.
  speakers={r[1] for r in rows if r[1]};turns=[];current=[];last=None
  def flush():
   nonlocal current,last
   if current:turns.append((current[0][0],current[-1][0],last,'\n'.join(x[2] for x in current)));current=[]
  for row in rows:
   if row[1]!=last or row[1] is None:flush();last=row[1]
   current.append(row)
  flush();history=[]
  for a,z,speaker,target in turns:
   if len(speakers)==2 and speaker and history and all(row[2] for row in history) and history[-1][2]!=speaker:
    sections=[f'\n[{"assistant" if v[2]==speaker else "user"}]\n{v[3]}\n' for v in history];kept=[];size=0
    for part in reversed(sections):
     n=len(part.encode());
     if size+n>16384:break
     kept.insert(0,part);size+=n
    if kept:
     prefix=''.join(kept)+'\n[assistant]\n';kind='original-human-spoken-dialogue-role-projection|matched-current-role-baseline/1';record=f'{a}..{z}'
     if len(kept)>1:
      at=sum(len(x.encode()) for x in kept[:-1]);record+=f'#original-history-boundary:{at}';kind=kind.replace('|matched-current-role-baseline/1','|original-history-current-boundary/1|matched-current-role-baseline/1')
     yield {'source':src,'record':record,'prefix':prefix,'text':target,'language':'fr','context_kind':kind}
   else:
    # The source supplies a text continuation; missing speaker annotation
    # does not justify manufacturing a different person's utterance.
    kept=[];size=0
    for v in reversed(history):
     part=v[3]+'\n';n=len(part.encode())
     if size+n>4096:break
     kept.insert(0,part);size+=n
    yield {'source':src,'record':f'{a}..{z}','prefix':''.join(kept),'text':target,'language':'fr','context_kind':'original-human-spoken-source-continuation'}
   if speaker is None and len(speakers)==2:history=[]
   history.append((a,z,speaker,target))
def main():
 p=argparse.ArgumentParser();p.add_argument('source',type=pathlib.Path);p.add_argument('license',type=pathlib.Path);p.add_argument('output',type=pathlib.Path);p.add_argument('--prior',type=pathlib.Path,action='append',default=[]);a=p.parse_args();raw=a.source.read_bytes();assert H(raw)==PIN and H(a.license.read_bytes())==LICENSE
 known=set();groups=set();pins=[]
 for old in a.prior:
  m=(old/'manifest.json').read_bytes();j=json.loads(m);pins.append(H(m))
  for part in ('fit','selection'):
   blob=(old/(part+'.json')).read_bytes();assert H(blob)==j['partitions'][part]['sha256']
   for r in json.loads(blob):known.update(inv(r));groups.add(r['source'])
 out={'fit':[],'selection':[]};own={'fit':set(),'selection':set()};excluded=0
 # Assign whole recordings before fitting, with no examination of scores.
 for r in source_rows(raw.decode()):
  part='selection' if int(H(r['source'].encode())[:8],16)%9==0 else 'fit';other='fit' if part=='selection' else 'selection';keys=inv(r)
  if r['source'] in groups or keys&(known|own[other]|own[part]):excluded+=1;continue
  own[part].update(keys);out[part].append(r)
 a.output.mkdir(exist_ok=False);parts={}
 for part,rows in out.items():
  data=json.dumps(rows,ensure_ascii=False,separators=(',',':')).encode();(a.output/(part+'.json')).write_bytes(data);parts[part]={'sha256':H(data),'rows':len(rows),'sourceTrees':len({r['source'] for r in rows}),'targetBytes':sum(len(r['text'].encode()) for r in rows),'actualDialogueRows':sum('role-projection' in r['context_kind'] for r in rows),'languages':{'fr':len(rows)}}
 manifest={'schema':'asterion.control.original-human-spoken-language-cohort/1','source':'UniversalDependencies/UD_French-ParisStories','revision':REV,'sourceSha256':PIN,'license':'CC BY-SA 4.0','licenseSha256':LICENSE,'attribution':'Paris Stories: Sylvain Kahane, Bruno Guillaume, Mariam Nakhlé, Vanessa Gaudray-Bouju, Menel Mahamdi, corpus direction Cédric Gendrot, Kim Gerdes, Marine Courtin; Universal Dependencies treebank','sourceUrl':'https://github.com/UniversalDependencies/UD_French-ParisStories/tree/'+REV,'actualOriginalHumanTranscriptsOnly':True,'actualPublisherDevAndTestNotOpened':True,'actualSourceRoleProjectionOnly':True,'priorManifests':pins,'excludedExactOverlaps':excluded,'partitions':parts};(a.output/'manifest.json').write_text(json.dumps(manifest,ensure_ascii=False,indent=2));print(json.dumps(manifest,ensure_ascii=False,indent=2))
if __name__=='__main__':main()
