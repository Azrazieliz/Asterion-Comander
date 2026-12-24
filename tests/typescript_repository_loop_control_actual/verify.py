"""Original source TypeScript nested search workflow with lexical exits.
Independent Node source parse/execute of exact original multi-module code.
The fixtures include unexecuted overflow after an early return or stopped
iteration to establish that native loop-state lowering does not evaluate
later original body statements.
"""
import json,pathlib,subprocess,sys,shutil,hashlib
k=pathlib.Path(sys.argv[1]).resolve();repo=pathlib.Path(sys.argv[2]).resolve();out=pathlib.Path(sys.argv[3]).resolve();out.mkdir(parents=True,exist_ok=True);node=shutil.which('node');assert node
host_only='--host-baseline-only' in sys.argv
files={
'src/model.ts':'''export interface ReviewRow { id: string; units: number; factor: number; enabled: boolean; stopBatch: boolean; match: boolean; }
export interface ReviewBatch { records: ReviewRow[]; active: boolean; stopAll: boolean; }
export interface ReviewResult { found: boolean; id: string; checked: number; total: number; batches: number; }
''',
'src/rules.ts':'''import type { ReviewRow } from './model.ts';
export function valueOf(row: ReviewRow): number { return row.units * row.factor; }
export function accepted(row: ReviewRow, limit: number): boolean { return row.match && row.units > limit; }
''',
'src/search.ts':'''import type { ReviewBatch, ReviewResult } from './model.ts';
import { valueOf, accepted } from './rules.ts';
export function reviewSearchResult(batches: ReviewBatch[], limit: number): ReviewResult {
 let checked = 0;
 let total = 0;
 let visited = 0;
 for (const batch of batches) {
   if (batch.stopAll) { break; }
   if (!batch.active) { continue; }
   visited++;
   for (const row of batch.records) {
     if (!row.enabled) { continue; }
     checked++;
     if (row.stopBatch) { break; }
     if (accepted(row,limit)) { return {found:true,id:row.id,checked,total,batches:visited}; }
     total += valueOf(row);
   }
 }
 return {found:false,id:"",checked,total,batches:visited};
}
''',
'src/other.ts':'''export function distinctStatus(ready: boolean): boolean { return !ready; }
'''}
for path,src in files.items():
 p=out/path;p.parent.mkdir(parents=True,exist_ok=True);p.write_text(src)
compiler=out/'transform.mjs';compiler.write_text('''import fs from 'node:fs'; import path from 'node:path'; import {stripTypeScriptTypes} from 'node:module';fs.mkdirSync('compiled',{recursive:true});for(const name of fs.readdirSync('src'))fs.writeFileSync(path.join('compiled',name),stripTypeScriptTypes(fs.readFileSync(path.join('src',name),'utf8'),{mode:'strip'}));''');subprocess.run([node,str(compiler)],cwd=out,check=True,capture_output=True,text=True)
driver=out/'driver.mjs';driver.write_text('''import fs from 'node:fs';import {reviewSearchResult} from './compiled/search.ts';const rows=JSON.parse(fs.readFileSync(0,'utf-8'));console.log(JSON.stringify(rows.map(x=>reviewSearchResult(x.batches,x.limit))));''')
def actual(inputs):return json.loads(subprocess.check_output([node,str(driver)],input=json.dumps(inputs,ensure_ascii=False),text=True))
def row(id,units=2,factor=3,enabled=True,stopBatch=False,match=False):return dict(id=id,units=units,factor=factor,enabled=enabled,stopBatch=stopBatch,match=match)
def batch(rows,active=True,stopAll=False):return dict(records=rows,active=active,stopAll=stopAll)
danger=row('unreached-overflow',1e308,1e308)
cases=[
 {'batches':[],'limit':0},
 {'batches':[batch([row('a'),row('disabled',enabled=False),row('b',match=True),danger]),batch([danger])],'limit':1},
 {'batches':[batch([row('a'),row('stop',stopBatch=True),danger]),batch([row('outer')])],'limit':0},
 {'batches':[batch([danger],active=False),batch([row('first'),row('next',match=True)]),batch([danger],stopAll=True)],'limit':5},
 {'batches':[batch([row('first')]),batch([danger],stopAll=True),batch([danger])],'limit':0},
 {'batches':[batch([row('stop and match',units=100,stopBatch=True,match=True),danger]),batch([row('actual',match=True)])],'limit':0},
 {'batches':[batch([row('a'),row('b',match=True),row('c')]),batch([row('tail')])],'limit':2},
 {'batches':[batch([row(f'row-{i}',units=i%7,factor=i%3) for i in range(100)]) for _ in range(12)],'limit':1},
 {'batches':[batch([row('zero',units=0,match=True),row('negative',units=-2,match=True),row('target',units=2,match=True),danger])],'limit':0},
]
outputs=actual(cases);assert outputs[1]==dict(found=True,id='b',checked=2,total=6,batches=1);assert outputs[2]['total']==12 and outputs[2]['checked']==3;assert outputs[4]['total']==6;assert outputs[5]['id']=='actual'
if host_only:print(json.dumps({'actualHostOriginalCases':len(outputs),'largestWorkflowRows':1200,'actualResults':outputs},indent=2));sys.exit(0)
snapshot={'repositoryId':'fixture/owned-nested-reviewed-search','revision':'exact-original','files':[{'path':p,'source':v} for p,v in sorted(files.items())]}
proc=subprocess.Popen([k,'--host-continuation'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True);grant={'steps':100000,'primitiveWork':10000000,'work':32,'memoryBytes':768<<20}
def invoke(q):
 proc.stdin.write(json.dumps(q)+'\n');proc.stdin.flush();res=json.loads(proc.stdout.readline());assert res['ok'],res;return res['result']
def run(q):
 for i in range(500):
  d=invoke(q)
  if d['complete']:return d
  q['checkpoint']=d['checkpoint']
 raise AssertionError('No complete native output')
native=run({'operation':'cognition.engineering.repository.probe_behavior','snapshot':snapshot,'probeObjective':'Investigate review search result behavior.','diagnoseOnly':True,'observeSourceBehavior':True,'sourceDerivedStructuralProbes':True,'grant':grant});(out/'native.json').write_text(json.dumps(native,indent=2));assert native['state']=='source-probes-observed' and not native['ownerSuppliedEntryPoints'];assert len(native['entryDiscovery']['selectedEntries'])==1 and native['entryDiscovery']['selectedEntries'][0]['symbol']=='reviewSearchResult'
report=native['sourceEntries'][0];inputs=[r['input'] for r in report['cases']];assert inputs and any(x['batches'] for x in inputs)
for r,e in zip(report['cases'],actual(inputs)):assert r['state']=='observed-completion' and r['output']==e,(r,e)
entry={'language':'typescript','path':'src/search.ts','symbol':'reviewSearchResult'};linked=invoke({'operation':'cognition.engineering.repository.import','snapshot':snapshot,'entry':entry,'grant':grant});(out/'linked.json').write_text(json.dumps(linked,indent=2));assert len(linked['sourceClosure'])==3 and len(linked['resolvedSymbols'])==3
assert json.dumps(linked['program']).count('"op": "fold"')>=2
for i,(data,e) in enumerate(zip(cases,outputs)):
 result=run({'operation':'cognition.engineering.repository.execute_workflow','snapshot':snapshot,'entry':entry,'input':data,'grant':grant});assert result['state']=='repository-computed' and result['result']==e,(data,e,result)
 (out/f'independent-{i}.json').write_text(json.dumps(result,indent=2))
proc.stdin.close();proc.wait()
assessment={'schema':'asterion.control.actual-typescript-original-loop-control/1','originalSourcePaths':sorted(files),'originalSourceHashes':{p:hashlib.sha256(v.encode()).hexdigest() for p,v in files.items()},'nativeNoOwnerEntryInputsOutputs':True,'actualNativeGeneratedHostComparedCases':len(inputs),'actualIndependentHostWorkflows':len(cases),'actualIndependentLargeRows':1200,'nativeOriginalNestedFiniteLoopBreakContinueReturn':True,'unreachedOriginalNonfiniteOperationNotEvaluated':True,'actualHostTypeScriptParserTransform':True,'actualHostTypeCheckerExecuted':False,'originalSnapshotModified':False,'publicationAuthorized':False}
(out/'assessment.json').write_text(json.dumps(assessment,indent=2));print(json.dumps(assessment,indent=2))
