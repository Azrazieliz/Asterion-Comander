//! Context is evidence, not a permission grant or an oracle. Acquired semantic
//! references are resolved by exact feature constraints; every compatible
//! antecedent survives. Scope barriers keep hypothetical referents local.
use super::*;
use std::collections::{BTreeSet,VecDeque};

#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(rename_all="camelCase",deny_unknown_fields)]
struct Context {
    schema:String,revision:String,
    #[serde(default)] referents:Vec<Value>,
    #[serde(default)] assertions:Vec<Value>,
}
fn roots(row:&Value)->Result<Vec<String>,String>{
    let mut result=vec![text(row,"sourceWork")?.to_owned()];
    let sources=array(row,"sourceRoots")?;
    if sources.is_empty(){return Err("E_LANGUAGE_CONTEXT: source roots required".into());}
    for value in sources{result.push(value.as_str().filter(|s|!s.is_empty()).ok_or("E_LANGUAGE_CONTEXT: nonempty source identity")?.into());}
    result.sort();result.dedup();Ok(result)
}
fn justifications(row:&Value)->Result<Vec<Value>,String>{
    let records=if let Some(values)=row.get("justifications"){
        let values=values.as_array().filter(|v|!v.is_empty()).ok_or("E_LANGUAGE_CONTEXT: nonempty independent justification set")?;values.clone()
    }else{vec![json!({"sourceWork":row["sourceWork"],"sourceRoots":row["sourceRoots"]})]};
    for record in &records{roots(record)?;}Ok(records)
}
fn record_roots(row:&Value)->Result<BTreeSet<String>,String>{
    let mut result=BTreeSet::new();for record in justifications(row)?{result.extend(roots(&record)?);}Ok(result)
}
fn add_justification(previous:&mut Value,record:&Value)->Result<(),String>{
    let mut supports=justifications(previous)?;
    for support in justifications(record)?{if !supports.contains(&support){supports.push(support);}}
    previous["justifications"]=json!(supports);Ok(())
}
fn dependencies(context:&Context)->Result<BTreeSet<String>,String>{
    let mut result=BTreeSet::new();for row in context.referents.iter().chain(&context.assertions){result.extend(record_roots(row)?);}Ok(result)
}
fn seal_context(context:&mut Context)->Result<(),String>{
    context.revision.clear();context.revision=digest("control-language-discourse-context",&serde_json::to_value(&*context).map_err(|e|e.to_string())?)?;Ok(())
}
fn open_context(value:Option<&Value>)->Result<Context,String>{
    let mut context=if let Some(value)=value.filter(|v|!v.is_null()){
        let c:Context=serde_json::from_value(value.clone()).map_err(|e|format!("E_LANGUAGE_CONTEXT: {e}"))?;
        if c.schema!="asterion.control.discourse/1"{return Err("E_LANGUAGE_CONTEXT: incompatible discourse revision".into());}
        let mut verified=c.clone();seal_context(&mut verified)?;if c.revision!=verified.revision{return Err("E_LANGUAGE_CONTEXT: context digest differs".into());}c
    }else{Context{schema:"asterion.control.discourse/1".into(),revision:String::new(),referents:Vec::new(),assertions:Vec::new()}};
    let mut ids=BTreeSet::new();
    for referent in &context.referents{
        if !ids.insert(text(referent,"id")?){return Err("E_LANGUAGE_CONTEXT: repeated referent identity".into());}
        if !referent["features"].is_object()||referent.get("value").is_none(){return Err("E_LANGUAGE_CONTEXT: referent value and feature record".into());}
        justifications(referent)?;
    }
    for assertion in &context.assertions{justifications(assertion)?;let atom:super::super::semantic::Atom=serde_json::from_value(assertion["atom"].clone()).map_err(|e|format!("E_LANGUAGE_CONTEXT: {e}"))?;atom.validate(true)?;}
    seal_context(&mut context)?;Ok(context)
}

/// The host may seed context only from attributed, already authorized material.
/// The digest establishes consistent continuation; it is not an authenticity
/// or access-control signature. Source truth remains an explicit external gate.
pub(super) fn acquire_context(q:&Value)->Result<Value,String>{
    for key in ["referents","assertions"]{if q.get(key).is_some_and(|v|!v.is_array()){return Err(format!("E_LANGUAGE_CONTEXT: {key} must be an array"));}}
    let mut context=open_context(q.get("context"))?;
    let mut ids=context.referents.iter().map(|r|text(r,"id").map(str::to_owned)).collect::<Result<BTreeSet<_>,_>>()?;
    for record in q["referents"].as_array().into_iter().flatten(){
        roots(record)?;let id=text(record,"id")?;
        if !record["features"].is_object()||record.get("value").is_none(){return Err("E_LANGUAGE_CONTEXT: referent features and value".into());}
        if !ids.insert(id.into()){
            let previous=context.referents.iter_mut().find(|r|r["id"]==id).unwrap();
            if previous["value"]!=record["value"]||previous["features"]!=record["features"]{
                return Err("E_LANGUAGE_CONTEXT: conflicting referent identity requires explicit correction or retraction".into());
            }
            add_justification(previous,record)?;continue;
        }
        context.referents.push(record.clone());
    }
    for record in q["assertions"].as_array().into_iter().flatten(){
        roots(record)?;text(record,"id")?;
        let atom:super::super::semantic::Atom=serde_json::from_value(record["atom"].clone()).map_err(|e|format!("E_LANGUAGE_CONTEXT: {e}"))?;atom.validate(true)?;
        if let Some(previous)=context.assertions.iter_mut().find(|r|r["id"]==record["id"]){
            if previous["atom"]!=record["atom"]{return Err("E_LANGUAGE_CONTEXT: assertion identity changed without revision".into());}
            add_justification(previous,record)?;
        }else{context.assertions.push(record.clone());}
    }
    seal_context(&mut context)?;
    Ok(json!({"state":"context-acquired","contextDependencies":dependencies(&context)?,"context":context,"sourceTruthVerified":false,"externalEffectsAuthorized":false}))
}
pub(super) fn retract(q:&Value)->Result<Value,String>{
    let mut context=open_context(q.get("context"))?;let old=context.revision.clone();
    let removed=array(q,"removeSources")?.iter().map(|v|v.as_str().map(str::to_owned).ok_or("E_LANGUAGE_CONTEXT: retracted source identity".into())).collect::<Result<BTreeSet<String>,String>>()?;
    let before=context.referents.len()+context.assertions.len();
    for records in [&mut context.referents,&mut context.assertions]{
        let mut surviving=Vec::new();
        for mut record in records.drain(..){
            let supports=justifications(&record)?.into_iter().filter(|support|roots(support).is_ok_and(|sources|sources.iter().all(|s|!removed.contains(s)))).collect::<Vec<_>>();
            if supports.is_empty(){continue;}
            record["sourceWork"]=supports[0]["sourceWork"].clone();record["sourceRoots"]=supports[0]["sourceRoots"].clone();record["justifications"]=json!(supports);surviving.push(record);
        }
        *records=surviving;
    }
    seal_context(&mut context)?;
    Ok(json!({"state":"context-revised","predecessorRevision":old,"removedRecords":before-context.referents.len()-context.assertions.len(),
        "contextDependencies":dependencies(&context)?,"context":context,"oldContinuationsInvalidated":true}))
}
fn escape(key:&str)->String{key.replace('~',"~0").replace('/',"~1")}
fn barrier(value:&Value)->bool{
    matches!(value["kind"].as_str(),Some("quantified"|"negation"|"modal"|"conditional"|"disjunction"))
}
#[derive(Clone,Debug,Serialize,Deserialize)]
struct Reference{path:String,frame:String,value:Value}
#[derive(Clone,Debug,Default,Serialize,Deserialize)]
struct Inventory{references:Vec<Reference>,entities:Vec<Value>}
fn inventory(value:&Value,path:&str,frame:&str,out:&mut Inventory,cancel:&AtomicBool)->Result<(),String>{
    cancelled(cancel)?;
    let current=if barrier(value){format!("@{path}")}else{frame.to_owned()};
    match value["kind"].as_str(){
        Some("discourse-reference")=>{text(value,"id")?;if !value["features"].is_object(){return Err("E_LANGUAGE_CONTEXT: reference features must be a record".into());}
            out.references.push(Reference{path:path.into(),frame:current.clone(),value:value.clone()});return Ok(());},
        Some("discourse-entity")=>{text(value,"id")?;if !value["features"].is_object()||value.get("value").is_none(){return Err("E_LANGUAGE_CONTEXT: entity meaning needs value and features".into());}
            let mut entity=value.clone();entity["localFrame"]=json!(current);out.entities.push(entity);return Ok(());},_=>{}
    }
    if value["kind"]=="disjunction"{
        for(i,clause)in array(value,"clauses")?.iter().enumerate(){let local=format!("{path}/clauses/{i}");inventory(clause,&local,&format!("@{local}"),out,cancel)?;}
        return Ok(());
    }
    match value{Value::Object(o)=>for(key,value)in o{inventory(value,&format!("{path}/{}",escape(key)),&current,out,cancel)?;},
        Value::Array(a)=>for(i,value)in a.iter().enumerate(){inventory(value,&format!("{path}/{i}"),&current,out,cancel)?;},_=>{}}Ok(())
}
fn within(path:&str,frame:&str)->bool{
    let frame=frame.strip_prefix('@').unwrap_or(frame);
    frame.is_empty()||path==frame||path.strip_prefix(frame).is_some_and(|s|s.starts_with('/'))
}
fn candidate(reference:&Reference,record:&Value)->Result<Option<Value>,String>{
    if record.get("localFrame").is_some_and(|f|!within(&reference.path,f.as_str().unwrap_or("!invalid"))){return Ok(None);}
    if reference.value.get("targetId").is_some_and(|id|id!=&record["id"]){return Ok(None);}
    let mut unknown=Vec::new();
    for(key,wanted)in reference.value["features"].as_object().ok_or("E_LANGUAGE_CONTEXT: reference features")?{
        match record["features"].get(key){Some(actual) if actual!=wanted=>return Ok(None),None=>unknown.push(json!({"feature":key,"required":wanted})),_=>{}}
    }
    Ok(Some(json!({"referent":record["id"],"value":record["value"],"features":record["features"],"missingFeatures":unknown,
        "sourceRoots":if record.get("sourceWork").is_some_and(|v|!v.is_null()){json!(record_roots(record)?)}else{json!([])},"sourceWork":record["sourceWork"],"localFrame":record["localFrame"]})))
}
fn replace(value:&mut Value,path:&str,replacement:Value)->Result<(),String>{
    if path.is_empty(){*value=replacement;return Ok(());}
    *value.pointer_mut(path).ok_or("E_LANGUAGE_CONTEXT: reference path outside retained meaning")?=replacement;Ok(())
}
fn materialize_entities(value:&Value)->Value{
    if value["kind"]=="discourse-entity"{return value["value"].clone();}
    match value{Value::Object(o)=>Value::Object(o.iter().map(|(k,v)|(k.clone(),materialize_entities(v))).collect()),
        Value::Array(a)=>Value::Array(a.iter().map(materialize_entities).collect()),_=>value.clone()}
}

#[derive(Clone,Debug,Serialize,Deserialize)]
struct Resolution {original:Value,meaning:Value,inventory:Inventory,cursor:usize,bindings:BTreeMap<String,Value>,proofs:Vec<Value>,obligations:Vec<Value>}
#[derive(Clone,Debug,Serialize,Deserialize)]
enum Task{Initialize(Value),Resolve(Resolution),Choices{resolution:Resolution,choices:Vec<Value>,cursor:usize}}
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(rename_all="camelCase")]
struct State{
    schema:String,binding:String,parse_checkpoint:Option<Value>,parsed:Option<Value>,
    #[serde(default,skip_serializing_if="Option::is_none")] parse_diagnostic:Option<Value>,agenda:VecDeque<Task>,
    alternatives:Vec<Value>,total_work:u64,state_digest:String,
}
fn seal_state(state:&mut State)->Result<(),String>{state.state_digest.clear();state.state_digest=digest("control-language-contextual-continuation",&serde_json::to_value(&*state).map_err(|e|e.to_string())?)?;Ok(())}
fn bytes<T:Serialize>(v:&T)->Result<u64,String>{Ok((serde_json::to_vec(v).map_err(|e|e.to_string())?.len()as u64).saturating_mul(4).saturating_add(256))}

/// Four-valued open-world assessment. Positive and negative evidence may both
/// survive; missing evidence is never closed-world negation. Quantifier scope
/// remains nested and bound variables shadow rather than capture one another.
#[derive(Default)]
struct Assessment{yes:bool,no:bool,evidence:BTreeSet<String>,obligations:Vec<Value>}
fn assessment(value:&Value,context:&Context,bindings:&BTreeMap<String,Value>,cancel:&AtomicBool)->Result<Assessment,String>{
    cancelled(cancel)?;
    let mut result=Assessment::default();
    if value.get("kind").is_none()&&value.get("predicate").is_some(){
        let value=super::super::semantic::substitute(value,bindings)?;
        let atom:super::super::semantic::Atom=serde_json::from_value(value).map_err(|e|format!("E_LANGUAGE_SCOPE: {e}"))?;
        atom.validate(false)?;
        if atom.arguments.iter().any(|v|!super::super::semantic::variables(v).is_empty()){
            result.obligations.push(json!({"kind":"unbound-semantic-variable","atom":atom}));return Ok(result);
        }
        for record in &context.assertions{
            let fact:super::super::semantic::Atom=serde_json::from_value(record["atom"].clone()).map_err(|e|e.to_string())?;
            if fact==atom{result.yes=true;result.evidence.extend(record_roots(record)?);}
            if fact==atom.opposite(){result.no=true;result.evidence.extend(record_roots(record)?);}
        }
        if !result.yes&&!result.no{result.obligations.push(json!({"kind":"missing-observation","atom":atom}));}return Ok(result);
    }
    match value["kind"].as_str(){
        Some("negation")=>{let mut result=assessment(&value["body"],context,bindings,cancel)?;std::mem::swap(&mut result.yes,&mut result.no);return Ok(result);},
        Some("modal")=>{result.obligations.push(json!({"kind":"modal-evidence-required","mode":value["mode"],"scopePreserved":true}));return Ok(result);},
        Some("quantified")=>{
            let variable=text(value,"variable")?;let universal=match text(value,"quantifier")?{"forall"=>true,"exists"=>false,_=>{
                result.obligations.push(json!({"kind":"unsupported-quantifier-semantics","quantifier":value["quantifier"],"scopePreserved":true}));return Ok(result);
            }};
            let Some(domain)=value["domain"]["values"].as_array()else{result.obligations.push(json!({"kind":"missing-quantifier-domain","variable":variable}));return Ok(result);};
            let complete=value["domain"]["complete"]==true;
            if complete{roots(&value["domain"])?;}
            let mut all_yes=true;let mut all_no=true;let mut any_yes=false;let mut any_no=false;
            for individual in domain{
                let individual=super::super::semantic::substitute(individual,bindings)?;
                if !super::super::semantic::variables(&individual).is_empty(){
                    result.obligations.push(json!({"kind":"unresolved-quantifier-domain-value","variable":variable,"value":individual}));return Ok(result);
                }
                let mut local=bindings.clone();local.insert(variable.into(),individual);
                let mut check=assessment(&value["body"],context,&local,cancel)?;
                if let Some(restrictor)=value.get("restrictor"){
                    let restriction=assessment(restrictor,context,&local,cancel)?;
                    if universal{check.yes|=restriction.no;check.no&=restriction.yes;}
                    else{check.yes&=restriction.yes;check.no|=restriction.no;}
                    check.evidence.extend(restriction.evidence);check.obligations.extend(restriction.obligations);
                }
                all_yes&=check.yes;all_no&=check.no;any_yes|=check.yes;any_no|=check.no;
                result.evidence.extend(check.evidence);result.obligations.extend(check.obligations);
            }
            result.yes=if universal{complete&&all_yes}else{any_yes};result.no=if universal{any_no}else{complete&&all_no};
            if complete{result.evidence.extend(roots(&value["domain"])?);}else{result.obligations.push(json!({"kind":"incomplete-quantifier-domain","variable":variable,"preservedQuantifier":value["quantifier"]}));}
            return Ok(result);
        },
        Some("conjunction"|"disjunction")=>{
            let conjunction=value["kind"]=="conjunction";let clauses=array(value,"clauses")?;
            result.yes=conjunction;result.no=!conjunction;
            for clause in clauses{
                let check=assessment(clause,context,bindings,cancel)?;
                if conjunction{result.yes&=check.yes;result.no|=check.no;}else{result.yes|=check.yes;result.no&=check.no;}
                result.evidence.extend(check.evidence);result.obligations.extend(check.obligations);
            }return Ok(result);
        },_=>{}
    }
    // Unknown scoped operators remain opaque. An incidental atoms field is
    // not evidence that the operator licenses actual-world conjunction.
    if value.get("kind").is_some(){
        result.obligations.push(json!({"kind":"uninterpreted-semantic-operator","operator":value["kind"],"scopePreserved":true}));return Ok(result);
    }
    if let Some(atoms)=value["atoms"].as_array(){
        return assessment(&json!({"kind":"conjunction","clauses":atoms}),context,bindings,cancel);
    }
    result.obligations.push(json!({"kind":"uninterpreted-semantic-structure","worldTruthNotInferred":true}));Ok(result)
}
fn scopes(value:&Value,bound:&mut Vec<String>,free:&mut BTreeSet<String>,records:&mut Vec<Value>,path:&str)->Result<(),String>{
    if let Some(variable)=value.as_object().filter(|v|v.len()==1).and_then(|v|v.get("var")).and_then(Value::as_str){
        if !bound.iter().any(|v|v==variable){free.insert(variable.into());}return Ok(());
    }
    if value["kind"]=="quantified"{
        let variable=text(value,"variable")?;records.push(json!({"path":path,"quantifier":value["quantifier"],"variable":variable,"shadowsOuterBinding":bound.iter().any(|v|v==variable)}));
        if let Some(domain)=value.get("domain"){scopes(domain,bound,free,records,&format!("{path}/domain"))?;}
        bound.push(variable.into());
        if let Some(restrictor)=value.get("restrictor"){scopes(restrictor,bound,free,records,&format!("{path}/restrictor"))?;}
        scopes(&value["body"],bound,free,records,&format!("{path}/body"))?;bound.pop();return Ok(());
    }
    if matches!(value["kind"].as_str(),Some("negation"|"modal")){records.push(json!({"path":path,"operator":value["kind"],"mode":value["mode"]}));}
    match value{Value::Object(o)=>for(k,v)in o{scopes(v,bound,free,records,&format!("{path}/{}",escape(k)))?;},
        Value::Array(a)=>for(i,v)in a.iter().enumerate(){scopes(v,bound,free,records,&format!("{path}/{i}"))?;},_=>{}}Ok(())
}
fn asserted_atoms(value:&Value,out:&mut Vec<Value>){
    if value.get("act").is_some()&&!matches!(value["act"].as_str(),Some("assert"|"assertion")){return;}
    if value["kind"]=="negation"{
        let mut body=&value["body"];let mut negative=true;
        while body["kind"]=="negation"{negative=!negative;body=&body["body"];}
        if let Ok(mut atom)=serde_json::from_value::<super::super::semantic::Atom>(body.clone()){
            if atom.validate(true).is_ok(){atom.negative^=negative;out.push(json!(atom));}
        }
        return;
    }
    if value.get("kind").is_none()&&value.get("predicate").is_some(){
        if serde_json::from_value::<super::super::semantic::Atom>(value.clone()).is_ok_and(|a|a.validate(true).is_ok()){out.push(value.clone());}return;
    }
    if value["kind"]=="conjunction"{for clause in value["clauses"].as_array().into_iter().flatten(){asserted_atoms(clause,out);}return;}
    if value.get("kind").is_some(){return;}
    if let Some(atoms)=value["atoms"].as_array(){for atom in atoms{asserted_atoms(atom,out);}}
}
fn finish_resolution(mut resolution:Resolution,context:&Context,cancel:&AtomicBool)->Result<Value,String>{
    resolution.meaning=materialize_entities(&resolution.meaning);
    let mut free=BTreeSet::new();let mut scope=Vec::new();scopes(&resolution.meaning,&mut Vec::new(),&mut free,&mut scope,"")?;
    let check=assessment(&resolution.meaning,context,&BTreeMap::new(),cancel)?;
    let mut result=resolution.original.clone();result["sourceMeaning"]=result["meaning"].clone();result["meaning"]=resolution.meaning;
    result["referenceProofs"]=json!(resolution.proofs);result["contextObligations"]=json!(resolution.obligations);result["contextComplete"]=json!(resolution.obligations.is_empty());
    // The operational workspace currently consumes a flat speech-act record.
    // A scoped act must not reach it as unconditional atoms merely because
    // its acquired meaning also contains that field. Keep the whole meaning
    // for generation/translation and request a scope-aware semantic executor.
    let scoped_act=matches!(result["meaning"]["act"].as_str(),Some("assert"|"rule"|"query"|"goal"))&&result["meaning"].get("kind").is_some();
    result["operationalScopeComplete"]=json!(!scoped_act);
    result["operationalObligations"]=if scoped_act{json!([{"kind":"scoped-speech-act-execution-required","act":result["meaning"]["act"],"operator":result["meaning"]["kind"],"scopePreserved":true}])}else{json!([])};
    result["localEntities"]=json!(resolution.inventory.entities);result["scope"]=json!({"operators":scope,"freeVariables":free,"bindingsPreserved":true});
    result["assessment"]=json!({"supported":check.yes,"refuted":check.no,"state":match(check.yes,check.no){(true,true)=>"conflicted",(true,false)=>"supported",(false,true)=>"refuted",_=>"unknown"},
        "evidence":check.evidence,"obligations":check.obligations,"scope":"relative to attributed context only; source truth is not established by linguistic interpretation"});
    let evidence=result["evidence"].as_array().cloned().unwrap_or_default();let mut combined=evidence.clone();let mut contextual=Vec::new();
    for proof in &resolution.proofs{for source in proof["sourceRoots"].as_array().into_iter().flatten(){if !contextual.contains(source){contextual.push(source.clone());}}
        if !proof["sourceWork"].is_null()&&!contextual.contains(&proof["sourceWork"]){contextual.push(proof["sourceWork"].clone());}}
    for source in &contextual{if !combined.contains(source){combined.push(source.clone());}}
    result["linguisticEvidence"]=json!(evidence);result["contextEvidence"]=json!(contextual);
    result["evidence"]=json!(combined);Ok(result)
}
fn transition(task:Task,context:&Context,cancel:&AtomicBool)->Result<(Vec<Task>,Option<Value>),String>{
    match task{
        Task::Initialize(original)=>{
            let mut collected=Inventory::default();inventory(&original["meaning"],"","",&mut collected,cancel)?;
            Ok((vec![Task::Resolve(Resolution{meaning:original["meaning"].clone(),original,inventory:collected,cursor:0,
                bindings:BTreeMap::new(),proofs:Vec::new(),obligations:Vec::new()})],None))
        },
        Task::Resolve(mut resolution)=>{
            let Some(reference)=resolution.inventory.references.get(resolution.cursor).cloned()else{return Ok((vec![],Some(finish_resolution(resolution,context,cancel)?)));};
            let id=format!("{}:{}",reference.frame,text(&reference.value,"id")?);
            let choices=if let Some(bound)=resolution.bindings.get(&id){
                let record=json!({"id":bound["referent"],"value":bound["value"],"features":bound["features"],"sourceRoots":bound["sourceRoots"],"sourceWork":bound["sourceWork"]});
                candidate(&reference,&record)?.into_iter().collect::<Vec<_>>()
            }else{
                let mut choices=Vec::new();
                for record in context.referents.iter().chain(&resolution.inventory.entities){if let Some(value)=candidate(&reference,record)?{if !choices.contains(&value){choices.push(value);}}}choices
            };
            if choices.is_empty(){
                resolution.obligations.push(json!({"kind":"missing-compatible-antecedent","reference":reference.value,"path":reference.path}));resolution.cursor+=1;
                return Ok((vec![Task::Resolve(resolution)],None));
            }
            Ok((vec![Task::Choices{resolution,choices,cursor:0}],None))
        },
        Task::Choices{resolution,choices,cursor}=>{
            let Some(choice)=choices.get(cursor)else{return Ok((vec![],None));};
            let reference=&resolution.inventory.references[resolution.cursor];let mut branch=resolution.clone();
            replace(&mut branch.meaning,&reference.path,choice["value"].clone())?;
            branch.bindings.insert(format!("{}:{}",reference.frame,text(&reference.value,"id")?),choice.clone());
            let mut proof=choice.clone();proof["reference"]=reference.value["id"].clone();proof["path"]=json!(reference.path);branch.proofs.push(proof);
            if choice["missingFeatures"].as_array().is_some_and(|v|!v.is_empty()){
                branch.obligations.push(json!({"kind":"antecedent-feature-evidence-required","reference":reference.value["id"],"referent":choice["referent"],"features":choice["missingFeatures"]}));
            }
            branch.cursor+=1;let mut tasks=vec![Task::Resolve(branch)];
            if cursor+1<choices.len(){tasks.push(Task::Choices{resolution,choices,cursor:cursor+1});}Ok((tasks,None))
        },
    }
}

fn retain_context(context:&mut Context,interpretation:&Value,request:&Value,model:&LanguageModel)->Result<(),String>{
    if request.get("sourceWork").is_none()&&request.get("sourceRoots").is_none(){return Ok(());}
    let mut support=roots(request)?;support.extend(model.evidence.iter().cloned());
    for value in interpretation["evidence"].as_array().into_iter().flatten(){if let Some(source)=value.as_str(){support.push(source.into());}}
    support.sort();support.dedup();let source=text(request,"sourceWork")?;
    let meaning=&interpretation["meaning"];
    let assertive=meaning.get("act").is_none()||matches!(meaning["act"].as_str(),Some("assert"|"assertion"));
    if assertive{
        for entity in interpretation["localEntities"].as_array().into_iter().flatten(){
            if entity["localFrame"]!=""{continue;}
            let record=json!({"id":entity["id"],"value":entity["value"],"features":entity["features"],"sourceWork":source,"sourceRoots":support});
            if let Some(previous)=context.referents.iter_mut().find(|r|r["id"]==record["id"]){
                // A correction must be explicit, not an incidental overwrite
                // of a person's identity by a new linguistic interpretation.
                if previous["value"]!=record["value"]||previous["features"]!=record["features"]{continue;}
                add_justification(previous,&record)?;
            }else{context.referents.push(record);}
        }
        let mut atoms=Vec::new();asserted_atoms(meaning,&mut atoms);
        for atom in atoms{
            // Existing acquired grammars commonly emit ordinary Atom arguments.
            // Retain actual lexical mentions as referents without requiring a
            // second entity-marker dialect or inferring unobserved properties.
            for argument in atom["arguments"].as_array().into_iter().flatten(){
                let forms=interpretation["tree"]["nodes"].as_array().into_iter().flatten()
                    .filter(|node|node["controlLexicalMeaning"]==*argument)
                    .filter_map(|node|node["controlLexicalForm"]["features"].as_object()).collect::<Vec<_>>();
                let Some(first)=forms.first()else{continue;};let mut features=(*first).clone();
                features.retain(|key,value|key!="language"&&forms.iter().all(|f|f.get(key)==Some(value)));
                let features=Value::Object(features);
                let record=json!({"id":format!("mentioned:{}",digest("control-discourse-mentioned-meaning",argument)?),"value":argument,"features":features,
                    "sourceWork":source,"sourceRoots":support});
                if let Some(previous)=context.referents.iter_mut().find(|r|r["value"]==*argument){
                    if previous["features"]==features{add_justification(previous,&record)?;}
                }else{context.referents.push(record);}
            }
            let record=json!({"id":digest("control-discourse-source-assertion",&json!({"source":source,"atom":atom,"support":support}))?,
                "atom":atom,"sourceWork":source,"sourceRoots":support});
            if !context.assertions.contains(&record){context.assertions.push(record);}
        }
    }
    seal_context(context)
}

pub(super) fn interpret(request:&Value,cancel:&AtomicBool)->Result<Value,String>{
    let model=read_model(request)?;let mut context=open_context(request.get("context"))?;
    if request.get("grant").is_some_and(|v|!v.is_object()){return Err("E_LANGUAGE_INPUT: physical interpretation grant record".into());}
    let binding=digest("control-language-contextual-input",&json!({"model":model.revision,"text":text(request,"text")?,"language":request["language"],
        "features":request["features"],"rootCategories":request["rootCategories"],"context":context.revision,"sourceWork":request["sourceWork"],"sourceRoots":request["sourceRoots"]}))?;
    let mut state=if let Some(checkpoint)=request.get("checkpoint").filter(|v|!v.is_null()){
        let mut state:State=serde_json::from_value(checkpoint.clone()).map_err(|e|format!("E_LANGUAGE_CONTEXT_CHECKPOINT: {e}"))?;
        if state.schema!="asterion.control.language.interpret/1"||state.binding!=binding{return Err("E_LANGUAGE_CONTEXT_CHECKPOINT: changed source or discourse revision".into());}
        let pin=state.state_digest.clone();seal_state(&mut state)?;if pin!=state.state_digest{return Err("E_LANGUAGE_CONTEXT_CHECKPOINT: corrupted retained interpretation".into());}state
    }else{State{schema:"asterion.control.language.interpret/1".into(),binding,parse_checkpoint:None,parsed:None,parse_diagnostic:None,agenda:VecDeque::new(),alternatives:Vec::new(),total_work:0,state_digest:String::new()}};
    let work=request["grant"]["work"].as_u64().unwrap_or(100000);let memory=request["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20);
    let before=state.total_work;let mut consumed=0u64;let mut suspension:Option<String>=None;
    let retained=bytes(&context)?.saturating_add(bytes(&state)?);
    if retained>=memory{suspension=Some("memory".into());}
    // The acquired grammar and source are pinned by the continuation binding.
    // A grant cannot repair their admitted profile. Rebuilding the same chart
    // only replaces its diagnostic receipt, without advancing its proof; retain
    // that exact checkpoint until a compatible model starts a new interpretation.
    if state.parsed.is_none()&&state.parse_checkpoint.is_some()&&suspension.is_none(){
        if let Some(diagnostic)=state.parse_diagnostic.as_ref().filter(|d|d["policyBoundary"]["kind"]=="acquired-grammar-profile"
            &&d["policyBoundary"]["renewableByPrimitiveGrant"]==false&&d["policyBoundary"]["requiresCompatibleGrammarProfile"]==true){
            suspension=Some(if cancel.load(Ordering::Acquire){"cancelled"}else{diagnostic["suspension"].as_str().unwrap_or("native-verification-resource")}.into());
        }
    }
    if state.parsed.is_none()&&suspension.is_none(){
        let mut inner=request.clone();let object=inner.as_object_mut().unwrap();object.remove("checkpoint");object.remove("context");
        if let Some(checkpoint)=&state.parse_checkpoint{inner["checkpoint"]=checkpoint.clone();}
        if inner.get("grant").is_none(){inner["grant"]=json!({});}inner["grant"]["memoryBytes"]=json!(memory-retained);
        let mut parsed=parser::parse(&inner,cancel)?;
        consumed=parsed["progress"]["grantWork"].as_u64().ok_or("E_LANGUAGE_CONTEXT: source parser work receipt")?;
        state.total_work=state.total_work.checked_add(consumed).ok_or("E_LANGUAGE_RESOURCE: interpretation progress overflow")?;
        if parsed["state"]=="suspended"{
            state.parse_checkpoint=Some(parsed["checkpoint"].clone());parsed.as_object_mut().unwrap().remove("checkpoint");suspension=Some(parsed["suspension"].as_str().unwrap_or("source-parse").to_owned());state.parse_diagnostic=Some(parsed);
        }else{
            if matches!(parsed["state"].as_str(),Some("understood"|"ambiguous"))&&parsed["completeSearch"]==true{
                for interpretation in array(&parsed,"interpretations")?{
                    state.agenda.push_back(Task::Initialize(interpretation.clone()));
                }
            }
            parsed.as_object_mut().unwrap().remove("checkpoint");state.parsed=Some(parsed);state.parse_checkpoint=None;
        }
    }
    let mut resident=bytes(&state)?.saturating_add(bytes(&context)?).saturating_add(bytes(&model)?);
    while suspension.is_none()&&!state.agenda.is_empty(){
        if cancel.load(Ordering::Acquire){suspension=Some("cancelled".into());break;}
        if consumed>=work{suspension=Some("work".into());break;}
        let task=state.agenda.front().unwrap();
        if resident.saturating_add(bytes(task)?.saturating_mul(3))>memory{suspension=Some("memory".into());break;}
        let (tasks,complete)=match transition(task.clone(),&context,cancel){
            Ok(result)=>result,
            Err(error) if error.starts_with("E_CANCELLED")=>{suspension=Some("cancelled".into());break;},
            Err(error)=>return Err(error),
        };
        let mut added=0u64;for task in &tasks{added=added.saturating_add(bytes(task)?);}if let Some(value)=&complete{added=added.saturating_add(bytes(value)?);}
        let next=resident.saturating_sub(bytes(task)?).saturating_add(added);
        if next>memory{suspension=Some("memory".into());break;}
        state.agenda.pop_front();state.agenda.extend(tasks);if let Some(value)=complete{state.alternatives.push(value);}
        resident=next;consumed+=1;state.total_work=state.total_work.checked_add(1).ok_or("E_LANGUAGE_RESOURCE: interpretation progress overflow")?;
    }
    let complete=state.parsed.is_some()&&state.agenda.is_empty()&&suspension.is_none();
    let parsed=state.parsed.as_ref();
    let status=if !complete{"suspended"}else if state.alternatives.is_empty(){parsed.and_then(|p|p["state"].as_str()).unwrap_or("unresolved")}
        else if state.alternatives.len()>1{"ambiguous"}else if state.alternatives[0]["contextComplete"]!=true{"context-required"}
        else if state.alternatives[0]["operationalScopeComplete"]==false{"scope-required"}else{"understood"};
    let status=status.to_owned();
    if status=="understood"{retain_context(&mut context,&state.alternatives[0],request,&model)?;}
    let checkpoint=if !complete{seal_state(&mut state)?;serde_json::to_value(&state).map_err(|e|e.to_string())?}else{Value::Null};
    let source=state.parsed.as_ref().or(state.parse_diagnostic.as_ref()).cloned().unwrap_or(Value::Null);
    Ok(json!({"state":status,"interpretations":state.alternatives,"checkpoint":checkpoint,"suspension":suspension,
        "completeSearch":complete&&state.parsed.as_ref().is_some_and(|p|p["completeSearch"]==true),"sourceInterpretation":source,"policyBoundary":source["policyBoundary"],"verificationDiagnostic":source["verificationDiagnostic"],"sourceSuspension":source["suspension"],
        "contextDependencies":dependencies(&context)?,"context":context,"contextCommitted":status=="understood",
        "progress":{"grantWork":state.total_work-before,"totalWork":state.total_work,"pendingTransitions":state.agenda.len(),"residentEstimateBytes":resident},
        "modelRevision":model.revision,"generalLanguageQualified":false,"worldFactsAsserted":false,
        "externalEffectsAuthorized":false,"scope":"acquired syntax and semantics plus attributed context; all compatible antecedents retained"}))
}

#[cfg(test)]
mod tests{
    use super::*;
    fn context()->Context{
        let value=acquire_context(&json!({"assertions":[
            {"id":"p1","atom":{"predicate":"open","arguments":["a"]},"sourceWork":"observer-a","sourceRoots":["o-a"]},
            {"id":"p2","atom":{"predicate":"open","arguments":["b"]},"sourceWork":"observer-b","sourceRoots":["o-b"]},
            {"id":"n2","atom":{"predicate":"open","arguments":["b"],"negative":true},"sourceWork":"observer-c","sourceRoots":["o-c"]}
        ]})).unwrap();open_context(value.get("context")).unwrap()
    }
    #[test]
    fn quantification_negation_and_modality_preserve_open_world_evidence(){
        let c=context();let cancel=AtomicBool::new(false);
        let body=json!({"predicate":"open","arguments":[{"var":"item"}]});
        let mut q=json!({"kind":"quantified","quantifier":"forall","variable":"item","domain":{"values":["a","b"],"complete":false},"body":body});
        let check=assessment(&q,&c,&BTreeMap::new(),&cancel).unwrap();assert!(!check.yes);assert!(check.no);
        q["domain"]=json!({"values":["a","b"],"complete":true,"sourceWork":"inventory","sourceRoots":["inventory-observation"]});
        let check=assessment(&q,&c,&BTreeMap::new(),&cancel).unwrap();assert!(check.yes&&check.no);assert!(check.evidence.contains("inventory-observation"));
        let neg=assessment(&json!({"kind":"negation","body":{"predicate":"open","arguments":["a"]}}),&c,&BTreeMap::new(),&cancel).unwrap();assert!(!neg.yes&&neg.no);
        let modal=assessment(&json!({"kind":"modal","mode":"possible","body":{"predicate":"open","arguments":["a"]}}),&c,&BTreeMap::new(),&cancel).unwrap();assert!(!modal.yes&&!modal.no);
        let absent=assessment(&json!({"kind":"negation","body":{"predicate":"open","arguments":["c"]}}),&c,&BTreeMap::new(),&cancel).unwrap();assert!(!absent.yes&&!absent.no);
    }
    #[test]
    fn local_hypothetical_entities_do_not_escape_and_shadowed_variables_are_bound(){
        let input=json!({"kind":"conjunction","clauses":[
            {"kind":"negation","body":{"predicate":"owns","arguments":[{"kind":"discourse-entity","id":"speculative","value":"x","features":{}},"book"]}},
            {"predicate":"sees","arguments":[{"kind":"discourse-reference","id":"later","features":{}},"book"]}
        ]});
        let mut collected=Inventory::default();inventory(&input,"","",&mut collected,&AtomicBool::new(false)).unwrap();
        assert_eq!(collected.entities.len(),1);assert_eq!(collected.references.len(),1);assert!(candidate(&collected.references[0],&collected.entities[0]).unwrap().is_none());
        let nested=json!({"kind":"quantified","quantifier":"forall","variable":"x","body":{"kind":"quantified","quantifier":"exists","variable":"x","body":{"predicate":"p","arguments":[{"var":"x"},{"var":"free"}]}}});
        let mut free=BTreeSet::new();let mut records=Vec::new();scopes(&nested,&mut Vec::new(),&mut free,&mut records,"").unwrap();
        assert_eq!(free,BTreeSet::from(["free".to_owned()]));assert_eq!(records[1]["shadowsOuterBinding"],true);
    }
    #[test]
    fn scoped_or_unknown_operators_cannot_turn_attached_atoms_into_world_assertions(){
        let c=context();let cancel=AtomicBool::new(false);let atom=json!({"predicate":"open","arguments":["a"]});
        for kind in ["modal","conditional","quantified","disjunction","unfamiliar-operator"]{
            let meaning=json!({"kind":kind,"act":"assert","atoms":[atom],"body":atom});
            let mut retained=Vec::new();asserted_atoms(&meaning,&mut retained);assert!(retained.is_empty(),"{kind}");
        }
        for kind in ["conditional","unfamiliar-operator"]{
            let check=assessment(&json!({"kind":kind,"predicate":"open","arguments":["a"],"atoms":[atom]}),&c,&BTreeMap::new(),&cancel).unwrap();
            assert!(!check.yes&&!check.no);assert_eq!(check.obligations[0]["scopePreserved"],true);
        }
        let mut retained=Vec::new();asserted_atoms(&json!({"act":"assert","atoms":[{"kind":"conjunction","clauses":[atom,{"kind":"negation","body":atom}]}]}),&mut retained);
        assert_eq!(retained.len(),2);assert_eq!(retained[0]["negative"],Value::Null);assert_eq!(retained[1]["negative"],true);
        let mut question=Vec::new();asserted_atoms(&json!({"act":"query","kind":"conjunction","clauses":[atom]}),&mut question);assert!(question.is_empty());
    }
}
