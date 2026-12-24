import csv,json,pathlib,collections,hashlib,urllib.request,concurrent.futures,io,sys,time
from PIL import Image,ImageOps
# Usage: acquire.py DATA_DIR ORIGINAL_OPENIMAGES_CSV_DIR ENROLLED_MODEL_JSON fit-selection|held
# The held phase refuses to open held metadata before the frozen receipt exists.
o=pathlib.Path(sys.argv[1]).resolve();o.mkdir(exist_ok=True,parents=True)
data=pathlib.Path(sys.argv[2]).resolve()
model=json.loads(pathlib.Path(sys.argv[3]).read_text())
model=model.get('model',model);classes=set(model['classIds']);phase=sys.argv[4]
r=o.parent
exclude=set()
if phase=='held':
 for folder in [r/'control-supervised-scene-transfer-actual/supervised',r/'control-hierarchical-visual-proposals',r/'control-visual-expanded-held',pathlib.Path('/tmp/control-joint-visual-held'),pathlib.Path('/tmp/control-automatic-scene-fresh'),pathlib.Path('/tmp/control-automatic-scene-fresh-second'),pathlib.Path('/tmp/control-automatic-scene-corrected')]:
  for name in ['original-images.json','held-annotations.json','held-acquired.json','selected.json','held-selected.json']:
   p=folder/name
   if not p.exists():continue
   try:
    x=json.loads(p.read_text());exclude.update(x.keys() if isinstance(x,dict) else (row.get('id',row.get('image','')) for row in x if isinstance(row,dict)))
   except Exception:pass
 assert (o/'fit-result.json').exists(),'held is unopened until model frozen'
 rowspec=('test', [('held',6)])
else:rowspec=('validation',[('fit',12),('selection',4)])
split,part_limits=rowspec;metadata={}
for row in csv.DictReader(open(data/f'{split}-images-with-rotation.csv')):
 if row['License'].startswith('https://creativecommons.org/licenses/by/') and row['ImageID'] not in exclude:metadata[row['ImageID']]=row
relations=collections.defaultdict(list);by_type=collections.defaultdict(set)
for row in csv.DictReader(open(data/f'{split}-annotations-vrd.csv')):
 id=row['ImageID'];a=row['LabelName1'];b=row['LabelName2'];rel=row['RelationshipLabel']
 if id not in metadata or a not in classes or b not in classes:continue
 box=lambda n:[float(row['XMin'+n]),float(row['YMin'+n]),float(row['XMax'+n]),float(row['YMax'+n])]
 v={'subjectClassId':a,'objectClassId':b,'subjectBox':box('1'),'objectBox':box('2'),'relation':rel}
 if all(0<=x<=1 for key in ('subjectBox','objectBox') for x in v[key]) and all(v[key][0]<v[key][2] and v[key][1]<v[key][3] for key in ('subjectBox','objectBox')):relations[id].append(v);by_type[rel].add(id)
used=set();tasks=[]
for part,n in part_limits:
 for rel,ids in sorted(by_type.items()):
  selected=[]
  for id in sorted(ids,key=lambda x:hashlib.sha256(('visual-pixel-relation/'+part+'/'+rel+'/'+x).encode()).hexdigest()):
   if id in used:continue
   selected.append(id);used.add(id)
   if len(selected)>=n:break
  for id in selected:
   md=metadata[id];pairrows=sorted(relations[id],key=lambda x:hashlib.sha256(json.dumps(x,sort_keys=True).encode()).hexdigest())[:6];tasks.append({'id':id,'partition':part,'originalRelations':pairrows,'author':md['Author'],'license':md['License'],'originalLandingURL':md['OriginalLandingURL'],'imageURL':f'https://open-images-dataset.s3.amazonaws.com/{split}/{id}.jpg'})
(o/f'{phase}-selection.json').write_text(json.dumps(tasks,indent=2));folder=o/'images';folder.mkdir(exist_ok=True)
def get(row):
 p=folder/(row['id']+'.jpg')
 try:
  if p.exists():return {**row,'samplePhotoSha256':hashlib.sha256(p.read_bytes()).hexdigest(),'previouslyAcquired':True}
  with urllib.request.urlopen(urllib.request.Request(row['imageURL'],headers={'User-Agent':'Asterion Original Source Research/1'}),timeout=30)as res:raw=res.read(16*1024*1024+1)
  if len(raw)>16*1024*1024:raise ValueError('original source extent')
  im=ImageOps.exif_transpose(Image.open(io.BytesIO(raw))).convert('RGB');im.thumbnail((384,384),Image.Resampling.BOX);im.save(p,quality=95);return {**row,'originalPhotoSha256':hashlib.sha256(raw).hexdigest(),'samplePhotoSha256':hashlib.sha256(p.read_bytes()).hexdigest(),'sourceBytes':len(raw)}
 except Exception as e:return {**row,'error':str(e)}
rows=[]
with concurrent.futures.ThreadPoolExecutor(max_workers=5) as ex:
 for i,v in enumerate(ex.map(get,tasks)):
  rows.append(v)
  if (i+1)%20==0:print(phase,'acquired',i+1,'/',len(tasks),'successes',sum('error'not in x for x in rows),flush=True)
(o/f'{phase}-acquired.json').write_text(json.dumps(rows,indent=2));print(json.dumps({'phase':phase,'planned':len(tasks),'actual':sum('error'not in x for x in rows),'actualFit':sum('error'not in x and x['partition']=='fit'for x in rows),'actualSelection':sum('error'not in x and x['partition']=='selection'for x in rows)}),flush=True)
