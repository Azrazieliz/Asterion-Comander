"""One authoritative cross-domain recombination experiment. KERNEL OUT.
Donor sources are developer-authored and explicitly identified; neither the
new persistent architecture nor its operand bindings are supplied to Control.
The independent JS reference is executed on previously unseen source values.
"""
import hashlib,json,pathlib,random,struct,subprocess,sys
K,O=(pathlib.Path(x).resolve() for x in sys.argv[1:3]);O.mkdir(exist_ok=True,parents=True)
def digest(domain,v):
 d=domain.encode();raw=json.dumps(v,ensure_ascii=False,sort_keys=True,separators=(',',':')).encode();return hashlib.sha256(b'ASTERION/request/v1\0'+struct.pack('<Q',len(d))+d+struct.pack('<Q',len(raw))+raw).hexdigest()
def call(q):
 p=subprocess.run([str(K),'--host-continuation'],input=json.dumps(q)+'\n',text=True,capture_output=True,check=True);r=json.loads(p.stdout);assert r['ok'],r;return r['result']
def const(x):return {'op':'const','value':x}
def inp(k):return {'op':'input','path':'/'+k}
def cmp(x,y):return {'op':'compare','operator':'eq','args':[x,y]}
def choose(c,a,b):return {'op':'if','condition':c,'then':a,'else':b}
def cat(*vs):return {'op':'concat','args':vs}
def program(body):return {'schema':'asterion.program/1','numericPolicy':'strict-reference-v1','functions':{},'body':body}
# These are separate existing *test* libraries. One normalizes scanner labels
# for a catalog. One formats opaque material in a log with existing content.
canon=program(choose(cmp(inp('raw'),const('amber')),const('D'),choose(cmp(inp('raw'),const('mint')),const('L'),cat(const('<<'),inp('raw'),const('>>')))))
pack=program(choose(cmp(inp('buffer'),const('')),cat(const('['),inp('part'),const(']')),cat(inp('buffer'),const('|'),inp('part'))))
def norm(x):return {'amber':'D','mint':'L'}.get(x,'<<'+x+'>>')
def frame(x,y):return x+'|'+y if x else '['+y+']'
def donor(root,p,samples,run):return {'sourceRoot':root,'program':p,'programDigest':digest('control.engineering.source',p),'observedInvocations':[{'input':x,'actual':run(**x)} for x in samples]}
donors=[donor('separate-catalog-label-library',canon,[{'raw':'amber'},{'raw':'mint'},{'raw':'network'}],lambda raw:norm(raw)),donor('separate-text-ledger-library',pack,[{'buffer':'','part':'a'},{'buffer':'c','part':'b'},{'buffer':'e','part':'f'}],lambda buffer,part:frame(buffer,part))]
# Independent source recorded output. No private state or field role is sent.
def original_repo(root,text):
 return {'sourceRoot':root,'snapshot':{'repositoryId':root,'revision':'independent-preexisting-fixture-1','files':[{'path':'src/lib.rs','source':text,'sha256':hashlib.sha256(text.encode()).hexdigest()}]}}
# The decisive path receives whole independent Rust sources, NOT native IR or
# suggested callable names. The extra boolean export is a real decoy.
catalog=original_repo('catalog-label-fixture','''use serde_json::{json,Value};
pub fn bearing(raw: &str) -> Value {
    if raw == "amber" { json!("D") } else if raw == "mint" { json!("L") } else { json!(format!("<<{}>>",raw)) }
}
pub fn flagged(raw: &str) -> bool { raw == "pending" }
#[cfg(test)] mod standards { use super::*;
 #[test] fn sampled() { assert_eq!(bearing("amber"),json!("D")); assert_eq!(bearing("mint"),json!("L")); assert_eq!(bearing("network"),json!("<<network>>")); }
 #[test] fn recorded() { assert_eq!(flagged("pending"),true); assert_eq!(flagged("final"),false); }
}
''')
records=original_repo('ledger-format-fixture','''use serde_json::{Value,json};
pub fn assemble(buffer: &str, part: &str) -> Value {
 if buffer == "" { json!(format!("[{}]",part)) } else { json!(format!("{}|{}",buffer,part)) }
}
// This independently supplied library has no tests or original examples.
''')
def reference(ev):
 db={};y=[]
 for e in ev:
  k=(e['division'],e['locker']);a=db.get(k,'')
  if e['badge']=='zeta':a=frame(a,norm(e['pigment']));db[k]=a
  y.append(a)
 return y
def e(role,x,y,p):return {'badge':role,'division':x,'locker':y,'pigment':p}
corpus=[]
for i in range(5):
 a,b,c='east'+str(i),'west'+str(i),'top'+str(i);k='lower'+str(i);rd='alpha';wr='zeta';ev=[]
 for x,y,p in [(a,c,'mint'),(b,c,'amber'),(a,k,'cadet'+str(i)),(a,c,'amber'),(b,c,'cloud'+str(i)),(a,k,'mint'),(a,c,'warm'+str(i)),(a,k,'amber')]:
  ev+=[e(rd,x,y,'outside'+str(i)),e(wr,x,y,p),e(rd,x,y,'distractor'+str(i))]
 corpus.append({'events':ev,'observations':reference(ev)})
g={'maxInductionWork':15000000,'maxOperandClasses':4096,'maxOperatorExecutions':80000,'maxOperandCost':5,'memoryBytes':192<<20,'steps':1000000,'primitiveWork':60000000}
if '--active' in sys.argv:
 # Teacher is a separate original: stores all prior events and rescans the
 # audit history for matching writes, including the current event. It never
 # calls the reviewed donor source programs nor keeps keyed cells.
 def op(n,**kw):return {'op':n,**kw}
 def v(n):return op('var',name=n)
 def get(a,k):return op('get',value=a,path='/'+k)
 def rec(**xs):return op('record',fields=xs)
 def let(n,a,b):return op('let',bindings=[{'name':n,'value':a}],body=b)
 def append(a,b):return cat(a,op('array',items=[b]))
 def fold(a,b,i,n,body):return op('fold',value=a,initial=b,itemName=i,accumulatorName=n,indexName='ix_'+n,body=body)
 cur,old=v('observed'),v('auditEvent')
 pigment=get(old,'pigment');part=choose(cmp(pigment,const('mint')),const('L'),choose(cmp(pigment,const('amber')),const('D'),cat(const('<<'),pigment,const('>>'))))
 previous=v('acc');updated=choose(cmp(previous,const('')),cat(const('['),part,const(']')),cat(previous,const('|'),part))
 matches=op('and',items=[cmp(get(cur,'division'),get(old,'division')),cmp(get(cur,'locker'),get(old,'locker')),cmp(get(old,'badge'),const('zeta'))])
 history=append(get(v('journal'),'history'),cur)
 teacher_read=fold(history,const(''),'auditEvent','acc',choose(matches,updated,previous))
 teacher=program(rec(view=get(fold(op('input',path='/job/log'),const({'history':[],'results':[]}),'observed','journal',rec(history=history,results=append(get(v('journal'),'results'),teacher_read))),'results')))
 grant=dict(g,steps=4000000,primitiveWork=120000000,maxInductionWork=20000000,maxOriginalQueries=36)
 q={'operation':'cognition.engineering.self.learning.actively_reconstruct_hidden_state','targetSourceRoot':'private-audit-journal','originalProgram':teacher,'originalProgramDigest':digest('control.engineering.source',teacher),'originalInputs':[{'job':{'log':row['events']},'scope':'indoor'} for row in corpus],'reviewedOperatorRepositories':[catalog,records],'grant':grant}
 actual=call(q);(O/'active-native.json').write_text(json.dumps(actual));assert actual['state']=='native-actively-reconstructed-hidden-project-proposed',actual['state'];assert actual['studyMethod']=='independent-original-source-operator-composition';assert len(actual['prospectiveAfterFreeze'])==4 and all(x['matched'] for x in actual['prospectiveAfterFreeze']);assert actual['originalExpectedOutputsSupplied'] is False
 candidate=actual['program'];assert candidate!=teacher and len(actual['independentlyWiredOriginalOperators'])==2
 rng=random.Random(47932);verified=0
 for n in (31,49):
  seq=[e(rng.choice(('alpha','zeta')),rng.choice(('LEVEL9','HALL2','ROOM-52')),rng.randrange(6),rng.choice(('new/code','mint','amber','never-seen','  '))) for _ in range(n)]
  x={'job':{'log':seq},'scope':'indoor'};assert digest('control.project-observation-input',x) not in actual['allQueriedOriginalInvocationDigests']
  want=reference(seq);before=call({'operation':'cognition.program.run','program':teacher,'input':x,'grant':grant});after=call({'operation':'cognition.program.run','program':candidate,'input':x,'grant':grant});assert before['result']['view']==after['result']['view']==want;verified+=n
 report={'kernelSha256':hashlib.sha256(K.read_bytes()).hexdigest(),'actualIndependentNewTransitions':verified,'nativeProspectiveFrozenQueries':len(actual['prospectiveAfterFreeze']),'nativeActiveQueries':len(actual['actualOriginalQueryOrigins']),'originalSourceUsedOnlyThroughOpaqueQueries':True,'nativeWiredIndependentSourceOperators':len(actual['independentlyWiredOriginalOperators']),'sourcePublished':False,'device':False}
 (O/'active-assessment.json').write_text(json.dumps(report,indent=2));print(json.dumps(report));sys.exit(0)
res=call({'operation':'cognition.engineering.self.learning.compose_source_operators_for_hidden_state','targetSourceRoot':'separately-described-selection-ledger','reviewedOperatorRepositories':[catalog,records],'histories':corpus,'grant':g});(O/'actual-native.json').write_text(json.dumps(res));assert res['state']=='native-source-composed-hidden-state-implementation-proposed',res['state'];used=set(res['independentlyWiredOriginalOperators']);inventory=[entry for repo in res['originalSourceRepositoryInventory'] for entry in repo['actualPublicCallableInventory'] if entry['admitted']];assert {r['entry']['symbol'] for r in inventory}=={'flagged','assemble','bearing'};assert {r['entry']['symbol'] for r in inventory if r['programDigest'] in used}=={'assemble','bearing'};assert not res['callerPreselectedOperatorNames'];em=next(x for x in inventory if x['entry']['symbol']=='assemble');assert em['actuallyReplayedOriginalAssertions']==0 and em['nativeDerivedUnlabeledSourceInvocations']>=2;assert sorted(res['inferredArchitecture']['keyFields'])==['division','locker'];baseline=call({'operation':'cognition.engineering.self.learning.invent_hidden_associative_state','histories':corpus,'grant':g});assert baseline.get('program') is None,baseline['state']
rng=random.Random(47932);seen=0
# JS reference separately authored against the objective, independent of the
# native synthesis and its constructor's original example interpretation.
js="""const seq=JSON.parse(require('fs').readFileSync(0,'utf8'));const store=new Map();const ys=seq.map(({division,locker,badge,pigment})=>{let k=JSON.stringify([division,locker]),old=store.get(k)??'';if(badge!=='zeta')return old;let part=pigment==='amber'?'D':pigment==='mint'?'L':`<<${pigment}>>`;let next=old.length===0?`[${part}]`:old+'|'+part;store.set(k,next);return next;});process.stdout.write(JSON.stringify(ys));"""
for n in (40,57,79):
 seq=[e(rng.choice(('alpha','zeta')),rng.choice(('LEVEL9','HALL2','ROOM-52')),rng.randrange(6),rng.choice(('new/code','mint','amber','never-seen','  '))) for _ in range(n)]
 eng=call({'operation':'cognition.program.run','program':res['program'],'input':{'events':seq},'grant':g});assert eng['state']=='completed';want=json.loads(subprocess.run(['node','-e',js],input=json.dumps(seq),text=True,capture_output=True,check=True).stdout);assert eng['result']==want;seen+=len(seq)
report={'kernelSha256':hashlib.sha256(K.read_bytes()).hexdigest(),'actualIndependentNewTransitions':seen,'independentlyInventoriedSourceOperators':len(inventory),'nativeDerivedDistinctDonorBindings':len(res['independentlyWiredOriginalOperators']),'suppliedDomainEngine':False,'baselineOldMemoryGrammarCouldNotEmitProgram':True,'generalArbitrarySourceInventionEstablished':False,'sourcePublished':False,'device':False}
(O/'assessment.json').write_text(json.dumps(report,indent=2));print(json.dumps(report))
