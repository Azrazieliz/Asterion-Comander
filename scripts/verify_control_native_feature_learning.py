#!/usr/bin/env python3
"""Independent reference metric implementation over exact actual native-selected
model weights. Never modifies the candidate or opens held before a frozen
candidate exists."""
import argparse,pathlib,json,hashlib,numpy as np
from sklearn.metrics import roc_auc_score,average_precision_score
def sha(x):return hashlib.sha256(x).hexdigest()
def main():
 p=argparse.ArgumentParser();p.add_argument('candidate',type=pathlib.Path);p.add_argument('native_held',type=pathlib.Path);p.add_argument('held_meta',type=pathlib.Path);p.add_argument('held_data',type=pathlib.Path);p.add_argument('--report',type=pathlib.Path,required=True);a=p.parse_args()
 before=sha(a.candidate.read_bytes());c=json.loads(a.candidate.read_text());n=json.loads(a.native_held.read_text());m=c['model'];meta=json.loads(a.held_meta.read_text());raw=a.held_data.read_bytes()
 assert c['heldOpened']==False and c['actualNativeFit'] and not c['successorActivated'] and n['modelDigest']==m['modelDigest'] and not n['heldParametersUpdated']
 assert sha(raw)==meta['packedSha256'] and m['featureIdentity']==meta['featureIdentity'] and m['labels']==meta['labels']
 groups={sha(g.encode())for g in meta['groupIds']};assert groups.isdisjoint(m['fitGroupDigests'])and groups.isdisjoint(m['selectionGroupDigests'])
 rows=len(meta['groupIds']);d=meta['featureCount'];K=len(meta['labels']);x=np.frombuffer(raw[:rows*d*4],dtype='<f4').reshape(rows,d);y=np.frombuffer(raw[rows*d*4:],dtype=np.int8).reshape(rows,K)
 w=np.asarray(m['weights'],np.float64);logits=x@w[:,:d].T+w[:,d];au=[];ap=[];base=[]
 for i in range(K):
  known=y[:,i]>=0;t=y[known,i];scores=logits[known,i]
  if len(set(t.tolist()))<2:continue
  au.append(roc_auc_score(t,scores));ap.append(average_precision_score(t,scores));base.append(float(t.mean()))
 metrics={'macroRocAuc':float(np.mean(au)),'macroAveragePrecision':float(np.mean(ap)),'macroConstantPriorAveragePrecision':float(np.mean(base)),'verifiedClasses':len(au),'knownLabelPairs':int((y>=0).sum())}
 for k,v in metrics.items():assert abs(v-n['held'][k])<1e-8,(k,v,n['held'][k])
 assert sha(a.candidate.read_bytes())==before
 report={'schema':'asterion.control.independent-native-feature-fit-reference-assessment/1','nativeSelectedCandidateSha256':before,'nativeHeldAssessmentSha256':sha(a.native_held.read_bytes()),'originalHeldPackedSourceSha256':sha(raw),'independentReferenceMetrics':metrics,'sourceGroupsDisjoint':True,'exactCandidateUnmodified':True,'heldParametersUpdated':False,'generalSelfEvolutionQualified':False}
 a.report.write_text(json.dumps(report,indent=2));print(json.dumps(metrics))
if __name__=='__main__':main()
