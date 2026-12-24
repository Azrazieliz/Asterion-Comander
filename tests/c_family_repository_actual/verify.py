"""Actual ordinary connected C and C++ source-owned fixed-array aggregate.
Independent GCC/G++ compile original source units and original exact headers;
Control receives natural role only. The unsigned wrapping/finite local loop
mechanism is general, not a bespoke packet generator.
Usage: verify.py <kernel> <repo> <output> [--c-only] [--cpp-only]
"""
import hashlib,json,pathlib,subprocess,sys,shutil,itertools
kernel=pathlib.Path(sys.argv[1]).resolve();repo=pathlib.Path(sys.argv[2]).resolve();out=pathlib.Path(sys.argv[3]).resolve();out.mkdir(parents=True,exist_ok=True)
host_only='--host-baseline-only' in sys.argv;direct_only='--direct-after-discovery-only' in sys.argv
proc=None if host_only else subprocess.Popen([kernel,'--host-continuation'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True);grant={'steps':100000,'primitiveWork':10000000,'work':32,'memoryBytes':768<<20}
def invoke(q,ok=True):
 proc.stdin.write(json.dumps(q)+'\n');proc.stdin.flush();res=json.loads(proc.stdout.readline());assert res['ok']==ok,res;return res['result'] if ok else res.get('error')
def run(q,folder,label):
 for i in range(500):
  d=invoke(q)
  if d['complete']:break
  q['checkpoint']=d['checkpoint']
  if i%10==0:print(label,i,d.get('progress'),d.get('blocker'),flush=True)
 (folder/(label+'.json')).write_text(json.dumps(d,indent=2));assert d.get('complete'),d.get('state');return d,i+1
results=[]
for language in ('c','cpp'):
 if '--c-only' in sys.argv and language=='cpp' or '--cpp-only' in sys.argv and language=='c':continue
 cpp=language=='cpp';ext='.cpp' if cpp else '.c';header='model.hpp' if cpp else 'model.h';folder=out/language;folder.mkdir(parents=True,exist_ok=True)
 include='#include <cstdint>\n' if cpp else '#include <stdint.h>\n#include <stdbool.h>\n'
 uint='std::uint32_t' if cpp else 'uint32_t';borrow='const Packet& packet' if cpp else 'const Packet* packet';member='packet.' if cpp else 'packet->';compound='Summary{' if cpp else '(Summary){'
 if cpp:types=f'''struct Packet {{ {uint} values[8]; {uint} limit; bool active; }};
struct Summary {{ {uint} retained; {uint} checksum; bool qualified; }};
'''
 else:types=f'''typedef struct Packet {{ {uint} values[8]; {uint} limit; bool active; }} Packet;
typedef struct Summary {{ {uint} retained; {uint} checksum; bool qualified; }} Summary;
'''
 files={f'src/{header}':f'''#ifndef ASTERION_FIXTURE_PACKET_MODEL
#define ASTERION_FIXTURE_PACKET_MODEL
{include}{types}
{uint} packetWeight({uint} value, {uint} index);
bool packetAdmitted({uint} value, {uint} threshold);
Summary packetSummaryAggregation({borrow});
#endif
''',
 f'src/weight{ext}':f'''#include "{header}"
{uint} packetWeight({uint} value, {uint} index) {{ return value * (index + 1u); }}
''',
 f'src/policy{ext}':f'''#include "{header}"
bool packetAdmitted({uint} value, {uint} threshold) {{ return value <= threshold; }}
''',
 f'src/aggregate{ext}':f'''#include "{header}"
Summary packetSummaryAggregation({borrow}) {{
    {uint} sum = 0u;
    {uint} count = 0u;
    for ({uint} i = 0u; i < 8u; ++i) {{
        if (packetAdmitted({member}values[i], {member}limit)) {{
            sum += packetWeight({member}values[i], i);
            count += 1u;
        }}
    }}
    return {compound}count, sum, {member}active && count > 0u}};
}}
''',
 f'src/other{ext}':f'''#include "{header}"
bool hasPacketCapacity({uint} used, {uint} allowed) {{ return used < allowed; }}
'''}
 # Actual unrelated original repository Rust files contribute source identity
 # without being compiled or fabricated as C translation units.
 for path in ('native/control-intelligence/src/cognition/induction.rs','native/control-intelligence/src/cognition/engineering/repository.rs'):
  files[path]=(repo/path).read_text(encoding='utf-8')
 for path,text in files.items():
  if path.startswith('src/'):
   p=folder/path;p.parent.mkdir(parents=True,exist_ok=True);p.write_text(text)
 driver=folder/('actual_driver'+ext);driver.write_text(f'''#include "src/{header}"
#include <inttypes.h>
#include <stdio.h>
#if defined(__cplusplus)
static_assert(sizeof(int)==4 && sizeof({uint})==4,"required target ABI");
#else
_Static_assert(sizeof(int)==4 && sizeof({uint})==4,"required target ABI");
#endif
int main(void) {{ Packet packet; unsigned active; while (scanf("%" SCNu32 " %u",&packet.limit,&active)==2) {{
  packet.active=active!=0;
  for(int i=0;i<8;i++)if(scanf("%" SCNu32,&packet.values[i])!=1)return 2;
  Summary result=packetSummaryAggregation({'packet' if cpp else '&packet'});
  printf("{{\\\"retained\\\":%" PRIu32 ",\\\"checksum\\\":%" PRIu32 ",\\\"qualified\\\":%s}}\\n",result.retained,result.checksum,result.qualified?"true":"false");
 }} return 0; }}''')
 compiler=shutil.which('g++' if cpp else 'gcc');assert compiler
 exe=folder/'actual_original';subprocess.run([compiler,'-std=c++17' if cpp else '-std=c11','-O0','-Wall','-Wextra','-Werror',str(driver),*[str(folder/path) for path in files if path.endswith(ext) and path.startswith('src/')],'-o',str(exe)],check=True)
 def host(inputs):
  raw=''.join(' '.join(map(str,[x['packet']['limit'],int(x['packet']['active']),*x['packet']['values']]))+'\n' for x in inputs)
  return [json.loads(v) for v in subprocess.check_output([exe],input=raw,text=True).splitlines()]
 snapshot={'repositoryId':'fixture/typed-ordinary-packet-aggregate-'+language,'revision':'exact-original','files':[{'path':p,'source':v} for p,v in sorted(files.items())]}
 (folder/'source-manifest.json').write_text(json.dumps(snapshot,indent=2))
 if host_only:
  sample={'packet':{'values':[0,1,2,3,4,5,6,4294967295],'limit':4294967295,'active':True}}
  print(language,'actual original compiler baseline',host([sample]));continue
 q={'operation':'cognition.engineering.repository.probe_behavior','snapshot':snapshot,'probeObjective':'Investigate the packet summary aggregation behavior.','diagnoseOnly':True,'observeSourceBehavior':True,'targetedObjectiveProbes':True,'grant':grant}
 d,steps=run(q,folder,'native');assert d['state']=='source-probes-observed' and not d['ownerSuppliedEntryPoints'];selected=d['entryDiscovery']['selectedEntries'];assert len(selected)==1 and selected[0]['symbol']=='packetSummaryAggregation',selected
 report=d['sourceEntries'][0];inputs=[r['input'] for r in report['cases']];assert (direct_only or inputs) and all(len(r['packet']['values'])==8 for r in inputs)
 expected=host(inputs);assert len(expected)==len(inputs)
 for r,e in zip(report['cases'],expected):assert r['state']=='observed-completion' and r['output']==e,(r,e)
 entry={'language':language,'path':f'src/aggregate{ext}','symbol':'packetSummaryAggregation'};linked=invoke({'operation':'cognition.engineering.repository.import','snapshot':snapshot,'entry':entry,'grant':grant});assert len(linked['sourceClosure'])==4 and len(linked['resolvedSymbols'])==3 and linked['originalEntryBinding']['originalFiniteLoopProofs'][0]['originalUnitIncrement'],linked['sourceClosure']
 independent=[{'packet':{'values':v,'limit':l,'active':a}} for v,l,a in itertools.product(([0]*8,[1,2,3,4,5,6,7,8],[4294967295]*8,[4294967295,0,1,7,1048576,2147483648,3,5]),(0,4,4294967295),(False,True))]
 for i,(r,e)in enumerate(zip(independent,host(independent))):
  result,_=run({'operation':'cognition.engineering.repository.execute_workflow','snapshot':snapshot,'entry':entry,'input':r,'grant':grant},folder,f'actual-{i}');assert result['state']=='repository-computed' and result['result']==e,(r,e,result)
 # Fixed original array extent is an input contract, not an optional witness.
 bad={'packet':{'values':[1,2],'limit':3,'active':True}};r,_=run({'operation':'cognition.engineering.repository.execute_workflow','snapshot':snapshot,'entry':entry,'input':bad,'grant':grant},folder,'invalid-projection');assert r['state']=='repository-computation-unresolved' and r['blocker']['kind']=='original-input-projection'
 # Source-only behavioral repair of the originally visible shared admission
 # policy. Independent host replay is the whole interconnected report rather
 # than a single Boolean operator invocation.
 objective='When value is less than threshold, the packet admitted decision must return true. When value is equal to threshold, the packet admitted decision must return false. When value is greater than threshold, the packet admitted decision must return false.'
 repaired,rsteps=run({'operation':'cognition.engineering.repository.objective_repair','snapshot':snapshot,'probeObjective':objective,'grant':grant},folder,'native-policy-repair')
 assert repaired['state']=='objective-derived-isolated-repair-proposed' and not repaired['ownerSuppliedEntryPoints'],repaired.get('state')
 assert {x['symbol'] for x in repaired['entryDiscovery']['selectedEntries']}=={'packetAdmitted'},repaired['entryDiscovery']['selectedEntries']
 candidate=repaired['candidate'];changed={x['path']:x['replacementSource'] for x in candidate['sourceEdits']};assert set(changed)=={f'src/policy{ext}'} and changed[f'src/policy{ext}']==files[f'src/policy{ext}'].replace('value <= threshold','value < threshold'),changed
 assert candidate['sourceTokenWitnessSet']['entireOriginalCFamilyRepositoryClosureRelinked'] and candidate['actualCallerRelinkExactProgramDigest'] and repaired['detail']['explicitOrPreservationFailures']==0
 fixed=folder/'candidate';fixed.mkdir(exist_ok=True)
 for path,text in {**files,**changed}.items():
  if path.startswith('src/'):
   p=fixed/path;p.parent.mkdir(parents=True,exist_ok=True);p.write_text(text)
 fixed_driver=fixed/driver.name;fixed_driver.write_text(driver.read_text());fixed_exe=fixed/'actual_candidate';subprocess.run([compiler,'-std=c++17' if cpp else '-std=c11','-O0','-Wall','-Wextra','-Werror',str(fixed_driver),*[str(fixed/path) for path in files if path.endswith(ext) and path.startswith('src/')],'-o',str(fixed_exe)],check=True)
 raw=''.join(' '.join(map(str,[x['packet']['limit'],int(x['packet']['active']),*x['packet']['values']]))+'\n' for x in independent)
 fixed_results=[json.loads(v) for v in subprocess.check_output([fixed_exe],input=raw,text=True).splitlines()];assert fixed_results!=host(independent)
 for data,res in zip(independent,fixed_results):
  packet=data['packet'];qualified=[(i,x) for i,x in enumerate(packet['values']) if x<packet['limit']];assert res=={'retained':len(qualified),'checksum':sum((i+1)*x for i,x in qualified)%2**32,'qualified':packet['active'] and bool(qualified)},(data,res)
 results.append({'language':language,'originalSourceCount':len(files),'sourceClosure':linked['sourceClosure'],'nativeNoOwnerEntryDiscovery':True,'nativeNoOwnerEntryBehaviorObserved':bool(inputs),'nativeGeneratedActualCompiledHostInputs':len(inputs),'independentActualCompiledHostInputs':len(independent),'nativeDiscoveryTransitions':steps,'nativeOriginalFiniteLoopProofs':linked['originalEntryBinding']['originalFiniteLoopProofs'],'actualHostCompilerVersion':subprocess.check_output([compiler,'--version'],text=True).splitlines()[0],'actualHostCompilerExecuted':True,'nativeSourceScopeIncludesOriginalHeader':True,'actualFixedArrayProjectionVerified':True,'actualUnsignedWrapBoundaryCompared':True,'nativeAutonomousOriginalPolicySourceCorrection':True,'nativeRepairTransitions':rsteps,'actualCandidateCompiledConnectedWorkflows':len(fixed_results),'generalCOrCppQualified':False})
if proc is not None:proc.stdin.close();proc.wait()
if host_only:sys.exit(0)
assessment={'schema':'asterion.control.actual-c-family-typed-repository-source/1','languageAssessments':results,'originalSnapshotModified':False,'publicationAuthorized':False};(out/'assessment.json').write_text(json.dumps(assessment,indent=2));print(json.dumps(assessment,indent=2))
