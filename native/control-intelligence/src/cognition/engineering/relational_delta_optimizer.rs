//! Derive a semi-naive recursive implementation from the original relational
//! rule dependency structure. Every recursive join variant consumes at least
//! one newly derived tuple; lower strata never change during saturation.
use super::*;
fn rec(fields:BTreeMap<String,Value>)->Value{json!({"op":"record","fields":fields})}
fn fields(spec:&Spec,old:Value,changed:&str,replacement:Value)->Value{rec(spec.relations.keys().map(|name|(name.clone(),if name==changed{replacement.clone()}else{g(old.clone(),name)})).collect())}
fn empty(spec:&Spec)->Value{rec(spec.relations.keys().map(|name|(name.clone(),c(json!([])))).collect())}
fn difference(spec:&Spec,new:Value,old:Value,level:usize)->Value{
 rec(spec.relations.iter().map(|(name,r)|(name.clone(),if !r.input&&spec.strata[name]==level{
  filter(g(new.clone(),name),"delta_fact",cmp("eq",cmp("in",v("delta_fact"),g(old.clone(),name)),c(json!(false))))
 }else{c(json!([]))})).collect())
}
fn active(spec:&Spec,delta:Value,level:usize)->Value{
 json!({"op":"or","items":spec.relations.iter().filter(|(name,r)|!r.input&&spec.strata[*name]==level).map(|(name,_)|cmp("gt",len(g(delta.clone(),name)),c(json!(0)))).collect::<Vec<_>>()})
}
pub(super) fn build_optimized(spec:&Spec)->Result<(Value,Value),String>{
 let mut functions=BTreeMap::new();let mut initial=BTreeMap::new();let mut domain=c(json!(0));
 for(name,r)in &spec.relations{if r.input{let input=json!({"op":"input","path":format!("/problem/{name}")});initial.insert(name.clone(),union(c(json!([])),input.clone(),"original_row","unique_rows"));domain=json!({"op":"integer","operator":"add","args":[domain,{"op":"integer","operator":"mul","args":[len(input),c(json!(r.fields.len()))]}]});}else{initial.insert(name.clone(),c(json!([])));}}
 let mut current=rec(initial);let mut proof=vec![];let max=spec.strata.values().copied().max().unwrap_or(0);
 for level in 0..=max{
  let rules=spec.rules.iter().enumerate().filter(|(_,r)|spec.strata[&r.head.relation]==level).collect::<Vec<_>>();if rules.is_empty(){continue;}
  let mut seed=v("facts");let mut next=v("facts");let mut variants=0usize;let mut seeds=0usize;
  for(i,rule)in rules{
   let pivots=rule.positive.iter().enumerate().filter(|(_,a)|!spec.relations[&a.relation].input&&spec.strata[&a.relation]==level).map(|(i,_)|i).collect::<Vec<_>>();
   if pivots.is_empty(){
    seeds+=1;let name=format!("seed_rule_{i}");functions.insert(name.clone(),json!({"parameters":["facts"],"body":compile_rule(spec,rule)}));
    let local=format!("seed_facts_{i}");let old=v(&local);let fresh=call(&name,vec![v("facts")]);let merged=union(g(old.clone(),&rule.head.relation),fresh,"derived_row","relation_set");seed=letv(&local,seed,fields(spec,old,&rule.head.relation,merged));
   }else{for pivot in pivots{
    variants+=1;let name=format!("delta_rule_{i}_{pivot}");functions.insert(name.clone(),json!({"parameters":["facts","delta"],"body":compile_rule_delta(spec,rule,Some(pivot))}));
    let local=format!("delta_facts_{i}_{pivot}");let old=v(&local);let fresh=call(&name,vec![v("facts"),v("delta")]);let merged=union(g(old.clone(),&rule.head.relation),fresh,"derived_row","relation_set");next=letv(&local,next,fields(spec,old,&rule.head.relation,merged));
   }}
  }
  let seed_fn=format!("seed_stratum_{level}");functions.insert(seed_fn.clone(),json!({"parameters":["facts"],"body":seed}));
  let original=v(&format!("base_{level}"));let seeded=v(&format!("seeded_{level}"));
  let initial=letv(&format!("base_{level}"),current,letv(&format!("seeded_{level}"),call(&seed_fn,vec![original.clone()]),json!({"op":"record","fields":{"facts":seeded,"delta":difference(spec,v(&format!("seeded_{level}")),original,level)}})));
  let apply=format!("delta_stratum_{level}");functions.insert(apply.clone(),json!({"parameters":["facts","delta"],"body":next}));
  if variants==0{current=g(initial,"facts");proof.push(json!({"stratum":level,"seedRules":seeds,"deltaVariants":0,"nonrecursiveSaturationEliminated":true}));continue;}
  let mut maximum=c(json!(1));for(name,r)in &spec.relations{if !r.input&&spec.strata[name]==level{let mut n=c(json!(1));for _ in &r.fields{n=json!({"op":"integer","operator":"mul","args":[n,v("domain_count")]});}maximum=json!({"op":"integer","operator":"add","args":[maximum,n]});}}
  let old=g(v("iterative"),"facts");let delta=g(v("iterative"),"delta");let updated=call(&apply,vec![old.clone(),delta.clone()]);
  let body=letv("next_facts",updated,json!({"op":"record","fields":{"facts":v("next_facts"),"delta":difference(spec,v("next_facts"),old,level)}}));
  let iter=json!({"op":"iterate","stateName":"iterative","indexName":"round","initial":initial,"maximum":maximum,"condition":active(spec,delta,level),"body":body});
  let name=format!("delta_saturation_{level}");current=letv(&name,iter,json!({"op":"assert","condition":g(v(&name),"complete"),"code":"E_RELATIONAL_DELTA_NOT_REACHED","value":g(g(v(&name),"state"),"facts")}));
  proof.push(json!({"stratum":level,"seedRules":seeds,"deltaVariants":variants,"eachVariantReadsNewFact":true,"lowerStrataStable":true}));
 }
 let output=letv("final_facts",current,rec(spec.returns.iter().map(|name|(name.clone(),g(v("final_facts"),name))).collect()));
 let p=program(letv("domain_count",domain,output),&functions);analysis::pure_closed(&p)?;Ok((p,json!({"strategy":"semi-naive source dependency delta inference","strata":proof,"algorithmSpecifiedByOriginal":false,"actualSelectionRequiresIndependentContractEquality":true})))
}
