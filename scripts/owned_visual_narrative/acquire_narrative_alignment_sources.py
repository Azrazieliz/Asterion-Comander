#!/usr/bin/env python3
"""Expanded disjoint original visual/text source groups. Human narratives
and class labels are original source data; no external inference. Reuse
exact previously fitted rasters, reserve fresh official test groups, and
retain original source/attribution identities without raw pixel archives."""
import argparse,collections,concurrent.futures,csv,hashlib,io,json,pathlib,time,urllib.request
import numpy as np
from PIL import Image
SIZE=96
def sha(data):return hashlib.sha256(data).hexdigest()
def split(id):return int(sha(("control-original-photo-image-partition/1:"+id).encode())[:8],16)%100
def order(id):return sha(("control-narrative-source-expanded/1:"+id).encode())
def main():
 p=argparse.ArgumentParser();p.add_argument('source',type=pathlib.Path);p.add_argument('out',type=pathlib.Path);p.add_argument('--new-fit',type=int,default=9000);a=p.parse_args();a.out.mkdir(parents=True,exist_ok=True);imgs=a.out/'images';imgs.mkdir(exist_ok=True)
 prior=json.loads((a.source/'verified-presence-source'/'manifest.json').read_bytes())['records'];old=json.loads((a.source/'expanded-selected'/'manifest.json').read_bytes())['records'];excluded=set(prior)|set(old)
 files=['validation-images-with-rotation.csv','test-images-with-rotation.csv','validation-human-image-labels.csv','test-human-image-labels.csv','validation-localized-narrative-captions.jsonl','test-localized-narrative-captions.jsonl']
 pins={f:sha((a.source/f).read_bytes())for f in files};meta={};captions=set()
 for subset in ['validation','test']:
  for r in csv.DictReader(open(a.source/(subset+'-images-with-rotation.csv'))):
   if r['License'].startswith('https://creativecommons.org/licenses/by/')and r['Rotation']in('0','0.0'):meta[r['ImageID']]=(subset,r)
  for line in (a.source/(subset+'-localized-narrative-captions.jsonl')).open():
   r=json.loads(line);id=str(r['image_id'])
   if id in meta and meta[id][0]==subset and isinstance(r.get('caption'),str)and r['caption'].strip():captions.add(id)
 fit_old={id for id,r in prior.items()if r['partition']=='fit'and id in captions}
 fit_fresh=sorted([id for id in captions if meta[id][0]=='validation'and split(id)<70 and id not in excluded],key=order)[:a.new_fit]
 sel=sorted([id for id in captions if meta[id][0]=='validation'and 70<=split(id)<85 and id not in excluded],key=order)[:1000]
 held=sorted([id for id in captions if meta[id][0]=='test'and id not in excluded],key=order)[:1000]
 chosen={id:'fit'for id in fit_old|set(fit_fresh)};chosen.update({id:'selection'for id in sel});chosen.update({id:'held'for id in held})
 annotations=collections.defaultdict(dict)
 for subset in ['validation','test']:
  for r in csv.DictReader(open(a.source/(subset+'-human-image-labels.csv'))):
   id,cls,v=r['ImageID'],r['LabelName'],r['Confidence']
   if id in chosen and r['Source'] in ('verification','crowdsource-verification')and v in('0','1','0.0','1.0'):
    n=int(float(v));oldvalue=annotations[id].get(cls)
    if oldvalue is not None and oldvalue!=n:annotations[id][cls]=-1
    elif oldvalue is None:annotations[id][cls]=n
 print('expanded source targets',collections.Counter(chosen.values()),'prior exact fit reused',len(fit_old),flush=True)
 def download(id):
  path=imgs/(id+'.npy');pin=path.with_suffix('.json')
  if path.exists()and pin.exists():return id,json.loads(pin.read_bytes())
  if id in fit_old:
   orig=a.source/'verified-presence-source'/'images'/(id+'.npy');path.hardlink_to(orig);result=prior[id]['imageSource'];pin.write_text(json.dumps(result));return id,result
  subset,m=meta[id];url=f'https://open-images-dataset.s3.amazonaws.com/{subset}/{id}.jpg'
  for attempt in range(3):
   try:
    with urllib.request.urlopen(urllib.request.Request(url,headers={'User-Agent':'Asterion Original Source Research/1'}),timeout=30)as resp:raw=resp.read(15<<20)
    if not raw:raise ValueError('empty source')
    image=Image.open(io.BytesIO(raw)).convert('RGB');w,h=image.size;scale=min(SIZE/w,SIZE/h);nw=max(1,round(w*scale));nh=max(1,round(h*scale))
    small=image.resize((nw,nh),Image.Resampling.BILINEAR);canvas=Image.new('RGB',(SIZE,SIZE),(128,128,128));canvas.paste(small,((SIZE-nw)//2,(SIZE-nh)//2))
    arr=np.asarray(canvas,dtype=np.uint8);tmp=path.with_suffix('.tmp')
    with tmp.open('wb')as f:np.save(f,arr,allow_pickle=False)
    tmp.replace(path);result={'source':url,'sha256':sha(raw),'sourceBytes':len(raw),'rasterSha256':sha(path.read_bytes()),'sourceWidth':w,'sourceHeight':h};pin.write_text(json.dumps(result));return id,result
   except Exception as e:
    if attempt==2:return id,{'error':str(e)}
    time.sleep(.25*(attempt+1))
 records={};errors={};ordered=sorted(chosen,key=lambda id:(0 if id in fit_old else 1 if chosen[id]=='fit'else 2 if chosen[id]=='selection'else 3,id))
 with concurrent.futures.ThreadPoolExecutor(max_workers=10)as pool:
  for i,(id,r)in enumerate(pool.map(download,ordered)):
   if 'error'in r:errors[id]=r['error']
   else:
    subset,m=meta[id];records[id]={'partition':chosen[id],'originalSplit':subset,'imageSource':r,'labels':{k:v for k,v in annotations[id].items()if v>=0},'license':m['License'],'author':m['Author'],'authorProfileURL':m['AuthorProfileURL'],'originalLandingURL':m['OriginalLandingURL'],'originalMd5':m['OriginalMD5']}
   if(i+1)%200==0:print(f"{i+1}/{len(ordered)}, downloaded={len(records)}, errors={len(errors)}",flush=True)
 manifest={'schema':'asterion.control.original-narrative-alignment-source/1','originalSource':'https://google.github.io/localized-narratives/index.html','originalAnnotationSha256':pins,'records':records,'failedOriginalImages':errors,'partitionBy':'original validation fit hash slots, fresh selection and official test held exclude all previously selected image groups, original fit only reused','originalRasterSize':SIZE,'rasterProfile':'PIL bilinear letterbox neutral128','externalModel':False}
 (a.out/'manifest.json').write_text(json.dumps(manifest,sort_keys=True,separators=(',',':')));print('complete source',len(records),collections.Counter(x['partition']for x in records.values()),len(errors),flush=True)
if __name__=='__main__':main()
