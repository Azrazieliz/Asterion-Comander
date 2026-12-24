#!/usr/bin/env python3
"""Bind frozen original predictions to exact held source in disjoint shards.
Raw corpus stays local; only aggregate evidence and fitted parameters ship."""
import argparse,pathlib,json,hashlib
def main():
 p=argparse.ArgumentParser();p.add_argument('source',type=pathlib.Path);p.add_argument('assessment',type=pathlib.Path);p.add_argument('predictions',type=pathlib.Path);p.add_argument('out',type=pathlib.Path);p.add_argument('--shards',type=int,default=6);a=p.parse_args()
 raw=a.source.read_bytes();assert hashlib.sha256(raw).hexdigest()==json.loads(a.assessment.read_text())['testSha256']
 rows=json.loads(raw);pred=json.loads(a.predictions.read_text());assert len(rows)==len(pred);a.out.mkdir(parents=True,exist_ok=True)
 files=[(a.out/f'part-{i}.jsonl').open('w')for i in range(a.shards)]
 try:
  for i,(r,v) in enumerate(zip(rows,pred)):
   assert r['QuAC_dialog_id']+':'+str(r['Question_no'])==v['id']
   files[i%a.shards].write(json.dumps({'id':v['id'],'history':['','']+r['History'][2:],'question':r['Question'],'expected':v['predicted']},ensure_ascii=False)+'\n')
 finally:
  for f in files:f.close()
if __name__=='__main__':main()
