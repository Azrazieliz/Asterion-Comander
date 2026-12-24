#!/usr/bin/env python3
"""Pack a source-trained folded visual narrative encoder, preserving all f32
weights exactly. Qualification is tied to actual unseen source assessment."""
import argparse,hashlib,json,pathlib,numpy as np
def sha(x):return hashlib.sha256(x).hexdigest()
def main():
 p=argparse.ArgumentParser();p.add_argument('fitted',type=pathlib.Path);p.add_argument('out',type=pathlib.Path);a=p.parse_args()
 a.out.mkdir(parents=True,exist_ok=True)
 assessment=(a.fitted/'assessment.json').read_bytes();r=json.loads(assessment);raw=(a.fitted/'alignment-joint.npz').read_bytes()
 assert r['qualified'] and r['externalModel'] is False and r['heldOpenedAfterSelectionFrozen'] and not r['heldParametersUpdated']
 assert sha(raw)==r['modelSha256']
 model=np.load(a.fitted/'alignment-joint.npz',allow_pickle=False);parts=[];tensors={};offset=0
 for name in [*(x for i in range(5) for x in (f'w{i}',f'b{i}')),'imageW','textW','idf']:
  arr=np.asarray(model[name],dtype='<f4',order='C');assert np.all(np.isfinite(arr))
  data=arr.tobytes();tensors[name]={'offsetBytes':offset,'bytes':len(data),'shape':list(arr.shape),'sha256':sha(data)};parts.append(data);offset+=len(data)
 packed=b''.join(parts);(a.out/'original-narrative-encoder.f32').write_bytes(packed)
 (a.out/'original-narrative-encoder-assessment.json').write_bytes(assessment)
 manifest={'schema':'asterion.control.owned-visual-narrative-runtime/1','originalFittedModelSha256':sha(raw),'packedModelSha256':sha(packed),'assessmentSha256':sha(assessment),'sourceManifestSha256':r['sourceManifestSha256'],'architecture':[[2,12],[2,20],[2,32],[1,48],[1,48]],'rasterSide':96,'embedding':96,'textFeatures':2048,'preprocessing':'RGB letterbox 96 square, bilinear; neutral 128 padding; normalize to [-1,1]','tensors':tensors,'externalModel':False,'groundedGeneralMeaningEstablished':False}
 (a.out/'original-narrative-encoder-runtime.json').write_text(json.dumps(manifest,sort_keys=True,indent=2)+'\n')
 print(json.dumps({'packedBytes':len(packed),'packedModelSha256':sha(packed),'tensors':len(tensors)}))
if __name__=='__main__':main()
