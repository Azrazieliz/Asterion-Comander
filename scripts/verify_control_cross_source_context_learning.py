#!/usr/bin/env python3
"""Actual native context retrieval, with all new dependency source groups held
out. Original Control descriptions are fit/selection only; comments omitted
from candidate code bodies and independent baseline rank scores recomputed."""
import argparse,pathlib,json,hashlib
from verify_control_original_source_role_learning import read,write,invoke,independent_baseline,inputs,sha
PROFILES=[{"weight":m,"contextWeight":c,"contextLearnedWeight":l}for m,c,l in [(0,0,0),(1,0,0),(0,.5,0),(0,1,0),(0,2,0),(1,.5,0),(1,1,0),(1,1,.25),(1,1,1),(0,1,1)]]
def prepare(source,prior,out):
 raw=read(source);cat=raw["declarationCatalog"];docs=raw["descriptionPairs"];previous={r["id"]:p for p in ("fit","selection","held")for r in read(prior/(p+".json"))}
 lanes={k:[]for k in ("fit","selection","held")}
 for row in docs:
  if row["path"].startswith("shared/asterion-files/native/android/src/"):lane="held"
  elif row["symbolId"]in previous:lane="fit"if previous[row["symbolId"]]=="fit"else"selection"
  else:raise ValueError("unexpected source document domain")
  lanes[lane].append({"id":row["symbolId"],"text":row["description"]["text"],"sourceGroup":row["sourceGroup"],"sourceSha256":row["sourceSha256"],"commentSha256":row["description"]["commentSha256"],"partition":lane})
 groups={k:{r["sourceGroup"]for r in v}for k,v in lanes.items()}
 assert not(groups["fit"]&groups["selection"] or groups["fit"]&groups["held"] or groups["selection"]&groups["held"])
 assert len({r["commentSha256"]for r in docs_to_rows(lanes)})==len(docs)
 assert all(r["bodyCodeSha256"]==sha(r["bodyCode"].encode())for r in cat)
 write(out/"catalog.json",cat)
 for k,rows in lanes.items():write(out/(k+".json"),rows)
 manifest={"schema":"asterion.control.cross-source-context-split/1","originalSourceRevision":raw["originalRevision"],"originalSourceManifestSha256":sha(json.dumps(raw["originalManifest"],sort_keys=True).encode()),"originalSourceEvidenceSha256":sha(source.read_bytes()),"originalFiles":raw["originalFiles"],"allOriginalDeclarations":len(cat),"sourceAttestedDescriptionPairs":len(docs),"catalogSha256":sha((out/"catalog.json").read_bytes()),"partitions":{k:{"rows":len(rows),"sourceGroups":len(groups[k]),"sha256":sha((out/(k+".json")).read_bytes())}for k,rows in lanes.items()},"originalFileGroupsDisjoint":True,"heldDomain":"previously unevaluated original shared Android production dependency sources","priorControlHeldNowSelectionOnly":True,"commentsRemovedFromCandidateBody":True,"profileGrid":PROFILES,"externalModel":False}
 write(out/"manifest.json",manifest);print(json.dumps(manifest["partitions"]))
def docs_to_rows(lanes):return [r for rows in lanes.values()for r in rows]
def selected(kernel,out):
 m,q=inputs(out,"fit");q["operation"]="cognition.engineering.repository.role_fit";q["grant"]["memoryBytes"]=512<<20
 fit=invoke(kernel,q);write(out/"fit-frozen.json",fit)
 _,q=inputs(out,"selection");q["grant"]["memoryBytes"]=512<<20
 q.update(operation="cognition.engineering.repository.role_assess",model=fit["model"],modelDigest=fit["modelDigest"],partition="selection",profiles=PROFILES)
 result=invoke(kernel,q);write(out/"selection-assessment.json",result)
 winner=max(result["profiles"],key=lambda r:(r["meanReciprocalRank"],r["top10"],-r["weight"]-r["contextWeight"]-r["contextLearnedWeight"]))
 chosen={k:winner[k]for k in ("weight","contextWeight","contextLearnedWeight")}
 freeze={"modelDigest":fit["modelDigest"],"modelSha256":sha((out/"fit-frozen.json").read_bytes()),"selectionSha256":sha((out/"selection-assessment.json").read_bytes()),"chosenProfile":chosen,"selectionCriteria":"highest mean reciprocal rank; top10; least weight sum","heldParametersUpdated":False}
 write(out/"selection-frozen.json",freeze)
 print(json.dumps({"fit":{k:v for k,v in fit.items()if k!="model"},"selection":[{k:v for k,v in x.items()if k!="actualRanks"}for x in result["profiles"]],"chosen":chosen}))
def held(kernel,out):
 freeze=read(out/"selection-frozen.json")
 assert sha((out/"fit-frozen.json").read_bytes())==freeze["modelSha256"] and sha((out/"selection-assessment.json").read_bytes())==freeze["selectionSha256"]
 fit=read(out/"fit-frozen.json");m,q=inputs(out,"held")
 q["grant"]["memoryBytes"]=512<<20
 baseline=PROFILES[0];prior=PROFILES[1];chosen=freeze["chosenProfile"]
 profiles=[baseline,prior]+([chosen]if chosen not in (baseline,prior)else[])
 q.update(operation="cognition.engineering.repository.role_assess",model=fit["model"],modelDigest=freeze["modelDigest"],partition="held",profiles=profiles)
 result=invoke(kernel,q);write(out/"held-assessment.json",result)
 base=result["profiles"][0];independent=independent_baseline(q["declarations"],q["observations"])
 parity=sum(independent[r["originalDeclarationId"]]==r["rank"]for r in base["actualRanks"])
 summary={"schema":"asterion.control.cross-source-context-learning-assessment/1","originalManifest":m,"selectionFrozen":freeze,"fitSummary":{k:v for k,v in fit.items()if k!="model"},"actualNativeHeldProfiles":[{k:v for k,v in row.items()if k!="actualRanks"}for row in result["profiles"]],"actualHeldDetailedSha256":sha((out/"held-assessment.json").read_bytes()),"independentPythonExactLexicalRankParity":parity,"independentRankTotal":len(independent),"heldDomainNeverUsedForFitOrSelection":True,"sourceAttestedNotIndependentNaturalLanguage":True,"candidateActivated":False,"generalLanguageQualified":False,"externalModel":False}
 write(out/"assessment.json",summary)
 print(json.dumps({"held":summary["actualNativeHeldProfiles"],"independentParity":parity,"heldRows":len(independent),"chosen":chosen}))
 if parity!=len(independent):raise SystemExit(1)
def main():
 p=argparse.ArgumentParser();p.add_argument("--phase",required=True,choices=["prepare","fit-selection","held"]);p.add_argument("--source",type=pathlib.Path);p.add_argument("--prior",type=pathlib.Path);p.add_argument("--kernel",type=pathlib.Path);p.add_argument("--out",type=pathlib.Path,required=True);a=p.parse_args();a.out.mkdir(parents=True,exist_ok=True)
 if a.phase=="prepare":prepare(a.source,a.prior,a.out)
 elif a.phase=="fit-selection":selected(a.kernel,a.out)
 else:held(a.kernel,a.out)
if __name__=="__main__":main()
