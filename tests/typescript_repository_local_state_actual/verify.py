"""Original source TypeScript nested finite workflows and owned mutable state.
Native no-entry natural role selection, source closure, prospective typed inputs
and independent actual Node TypeScript parse/execute of exact original files.
No source checks are disguised as independent intended behavior tests.
"""
import json,pathlib,subprocess,sys,shutil,hashlib
k=pathlib.Path(sys.argv[1]).resolve();repo=pathlib.Path(sys.argv[2]).resolve();out=pathlib.Path(sys.argv[3]).resolve();out.mkdir(parents=True,exist_ok=True);node=shutil.which('node');assert node
host_only='--host-baseline-only' in sys.argv
files={
'src/model.ts':'''export interface LedgerRow { code: string; units: number; unitValue: number; usable: boolean; }
export interface LedgerBatch { rows: LedgerRow[]; active: boolean; }
export interface LedgerSummary { accepted: number; total: number; rejected: number; activeBatches: number; highValueBatches: number; qualified: boolean; }
''',
'src/rules.ts':'''import type { LedgerRow } from './model.ts';
export function valueOf(row: LedgerRow): number { return row.units * row.unitValue; }
export function admitted(row: LedgerRow): boolean { return row.usable && row.units > 0; }
''',
'src/ledger.ts':'''import type { LedgerBatch, LedgerSummary } from './model.ts';
import { valueOf, admitted } from './rules.ts';
export function ledgerSummaryReport(batches: LedgerBatch[], threshold: number): LedgerSummary {
 let accepted = 0;
 let total: number = 0;
 let rejected = 0;
 let activeBatches = 0;
 let highValueBatches = 0;
 let qualified = true;
 for (const batch of batches) {
   if (batch.active) {
     activeBatches++;
     let subtotal = 0;
     for (const row of batch.rows) {
       if (admitted(row)) {
         const value = valueOf(row);
         subtotal += value;
         accepted++;
       } else {
         rejected += 1;
       }
     }
     if (subtotal > threshold) { highValueBatches++; }
     else { qualified = false; }
     total += subtotal;
   }
 }
 if (accepted === 0) { qualified = false; }
 return {accepted,total,rejected,activeBatches,highValueBatches,qualified};
}
export async function unrelatedDeferred(): Promise<string> { return String(await Promise.resolve(7)); }
''',
'src/unrelated.ts':'''export function distinctStatus(ready: boolean): boolean { return !ready; }
'''}
for path,src in files.items():
 p=out/path;p.parent.mkdir(parents=True,exist_ok=True);p.write_text(src)
compiler=out/'transform.mjs';compiler.write_text('''import fs from 'node:fs'; import path from 'node:path'; import {stripTypeScriptTypes} from 'node:module';fs.mkdirSync('compiled',{recursive:true});for(const name of fs.readdirSync('src'))fs.writeFileSync(path.join('compiled',name),stripTypeScriptTypes(fs.readFileSync(path.join('src',name),'utf8'),{mode:'strip'}));''');subprocess.run([node,str(compiler)],cwd=out,check=True,capture_output=True,text=True)
driver=out/'driver.mjs';driver.write_text('''import fs from 'node:fs';import {ledgerSummaryReport} from './compiled/ledger.ts';const rows=JSON.parse(fs.readFileSync(0,'utf-8'));console.log(JSON.stringify(rows.map(x=>ledgerSummaryReport(x.batches,x.threshold))));''')
def actual(inputs):return json.loads(subprocess.check_output([node,str(driver)],input=json.dumps(inputs,ensure_ascii=False),text=True))
def row(i):return dict(code=f'ledger-α-{i}',units=(i%19)/4,unitValue=(i%7)/8,usable=i%5!=0)
def batch(i,n):return dict(rows=[row(i+j) for j in range(n)],active=i%4!=3)
independent=[{'batches':b,'threshold':th} for b in ([],[batch(1,1)],[batch(3,8)],[batch(1,3),batch(2,8),batch(3,12)],[batch(i,20) for i in range(25)]) for th in (-1,0,4,50)]
outputs=actual(independent);assert outputs[0]==dict(accepted=0,total=0,rejected=0,activeBatches=0,highValueBatches=0,qualified=False)
if host_only:print(json.dumps({'actualHostOriginalCases':len(outputs),'largestWorkflowRows':500,'actualOutputLarge':outputs[-1]},indent=2));sys.exit(0)
snapshot={'repositoryId':'fixture/owned-nested-ledger-summary','revision':'exact-original','files':[{'path':p,'source':v} for p,v in sorted(files.items())]}
proc=subprocess.Popen([k,'--host-continuation'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True);grant={'steps':100000,'primitiveWork':10000000,'work':32,'memoryBytes':768<<20}
def invoke(q):
 proc.stdin.write(json.dumps(q)+'\n');proc.stdin.flush();res=json.loads(proc.stdout.readline());assert res['ok'],res;return res['result']
def run(q):
 for i in range(500):
  d=invoke(q)
  if d['complete']:return d
  q['checkpoint']=d['checkpoint']
 raise AssertionError('No complete native output')
native=run({'operation':'cognition.engineering.repository.probe_behavior','snapshot':snapshot,'probeObjective':'Investigate ledger summary report behavior.','diagnoseOnly':True,'observeSourceBehavior':True,'sourceDerivedStructuralProbes':True,'grant':grant});(out/'native.json').write_text(json.dumps(native,indent=2));assert native['state']=='source-probes-observed' and not native['ownerSuppliedEntryPoints'];assert len(native['entryDiscovery']['selectedEntries'])==1 and native['entryDiscovery']['selectedEntries'][0]['symbol']=='ledgerSummaryReport'
report=native['sourceEntries'][0];inputs=[r['input'] for r in report['cases']];assert inputs and any(x['batches'] for x in inputs)
for r,e in zip(report['cases'],actual(inputs)):assert r['state']=='observed-completion' and r['output']==e,(r,e)
entry={'language':'typescript','path':'src/ledger.ts','symbol':'ledgerSummaryReport'};linked=invoke({'operation':'cognition.engineering.repository.import','snapshot':snapshot,'entry':entry,'grant':grant});(out/'linked.json').write_text(json.dumps(linked,indent=2));assert len(linked['sourceClosure'])==3 and len(linked['resolvedSymbols'])==3
assert json.dumps(linked['program']).count('"op": "fold"')>=2
for i,(data,e) in enumerate(zip(independent,outputs)):
 result=run({'operation':'cognition.engineering.repository.execute_workflow','snapshot':snapshot,'entry':entry,'input':data,'grant':grant})
 assert result['state']=='repository-computed' and result['result']==e,(data,e,result)
 (out/f'independent-{i}.json').write_text(json.dumps(result,indent=2))
proc.stdin.close();proc.wait()
assessment={'schema':'asterion.control.actual-typescript-original-local-state/1','originalSourcePaths':sorted(files),'originalSourceHashes':{p:hashlib.sha256(v.encode()).hexdigest() for p,v in files.items()},'nativeNoOwnerEntryInputsOutputs':True,'actualNativeGeneratedHostComparedCases':len(inputs),'actualIndependentHostWorkflows':len(independent),'actualIndependentLargeRows':500,'nativeOriginalNestedFiniteForOfAndOwnedLocalState':True,'actualHostTypeScriptParserTransform':True,'actualHostTypeCheckerExecuted':False,'originalSnapshotModified':False,'publicationAuthorized':False}
(out/'assessment.json').write_text(json.dumps(assessment,indent=2));print(json.dumps(assessment,indent=2))
