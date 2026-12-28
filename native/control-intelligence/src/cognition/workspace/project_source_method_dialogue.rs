//! Shared original document/connector relational intelligence and portable
//! source-work method transfer. Exact current observations retain physical
//! source paths even when a newly encountered field is bound to an acquired
//! logical role. No old value, endpoint, or approval is reused.
use super::*;
use crate::cognition::relational_observation::{Source,EvidenceFact,ratio_query,collection_query,relational_operation_requested,structured_original_selected};
type R<T>=Result<T,String>;
fn sha(s:&str)->String{asterion_store::persistence::hash(s.as_bytes())}
fn esc(s:&str)->String{s.replace('~',"~0").replace('/',"~1")}
fn leaf(s:&str)->String{s.rsplit('/').next().unwrap_or("").replace("~1","/").replace("~0","~")}
fn canon(s:&str)->String{s.chars().filter(|c|c.is_alphanumeric()).flat_map(char::to_lowercase).collect()}
fn words(s:&str)->BTreeSet<String>{let mut a=String::new();let mut lower=false;for c in s.chars(){if lower&&c.is_uppercase(){a.push(' ');}a.push(if c.is_alphanumeric(){c.to_lowercase().next().unwrap_or(c)}else{' '});lower=c.is_lowercase();}a.split_whitespace().filter(|w|w.len()>2&&!matches!(*w,"the"|"and"|"for"|"from"|"with")).map(str::to_owned).collect()}
fn stop(c:&AtomicBool)->R<()>{if c.load(Ordering::Acquire){Err("E_CANCELLED: current original source method".into())}else{Ok(())}}
fn kind(v:&Value)->Option<&'static str>{if v.is_i64()||v.is_u64(){Some("integer")}else if v.is_number(){Some("number")}else if v.is_string(){Some("string")}else if v.is_boolean(){Some("boolean")}else{None}}
fn agrees(actual:&str,required:&str)->bool{actual==required||actual=="integer"&&required=="number"}
#[derive(Clone)]
struct Original{source:Source,facts:Vec<EvidenceFact>,witness:BTreeMap<String,Value>,scope:Value,fields:BTreeMap<String,usize>}
fn fact(source:&Source,path:&str,value:Value,count:bool,physical:&Value,facts:&mut Vec<EvidenceFact>,witness:&mut BTreeMap<String,Value>){
    let id=sha(&json!([source.root,source.sha,path,value,count,physical]).to_string());
    facts.push(EvidenceFact{id:id.clone(),predicate:if count{"tool_observed_collection_count".into()}else{"tool_observed_field".into()},
        arguments:vec![json!(source.id),json!(path),value],sources:vec![source.root.clone()]});
    witness.insert(id,physical.clone());
}
// Allocate against the actual request grant rather than an arbitrary
// witness count. A source is admitted atomically or not used at all.
struct WitnessBudget{memory:u64,work:u64}
impl WitnessBudget{
    fn charge(&mut self,bytes:u64,work:u64)->R<()>{
        if bytes>self.memory||work>self.work{return Err("E_RESOURCE: original structured document exceeds current relational grant".into());}
        self.memory-=bytes;self.work-=work;Ok(())
    }
}
fn walk(source:&Source,v:&Value,path:&str,scope:&Value,facts:&mut Vec<EvidenceFact>,proof:&mut BTreeMap<String,Value>,budget:&mut WitnessBudget,c:&AtomicBool)->R<()>{
    let mut stack=vec![(v,path.to_owned())];
    let scope_bytes=scope.to_string().len() as u64;
    while let Some((v,path))=stack.pop(){
        stop(c)?;budget.charge(0,1)?;
        match v{
            Value::Object(m)=>{
                budget.charge(m.iter().map(|(k,_)|(path.len()+k.len()*2+48) as u64).fold(0,u64::saturating_add),0)?;
                for(k,v)in m.iter().rev(){stack.push((v,format!("{path}/{}",esc(k))));}
            }
            Value::Array(a)=>{
                budget.charge((a.len() as u64).saturating_mul(path.len() as u64+72).saturating_add(scope_bytes+512),0)?;
                fact(source,&path,json!(a.len()),true,&json!({"source":scope,"originalPointer":path,"observedCollectionCount":a.len()}),facts,proof);
                for(i,v)in a.iter().enumerate().rev(){stack.push((v,format!("{path}/{i}")));}
            }
            _ if kind(v).is_some()=>{
                let encoded=v.to_string();budget.charge(scope_bytes+512+(path.len() as u64).saturating_mul(3)+(encoded.len() as u64).saturating_mul(2),0)?;
                fact(source,&path,v.clone(),false,&json!({"source":scope,"originalPointer":path,"observedValueSha256":sha(&encoded)}),facts,proof);
            }
            _=>{}
        }
    }Ok(())
}
fn originals(s:&Interaction,contextual:bool,grant:&Value,c:&AtomicBool)->R<(Vec<Original>,Vec<Value>)>{
    let (observations,scopes)=s.evidence.structured_relational_workflow_sources(grant["memoryBytes"].as_u64().unwrap_or(64<<20))?;let mut result=Vec::new();
    let mut deferred=scopes.as_array().into_iter().flatten().filter(|r|r["structuredSourceDeferred"]==true).cloned().collect::<Vec<_>>();
    let mut budget=WitnessBudget{memory:grant["memoryBytes"].as_u64().unwrap_or(64<<20)/3,work:grant["primitiveWork"].as_u64().unwrap_or(1_000_000)};
    for row in observations.as_array().into_iter().flatten(){
        stop(c)?;if !structured_original_selected(row){continue;}let raw=row["sourceJson"].as_str().ok_or("E_EVIDENCE: current original structured source bytes")?;
        let root=row["sourceId"].as_str().ok_or("E_EVIDENCE: current original source identity")?;
        let pin=row["sourceSha256"].as_str().ok_or("E_EVIDENCE: current original source digest")?;
        if sha(raw)!=pin||row["originalSourceSelected"]!=true||row["externalEffectsAuthorized"]!=false{return Err("E_INTEGRITY: current selected source changed".into());}
        let doc:Value=serde_json::from_str(raw).map_err(|_|"E_TYPE: current structured original source")?;
        if row.get("selectedPointers").is_none()&&(doc["schema"].as_str().is_some_and(|v|v.starts_with("asterion.control."))||doc["openapi"].is_string()&&doc["paths"].is_object()){continue;}
        let mut source_budget=WitnessBudget{memory:budget.memory,work:budget.work};
        if source_budget.charge((raw.len() as u64).saturating_mul(3),0).is_err(){deferred.push(json!({"sourceId":root,"sourceSha256":pin,"sourceBytes":raw.len(),"reason":"current structured source allocation"}));continue;}
        let label=scopes.as_array().into_iter().flatten().find(|r|r["sourceId"]==root).and_then(|r|r["name"].as_str()).unwrap_or(root);
        let scope=json!({"sourceId":root,"sourceSha256":pin,"sourceScopeDigest":row["sourceScopeDigest"],"sourceKind":row["sourceKind"],"sourceLabel":label});
        let source=Source{root:root.into(),id:format!("original:{pin}"),sha:pin.into(),capability:label.into(),payload:doc};
        let mut facts=Vec::new();let mut proof=BTreeMap::new();
        let completed=(||->R<()>{
            if let Some(paths)=row.get("selectedPointers"){
                let mut unique=BTreeSet::<String>::new();
                for path in paths.as_array().ok_or("E_SCOPE: exact selected source field pointers")?{
                    let p=path.as_str().ok_or("E_TYPE: exact original source field pointer")?;
                    unique.insert(p.to_owned());
                }
                let mut cover=Vec::<String>::new();
                for p in unique{if !cover.iter().any(|a|p==*a||p.strip_prefix(a.as_str()).is_some_and(|tail|tail.starts_with('/'))){cover.push(p);}}
                for p in cover{walk(&source,source.payload.pointer(&p).ok_or("E_EVIDENCE: selected original field absent")?,&p,&scope,&mut facts,&mut proof,&mut source_budget,c)?;}
            }else{walk(&source,&source.payload,"",&scope,&mut facts,&mut proof,&mut source_budget,c)?;}
            Ok(())
        })();
        match completed{Ok(())=>budget=source_budget,Err(e) if e.starts_with("E_RESOURCE:")=>{deferred.push(json!({"sourceId":root,"sourceSha256":pin,"sourceBytes":raw.len(),"reason":e}));continue;},Err(e)=>return Err(e)}
        let fields=field_index(&facts);result.push(Original{source,facts,witness:proof,scope,fields});
    }
    // Existing actual connector observations enter through their exact
    // retained native receipt/fact validator. Never derive new facts from
    // an unreviewed partner response or a reported operation completion.
    for(source,facts)in observed_relational_dialogue::actual_inputs(s,contextual){
        stop(c)?;
        let scope=json!({"sourceId":source.root,"sourceSha256":source.sha,"originalRequestId":source.id,"sourceKind":"reviewed-connector-observation",
            "sourceLabel":source.capability,"providerSourceTruthIndependentlyEstablished":false});
        let mut proof=BTreeMap::new();
        for f in &facts{
            proof.insert(f.id.clone(),json!({"source":scope,"originalPointer":f.arguments.get(1),"observedValueSha256":f.arguments.get(2).map(|v|sha(&v.to_string())),
                "originalObservedFactId":f.id}));
        }
        let fields=field_index(&facts);result.push(Original{source,facts,witness:proof,scope,fields});
    }
    Ok((result,deferred))
}
fn derived(question:&str,original:&Original)->R<Option<(Value,String,Vec<Value>)>>{
    let result=ratio_query(question,&original.source,&original.facts).and_then(|r|if r.is_some(){Ok(r)}else{collection_query(question,&original.source,&original.facts)});
    match result{
        Ok(Some((plan,text,mut rows)))=>{
            for row in &mut rows{
                let id=row["factId"].as_str().ok_or("E_EVIDENCE: exact original relational witness identity")?;
                row["originalSourceWitness"]=original.witness.get(id).cloned().ok_or("E_INTEGRITY: actual original source witness lost")?;
            }Ok(Some((plan,text,rows)))
        }
        Ok(None)=>Ok(None),Err(e)if e.starts_with("E_INPUT:")=>Ok(None),Err(e)=>Err(e)
    }
}
#[derive(Clone)]
struct Table<'a>{source:usize,path:String,rows:&'a [Value],fields:BTreeMap<String,String>}
fn collect_tables<'a>(original:&'a Original,source:usize,out:&mut Vec<Table<'a>>,c:&AtomicBool)->R<()>{
    let mut seen=BTreeSet::new();
    for f in &original.facts{
        stop(c)?;
        if f.predicate!="tool_observed_collection_count"{continue;}
        let Some(path)=f.arguments.get(1).and_then(Value::as_str)else{continue;};
        if !seen.insert(path){continue;}
        let Some(a)=original.source.payload.pointer(path).and_then(Value::as_array)else{continue;};
        if f.arguments.get(2).and_then(Value::as_u64)!=Some(a.len() as u64)||a.is_empty()||!a.iter().all(Value::is_object){continue;}
        let mut fields=BTreeMap::new();
        for(k,x)in a[0].as_object().unwrap(){
            let Some(mut t)=kind(x)else{continue;};
            if matches!(t,"integer"|"number")&&a.iter().any(|r|r.get(k).and_then(kind)==Some("number")){t="number";}
            if a.iter().all(|r|r.get(k).and_then(kind).is_some_and(|p|agrees(p,t))){fields.insert(k.clone(),t.into());}
        }
        if !fields.is_empty(){out.push(Table{source,path:path.into(),rows:a.as_slice(),fields});}
    }Ok(())
}
fn field_index(facts:&[EvidenceFact])->BTreeMap<String,usize>{
    facts.iter().enumerate().filter_map(|(i,f)|{if f.predicate!="tool_observed_field"{return None;}Some((f.arguments.get(1)?.as_str()?.to_owned(),i))}).collect()
}
fn admitted_field(original:&Original,path:&str,value:&Value)->bool{
    original.fields.get(path).and_then(|i|original.facts.get(*i)).and_then(|f|f.arguments.get(2))==Some(value)
}
fn method_pin(s:&Interaction,artifact:&Value)->R<Value>{
    s.project_competence_catalog["methodPins"].as_array().into_iter().flatten().find(|p|p["artifactDigest"]==artifact["digest"]).cloned()
        .ok_or("E_INTEGRITY: original retained source-work method pin missing".into())
}
fn compatible_mechanisms(s:&Interaction,role:&str)->Vec<Value>{
    let terms=words(role);let mut options=Vec::new();
    for d in s.integration_catalog["descriptors"].as_array().into_iter().flatten(){
        if d["externalEffectsAuthorized"]!=false||!matches!(d["access"].as_str(),Some("public-source-read"|"local-read"|"reviewed-action")){continue;}
        let actual=d["title"].as_str().unwrap_or("").to_owned()+" "+d["description"].as_str().unwrap_or("")+" "+&d["declaredOutputSchema"].to_string();
        let rank=terms.intersection(&words(&actual)).count();if rank==0{continue;}
        options.push((rank,json!({"capabilityId":d["id"],"title":d["title"],"revision":d["revision"],"access":d["access"],"requiredOriginalArguments":d["inputSchema"],
            "declaredOutcomeOnly":true,"requiresExactReviewedSourceAcquisition":true,"externalEffectsAuthorized":false})));
    }
    options.sort_by(|a,b|b.0.cmp(&a.0));options.into_iter().take(8).map(|(_,r)|r).collect()
}
/// Transfer a learned logical role to actual new source fields. Aliases are
/// present only in this ephemeral local relational projection; every value
/// goes back to the original physical field witness. Structural ambiguity
/// never becomes a guessed source family equivalence.
fn binding_candidate(method:&Value,logical:&str,table:&Table,original:&Original,field:&str,score:usize)->Value{
    let mut row=json!({"methodDigest":method["digest"],"logicalRole":logical,"source":original.scope,
        "collectionPointer":table.path,"field":field,"lexicalRoleScore":score,"fieldType":table.fields.get(field)});
    row["bindingDigest"]=json!(sha(&row.to_string()));row
}
fn transfer(s:&Interaction,originals:&[Original],objective:&str,reviewed:&BTreeSet<String>,c:&AtomicBool)->R<Option<(Value,String,BTreeSet<String>,Value)>>{
    let intent=words(objective);let mut tables=Vec::new();
    for(i,o)in originals.iter().enumerate(){collect_tables(o,i,&mut tables,c)?;}
    let mut plans=Vec::new();let mut missing=Vec::new();let mut ambiguity=Vec::new();
    for(name,method)in s.project_competence_catalog["methods"].as_object().into_iter().flatten(){
        if method["body"]["schema"]!="asterion.control.source-work-skill/1"||method["body"]["observedValuesRetained"]!=false||
            method["body"]["networkAuthorityRetained"]!=false{continue;}
        let pin=method_pin(s,method)?;
        let explicit=intent.intersection(&words(name)).next().is_some();
        let historical=method["body"]["acquiredRoleProvenance"].as_array().into_iter().flatten()
            .flat_map(|r|r["originalReceiptDigests"].as_array().into_iter().flatten().chain(r["sourceResultPins"].as_array().into_iter().flatten()))
            .chain(method["body"]["originalSourceContentPins"].as_array().into_iter().flatten()).filter_map(Value::as_str).collect::<BTreeSet<_>>();
        let mut roles=Vec::new();
        for role in method["body"]["roles"].as_array().into_iter().flatten(){
            stop(c)?;
            let Some(logical)=role["logicalFieldName"].as_str()else{continue;};
            if !explicit&&intent.is_disjoint(&words(logical)){continue;}
            let Some(required)=role["valueType"].as_str()else{continue;};
            let floor=role["minimumDistinctWorkAndReceiptObservations"].as_u64().unwrap_or(1) as usize;
            let mut candidates=Vec::new();
            for(ti,t)in tables.iter().enumerate(){
                let original=&originals[t.source];
                if historical.contains(original.source.sha.as_str()){continue;}
                for(field,shape)in &t.fields{
                    if !agrees(shape,required){continue;}
                    // Every row must be an actual admitted original field,
                    // not an unselected value from the rest of a payload.
                    if !t.rows.iter().enumerate().all(|(i,r)|admitted_field(original,&format!("{}/{i}/{}",t.path,esc(field)),&r[field])){continue;}
                    let overlap=words(logical).intersection(&words(field)).count();
                    let score=if canon(logical)==canon(field){100}else{overlap*10};
                    let row=binding_candidate(method,logical,t,original,field,score);
                    let approved=row["bindingDigest"].as_str().is_some_and(|p|reviewed.contains(p));
                    if approved{candidates.push((score+1000,ti,field.clone()));continue;}
                    if score==0{
                        if explicit&&intent.intersection(&words(field)).next().is_some(){
                            ambiguity.push(json!({"method":name,"logicalRole":logical,"sourceAlternatives":[row],
                                "typedCorrespondenceNeedsOriginalOwnerClarification":true}));
                        }
                        continue;
                    }
                    candidates.push((score,ti,field.clone()));
                }
            }
            candidates.sort_by(|a,b|b.0.cmp(&a.0).then(a.1.cmp(&b.1)).then(a.2.cmp(&b.2)));
            // Per independently selected original source choose its unique
            // actual semantic-label/type role. Tied columns stay explicit.
            let mut per_source=BTreeMap::<usize,Vec<(usize,usize,String)>>::new();
            for row in candidates{per_source.entry(tables[row.1].source).or_default().push(row);}
            let mut selected=Vec::new();
            for(_,mut group)in per_source{
                group.sort_by(|a,b|b.0.cmp(&a.0));
                if group.get(1).is_some_and(|r|r.0==group[0].0){
                    ambiguity.push(json!({"method":name,"logicalRole":logical,"sourceAlternatives":group.iter().take(6).map(|(score,ti,f)|
                        binding_candidate(method,logical,&tables[*ti],&originals[tables[*ti].source],f,*score)).collect::<Vec<_>>()}));continue;
                }
                selected.push(group.remove(0));
            }
            let distinct=selected.iter().map(|(_,ti,_)|&originals[tables[*ti].source].source.sha).collect::<BTreeSet<_>>().len();
            if distinct<floor{
                missing.push(json!({"method":name,"logicalRole":logical,"requiredOriginalType":required,"missingDistinctFreshSources":floor-distinct,
                    "actualAdvertisedMechanisms":compatible_mechanisms(s,logical),"externalEffectsAuthorized":false}));continue;
            }
            if selected.len()>1{
                // Independent sources may describe differently defined
                // fields. Automatic merge is permitted only for exact same
                // logical role, or explicitly requested across-source
                // comparison with a unique original role in each source.
                let same=selected.iter().all(|(rank,_,_)|*rank==100);
                let explicit_across=intent.contains("across")||intent.contains("combined")||intent.contains("overall");
                let explicitly_bound=selected.iter().all(|(rank,_,_)|*rank>=1000);
                if (!same||!explicit_across)&&!explicitly_bound{
                    ambiguity.push(json!({"method":name,"logicalRole":logical,"requiresExactCrossSourceRoleAndRegimeReview":true,
                        "sourceAlternatives":selected.iter().map(|(rank,ti,f)|binding_candidate(method,logical,&tables[*ti],
                            &originals[tables[*ti].source],f,*rank%1000)).collect::<Vec<_>>() }));continue;
                }
            }
            roles.push((logical.to_owned(),selected));
        }
        // One exact common role projection may support all of the current
        // natural relational operators, including an independently new
        // filter, group or threshold. Never replay the old query constant.
        if roles.len()!=1{continue;}
        let(logical,selected)=roles.remove(0);let mut data=Vec::new();let mut lineage=Vec::new();let mut roots=BTreeSet::new();
        for(_,ti,physical)in &selected{
            let table=&tables[*ti];let original=&originals[table.source];roots.insert(original.source.root.clone());
            for(i,row)in table.rows.iter().enumerate(){
                let mut out=serde_json::Map::new();let mut evidence=BTreeMap::new();
                for(k,v)in row.as_object().unwrap(){
                    let ptr=format!("{}/{i}/{}",table.path,esc(k));
                    if !admitted_field(original,&ptr,v){continue;}
                    let k=if k==physical{logical.clone()}else{k.clone()};
                    if out.insert(k.clone(),v.clone()).is_some(){return Err("E_SCOPE: current original field role projection conflicts".into());}
                    evidence.insert(k,json!({"source":original.scope,"originalPointer":ptr,"observedValueSha256":sha(&v.to_string())}));
                }
                if !out.contains_key(&logical){continue;}
                data.push(Value::Object(out));lineage.push(evidence);
            }
        }
        let payload=json!({"observations":data});let projection=sha(&payload.to_string());let source=Source{root:format!("current-role-projection:{projection}"),
            id:format!("current-role-projection:{projection}"),sha:projection,capability:name.clone(),payload};
        let mut facts=Vec::new();let mut proofs=BTreeMap::new();
        fact(&source,"/observations",json!(lineage.len()),true,&json!({"actualOriginalRowWitnesses":lineage,"roleProjection":logical}),&mut facts,&mut proofs);
        for(i,row)in source.payload["observations"].as_array().unwrap().iter().enumerate(){
            for(k,v)in row.as_object().unwrap(){let p=format!("/observations/{i}/{}",esc(k));fact(&source,&p,v.clone(),false,&lineage[i][k],&mut facts,&mut proofs);}
        }
        let fields=field_index(&facts);let o=Original{source,facts,witness:proofs,scope:json!({"selectedFreshSourceRoots":roots,"projectMethodDigest":method["digest"]}),fields};
        if let Some((plan,text,witnesses))=derived(objective,&o)?{
            let result=json!({"state":"fresh-original-source-method-executed","derivedQuery":plan,"observationWitnesses":witnesses,
                "selectedActualFreshSourceRoles":selected.iter().map(|(_,ti,field)|json!({"source":originals[tables[*ti].source].scope,
                    "collectionPointer":tables[*ti].path,"originalPhysicalField":field,"learnedLogicalRole":logical})).collect::<Vec<_>>(),
                "originalNewObjective":objective,"historicalQueryValuesOrAuthorityReused":false,"sourceTruthIndependentlyEstablished":false,"externalEffectsAuthorized":false});
            let binding=json!({"selectedProjectMethod":name,"methodDigest":method["digest"],"selectedProjectMethodPin":pin,
                "sourceDependencies":pin["sourceDependencies"],"historicalValuesReused":false,"externalEffectsAuthorized":false});
            plans.push((result,text,roots,binding));
        }
    }
    if plans.len()==1{return Ok(plans.pop());}
    if plans.len()>1||!missing.is_empty()||!ambiguity.is_empty(){
        let mut reply=String::from("I found previously learned source-work methods relevant to this objective. The exact fresh source roles are incomplete or ambiguous.");
        for m in missing.iter().take(6){reply.push_str(&format!(" \nMissing {} ({} fresh sources).",m["logicalRole"].as_str().unwrap_or("source role"),m["missingDistinctFreshSources"]));}
        reply.push_str(" No historical values have been reused.");
        return Ok(Some((json!({"state":"review-fresh-original-source-method-correspondences","missingOriginalSourceRoles":missing,
            "ambiguousOriginalRoleBindings":ambiguity,"candidateLocalComputations":plans.iter().map(|p|&p.0).collect::<Vec<_>>(),
            "externalEffectsAuthorized":false}),reply,BTreeSet::new(),Value::Null)));
    }
    Ok(None)
}
fn pending_selection(s:&Interaction)->R<Option<(String,BTreeSet<String>)>>{
    let pending=&s.discourse["projectSourceMethodPending"];let b=&pending["body"];
    if b.is_null(){return Ok(None);}
    if pending["digest"]!=sha(&b.to_string()){return Err("E_INTEGRITY: original pending source method correspondence changed".into());}
    let text=s.text.trim();let intent=words(text);if intent.is_empty(){return Ok(None);}
    let mut named=Vec::new();
    for row in b["candidateBindings"].as_array().into_iter().flatten(){
        let field=row["field"].as_str().unwrap_or("");
        let fw=words(field);
        if fw.is_empty()||!fw.is_subset(&intent){continue;}
        let label=row["source"]["sourceLabel"].as_str().unwrap_or("");
        let label_overlap=intent.intersection(&words(label)).count();
        named.push((label_overlap,row));
    }
    if named.is_empty(){return Ok(None);}
    let sources=named.iter().filter_map(|(_,r)|r["source"]["sourceId"].as_str()).collect::<BTreeSet<_>>();
    if sources.len()>1&&named.iter().all(|(rank,_)|*rank==0)&&!intent.contains("all")&&!intent.contains("both")&&!intent.contains("across"){
        // A field name alone is not consent to merge different original
        // source regimes. Ask for the actual source or explicit group.
        return Ok(None);
    }
    let mut selected=BTreeSet::new();
    let mut roles=BTreeMap::<(&str,&str),Vec<(usize,&Value)>>::new();
    for(rank,row)in named{
        let role=row["logicalRole"].as_str().unwrap_or("");let source=row["source"]["sourceId"].as_str().unwrap_or("");
        roles.entry((role,source)).or_default().push((rank,row));
    }
    for(_,mut group)in roles{
        group.sort_by(|a,b|b.0.cmp(&a.0));
        if group.get(1).is_some_and(|r|r.0==group[0].0){return Ok(None);}
        if let Some(p)=group[0].1["bindingDigest"].as_str(){selected.insert(p.to_owned());}
    }
    if selected.is_empty(){return Ok(None);}
    Ok(Some((b["originalObjective"].as_str().ok_or("E_INTEGRITY: original pending objective missing")?.to_owned(),selected)))
}
fn remember_review(s:&mut Interaction,objective:&str,root:&str,result:&Value)->R<()>{
    if result["state"]!="review-fresh-original-source-method-correspondences"{
        if s.discourse.is_object(){s.discourse.as_object_mut().unwrap().remove("projectSourceMethodPending");}return Ok(());
    }
    let candidates=result["ambiguousOriginalRoleBindings"].as_array().into_iter().flatten()
        .flat_map(|r|r["sourceAlternatives"].as_array().into_iter().flatten()).cloned().collect::<Vec<_>>();
    if candidates.is_empty(){return Ok(());}
    if !s.discourse.is_object(){s.discourse=json!({});}
    let body=json!({"originalObjective":objective,"originalSource":root,"candidateBindings":candidates,
        "rawOriginalSourceValuesRetained":false,"externalEffectsAuthorized":false});
    s.discourse["projectSourceMethodPending"]=json!({"body":body,"digest":sha(&body.to_string())});Ok(())
}
fn acquisition_continuation(s:&Interaction)->R<Option<(String,String)>>{
    let p=&s.discourse["projectSourceAcquisition"];let b=&p["body"];
    if b.is_null(){return Ok(None);}
    if p["digest"]!=sha(&b.to_string()){return Err("E_INTEGRITY: original source acquisition objective changed".into());}
    let low=s.text.trim().trim_end_matches(['.','!','?']).to_ascii_lowercase();
    if !matches!(low.as_str(),"continue"|"continue with the evidence"|"answer now"|"continue the original objective"|"answer the original question"|"use the new evidence")&&b["originalObjective"].as_str()!=Some(s.text.trim()){return Ok(None);}
    let observation=&s.discourse["lastIntegrationObservation"];
    if observation["originalSource"]!=b["originalSource"]||observation["sourceObjective"]!=b["originalObjective"]||
       !b["offeredReads"].as_array().into_iter().flatten().any(|r|r["capability"]==observation["receipt"]["capability"]&&r["revision"]==observation["receipt"]["revision"]){
        return Ok(None);
    }
    if !observed_relational_dialogue::actual_inputs(s,true).iter().any(|(r,_)|Some(r.root.as_str())==observation["sourceRoot"].as_str()){return Ok(None);}
    Ok(Some((b["originalObjective"].as_str().ok_or("E_INTEGRITY: original acquisition objective")?.to_owned(),b["originalSource"].as_str().ok_or("E_INTEGRITY: original acquisition source")?.to_owned())))
}
fn offer_missing(s:&mut Interaction,objective:&str,root:&str,result:&Value,text:&mut String,grant:&Value,c:&AtomicBool)->R<()>{
    if result["state"]!="review-fresh-original-source-method-correspondences"{
        if s.discourse.is_object(){s.discourse.as_object_mut().unwrap().remove("projectSourceAcquisition");s.discourse.as_object_mut().unwrap().remove("projectSourceAcquisitionObservations");}
        return Ok(());
    }
    let eligible=result["missingOriginalSourceRoles"].as_array().into_iter().flatten()
        .flat_map(|m|m["actualAdvertisedMechanisms"].as_array().into_iter().flatten())
        .filter(|m|matches!(m["access"].as_str(),Some("public-source-read"|"local-read")))
        .filter_map(|m|Some((m["capabilityId"].as_str()?.to_owned(),m["revision"].as_str()?.to_owned()))).collect::<BTreeSet<_>>();
    if let Some((reply,reads))=integration_dialogue::offer_acquisition(s,objective,root,&eligible,grant,c)?{
        text.push_str("\n");text.push_str(&reply);
        if s.discourse["projectSourceAcquisition"]["body"]["originalSource"]!=root{s.discourse.as_object_mut().unwrap().remove("projectSourceAcquisitionObservations");}
        let b=json!({"originalObjective":objective,"originalSource":root,"offeredReads":reads,"historicalValuesOrAuthorityReused":false,"externalEffectsAuthorized":false});
        s.discourse["projectSourceAcquisition"]=json!({"body":b,"digest":sha(&b.to_string())});
    }
    Ok(())
}
pub(super) fn roots(s:&Interaction)->impl Iterator<Item=&str>{
    s.discourse["projectSourceMethodPending"]["body"]["candidateBindings"].as_array().into_iter().flatten()
        .filter_map(|r|r["source"]["sourceId"].as_str())
        .chain(s.discourse["projectSourceMethodPending"]["body"]["originalSource"].as_str())
        .chain(s.discourse["projectSourceAcquisition"]["body"]["originalSource"].as_str())
        .chain(s.discourse["projectSourceAcquisitionObservations"].as_array().into_iter().flatten().filter_map(|r|r["sourceRoot"].as_str()))
}
pub(super) fn explicit_continuation(s:&Interaction)->R<bool>{Ok(pending_selection(s)?.is_some()||acquisition_continuation(s)?.is_some())}
pub(super) fn answer(s:&mut Interaction,grant:&Value,c:&AtomicBool)->R<bool>{
    if !s.meaning.is_null()||!s.objective_analysis_authorized{return Ok(false);}
    let acquisition=acquisition_continuation(s)?;
    let selection=pending_selection(s)?;
    let contextual=acquisition.is_some()||selection.is_some();
    let acquisition_root=acquisition.as_ref().map(|(_,root)|root.clone()).or_else(||selection.as_ref().and_then(|_|s.discourse["projectSourceMethodPending"]["body"]["originalSource"].as_str().map(str::to_owned))).unwrap_or_else(||s.source.clone());
    let (objective,reviewed)=selection.or_else(||acquisition.map(|(objective,_)|(objective,BTreeSet::new()))).unwrap_or_else(||(s.text.trim().to_owned(),BTreeSet::new()));
    let q=objective.as_str();let low=q.to_lowercase();
    if !relational_operation_requested(q){return Ok(false);}
    let same_acquisition_scope=s.discourse["projectSourceAcquisition"]["body"]["originalSource"].as_str()==Some(acquisition_root.as_str());
    let (originals,deferred)=originals(s,contextual&&same_acquisition_scope,grant,c)?;
    // An incomplete source inventory cannot establish a unique cross-source
    // result. Preserve the precise unresolved workload, and allow another
    // qualified domain-specific path to answer rather than retrying forever.
    if !deferred.is_empty(){s.discourse["relationalSourceGrantDeferral"]=json!({"originalObjective":q,"currentSource":s.source,"deferredSources":deferred,"completeRelationalInventory":false});return Ok(false);}
    let method=transfer(s,&originals,q,&reviewed,c)?;
    let explicit_method=s.project_competence_catalog["methods"].as_object().into_iter().flatten().any(|(name,_)|
        low.contains(name.trim_start_matches("project:")));
    if let Some((result,text,roots,binding))=method.as_ref().filter(|(result,_,_,_)|result["state"]=="fresh-original-source-method-executed"||explicit_method){
        let(result,mut text,mut roots,binding)=(result.clone(),text.clone(),roots.clone(),binding.clone());roots.insert(acquisition_root.clone());
        remember_review(s,q,&acquisition_root,&result)?;offer_missing(s,q,&acquisition_root,&result,&mut text,grant,c)?;
        s.meaning=json!({"act":"source-qualified-relational-query","composition":"fresh-original-project-source-method/1","utteranceSource":s.source,"operandSources":roots});
        s.answers=json!({"status":"source-qualified-relational-result","candidate":result,"projectCompetenceBinding":binding,"externalEffectsAuthorized":false});
        s.responses.push(json!({"text":text}));s.phase="done".into();s.blocker=Value::Null;s.pending=None;return Ok(true);
    }
    let mut candidates=Vec::new();
    for o in &originals{
        if let Some((plan,text,witnesses))=derived(q,o)?{
            if (witnesses.len() as u64).saturating_mul(1024)>grant["memoryBytes"].as_u64().unwrap_or(64<<20){continue;}
            candidates.push((o,plan,text,witnesses));
        }
    }
    if candidates.len()!=1{
        if let Some((result,mut text,mut roots,binding))=method{roots.insert(acquisition_root.clone());
            remember_review(s,q,&acquisition_root,&result)?;offer_missing(s,q,&acquisition_root,&result,&mut text,grant,c)?;
            s.meaning=json!({"act":"source-qualified-relational-query","composition":"fresh-original-project-source-method/1","utteranceSource":s.source,"operandSources":roots});
            s.answers=json!({"status":"source-qualified-relational-result","candidate":result,"projectCompetenceBinding":binding,"externalEffectsAuthorized":false});
            s.responses.push(json!({"text":text}));s.phase="done".into();s.blocker=Value::Null;s.pending=None;return Ok(true);
        }
        return Ok(false);
    }
    let(o,plan,text,witnesses)=candidates.remove(0);
    if s.discourse.is_object(){let d=s.discourse.as_object_mut().unwrap();d.remove("projectSourceMethodPending");if contextual{d.remove("projectSourceAcquisition");d.remove("projectSourceAcquisitionObservations");}}
    let mut operands=vec![o.source.root.clone()];if contextual&&!operands.contains(&acquisition_root){operands.push(acquisition_root);}
    s.meaning=json!({"act":"source-qualified-relational-query","composition":"current-original-document-and-connector-relational/1",
        "utteranceSource":s.source,"operandSources":operands});
    s.answers=json!({"status":"source-qualified-relational-result","derivedQuery":plan,"originalSource":o.scope,
        "observationWitnesses":witnesses,"sourceTruthIndependentlyEstablished":false,"externalEffectsAuthorized":false});
    s.responses.push(json!({"text":text}));s.phase="done".into();s.blocker=Value::Null;s.pending=None;
    experience(s,"integration.original-source-relational-reasoning",1,Some(true),Value::Null);Ok(true)
}
