"""Independently authored isolated acceptance runner for the original assignment goal.
No expected labels are read from the candidate. A full returned witness is reported
only after independent exhaustive optimization and feasibility verification.
"""
import itertools,json,pathlib,sys
ROOT=pathlib.Path('/workspace')
PLAN=pathlib.Path('/original-acceptance/probe-plan.json')
sys.path.insert(0,str(ROOT))
from assignment_search import solve

def oracle(reqs,people):
    best=None
    for candidate in itertools.product(range(-1,len(people)),repeat=len(reqs)):
        use=[0]*len(people);priority=cost=0;ok=True
        for row,j in zip(reqs,candidate):
            if j<0:continue
            person=people[j]
            if not set(row['required_skills']).issubset(person['skills']):ok=False;break
            use[j]+=row['duration']
            if use[j]>person['remaining_daily_capacity']:ok=False;break
            priority+=row['priority'];cost+=row['travel_cost'][person['id']]
        if ok and (best is None or (priority,-cost)>best):best=(priority,-cost)
    return [best[0],-best[1]]

def verify(value,actual):
    reqs,people=value['request'],value['technician'];expected=oracle(reqs,people)
    assert actual['state']=='optimal' and actual['optimalityEstablished'] is True and actual['objectiveValues']==expected
    a={r['id']:r for r in reqs};t={r['id']:r for r in people};use={};seen=set();p=c=0
    for row in actual['assignments']:
        x,y=a[row['leftId']],t[row['rightId']];assert x['id'] not in seen;seen.add(x['id'])
        assert set(x['required_skills'])<=set(y['skills']);use[y['id']]=use.get(y['id'],0)+x['duration'];assert use[y['id']]<=y['remaining_daily_capacity']
        p+=x['priority'];c+=x['travel_cost'][y['id']]
    assert [p,c]==expected and set(actual['unassigned'])==set(a)-seen
    assert len(actual['unassigned'])==len(set(actual['unassigned']))

if __name__=='__main__':
    for probe in json.loads(PLAN.read_text()):
        assert probe['entry']['module']=='assignment_search' and probe['entry']['symbol']=='solve' and probe['entry']['argumentMode']=='record'
        value=probe['input'];actual=solve(value);verify(value,actual)
        print('CONTROL_PROBE_RESULT '+json.dumps({'probeId':probe['id'],'actual':actual},allow_nan=False),flush=True)
