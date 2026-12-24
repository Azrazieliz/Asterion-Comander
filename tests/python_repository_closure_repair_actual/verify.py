"""Public-objective repair of an imported shared helper in a connected package.
Usage: verify.py <kernel> <repo> <output>
The user objective never identifies the defective file, helper or edit.
"""
import hashlib,itertools,json,pathlib,subprocess,sys
k=pathlib.Path(sys.argv[1]).resolve();repo=pathlib.Path(sys.argv[2]).resolve();out=pathlib.Path(sys.argv[3]).resolve();out.mkdir(parents=True,exist_ok=True)
files={
'fulfillment/__init__.py':'"""A connected fulfillment service."""\n',
'fulfillment/policy/__init__.py':'"""Shared business policies."""\n',
'fulfillment/services/__init__.py':'"""Public workflow services."""\n',
'fulfillment/policy/stock.py':'''"""Shared stock-release rule."""
def release_window(available: int, required: int) -> bool:
    # Preserve exact independently owned comment and other functions.
    return available > required

def remaining_units(available: int, required: int) -> int:
    return available - required
''',
'fulfillment/policy/access.py':'''def authorized(verified: bool, blocked: bool) -> bool:
    return verified and not blocked
''',
'fulfillment/policy/payment.py':'''def paid_total(total: int, paid: int) -> bool:
    return paid >= total
''',
'fulfillment/policy/priority.py':'''def priority_ready(priority: int, ready: bool) -> bool:
    return ready and priority >= 2
''',
'fulfillment/services/shipping.py':'''from ..policy.stock import release_window
from ..policy.access import authorized

def shipment_release(available: int, required: int, verified: bool, blocked: bool) -> bool:
    return authorized(verified, blocked) and release_window(available, required)
''',
'fulfillment/services/billing.py':'''from ..policy.stock import release_window
from ..policy.access import authorized

def invoice_release(available: int, required: int, verified: bool, blocked: bool) -> bool:
    return release_window(available, required) and authorized(verified, blocked)
''',
'fulfillment/services/packing.py':'''from .shipping import shipment_release

def packing_status(available: int, required: int, verified: bool, blocked: bool) -> str:
    return "ready" if shipment_release(available, required, verified, blocked) else "held"
''',
'fulfillment/services/customer.py':'''from .billing import invoice_release

def customer_notice(available: int, required: int, verified: bool, blocked: bool) -> str:
    return "confirmed" if invoice_release(available, required, verified, blocked) else "pending"
''',
'fulfillment/services/audit.py':'''from ..policy.stock import remaining_units
from ..policy.payment import paid_total

def inventory_report(available: int, required: int, total: int, paid: int) -> tuple:
    return remaining_units(available, required), paid_total(total, paid)
''',
'fulfillment/services/queue.py':'''from ..policy.priority import priority_ready

def queue_ready(priority: int, ready: bool) -> bool:
    return priority_ready(priority, ready)
''',
'fulfillment/services/recovery.py':'''def refund_available(paid: bool, cancelled: bool) -> bool:
    return paid and cancelled
''',
'fulfillment/services/dashboard.py':'''from .packing import packing_status
from .customer import customer_notice

def dashboard_status(available: int, required: int, verified: bool, blocked: bool) -> list[str]:
    return [packing_status(available, required, verified, blocked), customer_notice(available, required, verified, blocked)]
''',
}
for path in ('asterion_remote/context_requirements.py','asterion_remote/diagnostic_analysis.py','asterion_remote/native_phone_rpc.py'):
 files[path]=(repo/path).read_text(encoding='utf-8')
source_relative='--source-relative' in sys.argv[4:]
requirements=[]
for role in ('shipment release decision','invoice release decision'):
 if source_relative:
  requirements.append(f'When available is equal to required, the {role} must behave the same as when available is one more than required.')
 else:
  requirements.extend([f'When available is equal to required and verified is true and blocked is false, the {role} must return true.',f'When available is greater than required and verified is true and blocked is false, the {role} must return true.',f'When available is less than required, the {role} must return false.',f'When verified is false, the {role} must return false.',f'When blocked is true, the {role} must return false.'])
objective=' '.join(requirements)
snapshot={'repositoryId':'fixture/connected-fulfillment-plus-exact-Asterion-source','revision':'independent-original-public-workflows','files':[{'path':p,'source':v} for p,v in sorted(files.items())]}
q={'operation':'cognition.engineering.repository.objective_repair','snapshot':snapshot,'probeObjective':objective,'grant':{'steps':32768,'work':32,'memoryBytes':768<<20}}
baseline_mode='--baseline' in sys.argv[4:]
p=subprocess.Popen([k,'--host-continuation'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
for i in range(60 if baseline_mode else 500):
 p.stdin.write(json.dumps(q)+'\n');p.stdin.flush();r=json.loads(p.stdout.readline());assert r['ok'],r.get('error');d=r['result']
 if d['complete']:break
 q['checkpoint']=d['checkpoint']
 if i%10==0:
  child=d['checkpoint']['state'].get('child') or {};stage=child.get('state') or {};print('step',i,d.get('progress'),d.get('blocker'),'child',stage.get('phase'),stage.get('at'),stage.get('rejected'),flush=True)
p.stdin.close();p.wait();(out/'result.json').write_text(json.dumps(d,indent=2))
if baseline_mode:
 (out/'baseline-assessment.json').write_text(json.dumps({'nativeState':d.get('state'),'complete':d.get('complete'),'progress':d.get('progress'),'checkpointTransitions':i+1,'candidate':d.get('candidate'),'selectedEdit':d.get('selectedEdit'),'baselineQualification':'bounded comparison of previous native search; noncompletion does not establish impossibility'},indent=2))
 print('Previous native search baseline:',d.get('state'),'after',i+1,'transitions',flush=True);sys.exit(0)
assert d['state']=='objective-derived-isolated-repair-proposed' and not d['ownerSuppliedEntryPoints'],d['state']
selected={r['symbol'] for r in d['entryDiscovery']['selectedEntries']};assert selected=={'shipment_release','invoice_release'},selected
candidate=d['candidate'];assert candidate['sourcePath']=='fulfillment/policy/stock.py' and candidate['sourceClosureDerivedCandidate']==True,candidate
assert candidate['sourceTokenWitness']['entireOriginalRepositoryClosureRelinked'] and candidate['replacementSource']==files[candidate['sourcePath']].replace('available > required','available >= required')
assert d['detail']['explicitOrPreservationFailures']==0 and d['detail']['unresolvedDownstreamBehaviorChanges']==0
if source_relative:
 evidence=d['originalObjectiveEvidence'];assert evidence['sourceRelativePairedObservations']>0 and evidence['sourceRelativeUnqualifiedReferenceObservations']==0
 assert all('expectedReferenceObservation' in a['contract']['contract'] for report in evidence['sourceEntries'] for a in report['objectiveAssessments'])
 # Independent check that true and false outcomes were obtained from the
 # original paired source rather than a user-supplied Boolean guard grid.
 paired=[a for report in evidence['sourceEntries'] for row in report['cases'] for a in row.get('objectiveAssessment',[]) if a.get('sourceRelativeOriginalReferenceObservation')]
 assert any(a['expected'] is True and not a['matched'] for a in paired) and any(a['expected'] is False and a['matched'] for a in paired)
# Separate host execution of complete original/revised packages, including
# publicly observable dependent workflows never mentioned in the objective.
runner='''import json,itertools
from fulfillment.services.shipping import shipment_release
from fulfillment.services.billing import invoice_release
from fulfillment.services.packing import packing_status
from fulfillment.services.customer import customer_notice
from fulfillment.services.dashboard import dashboard_status
from fulfillment.services.audit import inventory_report
from fulfillment.services.queue import queue_ready
rows=[]
for available,required,verified,blocked in itertools.product((-5,0,1,7,30),(-1,0,2,7,30),(False,True),(False,True)):
    rows.append([available,required,verified,blocked,shipment_release(available,required,verified,blocked),invoice_release(available,required,verified,blocked),packing_status(available,required,verified,blocked),customer_notice(available,required,verified,blocked),dashboard_status(available,required,verified,blocked),inventory_report(available,required,10,20),queue_ready(3,True)])
print(json.dumps(rows))
'''
observations={}
for mode in ('baseline','repaired'):
 root=out/mode;root.mkdir(exist_ok=True)
 for path,source in files.items():
  file=root/path;file.parent.mkdir(parents=True,exist_ok=True);file.write_text(candidate['replacementSource'] if mode=='repaired' and path==candidate['sourcePath'] else source,encoding='utf-8')
 (root/'independent.py').write_text(runner,encoding='utf-8')
 rows=json.loads(subprocess.check_output([sys.executable,'independent.py'],cwd=root,text=True));observations[mode]=rows
 for row in rows:
  available,required,verified,blocked,*actual=row
  yes=(available>=required if mode=='repaired' else available>required) and verified and not blocked
  packed='ready' if yes else 'held';notice='confirmed' if yes else 'pending'
  assert actual==[yes,yes,packed,notice,[packed,notice],[available-required,True],True],row
assert len(observations['repaired'])==100 and any(a!=b for a,b in zip(observations['baseline'],observations['repaired']))
report={'schema':'asterion.control.python-repository-closure-autonomous-repair/1','originalObjective':objective,'originalFileCount':len(files),'sourceSha256':{k:hashlib.sha256(v.encode()).hexdigest() for k,v in files.items()},'nativeDiscoveredPublicFunctions':sorted(selected),'nativeSharedHelperCandidate':candidate,'nativeSourceTokenSelection':d['selectedEdit'],'nativeRejectionCount':len(d.get('candidateRejections') or []),'nativeProspectiveCaseCount':len(d['detail']['prospectiveCases']),'nativeContinuationTransitions':i+1,'sourceRelativeObjectiveWithoutLiteralOutputOrGuardEnumeration':source_relative,'nativeSourceRelativePairedObservations':d['originalObjectiveEvidence'].get('sourceRelativePairedObservations',0),'nativeSourceRelativeExcludedOutsideReferenceDomain':d['originalObjectiveEvidence'].get('sourceRelativeExcludedOutsideReferenceDomain',0),'nativeSourceRelativeUnqualifiedReferenceObservations':d['originalObjectiveEvidence'].get('sourceRelativeUnqualifiedReferenceObservations',0),'independentActualHostCaseCount':100,'actualIndependentOriginalAndRepairedWorkflows':observations,'ownerSuppliedEntryPoints':False,'scope':'Autonomous exact source-closure repair of shared imported helper from two independent public workflow objectives in a connected repository fixture; independent host runtime confirms seven linked workflows. Not proof unrestricted software engineering.'}
(out/'assessment.json').write_text(json.dumps(report,indent=2));print('Verified native public-objective shared helper repair across',len(files),'source files, plus 100 independent real host cases through seven linked workflows.')
