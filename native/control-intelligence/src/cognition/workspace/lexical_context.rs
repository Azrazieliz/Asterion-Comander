//! Contextual binding of structurally admitted but semantically unknown
//! lexical roles. Unify the whole partial atom conjunction against retained
//! attributed facts. These are possible references, not learned meanings.
use super::*;

#[derive(Clone,Debug,Serialize,Deserialize)]
struct Template {patterns:Vec<Value>,references:BTreeMap<String,Value>,
    #[serde(default,skip_serializing_if="is_false")] read_only:bool}
fn is_false(value:&bool)->bool{!*value}
#[derive(Clone,Debug,Serialize,Deserialize)]
struct Frame {pattern:usize,next_fact:usize,bindings:Bindings,supports:Vec<usize>}
#[derive(Clone,Debug,Serialize,Deserialize)]
struct Search {
    schema:String,knowledge_revision:String,templates:Vec<Template>,current:usize,stack:Vec<Frame>,
    candidates:Vec<Value>,seen:BTreeSet<String>,work:u64,digest:String,
}
fn abstract_reference(value:&Value,occupied:&mut BTreeSet<String>,names:&mut BTreeMap<String,String>,references:&mut BTreeMap<String,Value>)->Result<Value,String>{
    if value["kind"]=="unresolved-lexical-reference"{
        let identity=nonempty(value,"hypothesis")?;
        let name=if let Some(name)=names.get(&identity){name.clone()}else{
            let mut index=occupied.len();let selected=loop{let name=format!("_control_lexical_context_{index}");if occupied.insert(name.clone()){break name;}index+=1;};
            names.insert(identity,selected.clone());references.insert(selected.clone(),value.clone());selected
        };
        return Ok(json!({"var":name}));
    }
    match value{
        Value::Array(values)=>Ok(Value::Array(values.iter().map(|v|abstract_reference(v,occupied,names,references)).collect::<Result<Vec<_>,_>>()?)),
        Value::Object(object)=>Ok(Value::Object(object.iter().map(|(key,value)|Ok((key.clone(),abstract_reference(value,occupied,names,references)?))).collect::<Result<serde_json::Map<_,_>,String>>()?)),
        _=>Ok(value.clone()),
    }
}
fn next_base(s:&Interaction,index:Option<&semantic::BaseFactIndex>,pattern:&Value,bindings:&Bindings,at:usize)->Result<Option<usize>,String>{
    match index{Some(index)=>index.next(pattern,bindings,at),None=>Ok(s.knowledge.bases.get(at).map(|_|at))}
}
fn conflicts(s:&Interaction,index:Option<&semantic::BaseFactIndex>,atom:&Atom)->Result<bool,String>{
    let opposite=atom.opposite();let pattern=json!(opposite);let mut at=0;
    while let Some(i)=next_base(s,index,&pattern,&Bindings::new(),at)?{
        at=i+1;let other=&s.knowledge.bases[i];
        if other.valid.contains(s.time)&&other.atom==opposite&&!other.epistemic.conditional(){return Ok(true);}
    }
    Ok(false)
}
// An explicit, unconflicted attributed alias can resolve a written entity
// without learning that lexical form or treating it as command authority.
fn alias_support(s:&Interaction,index:Option<&semantic::BaseFactIndex>,surface:&str,candidate:&Value)->Result<Option<(BTreeSet<String>,Vec<String>)>,String>{
    let Some(target)=candidate.as_str()else{return Ok(None);};
    let mut targets=BTreeSet::new();let mut roots=BTreeSet::new();let mut ids=vec![];
    for negative in [false,true]{
        let pattern=json!({"predicate":"alias_of","arguments":[surface,{"var":"_alias_target"}],"negative":negative});
        let mut at=0;
        while let Some(i)=next_base(s,index,&pattern,&Bindings::new(),at)?{
            at=i+1;let fact=&s.knowledge.bases[i];
            if fact.epistemic.conditional()||!fact.valid.contains(s.time)||fact.atom.predicate!="alias_of"||
                fact.atom.arguments.len()!=2||fact.atom.arguments[0]!=surface||fact.atom.negative!=negative{continue;}
            let Some(name)=fact.atom.arguments[1].as_str()else{continue;};
            if negative{if name==target{return Ok(None);}}else{
                targets.insert(name.to_owned());
                if name==target{roots.extend(fact.sources.iter().cloned());ids.push(fact.id.clone());}
            }
        }
    }
    Ok((targets.len()==1&&targets.contains(target)&&!roots.is_empty()).then_some((roots,ids)))
}
impl Search{
    fn seal(&mut self)->Result<(),String>{self.digest.clear();self.digest=digest("control.interaction.lexical-context",&serde_json::to_value(&*self).map_err(|e|e.to_string())?)?;Ok(())}
    fn start(s:&Interaction,hypotheses:&Value)->Result<Self,String>{
        let mut templates=Vec::new();let mut unique=BTreeSet::new();
        for row in hypotheses.as_array().into_iter().flatten(){
            let meaning=&row["meaning"];
            if !matches!(meaning["act"].as_str(),Some("assert"|"query"|"goal"|"count-query"|"alternative-query")){continue;}
            let Some(atoms)=meaning["atoms"].as_array().filter(|v|!v.is_empty())else{continue;};
            let mut refs=BTreeMap::new();let mut names=BTreeMap::new();let mut occupied=semantic::variables(meaning);
            let patterns=atoms.iter().map(|atom|abstract_reference(&json!({"predicate":atom["predicate"],"arguments":atom.get("arguments").or_else(||atom.get("args")).cloned().unwrap_or(json!([])),"negative":atom["negative"].as_bool().unwrap_or(false)}),&mut occupied,&mut names,&mut refs)).collect::<Result<Vec<_>,_>>()?;
            let read_only=meaning["act"]=="query"&&atoms.iter().all(|atom|atom["predicate"].is_string());
            if !refs.is_empty()&&unique.insert(digest("control.interaction.lexical-context-template",&json!({"patterns":patterns,"references":refs,"readOnly":read_only}))?){templates.push(Template{patterns,references:refs,read_only});}
        }
        Ok(Self{schema:"asterion.control.lexical-context/1".into(),knowledge_revision:s.knowledge.revision.clone(),templates,current:0,stack:vec![],candidates:vec![],seen:BTreeSet::new(),work:0,digest:String::new()})
    }
    fn restore(s:&Interaction,value:&Value)->Result<Self,String>{
        let mut state:Self=decode(value,"lexical context cursor")?;let pin=state.digest.clone();state.seal()?;
        if pin!=state.digest||state.schema!="asterion.control.lexical-context/1"||state.knowledge_revision!=s.knowledge.revision||state.current>state.templates.len()||
            (state.current==0&&!state.stack.is_empty()){return Err("E_REVISION: lexical contextual evidence changed".into());}
        if let Some(template)=state.current.checked_sub(1).and_then(|i|state.templates.get(i)){
            if state.stack.iter().any(|frame|frame.pattern>template.patterns.len()||frame.next_fact>s.knowledge.bases.len()||frame.supports.len()!=frame.pattern||frame.supports.iter().any(|i|*i>=s.knowledge.bases.len())){return Err("E_CHECKPOINT: lexical context join cursor".into());}
        }
        Ok(state)
    }
    fn step(&mut self,s:&Interaction,index:Option<&semantic::BaseFactIndex>)->Result<bool,String>{
        if self.stack.is_empty(){
            if self.current>=self.templates.len(){return Ok(false);}
            self.current+=1;self.stack.push(Frame{pattern:0,next_fact:0,bindings:Bindings::new(),supports:vec![]});
        }else{
            let template=&self.templates[self.current-1];let mut frame=self.stack.pop().unwrap();
            if frame.pattern==template.patterns.len(){
                let mut references=Vec::new();
                for (name,original) in &template.references{
                    let candidate=semantic::substitute(&json!({"var":name}),&frame.bindings)?;
                    if semantic::variables(&candidate).is_empty(){references.push(json!({"surface":original["surface"],"category":original["category"],"hypothesis":original["hypothesis"],"candidateMeaning":candidate,"actualMeaningKnown":false}));}
                }
                if !references.is_empty(){
                    let facts=frame.supports.iter().map(|i|&s.knowledge.bases[*i]).collect::<Vec<_>>();
                    let sources=facts.iter().flat_map(|f|f.sources.iter().cloned()).collect::<BTreeSet<_>>();
                    let conditional=facts.iter().any(|f|f.epistemic.conditional());
                    let mut conflicting=false;
                    for fact in &facts{if conflicts(s,index,&fact.atom)?{conflicting=true;break;}}
                    let mut output=json!({"referenceCandidates":references,"sourceRoots":sources,"matchedFacts":facts.iter().map(|f|f.id.clone()).collect::<Vec<_>>(),
                        "conditionalContext":conditional,"conflictingContext":conflicting,"structuralCompatibilityOnly":true,"actualMeaningKnown":false});
                    // Exact written identities and explicitly attributed,
                    // unambiguous aliases may support separate conditional
                    // read-only queries. Never learn them by structural guess.
                    if template.read_only&&!conditional&&!conflicting&&references.len()==template.references.len(){
                        let mut exact=Bindings::new();let mut alias_roots=BTreeSet::new();let mut alias_ids=vec![];let mut resolved=true;
                        for (name,original) in &template.references{
                            let Some(surface)=original["surface"].as_str()else{resolved=false;break;};
                            let candidate=semantic::substitute(&json!({"var":name}),&frame.bindings)?;
                            if candidate.as_str()!=Some(surface){
                                if let Some((roots,ids))=alias_support(s,index,surface,&candidate)?{alias_roots.extend(roots);alias_ids.extend(ids);}
                                else{resolved=false;break;}
                            }
                            exact.insert(name.clone(),candidate);
                        }
                        if resolved{
                            let query=template.patterns.iter().map(|atom|semantic::substitute(atom,&exact)).collect::<Result<Vec<_>,_>>()?;
                            output["exactReferenceQuery"]=json!(query);
                            output["referenceAuthority"]=json!(if alias_roots.is_empty(){"exact-written-identifier"}else{"explicit-source-alias"});
                            if !alias_roots.is_empty(){
                                let mut all=sources.clone();all.extend(alias_roots);
                                output["sourceRoots"]=json!(all);output["aliasFactIds"]=json!(alias_ids);
                            }
                        }
                    }
                    if self.seen.insert(digest("control.interaction.lexical-context-candidate",&output)?){self.candidates.push(output);}
                }
            }else if let Some(slot)=next_base(s,index,&template.patterns[frame.pattern],&frame.bindings,frame.next_fact)?{
                let fact=&s.knowledge.bases[slot];frame.next_fact=slot+1;self.stack.push(frame.clone());
                if fact.valid.contains(s.time){let mut bindings=frame.bindings;
                    if semantic::unify(&template.patterns[frame.pattern],&json!(fact.atom),&mut bindings)?{
                        let mut supports=frame.supports;supports.push(slot);self.stack.push(Frame{pattern:frame.pattern+1,next_fact:0,bindings,supports});
                    }}
            }
        }
        self.work=self.work.checked_add(1).ok_or("E_RESOURCE: contextual role work counter")?;Ok(true)
    }
}
pub(super) fn start(s:&Interaction,hypotheses:&Value)->Result<Value,String>{let mut state=Search::start(s,hypotheses)?;state.seal()?;serde_json::to_value(state).map_err(|e|e.to_string())}
pub(super) fn advance(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<(),String>{
    let mut state=Search::restore(s,s.pending.as_ref().ok_or("E_CHECKPOINT: lexical context search missing")?)?;
    let work=grant["work"].as_u64().unwrap_or(10000);let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let before=state.work;
    let retained=(serde_json::to_vec(s).map_err(|e|e.to_string())?.len()as u64).saturating_mul(8);
    let available=memory.saturating_sub(retained.saturating_add((serde_json::to_vec(&state).map_err(|e|e.to_string())?.len()as u64).saturating_mul(8)));
    let index=semantic::BaseFactIndex::build(&s.knowledge.bases,available,cancel)?;
    let index_reservation=index.as_ref().map_or(0,semantic::BaseFactIndex::reservation);
    let mut blocker=Value::Null;
    while state.work-before<work{
        if cancel.load(Ordering::Acquire){blocker=json!({"kind":"interrupted"});break;}
        let resident=retained.saturating_add(index_reservation).saturating_add((serde_json::to_vec(&state).map_err(|e|e.to_string())?.len()as u64).saturating_mul(8));
        if resident>=memory{blocker=json!({"kind":"memory","minimumMemoryBytes":resident.saturating_add(1)});break;}
        if !state.step(s,index.as_ref())?{break;}
    }
    let complete=state.current==state.templates.len()&&state.stack.is_empty();
    experience(s,"language.contextual-role-binding",state.work-before,complete.then_some(false),Value::Null);
    if complete{
        s.capability_plans["contextualMeaningCandidates"]=json!(state.candidates);s.capability_plans["contextualMeaningSearchComplete"]=json!(true);
        s.capability_plans["contextualMeaningIsAcquired"]=json!(false);s.pending=None;
        let mut exact=BTreeMap::<String,(Value,BTreeSet<String>,BTreeSet<String>)>::new();
        for candidate in &state.candidates{
            if let Some(query)=candidate.get("exactReferenceQuery"){
                let entry=exact.entry(digest("control.interaction.exact-reference-query",query)?).or_insert((query.clone(),BTreeSet::new(),BTreeSet::new()));
                entry.1.extend(candidate["sourceRoots"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));
                if let Some(authority)=candidate["referenceAuthority"].as_str(){entry.2.insert(authority.to_owned());}
            }
        }
        if exact.len()==1{
            let (_, (query,roots,authorities))=exact.into_iter().next().unwrap();
            if !roots.is_empty(){
                s.meaning=json!({"act":"query","atoms":query,"composition":SOURCE_REFERENCE,"operandSources":roots});
                s.capability_plans["contextualExactReferenceInterpretation"]=json!({"state":"conditional-read-only","sourceRoots":roots,"lexicalMeaningAcquired":false,"actualMeaningKnown":false,"referenceAuthorities":authorities});
                s.phase="reason".into();s.blocker=Value::Null;return Ok(());
            }
        }
        reject(s,"linguistic-acquisition-required",json!({"learningObjectiveCount":s.answers["learningObjectiveCount"],"contextualCandidateCount":state.candidates.len(),"actualMeaningKnown":false}));
    }else{
        state.seal()?;s.pending=Some(serde_json::to_value(state).map_err(|e|e.to_string())?);s.blocker=if blocker.is_null(){json!({"kind":"renewable-work-grant"})}else{blocker};
    }
    Ok(())
}
