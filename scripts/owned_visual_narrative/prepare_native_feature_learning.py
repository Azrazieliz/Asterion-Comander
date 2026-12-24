#!/usr/bin/env python3
"""Bind original owned numerical feature batches and explicit verified labels.
Fit/selection and held packing can be executed in distinct invocations."""
import argparse,pathlib,json,hashlib,numpy as np
def main():
 p=argparse.ArgumentParser();p.add_argument('source',type=pathlib.Path);p.add_argument('out',type=pathlib.Path);p.add_argument('--partition',choices=['fit-selection','held'],required=True);a=p.parse_args()
 assessment=json.loads((a.source/'assessment.json').read_text());a.out.mkdir(parents=True,exist_ok=True)
 for part in (['fit','selection']if a.partition=='fit-selection'else ['held']):
  data=np.load(a.source/(part+'-features.npz'),allow_pickle=False);features=np.asarray(data['embedding'],dtype='<f4');labels=np.asarray(data['labels'],dtype=np.int8);ids=[str(i)for i in data['ids']]
  assert len(ids)==len(set(ids))==len(features)==len(labels) and labels.shape[1]==len(assessment['sourceClassIds'])
  raw=features.tobytes()+labels.tobytes();digest=hashlib.sha256(raw).hexdigest();(a.out/(part+'.bin')).write_bytes(raw)
  meta={'schema':'asterion.control.original-packed-feature-source/1','sourceRoot':'open-images-verified-original:'+assessment['originalSourceManifestSha256']+':'+part,'featureIdentity':'asterion.owned.narrative-encoder:'+assessment['originalFittedEncoderSha256']+':normalized-96','featureCount':features.shape[1],'labels':assessment['sourceClassIds'],'groupIds':ids,'packedSha256':digest,'unknownLabelValue':-1}
  (a.out/(part+'.json')).write_text(json.dumps(meta,sort_keys=True));print(part,features.shape,labels.shape,int((labels>=0).sum()),digest)
if __name__=='__main__':main()
