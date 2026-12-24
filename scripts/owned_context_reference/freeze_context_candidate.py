#!/usr/bin/env python3
"""Resume an interrupted training run from an actual saved dev-selected
candidate, freeze its exact parameters before opening original held dialogues,
and evaluate. No retraining or held adaptation."""
import argparse,pathlib,json,sys,collections,numpy as np
from fit_context_reference_model import tokenize,sha,DIM,eval_rows,threshold,metric
def main():
 p=argparse.ArgumentParser();p.add_argument('source',type=pathlib.Path);p.add_argument('checkpoint',type=pathlib.Path);p.add_argument('out',type=pathlib.Path);a=p.parse_args();a.out.mkdir(parents=True,exist_ok=True)
 train_raw=(a.source/'train.json').read_bytes();dev_raw=(a.source/'dev.json').read_bytes();train=json.loads(train_raw);dev=json.loads(dev_raw);fit_ids={x['QuAC_dialog_id']for x in train};dev_ids={x['QuAC_dialog_id']for x in dev};assert fit_ids.isdisjoint(dev_ids)
 freq=collections.Counter()
 for row in train:freq.update({term for utterance in row['History']for term,_ in tokenize(utterance)})
 weights=np.load(a.checkpoint,allow_pickle=False)['weights'].astype('<f4');assert len(weights)==DIM
 cut=float(np.load(a.checkpoint,allow_pickle=False)['threshold'])
 class Packed:
  def decision_function(self,X):return X@weights
 scores,y,b,g,m,r=eval_rows(dev,freq,len(train),Packed());selected=metric(scores>=cut,y,g,m,r)
 choices=[]
 for w in [(1,0,0,0,0),(0,1,0,0,0),(1,1,.2,0,0),(1,1,.2,2,.1),(.5,2,.1,1,.2)]:
  trial=threshold(b@np.asarray(w,np.float32),y,g,m,r,np.linspace(.1,4,40));choices.append((trial[0],w,trial[1],trial[2]))
 base=max(choices,key=lambda x:x[0]);assert selected['f1Recoverable']>base[0]
 binary=weights.tobytes();(a.out/'weights.f32').write_bytes(binary)
 (a.out/'fit-frequency.json').write_text(json.dumps(dict(sorted(freq.items())),separators=(',',':'),sort_keys=True))
 frozen={'schema':'asterion.control.owned-conversation-context-reference/1','originalSource':'https://doi.org/10.13016/zcop-ns5d','trainSha256':sha(train_raw),'devSha256':sha(dev_raw),'fitQuestions':len(train),'selectionQuestions':len(dev),'fitDialogues':len(fit_ids),'selectionDialogues':len(dev_ids),'weightsSha256':sha(binary),'fitFrequencySha256':sha((a.out/'fit-frequency.json').read_bytes()),'dimensions':DIM,'selectedEpoch':1,'threshold':cut,'selectionMetrics':selected,'selectionBaseline':base[3],'baselineWeights':base[1],'baselineThreshold':base[2],'checkpointSha256':sha(a.checkpoint.read_bytes()),'trainingInterruptedAfterCheckpoint':True,'exactSavedCoefficientsReused':True,'regularizationAlpha':.0001,'positiveWeight':3,'externalModel':False,'originalSourceTermsOnly':True,'exactQuestionRewriteEstablished':False}
 (a.out/'selection-frozen.json').write_text(json.dumps(frozen,sort_keys=True,indent=2));print('original saved fit candidate frozen',selected,'baseline',base[3],flush=True)
 test_raw=(a.source/'test.json').read_bytes();test=json.loads(test_raw);test_ids={x['QuAC_dialog_id']for x in test};assert test_ids.isdisjoint(fit_ids|dev_ids)
 scores,y,b,g,m,r=eval_rows(test,freq,len(train),Packed());held=metric(scores>=cut,y,g,m,r);baseline=metric(b@np.asarray(base[1],np.float32)>=base[2],y,g,m,r)
 qualified=held['f1Recoverable']>baseline['f1Recoverable']+.03
 result={**frozen,'testSha256':sha(test_raw),'heldDialogues':len(test_ids),'heldQuestions':len(test),'heldMetrics':held,'heldBaseline':baseline,'heldOpenedAfterSelectionFrozen':True,'heldParametersUpdated':False,'qualifiedSourceContextTermRecovery':qualified,'generalComprehensionQualified':False}
 (a.out/'assessment.json').write_text(json.dumps(result,sort_keys=True,indent=2));print(json.dumps(result),flush=True)
if __name__=='__main__':main()
