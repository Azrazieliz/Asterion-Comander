#!/usr/bin/env python3
"""Retain original boxable-object visual relationship annotations by image.
Multiple source predicates for the same object-pair remain a set; unlabeled
pairs never become negative examples.
"""
import argparse,collections,csv,hashlib,json,pathlib
def sha(x):return hashlib.sha256(x).hexdigest()
def partition(image):
 n=int(sha(("control-original-photo-image-partition/1:"+image).encode())[:8],16)%100
 return "fit" if n<70 else "selection" if n<85 else "held"
def main():
 p=argparse.ArgumentParser();p.add_argument("source",type=pathlib.Path);p.add_argument("out",type=pathlib.Path);a=p.parse_args();a.out.mkdir(parents=True,exist_ok=True)
 files=["class-descriptions-boxable.csv","validation-annotations-vrd.csv"]
 pins={name:sha((a.source/name).read_bytes())for name in files};labels={r["LabelName"]:r["DisplayName"]for r in csv.DictReader(open(a.source/files[0]))}
 grouped=collections.defaultdict(set);excluded=0
 for row in csv.DictReader(open(a.source/files[1])):
  if row["LabelName1"] not in labels or row["LabelName2"] not in labels:excluded+=1;continue
  boxes=tuple(float(row[f"{direction}{index}"])for index in [1,2]for direction in ["XMin","YMin","XMax","YMax"])
  if any(not (0<=boxes[k]<boxes[k+2]<=1 and 0<=boxes[k+1]<boxes[k+3]<=1)for k in (0,4)):raise ValueError("invalid original box")
  k=(row["ImageID"],row["LabelName1"],row["LabelName2"],boxes)
  grouped[k].add(row["RelationshipLabel"])
 counts=collections.Counter();images=collections.defaultdict(set);rules=collections.Counter()
 handles={k:(a.out/(k+".jsonl")).open("w")for k in ["fit","selection","held"]}
 try:
  for (image,label1,label2,boxes),rels in sorted(grouped.items()):
   part=partition(image);images[part].add(image);counts[part+":pairs"]+=1;counts[part+":annotations"]+=len(rels)
   row={"image":image,"label1":label1,"label2":label2,"box1":boxes[:4],"box2":boxes[4:],"relations":sorted(rels)}
   handles[part].write(json.dumps(row,separators=(',',':'))+"\n")
 finally:
  for f in handles.values():f.close()
 for k,ids in images.items():counts[k+":images"]=len(ids)
 manifest={"schema":"asterion.control.original-visual-relationship-source/1","originalSource":"https://storage.googleapis.com/openimages/web/download_v7.html","sourceSha256":pins,"annotationLicense":"CC BY 4.0","originalLabels":labels,
 "counts":counts,"excludedNonBoxableAttributeAnnotations":excluded,"partitionBy":"whole source image ID; deterministic SHA split before fit","unlabeledPairsUsedAsNegatives":False,"externalModel":False}
 (a.out/"manifest.json").write_text(json.dumps(manifest,sort_keys=True,indent=2));print(json.dumps(counts))
if __name__=="__main__":main()
