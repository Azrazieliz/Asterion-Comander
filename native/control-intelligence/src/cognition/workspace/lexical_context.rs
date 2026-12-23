//! Contextual binding of structurally admitted but semantically unknown
//! lexical roles. Unify the whole partial atom conjunction against retained
//! attributed facts. These are possible references, not learned meanings.
use super::*;
use sha2::{Digest,Sha256};

#[derive(Clone,Debug,Serialize,Deserialize)]
struct Template {patterns:Vec<Value>,references:BTreeMap<String,Value>,
    #[serde(default,skip_serializing_if="is_false")] read_only:bool,
    #[serde(default,skip_serializing_if="Option::is_none")] query_meaning:Option<Value>,
    #[serde(default,skip_serializing_if="Option::is_none")] goal_meaning:Option<Value>}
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
/// Exact spelling takes precedence. If the owner wrote a different
/// capitalization of an explicit source label, admit it only when the
/// whole case-folded label group is unambiguous. Never case-fold raw source
/// identifiers or silently override conflicting exact spellings.
fn alias_rows(s:&Interaction,index:Option<&semantic::BaseFactIndex>,surface:&str)->Result<Vec<usize>,String>{
    let exact=|label:&str|label==surface;
    let folded=surface.to_lowercase();
    for case_exact in [true,false]{
        let mut rows=Vec::new();
        for negative in [false,true]{
            let label=if case_exact{json!(surface)}else{json!({"var":"_alias_label"})};
            let pattern=json!({"predicate":"alias_of","arguments":[label,{"var":"_alias_target"}],"negative":negative});let mut at=0;
            while let Some(i)=next_base(s,index,&pattern,&Bindings::new(),at)?{
                at=i+1;let fact=&s.knowledge.bases[i];
                if fact.epistemic.conditional()||!fact.valid.contains(s.time)||fact.atom.predicate!="alias_of"||
                    fact.atom.arguments.len()!=2||fact.atom.negative!=negative{continue;}
                let Some(label)=fact.atom.arguments[0].as_str()else{continue;};
                if if case_exact{exact(label)}else{label.to_lowercase()==folded}{rows.push(i);}
            }
        }
        if !rows.is_empty(){return Ok(rows);}
    }Ok(vec![])
}
fn alias_support(s:&Interaction,index:Option<&semantic::BaseFactIndex>,surface:&str,candidate:&Value)->Result<Option<(BTreeSet<String>,Vec<String>)>,String>{
    let Some(target)=candidate.as_str()else{return Ok(None);};
    let mut targets=BTreeSet::new();let mut roots=BTreeSet::new();let mut ids=vec![];
    for i in alias_rows(s,index,surface)?{
        let fact=&s.knowledge.bases[i];let Some(name)=fact.atom.arguments[1].as_str()else{continue;};
        if fact.atom.negative{if name==target{return Ok(None);}}else{
            targets.insert(name.to_owned());
            if name==target{roots.extend(fact.sources.iter().cloned());ids.push(fact.id.clone());}
        }
    }
    Ok((targets.len()==1&&targets.contains(target)&&!roots.is_empty()).then_some((roots,ids)))
}
const CONFIRMED:&str="confirmedContextualReferences";
const CONFIRMED_SCHEMA:&str="asterion.control.owner-context-reference/1";
pub(super) fn confirmed_roots(s:&Interaction)->impl Iterator<Item=&str>{
    s.discourse[CONFIRMED].as_array().into_iter().flatten()
        .flat_map(|record|record["body"]["referenceSources"].as_array().into_iter().flatten().filter_map(Value::as_str))
}
/// Exact current original observations and transition evidence support the
/// selected reference; neither a newly guessed target nor a stale source can
/// stand in for the owner's earlier choice.
/// A conditional reading can be offered for one explicit, read-only
/// source question only when the exact hypothesis is currently admitted by
/// the reviewed source owner. Assumptions and historical unsupported rivals
/// cannot establish such a reference. Model provenance is not world truth.
fn reviewed_conditional_witness(s:&Interaction,fact:&Fact)->bool{
    if fact.epistemic!=Epistemic::Hypothesis{return false;}
    let current=s.evidence.roots().collect::<BTreeSet<_>>();
    let model=s.model["evidence"].as_array().into_iter().flatten().chain(s.model["sourceWorks"].as_array().into_iter().flatten())
        .filter_map(Value::as_str).collect::<BTreeSet<_>>();
    fact.sources.iter().any(|root|current.contains(root.as_str()))&&
        fact.sources.iter().all(|root|current.contains(root.as_str())||model.contains(root.as_str()))
}
fn current_reference_roots(s:&Interaction,choice:&Value,time:Option<i64>)->Result<Option<BTreeSet<String>>,String>{
    let facts=choice["matchedFacts"].as_array().ok_or("E_EVIDENCE: contextual reference support")?;
    let mut roots=BTreeSet::new();let conditional=choice["conditionalReadOnly"]==true;let mut conditional_witness=false;
    if conditional&&(choice["kind"]!="query"||choice["transitionPins"].as_array().is_some_and(|rows|!rows.is_empty())){return Ok(None);}
    for id in facts{
        let Some(witness)=s.knowledge.bases.iter().find(|f|id.as_str()==Some(f.id.as_str())&&f.valid.contains(time))else{return Ok(None);};
        if witness.epistemic.conditional(){
            if !conditional||!reviewed_conditional_witness(s,witness){return Ok(None);}
            conditional_witness=true;
        }
        roots.extend(witness.sources.iter().cloned());
    }
    if conditional!=conditional_witness{return Ok(None);}
    for pin in choice["transitionPins"].as_array().into_iter().flatten(){
        let mut current=false;
        for operator in &s.operators{
            if pin["operator"]==operator.id&&pin["digest"]==digest("control.contextual-transition-pin",&json!(operator))?&&pin["sources"]==json!(operator.sources){
                roots.extend(operator.sources.iter().cloned());current=true;break;}
        }
        if !current{return Ok(None);}
    }
    let expected:BTreeSet<String>=decode(&choice["sourceRoots"],"contextual reference roots")?;
    Ok((!roots.is_empty()&&roots==expected).then_some(roots))
}
/// Deleting a source must remove all dependent reference meanings, but
/// unrelated source withdrawal must not erase a separately validated owner
/// choice. Return only the exact independently surviving bindings, never
/// other prior dialogue text, pending choices, or cached answers.
pub(super) fn retained_confirmed_after_retraction(s:&Interaction,removed:&BTreeSet<String>)->Result<Value,String>{
    let mut retained=Vec::new();
    for record in s.discourse[CONFIRMED].as_array().into_iter().flatten(){
        let body=&record["body"];
        if body["schema"]!=CONFIRMED_SCHEMA||body["modelRevision"]!=s.model["revision"]||
            record["digest"]!=digest("control.owner-context-reference",body)?{continue;}
        let roots:BTreeSet<String>=decode(&body["referenceSources"],"owner contextual reference roots")?;
        if !roots.is_disjoint(removed){continue;}
        let Some(actual)=current_reference_roots(s,&body["evidence"],s.time)?else{continue;};
        if !actual.is_subset(&roots)||!roots.contains(body["ownerSelectionSource"].as_str().unwrap_or(""))||
            !roots.contains(body["originalSource"].as_str().unwrap_or("")){continue;}
        retained.push(record.clone());
    }
    Ok(if retained.is_empty(){Value::Null}else{json!({CONFIRMED:retained})})
}
fn remember_owner_references(s:&mut Interaction,choice:&Value,reference_sources:&BTreeSet<String>,original:&str)->Result<(),String>{
    let mut prior=s.discourse[CONFIRMED].as_array().cloned().unwrap_or_default();
    for reference in choice["references"].as_array().into_iter().flatten(){
        let (Some(surface),Some(value))=(reference["surface"].as_str(),reference["candidateMeaning"].as_str())else{continue;};
        let role=reference["semanticRole"].as_str().unwrap_or("reference");
        let entity=role=="reference"&&reference["category"]=="entity";
        let predicate=role=="predicate"&&choice["kind"]=="query"&&
            atoms(&choice["query"]).is_ok_and(|rows|rows.iter().any(|atom|atom.predicate==value));
        if !entity&&!predicate||surface.is_empty()||value.is_empty(){continue;}
        let body=json!({"schema":CONFIRMED_SCHEMA,"surface":surface,"category":reference["category"],"semanticRole":role,"candidateMeaning":value,
            "modelRevision":s.model["revision"],"originalSource":original,"ownerSelectionSource":s.source,"referenceSources":reference_sources,
            "evidence":{"sourceRoots":choice["sourceRoots"],"matchedFacts":choice["matchedFacts"],"transitionPins":choice["transitionPins"]}});
        let pin=digest("control.owner-context-reference",&body)?;
        // A later explicit owner choice for this exact reference supersedes
        // the earlier temporary binding. Neither becomes a world alias fact.
        prior.retain(|record|record["body"]["surface"]!=surface||record["body"]["category"]!=reference["category"]||
            record["body"]["semanticRole"].as_str().unwrap_or("reference")!=role);
        prior.push(json!({"body":body,"digest":pin}));
    }
    if !prior.is_empty(){if !s.discourse.is_object(){s.discourse=json!({});}s.discourse[CONFIRMED]=json!(prior);}
    Ok(())
}
fn owner_context_alias(s:&Interaction,surface:&str,category:&Value,role:&str,candidate:&Value)->Result<Option<(BTreeSet<String>,Vec<String>)>,String>{
    if role!="predicate"&&(role!="reference"||category!="entity"){return Ok(None);}
    let mut selected=None;
    for record in s.discourse[CONFIRMED].as_array().into_iter().flatten(){
        let body=&record["body"];
        if body["surface"]!=surface||body["category"]!=*category||body["semanticRole"].as_str().unwrap_or("reference")!=role{continue;}
        if selected.is_some(){return Ok(None);}
        selected=Some(record);
    }
    let Some(record)=selected else{return Ok(None);};let body=&record["body"];
    if body["schema"]!=CONFIRMED_SCHEMA||body["candidateMeaning"]!=*candidate||body["modelRevision"]!=s.model["revision"]||
        record["digest"]!=digest("control.owner-context-reference",body)?{return Ok(None);}
    let Some(actual)=current_reference_roots(s,&body["evidence"],s.time)?else{return Ok(None);};
    let roots:BTreeSet<String>=decode(&body["referenceSources"],"owner contextual reference roots")?;
    if !actual.is_subset(&roots)||!roots.contains(body["ownerSelectionSource"].as_str().unwrap_or(""))||
        !roots.contains(body["originalSource"].as_str().unwrap_or("")){return Ok(None);}
    let ids:Vec<String>=decode(&body["evidence"]["matchedFacts"],"owner contextual reference facts")?;
    Ok(Some((roots,ids)))
}
fn has_explicit_alias(s:&Interaction,index:Option<&semantic::BaseFactIndex>,surface:&str)->Result<bool,String>{
    Ok(!alias_rows(s,index,surface)?.is_empty())
}
/// Unique actual alias, with its original attributed witness. It can bind
/// one entity even when another lexical role (such as a relation) is still
/// unknown. Do not search unrelated entities and pretend the alias is absent.
pub(super) fn unique_source_alias(s:&Interaction,index:Option<&semantic::BaseFactIndex>,surface:&str)->Result<Option<(Value,BTreeSet<String>,Vec<String>)>,String>{
    let mut targets=BTreeSet::new();
    for i in alias_rows(s,index,surface)?{
        let fact=&s.knowledge.bases[i];
        if !fact.atom.negative{if let Some(target)=fact.atom.arguments[1].as_str(){targets.insert(target.to_owned());}}
    }
    if targets.len()!=1{return Ok(None);}
    let target=json!(targets.into_iter().next().unwrap());
    Ok(alias_support(s,index,surface,&target)?.map(|(roots,ids)|(target,roots,ids)))
}
fn partial_source_aliases(s:&Interaction,index:Option<&semantic::BaseFactIndex>,template:&Template)->Result<Bindings,String>{
    let mut bindings=Bindings::new();
    if template.read_only{
        for (name,original) in &template.references{
            if template.patterns.iter().any(|p|p["predicate"]==json!({"var":name})){continue;}
            if let Some(surface)=original["surface"].as_str(){
                if let Some((target,_,_))=unique_source_alias(s,index,surface)?{bindings.insert(name.clone(),target);}
            }
        }
    }Ok(bindings)
}
/// Reconstruct the original complete structurally admitted question, not
/// just its atom array. A modifier (exclusion, explanation, or newly
/// acquired semantic field) is part of the reading, not parser decoration.
fn bound_read_only_query(template:&Template,bindings:&Bindings)->Result<Option<Value>,String>{
    let Some(meaning)=&template.query_meaning else{return Ok(None);};
    let mut candidate=semantic::substitute(meaning,bindings)?;
    if candidate["act"]!="query"{return Ok(None);}
    let Ok(rows)=atoms(&candidate)else{return Ok(None);};
    if query::validate_exclusion(&rows,candidate.get("excludedBinding")).is_err()||
        candidate.get("explain").is_some_and(|value|!value.is_boolean()){return Ok(None);}
    if let Some(body)=candidate.as_object_mut(){
        // This interaction supplies new authority and source pins only;
        // every original semantic constraint survives the reconstruction.
        for key in ["composition","operandSources","utteranceSource","clarifiedBy"]{body.remove(key);}
    }
    Ok(Some(candidate))
}
/// Resolve an already established contextual binding independently of the
/// answer. An owner-confirmed term does not become unintelligible just
/// because the new question has no supporting fact.
fn established_query(s:&Interaction,index:Option<&semantic::BaseFactIndex>,template:&Template)->Result<Option<(Value,Bindings)>,String>{
    if !template.read_only{return Ok(None);}
    let mut bindings=Bindings::new();let mut roots=BTreeSet::new();let mut ids=BTreeSet::new();let mut references=vec![];let mut owner_alias=false;let mut source_alias=false;
    for (name,original) in &template.references{
        let Some(surface)=original["surface"].as_str()else{return Ok(None);};
        let role=if template.patterns.iter().any(|p|p["predicate"]==json!({"var":name})){"predicate"}else{"reference"};
        let explicit=role=="reference"&&has_explicit_alias(s,index,surface)?;
        let mut established=None;
        if explicit{
            established=unique_source_alias(s,index,surface)?;source_alias|=established.is_some();
        }else{
            for record in s.discourse[CONFIRMED].as_array().into_iter().flatten(){
                let body=&record["body"];
                if body["surface"]==surface&&body["category"]==original["category"]&&body["semanticRole"].as_str().unwrap_or("reference")==role{
                    let target=body["candidateMeaning"].clone();
                    if let Some((evidence,proof))=owner_context_alias(s,surface,&original["category"],role,&target)?{
                        established=Some((target,evidence,proof));owner_alias=true;
                    }
                    break;
                }
            }
        }
        // An independent exact written entity mention can establish the
        // identity even if the new query relation has no matching fact.
        // Never use a similarly spelled item, a hypothesized source, or
        // a predicate name as an entity or a semantic definition.
        if established.is_none()&&!explicit&&role=="reference"&&original["category"]=="entity"{
            if let Some(witness)=s.knowledge.bases.iter().find(|fact|!fact.epistemic.conditional()&&!fact.atom.negative&&
                fact.valid.contains(s.time)&&fact.atom.arguments.iter().any(|arg|arg.as_str()==Some(surface))){
                established=Some((json!(surface),witness.sources.iter().cloned().collect(),vec![witness.id.clone()]));
            }
        }
        let Some((target,evidence,proof))=established else{return Ok(None);};
        roots.extend(evidence);ids.extend(proof);bindings.insert(name.clone(),target.clone());
        references.push(json!({"surface":surface,"category":original["category"],"semanticRole":role,
            "hypothesis":original["hypothesis"],"candidateMeaning":target,"actualMeaningKnown":false}));
    }
    let Some(query)=bound_read_only_query(template,&bindings)?else{return Ok(None);};
    if roots.is_empty(){return Ok(None);}
    Ok(Some((json!({"referenceCandidates":references,"sourceRoots":roots,"matchedFacts":ids,
        "conditionalContext":false,"conflictingContext":false,"structuralCompatibilityOnly":true,"actualMeaningKnown":false,
        "exactReferenceQuery":query["atoms"],"exactReferenceMeaning":query,"referenceAuthority":if owner_alias{"owner-confirmed-contextual-alias"}else if source_alias{"explicit-source-alias"}else{"exact-written-identifier"},
        "referenceBindingWithoutAnswerEvidence":true}),bindings)))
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
            // A structurally admitted unknown predicate is another semantic
            // role. It can be unified against actual observed relations, but
            // the result remains a read-only proposal until explicitly chosen.
            let read_only=meaning["act"]=="query"&&atoms.iter().all(|atom|atom["predicate"].is_string()||
                atom["predicate"]["kind"]=="unresolved-lexical-reference");
            // Preserve all parts of the original query (not just one fact's
            // arguments). A reference in another semantic role must also
            // obtain a value before the whole candidate can be offered.
            let is_goal=meaning["act"]=="goal"&&atoms.iter().all(|atom|atom["predicate"].is_string());
            let abstracted=if read_only||is_goal{
                let mut abstracted=abstract_reference(meaning,&mut occupied,&mut names,&mut refs)?;
                abstracted["atoms"]=json!(patterns);Some(abstracted)
            }else{None};
            let query_meaning=if read_only{abstracted.clone()}else{None};
            let goal_meaning=if is_goal{abstracted}else{None};
            if !refs.is_empty()&&unique.insert(digest("control.interaction.lexical-context-template",&json!({"patterns":patterns,"references":refs,"readOnly":read_only,"queryMeaning":query_meaning,"goalMeaning":goal_meaning}))?){
                templates.push(Template{patterns,references:refs,read_only,query_meaning,goal_meaning});
            }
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
            self.current+=1;
            let bindings=if let Some((candidate,bindings))=established_query(s,index,&self.templates[self.current-1])?{
                if self.seen.insert(digest("control.interaction.lexical-context-candidate",&candidate)?){self.candidates.push(candidate);}
                // Keep the normal fact join and its actual evidence roots,
                // now constrained by the admitted reference. No matching
                // answer is needed to preserve the established reading.
                bindings
            }else{partial_source_aliases(s,index,&self.templates[self.current-1])?};
            self.stack.push(Frame{pattern:0,next_fact:0,bindings,supports:vec![]});
        }else{
            let template=&self.templates[self.current-1];let mut frame=self.stack.pop().unwrap();
            if frame.pattern==template.patterns.len(){
                let mut references=Vec::new();
                for (name,original) in &template.references{
                    let candidate=semantic::substitute(&json!({"var":name}),&frame.bindings)?;
                    if semantic::variables(&candidate).is_empty(){
                        let semantic_role=if template.patterns.iter().any(|p|p["predicate"]==json!({"var":name})){"predicate"}else{"reference"};
                        references.push(json!({"surface":original["surface"],"category":original["category"],"semanticRole":semantic_role,"hypothesis":original["hypothesis"],"candidateMeaning":candidate,"actualMeaningKnown":false}));
                    }
                }
                if !references.is_empty(){
                    let facts=frame.supports.iter().map(|i|&s.knowledge.bases[*i]).collect::<Vec<_>>();
                    let mut sources=facts.iter().flat_map(|f|f.sources.iter().cloned()).collect::<BTreeSet<_>>();
                    let mut matched=facts.iter().map(|f|f.id.clone()).collect::<BTreeSet<_>>();
                    let conditional=facts.iter().any(|f|f.epistemic.conditional());
                    let mut conflicting=false;
                    for fact in &facts{if conflicts(s,index,&fact.atom)?{conflicting=true;break;}}
                    // Partial explicit alias admission is part of the proof
                    // for the pending original query, not an untracked hint.
                    if template.read_only{
                        for reference in &references{
                            if reference["semanticRole"]=="reference"{
                                if let Some(surface)=reference["surface"].as_str(){
                                    if let Some((roots,ids))=alias_support(s,index,surface,&reference["candidateMeaning"])?{
                                        sources.extend(roots);matched.extend(ids);
                                    }
                                }
                            }
                        }
                    }
                    let mut output=json!({"referenceCandidates":references,"sourceRoots":sources,"matchedFacts":matched,
                        "conditionalContext":conditional,"conflictingContext":conflicting,"structuralCompatibilityOnly":true,"actualMeaningKnown":false});
                    if !conditional&&!conflicting&&references.len()==template.references.len(){
                        if let Some(meaning)=&template.goal_meaning{
                            let mut confirmed=Bindings::new();
                            for name in template.references.keys(){confirmed.insert(name.clone(),semantic::substitute(&json!({"var":name}),&frame.bindings)?);}
                            let candidate=semantic::substitute(meaning,&confirmed)?;
                            if candidate["act"]=="goal"&&atoms(&candidate).is_ok_and(|rows|rows.iter().all(|a|a.validate(true).is_ok())){
                                output["confirmableGoal"]=candidate;
                            }
                        }
                    }
                    // Exact written identities and explicitly attributed,
                    // unambiguous aliases may support separate conditional
                    // read-only queries. Never learn them by structural guess.
                    let conditional_admitted=conditional&&facts.iter().filter(|fact|fact.epistemic.conditional()).all(|fact|reviewed_conditional_witness(s,fact));
                    if template.read_only&&(!conditional||conditional_admitted)&&!conflicting&&references.len()==template.references.len(){
                        // This remains a candidate only until the owner
                        // explicitly chooses its whole reference binding.
                        if template.query_meaning.is_some(){
                            let mut confirmed=Bindings::new();
                            for name in template.references.keys(){
                                confirmed.insert(name.clone(),semantic::substitute(&json!({"var":name}),&frame.bindings)?);
                            }
                            if let Some(candidate)=bound_read_only_query(template,&confirmed)?{
                                output["confirmableReadOnlyQuery"]=candidate;
                                if conditional{output["conditionalReadOnly"]=json!(true);}
                            }
                        }
                        // A hypothesis may offer an explicit one-turn query
                        // choice but never an automatic reference binding.
                        if !conditional{
                        let mut exact=Bindings::new();let mut alias_roots=BTreeSet::new();let mut alias_ids=vec![];let mut resolved=true;let mut owner_alias=false;
                        for (name,original) in &template.references{
                            let Some(surface)=original["surface"].as_str()else{resolved=false;break;};
                            let candidate=semantic::substitute(&json!({"var":name}),&frame.bindings)?;
                            let role=if template.patterns.iter().any(|p|p["predicate"]==json!({"var":name})){"predicate"}else{"reference"};
                            if role=="predicate"||candidate.as_str()!=Some(surface){
                                if role=="predicate"{
                                    // Entity aliases cannot establish the meaning of
                                    // an unknown relation. Only an explicit prior
                                    // contextual relation choice can supply it.
                                    if let Some((roots,ids))=owner_context_alias(s,surface,&original["category"],role,&candidate)?{
                                        alias_roots.extend(roots);alias_ids.extend(ids);owner_alias=true;
                                    }else{resolved=false;break;}
                                }else if let Some((roots,ids))=alias_support(s,index,surface,&candidate)?{alias_roots.extend(roots);alias_ids.extend(ids);}
                                else if !has_explicit_alias(s,index,surface)?{
                                    if let Some((roots,ids))=owner_context_alias(s,surface,&original["category"],role,&candidate)?{
                                        alias_roots.extend(roots);alias_ids.extend(ids);owner_alias=true;
                                    }else{resolved=false;break;}
                                }else{resolved=false;break;}
                            }
                            exact.insert(name.clone(),candidate);
                        }
                        if let Some(query)=if resolved{bound_read_only_query(template,&exact)?}else{None}{
                            output["exactReferenceQuery"]=query["atoms"].clone();
                            output["exactReferenceMeaning"]=query;
                            output["referenceAuthority"]=json!(if owner_alias{"owner-confirmed-contextual-alias"}else if alias_roots.is_empty(){"exact-written-identifier"}else{"explicit-source-alias"});
                            if !alias_roots.is_empty(){
                                let mut all=sources.clone();all.extend(alias_roots);
                                output["sourceRoots"]=json!(all);output["aliasFactIds"]=json!(alias_ids);
                            }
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
const PENDING:&str="pendingContextualReference";
const PENDING_SCHEMA:&str="asterion.control.contextual-reference-clarification/1";
pub(super) fn clear_pending(s:&mut Interaction){if let Some(row)=s.discourse.as_object_mut(){row.remove(PENDING);}}
pub(super) fn roots(s:&Interaction)->impl Iterator<Item=&str>{
    s.discourse[PENDING]["body"]["sourceDependencies"].as_array().into_iter().flatten().filter_map(Value::as_str)
}
fn remember(s:&mut Interaction,candidates:&[Value])->Result<(),String>{
    clear_pending(s);
    let mut unique=BTreeMap::<String,Value>::new();
    for row in candidates{
        let (query,kind)=if let Some(query)=row.get("confirmableReadOnlyQuery"){(query,"query")}
            else if let Some(goal)=row.get("confirmableGoal"){(goal,"goal")}else{continue;};
        let Some(refs)=row["referenceCandidates"].as_array().filter(|r|!r.is_empty())else{continue;};
        let mut labels=Vec::new();
        for reference in refs{
            let Some(surface)=reference["surface"].as_str()else{continue;};
            let value=&reference["candidateMeaning"];
            let rendered=value.as_str().map(str::to_owned).unwrap_or_else(||value.to_string());
            if rendered.is_empty()||rendered.chars().any(|c|c.is_control())||surface.chars().any(|c|c.is_control()){continue;}
            labels.push(if refs.len()==1{rendered}else{format!("{surface}: {rendered}")});
        }
        if labels.len()!=refs.len(){continue;}
        let key=digest("control.contextual-reference-choice",&json!({"query":query,"references":refs}))?;
        let sources=row["sourceRoots"].as_array().cloned().unwrap_or_default();
        let facts=row["matchedFacts"].as_array().cloned().unwrap_or_default();
        let transitions=row["transitionPins"].as_array().cloned().unwrap_or_default();
        if sources.is_empty()||facts.is_empty()&&transitions.is_empty(){continue;}
        let conditional=row["conditionalReadOnly"]==true;
        if conditional&&kind!="query"{continue;}
        let make=||json!({"label":labels.join("; "),"kind":kind,"query":query,"references":refs,
            "sourceRoots":[],"matchedFacts":[],"transitionPins":[],"conditionalReadOnly":conditional});
        let choice=unique.entry(key).or_insert_with(&make);
        let prior_conditional=choice["conditionalReadOnly"]==true;
        if conditional&&!prior_conditional{continue;}
        if !conditional&&prior_conditional{*choice=make();}
        for (field,values) in [("sourceRoots",sources),("matchedFacts",facts),("transitionPins",transitions)]{
            let target=choice[field].as_array_mut().ok_or("E_INVARIANT: contextual reference source")?;
            for value in values{if !target.contains(&value){target.push(value);}}
        }
    }
    let mut choices=unique.into_values().collect::<Vec<_>>();
    choices.sort_by_key(|row|(row["label"].as_str().unwrap_or("").to_owned(),row["query"].to_string()));
    if choices.is_empty(){return Ok(());}
    let mut sources=choices.iter().flat_map(|row|row["sourceRoots"].as_array().into_iter().flatten().cloned()).collect::<Vec<_>>();
    sources.push(json!(s.source));sources.sort_by_key(Value::to_string);sources.dedup();
    let body=json!({"schema":PENDING_SCHEMA,"originalSource":s.source,"originalQuestionTextSha256":format!("{:x}",Sha256::digest(s.text.as_bytes())),
        "modelRevision":s.model["revision"],"language":s.language,"time":s.time,"choices":choices,"sourceDependencies":sources});
    let pin=digest("control.pending-contextual-reference",&body)?;
    if !s.discourse.is_object(){s.discourse=json!({});}
    s.discourse[PENDING]=json!({"body":body,"digest":pin});
    s.capability_plans["pendingReferenceChoices"]=json!(choices.iter().enumerate().map(|(i,row)|json!({
        "option":i+1,"label":row["label"],"kind":row["kind"],"references":row["references"],"conditionalReadOnly":row["conditionalReadOnly"],"externalEffectsAuthorized":false})).collect::<Vec<_>>());
    Ok(())
}
/// Only a direct selection of the exact pending option may reuse the prior
/// structural hypothesis. The independently evaluated query remains read-only
/// and no lexical or world fact is installed from this temporary binding.
pub(super) fn interpret_pending(s:&mut Interaction,grant:&Value)->Result<bool,String>{
    let Some(record)=s.discourse.get(PENDING).cloned()else{return Ok(false);};
    let body=&record["body"];
    if body["schema"]!=PENDING_SCHEMA||record["digest"]!=digest("control.pending-contextual-reference",body)?||
        body["originalSource"].as_str().is_none_or(str::is_empty){return Err("E_EVIDENCE: pending contextual reference identity changed".into());}
    let choices=body["choices"].as_array().filter(|v|!v.is_empty()).ok_or("E_EVIDENCE: pending reference choices")?;
    let labels=choices.iter().map(|row|row["label"].clone()).collect::<Vec<_>>();
    let Some(index)=dialogue::select_option(&s.text,&labels)else{return Ok(false);};
    if body["modelRevision"]!=s.model["revision"]{
        clear_pending(s);reject(s,"contextual-reference-revoked",json!({"originalReferenceStillCurrent":false,"needsNewRequest":true}));return Ok(true);
    }
    let choice=&choices[index];let time:Option<i64>=decode(&body["time"],"original reference time")?;
    let Some(mut roots)=current_reference_roots(s,choice,time)?else{
        clear_pending(s);reject(s,"contextual-reference-revoked",json!({"originalReferenceStillCurrent":false,"needsNewRequest":true}));return Ok(true);
    };
    let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);
    let needed=crate::cognition::engineering::resident_bytes(&json!(s))?.saturating_mul(8).saturating_add(crate::cognition::engineering::resident_bytes(choice)?.saturating_mul(4));
    if needed>memory{s.blocker=json!({"kind":"memory","minimumMemoryBytes":needed});return Ok(true);}
    let mut meaning=choice["query"].clone();let goal=choice["kind"]=="goal";
    if goal{
        if meaning["act"]!="goal"||atoms(&meaning)?.iter().any(|atom|atom.validate(true).is_err()){return Err("E_EVIDENCE: contextual goal is not fully grounded".into());}
    }else if meaning["act"]!="query"||atoms(&meaning)?.is_empty(){return Err("E_EVIDENCE: contextual reference is not a read-only query".into());}
    else{query::validate_exclusion(&atoms(&meaning)?,meaning.get("excludedBinding"))?;}
    let original=body["originalSource"].as_str().unwrap().to_owned();roots.insert(original.clone());roots.insert(s.source.clone());
    meaning["composition"]=json!(if goal{"owner-selected-contextual-goal/1"}else{SOURCE_REFERENCE});meaning["operandSources"]=json!(roots);
    if goal{meaning["utteranceSource"]=json!(s.source);}
    meaning["clarifiedBy"]=json!({"source":original,"referenceSources":roots,"ownerSelectionSource":s.source,
        "choice":choice["label"],"choiceDigest":record["digest"],"originalQuestionTextSha256":body["originalQuestionTextSha256"],
        "lexicalMeaningAcquired":false,"externalEffectsAuthorized":false});
    if choice["conditionalReadOnly"]!=true{remember_owner_references(s,choice,&roots,&original)?;}
    s.time=time;if let Some(language)=body["language"].as_str(){s.language=language.into();}
    s.meaning=meaning.clone();s.interpretations=json!([{"meaning":meaning,"utteranceSource":s.source,"interpretationAuthority":"owner-selected-source-reference"}]);
    s.capability_plans=if goal{json!({"contextualMeaningIsAcquired":false,"ownerSelectedContextualGoal":{
        "state":"owner-selected-goal","sourceRoots":roots,"lexicalMeaningAcquired":false,"originalSource":original,"externalEffectsAuthorized":false}})}
        else{json!({"contextualMeaningIsAcquired":false,"contextualExactReferenceInterpretation":{
        "state":"owner-selected-read-only","sourceRoots":roots,"lexicalMeaningAcquired":false,"actualMeaningKnown":false,
        "referenceAuthorities":["owner-selected-contextual-reference"],"originalSource":original}})};
    clear_pending(s);s.pending=None;s.answers=Value::Null;s.blocker=Value::Null;s.phase="reason".into();
    experience(s,"semantic.contextual-reference-clarification",1,Some(true),Value::Null);Ok(true)
}
#[derive(Clone,Debug,Serialize,Deserialize)]
struct GoalGrounding{
    schema:String,knowledge_revision:String,operator_revision:String,templates:Vec<Template>,cursor:usize,
    candidates:Vec<Value>,regression:Option<Value>,digest:String,
    #[serde(default,skip_serializing_if="Vec::is_empty")] failures:Vec<Value>,
}
impl GoalGrounding{
    fn seal(&mut self)->Result<(),String>{self.digest.clear();self.digest=digest("control.interaction.contextual-goal-grounding",&json!(self))?;Ok(())}
    fn start(s:&Interaction,templates:Vec<Template>,candidates:Vec<Value>)->Result<Value,String>{
        let mut state=Self{schema:"asterion.control.contextual-goal-grounding/1".into(),knowledge_revision:s.knowledge.revision.clone(),
            operator_revision:digest("control.contextual-operators",&json!(s.operators))?,templates,cursor:0,candidates,regression:None,digest:String::new(),failures:vec![]};
        state.seal()?;encode(&state)
    }
    fn restore(s:&Interaction)->Result<Self,String>{
        let mut state:Self=decode(s.pending.as_ref().ok_or("E_CHECKPOINT: contextual goal cursor")?,"contextual goal grounding")?;
        let pin=state.digest.clone();state.seal()?;
        if state.schema!="asterion.control.contextual-goal-grounding/1"||pin!=state.digest||state.knowledge_revision!=s.knowledge.revision||
            state.operator_revision!=digest("control.contextual-operators",&json!(s.operators))?||state.cursor>=state.templates.len(){
            return Err("E_REVISION: contextual goal evidence changed".into());
        }Ok(state)
    }
}
/// Use the actual acquired transition effects and their backward requirements
/// to propose goal referents even when the desired outcome has never occurred.
/// Only current nonconditional, unconflicted base observations are available
/// during this structural interpretation phase. Normal reasoning/verification
/// runs again after owner selection, with the full native closure.
pub(super) fn advance_goal(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<(),String>{
    let mut state=GoalGrounding::restore(s)?;
    let template=&state.templates[state.cursor];
    let mut by_atom=BTreeMap::<String,(Atom,Vec<(String,Vec<String>)>)>::new();
    for fact in &s.knowledge.bases{
        if fact.epistemic.conditional()||!fact.valid.contains(s.time){continue;}
        fact.atom.validate(true)?;
        by_atom.entry(fact.atom.key()).or_insert_with(||(fact.atom.clone(),vec![])).1.push((fact.id.clone(),fact.sources.clone()));
    }
    let initial=by_atom.values().filter(|(atom,_)|!by_atom.contains_key(&atom.opposite().key())).map(|(atom,_)|atom.clone()).collect::<Vec<_>>();
    let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);
    let held=crate::cognition::engineering::resident_bytes(&json!(s))?.saturating_mul(8)
        .saturating_add(crate::cognition::engineering::resident_bytes(&json!(state))?.saturating_mul(4));
    let Some(available)=memory.checked_sub(held).filter(|v|*v>0)else{s.blocker=json!({"kind":"memory","minimumMemoryBytes":held.saturating_add(1)});return Ok(());};
    let mut request=json!({"initial":initial,"goal":template.patterns,"operators":s.operators,
        "workGrant":grant["work"].as_u64().unwrap_or(10000),"memoryBytes":available});
    if let Some(cursor)=&state.regression{request["checkpoint"]=cursor.clone();}
    let result=planning::symbolic_requirements(&request,cancel)?;
    let work=result["progress"]["workThisGrant"].as_u64().unwrap_or(0);
    experience(s,"language.contextual-goal-regression",work,(result["complete"]==true).then_some(false),Value::Null);
    if result["state"]=="blocked"{
        state.failures.push(json!({"template":state.cursor,"blocker":result["blocker"]}));
        state.cursor+=1;state.regression=None;
        if state.cursor<state.templates.len(){state.seal()?;s.pending=Some(encode(&state)?);s.blocker=Value::Null;return Ok(());}
        s.pending=None;s.capability_plans["contextualMeaningCandidates"]=json!(state.candidates);
        s.capability_plans["contextualGoalGroundingComplete"]=json!(false);s.capability_plans["contextualGoalGroundingFailures"]=json!(state.failures);
        remember(s,&state.candidates)?;
        reject(s,"linguistic-acquisition-required",json!({"actualMeaningKnown":false,"contextualGoalGroundingComplete":false}));return Ok(());
    }
    if result["complete"]!=true{
        state.regression=Some(result["checkpoint"].clone());state.seal()?;s.pending=Some(encode(&state)?);
        let mut blocker=result["blocker"].clone();crate::cognition::engineering::include_parent_memory(&mut blocker,held);
        s.blocker=if blocker.is_null(){json!({"kind":"renewable-work-grant"})}else{blocker};
        return Ok(());
    }
    let goal_meaning=template.goal_meaning.as_ref().ok_or("E_CHECKPOINT: original contextual goal meaning")?;
    for alternative in result["alternatives"].as_array().into_iter().flatten(){
        let bindings:Bindings=decode(&alternative["goalBindings"],"grounded contextual goal bindings")?;
        let mut refs=vec![];
        for (name,original) in &template.references{
            if let Some(value)=bindings.get(name){refs.push(json!({"surface":original["surface"],"category":original["category"],
                 "hypothesis":original["hypothesis"],"semanticRole":"reference","candidateMeaning":value,"actualMeaningKnown":false}));}
        }
        if refs.len()!=template.references.len(){continue;}
        let goal=semantic::substitute(goal_meaning,&bindings)?;
        if goal["act"]!="goal"||atoms(&goal).is_err()||atoms(&goal)?.iter().any(|a|a.validate(true).is_err()){continue;}
        let mut roots=BTreeSet::<String>::new();let mut facts=BTreeSet::<String>::new();let mut transitions=BTreeMap::<String,Value>::new();
        for row in alternative["observedPremises"].as_array().into_iter().flatten(){
            let atom:Atom=decode(row,"contextual goal observed premise")?;
            if let Some((_,witnesses))=by_atom.get(&atom.key()){
                for (id,sources) in witnesses{roots.extend(sources.iter().cloned());facts.insert(id.clone());}
            }
        }
        for action in alternative["actions"].as_array().into_iter().flatten(){
            if let Some(operator)=s.operators.iter().find(|op|action["operator"]==op.id){
                roots.extend(operator.sources.iter().cloned());transitions.insert(operator.id.clone(),json!({
                    "operator":operator.id,"digest":digest("control.contextual-transition-pin",&json!(operator))?,"sources":operator.sources}));
            }
        }
        if roots.is_empty()||facts.is_empty()&&transitions.is_empty(){continue;}
        let candidate=json!({"referenceCandidates":refs,"sourceRoots":roots,"matchedFacts":facts,"transitionPins":transitions.into_values().collect::<Vec<_>>(),
            "conditionalContext":false,"conflictingContext":false,"structuralCompatibilityOnly":true,"actualMeaningKnown":false,
            "confirmableGoal":goal,"derivedFromAcquiredTransition":!alternative["actions"].as_array().is_none_or(Vec::is_empty),
            "unresolvedPrerequisites":alternative["requirements"],"externalEffectsAuthorized":false});
        if !state.candidates.contains(&candidate){state.candidates.push(candidate);}
    }
    state.cursor+=1;state.regression=None;
    if state.cursor<state.templates.len(){state.seal()?;s.pending=Some(encode(&state)?);s.blocker=Value::Null;return Ok(());}
    s.pending=None;s.capability_plans["contextualMeaningCandidates"]=json!(state.candidates);
    s.capability_plans["contextualGoalGroundingComplete"]=json!(state.failures.is_empty());
    if !state.failures.is_empty(){s.capability_plans["contextualGoalGroundingFailures"]=json!(state.failures);}
    remember(s,&state.candidates)?;
    reject(s,"linguistic-acquisition-required",json!({"learningObjectiveCount":s.answers["learningObjectiveCount"],"contextualCandidateCount":state.candidates.len(),"actualMeaningKnown":false}));Ok(())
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
                let meaning=if let Some(value)=candidate.get("exactReferenceMeaning"){value.clone()}
                    else if let Some(value)=candidate.get("confirmableReadOnlyQuery").filter(|v|v["atoms"]==*query){value.clone()}
                    else{
                        // Older sealed cursors carried only the atom array
                        // for automatic bindings. Never resume one by silently
                        // throwing away a known query modifier.
                        if state.templates.iter().any(|t|t.query_meaning.as_ref().is_some_and(|v|v.get("excludedBinding").is_some()||v.get("explain").is_some())){continue;}
                        json!({"act":"query","atoms":query})
                    };
                if meaning["act"]!="query"||meaning["atoms"]!=*query||query::validate_exclusion(&atoms(&meaning)?,meaning.get("excludedBinding")).is_err(){continue;}
                let entry=exact.entry(digest("control.interaction.exact-reference-query",&meaning)?).or_insert((meaning,BTreeSet::new(),BTreeSet::new()));
                entry.1.extend(candidate["sourceRoots"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));
                if let Some(authority)=candidate["referenceAuthority"].as_str(){entry.2.insert(authority.to_owned());}
            }
        }
        if exact.len()==1{
            let (_, (query,roots,authorities))=exact.into_iter().next().unwrap();
            if !roots.is_empty(){
                s.meaning=query;s.meaning["composition"]=json!(SOURCE_REFERENCE);s.meaning["operandSources"]=json!(roots);
                s.capability_plans["contextualExactReferenceInterpretation"]=json!({"state":"conditional-read-only","sourceRoots":roots,"lexicalMeaningAcquired":false,"actualMeaningKnown":false,"referenceAuthorities":authorities});
                s.phase="reason".into();s.blocker=Value::Null;return Ok(());
            }
        }
        let goals=state.templates.into_iter().filter(|t|t.goal_meaning.is_some()).collect::<Vec<_>>();
        if !goals.is_empty()&&!s.operators.is_empty(){
            s.pending=Some(GoalGrounding::start(s,goals,state.candidates)?);s.phase="linguistic-goal-ground".into();s.blocker=Value::Null;return Ok(());
        }
        remember(s,&state.candidates)?;
        reject(s,"linguistic-acquisition-required",json!({"learningObjectiveCount":s.answers["learningObjectiveCount"],"contextualCandidateCount":state.candidates.len(),"actualMeaningKnown":false}));
    }else{
        state.seal()?;s.pending=Some(serde_json::to_value(state).map_err(|e|e.to_string())?);s.blocker=if blocker.is_null(){json!({"kind":"renewable-work-grant"})}else{blocker};
    }
    Ok(())
}
