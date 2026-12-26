//! Convert a missing workflow role into a genuinely acquired portable skill
//! using existing owned source-grammar acquisition, typed program search and
//! source-disjoint evaluation. Never invent expected answers or use holdout
//! labels to select a second candidate after an independent evaluation fails.
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};
use std::sync::atomic::{AtomicBool,Ordering};
use super::{engineering,native_skill};
type R<T>=Result<T,String>;
fn sha(s:&str)->String{asterion_store::persistence::hash(s.as_bytes())}
fn st<'a>(v:&'a Value,k:&str)->R<&'a str>{v[k].as_str().filter(|s|!s.trim().is_empty()).ok_or_else(||format!("E_TYPE: competence acquisition {k}"))}
fn hex(s:&str)->bool{s.len()==64&&s.bytes().all(|b|b.is_ascii_hexdigit())}
fn stop(c:&AtomicBool)->R<()> {if c.load(Ordering::Acquire){Err("E_CANCELLED: workflow competence acquisition".into())}else{Ok(())}}
fn esc(s:&str)->String{s.replace('~',"~0").replace('/',"~1")}
fn canon(s:&str)->String{s.chars().filter(|c|c.is_alphanumeric()).flat_map(char::to_lowercase).collect()}
fn terms(s:&str)->BTreeSet<String>{let mut t=String::new();let mut lower=false;for c in s.chars(){if lower&&c.is_uppercase(){t.push(' ');}t.push(if c.is_alphanumeric(){c.to_lowercase().next().unwrap_or(c)}else{' '});lower=c.is_lowercase();}t.split_whitespace().filter(|w|w.len()>1).map(str::to_owned).collect()}
fn grammar_type(shape:&Value)->Option<&'static str>{
    match shape["kind"].as_str(){Some("integer")=>Some("integer"),Some("number")=>Some("number"),Some("boolean")=>Some("boolean"),Some("string")=>Some("string"),
        Some("array")=>Some("array"),Some("record")=>Some("object"),_=>None}
}
fn observed_shape_complete(s:&Value)->bool{
    if s["kind"]=="unobserved"{return false;}
    match s["kind"].as_str(){
        Some("record")=>s["fields"].as_object().is_some_and(|m|m.len()<=32&&m.values().all(observed_shape_complete)),
        Some("array")=>observed_shape_complete(&s["item"]),_=>grammar_type(s).is_some()
    }
}
#[derive(Clone)]
struct Table{source:String,scope:String,sha:String,upstream:BTreeSet<String>,path:String,rows:Vec<Value>,fields:BTreeMap<String,String>,shapes:BTreeMap<String,Value>,partition:String}
fn find_tables(doc:&Value,path:&str,source:&Table,out:&mut Vec<Table>,depth:u8,c:&AtomicBool)->R<()>{
    stop(c)?;if depth>8||out.len()>64{return Err("E_RESOURCE: original competence tables".into());}
    if let Some(rows)=doc.as_array(){
        if (2..=256).contains(&rows.len())&&rows.iter().all(Value::is_object){
            let mut fields=BTreeMap::new();let mut shapes=BTreeMap::new();
            for(k,_)in rows[0].as_object().unwrap(){
                if k.len()>96{continue;}
                let observed=rows.iter().filter_map(|r|r.get(k)).collect::<Vec<_>>();if observed.len()!=rows.len(){continue;}
                let Ok(shape)=native_skill::shape(&observed)else{continue;};
                if !observed_shape_complete(&shape){continue;}
                let Some(t)=grammar_type(&shape)else{continue;};
                fields.insert(k.clone(),t.to_owned());shapes.insert(k.clone(),shape);
            }
            if fields.len()>=2&&fields.len()<=32{let mut table=source.clone();table.path=path.into();table.rows=rows.clone();table.fields=fields;table.shapes=shapes;out.push(table);}
        }
    }else if let Some(m)=doc.as_object(){for(k,v)in m{find_tables(v,&format!("{path}/{}",esc(k)),source,out,depth+1,c)?;}}
    Ok(())
}
fn tables(q:&Value,c:&AtomicBool)->R<Vec<Table>>{
    let mut out=Vec::new();let mut ids=BTreeSet::new();let mut scopes=BTreeSet::new();let mut body_pins=BTreeSet::new();let mut fit_witnesses=BTreeSet::new();let mut eval_witnesses=BTreeSet::new();
    let fit=q["fitSourceIds"].as_array().filter(|v|!v.is_empty()).ok_or("E_SCOPE: select original construction sources")?;
    let eval=q["evaluationSourceIds"].as_array().filter(|v|!v.is_empty()).ok_or("E_SCOPE: select separate original evaluation sources")?;
    let fit:BTreeSet<_>=fit.iter().filter_map(Value::as_str).collect();let eval:BTreeSet<_>=eval.iter().filter_map(Value::as_str).collect();
    if fit.is_empty()||eval.is_empty()||!fit.is_disjoint(&eval){return Err("E_SCOPE: construction and independent evaluation sources must be disjoint".into());}
    for r in q["sourceObservations"].as_array().ok_or("E_TYPE: exact original source observations")?{
        stop(c)?;let id=st(r,"sourceId")?;let scope=st(r,"sourceScopeDigest")?;let digest=st(r,"sourceSha256")?;let raw=st(r,"sourceJson")?;
        let partition=if fit.contains(id){"fit"}else if eval.contains(id){"evaluation"}else{continue};
        if r["originalSourceOperatorOnly"]==true||r["sourceKind"]=="reviewed-actual-compiler-revision-experience"{return Err("E_SCOPE: historical original revision operators cannot supply current fit or independent outcome labels".into());}
        if partition=="evaluation"&&(r["providerReportedOnly"]==true||r["sourceKind"]=="reviewed-partner-outcome-observation"){
            return Err("E_EVIDENCE: a provider's own typed outcome claim cannot independently qualify newly learned competence".into());
        }
        if !ids.insert(id)||!scopes.insert(scope)||!body_pins.insert(digest)||!hex(scope)||!hex(digest)||sha(raw)!=digest||raw.len()>512*1024||
            r["originalSourceSelected"]!=true||r["externalEffectsAuthorized"]!=false{return Err("E_SCOPE: distinct exact selected original bodies required".into());}
        let doc:Value=serde_json::from_str(raw).map_err(|_|"E_TYPE: original structured competence evidence")?;
        let upstream=r["originalIndependentWitnessSha256s"].as_array().into_iter().flatten().map(|p|p.as_str().filter(|p|hex(p)).map(str::to_owned).ok_or("E_SCOPE: original upstream source witness pin")).collect::<Result<BTreeSet<_>,_>>()?;
        let partition_witnesses=if partition=="fit"{&mut fit_witnesses}else{&mut eval_witnesses};partition_witnesses.insert(digest.to_owned());partition_witnesses.extend(upstream.iter().cloned());
        let source=Table{source:id.into(),scope:scope.into(),sha:digest.into(),upstream,path:String::new(),rows:vec![],fields:BTreeMap::new(),shapes:BTreeMap::new(),partition:partition.into()};
        // Preserve the original pointer selection, if the source was a
        // narrow connector result rather than an entire chosen document.
        if let Some(pointers)=r.get("selectedPointers"){
            for path in pointers.as_array().ok_or("E_SCOPE: original selected field pointers")?{
                let p=path.as_str().ok_or("E_TYPE: selected original field path")?;
                find_tables(doc.pointer(p).ok_or("E_EVIDENCE: selected collection missing")?,p,&source,&mut out,0,c)?;
            }
        }else{find_tables(&doc,"",&source,&mut out,0,c)?;}
    }
    if !fit_witnesses.is_disjoint(&eval_witnesses){return Err("E_SCOPE: original upstream observation witnesses overlap between construction and assessment".into());}
    if !fit.iter().all(|i|ids.contains(i))||!eval.iter().all(|i|ids.contains(i)){return Err("E_SCOPE: selected source not currently available".into());}
    Ok(out)
}
fn target(q:&Value)->R<(String,Option<Value>,String)>{
    let draft=&q["goalDraft"];let body=&draft["body"];
    let objective=st(body,"originalObjective")?;
    if body["schema"]!="asterion.control.goal-backward-workflow-draft/1"||draft["digest"]!=sha(&body.to_string())||body["externalEffectsAuthorized"]!=false{
        return Err("E_INTEGRITY: exact unresolved goal draft required".into());
    }
    if let Some(selected)=q.get("selectedGap"){
        let found=body["missingEvidence"].as_array().into_iter().flatten().find(|r|r["node"]==selected["node"]&&r["inputPath"]==selected["inputPath"])
            .ok_or("E_SCOPE: selected acquisition gap no longer exists")?;
        if found["reason"]!="no established producer or original observation"{return Err("E_SCOPE: resolve ambiguous existing evidence before inventing a mechanism".into());}
        let mut shape=found["requiredShape"].clone();
        let kind=shape["kind"].as_str().or_else(||shape["type"].as_str()).ok_or("E_TYPE: target role shape")?.to_owned();
        if shape["kind"].is_null(){shape["kind"]=json!(if kind=="object"{"record"}else{kind.as_str()});}
        if grammar_type(&shape).is_none(){return Err("E_TYPE: target role lacks an observed learnable structured interface".into());}
        Ok((st(found,"logicalRole")?.to_owned(),Some(shape),objective.into()))
    }else{
        if body["status"]!="workflow-competence-unresolved"{return Err("E_SCOPE: choose exact missing goal role".into())};
        Ok((String::new(),None,objective.into()))
    }
}
fn value_kind(shape:&Value,target:Option<&Value>)->bool{target.is_none_or(|required|native_skill::compatible(shape,required))}
fn same_shape(a:&Value,b:&Value)->bool{a==b}
// Field correspondence uses observed *shape*, names and roles only. No
// assessment output label values enter mapping rank or program search.
fn field_options<'a>(table:&'a Table,name:&str,shape:&Value)->Vec<(&'a str,usize)>{
    let words=terms(name);
    let mut options=table.shapes.iter().filter(|(_,t)|same_shape(t,shape)).map(|(k,_)|{
        let score=if canon(k)==canon(name){100}else{10*words.intersection(&terms(k)).count()};
        (k.as_str(),score)
    }).collect::<Vec<_>>();
    options.sort_by(|a,b|b.1.cmp(&a.1).then(a.0.cmp(b.0)));
    if options.first().is_some_and(|x|x.1==100){options.retain(|x|x.1==100);}
    options
}
fn interface_bindings(fit:&Table,evaluation:&Table,outputs:&BTreeSet<String>,eouts:&BTreeSet<String>,c:&AtomicBool)->R<Vec<(usize,Vec<Value>)>>{
    let mut roles=fit.fields.iter().filter(|(k,_)|!outputs.contains(*k)).filter_map(|(name,kind)|{
        let shape=fit.shapes.get(name)?;let mut options=field_options(evaluation,name,shape);
        options.retain(|(n,_)|!eouts.contains(*n));
        (!options.is_empty()).then_some((name,kind,shape,options))
    }).collect::<Vec<_>>();
    if roles.is_empty()||roles.len()>8{return Ok(Vec::new());}
    roles.sort_by_key(|r|r.3.len());
    let mut beam=vec![(0usize,eouts.clone(),Vec::<Value>::new())];
    for(name,kind,shape,options) in roles{
        stop(c)?;let mut next=Vec::new();
        for(score,used,rows) in beam{
            for(field,rank) in &options{
                if used.contains(*field){continue;}
                let mut selected=used.clone();selected.insert((*field).to_owned());
                let mut bindings=rows.clone();
                bindings.push(json!({"role":name,"type":kind,"shape":shape,"fitField":name,"evaluationField":field,
                    "correspondenceEvidence":if *rank==100{"exact-label-and-type"}else if *rank>0{"overlapping-role-label-and-type"}else{"type-compatible-unresolved-role"}}));
                next.push((score+rank,selected,bindings));
            }
        }
        next.sort_by(|a,b|b.0.cmp(&a.0).then_with(||json!(a.2).to_string().cmp(&json!(b.2).to_string())));
        next.truncate(24);beam=next;if beam.is_empty(){break;}
    }
    Ok(beam.into_iter().map(|(score,_,mut bindings)|{
        bindings.sort_by(|a,b|a["role"].as_str().cmp(&b["role"].as_str()));(score,bindings)
    }).collect())
}
fn table_ref(t:&Table)->Value{json!({"sourceId":t.source,"scopeDigest":t.scope,"sourceSha256":t.sha,"originalIndependentWitnessSha256s":t.upstream,"collectionPointer":t.path,"rowCount":t.rows.len(),"partition":t.partition})}
fn exact_record_columns(fit:&Table,evaluation:&Table,required:&Value)->Option<(Vec<Value>,BTreeSet<String>,BTreeSet<String>)>{
    let fields=required["fields"].as_object()?;if fields.is_empty()||fields.len()>16{return None;}
    let mut bindings=Vec::new();let mut used_fit=BTreeSet::new();let mut used_eval=BTreeSet::new();
    for(name,shape)in fields{
        if shape["optional"]==true||shape["nullable"]==true{return None;}
        let f=fit.shapes.iter().filter(|(k,s)|canon(k)==canon(name)&&native_skill::compatible(s,shape)).collect::<Vec<_>>();
        let e=evaluation.shapes.iter().filter(|(k,s)|canon(k)==canon(name)&&native_skill::compatible(s,shape)).collect::<Vec<_>>();
        if f.len()!=1||e.len()!=1||!same_shape(f[0].1,e[0].1)||!used_fit.insert(f[0].0.clone())||!used_eval.insert(e[0].0.clone()){return None;}
        bindings.push(json!({"originalOutcomeFieldRole":name,"fitField":f[0].0,"evaluationField":e[0].0,"shape":f[0].1,"correspondenceEvidence":"exact-label-and-type"}));
    }
    Some((bindings,used_fit,used_eval))
}
fn mappings(q:&Value,ts:&[Table],c:&AtomicBool)->R<Vec<Value>>{
    let (role,kind,objective)=target(q)?;let goal=terms(&objective);let mut out=Vec::new();
    for fit in ts.iter().filter(|t|t.partition=="fit"){
        for evaluation in ts.iter().filter(|t|t.partition=="evaluation"){
            stop(c)?;
            for(output,typ)in &fit.fields{
                let shape=&fit.shapes[output];if !value_kind(shape,kind.as_ref()){continue;}
                let overlap=terms(output).intersection(&goal).count();
                if !role.is_empty()&&canon(output)!=canon(&role)||role.is_empty()&&overlap==0{continue;}
                for(eout,output_score) in field_options(evaluation,output,shape){
                    let outputs=BTreeSet::from([output.clone()]);let eouts=BTreeSet::from([eout.to_owned()]);
                    for(input_score,inputs) in interface_bindings(fit,evaluation,&outputs,&eouts,c)?{
                        let mut m=json!({"fieldRole":if role.is_empty(){output}else{&role},"outputType":typ,"outputShape":shape,"fitOutputField":output,"evaluationOutputField":eout,
                            "inputRoles":inputs,"fitTable":table_ref(fit),"evaluationTable":table_ref(evaluation),
                            "originalObjective":objective,"labelsInvented":false,"requiresSeparateMappingReview":true,
                            "separateAcquisitionAndAssessmentSources":true,
                            "evaluationOutcomeValuesUsedInMapping":false,"structuralAndLexicalRoleCorrespondence":true});
                        m["mappingDigest"]=json!(sha(&m.to_string()));
                        out.push((overlap*10000+output_score+input_score,m));if out.len()>512{return Err("E_RESOURCE: choose narrower original competence evidence".into());}
                    }
                }
            }
            // An original requested record can be defined by separately
            // authored outcome columns. The consumer's actual required
            // record shape supplies role names, never expected values.
            if let Some(required)=kind.as_ref().filter(|s|s["kind"]=="record"){
                if let Some((bindings,outputs,eouts))=exact_record_columns(fit,evaluation,required){
                    for(input_score,inputs)in interface_bindings(fit,evaluation,&outputs,&eouts,c)?{
                        let shape=json!({"kind":"record","fields":bindings.iter().filter_map(|r|Some((r["originalOutcomeFieldRole"].as_str()?,r["shape"].clone()))).collect::<BTreeMap<_,_>>()});
                        let mut m=json!({"fieldRole":role,"outputType":"object","outputShape":shape,"structuredOutputBindings":bindings,
                            "fitOutputField":"structured-original-record","evaluationOutputField":"structured-original-record","inputRoles":inputs,
                            "fitTable":table_ref(fit),"evaluationTable":table_ref(evaluation),"originalObjective":objective,
                            "recordShapeFromOriginalConsumerContract":true,"labelsInvented":false,"requiresSeparateMappingReview":true,
                            "separateAcquisitionAndAssessmentSources":true,"evaluationOutcomeValuesUsedInMapping":false,"structuralAndLexicalRoleCorrespondence":true});
                        m["mappingDigest"]=json!(sha(&m.to_string()));out.push((input_score+bindings.len()*100,m));
                        if out.len()>512{return Err("E_RESOURCE: choose narrower original structured competence evidence".into());}
                    }
                }
            }
        }
    }
    out.sort_by(|a,b|b.0.cmp(&a.0).then_with(||a.1["mappingDigest"].as_str().cmp(&b.1["mappingDigest"].as_str())));
    Ok(out.into_iter().take(128).map(|(_,m)|m).collect())
}
fn cases(table:&Table,m:&Value,eval:bool)->R<Vec<Value>>{
    let mut output=Vec::new();let mut known=BTreeMap::new();
    let output_field=st(m,if eval{"evaluationOutputField"}else{"fitOutputField"})?;
    let roles=m["inputRoles"].as_array().ok_or("E_TYPE: acquired input interface")?;
    for (i,row)in table.rows.iter().enumerate(){
        let mut input=BTreeMap::new();
        for r in roles{
            let role=st(r,"role")?;let field=st(r,if eval{"evaluationField"}else{"fitField"})?;
            let v=row.get(field).ok_or("E_INTEGRITY: original labeled input field missing")?;
            input.insert(role,v);
        }
        let input=json!(input);
        let y=if let Some(bindings)=m["structuredOutputBindings"].as_array(){
            let mut record=BTreeMap::new();for binding in bindings{
                let role=st(binding,"originalOutcomeFieldRole")?;let field=st(binding,if eval{"evaluationField"}else{"fitField"})?;
                record.insert(role,row.get(field).ok_or("E_INTEGRITY: original separately labeled record field missing")?);
            }json!(record)
        }else{row.get(output_field).ok_or("E_INTEGRITY: original labeled output missing")?.clone()};
        let distinct=sha(&input.to_string());
        if let Some(prior)=known.insert(distinct,y.clone()){if prior!=y{return Err("E_EVIDENCE: contradictory original labels for the same exact input".into());}continue;}
        output.push(json!({"id":sha(&json!([table.source,table.path,i,table.sha]).to_string()),"sourceRoot":table.source,
            "partition":if eval{"evaluation"}else{"fit"},"input":input,"output":y}));
    }
    if output.len()<2{return Err("E_EVIDENCE: at least two distinct original inputs in each partition".into());}
    if !eval&&output.iter().map(|r|r["output"].to_string()).collect::<BTreeSet<_>>().len()<2{
        return Err("E_EVIDENCE: original construction observations do not distinguish a varying output from a constant".into());
    }
    Ok(output)
}
fn corpus(q:&Value,mapping:&Value,discovered:&[Value],c:&AtomicBool)->R<Vec<Value>>{
    let mut corpus=Vec::new();
    let assessment_roots:BTreeSet<_>=q["evaluationSourceIds"].as_array().into_iter().flatten().filter_map(Value::as_str).collect();
    let assessment_content=q["sourceObservations"].as_array().into_iter().flatten().filter(|r|r["sourceId"].as_str().is_some_and(|id|assessment_roots.contains(id))).flat_map(|r|witness_pins(r)).collect::<BTreeSet<_>>();
    for(name,skill)in q["skills"].as_object().into_iter().flatten().take(32){
        stop(c)?;native_skill::validate_capsule(skill)?;
        // A catalog can contain unrelated previously qualified mechanisms.
        // Exclude the entire overlapping capsule rather than poison the new
        // fit/holdout study or admit a leakage-bearing sibling stage.
        let overlap=skill["body"]["originalSourceContentPins"].as_array().into_iter().flatten().filter_map(Value::as_str).any(|p|assessment_content.contains(p))||skill["body"]["creationSource"].as_str().is_some_and(|r|assessment_roots.contains(r))||skill["body"]["derivedSkillSources"].as_array().into_iter().flatten().filter_map(Value::as_str).any(|r|assessment_roots.contains(r))||skill["body"]["stages"].as_array().into_iter().flatten().any(|stage|stage["sourceRoot"].as_str().is_some_and(|r|assessment_roots.contains(r))||stage["originalEvidenceSources"].as_array().into_iter().flatten().any(|r|r["sourceId"].as_str().is_some_and(|r|assessment_roots.contains(r))||!witness_pins(r).is_disjoint(&assessment_content)));
        if overlap{continue;}
        for stage in skill["body"]["stages"].as_array().into_iter().flatten(){
            let mut lineage=BTreeSet::new();
            if let Some(root)=stage["sourceRoot"].as_str(){lineage.insert(root);}
            if let Some(root)=skill["body"]["creationSource"].as_str(){lineage.insert(root);}
            for root in skill["body"]["derivedSkillSources"].as_array().into_iter().flatten().filter_map(Value::as_str){lineage.insert(root);}
            let support=stage["originalEvidenceSources"].as_array().cloned().unwrap_or_default();
            lineage.extend(support.iter().filter_map(|r|r["sourceId"].as_str()));
            let mut content=support.iter().flat_map(witness_pins).collect::<BTreeSet<_>>();content.extend(skill["body"]["originalSourceContentPins"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));
            corpus.push(json!({"sourceRoot":format!("acquired-skill:{}:{}:{}",name,skill["digest"],stage["id"]),
                "sourceLineage":lineage,"sourceContentLineage":content,"retainedSourceEvidence":support,"program":stage["program"]}));
            if corpus.len()>64{return Err("E_RESOURCE: source program acquisition corpus".into());}
        }
    }
    corpus.extend(discovered.iter().cloned());
    if corpus.iter().any(|r|r["sourceLineage"].as_array().into_iter().flatten().filter_map(Value::as_str).any(|s|assessment_roots.contains(s))||
        r["sourceContentLineage"].as_array().into_iter().flatten().filter_map(Value::as_str).any(|s|assessment_content.contains(s))||
        r["sourceProgramWitness"]["sourceSha256"].as_str().is_some_and(|s|assessment_content.contains(s))){
        return Err("E_SCOPE: retained operator corpus shares independent assessment source identity or content lineage".into());
    }
    // Generic exact input projections are schema/compiler infrastructure.
    // They are derived from original observed fields, even when no earlier
    // operator corpus is available; no task-specific algorithm is inserted.
    fn projections(shape:&Value,path:&str,out:&mut Vec<(String,String)>){
        if let Some(t)=grammar_type(shape){out.push((path.to_owned(),t.to_owned()));}
        if shape["kind"]=="record"{for(k,v)in shape["fields"].as_object().into_iter().flatten(){if observed_shape_complete(v)&&v["optional"]!=true&&v["nullable"]!=true{projections(v,&format!("{path}/{}",esc(k)),out);}}}
    }
    for role in mapping["inputRoles"].as_array().into_iter().flatten(){
        let name=st(role,"role")?;let mut ports=Vec::new();projections(&role["shape"],&format!("/{}",esc(name)),&mut ports);
        for(path,typ)in ports{
            let input_types=json!({(path.clone()):typ});
            corpus.push(json!({"sourceRoot":format!("workflow-observed-input-port:{}",sha(&json!([mapping["fitTable"]["sourceId"],mapping["fitTable"]["sourceSha256"],mapping["fitTable"]["collectionPointer"],path,typ]).to_string())),
                "program":{"schema":"asterion.program/1","numericPolicy":"strict-reference-v1","functions":{},"body":{"op":"input","path":path}},"inputTypes":input_types}));
            if corpus.len()>192{return Err("E_RESOURCE: original structured input projection extent".into());}
        }
    }
    Ok(corpus)
}
/// A record constructor's field names come from actual original observed
/// destination shape. Only typed holes are inserted: every computed field
/// expression must still be found by source-acquired program search.
/// Derive the new portable skill's external input interface from the
/// actual candidate program, not every column that happened to be present
/// in its fit table. Keep a complete top-level record/array container when
/// the program traverses it, rather than inventing sparse nested values.
fn actual_input_contract(program:&Value,mapping:&Value,fit:&Value)->R<Value>{
    fn paths(v:&Value,out:&mut BTreeSet<String>){
        if v["op"]=="const"{return;}
        if v["op"]=="input"{if let Some(p)=v["path"].as_str(){out.insert(p.to_owned());}else{out.insert(String::new());}}
        match v{Value::Object(m)=>for(k,x)in m{if v["op"]!="match"||k!="pattern"{paths(x,out)}},Value::Array(a)=>for x in a{paths(x,out)},_=>{}}
    }
    let mut read=BTreeSet::new();paths(program,&mut read);
    let known=mapping["inputRoles"].as_array().ok_or("E_TYPE: actual original input roles")?.iter()
        .filter_map(|r|r["role"].as_str()).map(str::to_owned).collect::<BTreeSet<_>>();
    let mut used=BTreeSet::new();let mut complete=true;
    for p in &read{
        let Some(token)=p.strip_prefix('/').and_then(|p|p.split('/').next()).filter(|x|!x.is_empty())else{complete=false;break;};
        let role=token.replace("~1","/").replace("~0","~");
        if !known.contains(&role)||fit.as_array().is_none_or(|rows|rows.iter().any(|row|row["input"].pointer(p).is_none())){complete=false;break;}
        used.insert(role);
    }
    if !complete||used.is_empty(){used=known.clone();}
    let omitted=known.difference(&used).cloned().collect::<Vec<_>>();
    Ok(json!({"actualProgramReadPaths":read,"selectedActualInputRoles":used,"omittedUnusedOriginalTableRoles":omitted,
        "conservativeFullInterfaceRequired":!complete,"actualProgramDerivedInterface":true,
        "evaluationOutputLabelsUsedToSelectInputs":false}))
}
fn projected_cases(rows:&Value,contract:&Value)->R<Vec<Value>>{
    let roles=contract["selectedActualInputRoles"].as_array().ok_or("E_TYPE: actual source program input-role contract")?;
    let mut known=BTreeMap::new();let mut output=Vec::new();
    for row in rows.as_array().ok_or("E_TYPE: original source cases")?{
        let selected=roles.iter().map(|name|{let key=name.as_str().ok_or("E_TYPE: actual input role name")?;
            Ok((key.to_owned(),row["input"].get(key).ok_or("E_EVIDENCE: original case lacks actual program input role")?.clone()))}).collect::<R<BTreeMap<_,_>>>()?;
        let input=json!(selected);let pin=sha(&input.to_string());let y=row["output"].clone();
        if let Some(prior)=known.insert(pin,y.clone()){if prior!=y{return Err("E_EVIDENCE: actual computation input projection has contradictory original outcome labels".into());}continue;}
        let mut current=row.clone();current["input"]=input;output.push(current);
    }
    if output.len()<2{return Err("E_EVIDENCE: actual learned input interface lacks distinct original observations".into());}Ok(output)
}
pub(super) fn augment_structural_grammar(grammar:&Value,mapping:&Value)->R<Value>{
    let mut out=grammar.clone();let shape=&mapping["outputShape"];
    fn template(s:&Value,next:&mut usize)->Option<Value>{
        if s["optional"]==true||s["nullable"]==true{return None;}
        if s["kind"]=="record"{
            let mut fields=BTreeMap::new();for(k,v)in s["fields"].as_object()?{fields.insert(k,template(v,next)?);}
            Some(json!({"op":"record","fields":fields}))
        }else{let t=grammar_type(s)?;let id=format!("schema-hole-{}",*next);*next+=1;Some(json!({"$hole":id,"type":t,"bind":{}}))}
    }
    if shape["kind"]=="record"{
        let mut n=0;if let Some(node)=template(shape,&mut n){
            if n>0&&n<=24{
                let schema_root=format!("original-observed-record-shape:{}",sha(&json!([mapping["fitTable"]["sourceId"],mapping["fitTable"]["sourceSha256"],shape]).to_string()));
                let id=format!("schema-structure-{}",&sha(&node.to_string())[..24]);
                let productions=out["productions"].as_array_mut().ok_or("E_TYPE: actual acquired grammar productions")?;
                if !productions.iter().any(|r|r["id"]==id.as_str()){
                    productions.push(json!({"id":id,"resultType":"object","template":node,"requires":{},
                        "sourceRoots":[mapping["fitTable"]["sourceId"],schema_root]}));
                    out["sourceDigests"][schema_root.as_str()]=json!(sha(&shape.to_string()));
                    if let Some(id)=mapping["fitTable"]["sourceId"].as_str(){out["sourceDigests"][id]=mapping["fitTable"]["sourceSha256"].clone();}
                }
            }
        }
    }
    Ok(out)
}
fn seal(v:&Value)->Value{json!({"body":v,"digest":sha(&v.to_string())})}
fn checkpoint(v:&Value)->R<Value>{if v["digest"]!=sha(&v["body"].to_string()){return Err("E_INTEGRITY: competence acquisition cursor".into());}Ok(v["body"].clone())}
fn suspended(v:&Value,blocker:Value)->Value{json!({"state":"suspended","phase":v["phase"],"checkpoint":seal(v),
    "blocker":blocker,"activationAuthorized":false,"externalEffectsAuthorized":false})}
fn grant(q:&Value,v:&Value)->R<Value>{
    let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(128<<20);
    let held=(v.to_string().len() as u64).saturating_mul(8).saturating_add(65536);
    let available=memory.checked_sub(held).filter(|n|*n>0).ok_or("E_RESOURCE: competence cursor and child grant")?;
    let steps=q["grant"]["steps"].as_u64().or_else(||q["grant"]["work"].as_u64()).unwrap_or(4000).clamp(1,100_000);
    Ok(json!({"memoryBytes":available,"steps":steps,"work":steps}))
}
/// Reusable acquired-fit scheduling for scalar, field, and local transition
/// search. Each caller owns an exact sealed grammar and construction partition.
/// Alternate native whole search with bounded fit DAG proposals only after
/// the complete native frontier has needed another grant.
pub(super) fn resume_acquired_fit_search(state:&mut Value,grammar:&Value,fit:&Value,grant:&Value,c:&AtomicBool)->R<Value>{
    let collection_available=grammar["start"]=="array"&&state["collectionFitPriorityFinished"]!=true
        &&fit.as_array().is_some_and(|rows|!rows.is_empty()&&rows.iter().all(|r|r["output"].is_array()));
    let scalar_available=state["compactFitPriorityFinished"]!=true;
    if grammar.is_object()&&state["nextCompactFitPriority"]==true&&(scalar_available||collection_available){
        let collection=collection_available&&(!scalar_available||state["nextCollectionFitPriority"]!=false);
        let cursor_key=if collection{"collectionFitPriorityCursor"}else{"compactFitPriorityCursor"};
        let finished_key=if collection{"collectionFitPriorityFinished"}else{"compactFitPriorityFinished"};
        let operation=if collection{"cognition.engineering.prioritize_acquired_collection_construction"}else{"cognition.engineering.prioritize_acquired_construction"};
        let proposal=engineering::execute_cancelable(&json!({"operation":operation,
            "grammar":grammar,"observations":fit,"searchCheckpoint":state["child"],
            "checkpoint":state[cursor_key],"grant":grant}),c)?;
        state["child"]=proposal["searchCheckpoint"].clone();
        state[cursor_key]=proposal["checkpoint"].clone();
        state["nextCompactFitPriority"]=json!(false);state["nextCollectionFitPriority"]=json!(!collection);
        if proposal["state"]=="fallback"||proposal["blocker"]["kind"]=="memory"{
            state[finished_key]=json!(true);state[cursor_key]=Value::Null;
        }
        state["actualCompactFitPriorityProgress"]=json!({"state":proposal["state"],"attempted":proposal["attempted"],
          "priorityMechanism":proposal["priorityMechanism"],"actualCollectionOperation":proposal["collectionOperation"],
          "completeSearchPreserved":proposal["completeSearchPreserved"],"independentLabelsConsulted":false});
        return Ok(json!({"state":"suspended","checkpoint":state["child"],"reason":proposal["blocker"]}));
    }
    let result=engineering::resume_search(&state["child"],grant,c)?;
    if grammar.is_object(){state["nextCompactFitPriority"]=json!(true);}
    Ok(result)
}
pub(super) fn reset_acquired_fit_priority(state:&mut Value){
    state["nextCompactFitPriority"]=json!(false);state["compactFitPriorityFinished"]=json!(false);
    state["compactFitPriorityCursor"]=Value::Null;state["actualCompactFitPriorityProgress"]=Value::Null;
    state["nextCollectionFitPriority"]=json!(true);state["collectionFitPriorityFinished"]=json!(false);state["collectionFitPriorityCursor"]=Value::Null;
}
/// Execute the frozen complete candidate on actual original fit rows before
/// the independent partition is consumed. Derived local transition or field
/// success is insufficient evidence of whole-program correctness. Only
/// compact actual result pins are retained; unfinished VM frames survive.
fn resume_whole_fit_replay(state:&mut Value,program:&Value,fit:&[Value],g:&Value,c:&AtomicBool)->R<Value>{
    let program_pin=sha(&program.to_string());let fit_pin=sha(&json!(fit).to_string());
    if state.is_null(){*state=json!({"programContentSha256":program_pin,"fitContentSha256":fit_pin,"at":0,"vm":null,"actualResultWitnesses":[]});}
    if state["programContentSha256"]!=program_pin||state["fitContentSha256"]!=fit_pin{return Err("E_INTEGRITY: whole original fit replay changed".into());}
    let mut at=state["at"].as_u64().unwrap_or(u64::MAX)as usize;
    if at>fit.len()||state["actualResultWitnesses"].as_array().is_none_or(|a|a.len()!=at){return Err("E_INTEGRITY: whole original fit replay cursor".into());}
    let mut remaining=g["steps"].as_u64().unwrap_or(4096);
    while at<fit.len()&&remaining>0{
        stop(c)?;let row=&fit[at];
        if row["partition"]!="fit"{return Err("E_SCOPE: independent outcome cannot enter original whole fit replay".into());}
        if state["vm"].is_null(){state["vm"]=super::continuation::start(program,&row["input"])?;}
        let mut grant=g.clone();grant["steps"]=json!(remaining.min(512));
        let result=super::continuation::resume(&state["vm"],&grant,c)?;
        let used=result["receipt"]["stepsThisGrant"].as_u64().ok_or("E_EVIDENCE: original whole fit replay work receipt")?;
        if used>remaining{return Err("E_RESOURCE: original whole fit replay exceeded granted work".into());}remaining-=used.max(1);
        if result["state"]=="suspended"{state["vm"]=result["checkpoint"].clone();return Ok(json!({"state":"suspended","blocker":result["blocker"]}));}
        let matched=result["state"]=="completed"&&result["result"]==row["output"];
        let witness=json!({"originalFitCaseId":row["id"],"originalSourceRoot":row["sourceRoot"],"actualResultContentSha256":if result["state"]=="completed"{json!(sha(&result["result"].to_string()))}else{Value::Null},
            "expectedResultContentSha256":sha(&row["output"].to_string()),"matched":matched,"actualExecutionReceipt":result["receipt"],"actualExecutionBlocker":result["blocker"]});
        if !matched{return Ok(json!({"state":"contradicted","actualWholeProgramFitCounterexample":witness,"independentLabelsConsulted":false}));}
        state["actualResultWitnesses"].as_array_mut().unwrap().push(witness);at+=1;state["at"]=json!(at);state["vm"]=Value::Null;
    }
    if at<fit.len(){return Ok(json!({"state":"suspended","blocker":{"kind":"work-grant"}}));}
    Ok(json!({"state":"replayed","completeOriginalFitCount":at,"wholeProgramContentSha256":program_pin,"actualFitWitnessDigest":sha(&state["actualResultWitnesses"].to_string()),"allOriginalWholeFitCasesMatched":true,"independentLabelsConsulted":false}))
}
/// Reconstruct the exact selected assessment cases without importing a
/// candidate's reported outputs. Used by revision for differential baseline
/// execution on the same fresh original inputs.
pub(super) fn original_assessment_cases(q:&Value,c:&AtomicBool)->R<Vec<Value>>{
    let t=tables(q,c)?;let m=mappings(q,&t,c)?;
    let mapping=m.iter().find(|r|r["mappingDigest"]==q["selectedMappingDigest"])
        .ok_or("E_SCOPE: exact selected revised assessment mapping")?;
    let reference=&mapping["evaluationTable"];
    let table=t.iter().find(|t|t.partition=="evaluation"&&t.source==reference["sourceId"]&&t.path==reference["collectionPointer"])
        .ok_or("E_SCOPE: current original assessment collection unavailable")?;
    cases(table,mapping,true)
}
fn role_obligation(q:&Value,mapping:&Value)->R<Value>{
 let (role,shape,objective)=target(q)?;let body=&q["goalDraft"]["body"];
 let consumer=if let Some(g)=q.get("selectedGap"){body["nodes"].as_array().into_iter().flatten().find(|n|n["id"]==g["node"]).map(|n|json!({"capabilityDigest":n["capabilityDigest"],"inputPath":g["inputPath"]})).unwrap_or(Value::Null)}else{Value::Null};
 Ok(json!({"originalObjectiveSha256":sha(&objective),"goalLogicalRole":role,"mappedOutcomeRole":mapping["fieldRole"],"originalRequiredShape":shape,"outputShape":mapping["outputShape"],"originalConsumerContract":consumer}))
}
fn witness_pins(table:&Value)->BTreeSet<String>{std::iter::once(table["sourceSha256"].as_str()).flatten().chain(table["originalIndependentWitnessSha256s"].as_array().into_iter().flatten().filter_map(Value::as_str)).map(str::to_owned).collect()}
pub(super) fn acquire(q:&Value,c:&AtomicBool)->R<Value>{
    stop(c)?;let ts=tables(q,c)?;let choices=mappings(q,&ts,c)?;
    let discovered=super::source_operator_corpus::discover(q,c)?;
    let scope=sha(&json!([q["goalDraft"]["digest"],q["selectedGap"],choices,discovered.iter().map(|r|&r["sourceProgramWitness"]).collect::<Vec<_>>()]).to_string());
    let Some(selected)=q["selectedMappingDigest"].as_str() else{
        return Ok(json!({"state":"review-original-competence-acquisition","scopeDigest":scope,"choices":choices,"sourceOperatorWitnesses":discovered.iter().map(|r|&r["sourceProgramWitness"]).collect::<Vec<_>>(),
            "heldOutLabelsUsedInConstruction":false,"externalEffectsAuthorized":false,"activationAuthorized":false}));
    };
    if q["scopeDigest"]!=scope{return Err("E_SCOPE: original source competence mapping changed".into());}
    let mapping=choices.iter().find(|m|m["mappingDigest"]==selected).ok_or("E_SCOPE: unreviewed original competence mapping")?;
    let mut former_inputs=BTreeSet::new();let mut prior_executable=Value::Null;let obligation=role_obligation(q,mapping)?;
    if !q["priorFailureLearningReceipt"].is_null(){
        let failure=checkpoint(&q["priorFailureLearningReceipt"])?;
        if failure["schema"]!="asterion.control.original-competence-failure/1"||
            (failure["goalDigest"]!=q["goalDraft"]["digest"]&&failure["originalStableRoleObligation"]!=obligation)||failure["originalObjective"]!=mapping["originalObjective"]||
            failure["externalEffectsAuthorized"]!=false||failure["originalAssessment"]["passed"]==true{
            return Err("E_SCOPE: exact earlier failed original-objective assessment required".into());
        }
        if q["previousFailureDiagnosticReviewed"]!=true{return Err("E_SCOPE: explicitly review use of failed assessment for revised construction".into());}
        let evaluation=&mapping["evaluationTable"];let original_holdout=&failure["previousEvaluationTable"];let revised_fit=&mapping["fitTable"];
        if revised_fit["sourceId"]==original_holdout["sourceId"]||!witness_pins(revised_fit).is_disjoint(&witness_pins(original_holdout))||
            q["sourceObservations"].as_array().into_iter().flatten().any(|r|q["operatorSourceIds"].as_array().into_iter().flatten().any(|id|id==&r["sourceId"])&&
                (r["sourceId"]==original_holdout["sourceId"]||!witness_pins(r).is_disjoint(&witness_pins(original_holdout)))){
            return Err("E_SCOPE: prior failed independent outcome sources cannot become construction labels or source operators".into());
        }
        for prior in [&failure["previousFitTable"],original_holdout]{
            if evaluation["sourceId"]==prior["sourceId"]||!witness_pins(evaluation).is_disjoint(&witness_pins(prior)){
                return Err("E_SCOPE: revised candidate requires a genuinely new independent assessment source".into());
            }
        }
        if failure["failedExecutable"]["program"].is_object(){if failure["failedExecutable"]["programDigest"]!=failure["originalAssessment"]["programDigest"]||failure["failedExecutable"]["programContentSha256"]!=sha(&failure["failedExecutable"]["program"].to_string()){return Err("E_INTEGRITY: previous independently assessed failed executable changed".into());}prior_executable=failure["failedExecutable"].clone();}
        for x in failure["originalEvaluationInputPins"].as_array().into_iter().flatten().filter_map(Value::as_str){former_inputs.insert(x.to_owned());}
    }
    let mut v=if q["checkpoint"].is_null(){
        let find=|partition:&str,reference:&Value|ts.iter().find(|t|t.partition==partition&&t.source==reference["sourceId"]&&t.path==reference["collectionPointer"]);
        let fit=find("fit",&mapping["fitTable"]).ok_or("E_SCOPE: selected original construction table")?;
        let eval=find("evaluation",&mapping["evaluationTable"]).ok_or("E_SCOPE: selected original evaluation table")?;
        let fit_cases=cases(fit,mapping,false)?;let eval_cases=cases(eval,mapping,true)?;
        let trace=super::state_trace_synthesis::detect(&fit_cases,mapping,c)?;
        let suspected=super::state_trace_synthesis::suspected_observation_only_roles(&fit_cases,mapping);
        if trace.is_none()&&!suspected.is_empty(){
            return Ok(json!({"state":"competence-original-state-trace-role-review-required","selectedMapping":mapping,
                "observationOnlyOriginalTraceRoles":suspected,"reason":"actual after-state trace reveals the target but the original state transition interface is ambiguous",
                "historicalOutcomeLabelsAdmittedAsInput":false,"externalEffectsAuthorized":false,"activationAuthorized":false}));
        }
        let (effective_mapping,fit_cases,eval_cases)=if let Some(plan)=&trace{
            (super::state_trace_synthesis::sanitized_mapping(mapping,plan)?,super::state_trace_synthesis::sanitized_cases(&fit_cases,plan)?,
                super::state_trace_synthesis::sanitized_cases(&eval_cases,plan)?)
        }else{(mapping.clone(),fit_cases,eval_cases)};
        let fit_inputs:BTreeSet<_>=fit_cases.iter().map(|r|sha(&r["input"].to_string())).collect();
        if eval_cases.iter().any(|r|{let h=sha(&r["input"].to_string());fit_inputs.contains(&h)||former_inputs.contains(&h)}){return Err("E_EVIDENCE: evaluation contains an already observed construction input".into());}
        let source_corpus=corpus(q,&effective_mapping,&discovered,c)?;
        let corpus_digest=sha(&json!(source_corpus).to_string());
        json!({"schema":"asterion.control.goal-competence-acquisition-cursor/1","scopeDigest":scope,"mapping":mapping,
            "effectiveOriginalConstructionMapping":effective_mapping,"originalObservedStateTracePlan":trace,
            "corpusDigest":corpus_digest,"priorFailureDigest":q["priorFailureLearningReceipt"]["digest"],"corpus":source_corpus,"fit":fit_cases,"evaluation":eval_cases,
            "phase":"acquire-source-grammar","child":null,"candidate":null})
    }else{checkpoint(&q["checkpoint"])?};
    let effective_mapping=if v["originalObservedStateTracePlan"].is_object(){super::state_trace_synthesis::sanitized_mapping(mapping,&v["originalObservedStateTracePlan"])?}else{mapping.clone()};
    if v["schema"]!="asterion.control.goal-competence-acquisition-cursor/1"||
        v["scopeDigest"]!=scope||v["mapping"]!=*mapping||(!v["effectiveOriginalConstructionMapping"].is_null()&&v["effectiveOriginalConstructionMapping"]!=effective_mapping)||
        v["priorFailureDigest"]!=q["priorFailureLearningReceipt"]["digest"]||v["corpusDigest"]!=sha(&json!(corpus(q,&effective_mapping,&discovered,c)?).to_string()){
        return Err("E_SCOPE: resumed original competence evidence or source skill inventory changed".into());
    }
    let g=grant(q,&v)?;
    match v["phase"].as_str(){
        Some("acquire-source-grammar")=>{
            let mut request=json!({"corpus":v["corpus"],"start":mapping["outputType"],"retainWholePrograms":false,"retainClosedSubplans":true,"grant":g});
            if !v["child"].is_null(){request["checkpoint"]=v["child"].clone();}
            let acquired=engineering::acquire_grammar(&request,c)?;
            if acquired["state"]=="acquired"{
                let grammar=augment_structural_grammar(&acquired["grammar"],&effective_mapping)?;
                let grammar=super::intrinsic_grammar::augment(&grammar,&effective_mapping)?;
                // Automatically factor fixed structured outputs into
                // original typed field-expression goals. The complete
                // assembled program still receives one independent
                // whole-output assessment, never field-wise holdout tuning.
                if v["originalObservedStateTracePlan"].is_object(){
                    let search=super::state_trace_synthesis::start(&grammar,&v["originalObservedStateTracePlan"],&effective_mapping)?;
                    v["constructionGrammar"]=grammar;v["phase"]=json!("construct-observed-state-transition");v["child"]=search;
                }else if let Some(search)=super::structured_program_synthesis::start(&grammar,&v["fit"],&mapping["outputShape"])?{
                    v["constructionGrammar"]=grammar;v["phase"]=json!("construct-structured-fields");v["child"]=search;
                }else{
                    let search=engineering::start_search(&json!({"grammar":grammar,"observations":v["fit"]}),false)?;
                    v["constructionGrammar"]=grammar;v["phase"]=json!("construct-from-fit-only");v["child"]=search;
                }
            }else if acquired["state"]=="suspended"{v["child"]=acquired["checkpoint"].clone();}
            else{return Err("E_EVIDENCE: original program grammar unavailable".into());}
            Ok(suspended(&v,acquired["blocker"].clone()))
        }
        Some("construct-from-fit-only")|Some("construct-structured-fields")|Some("construct-observed-state-transition")=>{
            // The learner receives the acquisition partition exclusively.
            let structured=v["phase"]=="construct-structured-fields";let stateful=v["phase"]=="construct-observed-state-transition";
            let search=if stateful{super::state_trace_synthesis::resume(&v["child"],&v["originalObservedStateTracePlan"],&g,c)?}
                else if structured{super::structured_program_synthesis::resume(&v["child"],&v["constructionGrammar"],&v["fit"],&g,c)?}
                else{let grammar=v["constructionGrammar"].clone();let fit=v["fit"].clone();resume_acquired_fit_search(&mut v,&grammar,&fit,&g,c)?};
            let search_reason=search["reason"].clone();
            if search["state"]=="candidate"{
                let candidate=search["candidate"].clone();
                if prior_executable["programContentSha256"].as_str()==Some(sha(&candidate["program"].to_string()).as_str()){
                    return Ok(json!({"state":"competence-repeated-previous-failed-mechanism","selectedMapping":mapping,"actualEarlierFailedProgramDigest":prior_executable["programDigest"],"actualRepeatedProgramContentSha256":prior_executable["programContentSha256"],"freshIndependentAssessmentConsumed":false,"requiresNewDiscriminatingConstructionObservationsOrMechanism":true,"heldOutLabelsFedBackIntoSearch":false,"externalEffectsAuthorized":false,"activationAuthorized":false}));
                }
                let contract=actual_input_contract(&candidate["program"],&effective_mapping,&v["fit"])?;
                let effective_fit=projected_cases(&v["fit"],&contract)?;
                let effective_eval=match projected_cases(&v["evaluation"],&contract){
                    Ok(rows)=>rows,
                    Err(error)=>return Ok(json!({"state":"competence-actual-interface-independent-evidence-unresolved","selectedMapping":mapping,
                        "actualDerivedInputContract":contract,"actualFailureReason":error,"freshIndependentAssessmentSourceRequired":true,
                        "heldOutLabelsFedBackIntoSearch":false,"externalEffectsAuthorized":false,"activationAuthorized":false}))
                };
                let original_fit_inputs=effective_fit.iter().map(|r|sha(&r["input"].to_string())).collect::<BTreeSet<_>>();
                if effective_eval.iter().any(|r|{let h=sha(&r["input"].to_string());original_fit_inputs.contains(&h)||former_inputs.contains(&h)}){
                    return Ok(json!({"state":"competence-actual-interface-independent-evidence-unresolved","selectedMapping":mapping,
                        "actualDerivedInputContract":contract,"actualFailureReason":"actual learned input interface repeats a fit input in the independent original assessment",
                        "freshIndependentAssessmentSourceRequired":true,"heldOutLabelsFedBackIntoSearch":false,"externalEffectsAuthorized":false,"activationAuthorized":false}));
                }
                // Local field/transition fits have not yet executed the
                // assembled whole original procedure. Reserve independent
                // evaluation until that actual source fit is replayed.
                if stateful||structured||candidate["fit"]["allObservedCasesMatched"]!=true{
                    v["effectiveInputContract"]=contract;v["candidate"]=candidate;v["child"]=Value::Null;
                    v["wholeFitReplay"]=Value::Null;v["phase"]=json!("replay-composed-whole-original-fit");
                    reset_acquired_fit_priority(&mut v);
                }else{
                    let eval=engineering::start_evaluation(&json!({"candidate":candidate,"cases":effective_eval}))?;
                    v["effectiveInputContract"]=contract;v["fit"]=json!(effective_fit);v["evaluation"]=json!(effective_eval);
                    v["candidate"]=candidate;v["phase"]=json!("independent-source-evaluation");v["child"]=eval;v["constructionGrammar"]=Value::Null;v["compactFitPriorityCursor"]=Value::Null;v["collectionFitPriorityCursor"]=Value::Null;
                }
            }else if search["state"]=="suspended"{v["child"]=search["checkpoint"].clone();}
            else if stateful{
                let next=engineering::start_search(&json!({"grammar":v["constructionGrammar"],"observations":v["fit"]}),false)?;
                v["actualObservedTransitionConstructionUnresolved"]=search;
                v["phase"]=json!("construct-from-fit-only");v["child"]=next;
            }
            else if structured{
                // One alternate whole-structure search is allowed on the
                // same original fit partition only. No independent case has
                // been consulted, and future holdout results cannot select
                // a different candidate from this construction source.
                let next=engineering::start_search(&json!({"grammar":v["constructionGrammar"],"observations":v["fit"]}),false)?;
                v["actualFactorizedConstructionUnresolved"]=search;
                v["phase"]=json!("construct-from-fit-only");v["child"]=next;
            }
            else{return Ok(json!({"state":"competence-construction-unresolved","selectedMapping":mapping,
                "constructionReceipt":search["receipt"],"actualFactorizedConstructionUnresolved":v["actualFactorizedConstructionUnresolved"],
                "independentEvaluationEstablished":false,"externalEffectsAuthorized":false,"activationAuthorized":false}));}
            Ok(suspended(&v,search_reason))
        }
        Some("replay-composed-whole-original-fit")=>{
            let fit=projected_cases(&v["fit"],&v["effectiveInputContract"])?;
            let program=v["candidate"]["program"].clone();
            let replay=resume_whole_fit_replay(&mut v["wholeFitReplay"],&program,&fit,&g,c)?;
            if replay["state"]=="suspended"{return Ok(suspended(&v,replay["blocker"].clone()));}
            if replay["state"]!="replayed"{
                // Actual original fit contradiction can guide a different
                // construction, since protected assessment has not begun.
                if !v["constructionGrammar"].is_object(){return Ok(json!({"state":"competence-construction-unresolved","actualWholeOriginalFitCounterexample":replay,"independentEvaluationEstablished":false,"externalEffectsAuthorized":false,"activationAuthorized":false}));}
                v["actualComposedWholeFitContradiction"]=replay;v["wholeFitReplay"]=Value::Null;v["candidate"]=Value::Null;v["effectiveInputContract"]=Value::Null;
                v["child"]=engineering::start_search(&json!({"grammar":v["constructionGrammar"],"observations":v["fit"]}),false)?;
                v["phase"]=json!("construct-from-fit-only");reset_acquired_fit_priority(&mut v);
                return Ok(suspended(&v,Value::Null));
            }
            let evaluation=projected_cases(&v["evaluation"],&v["effectiveInputContract"])?;
            let eval=engineering::start_evaluation(&json!({"candidate":v["candidate"],"cases":evaluation}))?;
            v["actualComposedWholeOriginalFitReplay"]=replay;v["wholeFitReplay"]=Value::Null;v["fit"]=json!(fit);v["evaluation"]=json!(evaluation);
            v["phase"]=json!("independent-source-evaluation");v["child"]=eval;v["constructionGrammar"]=Value::Null;
            Ok(suspended(&v,Value::Null))
        }
        Some("independent-source-evaluation")=>{
            let assessed=engineering::resume_evaluation(&v["child"],&g,c)?;
            if assessed["state"]=="suspended"{v["child"]=assessed["checkpoint"].clone();return Ok(suspended(&v,assessed["blocker"].clone()));}
            if assessed["state"]!="evaluated"||assessed["passed"]!=true{
                let failure=seal(&json!({"schema":"asterion.control.original-competence-failure/1",
                    "goalDigest":q["goalDraft"]["digest"],"originalObjective":mapping["originalObjective"],
                    "failedCandidateDigest":sha(&v["candidate"].to_string()),"originalAssessment":assessed,
                    "previousFitTable":mapping["fitTable"],"previousEvaluationTable":mapping["evaluationTable"],"originalStableRoleObligation":obligation,
                    "failedExecutable":{"program":v["candidate"]["program"],"programContentSha256":sha(&v["candidate"]["program"].to_string()),"programDigest":assessed["programDigest"],"trainingRoots":v["candidate"]["trainingRoots"],"actualInputContract":v["effectiveInputContract"]},
                    "originalEvaluationInputPins":v["evaluation"].as_array().unwrap().iter().map(|r|sha(&r["input"].to_string())).collect::<BTreeSet<_>>(),
                    "externalEffectsAuthorized":false}));
                return Ok(json!({"state":"competence-independent-evaluation-failed","selectedMapping":mapping,"actualDerivedInputContract":v["effectiveInputContract"],
                    "independentAssessment":assessed,"failureLearningReceipt":failure,"heldOutLabelsFedBackIntoSearch":false,
                    "requiresNewIndependentEvaluationSourceBeforeAnotherCandidate":true,"externalEffectsAuthorized":false,"activationAuthorized":false}));
            }
            v["assessment"]=assessed;v["phase"]=json!("portable-skill-construction");v["child"]=Value::Null;
            if prior_executable["program"].is_object()&&prior_executable["actualInputContract"]["selectedActualInputRoles"]==v["effectiveInputContract"]["selectedActualInputRoles"]{
                let mut baseline=json!({"program":prior_executable["program"],"cases":v["evaluation"]});if prior_executable["trainingRoots"].is_array(){baseline["trainingRoots"]=prior_executable["trainingRoots"].clone();}
                v["child"]=engineering::start_evaluation(&baseline)?;v["phase"]=json!("independent-prior-mechanism-comparison");
            }
            Ok(suspended(&v,Value::Null))
        }
        Some("independent-prior-mechanism-comparison")=>{
            let baseline=engineering::resume_evaluation(&v["child"],&g,c)?;
            if baseline["state"]=="suspended"{v["child"]=baseline["checkpoint"].clone();return Ok(suspended(&v,baseline["blocker"].clone()));}
            if baseline["state"]!="evaluated"||baseline["programDigest"]!=prior_executable["programDigest"]||baseline["evidenceDigest"]!=v["assessment"]["evidenceDigest"]{return Err("E_INTEGRITY: actual fresh prior mechanism comparison changed".into());}
            let failures=baseline["failedObservations"].as_array().map(Vec::len).unwrap_or(0);
            v["freshDifferentialPriorMechanismAssessment"]=json!({"priorProgramDigest":baseline["programDigest"],"candidateProgramDigest":v["assessment"]["programDigest"],"freshSharedIndependentEvidenceDigest":baseline["evidenceDigest"],"baselineActualResultDigest":baseline["resultDigest"],"candidateActualResultDigest":v["assessment"]["resultDigest"],"actualPriorFailureCasesOnFreshAssessment":failures,"actualCorrectedFreshCases":failures,"candidatePassedAllFreshCases":true,"demonstratedFreshDifferentialImprovement":failures>0,"historicalHeldOutLabelsReused":false,"activationAuthorized":false});
            v["child"]=Value::Null;v["phase"]=json!("portable-skill-construction");Ok(suspended(&v,Value::Null))
        }
        Some("portable-skill-construction")=>{
            let role=st(mapping,"fieldRole")?;
            let mut program=v["candidate"]["program"].clone();
            let body=program["body"].take();
            program["body"]=json!({"op":"record","fields":{(role):body}});
            let examples=v["fit"].as_array().unwrap().iter().map(|r|{
                let output=json!({(role):r["output"]});
                json!({"input":r["input"],"expected":output,"actual":output,"matched":true,
                    "sourceRowId":r["id"],"evidenceKind":"source-executable-prediction-replay"})
            }).collect::<Vec<_>>();
            let source=format!("acquired-workflow-competence:{scope}");
            let mut original_sources=Vec::new();
            for (key,kind) in [("fitTable","construction"),("evaluationTable","independent-assessment")]{
                let t=&mapping[key];original_sources.push(json!({"sourceId":t["sourceId"],"sourceSha256":t["sourceSha256"],
                    "sourceScopeDigest":t["scopeDigest"],"originalIndependentWitnessSha256s":t["originalIndependentWitnessSha256s"],"supportKind":kind}));
            }
            for r in v["corpus"].as_array().into_iter().flatten().filter_map(|r|r.get("sourceProgramWitness")){
                original_sources.push(json!({"sourceId":r["sourceId"],"sourceSha256":r["sourceSha256"],
                    "sourceScopeDigest":r["sourceScopeDigest"],"originalIndependentWitnessSha256s":r["originalIndependentWitnessSha256s"],"supportKind":"source-operator"}));
            }
            for r in v["corpus"].as_array().into_iter().flatten().flat_map(|r|r["retainedSourceEvidence"].as_array().into_iter().flatten()){
                original_sources.push(json!({"sourceId":r["sourceId"],"sourceSha256":r["sourceSha256"],"sourceScopeDigest":r["sourceScopeDigest"],"originalIndependentWitnessSha256s":r["originalIndependentWitnessSha256s"],"supportKind":"source-operator"}));
            }
            let mut seen=BTreeSet::new();original_sources.retain(|r|seen.insert(r.to_string()));
            let inherited=v["corpus"].as_array().into_iter().flatten().flat_map(|r|r["sourceContentLineage"].as_array().into_iter().flatten().filter_map(Value::as_str)).collect::<BTreeSet<_>>();
            let candidate=json!({"originalEvidenceSources":original_sources,"originalSourceContentPins":inherited,"complete":true,"externalEffectsAuthorized":false,"publicationAuthorized":false,"sourceRoot":source,
                "originalObjective":mapping["originalObjective"],"program":program,"prospectiveEvaluation":examples,
                "sourceExamplesAreExecutablePredictions":true});
            let created=native_skill::create(&json!({"name":format!("workflow-role-{}",&scope[..16]),"objective":mapping["originalObjective"],
                "sourceRoot":source,"candidates":[candidate],"grant":g}),c)?;
            if created["state"]!="native-computation-skill-created"{return Err("E_EVIDENCE: acquired source did not establish a portable typed skill".into());}
            Ok(json!({"state":"acquired-source-derived-workflow-competence","selectedMapping":mapping,
                "capsule":created["capsule"],"constructionCandidate":v["candidate"],"independentAssessment":v["assessment"],
                "actualDerivedInputContract":v["effectiveInputContract"],"freshDifferentialPriorMechanismAssessment":v["freshDifferentialPriorMechanismAssessment"],"independentAssessmentComparedCompleteStructuredOutcome":true,
                "actualFactorizedConstructionUnresolved":v["actualFactorizedConstructionUnresolved"],
                "actualComposedWholeOriginalFitReplay":v["actualComposedWholeOriginalFitReplay"],"actualComposedWholeFitContradiction":v["actualComposedWholeFitContradiction"],
                "actualObservedTransitionConstructionUnresolved":v["actualObservedTransitionConstructionUnresolved"],
                "originalObservedStateTraceRoleReceipt":if v["originalObservedStateTracePlan"].is_object(){json!({"alignmentDigest":v["originalObservedStateTracePlan"]["digest"],
                    "eventRole":v["originalObservedStateTracePlan"]["body"]["eventInputRole"],"outputMode":v["originalObservedStateTracePlan"]["body"]["outputMode"],
                    "observationOnlyRolesExcluded":v["originalObservedStateTracePlan"]["body"]["excludedObservationOnlyInputRoles"],
                    "actualTransitionFitObservationCount":v["originalObservedStateTracePlan"]["body"]["actualOriginalFitTransitionCases"].as_array().map(Vec::len).unwrap_or(0),
                    "derivedFromActualAdjacentOriginalPrefixObservations":v["originalObservedStateTracePlan"]["body"]["derivedFromObservedAdjacentPrefixesRatherThanAvailableFullTrace"]==true,
                    "actualAdjacentOriginalSourceWitnesses":v["originalObservedStateTracePlan"]["body"]["actualOriginalAdjacentPrefixSourceWitnesses"],
                    "independentWholeSequenceEvaluationEstablished":true})}else{Value::Null},
                "sourceDisjointEvaluationPassed":true,"historicalEvaluationLabelsFedIntoConstruction":false,
                "requiresHostOriginalSourceAuthenticationBeforeRetention":true,"activationAuthorized":false,
                "publicationAuthorized":false,"externalEffectsAuthorized":false}))
        }
        _=>Err("E_INTEGRITY: unknown competence acquisition continuation".into())
    }
}
