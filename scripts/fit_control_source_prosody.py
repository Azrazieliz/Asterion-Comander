#!/usr/bin/env python3
"""Actual fit-only source-prosody acquisition through the shared native module."""
import argparse, hashlib, json, pathlib, struct, subprocess, wave, os, tempfile

def sha(data): return hashlib.sha256(data).hexdigest()

def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("--cohort",required=True,type=pathlib.Path)
    p.add_argument("--plan-sha256",required=True)
    p.add_argument("--native-profile-executable",required=True,type=pathlib.Path)
    p.add_argument("--executable-sha256",required=True)
    p.add_argument("--output",required=True,type=pathlib.Path)
    a=p.parse_args();root=a.cohort.resolve(strict=True)
    plan_bytes=(root/'native-fit-plan.json').read_bytes()
    if sha(plan_bytes)!=a.plan_sha256 or sha(a.native_profile_executable.read_bytes())!=a.executable_sha256:raise ValueError("Exact source plan or native executable changed")
    plan=json.loads(plan_bytes); rows=plan['fit']; excluded={r['id'] for r in plan['excluded']}
    if not rows or len({r['evidence']['id'] for r in rows})!=len(rows): raise ValueError("Duplicate or empty original fit rows")
    group_pins=[];source_pins=[]
    proc=subprocess.Popen([str(a.native_profile_executable.resolve())],stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=subprocess.PIPE)
    try:
        for row in rows:
            e=row['evidence'];path=(root/row['audioFile']).resolve(strict=True)
            if not path.is_relative_to(root/'fit') or e['id'] in excluded or e['permittedUse']!='fit' or e['kind']!='human':raise ValueError("Only exact original fit recordings")
            with wave.open(str(path),'rb') as f:
                if f.getnchannels()!=1 or f.getsampwidth()!=2 or f.getframerate()!=16000 or f.getcomptype()!='NONE':raise ValueError("Exact native source PCM contract")
                pcm=f.readframes(f.getnframes())
            if sha(pcm)!=e['pcmSha256'] or len(pcm)//2!=e['endSample']-e['startSample']:raise ValueError("Original PCM bytes or sample clock changed")
            source_pins.append([e['id'],e['sourceRoot'],e['pcmSha256']]);group_pins.append(e['sourceGroup'])
            proc.stdin.write(struct.pack('<I',len(pcm)//2));proc.stdin.write(pcm)
        proc.stdin.close();raw=proc.stdout.read();errors=proc.stderr.read();code=proc.wait()
    except Exception:
        proc.kill();proc.wait();raise
    if code:raise RuntimeError(errors.decode(errors='replace'))
    profile=json.loads(raw)
    if profile['observedUtterances']!=len(rows):raise ValueError("Incomplete fit source accounting")
    out={'schema':'asterion.control.original-source-relative-prosody/1','fitPlanSha256':a.plan_sha256,'nativeAcquisitionExecutableSha256':a.executable_sha256,
         'originalFitSourceInventorySha256':sha(json.dumps(source_pins,separators=(',',':'),ensure_ascii=False).encode()),'actualSourceGroupCount':len(set(group_pins)),
         'profile':profile,'heldEvaluationOpened':False,'heldCalibrationOpened':False,'individualSpeakerPitchRetained':False,'originalAudioReplayed':False,
         'utteranceRelativePeriodicContourOnly':True,'independentIntelligibilityQualified':False,'activationAuthorized':False}
    if a.output.exists():raise ValueError("Candidate output already exists")
    a.output.parent.mkdir(parents=True,exist_ok=True)
    with tempfile.NamedTemporaryFile(dir=a.output.parent,delete=False)as f:f.write(json.dumps(out,indent=2).encode());f.flush();os.fsync(f.fileno());tmp=f.name
    os.replace(tmp,a.output);print(json.dumps({'actualFitRows':len(rows),'acceptedVoicedUtterances':profile['acceptedVoicedUtterances'],'outputSha256':sha(a.output.read_bytes()),'activationAuthorized':False}))
if __name__=='__main__':main()
