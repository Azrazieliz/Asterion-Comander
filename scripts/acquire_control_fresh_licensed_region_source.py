#!/usr/bin/env python3
"""Bounded original Open Images photo-region acquisition. Official annotated
validation photos supply fit/selection; separately grouped test photos are
reserved and NEVER downloaded until a frozen candidate exists. Exclude known
previous source/evaluation image IDs, preserve original per-photo attribution,
exact JPEG SHA and exact derived crop SHA; no external model or DAVIS fit data.
Official CSV streams are hashed without storing these large source files.
"""
import argparse, csv, hashlib, heapq, io, json, pathlib, urllib.request, collections, concurrent.futures, re, math, time
from PIL import Image,ImageOps
import numpy as np
OFFICIAL={
 'val-boxes':'https://storage.googleapis.com/openimages/v5/validation-annotations-bbox.csv',
 'test-boxes':'https://storage.googleapis.com/openimages/v5/test-annotations-bbox.csv',
 'val-meta':'https://storage.googleapis.com/openimages/2018_04/validation/validation-images-with-rotation.csv',
 'test-meta':'https://storage.googleapis.com/openimages/2018_04/test/test-images-with-rotation.csv'}
def sha(b):return hashlib.sha256(b).hexdigest()
def write(p,v):p.write_text(json.dumps(v,indent=2,sort_keys=True))
def known_ids(asset):
    out=set()
    # Restrict to existing authorized project source attribution, not private files.
    pattern=re.compile(r'^[0-9a-f]{16}$')
    def walk(v):
        if isinstance(v,dict):
            for k,x in v.items():
                if pattern.match(k):out.add(k)
                if isinstance(x,str) and pattern.match(x):out.add(x)
                elif isinstance(x,(dict,list)):walk(x)
        elif isinstance(v,list):
            for x in v:
                if isinstance(x,str)and pattern.match(x):out.add(x)
                elif isinstance(x,(dict,list)):walk(x)
    for f in asset.glob('*.json'):
        try:walk(json.loads(f.read_bytes()))
        except (ValueError,OSError):pass
    return out
class HashReader(io.RawIOBase):
    def __init__(self,url):
        self.src=urllib.request.urlopen(urllib.request.Request(url,headers={'User-Agent':'Asterion Original Source Research/1'}),timeout=90);self.h=hashlib.sha256();self.n=0;self.expected_bytes=int(self.src.headers.get('Content-Length')or'0')
    def readable(self):return True
    def readinto(self,b):
        data=self.src.read(len(b));n=len(data);b[:n]=data;self.h.update(data);self.n+=n;return n
    def close(self):self.src.close();super().close()
def stream_csv(name,consumer):
    url=OFFICIAL[name];raw=HashReader(url);txt=io.TextIOWrapper(io.BufferedReader(raw,buffer_size=1<<20),encoding='utf-8',newline='');count=0
    try:
        for r in csv.DictReader(txt):
            consumer(r);count+=1
        assert not raw.expected_bytes or raw.n==raw.expected_bytes, ('truncated original official CSV stream',name,raw.n,raw.expected_bytes);return {'url':url,'sha256':raw.h.hexdigest(),'bytes':raw.n,'declaredContentLength':raw.expected_bytes,'completeDeclaredByteExtent':not raw.expected_bytes or raw.n==raw.expected_bytes,'rows':count}
    finally:txt.close()
def scan_boxes(name,exclude,allowed,quota,held=False,salt="fresh-region-partition"):
    heap=collections.defaultdict(list);counts=collections.Counter();seen=collections.defaultdict(set)
    def visit(r):
        gid=r['ImageID'];label=r['LabelName']
        if gid in exclude or label not in allowed or any(r.get(k,'0')!='0' for k in ('IsGroupOf','IsDepiction','IsInside')):return
        b=[float(r[k])for k in ('XMin','YMin','XMax','YMax')]
        if not(0<=b[0]<b[2]<=1 and 0<=b[1]<b[3]<=1)or(b[2]-b[0])*(b[3]-b[1])<.009:return
        part='held'if held else ('selection'if int(sha((salt+':'+gid).encode())[:8],16)%4==0 else 'fit')
        key=(label,part)
        rank=int(sha(json.dumps(['fresh-region-v1',gid,label,b],separators=(',',':')).encode()),16)
        # One candidate crop per source image for a class. A final unique
        # whole-image group assignment across classes prevents correlated split leakage.
        if gid in seen[key]:return
        seen[key].add(gid);counts[key]+=1;entry=(-rank,gid,b,r.get('IsOccluded','0'),r.get('IsTruncated','0'))
        h=heap[key];limit=quota[part]*9
        if len(h)<limit:heapq.heappush(h,entry)
        elif -rank>h[0][0]:heapq.heapreplace(h,entry)
    receipt=stream_csv(name,visit);print(name,'actual rows',receipt['rows'],'eligible classes',len({k[0]for k in heap}),flush=True)
    return heap,counts,receipt
def choose_meta(name,heap):
    wanted={r[1] for vals in heap.values() for r in vals};meta={}
    def visit(r):
        gid=r['ImageID'];lic=r.get('License','')
        if gid in wanted and r.get('Rotation')in('0','0.0')and lic.startswith(('https://creativecommons.org/licenses/by/','http://creativecommons.org/licenses/by/','https://creativecommons.org/licenses/by-sa/','http://creativecommons.org/licenses/by-sa/')):meta[gid]=r
    receipt=stream_csv(name,visit);print(name,'licensed attributed candidates',len(meta),flush=True);return meta,receipt
def plan(a):
    asset=a.assets;old=json.loads((asset/'owned-supervised-scene-candidate.json').read_bytes())['classIds'];labels=json.loads((asset/'original-visual-relation-source.json').read_bytes())['originalLabels'];exclude=known_ids(asset)
    excluded_plans=[]
    for path in a.exclude_plan:
        payload=path.read_bytes();rows=json.loads(payload);groups={str(r['id']) for r in rows};assert all(re.fullmatch(r'[0-9a-f]{16}',g)for g in groups)
        exclude.update(groups);excluded_plans.append({'selectionPlanSha256':sha(payload),'actualSourceImageGroupCount':len(groups),'allPartitionsIncludingUnopenedReservedExcluded':True})

    quota={'fit':a.fit,'selection':a.selection,'held':a.held};allowed=set(labels)
    with concurrent.futures.ThreadPoolExecutor(max_workers=2)as pool:
        vf=pool.submit(scan_boxes,'val-boxes',exclude,allowed,quota,False,a.partition_salt);tf=pool.submit(scan_boxes,'test-boxes',exclude,allowed,quota,True,a.partition_salt)
        val,vc,vr=vf.result();test,tc,tr=tf.result()
        vm=pool.submit(choose_meta,'val-meta',val);tm=pool.submit(choose_meta,'test-meta',test);vmeta,vmr=vm.result();tmeta,tmr=tm.result()
    support=lambda cls,part:sum(r[1] in (tmeta if part=='held' else vmeta)for r in (test if part=='held' else val).get((cls,part),[]))
    eligible={c for c in labels if all(support(c,p)>=max(5,int(quota[p]*a.coverage_fraction))for p in quota)}
    # Preserve the actual prior 40-class confusion domain where supervised
    # source support exists, plus broad new verified object/part/equipment
    # categories. Priority comes from repeated real recognition deficits
    # (body/animal/equipment omissions), not a desired answer to any held clip.
    priority_names={'Scale','Human hand','Human arm','Human face','Human foot','Cat','Person','Laptop','Mobile phone','Keyboard','Computer monitor','Scissors','Hammer','Wrench','Bicycle','Car','Oven','Microwave oven','Camera','Clock','Book','Mug','Tableware','Spoon','Cup','Backpack','Toy','Television','Kitchen appliance','Drill (Tool)','Sewing machine','Washing machine'}
    chosen=[c for c in old if c in eligible];novel=sorted((c for c in eligible if c not in chosen),key=lambda c:(labels[c]not in priority_names,-min(support(c,p)for p in quota),sha(('fresh-class:'+c).encode())))
    chosen+=novel[:max(0,a.max_classes-len(chosen))];assigned=set(exclude);selected=[]
    for part in ('fit','selection','held'):
        h=test if part=='held'else val;meta=tmeta if part=='held'else vmeta;split='test'if part=='held'else'validation'
        for cls in sorted(chosen,key=lambda c:(support(c,part),c)):
            count=0
            for _,gid,b,occluded,truncated in sorted(h.get((cls,part),[]),reverse=True):
                if gid in assigned or gid not in meta:continue
                m=meta[gid];assigned.add(gid);selected.append({'id':gid,'classId':cls,'className':labels[cls],'partition':part,'box':b,'originalOccludedAnnotation':occluded,'originalTruncatedAnnotation':truncated,'license':m['License'],'author':m.get('Author',''),'authorProfileURL':m.get('AuthorProfileURL',''),'originalLandingURL':m.get('OriginalLandingURL',''),'imageURL':f'https://open-images-dataset.s3.amazonaws.com/{split}/{gid}.jpg','originalSourceSplit':split})
                count+=1
                if count==quota[part]:break
    # Exact same class domain for each partition; exclude poorly supported
    # classes before any photograph is opened, not after seeing results.
    counts=collections.Counter((r['classId'],r['partition'])for r in selected)
    classes=[c for c in chosen if all(counts[(c,p)]>=max(4,int(quota[p]*a.coverage_fraction))for p in quota)]
    selected=[r for r in selected if r['classId']in classes];assert len({r['id']for r in selected})==len(selected)
    assert len(selected)*96*96*3<=a.crop_budget_mib<<20
    write(a.out/'selected.json',selected);p={'schema':'asterion.control.fresh-licensed-original-region-source-plan/1','originalOfficialSourceReceipts':[vr,tr,vmr,tmr],'knownPreviousOriginalPhotoIdsExcluded':len(exclude),'excludedCompleteEarlierCohortPlans':excluded_plans,'sourcePartitionSalt':a.partition_salt,'minimumPerClassCoverageFraction':a.coverage_fraction,'plannedCropByteMaximum':a.crop_budget_mib<<20,'knownPreviousOriginalPhotoIdsSha256':sha('\n'.join(sorted(exclude)).encode()),'previousEncoderAllHistoricalSourceIdsLocallyAvailable':False,'classIds':classes,'classNames':[labels[c]for c in classes],'wholeImageGroupsDisjointAcrossPartitions':True,'selectionSha256':sha((a.out/'selected.json').read_bytes()),'plannedPartitionRows':dict(collections.Counter(r['partition']for r in selected)),'noHeldPhotoOpened':True,'DAVISNotUsed':True,'externalModel':False,'originalPerPhotoCCAttributionRequired':True,'unknownOtherLabelsNotVerifiedNegative':True}
    write(a.out/'plan.json',p);print(json.dumps({k:p[k]for k in ('classNames','plannedPartitionRows','knownPreviousOriginalPhotoIdsExcluded','selectionSha256')},indent=2),flush=True)
def crop96(im,b):
    # Aspect-preserving neutral margin matches the source native region
    # representation; downsampling uses area integration and enlargement
    # linear interpolation (the original decoded pixels remain hash-pinned).
    w,h=im.size;x0=max(0,min(w-1,math.floor(b[0]*w)));x1=max(x0+1,min(w,math.ceil(b[2]*w)));y0=max(0,min(h-1,math.floor(b[1]*h)));y1=max(y0+1,min(h,math.ceil(b[3]*h)))
    region=im.crop((x0,y0,x1,y1));rw,rh=region.size;s=96/max(rw,rh);nw=max(1,int(rw*s+.5));nh=max(1,int(rh*s+.5));out=Image.new('RGB',(96,96),(128,128,128));out.paste(region.resize((nw,nh),Image.Resampling.BOX if s<=1 else Image.Resampling.BILINEAR),((96-nw)//2,(96-nh)//2));return out.tobytes(),[x0,y0,x1,y1],[w,h]
def acquire(a,parts):
    p=json.loads((a.out/'plan.json').read_bytes());selected=json.loads((a.out/'selected.json').read_bytes());assert p['selectionSha256']==sha((a.out/'selected.json').read_bytes())
    if 'held'in parts:
        assert a.frozen and (a.frozen/'frozen-manifest.json').is_file(), 'Held original images cannot open before candidate freeze'
        manifest=json.loads((a.frozen/'frozen-manifest.json').read_bytes());assert manifest['heldOpened']is False and manifest['selectionQualified']is True and manifest['packedSha256']==sha((a.frozen/'weights.f32').read_bytes()), 'Reserved original photos require a genuinely selection-qualified, frozen exact candidate'
    rows=[r for r in selected if r['partition']in parts];target=a.out/('held'if parts=={'held'}else'fit-selection');target.mkdir(exist_ok=True)
    def download(r):
        try:
            with urllib.request.urlopen(urllib.request.Request(r['imageURL'],headers={'User-Agent':'Asterion Original Source Research/1'}),timeout=30)as f:raw=f.read(10<<20)
            with Image.open(io.BytesIO(raw))as im:
                # Official rotation-zero photo metadata; original EXIF orientation
                # is preserved in the actual converted source raster.
                im=ImageOps.exif_transpose(im).convert('RGB');pixels,bounds,extent=crop96(im,r['box'])
            return dict(r,sourceSha256=sha(raw),sourceBytes=len(raw),actualSourcePixelCropBounds=bounds,actualDecodedSourceExtent=extent,rasterSha256=sha(pixels)),pixels
        except Exception as e:return dict(r,error=str(e)[:200]),None
    # Resume exact already admitted original photos without repeating
    # network acquisition or losing source identity after interruption.
    complete=target/'manifest.json'
    if complete.exists():
        m=json.loads(complete.read_bytes());assert m['originalPlanSha256']==sha((a.out/'plan.json').read_bytes()) and m['rasterBytesSha256']==sha((target/'crops.bin').read_bytes()) and m['metadataSha256']==sha((target/'crop-metadata.json').read_bytes());print(json.dumps(m),flush=True);return
    journal=target/'acquisition-journal.jsonl';cropfile=target/'crops.bin';good=[];bad=[];cursor=0
    if journal.exists():
        # A partial final line or unmatched bytes never become source data.
        valid_bytes=0
        with journal.open('rb') as jf,cropfile.open('rb')as rgb:
            for line in jf:
                try:q=json.loads(line)
                except (ValueError,UnicodeDecodeError):break
                assert q['planSha256']==p['selectionSha256'] and q['attemptIndex']==cursor and q['record']['id']==rows[cursor]['id']
                record=q['record']
                if q['success']:
                    assert record['cropIndex']==len(good);source_pixels=rgb.read(96*96*3);assert len(source_pixels)==96*96*3 and sha(source_pixels)==record['rasterSha256'];good.append(record)
                else:bad.append(record)
                cursor+=1;valid_bytes+=len(line)
        with journal.open('r+b')as jf:jf.truncate(valid_bytes)
        with cropfile.open('r+b')as rgb:rgb.truncate(len(good)*96*96*3)
        print(target.name,'resumed exact already reviewed source groups',len(good),'attempts',cursor,flush=True)
    elif cropfile.exists() and cropfile.stat().st_size:
        # Legacy interrupted source bytes have no recoverable source group
        # association. Preserve but never train from those unattributed bytes.
        raise RuntimeError('Unjournaled partial crop file cannot be admitted; retain separately and restart this exact source plan in a fresh directory.')
    with cropfile.open('ab')as f,journal.open('ab')as j,concurrent.futures.ThreadPoolExecutor(max_workers=a.lanes)as pool:
        for i,(r,pixels) in enumerate(pool.map(download,rows[cursor:]),start=cursor):
            if pixels is None:bad.append(r)
            else:r['cropIndex']=len(good);f.write(pixels);f.flush();good.append(r)
            entry={'planSha256':p['selectionSha256'],'attemptIndex':i,'success':pixels is not None,'record':r};j.write((json.dumps(entry,separators=(',',':'),sort_keys=True)+'\n').encode());j.flush()
            if(i+1)%100==0:print(target.name,'actual downloaded licensed source groups',len(good),'of',i+1,'/',len(rows),flush=True)
    write(target/'crop-metadata.json',good);write(target/'failed-photos.json',bad)
    m={'schema':'asterion.control.fresh-licensed-original-region-crops/1','classIds':p['classIds'],'partitions':{k:{'rows':sum(r['partition']==k for r in good),'imageGroups':len({r['id']for r in good if r['partition']==k})}for k in parts},'originalPlanSha256':sha((a.out/'plan.json').read_bytes()),'rasterBytesSha256':sha((target/'crops.bin').read_bytes()),'metadataSha256':sha((target/'crop-metadata.json').read_bytes()),'originalPhotoFailures':len(bad),'noDAVISFitData':True,'externalModel':False}
    write(target/'manifest.json',m);print(json.dumps(m),flush=True)
def main():
    p=argparse.ArgumentParser();p.add_argument('--assets',type=pathlib.Path,required=True);p.add_argument('--out',type=pathlib.Path,required=True);p.add_argument('--phase',choices=['plan','fit-selection','held'],required=True);p.add_argument('--fit',type=int,default=20);p.add_argument('--selection',type=int,default=6);p.add_argument('--held',type=int,default=8);p.add_argument('--max-classes',type=int,default=52);p.add_argument('--lanes',type=int,default=16);p.add_argument('--frozen',type=pathlib.Path);p.add_argument('--exclude-plan',type=pathlib.Path,action='append',default=[]);p.add_argument('--partition-salt',default='fresh-region-partition');p.add_argument('--coverage-fraction',type=float,default=.65);p.add_argument('--crop-budget-mib',type=int,default=120);a=p.parse_args();assert .5<=a.coverage_fraction<=1 and 20<=a.crop_budget_mib<=150;a.out.mkdir(parents=True,exist_ok=True)
    if a.phase=='plan':plan(a)
    else:acquire(a,{'held'}if a.phase=='held'else{'fit','selection'})
if __name__=='__main__':main()
