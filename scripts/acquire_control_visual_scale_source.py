#!/usr/bin/env python3
"""Expand original visual learning data without any pretrained model.
The fit/held group assignment and exact public licensed annotation source
are frozen before downloads. Only fit images are acquired in the first phase.
"""
import argparse,collections,concurrent.futures,csv,hashlib,io,json,pathlib,urllib.request
from PIL import Image

def sha(x):return hashlib.sha256(x).hexdigest()
def write(p,v):p.write_text(json.dumps(v,indent=2))
def groups(path):
    if not path.exists():return set()
    r=json.loads(path.read_bytes());
    if isinstance(r,dict):return set(r)
    return {str(x.get('id',x.get('image',x.get('sourceGroup',x.get('sourceImageId',''))))) for x in r if isinstance(x,dict)}-{''}
def prepare(a):
    root=a.root;old=json.loads((root/'control-visual-large-source/manifest.json').read_bytes())['classIds'];prior=set()
    files=[root/'control-visual-large-source/crop-metadata.json',root/'control-visual-expanded-held/crop-metadata.json',root/'control-hierarchical-visual-proposals/acquired.json',root/'control-hierarchical-visual-proposals/held-acquired.json']
    files += [root/'control-integrated-intelligence-20261224/native/control-intelligence/assets/visual/original-narrative-prototypes.json']
    for key in ('fit','selection','held'):files.append(pathlib.Path('/tmp/control-visual-metric-learning')/(key+'.json'))
    for loc in ('/tmp/control-joint-visual-held/original-images.json','/tmp/control-reserved-visual-graphs/original-image-attribution.json','/tmp/control-automatic-scene-fresh/original-images.json','/tmp/control-automatic-scene-fresh-second/original-images.json'):files.append(pathlib.Path(loc))
    for f in files:prior.update(groups(f))
    metadata=root/'control-visual-joint-original/validation-images-with-rotation.csv';annotations=root/'control-visual-box-original/validation-annotations-bbox.csv';meta={r['ImageID']:r for r in csv.DictReader(open(metadata))if r['ImageID']not in prior and r['Rotation']in('0','0.0')and r['License'].startswith(('https://creativecommons.org/licenses/by/','http://creativecommons.org/licenses/by/'))}
    buckets=collections.defaultdict(dict)
    for r in csv.DictReader(open(annotations)):
        gid=r['ImageID'];label=r['LabelName'];
        if gid not in meta or any(r[k]!='0'for k in('IsGroupOf','IsDepiction','IsInside')):continue
        b=[float(r[k])for k in('XMin','YMin','XMax','YMax')];
        if not (0<=b[0]<b[2]<=1 and 0<=b[1]<b[3]<=1):continue
        # A photograph can train only one assigned group across all classes.
        rank=sha(json.dumps(['native-raw-scale-source/1',gid,label,b],separators=(',',':')).encode());previous=buckets[label].get(gid)
        if previous is None or rank<previous[0]:buckets[label][gid]=(rank,b)
    extra=sorted((label for label,rows in buckets.items()if label not in old and len(rows)>=a.fit_per_class+a.held_per_class),key=lambda l:sha(('new-source-class/1:'+l).encode()))[:a.new_classes]
    classes=sorted(set(old)|set(extra));selected=[];used=set(prior)
    for label in sorted(classes,key=lambda l:(len(buckets[l]),l)):
        chosen=sorted((rank,gid,b)for gid,(rank,b)in buckets[label].items()if gid not in used)
        n=min(len(chosen),a.fit_per_class+a.held_per_class);held=min(a.held_per_class,max(1,n//5))if n>1 else 0;fit=n-held
        for i,(_,gid,b) in enumerate(chosen[:n]):
            used.add(gid);m=meta[gid];selected.append({'id':gid,'classId':label,'partition':'fit'if i<fit else'held','box':b,'license':m['License'],'author':m['Author'],'authorProfileURL':m['AuthorProfileURL'],'originalLandingURL':m['OriginalLandingURL'],'imageURL':f'https://open-images-dataset.s3.amazonaws.com/validation/{gid}.jpg'})
    write(a.out/'selected.json',selected);plan={'schema':'asterion.control.original-raw-visual-scale-plan/1','originalMetadataSha256':sha(metadata.read_bytes()),'originalAnnotationsSha256':sha(annotations.read_bytes()),'excludedPreviousSourceGroups':len(prior),'excludedPreviousGroupsSha256':sha('\n'.join(sorted(prior)).encode()),'classIds':classes,'originalKnownClasses':len(old),'additionalClasses':len(extra),'plannedFitGroups':sum(r['partition']=='fit'for r in selected),'plannedHeldGroups':sum(r['partition']=='held'for r in selected),'selectionSha256':sha((a.out/'selected.json').read_bytes()),'heldImagesOpened':False,'externalModel':False};write(a.out/'plan.json',plan);print(json.dumps(plan),flush=True)

def acquire(a,partition):
    plan=json.loads((a.out/'plan.json').read_bytes());selected=json.loads((a.out/'selected.json').read_bytes());assert sha((a.out/'selected.json').read_bytes())==plan['selectionSha256'];rows=[r for r in selected if r['partition']==partition];target=a.out/partition;target.mkdir(exist_ok=True)
    def download(r):
        try:
            request=urllib.request.Request(r['imageURL'],headers={'User-Agent':'Asterion Original Source Research/1'})
            with urllib.request.urlopen(request,timeout=35)as stream:raw=stream.read(32<<20)
            with Image.open(io.BytesIO(raw))as im:
                im=im.convert('RGB');w,h=im.size;x0,y0,x1,y1=r['box'];bounds=(max(0,int(x0*w)),max(0,int(y0*h)),min(w,max(1,int(x1*w+.999))),min(h,max(1,int(y1*h+.999))));crop=im.crop(bounds).resize((96,96),Image.Resampling.BILINEAR).tobytes()
            return dict(r,sourceSha256=sha(raw),sourceBytes=len(raw),rasterSha256=sha(crop)),crop
        except Exception as e:return dict(r,error=str(e)[:250]),None
    results=[];fail=[]
    # The output stores only original-source-attributed preprocessed pixels;
    # actual full-source byte digests and licensing remain attached per row.
    with (target/'crops.bin').open('wb')as f,concurrent.futures.ThreadPoolExecutor(max_workers=a.lanes)as pool:
        for i,(r,crop) in enumerate(pool.map(download,rows)):
            if crop is None:fail.append(r)
            else:r['cropIndex']=len(results);f.write(crop);results.append(r)
            if(i+1)%100==0:print(partition,'actual source photos',len(results),'of',i+1,'/',len(rows),flush=True)
    write(target/'crop-metadata.json',results);write(target/'failed-photos.json',fail);manifest={'schema':'asterion.control.original-raw-visual-scale-source/1','classIds':plan['classIds'],'partitions':{partition:{'rows':len(results),'imageGroups':len({r['id']for r in results})}},'sourcePhotoFailures':len(fail),'originalPlanSha256':sha((a.out/'plan.json').read_bytes()),'originalRasterBytesSha256':sha((target/'crops.bin').read_bytes()),'originalMetadataSha256':sha((target/'crop-metadata.json').read_bytes()),'externalModel':False};write(target/'manifest.json',manifest);print(json.dumps(manifest),flush=True)
def main():
 p=argparse.ArgumentParser();p.add_argument('--root',type=pathlib.Path,required=True);p.add_argument('--out',type=pathlib.Path,required=True);p.add_argument('--phase',choices=['prepare','fit','held'],required=True);p.add_argument('--fit-per-class',type=int,default=80);p.add_argument('--held-per-class',type=int,default=20);p.add_argument('--new-classes',type=int,default=40);p.add_argument('--lanes',type=int,default=12);a=p.parse_args();a.out.mkdir(parents=True,exist_ok=True)
 if a.phase=='prepare':prepare(a)
 else:acquire(a,a.phase)
if __name__=='__main__':main()
