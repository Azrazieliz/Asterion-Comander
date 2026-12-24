"""Reacquire a disjoint, class-balanced original full-raster training and
selection subset from previously verified licensed raw-photo identity.
No fresh source evaluation annotations are opened here."""
import pathlib,json,hashlib,urllib.request,concurrent.futures,collections
from PIL import Image
p=pathlib.Path("control-hierarchical-visual-proposals");source=pathlib.Path("control-visual-large-source/crop-metadata.json")
sha=lambda b:hashlib.sha256(b).hexdigest()
raw=json.loads(source.read_text());selected=[];groups=collections.defaultdict(list)
for r in raw:groups[(r["partition"],r["classId"])].append(r)
for (part,cls),rows in sorted(groups.items()):
 n=4 if part=="fit"else 2
 selected.extend(sorted(rows,key=lambda r:sha(("original-hierarchical-localization/1:"+r["id"]).encode()))[:n])
plan={"schema":"asterion.control.native-hierarchical-full-raster-proposal-plan/1","originalCropSourceMetadataSha256":sha(source.read_bytes()),"plannedOriginalFullPhotos":len(selected),"originalSourceSelection":"fixed SHA order, four fit and two selection per class, exact source group partition already established; full original image bytes reacquired and verified against prior original photo SHA","newArchitecture":"complete and overlapping native-scale raster tiles, adaptive source raster sizes, exact global coordinate projection, native candidate ranking and source-learned localization profile; no assumed verified negative background","externalModel":False,"heldOpened":False}
(p/"plan.json").write_text(json.dumps(plan,indent=2)+"\n")
(p/"selected.json").write_text(json.dumps(selected,indent=2)+"\n");images=p/"images";images.mkdir(exist_ok=True)
def get(r):
 try:
  with urllib.request.urlopen(urllib.request.Request(r["imageURL"],headers={"User-Agent":"Asterion Original Source Research/1"}),timeout=45)as response:raw=response.read()
  if sha(raw)!=r["sourceSha256"]:raise ValueError("original photo identity changed")
  dest=images/(r["id"]+".jpg");dest.write_bytes(raw)
  with Image.open(dest)as im:im.verify()
  return {**r,"verifiedFullOriginalPhoto":True}
 except Exception as e:return {**r,"error":str(e)}
with concurrent.futures.ThreadPoolExecutor(max_workers=6)as e:actual=list(e.map(get,selected))
(p/"acquired.json").write_text(json.dumps(actual,indent=2)+"\n")
print(json.dumps({"actualFullPhotographs":sum("error"not in r for r in actual),"failed":sum("error"in r for r in actual),"actualFit":sum("error"not in r and r["partition"]=="fit"for r in actual),"actualSelection":sum("error"not in r and r["partition"]=="selection"for r in actual)}),flush=True)
