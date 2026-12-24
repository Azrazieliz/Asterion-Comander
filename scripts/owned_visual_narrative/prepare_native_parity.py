#!/usr/bin/env python3
"""Replay held original source rasters through the packed calibrated model and
prepare native parity expectations after the training selection was frozen."""
import argparse,hashlib,json,pathlib,numpy as np,sys
p=argparse.ArgumentParser();p.add_argument('source',type=pathlib.Path);p.add_argument('out',type=pathlib.Path);a=p.parse_args();source=a.source
sys.path.insert(0,str(source))
import train_original_photo_detector as conv
from fit_original_visual_narrative_alignment import source_rows,text_matrix,unit,candidate_sets,assess
raw=(source/'narrative-expanded-source/manifest.json').read_bytes();manifest=json.loads(raw)
result=json.load(open(source/'narrative-joint-fitted/assessment.json'));assert result['sourceManifestSha256']==hashlib.sha256(raw).hexdigest() and result['heldOpenedAfterSelectionFrozen']
test=source/'test-localized-narrative-captions.jsonl';assert hashlib.sha256(test.read_bytes()).hexdigest()==result['testCaptionSha256']
wanted={id for id,r in manifest['records'].items()if r['partition']=='held'}
captions={}
for l in test.open():
 r=json.loads(l);id=str(r.get('image_id'));caption=r.get('caption')
 if id in wanted and isinstance(caption,str)and caption.strip()and id not in captions:captions[id]=caption
rows=source_rows(source/'narrative-expanded-source',manifest,captions,{'held'});assert len(rows)==1000
weights=np.load(source/'narrative-joint-fitted/alignment-joint.npz');conv.CONFIG=[(2,12),(2,20),(2,32),(1,48),(1,48)]
net=conv.Net(1,np.ones((3,2),np.float32))
for i,_ in enumerate(conv.CONFIG):
 net.params[f'w{i}']=weights[f'w{i}'];net.params[f'b{i}']=weights[f'b{i}'];net.params[f'g{i}'][:]=np.sqrt(1.0001);net.params[f'r{i}'][:]=0;net.bn[i][0][:]=0;net.bn[i][1][:]=1
images=[]
for i in range(0,len(rows),32):
 x=np.stack([r[2]for r in rows[i:i+32]]).astype(np.float32)/127.5-1
 for l in range(5):x,_=net.conv(x,l,False)
 n,h,w,c=x.shape
 pieces=[x[:,y0:y1,x0:x1].mean((1,2))for y0,y1,x0,x1 in [(0,h,0,w),(0,h//2,0,w//2),(0,h//2,w//2,w),(h//2,h,0,w//2),(h//2,h,w//2,w)]]
 pieces.append(x.reshape(n,h*w,c).max(1));images.append(unit(np.concatenate(pieces,1)@weights['imageW'])[0])
image=np.concatenate(images);t,_=text_matrix(rows,weights['idf']);text=unit(t@weights['textW'])[0]
sets=candidate_sets(rows);evaluation=assess(image,text,sets)
assert all(evaluation[d]['top1']==result['held'][d]['top1'] and evaluation[d]['top3']==result['held'][d]['top3']for d in evaluation),evaluation
out=a.out;out.mkdir(parents=True,exist_ok=True)
with (out/'held-original-rgb.bin').open('wb')as f:
 for r in rows:f.write(np.asarray(r[2],dtype=np.uint8).tobytes())
(out/'held-original-embeddings.json').write_text(json.dumps({'modelSha256':result['modelSha256'],'sourceManifestSha256':result['sourceManifestSha256'],'expected':evaluation,'rows':[{'id':r[0],'caption':r[3],'rasterSha256':hashlib.sha256(r[2].tobytes()).hexdigest(),'image':image[i].tolist(),'text':text[i].tolist(),'candidates':sets[i].tolist()}for i,r in enumerate(rows)]},ensure_ascii=False))
print(json.dumps({'rows':len(rows),'packedPythonReplay':evaluation},sort_keys=True),flush=True)
