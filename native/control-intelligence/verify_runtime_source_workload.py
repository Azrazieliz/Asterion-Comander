#!/usr/bin/env python3
"""Frozen real source-constructor comparison against an independent CPython result."""
from __future__ import annotations
import argparse,hashlib,json,os,platform,subprocess,tempfile,time
from pathlib import Path
from verify_engineering_roundtrip import canonical,isolated,invoke
from verify_continuation_workload import memory
ROOT=Path(__file__).resolve().parents[2]
FIXTURE=ROOT/'native/control-intelligence/evidence/runtime/request_program-pre-liveness.json'
def sha(data):return hashlib.sha256(data).hexdigest()
class Kernel:
 def __init__(self,path):
  self.p=subprocess.Popen([str(path),'--host-continuation'],stdin=subprocess.PIPE,stdout=subprocess.PIPE)
  self.timing={'pythonEncodeSeconds':0.,'responseWaitSeconds':0.,'pythonDecodeSeconds':0.,'requestBytes':0,'responseBytes':0};self.phases={};self.peak=0
 def __call__(self,q):
  t=time.monotonic();raw=canonical(q).encode()+b'\n';self.timing['pythonEncodeSeconds']+=time.monotonic()-t
  t=time.monotonic();self.p.stdin.write(raw);self.p.stdin.flush();line=self.p.stdout.readline();self.timing['responseWaitSeconds']+=time.monotonic()-t
  if not line:raise RuntimeError(f'kernel stopped: {self.p.poll()}')
  t=time.monotonic();reply=json.loads(line);self.timing['pythonDecodeSeconds']+=time.monotonic()-t
  self.timing['requestBytes']+=len(raw);self.timing['responseBytes']+=len(line)
  if not reply.get('ok'):raise RuntimeError(reply)
  r=reply['result']
  for k,v in r.get('profiling',{}).get('phaseNanos',{}).items():self.phases[k]=self.phases.get(k,0.)+v/1e9
  self.peak=max(self.peak,memory(self.p.pid)['processPeakRssBytes']or 0)
  return r
 def close(self):self.p.stdin.close();self.p.wait(timeout=20)
def trial(binary,fixture,expected,tmp):
 grant={'steps':2048,'memoryBytes':512<<20,'primitiveWork':100000000,'profile':True}
 k=Kernel(binary);parts=[];phases=[];peak=0;disk=0.;restart=0.;maximum=0;grants=1;prior=0
 start=time.monotonic()
 try:
  r=k({'operation':'cognition.program.run','program':fixture['program'],'input':fixture['input'],'grant':grant})
  while r['state']=='suspended':
   steps=r['receipt']['totalSteps'];assert steps>prior,r['blocker'];prior=steps
   assert r['blocker']['kind']=='renewable-step-grant',r['blocker']
   t=time.monotonic();data=canonical(r['checkpoint']).encode();maximum=max(maximum,len(data))
   with(tmp/'checkpoint.json').open('wb')as f:f.write(data);f.flush();os.fsync(f.fileno())
   cp=json.loads((tmp/'checkpoint.json').read_bytes());disk+=time.monotonic()-t
   if grants==3:
    t=time.monotonic();parts.append(k.timing);phases.append(k.phases);peak=max(peak,k.peak);k.close();k=Kernel(binary);restart+=time.monotonic()-t
   r=k({'operation':'cognition.program.resume','checkpoint':cp,'grant':grant});grants+=1
  elapsed=time.monotonic()-start;t=time.monotonic()
  assert r['state']=='completed',r
  actual=canonical(r['result']);assert actual==expected,'independent CPython source result differs'
  assert not r['checkpoint']['state']['collections'],'completed collection handles retained'
  verification=time.monotonic()-t;parts.append(k.timing);phases.append(k.phases)
  return {'kernelSha256':sha(binary.read_bytes()),'elapsedSeconds':elapsed,'grants':grants,'stepsPerGrant':grant['steps'],'committedSteps':r['receipt']['totalSteps'],
   'committedNativeWork':r['receipt']['totalNativeWork'],'resultSha256':sha(actual.encode()),'resultBytes':len(actual.encode()),'exactIndependentCPythonResult':True,
   'independentResultVerificationSeconds':verification,'checkpointFsyncWriteReadSeconds':disk,'processRestartSeconds':restart,'actualProcessRestartAfterGrants':3,
   'maximumCheckpointBytes':maximum,'observedProcessPeakRssBytes':max(peak,k.peak),'temporaryCollectionsReleased':True,
   'transport':{key:sum(p.get(key,0)for p in parts)for key in set().union(*(p.keys()for p in parts))},
   'currentInternalPhaseSeconds':{key:sum(p.get(key,0.)for p in phases)for key in set().union(*(p.keys()for p in phases))}}
 finally:k.close()
def main():
 ap=argparse.ArgumentParser();ap.add_argument('--before',type=Path,required=True);ap.add_argument('--after',type=Path,required=True);ap.add_argument('--output',type=Path,required=True);a=ap.parse_args()
 fixture=json.loads(FIXTURE.read_text());raw=(ROOT/fixture['originalSource']).read_bytes();assert sha(raw)==fixture['originalSourceSha256']
 t=time.monotonic();expected=canonical(invoke(isolated(raw.decode())[fixture['entry']],fixture['input']));oracle=time.monotonic()-t
 report={'schema':'asterion.control.independent-source-runtime-comparison/1','host':platform.platform(),'baseCommit':subprocess.check_output(['git','rev-parse','HEAD'],cwd=ROOT,text=True).strip(),
  'fixtureSha256':sha(FIXTURE.read_bytes()),'programSha256':sha(canonical(fixture['program']).encode()),'programBytes':len(canonical(fixture['program']).encode()),'functionCount':len(fixture['program']['functions']),
  'originalSource':fixture['originalSource'],'originalSourceSha256':sha(raw),'originalEntry':fixture['entry'],'input':fixture['input'],'independentCPythonOracleSeconds':oracle,
  'expectedResultSha256':sha(expected.encode()),'harnessSha256':sha(Path(__file__).read_bytes()),'results':[],'completed':False,'androidExecuted':False,
  'comparisonBoundary':'Same frozen 19-function native import and inputs in two whole Control binaries. The before binary predates compact snapshots/cached lexical admission; no compiler liveness improvement is included in this frozen program.',
  'attribution':'Inherited original source algorithm, external input/harness/CPython oracle; native execution is not native algorithmic invention.',
  'timingScope':'One descriptive trial per binary. Current profiling separates execution and checkpoint stages; the before binary has whole-operation timing only. Both use fsync per snapshot and actual process restart. Encrypted application task-store I/O is outside this isolated timer.'}
 def save():a.output.parent.mkdir(parents=True,exist_ok=True);a.output.write_text(json.dumps(report,indent=2,ensure_ascii=False)+'\n')
 try:
  with tempfile.TemporaryDirectory(prefix='asterion-source-runtime-')as tmp:
   for label,path in [('before',a.before),('after',a.after)]:
    row=trial(path.resolve(),fixture,expected,Path(tmp));row['engine']=label;report['results'].append(row);save();print(json.dumps(row),flush=True)
  b,c=report['results'];assert b['committedSteps']==c['committedSteps']and b['committedNativeWork']==c['committedNativeWork']
  report['completed']=True;save()
 except Exception as e:report['error']=str(e);save();raise
if __name__=='__main__':main()
