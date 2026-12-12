#!/usr/bin/env python3
"""External before/after continuation experiment, with identical linked primitives.

The immutable Pro01 continuation source is compiled verbatim in a temporary
example beside the current adapter. Compiler, exact workload, input sequence,
independent numeric oracle, JSON transport and disk recovery policy are equal.
This compares continuation components, not two complete product revisions.
"""
from __future__ import annotations
import argparse, hashlib, json, os, platform, subprocess, tempfile, time
from pathlib import Path
from verify_continuation_workload import PROGRAM, memory
ROOT=Path(__file__).resolve().parents[2]
CRATE=ROOT/'native/control-intelligence'
BASE='074041ed67a37b863f933ee4f23de3627674423e'
RUST='''use serde_json::{json,Value};
use std::{io::{self,BufRead,Write},sync::atomic::AtomicBool,time::Instant};
mod foundation { pub use control_intelligence::foundation::WP09_REVISION; }
#[path = BASELINE_PATH] mod baseline;
fn main(){
 let args=std::env::args().skip(1).collect::<Vec<_>>();
 let legacy=args.iter().any(|a|a=="--legacy");
 if !args.iter().any(|a|a=="--host-continuation"){std::process::exit(2);}
 let mut out=io::BufWriter::new(io::stdout().lock());
 for line in io::stdin().lock().lines(){
  let line=match line{Ok(v)=>v,Err(_)=>break};let parse=Instant::now();
  let q:Value=serde_json::from_str(&line).expect("isolated harness input");
  let parse_ns=parse.elapsed().as_nanos();let clock=Instant::now();
  let result=if q["operation"].as_str().unwrap_or("").starts_with("cognition.program."){
   if legacy{baseline::execute_cancelable(&q,&AtomicBool::new(false))}
   else{control_intelligence::cognition::continuation::execute_cancelable(&q,&AtomicBool::new(false))}
  }else{control_intelligence::dispatch(q)};
  let run_ns=clock.elapsed().as_nanos();
  let value=match result{Ok(r)=>json!({"ok":true,"result":r,"parseNanos":parse_ns,"nativeNanos":run_ns}),Err(e)=>json!({"ok":false,"error":e})};
  if serde_json::to_writer(&mut out,&value).is_err()||out.write_all(b"\\n").and_then(|_|out.flush()).is_err(){break;}
 }
}
'''
def digest(data):return hashlib.sha256(data).hexdigest()
class Probe:
 def __init__(self,path,legacy):
  self.p=subprocess.Popen([str(path),'--host-continuation']+(['--legacy']if legacy else []),stdin=subprocess.PIPE,stdout=subprocess.PIPE)
  self.timing={'pythonEncodeSeconds':0.,'transportAndNativeSeconds':0.,'pythonDecodeSeconds':0.,'nativeRequestParseSeconds':0.,'nativeOperationSeconds':0.,'requestBytes':0,'responseBytes':0}
  self.peak_rss=0
 def reset_timing(self):
  before=self.timing.copy()
  self.timing={key:0 for key in self.timing}
  return before
 def __call__(self,q):
  t=time.monotonic();raw=json.dumps(q,ensure_ascii=False,separators=(',',':')).encode()+b'\n';self.timing['pythonEncodeSeconds']+=time.monotonic()-t
  t=time.monotonic();self.p.stdin.write(raw);self.p.stdin.flush();line=self.p.stdout.readline();self.timing['transportAndNativeSeconds']+=time.monotonic()-t
  if not line:raise RuntimeError(f'native harness stopped: {self.p.poll()}')
  t=time.monotonic();reply=json.loads(line);self.timing['pythonDecodeSeconds']+=time.monotonic()-t
  self.timing['requestBytes']+=len(raw);self.timing['responseBytes']+=len(line)
  if not reply['ok']:raise RuntimeError(reply)
  self.timing['nativeRequestParseSeconds']+=reply['parseNanos']/1e9;self.timing['nativeOperationSeconds']+=reply['nativeNanos']/1e9
  for phase,nanos in reply['result'].get('profiling',{}).get('phaseNanos',{}).items():
   key=f'nativeInternal.{phase}Seconds';self.timing[key]=self.timing.get(key,0.)+nanos/1e9
  self.peak_rss=max(self.peak_rss,memory(self.p.pid)['processPeakRssBytes']or 0)
  return reply['result']
 def close(self):self.p.stdin.close();self.p.wait(timeout=20)
def trial(binary,legacy,count,grant,tmp):
 values=[((i*7919)%10007)-5000 for i in range(count)];t=time.monotonic();expected=sum(v*3 for v in values if v%5==0);oracle=time.monotonic()-t
 probe=Probe(binary,legacy);record={'inputValues':count,'engine':'pro01'if legacy else 'pro02','expected':expected,'independentOracleSeconds':oracle}
 try:
  t=time.monotonic();direct=probe({'operation':'foundation.program.execute','program':PROGRAM,'input':values,'limits':{'work':1000000000,'memory_bytes':512<<20,'output_bytes':64<<20,'read_bytes':64<<20,'depth':1024,'branches':10000000}});record['strictDirectSeconds']=time.monotonic()-t
  assert direct['result']==expected
  phases={'strictDirect':probe.reset_timing()};peak_rss=probe.peak_rss
  t=time.monotonic();one=probe({'operation':'cognition.program.run','program':PROGRAM,'input':values,'grant':{'steps':10000000,'memoryBytes':256<<20,'primitiveWork':100000000,'profile':True}});record['singleGrantSeconds']=time.monotonic()-t
  assert one['state']=='completed'and one['result']==expected
  phases['singleGrant']=probe.reset_timing();peak_rss=max(peak_rss,probe.peak_rss)
  t=time.monotonic();r=probe({'operation':'cognition.program.run','program':PROGRAM,'input':values,'grant':{'steps':grant,'memoryBytes':256<<20,'primitiveWork':100000000,'profile':True}});grants=1;last=0;persist=0.;restart=0.;maximum=0;timings=[]
  while r['state']=='suspended':
   steps=r['receipt']['totalSteps'];assert steps>last,r['blocker'];last=steps
   clock=time.monotonic();data=json.dumps(r['checkpoint'],ensure_ascii=False,separators=(',',':')).encode()
   with(tmp/'checkpoint.json').open('wb')as checkpoint_file:
    checkpoint_file.write(data);checkpoint_file.flush();os.fsync(checkpoint_file.fileno())
   cp=json.loads((tmp/'checkpoint.json').read_bytes());persist+=time.monotonic()-clock;maximum=max(maximum,len(data))
   if grants==3:
    clock=time.monotonic();timings.append(probe.timing.copy());peak_rss=max(peak_rss,probe.peak_rss);probe.close();probe=Probe(binary,legacy);restart+=time.monotonic()-clock
   r=probe({'operation':'cognition.program.resume','checkpoint':cp,'grant':{'steps':grant,'memoryBytes':256<<20,'primitiveWork':100000000,'profile':True}});grants+=1
  record.update({'renewedGrantSeconds':time.monotonic()-t,'renewedGrants':grants,'snapshotWriteReadSeconds':persist,'processRestartSeconds':restart,'maximumCheckpointBytes':maximum,'result':r.get('result'),'committedSteps':r['receipt']['totalSteps'],'committedNativeWork':r['receipt']['totalNativeWork']})
  assert r['state']=='completed'and r['result']==expected
  assert r['receipt']['totalSteps']==one['receipt']['totalSteps']and r['receipt']['totalNativeWork']==one['receipt']['totalNativeWork']
  assert not r['checkpoint']['state']['collections']
  timings.append(probe.timing.copy());keys=set().union(*(t.keys()for t in timings));phases['renewedGrant']={key:sum(t.get(key,0)for t in timings)for key in sorted(keys)};record['phaseTimings']=phases
  record.update({'actualProcessRestart':grants>3,'actualCheckpointDiskRoundtrip':True,'checkpointFsyncEachGrant':True,'exactResultAndCommittedWorkAcrossGrantSizes':True,'temporaryCollectionsReleased':True,
   'observedProcessPeakRssBytes':max(peak_rss,probe.peak_rss),'strictDirectNativeWork':direct['receipt']['work'],'stepsPerGrant':grant,
   'currentInternalPhasesMeasured':bool(r.get('profiling'))})
  return record
 finally:probe.close()
def main():
 ap=argparse.ArgumentParser();ap.add_argument('--output',type=Path,required=True);ap.add_argument('--counts',nargs='+',type=int,default=[1024,4096,8192]);ap.add_argument('--grant',type=int,default=2048)
 ap.add_argument('--skip-build',action='store_true');args=ap.parse_args()
 baseline=subprocess.check_output(['git','show',f'{BASE}:native/control-intelligence/src/cognition/continuation.rs'],cwd=ROOT)
 report={'schema':'asterion.control.independent-runtime-comparison/1','baselineCommit':BASE,'baselineComponentSha256':digest(baseline),'host':platform.platform(),'profile':'dev/debug0','compiler':subprocess.check_output(['rustc','--version'],text=True).strip(),'workload':PROGRAM,'inputRule':'values[i] = ((i * 7919) % 10007) - 5000','results':[],
 'attribution':'External implementation, workload, correctness oracle and harness. No acquired competence or autonomous improvement is claimed.',
 'comparisonBoundary':'Exact old continuation component and current adapter share the same current strict WP09 primitives. This is not a rebuilt prior whole product.',
 'timingScope':'One descriptive trial per engine and size; no statistical significance claim. Wall times include process JSON transport, fsync per snapshot and restoration. Current-engine profiling separately measures step execution, state encoding/decoding, sealing, checkpoint/source verification and restored-state validation. The verbatim old component has only whole-operation timing. Profiling is outside computational seals and identical flags are supplied to both engines.',
 'authorityScope':'Explicit trusted test-process launch; both engines verify checkpoint integrity and source identity. The independent host authentication/deletion suites qualify authority separately. This timer does not include encrypted application task-store I/O.',
 'memoryScope':'Actual Linux process RSS high-water observations across native responses and the restart, including linked runtime and allocator retention.',
 'androidExecuted':False,'completed':False}
 def save():args.output.parent.mkdir(parents=True,exist_ok=True);args.output.write_text(json.dumps(report,indent=2,ensure_ascii=False)+'\n')
 example=CRATE/'examples/pro02_runtime_compare.rs';binary=CRATE/'target/debug/examples/pro02_runtime_compare'
 with tempfile.TemporaryDirectory(prefix='asterion-runtime-compare-')as tmp:
  tmp=Path(tmp);old=tmp/'baseline.rs';old.write_bytes(baseline)
  if example.exists():raise RuntimeError('comparison example path is already owned')
  example.write_text(RUST.replace('BASELINE_PATH',json.dumps(str(old))))
  try:
   if not args.skip_build:subprocess.run(['cargo','build','--locked','-j','1','--manifest-path',str(CRATE/'Cargo.toml'),'--example','pro02_runtime_compare'],cwd=ROOT,check=True)
   report['executableSha256']=digest(binary.read_bytes());report['baseCommit']=subprocess.check_output(['git','rev-parse','HEAD'],cwd=ROOT,text=True).strip()
   report['runtimeSourceSha256']=digest((ROOT/'shared/asterion-files/native/src/native_program_continuation.rs').read_bytes());report['harnessSha256']=digest(Path(__file__).read_bytes())
   for count in args.counts:
    for legacy in (True,False):
     row=trial(binary,legacy,count,args.grant,tmp);report['results'].append(row);save();print(json.dumps(row),flush=True)
   for count in args.counts:
    rows=[r for r in report['results']if r['inputValues']==count];assert len(rows)==2
    assert rows[0]['committedSteps']==rows[1]['committedSteps']and rows[0]['committedNativeWork']==rows[1]['committedNativeWork']
   report['completed']=True;save()
  except Exception as error:report['error']=str(error);save();raise
  finally:example.unlink(missing_ok=True)
if __name__=='__main__':main()
