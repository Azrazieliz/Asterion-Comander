#!/usr/bin/env python3
"""Learn source contextual senses for actual original multiword spans.
Targets receive no gold lemma/POS at inference. Dictionary inventory and
original fit annotations only; separate documents select and assess."""
import argparse,collections,hashlib,json,math,pathlib,struct
def key(s):return hashlib.sha256(s.encode()).hexdigest()[:32]
def words_of(s):return s.lower().replace('_',' ').split()
def examples(p):
 for line in p.open():
  row=json.loads(line);target=row['target'];phrase=words_of(row['words'][target])
  if not 2<=len(phrase)<=6:continue
  left=[x for w in row['words'][:target] for x in words_of(w)]
  right=[x for w in row['words'][target+1:] for x in words_of(w)]
  fs=[]
  for i,w in enumerate(left[-4:][::-1],1):
   fs.append(key('bag:'+w))
   if i<=2:fs.append(key('rel:-'+str(i)+':'+w))
  for i,w in enumerate(right[:4],1):
   fs.append(key('bag:'+w))
   if i<=2:fs.append(key('rel:+'+str(i)+':'+w))
  if left and right:fs.append(key('around:'+left[-1]+' '+right[0]))
  yield ' '.join(phrase),row['synset'],set(fs)
def main():
 p=argparse.ArgumentParser();p.add_argument('source',type=pathlib.Path);p.add_argument('lexical',type=pathlib.Path);p.add_argument('out',type=pathlib.Path);a=p.parse_args();a.out.mkdir(parents=True,exist_ok=True)
 manifest=json.loads((a.source/'source-partitions.json').read_bytes());source=json.loads(a.lexical.read_bytes());inventory=collections.defaultdict(dict)
 for word,ids in source.items():
  phrase,pos=word.rsplit('\x1f',1)
  if not 2<=len(phrase.split())<=6:continue
  for id,ordinal in ids.items():inventory[phrase][id]=min(ordinal,inventory[phrase].get(id,ordinal))
 fitted=collections.defaultdict(lambda:collections.defaultdict(lambda:[0,collections.Counter()]))
 n=0
 for phrase,sense,fs in examples(a.source/'fit.jsonl'):
  n+=1;r=fitted[phrase][sense];r[0]+=1;r[1].update(fs)
 # Both candidate inventories available at serving. Source-only and fit
 # acquired candidates remain identifiable; no held lemma or sense consulted.
 def candidate_set(phrase):
  return set(inventory.get(phrase,{}))|set(fitted.get(phrase,{}))
 def row(phrase,expected,fs,alpha,beta,lam):
  source=inventory.get(phrase,{});fit=fitted.get(phrase,{});ids=candidate_set(phrase)
  if not ids:return None
  mass=sum(1/(source.get(i,len(ids))+1)for i in ids);local=sum(n for n,_ in fit.values());totals=collections.Counter()
  for _,features in fit.values():totals.update(features)
  scored=[]
  for id in sorted(ids):
   count,features=fit.get(id,(0,{}));source_prior=(1/(source.get(id,len(ids))+1))/mass
   prior=(count+lam*source_prior)/(local+lam);score=math.log(prior)
   for f in fs:
    total=totals.get(f,0)
    if total:
     current=(features.get(f,0)+prior*beta)/(total+beta)
     score+=alpha*math.log(current/prior)
   scored.append((score,id))
  return max(scored,key=lambda v:(v[0],tuple(-ord(c)for c in v[1])))[1]
 def evaluate(data,alpha,beta,lam,baseline=False):
  correct=covered=0;total=len(data);novel=0
  for phrase,expected,fs in data:
   if baseline:
    ids=inventory.get(phrase,{})
    guess=min(ids,key=lambda i:(ids[i],i))if ids else None
   else:guess=row(phrase,expected,fs,alpha,beta,lam)
   if guess is not None:covered+=1;correct+=guess==expected
   if phrase not in fitted:novel+=1
  return dict(alpha=alpha,beta=beta,lambdaWeight=lam,correct=correct,covered=covered,total=total,novelSurface=novel)
 sel=list(examples(a.source/'selection.jsonl'));options=[]
 print('fit annotated multiword targets',n,'distinct observed surfaces',len(fitted),'source inventory',len(inventory),flush=True)
 for alpha in [0,.25,.5,1.0]:
  for beta in [2,8,32]:
   for lam in [0.5,2,8,32]:options.append(evaluate(sel,alpha,beta,lam))
 selected=max(options,key=lambda r:(r['correct'],r['covered'],-r['alpha']))
 print('selection baseline',evaluate(sel,0,1,1,True),'frozen',selected,flush=True)
 held=list(examples(a.source/'held.jsonl'));baseline=evaluate(held,0,1,1,True);candidate=evaluate(held,selected['alpha'],selected['beta'],selected['lambdaWeight'])
 print('held baseline',baseline,'candidate',candidate,flush=True)
 # Store only source concepts, fit aggregate counts and hashed contexts.
 model={}
 for phrase in sorted(set(inventory)|set(fitted)):
  fit=fitted.get(phrase,{});source=inventory.get(phrase,{})
  model[key(phrase)]={id:[source.get(id),fit.get(id,(0,{}))[0],dict(fit.get(id,(0,{}))[1])]for id in sorted(candidate_set(phrase))}
 raw=json.dumps(model,sort_keys=True,separators=(',',':')).encode();(a.out/'phrase-senses.json').write_bytes(raw)
 receipt=dict(schema='asterion.control.original-phrase-sense-assessment/1',sourceArchiveSha256=manifest['originalArchiveSha256'],lexicalArchiveSha256=manifest['lexicalArchiveSha256'],sourcePartitionSha256=hashlib.sha256((a.source/'source-partitions.json').read_bytes()).hexdigest(),fitOriginalAnnotations=n,fitObservedSurfaces=len(fitted),originalInventorySurfaces=len(inventory),selectionBaseline=evaluate(sel,0,1,1,True),selection=selected,heldBaseline=baseline,held=candidate,qualified=candidate['correct']>baseline['correct'],heldParametersUpdated=False,goldLemmaOrPosAtInference=False,externalModel=False,modelSha256=hashlib.sha256(raw).hexdigest())
 (a.out/'assessment.json').write_text(json.dumps(receipt,sort_keys=True,indent=2));print(json.dumps(receipt),flush=True)
if __name__=='__main__':main()
