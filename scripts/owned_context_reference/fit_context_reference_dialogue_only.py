#!/usr/bin/env python3
"""Learn original contextual term recovery from CANARD human question rewrites.
Only exact fit dialogue histories/rewrite labels train; dev selects the model
and output threshold; held original dialogues remain unopened until frozen.
No pretrained embeddings or external models. This scores candidate antecedent
terms, not a complete rewrite, world truth or unrestricted comprehension."""
import argparse,collections,functools,hashlib,json,math,pathlib,re,numpy as np
from scipy.sparse import csr_matrix
from sklearn.linear_model import SGDClassifier
DIM=65536
TOKEN=re.compile(r"[A-Za-z0-9]+(?:['’-][A-Za-z0-9]+)*")
RNG=np.random.default_rng(20261224)
def sha(b):return hashlib.sha256(b).hexdigest()
@functools.lru_cache(maxsize=160000)
def tokenize(text):
 out=[]
 for match in TOKEN.finditer(text):
  raw=match.group();norm=raw.lower().replace("’","'")
  if norm.endswith("'s"):norm=norm[:-2]
  if norm:out.append((norm,raw))
 return tuple(out)
@functools.lru_cache(maxsize=300000)
def index(feature):
 h=2166136261
 for b in feature.encode('utf-8'):h=((h^b)*16777619)&0xffffffff
 return h%DIM
def bucket(v,edges):return sum(v>=a for a in edges)
def role(i):return 'title' if i==0 else 'section' if i==1 else 'previousQuestion' if i%2==0 else 'previousAnswer'
def features(row,frequency,fit_count):
 q=tuple(x[0]for x in tokenize(row['Question']));qset=set(q);history=[tokenize(x)for x in row['History']]
 words=collections.defaultdict(list);turn_overlap=[]
 for i,turn in enumerate(history):
  tokens={x[0]for x in turn};turn_overlap.append(len(tokens&qset)/max(1,len(qset)))
  for j,(norm,raw)in enumerate(turn):
   if norm not in qset:words[norm].append((i,j,raw))
 rewrite={x[0]for x in tokenize(row['Rewrite'])};missing=rewrite-qset;recoverable=missing&words.keys()
 data=[];labels=[];baseline=[]
 for term,occ in sorted(words.items()):
  fs=collections.defaultdict(float)
  def add(name,value=1.):fs[index(name)]+=value
  add('bias');add('term:'+term);add('termPrefix:'+term[:3]);add('termSuffix:'+term[-3:])
  add('length:'+str(bucket(len(term),[2,4,6,9,13])));add('digit:'+str(term.isdigit()).lower())
  add('containsDigit:'+str(any(x.isdigit()for x in term)).lower())
  turns={i for i,_,_ in occ};first=min(turns);last=max(turns);distance=len(history)-1-last;roles={role(i)for i in turns}
  add('firstRole:'+role(first));add('lastRole:'+role(last));add('count:'+str(bucket(len(occ),[2,3,5,8])))
  add('turnCount:'+str(bucket(len(turns),[2,3,5])));add('distance:'+str(bucket(distance,[1,2,4,8,12,20])))
  add('capital:'+str(any(raw[0].isupper()for _,_,raw in occ)).lower())
  add('allCapital:'+str(any(raw.isupper()and len(raw)>1 for _,_,raw in occ)).lower())
  add('normalizedFrequency:'+str(bucket(frequency.get(term,0)/max(1,fit_count),[.0001,.001,.005,.02,.1,.4])))
  add('questionLength:'+str(bucket(len(q),[4,7,10,15])));add('historyLength:'+str(bucket(len(history),[3,6,10,16])))
  add('maxOverlap:'+str(bucket(max(turn_overlap[i]for i in turns),[.1,.25,.5,.75])))
  add('lastOverlap:'+str(bucket(turn_overlap[last],[.1,.25,.5,.75])))
  for r in sorted(roles):add('role:'+r);add('termRole:'+r+':'+term)
  for token in sorted(qset):
   add('question:'+token);add('questionLastRole:'+token+':'+role(last));add('questionTerm:'+token+':'+term)
   add('questionRecency:'+token+':'+str(bucket(distance,[1,2,4,8,12,20])))
  # Original nearby linguistic context. Exact boundary terms are represented
  # separately rather than pretending the whole last utterance is antecedent.
  for i,j,raw in occ:
   turn=history[i];n=len(turn)
   add('position:'+str(bucket(j/max(1,n),[.25,.5,.75])))
   for offset in (-1,1):
    if 0<=j+offset<n:add('near:'+str(offset)+':'+turn[j+offset][0]+':'+role(i))
  freq=frequency.get(term,0);idf=math.log((fit_count+1)/(freq+1))
  baseline.append((1/(1+distance),float('title'in roles),idf/10,max(turn_overlap[i]for i in turns),math.log1p(len(occ))))
  data.append(fs);labels.append(int(term in recoverable))
 return data,labels,baseline,len(missing),len(recoverable)
def matrices(rows,frequency,fit_count):
 data=[];indices=[];indptr=[0];labels=[];base=[];groups=[];missing=recovered=0
 for row in rows:
  f,y,b,m,r=features(row,frequency,fit_count);missing+=m;recovered+=r;groups.append(len(y))
  for fs in f:
   for idx,val in sorted(fs.items()):indices.append(idx);data.append(val)
   indptr.append(len(indices))
  labels.extend(y);base.extend(b)
 return csr_matrix((np.asarray(data,np.float32),np.asarray(indices,np.int32),np.asarray(indptr,np.int32)),shape=(len(labels),DIM)),np.asarray(labels,np.int8),np.asarray(base,np.float32).reshape(-1,5),groups,missing,recovered
def metric(pred,y,groups,missing,recovered):
 tp=int(np.count_nonzero(pred&y.astype(bool)));fp=int(np.count_nonzero(pred&~y.astype(bool)));fn=int(np.count_nonzero(~pred&y.astype(bool)));precision=tp/max(1,tp+fp);recall=tp/max(1,tp+fn);at=0;exact=0
 for n in groups:
  if np.array_equal(pred[at:at+n],y[at:at+n].astype(bool)):exact+=1
  at+=n
 return {'precision':precision,'recallRecoverable':recall,'f1Recoverable':2*precision*recall/max(1e-12,precision+recall),'recallAllRewriteAdditions':tp/max(1,missing),'recoverableGoldTerms':recovered,'allGoldAddedTerms':missing,'questions':len(groups),'exactRecoveredTermSets':exact,'truePositive':tp,'falsePositive':fp,'falseNegative':fn}
def threshold(scores,y,groups,missing,recovered,values):
 best=None
 for cut in values:
  m=metric(scores>=cut,y,groups,missing,recovered);key=m['f1Recoverable']
  if best is None or key>best[0]:best=(key,float(cut),m)
 return best
def eval_rows(rows,frequency,n,model):
 scores=[];labels=[];baselines=[];groups=[];missing=recovered=0
 for start in range(0,len(rows),128):
  X,y,b,g,m,r=matrices(rows[start:start+128],frequency,n);scores.append(model.decision_function(X));labels.append(y);baselines.append(b);groups.extend(g);missing+=m;recovered+=r
 return np.concatenate(scores),np.concatenate(labels),np.concatenate(baselines),groups,missing,recovered
def main():
 p=argparse.ArgumentParser();p.add_argument('source',type=pathlib.Path);p.add_argument('out',type=pathlib.Path);p.add_argument('--epochs',type=int,default=3);a=p.parse_args();a.out.mkdir(parents=True,exist_ok=True)
 train_raw=(a.source/'train.json').read_bytes();dev_raw=(a.source/'dev.json').read_bytes();train=[{**row,'History':['','']+row['History'][2:]} for row in json.loads(train_raw)];dev=[{**row,'History':['','']+row['History'][2:]} for row in json.loads(dev_raw)];fit_ids={x['QuAC_dialog_id']for x in train};dev_ids={x['QuAC_dialog_id']for x in dev};assert fit_ids.isdisjoint(dev_ids)
 freq=collections.Counter()
 for row in train:freq.update({term for utterance in row['History']for term,_ in tokenize(utterance)})
 n=len(train);model=SGDClassifier(loss='log_loss',penalty='l2',alpha=1e-4,learning_rate='optimal',fit_intercept=False,random_state=20261224,average=True)
 best=None;base_choice=None;history=[]
 for epoch in range(a.epochs):
  order=RNG.permutation(n)
  for start in range(0,n,128):
   rows=[train[i]for i in order[start:start+128]]
   X,y,_,_,_,_=matrices(rows,freq,n);weights=np.where(y==1,3.0,1.0)
   model.partial_fit(X,y,classes=np.array([0,1],np.int8),sample_weight=weights)
   if start%4096==0:print('fit epoch',epoch+1,'questions',start,flush=True)
  scores,y,b,g,m,r=eval_rows(dev,freq,n,model)
  picked=threshold(scores,y,g,m,r,np.unique(np.r_[np.linspace(-3,4,36),np.quantile(scores,np.linspace(.50,.995,45))]))
  if base_choice is None:
   options=[(1,0,0,0,0),(0,1,0,0,0),(1,1,.2,0,0),(1,1,.2,2,.1),(.5,2,.1,1,.2)]
   candidates=[]
   for w in options:
    s=b@np.asarray(w,np.float32);trial=threshold(s,y,g,m,r,np.linspace(.1,4,40));candidates.append((trial[0],w,trial[1],trial[2]))
   base_choice=max(candidates,key=lambda x:x[0])
  print('selection epoch',epoch+1,picked,'baseline',base_choice,flush=True)
  np.savez_compressed(a.out/f'epoch-{epoch+1}-candidate.npz',weights=model.coef_[0].astype('<f4'),threshold=np.asarray(picked[1]))
  history.append({'epoch':epoch+1,'selectedThreshold':picked[1],'selectionMetrics':picked[2]})
  if best is None or picked[0]>best[0]:best=(picked[0],model.coef_[0].copy().astype('<f4'),picked[1],picked[2],epoch+1)
 score,weights,cut,selected,epoch=best
 binary=weights.tobytes();(a.out/'weights.f32').write_bytes(binary)
 # Pack original fit frequency statistics. Native uses identical hashed
 # features; no reference rewrite data from selection or held is retained.
 (a.out/'fit-frequency.json').write_text(json.dumps(dict(sorted(freq.items())),separators=(',',':'),sort_keys=True))
 frozen={'schema':'asterion.control.owned-conversation-context-reference/1','originalSource':'https://doi.org/10.13016/zcop-ns5d','trainSha256':sha(train_raw),'devSha256':sha(dev_raw),'fitQuestions':n,'selectionQuestions':len(dev),'fitDialogues':len(fit_ids),'selectionDialogues':len(dev_ids),'weightsSha256':sha(binary),'fitFrequencySha256':sha((a.out/'fit-frequency.json').read_bytes()),'dimensions':DIM,'selectedEpoch':epoch,'threshold':cut,'selectionMetrics':selected,'selectionBaseline':base_choice[3],'baselineWeights':base_choice[1],'baselineThreshold':base_choice[2],'trainingHistory':history,'historyProfile':'ordinary-dialogue-with-no-document-title-or-section','heldSourcePreviouslyEvaluatedAsTitleFreeDiagnostic':True,'regularizationAlpha':0.0001,'positiveWeight':3.0,'selectionThresholdProfile':'dev logits quantiles and fixed broad numeric grid','externalModel':False,'originalSourceTermsOnly':True,'exactQuestionRewriteEstablished':False}
 (a.out/'selection-frozen.json').write_text(json.dumps(frozen,sort_keys=True,indent=2));print('selection frozen; open original held',flush=True)
 test_raw=(a.source/'test.json').read_bytes();test=[{**row,'History':['','']+row['History'][2:]} for row in json.loads(test_raw)];test_ids={x['QuAC_dialog_id']for x in test};assert test_ids.isdisjoint(fit_ids|dev_ids)
 class Packed:
  def decision_function(self,X):return X@weights
 scores,y,b,g,m,r=eval_rows(test,freq,n,Packed());held=metric(scores>=cut,y,g,m,r)
 baseline=metric(b@np.asarray(base_choice[1],np.float32)>=base_choice[2],y,g,m,r)
 qualified=held['f1Recoverable']>baseline['f1Recoverable']+.03
 result={**frozen,'testSha256':sha(test_raw),'heldDialogues':len(test_ids),'heldQuestions':len(test),'heldMetrics':held,'heldBaseline':baseline,'heldOpenedAfterSelectionFrozen':True,'heldParametersUpdated':False,'qualifiedSourceContextTermRecovery':qualified,'ordinaryConversationProfile':True,'generalComprehensionQualified':False}
 (a.out/'assessment.json').write_text(json.dumps(result,sort_keys=True,indent=2));print(json.dumps(result),flush=True)
if __name__=='__main__':main()
