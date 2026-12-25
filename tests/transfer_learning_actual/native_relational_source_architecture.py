"""Independently authored scheduling predicates: relational source equivalence.
KERNEL RUSTC DEPS OUT [--focused-domain]. In focused mode the actual kernel
imports all original programs, then only the new checked partition module is
compiled standalone: this mode does not establish a native construction. Full
mode invokes the actual kernel route and compiles the entire candidate crate.
"""
import bisect,itertools,json,os,pathlib,subprocess,sys
K,RC,DEPS,OUT=(pathlib.Path(x).resolve() for x in sys.argv[1:5]);focused='--focused-domain' in sys.argv[5:];OUT.mkdir(parents=True,exist_ok=True)
ROOT=pathlib.Path(__file__).resolve().parents[2];module=ROOT/'native/control-intelligence/src/cognition/engineering/source_symbolic_partition.rs'
files={'src/lib.rs':'pub mod windows;\npub mod planner;\npub mod unrelated;\n',
 'src/windows.rs':'''pub fn compatible(first:i64,mid:i64,last:i64,origin:&str,destination:&str)->bool {
 let ordered = first <= mid && mid <= last;
 let includes_useful_time = first < 0 || last > 0;
 let at_boundary = first == mid || mid == last;
 let same_station = origin == destination;
 let local_slot = same_station && origin != "offline" && at_boundary;
 let transfer_slot = !same_station && !at_boundary;
 ordered && includes_useful_time && (local_slot || transfer_slot)
}
''','src/planner.rs':'''pub fn schedulable(opening:i64,point:i64,closing:i64,from:&str,to:&str)->bool {
 let in_reverse_order = point < opening || closing < point;
 let no_time = opening >= 0 && closing <= 0;
 let inside = opening < point && point < closing;
 let admitted = if from == to {to != "offline" && !inside} else {inside};
 !in_reverse_order && !no_time && admitted
}
''','src/unrelated.rs':'''pub fn strictly_inside(a:i64,b:i64,c:i64,left:&str,right:&str)->bool {
 let chronological = a <= b && b <= c;
 let attached = left == right && left != "offline";
 let edge = a == b || b == c;
 let spanning = a < 0 || c > 0;
 chronological && spanning && ((attached && edge) || (left != right && !edge)) && a != c
}
'''}
snapshot={'repositoryId':'fixture/interchange-time-coordination','revision':'authored-original','files':[{'path':p,'source':s}for p,s in files.items()]};grant={'memoryBytes':768<<20,'steps':750000,'primitiveWork':75000000,'maxOriginalRoots':32,'maxSymbolicCells':2048}
entries=[('windows','compatible',['first','mid','last','origin','destination']),('planner','schedulable',['opening','point','closing','from','to']),('unrelated','strictly_inside',['a','b','c','left','right'])];types=['i64','i64','i64','&str','&str']
def invoke(q):
 p=subprocess.run([K,'--host-continuation'],input=json.dumps(q)+'\n',text=True,capture_output=True,check=True);raw=json.loads(p.stdout);assert raw['ok'],raw.get('error');return raw['result']
def save(name,v):(OUT/name).write_text(json.dumps(v))
def compile_sources(fs,which):
 root=OUT/which
 for path,s in fs.items():
  dst=root/path;dst.parent.mkdir(parents=True,exist_ok=True);dst.write_text(s)
 lib=root/'libslots.rlib';subprocess.run([RC,'--edition=2021','--crate-name','slots','--crate-type=rlib',root/'src/lib.rs','-o',lib],check=True)
 host=root/'host.rs';host.write_text('use std::io::{self,BufRead}; fn main(){for line in io::stdin().lock().lines(){let l=line.unwrap();let t:Vec<_>=l.split(\'\\t\').collect();let (x,y,z)=(t[0].parse().unwrap(),t[1].parse().unwrap(),t[2].parse().unwrap()); println!("{}{}{}",slots::windows::compatible(x,y,z,t[3],t[4]) as u8,slots::planner::schedulable(x,y,z,t[3],t[4]) as u8,slots::unrelated::strictly_inside(x,y,z,t[3],t[4]) as u8);}}');subprocess.run([RC,'--edition=2021',host,'--extern','slots='+str(lib),'-o',root/'host'],check=True);return root/'host'
def outputs(binary,cases):return subprocess.check_output([binary],input=''.join('\t'.join(map(str,row))+'\n'for row in cases),text=True).splitlines()
q={'operation':'cognition.engineering.self.source_abstraction.symbolic_roots','snapshot':snapshot,'grant':grant};save('request.json',q)
if focused:
 programs=[]
 for mod,sym,names in entries:
  result=invoke({'operation':'cognition.engineering.repository.import','snapshot':snapshot,'entry':{'language':'rust','path':'src/'+mod+'.rs','symbol':sym},'grant':grant});assert result['state']=='linked',result.get('blocker',result['state']);programs.append({'program':result['program'],'names':names,'types':types})
 save('actual-originals.json',programs)
 # Parent shims for module access only. The actual original importer above,
 # exact partition implementation below, and independent source rustc are real.
 driver='''mod engine{
 use serde_json::{Value,json}; use std::sync::atomic::AtomicBool;
 fn digest(_: &str,v:&Value)->Result<String,String>{Ok(v.to_string())}
 fn nonempty(v:&Value,k:&str)->Result<String,String>{v[k].as_str().map(str::to_owned).ok_or("missing".into())}
 fn resident_bytes(v:&Value)->Result<u64,String>{Ok((v.to_string().len()*4)as u64)}
 mod analysis{pub fn pure_closed(_: &serde_json::Value)->Result<(),String>{Ok(())}}
 #[path=MODULE] mod symbolic;
 pub fn domain(v:&Value)->Value{let cancel=AtomicBool::new(false);let mut es=vec![];for r in v.as_array().unwrap(){let ns:Vec<_>=r["names"].as_array().unwrap().iter().map(|n|n.as_str().unwrap().to_string()).collect();es.push(symbolic::admit(&r["program"],&ns,r["types"].as_array().unwrap(),&cancel).unwrap());}let d=symbolic::domain(&es,2048,768<<20,&cancel).unwrap();let cap=d["completeSymbolicCellCount"].as_u64().unwrap()as usize;assert!(symbolic::domain(&es,cap-1,768<<20,&cancel).unwrap_err().starts_with("E_RESOURCE"));assert_eq!(symbolic::domain(&es,cap,768<<20,&cancel).unwrap()["completeSymbolicCellCount"],json!(cap));d}}
 fn main(){let v=serde_json::from_str(&std::fs::read_to_string(std::env::args().nth(1).unwrap()).unwrap()).unwrap();println!("{}",engine::domain(&v));}'''.replace('MODULE',json.dumps(str(module)))
 path=OUT/'driver.rs';path.write_text(driver);deps=list(DEPS.glob('serde_json/*/out/libserde_json-*.rlib'));assert deps;dirs=sorted(set(str(p.parent) for p in DEPS.glob('*/*/out/*.rlib')));args=[RC,'--edition=2021',path,'--extern','serde_json='+str(deps[0]),'-o',OUT/'domain'];args.extend(t for s in dirs for t in ('-L','dependency='+s));subprocess.run(args,check=True);domain=json.loads(subprocess.check_output([OUT/'domain',OUT/'actual-originals.json'],text=True))
else:
 r=invoke(q);save('result.json',r);assert r['state']=='native-discovered-symbolically-equivalent-independent-roots-shared-module-source-proposed',r.get('actualUnqualifiedRootBlockers');domain=r['actualCompleteSymbolicOriginalSourceDomain'];c=r['candidate'];revised=dict(files);revised.update({e['path']:e['replacementSource'] for e in c['sourceEdits']});u=c['newSourceUnit'];assert u['path'] not in files;revised[u['path']]=u['source']
save('domain.json',domain);assert domain['relationalRefinementApplied'] and domain['completeDeclaredTypedScalarDomainCovered'] and not domain['sampleBasedEquivalenceClaim']
axes=domain['actualDisjointExhaustiveAxisPartitions'];witnesses=domain['actualPositionalCellWitnesses'];assert axes[:3]==[axes[0]]*3 and axes[3:]==[axes[3]]*2;cs=domain['actualRelatedSourceFormalComponents'];assert cs[:3]==[cs[0]]*3 and cs[3:]==[cs[3]]*2 and cs[0]!=cs[3]
def cellkey(values):
 groups={};base=[]
 for i,(v,axis) in enumerate(zip(values,axes,strict=True)):
  matches=[]
  for j,e in enumerate(axis):
   cl=e['class'];k=cl['kind'];accept=(k.endswith('singleton') and v==cl.get('value')) or (k=='integer-closed-interval' and cl['minimum']<=v<=cl['maximum']) or (k=='all-other-strings' and v not in cl['excludedExactValues'])
   if accept:matches.append((j,k))
  assert len(matches)==1;j,k=matches[0];base.append(j)
  if k in ('integer-closed-interval','all-other-strings'):groups.setdefault((cs[i],j),[]).append(i)
 ranks=[]
 for _,indices in sorted(groups.items()):
  if len(indices)<2:continue
  vals=[values[i] for i in indices];table=sorted(set(vals)) if isinstance(vals[0],int) else list(dict.fromkeys(vals));ranks.append((tuple(indices),tuple(table.index(v) for v in vals)))
 return tuple(base),tuple(ranks)
actual_w=[row['representatives'] for row in witnesses];keys=[cellkey(x) for x in actual_w];assert len(set(keys))==len(keys)==domain['completeSymbolicCellCount']
# Independent lattice includes three values per open half-axis and extrema too;
# independently recompute the relation class for every concrete profile.
nums=[-(1<<63),-(1<<63)+1,-3,-2,-1,0,1,2,3,(1<<63)-2,(1<<63)-1];labels=['offline','x','y','','__asterion_relational_witness_0'];cases=[(*ns,*ss)for ns in itertools.product(nums,repeat=3) for ss in itertools.product(labels,repeat=2)]
orig=compile_sources(files,'original');wout=outputs(orig,actual_w);actual=outputs(orig,cases);lookup=dict(zip(keys,wout,strict=True));observed=set()
for v,line in zip(cases,actual,strict=True):
 key=cellkey(v);assert line==lookup[key] and line[0]==line[1];observed.add(key)
assert observed==set(keys) and any(x[0]!=x[2] for x in actual)
if not focused:
 new=compile_sources(revised,'candidate');assert outputs(new,cases)==actual and outputs(new,actual_w)==wout
report={'actualWholeKernelArchitectureConstruction':not focused,'actualOriginalRustcProfiles':len(cases),'actualIndependentlyCheckedExhaustiveRelationalClasses':len(keys),'actualRefactoredRustcSourceProfiles':0 if focused else len(cases),'threeSeparatelyEnteredRustSources':True,'nonEquivalentControlDistinguished':True,'sampleBasedSourceEquivalenceClaim':False,'productionActivationAuthorized':False};save('assessment.json',report);print(json.dumps(report),flush=True)
