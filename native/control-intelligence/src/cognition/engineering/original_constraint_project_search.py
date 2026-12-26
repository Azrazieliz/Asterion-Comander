"""Finite source-derived assignment search; no domain-specific operations."""
from .constraints import eligible, extend, score, maximize

def _better(value, incumbent):
    return incumbent is None or (value > incumbent if maximize else value < incumbent)

def _optimistic(value, best_costs, pending):
    return value + sum(best_costs[i] for i in pending)

def _order(left, right):
    domains=[[j for j,r in enumerate(right) if eligible(row,r)] for row in left]
    # Original assignment feasibility comes before arbitrary input order.
    return sorted(range(len(left)), key=lambda i:(len(domains[i]),i)), domains

def start(left,right):
    order,domains=_order(left,right)
    costs=[[(j,score(left[i],right[j])) for j in domains[i]] for i in range(len(left))]
    best_costs=[(max if maximize else min)(v for _,v in values) if values else 0 for values in costs]
    return {'order':order,'domains':domains,'best_costs':best_costs,'frontier':[[]],
            'best':None,'best_score':None,'expanded':0,'state':'searching'}

def advance(left,right,state,step_budget,total_budget):
    if state['state']!='searching': return state
    order,domains=state['order'],state['domains']
    best,best_score=state['best'],state['best_score']
    frontier=list(state['frontier'])
    expanded=state['expanded']
    visited=0
    while frontier and visited<step_budget and expanded<total_budget:
        partial=frontier.pop()
        visited+=1
        expanded+=1
        chosen=[(left[order[k]],right[j]) for k,j in enumerate(partial)]
        value=sum(score(a,b) for a,b in chosen)
        pending=order[len(partial):]
        if best_score is not None and not _better(_optimistic(value,state['best_costs'],pending),best_score):
            continue
        if not pending:
            if _better(value,best_score):
                best,best_score=list(partial),value
            continue
        current=pending[0]
        ranked=sorted(domains[current],key=lambda j:(score(left[current],right[j]),j),reverse=maximize)
        for j in reversed(ranked):
            if extend(chosen,left[current],right[j]):
                frontier.append(partial+[j])
    return {'order':order,'domains':domains,'best_costs':state['best_costs'],'frontier':frontier,
            'best':best,'best_score':best_score,'expanded':expanded,
            'state':'optimal' if not frontier and best is not None else
                    'infeasible' if not frontier else
                    'bounded' if expanded>=total_budget else 'searching'}

def validate_checkpoint(left,right,state):
    initial=start(left,right)
    if any(state.get(k)!=initial[k] for k in ('order','domains','best_costs')):
        raise ValueError('persisted source architecture differs from original inputs')
    if state.get('state') not in ('searching','optimal','infeasible','bounded'):
        raise ValueError('invalid persisted source search state')
    order,domains=initial['order'],initial['domains']
    def valid(partial,complete=False):
        if type(partial) is not list or len(partial)>len(order) or complete and len(partial)!=len(order):
            return False
        chosen=[]
        for k,j in enumerate(partial):
            i=order[k]
            if type(j) is not int or j not in domains[i] or not extend(chosen,left[i],right[j]):
                return False
            chosen.append((left[i],right[j]))
        return True
    frontier=state.get('frontier')
    if type(frontier) is not list or len(frontier)>1+len(left)*max(1,len(right)) or not all(valid(p) for p in frontier):
        raise ValueError('invalid persisted source search frontier')
    best=state.get('best')
    if best is not None:
        if not valid(best,True) or state.get('best_score')!=sum(score(left[order[k]],right[j]) for k,j in enumerate(best)):
            raise ValueError('invalid persisted source search incumbent')
    elif state.get('best_score') is not None:
        raise ValueError('persisted source score without incumbent')
    if state['state'] in ('optimal','infeasible') and frontier:
        raise ValueError('persisted source completion contradicts remaining search')
