#!/usr/bin/env python3
"""Actual native source-role acquisition, file-disjoint selection and held
ranking. Original repository comments are source-attested descriptions, not
independent natural-language comprehension or behavioral verification."""
import argparse,pathlib,json,hashlib,subprocess,collections,math
def sha(x):return hashlib.sha256(x).hexdigest()
def write(path,d):path.write_text(json.dumps(d,indent=2,sort_keys=True)+"\n")
def read(path):return json.loads(path.read_text())
def invoke(kernel,q):
 r=json.loads(subprocess.run([str(kernel)],input=json.dumps(q),text=True,capture_output=True,check=True).stdout)
 if not r["ok"]:raise RuntimeError(r["error"])
 return r["result"]
def split(source,out):
 raw=read(source);cat=raw["declarationCatalog"];docs=raw["descriptionPairs"]
 groups={r["sourceGroup"]for r in docs}
 assigned={g:("fit" if (n:=int(sha(("control-source-role-split-v1:"+g).encode())[:8],16)%100)<70 else "selection" if n<85 else "held")for g in groups}
 lanes={k:[]for k in ("fit","selection","held")}
 for row in docs:
  k=assigned[row["sourceGroup"]];lanes[k].append({"id":row["symbolId"],"text":row["description"]["text"],"sourceGroup":row["sourceGroup"],"sourceSha256":row["sourceSha256"],"commentSha256":row["description"]["commentSha256"],"partition":k})
 assert all(lanes.values());assert len({r["commentSha256"]for r in docs_to_rows(lanes)})==len(docs)
 write(out/"catalog.json",cat)
 for k,rows in lanes.items():write(out/(k+".json"),rows)
 manifest={"schema":"asterion.control.original-source-role-file-split/1","originalSourceRevision":raw["originalRevision"],"originalSourceManifestSha256":sha(json.dumps(raw["originalManifest"],sort_keys=True).encode()),"originalSourceEvidenceSha256":sha(source.read_bytes()),"originalFiles":raw["originalFiles"],"allOriginalDeclarations":len(cat),"sourceAttestedDescriptionPairs":len(docs),"catalogSha256":sha((out/"catalog.json").read_bytes()),"partitions":{k:{"rows":len(rows),"sourceGroups":len({r["sourceGroup"]for r in rows}),"sha256":sha((out/(k+".json")).read_bytes())}for k,rows in lanes.items()},"originalFileGroupsDisjoint":True,"externalModel":False}
 write(out/"manifest.json",manifest);print(json.dumps(manifest["partitions"]))
def docs_to_rows(lanes):return [r for rows in lanes.values()for r in rows]
def inputs(out,split):
 m=read(out/"manifest.json");cat=read(out/"catalog.json");rows=read(out/(split+".json"))
 assert sha((out/"catalog.json").read_bytes())==m["catalogSha256"] and sha((out/(split+".json")).read_bytes())==m["partitions"][split]["sha256"]
 return m,{"sourceRevision":m["originalSourceRevision"],"declarations":cat,"observations":rows,"grant":{"memoryBytes":256<<20}}
def selection(kernel,out):
 m,q=inputs(out,"fit");q["operation"]="cognition.engineering.repository.role_fit"
 fitted=invoke(kernel,q);write(out/"fit-frozen.json",fitted)
 _,q=inputs(out,"selection");q.update(operation="cognition.engineering.repository.role_assess",model=fitted["model"],modelDigest=fitted["modelDigest"],partition="selection",weights=[0,0.25,0.5,1,2,4])
 result=invoke(kernel,q);write(out/"selection-assessment.json",result)
 winner=max(result["profiles"],key=lambda p:(p["meanReciprocalRank"],p["top10"],-p["weight"]))
 freeze={"modelDigest":fitted["modelDigest"],"modelSha256":sha((out/"fit-frozen.json").read_bytes()),"selectionSha256":sha((out/"selection-assessment.json").read_bytes()),"chosenWeight":winner["weight"],"selectionCriteria":"highest mean reciprocal rank, then top10, then smaller learned association weight","heldParametersUpdated":False}
 write(out/"selection-frozen.json",freeze)
 print(json.dumps({"fittedDocuments":fitted["fitDocuments"],"sourceTokenAssociations":fitted["sourceTokenAssociations"],"selection":[{k:v for k,v in x.items()if k!="actualRanks"}for x in result["profiles"]],"chosenWeight":winner["weight"]}))
def words(source):
 out=set();token="";chars=list(source)
 for i,c in enumerate(chars):
  split=c.isupper() and i>0 and (chars[i-1].islower() or (chars[i-1].isupper() and i+1<len(chars) and chars[i+1].islower()))
  if not c.isalnum() or split:
   if token:out.add(token);token=""
  if c.isalnum():token+=c.lower()
 if token:out.add(token)
 return out
def independent_baseline(cat,queries):
 docs=[];df=collections.Counter()
 for row in cat:
  w={x:1 for x in words(row["path"])}
  for x in words((row.get("owner")or "").rsplit(".",1)[-1]):w[x]=2
  for x in words(row["name"]):w[x]=5
  docs.append((row["id"],w));df.update(w.keys())
 n=len(docs);idf={k:math.log(1+(n-v+0.5)/(v+0.5))for k,v in df.items()};ranks={}
 for q in queries:
  tokens=sorted(words(q["text"]))
  ordered=sorted(((i,sum(w[t]*idf[t]for t in tokens if t in w))for i,w in docs),key=lambda p:(-p[1],p[0]))
  ranks[q["id"]]=next(i for i,(ident,_)in enumerate(ordered,1)if ident==q["id"])
 return ranks
def held(kernel,out):
 freeze=read(out/"selection-frozen.json");assert sha((out/"fit-frozen.json").read_bytes())==freeze["modelSha256"] and sha((out/"selection-assessment.json").read_bytes())==freeze["selectionSha256"]
 fitted=read(out/"fit-frozen.json");m,q=inputs(out,"held")
 weights=[0]if freeze["chosenWeight"]==0 else [0,freeze["chosenWeight"]]
 q.update(operation="cognition.engineering.repository.role_assess",model=fitted["model"],modelDigest=freeze["modelDigest"],partition="held",weights=weights)
 result=invoke(kernel,q);write(out/"held-assessment.json",result)
 base=result["profiles"][0];chosen=result["profiles"][-1]
 independent=independent_baseline(q["declarations"],q["observations"])
 parity=sum(independent[r["originalDeclarationId"]]==r["rank"]for r in base["actualRanks"])
 summary={"schema":"asterion.control.original-source-role-learning-transfer/1","originalManifest":m,"originalSourceFileGroupsDisjoint":True,"independentPythonExactLexicalRankParity":parity,"independentPythonExactLexicalRankTotal":len(independent),"originalSourceAttestedDescriptionsNotIndependentBehavioralObjectives":True,"selectionFrozen":freeze,"fitSummary":{k:v for k,v in fitted.items()if k!="model"},"actualNativeHeldProfiles":[{k:v for k,v in x.items()if k!="actualRanks"}for x in result["profiles"]],"actualHeldDetailedSha256":sha((out/"held-assessment.json").read_bytes()),"heldMeanReciprocalRankImproved":chosen["meanReciprocalRank"]>base["meanReciprocalRank"],"heldTop10Improved":chosen["top10"]>base["top10"],"candidateActivated":False,"generalLanguageQualified":False,"externalModel":False}
 write(out/"assessment.json",summary)
 print(json.dumps({"actualHeldProfiles":summary["actualNativeHeldProfiles"],"independentParity":parity,"heldRows":len(independent),"chosenWeight":freeze["chosenWeight"]}))
 if parity!=len(independent):raise SystemExit(1)
def main():
 p=argparse.ArgumentParser();p.add_argument("--phase",choices=["prepare","fit-selection","held"],required=True);p.add_argument("--source",type=pathlib.Path);p.add_argument("--kernel",type=pathlib.Path);p.add_argument("--out",type=pathlib.Path,required=True);a=p.parse_args();a.out.mkdir(parents=True,exist_ok=True)
 if a.phase=="prepare":split(a.source,a.out)
 elif a.phase=="fit-selection":selection(a.kernel,a.out)
 else:held(a.kernel,a.out)
if __name__=="__main__":main()
