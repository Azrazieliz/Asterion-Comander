//! Source-grounded construction of NEW multi-file Kotlin components.
//! Product requirements, reviewed architecture, fit examples, candidate
//! selection, and independently held final behavior are distinct. Reuse
//! the existing native acquisition/search/compiler/linker/evaluator, rather
//! than writing a second engineering engine or fake original source.
use super::{digest,nonempty,required,repository,grammar,search,evaluation,observations,resident_bytes,include_parent_memory};
use serde_json::{json,Value};use std::{collections::{BTreeMap,BTreeSet},sync::atomic::{AtomicBool,Ordering}};
const SCHEMA:&str="asterion.control.new-product-construction-cursor/1";
fn arr<'a>(v:&'a Value,k:&str)->Result<&'a Vec<Value>,String>{v[k].as_array().ok_or_else(||format!("E_PRODUCT: {k} array"))}
fn path_ok(path:&str)->bool{!path.is_empty()&&!path.starts_with('/')&&!path.contains('\\')&&path.ends_with(".kt")&&!path.chars().any(char::is_control)&&path.split('/').all(|p|!p.is_empty()&&p!="."&&p!="..")}
fn raw(text:&str)->String{asterion_store::persistence::hash(text.as_bytes())}
fn validate_snapshot(snapshot:&Value)->Result<(),String>{
    nonempty(snapshot,"repositoryId")?;nonempty(snapshot,"revision")?;let mut paths=BTreeSet::new();
    for file in arr(snapshot,"files")?{let path=nonempty(file,"path")?;if path.starts_with('/')||path.contains('\\')||path.split('/').any(|p|p.is_empty()||p=="."||p=="..")||!paths.insert(path){return Err("E_PRODUCT: distinct canonical original source paths".into());}
        let source=file["source"].as_str().ok_or("E_PRODUCT: original source text")?;if file.get("sha256").is_some_and(|pin|pin!=&json!(raw(source))){return Err("E_REVISION: original product source bytes changed".into());}
    }Ok(())
}
const PRIMITIVE_SOURCE:&str=include_str!("kotlin_value_primitives.kt");
const PRIMITIVE_PATH:&str="control/language/KotlinValuePrimitives.kt";
const COLLECTION_SOURCE:&str=include_str!("kotlin_collection_primitives.kt");
const COLLECTION_PATH:&str="control/language/KotlinCollectionPrimitives.kt";
const BASE_PRIMITIVES:usize=19;
fn collection_identity()->Value{json!({"schema":"asterion.control.original-kotlin-collection-vocabulary/1","sourcePath":COLLECTION_PATH,"sourceSha256":raw(COLLECTION_SOURCE),"originalGenericSyntax":true,"applicationBehaviorPredefined":false,"externalModel":false})}
fn primitive_identity()->Value{json!({"schema":"asterion.control.original-kotlin-value-vocabulary/1","sourcePath":PRIMITIVE_PATH,"sourceSha256":raw(PRIMITIVE_SOURCE),"originalGenericSyntax":true,"applicationBehaviorPredefined":false,"externalModel":false})}
/// Use the actual Kotlin frontend on the engine's own original language
/// examples when a greenfield component has no reusable repository code.
/// The result is a grammar of generic operators, not a task-specific target.
fn native_value_kind(kotlin:&str)->&'static str{match kotlin{"Int"=>"number","Boolean"=>"boolean","String"=>"string",v if v.starts_with("List<")=>"array",_=>"any"}}
/// The exact lowered body of a simple primitive is projected over distinct
/// symbolic input positions. No helper call from the engine's own source is
/// permitted to leak into generated app source.
fn project_primitive(v:&Value,parameters:&BTreeMap<String,String>)->Result<Value,String>{
    fn walk(v:&Value,parameters:&BTreeMap<String,String>,bound:&BTreeSet<String>,depth:usize)->Result<Value,String>{
        if depth>=256{return Err("E_RESOURCE: primitive source projection syntax depth".into());}
        if v["op"]=="const"{return Ok(v.clone());}
        if v["op"]=="var"{let name=nonempty(v,"name")?;if bound.contains(&name){return Ok(v.clone());}
            return Ok(json!({"op":"input","path":parameters.get(&name).ok_or("E_SCOPE: primitive body contains an unbound local")?}));}
        if v["op"]=="let"{
            let mut local=bound.clone();let mut bindings=vec![];
            for row in arr(v,"bindings")?{let name=nonempty(row,"name")?;let value=walk(&row["value"],parameters,&local,depth+1)?;
                if !local.insert(name.clone()){return Err("E_SCOPE: primitive local declaration shadowing".into());}bindings.push(json!({"name":name,"value":value}));}
            return Ok(json!({"op":"let","bindings":bindings,"body":walk(&v["body"],parameters,&local,depth+1)?}));
        }
        if matches!(v["op"].as_str(),Some("map"|"filter")){
            let item=nonempty(v,"itemName")?;let mut local=bound.clone();local.insert(item.clone());
            let mut projected=v.clone();projected["value"]=walk(&v["value"],parameters,bound,depth+1)?;
            projected["body"]=walk(&v["body"],parameters,&local,depth+1)?;return Ok(projected);
        }
        if matches!(v["op"].as_str(),Some("iterate"|"match"|"call")){return Err("E_SCOPE: primitive source projection needs exact supported lexical binding".into());}
        Ok(match v{Value::Array(rows)=>Value::Array(rows.iter().map(|row|walk(row,parameters,bound,depth+1)).collect::<Result<_,_>>()?),
            Value::Object(rows)=>Value::Object(rows.iter().map(|(key,row)|Ok((key.clone(),walk(row,parameters,bound,depth+1)?))).collect::<Result<_,String>>()?),_=>v.clone()})
    }
    walk(v,parameters,&BTreeSet::new(),0)
}
fn primitive_template(value:&Value,types:&Value)->Result<Value,String>{
    if value["op"]=="const"{return Ok(value.clone());}
    if value["op"]=="input"{let path=nonempty(value,"path")?;let kind=types[&path].as_str().ok_or("E_TYPE: symbolic primitive operand")?;
        return Ok(json!({"$hole":path,"type":kind,"bind":{}}));}
    Ok(match value{Value::Array(rows)=>Value::Array(rows.iter().map(|row|primitive_template(row,types)).collect::<Result<_,_>>()?),
        Value::Object(rows)=>Value::Object(rows.iter().map(|(key,row)|Ok((key.clone(),primitive_template(row,types)?))).collect::<Result<_,String>>()?),_=>value.clone()})
}
fn insert_qualified(ordered:&mut BTreeMap<String,grammar::Production>,template:Value,result_type:String,requires:BTreeMap<String,String>,roots:BTreeSet<String>)->Result<(),String>{
    let id=digest("control.engineering.production",&json!({"type":result_type,"template":template,"requires":requires}))?;
    if let Some(prior)=ordered.get_mut(&id){let mut old=prior.source_roots.iter().cloned().collect::<BTreeSet<_>>();old.extend(roots);prior.source_roots=old.into_iter().collect();}
    else{ordered.insert(id.clone(),grammar::Production{id,result_type,template,requires,source_roots:roots.into_iter().collect()});}Ok(())
}
/// Generalize only the actual lambda body slot in an original compiler-
/// lowered map. The receiver and named binder are retained verbatim; the
/// scoped hole's type follows the actual source declaration.
fn generalize_map(template:&Value,item_kind:&str,body_kind:&str)->Option<(Value,String)>{
    if matches!(template["op"].as_str(),Some("map"|"filter")){
        let binder=template["itemName"].as_str()?.to_owned();
        let mut result=template.clone();let kind=if template["op"]=="filter"{"boolean"}else{body_kind};result["body"]=json!({"$hole":"__control_original_map_body","type":kind,"bind":BTreeMap::from([(binder.clone(),item_kind.to_owned())])});
        return Some((result,binder));
    }
    if template["op"]=="let"{
        let (body,binder)=generalize_map(&template["body"],item_kind,body_kind)?;let mut result=template.clone();result["body"]=body;return Some((result,binder));
    }None
}
/// Exact source-lowered language primitives preserve their wrapper and
/// operator together, instead of treating JVM integer semantics as optional.
/// The owners' observed input terminals remain separate productions.
fn qualified_primitive_grammar(acquired:&Value,corpus:&Value)->Result<Value,String>{
    let mut result=grammar::Grammar::read(acquired)?;let mut ordered=BTreeMap::<String,grammar::Production>::new();
    for row in corpus.as_array().ok_or("E_PRODUCT: exact primitive projection corpus")?{
        let root=nonempty(row,"sourceRoot")?;let original=&row["program"];
        if result.source_digests.get(&root)!=Some(&digest("control.engineering.source",original)?){return Err("E_PROVENANCE: primitive projection was not acquired from exact source".into());}
        let projected=row.get("primitiveResultKind").is_some();let template=if projected{primitive_template(&original["body"],&row["inputTypes"])?}else{original["body"].clone()};
        let result_type=if projected{nonempty(row,"primitiveResultKind")?}else{nonempty(row,"fitTerminalKind")?};
        let mut roots=BTreeSet::from([root]);for root in row["sourceLineage"].as_array().into_iter().flatten(){roots.insert(root.as_str().ok_or("E_PROVENANCE: primitive lineage")?.to_owned());}
        insert_qualified(&mut ordered,template.clone(),result_type.clone(),BTreeMap::new(),roots.clone())?;
        if let (Some(item_kind),Some(body_kind))=(row["primitiveCollectionItemKind"].as_str(),row["primitiveCollectionOutputKind"].as_str()){
            if let Some((generic,binder))=generalize_map(&template,item_kind,body_kind){
                insert_qualified(&mut ordered,generic,result_type.clone(),BTreeMap::new(),roots.clone())?;
                insert_qualified(&mut ordered,json!({"op":"var","name":binder}),item_kind.to_owned(),BTreeMap::from([(binder,item_kind.to_owned())]),roots)?;
            }
        }
    }
    result.productions=ordered.into_values().collect();result.functions.clear();result.validate()?;super::encode(&result)
}
/// Admit the qualified generic vocabulary without replacing the existing
/// reviewed source derivations or changing the meaning of pending trials.
fn append_primitive_grammar(prior:&Value,qualified:&Value)->Result<Value,String>{
    let mut existing=grammar::Grammar::read(prior)?;let appended=grammar::Grammar::read(qualified)?;
    for (root,pin) in appended.source_digests{
        if existing.source_digests.insert(root,pin.clone()).is_some_and(|old|old!=pin){return Err("E_REVISION: original primitive acquisition source changed".into());}
    }
    for p in appended.productions{
        if let Some(old)=existing.productions.iter_mut().find(|row|row.id==p.id){
            if old.template!=p.template||old.result_type!=p.result_type||old.requires!=p.requires{return Err("E_REVISION: primitive production identity changed".into());}
            let mut roots=old.source_roots.iter().cloned().collect::<BTreeSet<_>>();roots.extend(p.source_roots);old.source_roots=roots.into_iter().collect();
        }else{existing.productions.push(p);}
    }
    existing.validate()?;super::encode(&existing)
}
/// A compact priority schedule can compose *original repository calls*
/// with newly acquired primitives. Preserve their complete admitted source
/// semantics; only closed direct-call productions join the fit vector DAG.
fn mixed_priority_grammar(prior:&Value,qualified:&Value)->Result<Value,String>{
    let original=grammar::Grammar::read(prior)?;let mut priority=grammar::Grammar::read(qualified)?;
    priority.functions=original.functions;
    for (root,pin) in original.source_digests{if priority.source_digests.insert(root,pin.clone()).is_some_and(|old|old!=pin){return Err("E_REVISION: priority original source changed".into());}}
    let mut ids=priority.productions.iter().map(|p|p.id.clone()).collect::<BTreeSet<_>>();
    for p in original.productions{
        if p.template["op"]=="call"&&p.requires.is_empty()&&p.template["name"].as_str().is_some_and(|name|priority.functions.contains_key(name))&&ids.insert(p.id.clone()){
            priority.productions.push(p);
        }
    }
    priority.validate()?;super::encode(&priority)
}
fn fit_value_kind(values:&[&Value])->String{
    let kinds=values.iter().map(|value|{let v=super::analysis::scalar_type(value);if v=="integer"{"number".to_owned()}else{v}}).collect::<BTreeSet<_>>();
    if kinds.len()==1{kinds.into_iter().next().unwrap()}else{"any".into()}
}
fn fit_projection(body:Value,kind:&str,roots:&BTreeSet<String>,types:Value,role:&str)->Result<Value,String>{
    let source=super::program(body,&BTreeMap::new());let projection=digest("control.product.original-fit-value-projection",&json!({"role":role,"kind":kind,"roots":roots,"program":source}))?;
    let mut row=json!({"sourceRoot":format!("fit-value-projection:{projection}"),"sourceLineage":roots,"sourceDigest":digest("control.engineering.source",&source)?,"program":source,"inputTypes":types});
    row[if role=="record-constructor"{"primitiveResultKind"}else{"fitTerminalKind"}]=json!(kind);Ok(row)
}
fn original_input_fields(body:Value,values:&[&Value],roots:&BTreeSet<String>,types:&Value,out:&mut Vec<Value>,depth:usize)->Result<(),String>{
    if depth>=128{return Err("E_RESOURCE: original input value shape depth".into());}
    let kind=fit_value_kind(values);out.push(fit_projection(body.clone(),&kind,roots,types.clone(),"input-terminal")?);
    if let Some(first)=values.first().and_then(|v|v.as_object()){
        if values.iter().all(|v|v.as_object().is_some_and(|o|o.keys().eq(first.keys()))){
            for field in first.keys(){let values=values.iter().map(|v|&v[field]).collect::<Vec<_>>();
                original_input_fields(json!({"op":"get","value":body,"path":format!("/{field}")}),&values,roots,types,out,depth+1)?;}
        }
    }Ok(())
}
fn original_output_shapes(values:&[&Value],roots:&BTreeSet<String>,out:&mut Vec<Value>,depth:usize)->Result<(),String>{
    if depth>=128{return Err("E_RESOURCE: original output value shape depth".into());}
    if let Some(first)=values.first().and_then(|v|v.as_object()).filter(|o|!o.is_empty()){
        if values.iter().all(|v|v.as_object().is_some_and(|o|o.keys().eq(first.keys()))){
            let mut fields=BTreeMap::new();let mut types=BTreeMap::new();
            for (i,field) in first.keys().enumerate(){let field_values=values.iter().map(|v|&v[field]).collect::<Vec<_>>();let kind=fit_value_kind(&field_values);
                let path=format!("/__control_primitive_record_field_{i}");fields.insert(field.clone(),json!({"op":"input","path":path}));types.insert(path,kind);
                original_output_shapes(&field_values,roots,out,depth+1)?;}
            out.push(fit_projection(json!({"op":"record","fields":fields}),"object",roots,json!(types),"record-constructor")?);
        }
    }else if let Some(first)=values.first(){
        // A literal observed unchanged in the original fitting sources is a
        // candidate value, not a held answer or guaranteed invariant.
        if values.iter().all(|value|value==first)&&!first.is_array()&&!first.is_object(){
            out.push(fit_projection(json!({"op":"const","value":first}),&fit_value_kind(values),roots,json!({}),"invariant-fit-literal")?);
        }
    }Ok(())
}
fn fit_input_corpus(component:&Value)->Result<Vec<Value>,String>{
    let fit=observations(&component["fit"],true)?;let mut corpus=vec![];
    let interface=if let Some(row)=component.get("declaration"){row.clone()}else{crate::reasoning::source::kotlin::infer_new_declaration(&nonempty(component,"path")?,component["package"].as_str().ok_or("E_PRODUCT: package")?,&nonempty(component,"name")?,arr(component,"fit")?)?};
    let roots=fit.iter().map(|r|r.source_root.clone()).collect::<BTreeSet<_>>();
    for row in arr(&interface,"parameters")?{
        let name=nonempty(row,"name")?;let path=format!("/{name}");
        let values=fit.iter().map(|r|r.input.get(&name).ok_or("E_EVIDENCE: original fitting interface lacked a parameter")).collect::<Result<Vec<_>,_>>()?;
        let mut types=BTreeMap::new();types.insert(path.clone(),fit_value_kind(&values));
        original_input_fields(json!({"op":"input","path":path}),&values,&roots,&json!(types),&mut corpus,0)?;
    }
    let outputs=fit.iter().map(|row|&row.output).collect::<Vec<_>>();original_output_shapes(&outputs,&roots,&mut corpus,0)?;Ok(corpus)
}
fn primitive_row(index:usize,grant:&Value,protected:&BTreeSet<&str>,cancel:&AtomicBool)->Result<Option<Value>,String>{
    let signatures= [
        ("add",vec!["Int","Int"]),("subtract",vec!["Int","Int"]),("multiply",vec!["Int","Int"]),
        ("quotient",vec!["Int","Int"]),("remainder",vec!["Int","Int"]),("less",vec!["Int","Int"]),("equal",vec!["Int","Int"]),
        ("choose",vec!["Boolean","Int","Int"]),("both",vec!["Boolean","Boolean"]),("either",vec!["Boolean","Boolean"]),("negate",vec!["Boolean"]),
        ("join",vec!["String","String"]),("same",vec!["String","String"]),("select",vec!["Boolean","String","String"]),
        ("zero",vec![]),("one",vec![]),("yes",vec![]),("no",vec![]),("empty",vec![])];
    let collection=[
        ("count",vec!["List<Int>"]),("at",vec!["List<Int>","Int"]),("contains",vec!["List<Int>","Int"]),
        ("pair",vec!["Int","Int"]),("shift",vec!["List<Int>","Int"]),("scale",vec!["List<Int>","Int"]),
        ("below",vec!["List<Int>","Int"]),("atLeast",vec!["List<Int>","Int"]),("appendSuffix",vec!["List<String>","String"]),
        ("retainDifferent",vec!["List<String>","String"]),("invertEach",vec!["List<Boolean>"])];
    if signatures.len()!=BASE_PRIMITIVES{return Err("E_INTEGRITY: original base primitive extent changed".into());}
    let (source,path,repository,signature)=if index<signatures.len(){(PRIMITIVE_SOURCE,PRIMITIVE_PATH,"asterion/control-original-kotlin-vocabulary",signatures.get(index))}
        else{(COLLECTION_SOURCE,COLLECTION_PATH,"asterion/control-original-kotlin-collections",collection.get(index-signatures.len()))};
    let Some((symbol,params))=signature else{return Ok(None);};
    let sha=raw(source);let root=format!("sha256:{sha}");
    if protected.contains(root.as_str()){return Err("E_SCOPE: protected evaluation overlaps primitive syntax source".into());}
    let snapshot=json!({"repositoryId":repository,"revision":sha,"files":[{"path":path,"source":source,"sha256":sha}]});
    if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: original Kotlin language vocabulary".into());}
    let entry=json!({"language":"kotlin","path":path,"symbol":symbol,"parameterTypes":params});
    let linked=repository::import(&json!({"snapshot":snapshot,"entry":entry,"grant":grant}),cancel)?;
    let closure=format!("repository-closure:{}",nonempty(&linked,"closureDigest")?);
    if protected.contains(closure.as_str()){return Err("E_SCOPE: protected evaluation overlaps primitive syntax closure".into());}
    let function=&linked["program"]["functions"][linked["program"]["body"]["name"].as_str().ok_or("E_SOURCE: primitive original function identity")?];
    let mut parameters=BTreeMap::new();let mut types=BTreeMap::new();
    for (i,(name,ty)) in function["parameters"].as_array().ok_or("E_SOURCE: primitive original parameters")?.iter().zip(params).enumerate(){
        let name=name.as_str().ok_or("E_SOURCE: primitive original parameter")?;let path=format!("/__control_primitive_operand_{i}");
        parameters.insert(name.to_owned(),path.clone());types.insert(path,native_value_kind(ty));
    }
    let projected=super::program(project_primitive(&function["body"],&parameters)?,&BTreeMap::new());
    let projection=digest("control.product.original-primitive-projection",&json!({"closure":closure,"program":projected}))?;
    let output=linked["originalEntryBinding"]["returnType"].as_str().ok_or("E_TYPE: original primitive return")?;
    let mut row=json!({"sourceRoot":format!("primitive-projection:{projection}"),"sourceDigest":digest("control.engineering.source",&projected)?,"sourceLineage":[root,closure],"program":projected,"inputTypes":types,"primitiveResultKind":native_value_kind(output)});
    if let (Some(input),Some(output))=(params.first().and_then(|ty|ty.strip_prefix("List<")?.strip_suffix('>')),output.strip_prefix("List<").and_then(|ty|ty.strip_suffix('>'))){
        row["primitiveCollectionItemKind"]=json!(native_value_kind(input));row["primitiveCollectionOutputKind"]=json!(native_value_kind(output));
    }
    Ok(Some(row))
}
fn reference_tier(reference:&Value)->Result<u64,String>{
    match reference.get("tier"){None=>Ok(0),Some(value)=>value.as_u64().ok_or("E_PRODUCT: exact reference admission tier".into())}
}
/// Expand the source vocabulary without resetting previously explored
/// fitting programs. The native search's append-only refinement preserves
/// rejected terms, original fit results and the unresolved frontier.
fn widen(state:&mut Value,component:&Value,search_result:&Value)->Result<bool,String>{
    let refs=arr(component,"references")?;let at=state["referenceIndex"].as_u64().ok_or("E_PRODUCT: reference cursor")?as usize;
    let primitive_fallback=at>=refs.len()&&!refs.is_empty()&&state["primitiveFallbackAdmitted"]!=true;
    let next_tier=if let Some(next)=refs.get(at){
        let tier=reference_tier(next)?;
        if tier<=state["activeReferenceTier"].as_u64().unwrap_or(0){return Err("E_PRODUCT: reference admission did not advance".into());}tier
    }else if primitive_fallback{state["activeReferenceTier"].as_u64().unwrap_or(0).saturating_add(1)}else{return Ok(false);};
    if primitive_fallback{state["primitiveFallbackAdmitted"]=json!(true);state["primitiveIndex"]=json!(0);}
    state["widenSearch"]=search_result["checkpoint"].clone();state["tierStartExpanded"]=search_result["receipt"]["expandedTotal"].clone();
    state["activeReferenceTier"]=json!(next_tier);state["tierSchedulingWork"]=json!(0);
    state["widenings"]=json!(state["widenings"].as_u64().unwrap_or(0).saturating_add(1));
    state["corpus"]=json!([]);for key in ["candidate","proposed","linked","searchCursor"]{state.as_object_mut().unwrap().remove(key);}
    phase(state,"references");Ok(true)
}
/// Architecture proposal: infer actual value interfaces and nominal record
/// types from fit examples, retain requirement wording and explicit source
/// dependency graph. This is not a claim that the original ideas are
/// already fully understood or that any files have been created.
pub(super) fn design(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
    let original=nonempty(q,"originalObjective")?;let base=required(q,"snapshot")?;validate_snapshot(base)?;
    if let Some(reference)=q.get("referenceSnapshot"){validate_snapshot(reference)?;}
    let mut requirements=BTreeMap::<String,Value>::new();let mut constraints=BTreeSet::new();
    for row in arr(q,"requirements")?{if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: product requirements".into());}
        let id=nonempty(row,"id")?;let source=nonempty(row,"sourceRoot")?;let text=nonempty(row,"text")?;
        let span=row["sourceSpan"].as_array().filter(|v|v.len()==2).ok_or("E_PRODUCT: exact original requirement span")?;
        let a=span[0].as_u64().and_then(|v|usize::try_from(v).ok()).ok_or("E_PRODUCT: source start")?;
        let b=span[1].as_u64().and_then(|v|usize::try_from(v).ok()).ok_or("E_PRODUCT: source end")?;
        if original.get(a..b)!=Some(text.as_str())||requirements.contains_key(&id){return Err("E_PRODUCT: original requirement changed or repeated".into());}
        if row["kind"]=="constraint"{constraints.insert(id.clone());}else if row["kind"]!="responsibility"{return Err("E_PRODUCT: responsibility or constraint required".into());}
        requirements.insert(id,json!({"id":row["id"],"sourceRoot":source,"sourceSpan":[a,b],"text":text,"kind":row["kind"]}));
    }
    if requirements.is_empty(){return Err("E_PRODUCT: original requirement evidence".into());}
    let mut paths=base["files"].as_array().unwrap().iter().filter_map(|row|row["path"].as_str()).map(str::to_owned).collect::<BTreeSet<_>>();
    let mut prior=BTreeMap::<String,String>::new();let mut coverage=constraints.clone();let mut graph=vec![];let mut declarations=vec![];
    let(mut fitted,mut selected,mut evaluated)=(BTreeSet::new(),BTreeSet::new(),BTreeSet::new());
    for component in arr(q,"components")?{if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: product component design".into());}
        let id=nonempty(component,"id")?;let path=nonempty(component,"path")?;let name=nonempty(component,"name")?;let package=component["package"].as_str().ok_or("E_PRODUCT: approved package")?;
        if !path_ok(&path)||paths.contains(&path)||prior.contains_key(&id){return Err("E_PRODUCT: new component must use a distinct original-absent Kotlin file".into());}
        let mapped=arr(component,"requirementIds")?.iter().map(|row|row.as_str().filter(|id|requirements.contains_key(*id)).map(str::to_owned).ok_or("E_PRODUCT: component lacks original requirement identity")).collect::<Result<BTreeSet<_>,_>>()?;
        if mapped.is_empty(){return Err("E_PRODUCT: component without original responsibility".into());}coverage.extend(mapped.iter().cloned());
        let fit=arr(component,"fit")?;let selection=arr(component,"selection")?;let final_cases=arr(component,"evaluation")?;
        if fit.is_empty()||selection.is_empty()||final_cases.is_empty(){return Err("E_EVIDENCE: original fit, separate candidate selection, separate final component assessment required".into());}
        for row in observations(&json!(fit),true)?{fitted.insert(row.source_root);}
        for row in observations(&json!(selection),false)?{if row.partition=="fit"{return Err("E_SCOPE: product selection cannot contain fitting cases".into());}selected.insert(row.source_root);}
        for row in observations(&json!(final_cases),false)?{if row.partition=="fit"{return Err("E_SCOPE: final product assessment cannot contain fitting cases".into());}evaluated.insert(row.source_root);}
        let declaration=if let Some(value)=component.get("declaration"){if value["path"]!=path||value["name"]!=name||value["package"]!=package{return Err("E_PRODUCT: explicit reviewed declaration identity changed".into());}value.clone()}
            else{crate::reasoning::source::kotlin::infer_new_declaration(&path,package,&name,fit)?};
        let refs=arr(component,"references")?;
        let mut previous_tier=0u64;let mut source_entries=BTreeSet::new();
        for (reference_index,reference) in refs.iter().enumerate(){let tier=reference_tier(reference)?;
            if reference_index==0&&tier!=0||tier<previous_tier{return Err("E_PRODUCT: source admission tiers must start at zero and be ordered".into());}
            previous_tier=tier;
            let source_identity=digest("control.product.reference-identity",&json!({"scope":reference["scope"],"entry":reference["entry"]}))?;
            if !source_entries.insert(source_identity){return Err("E_PRODUCT: duplicate original reference identity".into());}
            let scope=nonempty(reference,"scope")?;let entry=required(reference,"entry")?;let ref_path=nonempty(entry,"path")?;
            if !matches!(scope.as_str(),"base"|"reference"|"draft")||scope=="reference"&&q.get("referenceSnapshot").is_none(){return Err("E_SCOPE: product reference source ownership".into());}
            if scope=="draft"{
                let Some(dep)=prior.iter().find(|(_,p)|**p==ref_path).map(|(id,_)|id.clone())else{return Err("E_PRODUCT: new component dependency must already precede its consumer".into());};
                let mut edge=json!({"from":id,"dependsOn":dep,"sourcePath":ref_path,"dependencyKind":"new-component"});
                if reference.get("tier").is_some(){edge["admissionTier"]=json!(tier);}graph.push(edge);
            }else{let mut edge=json!({"from":id,"sourcePath":ref_path,"dependencyKind":"original-source-mechanism","scope":scope});
                if reference.get("tier").is_some(){edge["admissionTier"]=json!(tier);}graph.push(edge);}
        }
        paths.insert(path.clone());prior.insert(id.clone(),path);
        let mut row=json!({"component":id,"requirementIds":mapped,"declaration":declaration,"fitSourceCount":fit.len(),"selectionSourceCount":selection.len(),"finalSourceCount":final_cases.len(),"originalReferences":refs});
        if refs.is_empty(){row["sourceIndependentVocabulary"]=primitive_identity();}
        declarations.push(row);
    }
    if declarations.is_empty()||coverage.len()!=requirements.len(){return Err("E_PRODUCT: uncovered original product responsibilities".into());}
    if !fitted.is_disjoint(&selected)||!fitted.is_disjoint(&evaluated)||!selected.is_disjoint(&evaluated){return Err("E_SCOPE: product fit, candidate selection and final evaluation source identities must be disjoint".into());}
    let body=json!({"schema":"asterion.control.product-architecture-proposal/1","originalObjective":original,"requirements":requirements,"globalConstraints":constraints,
        "baseSnapshotDigest":digest("control.product.original-snapshot",base)?,"referenceSnapshotDigest":q.get("referenceSnapshot").map(|v|digest("control.product.reference-snapshot",v)).transpose()?,
        "components":declarations,"dependencyGraph":graph,"behaviorEvidenceDigest":digest("control.product.component-behaviors",&q["components"])?,
        "ownerReviewRequired":true,"originalSourceModified":false,"publicationAuthorized":false,"generalArchitectureQualified":false});
    Ok(json!({"design":body,"designDigest":digest("control.product.architecture",&body)?,"state":"architecture-proposed","canonicalWrite":false,"externalEffectsAuthorized":false}))
}
fn binding(q:&Value)->Result<String,String>{
    // Bind the actual protected product definition and source identity, not
    // mutable host transport envelopes, request IDs, or new physical grants.
    // The owning host independently revalidates the reviewed source lease.
    let mut scoped=serde_json::Map::new();
    for field in ["originalObjective","snapshot","referenceSnapshot","requirements","components","designDigest","ownerApprovedDesign"]{
        if let Some(value)=q.get(field){scoped.insert(field.into(),value.clone());}
    }
    digest("control.product.construction-input",&Value::Object(scoped))
}
fn suspended(state:&Value,blocker:Value)->Result<Value,String>{Ok(json!({"state":"suspended","schema":"asterion.control.new-product-construction/1",
    "checkpoint":{"state":state,"digest":digest("control.product.construction-cursor",state)?},"blocker":blocker,
    "progress":{"component":state["index"],"stage":state["phase"],"completedComponents":state["generated"].as_array().map_or(0,Vec::len),"referenceTier":state["activeReferenceTier"],"referenceIndex":state["referenceIndex"],"sourceWidenings":state["widenings"],"primitiveSeedAttempts":state["primitiveSeedAttempts"],"primitiveSeedOutcome":state["primitiveSeedOutcome"],"elementSeedAttempts":state["elementSeedAttempts"],"elementSeedOutcome":state["elementSeedOutcome"],"candidateRejections":state["rejections"].as_array().map_or(0,Vec::len)},"objectiveComplete":false,"publicationAuthorized":false,"externalEffectsAuthorized":false}))}
fn draft(q:&Value,s:&Value,extra:Option<&Value>)->Result<Value,String>{
    let mut base=q["snapshot"].clone();let rows=base["files"].as_array_mut().ok_or("E_PRODUCT: original source snapshot")?;
    let mut paths=rows.iter().filter_map(|row|row["path"].as_str()).map(str::to_owned).collect::<BTreeSet<_>>();
    for file in s["generated"].as_array().ok_or("E_PRODUCT: generated source units")?.iter().map(|row|&row["source"]).chain(extra.into_iter()){
        let path=nonempty(file,"path")?;let source=nonempty(file,"source")?;if !paths.insert(path.clone())||file["sha256"]!=raw(&source){return Err("E_REVISION: constructed source identity changed".into());}
        rows.push(json!({"path":path,"source":source,"sha256":file["sha256"]}));
    }
    base["revision"]=json!(format!("constructed:{}",digest("control.product.isolated-source",&base["files"])?));Ok(base)
}
fn canonical_plan_bytes(value:&Value,out:&mut Vec<u8>)->Result<(),String>{
    match value{
        Value::Object(rows)=>{
            out.push(b'{');let keys=rows.keys().collect::<BTreeSet<_>>();
            for (i,key) in keys.into_iter().enumerate(){if i>0{out.push(b',');}serde_json::to_writer(&mut *out,key).map_err(|e|e.to_string())?;out.push(b':');canonical_plan_bytes(&rows[key],out)?;}out.push(b'}');
        },Value::Array(rows)=>{out.push(b'[');for(i,row)in rows.iter().enumerate(){if i>0{out.push(b',');}canonical_plan_bytes(row,out)?;}out.push(b']');},
        _=>serde_json::to_writer(out,value).map_err(|e|e.to_string())?,
    }Ok(())
}
fn result(q:&Value,s:&Value,status:&str)->Result<Value,String>{
    let isolated=draft(q,s,None)?;
    let isolated_digest=digest("control.product.isolated-source-manifest",&isolated["files"])?;
    let mut report=json!({"schema":"asterion.control.new-product-construction/1","state":status,
        "design":s["design"],"completedComponents":s["generated"],"finalAssessments":s["finalResults"],"isolatedSnapshotDigest":isolated_digest,
        "isolatedRevision":isolated["revision"],"originalSnapshotModified":false,"publicationAuthorized":false,"externalEffectsAuthorized":false,"generalEngineeringQualified":false,
        "objectiveComplete":false,"complete":true});
    if status=="new-components-independently-assessed"{
        let mut modules=BTreeMap::<String,Value>::new();let mut generated_files=vec![];let mut unplaced=vec![];
        for (i,component) in s["design"]["components"].as_array().into_iter().flatten().enumerate(){
            let placement=&component["declaration"]["sourceModulePlacement"];
            if !placement.is_object(){unplaced.push(component["component"].clone());continue;}
            let key=nonempty(placement,"moduleDirectory").or_else(|_|if placement["moduleDirectory"]==""{Ok(String::new())}else{Err("E_PRODUCT: build module identity".to_owned())})?;
            modules.entry(key).or_insert_with(||placement.clone());
            let created=&s["generated"][i]["source"];generated_files.push(json!({"path":created["path"],"sha256":created["sha256"]}));
        }
        if !modules.is_empty(){
            let mut original_pins=vec![];
            for row in arr(&q["snapshot"],"files")?{let path=nonempty(row,"path")?;let source=row["source"].as_str().ok_or("E_PRODUCT: original source bytes missing")?;
                original_pins.push(json!({"path":path,"sha256":raw(source)}));}
            original_pins.sort_by_key(|row|row["path"].as_str().unwrap_or("").to_owned());
            let mut plan=json!({"schema":"asterion.control.reviewed-product-build-plan/1",
                "isolatedSnapshotDigest":isolated_digest,"reviewedRepositoryId":q["snapshot"]["repositoryId"],"reviewedRepositoryRevision":q["snapshot"]["revision"],"originalSourcePins":original_pins,"modules":modules.into_values().collect::<Vec<_>>(),"generatedFiles":generated_files,"allComponentsMapped":unplaced.is_empty(),"unplacedComponents":unplaced,
                "requiredGate":"reviewed-offline-gradle-v1","ownerConfiguredTasksRequired":true,"ownerApprovalRequired":true,
                "buildExecutionObserved":false,"installationAuthorized":false,"publicationAuthorized":false,"externalEffectsAuthorized":false});
            // Independently reproducible canonical plan bytes. The trusted
            // host must separately bind the owner's exact plan approval.
            let mut serialized=vec![];canonical_plan_bytes(&plan,&mut serialized)?;
            plan["planSha256"]=json!(asterion_store::persistence::hash(&serialized));report["buildVerificationPlan"]=plan;
        }
    }
    // A retained repository Work task already owns immutable source
    // references. Persist only the genuinely new source files and assessment
    // instead of duplicating every decrypted original source file.
    if q["retainedRepository"]!=true{report["isolatedSnapshot"]=isolated;}
    Ok(report)
}
fn child_blocker(result:&Value,reserved:u64)->Value{let mut b=result.get("blocker").or_else(||result.get("reason")).cloned().unwrap_or(Value::Null);include_parent_memory(&mut b,reserved);b}
fn phase(s:&mut Value,value:&str){s["phase"]=json!(value);if let Some(o)=s.as_object_mut(){o.remove("inner");}}
fn resume_after_candidate_rejection(state:&mut Value,cursor:Value){
    let element=state["elementSeedCursor"].take();
    if element.is_object(){state["elementSearchCursor"]=cursor;phase(state,"element-seed");state["inner"]=element;return;}
    let next_seed=state["primitiveSeedCursor"].take();
    if next_seed.is_object(){state["primitiveSearchCursor"]=cursor;phase(state,"primitive-seed");state["inner"]=next_seed;}
    else{phase(state,"construct");state["inner"]=cursor;}
}
fn cases<'a>(component:&'a Value,key:&str)->Result<&'a Value,String>{required(component,key)}
fn reference_snapshot<'a>(q:&'a Value,scope:&str,current:&'a Value)->Result<&'a Value,String>{match scope{"base"=>required(q,"snapshot"),"reference"=>required(q,"referenceSnapshot"),"draft"=>Ok(current),_=>Err("E_SCOPE: product source reference".into())}}
/// One renewable stage per invocation. Fit frontier, generated exact source,
/// independent interpreter and final multi-component checks survive release.
pub(super) fn run(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
    let pin=binding(q)?;
    let mut state=if let Some(cursor)=q.get("checkpoint"){
        let s=&cursor["state"];if cursor["digest"]!=digest("control.product.construction-cursor",s)?||s["binding"]!=pin||s["schema"]!=SCHEMA{return Err("E_REVISION: original product design or cursor changed".into());}s.clone()
    }else{
        let design=design(q,cancel)?;
        if q["ownerApprovedDesign"]!=true||q["designDigest"]!=design["designDigest"]{return Err("E_SCOPE: exact reviewed product architecture required before construction".into());}
        json!({"schema":SCHEMA,"binding":pin,"design":design["design"],"index":0,"phase":"references","referenceIndex":0,"activeReferenceTier":0,"tierStartExpanded":0,"tierSchedulingWork":0,"widenings":0,"corpus":[],"linkedDependencies":[],"generated":[],"finalResults":[],"rejections":[]})
    };
    if cancel.load(Ordering::Acquire){return suspended(&state,json!({"kind":"interrupted"}));}
    let reserve=resident_bytes(q)?.saturating_mul(2).saturating_add(resident_bytes(&state)?.saturating_mul(2));
    let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(256<<20);let Some(available)=memory.checked_sub(reserve).filter(|v|*v>0)else{return suspended(&state,json!({"kind":"memory","minimumMemoryBytes":reserve.saturating_add(1)}));};
    let mut grant=q.get("grant").cloned().unwrap_or_else(||json!({}));grant["memoryBytes"]=json!(available);
    let components=arr(q,"components")?;let index=state["index"].as_u64().ok_or("E_PRODUCT: component cursor")?as usize;
    let stage=state["phase"].as_str().ok_or("E_PRODUCT: phase")?.to_owned();
    if index>=components.len()&&!matches!(stage.as_str(),"final"|"final-candidate"){return Err("E_PRODUCT: component cursor outside approved architecture".into());}
    let component=components.get(index);
    let current=draft(q,&state,None)?;
    let protected=components.iter().flat_map(|row|["selection","evaluation"].into_iter().flat_map(|key|row[key].as_array().into_iter().flatten())).filter_map(|row|row["sourceRoot"].as_str()).collect::<BTreeSet<_>>();
    match stage.as_str(){
        "references"=>{
            let component=component.unwrap();let refs=arr(component,"references")?;let at=state["referenceIndex"].as_u64().ok_or("E_PRODUCT: reference cursor")?as usize;
            if refs.is_empty()||state["primitiveFallbackAdmitted"]==true{
                if refs.is_empty()&&state["design"]["components"][index]["sourceIndependentVocabulary"]!=primitive_identity(){return Err("E_REVISION: original generic Kotlin vocabulary changed".into());}
                let primitive=state["primitiveIndex"].as_u64().unwrap_or(0)as usize;
                if let Some(row)=primitive_row(primitive,&grant,&protected,cancel)?{
                    state["corpus"].as_array_mut().ok_or("E_PRODUCT: primitive source corpus")?.push(row);state["primitiveIndex"]=json!(primitive+1);
                }else{
                    state["corpus"].as_array_mut().ok_or("E_PRODUCT: primitive source corpus")?.extend(fit_input_corpus(component)?);phase(&mut state,"acquire");
                }
                return suspended(&state,Value::Null);
            }
            if at>=refs.len()||reference_tier(&refs[at])?>state["activeReferenceTier"].as_u64().unwrap_or(0){
                // Reusable source mechanisms are not definitions of the new
                // product's parameter names. Admit exact original fitting
                // input projections (including nested fields) once, alongside
                // the first reviewed source vocabulary. Independent outcomes
                // never enter the grammar.
                if state["targetInputProjectionsAdmitted"]!=true{
                    let terminals=fit_input_corpus(component)?.into_iter().filter(|row|row["fitTerminalKind"].is_string()&&row["program"]["body"]["op"]!="const").collect::<Vec<_>>();
                    state["corpus"].as_array_mut().ok_or("E_PRODUCT: original fitting input projection corpus")?.extend(terminals);
                    state["targetInputProjectionsAdmitted"]=json!(true);
                }
                phase(&mut state,"acquire");return suspended(&state,Value::Null);
            }
            let reference=&refs[at];let scope=nonempty(reference,"scope")?;
            let source=reference_snapshot(q,&scope,&current)?;
            let linked=repository::import(&json!({"snapshot":source,"entry":reference["entry"],"grant":grant}),cancel)?;
            let root=format!("repository-closure:{}",nonempty(&linked,"closureDigest")?);
            let lineage=linked["sourceClosure"].as_array().into_iter().flatten().filter_map(|row|row["sourceSha256"].as_str()).map(|sha|format!("sha256:{sha}")).collect::<Vec<_>>();
            if protected.contains(root.as_str())||lineage.iter().any(|source|protected.contains(source.as_str())){return Err("E_SCOPE: independently protected product assessment enters source acquisition".into());}
            state["corpus"].as_array_mut().unwrap().push(json!({"sourceRoot":root,"sourceDigest":linked["programDigest"],"sourceLineage":lineage,"program":linked["program"]}));
            // Only already present original or previously constructed source
            // units can be emitted as source-owned calls in the new module.
            if scope!="reference"{state["linkedDependencies"].as_array_mut().unwrap().push(linked);}
            state["referenceIndex"]=json!(at+1);
        },
        "acquire"=>{
            let request=if let Some(cp)=state.get("inner"){json!({"checkpoint":cp,"grant":grant})}else{let start=if let Some(component)=component.filter(|c|c["references"].as_array().is_some_and(Vec::is_empty)){
                    let outputs=component["fit"].as_array().unwrap().iter().map(|row|&row["output"]).collect::<Vec<_>>();fit_value_kind(&outputs)
                }else{"any".into()};
                let mut request=json!({"corpus":state["corpus"],"start":start,"grant":grant});
                if state["widenSearch"].is_object()&&state["primitiveFallbackAdmitted"]!=true{request["prior"]=state["grammar"].clone();}request};
            let r=grammar::acquire_grammar(&request,cancel)?;
            if r["state"]!="acquired"{state["inner"]=r["checkpoint"].clone();return suspended(&state,child_blocker(&r,reserve));}
            let primitive_fallback=state["primitiveFallbackAdmitted"]==true;
            let primitive_mode=primitive_fallback||component.is_some_and(|c|c["references"].as_array().is_some_and(Vec::is_empty));
            if primitive_mode{
                let qualified=qualified_primitive_grammar(&r["grammar"],&state["corpus"])?;
                if primitive_fallback{
                    state["primitivePriorityGrammar"]=mixed_priority_grammar(&state["grammar"],&qualified)?;
                    state["grammar"]=append_primitive_grammar(&state["grammar"],&qualified)?;
                }else{state["grammar"]=qualified;}
            }else{state["grammar"]=r["grammar"].clone();}
            state["corpus"]=json!([]);phase(&mut state,if primitive_mode{"element-seed"}else{"construct"});
            if state["widenSearch"].is_object(){
                let old=state["widenSearch"].take();
                let refined=search::refine(&json!({"checkpoint":old,"grammar":state["grammar"]}))?;
                if primitive_fallback{state["primitiveSearchCursor"]=refined["checkpoint"].clone();}else{state["inner"]=refined["checkpoint"].clone();}
                state["lastSourceRefinement"]=json!({"sourceExtended":refined["sourceExtended"],"previousRejectedTrialsRevisited":refined["previousRejectedTrialsRevisited"],"previousFitObservationsReplayed":refined["previousFitObservationsReplayed"]});
            }
        },
        "element-seed"=>{
            let component=component.unwrap();let seed=super::element_fit_search::resume(&state["grammar"],&component["fit"],state.get("inner"),&grant,cancel)?;
            state["elementSeedOutcome"]=seed["state"].clone();state["elementSeedAttempts"]=seed["attempted"].clone();
            if seed["state"]=="suspended"{state["inner"]=seed["checkpoint"].clone();return suspended(&state,child_blocker(&seed,reserve));}
            let prior=state["elementSearchCursor"].take();let prior=if prior.is_object(){prior}else{state["primitiveSearchCursor"].take()};
            if seed["state"]=="seed"{
                phase(&mut state,"construct");let cursor=if prior.is_object(){prior}else{search::start_search(&json!({"operation":"cognition.engineering.construct","grammar":state["grammar"],"observations":component["fit"],"grant":grant}),false)?};
                state["elementSeedCursor"]=seed["checkpoint"].clone();state["inner"]=search::prioritize_primitive_seed(&cursor,&seed)?;
            }else{
                phase(&mut state,"primitive-seed");if prior.is_object(){state["primitiveSearchCursor"]=prior;}
            }
        },
        "primitive-seed"=>{
            let component=component.unwrap();let priority=state.get("primitivePriorityGrammar").unwrap_or(&state["grammar"]);let seed=super::primitive_fit_search::resume(priority,&component["fit"],state.get("inner"),&grant,cancel)?;
            state["primitiveSeedAttempts"]=seed["attempted"].clone();state["primitiveSeedOutcome"]=seed["state"].clone();
            if seed["state"]=="suspended"{state["inner"]=seed["checkpoint"].clone();return suspended(&state,child_blocker(&seed,reserve));}
            phase(&mut state,"construct");
            let normal=state["primitiveSearchCursor"].take();
            if seed["state"]=="seed"{
                let cursor=if normal.is_object(){normal}else{search::start_search(&json!({"operation":"cognition.engineering.construct","grammar":state["grammar"],"observations":component["fit"],"grant":grant}),false)?};
                state["primitiveSeedCursor"]=seed["checkpoint"].clone();state["inner"]=search::prioritize_primitive_seed(&cursor,&seed)?;
            }else if normal.is_object(){state["inner"]=normal;}
        },
        "construct"=>{
            let component=component.unwrap();
            let cursor=if let Some(c)=state.get("inner"){c.clone()}else{search::start_search(&json!({"operation":"cognition.engineering.construct","grammar":state["grammar"],"observations":component["fit"],"grant":grant}),false)?};
            let mut search_grant=grant.clone();
            let reviewed_total=component["references"].as_array().map_or(0,Vec::len)as u64;
            let pending_sources=state["referenceIndex"].as_u64().unwrap_or(0)<reviewed_total||reviewed_total>0&&state["primitiveFallbackAdmitted"]!=true;
            let quota=(state["grammar"]["productions"].as_array().map_or(1,Vec::len).max(1)as u64*4).max(if state["referenceIndex"].as_u64().unwrap_or(0)>=reviewed_total{128}else{32});
            // Give the first source tier a bounded scheduling slice, using
            // the host's lower allowance when necessary. This does not prune
            // the search; the next tier extends its existing sealed frontier.
            if pending_sources{search_grant["steps"]=json!(grant["steps"].as_u64().unwrap_or(4096).min(quota));}
            let r=search::resume_search(&cursor,&search_grant,cancel)?;
            state["tierSchedulingWork"]=json!(state["tierSchedulingWork"].as_u64().unwrap_or(0).saturating_add(r["receipt"]["schedulingStepsThisGrant"].as_u64().unwrap_or(0)));
            match r["state"].as_str(){
                Some("candidate")=>{state["candidate"]=r["candidate"].clone();state["searchCursor"]=r["checkpoint"].clone();phase(&mut state,"emit");},
                Some("suspended")=>{
                    // An expanding source vocabulary is a scheduling choice,
                    // not a ceiling on search. Widen only at a work boundary
                    // after the initial grammar has received proportionate
                    // exploration; do not throw away previous search trials.
                    let explored=r["receipt"]["expandedTotal"].as_u64().unwrap_or(0).saturating_sub(state["tierStartExpanded"].as_u64().unwrap_or(0));
                    let threshold=quota;
                    if r["reason"]["kind"]=="work-grant"&&(explored>=threshold||state["tierSchedulingWork"].as_u64().unwrap_or(0)>=quota)&&widen(&mut state,component,&r)?{return suspended(&state,Value::Null);}
                    state["inner"]=r["checkpoint"].clone();return suspended(&state,child_blocker(&r,reserve));
                },
                Some("grammar-exhausted"|"blocked") if widen(&mut state,component,&r)?=>{return suspended(&state,Value::Null);},
                _=>{state["constructionFailure"]=r["reason"].clone();return result(q,&state,"construction-unresolved");}
            }
        },
        "emit"=>{
            let declaration=&state["design"]["components"][index]["declaration"];let candidate=state["candidate"].clone();
            super::analysis::pure_closed(&candidate["program"])?;
            match crate::reasoning::source::kotlin::emit_new(declaration,&candidate["program"],state["linkedDependencies"].as_array().unwrap()){
                Ok(source)=>{state["proposed"]=source;phase(&mut state,"link");},
                Err(error) if error.starts_with("E_UNSUPPORTED")||error.starts_with("E_TYPE")||error.starts_with("E_SCOPE")=>{
                    state["rejections"].as_array_mut().unwrap().push(json!({"component":index,"programDigest":candidate["programDigest"],"reason":error}));
                    let cursor=state["searchCursor"].take();resume_after_candidate_rejection(&mut state,cursor);
                },
                Err(error)=>return Err(error),
            }
        },
        "link"=>{
            let proposed=state["proposed"].clone();let candidate_snapshot=draft(q,&state,Some(&proposed))?;
            match repository::import(&json!({"snapshot":candidate_snapshot,"entry":proposed["entry"],"grant":grant}),cancel){
                Ok(linked)=>{state["linked"]=linked;phase(&mut state,"select");},
                Err(error) if error.starts_with("E_UNSUPPORTED")||error.starts_with("E_TYPE")||error.starts_with("E_SCOPE")||error.starts_with("E_SOURCE")=>{
                    let program_digest=state["candidate"]["programDigest"].clone();state["rejections"].as_array_mut().unwrap().push(json!({"component":index,"programDigest":program_digest,"reason":error}));
                    let cursor=state["searchCursor"].take();resume_after_candidate_rejection(&mut state,cursor);
                },
                Err(error)=>return Err(error),
            }
        },
        "select"=>{
            let component=component.unwrap();let roots=state["candidate"]["trainingRoots"].clone();
            let cursor=if let Some(c)=state.get("inner"){c.clone()}else{evaluation::start_evaluation(&json!({"program":state["linked"]["program"],"cases":cases(component,"selection")?,"trainingRoots":roots}))?};
            let r=evaluation::resume_evaluation(&cursor,&grant,cancel)?;
            if r["state"]=="suspended"{state["inner"]=r["checkpoint"].clone();return suspended(&state,child_blocker(&r,reserve));}
            if r["state"]!="evaluated"||r["passed"]!=true{
                let program_digest=state["candidate"]["programDigest"].clone();state["rejections"].as_array_mut().unwrap().push(json!({"component":index,"programDigest":program_digest,"reason":"candidate source did not pass separate selection"}));
                let cursor=state["searchCursor"].take();resume_after_candidate_rejection(&mut state,cursor);return suspended(&state,Value::Null);
            }
            let mut generated=json!({"component":component["id"],"source":state["proposed"],"candidateProgram":state["candidate"]["program"],"trainingRoots":roots,
                "linkedProgramDigest":state["linked"]["programDigest"],"selectionReceipt":r,"independentFinalEvaluationPending":true,
                "referenceAdmission":{"admitted":state["referenceIndex"],"reviewedTotal":component["references"].as_array().map_or(0,Vec::len),"tier":state["activeReferenceTier"],"widenings":state["widenings"],"lastSourceRefinement":state["lastSourceRefinement"],"primitiveSourcesAdmitted":state["primitiveIndex"].as_u64().unwrap_or(0),"primitiveSeedAttempts":state["primitiveSeedAttempts"].as_u64().unwrap_or(0),"elementSeedAttempts":state["elementSeedAttempts"].as_u64().unwrap_or(0),"elementSeedOutcome":state["elementSeedOutcome"]}});
            if state["primitiveFallbackAdmitted"]==true{generated["referenceAdmission"]["independentPrimitiveFallback"]=primitive_identity();}
            if state["primitiveIndex"].as_u64().unwrap_or(0)>BASE_PRIMITIVES as u64{generated["referenceAdmission"]["originalCollectionVocabulary"]=collection_identity();}
            state["generated"].as_array_mut().unwrap().push(generated);
            let next=index+1;state["index"]=json!(next);state["referenceIndex"]=json!(0);state["primitiveIndex"]=json!(0);state["primitiveFallbackAdmitted"]=json!(false);state["targetInputProjectionsAdmitted"]=json!(false);state["primitiveSeedAttempts"]=json!(0);state["elementSeedAttempts"]=json!(0);state["elementSeedOutcome"]=Value::Null;state["activeReferenceTier"]=json!(0);state["tierStartExpanded"]=json!(0);state["tierSchedulingWork"]=json!(0);state["widenings"]=json!(0);state["corpus"]=json!([]);state["linkedDependencies"]=json!([]);
            for key in ["candidate","proposed","linked","grammar","searchCursor","widenSearch","lastSourceRefinement","primitiveSeedCursor","primitiveSearchCursor","primitivePriorityGrammar","elementSeedCursor","elementSearchCursor"]{state.as_object_mut().unwrap().remove(key);}
            if next>=components.len(){state["index"]=json!(0);phase(&mut state,"final-candidate");}else{phase(&mut state,"references");}
        },
        "final-candidate"=>{
            if index>=components.len(){return result(q,&state,"new-components-independently-assessed");}
            let component=component.unwrap();let generated=state["generated"][index].clone();
            let cursor=if let Some(c)=state.get("inner"){c.clone()}else{evaluation::start_evaluation(&json!({"program":generated["candidateProgram"],"cases":cases(component,"evaluation")?,"trainingRoots":generated["trainingRoots"]}))?};
            let r=evaluation::resume_evaluation(&cursor,&grant,cancel)?;
            if r["state"]=="suspended"{state["inner"]=r["checkpoint"].clone();return suspended(&state,child_blocker(&r,reserve));}
            state["finalCandidateReceipt"]=r.clone();
            if r["state"]!="evaluated"||r["passed"]!=true{state["finalResults"].as_array_mut().unwrap().push(json!({"component":component["id"],"candidateReceipt":r}));return result(q,&state,"final-independent-component-assessment-failed");}
            phase(&mut state,"final");
        },
        "final"=>{
            if index>=components.len(){return result(q,&state,"new-components-independently-assessed");}
            let component=component.unwrap();let generated=state["generated"][index].clone();let entry=&generated["source"]["entry"];
            let cursor=if let Some(c)=state.get("inner"){c.clone()}else{
                let linked=repository::import(&json!({"snapshot":current,"entry":entry,"grant":grant}),cancel)?;
                state["finalLinkedDigest"]=linked["programDigest"].clone();
                evaluation::start_evaluation(&json!({"program":linked["program"],"cases":cases(component,"evaluation")?,"trainingRoots":generated["trainingRoots"]}))?
            };
            let r=evaluation::resume_evaluation(&cursor,&grant,cancel)?;
            if r["state"]=="suspended"{state["inner"]=r["checkpoint"].clone();return suspended(&state,child_blocker(&r,reserve));}
            let final_record=json!({"component":component["id"],"linkedProgramDigest":state["finalLinkedDigest"],"candidateReceipt":state["finalCandidateReceipt"],"relinkedSourceReceipt":r});state["finalResults"].as_array_mut().unwrap().push(final_record);
            if r["state"]!="evaluated"||r["passed"]!=true{return result(q,&state,"final-independent-component-assessment-failed");}
            state["index"]=json!(index+1);phase(&mut state,"final-candidate");
        },
        _=>return Err("E_PRODUCT: unknown renewable product construction stage".into()),
    }
    suspended(&state,Value::Null)
}
