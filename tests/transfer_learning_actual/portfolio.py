"""Learn two competing mechanisms, then actually learn to choose among them.
The portfolio begins with identical descriptions and is unable to choose by
source operator alone. Independent transfer observations condition the native
ranking. It chooses the correct mechanism for two unseen multi-file tasks
before reading their fit/held-out labels. Usage: portfolio.py KERNEL FIRST_RULE_JSON OUT.
"""
import json,pathlib,subprocess,sys
K=pathlib.Path(sys.argv[1]).resolve(); FIRST=pathlib.Path(sys.argv[2]).resolve(); OUT=pathlib.Path(sys.argv[3]).resolve();OUT.mkdir(parents=True,exist_ok=True)
P=subprocess.Popen([K,'--host-continuation'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
GRANT={'memoryBytes':768<<20,'steps':200000,'primitiveWork':20000000}
def invoke(q):
 P.stdin.write(json.dumps(q)+'\n');P.stdin.flush();r=json.loads(P.stdout.readline());assert r['ok'],r.get('error');return r['result']
def source(package,revision,op,param_count):
 args=['hint0','hint1','first','second'][-param_count:];params=', '.join('boolean '+arg for arg in args);vals=', '.join(args)
 files={package+'/Decision.java':f'package {package};\npublic class Decision {{public static boolean allowed({params}) {{return first {op} second;}}}}\n',package+'/Workflow.java':f'package {package};\npublic class Workflow {{public static String decide({params}) {{if(Decision.allowed({vals})){{return "accepted";}}else{{return "rejected";}}}}}}\n'}
 r=invoke({'operation':'cognition.engineering.repository.import','snapshot':{'repositoryId':'fixture/'+package,'revision':revision,'files':[{'path':p,'source':v} for p,v in files.items()]},'entry':{'language':'java','path':package+'/Workflow.java','type':package+'.Workflow','symbol':'decide','parameterTypes':['boolean']*param_count},'grant':GRANT})
 assert r['state']=='linked';return r['program']
def rows(name,cases):return [{'sourceRoot':f'{name}:{i}','input':irow,'expected':expected} for i,(irow,expected) in enumerate(cases)]
def obj(n,a,b,cache=False,background=False):return {**({'hint0':cache} if n==4 else {}),**({'hint1':background} if n>=3 else {}),'first':a,'second':b}
def expected(a,b,mode):return 'accepted' if ((a and b) if mode=='and' else (a!=b)) else 'rejected'
examples=[]
for i,(package,n) in enumerate([('routechoice',2),('lockselection',3)]):
 evidence=[(obj(n,a,b),expected(a,b,'xor')) for a,b in [(False,False),(True,True),(True,False),(False,True)]]
 examples.append({'sourceRoot':'independent-project:'+package,'beforeProgram':source(package,'before','||',n),'afterProgram':source(package,'after','!=',n),'cases':rows(package+'-independent-acquisition',evidence)})
x=invoke({'operation':'cognition.engineering.transfer.learn','examples':examples,'grant':GRANT});assert x['state']=='candidate-transfer-rule-acquired',x
both=json.loads(FIRST.read_text())['rule'];exclusive=x['rule'];assert both['digest']!=exclusive['digest']
profile=invoke({'operation':'cognition.engineering.transfer.portfolio.create','rules':[{'rule':both,'originalObjectives':['Assess the current operation eligibility']},{'rule':exclusive,'originalObjectives':['Assess the current operation eligibility']}],'grant':GRANT})['portfolio']
# Every observation uses a separate exact original source and independent
# case roots. Objective prose is source context, never a hard-coded class.
def request(package,mode,objective,p,operation='cognition.engineering.transfer.portfolio.propose',chosen=None):
 n=4;program=source(package,'original','||',n)
 # Both partitions preserve at least one original correct case, and each
 # exposes a different baseline counterexample independently.
 if mode=='and':
  sel=[(True,False),(True,True)];hold=[(False,True),(False,False),(True,True)]
 else:
  sel=[(True,True),(True,False)];hold=[(True,True),(False,True),(False,False)]
 s=[(obj(n,a,b),expected(a,b,mode)) for a,b in sel];e=[(obj(n,a,b,cache=True,background=True),expected(a,b,mode)) for a,b in hold]
 q={'operation':operation,'portfolio':p,'targetSourceRoot':'portfolio-unfamiliar-project:'+package,'targetProgram':program,'originalObjective':objective,'selectionCases':rows(package+'-select',s),'evaluationCases':rows(package+'-held',e),'grant':GRANT}
 if chosen:q['ruleDigest']=chosen
 return q
A='Require all independent approvals and evidence before allowing a publication'
B='Allow exactly one mutually exclusive route; reject simultaneous selected routes'
# No acquired reputation or distinguishing training labels: prior descriptions
# are identical, so portfolio must refuse to guess.
initial=invoke(request('firstunfamiliar', 'and', A, profile));assert initial['state']=='portfolio-needs-discriminating-original-evidence',initial
assert len(initial['rankingBeforeAnyTargetLabels'])==2
# Actual acquisition experiments bootstrap transferable experience. One
# wrong-rule experiment is also retained, not counted as a qualified result.
trials=[]
for name,mode,objective,rule in [('approvaljournal','and',A,both),('routingjournal','xor',B,exclusive),('approvalfailure','and',A,exclusive)]:
 r=invoke(request(name,mode,objective,profile,'cognition.engineering.transfer.portfolio.observe',rule['digest']));assert r['state']=='portfolio-experiment-observed',r
 trials.append(r['actualTransfer']['state']);profile=r['portfolio']
 assert (r['actualTransfer']['state']=='source-transfer-candidate-heldout-verified')==(name!='approvalfailure'),r['actualTransfer']
print('actual observed repertoire experiences',trials,flush=True)
# No explicit selected rule in these new tasks; posterior experience selects
# a mechanism before target labels are read. Fresh original projects have
# unrelated Java module/type names and independently supplied eval cases.
results=[]
for package,mode,objective,expected_rule in [('newapproval','and','Require all independent approvals and evidence before allowing an operation',both),('newrouting','xor','Allow exactly one mutually exclusive route; reject simultaneous routes',exclusive)]:
 q=request(package,mode,objective,profile);r=invoke(q);assert r['state']=='portfolio-experiment-observed' and r['chosenRule']==expected_rule['digest'],r
 assert r['actualTransfer']['state']=='source-transfer-candidate-heldout-verified' and r['ruleChoiceFrozenBeforeTargetLabels'] and r['actualTransfer']['candidateFrozenBeforeHeldout']
 results.append({'chosenRule':r['chosenRule'],'ranking':r['rankingBeforeAnyTargetLabels'],'actualTransfer':r['actualTransfer']});profile=r['portfolio'];print(package,'selected via prior actual outcomes',r['chosenRule'],flush=True)
(OUT/'assessment.json').write_text(json.dumps({'initialUnresolved':initial['state'],'actualLearningOutcomes':trials,'unseenSelected':results,'portfolio':profile,'activationAuthorized':False},indent=2));P.stdin.close();P.wait();print('adaptive portfolio transferred two previously acquired distinct mechanisms on unseen tasks',flush=True)
