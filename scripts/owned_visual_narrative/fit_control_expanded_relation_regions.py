#!/usr/bin/env python3
"""Learn a larger original relation-region vocabulary from source boxes.
Original owned encoder frozen. Data collection and selection use validation
fit/selection only. Raw original photos stay transient, with source attribution
and raw/crop digest retained. No external vision model or generated labels.
"""
import argparse,collections,concurrent.futures,csv,hashlib,io,json,math,os,pathlib,sys,time,urllib.request
os.environ["OPENBLAS_NUM_THREADS"]="1"
os.environ["OMP_NUM_THREADS"]="1"
import numpy as np
from PIL import Image,ImageOps
from sklearn.linear_model import LogisticRegression
def sha(x):return hashlib.sha256(x).hexdigest()
def partition(id):
 n=int(sha(("control-original-photo-image-partition/1:"+id).encode())[:8],16)%100
 return "fit"if n<70 else "selection"if n<85 else "held"
def crop(im,box):
 w,h=im.size;x0,y0,x1,y1=box
 left=max(0,min(w-1,math.floor(x0*w)));top=max(0,min(h-1,math.floor(y0*h)));right=max(left+1,min(w,math.ceil(x1*w)));bottom=max(top+1,min(h,math.ceil(y1*h)))
 c=im.crop((left,top,right,bottom));w,h=c.size;s=96/max(w,h);nw,nh=max(1,round(w*s)),max(1,round(h*s))
 out=Image.new("RGB",(96,96),(128,128,128));out.paste(c.resize((nw,nh),Image.Resampling.BILINEAR),((96-nw)//2,(96-nh)//2));return np.asarray(out,dtype=np.uint8)
def decoder(repo):
 path=repo/"native/control-intelligence/assets/visual";m=json.loads((path/"original-narrative-encoder-runtime.json").read_text());raw=(path/"original-narrative-encoder.f32").read_bytes()
 assert sha(raw)==m["packedModelSha256"] and not m["externalModel"]
 tensors={}
 for n,t in m["tensors"].items():
  b=raw[t["offsetBytes"]:t["offsetBytes"]+t["bytes"]];assert sha(b)==t["sha256"]
  tensors[n]=np.frombuffer(b,dtype="<f4").reshape(t["shape"])
 # Source runtime convolution exactly matches folded source parameters.
 sys.path.insert(0,str(repo/"scripts/owned_visual_narrative"))
 import train_original_photo_detector as conv
 conv.CONFIG=[(2,12),(2,20),(2,32),(1,48),(1,48)];net=conv.Net(1,np.ones((3,2),np.float32))
 for i,_ in enumerate(conv.CONFIG):
  net.params[f"w{i}"]=tensors[f"w{i}"];net.params[f"b{i}"]=tensors[f"b{i}"];net.params[f"g{i}"][:]=np.sqrt(1.0001);net.params[f"r{i}"][:]=0;net.bn[i][0][:]=0;net.bn[i][1][:]=1
 def pooled(batch):
  x=np.stack(batch).astype(np.float32)/127.5-1
  for i in range(5):x,_=net.conv(x,i,False)
  n,h,w,c=x.shape
  pieces=[x[:,y0:y1,x0:x1].mean((1,2))for y0,y1,x0,x1 in [(0,h,0,w),(0,h//2,0,w//2),(0,h//2,w//2,w),(h//2,h,0,w//2),(h//2,h,w//2,w)]]
  pieces.append(x.reshape(n,h*w,c).max(1));return np.concatenate(pieces,1).astype(np.float32)
 return m,pooled
def fit_plan(a):
 source=a.source
 labels={r["LabelName"]:r["DisplayName"]for r in csv.DictReader(open(source/"class-descriptions-boxable.csv"))}
 metadata={r["ImageID"]:r for r in csv.DictReader(open(source/"validation-images-with-rotation.csv"))if r["License"].startswith("https://creativecommons.org/licenses/by/")and r["Rotation"]in ("0","0.0")}
 groups=collections.defaultdict(set)
 for r in csv.DictReader(open(source/"validation-annotations-vrd.csv")):
  id=r["ImageID"]
  if id not in metadata or partition(id)=="held":continue
  for j in ('1','2'):
   label=r["LabelName"+j]
   if label not in labels:continue
   b=tuple(float(r[k+j])for k in ("XMin","YMin","XMax","YMax"))
   if 0<=b[0]<b[2]<=1 and 0<=b[1]<b[3]<=1:groups[partition(id),label].add((id,b))
 ids=sorted(label for label in labels if len(groups["fit",label])>=20 and len(groups["selection",label])>=4)
 selected=[];coverage={}
 for label in ids:
  for part,limit in (("fit",160),("selection",40)):
   possible=sorted(groups[part,label],key=lambda x:sha((f"control-expanded-relation-crop-order/1:{part}:{label}:"+json.dumps(x)).encode()))
   # Prefer independent photos before selecting a second distinct region in
   # the same photo. The sample size is an explicit experiment design.
   unique=[];repeat=[];images=set()
   for row in possible:
    if row[0]in images:repeat.append(row)
    else:images.add(row[0]);unique.append(row)
   chosen=(unique+repeat)[:limit]
   coverage[f"{part}:{label}"]={"available":len(possible),"sampled":len(chosen)}
   selected.extend({"id":uid,"box":list(b),"classId":label,"partition":part}for uid,b in chosen)
 return ids,labels,metadata,selected,coverage
def download_features(a,rows,metadata,split,pooled,destination):
 destination.mkdir(parents=True,exist_ok=True)
 grouped=collections.defaultdict(list)
 for row in rows:grouped[row["id"]].append(row)
 original_images={};failures={};all_meta=[];features=[];queue=[]
 rasters=(destination/"crops.bin").open("wb")
 def download(pair):
  uid,boxes=pair;url=f"https://open-images-dataset.s3.amazonaws.com/{split}/{uid}.jpg"
  for i in range(3):
   try:
    with urllib.request.urlopen(urllib.request.Request(url,headers={"User-Agent":"Asterion Original Source Research/1"}),timeout=30)as r:raw=r.read(15<<20)
    if not raw:raise ValueError("empty source")
    with Image.open(io.BytesIO(raw))as im:
     im=ImageOps.exif_transpose(im).convert("RGB")
     images=[crop(im,b["box"])for b in boxes]
    m=metadata[uid]
    return uid,boxes,images,{"source":url,"sha256":sha(raw),"bytes":len(raw),"originalLandingURL":m["OriginalLandingURL"],"author":m["Author"],"authorProfileURL":m["AuthorProfileURL"],"license":m["License"]}
   except Exception as e:
    if i==2:return uid,boxes,[],{"error":str(e)}
    time.sleep(.15*(i+1))
 try:
  with concurrent.futures.ThreadPoolExecutor(max_workers=6)as pool:
   for i,(uid,boxes,images,source)in enumerate(pool.map(download,sorted(grouped.items()))):
    if "error"in source:failures[uid]=source["error"];continue
    original_images[uid]=source
    for b,rgb in zip(boxes,images):
     raw=rgb.tobytes();rasters.write(raw);all_meta.append({**b,"rasterSha256":sha(raw)});queue.append(rgb)
     if len(queue)>=32:features.append(pooled(queue));queue.clear()
    if (i+1)%100==0:print(split,"images",i+1,len(grouped),"crops",len(all_meta),flush=True)
  if queue:features.append(pooled(queue))
 finally:rasters.close()
 np.save(destination/"features.npy",np.concatenate(features,axis=0))
 (destination/"crop-metadata.json").write_text(json.dumps(all_meta,sort_keys=True))
 (destination/"original-image-attribution.json").write_text(json.dumps(original_images,sort_keys=True))
 (destination/"failed-images.json").write_text(json.dumps(failures,sort_keys=True))
 print(json.dumps({"split":split,"originalImages":len(original_images),"failedImages":len(failures),"crops":len(all_meta)}),flush=True)
def metrics(logits,y,k):
 rank=np.argsort(-logits,axis=1,kind="stable");top=rank[:,0]
 return {"boxes":len(y),"top1":int((top==y).sum()),"top3":int(np.sum((rank[:,:3]==y[:,None]).any(1))),"macroTop1":float(np.mean([(top[y==i]==i).mean()for i in range(k)if (y==i).any()]))}
def train(a):
 m,pooled=decoder(a.repo);ids,labels,meta,rows,coverage=fit_plan(a)
 root=a.out/"fit-selection";root.mkdir(parents=True,exist_ok=True)
 pins={f:sha((a.source/f).read_bytes())for f in ("class-descriptions-boxable.csv","validation-annotations-vrd.csv","validation-images-with-rotation.csv")}
 plan={"sourceAnnotationSha256":pins,"split":"original validation whole-image SHA partition, fit<70, selection 70-84, held excluded","minimumFitSupport":20,"minimumSelectionSupport":4,"maximumFitClassSample":160,"maximumSelectionClassSample":40,"selectedClassIds":ids,"sourceClassNames":[labels[x]for x in ids],"sourceCoverageBeforeAcquisition":coverage,"rows":rows}
 (root/"sampling-plan.json").write_text(json.dumps(plan,sort_keys=True))
 if not (root/"features.npy").exists():download_features(a,rows,meta,"validation",pooled,root)
 f=np.load(root/"features.npy");data=json.loads((root/"crop-metadata.json").read_text())
 assert len(f)==len(data)
 idx={c:i for i,c in enumerate(ids)};y=np.array([idx[r["classId"]]for r in data]);fit=np.array([r["partition"]=="fit"for r in data]);sel=~fit
 assert set(y[fit])==set(range(len(ids))) and set(y[sel])==set(range(len(ids)))
 assert {r["id"]for r in data if r["partition"]=="fit"}.isdisjoint(r["id"]for r in data if r["partition"]=="selection")
 best=None;choices=[]
 for c in (.01,.1,1.,10.):
  model=LogisticRegression(C=c,class_weight="balanced",max_iter=1000,random_state=20261224)
  model.fit(f[fit],y[fit]);w=model.coef_.T.astype(np.float32);b=model.intercept_.astype(np.float32);r=metrics(f[sel]@w+b,y[sel],len(ids));choices.append({"C":c,**r});print("selection",choices[-1],flush=True)
  if best is None or r["macroTop1"]>best[0]:best=(r["macroTop1"],c,w,b,r)
 _,c,w,b,r=best;pack=np.concatenate([w.ravel(),b]).astype("<f4").tobytes();(a.out/"weights.f32").write_bytes(pack)
 result={"schema":"asterion.control.owned-expanded-relation-region-head/1","originalFittedEncoderSha256":m["originalFittedModelSha256"],"packedEncoderSha256":m["packedModelSha256"],"weightsSha256":sha(pack),"originalAnnotations":pins,"samplingPlanSha256":sha((root/"sampling-plan.json").read_bytes()),"originalImageAttributionSha256":sha((root/"original-image-attribution.json").read_bytes()),"sourceClassIds":ids,"sourceClassNames":[labels[x]for x in ids],"featureCount":288,"fitBoxes":int(fit.sum()),"selectionBoxes":int(sel.sum()),"selection":r,"selectionChoices":choices,"regularizationC":c,"originalFitSelectionOnly":True,"heldParametersUpdated":False,"heldOpenedAfterSelectionFrozen":False,"externalModel":False,"objectDetectionEstablished":False,"generalVisualQualified":False}
 (a.out/"selection-frozen.json").write_text(json.dumps(result,indent=2,sort_keys=True)+"\n")
 print(json.dumps(result),flush=True)
if __name__=="__main__":
 p=argparse.ArgumentParser();p.add_argument("--source",type=pathlib.Path,required=True);p.add_argument("--repo",type=pathlib.Path,required=True);p.add_argument("--out",type=pathlib.Path,required=True);a=p.parse_args();a.out.mkdir(parents=True,exist_ok=True);train(a)
