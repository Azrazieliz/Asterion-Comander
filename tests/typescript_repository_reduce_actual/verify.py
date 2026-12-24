"""Original finite TypeScript connected stock aggregation from exact source.
Native discovers report and closure from a natural objective, not owner
entry/cases. Independent actual Node TypeScript parser transforms source then
ordinary Node executes across native generated and independent large batches.
"""
import json,pathlib,subprocess,sys,shutil,hashlib
k=pathlib.Path(sys.argv[1]).resolve();repo=pathlib.Path(sys.argv[2]).resolve();out=pathlib.Path(sys.argv[3]).resolve();out.mkdir(parents=True,exist_ok=True);node=shutil.which('node');assert node
files={'src/model.ts':'''export interface StockRow { sku: string; units: number; weight: number; enabled: boolean; restricted: boolean; }
export interface StockSummary { totalWeight: number; totalUnits: number; selected: number; lastPosition: number; eligible: boolean; }
''','src/weight.ts':'''import type { StockRow } from './model.ts';
export function weightOf(row: StockRow): number { return row.units * row.weight; }
export function usable(row: StockRow): boolean { return row.enabled && !row.restricted && row.units > 0; }
''','src/stock.ts':'''import type { StockRow, StockSummary } from './model.ts';
import { weightOf, usable } from './weight.ts';
export function stockAggregateReport(rows: StockRow[]): StockSummary {
 const selected = rows.filter(row => usable(row));
 return selected.reduce((acc,row,index) => ({...acc,totalWeight: acc.totalWeight + weightOf(row), totalUnits: acc.totalUnits + row.units, selected: acc.selected + 1, lastPosition: index, eligible: acc.eligible && row.units > 0}), {totalWeight: 0, totalUnits: 0, selected: 0, lastPosition: -1, eligible: true});
}
''','src/audit.ts':'''import type { StockRow } from './model.ts';
export function anyRestricted(rows: StockRow[]): boolean { return rows.some((row,index) => row.restricted && index > 0); }
'''}
for path,src in files.items():
 p=out/path;p.parent.mkdir(parents=True,exist_ok=True);p.write_text(src)
compiler=out/'transform.mjs';compiler.write_text('''import fs from 'node:fs'; import path from 'node:path'; import {stripTypeScriptTypes} from 'node:module';fs.mkdirSync('compiled',{recursive:true});for(const name of fs.readdirSync('src'))fs.writeFileSync(path.join('compiled',name),stripTypeScriptTypes(fs.readFileSync(path.join('src',name),'utf8'),{mode:'strip'}));''');subprocess.run([node,str(compiler)],cwd=out,check=True,capture_output=True,text=True)
driver=out/'driver.mjs';driver.write_text('''import fs from 'node:fs';import {stockAggregateReport} from './compiled/stock.ts';import {anyRestricted} from './compiled/audit.ts';const rows=JSON.parse(fs.readFileSync(0,'utf-8'));console.log(JSON.stringify(rows.map(x=>x.audit?anyRestricted(x.rows):stockAggregateReport(x.rows))));''')
def host(rows):return json.loads(subprocess.check_output([node,str(driver)],input=json.dumps(rows,ensure_ascii=False),text=True))
snapshot={'repositoryId':'fixture/typed-native-stock-report-fold','revision':'exact-original','files':[{'path':p,'source':v} for p,v in sorted(files.items())]}
proc=subprocess.Popen([k,'--host-continuation'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True);grant={'steps':100000,'primitiveWork':10000000,'work':32,'memoryBytes':512<<20}
def invoke(q):
 proc.stdin.write(json.dumps(q)+'\n');proc.stdin.flush();res=json.loads(proc.stdout.readline());assert res['ok'],res;return res['result']
def run(q):
 for i in range(500):
  d=invoke(q)
  if d['complete']:return d
  q['checkpoint']=d['checkpoint']
 raise AssertionError('No complete native output')
native=run({'operation':'cognition.engineering.repository.probe_behavior','snapshot':snapshot,'probeObjective':'Investigate the stock aggregate report behavior.','diagnoseOnly':True,'observeSourceBehavior':True,'sourceDerivedStructuralProbes':True,'grant':grant});(out/'native.json').write_text(json.dumps(native,indent=2));assert native['state']=='source-probes-observed' and not native['ownerSuppliedEntryPoints'];assert len(native['entryDiscovery']['selectedEntries'])==1 and native['entryDiscovery']['selectedEntries'][0]['symbol']=='stockAggregateReport'
report=native['sourceEntries'][0];inputs=[r['input'] for r in report['cases']];expected=host(inputs)
for r,e in zip(report['cases'],expected):assert r['state']=='observed-completion' and r['output']==e,(r,e)
entry={'language':'typescript','path':'src/stock.ts','symbol':'stockAggregateReport'};linked=invoke({'operation':'cognition.engineering.repository.import','snapshot':snapshot,'entry':entry,'grant':grant});assert len(linked['sourceClosure'])==3 and len(linked['resolvedSymbols'])==3;assert '"op": "fold"' in json.dumps(linked['program']) and '"op": "merge"' in json.dumps(linked['program'])
def row(i):return dict(sku=f'sku-α-{i}',units=(i%19)/4,weight=(i%7)/8,enabled=i%5!=0,restricted=i%13==0)
ind=[{'rows':[]},{'rows':[row(1),row(2),row(3),row(5)]},{'rows':[row(i) for i in range(250)]},{'rows':[row(13),row(1)],'audit':True},{'rows':[row(1),row(13)],'audit':True}]
for r,e in zip(ind,host(ind)):
 target={'language':'typescript','path':'src/audit.ts','symbol':'anyRestricted'} if r.get('audit') else entry
 result=run({'operation':'cognition.engineering.repository.execute_workflow','snapshot':snapshot,'entry':target,'input':{'rows':r['rows']},'grant':grant});assert result['state']=='repository-computed' and result['result']==e,(r,e,result)
proc.stdin.close();proc.wait();assessment={'schema':'asterion.control.actual-typescript-owned-aggregate-source/1','originalSourcePaths':sorted(files),'originalSourceHashes':{p:hashlib.sha256(v.encode()).hexdigest() for p,v in files.items()},'nativeNoOwnerEntryInputsOutputs':True,'actualNativeGeneratedHostComparedCases':len(inputs),'actualIndependentHostWorkflows':len(ind),'actualIndependentLargeRows':250,'nativeOriginalFiniteRecordFoldAndObjectSpread':True,'actualHostTypeScriptParserTransform':True,'actualHostTypeCheckerExecuted':False,'originalSnapshotModified':False,'publicationAuthorized':False}
(out/'assessment.json').write_text(json.dumps(assessment,indent=2));print(json.dumps(assessment,indent=2))
