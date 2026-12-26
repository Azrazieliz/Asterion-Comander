"""General relational assignment optimizer over native-acquired typed contract.
No domain-specific names or choices. Search retains explicit unresolved budget.
"""
import json
from pathlib import Path
CONTRACT=json.loads((Path(__file__).parent/'assignment-contract.json').read_text(encoding='utf-8'))
LIMIT=32768

def checked(payload):
    left=payload[CONTRACT['leftEntity']];right=payload[CONTRACT['rightEntity']]
    if not isinstance(left,list) or not isinstance(right,list) or len(left)>24 or len(right)>24:raise ValueError('bounded original entity collections required')
    ids={}
    for side,rows in [('left',left),('right',right)]:
        fields=CONTRACT[side+'Fields'];keys={'id'}|{f['name'] for f in fields};seen=set()
        for row in rows:
            if not isinstance(row,dict) or set(row)!=keys or not isinstance(row['id'],str) or not row['id'] or row['id'] in seen:raise ValueError('distinct original record identities and typed fields required')
            seen.add(row['id'])
            for f in fields:
                value=row[f['name']];kind=f['sourceKind']
                if kind=='integer' and (type(value) is not int or abs(value)>10**12):raise ValueError('bounded integer original field')
                if kind=='set' and (not isinstance(value,list) or any(not isinstance(x,str) for x in value) or len(set(value))!=len(value)):raise ValueError('typed unique collection role required')
                if kind=='pair-integer' and (not isinstance(value,dict) or any(type(v) is not int or abs(v)>10**12 for v in value.values())):raise ValueError('typed per-target integer role required')
        ids[side]=seen
    for a in left:
        for f in CONTRACT['leftFields']:
            if f['sourceKind']=='pair-integer' and set(a[f['name']])!=ids['right']:raise ValueError('exact per-target score role required')
    for rule in CONTRACT['capacityConstraints']:
        if any(a[rule['demandField']]<0 for a in left) or any(b[rule['capacityField']]<0 for b in right):raise ValueError('negative demand or capacity')
    return left,right

def eligible(a,b):
    return all(set(a[r['requiredField']])<=set(b[r['availableField']]) for r in CONTRACT['subsetConstraints']) and all(a[r['demandField']]<=b[r['capacityField']] for r in CONTRACT['capacityConstraints'])

def score(a,b):
    return tuple((a[g['field']][b['id']] if g['pairDependent'] else a[g['field']])*(1 if g['direction']=='max' else -1) for g in CONTRACT['lexicographicObjectives'])

def solve(payload):
    left,right=checked(payload);width=len(CONTRACT['lexicographicObjectives']);zero=(0,)*width
    domain=[[j for j,b in enumerate(right) if eligible(a,b)] for a in left]
    order=sorted(range(len(left)),key=lambda i:(len(domain[i]),i));scores=[{j:score(a,right[j]) for j in domain[i]} for i,a in enumerate(left)]
    # Each dimension independently bounds every feasible completion. The
    # resulting vector may be unattainable, but is a sound lexicographic bound.
    optimistic=[tuple(max([0]+[v[k] for v in row.values()]) for k in range(width)) for row in scores]
    best=None;best_score=None;expanded=0;frontier=[([],zero)]
    while frontier and expanded<LIMIT:
        partial,current=frontier.pop();expanded+=1;pending=order[len(partial):]
        upper=tuple(current[k]+sum(optimistic[i][k] for i in pending) for k in range(width))
        if best_score is not None and upper<=best_score:continue
        if not pending:best,best_score=partial,current;continue
        i=pending[0];choices=[None]+sorted(domain[i],key=lambda j:scores[i][j])
        for j in choices:
            if j is not None and any(sum(left[order[k]][r['demandField']] for k,chosen in enumerate(partial) if chosen==j)+left[i][r['demandField']]>right[j][r['capacityField']] for r in CONTRACT['capacityConstraints']):continue
            v=zero if j is None else scores[i][j];frontier.append((partial+[j],tuple(x+y for x,y in zip(current,v))))
    if best is None:return {'state':'bounded','assignments':[],'unassigned':[],'objectiveValues':None,'expanded':expanded,'optimalityEstablished':False}
    assignments=[{'leftId':left[order[k]]['id'],'rightId':right[j]['id']} for k,j in enumerate(best) if j is not None];unassigned=[left[order[k]]['id'] for k,j in enumerate(best) if j is None]
    values=[v*(1 if g['direction']=='max' else -1) for v,g in zip(best_score,CONTRACT['lexicographicObjectives'])]
    return {'state':'optimal' if not frontier else 'bounded','assignments':assignments,'unassigned':unassigned,'objectiveValues':values,'expanded':expanded,'optimalityEstablished':not frontier}
