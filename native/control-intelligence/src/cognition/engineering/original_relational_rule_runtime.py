"""Finite incremental fixed point for directly emitted original rule functions."""
from .rules import SCHEMA, STRATA, RULES, INPUT_RELATIONS, OUTPUT_RELATIONS

MAX_FACTS=4096
MAX_ROUNDS=96
MAX_JOIN_WORK=250000

class BoundExceeded(Exception): pass

class Work:
    def __init__(self): self.count=0
    def tick(self):
        self.count+=1
        if self.count>MAX_JOIN_WORK: raise BoundExceeded('original relation join work bound')

def _typed(value,kind):
    return ((kind=='string' and type(value) is str) or
            (kind=='integer' and type(value) is int and -(2**63)<=value<2**63) or
            (kind=='boolean' and type(value) is bool))

def row_from_record(name,record):
    fields=SCHEMA[name]
    if type(record) is not dict or set(record)!=set(fields):
        raise ValueError('original relation field identity differs: '+name)
    row=tuple(record[k] for k in fields)
    if not all(_typed(v,t) for v,t in zip(row,fields.values())):
        raise ValueError('original typed relation value differs: '+name)
    return row

def row_to_record(name,row):
    return dict(zip(SCHEMA[name],row))

def initial(payload):
    if type(payload) is not dict or set(payload)!=set(INPUT_RELATIONS):
        raise ValueError('original input relation identity differs')
    facts={name:set() for name in SCHEMA}
    origins={name:{} for name in SCHEMA}
    for name in INPUT_RELATIONS:
        if type(payload[name]) is not list:
            raise ValueError('original relation must contain a list of records')
        for record in payload[name]:
            row=row_from_record(name,record)
            facts[name].add(row);origins[name][row]=('original-input',[])
    if sum(map(len,facts.values()))>MAX_FACTS:
        raise ValueError('original input fact admission exceeded')
    return {'stratum':0,'round':0,'phase':'base','facts':facts,
            'delta':{name:set() for name in SCHEMA},'origins':origins,'state':'running'}

def _pack(state):
    return dict(state, facts={n:[list(row) for row in sorted(rows)] for n,rows in state['facts'].items()},
                delta={n:[list(row) for row in sorted(rows)] for n,rows in state['delta'].items()},
                origins={n:[{'row':list(row),'rule':rule,'parents':[[r,list(v)] for r,v in parents]}
                            for row,(rule,parents) in sorted(rows.items())] for n,rows in state['origins'].items()})

def _unpack(state):
    if set(state['facts'])!=set(SCHEMA) or set(state['delta'])!=set(SCHEMA) or set(state['origins'])!=set(SCHEMA):
        raise ValueError('persisted original relation schema differs')
    if type(state['round']) is not int or not 0<=state['round']<=MAX_ROUNDS or type(state['stratum']) is not int or not 0<=state['stratum']<=len(STRATA):
        raise ValueError('invalid persisted original derivation extent')
    if state['phase'] not in ('base','recursive') or state['state'] not in ('running','complete','bounded'):
        raise ValueError('invalid persistent state')
    facts={};delta={};origins={}
    for name,fields in SCHEMA.items():
        def rows(data):
            if type(data) is not list: raise ValueError('invalid persisted original facts')
            out=set()
            for row in data:
                if len(row)!=len(fields) or not all(_typed(v,t) for v,t in zip(row,fields.values())):
                    raise ValueError('persisted original typed fact differs')
                out.add(tuple(row))
            return out
        facts[name]=rows(state['facts'][name]);delta[name]=rows(state['delta'][name])
        if not delta[name]<=facts[name]: raise ValueError('persisted delta outside fact set')
        origins[name]={tuple(row['row']):(row['rule'],[(r,tuple(v)) for r,v in row['parents']]) for row in state['origins'][name]}
        if set(origins[name])!=facts[name]: raise ValueError('persisted provenance identity differs')
    rule_ids={rid for layer in RULES for rid,_,_,_ in layer}
    for name,rows in origins.items():
        for rule,parents in rows.values():
            if rule!='original-input' and rule not in rule_ids:
                raise ValueError('persisted original provenance rule identity differs')
            if any(rel not in facts or value not in facts[rel] for rel,value in parents):
                raise ValueError('persisted original provenance source fact missing')
    if sum(map(len,facts.values()))>MAX_FACTS: raise ValueError('persisted fact resource admission exceeded')
    return dict(state,facts=facts,delta=delta,origins=origins)

def step(state):
    if state['state']!='running': return state
    if state['stratum']>=len(STRATA): return dict(state,state='complete')
    if state['round']>=MAX_ROUNDS: return dict(state,state='bounded')
    stratum=state['stratum'];phase=state['phase']
    facts,delta,origins=state['facts'],state['delta'],state['origins']
    work=Work();pending={n:{} for n in SCHEMA}
    try:
        for rule_id,head,function,pivots in RULES[stratum]:
            choices=[-1] if phase=='base' and not pivots else pivots if phase=='recursive' else []
            for pivot in choices:
                for row,parents in function(facts,delta,pivot,work):
                    if row not in facts[head]:
                        pending[head].setdefault(row,(rule_id,parents))
                    if sum(map(len,pending.values()))+sum(map(len,facts.values()))>MAX_FACTS:
                        raise BoundExceeded('original derived fact resource bound')
    except BoundExceeded:
        # Keep the prior complete round atomically, not a partial fact update.
        return dict(state,state='bounded')
    new={name:set(rows) for name,rows in pending.items()}
    for name,rows in new.items():
        facts[name].update(rows);origins[name].update(pending[name])
    if phase=='base':
        next_phase='recursive'
        next_stratum=stratum
    elif any(new.values()):
        next_phase='recursive'
        next_stratum=stratum
    else:
        next_phase='base'
        next_stratum=stratum+1
    return {'stratum':next_stratum,'round':state['round']+1,'phase':next_phase,
            'facts':facts,'delta':new,'origins':origins,
            'state':'complete' if next_stratum>=len(STRATA) else 'running'}

def checkpoint(payload,previous):
    if previous is None:
        state=initial(payload)
    else:
        state=_unpack(previous)
        baseline=initial(payload)
        if any(state['facts'][n]!=baseline['facts'][n] for n in INPUT_RELATIONS):
            raise ValueError('persisted input relations differ from original payload')
    return _pack(step(state))

def output(state,explain=False):
    rows=_unpack(state)
    result={'state':rows['state'],'relations':{n:[row_to_record(n,r) for r in sorted(rows['facts'][n])] for n in OUTPUT_RELATIONS},
            'completedRounds':rows['round'],'completeFixedPointEstablished':rows['state']=='complete'}
    if explain:
        result['provenance']={n:[{'fact':row_to_record(n,row),'rule':rule,
                                 'parents':[{'relation':rel,'fact':row_to_record(rel,v)} for rel,v in parents]}
                                for row,(rule,parents) in sorted(rows['origins'][n].items())] for n in OUTPUT_RELATIONS}
    return result
