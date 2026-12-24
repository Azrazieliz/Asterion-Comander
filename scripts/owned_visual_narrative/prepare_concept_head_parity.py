#!/usr/bin/env python3
"""Verify exact held raster ordering and bind frozen concept logits to original
photo identities. Only aggregate native parity should be distributed."""
import argparse,pathlib,json,numpy as np,hashlib
def main():
 p=argparse.ArgumentParser();p.add_argument('scores',type=pathlib.Path);p.add_argument('narrative_held_embeddings',type=pathlib.Path);p.add_argument('original_jni_probes',type=pathlib.Path);p.add_argument('out',type=pathlib.Path);a=p.parse_args()
 scores=np.load(a.scores,allow_pickle=False);meta=json.loads(a.narrative_held_embeddings.read_text());assert [r['id']for r in meta['rows']]==list(scores['ids'])
 a.out.mkdir(parents=True,exist_ok=True)
 with (a.out/'held-concept-expected.jsonl').open('w')as f:
  for i,r in enumerate(meta['rows']):f.write(json.dumps({'id':r['id'],'rasterSha256':r['rasterSha256'],'expectedLogits':scores['logits'][i].tolist()})+'\n')
 probes=json.loads(a.original_jni_probes.read_text());position={r['id']:i for i,r in enumerate(meta['rows'])}
 for row in probes:
  i=position[row['sourceId']];assert hashlib.sha256(bytes(row['rgb96'])).hexdigest()==meta['rows'][i]['rasterSha256'];row['expectedConceptLogits']=scores['logits'][i].tolist()
 (a.out/'concept-jni-probes.json').write_text(json.dumps(probes))
if __name__=='__main__':main()
