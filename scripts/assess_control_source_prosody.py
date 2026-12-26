#!/usr/bin/env python3
"""Frozen relative-prosody comparison on separately admitted original PCM."""
import argparse, hashlib, json, pathlib, struct, subprocess, wave, os, tempfile

def sha(b):return hashlib.sha256(b).hexdigest()

def main():
    p=argparse.ArgumentParser(description=__doc__)
    for name in ('cohort','profile','calibration-manifest','permissions','native-assessor','output'):
        p.add_argument('--'+name,required=True,type=pathlib.Path)
    for name in ('profile-sha256','calibration-manifest-sha256','assessor-sha256'):
        p.add_argument('--'+name,required=True)
    a=p.parse_args();root=a.cohort.resolve(strict=True)
    profile_bytes=a.profile.read_bytes();m_bytes=a.calibration_manifest.read_bytes()
    if sha(profile_bytes)!=a.profile_sha256 or sha(m_bytes)!=a.calibration_manifest_sha256 or sha(a.native_assessor.read_bytes())!=a.assessor_sha256:raise ValueError("Frozen source, candidate or native evaluator changed")
    candidate=json.loads(profile_bytes); manifest=json.loads(m_bytes); plan_bytes=(root/'native-fit-plan.json').read_bytes();plan=json.loads(plan_bytes)
    perm_bytes=a.permissions.read_bytes(); permissions=json.loads(perm_bytes)
    if sha(perm_bytes)!=manifest['permissionManifestSha256'] or permissions.get('schema')!='asterion.control.acoustic-permissions/1':raise ValueError('Exact original calibration permissions changed')
    admitted={(x['permissionId'],x['sourceRoot'],x['sourceSha256']) for x in permissions['authorizedSources'] if x['permittedUse']=='calibration'}
    if candidate['fitPlanSha256']!=sha(plan_bytes) or manifest['fitPlanSha256']!=sha(plan_bytes) or manifest['purpose']!='calibration' or candidate['heldCalibrationOpened'] or candidate['heldEvaluationOpened'] or candidate['activationAuthorized']:raise ValueError("Exact separate original calibration required")
    old_fit={r['evidence']['sourceGroup'] for r in plan['fit']};excluded={r['id']:r for r in plan['excluded'] if r['partition']=='calibration'};rows=manifest['rows']
    if len(rows)!=len(excluded) or {r['evidence']['id'] for r in rows}!=set(excluded):raise ValueError("Incomplete original calibration")
    proc=subprocess.Popen([str(a.native_assessor.resolve())],stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=subprocess.PIPE)
    try:
        for b in candidate['profile']['bins']:
            proc.stdin.write(struct.pack('<dd',b['logRelativePitch'],b['logRelativeGain']))
        for row in rows:
            e=row['evidence'];original=excluded[e['id']];path=(root/row['audioFile']).resolve(strict=True)
            if (e['permissionId'],e['sourceRoot'],e['sourceSha256']) not in admitted or not path.is_relative_to(root/'calibration') or e['kind']!='human' or e['permittedUse']!='calibration' or e['sourceGroup'] in old_fit or e['pcmSha256']!=original['pcmSha256'] or e['sourceSha256']!=original['sourceSha256']:raise ValueError("Original calibration identity/partition changed")
            with wave.open(str(path),'rb') as f:
                if f.getnchannels()!=1 or f.getsampwidth()!=2 or f.getframerate()!=16000 or f.getcomptype()!='NONE':raise ValueError("Exact original PCM format")
                pcm=f.readframes(f.getnframes())
            if sha(pcm)!=e['pcmSha256'] or len(pcm)//2!=e['endSample']-e['startSample']:raise ValueError("Exact original PCM changed")
            proc.stdin.write(struct.pack('<I',len(pcm)//2));proc.stdin.write(pcm)
        proc.stdin.close();data=proc.stdout.read();errors=proc.stderr.read();code=proc.wait()
    except Exception:
        proc.kill();proc.wait();raise
    if code:raise RuntimeError(errors.decode(errors='replace'))
    outcome=json.loads(data)
    if outcome['observedCalibrationUtterances']!=len(rows):raise ValueError("Incomplete actual measured original calibration")
    result={'schema':'asterion.control.source-relative-prosody-independent-calibration/1','candidateProfileSha256':a.profile_sha256,'originalCalibrationManifestSha256':a.calibration_manifest_sha256,'nativeAssessorSha256':a.assessor_sha256,
            'exactFitGroupDisjoint':True,'actualComparison':outcome,'learnedContourNoninferiorBoth':outcome['learnedLogPitchMeanAbsoluteError']<=outcome['manualLogPitchMeanAbsoluteError'] and outcome['learnedLogGainMeanAbsoluteError']<=outcome['manualLogGainMeanAbsoluteError'],
            'heldEvaluationOpened':False,'speechIntelligibilityEstablished':False,'activationAuthorized':False}
    if a.output.exists():raise ValueError("Independent calibration output already exists")
    a.output.parent.mkdir(parents=True,exist_ok=True)
    with tempfile.NamedTemporaryFile(dir=a.output.parent,delete=False)as f:f.write(json.dumps(result,indent=2).encode());f.flush();os.fsync(f.fileno());tmp=f.name
    os.replace(tmp,a.output);print(json.dumps(result))
if __name__=='__main__':main()
