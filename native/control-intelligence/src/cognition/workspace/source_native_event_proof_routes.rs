//! Exact event proof routing in one conditional source world. An event
//! occurrence is not a warrant to union arguments from different semantic
//! frame assignments. Preserve the producer's original attribution anchor
//! or shared immutable projected-event evidence.
use super::*;

pub(super) type RouteKey=(String,String);
#[derive(Default)]
pub(super) struct Route{
    pub premises:BTreeSet<String>,
    pub arguments:BTreeSet<String>,
    pub predicates:BTreeSet<String>,
    pub bindings:BTreeSet<(String,String,bool)>,
    pub meanings:BTreeSet<(String,bool)>
}
#[derive(Default)]
pub(super) struct Routes{
    pub routes:BTreeMap<RouteKey,Route>,
    pub by_seed:BTreeMap<String,RouteKey>,
    pub by_event:BTreeMap<String,BTreeSet<RouteKey>>
}
fn event_atom(a:&Atom)->Option<&str>{
    if a.predicate=="event_relation"&&a.arguments.len()==2||a.predicate=="event_argument"&&a.arguments.len()==3 {a.arguments[0].as_str()}else{None}
}
pub(super) fn route_identity(a:&Atom,w:&Value)->Option<RouteKey>{
    let event=event_atom(a)?;
    let w=&w["actualCanonicalSceneWitness"];
    if !w.is_object(){return None;}
    // An attributed frame's event identity includes its original source
    // statement and exact selected h anchor. Role-specific and lexical
    // evidence retain the same explicit anchor, not merely a matching name.
    let route=if let Some(anchor)=w["actualAnchorSemanticHypothesisId"].as_str(){
        let named=w["actualConditionalSourceSemanticEventId"].as_str().or_else(||w["actualOriginalEventFrame"].as_str());
        if named!=Some(event){return None;}
        fingerprint(&(event,"original-attributed-event-anchor",anchor))
    }else{
        // Independently mapped/held functional event producers send the
        // *same immutable complete mapping witness* for every predicate
        // and role. Unknown producer forms remain separate proof routes.
        fingerprint(&(event,"exact-shared-source-event-frame-witness",w))
    };
    Some((event.into(),route))
}
impl Routes{
    pub(super) fn acquire(seeds:&BTreeMap<String,(Fact,Value)>)->Self{
        let mut out=Self::default();
        for (id,(fact,w)) in seeds{
            if w["notAdmittedWorldFact"]!=true||w["actualSourceFactReferences"].as_array().is_none_or(Vec::is_empty){continue;}
            let Some(key)=route_identity(&fact.atom,w)else{continue;};
            let r=out.routes.entry(key.clone()).or_default();r.premises.insert(id.clone());
            if fact.atom.predicate=="event_argument"{
                let (Some(name),Some(target))=(fact.atom.arguments[1].as_str(),fact.atom.arguments[2].as_str())else{continue;};
                r.arguments.insert(id.clone());r.bindings.insert((name.into(),target.into(),fact.atom.negative));
            }else if let Some(pred)=fact.atom.arguments[1].as_str(){
                r.predicates.insert(id.clone());r.meanings.insert((pred.into(),fact.atom.negative));
            }
            out.by_seed.insert(id.clone(),key.clone());out.by_event.entry(key.0.clone()).or_default().insert(key);
        }out
    }
    pub(super) fn events_in(&self,a:&Atom)->BTreeSet<String>{
        let mut out=BTreeSet::new();let mut queue=a.arguments.iter().collect::<Vec<_>>();
        while let Some(v)=queue.pop(){match v{Value::String(id)=>{if self.by_event.contains_key(id){out.insert(id.clone());}},Value::Array(a)=>queue.extend(a),Value::Object(o)=>queue.extend(o.values()),_=>{}}}out
    }
    pub(super) fn selected(&self,ids:impl IntoIterator<Item=String>)->BTreeMap<String,BTreeSet<RouteKey>>{
        let mut out=BTreeMap::<String,BTreeSet<RouteKey>>::new();
        for id in ids{if let Some(k)=self.by_seed.get(&id){out.entry(k.0.clone()).or_default().insert(k.clone());}}
        out
    }
    pub(super) fn keys_for<'a>(&'a self,event:&str,explicit:&'a BTreeMap<String,BTreeSet<RouteKey>>)->Option<&'a BTreeSet<RouteKey>>{
        explicit.get(event).or_else(||self.by_event.get(event))
    }
    pub(super) fn coherent(&self,keys:&BTreeSet<RouteKey>)->bool{
        let mut rows=keys.iter().filter_map(|k|self.routes.get(k));let Some(first)=rows.next()else{return false;};
        let mut meanings=first.meanings.clone();
        for r in rows{
            if r.bindings!=first.bindings{return false;}
            if r.meanings.iter().any(|(p,n)|meanings.contains(&(p.clone(),!*n))){return false;}
            meanings.extend(r.meanings.clone());
        }
        true
    }
    // When no exact route is selected in a proof, only roles common to
    // every remaining event interpretation can be contextual references.
    // They never upgrade an unresolved event frame into a complete one.
    pub(super) fn invariant_roles(&self,keys:&BTreeSet<RouteKey>)->BTreeSet<String>{
        let mut groups=keys.iter().filter_map(|k|self.routes.get(k)).map(|r|r.bindings.clone());
        let Some(mut out)=groups.next()else{return BTreeSet::new();};
        for r in groups{out.retain(|v|r.contains(v));}
        out.into_iter().map(|(_,target,_)|target).collect()
    }
    pub(super) fn receipt(&self,key:&RouteKey)->Value{
        let Some(r)=self.routes.get(key)else{return Value::Null;};
        json!({"actualOriginalSourceSemanticEventId":key.0,"actualOriginalEventFrameProofRouteId":key.1,
            "actualOriginalSourceEventFramePremiseIds":r.premises,"actualOriginalSourceEventArgumentPremiseIds":r.arguments,
            "actualOriginalSourceEventPredicatePremiseIds":r.predicates,
            "actualOriginalSourceEventRoleBindings":r.bindings,"actualOriginalSourceEventPredicateAlternatives":r.meanings,
            "actualRoleAssignmentsNotMergedAcrossSourceProofRoutes":true})
    }
}
