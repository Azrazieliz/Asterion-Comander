"""Reproduce B21 representative typed qualification without changing the original
project or supplying a target function. The original host driver, inputs,
independent compiler, native source and asserted comparisons are unchanged.
Only select existing representative coverage and surface nonrenewable blockers.
Usage: python run.py <kernel> <repo> <output> <suite>
"""
import pathlib,sys,subprocess,tempfile,hashlib
kernel,repo,out=map(lambda p:pathlib.Path(p).resolve(),sys.argv[1:4]);name=sys.argv[4]
assert name in ('typescript_repository_local_state_actual','typescript_repository_loop_control_actual')
p=repo/'tests'/name/'verify.py';s=p.read_text()
old="'sourceDerivedStructuralProbes':True";assert s.count(old)==1
s=s.replace(old,"'sourceDerivedStructuralProbes':True,'targetedObjectiveProbes':True")
n="  d=invoke(q)\n  if d['complete']:return d";assert s.count(n)==1
s=s.replace(n,"""  d=invoke(q)
  if i%10==0 or d.get('blocker'):print('native-step',q.get('operation'),i,d.get('progress'),d.get('blocker'),flush=True)
  if d['complete']:return d
  block=d.get('blocker') or {}
  if block.get('kind')=='memory':raise RuntimeError('No automatic reissue with a fixed memory grant: '+json.dumps(block))""")
print('original-harness-sha256',hashlib.sha256(p.read_bytes()).hexdigest(),'representative-harness-sha256',hashlib.sha256(s.encode()).hexdigest(),flush=True)
if '--emit-only' in sys.argv:sys.exit(0)
with tempfile.TemporaryDirectory() as tmp:
 transformed=pathlib.Path(tmp)/(name+'.py');transformed.write_text(s)
 subprocess.run([sys.executable,'-u',str(transformed),str(kernel),str(repo),str(out)],check=True,timeout=120)
