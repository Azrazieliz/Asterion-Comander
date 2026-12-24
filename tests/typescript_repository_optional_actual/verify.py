"""Actual source-only typed repository profile with unsupported sibling bodies
and optional original record fields. Independently transform original TS in
Node and compare generated native probes; do not execute unrelated async code.
Usage: verify.py <kernel> <repo> <output>
"""
import hashlib,json,pathlib,subprocess,sys,shutil
kernel=pathlib.Path(sys.argv[1]).resolve();repo=pathlib.Path(sys.argv[2]).resolve();out=pathlib.Path(sys.argv[3]).resolve();out.mkdir(parents=True,exist_ok=True);node=shutil.which('node');assert node
files={'src/model.ts':'''export interface Offer { amount: number; override?: number; district?: string; enabled: boolean; }
export interface Qualification { accepted: boolean; hasOverride: boolean; label: string; ceiling: number; }
''','src/policy.ts':'''import type { Offer } from './model.ts';
export function effectiveLimit(offer: Offer, defaultLimit: number): number { return offer.override ?? defaultLimit; }
export function overridePresent(offer: Offer): boolean { return offer.override !== undefined; }
// Real unrelated procedures that are outside the currently qualified native source profile.
export async function unrelatedAsync(name: string): Promise<string> { return await Promise.resolve(name); }
export function unrelatedSort(names: string[]): string[] { const copy=names.slice(); copy.sort(); return copy; }
export function unrelatedGeneric<T>(input: T): T { return input; }
''','src/qualification.ts':'''import type { Offer, Qualification } from './model.ts';
import { effectiveLimit, overridePresent } from './policy.ts';
export function offerQualification(offer: Offer, defaultLimit: number): Qualification {
 const ceiling=effectiveLimit(offer,defaultLimit);
 const hasOverride=overridePresent(offer);
 return { accepted: offer.enabled && offer.amount <= ceiling, hasOverride, label: offer.district ?? "unknown", ceiling };
}
''','src/workflow.ts':'''import type { Offer } from './model.ts';
import { offerQualification } from './qualification.ts';
export function batchAccepted(offers: Offer[], defaultLimit: number): boolean { return offers.every(offer => offerQualification(offer,defaultLimit).accepted); }
'''}
for path,text in files.items():
 target=out/path;target.parent.mkdir(parents=True,exist_ok=True);target.write_text(text)
# Actual independent host TS strip/compile output, executed ordinary JS.
compiler=out/'transpile.mjs';compiler.write_text('''import fs from 'node:fs'; import path from 'node:path'; import { stripTypeScriptTypes } from 'node:module';
for(const name of fs.readdirSync('src')){const p=path.join('src',name),q=path.join('compiled',name);fs.mkdirSync('compiled',{recursive:true});fs.writeFileSync(q,stripTypeScriptTypes(fs.readFileSync(p,'utf8'),{mode:'strip'}));}''')
subprocess.run([node,str(compiler)],cwd=out,check=True,capture_output=True,text=True)
driver=out/'driver.mjs';driver.write_text('''import fs from 'node:fs';import {offerQualification} from './compiled/qualification.ts';import {batchAccepted} from './compiled/workflow.ts';const rows=JSON.parse(fs.readFileSync(0,'utf-8'));console.log(JSON.stringify(rows.map(row=>row.offers?batchAccepted(row.offers,row.defaultLimit):offerQualification(row.offer,row.defaultLimit))));''')
def host(rows):return json.loads(subprocess.check_output([node,str(driver)],input=json.dumps(rows,ensure_ascii=False),text=True))
snapshot={'repositoryId':'fixture/typescript-mixed-module-optional-offers','revision':'exact-original','files':[{'path':p,'source':v} for p,v in sorted(files.items())]}
proc=subprocess.Popen([kernel,'--host-continuation'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True);grant={'steps':100000,'primitiveWork':10000000,'work':32,'memoryBytes':512<<20}
def invoke(q,ok=True):
 proc.stdin.write(json.dumps(q)+'\n');proc.stdin.flush();res=json.loads(proc.stdout.readline());assert res['ok']==ok,res;return res['result'] if ok else res.get('error')
def run(q):
 for i in range(500):
  result=invoke(q)
  if result['complete']:return result
  q['checkpoint']=result['checkpoint']
 raise AssertionError('No complete native output')
d=run({'operation':'cognition.engineering.repository.probe_behavior','snapshot':snapshot,'probeObjective':'Investigate the offer qualification behavior.','diagnoseOnly':True,'observeSourceBehavior':True,'sourceDerivedStructuralProbes':True,'grant':grant});(out/'native.json').write_text(json.dumps(d,indent=2));assert d['state']=='source-probes-observed' and not d['ownerSuppliedEntryPoints'];assert len(d['entryDiscovery']['selectedEntries'])==1 and d['entryDiscovery']['selectedEntries'][0]['symbol']=='offerQualification'
report=d['sourceEntries'][0];rows=[r['input'] for r in report['cases']];expected=host(rows)
for row,value in zip(report['cases'],expected):assert row['state']=='observed-completion' and row['output']==value,(row,value)
assert {('override' in row['offer'],'district' in row['offer']) for row in rows}=={(False,False),(False,True),(True,False),(True,True)}
entry={'language':'typescript','path':'src/qualification.ts','symbol':'offerQualification'};linked=invoke({'operation':'cognition.engineering.repository.import','snapshot':snapshot,'entry':entry,'grant':grant});assert len(linked['sourceClosure'])==3 and len(linked['resolvedSymbols'])==3
independent=[{'offer':{'amount':1.5,'enabled':True},'defaultLimit':2.0},{'offer':{'amount':1.5,'enabled':True,'override':1.5,'district':''},'defaultLimit':0.0},{'offer':{'amount':1.5,'enabled':True,'override':0,'district':'東京'},'defaultLimit':99},{'offer':{'amount':-1,'enabled':False},'defaultLimit':-2},{'offers':[{'amount':i/4,'enabled':i%4!=0,**({'override':1.5} if i%2==0 else {})} for i in range(50)],'defaultLimit':3}]
for row,value in zip(independent,host(independent)):
 selected=entry if 'offer' in row else {'language':'typescript','path':'src/workflow.ts','symbol':'batchAccepted'}
 r=run({'operation':'cognition.engineering.repository.execute_workflow','snapshot':snapshot,'entry':selected,'input':row,'grant':grant});assert r['state']=='repository-computed' and r['result']==value,(row,r,value)
# The unsupported siblings were never executed or qualified by native. Explicit
# direct import should refuse rather than infer an ambient body or fake result.
for name in ('unrelatedAsync','unrelatedSort','unrelatedGeneric'):
 e=invoke({'operation':'cognition.engineering.repository.import','snapshot':snapshot,'entry':{'language':'typescript','path':'src/policy.ts','symbol':name},'grant':grant},False);assert 'E_UNSUPPORTED' in str(e),e
proc.stdin.close();proc.wait();assessment={'schema':'asterion.control.actual-typescript-optional-mixed-source/1','originalSourceHash':{p:hashlib.sha256(v.encode()).hexdigest() for p,v in files.items()},'originalSourceCount':len(files),'nativeNoOwnerEntryInputsOutputs':True,'actualNativeGeneratedHostComparedCases':len(rows),'actualIndependentOriginalHostWorkflows':len(independent),'optionalPresenceAndOmissionPreserved':True,'unrelatedUnsupportedSiblingBodiesExcluded':True,'actualNodeOriginalTypeScriptParserTransform':True,'actualHostTypeCheckerExecuted':False,'originalSnapshotModified':False,'publicationAuthorized':False}
(out/'assessment.json').write_text(json.dumps(assessment,indent=2));print(json.dumps(assessment,indent=2))
