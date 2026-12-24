#!/usr/bin/env python3
"""Frozen original Open Images test split; actual Control kernel ranking.
Ground-truth labels never enter the native request. Source images stay local.
"""
import argparse,collections,concurrent.futures,csv,hashlib,io,json,math,os,pathlib,subprocess,time,urllib.request
from PIL import Image,ImageOps
def sha(data):return hashlib.sha256(data).hexdigest()
def letterbox(im,box):
 w,h=im.size;x0,y0,x1,y1=box
 left=max(0,min(w-1,math.floor(x0*w)));top=max(0,min(h-1,math.floor(y0*h)));right=max(left+1,min(w,math.ceil(x1*w)));bottom=max(top+1,min(h,math.ceil(y1*h)))
 crop=im.crop((left,top,right,bottom));w,h=crop.size;s=96/max(w,h);nw,nh=max(1,round(w*s)),max(1,round(h*s))
 out=Image.new("RGB",(96,96),(128,128,128));out.paste(crop.resize((nw,nh),Image.Resampling.BILINEAR),((96-nw)//2,(96-nh)//2));return list(out.tobytes())
def acquire(a):
 asset=a.repo/'native/control-intelligence/assets/visual';region=json.loads((asset/'original-visual-region-head-assessment.json').read_text());ids=set(region['sourceClassIds'])
 relation=json.loads((asset/'original-visual-relation-model.json').read_text());relations=set(relation['global'])
 annotation=a.source/'test-annotations-vrd.csv';metadata=a.source/'test-images-with-rotation.csv'
 rows=[];skipped=collections.Counter()
 for row in csv.DictReader(annotation.open()):
  if row["LabelName1"] not in ids or row["LabelName2"] not in ids or row["RelationshipLabel"] not in relations:continue
  b1=[float(row[k+'1'])for k in ('XMin','YMin','XMax','YMax')];b2=[float(row[k+'2'])for k in ('XMin','YMin','XMax','YMax')]
  if b1==b2 or not all(0<=b[0]<b[2]<=1 and 0<=b[1]<b[3]<=1 for b in (b1,b2)):skipped['invalidOrSameBox']+=1;continue
  rows.append({"image":row["ImageID"],"truth":[row["LabelName1"],row["LabelName2"],row["RelationshipLabel"]],"b1":b1,"b2":b2})
 wanted={r["image"]for r in rows}
 meta={r["ImageID"]:r for r in csv.DictReader(metadata.open())if r["ImageID"]in wanted}
 eligible=[]
 for row in rows:
  m=meta.get(row["image"],{})
  if m.get("Rotation")not in ('0','0.0'):skipped['rotationNotExplicitlyZero']+=1;continue
  if not m.get("License","").startswith("https://creativecommons.org/licenses/by/"):skipped['licenseNotCCBY']+=1;continue
  eligible.append(row)
 # Deduplicate identical annotation rows, retaining multi-relation positives.
 eligible_count=len(eligible)
 unique={json.dumps(r,sort_keys=True):r for r in eligible}
 eligible=sorted(unique.values(),key=lambda r:(r["image"],r["truth"],r["b1"],r["b2"]))
 images=sorted({r["image"]for r in eligible});a.out.mkdir(parents=True,exist_ok=True);(a.out/'images').mkdir(exist_ok=True)
 frozen={"schema":"asterion.control.held-joint-region-relationship-source/1","originalSource":"https://storage.googleapis.com/openimages/web/download_v7.html","originalAnnotationSha256":{annotation.name:sha(annotation.read_bytes()),metadata.name:sha(metadata.read_bytes())},"regionHeadSha256":region["weightsSha256"],"relationModelSha256":sha((asset/'original-visual-relation-model.json').read_bytes()),"selection":"all distinct official test annotations with two distinct valid boxes, both source regions enrolled, relation enrolled, explicit zero rotation, original CC BY photo metadata; no fit or parameter selection","eligibleBeforeDedup":eligible_count,"excluded":dict(skipped),"imageCount":len(images),"rows":eligible}
 (a.out/'frozen.json').write_text(json.dumps(frozen,sort_keys=True))
 def download(uid):
  p=a.out/'images'/f'{uid}.jpg';url=f"https://open-images-dataset.s3.amazonaws.com/test/{uid}.jpg"
  for i in range(3):
   try:
    if not p.exists():
     with urllib.request.urlopen(urllib.request.Request(url,headers={"User-Agent":"Asterion Original Source Research/1"}),timeout=30)as r:
      data=r.read(15<<20)
     if not data:raise ValueError("empty source")
     q=p.with_suffix(".tmp");q.write_bytes(data);q.replace(p)
    raw=p.read_bytes()
    with Image.open(io.BytesIO(raw))as im:im.verify()
    m=meta[uid]
    return uid,{"sha256":sha(raw),"bytes":len(raw),"source":url,"author":m["Author"],"authorProfileURL":m["AuthorProfileURL"],"originalLandingURL":m["OriginalLandingURL"],"license":m["License"]}
   except Exception as e:
    if p.exists():p.unlink()
    if i==2:return uid,{"error":str(e)}
    time.sleep(.15*(i+1))
 rec={}
 with concurrent.futures.ThreadPoolExecutor(max_workers=6)as pool:
  for i,(uid,r) in enumerate(pool.map(download,images)):
   rec[uid]=r
   if i%25==0:print("download",i+1,len(images),flush=True)
 (a.out/"original-images.json").write_text(json.dumps(rec,sort_keys=True))
 print(json.dumps({"eligibleRows":len(eligible),"images":len(images),"downloaded":sum("error"not in r for r in rec.values()),"excluded":dict(skipped)}),flush=True)
def assess(a):
 f=json.loads((a.out/'frozen.json').read_text());images=json.loads((a.out/'original-images.json').read_text())
 groups=collections.defaultdict(list)
 for r in f['rows']:
  if "error"not in images[r["image"]]:groups[r["image"]].append(r)
 batches=[[]for _ in range(6)]
 for i,chunk in enumerate(sorted(groups.items())):batches[i%6].append(chunk)
 def lane(batch):
  results=[];proc=subprocess.Popen([str(a.kernel)],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True,bufsize=1)
  try:
   for uid,rows in batch:
    raw=(a.out/'images'/f'{uid}.jpg').read_bytes();assert sha(raw)==images[uid]["sha256"]
    with Image.open(io.BytesIO(raw))as im:
     im=ImageOps.exif_transpose(im).convert("RGB");cache={}
     for row in rows:
      for b in (row["b1"],row["b2"]):
       key=tuple(b)
       if key not in cache:cache[key]=letterbox(im,b)
      q={"operation":"cognition.vision.joint_region_relationships","subjectRgb96":cache[tuple(row["b1"])],"objectRgb96":cache[tuple(row["b2"])],"subjectBox":row["b1"],"objectBox":row["b2"],"rankLimit":10,"grant":{"memoryBytes":64<<20}}
      proc.stdin.write(json.dumps(q,separators=(',',':'))+"\n");proc.stdin.flush()
      response=json.loads(proc.stdout.readline());r=response.get("result",response)
      if r.get("state")!="ranked":raise RuntimeError(response)
      assert not r["relationshipExistsEstablished"] and not r["verifiedSceneTruthEstablished"] and r["tripleCandidatesScored"]==5850 and abs(r["totalEnrolledRelativeMass"]-1)<1e-8
      def triple(t):return [t["subjectSourceClass"],t["objectSourceClass"],t["relation"]]
      top=[triple(t)for t in r["rankedTripleHypotheses"]];base=triple(r["independentTopClassThenRelationBaseline"])
      assert len(top)==10
      results.append({**row,"baseline":base,"jointTop10":top,"subjectRasterSha256":r["subjectRegionEvidence"]["rasterSha256"],"objectRasterSha256":r["objectRegionEvidence"]["rasterSha256"]})
    if len(results)%25==0:print("lane",len(results),flush=True)
  finally:
   proc.stdin.close();proc.wait()
  return results
 with concurrent.futures.ThreadPoolExecutor(max_workers=6)as ex:result=[r for group in ex.map(lane,batches)for r in group]
 def metrics(rows):
  return {"rows":len(rows),"independentTopClassThenRelationTop1":sum(r["baseline"]==r["truth"]for r in rows),"jointTop1":sum(r["jointTop10"][0]==r["truth"]for r in rows),"jointTop3":sum(r["truth"]in r["jointTop10"][:3]for r in rows),"jointTop10":sum(r["truth"]in r["jointTop10"]for r in rows)}
 by=collections.defaultdict(list)
 for r in result:by["|".join(r["truth"])].append(r)
 summary={"schema":"asterion.control.original-joint-region-relationship-assessment/1","sourceRevision":a.revision,"sourceManifestSha256":sha((a.out/'frozen.json').read_bytes()),"originalAnnotationSha256":f["originalAnnotationSha256"],"regionHeadSha256":f["regionHeadSha256"],"relationModelSha256":f["relationModelSha256"],"heldSplit":"original official test; both components fit/selected on original validation only","originalImageAttributionSha256":sha((a.out/"original-images.json").read_bytes()),"eligibleRows":len(f["rows"]),"eligibleImages":f["imageCount"],"actualImages":len({r["image"]for r in result}),"failedImages":{uid:r for uid,r in images.items()if "error"in r},"metrics":metrics(result),"sourceTripleMetrics":{k:metrics(v)for k,v in sorted(by.items())},"nativeHostExecutable":True,"separateHeldEvaluation":True,"heldParametersUpdated":False,"positiveAnnotatedPairsOnly":True,"suppliedHumanBoxes":True,"noIndependentRegionDetection":True,"relationshipExistsEstablished":False,"deviceQualified":False,"generalVisualQualified":False,"externalModel":False}
 (a.out/'actual-rows.json').write_text(json.dumps(result,sort_keys=True))
 summary["actualRowsSha256"]=sha((a.out/'actual-rows.json').read_bytes())
 (a.out/'assessment.json').write_text(json.dumps(summary,indent=2,sort_keys=True)+"\n")
 print(json.dumps(summary),flush=True)
if __name__=="__main__":
 p=argparse.ArgumentParser();p.add_argument("phase",choices=["acquire","assess"]);p.add_argument("--source",type=pathlib.Path,required=True);p.add_argument("--out",type=pathlib.Path,required=True);p.add_argument("--repo",type=pathlib.Path,required=True);p.add_argument("--kernel",type=pathlib.Path);p.add_argument("--revision");a=p.parse_args()
 (acquire if a.phase=="acquire"else assess)(a)
