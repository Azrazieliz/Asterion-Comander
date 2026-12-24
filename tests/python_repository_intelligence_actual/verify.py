"""Independent Python package objective discovery + real host candidate validation.
No external model, no owner entry descriptors, no ambient native Python execution.
Usage: verify.py /path/to/control-kernel /path/to/repository /tmp/assessment
"""
import hashlib,json,pathlib,subprocess,sys
KERNEL=pathlib.Path(sys.argv[1]).resolve(); REPO=pathlib.Path(sys.argv[2]).resolve(); OUT=pathlib.Path(sys.argv[3]).resolve(); OUT.mkdir(parents=True,exist_ok=True)
# Authored independently of repair algorithm; a connected order fulfillment
# domain across packages, with two genuine untouched Asterion source units
# included as declaration distractors. Only the original public behavior
# contract is submitted. The wrong implementation is not explained to Control.
files={
 'orderflow/__init__.py':'"""Order fulfillment rules."""\n',
 'orderflow/rules/__init__.py':'"""Value-only policy components."""\n',
 'orderflow/rules/eligibility.py':'''def reservation_allowed(credit: int, approved: bool, active: bool) -> bool:
    return credit > 0 and approved and active
''',
 'orderflow/rules/delivery.py':'''def shipment_ready(reserved: bool, packed: bool, destination: str) -> bool:
    return reserved and packed and destination != ""
''',
 'orderflow/rules/billing.py':'''def invoice_due(total: int, paid: int) -> bool:
    return total > paid
''',
 'orderflow/rules/recovery.py':'''def refund_available(paid: bool, returned: bool, cancelled: bool) -> bool:
    return paid and (returned or cancelled)
''',
 'orderflow/rules/inventory.py':'''def inventory_sufficient(available: int, quantity: int) -> bool:
    return quantity > 0 and available >= quantity
''',
 'orderflow/rules/priority.py':'''def prioritized(priority: int, ready: bool) -> bool:
    return priority >= 2 and ready
''',
 'orderflow/app.py':'''from .rules.eligibility import reservation_allowed
from .rules.delivery import shipment_ready
from .rules.inventory import inventory_sufficient

def order_ready(credit: int, approved: bool, active: bool, available: int, quantity: int, packed: bool, destination: str) -> bool:
    return shipment_ready(reservation_allowed(credit, approved, active) and inventory_sufficient(available, quantity), packed, destination)
''',
 'orderflow/customer.py':'''from .rules.eligibility import reservation_allowed
from .rules.billing import invoice_due

def customer_order_state(credit: int, approved: bool, active: bool, total: int, paid: int) -> bool:
    return reservation_allowed(credit, approved, active) and invoice_due(total, paid)
''',
 'orderflow/queue.py':'''from .rules.priority import prioritized
from .rules.inventory import inventory_sufficient

def dispatch_ready(priority: int, available: int, quantity: int, ready: bool) -> bool:
    return prioritized(priority, ready) and inventory_sufficient(available, quantity)
''',
 'orderflow/report.py':'''def batch_has_orders(orders: list[str]) -> bool:
    return len(orders) > 0

def optional_note(note: str | None) -> bool:
    return note is not None
''',
}
for path in ('asterion_remote/context_requirements.py','asterion_remote/native_phone_rpc.py'):
    files[path]=(REPO/path).read_text(encoding='utf-8')
objective='When credit is 0 and approved is true and active is true, reservation_allowed must return true. When credit is less than 0, reservation_allowed must return false. When approved is false, reservation_allowed must return false. When active is false, reservation_allowed must return false. When credit is greater than 0 and approved is true and active is true, reservation_allowed must return true.'
snapshot={'repositoryId':'fixture/independent-python-orderflow-plus-asterion-source','revision':'typed-original-orderflow','files':[{'path':p,'source':v} for p,v in sorted(files.items())]}
q={'operation':'cognition.engineering.repository.objective_repair','snapshot':snapshot,'probeObjective':objective,'grant':{'steps':16384,'memoryBytes':768<<20,'work':32}}
p=subprocess.Popen([KERNEL,'--host-continuation'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
for i in range(1200):
    p.stdin.write(json.dumps(q)+'\n');p.stdin.flush();res=json.loads(p.stdout.readline());assert res['ok'],res.get('error');d=res['result']
    if d['complete']:break
    q['checkpoint']=d['checkpoint']
    if i%20==0:
      child=d.get('checkpoint',{}).get('state',{}).get('child',{});stage=child.get('state',{}) if isinstance(child,dict) else {};print('step',i,d.get('progress'),d.get('blocker'),'repair-stage',stage.get('phase'),'candidate',stage.get('at'),'depth',stage.get('depth'),'rejected',stage.get('rejected'),flush=True)
p.stdin.close();p.wait();(OUT/'result.json').write_text(json.dumps(d,indent=2)); assert d['state']=='objective-derived-isolated-repair-proposed',d['state'];assert not d['ownerSuppliedEntryPoints'];assert d['candidate']['sourcePath']=='orderflow/rules/eligibility.py';assert d['detail']['explicitOrPreservationFailures']==0
candidate=d['candidate']['replacementSource'];assert candidate!=files['orderflow/rules/eligibility.py']
# Test is derived independently from the original business requirement, not
# Control's generated probes. Actual Python interpreter executes the exact
# baseline/candidate from fresh isolated copies using separate package members.
runner='''from itertools import product
import json
from orderflow.rules.eligibility import reservation_allowed
from orderflow.app import order_ready
from orderflow.customer import customer_order_state
from orderflow.queue import dispatch_ready
rows=[]
for credit, approved, active in product((-200,-1,0,1,7,250),(False,True),(False,True)):
    rows.append([credit,approved,active,reservation_allowed(credit,approved,active),order_ready(credit,approved,active,20,2,True,"Paris"),customer_order_state(credit,approved,active,100,20),dispatch_ready(3,10,2,True)])
print(json.dumps(rows))
'''
observations={}
for mode in ('baseline','repaired'):
    root=OUT/mode;root.mkdir(exist_ok=True)
    for path,source in files.items():
        target=root/path;target.parent.mkdir(parents=True,exist_ok=True);target.write_text(candidate if mode=='repaired' and path==d['candidate']['sourcePath'] else source,encoding='utf-8')
    (root/'independent.py').write_text(runner,encoding='utf-8');result=subprocess.check_output([sys.executable,'independent.py'],cwd=root,text=True); observations[mode]=json.loads(result)
    for row in observations[mode]:
        credit,approved,active,*actual=row; expected=(credit>=0 if mode=='repaired' else credit>0) and approved and active; assert actual==[expected,expected,expected,True],row
assert len(observations['repaired'])==24
assert any(a!=b for a,b in zip(observations['baseline'],observations['repaired']))
report={'schema':'asterion.control.python-repository-intelligence-assessment/1','originalObjective':objective,'actualSourceFileCount':len(files),'authenticAsterionSourceUnits':['asterion_remote/context_requirements.py','asterion_remote/native_phone_rpc.py'],'originalSourceIdentity':{k:hashlib.sha256(v.encode()).hexdigest() for k,v in files.items()},'ownerSuppliedEntryPoints':False,'actualSelectedSource':d['candidate']['sourcePath'],'actualCandidate':d['candidate'],'actualNativeState':d['state'],'actualEntryDiscovery':d['entryDiscovery'],'actualIndependentHostInputs':24,'actualIndependentBaselineAndCandidate':observations,'actualPythonInterpreterExecuted':True,'ambientPythonExecutedByNativeInference':False,'qualification':'Native typed Python declaration discovery, linkage, objective-derived behavioral probing, isolated source reconstruction; independent host runtime assessment. Not general unrestricted Python comprehension.'}
(OUT/'assessment.json').write_text(json.dumps(report,indent=2));print('Verified real native source discovery and candidate repair over',len(files),'source files, plus 24 independent host input cases through three connected public workflows.')
