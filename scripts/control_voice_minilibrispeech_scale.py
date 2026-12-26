#!/usr/bin/env python3
"""Scale native acoustic acquisition to the complete eligible original Mini
LibriSpeech training archive. Keep the separately sealed development/final
evaluation source groups exactly unchanged. Archive-backed originals are never
duplicated or reconstructed; WAV transport is lossless PCM and exact reference
bytes are untouched. No held-out waveform/reference is read by this operator.
"""
import argparse,hashlib,json,re,tarfile,tempfile,shutil,os
from pathlib import Path
from control_voice_librispeech_prepare import sha_bytes,sha_file,seal_json,decode_flac,write_wav,validate_partitions,MAX_REFERENCE_BYTES
from control_voice_minilibrispeech_prepare import ARCHIVES,ID,BANNED_BOOKS,BANNED_SPEAKERS
def main():
 ap=argparse.ArgumentParser(description=__doc__);ap.add_argument("baseline",type=Path);ap.add_argument("archives",type=Path);ap.add_argument("output",type=Path);ap.add_argument("--ffmpeg",default="ffmpeg");args=ap.parse_args()
 baseline=args.baseline.resolve(strict=True);out=args.output.resolve()
 if out.exists():raise ValueError("New scaled original cohort required")
 audit=json.loads((baseline/"original-source-receipt.json").read_text())
 old=audit["sourcePlan"]
 if old.get("schema")!="asterion.control.minilibrispeech-original-cohort/1" or old.get("license")!="CC BY 4.0" or audit["activationAuthorized"] is not False:raise ValueError("Exact unaccepted original cohort required")
 if sha_file(baseline/"source-plan.json")!=audit["sourcePlanSha256"] or json.loads((baseline/"source-plan.json").read_text())!=old:raise ValueError("Original source plan changed")
 for name,md5 in ARCHIVES.items():
  p=args.archives/name;pin=old["sourceArchives"][name]
  if p.is_symlink() or p.stat().st_size!=pin["bytes"] or sha_file(p)!=pin["sha256"]:raise ValueError("Official original archive changed")
  with p.open("rb") as f:
   if hashlib.file_digest(f,"md5").hexdigest()!=md5:raise ValueError("Official checksum changed")
 train=args.archives/"train-clean-5.tar.gz"
 with tarfile.open(train) as t:
  metadata=t.extractfile("LibriSpeech/CHAPTERS.TXT").read();license_text=t.extractfile("LibriSpeech/LICENSE.TXT").read()
 if sha_bytes(metadata)!=old["chapterMetadataSha256"] or sha_bytes(license_text)!=old["licenseSha256"]:raise ValueError("Original source metadata changed")
 chapters={}
 for line in metadata.decode().splitlines():
  if not line.strip() or line.lstrip().startswith(";"):continue
  row=[x.strip() for x in line.split("|",7)]
  if len(row)<6 or not all(row[i].isdigit() for i in [0,1,4,5]):raise ValueError("Invalid source chapter metadata")
  chapters[row[0]]=(row[1],row[3],row[4],row[5])
 held={part:audit["admitted"][part] for part in ("calibration","evaluation")}
 for part in held:
  v=json.loads((baseline/f"{part}-source-evidence.json").read_text())
  if v["rows"]!=held[part] or v["partition"]!=part:raise ValueError("Presealed held source evidence changed")
 held_speakers={r["speakerId"] for rows in held.values() for r in rows}
 held_books={r["gutenbergBookId"] for rows in held.values() for r in rows}
 held_projects={r["librivoxProjectId"] for rows in held.values() for r in rows}
 candidates={}
 # Freeze full eligible training membership from original tar names and
 # original chapter metadata, before opening any selected sound or transcript.
 with tarfile.open(train) as t:
  for m in t:
   if not m.isfile() or not m.name.endswith(".flac"):continue
   identity=Path(m.name).stem;match=ID.fullmatch(identity)
   if not match or identity in candidates:raise ValueError("Duplicate or unknown source member")
   speaker,chapter,_=match.groups();entry=chapters.get(chapter)
   if not entry or entry[0]!=speaker:raise ValueError("Training member original chapter mismatch")
   if speaker in held_speakers|BANNED_SPEAKERS or entry[2] in held_projects or entry[3] in held_books|BANNED_BOOKS:continue
   candidates[identity]=m.name
 if not candidates or not set(r["id"] for r in audit["admitted"]["fit"])<=set(candidates):raise ValueError("Scaled fit must retain earlier eligible original source membership")
 plan=dict(old);plan["selectedIdentities"]={"fit":{k:"train-clean-5.tar.gz" for k in sorted(candidates)},"calibration":old["selectedIdentities"]["calibration"],"evaluation":old["selectedIdentities"]["evaluation"]}
 plan["scaledFromSourceReceiptSha256"]=sha_file(baseline/"original-source-receipt.json");plan["originalFitAllEligibleTrainingArchiveMembers"]=True;plan["heldOutSourceGroupsUnchanged"]=True
 out.parent.mkdir(exist_ok=True,parents=True)
 with tempfile.TemporaryDirectory(dir=out.parent,prefix=".scaled-original-voice-")as tmp:
  stage=Path(tmp);plan_pin=seal_json(stage/"source-plan.json",plan)
  (stage/"LICENSE.TXT").write_bytes(license_text);(stage/"CHAPTERS.TXT").write_bytes(metadata)
  for part in held:shutil.copytree(baseline/part,stage/part,copy_function=os.link)
  (stage/"fit").mkdir()
  refs={}
  with tarfile.open(train) as t:
   for m in t:
    if not m.isfile() or not m.name.endswith(".trans.txt"):continue
    for line in t.extractfile(m).read().splitlines():
     i,sep,reference=line.partition(b" ");identity=i.decode("ascii")
     if identity in candidates:
      if not sep or identity in refs:raise ValueError("Original source transcript extent changed")
      refs[identity]=reference
  if set(refs)!=set(candidates):raise ValueError("Original fit references incomplete")
  fit=[];refused=[];found=set()
  with tarfile.open(train) as t:
   for m in t:
    identity=Path(m.name).stem
    if not m.isfile() or m.name!=candidates.get(identity):continue
    if identity in found:raise ValueError("Duplicate original waveform")
    found.add(identity);raw=t.extractfile(m).read();reference=refs[identity];speaker,chapter,_=ID.fullmatch(identity).groups()
    _,subset,project,book=chapters[chapter];fp=sha_bytes(raw);rp=sha_bytes(reference)
    base={"id":identity,"partition":"fit","speakerId":speaker,"sourceGroup":f"gutenberg:{book}","librispeechChapterId":chapter,"librivoxProjectId":project,"gutenbergBookId":book,"originalSubset":subset,"originalFlacSha256":fp,"originalTranscriptSha256":rp,"originalArchiveSha256":old["sourceArchives"][train.name]["sha256"],"chapterMetadataSha256":old["chapterMetadataSha256"],"originalFlacArchiveMember":m.name}
    try:
     decoded=reference.decode()
     if not reference or len(reference)>MAX_REFERENCE_BYTES or any(ord(c)<32 or 127<=ord(c)<=159 for c in decoded):raise ValueError("Invalid exact reference extent")
     pcm=decode_flac(raw,args.ffmpeg)
    except (ValueError,UnicodeDecodeError) as error:refused.append(base|{"reason":str(error)});continue
    path=stage/"fit"/(identity+".wav");txt=stage/"fit"/(identity+".txt");write_wav(path,pcm);txt.write_bytes(reference);pp=sha_bytes(pcm)
    source_root=f"openslr:31:{base['originalArchiveSha256']}:{identity}:{fp}:{base['chapterMetadataSha256']}"
    fit.append(base|{"sourceRoot":source_root,"sourceSha256":sha_file(path),"pcmSha256":pp,"sourcePcmSha256":pp,"transcriptSha256":rp,"permissionId":f"openslr:31:cc-by-4.0:fit:{identity}","kind":"human","samples":len(pcm)//2,"audioFile":str(path.relative_to(stage)),"transcriptFile":str(txt.relative_to(stage))})
    if len(found)%100==0:print(json.dumps({"admittedTraining":len(fit),"processed":len(found),"frozenOriginalTrainingExtent":len(candidates)}),flush=True)
  if found!=set(candidates):raise ValueError("Frozen original training extent not completely processed")
  fit.sort(key=lambda x:tuple(map(int,x["id"].split("-"))))
  rows={"fit":fit,**held};validate_partitions(rows)
  permissions={"schema":"asterion.control.acoustic-permissions/1","authorizedSources":[{k:r[k] for k in ("permissionId","sourceRoot","sourceSha256")}|{"permittedUse":"fit"} for r in fit]}
  permission_pin=seal_json(stage/"fit-permissions.json",permissions)
  fit_inventory=[{k:r[k] for k in ("id","audioFile","transcriptFile","sourceRoot","sourceSha256","transcriptSha256","speakerId","sourceGroup","permissionId","kind")} for r in fit]
  excluded=[{k:r[k] for k in ("partition","id","sourceSha256","pcmSha256","sourcePcmSha256","speakerId","sourceGroup")} for part in held for r in held[part]]
  # Larger real source cohort and wider native representation, no prior
  # candidate weights reused. Final protected evaluation remains unchanged.
  spec={"language":"en","vocabulary":[],"hidden":96,"seed":0x4153544552494f4e,"beamWidth":8,"maximumTokens":1024,"minimumSequenceMargin":0.05,"encoderProfile":"alignment-balanced-leak-v2"}
  inventory={"schema":"asterion.control.temporal-fit-inventory/1","permissionManifestSha256":permission_pin,"spec":spec,"fit":fit_inventory,"excluded":excluded,"learningRate":0.003,"batchSize":4,"epochs":3}
  inventory_pin=seal_json(stage/"fit-inventory.json",inventory)
  for part in held:seal_json(stage/f"{part}-source-evidence.json",{"schema":"asterion.control.native-original-acoustic-holdout/1","partition":part,"rows":held[part]})
  seal_json(stage/"original-source-receipt.json",{"schema":"asterion.control.native-original-acoustic-source-receipt/1","sourcePlanSha256":plan_pin,"sourcePlan":plan,"admitted":rows,"refused":{"fit":refused,"calibration":audit["refused"]["calibration"],"evaluation":audit["refused"]["evaluation"]},"fitInventorySha256":inventory_pin,"fitPermissionSha256":permission_pin,"normalizationPerformed":False,"externalWeights":False,"recognitionAcquired":False,"activationAuthorized":False,"heldOutWaveformOrTranscriptReadByPreparation":False,"archiveBackedOriginalFlac":True})
  # Source restoration is separate from signed candidate acceptance. A missing
  # prior evaluation policy must not destroy already prepared original audio.
  # Never manufacture a policy or imply that acquisition grants activation.
  policy=baseline/"development-gate-policy.json"
  if policy.is_file() and not policy.is_symlink():shutil.copy2(policy,stage/"development-gate-policy.json")
  seal_json(stage/"development-policy-status.json",{"schema":"asterion.control.acoustic-development-policy-status/1","originalPolicyPreserved":policy.is_file() and not policy.is_symlink(),"independentAdmissionEstablished":False,"activationAuthorized":False})
  stage.rename(out)
 print(json.dumps({"state":"scaled_original_cohort_prepared","fitRecordings":len(fit),"fitSpeakers":len({x["speakerId"] for x in fit}),"fitSeconds":sum(x["samples"] for x in fit)/16000,"fitRefused":len(refused),"calibrationAndEvaluationUnchanged":True,"fitInventorySha256":inventory_pin,"recognitionAcquired":False}),flush=True)
if __name__=="__main__":main()
