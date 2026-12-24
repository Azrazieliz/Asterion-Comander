#!/usr/bin/env python3
"""Original human-verified image-label supervision, including explicit
negatives; missing labels remain unknown. Fit/selection source groups
disjoint; final held images drawn solely from the official test split."""
import argparse,collections,concurrent.futures,csv,hashlib,io,json,pathlib,time,urllib.request
import numpy as np
from PIL import Image
CLASSES=["Person","Car","Dog","Cat","Bird","Bicycle","Chair","Table","Bottle","Flower","Tree","Horse","Motorcycle","Boat","Building"]
COUNTS={"fit":260,"selection":50,"held":75};SIZE=96
def sha(data):return hashlib.sha256(data).hexdigest()
def split(id):return int(sha(("control-original-photo-image-partition/1:"+id).encode())[:8],16)%100
def main():
 p=argparse.ArgumentParser();p.add_argument('source',type=pathlib.Path);p.add_argument('out',type=pathlib.Path);a=p.parse_args()
 a.out.mkdir(parents=True,exist_ok=True);imgs=a.out/'images';imgs.mkdir(exist_ok=True)
 files=["class-descriptions-boxable.csv","validation-human-image-labels.csv","test-human-image-labels.csv","validation-images-with-rotation.csv","test-images-with-rotation.csv"]
 pins={name:sha((a.source/name).read_bytes())for name in files};names={r['DisplayName']:r['LabelName']for r in csv.DictReader(open(a.source/files[0]))};classes={names[k]:k for k in CLASSES}
 prior=json.loads((a.source/'expanded-selected'/'manifest.json').read_bytes())['records'];old_ids=set(prior)
 meta={};annotations=collections.defaultdict(dict);eligible=collections.defaultdict(set)
 for subset in ["validation","test"]:
  for r in csv.DictReader(open(a.source/(subset+"-images-with-rotation.csv"))):
   if r['License'].startswith('https://creativecommons.org/licenses/by/') and r['Rotation'] in ('0','0.0'):meta[r['ImageID']]=(subset,r)
 for subset in ["validation","test"]:
  for r in csv.DictReader(open(a.source/(subset+'-human-image-labels.csv'))):
   id,cls,confidence=r['ImageID'],r['LabelName'],r['Confidence']
   if id not in meta or meta[id][0]!=subset or cls not in classes or r['Source'] not in ('verification','crowdsource-verification') or confidence not in ('0','1','0.0','1.0'):continue
   v=int(float(confidence))
   if subset=='test':part='held'
   elif split(id)<70:part='fit'
   elif split(id)<85 and id not in old_ids:part='selection'
   else:continue
   old=annotations[id].get(cls)
   if old is not None and old!=v:annotations[id][cls]=-1
   elif old is None:annotations[id][cls]=v
 for id,labels in annotations.items():
  subset=meta[id][0];part='held'if subset=='test'else 'fit'if split(id)<70 else 'selection'
  for cls,v in labels.items():
   if v>=0:eligible[(part,cls,v)].add(id)
 chosen={};coverage={}
 for part,count in COUNTS.items():
  for cls in sorted(classes):
   for v in [0,1]:
    def order(id):return (0 if part=='fit' and id in old_ids else 1,sha(('control-verified-photo-ordinal/1:'+cls+':'+str(v)+':'+id).encode()))
    rows=sorted(eligible[(part,cls,v)],key=order)[:count];coverage[f"{part}:{classes[cls]}:{v}"]=len(rows)
    for id in rows:chosen[id]=part
 print("source candidate scope",len(chosen),collections.Counter(chosen.values()),coverage,flush=True)
 def download(id):
  subset,metadata=meta[id];path=imgs/(id+'.npy');pin=path.with_suffix('.json');url=f'https://open-images-dataset.s3.amazonaws.com/{subset}/{id}.jpg'
  if path.exists()and pin.exists():return id,json.loads(pin.read_bytes())
  for attempt in range(3):
   try:
    orig=a.source/'expanded-selected'/'images'/(id+'.jpg')
    if subset=='validation' and orig.exists():raw=orig.read_bytes()
    else:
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
 records={};errors={}
 ordered=sorted(chosen,key=lambda id:(0 if chosen[id]=='fit'else 1 if chosen[id]=='selection'else 2,id))
 with concurrent.futures.ThreadPoolExecutor(max_workers=10)as pool:
  for i,(id,r)in enumerate(pool.map(download,ordered)):
   if 'error'in r:errors[id]=r['error']
   else:
    subset,metadata=meta[id];records[id]={'partition':chosen[id],'originalSplit':subset,'imageSource':r,'labels':{k:v for k,v in annotations[id].items()if v>=0},
     'license':metadata['License'],'author':metadata['Author'],'authorProfileURL':metadata['AuthorProfileURL'],'originalLandingURL':metadata['OriginalLandingURL'],'originalMd5':metadata['OriginalMD5']}
   if (i+1)%100==0:print(f"{i+1}/{len(ordered)}, downloaded={len(records)}, errors={len(errors)}",flush=True)
 manifest={'schema':'asterion.control.original-verified-photo-presence-source/1','originalSource':'https://storage.googleapis.com/openimages/web/download_v7.html','originalAnnotationSha256':pins,'classes':classes,'records':records,'coverageRequested':coverage,'failedOriginalImages':errors,'partitionBy':'original validation fit/selection SHA slots; selection excludes prior source image groups; held exclusively original official test split','unknownLabelsTreatedAsNegative':False,'originalRasterSize':SIZE,'rasterProfile':'PIL bilinear letterbox neutral128','externalModel':False}
 (a.out/'manifest.json').write_text(json.dumps(manifest,sort_keys=True,separators=(',',':')));print('complete source',len(records),collections.Counter(r['partition']for r in records.values()),len(errors),flush=True)
if __name__=='__main__':main()
