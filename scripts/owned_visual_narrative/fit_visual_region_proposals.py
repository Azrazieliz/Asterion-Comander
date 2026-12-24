#!/usr/bin/env python3
"""Learn geometry/pixel proposal ranking from original human-annotated boxes.
The evaluation is annotated-box coverage, not verified negative background
or object detection. Held images are disjoint from original encoder fit."""
import argparse,pathlib,json,hashlib,io,numpy as np
from PIL import Image,ImageOps
from sklearn.cluster import KMeans
from sklearn.linear_model import LogisticRegression
def sha(x):return hashlib.sha256(x).hexdigest()
def boxes(r,classes):return np.asarray([a['box']for a in r['annotations']if a['label']in classes],np.float32).reshape(-1,4)
def proposals(shapes):
 result={(0.,0.,1.,1.)}
 for w,h in shapes:
  w,h=float(w),float(h);nx=max(1,int(np.ceil((1-w)/max(.06,w*.45)))+1);ny=max(1,int(np.ceil((1-h)/max(.06,h*.45)))+1)
  for a in np.linspace(0,1-w,nx):
   for b in np.linspace(0,1-h,ny):result.add(tuple(round(v,5)for v in(a,b,a+w,b+h)))
 return np.asarray(sorted(result),np.float32)
def iou(a,b):
 if len(b)==0:return np.zeros((len(a),0),np.float32)
 lt=np.maximum(a[:,None,:2],b[None,:,:2]);rb=np.minimum(a[:,None,2:],b[None,:,2:]);d=np.maximum(rb-lt,0);inter=d[:,:,0]*d[:,:,1]
 aa=np.prod(a[:,2:]-a[:,:2],axis=1);bb=np.prod(b[:,2:]-b[:,:2],axis=1)
 return inter/np.maximum(aa[:,None]+bb[None,:]-inter,1e-8)
def intg(a):return np.pad(a.cumsum(0).cumsum(1),((1,0),(1,0)))
def sum_boxes(a,p):
 x0,y0,x1,y1=p.T;return a[y1,x1]-a[y1,x0]-a[y0,x1]+a[y0,x0]
def read_plane(root,r):
 raw=(root/'images'/(r['imageId']+'.jpg')).read_bytes();assert sha(raw)==r['imageSource']['sha256']
 with Image.open(io.BytesIO(raw))as im:return np.asarray(ImageOps.exif_transpose(im).convert('RGB').resize((96,96),Image.Resampling.BILINEAR),np.float32)/255
def coords(p):
 xy=np.concatenate([np.floor(p[:,:2]*96),np.ceil(p[:,2:]*96)],axis=1).astype(int);xy[:,:2]=np.clip(xy[:,:2],0,95);xy[:,2:]=np.clip(xy[:,2:],1,96);xy[:,2:]=np.maximum(xy[:,2:],xy[:,:2]+1);return xy
def geom(p):
 w=p[:,2]-p[:,0];h=p[:,3]-p[:,1];cx=(p[:,0]+p[:,2])/2;cy=(p[:,1]+p[:,3])/2
 return np.stack([cx,cy,w,h,np.log(np.maximum(w,.001)),np.log(np.maximum(h,.001)),w*h,np.abs(cx-.5),np.abs(cy-.5),np.abs(np.log(np.maximum(w,.001)/np.maximum(h,.001)))],1)
def visual(p,im):
 xy=coords(p);area=np.maximum(1,(xy[:,2]-xy[:,0])*(xy[:,3]-xy[:,1]));gray=im.mean(2);gradient=np.zeros_like(gray);gradient[1:,:]+=np.abs(np.diff(gray,axis=0));gradient[:,1:]+=np.abs(np.diff(gray,axis=1))
 m=sum_boxes(intg(gray),xy)/area;var=np.maximum(0,sum_boxes(intg(gray**2),xy)/area-m*m);g=sum_boxes(intg(gradient),xy)/area
 inset=xy.copy();shrink=np.maximum(1,((xy[:,2:]-xy[:,:2])*.18).astype(int));inset[:,:2]+=shrink;inset[:,2:]-=shrink;valid=(inset[:,2]>inset[:,0])&(inset[:,3]>inset[:,1]);inset[~valid]=xy[~valid];innerarea=np.maximum(1,(inset[:,2]-inset[:,0])*(inset[:,3]-inset[:,1]));inside=sum_boxes(intg(gradient),inset)/innerarea
 sat=im.max(2)-im.min(2);s=sum_boxes(intg(sat),xy)/area
 return np.stack([m,var,g,inside,g-inside,s,g/(gradient.mean()+1e-4),var/(gray.var()+1e-4)],1)
def fit(root,manifest,p,out):
 rng=np.random.default_rng(20261224);X=[];Y=[];G=geom(p);count=0
 for uid,r in sorted(manifest['records'].items()):
  if r['partition']!='fit':continue
  gt=boxes(r,manifest['classes']);m=iou(p,gt);best=m.max(1)if m.shape[1]else np.zeros(len(p));positive=np.where(best>=.5)[0];negative=np.where(best<.3)[0]
  if not len(positive):continue
  # Fit sampling only, deterministic and not used as an inference cap.
  a=rng.choice(positive,min(64,len(positive)),replace=False);b=rng.choice(negative,min(96,len(negative)),replace=False);ix=np.concatenate([a,b])
  im=read_plane(root,r);X.append(np.concatenate([G[ix],visual(p[ix],im)],1));Y.append(np.concatenate([np.ones(len(a)),np.zeros(len(b))]));count+=1
  if count%300==0:print('original proposal fit images',count,flush=True)
 x=np.concatenate(X);y=np.concatenate(Y);models=[]
 for mode,f in [('geometry',10),('geometry-and-pixels',18)]:
  m=LogisticRegression(C=.1,max_iter=500,solver='liblinear',random_state=20261224).fit(x[:,:f],y)
  models.append((mode,m.coef_[0].astype(np.float32),float(m.intercept_[0])))
 np.savez_compressed(out/'models.npz',anchors=p,geometryW=models[0][1],geometryB=models[0][2],visualW=models[1][1],visualB=models[1][2])
 return models
def assess(root,manifest,p,models,part,out=None):
 G=geom(p);r={mode:{str(k):{'boxes':0,'coveredAtIoU50':0,'coveredAtIoU70':0}for k in (32,64,128)}for mode,_,_ in models};rows=[];n=0
 for uid,m in sorted(manifest['records'].items()):
  if m['partition']!=part:continue
  gt=boxes(m,manifest['classes']);overlap=iou(p,gt);im=read_plane(root,m);F=np.concatenate([G,visual(p,im)],1);n+=1
  for mode,w,b in models:
   scores=F[:,:len(w)]@w+b;indices=np.argsort(-scores,kind='stable')
   for k in (32,64,128):
    pmax=overlap[indices[:k]].max(0)if len(gt)else np.zeros(0)
    q=r[mode][str(k)];q['boxes']+=len(gt);q['coveredAtIoU50']+=int((pmax>=.5).sum());q['coveredAtIoU70']+=int((pmax>=.7).sum())
   if out and mode=='geometry-and-pixels':rows.append({'imageId':uid,'rankedProposalBoxes':p[indices[:128]].tolist()})
  if n%100==0:print('original proposal assessment',part,n,flush=True)
 for mode in r:
  for k,q in r[mode].items():q['recallAtIoU50']=q['coveredAtIoU50']/max(1,q['boxes']);q['recallAtIoU70']=q['coveredAtIoU70']/max(1,q['boxes'])
 if out:out.write_text(json.dumps(rows))
 return {'images':n,'candidateCountPerImage':len(p),'rankings':r}
def main():
 a=argparse.ArgumentParser();a.add_argument('source',type=pathlib.Path);a.add_argument('out',type=pathlib.Path);args=a.parse_args();args.out.mkdir(parents=True,exist_ok=True)
 root=args.source/'expanded-selected';raw=(root/'manifest.json').read_bytes();m=json.loads(raw);fit_boxes=np.concatenate([boxes(r,m['classes'])for r in m['records'].values()if r['partition']=='fit']);wh=np.maximum(fit_boxes[:,2:]-fit_boxes[:,:2],.01)
 km=KMeans(n_clusters=12,random_state=20261224,n_init=10).fit(np.log(wh));shapes=np.exp(km.cluster_centers_).clip(.01,1.);p=proposals(shapes);print('original fit anchor shapes',shapes.tolist(),'all evaluated geometry candidates',len(p),flush=True)
 models=fit(root,m,p,args.out);sel=assess(root,m,p,models,'selection');frozen={'schema':'asterion.control.owned-visual-region-proposals/1','originalSourceManifestSha256':sha(raw),'fitBoxCount':len(fit_boxes),'learnedAnchorShapes':shapes.tolist(),'originalGeometryCandidateCount':len(p),'selection':sel,'weightsSha256':sha((args.out/'models.npz').read_bytes()),'sourceAnnotationMatchNotVerifiedBackground':True,'externalModel':False,'heldPreviouslyAssessedForDifferentRegionDetectorObjective':True};(args.out/'selection-frozen.json').write_text(json.dumps(frozen,indent=2));print('original proposal ranking frozen',sel,flush=True)
 held=assess(root,m,p,models,'held',args.out/'held-proposals-local.json');final={**frozen,'heldOpenedAfterSelectionFrozen':True,'heldParametersUpdated':False,'held':held,'arbitraryObjectDetectionEstablished':False,'qualifiedSourceAnnotationProposalRanking':held['rankings']['geometry-and-pixels']['64']['recallAtIoU50']>held['rankings']['geometry']['64']['recallAtIoU50']};(args.out/'assessment.json').write_text(json.dumps(final,indent=2));print(json.dumps(final),flush=True)
if __name__=='__main__':main()
