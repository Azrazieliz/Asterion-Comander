#!/usr/bin/env python3
"""Fit one native contextual region classifier on original photo-source groups.
Only the source-fit images are encoded before the frozen candidate is stored.
Independent selection images never inform training. This assesses classification
with known region geometry, not automatically detected objects or scene truth.
"""
import argparse,concurrent.futures,hashlib,json,pathlib,subprocess
from PIL import Image
from verify_control_subplan_transfer import Native

def sha(b):return hashlib.sha256(b).hexdigest()
def write(p,v):p.write_text(json.dumps(v,separators=(',',':')))
def rows(a,partition):
    p=a.out/(partition+'-dense.json');selected=[r for r in json.loads((a.source/'acquired.json').read_bytes())if r['partition']==partition and r.get('verifiedFullOriginalPhoto')]
    if p.exists():return json.loads(p.read_bytes())
    def lane(batch):
        n=Native(a.kernel);done=[]
        try:
            for i,r in enumerate(batch):
                file=a.source/'images'/(r['id']+'.jpg');assert sha(file.read_bytes())==r['sourceSha256']
                with Image.open(file)as im:
                    im=im.convert('RGB');scale=192/max(im.size);size=tuple(max(8,round(n*scale))for n in im.size);rgb=im.resize(size,Image.Resampling.BILINEAR).tobytes()
                q={'operation':'cognition.vision.dense_spatial_context','rgb':list(rgb),'width':size[0],'height':size[1],'regions':[r['box']],'grant':{'memoryBytes':512<<20}}
                v=n.call(q);assert v['originalRasterSha256']==sha(rgb) and v['fullRasterFeatureEncodingCount']==1 and v['regionalTargetLabelsSupplied'] is False
                done.append({'sourceGroup':r['id'],'classId':r['classId'],'originalRasterSha256':sha(rgb),'originalPhotoSha256':r['sourceSha256'],'fieldDigest':v['featureFieldDigest'],'descriptor':v['contextualRegionDescriptors'][0]})
                if (i+1)%10==0:print(partition,'actual full raster context descriptors',i+1,'/',len(batch),flush=True)
            return done
        finally:n.close()
    with concurrent.futures.ThreadPoolExecutor(max_workers=a.lanes)as e:actual=[r for group in e.map(lane,[selected[i::a.lanes]for i in range(a.lanes)])for r in group]
    actual.sort(key=lambda r:r['sourceGroup']);write(p,actual);return actual

def main():
    p=argparse.ArgumentParser();p.add_argument('--kernel',type=pathlib.Path,required=True);p.add_argument('--source',type=pathlib.Path,required=True);p.add_argument('--out',type=pathlib.Path,required=True);p.add_argument('--lanes',type=int,default=2);a=p.parse_args();a.out.mkdir(parents=True,exist_ok=True)
    fit=rows(a,'fit');n=Native(a.kernel)
    try:
        model=n.call({'operation':'cognition.vision.dense_spatial_fit','fit':fit,'grant':{'memoryBytes':512<<20,'epochs':16},'rate':.04});assert model['heldOpened']is False;write(a.out/'frozen-native-model.json',model);print('actual native fit rows',model['model']['fitRows'],'frozen',model['modelDigest'],flush=True)
        selection=rows(a,'selection');assert {r['sourceGroup']for r in fit}.isdisjoint({r['sourceGroup']for r in selection});result=n.call({'operation':'cognition.vision.dense_spatial_assess','model':model['model'],'modelDigest':model['modelDigest'],'evaluation':selection,'grant':{'memoryBytes':512<<20}});write(a.out/'assessment.json',result)
        print(json.dumps({k:v for k,v in result.items()if k!='rows'}),flush=True)
    finally:n.close()
if __name__=='__main__':main()
