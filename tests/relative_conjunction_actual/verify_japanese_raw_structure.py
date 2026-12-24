"""Independent original raw Japanese assessment using the actual native
kernel multilingual structure dispatch, not gold-tokenized parser input.
The frozen public heldout original is supplied by path; no fit updates."""
import argparse,hashlib,json,subprocess
from pathlib import Path
ap=argparse.ArgumentParser();ap.add_argument('kernel',type=Path);ap.add_argument('heldout',type=Path);ap.add_argument('output',type=Path);a=ap.parse_args();a.output.mkdir(parents=True,exist_ok=True)
raw=a.heldout.read_bytes();assert hashlib.sha256(raw).hexdigest()=='3a6465cf0cddd68150218c8c89315f08add2bd6432d4c3505ebca0923d6c979e'
p=subprocess.Popen([str(a.kernel.resolve()),'--host-continuation'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
def request(q):
 p.stdin.write(json.dumps(q,ensure_ascii=False)+'\n');p.stdin.flush();res=json.loads(p.stdout.readline());assert res['ok'],res.get('error');return res['result']
def sample(s):
 lines=s.splitlines();text=next(l[9:] for l in lines if l.startswith('# text = '));tokens=[];offset=0;b=text.encode()
 for l in lines:
  if l.startswith('#') or not l:continue
  cols=l.split('\t');
  if not cols[0].isdigit():continue
  form=cols[1].encode()
  while b[offset:offset+1] in (b' ',b'\t'):offset+=1
  if b[offset:offset+len(form)]!=form:return None
  tokens.append(((offset,offset+len(form)),cols[3],int(cols[6]),cols[7]));offset+=len(form)
 return text,tokens
try:
 status=request({'operation':'cognition.language.general_structure_status'});packs=status['nativeMultilingualPacks']['packs'];assert any(r['language']=='ja' and r['rawSegmentationAcquired'] and not r['generalLanguageQualified'] for r in packs)
 stats=dict(sentences=0,gold=0,predicted=0,matched=0,pos=0,uas=0,las=0,root=0)
 for i,raw_sentence in enumerate(raw.decode().strip().split('\n\n')):
  s=sample(raw_sentence)
  if s is None:continue
  text,tokens=s;b=text.encode();result=request({'operation':'cognition.language.general_structure','language':'ja','text':text,'grant':{'memoryBytes':768<<20}})
  assert result['language']=='ja' and result['originalSha256']==hashlib.sha256(b).hexdigest()
  receipt=result['nativeMultilingualSource'];assert receipt['sourceStructureRevision']=='781d464f4de3f2107cb8818456ef5d2eaf8e237a93a669e6091e2ab486bf3e3c' and receipt['sourceSegmentationReceipt']['profileSha256']=='2ae77ab6b9d6ae48ecebcd3ee43d7c567be04a9da6fb7f4ee170f0a6dfb3f7ea'
  lookup={span:i+1 for i,(span,_,_,_) in enumerate(tokens)};rows=result['tokens'];ids=[]
  for r in rows:
   x,y=r['byteSpan'];assert b[x:y].decode()==r['surface'];ids.append(lookup.get((x,y)))
  assert ''.join(r['surface'] for r in rows)==''.join(text.split())
  stats['sentences']+=1;stats['gold']+=len(tokens);stats['predicted']+=len(rows)
  root=next(i+1 for i,(_,_,h,_) in enumerate(tokens) if h==0);stats['root']+=ids[result['root']-1]==root
  for idx,r in enumerate(rows):
   x=ids[idx]
   if x is None:continue
   stats['matched']+=1;_,pos,head,rel=tokens[x-1];stats['pos']+=r['partOfSpeech']==pos;h=0 if r['head']==0 else ids[r['head']-1]
   if h==head:stats['uas']+=1;stats['las']+=r['relation']==rel
  if i<5:(a.output/f'raw-{i}.json').write_text(json.dumps(result,ensure_ascii=False,indent=2))
  if (i+1)%25==0:print('raw sentences evaluated:',i+1,flush=True)
 assert stats['sentences']==200 and stats['gold']==4431 and stats['matched']==4003,stats
 precision=stats['matched']/stats['predicted'];recall=stats['matched']/stats['gold'];f1=2*precision*recall/(precision+recall)
 metrics={**stats,'boundaryPrecision':precision,'boundaryRecall':recall,'boundaryF1':f1,'posRecall':stats['pos']/stats['gold'],'unlabeledAttachmentRecall':stats['uas']/stats['gold'],'labeledAttachmentRecall':stats['las']/stats['gold'],'rootAccuracy':stats['root']/stats['sentences']}
 assert metrics['boundaryF1']>.89 and metrics['labeledAttachmentRecall']>.61,metrics
 (a.output/'receipt.json').write_text(json.dumps(metrics,indent=2));print(json.dumps(metrics),flush=True)
 print('PASS: actual native kernel acquired Japanese source segmentation and dependency parsing directly at original UTF-8 byte spans, evaluated independent raw original sentences without gold token boundaries.')
finally:p.stdin.close();p.wait()
