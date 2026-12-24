#!/usr/bin/env python3
"""Reserved official test photos, original connected positive-relation graphs.
Exclude all images used for the previous two photo assessments. Exact source
boxes and pair existence are supplied to native inference, never the labels.
"""
import argparse,collections,concurrent.futures,csv,hashlib,io,json,os,pathlib,time,urllib.request
os.environ["OPENBLAS_NUM_THREADS"]="1"
from PIL import Image,ImageOps
from fit_control_expanded_relation_regions import crop,sha
def main():
 p=argparse.ArgumentParser();p.add_argument("--source",type=pathlib.Path,required=True);p.add_argument("--repo",type=pathlib.Path,required=True);p.add_argument("--fit",type=pathlib.Path,required=True);p.add_argument("--previous-images",type=pathlib.Path,nargs=2,required=True);p.add_argument("--out",type=pathlib.Path,required=True);a=p.parse_args();a.out.mkdir(parents=True,exist_ok=True)
 frozen=json.loads((a.fit/"selection-frozen.json").read_text());classes=set(frozen["sourceClassIds"])
 relation=set(json.loads((a.repo/"native/control-intelligence/assets/visual/original-visual-relation-model.json").read_text())["global"])
 excluded=set().union(*(json.loads(path.read_text())for path in a.previous_images))
 meta={r["ImageID"]:r for r in csv.DictReader(open(a.source/"test-images-with-rotation.csv"))if r["License"].startswith("https://creativecommons.org/licenses/by/") and r["Rotation"]in ("0","0.0") and r["ImageID"]not in excluded}
 grouped=collections.defaultdict(list)
 for r in csv.DictReader(open(a.source/"test-annotations-vrd.csv")):
  uid=r["ImageID"];x,y,rel=r["LabelName1"],r["LabelName2"],r["RelationshipLabel"]
  if uid not in meta or x not in classes or y not in classes or rel not in relation:continue
  b1,b2=[tuple(float(r[k+str(i)])for k in ("XMin","YMin","XMax","YMax"))for i in [1,2]]
  if b1==b2 or not all(0<=b[0]<b[2]<=1 and 0<=b[1]<b[3]<=1 for b in (b1,b2)):continue
  grouped[uid].append((b1,b2,x,y,rel))
 graphs=[];ambiguous=0
 for uid,rows in sorted(grouped.items()):
  labels=collections.defaultdict(set);adj=collections.defaultdict(set);pairs=collections.defaultdict(set)
  for b1,b2,x,y,rel in rows:
   labels[b1].add(x);labels[b2].add(y);adj[b1].add(b2);adj[b2].add(b1);pairs[b1,b2].add(rel)
  if any(len(x)>1 for x in labels.values()):ambiguous+=1;continue
  seen=set()
  for node in sorted(adj):
   if node in seen:continue
   q=[node];seen.add(node);comp={node}
   while q:
    u=q.pop()
    for v in adj[u]:
     if v not in seen:seen.add(v);comp.add(v);q.append(v)
   if len(comp)<3:continue
   ids={b:f"r{i}"for i,b in enumerate(sorted(comp))}
   edges=[{"subject":ids[x],"object":ids[y],"trueRelations":sorted(rels)}for (x,y),rels in sorted(pairs.items())if x in comp and y in comp]
   undirected={tuple(sorted((e["subject"],e["object"])))for e in edges}
   graphs.append({"imageId":uid,"regions":[{"regionId":ids[b],"box":list(b),"trueSourceClass":next(iter(labels[b]))}for b in sorted(comp)],"candidatePairs":edges,"undirectedCycle":len(undirected)>=len(comp)})
 source={"schema":"asterion.control.reserved-original-visual-region-graphs/1","originalHeldAnnotationSha256":{n:sha((a.source/n).read_bytes())for n in ("test-annotations-vrd.csv","test-images-with-rotation.csv")},"priorImageManifestSha256":[sha(x.read_bytes())for x in a.previous_images],"previousOriginalTestImagesExcluded":len(excluded),"classEnrollmentSelectionSha256":sha((a.fit/"selection-frozen.json").read_bytes()),"ambiguousLabelImagesExcluded":ambiguous,"selection":"all connected exact-source-box components with at least three consistent annotated original regions and known positive directed relation candidates; no previously evaluated image; no model-dependent selection","graphs":graphs}
 (a.out/"graphs.json").write_text(json.dumps(source,sort_keys=True))
 image_boxes=collections.defaultdict(set)
 for g in graphs:
  for r in g["regions"]:image_boxes[g["imageId"]].add(tuple(r["box"]))
 print(json.dumps({"graphs":len(graphs),"photos":len(image_boxes),"regions":sum(len(g["regions"])for g in graphs),"edges":sum(len(g["candidatePairs"])for g in graphs),"cycles":sum(g["undirectedCycle"]for g in graphs)}),flush=True)
 def download(pair):
  uid,boxes=pair;url=f"https://open-images-dataset.s3.amazonaws.com/test/{uid}.jpg"
  for i in range(3):
   try:
    with urllib.request.urlopen(urllib.request.Request(url,headers={"User-Agent":"Asterion Original Source Research/1"}),timeout=30)as r:raw=r.read(15<<20)
    if not raw:raise ValueError("empty source")
    with Image.open(io.BytesIO(raw))as im:
     im=ImageOps.exif_transpose(im).convert("RGB")
     images=[crop(im,b).tobytes()for b in boxes]
    m=meta[uid]
    return uid,boxes,images,{"source":url,"sha256":sha(raw),"bytes":len(raw),"originalLandingURL":m["OriginalLandingURL"],"author":m["Author"],"authorProfileURL":m["AuthorProfileURL"],"license":m["License"]}
   except Exception as e:
    if i==2:return uid,boxes,[],{"error":str(e)}
    time.sleep(.15*(i+1))
 attribution={};fails={};index=[]
 with (a.out/"crops.bin").open("wb")as f,concurrent.futures.ThreadPoolExecutor(max_workers=6)as pool:
  for i,(uid,boxes,images,metadata)in enumerate(pool.map(download,[(uid,sorted(boxes))for uid,boxes in sorted(image_boxes.items())])):
   if "error"in metadata:fails[uid]=metadata["error"];continue
   attribution[uid]=metadata
   for b,rgb in zip(boxes,images):
    f.write(rgb);index.append({"imageId":uid,"box":list(b),"rasterSha256":sha(rgb)})
   if (i+1)%100==0:print("reserved original graph photos",i+1,len(image_boxes),"crops",len(index),flush=True)
 (a.out/"crop-index.json").write_text(json.dumps(index,sort_keys=True));(a.out/"original-image-attribution.json").write_text(json.dumps(attribution,sort_keys=True));(a.out/"failed-images.json").write_text(json.dumps(fails,sort_keys=True))
 print(json.dumps({"actualPhotos":len(attribution),"failedPhotos":len(fails),"actualOriginalCrops":len(index)}),flush=True)
if __name__=="__main__":main()
