#!/usr/bin/env python3
"""Replay packed source-trained context coefficients on exact original held
data. Also report a separate title-free dialogue diagnostic without fitting
or threshold changes. Reference rows remain local original evidence."""
import argparse,pathlib,json,sys,numpy as np,hashlib
def sha(x):return hashlib.sha256(x).hexdigest()
p=argparse.ArgumentParser();p.add_argument('source',type=pathlib.Path);p.add_argument('fitted',type=pathlib.Path);p.add_argument('out',type=pathlib.Path);a=p.parse_args()
sys.path.insert(0,str(a.source.parent));from fit_context_reference_model import tokenize,matrices,metric
raw=(a.source/'test.json').read_bytes();rows=json.loads(raw);assessment=json.load(open(a.fitted/'assessment.json'));assert assessment['testSha256']==sha(raw) and assessment['heldOpenedAfterSelectionFrozen'] and not assessment['heldParametersUpdated']
if assessment.get('ordinaryConversationProfile'):rows=[{**row,'History':['','']+row['History'][2:]} for row in rows]
weights=np.frombuffer((a.fitted/'weights.f32').read_bytes(),dtype='<f4');frequency=json.load(open(a.fitted/'fit-frequency.json'));cut=np.float32(assessment['threshold'])
all_scores=[];all_labels=[];groups=[];missing=recovered=0;free_scores=[];free_labels=[];free_groups=[];free_missing=free_recovered=0
with a.out.open('w')as file:
 for i,row in enumerate(rows):
  X,y,b,g,m,r=matrices([row],frequency,assessment['fitQuestions']);scores=X@weights
  q={t for t,_ in tokenize(row['Question'])};terms=sorted({t for utterance in row['History']for t,_ in tokenize(utterance)}-q);assert len(terms)==len(scores)
  selected=[terms[j]for j in range(len(terms))if scores[j]>=cut]
  file.write(json.dumps({'id':row['QuAC_dialog_id']+':'+str(row['Question_no']),'history':row['History'],'question':row['Question'],'expectedScores':dict(zip(terms,map(float,scores))),'selectedTerms':selected},ensure_ascii=False)+'\n')
  all_scores.append(scores);all_labels.append(y);groups.extend(g);missing+=m;recovered+=r
  # The app's everyday chat has no Wikipedia title/section records.
  dialogue_only={**row,'History':['','']+row['History'][2:]}
  X,y,b,g,m,r=matrices([dialogue_only],frequency,assessment['fitQuestions']);scores=X@weights
  free_scores.append(scores);free_labels.append(y);free_groups.extend(g);free_missing+=m;free_recovered+=r
  if i%1000==0:print('prepared exact original held rows',i,flush=True)
original=metric(np.concatenate(all_scores)>=cut,np.concatenate(all_labels),groups,missing,recovered)
free=metric(np.concatenate(free_scores)>=cut,np.concatenate(free_labels),free_groups,free_missing,free_recovered)
assert original['truePositive']==assessment['heldMetrics']['truePositive'] and original['falsePositive']==assessment['heldMetrics']['falsePositive']
print(json.dumps({'originalPackedParity':original,'titleFreeDiagnostic':free,'titleFreeParametersUpdated':False,'originalModelSha256':assessment['weightsSha256'],'exactOriginalHeldRows':len(rows)}),flush=True)
