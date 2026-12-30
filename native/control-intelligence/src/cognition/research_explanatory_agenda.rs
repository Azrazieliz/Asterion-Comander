//! Source-grounded, reusable explanatory investigation. Competing predictions,
//! observationally equivalent causal orientations, discriminating observation
//! requests and source-disjoint assessment share one exact provenance graph.
//! No external experiment, source truth or causal direction is presumed.
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};
use std::sync::atomic::{AtomicBool,Ordering};
use super::{goal_source_discovery,goal_workflow_discovery,native_skill};
#[path="research_explanatory_semantics.rs"]mod explanatory_semantics;
type R<T>=Result<T,String>;
fn sha(s:&str)->String{asterion_store::persistence::hash(s.as_bytes())}
fn st<'a>(v:&'a Value,k:&str)->R<&'a str>{v[k].as_str().filter(|s|!s.trim().is_empty()).ok_or_else(||format!("E_TYPE: explanatory research {k}"))}
fn hex(s:&str)->bool{s.len()==64&&s.bytes().all(|b|b.is_ascii_hexdigit())}
fn stop(c:&AtomicBool)->R<()> {if c.load(Ordering::Acquire){Err("E_CANCELLED: explanatory investigation".into())}else{Ok(())}}
fn esc(s:&str)->String{s.replace('~',"~0").replace('/',"~1")}
fn canon(s:&str)->String{s.chars().filter(|c|c.is_alphanumeric()).flat_map(char::to_lowercase).collect()}
fn words(s:&str)->BTreeSet<String>{let mut a=String::new();let mut lower=false;for c in s.chars(){if lower&&c.is_uppercase(){a.push(' ');}a.push(if c.is_alphanumeric(){c.to_lowercase().next().unwrap_or(c)}else{' '});lower=c.is_lowercase();}a.split_whitespace().filter(|w|w.len()>1&&!matches!(*w,"the"|"and"|"why"|"what"|"which"|"how"|"from"|"observed"|"explain"|"cause"|"causes"|"research"|"investigate"|"with"|"does"|"did"|"is"|"was")).map(str::to_owned).collect()}
fn kind(v:&Value)->Option<&'static str>{
    if v.is_number()&&v.as_f64().is_some_and(|x|x.is_finite()&&x.abs()<1e100){Some("number")}
    else if v.is_boolean(){Some("boolean")}
    else if v.as_str().is_some_and(|s|!s.is_empty()&&s.len()<=256){Some("string")}else{None}
}
fn key(v:&Value)->String{v.to_string()}
#[derive(Clone,serde::Serialize)]
struct Table{source:String,kind:String,scope:String,sha:String,upstream:BTreeSet<String>,path:String,rows:Vec<Value>,fields:BTreeMap<String,String>,digest:String,acoustic_lineage:Option<Value>}
struct InventoryBudget{work:u64,memory:u64,used:u64}
impl InventoryBudget{
 fn charge(&mut self,work:u64,bytes:u64)->bool{if work>self.work||self.used.saturating_add(bytes)>self.memory{return false;}self.work-=work;self.used+=bytes;true}
}
/// Enumerate actual original structured tables without losing a nested branch
/// merely because the data has more than a fixed number of rows/fields or
/// a first unrelated array is large. Every incomplete source path is explicit.
fn find_tables(v:&Value,path:&str,origin:&Table,out:&mut Vec<Table>,seen:&mut BTreeSet<(String,String)>,budget:&mut InventoryBudget,c:&AtomicBool)->R<Option<String>>{
    let mut stack=vec![(v,path.to_owned())];
    while let Some((v,path))=stack.pop(){
        stop(c)?;if !budget.charge(1,0){return Ok(Some(path));}
        if let Some(rows)=v.as_array(){
            if rows.len()>=4&&rows.iter().all(Value::is_object){
                let mut fields=BTreeMap::new();
                for(k,v)in rows[0].as_object().unwrap(){
                    let Some(t)=kind(v)else{continue;};
                    if !budget.charge(rows.len() as u64,0){return Ok(Some(path));}
                    if rows.iter().all(|r|r.get(k).and_then(kind)==Some(t)){fields.insert(k.clone(),t.to_owned());}
                }
                if fields.len()>=2&&seen.insert((origin.source.clone(),path.clone())){
                    let size=super::workspace::serialized_extent(v)?.saturating_mul(5).saturating_add(fields.keys().map(|k|k.len() as u64+64).sum::<u64>());
                    if !budget.charge(1,size){return Ok(Some(path));}
                    let mut t=origin.clone();t.path=path.clone();t.rows=rows.clone();t.fields=fields;
                    t.digest=sha(&json!([t.source,t.scope,t.sha,t.upstream,t.path,t.fields]).to_string());out.push(t);
                }
            }
            // All nested source arrays and objects are actual inventory, not
            // just the first 32 elements.
            for(i,x)in rows.iter().enumerate().rev(){if x.is_array()||x.is_object(){stack.push((x,format!("{path}/{i}")));}}
        }else if let Some(m)=v.as_object(){for(k,v)in m.iter().rev(){if v.is_array()||v.is_object(){stack.push((v,format!("{path}/{}",esc(k))));}}}
        let pending=(stack.len()as u64).saturating_mul(64);if budget.used.saturating_add(pending)>budget.memory{return Ok(Some(path));}
    }
    Ok(None)
}
fn tables(q:&Value,c:&AtomicBool)->R<(Vec<Table>,Vec<Value>)>{
    let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(128<<20);
    let work=q["grant"]["primitiveWork"].as_u64().unwrap_or(8_000_000)/8;
    let mut budget=InventoryBudget{memory:memory/3,work,used:0};
    let mut out=Vec::new();let mut ids=BTreeSet::new();let mut seen=BTreeSet::new();let mut deferred=Vec::new();
    for r in q["sourceObservations"].as_array().into_iter().flatten(){
        stop(c)?;let id=st(r,"sourceId")?;let k=st(r,"sourceKind")?;let scope=st(r,"sourceScopeDigest")?;
        let raw=st(r,"sourceJson")?;let digest=st(r,"sourceSha256")?;
        if !ids.insert(id)||!hex(scope)||!hex(digest)||sha(raw)!=digest||
            !matches!(k,"reviewed-original-document"|"reviewed-original-visual-observation"|"reviewed-original-acoustic-observation"|"reviewed-repository-observation"|"reviewed-connector-observation"|"reviewed-partner-outcome-observation"|"reviewed-laboratory-observation"|"reviewed-actual-source-experience")||
            r["originalSourceSelected"]!=true||r["externalEffectsAuthorized"]!=false{return Err("E_SCOPE: exact separately selected original observation bodies required".into());}
        let raw_extent=(raw.len() as u64).saturating_mul(4);
        if raw_extent>budget.memory.saturating_sub(budget.used)||!budget.charge((raw.len()as u64/32).max(1),0){deferred.push(json!({"sourceId":id,"originalSourceSha256":digest,"originalPointer":"","deferredByCurrentPhysicalInventoryGrant":true}));continue;}
        let doc:Value=serde_json::from_str(raw).map_err(|_|"E_TYPE: structured original research observation")?;
        if k==super::source_acoustic_workflow_fields::KIND&&super::source_acoustic_workflow_fields::checked(r,&doc).is_none(){return Err("E_SCOPE: exact selected measured acoustic research fields and original lineage required".into());}
        if doc["openapi"].is_string()&&doc["paths"].is_object(){continue;} // possible source mechanism, not observation
        if matches!(k,"reviewed-original-visual-observation"|"reviewed-repository-observation")&&r.get("selectedPointers").is_none()&&doc["schema"].as_str().is_some_and(|schema|schema.starts_with("asterion.control.")){continue;}
        let upstream=r["originalIndependentWitnessSha256s"].as_array().into_iter().flatten().map(|p|p.as_str().filter(|p|hex(p)).map(str::to_owned).ok_or("E_SCOPE: original research upstream witness")).collect::<Result<BTreeSet<_>,_>>()?;
        if k=="reviewed-actual-source-experience"&&(r["actualPairedWorkerExecutionEvidenceRevalidated"]!=true||r["independentOutcomeEvidenceEstablished"]!=true||upstream.is_empty()){return Err("E_SCOPE: exact actual source execution experience required".into());}
        let acoustic_lineage=(k==super::source_acoustic_workflow_fields::KIND).then(||json!({"actualOriginalReviewedSourceSha256":r["actualOriginalReviewedSourceSha256"],"actualExactOriginalMeasurementFieldLineage":doc["actualExactOriginalMeasurementFieldLineage"]}));
        let t=Table{source:id.into(),kind:k.into(),scope:scope.into(),sha:digest.into(),upstream,path:String::new(),rows:vec![],fields:BTreeMap::new(),digest:String::new(),acoustic_lineage};
        // The raw JSON is transient, so reserve its physical extent only
        // while walking this source and release that reservation afterward.
        budget.used=budget.used.saturating_add(raw_extent);
        if let Some(paths)=r.get("selectedPointers"){
            for path in paths.as_array().ok_or("E_SCOPE: exact selected source field pointers")?{
                let p=path.as_str().ok_or("E_TYPE: selected original source path")?;
                if let Some(at)=find_tables(doc.pointer(p).ok_or("E_EVIDENCE: selected collection missing")?,p,&t,&mut out,&mut seen,&mut budget,c)?{deferred.push(json!({"sourceId":id,"originalSourceSha256":digest,"originalPointer":at,"deferredByCurrentPhysicalInventoryGrant":true}));}
            }
        }else if let Some(at)=find_tables(&doc,"",&t,&mut out,&mut seen,&mut budget,c)?{deferred.push(json!({"sourceId":id,"originalSourceSha256":digest,"originalPointer":at,"deferredByCurrentPhysicalInventoryGrant":true}));}
        budget.used=budget.used.saturating_sub(raw_extent);
    }
    Ok((out,deferred))
}
#[derive(Clone,serde::Serialize)]
struct Reading{values:BTreeMap<String,Value>,witness:BTreeMap<String,Vec<Value>>,episode:Option<String>,digest:String}
#[derive(Clone,serde::Serialize)]
struct View{descriptor:Value,rows:Vec<Reading>,fields:BTreeMap<String,String>,sources:BTreeSet<String>,join_key:Option<String>}
fn projected_acoustic_lineage(t:&Table,ptr:&str)->Option<Value>{
 let p=t.acoustic_lineage.as_ref()?;let map=p["actualExactOriginalMeasurementFieldLineage"].as_object()?;
 let (owner,original)=map.iter().filter(|(k,_)|ptr==k.as_str()||ptr.strip_prefix(k.as_str()).is_some_and(|tail|tail.starts_with('/'))).max_by_key(|(k,_)|k.len())?;
 let suffix=ptr.strip_prefix(owner.as_str())?;let base=original["actualOriginalSourcePointer"].as_str()?;
 Some(json!({"actualOriginalReviewedSourceSha256":p["actualOriginalReviewedSourceSha256"],"actualOriginalMeasurementPointer":format!("{base}{suffix}"),"actualOriginalMeasurementFactReference":original["actualOriginalMeasurementFactReference"],"actualExactProjectedMeasurementRootPointer":owner,"actualSourceProjectionNotOriginalFullBytes":true}))
}
fn table_ref(t:&Table)->Value{let mut result=json!({"sourceId":t.source,"sourceKind":t.kind,"scopeDigest":t.scope,"sourceSha256":t.sha,"originalIndependentWitnessSha256s":t.upstream,"collectionPointer":t.path,"rowCount":t.rows.len(),"tableDigest":t.digest});if let Some(lineage)=projected_acoustic_lineage(t,&t.path){result["actualAcousticMeasurementOriginalLineage"]=lineage;}result}
fn witness(t:&Table,row:usize,field:&str,v:&Value)->Value{let ptr=format!("{}/{row}/{}",t.path,esc(field));let mut result=json!({"sourceId":t.source,"sourceKind":t.kind,"sourceScopeDigest":t.scope,
    "sourceSha256":t.sha,"originalIndependentWitnessSha256s":t.upstream,"originalPointer":ptr,"observedValueSha256":sha(&v.to_string())});if let Some(lineage)=projected_acoustic_lineage(t,&ptr){result["actualAcousticMeasurementOriginalLineage"]=lineage;}result}
fn finish_reading(values:BTreeMap<String,Value>,witness:BTreeMap<String,Vec<Value>>,episode:Option<String>)->Reading{
    let digest=sha(&json!([values,witness,episode]).to_string());Reading{values,witness,episode,digest}
}
fn standalone(t:&Table)->View{
    let rows=t.rows.iter().enumerate().map(|(i,r)|{
        let values=t.fields.keys().map(|k|(k.clone(),r[k].clone())).collect();
        let proofs=t.fields.keys().map(|k|(k.clone(),vec![witness(t,i,k,&r[k])])).collect();
        finish_reading(values,proofs,None)
    }).collect::<Vec<_>>();
    make_view(vec![table_ref(t)],rows,t.fields.clone(),BTreeSet::from([t.scope.clone()]),None)
}
fn make_view(tables:Vec<Value>,rows:Vec<Reading>,fields:BTreeMap<String,String>,sources:BTreeSet<String>,join_key:Option<String>)->View{
    let mut descriptor=json!({"sourceTables":tables,"fields":fields,"observedEpisodes":rows.len(),"joinKey":join_key,
        "rowDigests":rows.iter().map(|r|&r.digest).collect::<Vec<_>>(),
        "sameEpisodeIdentityRequiresOwnerReview":join_key.is_some(),"causalIdentityIndependentlyEstablished":false});
    descriptor["viewDigest"]=json!(sha(&descriptor.to_string()));
    View{descriptor,rows,fields,sources,join_key}
}
fn unique_key(t:&Table,k:&str)->Option<BTreeMap<String,usize>>{
    let mut ids=BTreeMap::new();
    for(i,row)in t.rows.iter().enumerate(){if ids.insert(key(row.get(k)?),i).is_some(){return None;}}
    Some(ids)
}
/// Source joins are proposals over an exact shared field identity and a
/// one-to-one common observed key. A conflicting overlapping field remains
/// separate source-qualified evidence rather than silently overwritten.
fn joined(group:&[&Table],k:&str,c:&AtomicBool)->R<Option<View>>{
    if group.len()<2{return Ok(None);}
    let mut maps=Vec::new();let mut sources=BTreeSet::new();
    for t in group{
        if !sources.insert(t.scope.clone()){return Ok(None);}
        let Some(m)=unique_key(t,k)else{return Ok(None)};maps.push(m);
    }
    let ids:Vec<_>=maps[0].keys().filter(|id|maps.iter().all(|m|m.contains_key(*id))).cloned().collect();
    if ids.len()<4{return Ok(None);}
    let mut occurrences=BTreeMap::<String,Vec<usize>>::new();
    for(i,t)in group.iter().enumerate(){for f in t.fields.keys(){if f!=k{occurrences.entry(f.clone()).or_default().push(i);}}}
    let mut descriptors=Vec::new();let mut fields=BTreeMap::new();
    for(name,where_)in occurrences{
        // Equal spelling across sources does not prove equal semantics.
        for i in &where_{
            let role=if where_.len()==1{name.clone()}else{format!("source{}.{}",i+1,name)};
            fields.insert(role.clone(),group[*i].fields[&name].clone());
            descriptors.push((role,*i,name.clone()));
        }
    }
    let mut rows=Vec::new();
    for id in ids{
        stop(c)?;let mut values=BTreeMap::new();let mut evidence=BTreeMap::new();
        for(role,i,field)in &descriptors{
            let row=maps[*i][&id];let v=&group[*i].rows[row][field];
            values.insert(role.clone(),v.clone());evidence.insert(role.clone(),vec![witness(group[*i],row,field,v)]);
        }
        rows.push(finish_reading(values,evidence,Some(sha(&json!([k,id]).to_string()))));
    }
    if fields.len()<2{return Ok(None);}
    Ok(Some(make_view(group.iter().map(|t|table_ref(t)).collect(),rows,fields,sources,Some(k.into()))))
}
fn views(tables:&[Table],grant:&Value,c:&AtomicBool)->R<(Vec<View>,Value)>{
    let mut budget=InventoryBudget{work:grant["primitiveWork"].as_u64().unwrap_or(8_000_000)/8,memory:grant["memoryBytes"].as_u64().unwrap_or(128<<20)/3,used:0};
    let mut out=Vec::new();let mut seen=BTreeSet::new();let mut deferred=false;
    for t in tables{
        stop(c)?;let extent=(t.rows.len()as u64).saturating_mul(t.fields.len() as u64).saturating_mul(768);
        if !budget.charge((t.rows.len()as u64).saturating_mul(t.fields.len() as u64).max(1),extent){deferred=true;continue;}
        let view=standalone(t);seen.insert(view.descriptor["viewDigest"].to_string());out.push(view);
    }
    // A real source field can join any number of independent source
    // scopes when actual one-to-one common episode identifiers are present.
    // Index unique keys once and explore viable subsets, not the first four
    // source tables followed by arbitrary partial selection.
    let mut indexes=BTreeMap::<(String,String),Vec<(usize,BTreeSet<String>)>>::new();
    'inventory:for(i,t)in tables.iter().enumerate(){for(k,typ)in &t.fields{
        stop(c)?;if !budget.charge(t.rows.len()as u64,0){deferred=true;break 'inventory;}
        let Some(ids)=unique_key(t,k)else{continue;};let keys=ids.into_keys().collect::<BTreeSet<_>>();
        let size=keys.iter().map(|k|k.len() as u64+64).sum::<u64>();
        if !budget.charge(1,size){deferred=true;break 'inventory;}
        indexes.entry((k.clone(),typ.clone())).or_default().push((i,keys));
    }}
    'groups:for ((k,_),entries) in indexes{
        let mut frontier=Vec::new();
        for (i,(table,keys))in entries.iter().enumerate(){frontier.push((i+1,vec![*table],keys.clone()));}
        let mut frontier_bytes=frontier.iter().map(|(_,_,ids)|ids.iter().map(|k|k.len() as u64+64).sum::<u64>()).sum::<u64>();
        if frontier_bytes.saturating_add(budget.used)>budget.memory{deferred=true;break;}
        while let Some((next,group,common))=frontier.pop(){
            stop(c)?;frontier_bytes=frontier_bytes.saturating_sub(common.iter().map(|k|k.len() as u64+64).sum::<u64>());
            if !budget.charge(1,0){deferred=true;break 'groups;}
            if group.len()>1{
                let n=group.iter().map(|i|tables[*i].fields.len()as u64).sum::<u64>();
                let extent=(common.len()as u64).saturating_mul(n).saturating_mul(768);
                if budget.charge(common.len()as u64*n.max(1),extent){
                    let selected=group.iter().map(|i|&tables[*i]).collect::<Vec<_>>();
                    if let Some(view)=joined(&selected,&k,c)?{if seen.insert(view.descriptor["viewDigest"].to_string()){out.push(view);}}
                }else{deferred=true;}
            }
            for at in (next..entries.len()).rev(){
                let (i,ids)=&entries[at];if group.iter().any(|j|tables[*j].source==tables[*i].source||tables[*j].scope==tables[*i].scope){continue;}
                if !budget.charge(common.len() as u64,0){deferred=true;break 'groups;}
                let shared=common.intersection(ids).cloned().collect::<BTreeSet<_>>();if shared.len()<4{continue;}
                let sz=shared.iter().map(|k|k.len()as u64+64).sum::<u64>();if budget.used.saturating_add(frontier_bytes).saturating_add(sz)>budget.memory{deferred=true;continue;}
                let mut g=group.clone();g.push(*i);frontier_bytes=frontier_bytes.saturating_add(sz);frontier.push((at+1,g,shared));
            }
        }
    }
    let count=out.len();Ok((out,json!({"actualOriginalTableCount":tables.len(),"actualSourceViewCount":count,"actualSourceViewInventoryDeferredByPhysicalGrant":deferred,"completeOriginalSourceJoinInventoryEstablished":!deferred,"causalIdentityIndependentlyEstablished":false})))
}
fn distinct(rows:&[Reading],field:&str)->usize{rows.iter().filter_map(|r|r.values.get(field)).map(key).collect::<BTreeSet<_>>().len()}
fn target_choices(objective:&str,v:&View)->Vec<Value>{
    let goal=words(objective);let mut out=Vec::new();
    for(field,typ)in &v.fields{
        let tokens=words(field);let score=goal.intersection(&tokens).count();
        if score==0||distinct(&v.rows,field)<2{continue;}
        out.push((score,json!({"fieldRole":field,"valueType":typ,"literalObjectiveTerms":goal.intersection(&tokens).collect::<Vec<_>>(),
            "observedDistinctValues":distinct(&v.rows,field),"semanticEquivalenceEstablished":false})));
    }
    out.sort_by(|a,b|b.0.cmp(&a.0));out.into_iter().map(|(_,x)|x).collect()
}
fn view_choices(objective:&str,views:&[View])->Vec<Value>{
    views.iter().map(|v|{
        let mut x=v.descriptor.clone();
        x["targetChoices"]=json!(target_choices(objective,v));
        x["actualOriginalFieldRoleEvidence"]=json!(v.fields.iter().map(|(field,kind)|json!({"fieldRole":field,"valueType":kind,"observedDistinctValues":distinct(&v.rows,field),"actualSourceFieldWitnessCount":v.rows.iter().filter_map(|row|row.witness.get(field)).map(Vec::len).sum::<usize>()})).collect::<Vec<_>>());
        let mut temporal=Vec::new();
        for role in v.fields.keys(){
            let role_words=words(role);
            for f in v.fields.keys(){
                if f==role{continue;}
                let time_words=words(f);
                let is_time=time_words.iter().any(|w|matches!(w.as_str(),"time"|"timestamp"|"date"|"observedat"|"recordedat"))||
                    canon(f).ends_with("observedat")||canon(f).ends_with("timestamp");
                if is_time&&role_words.intersection(&time_words).next().is_some(){
                    temporal.push(json!({"variableRole":role,"candidateMeasurementTimeField":f,"semanticTemporalIdentityEstablished":false}));
                }
            }
        }
        x["temporalFieldCandidates"]=json!(temporal);
        x
    }).collect()
}
#[derive(Clone)]
struct Model{roles:Vec<String>,id:String,loss:f64,criterion:f64}
#[derive(Clone)]
enum Prediction{Numeric(f64),Categorical(BTreeMap<String,f64>)}
fn ranges(rows:&[Reading],roles:&[String])->BTreeMap<String,f64>{
    roles.iter().filter_map(|r|{let numbers:Vec<_>=rows.iter().filter_map(|x|x.values[r].as_f64()).collect();
        if numbers.len()!=rows.len(){return None;}
        let lo=numbers.iter().copied().fold(f64::INFINITY,f64::min);let hi=numbers.iter().copied().fold(f64::NEG_INFINITY,f64::max);
        Some((r.clone(),(hi-lo).max(1e-12)))
    }).collect()
}
fn distance(a:&Reading,b:&Reading,roles:&[String],ranges:&BTreeMap<String,f64>)->f64{
    if roles.is_empty(){return 0.;}
    roles.iter().map(|r|if let Some(width)=ranges.get(r){match(a.values[r].as_f64(),b.values[r].as_f64()){(Some(x),Some(y))=>(x-y).abs()/width,_=>1.}}
        else if a.values[r]==b.values[r]{0.}else{1.}).sum::<f64>()/roles.len() as f64
}
fn predict(rows:&[Reading],input:&Reading,roles:&[String],target:&str,numeric:bool,excluded:Option<usize>,ranges:&BTreeMap<String,f64>)->Option<Prediction>{
    let mut candidates:Vec<_>=rows.iter().enumerate().filter(|(i,_)|Some(*i)!=excluded)
        .map(|(_,r)|(distance(r,input,roles,ranges),r)).collect();
    if candidates.is_empty(){return None;}
    // Keep ties at the observed neighborhood boundary rather than choosing an
    // arbitrary sample or hiding contradictory source observations. Select
    // only the necessary order statistic; no full sorting each observation.
    let neighbors=((candidates.len() as f64).sqrt().ceil() as usize).clamp(2,5).min(candidates.len()).max(1);
    let cutoff=if roles.is_empty(){f64::INFINITY}else{
        candidates.select_nth_unstable_by(neighbors-1,|a,b|a.0.total_cmp(&b.0)).1.0
    };
    let picked:Vec<_>=candidates.iter().filter(|(d,_)|*d<=cutoff+1e-12).map(|(_,r)|*r).collect();
    if numeric{
        let vals=picked.iter().map(|r|r.values[target].as_f64()).collect::<Option<Vec<_>>>()?;
        let mean=vals.iter().sum::<f64>()/vals.len() as f64;mean.is_finite().then_some(Prediction::Numeric(mean))
    }else{
        let categories=rows.iter().map(|r|key(&r.values[target])).collect::<BTreeSet<_>>();
        let mut counts:BTreeMap<String,f64>=categories.into_iter().map(|k|(k,1.0)).collect();
        for r in &picked{*counts.entry(key(&r.values[target])).or_default()+=1.0;}
        let total=counts.values().sum::<f64>();for x in counts.values_mut(){*x/=total;}
        Some(Prediction::Categorical(counts))
    }
}
fn loss(pred:&Prediction,actual:&Value,scale:f64)->Option<f64>{
    match pred{Prediction::Numeric(x)=>{let error=(actual.as_f64()? - *x).abs()/scale;error.is_finite().then_some(error)},
        Prediction::Categorical(p)=>Some(-p.get(&key(actual)).copied().unwrap_or(1e-9).max(1e-9).ln())}
}
fn prediction_value(p:&Prediction)->Value{match p{Prediction::Numeric(x)=>json!(x),Prediction::Categorical(x)=>json!(x)}}
fn fit_actual_model(rows:&[Reading],target:&str,predictors:Vec<String>,numeric:bool,scale:f64,c:&AtomicBool)->R<Model>{
    stop(c)?;let rs=ranges(rows,&predictors);let mut sum=0.;
    for(i,r)in rows.iter().enumerate(){stop(c)?;let p=predict(rows,r,&predictors,target,numeric,Some(i),&rs).ok_or("E_EVIDENCE: explanatory prediction unavailable")?;sum+=loss(&p,&r.values[target],scale).ok_or("E_TYPE: observed response value")?;}
    let mean=sum/rows.len() as f64;let criterion=mean+0.01*predictors.len() as f64;
    let id=sha(&json!([target,predictors,"observed-neighborhood-conditional-v1"]).to_string());
    Ok(Model{roles:predictors,id,loss:mean,criterion})
}
/// Construct explanatory hypotheses over any actual admitted role set. Fit
/// evidence only guides the search: no independently held outcomes select
/// features. All single-role candidates compete before extending structures,
/// and further combinations expand from measured fit rather than a fixed
/// three-feature vocabulary or hand selected first eight source fields.
fn model_fit(rows:&[Reading],target:&str,roles:&[String],numeric:bool,scale:f64,grant:&Value,c:&AtomicBool)->R<(Vec<Model>,Value)>{
    let available=grant["primitiveWork"].as_u64().unwrap_or(8_000_000)/2;
    let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20)/5;
    let row_count=rows.len() as u64;let base_cost=row_count.saturating_mul(row_count).saturating_mul(1+row_count.max(1).ilog2() as u64).max(1);
    let mut remaining=available;let mut retained=0u64;let mut models=Vec::new();let mut seen=BTreeSet::<Vec<String>>::new();let mut deferred=false;
    let mut add=|mut predictors:Vec<String>,models:&mut Vec<Model>,seen:&mut BTreeSet<Vec<String>>,remaining:&mut u64,retained:&mut u64|->R<bool>{
        predictors.sort();predictors.dedup();if seen.contains(&predictors){return Ok(true);}
        let cost=base_cost.saturating_mul(predictors.len() as u64+1);
        let size=predictors.iter().map(|s|s.len() as u64+64).sum::<u64>().saturating_add(384);
        if cost>*remaining||retained.saturating_add(size)>memory{return Ok(false);}
        let model=fit_actual_model(rows,target,predictors.clone(),numeric,scale,c)?;
        *remaining-=cost;*retained=retained.saturating_add(size);seen.insert(predictors);models.push(model);Ok(true)
    };
    if !add(Vec::new(),&mut models,&mut seen,&mut remaining,&mut retained)?{return Err("E_RESOURCE: original explanatory baseline fit grant".into());}
    for r in roles{if !add(vec![r.clone()],&mut models,&mut seen,&mut remaining,&mut retained)?{deferred=true;break;}}
    let mut depth=1usize;
    while !deferred&&depth<roles.len(){
        let mut parents=models.iter().filter(|m|m.roles.len()==depth).map(|m|(m.criterion,m.roles.clone())).collect::<Vec<_>>();
        if parents.is_empty(){break;}
        parents.sort_by(|a,b|a.0.total_cmp(&b.0).then_with(||a.1.cmp(&b.1)));
        for (_,base)in parents{
            for r in roles.iter().filter(|r|!base.contains(r)){
                let mut next=base.clone();next.push(r.clone());
                if !add(next,&mut models,&mut seen,&mut remaining,&mut retained)?{deferred=true;break;}
            }
            if deferred{break;}
        }
        depth+=1;
    }
    models.sort_by(|a,b|a.criterion.total_cmp(&b.criterion).then_with(||a.id.cmp(&b.id)));
    let modeled=models.iter().flat_map(|m|m.roles.iter().cloned()).collect::<BTreeSet<_>>();
    let receipt=json!({"actualOriginalEligiblePredictorRoleCount":roles.len(),"actualModeledOriginalRoles":modeled,"actualFitHypothesisCount":models.len(),"largestActualJointExplanatoryRoleCount":models.iter().map(|m|m.roles.len()).max().unwrap_or(0),"actualEstimatedFitPrimitiveWorkUsed":available.saturating_sub(remaining),"actualFitSearchDeferredByPhysicalGrant":deferred,"completeRoleCombinationSearchEstablished":!deferred,"independentAssessmentNotUsedToChooseRoles":true});
    Ok((models,receipt))
}
fn independent_view(fit:&View,assessment:&View,bindings:&Value,target:&str,roles:&[String])->R<Vec<Reading>>{
    if !fit.sources.is_disjoint(&assessment.sources){return Err("E_SCOPE: assessment sources overlap construction sources".into());}
    let old_bodies:BTreeSet<_>=fit.descriptor["sourceTables"].as_array().into_iter().flatten().flat_map(|t|std::iter::once(t["sourceSha256"].as_str()).flatten().chain(t["originalIndependentWitnessSha256s"].as_array().into_iter().flatten().filter_map(Value::as_str))).collect();
    if assessment.descriptor["sourceTables"].as_array().into_iter().flatten().flat_map(|t|std::iter::once(t["sourceSha256"].as_str()).flatten().chain(t["originalIndependentWitnessSha256s"].as_array().into_iter().flatten().filter_map(Value::as_str))).any(|x|old_bodies.contains(x)){
        return Err("E_SCOPE: a differently named assessment source contains the same original body".into());
    }
    let map=bindings.as_object().ok_or("E_SCOPE: explicit assessment role mappings required")?;
    let needed:BTreeSet<_>=roles.iter().map(String::as_str).chain(std::iter::once(target)).collect();
    if !needed.iter().all(|role|map.contains_key(*role))||map.keys().any(|role|!fit.fields.contains_key(role)){return Err("E_SCOPE: each selected original research role must bind a fresh field".into());}
    let mut selected=BTreeSet::new();
    for (role,mapping)in map{
        let actual=mapping.as_str().ok_or("E_TYPE: selected assessment role")?;
        if !selected.insert(actual)||fit.fields.get(role)!=assessment.fields.get(actual){return Err("E_SCOPE: assessment field shape or mapping is ambiguous".into());}
    }
    let known_episodes:BTreeSet<_>=fit.rows.iter().filter_map(|r|r.episode.as_deref()).collect();
    if fit.join_key==assessment.join_key&&assessment.rows.iter().filter_map(|r|r.episode.as_deref()).any(|x|known_episodes.contains(x)){
        return Err("E_EVIDENCE: independent assessment reuses an observed construction episode".into());
    }
    // Original lineage and episode provenance, not agreement with a held response, establish independence.
    let mut fresh=Vec::new();
    for row in &assessment.rows{
        let mut values=BTreeMap::new();let mut proof=BTreeMap::new();
        for role in &needed{
            let actual=map[*role].as_str().unwrap();
            values.insert((*role).to_owned(),row.values[actual].clone());proof.insert((*role).to_owned(),row.witness[actual].clone());
        }
        fresh.push(finish_reading(values,proof,row.episode.clone()));
    }
    if fresh.is_empty(){return Err("E_EVIDENCE: no source-disjoint assessment observations".into());}
    Ok(fresh)
}
struct AssessmentCohorts{rows:Vec<Reading>,cohort_by_row:BTreeMap<String,String>,receipts:Vec<Value>,mapped_roles:Vec<String>}
fn assessment_cohorts(fit:&View,views:&[View],selected:&Value,target:&str)->R<AssessmentCohorts>{
 let legacy=selected["assessmentViewDigest"].as_str().map(|id|json!({"assessmentViewDigest":id,"assessmentRoleBindings":selected["assessmentRoleBindings"]}));
 let mut choices=selected["independentAssessmentViews"].as_array().cloned().unwrap_or_default();
 if let Some(old)=legacy{if !choices.is_empty(){return Err("E_SCOPE: competing legacy and multi-cohort assessment selection".into());}choices.push(old);}
 let mut out=AssessmentCohorts{rows:Vec::new(),cohort_by_row:BTreeMap::new(),receipts:Vec::new(),mapped_roles:Vec::new()};if choices.is_empty(){return Ok(out);}
 let line=|v:&View|v.descriptor["sourceTables"].as_array().into_iter().flatten().flat_map(|t|std::iter::once(t["sourceId"].as_str().map(|v|format!("source:{v}"))).flatten().chain(t["sourceSha256"].as_str().map(|v|format!("content:{v}"))).chain(t["originalIndependentWitnessSha256s"].as_array().into_iter().flatten().filter_map(Value::as_str).map(|p|format!("content:{p}")))).collect::<BTreeSet<_>>();
 let mut consumed=line(fit);let mut episodes=BTreeMap::<Option<String>,BTreeSet<String>>::new();episodes.insert(fit.join_key.clone(),fit.rows.iter().filter_map(|r|r.episode.clone()).collect());let mut used=BTreeSet::new();let mut role_contract:Option<BTreeSet<String>>=None;
 for selection in choices{let id=st(&selection,"assessmentViewDigest")?;if !used.insert(id.to_owned()){return Err("E_SCOPE: repeated independent assessment view".into());}
  let actual=views.iter().find(|v|v.descriptor["viewDigest"]==id).ok_or("E_SCOPE: unreviewed independent assessment view")?;let lineage=line(actual);if lineage.is_empty()||!lineage.is_disjoint(&consumed){return Err("E_SCOPE: independent assessment cohort overlaps another original source lineage".into());}
  let mapping=selection["assessmentRoleBindings"].as_object().ok_or("E_SCOPE: independent assessment cohort role bindings")?;
  let roles=mapping.keys().cloned().collect::<BTreeSet<_>>();if role_contract.as_ref().is_some_and(|p|p!=&roles){return Err("E_SCOPE: all independent cohorts must assess the same frozen logical roles".into());}role_contract=Some(roles);
  let mapped=mapping.keys().filter(|k|k.as_str()!=target).cloned().collect::<Vec<_>>();
  let previous=episodes.entry(actual.join_key.clone()).or_default();let cohort_episodes=actual.rows.iter().filter_map(|r|r.episode.clone()).collect::<BTreeSet<_>>();if !previous.is_disjoint(&cohort_episodes){return Err("E_EVIDENCE: repeated observed episode in independent original assessment cohorts".into());}previous.extend(cohort_episodes);
  let rows=independent_view(fit,actual,&selection["assessmentRoleBindings"],target,&mapped)?;for row in rows{if out.cohort_by_row.insert(row.digest.clone(),id.into()).is_some(){return Err("E_EVIDENCE: duplicated exact original assessment row".into());}out.rows.push(row);}
  consumed.extend(lineage);out.mapped_roles=mapped;out.receipts.push(json!({"assessmentViewDigest":id,"actualOriginalAssessmentView":actual.descriptor,"actualFrozenAssessmentRoleBindings":selection["assessmentRoleBindings"],"actualIndependentRowCount":out.cohort_by_row.values().filter(|v|*v==id).count(),"actualSourceLineagesPairwiseSeparated":true,"assessmentOutcomesNotUsedToChooseCohort":true}));
 }Ok(out)
}
fn acyclic(nodes:&BTreeSet<String>,edges:&[(String,String)])->bool{
    let mut pending=nodes.clone();let mut done=BTreeSet::new();
    loop{let ready:Vec<_>=pending.iter().filter(|n|!edges.iter().any(|(a,b)|b==*n&&!done.contains(a))).cloned().collect();
        if ready.is_empty(){break;}for n in ready{pending.remove(&n);done.insert(n);}}
    pending.is_empty()
}
/// Enumerate possible acyclic directions over the observed predictive
/// skeleton. Prediction fit does not distinguish an arrow direction; hidden
/// causes and measurement effects remain unmodeled rivals.
fn pair_gain(rows:&[Reading],response:&str,predictor:&str,fields:&BTreeMap<String,String>,c:&AtomicBool)->R<f64>{
    let numeric=fields[response]=="number";
    let scale=if numeric{ranges(rows,&[response.into()]).get(response).copied().unwrap_or(1.)}else{1.};
    let mut loss_by_model=Vec::new();
    for roles in [vec![],vec![predictor.to_owned()]]{
        let rs=ranges(rows,&roles);let mut total=0.;
        for(i,r)in rows.iter().enumerate(){stop(c)?;let p=predict(rows,r,&roles,response,numeric,Some(i),&rs).ok_or("E_EVIDENCE: pairwise association prediction")?;
            total+=loss(&p,&r.values[response],scale).ok_or("E_TYPE: original pair response")?;}
        loss_by_model.push(total/rows.len() as f64);
    }
    Ok((loss_by_model[0]-loss_by_model[1]).max(0.))
}
fn measurement_order(rows:&[Reading],a:&str,b:&str,times:&BTreeMap<String,String>)->Option<Value>{
    let ta=times.get(a)?;let tb=times.get(b)?;
    let mut earlier=0usize;let mut later=0usize;let mut same=0usize;let mut witnesses=Vec::new();
    for row in rows{
        let x=&row.values[ta];let y=&row.values[tb];
        let ordering=if let (Some(x),Some(y))=(x.as_f64(),y.as_f64()){x.partial_cmp(&y)?}
        else if let (Some(x),Some(y))=(x.as_str(),y.as_str()){
            // Compare only a consistent explicit ISO-like clock representation;
            // arbitrary string order is not temporal order.
            let common=|s:&str|(s.len()==10||s.ends_with('Z'))&&s.len()>=10&&s.as_bytes().get(4)==Some(&b'-')&&s.as_bytes().get(7)==Some(&b'-');
            if !common(x)||!common(y)||x.len()!=y.len(){return None;}x.cmp(y)
        }else{return None;};
        match ordering{std::cmp::Ordering::Less=>earlier+=1,std::cmp::Ordering::Greater=>later+=1,std::cmp::Ordering::Equal=>same+=1}
        witnesses.push(json!({"rowDigest":row.digest,"firstTimeWitnesses":row.witness[ta],"secondTimeWitnesses":row.witness[tb]}));
    }
    let digest=sha(&json!(witnesses).to_string());
    Some(json!({"firstRole":a,"secondRole":b,"ownerBoundMeasurementTimeFields":[ta,tb],
        "firstMeasuredEarlier":earlier,"firstMeasuredLater":later,"sameRecordedTime":same,
        "sourceWitnessCount":witnesses.len(),"allSourceWitnessesDigest":digest,"sourceWitnessPreview":witnesses.into_iter().take(8).collect::<Vec<_>>(),
        "eventCausalityFromMeasurementOrderEstablished":false}))
}
fn orientations(models:&[Model],target:&str,baseline:f64,rows:&[Reading],fields:&BTreeMap<String,String>,times:&BTreeMap<String,String>,grant:&Value,c:&AtomicBool)->R<(Vec<Value>,Value)>{
    let mut out=Vec::new();let mut seen=BTreeSet::new();let mut pair_cache=BTreeMap::new();let mut chronology_cache=BTreeMap::new();
    let mut work=grant["primitiveWork"].as_u64().unwrap_or(8_000_000)/8;
    let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20)/5;
    let mut bytes=0u64;let mut deferred=false;let mut examined=0usize;
    let pair_cost=(rows.len() as u64).saturating_mul(rows.len() as u64).saturating_mul(2).max(1);
    'models:for m in models.iter().filter(|m|!m.roles.is_empty()&&m.loss+0.02<baseline){
        stop(c)?;examined+=1;
        let nodes:BTreeSet<_>=m.roles.iter().cloned().chain(std::iter::once(target.to_owned())).collect();
        let mut skeleton:Vec<_>=m.roles.iter().map(|r|(r.clone(),target.to_owned())).collect();let mut associations=Vec::new();
        // Full possible explanatory skeleton acquired from fit-only pair
        // comparisons. A large model does not become an artificial star
        // simply because the role count exceeded a previous bitmask ceiling.
        for i in 0..m.roles.len(){for j in i+1..m.roles.len(){
            let a=&m.roles[i];let b=&m.roles[j];let k=(a.clone(),b.clone());
            let gain=if let Some(g)=pair_cache.get(&k){*g}else{
                if pair_cost>work{deferred=true;break 'models;}work-=pair_cost;
                let g=pair_gain(rows,a,b,fields,c)?.max(pair_gain(rows,b,a,fields,c)?);pair_cache.insert(k,g);g
            };
            if gain>0.02{skeleton.push((a.clone(),b.clone()));associations.push(json!({"roles":[a,b],"internalPairPredictionGain":gain,"causeEstablished":false}));}
        }}
        // Enumerate acyclic directed versions by incremental graph search,
        // not an exponentially sized machine-word bitmask. Cyclic partial
        // states can never become acyclic later, so prune them immediately.
        let mut frontier=vec![(0usize,Vec::<(String,String)>::new())];
        let mut frontier_bytes=0u64;
        while let Some((at,edges))=frontier.pop(){
            stop(c)?;frontier_bytes=frontier_bytes.saturating_sub((edges.len() as u64).saturating_mul(160));
            let cost=(nodes.len() as u64).saturating_add(edges.len() as u64).saturating_add(1);
            if cost>work{deferred=true;break 'models;}work-=cost;
            if at<skeleton.len(){
                let(a,b)=&skeleton[at];
                for (from,to) in [(a,b),(b,a)]{
                    let mut next=edges.clone();next.push((from.clone(),to.clone()));if !acyclic(&nodes,&next){continue;}
                    frontier_bytes=frontier_bytes.saturating_add((next.len() as u64).saturating_mul(160));
                    if frontier_bytes>memory/3{deferred=true;break 'models;}frontier.push((at+1,next));
                }
                continue;
            }
            let id=sha(&json!(edges).to_string());if !seen.insert(id.clone()){continue;}
            let mut chronology=Vec::new();
            for(a,b)in &edges{
                let pair=(a.clone(),b.clone());
                if !chronology_cache.contains_key(&pair){let cost=rows.len() as u64;if cost>work{deferred=true;break 'models;}work-=cost;chronology_cache.insert(pair.clone(),measurement_order(rows,a,b,times));}
                if let Some(value)=chronology_cache.get(&pair).and_then(|v|v.clone()){chronology.push(value);}
            }
            let row=json!({"hypothesisId":id,"kind":"possible-causal-orientation","proposedEdges":edges,"observedPredictiveModel":m.id,"predictorPairAssociations":associations,
                "observedMeasurementChronology":chronology,"sameObservationalFitDoesNotDistinguishDirection":true,"unmeasuredCommonCausesExcluded":false,"causalDirectionEstablished":false});
            let n=super::engineering::resident_bytes(&row)?.saturating_mul(2);if bytes.saturating_add(n)>memory{deferred=true;break 'models;}bytes+=n;out.push(row);
        }
    }
    out.push(json!({"hypothesisId":sha(&json!([target,"unmeasured-common-drivers-or-measurement-effects"]).to_string()),"kind":"unmeasured-common-drivers-or-measurement-effects","causalDirectionEstablished":false,"observationalEvidenceAloneCanExclude":false}));
    Ok((out,json!({"actualFitModelSkeletonsExamined":examined,"actualDistinctOrientationCandidates":seen.len(),"actualOrientationSearchDeferredByPhysicalGrant":deferred,"completePossibleOrientationSearchEstablished":!deferred,"causalDirectionEstablished":false})))
}
fn disagreement(preds:&[Prediction],numeric:bool,scale:f64)->f64{
    if preds.len()<2{return 0.;}
    if numeric{
        let values:Vec<_>=preds.iter().filter_map(|p|if let Prediction::Numeric(x)=p{Some(*x)}else{None}).collect();
        if values.len()!=preds.len(){return 0.;}
        let mean=values.iter().sum::<f64>()/values.len() as f64;
        values.iter().map(|x|(x-mean).powi(2)).sum::<f64>()/values.len() as f64/(scale*scale)
    }else{
        let mut mixture=BTreeMap::<String,f64>::new();let mut entropy=0.;
        for p in preds{if let Prediction::Categorical(m)=p{for(k,v)in m{*mixture.entry(k.clone()).or_default()+=v/preds.len() as f64;entropy-=v*v.max(1e-12).ln()/preds.len() as f64;}}else{return 0.;}}
        -mixture.values().map(|x|x*x.max(1e-12).ln()).sum::<f64>()-entropy
    }
}
fn pair_disagreement(a:&Prediction,b:&Prediction,scale:f64)->f64{
    match(a,b){
        (Prediction::Numeric(x),Prediction::Numeric(y))=>(*x-*y).abs()/scale.max(1e-12),
        (Prediction::Categorical(x),Prediction::Categorical(y))=>{
            let keys=x.keys().chain(y.keys()).collect::<BTreeSet<_>>();
            keys.into_iter().map(|k|(x.get(k).copied().unwrap_or(0.)-y.get(k).copied().unwrap_or(0.)).abs()).sum::<f64>()/2.
        }
        _=>0.
    }
}
/// Design a complementary portfolio of future *observations* from actual
/// measured source conditions. Merely ranking individual disagreement can
/// nominate the same hypothesis distinction repeatedly. Select each new
/// source condition by its incremental discrimination of competing model
/// pairs, without assuming that we can prescribe an intervention or that a
/// predicted causal outcome has been observed.
fn observation_plan(rows:&[Reading],models:&[Model],target:&str,numeric:bool,scale:f64,grant:&Value,c:&AtomicBool)->R<(Vec<Value>,Value)>{
    let mut work=grant["primitiveWork"].as_u64().unwrap_or(8_000_000)/8;
    let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20)/6;
    let n=rows.len() as u64;
    let mut contenders=Vec::<(&Model,BTreeMap<String,f64>)>::new();let mut deferred=false;
    for m in models{
        let cost=n.saturating_mul(n).saturating_mul(m.roles.len() as u64+1);
        let pair_reserve=n.saturating_mul(contenders.len() as u64+1);
        if cost.saturating_add(pair_reserve)>work||n.saturating_mul((contenders.len()+1)as u64).saturating_mul(128)>memory/3{deferred=true;break;}
        work-=cost;contenders.push((m,ranges(rows,&m.roles)));
    }
    let union:BTreeSet<_>=contenders.iter().flat_map(|(m,_)|m.roles.iter().cloned()).collect();
    let mut candidates=Vec::<(usize,Vec<Value>,Vec<f64>,f64)>::new();let mut seen=BTreeSet::new();let mut candidate_bytes=0u64;
    for (ri,row) in rows.iter().enumerate(){
        stop(c)?;let conditions=union.iter().map(|r|(r.clone(),row.values[r].clone())).collect::<BTreeMap<_,_>>();
        if !seen.insert(sha(&json!(conditions).to_string())){continue;}
        let mut predictions=Vec::new();let mut descriptors=Vec::new();
        for(m,rs)in &contenders{let Some(p)=predict(rows,row,&m.roles,target,numeric,None,rs)else{continue;};descriptors.push(json!({"hypothesisId":m.id,"conditionalPrediction":prediction_value(&p)}));predictions.push(p);}
        if predictions.len()!=contenders.len(){continue;}
        let mut separation=Vec::new();let mut score=0.;
        let pair_count=predictions.len().saturating_mul(predictions.len().saturating_sub(1))/2;
        if pair_count as u64>work{deferred=true;break;}work-=pair_count as u64;
        for i in 0..predictions.len(){for j in i+1..predictions.len(){let d=pair_disagreement(&predictions[i],&predictions[j],scale);let d=if d.is_finite(){d}else{0.};score+=d;separation.push(d);}}
        if score<=1e-12{continue;}
        let size=(separation.len()as u64).saturating_mul(8).saturating_add(super::engineering::resident_bytes(&json!(descriptors))?.saturating_mul(2));
        if candidate_bytes.saturating_add(size)>memory/3{deferred=true;break;}
        candidate_bytes+=size;candidates.push((ri,descriptors,separation,score));
    }
    let pairs=contenders.len().saturating_mul(contenders.len().saturating_sub(1))/2;
    let mut covered=vec![0f64;pairs];let mut chosen=Vec::new();let mut output_bytes=0u64;
    loop{
        let mut best=None::<(usize,f64)>;
        for (i,(_,_,v,_))in candidates.iter().enumerate(){
            let cost=v.len() as u64;if cost>work{deferred=true;break;}work-=cost;
            let gain=v.iter().zip(&covered).map(|(x,prior)|(x-prior).max(0.)).sum::<f64>();
            if gain.is_finite()&&gain>1e-12&&best.is_none_or(|(_,old)|gain>old){best=Some((i,gain));}
        }
        let Some((i,gain))=best else{break;};
        let (ri,descriptors,v,score)=candidates.swap_remove(i);let row=&rows[ri];
        let conditions=union.iter().map(|r|(r.clone(),row.values[r].clone())).collect::<BTreeMap<_,_>>();
        let newly=v.iter().zip(&covered).filter(|(x,prior)|**prior<=1e-12&&**x>1e-12).count();
        let result=json!({"kind":"fresh-discriminating-observation","acquisitionObjective":format!("Obtain a fresh original observation of {target} with the nominated measured explanatory conditions; preserve exact episode identity and source witness."),
            "targetRole":target,"candidateObservedConditions":conditions,
            "conditionWitnesses":union.iter().map(|r|(r.clone(),row.witness[r].clone())).collect::<BTreeMap<_,_>>(),
            "predictionsFromCompetingModels":descriptors,"predictiveDisagreement":score,"actualIncrementalModelPairSeparation":gain,"actualNewlyDistinguishedPredictivePairs":newly,
            "futureTargetValueObserved":false,"conditionsAreObservedNotPrescribedInterventions":true,"newEffectsAuthorized":false,"publicDisclosureOfConditionsAuthorized":false});
        let size=super::engineering::resident_bytes(&result)?.saturating_mul(2);if output_bytes.saturating_add(size)>memory/3{deferred=true;break;}output_bytes+=size;for(x,prior)in v.iter().zip(covered.iter_mut()){*prior=prior.max(*x);}chosen.push(result);
        if work==0{deferred=true;break;}
    }
    Ok((chosen,json!({"actualCompetingFitModelCount":contenders.len(),"actualPotentialModelPairs":pairs,"actualDistinctModelPairsDistinguished":covered.iter().filter(|v|**v>1e-12).count(),"actualObservationPortfolioSearchDeferredByPhysicalGrant":deferred,"originalFutureOutcomesNotObserved":true,"interventionOrCausalAuthorityEstablished":false})))
}
fn pointer_set(v:&mut Value,path:&str,x:Value)->R<()>{
    let parts=path.split('/').filter(|p|!p.is_empty()).map(|p|p.replace("~1","/").replace("~0","~")).collect::<Vec<_>>();
    if parts.is_empty(){return Err("E_TYPE: learned hypothesis input port".into());}
    let mut at=v;
    for k in &parts[..parts.len()-1]{at=at.as_object_mut().ok_or("E_TYPE: learned hypothesis input parent")?.entry(k.clone()).or_insert_with(||json!({}));}
    if at.as_object_mut().ok_or("E_TYPE: learned hypothesis input shape")?.insert(parts.last().unwrap().clone(),x).is_some(){return Err("E_SCOPE: learned hypothesis duplicate input role".into());}Ok(())
}
fn leaf(p:&str)->String{p.rsplit('/').next().unwrap_or("").replace("~1","/").replace("~0","~")}
fn skill_hypotheses(q:&Value,fields:&BTreeMap<String,String>,target:&str,c:&AtomicBool)->R<Vec<Value>>{
    let mut out=Vec::new();
    for(name,cap)in q["skills"].as_object().into_iter().flatten().take(48){
        stop(c)?;native_skill::validate_capsule(cap)?;
        let actual=goal_workflow_discovery::capability(name,cap)?;
        let Some(output)=actual.outputs.iter().find(|p|canon(&leaf(&p.path))==canon(target))else{continue};
        let shape=output.shape["kind"].as_str().unwrap_or("");
        if !(shape==fields[target]||fields[target]=="number"&&shape=="integer"){continue;}
        let mut binding=Vec::new();let mut valid=true;
        for p in &actual.inputs{
            let wanted=p.shape["kind"].as_str().unwrap_or("");
            let candidates=fields.iter().filter(|(r,t)|r.as_str()!=target&&canon(r)==canon(&leaf(&p.path))&&(t.as_str()==wanted||wanted=="integer"&&t.as_str()=="number")).collect::<Vec<_>>();
            if candidates.len()!=1{valid=false;break;}
            binding.push(json!({"inputPath":p.path,"observedRole":candidates[0].0,"requiredType":wanted}));
        }
        if valid{out.push(json!({"hypothesisId":actual.digest,"kind":"retained-executable-learned-skill-hypothesis",
            "capabilityId":name,"capsuleDigest":actual.digest,"targetOutputPath":output.path,"inputBindings":binding,
            "actualPredictionEstablished":false,"causalDirectionEstablished":false,"requiresIndependentSourceEvaluation":true}));}
    }
    Ok(out)
}
/// Independently evaluate explicitly selected already learned pure skill
/// hypotheses on fresh source-separated measurements; no output label is
/// provided to the model. Bound each evaluation and disclose incomplete runs.
fn assess_skills(q:&Value,choices:&[Value],assessment:&[Reading],target:&str,numeric:bool,scale:f64,c:&AtomicBool)->R<(Vec<Value>,Option<Value>)>{
    let Some(selected)=q["selectedHypothesisSkills"].as_array()else{return Ok((vec![],None))};
    if assessment.is_empty(){return Err("E_SCOPE: learned hypothesis assessment requires fresh independent source observations".into());}
    if (selected.len()as u64).saturating_add(assessment.len()as u64).saturating_mul(256)>q["grant"]["memoryBytes"].as_u64().unwrap_or(128<<20)/4{return Err("E_RESOURCE: original learned hypothesis assessment inventory".into());}
    let mut ids=BTreeSet::new();let mut nominated=Vec::new();
    for name in selected{
        let name=name.as_str().ok_or("E_TYPE: selected learned hypothesis")?;
        if !ids.insert(name){return Err("E_SCOPE: duplicate selected learned hypothesis".into());}
        nominated.push(choices.iter().find(|x|x["capabilityId"]==name).ok_or("E_SCOPE: unreviewed typed learned hypothesis")?);
    }
    let scope=sha(&json!([target,numeric,scale,nominated,assessment.iter().map(|r|&r.digest).collect::<Vec<_>>()]).to_string());
    let mut v=if let Some(cursor)=q.get("skillAssessmentCheckpoint"){
        if cursor["digest"]!=sha(&cursor["body"].to_string())||cursor["body"]["scopeDigest"]!=scope{
            return Err("E_SCOPE: exact source-disjoint hypothesis assessment continuation changed".into());
        }
        cursor["body"].clone()
    }else{json!({"schema":"asterion.control.explanatory-skill-assessment-cursor/1","scopeDigest":scope,"skillIndex":0,"rowIndex":0,"child":null,"trials":[],"completed":[]})};
    if v["schema"]!="asterion.control.explanatory-skill-assessment-cursor/1"{return Err("E_INTEGRITY: learned hypothesis assessment cursor version".into());}
    let steps=q["grant"]["steps"].as_u64().unwrap_or(10000).clamp(1,100_000);
    let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(128<<20);
    let mut remaining=steps;
    let summarize=|choice:&Value,trials:&Value,complete:bool|->R<Value>{
        let rows=trials.as_array().ok_or("E_TYPE: assessed learned hypothesis trials")?;
        let errors=rows.iter().filter_map(|r|r["loss"].as_f64()).collect::<Vec<_>>();
        Ok(json!({"hypothesisId":choice["hypothesisId"],"capabilityId":choice["capabilityId"],
            "independentTrials":trials,"complete":complete,"evaluableCases":errors.len(),"requiredCases":assessment.len(),
            "meanObservedLoss":if errors.is_empty(){Value::Null}else{json!(errors.iter().sum::<f64>()/errors.len() as f64)},
            "allCasesEvaluable":complete&&errors.len()==assessment.len(),"causalDirectionEstablished":false,"heldOutTargetLabelsGivenToSkill":false}))
    };
    loop{
        stop(c)?;
        let si=v["skillIndex"].as_u64().ok_or("E_TYPE: assessed skill index")? as usize;
        let ri=v["rowIndex"].as_u64().ok_or("E_TYPE: assessed original row index")? as usize;
        if si>=nominated.len(){return Ok((v["completed"].as_array().cloned().ok_or("E_TYPE: completed assessments")?,None));}
        let choice=nominated[si];
        if ri>=assessment.len(){
            let complete=summarize(choice,&v["trials"],true)?;
            v["completed"].as_array_mut().ok_or("E_TYPE: completed assessments")?.push(complete);
            v["skillIndex"]=json!(si+1);v["rowIndex"]=json!(0);v["child"]=Value::Null;v["trials"]=json!([]);continue;
        }
        if remaining==0{break;}
        let r=&assessment[ri];let cap=&q["skills"][st(choice,"capabilityId")?];
        let held=(v.to_string().len()+cap.to_string().len()) as u64*4+65536;
        let Some(available)=memory.checked_sub(held).filter(|n|*n>0)else{break;};
        if v["child"].is_null(){
            let unbound=choice["inputBindings"].as_array().into_iter().flatten().filter_map(|b|b["observedRole"].as_str()).filter(|role|!r.values.contains_key(*role)).collect::<Vec<_>>();
            if !unbound.is_empty(){
                v["trials"].as_array_mut().ok_or("E_TYPE: actual independent learned hypothesis trials")?.push(json!({"independentRowDigest":r.digest,"state":"original-assessment-role-unbound","missingOriginalRoleBindings":unbound,"actualNativeExecutionEstablished":false,"loss":Value::Null}));
                v["rowIndex"]=json!(ri+1);remaining=remaining.saturating_sub(1);continue;
            }
            let mut input=json!({});
            for b in choice["inputBindings"].as_array().unwrap(){
                let role=st(b,"observedRole")?;let value=&r.values[role];
                if b["requiredType"]=="integer"&&!value.is_i64()&&!value.is_u64(){return Err("E_TYPE: learned hypothesis integer source field changed".into());}
                pointer_set(&mut input,st(b,"inputPath")?,value.clone())?;
            }
            let run=sha(&json!([choice["capsuleDigest"],r.digest]).to_string());
            let start=native_skill::start(&json!({"capsule":cap,"inputs":input,"requestId":run,"grant":{"memoryBytes":available}}),c)?;
            v["child"]=start["checkpoint"].clone();
        }
        let work=remaining.min(2000);
        let result=native_skill::resume(&json!({"checkpoint":v["child"],"grant":{"steps":work,"memoryBytes":available}}),c)?;
        let used=result["stepsThisGrant"].as_u64().unwrap_or(0);
        if used>work{return Err("E_RESOURCE: learned hypothesis exceeded bounded assessment grant".into());}
        remaining-=used;
        if result["state"]=="suspended"{
            v["child"]=result["checkpoint"].clone();if used==0{break;}continue;
        }
        let mut trial=json!({"independentRowDigest":r.digest,"observedTarget":r.values[target],
            "originalTargetWitnesses":r.witness[target],"actualNativeExecutionEstablished":result["state"]=="completed",
            "modelState":result["state"],"loss":Value::Null});
        if result["state"]=="completed"{
            if let Some(prediction)=result["results"].pointer(st(choice,"targetOutputPath")?){
                let pred=if numeric{prediction.as_f64().filter(|x|x.is_finite()).map(Prediction::Numeric)}else{
                    let mut distribution=BTreeMap::new();distribution.insert(key(prediction),1.0);Some(Prediction::Categorical(distribution))
                };
                if let Some(pred)=pred{trial["prediction"]=prediction.clone();trial["loss"]=json!(loss(&pred,&r.values[target],scale));}
            }
        }
        v["trials"].as_array_mut().ok_or("E_TYPE: current assessment trials")?.push(trial);
        v["rowIndex"]=json!(ri+1);v["child"]=Value::Null;
    }
    let mut output=v["completed"].as_array().cloned().ok_or("E_TYPE: completed assessments")?;
    let si=v["skillIndex"].as_u64().unwrap_or(0) as usize;
    if let Some(choice)=nominated.get(si){output.push(summarize(choice,&v["trials"],false)?);}
    let cursor=json!({"body":v,"digest":sha(&v.to_string())});
    Ok((output,Some(cursor)))
}

fn original_document_claims(q:&Value,objective:&str,c:&AtomicBool)->R<Vec<Value>>{
    let intent=words(objective);let mut passages=Vec::new();
    for row in q["originalExplanatoryDocuments"].as_array().into_iter().flatten().take(8){
        stop(c)?;let id=st(row,"sourceId")?;let sha_pin=st(row,"sourceSha256")?;let text=st(row,"originalText")?;
        if text.len()>512*1024||sha(text)!=sha_pin||!hex(st(row,"sourceScopeDigest")?)||
            row["originalSourceSelected"]!=true||row["externalEffectsAuthorized"]!=false{return Err("E_SCOPE: exact selected original explanatory document required".into());}
        let mut start=0usize;
        for (i,ch)in text.char_indices().chain(std::iter::once((text.len(),'\n'))){
            if !matches!(ch,'.'|'!'|'?'|'\n'){continue;}
            let end=if i<text.len(){i+ch.len_utf8()}else{i};
            let raw=&text[start..end];let trim=raw.trim();let a=start+(raw.len()-raw.trim_start().len());
            start=end;
            if trim.is_empty()||trim.len()>2048{continue;}
            let tokens=words(trim);
            // Literal causal words may be absent from an unfamiliar but
            // relevant source sentence. Start with actual goal argument
            // relevance; the native interpreted relation decides what can
            // conditionally be used, rather than a fixed verb whitelist.
            let related=intent.intersection(&tokens).count();
            if related>0{
                passages.push((related,id,sha_pin,a,a+trim.len(),trim,st(row,"sourceScopeDigest")?));
                if passages.len()>256{passages.sort_by(|a,b|b.0.cmp(&a.0));passages.truncate(128);}
            }
        }
    }
    passages.sort_by(|a,b|b.0.cmp(&a.0).then(a.1.cmp(b.1)).then(a.3.cmp(&b.3)));
    if passages.is_empty(){return Ok(vec![]);}
    let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(128<<20);
    let native=super::language::execute_cancelable(&json!({"operation":"cognition.language.bootstrap"}),c)?;
    let mut relations=explanatory_semantics::RelationIntelligence::new(memory,q["grant"]["work"].as_u64().unwrap_or(4096));let mut out=Vec::new();
    // Bound actual original sentence readings; prefilter ranks literal
    // relevant passages, the shared interpreter establishes their meaning.
    for(_,id,pin,a,b,text,scope)in passages.into_iter().take(12){
        stop(c)?;
        let reading=match super::workspace::document_open_reading(text,id,&native["model"],None,false,memory,c){
            Ok(v)=>v,Err(e)if e.starts_with("E_CANCELLED")||e.starts_with("E_RESOURCE")=>return Err(e),Err(_)=>None
        };
        let Some(r)=reading else{
            out.push(json!({"sourceRoot":id,"sourceTextSha256":pin,"sourceScopeDigest":scope,"sourceSpan":[a,b],"originalSpan":text,
                "attributedHypothesis":Value::Null,"originalExplanatoryPassageUnresolved":true,"sourceTruthIndependentlyEstablished":false,"causalDirectionEstablished":false}));
            continue;
        };
        let meaning=&r["meaning"];
        let atoms=if meaning["act"]=="rule"{vec![meaning["conclusion"].clone()]}else{meaning["atoms"].as_array().cloned().unwrap_or_default()};
        for atom in atoms{
            let roles=explanatory_semantics::argument_roles(&atom);if roles.is_empty()||roles.iter().flat_map(|x|words(x)).collect::<BTreeSet<_>>().is_disjoint(&intent){continue;}let profile=relations.profile(&atom,text,c)?;let partial=explanatory_semantics::partial_body(&atom).cloned();let attributed=if partial.is_some(){Value::Null}else{atom.clone()};
            out.push(json!({"sourceRoot":id,"sourceTextSha256":pin,"sourceScopeDigest":scope,"sourceSpan":[a,b],"originalSpan":text,
                "attributedHypothesis":attributed,"attributedRelation":attributed,"actualAttributedPartialExplanatoryRoleScope":partial,"actualSourceRoleCandidateTexts":roles,"actualOriginalExplanatoryRelationConceptEvidence":profile,"actualCompleteSourcePropositionNotEstablished":explanatory_semantics::partial_body(&atom).is_some(),"conditionalOriginalRule":if meaning["act"]=="rule"{meaning.clone()}else{Value::Null},
                "sharedOriginalDocumentInterpreterUsed":true,"claimPolarityPreserved":true,"sourceTruthIndependentlyEstablished":false,
                "independentSourceTruthEstablished":false,"causalDirectionEstablished":false}));
        }
    }
    Ok(out)
}
fn attributed_claims(q:&Value,target:&str,roles:&[String],c:&AtomicBool)->R<Vec<Value>>{
    let mut relation_intelligence=explanatory_semantics::RelationIntelligence::new(q["grant"]["memoryBytes"].as_u64().unwrap_or(128<<20),q["grant"]["work"].as_u64().unwrap_or(4096));let mut out=Vec::new();
    let role_tokens=words(target);
    let known=roles.iter().flat_map(|r|words(r)).collect::<BTreeSet<_>>();
    for study in q["sourceResearchStudies"].as_array().into_iter().flatten().take(8){
        stop(c)?;
        let original=&study["researchResult"];
        let receipts=study["originalObservations"].as_array().ok_or("E_EVIDENCE: original research capture receipts")?;
        super::hybrid_workflow::hybrid_research::validate_result(original,receipts)?;
        for claim in original["claims"].as_array().into_iter().flatten(){
            let atom=&claim["atom"];let actual_roles=explanatory_semantics::argument_roles(atom);let args=actual_roles.iter().flat_map(|v|words(v)).collect::<BTreeSet<_>>();
            if role_tokens.is_disjoint(&args)||known.is_disjoint(&args){continue;}
            let partial=explanatory_semantics::partial_body(atom);let profile=relation_intelligence.profile(atom,claim["originalSpan"].as_str().unwrap_or(""),c)?;out.push(json!({"attributedRelation":if partial.is_some(){Value::Null}else{atom.clone()},"actualAttributedPartialExplanatoryRoleScope":partial,"actualSourceRoleCandidateTexts":actual_roles,"actualOriginalExplanatoryRelationConceptEvidence":profile,"sourceRoot":claim["sourceRoot"],"sourceSpan":claim["sourceSpan"],
                "originalSpan":claim["originalSpan"],"sourceTextSha256":claim["sourceTextSha256"],"sourceReceiptSha256":claim["sourceReceiptSha256"],
                "claimPolarityPreserved":true,"independentSourceTruthEstablished":false,"causalDirectionEstablished":false}));
            if out.len()>=64{return Ok(out);}
        }
    }
    for claim in original_document_claims(q,q["objective"].as_str().unwrap_or(target),c)?{
        let args=claim["actualSourceRoleCandidateTexts"].as_array().into_iter().flatten().filter_map(Value::as_str).flat_map(words).collect::<BTreeSet<_>>();
        if !role_tokens.is_disjoint(&args)&&!known.is_disjoint(&args){out.push(claim);}
        if out.len()>=64{break;}
    }
    Ok(out)
}
fn recipe<'a>(q:&'a Value,objective:&str)->R<Option<&'a Value>>{
    let Some(skill)=q.get("researchSkill")else{return Ok(None)};
    let b=&skill["body"];
    if b["schema"]!="asterion.control.reusable-explanatory-research-skill/1"||skill["digest"]!=sha(&b.to_string())||
        (b["originalObjective"]!=objective&&q["freshResearchObjectiveTransferReviewed"]!=true)||
        b["historicalValuesRetained"]!=false||b["authorityRetained"]!=false||b["requiresFreshOriginalSourceBindings"]!=true{
        return Err("E_INTEGRITY: exact inert reusable research role schema".into());
    }
    Ok(Some(skill))
}
fn recipe_roles(skill:&Value)->R<BTreeMap<String,String>>{
    let b=&skill["body"];let mut result=BTreeMap::new();
    result.insert(st(b,"targetRole")?.into(),st(b,"targetType")?.into());
    for r in b["typedExplanatoryRoles"].as_array().ok_or("E_TYPE: acquired research roles")?{
        if result.insert(st(r,"role")?.into(),st(r,"type")?.into()).is_some(){return Err("E_SCOPE: duplicate acquired research role".into());}
    }
    Ok(result)
}
fn bind_research_roles(view:&View,roles:&BTreeMap<String,String>,bindings:&Value)->R<View>{
    let m=bindings.as_object().ok_or("E_SCOPE: explicitly selected fresh research role mappings")?;
    if m.keys().collect::<BTreeSet<_>>()!=roles.keys().collect::<BTreeSet<_>>(){return Err("E_SCOPE: every acquired research role requires a fresh original field".into());}
    let mut used=BTreeSet::new();
    for (role,t) in roles{
        let physical=m[role].as_str().ok_or("E_TYPE: fresh research field role")?;
        if !used.insert(physical)||view.fields.get(physical)!=Some(t){return Err("E_SCOPE: fresh role type or identity mapping is ambiguous".into());}
    }
    let rows=view.rows.iter().map(|r|{
        let values=roles.keys().map(|k|(k.clone(),r.values[m[k].as_str().unwrap()].clone())).collect();
        let w=roles.keys().map(|k|(k.clone(),r.witness[m[k].as_str().unwrap()].clone())).collect();
        finish_reading(values,w,r.episode.clone())
    }).collect();
    let mut descriptor=view.descriptor.clone();descriptor["ownerSelectedLogicalRoleBindings"]=bindings.clone();
    descriptor["semanticEquivalenceIndependentlyEstablished"]=json!(false);
    Ok(View{descriptor,rows,fields:roles.clone(),sources:view.sources.clone(),join_key:view.join_key.clone()})
}
/// Preserve the original language interpreter's obligation inventory when it
/// is already available in the shared objective context or previous exact
/// research agenda. Never reparse or infer that a predictive fit fulfilled it.
fn attach_source_obligations(q:&Value,agenda:&mut Value,c:&AtomicBool)->R<()>{
    let objective=st(&agenda["body"],"originalObjective")?;
    let contract=if q["sourceObligationContract"].is_object(){&q["sourceObligationContract"]}
        else if q["priorAgenda"]["body"]["sourceObligationContract"].is_object(){
            &q["priorAgenda"]["body"]["sourceObligationContract"]
        }else{
            agenda["body"]["independentOriginalObjectiveCoverageReview"]=json!({"state":"source-obligation-inventory-unavailable",
                "actualObjectiveFulfillmentEstablished":false,"independentOutcomeEvidenceRequired":true});
            return Ok(());
        };
    let mut matched=BTreeSet::new();
    if let Some(role)=agenda["body"]["targetRole"].as_str().filter(|r|*r!="not-yet-established"){matched.extend(words(role));}
    for model in agenda["body"]["predictiveHypotheses"].as_array().into_iter().flatten(){
        matched.extend(model["predictorRoles"].as_array().into_iter().flatten().filter_map(Value::as_str).flat_map(words));
    }
    for claim in agenda["body"]["attributedOriginalExplanatoryClaims"].as_array().into_iter().flatten(){
        matched.extend(claim["attributedRelation"]["arguments"].as_array().into_iter().flatten().filter_map(Value::as_str).flat_map(words));
    }
    for claim in agenda["body"]["attributedExplanatoryClaims"].as_array().into_iter().flatten(){
        matched.extend(claim["attributedHypothesis"]["arguments"].as_array().into_iter().flatten().filter_map(Value::as_str).flat_map(words));
    }
    let mut trace=BTreeMap::new();
    for clause in contract["candidateObligations"].as_array().into_iter().flatten(){
        for role in clause["originalArgumentRoles"].as_array().into_iter().flatten(){
            let terms=words(role["originalText"].as_str().unwrap_or(""));
            if !terms.is_empty()&&terms.is_subset(&matched){trace.insert(role["originalSpan"].to_string(),
                json!({"originalSpan":role["originalSpan"],"originalText":role["originalText"],"basis":"actual nominated explanatory or response role"}));}
        }
        let predicate=clause["originalPredicate"].as_str().unwrap_or("").to_ascii_lowercase();
        if matches!(predicate.as_str(),"explain"|"investigate"|"compare"|"study"|"research"){
            trace.insert(clause["predicateSpan"].to_string(),json!({"originalSpan":clause["predicateSpan"],"originalText":clause["originalPredicate"],
                "basis":"literal investigative intent retained by current agenda, not an outcome"}));
        }
    }
    let trace=trace.into_values().collect::<Vec<_>>();
    let audit=super::objective_audit::review_contract(&json!({"originalObjective":objective,"originalSha256":sha(objective),
        "candidateOriginalObjective":objective,"candidateTrace":trace,"producerClaimsObjectiveComplete":false}),contract,c)?;
    agenda["body"]["sourceObligationContract"]=contract.clone();
    agenda["body"]["originalSourceTrace"]=json!(trace);
    agenda["body"]["independentOriginalObjectiveCoverageReview"]=audit;
    Ok(())
}
/// Discover actual available source mechanisms and optional pure analysis
/// chains for nominated *fresh* measurements. A learned model prediction or
/// a previous observation is never substituted for the requested new reading.
fn attach_acquisition_plans(q:&Value,agenda:&mut Value,c:&AtomicBool)->R<()>{
    let mut caps=Vec::new();
    for(name,cap)in q["skills"].as_object().into_iter().flatten().take(48){
        stop(c)?;native_skill::validate_capsule(cap)?;caps.push(goal_workflow_discovery::capability(name,cap)?);
    }
    let actual_reads=if q["catalog"].is_object(){
        super::integration::compose_catalog(&json!({"worker":q["catalog"],"partners":[]}))?;
        q["catalog"]["descriptors"].clone()
    }else{json!([])};
    // Formulate a new original-source query from logical roles only, not
    // observed private condition values. The shared actual service intent
    // planner nominates existing read mechanisms; the query remains local
    // and must be reviewed before any public disclosure.
    let roles=agenda["body"]["missingEvidence"].as_array().into_iter().flatten().filter_map(|m|m["logicalRole"].as_str())
        .filter(|s|*s!="original requested phenomenon").take(8).collect::<BTreeSet<_>>();
    let query_text=if roles.is_empty(){"Find original research sources and documented observations of the requested phenomenon; compare independent explanatory evidence.".to_owned()}
        else{format!("Find original research sources and documented observations about {}; compare explanatory evidence and measurement provenance.",roles.into_iter().collect::<Vec<_>>().join(", "))};
    let mut public_routes=Vec::new();
    if q["catalog"].is_object(){
        match super::integration::execute(&json!({"catalog":q["catalog"],"objective":query_text,"grant":q["grant"]}),c){
            Ok(plan)=>for o in plan["options"].as_array().into_iter().flatten().filter(|o|matches!(o["access"].as_str(),Some("public-source-read"|"local-read"))).take(4){
                public_routes.push(json!({"capabilityId":o["capability"],"revision":o["revision"],"proposedOriginalSourceQuery":query_text,
                    "actualCapabilityIntentWitness":o["evidence"],"requiredUnresolvedInputs":o["missingInputs"],
                    "queryDisclosedExternally":false,"requiresSeparatePublicSourceAndScopeReview":true}));
            },
            Err(e) if c.load(Ordering::Acquire)=>return Err(e),Err(_)=>{}
        }
    }
    agenda["body"]["originalSourceResearchProposals"]=json!(public_routes);
    let Some(missing)=agenda["body"]["missingEvidence"].as_array_mut()else{return Ok(())};
    let mut pure_plan_count=0usize;
    for m in missing{
        stop(c)?;
        let role=st(m,"logicalRole")?.to_owned();let wanted=words(&role);
        let mut options=Vec::new();
        for src in q["sourceScopes"].as_array().into_iter().flatten(){
            if src["ownerSelected"]!=true||src["externalEffectsAuthorized"]!=false||!src["scopeDigest"].as_str().is_some_and(hex){continue;}
            let literal=words(&format!("{} {}",src["name"].as_str().unwrap_or(""),src["description"].as_str().unwrap_or("")));
            let score=wanted.intersection(&literal).count();
            options.push((score,json!({"candidateKind":"reviewed-original-source","sourceId":src["sourceId"],"sourceKind":src["sourceKind"],
                "scopeDigest":src["scopeDigest"],"literalRelevanceTerms":score,"freshMeasurementAvailabilityEstablished":false,
                "requiresSeparateOriginalSourceReview":true})));
        }
        for d in actual_reads.as_array().into_iter().flatten(){
            if d["externalEffectsAuthorized"]!=false||!d["revision"].as_str().is_some_and(hex)||!matches!(d["access"].as_str(),Some("public-source-read"|"local-read")){continue;}
            let actual=words(&format!("{} {}",d["title"].as_str().unwrap_or(""),d["description"].as_str().unwrap_or("")));
            let score=wanted.intersection(&actual).count();if score==0{continue;}
            options.push((score,json!({"candidateKind":"described-read-mechanism","capabilityId":d["id"],"revision":d["revision"],
                "requiredArguments":d["inputSchema"]["required"],"literalRelevanceTerms":score,"freshMeasurementAvailabilityEstablished":false,
                "requiresSeparateConcreteReadApproval":true})));
        }
        options.sort_by(|a,b|b.0.cmp(&a.0));
        m["acquisitionCandidates"]=json!(options.into_iter().take(8).map(|(_,x)|x).collect::<Vec<_>>());
        if pure_plan_count<3&&!caps.is_empty(){
            // The same native goal-backward engine discovers analysis skills
            // that could process a new observation. Old source values are
            // excluded from these future-source plans by construction.
            let request=json!({"objective":format!("Derive {role} from a newly acquired original research observation"),
                "sourceScopes":q["sourceScopes"],"readMechanisms":actual_reads});
            let plan=goal_workflow_discovery::synthesize(&request,&caps,c)?;
            if !matches!(plan["state"].as_str(),Some("workflow-competence-unresolved"|"workflow-target-ambiguous")){
                m["candidatePureAnalysisAfterFreshAcquisition"]=json!({"draft":plan,
                    "actualFreshObservationStillRequired":true,"predictionIsNotMeasurement":true,"executionAuthorized":false});
                pure_plan_count+=1;
            }
        }
    }
    agenda["digest"]=json!(sha(&agenda["body"].to_string()));
    goal_source_discovery::attach(q,agenda,c)
}
/// Research may begin before a single structured observation has been
/// collected. Actual native-attributed statements can nominate alternative
/// explanatory variables, but their causal assertions remain unverified.
fn pre_observation_agenda(q:&Value,objective:&str,c:&AtomicBool)->R<Value>{
    let objective_terms=words(objective);let mut claims=Vec::new();let mut roles=BTreeMap::<String,usize>::new();let mut relation_intelligence=explanatory_semantics::RelationIntelligence::new(q["grant"]["memoryBytes"].as_u64().unwrap_or(128<<20),q["grant"]["work"].as_u64().unwrap_or(4096));
    for study in q["sourceResearchStudies"].as_array().into_iter().flatten().take(8){
        stop(c)?;let result=&study["researchResult"];
        let receipts=study["originalObservations"].as_array().ok_or("E_EVIDENCE: original research capture receipts")?;
        super::hybrid_workflow::hybrid_research::validate_result(result,receipts)?;
        for claim in result["claims"].as_array().into_iter().flatten(){
            let atom=&claim["atom"];
            let args=explanatory_semantics::argument_roles(atom);
            if !args.iter().any(|a|!words(a).is_disjoint(&objective_terms)){continue;}
            for arg in &args{if arg.len()<=96&&!words(arg).is_empty(){*roles.entry(arg.clone()).or_default()+=1;}}
            let partial=explanatory_semantics::partial_body(atom);let profile=relation_intelligence.profile(atom,claim["originalSpan"].as_str().unwrap_or(""),c)?;claims.push(json!({"attributedHypothesis":if partial.is_some(){Value::Null}else{atom.clone()},"actualAttributedPartialExplanatoryRoleScope":partial,"actualSourceRoleCandidateTexts":args,"actualOriginalExplanatoryRelationConceptEvidence":profile,"sourceRoot":claim["sourceRoot"],"originalSpan":claim["originalSpan"],
                "sourceSpan":claim["sourceSpan"],"sourceTextSha256":claim["sourceTextSha256"],"sourceReceiptSha256":claim["sourceReceiptSha256"],
                "sourceTruthIndependentlyEstablished":false,"causalDirectionEstablished":false}));
            if claims.len()>=64{break;}
        }
    }
    for claim in original_document_claims(q,objective,c)?{
        for arg in claim["actualSourceRoleCandidateTexts"].as_array().into_iter().flatten().filter_map(Value::as_str){
            if arg.len()<=96&&!words(arg).is_empty(){*roles.entry(arg.to_owned()).or_default()+=1;}
        }
        claims.push(claim);if claims.len()>=64{break;}
    }
    let mut ranked:Vec<_>=roles.into_iter().collect();ranked.sort_by(|a,b|b.1.cmp(&a.1));
    let mut missing=Vec::new();
    for(role,_)in ranked.into_iter().take(12){
        missing.push(json!({"logicalRole":role,"requiredShape":{"kind":"unestablished"},"reason":"actual measurement role nominated by original attributed explanatory statements; type not independently established",
            "acquisitionObjective":format!("Obtain exact original observations of {role} with episode identity, source provenance and measurement context that can discriminate the attributed competing relations."),
            "acquisitionCandidates":[],"newEffectsAuthorized":false}));
    }
    if missing.is_empty(){
        missing.push(json!({"logicalRole":"original requested phenomenon","requiredShape":{"kind":"unestablished"},
            "acquisitionObjective":format!("Acquire exact independent original observations identifying the phenomenon and plausible explanatory variables for the objective: {objective}; preserve timestamps, episode identity and source provenance."),
            "acquisitionCandidates":[],"newEffectsAuthorized":false}));
    }
    let mut scope_candidates=Vec::new();
    for s in q["sourceScopes"].as_array().into_iter().flatten(){
        if s["ownerSelected"]!=true||s["externalEffectsAuthorized"]!=false||!s["scopeDigest"].as_str().is_some_and(hex){continue;}
        let text=format!("{} {}",s["name"].as_str().unwrap_or(""),s["description"].as_str().unwrap_or(""));
        let score=words(&text).intersection(&objective_terms).count();
        scope_candidates.push((score,json!({"sourceId":s["sourceId"],"sourceKind":s["sourceKind"],"scopeDigest":s["scopeDigest"],"literalObjectiveOverlap":score,
            "actualMeasurementAvailable":false,"requiresSeparateOriginalSourceReview":true})));
    }
    scope_candidates.sort_by(|a,b|b.0.cmp(&a.0));
    let body=json!({"schema":"asterion.control.pre-observation-research-agenda/1","originalObjective":objective,"targetRole":"not-yet-established",
        "attributedExplanatoryClaims":claims,
        "competingExplanationClasses":[{"kind":"candidate-direct-influence","groundedCausalMechanismEstablished":false},{"kind":"candidate-reverse-direction","groundedCausalMechanismEstablished":false},
           {"kind":"candidate-shared-or-unmeasured-driver","groundedCausalMechanismEstablished":false},{"kind":"candidate-measurement-or-selection-effect","groundedCausalMechanismEstablished":false}],
        "selectedSourceAcquisitionScopes":scope_candidates.into_iter().take(12).map(|(_,x)|x).collect::<Vec<_>>(),
        "missingEvidence":missing,"sourceTruthIndependentlyEstablished":false,"causalDirectionEstablished":false,
        "externalEffectsAuthorized":false,"ownerReviewRequired":true});
    let mut agenda=json!({"state":"research-evidence-acquisition-needed","body":body,"digest":sha(&body.to_string()),"externalEffectsAuthorized":false});
    let shared=super::research_investigation::derive(q,&q["goalDraft"],&agenda,c)?;
    if shared.is_object(){let mut missing=agenda["body"]["missingEvidence"].as_array().cloned().unwrap_or_default();let mut represented=missing.iter().filter_map(|m|m["logicalRole"].as_str().map(str::to_owned)).collect::<BTreeSet<_>>();
        for row in shared["body"]["actualUnansweredTypedInquiries"].as_array().into_iter().flatten(){if let Some(role)=row["logicalRole"].as_str(){if represented.insert(role.into()){missing.push(json!({"logicalRole":role,"requiredShape":row["requiredEvidenceShape"],"reason":"actual unresolved typed conceptual inquiry","acquisitionObjective":row["proposedOriginalResearchQuestion"],"actualOriginalInquiryDigest":row["inquiryDigest"],"actualOriginalRequirementBasis":row["exactOriginalRequirementBasis"],"acquisitionCandidates":row["actualSelectedSourceAndReadMechanismAlternatives"],"newEffectsAuthorized":false}));}}}
        agenda["body"]["missingEvidence"]=json!(missing);agenda["body"]["actualSharedConceptualInvestigation"]=shared;agenda["digest"]=json!(sha(&agenda["body"].to_string()));}
    attach_source_obligations(q,&mut agenda,c)?;
    attach_acquisition_plans(q,&mut agenda,c)?;
    Ok(agenda)
}
pub(super) fn study(q:&Value,c:&AtomicBool)->R<Value>{
    stop(c)?;let objective=st(q,"objective")?;
    if q["externalEffectsAuthorized"]!=false{return Err("E_SCOPE: original research objective must not grant external effects".into());}
    let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(128<<20);
    if super::workspace::serialized_extent(q)?.saturating_mul(5)>memory{return Err("E_RESOURCE: original research source workspace extent".into());}
    let(tables,deferred_tables)=tables(q,c)?;let(views,view_inventory)=views(&tables,&q["grant"],c)?;
    let source_inventory=json!({"actualSourceTableInventoryDeferred":deferred_tables,"actualViewInventory":view_inventory,"completeOriginalTableInventoryEstablished":deferred_tables.is_empty()});
    if views.is_empty(){let mut result=pre_observation_agenda(q,objective,c)?;result["actualOriginalResearchSourceInventory"]=source_inventory;return Ok(result);}
    let mut choices=view_choices(objective,&views);
    let acquired=recipe(q,objective)?;
    let logical_roles=acquired.map(recipe_roles).transpose()?;
    if let Some(roles)=&logical_roles{
        for choice in &mut choices{
            let fields=choice["fields"].as_object().ok_or("E_TYPE: fresh explanatory fields")?;
            let view=views.iter().find(|v|v.descriptor["viewDigest"]==choice["viewDigest"]).ok_or("E_INTEGRITY: current original explanatory view missing")?;
            choice["freshResearchRoleChoices"]=json!(roles.iter().map(|(role,t)|json!({"logicalRole":role,"requiredType":t,
                "compatibleFreshFields":fields.iter().filter(|(_,v)|v.as_str()==Some(t.as_str())).map(|(k,_)|k).collect::<Vec<_>>(),
                "compatibleFreshFieldEvidence":fields.iter().filter(|(_,v)|v.as_str()==Some(t.as_str())).map(|(k,_)|json!({"field":k,"observedDistinctValues":distinct(&view.rows,k)})).collect::<Vec<_>>(),
                "ownerBindingRequired":true})).collect::<Vec<_>>());
        }
    }
    let original_doc_pins=q["originalExplanatoryDocuments"].as_array().into_iter().flatten()
        .map(|r|json!([r["sourceId"],r["sourceSha256"],r["sourceScopeDigest"],r["originalIndependentWitnessSha256s"]])).collect::<Vec<_>>();
    let scope=sha(&json!([objective,choices,acquired.map(|r|&r["digest"]),original_doc_pins]).to_string());
    let Some(selected)=q.get("selectedStudy")else{
        return Ok(json!({"state":"review-original-explanatory-evidence","scopeDigest":scope,"views":choices,"actualOriginalResearchSourceInventory":source_inventory,
            "missingEvidence":if choices.is_empty(){json!([{"acquisitionObjective":format!("Acquire exact original structured observations with the response phenomenon and its potential explanatory variables for: {objective}")}])}else{json!([])},
            "causalDirectionEstablished":false,"externalEffectsAuthorized":false}));
    };
    if q["scopeDigest"]!=scope{return Err("E_SCOPE: original explanatory source view changed".into());}
    let original_fit=views.iter().find(|v|v.descriptor["viewDigest"]==selected["fitViewDigest"]).ok_or("E_SCOPE: unreviewed original construction view")?;
    let rebound=logical_roles.as_ref().map(|roles|bind_research_roles(original_fit,roles,&selected["researchRoleBindings"])).transpose()?;
    let fit=rebound.as_ref().unwrap_or(original_fit);
    let target=st(selected,"targetRole")?;
    if let Some(skill)=acquired{
        if skill["body"]["targetRole"]!=target{return Err("E_SCOPE: acquired original target role changed".into());}
    }else if !target_choices(objective,fit).iter().any(|x|x["fieldRole"]==target){return Err("E_SCOPE: requested phenomenon not established in original view".into());}
    let mut eligible:Vec<_>=fit.fields.keys().filter(|r|r.as_str()!=target&&distinct(&fit.rows,r)>1).cloned().collect();
    eligible.sort_by_key(|r|std::cmp::Reverse(words(r).intersection(&words(objective)).count()));
    if eligible.is_empty(){return Err("E_EVIDENCE: original observations contain no varying explanatory field".into());}
    let numeric=fit.fields[target]=="number";
    let scale=if numeric{ranges(&fit.rows,&[target.into()]).get(target).copied().unwrap_or(1.)}else{1.};
    let (models,explanatory_search)=model_fit(&fit.rows,target,&eligible,numeric,scale,&q["grant"],c)?;
    let modeled=models.iter().flat_map(|m|m.roles.iter().cloned()).collect::<BTreeSet<_>>();
    let excluded=eligible.iter().filter(|r|!modeled.contains(*r)).cloned().collect::<Vec<_>>();
    let eligible=eligible.into_iter().filter(|r|modeled.contains(r)).collect::<Vec<_>>();
    if eligible.is_empty(){return Err("E_RESOURCE: original explanatory fit found no role model within current grant".into());}
    let baseline=models.iter().find(|m|m.roles.is_empty()).ok_or("E_INTEGRITY: baseline explanatory model")?.loss;
    // Freeze candidate identity using only construction criterion.
    let frozen=models.first().filter(|m|!m.roles.is_empty()&&models.get(1).is_none_or(|next|next.criterion>m.criterion)).map(|m|m.id.clone());
    let cohorts=assessment_cohorts(fit,&views,selected,target)?;
    let assessed_roles=cohorts.mapped_roles.clone();let assessment=cohorts.rows;
    let mut scored=Vec::new();let assessed_set=assessed_roles.iter().cloned().collect::<BTreeSet<_>>();
    let mut assessment_work=q["grant"]["primitiveWork"].as_u64().unwrap_or(8_000_000)/8;
    let score_memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20)/5;
    let mut score_bytes=0u64;
    for model in models.iter().filter(|m|m.roles.is_empty()).chain(models.iter().filter(|m|frozen.as_ref()==Some(&m.id))).chain(models.iter().filter(|m|!m.roles.is_empty()&&frozen.as_ref()!=Some(&m.id))){
        stop(c)?;let rs=ranges(&fit.rows,&model.roles);let mut observed=Vec::new();
        let comparison_cost=(fit.rows.len() as u64).saturating_mul(assessment.len() as u64).saturating_mul(model.roles.len() as u64+1);
        let actual_assessment_available=!assessment.is_empty()&&model.roles.iter().all(|r|assessed_set.contains(r))&&comparison_cost<=assessment_work;
        if actual_assessment_available{assessment_work-=comparison_cost;
        for row in &assessment{
            let p=predict(&fit.rows,row,&model.roles,target,numeric,None,&rs).ok_or("E_EVIDENCE: independent prediction unavailable")?;
            observed.push(json!({"independentRowDigest":row.digest,"assessmentCohortViewDigest":cohorts.cohort_by_row[&row.digest],"prediction":prediction_value(&p),"observedTarget":row.values[target],
                "originalTargetWitnesses":row.witness[target],"originalPredictorWitnesses":model.roles.iter().map(|role|json!({"role":role,"observedValue":row.values[role],"originalWitnesses":row.witness[role]})).collect::<Vec<_>>(),"loss":loss(&p,&row.values[target],scale)}));
        }}
        let assessment_loss=if observed.is_empty(){Value::Null}else{json!(observed.iter().filter_map(|r|r["loss"].as_f64()).sum::<f64>()/observed.len() as f64)};
        let cohort_losses=cohorts.receipts.iter().map(|cohort|{let id=&cohort["assessmentViewDigest"];let values=observed.iter().filter(|r|&r["assessmentCohortViewDigest"]==id).filter_map(|r|r["loss"].as_f64()).collect::<Vec<_>>();
          json!({"assessmentViewDigest":id,"actualIndependentTrialCount":values.len(),"independentAssessmentLoss":if values.is_empty(){Value::Null}else{json!(values.iter().sum::<f64>()/values.len()as f64)},"actualCompleteIndependentCohortAssessment":values.len()as u64==cohort["actualIndependentRowCount"].as_u64().unwrap_or(0)&&!values.is_empty()})
        }).collect::<Vec<_>>();
        let row=json!({"hypothesisId":model.id,"actualConstructionFrozenPredictiveHypothesis":frozen.as_ref()==Some(&model.id),"actualIndependentCohortLosses":cohort_losses,"kind":"observed-neighborhood-conditional-prediction","predictorRoles":model.roles,
            "responseRole":target,"internalLeaveOneOutLoss":model.loss,"modelComplexityAdjustedCriterion":model.criterion,
            "independentAssessmentLoss":assessment_loss,"independentTrials":observed,
            "sourceDisjointAssessmentEstablished":actual_assessment_available,"actualIndependentAssessmentDeferredOrUnbound":!actual_assessment_available,"causalDirectionEstablished":false});
        let size=super::engineering::resident_bytes(&row)?.saturating_mul(2);if score_bytes.saturating_add(size)>score_memory{break;}score_bytes+=size;scored.push(row);
    }
    let mut temporal=BTreeMap::new();
    if let Some(m)=selected["temporalBindings"].as_object(){
        for (role,v) in m{
            let field=v.as_str().ok_or("E_TYPE: separately reviewed measurement time role")?;
            if !fit.fields.contains_key(role)||!fit.fields.contains_key(field)||role==field{return Err("E_SCOPE: original measurement time role missing".into());}
            temporal.insert(role.clone(),field.to_owned());
        }
    }
    let (causal,orientation_search)=orientations(&models,target,baseline,&fit.rows,&fit.fields,&temporal,&q["grant"],c)?;
    let claims=attributed_claims(q,target,&eligible,c)?;
    let (observation_requests,observation_design)=observation_plan(&fit.rows,&models,target,numeric,scale,&q["grant"],c)?;
    let learned=skill_hypotheses(q,&fit.fields,target,c)?;
    let (skill_assessment,skill_checkpoint)=assess_skills(q,&learned,&assessment,target,numeric,scale,c)?;
    let mut missing=Vec::new();
    for request in &observation_requests{
        missing.push(json!({"logicalRole":target,"requiredShape":{"kind":fit.fields[target]},"reason":"fresh original evidence needed to discriminate competing predictions",
            "acquisitionObjective":request["acquisitionObjective"],"freshObservationDesign":request,"acquisitionCandidates":[],"newEffectsAuthorized":false}));
    }
    // Causal orientation alternatives have equal observational status even
    // when conditional predictions discriminate model families.
    let predictors:BTreeSet<_>=models.iter().take(4).flat_map(|m|m.roles.iter().cloned()).collect();
    for role in predictors{
        missing.push(json!({"logicalRole":role,"requiredShape":{"kind":fit.fields[&role]},"reason":"observationally equivalent causal direction remains unresolved",
            "acquisitionObjective":format!("Acquire independent original episode chronology and paired measurements of {role} and {target}, including measured covariates, without treating measurement order or conditional association as proof of causation."),
            "acquisitionCandidates":[],"newEffectsAuthorized":false}));
    }
    if assessment.is_empty(){missing.push(json!({"logicalRole":target,"requiredShape":{"kind":fit.fields[target]},"reason":"no independent source-separated assessment",
        "acquisitionObjective":format!("Acquire a separate original observation set for {target} and its nominated explanatory roles, with distinct episodes and explicit field provenance."),
        "acquisitionCandidates":[],"newEffectsAuthorized":false}));}
    let mut revision=Value::Null;
    if let Some(prior)=q.get("priorAgenda"){
        if prior["digest"]!=sha(&prior["body"].to_string())||prior["body"]["originalObjective"]!=objective||prior["body"]["targetRole"]!=target{
            return Err("E_SCOPE: earlier research agenda changed or has a different phenomenon".into());
        }
        let old=prior["body"]["predictiveHypotheses"].as_array().ok_or("E_TYPE: earlier hypothesis agenda")?;
        revision=json!({"priorAgendaDigest":prior["digest"],"recomputedFromCurrentOriginalSources":true,
            "retainedStructuralHypotheses":scored.iter().filter(|m|old.iter().any(|p|p["hypothesisId"]==m["hypothesisId"])).map(|m|&m["hypothesisId"]).collect::<Vec<_>>(),
            "changedSupport":scored.iter().filter_map(|m|old.iter().find(|p|p["hypothesisId"]==m["hypothesisId"]).filter(|p|p["internalLeaveOneOutLoss"]!=m["internalLeaveOneOutLoss"]||p["independentAssessmentLoss"]!=m["independentAssessmentLoss"])
                .map(|p|json!({"hypothesisId":m["hypothesisId"],"earlierExploratoryLoss":p["internalLeaveOneOutLoss"],"currentExploratoryLoss":m["internalLeaveOneOutLoss"],"earlierIndependentLoss":p["independentAssessmentLoss"],"currentIndependentLoss":m["independentAssessmentLoss"]}))).collect::<Vec<_>>(),
            "historicalAuthorityCarriedForward":false});
    }
    let recipe_body=json!({"schema":"asterion.control.reusable-explanatory-research-skill/1","originalObjective":objective,"targetRole":target,
        "targetType":fit.fields[target],"typedExplanatoryRoles":eligible.iter().map(|r|json!({"role":r,"type":fit.fields[r]})).collect::<Vec<_>>(),
        "modelFamily":"observed-neighborhood-conditional-comparison","orientationRule":"retain-equivalent-acyclic-directions",
        "observationSelection":"rank-competing-prediction-disagreement","requiresFreshOriginalSourceBindings":true,
        "historicalValuesRetained":false,"authorityRetained":false});
    let body=json!({"schema":"asterion.control.explanatory-research-agenda/1","originalObjective":objective,"targetRole":target,
        "selectedConstructionView":fit.descriptor,"assessmentSourceSeparated":!assessment.is_empty(),"actualIndependentOriginalAssessmentCohorts":cohorts.receipts,"actualFrozenConstructionHypothesisId":frozen,"actualIndependentOutcomesNotUsedToSelectConstructionHypothesis":true,"actualFrozenConstructionResponseScale":scale,
        "actualOriginalResearchSourceInventory":source_inventory,"predictiveHypotheses":scored,"actualBaselineInternalLoss":baseline,"actualExplanatoryRoleSearch":explanatory_search,"actualPredictiveHypothesisOutputDeferred":scored.len()<models.len(),"causalOrientationAlternatives":causal,"actualCausalOrientationCandidateSearch":orientation_search,"attributedOriginalExplanatoryClaims":claims,"learnedSkillHypotheses":learned,"learnedSkillIndependentAssessment":skill_assessment,"learnedSkillAssessmentCheckpoint":skill_checkpoint,
        "discriminatingObservations":observation_requests,"actualJointObservationDesign":observation_design,"missingEvidence":missing,"unmodeledFields":excluded,"revision":revision,
        "analysisAssumptions":{"neighbors":"bounded nearest observed episodes, mixed numeric/categorical distance, tie-preserving","categoricalSmoothing":"unit pseudocount","internalComplexityPenalty":0.01,
        "numericLoss":"absolute prediction error divided by observed construction range","internalLeaveOneOutIsIndependentAssessment":false,
        "causalConfoundingExcluded":false,"interventionPerformed":false},
        "reusableResearchSkill":{"body":recipe_body,"digest":sha(&recipe_body.to_string())},
        "transferredPriorResearchRoleSchema":acquired.map(|r|json!({"skillDigest":r["digest"],"freshRoleBindings":selected["researchRoleBindings"],"historicalValuesReused":false,"externalAuthorityReused":false})),
        "sourceTruthIndependentlyEstablished":false,"causalDirectionEstablished":false,"externalEffectsAuthorized":false,"ownerReviewRequired":true});
    let mut agenda=json!({"state":"explanatory-hypotheses-and-observation-agenda","body":body,"digest":sha(&body.to_string()),"externalEffectsAuthorized":false});
    attach_source_obligations(q,&mut agenda,c)?;
    attach_acquisition_plans(q,&mut agenda,c)?;
    Ok(agenda)
}
