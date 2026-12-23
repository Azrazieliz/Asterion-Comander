#!/usr/bin/env python3
"""Compact native sense evidence for independently admitted multiword
boundary hypotheses. Replay the joint source pipeline, not gold lemma/POS."""
import argparse,collections,hashlib,json,math,pathlib,struct
def h(s):return hashlib.sha256(s.encode()).digest()[:16]
def norm(s):return s.lower().replace('_',' ').split()
def read_boundary(p):
 b=p.read_bytes();magic,n,f=struct.unpack_from('>4sII',b);assert magic==b'APB1'and len(b)==12+32*n+24*f;feature_base=12+32*n
 rows={}
 for i in range(n):
  key,neg,pos,offset,count=struct.unpack_from('>16sIIII',b,12+32*i)
  fs={}
  for j in range(offset,offset+count):
   k,fn,fp=struct.unpack_from('>16sII',b,feature_base+24*j)
   fs[k]=(fn,fp)
  rows[key]=(neg,pos,fs)
 return rows
def boundary(row,left,right,alpha,threshold):
 neg,pos,fs=row;prior=(pos+.5)/(pos+neg+2);lp=math.log(prior/(1-prior))
 keys=[]
 if left:keys.append('l:'+left[-1])
 if right:keys.append('r:'+right[0])
 if len(left)>1:keys.append('ll:'+left[-2])
 if len(right)>1:keys.append('rr:'+right[1])
 if left and right:keys.append('both:'+left[-1]+' '+right[0])
 score=lp
 for k in keys:
  n,p=fs.get(h(k),(0,0))
  if n+p>=2:
   post=(p+4*prior)/(n+p+4);score+=alpha*(math.log(post/(1-post))-lp)
 return score>=threshold
def features(left,right):
 fs=[]
 for i,w in enumerate(left[-4:][::-1],1):
  fs.append(h('bag:'+w).hex())
  if i<=2:fs.append(h('rel:-'+str(i)+':'+w).hex())
 for i,w in enumerate(right[:4],1):
  fs.append(h('bag:'+w).hex())
  if i<=2:fs.append(h('rel:+'+str(i)+':'+w).hex())
 if left and right:fs.append(h('around:'+left[-1]+' '+right[0]).hex())
 return set(fs)
def rank(rows,fs,config):
 k=len(rows);mass=sum(1/((o if o is not None else k)+1)for o,n,f in rows.values());local=sum(n for o,n,f in rows.values());totals=collections.Counter()
 for _,_,f in rows.values():totals.update(f)
 values=[]
 for id,(ordinal,count,counts)in sorted(rows.items()):
  sp=(1/((ordinal if ordinal is not None else k)+1))/mass
  p=(count+config['lambdaWeight']*sp)/(local+config['lambdaWeight']);score=math.log(p)
  for f in fs:
   n=totals.get(f,0)
   if n:score+=config['alpha']*math.log(((counts.get(f,0)+config['beta']*p)/(n+config['beta']))/p)
  values.append((score,id))
 return max(values,key=lambda v:(v[0],tuple(-ord(c)for c in v[1])))[1]
def assess(p,boundaries,br,model,config):
 all_targets=admitted=covered=correct=baseline_covered=baseline_correct=0
 for line in p.open():
  row=json.loads(line);t=row['target'];phrase=norm(row['words'][t])
  if not 2<=len(phrase)<=6:continue
  all_targets+=1;key=h(' '.join(phrase));left=[x for w in row['words'][:t]for x in norm(w)];right=[x for w in row['words'][t+1:]for x in norm(w)]
  if key not in boundaries or not boundary(boundaries[key],left,right,br['selection']['alpha'],br['selection']['logitThreshold']):continue
  admitted+=1;rows=model.get(key.hex())
  if not rows:continue
  covered+=1;guess=rank(rows,features(left,right),config);correct+=guess==row['synset']
  ids={id:o for id,(o,n,f) in rows.items()if o is not None}
  if ids:baseline_covered+=1;baseline_correct+=min(ids,key=lambda i:(ids[i],i))==row['synset']
 return dict(originalAnnotatedMultiwordTargets=all_targets,boundaryAdmittedTrueSpans=admitted,senseCovered=covered,senseCorrect=correct,baselineCovered=baseline_covered,baselineCorrect=baseline_correct)
def main():
 p=argparse.ArgumentParser();p.add_argument('source',type=pathlib.Path);p.add_argument('phrase_senses',type=pathlib.Path);p.add_argument('boundary',type=pathlib.Path);p.add_argument('boundary_receipt',type=pathlib.Path);p.add_argument('out',type=pathlib.Path);a=p.parse_args();a.out.mkdir(parents=True,exist_ok=True)
 br=json.loads(a.boundary_receipt.read_bytes());assert hashlib.sha256(a.boundary.read_bytes()).hexdigest()==br['modelSha256'];boundaries=read_boundary(a.boundary)
 sr=json.loads((a.phrase_senses/'assessment.json').read_bytes());raw=(a.phrase_senses/'phrase-senses.json').read_bytes();assert hashlib.sha256(raw).hexdigest()==sr['modelSha256'];m=json.loads(raw);model={k:m[k]for k in sorted(m)if bytes.fromhex(k)in boundaries};del m
 phrases=[];senses=[];feature_rows=[];seen={}
 for phrase,rows in sorted(model.items()):
  phrases.append(struct.pack('>16sIHH',bytes.fromhex(phrase),len(senses),len(rows),0))
  for id,(ordinal,count,fs) in sorted(rows.items()):
   number,pos=id.split('-');senses.append(struct.pack('>IBBHIHH',int(number),ord(pos),ordinal if ordinal is not None else 255,count,len(feature_rows),len(fs),0))
   for feature,n in sorted(fs.items()):
    short=feature[:16]
    if short in seen and seen[short]!=feature:raise ValueError('64-bit feature collision')
    seen[short]=feature;feature_rows.append(struct.pack('>8sH',bytes.fromhex(short),n))
 binary=struct.pack('>4sIII',b'APS1',len(phrases),len(senses),len(feature_rows))+b''.join(phrases)+b''.join(senses)+b''.join(feature_rows)
 (a.out/'phrase-senses.bin').write_bytes(binary)
 # No new parameter tuning: the source fit selection already froze these.
 sel=assess(a.source/'selection.jsonl',boundaries,br,model,sr['selection']);held=assess(a.source/'held.jsonl',boundaries,br,model,sr['selection'])
 result={'schema':'asterion.control.original-phrase-sense-joint-assessment/1','originalSourceArchiveSha256':sr['sourceArchiveSha256'],'lexicalArchiveSha256':sr['lexicalArchiveSha256'],'sourcePartitionSha256':sr['sourcePartitionSha256'],'originalSenseFitAssessmentSha256':hashlib.sha256((a.phrase_senses/'assessment.json').read_bytes()).hexdigest(),'originalBoundaryModelSha256':br['modelSha256'],'originalBoundaryAssessmentSha256':hashlib.sha256(a.boundary_receipt.read_bytes()).hexdigest(),'modelSha256':hashlib.sha256(binary).hexdigest(),'modelBytes':len(binary),'phraseCount':len(phrases),'senseCount':len(senses),'featureCount':len(feature_rows),'featureCollisionCount':0,'selectionParameters':sr['selection'],'selectionJoint':sel,'heldJoint':held,'qualified':held['senseCorrect']>held['baselineCorrect']and held['senseCovered']>=100,'heldParametersUpdated':False,'goldLemmaOrPosAtInference':False,'externalModel':False,'generalMeaningQualified':False}
 parts=[binary[:16+len(phrases)*24],binary[16+len(phrases)*24:16+len(phrases)*24+len(senses)*16]]
 feature_base=16+len(phrases)*24+len(senses)*16
 parts.extend(binary[feature_base+i*10:feature_base+min(len(feature_rows),i+35000)*10]for i in range(0,len(feature_rows),35000))
 packed=dict(result,featureRowsPerPart=35000,parts=[])
 for i,part in enumerate(parts):
  name=f'original-phrase-sense-part-{i}.bin';(a.out/name).write_bytes(part);packed['parts'].append({'file':name,'sha256':hashlib.sha256(part).hexdigest(),'bytes':len(part)})
 (a.out/'assessment-parts.json').write_text(json.dumps(packed,sort_keys=True,indent=2))
 (a.out/'assessment.json').write_text(json.dumps(result,sort_keys=True,indent=2));print(json.dumps(result),flush=True)
if __name__=='__main__':main()
