#!/usr/bin/env python3
"""Source-exact multiword-boundary acquisition; original sentences never embedded."""
import collections,hashlib,json,math,pathlib,zipfile,argparse,gzip,struct
def fingerprint(s):return hashlib.sha256(s.encode('utf-8')).hexdigest()[:32]
def norm(s):return ' '.join(s.lower().replace('_',' ').split())
def load_rows(p):
 seen=set()
 for line in p.open():
  row=json.loads(line);key=(row['document'],row['sentence'])
  if key in seen:continue
  seen.add(key);words=[];spans=set()
  for token in row['words']:
   tokens=norm(token).split();first=len(words);words.extend(tokens)
   if 2<=len(tokens)<=6:spans.add((first,len(words)))
  yield words,spans
def windows(row,inventory):
 words,spans=row
 for start in range(len(words)):
  for end in range(start+2,min(len(words),start+6)+1):
   phrase=' '.join(words[start:end])
   if phrase not in inventory:continue
   features=[]
   if start:features.append('l:'+words[start-1])
   if end<len(words):features.append('r:'+words[end])
   if start>1:features.append('ll:'+words[start-2])
   if end+1<len(words):features.append('rr:'+words[end+1])
   if start and end<len(words):features.append('both:'+words[start-1]+' '+words[end])
   yield phrase,(start,end) in spans,features
def fit(rows,inventory):
 counts=collections.defaultdict(lambda:[0,0,collections.defaultdict(lambda:[0,0])])
 total=0
 for row in rows:
  total+=len(row[1])
  for phrase,positive,features in windows(row,inventory):
   r=counts[phrase];r[positive]+=1
   for f in features:r[2][f][positive]+=1
 return counts,total
def examples(rows,inventory,counts,alpha_values):
 result=[];all_truth=0
 for row in rows:
  all_truth+=len(row[1])
  for phrase,positive,features in windows(row,inventory):
   neg,pos,fs=counts.get(phrase,(0,0,{}))
   prior=(pos+.5)/(pos+neg+2.)
   prior_logit=math.log(prior/(1-prior))
   local=0.
   for f in features:
    n,p=fs.get(f,(0,0))
    if n+p<2:continue
    post=(p+4*prior)/(n+p+4)
    local+=math.log(post/(1-post))-prior_logit
   result.append((phrase,positive,pos,prior_logit,local))
 return result,all_truth
def measure(data,total,alpha,threshold,min_positive,inventory=None):
 admitted=correct=0
 for phrase,truth,support,prior,local in data:
  if inventory is not None:
   if phrase not in inventory:continue
  elif support<min_positive or prior+alpha*local<threshold:continue
  admitted+=1;correct+=truth
 precision=correct/max(1,admitted);recall=correct/max(1,total);f1=2*precision*recall/max(1e-12,precision+recall)
 return dict(admitted=admitted,correct=correct,originalPositiveSpans=total,precision=precision,recall=recall,f1=f1,alpha=alpha,logitThreshold=threshold,minimumFitPositives=min_positive)
def main():
 p=argparse.ArgumentParser();p.add_argument('source',type=pathlib.Path);p.add_argument('lexical',type=pathlib.Path);p.add_argument('out',type=pathlib.Path);a=p.parse_args();a.out.mkdir(parents=True,exist_ok=True)
 m=(a.source/'source-partitions.json').read_bytes();manifest=json.loads(m);lexsha=hashlib.sha256(a.lexical.read_bytes()).hexdigest();assert lexsha==manifest['lexicalArchiveSha256']
 original=set()
 with zipfile.ZipFile(a.lexical)as z:
  for name in z.namelist():
   if 'entries-' not in name or not name.endswith('.json'):continue
   for k in json.loads(z.read(name)):
    k=norm(k)
    if 2<=len(k.split())<=6:original.add(k)
 fitted=[]
 for words,positive in load_rows(a.source/'fit.jsonl'):fitted.append((words,positive))
 learned={' '.join(words[x:y])for words,positive in fitted for x,y in positive}
 inv=original|learned;counts,fit_truth=fit(fitted,inv);del fitted
 print('original lexical phrases',len(original),'learned original fit spans',len(learned),'observed candidates',len(counts),'fit positives',fit_truth,flush=True)
 sel,seltruth=examples(load_rows(a.source/'selection.jsonl'),inv,counts,[])
 baseline=measure(sel,seltruth,0,0,0,original);print('selection original lexical inventory baseline',baseline,flush=True)
 candidates=[]
 for alpha in [0,.25,.5,1.0]:
  for threshold in [-2,-1,-.5,0,.4,.85,1.4,2.2]:
   for minimum in [1,2,3,5]:candidates.append(measure(sel,seltruth,alpha,threshold,minimum))
 eligible=[r for r in candidates if r['precision']>=.85 and r['correct']>=100]
 selected=max(eligible,key=lambda r:r['correct'])if eligible else max(candidates,key=lambda r:r['f1'])
 print('frozen selection',selected,flush=True)
 held,heldtruth=examples(load_rows(a.source/'held.jsonl'),inv,counts,[])
 prior=measure(held,heldtruth,0,0,0,original)
 learned_held=measure(held,heldtruth,selected['alpha'],selected['logitThreshold'],selected['minimumFitPositives'])
 qualified=selected['precision']>=.85 and learned_held['precision']>=.85 and learned_held['correct']>=100 and learned_held['f1']>prior['f1']
 # Store only fitted numerical aggregates, not raw source sentences.
 model={fingerprint(k):[n,p,{fingerprint(f):[n,p]for f,(n,p)in fs.items()if n+p>=2}]for k,(n,p,fs)in counts.items()if p>=selected['minimumFitPositives']}
 rows=[];feature_rows=[];offset=0
 for key,(n,p,fs) in sorted(model.items()):
  rows.append(struct.pack('>16sIIII',bytes.fromhex(key),n,p,offset,len(fs)))
  for f,(fn,fp) in sorted(fs.items()):feature_rows.append(struct.pack('>16sII',bytes.fromhex(f),fn,fp))
  offset+=len(fs)
 raw=struct.pack('>4sII',b'APB1',len(rows),len(feature_rows))+b''.join(rows)+b''.join(feature_rows)
 (a.out/'phrase-boundary-model.bin').write_bytes(raw)
 receipt=dict(schema='asterion.control.original-phrase-boundary-assessment/1',sourceArchiveSha256=manifest['originalArchiveSha256'],lexicalArchiveSha256=lexsha,sourcePartitionSha256=hashlib.sha256(m).hexdigest(),fitOriginalPositiveSpans=fit_truth,modelKeyEncoding='sha256-prefix128-utf8',modelBytes=len(raw),modelPacking='APB1 sorted fixed-width phrase and feature tables',modelFeatures=len(feature_rows),sourceLexicalPhrases=len(original),fitAcquiredPhrases=len(learned),modelPhrases=len(model),selectionBaseline=baseline,selection=selected,heldBaseline=prior,held=learned_held,qualified=qualified,heldParametersUpdated=False,externalModel=False,rawTextRedistributed=False,modelSha256=hashlib.sha256(raw).hexdigest())
 (a.out/'assessment.json').write_text(json.dumps(receipt,sort_keys=True,indent=2));print(json.dumps(receipt),flush=True)
if __name__=='__main__':main()
