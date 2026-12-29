//! Goal-conditioned communication planning over exact source claims.
//!
//! The explanation engine already has interpreted native source predicates and
//! witnesses. The response should not present them as a table of epistemic
//! categories. Select an actual answer, preserve its ordered participants,
//! connect its evidence, and explicitly contrast competing interpretations.
use super::*;
use std::cell::RefCell;
#[path="source_native_referential_individuation.rs"]mod individuation;

fn norm(v:&str)->String{words(v).join(" ")}
fn bounded_name(v:&str)->bool{
    !v.trim().is_empty() && v.chars().count()<=160 && !v.contains(['\n','\r'])
}
#[derive(Default)]
struct Referent {
    original:BTreeSet<String>,
    selected:BTreeMap<String,BTreeSet<String>>,
}
pub(super) struct Lexicon{roles:BTreeMap<String,Referent>,worlds:BTreeSet<String>,references:individuation::Index,reference_cache:RefCell<(u64,BTreeMap<(String,BTreeSet<String>,bool),(String,Value)>)>,reference_memory:u64}
impl Lexicon{
    pub(super) fn acquire(scene:&Value,participants:&BTreeSet<String>,worlds:&BTreeSet<String>,work:&mut u64,memory:u64,c:&AtomicBool)->Result<Self,String>{
        let mut roles=BTreeMap::<String,Referent>::new();let mut complete=true;let mut bytes=0u64;
        let original_names=|o:&Value|o["sourceCues"].as_array().into_iter().flatten().filter_map(|c|{
            let name=c["text"].as_str().filter(|v|bounded_name(v))?;
            (crate::cognition::workspace::visual_context_graph::source_identity_cue_can_name(o,c)&&c["sourceFacts"].as_array().is_some_and(|x|!x.is_empty())&&
                c["authority"].as_str().is_some_and(|a|!["hypothesis","conditional","candidate","model","prior"].iter().any(|s|a.contains(s)))).then(||name.to_owned())
        }).collect::<BTreeSet<_>>();
        let mut wanted=BTreeSet::<String>::new();
        // Always preserve actual participants. The additional inventory is
        // source referent competition, not permission to promote every
        // observer label to a new visual subject.
        for id in participants{
            if c.load(Ordering::Acquire){return Err("E_CANCELLED: native source referent inventory".into());}
            let o=&scene["occurrences"][id];if !valid(o){continue;}
            let names=original_names(o);wanted.extend(names.iter().map(|n|individuation::name_key(n)));
            roles.entry(id.clone()).or_default().original=names;
        }
        let candidates=scene["conceptCandidates"].as_array().into_iter().flatten()
            .filter_map(|row|row["id"].as_str().map(|id|(id,row))).collect::<BTreeMap<_,_>>();
        // Acquire all actual participant names before inspecting the other
        // roles, so the complete matching-only candidate inventory needs
        // no large temporary table and does not exhaust effort on unrelated
        // source labels.
        let assignments=||scene["actualJointSceneInference"]["actualCompetingWholeSceneInterpretations"].as_array().into_iter().flatten().filter_map(move |w|{
            let wid=w["conditionalSceneInterpretationId"].as_str().filter(|v|worlds.contains(*v))?;Some((wid,w))
        }).flat_map(|(wid,w)|w["actualRoleAssignments"].as_array().into_iter().flatten().filter_map(move |r|{
            Some((wid,r["actualSourceOccurrenceId"].as_str()?,r["conditionalChosenSourceRoleCandidateId"].as_str()?))
        }));
        for (wid,id,cid) in assignments().filter(|(_,id,_)|participants.contains(*id)){
            let Some(candidate)=candidates.get(cid)else{continue;};let Some(name)=candidate["phrase"].as_str().filter(|v|bounded_name(v))else{continue;};
            if !valid(&scene["occurrences"][id])||candidate["occurrence"]!=id||candidate["sourceFacts"].as_array().is_none_or(Vec::is_empty){continue;}
            wanted.insert(individuation::name_key(name));roles.entry(id.into()).or_default().selected.entry(wid.into()).or_default().insert(name.into());
        }
        for (wid,id,cid) in assignments().filter(|(_,id,_)|!participants.contains(*id)){
            if c.load(Ordering::Acquire){return Err("E_CANCELLED: native source referent alternatives".into());}
            let Some(candidate)=candidates.get(cid)else{continue;};let Some(name)=candidate["phrase"].as_str().filter(|v|bounded_name(v)&&wanted.contains(&individuation::name_key(v)))else{continue;};
            if !valid(&scene["occurrences"][id])||candidate["occurrence"]!=id||candidate["sourceFacts"].as_array().is_none_or(Vec::is_empty){continue;}
            if *work==0{complete=false;continue;}*work-=1;
            let size=(id.len()+wid.len()+name.len())as u64+64;if bytes.saturating_add(size)>memory/4{complete=false;continue;}bytes+=size;
            roles.entry(id.into()).or_default().selected.entry(wid.into()).or_default().insert(name.into());
        }
        // Competing exact source labels elsewhere in the current scene or
        // active source interpretation must participate in disambiguation.
        // Leave resource-deferred referents explicitly unresolved.
        for(id,o)in scene["occurrences"].as_object().into_iter().flatten(){
            if participants.contains(id)||!valid(o){continue;}
            if c.load(Ordering::Acquire){return Err("E_CANCELLED: native source referent alternatives".into());}
            let names=original_names(o).into_iter().filter(|n|wanted.contains(&individuation::name_key(n))).collect::<BTreeSet<_>>();
            if names.is_empty(){continue;}if *work==0{complete=false;continue;}*work-=1;
            let size=names.iter().map(|n|n.len()as u64+64).sum::<u64>().saturating_add(id.len()as u64+128);
            if bytes.saturating_add(size)>memory/3{complete=false;continue;}bytes+=size;
            roles.entry(id.clone()).or_default().original=names;
        }
        let references=individuation::Index::build(scene,&roles,participants,worlds,complete,work,memory.saturating_sub(bytes),c)?;
        Ok(Self{roles,worlds:worlds.clone(),references,reference_cache:RefCell::new((0,BTreeMap::new())),reference_memory:memory/4})
    }
    fn names(&self,id:&str,worlds:&BTreeSet<String>)->(BTreeSet<String>,BTreeSet<String>,bool){
        let Some(r)=self.roles.get(id)else{return(BTreeSet::new(),BTreeSet::new(),false);};
        let scope=if worlds.is_empty(){&self.worlds}else{worlds};
        let selected=scope.iter().filter_map(|w|r.selected.get(w)).flatten().cloned().collect::<BTreeSet<_>>();
        let complete=!scope.is_empty()&&scope.iter().all(|w|r.selected.get(w).is_some_and(|x|!x.is_empty()));
        (r.original.clone(),selected,complete)
    }
    fn base_reference(&self,scene:&Value,id:&str,worlds:&BTreeSet<String>)->(String,Option<String>){
        let (original,selected,complete)=self.names(id,worlds);
        if original.len()==1{let n=original.first().cloned().unwrap_or_default();return (n.clone(),Some(n));}
        let anchor=role_text(scene,id);
        if selected.len()==1&&complete{let name=selected.first().cloned().unwrap_or_default();return (format!("the source region interpreted as {name}"),Some(name));}
        if selected.len()>1{
            let alternatives=selected.iter().take(3).cloned().collect::<Vec<_>>().join(" or ");
            return (format!("{anchor} (possibly {alternatives}{})",if selected.len()>3{" or another role"}else{""}),None);
        }
        (anchor,None)
    }
    fn reference_description(&self,scene:&Value,id:&str,worlds:&BTreeSet<String>,raw:bool)->(String,Value){
        let key=(id.into(),worlds.clone(),raw);if let Some(v)=self.reference_cache.borrow().1.get(&key){return v.clone();}
        let(base,name)=self.base_reference(scene,id,worlds);let v=self.references.describe(scene,id,&base,name.as_deref(),worlds,&self.roles,raw);
        let size=crate::cognition::engineering::resident_bytes(&v.1).unwrap_or(u64::MAX).saturating_mul(2).saturating_add(v.0.len()as u64);
        let mut cache=self.reference_cache.borrow_mut();if cache.0.saturating_add(size)<=self.reference_memory{cache.0+=size;cache.1.insert(key,v.clone());}v
    }
    pub(super) fn reference_evidence(&self,scene:&Value,id:&str,worlds:&BTreeSet<String>,raw:bool)->Value{self.reference_description(scene,id,worlds,raw).1}
    pub(super) fn reference(&self,scene:&Value,id:&str,worlds:&BTreeSet<String>)->String{self.reference_description(scene,id,worlds,false).0}
    fn fit_name(&self,scene:&Value,id:&str,expected:&str,worlds:&BTreeSet<String>)->FitName{
        let (original,selected,complete)=self.names(id,worlds);
        let matching=original.iter().filter(|name|individuation::same_name(name,expected)).collect::<Vec<_>>();
        let selected_match=selected.iter().any(|name|individuation::same_name(name,expected));
        if !matching.is_empty()||selected_match{
            // The label may be source-exact but the referenced occurrence
            // still ambiguous. Only exact same-projection witnesses or
            // qualified current original recurrence exclude alternatives.
            let ambiguity=self.references.ambiguity(scene,id,expected,worlds);
            if ambiguity>=2{return FitName::Ambiguous;}
            if !matching.is_empty(){if original.len()!=1{return FitName::Ambiguous;}
                return if ambiguity==0&&individuation::exact_name_match(matching[0],expected){FitName::Exact}else{FitName::Conditional};}
            return if selected.len()==1&&complete{FitName::Conditional}else{FitName::Ambiguous};
        }
        if original.len()==1||complete&&!selected.is_empty(){FitName::Mismatch}else{FitName::Unknown}
    }
    pub(super) fn realize_atom(&self,scene:&Value,a:&Value,worlds:&BTreeSet<String>,self_class:bool)->Value{
        // References recur by exact occurrence ID, not by sharing an
        // identical displayed label. A class claim must not name its subject
        // with that same candidate class, making the utterance tautological.
        fn substitute(lex:&Lexicon,scene:&Value,v:&mut Value,worlds:&BTreeSet<String>,raw:bool){
            if crate::cognition::semantic::variable(v).is_some(){return;}
            if let Some(id)=v.as_str().filter(|id|valid(&scene["occurrences"][*id])){
                *v=json!(if raw{lex.reference_description(scene,id,worlds,true).0}else{lex.reference(scene,id,worlds)});
            }else if let Some(a)=v.as_array_mut(){for x in a{substitute(lex,scene,x,worlds,false);}}
            else if let Some(o)=v.as_object_mut(){for x in o.values_mut(){substitute(lex,scene,x,worlds,false);}}
        }
        let mut out=a.clone();
        if let Some(args)=out["arguments"].as_array_mut(){
            for(i,v)in args.iter_mut().enumerate(){substitute(self,scene,v,worlds,self_class&&i==0);}
        }
        out
    }
}
enum FitName{Exact,Conditional,Ambiguous,Unknown,Mismatch}
#[derive(Default,Clone)]
pub(super) struct Fit{
    exact:usize, conditional:usize, unresolved:usize, mismatch:usize,
    query:Option<usize>, same_polarity:bool, variables:BTreeMap<String,Value>,
}
impl Fit{
    pub(super) fn kind(&self)->u8{
        if self.query.is_none()||self.mismatch>0{0}
        else if self.unresolved>0{1}
        else if self.conditional>0{2}
        else{3}
    }
    pub(super) fn is_exact(&self)->bool{self.kind()>=2}
    pub(super) fn goal_ordinal(&self)->Option<usize>{self.query}
    pub(super) fn receipt(&self)->Value{
        json!({"actualOriginalNativeGoalAtomOrdinal":self.query,
            "actualExactGroundedArgumentCount":self.exact,
            "actualConditionalGroundedArgumentCount":self.conditional,
            "actualUnresolvedGoalArgumentCount":self.unresolved,
            "actualIncompatibleGoalArgumentCount":self.mismatch,
            "actualGoalPolarityMatches":self.same_polarity,
            "actualOriginalNativeGoalVariableBindings":self.variables,
            "actualNativeGoalSemanticFit":self.kind()})
    }
}
fn compare(scene:&Value,lex:&Lexicon,q:&Value,v:&Value,worlds:&BTreeSet<String>,fit:&mut Fit){
    if let Some(name)=crate::cognition::semantic::variable(q){
        if let Some(previous)=fit.variables.get(name){if previous!=v{fit.mismatch+=1;}}
        else{fit.variables.insert(name.into(),v.clone());}
        return;
    }
    if q==v{fit.exact+=1;return;}
    if let (Some(a),Some(b))=(q.as_array(),v.as_array()){
        if a.len()!=b.len(){fit.mismatch+=1;return;}
        for(x,y)in a.iter().zip(b){compare(scene,lex,x,y,worlds,fit);}
        return;
    }
    if let (Some(a),Some(b))=(q.as_object(),v.as_object()){
        if a.len()!=b.len(){fit.mismatch+=1;return;}
        for(k,x)in a{if let Some(y)=b.get(k){compare(scene,lex,x,y,worlds,fit);}else{fit.mismatch+=1;}}
        return;
    }
    let(Some(a),Some(b))=(q.as_str(),v.as_str())else{fit.mismatch+=1;return;};
    if valid(&scene["occurrences"][b]){
        match lex.fit_name(scene,b,a,worlds){
            FitName::Exact=>fit.exact+=1,
            FitName::Conditional=>fit.conditional+=1,
            FitName::Unknown|FitName::Ambiguous=>fit.unresolved+=1,
            FitName::Mismatch=>fit.mismatch+=1,
        }
    }else if individuation::same_name(a,b){if individuation::exact_name_match(a,b){fit.exact+=1;}else{fit.conditional+=1;}}
    else if a.starts_with("event:")&&b.starts_with("source-semantic-event:"){fit.unresolved+=1;}
    else{fit.mismatch+=1;}
}
fn oriented_arguments(q:&Value,a:&Value)->Option<Vec<Value>>{
    let p=q["predicate"].as_str()?;
    let actual=a["predicate"].as_str()?;
    let mut args=a["arguments"].as_array()?.clone();
    if p==actual{return Some(args);}
    // The following are algebraic inverses of existing source geometry and
    // native instance/type predicates, not guessed lexical equivalence.
    if args.len()==2&&matches!((p,actual),
        ("right_of","left_of")|("left_of","right_of")|
        ("below","above")|("above","below")|
        ("inside","source_contains")|("inside","contains")|
        ("contains","inside")|("after","source_before")|("after","before")|("before","after")){
        args.swap(0,1);return Some(args);
    }
    if matches!((p,actual),("contains","source_contains")|("before","source_before")|("type","instance_of")|("instance_of","type")){return Some(args);}
    None
}
pub(super) fn fits(scene:&Value,lex:&Lexicon,cl:&Clause,m:&Move)->Vec<Fit>{
    let goals=cl.native["atoms"].as_array().map(Vec::as_slice).unwrap_or(&[]);
    let mut actual=vec![m.atom.clone()];
    if let Some(frame)=&m.event_frame{
        let e=&frame["actualOriginalSourceEventIdentity"];
        for v in frame["actualConditionalOriginalEventArgumentPremises"].as_array().into_iter().flatten(){
            if valid(&scene["occurrences"][v["actualOriginalSourceOccurrenceId"].as_str().unwrap_or("")]){
                actual.push(atom("event_argument",vec![e.clone(),v["actualOriginalNativeRole"].clone(),v["actualOriginalSourceOccurrenceId"].clone()],v["actualOriginalRoleNegativePolarity"]==true));
            }
        }
        // Tense and grammatical form are actual source-scoped premises, not
        // extra facts inferred by the surface writer.
        for v in frame["actualOriginalSourceEventContextPremises"].as_array().into_iter().flatten(){
            let a=&v["actualOriginalCurrentGoalSourcePremise"]["actualConditionalInferredAtom"];
            if a["arguments"][0]==*e&&a["predicate"].is_string(){actual.push(a.clone());}
        }
    }
    let mut out=vec![];
    for(i,q)in goals.iter().enumerate(){
        for a in &actual{
            let Some(args)=oriented_arguments(q,a)else{continue;};
            let Some(wanted)=q["arguments"].as_array().filter(|xs|!xs.is_empty()&&xs.len()==args.len())else{continue;};
            let mut fit=Fit{query:Some(i),same_polarity:q["negative"]==a["negative"],..Fit::default()};
            for(x,y)in wanted.iter().zip(args.iter()){compare(scene,lex,x,y,&m.worlds,&mut fit);}
            out.push(fit);
        }
    }
    // A native event reference in the user's objective and an original
    // source-semantic event have distinct identities. They may be linked
    // conditionally only when all native event obligations belonging to
    // that original reference have a compatible predicate/role match in
    // this same event frame; the wording alone is not sufficient.
    if m.event_frame.is_some(){
        let mut groups=BTreeMap::<String,Vec<usize>>::new();
        for(i,q)in goals.iter().enumerate(){
            if !q["predicate"].as_str().is_some_and(|p|p.starts_with("event_")){continue;}
            if let Some(event)=q["arguments"][0].as_str().filter(|x|x.starts_with("event:")){groups.entry(event.into()).or_default().push(i);}
        }
        for ids in groups.values(){
            if !ids.iter().any(|i|goals[*i]["predicate"]=="event_relation")||
                !ids.iter().any(|i|goals[*i]["predicate"]=="event_argument"){continue;}
            if ids.iter().all(|i|out.iter().any(|f|f.query==Some(*i)&&f.mismatch==0&&f.unresolved==1&&f.same_polarity)){
                for f in out.iter_mut().filter(|f|f.query.is_some_and(|i|ids.contains(&i))&&f.mismatch==0&&f.unresolved==1){
                    f.unresolved=0;f.conditional+=1;
                }
            }
        }
    }
    out
}
pub(super) fn best(fits:&[Fit])->Fit{
    fits.iter().max_by_key(|f|(f.kind(),f.same_polarity,f.exact,f.conditional)).cloned().unwrap_or_default()
}
fn atom_key(a:&Value,ignore_polarity:bool)->String{
    digest(&json!([a["predicate"],a["arguments"],if ignore_polarity{Value::Null}else{a["negative"].clone()}]))
}
fn authority(kind:&str)->u8{match kind{
    "measured"=>9,"attributed"=>8,"independent-native-inference"=>7,
    "native-source-event"|"native-source-premise"=>6,
    "native-source-projected-event"=>5,"learned-candidate"=>4,
    "semantic-candidate"=>3,"structural-candidate"=>2,"modal-attributed"=>1,_=>0}}
fn comparable(a:&Move,b:&Move)->bool{a.worlds.is_empty()||b.worlds.is_empty()||!a.worlds.is_disjoint(&b.worlds)}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(super) enum Connection{Answer,Premise,Contrast,Alternative,Context,Overview,Duplicate}
impl Connection{pub(super) fn label(self)->&'static str{match self{
    Self::Answer=>"goal-answer",Self::Premise=>"actual-inference-premise",
    Self::Contrast=>"explicit-opposing-source-polarity",
    Self::Alternative=>"distinct-conditional-interpretation",
    Self::Context=>"connected-source-context",Self::Overview=>"source-overview",
    Self::Duplicate=>"same-source-claim-repeated-by-another-proof"}}}
pub(super) struct PlanItem{pub index:usize,pub connection:Connection}
/// Choose the main answer from exact grounded goal structure, then actual
/// dependencies, signed counterevidence and alternative worlds. A connected
/// context detail is not automatically a cause of the preceding conclusion.
pub(super) fn plan(moves:&[&Move], fit:&[Vec<Fit>],focus:&BTreeSet<String>,relevant:&BTreeSet<String>,cl:&Clause,remaining:&mut u64,c:&AtomicBool)->Result<Vec<PlanItem>,String>{
    let mut waiting=(0..moves.len()).collect::<BTreeSet<_>>();
    let mut output:Vec<PlanItem>=vec![];
    let keys=moves.iter().map(|m|(atom_key(&m.atom,false),atom_key(&m.atom,true))).collect::<Vec<_>>();
    let best_fits=fit.iter().map(|f|best(f)).collect::<Vec<_>>();
    let static_ranks=moves.iter().enumerate().map(|(i,m)|{
        let f=&best_fits[i];
        (f.kind(),f.same_polarity,m.roles.intersection(focus).count(),m.roles.intersection(relevant).count(),
            (cl.qualified.contains_key(&Need::Semantics)||cl.qualified.contains_key(&Need::Overview)||cl.qualified.contains_key(&Need::Consequence))&&
               matches!(m.kind,"attributed"|"independent-native-inference"|"native-source-event"|"native-source-projected-event"|"semantic-candidate"),
            authority(m.kind),if cl.qualified.contains_key(&Need::Consequence){m.support.len()}else{0})
    }).collect::<Vec<_>>();
    let mut claims=BTreeMap::<String,Vec<usize>>::new();
    let mut polarity=BTreeMap::<String,Vec<usize>>::new();
    let mut used_goals=BTreeMap::<usize,Vec<usize>>::new();
    let mut included_roles=BTreeSet::<String>::new();
    let mut wanted_premises=BTreeMap::<String,Vec<BTreeSet<String>>>::new();
    // Initial relevance sorting is cheap and ensures that already admitted
    // source meaning can still be presented after a resource-limited search.
    let mut fallback_order=(0..moves.len()).collect::<Vec<_>>();
    fallback_order.sort_by_key(|i|std::cmp::Reverse(static_ranks[*i]));
    let mut fallback_cursor=0usize;
    while !waiting.is_empty(){
        if c.load(Ordering::Acquire){return Err("E_CANCELLED: native source discourse planning".into());}
        let new_goal=|i:usize|best_fits[i].query.is_some_and(|q|!used_goals.contains_key(&q))&&best_fits[i].is_exact();
        let opposite=|i:usize|polarity.get(&keys[i].1).is_some_and(|v|v.iter().any(|j|moves[i].atom["negative"]!=moves[*j].atom["negative"]&&comparable(moves[i],moves[*j])));
        let alternative=|i:usize|polarity.get(&keys[i].1).is_some_and(|v|v.iter().any(|j|moves[i].atom["negative"]!=moves[*j].atom["negative"]&&!comparable(moves[i],moves[*j])))||
            best_fits[i].query.and_then(|q|used_goals.get(&q)).is_some_and(|list|best_fits[i].is_exact()&&list.iter().any(|j|!comparable(moves[i],moves[*j])));
        let premise=|i:usize|wanted_premises.get(&keys[i].0).is_some_and(|groups|groups.iter().any(|g|g.is_empty()||moves[i].worlds.is_empty()||!g.is_disjoint(&moves[i].worlds)));
        let i=if *remaining>=waiting.len()as u64 {
            *remaining-=waiting.len()as u64;
            let rank=|i:usize|(new_goal(i),opposite(i),alternative(i),premise(i),
                static_ranks[i],moves[i].roles.intersection(&included_roles).count());
            let Some(i)=waiting.iter().copied().max_by_key(|i|rank(*i))else{break;};i
        }else{
            while fallback_cursor<fallback_order.len()&&!waiting.contains(&fallback_order[fallback_cursor]){fallback_cursor+=1;}
            let Some(i)=fallback_order.get(fallback_cursor).copied()else{break;};fallback_cursor+=1;i
        };
        let m=moves[i];let f=&best_fits[i];
        let duplicate=claims.get(&keys[i].0).is_some_and(|rows|rows.iter().any(|j|moves[*j].worlds==m.worlds&&!m.counter&&!moves[*j].counter&&
            authority(moves[*j].kind)>=authority(m.kind)&&!(cl.qualified.contains_key(&Need::Consequence)&&!m.support.is_empty())));
        let connection=if duplicate{Connection::Duplicate}
            else if opposite(i){Connection::Contrast}
            else if alternative(i){Connection::Alternative}
            else if premise(i){Connection::Premise}
            else if new_goal(i){Connection::Answer}
            else if !included_roles.is_disjoint(&m.roles){Connection::Context}
            else{Connection::Overview};
        waiting.remove(&i);
        if !duplicate{
            claims.entry(keys[i].0.clone()).or_default().push(i);
            polarity.entry(keys[i].1.clone()).or_default().push(i);
            if f.is_exact(){if let Some(q)=f.query{used_goals.entry(q).or_default().push(i);}}
            included_roles.extend(m.roles.iter().cloned());
            for proof in &m.support{let ws=proof["actualNativeInferenceProofWorld"].as_str().map(|w|BTreeSet::from([w.to_owned()])).unwrap_or_default();for a in proof["actualNativePremiseAtoms"].as_array().into_iter().flatten(){wanted_premises.entry(atom_key(a,false)).or_default().push(ws.clone());}}
        }
        output.push(PlanItem{index:i,connection});
    }
    Ok(output)
}
