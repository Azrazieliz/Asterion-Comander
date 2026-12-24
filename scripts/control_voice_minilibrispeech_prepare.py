#!/usr/bin/env python3
"""Losslessly admit the published OpenSLR 31 Mini LibriSpeech original recordings.
Selection is sealed from member identifiers and original chapter metadata before
reading any speech or transcript. Fit never sees held-out labels or paths.
"""
import argparse, hashlib, json, re, tarfile, tempfile
from pathlib import Path
from collections import defaultdict
from control_voice_librispeech_prepare import (
    sha_bytes, sha_file, seal_json, decode_flac, write_wav, validate_partitions,
    MAX_REFERENCE_BYTES,
)
ARCHIVES = {"train-clean-5.tar.gz":"5df7d4e78065366204ca6845bb08f490",
            "dev-clean-2.tar.gz":"6d7ab67ac6a1d2c993d050e16d61080d"}
ID = re.compile(r"^(\d+)-(\d+)-(\d+)$")
BANNED_SPEAKERS={"1580","6930","8455"}
BANNED_BOOKS={"108","2681","27067"}
def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument("archive_directory",type=Path)
    parser.add_argument("output",type=Path)
    parser.add_argument("--ffmpeg",default="ffmpeg")
    a=parser.parse_args()
    output=a.output.resolve()
    if output.exists(): raise ValueError("New output directory required")
    paths={name:a.archive_directory/name for name in ARCHIVES}
    pins={}
    for name,p in paths.items():
        with p.open("rb") as f: md5=hashlib.file_digest(f,"md5").hexdigest()
        if md5!=ARCHIVES[name]:raise ValueError("Original archive MD5 differs from official OpenSLR checksum")
        pins[name]={"officialMd5":md5,"sha256":sha_file(p),"bytes":p.stat().st_size}
    with tarfile.open(paths["train-clean-5.tar.gz"]) as t:
        chapters_raw=t.extractfile("LibriSpeech/CHAPTERS.TXT").read()
        license_raw=t.extractfile("LibriSpeech/LICENSE.TXT").read()
    chapters={}
    for line in chapters_raw.decode().splitlines():
        if not line.strip() or line.lstrip().startswith(";"):continue
        row=[x.strip() for x in line.split("|",7)]
        if len(row)<6 or not all(row[i].isdigit() for i in [0,1,4,5]):raise ValueError("Original metadata invalid")
        if row[0] in chapters:raise ValueError("Duplicate chapter")
        chapters[row[0]]=(row[1],row[3],row[4],row[5])
    meta_pin=sha_bytes(chapters_raw)
    candidates={}
    for name,p in paths.items():
        by_speaker=defaultdict(list)
        with tarfile.open(p) as t:
            for m in t:
                if not m.isfile() or not m.name.endswith(".flac"):continue
                identity=Path(m.name).stem
                match=ID.fullmatch(identity)
                if not match:raise ValueError("Invalid source identity")
                speaker,chapter,_=match.groups()
                entry=chapters.get(chapter)
                if not entry or speaker!=entry[0]:raise ValueError("Original chapter source mismatch: "+identity)
                if speaker in BANNED_SPEAKERS or entry[3] in BANNED_BOOKS:continue
                by_speaker[speaker].append((identity,entry[2],entry[3]))
        candidates[name]=by_speaker
    selected={}; used_speakers=set(); used_projects=set();used_books=set()
    for part,name,n,k in [("fit","train-clean-5.tar.gz",16,8),("calibration","dev-clean-2.tar.gz",8,5),("evaluation","dev-clean-2.tar.gz",8,5)]:
        cohort={}
        selected_speakers=set()
        partition_projects=set();partition_books=set()
        for speaker,records in sorted(candidates[name].items(),key=lambda x:int(x[0])):
            if speaker in used_speakers:continue
            allowed=sorted([row for row in records if row[1] not in used_projects and row[2] not in used_books],key=lambda x:tuple(map(int,x[0].split("-"))))
            if len(allowed)<k:continue
            for row in allowed[:k]:
                cohort[row[0]]=name;partition_projects.add(row[1]);partition_books.add(row[2])
            selected_speakers.add(speaker)
            if len(selected_speakers)==n:break
        if len(selected_speakers)!=n:raise ValueError("Insufficient independent source groups "+part)
        used_speakers|=selected_speakers;used_projects|=partition_projects;used_books|=partition_books
        selected[part]=cohort
    plan={"schema":"asterion.control.minilibrispeech-original-cohort/1","license":"CC BY 4.0","officialSource":"https://openslr.org/31/","sourceArchives":pins,"chapterMetadataSha256":meta_pin,"licenseSha256":sha_bytes(license_raw),"selectionBeforeWaveformOrTranscriptRead":True,"selectedIdentities":selected}
    output.parent.mkdir(parents=True,exist_ok=True)
    with tempfile.TemporaryDirectory(dir=output.parent,prefix=".original-voice-") as temp:
        stage=Path(temp);plan_pin=seal_json(stage/"source-plan.json",plan)
        (stage/"LICENSE.TXT").write_bytes(license_raw)
        (stage/"CHAPTERS.TXT").write_bytes(chapters_raw)
        rows={k:[] for k in selected};refused={k:[] for k in selected}
        for part in selected:
            (stage/part/"original-flac").mkdir(parents=True)
        for name,p in paths.items():
            wanted={i:part for part,ids in selected.items() for i,archive in ids.items() if archive==name}
            references={};flacs={}
            with tarfile.open(p) as t:
                for m in t:
                    if not m.isfile():continue
                    if m.name.endswith(".flac"):
                        identity=Path(m.name).stem
                        if identity in wanted:
                            if identity in flacs:raise ValueError("Duplicate source recording")
                            flacs[identity]=t.extractfile(m).read()
                    elif m.name.endswith(".trans.txt"):
                        chapter=Path(m.name).name.split(".")[0]
                        if not any(i.startswith(chapter+"-") for i in wanted):continue
                        for line in t.extractfile(m).read().splitlines():
                            identity,sep,reference=line.partition(b" ")
                            identity=identity.decode("ascii")
                            if identity in wanted:
                                if not sep or identity in references:raise ValueError("Duplicate source transcript")
                                references[identity]=reference
            if set(flacs)!=set(wanted) or set(references)!=set(wanted):raise ValueError("Frozen cohort incomplete")
            for identity,part in sorted(wanted.items()):
                speaker,chapter,_=ID.fullmatch(identity).groups()
                _,subset,project,book=chapters[chapter];raw=flacs.pop(identity);reference=references.pop(identity)
                flac_pin=sha_bytes(raw);transcript_pin=sha_bytes(reference)
                base={"id":identity,"partition":part,"speakerId":speaker,"sourceGroup":f"gutenberg:{book}","librispeechChapterId":chapter,"librivoxProjectId":project,"gutenbergBookId":book,"originalSubset":subset,"originalFlacSha256":flac_pin,"originalTranscriptSha256":transcript_pin,"originalArchiveSha256":pins[name]["sha256"],"chapterMetadataSha256":meta_pin}
                try:
                    decoded=reference.decode("utf-8")
                    if not reference or len(reference)>MAX_REFERENCE_BYTES or any(ord(c)<32 or 127<=ord(c)<=159 for c in decoded):raise ValueError("Invalid exact reference extent")
                    pcm=decode_flac(raw,a.ffmpeg)
                except (ValueError,UnicodeDecodeError) as e:
                    refused[part].append(base|{"reason":str(e)});continue
                d=stage/part;flac=d/"original-flac"/(identity+".flac");wav=d/(identity+".wav");txt=d/(identity+".txt")
                flac.write_bytes(raw);write_wav(wav,pcm);txt.write_bytes(reference);pcm_pin=sha_bytes(pcm)
                source_root=f"openslr:31:{pins[name]['sha256']}:{identity}:{flac_pin}:{meta_pin}"
                rows[part].append(base|{"sourceRoot":source_root,"sourceSha256":sha_file(wav),"pcmSha256":pcm_pin,"sourcePcmSha256":pcm_pin,"transcriptSha256":transcript_pin,"permissionId":f"openslr:31:cc-by-4.0:{part}:{identity}","kind":"human","samples":len(pcm)//2,"audioFile":str(wav.relative_to(stage)),"transcriptFile":str(txt.relative_to(stage)),"originalFlacFile":str(flac.relative_to(stage))})
        validate_partitions(rows)
        permissions={"schema":"asterion.control.acoustic-permissions/1","authorizedSources":[{k:r[k] for k in ("permissionId","sourceRoot","sourceSha256")}|{"permittedUse":"fit"} for r in rows["fit"]]}
        permission_pin=seal_json(stage/"fit-permissions.json",permissions)
        fit=[{k:r[k] for k in ("id","audioFile","transcriptFile","sourceRoot","sourceSha256","transcriptSha256","speakerId","sourceGroup","permissionId","kind")} for r in rows["fit"]]
        excluded=[{k:r[k] for k in ("partition","id","sourceSha256","pcmSha256","sourcePcmSha256","speakerId","sourceGroup")} for part in ("calibration","evaluation") for r in rows[part]]
        spec={"language":"en","vocabulary":[],"hidden":48,"seed":0x4153544552494f4e,"beamWidth":8,"maximumTokens":1024,"minimumSequenceMargin":0.05,"encoderProfile":"input-conditioned-leak-v1"}
        inventory={"schema":"asterion.control.temporal-fit-inventory/1","permissionManifestSha256":permission_pin,"spec":spec,"fit":fit,"excluded":excluded,"learningRate":0.004,"batchSize":2,"epochs":3}
        inventory_pin=seal_json(stage/"fit-inventory.json",inventory)
        for part in ("calibration","evaluation"):
            seal_json(stage/f"{part}-source-evidence.json",{"schema":"asterion.control.native-original-acoustic-holdout/1","partition":part,"rows":rows[part]})
        seal_json(stage/"original-source-receipt.json",{"schema":"asterion.control.native-original-acoustic-source-receipt/1","sourcePlanSha256":plan_pin,"sourcePlan":plan,"admitted":rows,"refused":refused,"fitInventorySha256":inventory_pin,"fitPermissionSha256":permission_pin,"normalizationPerformed":False,"externalWeights":False,"recognitionAcquired":False,"activationAuthorized":False})
        stage.rename(output)
    print(json.dumps({"state":"original_source_cohort_prepared","recordings":{k:len(v) for k,v in rows.items()},"refused":{k:len(v) for k,v in refused.items()},"fitInventorySha256":inventory_pin,"recognitionAcquired":False,"activationAuthorized":False}))
if __name__=="__main__":main()
