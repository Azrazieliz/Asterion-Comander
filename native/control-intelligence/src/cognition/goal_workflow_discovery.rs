//! Goal-backward dataflow synthesis over genuinely available typed skill
//! contracts and exact structured source observations. No operation templates,
//! assumed service output schema, automatic connector call or effect grant.
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};
use std::sync::atomic::{AtomicBool,Ordering};
use super::native_skill;
type R<T>=Result<T,String>;
#[path="goal_transition_recurrence.rs"] pub mod recurrence;
#[path="procedural_context_learning.rs"] pub mod procedural_context_learning;
#[path="goal_acquired_role_transfer.rs"] pub mod acquired_role_transfer;
#[path="goal_executable_scope_selection.rs"] mod executable_scope_selection;
fn sha(s:&str)->String{asterion_store::persistence::hash(s.as_bytes())}
fn st<'a>(v:&'a Value,k:&str)->R<&'a str>{v[k].as_str().filter(|s|!s.trim().is_empty()).ok_or_else(||format!("E_TYPE: goal dependency {k}"))}
fn hex(s:&str)->bool{s.len()==64&&s.bytes().all(|b|b.is_ascii_hexdigit())}
fn stop(c:&AtomicBool)->R<()> {if c.load(Ordering::Acquire){Err("E_CANCELLED: goal-backward synthesis".into())}else{Ok(())}}
fn esc(s:&str)->String{s.replace('~',"~0").replace('/',"~1")}
fn parts(s:&str)->Vec<String>{s.split('/').filter(|p|!p.is_empty()).map(|p|p.replace("~1","/").replace("~0","~")).collect()}
fn leaf(s:&str)->String{parts(s).last().cloned().unwrap_or_default()}
fn canon(s:&str)->String{s.chars().filter(|c|c.is_alphanumeric()).flat_map(char::to_lowercase).collect()}
fn terms(s:&str)->BTreeSet<String>{
    let mut out=String::new();let mut lower=false;
    for c in s.chars(){if lower&&c.is_uppercase(){out.push(' ');}out.push(if c.is_alphanumeric(){c.to_lowercase().next().unwrap_or(c)}else{' '});lower=c.is_lowercase();}
    out.split_whitespace().filter(|w|w.len()>1&&!matches!(*w,"the"|"and"|"for"|"from"|"using"|"with"|"need"|"give"|"find"|"make"|"calculate"|"compute"|"generate"|"derive"|"return"|"source"|"result"|"value"|"input"|"output")).map(str::to_owned).collect()
}
fn overlap(a:&BTreeSet<String>,b:&BTreeSet<String>)->usize{a.intersection(b).count()}
fn shape_kind(s:&Value)->Option<&str>{s["kind"].as_str().or_else(||s["type"].as_str()).map(|k|if k=="record"{"object"}else{k})}
// The goal binder and real native execution must agree about the same
// observed finite role contract. Null is not absence and a union is not
// an unknown type. No concrete destination outcome is assumed here.
fn accepts(v:&Value,s:&Value,depth:u8)->bool{depth<=120&&native_skill::validate_observed_value(v,s,"live-goal-source-role").is_ok()}
fn compatible(source:&Value,target:&Value,depth:u8)->bool{depth<=120&&native_skill::compatible(source,target)}
fn explicit_container_candidate(cap:&Capability,port:&Port,value:&Value)->bool{cap.explicit_container_ports.contains(&port.path)&&!accepts(value,&port.shape,0)&&native_skill::validate_value(value,&port.shape,"explicit-original-variable-container").is_ok()}
fn accepts_explicit(cap:&Capability,port:&Port,value:&Value)->bool{accepts(value,&port.shape,0)||explicit_container_candidate(cap,port,value)}

#[derive(Clone,Debug)]
pub struct Port{pub path:String,pub shape:Value}
#[derive(Clone,Debug)]
pub struct Capability{pub id:String,pub digest:String,pub title:String,pub purpose:String,pub inputs:Vec<Port>,pub input_records:Vec<Port>,pub outputs:Vec<Port>,pub explicit_container_ports:BTreeSet<String>,pub joint_output_ports:BTreeMap<String,(Value,Vec<String>)>}
fn ports(shape:&Value,path:&str,out:&mut Vec<Port>,depth:u8,inputs:bool)->R<()>{
    if depth>120{return Err("E_RESOURCE: typed capability port shape".into());}
    if shape["kind"]=="supplied-by-upstream"||inputs&&shape["optional"]==true{return Ok(());}
    if shape["kind"]=="union"||shape["nullable"]==true{
        if !path.is_empty(){out.push(Port{path:path.into(),shape:shape.clone()});}
        // A non-null complete union may expose genuinely total common
        // output roles. A variable input is bound as a whole record so
        // mutually exclusive fields cannot be assembled as if simultaneous.
        if !inputs&&shape["nullable"]!=true&&shape["optional"]!=true{for key in native_skill::common_record_keys(shape){if let Some(role)=native_skill::total_port_shape(shape,&[key.clone()]){ports(&role,&format!("{path}/{}",esc(&key)),out,depth+1,inputs)?;}}}
        return Ok(());
    }
    if let Some(fields)=shape["fields"].as_object(){for(k,v)in fields{ports(v,&format!("{path}/{}",esc(k)),out,depth+1,inputs)?;}return Ok(());}
    if !path.is_empty()&&shape_kind(shape).is_some(){out.push(Port{path:path.into(),shape:shape.clone()});}
    Ok(())
}
fn record_ports(shape:&Value,path:&str,out:&mut Vec<Port>,depth:u8,inputs:bool)->R<()>{
 if depth>120{return Err("E_RESOURCE: typed capability record roles".into());}
 if shape["kind"]=="supplied-by-upstream"||shape["optional"]==true||shape["nullable"]==true{return Ok(());}
 let Some(fields)=shape["fields"].as_object()else{return Ok(());};
 fn internal(s:&Value)->bool{s["kind"]=="supplied-by-upstream"||s["fields"].as_object().is_some_and(|f|f.values().any(internal))||s["variants"].as_array().is_some_and(|a|a.iter().any(internal))}
 // The step wrapper is runtime addressing, not a semantic field. Nested
 // named original record roles are real typed interfaces.
 if depth>=2&&!fields.is_empty()&&(!inputs||!internal(shape)){out.push(Port{path:path.into(),shape:shape.clone()});}
 for(k,v)in fields{record_ports(v,&format!("{path}/{}",esc(k)),out,depth+1,inputs)?;}Ok(())
}
fn parent_of(a:&str,b:&str)->bool{b.strip_prefix(a).is_some_and(|r|r.starts_with('/'))}
/// Called after the live native skill validator authenticates the complete
/// immutable capsule. Actual IO roles come directly from its derived shapes.
pub fn capability(id:&str,capsule:&Value)->R<Capability>{
    let body=&capsule["body"];let digest=st(capsule,"digest")?;
    if !hex(digest){return Err("E_INTEGRITY: retained skill digest".into());}
    let mut inputs=Vec::new();let mut input_records=Vec::new();let mut outputs=Vec::new();
    ports(&body["externalInputShape"],"",&mut inputs,0,true)?;
    ports(&body["outputShape"],"",&mut outputs,0,false)?;
    record_ports(&body["externalInputShape"],"",&mut input_records,0,true)?;record_ports(&body["outputShape"],"",&mut outputs,0,false)?;
    let mut explicit_container_ports=BTreeSet::new();let mut joint_output_ports=BTreeMap::new();
    // Derive the whole joint record and direct variable containers from
    // the already authenticated capsule, never from a guessed input alias.
    if body["links"].as_array().is_some_and(Vec::is_empty)&&body["externalEffectsAuthorized"]==false&&body["ambientCapabilitiesAllowed"]==false{
      if let Some([stage])=body["stages"].as_array().map(Vec::as_slice){
        let root=format!("/{}",esc(st(stage,"id")?));
        for path in stage["sourceInputPaths"].as_array().into_iter().flatten().filter_map(Value::as_str){let full=format!("{root}{path}");if inputs.iter().chain(&input_records).any(|p|p.path==full&&matches!(p.shape["kind"].as_str(),Some("array"|"record"))){explicit_container_ports.insert(full);}}
        if let Some(shape)=body["outputShape"]["fields"].get(st(stage,"id")?){if let Some(fields)=shape["fields"].as_object().filter(|f|f.len()>1){let names=fields.keys().cloned().collect::<Vec<_>>();joint_output_ports.insert(root.clone(),(shape.clone(),names));}}
      }
    }
    let purpose=body["originalObjective"].as_str().or_else(||body["objective"].as_str()).map(str::to_owned).unwrap_or_else(||body["stages"].as_array().into_iter().flatten().filter_map(|s|s["sourceObjective"].as_str()).collect::<Vec<_>>().join("; "));
    Ok(Capability{id:id.into(),digest:digest.into(),title:body["name"].as_str().unwrap_or(id).to_owned(),purpose,inputs,input_records,outputs,explicit_container_ports,joint_output_ports})
}
#[derive(Clone)]
struct Evidence{source:String,kind:String,scope:String,sha:String,upstream:BTreeSet<String>,path:String,root_array_role:Option<String>,explicit_root_selection:bool,acoustic_lineage:Option<Value>,value:Value}
fn flatten(source:&Evidence,v:&Value,path:&str,out:&mut Vec<Evidence>,depth:u8,budget:&mut usize)->R<()>{
    if depth>120{return Err("E_RESOURCE: observed source field nesting".into());}
    if !path.is_empty(){let extent=v.to_string().len().saturating_add(path.len()).saturating_add(256).saturating_mul(2);if extent>*budget{return Err("E_RESOURCE: exact observed role projection requires renewed memory reservation".into());}*budget-=extent;let mut e=source.clone();e.path=path.into();e.value=v.clone();out.push(e);}
    if let Some(m)=v.as_object(){for(k,v)in m{flatten(source,v,&format!("{path}/{}",esc(k)),out,depth+1,budget)?;}}
    Ok(())
}
fn evidence(q:&Value,c:&AtomicBool)->R<Vec<Evidence>>{
    let mut out=Vec::new();let mut seen=BTreeSet::new();let mut budget=q["grant"]["memoryBytes"].as_u64().unwrap_or(128<<20).min(usize::MAX as u64)as usize/3;
    for x in q["sourceObservations"].as_array().into_iter().flatten(){
        stop(c)?;let id=st(x,"sourceId")?;let kind=st(x,"sourceKind")?;let scope=st(x,"sourceScopeDigest")?;
        let raw=st(x,"sourceJson")?;let digest=st(x,"sourceSha256")?;
        if !seen.insert(id)||!hex(scope)||!hex(digest)||sha(raw)!=digest||
            !matches!(kind,"reviewed-original-document"|"reviewed-original-visual-observation"|"reviewed-original-acoustic-observation"|"reviewed-repository-observation"|"reviewed-connector-observation"|"reviewed-partner-outcome-observation"|"reviewed-laboratory-observation"|"reviewed-actual-source-experience"|"reviewed-actual-compiler-revision-experience")
            ||x["externalEffectsAuthorized"]!=false||x["originalSourceSelected"]!=true{
            return Err("E_SCOPE: exact separately selected structured original source evidence".into());
        }
        if kind=="reviewed-actual-compiler-revision-experience"||x["originalSourceOperatorOnly"]==true{
            if kind!="reviewed-actual-compiler-revision-experience"||x["originalSourceOperatorOnly"]!=true||x["actualPairedCompilerRevisionEvidenceRevalidated"]!=true{return Err("E_SCOPE: exact authenticated original revision operator required".into());}
            continue; // historical source transformation is not current task data
        }
        let doc:Value=serde_json::from_str(raw).map_err(|_|"E_TYPE: original structured evidence document")?;
        if !doc.is_object()&&!doc.is_array(){return Err("E_TYPE: original structured source object or array".into());}
        let acoustic=kind==super::source_acoustic_workflow_fields::KIND;if acoustic&&super::source_acoustic_workflow_fields::checked(x,&doc).is_none(){return Err("E_SCOPE: exact selected current acoustic measurement fields and original lineage required".into());}
        // A selected original interface definition describes possible future
        // observations. It is not itself an observation of its response fields.
        if doc["openapi"].is_string()&&doc["paths"].is_object(){continue;}
        let upstream=x["originalIndependentWitnessSha256s"].as_array().into_iter().flatten().map(|p|p.as_str().filter(|p|hex(p)).map(str::to_owned).ok_or("E_SCOPE: original goal source upstream witness pin")).collect::<Result<BTreeSet<_>,_>>()?;
        if kind=="reviewed-actual-source-experience"&&(x["actualPairedWorkerExecutionEvidenceRevalidated"]!=true||x["independentOutcomeEvidenceEstablished"]!=true||upstream.is_empty()){return Err("E_SCOPE: actual original source execution experience required".into());}
        let source=Evidence{source:id.into(),kind:kind.into(),scope:scope.into(),sha:digest.into(),upstream,path:String::new(),root_array_role:None,explicit_root_selection:false,acoustic_lineage:None,value:Value::Null};
        if let Some(paths)=x.get("selectedPointers"){
            let paths=paths.as_array().filter(|v|!v.is_empty()).ok_or("E_SCOPE: exact selected source field pointers")?;
            let mut selected=BTreeSet::new();
            for path in paths{
                let p=path.as_str().filter(|p|p.is_empty()||p.starts_with('/')).ok_or("E_TYPE: selected source field pointer")?;
                if !selected.insert(p){return Err("E_SCOPE: duplicate selected source field pointer".into());}
                let value=doc.pointer(p).ok_or("E_EVIDENCE: selected field absent from original bytes")?;
                if p.is_empty(){
                    let labels=q["sourceScopes"].as_array().into_iter().flatten().filter(|s|s["sourceId"]==id&&s["scopeDigest"]==scope&&s["sourceKind"]==kind&&s["ownerSelected"]==true&&s["externalEffectsAuthorized"]==false).filter_map(|s|s["name"].as_str()).filter(|s|!canon(s).is_empty()).collect::<BTreeSet<_>>();
                    if labels.len()==1{let extent=raw.len().saturating_mul(2);if extent>budget{return Err("E_RESOURCE: exact selected original root observation requires renewed memory reservation".into());}budget-=extent;let mut e=source.clone();e.value=value.clone();e.root_array_role=labels.first().map(|s|(*s).to_owned());e.explicit_root_selection=true;out.push(e);}
                }
                if acoustic{let mut measured=source.clone();measured.acoustic_lineage=Some(json!({"actualOriginalReviewedSourceSha256":x["actualOriginalReviewedSourceSha256"],"actualExactOriginalMeasurementFieldLineage":doc["actualExactOriginalMeasurementFieldLineage"][p]}));flatten(&measured,value,p,&mut out,0,&mut budget)?;}else{flatten(&source,value,p,&mut out,0,&mut budget)?;}
            }
        }else if doc.is_array(){
            // The empty pointer is the exact original array, not a synthetic
            // wrapper. Bind it only through an explicitly selected source's
            // exact label, never a guessed collection role.
            let labels=q["sourceScopes"].as_array().into_iter().flatten().filter(|s|s["sourceId"]==id&&s["scopeDigest"]==scope&&s["sourceKind"]==kind&&s["ownerSelected"]==true&&s["externalEffectsAuthorized"]==false).filter_map(|s|s["name"].as_str()).filter(|s|!canon(s).is_empty()).collect::<BTreeSet<_>>();
            if labels.len()==1{let extent=raw.len().saturating_mul(2);if extent>budget{return Err("E_RESOURCE: selected original array role requires renewed memory reservation".into());}budget-=extent;let mut e=source;e.value=doc;e.root_array_role=labels.first().map(|s|(*s).to_owned());out.push(e);}
        }else{flatten(&source,&doc,"",&mut out,0,&mut budget)?;}
    }
    Ok(out)
}
pub fn named_role(a:&str,b:&str)->bool{!canon(&leaf(a)).is_empty()&&canon(&leaf(a))==canon(&leaf(b))}
fn set_path(v:&mut Value,path:&str,x:Value)->R<()>{
    let p=parts(path);if p.is_empty(){return Err("E_TYPE: named original input port required".into());}
    let mut at=v;
    for k in &p[..p.len()-1]{
        let m=at.as_object_mut().ok_or("E_TYPE: input parent path collision")?;
        at=m.entry(k.clone()).or_insert_with(||json!({}));
    }
    let m=at.as_object_mut().ok_or("E_TYPE: input path collision")?;
    if m.insert(p.last().unwrap().clone(),x).is_some(){return Err("E_SCOPE: duplicate input producer".into());}
    Ok(())
}
fn ev_ref(e:&Evidence)->Value{let mut reference=json!({"sourceId":e.source,"sourceKind":e.kind,"sourceScopeDigest":e.scope,
    "sourceSha256":e.sha,"originalIndependentWitnessSha256s":e.upstream,"originalPointer":e.path,"exactRootArrayRole":e.root_array_role,"observedValueSha256":sha(&e.value.to_string()),"exactSourceBytesVerified":true,"externalTruthEstablished":false});if e.explicit_root_selection{reference["actualExplicitlySelectedWholeOriginalRoot"]=json!(true);}if let Some(lineage)=&e.acoustic_lineage{reference["actualAcousticMeasurementOriginalLineage"]=lineage.clone();reference["actualMeasurementSourceProjectionNotOriginalFullBytes"]=json!(true);}reference}
#[derive(Clone,Default,serde::Serialize,serde::Deserialize)]
struct Plan{nodes:BTreeMap<usize,Value>,order:Vec<usize>,links:Vec<Value>,bindings:Vec<Value>,missing:Vec<Value>,decisions:Vec<Value>}
/// A live search checkpoint stores exact binding receipts and input digests,
/// not a previous invocation's concrete input values. All node inputs are
/// reconstructed from selected original bytes / the immutable owner literal
/// on every resume, before a subproblem may be reused.
fn portable_plan(plan:&Plan)->Plan{let mut p=plan.clone();for n in p.nodes.values_mut(){if let Some(row)=n.as_object_mut(){if let Some(input)=row.remove("inputs"){row.insert("actualOriginalInputPin".into(),json!(sha(&input.to_string())));}}}p}
fn reopen_plan(mut p:Plan,caps:&[Capability],ev:&[Evidence],inputs:&Value)->R<Plan>{
 let ids=p.nodes.keys().copied().collect::<BTreeSet<_>>();if p.order.iter().copied().collect::<BTreeSet<_>>()!=ids||p.order.len()!=ids.len(){return Err("E_INTEGRITY: renewable native graph order changed".into());}
 for(ix,n)in &mut p.nodes{let cap=caps.get(*ix).ok_or("E_SCOPE: renewable search capability retired")?;let id=format!("discovered-{}",ix+1);if n["id"]!=id||n["capabilityId"]!=cap.id||n["capabilityDigest"]!=cap.digest||n["kind"]!="native"{return Err("E_SCOPE: original renewable search native node changed".into());}
  let Some(expected)=n["actualOriginalInputPin"].as_str().map(str::to_owned).or_else(||n.get("inputs").map(|v|sha(&v.to_string())))else{return Err("E_INTEGRITY: renewable search exact input pin missing".into());};let mut actual=json!({});
  for b in p.bindings.iter().filter(|b|b["node"]==id){let path=b["inputPath"].as_str().ok_or("E_INTEGRITY: renewable search role path")?;let port=cap.inputs.iter().chain(&cap.input_records).find(|r|r.path==path).ok_or("E_SCOPE: renewable search role no longer present")?;
   let value=match b["kind"].as_str(){Some("exact-observed-source-field")=>{let source=&b["source"];let matches=ev.iter().filter(|e|ev_ref(e)==*source).collect::<Vec<_>>();let [e]=matches.as_slice()else{return Err("E_SCOPE: renewable search selected original source unavailable or ambiguous".into());};if let Some(k)=b["corroboratingExplicitInput"].as_str(){if inputs.get(k)!=Some(&e.value){return Err("E_SCOPE: original owner literal no longer corroborates input".into());}}e.value.clone()},Some("explicit-owner-input")=>{let k=b["inputKey"].as_str().ok_or("E_SCOPE: renewable search original owner input key")?;let v=inputs.get(k).ok_or("E_SCOPE: renewable search original owner input missing")?;if b["valueSha256"]!=sha(&v.to_string()){return Err("E_SCOPE: renewable search owner input changed".into());}v.clone()},_=>return Err("E_INTEGRITY: renewable search original binding kind".into())};
   if b["kind"]=="explicit-owner-input"{if !accepts_explicit(cap,port,&value)||(b["actualExplicitUnobservedContainerOperandCandidate"]==true)!=explicit_container_candidate(cap,port,&value){return Err("E_TYPE: renewable exact owner container input changed".into());}}else if !accepts(&value,&port.shape,0){return Err("E_TYPE: renewable search input no longer conforms".into());}set_path(&mut actual,path,value)?;
  }
  if expected!=sha(&actual.to_string()){return Err("E_INTEGRITY: renewable search input reconstruction differs".into());}if let Some(o)=n.as_object_mut(){o.remove("actualOriginalInputPin");o.insert("inputs".into(),actual);}
 }
 Ok(p)
}
fn plan_identity(p:&Plan,additional_inputs:&Value)->String{
 let ordered=|rows:&[Value]|{let mut pins=rows.iter().map(Value::to_string).collect::<Vec<_>>();pins.sort();pins};
 sha(&json!({"nodes":p.nodes,"links":ordered(&p.links),"bindings":ordered(&p.bindings),"missing":ordered(&p.missing),"currentInputs":additional_inputs}).to_string())
}
fn exact_goal_closure(cap:&Capability,port:&Port,p:&Plan)->String{
 sha(&json!([cap.digest,port.path,plan_identity(p,&Value::Null)]).to_string())
}
fn trim_joint_states(states:&mut Vec<(Plan,Value)>,memory:usize)->bool{
 let mut seen=BTreeSet::new();states.retain(|(plan,input)|seen.insert(plan_identity(plan,input)));
 states.sort_by_cached_key(|(plan,input)|(plan.missing.len(),plan.nodes.len(),plan_identity(plan,input)));
 let mut used=0usize;let before=states.len();states.retain(|(plan,input)|{let bytes=serde_json::to_vec(plan).map_or(usize::MAX,|x|x.len()).saturating_add(input.to_string().len()).saturating_mul(2);if bytes>memory.saturating_sub(used){false}else{used+=bytes;true}});before!=states.len()
}
/// Exact current source names in native original argument spans can
/// disambiguate equally named typed fields from different reviewed sources.
/// Source association is not a claim that two physical entities are equal.
#[derive(Clone)]
struct SourceRoleLink{source:String,scope:String,text:String,oblique:bool,witness:Value}
fn exact_label_tokens(s:&str)->Vec<String>{
 let mut out=String::new();for c in s.chars(){if c.is_alphanumeric(){out.extend(c.to_lowercase());}else{out.push(' ');}}out.split_whitespace().map(str::to_owned).collect()
}
fn source_role_links(q:&Value,clauses:&BTreeSet<u64>)->Vec<SourceRoleLink>{
 let contract=&q["nativeObjectiveAnalysis"]["sourceObligationContract"];let Some(objective)=q["objective"].as_str()else{return vec![];};
 if clauses.is_empty()||contract["originalObjective"]!=objective||contract["originalSha256"]!=sha(objective){return vec![];}
 let mut out=Vec::new();let mut seen=BTreeSet::new();
 for scope in q["sourceScopes"].as_array().into_iter().flatten(){
    if scope["ownerSelected"]!=true||scope["externalEffectsAuthorized"]!=false{continue;}
    let (Some(source),Some(pin),Some(label))=(scope["sourceId"].as_str(),scope["scopeDigest"].as_str().filter(|v|hex(v)),scope["name"].as_str())else{continue;};
    let tokens=exact_label_tokens(label);if tokens.is_empty()||!tokens.iter().any(|t|t.chars().count()>1){continue;}
    // Use a full exact source label; splitting a name into loose keyword
    // overlap cannot distinguish two selected sources with the same nouns.
    for row in contract["candidateObligations"].as_array().into_iter().flatten().filter(|r|r["clauseId"].as_u64().is_some_and(|id|clauses.contains(&id))){
       for role in row["originalArgumentRoles"].as_array().into_iter().flatten(){
          let Some(a)=role["originalSpan"][0].as_u64().and_then(|v|usize::try_from(v).ok())else{continue;};let Some(b)=role["originalSpan"][1].as_u64().and_then(|v|usize::try_from(v).ok())else{continue;};
          let Some(raw)=objective.get(a..b).filter(|v|role["originalText"]==*v)else{continue;};let terms=exact_label_tokens(raw);
          if !terms.windows(tokens.len()).any(|window|window==tokens.as_slice()){continue;}
          let key=(source.to_owned(),pin.to_owned(),a,b);if !seen.insert(key){continue;}
          out.push(SourceRoleLink{source:source.into(),scope:pin.into(),text:raw.into(),oblique:role["role"].as_str().is_some_and(|v|v.ends_with(":source"))||role["lexicalHypothesis"]["semanticRole"]=="source",witness:json!({"actualOriginalGoalClauseId":row["clauseId"],"actualOriginalArgumentRole":role["role"],"originalSpan":[a,b],"originalText":raw,"actualExactSelectedSourceLabel":label,"actualCurrentOriginalSourceId":source,"actualCurrentOriginalSourceScopeDigest":pin,"actualSourceMetadataLabelNotWorldEntityIdentity":true,"externalEffectsAuthorized":false})});
       }
    }
 }out
}
struct Search<'a>{caps:&'a [Capability],ev:&'a [Evidence],inputs:&'a Value,q:&'a Value,budget:usize,c:&'a AtomicBool,search_incomplete:bool,memory:usize,memory_limited:bool,memo:BTreeMap<String,Vec<Plan>>,memo_bytes:usize,
    prior_links:BTreeSet<(String,String,String,String)>,strategy_priority:BTreeMap<String,i64>,experience_priority:BTreeMap<String,i64>,experience_links:BTreeMap<(String,String,String,String),u64>,
    procedural_priors:procedural_context_learning::Priors,procedure_signatures:BTreeMap<String,Value>,role_knowledge:acquired_role_transfer::Knowledge,role_adapters:BTreeMap<usize,Vec<acquired_role_transfer::Adapter>>,target_clauses:BTreeSet<u64>,target_source_links:Vec<SourceRoleLink>}
impl<'a> Search<'a>{
    fn node_id(&self,ix:usize)->String{format!("discovered-{}",ix+1)}
    fn original_source_for_port(&self,port:&Port)->Option<(String,String,Value)>{
        let requested=terms(&leaf(&port.path));let explicit=self.target_source_links.iter().filter(|link|!requested.is_empty()&&requested.is_subset(&terms(&link.text))).collect::<Vec<_>>();
        let selected=if !explicit.is_empty(){explicit}else{
            // A sole independently source-role-tagged original source may constrain
            // the entire current clause. Multiple source mentions require a
            // specific role binding and are not resolved by result success.
            let roles=self.target_source_links.iter().map(|r|(&r.source,&r.scope)).collect::<BTreeSet<_>>();if roles.len()!=1||!self.target_source_links.iter().any(|r|r.oblique){return None;}self.target_source_links.iter().filter(|r|r.oblique).collect::<Vec<_>>()
        };
        let roots=selected.iter().map(|r|(&r.source,&r.scope)).collect::<BTreeSet<_>>();let (source,scope)=roots.first()?;if roots.len()!=1{return None;}
        Some((source.to_string(),scope.to_string(),json!({"actualOriginalClauseScopeIds":self.target_clauses,"actualRequestedTypedInputRole":port.path,"actualOriginalRoleWitnesses":selected.iter().map(|r|&r.witness).collect::<Vec<_>>(),"actualSelectedOriginalSourceId":source,"actualSelectedOriginalSourceScopeDigest":scope,"actualCurrentInputSourceBindingNotWorldTruth":true,"externalEffectsAuthorized":false})))
    }
    fn contextual_observed(&self,port:&Port)->(Vec<Evidence>,Option<Value>){
        let all=self.ev.iter().filter(|e|named_role(e.root_array_role.as_deref().unwrap_or(&e.path),&port.path)&&accepts(&e.value,&port.shape,0)).collect::<Vec<_>>();
        if let Some((source,scope,mut proof))=self.original_source_for_port(port){
            proof["actualSeparatelyScopedFieldAlternatives"]=json!(all.iter().filter(|e|e.source!=source||e.scope!=scope).map(|e|ev_ref(e)).collect::<Vec<_>>());
            let current=all.into_iter().filter(|e|e.source==source&&e.scope==scope).cloned().collect();(current,Some(proof))
        }else{(all.into_iter().cloned().collect(),None)}
    }

    /// Prior independently compared procedural context can order viable
    /// producer alternatives, but it never replaces their exact semantic
    /// role match or native type check.
    fn learned_edge_order(&self,from:usize,output:&Port,to:usize,input:&Port)->i64{
        if !self.procedural_priors.has_edge_laws(){return 0;}
        let producer=&self.caps[from];let consumer=&self.caps[to];
        let(Some(a),Some(b),Some(out),Some(required))=(self.procedure_signatures.get(&producer.digest),self.procedure_signatures.get(&consumer.digest),procedural_context_learning::anonymous_shape(&output.shape,0),procedural_context_learning::anonymous_shape(&input.shape,0))else{return 0;};
        let features=procedural_context_learning::edge_features(a,b,&out,&required,producer.digest==consumer.digest);
        self.procedural_priors.edge_score(&features)
    }
    fn learned_closure_order(&self,p:&Plan,target:usize)->i64{
        if self.procedural_priors.is_empty(){return 0;}
        let Some(nodes)=p.nodes.iter().map(|(&ix,n)|{
            let digest=n["capabilityDigest"].as_str()?;let signature=self.procedure_signatures.get(digest)?;
            Some(json!({"role":ix,"mechanismSignature":signature,"observedMechanismDigest":digest,"terminalGoalRole":ix==target}))
        }).collect::<Option<Vec<_>>>()else{return 0;};
        let roles=p.nodes.iter().filter_map(|(&ix,n)|Some((n["id"].as_str()?,ix))).collect::<BTreeMap<_,_>>();
        let Some(topology)=p.links.iter().map(|e|{
            let from=*roles.get(e["fromNode"].as_str()?)?;let to=*roles.get(e["toNode"].as_str()?)?;
            let output=self.caps[from].outputs.iter().find(|r|e["fromPath"]==r.path)?;
            let input=self.caps[to].inputs.iter().chain(&self.caps[to].input_records).find(|r|e["toPath"]==r.path)?;
            Some(json!({"producerRole":from,"consumerRole":to,"producerOutputShape":procedural_context_learning::anonymous_shape(&output.shape,0)?,"consumerInputShape":procedural_context_learning::anonymous_shape(&input.shape,0)?}))
        }).collect::<Option<Vec<_>>>()else{return 0;};
        self.procedural_priors.graph_score(&json!(nodes),&json!(topology))
    }
    fn ordinary_scope_preference(&self,p:&Plan,target:usize,path:&str)->Value{
        let mut roles=Vec::new();let mut values=BTreeMap::<String,Value>::new();for b in &p.bindings{let Some(node)=p.nodes.values().find(|n|n["id"]==b["node"])else{return Value::Null;};let Some(port)=b["inputPath"].as_str()else{return Value::Null;};let Some(value)=node["inputs"].pointer(port)else{return Value::Null;};let role=if b["kind"]=="exact-observed-source-field"{leaf(b["source"]["originalPointer"].as_str().filter(|p|!p.is_empty()).unwrap_or(port))}else if b["kind"]=="explicit-owner-input"{leaf(b["inputKey"].as_str().unwrap_or(port))}else{return Value::Null;};if values.insert(role.clone(),value.clone()).is_some(){return Value::Null;}roles.push(json!({"node":b["node"],"inputPath":port,"logicalRole":role}));}
        let Some(node)=p.nodes.get(&target)else{return Value::Null;};let recipe=json!({"nodes":p.nodes.values().map(|n|json!({"id":n["id"],"capsuleDigest":n["capabilityDigest"]})).collect::<Vec<_>>(),"links":p.links,"inputRoles":roles,"selectedNode":node["id"],"selectedOutputPath":path});let current=self.ev.iter().flat_map(|e|std::iter::once(e.sha.clone()).chain(e.upstream.iter().cloned())).collect::<BTreeSet<_>>();super::workspace::ordinary_goal_outcome::scoped_priority(&self.q["actualContinualExperienceMemory"],&recipe,&json!(values),&current)
    }
    fn acquisition(&self,port:&Port)->Vec<Value>{
        let role=terms(&leaf(&port.path));let mut ranked=Vec::new();
        for s in self.q["sourceScopes"].as_array().into_iter().flatten(){
            if s["externalEffectsAuthorized"]!=false||s["ownerSelected"]!=true||!s["scopeDigest"].as_str().is_some_and(hex){continue;}
            let k=s["sourceKind"].as_str().unwrap_or("");
            if !matches!(k,"reviewed-original-document"|"reviewed-original-visual-observation"|"reviewed-original-acoustic-observation"|"reviewed-repository-observation"|"reviewed-connector-observation"|"reviewed-partner-outcome-observation"|"reviewed-laboratory-observation"|"reviewed-actual-source-experience"){continue;}
            let scores=terms(&format!("{} {}",s["name"].as_str().unwrap_or(""),s["description"].as_str().unwrap_or("")));
            let score=overlap(&role,&scores);
            ranked.push((score,json!({"candidateKind":"reviewed-original-source","sourceId":s["sourceId"],"sourceKind":k,"scopeDigest":s["scopeDigest"],
                "literalRelevanceTerms":score,"outputAvailabilityEstablished":false,"requiresSeparateOriginalSourceReview":true})));
        }
        for d in self.q["readMechanisms"].as_array().into_iter().flatten(){
            if d["externalEffectsAuthorized"]!=false||!d["revision"].as_str().is_some_and(hex){continue;}
            if d["access"]=="reviewed-action"&&d["typedContract"].is_object(){
                if let Ok(choices)=super::partner_tool_intelligence::output_candidates(d,&leaf(&port.path),&port.shape){
                    for candidate in choices{ranked.push((usize::MAX,candidate));}
                }
                continue; // never reclassify partner actions as authorized reads
            }
            if !matches!(d["access"].as_str(),Some("local-read"|"public-source-read")){continue;}
            let ts=terms(&format!("{} {}",d["title"].as_str().unwrap_or(""),d["description"].as_str().unwrap_or("")));
            let score=overlap(&role,&ts);if score==0{continue;}
            ranked.push((score,json!({"candidateKind":"described-read-mechanism","capabilityId":d["id"],"revision":d["revision"],
                "requiredArguments":d["inputSchema"]["required"],"literalRelevanceTerms":score,"outputAvailabilityEstablished":false,
                "requiresSeparateConcreteReadApproval":true})));
        }
        ranked.sort_by(|a,b|b.0.cmp(&a.0));
        ranked.into_iter().map(|(_,x)|x).collect()
    }
    fn missing(&self,ix:usize,port:&Port,reason:&str,alternatives:Vec<Value>)->Value{
        let label=leaf(&port.path);
        json!({"node":self.node_id(ix),"inputPath":port.path,"logicalRole":label,"requiredShape":port.shape,"reason":reason,
            "acquisitionObjective":format!("Obtain the original observed {label} for the requested objective; identify its exact source, field pointer and scope, and establish that its value conforms to the required typed role."),
            "acquisitionCandidates":self.acquisition(port),"alternativeProducers":alternatives,
            "evaluationObligation":{"requireOriginalSourceWitness":true,"requiredShape":port.shape,"doNotInventExpectedValue":true},
            "newEffectsAuthorized":false})
    }
    fn resolve(&mut self,ix:usize,p:Plan,active:&mut BTreeSet<usize>)->R<Vec<Plan>>{
        let key=sha(&json!([ix,active,&self.target_clauses,p]).to_string());if let Some(value)=self.memo.get(&key){return Ok(value.clone());}
        let previous=self.search_incomplete;self.search_incomplete=false;
        let result=self.resolve_inner(ix,p,active);let incomplete=self.search_incomplete;self.search_incomplete|=previous;
        if !incomplete&&!self.memory_limited{if let Ok(rows)=&result{let bytes=serde_json::to_vec(rows).map_or(usize::MAX,|x|x.len()).saturating_mul(2).saturating_add(128);if bytes<=self.memory.saturating_sub(self.memo_bytes)/3{self.memo_bytes+=bytes;self.memo.insert(key,rows.clone());}}}
        result
    }
    fn trim_states(&mut self,states:&mut Vec<(Plan,Value)>){if trim_joint_states(states,self.memory/4){self.memory_limited=true;self.search_incomplete=true;}}
    fn resolve_inner(&mut self,ix:usize,mut p:Plan,active:&mut BTreeSet<usize>)->R<Vec<Plan>>{
        stop(self.c)?;if self.budget==0{self.search_incomplete=true;return Ok(vec![]);}self.budget-=1;
        if p.nodes.contains_key(&ix){return Ok(vec![p]);}
        if active.contains(&ix){return Ok(vec![]);}active.insert(ix);
        let cap=self.caps[ix].clone();
        // Preserve the actual named record as a single typed interface
        // whenever an original evidence field or producer explicitly has
        // that role. Do not mix same-named children from distinct records.
        // Fall back to the existing leaf interfaces only when no whole
        // record correspondence is available.
        let mut grouped=Vec::<Port>::new();
        for r in &cap.input_records{
            if grouped.iter().any(|g|parent_of(&g.path,&r.path)){continue;}
            let whole_supplied=self.inputs.as_object().into_iter().flatten().any(|(k,_)|k.as_str()==r.path.as_str()||canon(k)==canon(&leaf(&r.path)));
            let child_supplied=cap.inputs.iter().filter(|p|parent_of(&r.path,&p.path)).any(|p|self.inputs.as_object().into_iter().flatten().any(|(k,_)|k.as_str()==p.path.as_str()||canon(k)==canon(&leaf(&p.path))));
            let observed=!self.contextual_observed(r).0.is_empty();
            let producer=self.caps.iter().enumerate().any(|(j,cap)|!active.contains(&j)&&cap.outputs.iter().any(|o|named_role(&o.path,&r.path)&&compatible(&o.shape,&r.shape,0)));
            if whole_supplied&&child_supplied{
                p.missing.push(self.missing(ix,r,"explicit owner whole-record and separate child inputs require exact correspondence review",vec![]));grouped.push(r.clone());continue;
            }
            if whole_supplied||(!child_supplied&&(observed||producer)){grouped.push(r.clone());}
        }
        let ports=grouped.iter().filter(|r|!p.missing.iter().any(|m|m["node"]==self.node_id(ix)&&m["inputPath"]==r.path)).chain(cap.inputs.iter().filter(|p|!grouped.iter().any(|r|parent_of(&r.path,&p.path)))).cloned().collect::<Vec<_>>();
        // A state is an entire current dependency closure, not a local
        // choice for one input. Producer branches remain distinct until all
        // downstream roles can reuse their actual qualified outputs.
        let mut states=vec![(p.clone(),json!({}))];
        // An independently assessed original alternate schema can supply
        // a complete scoped adapter, not merely a guessed renamed field.
        // Compare its closure against ordinary exact-name binding; current
        // conflicts and alternate whole contexts remain distinct plans.
        let adapters=self.role_adapters.get(&ix).cloned().unwrap_or_default();
        for bundle in acquired_role_transfer::sources(&adapters,self.ev,self.c)?{
            if bundle.bindings.iter().any(|(role,e)|self.inputs.as_object().into_iter().flatten().any(|(k,v)|
                (k==&role.native_path||canon(k)==canon(&leaf(&role.native_path)))&&v!=&e.value)||self.original_source_for_port(&Port{path:role.native_path.clone(),shape:role.shape.clone()}).is_some_and(|(source,scope,_)|e.source!=source||e.scope!=scope)){continue;}
            if self.budget==0{self.search_incomplete=true;break;} self.budget-=1;
            let proof=acquired_role_transfer::proof(&bundle);let mut plan=p.clone();let mut inputs=json!({});
            for(role,e)in &bundle.bindings{
                set_path(&mut inputs,&role.native_path,e.value.clone())?;
                let mut record=json!({"node":self.node_id(ix),"inputPath":role.native_path,"kind":"exact-observed-source-field",
                    "source":ev_ref(e),"actualCompleteAcquiredRoleTransferDigest":proof["digest"],"actualCurrentAcquiredFieldRole":role.foreign});
                if let Some((_,_,scope))=self.original_source_for_port(&Port{path:role.native_path.clone(),shape:role.shape.clone()}){record["actualOriginalSourceRoleScopeSelection"]=scope;}plan.bindings.push(record);
            }
            plan.decisions.push(json!({"targetNode":self.node_id(ix),"basis":"independently observed complete alternate original source interface; current meaning requires review",
                "actualCompleteAcquiredRoleTransfer":proof}));
            states.push((plan,inputs));
        }
        // Independently qualified alternate source schemas can also be
        // produced by another native skill. Keep the complete acquired
        // correspondence as one dataflow alternative, not a series of
        // guessed single-name aliases. Current explicit/original input
        // evidence still takes precedence.
        for producer_index in 0..self.caps.len(){
            stop(self.c)?;if active.contains(&producer_index)||producer_index==ix{continue;}
            if self.budget==0{self.search_incomplete=true;break;} self.budget-=1;
            let producer=self.caps[producer_index].clone();
            let producer_adapters=self.role_adapters.get(&producer_index).cloned().unwrap_or_default();
            let bundles=acquired_role_transfer::producer_bundles(&adapters,&producer,&producer_adapters,self.q,self.c)?;
            for bundle in bundles{
                if bundle.bindings.iter().any(|(role,_)|
                    self.inputs.as_object().into_iter().flatten().any(|(k,_)|k==&role.native_path||canon(k)==canon(&leaf(&role.native_path)))||
                    self.ev.iter().any(|e|accepts(&e.value,&role.shape,0)&&(named_role(e.root_array_role.as_deref().unwrap_or(&e.path),&role.native_path)||leaf(&e.path)==role.foreign||role.foreign.starts_with('/')&&e.path.ends_with(&role.foreign))&&self.original_source_for_port(&Port{path:role.native_path.clone(),shape:role.shape.clone()}).is_none_or(|(source,scope,_)|e.source==source&&e.scope==scope))){continue;}
                if self.budget==0{self.search_incomplete=true;break;}self.budget-=1;
                let proof=acquired_role_transfer::producer_proof(&bundle);
                for mut plan in self.resolve(producer_index,p.clone(),&mut active.clone())?{
                    // The preceding pure source program is still only a
                    // proposed producer until its actual output is run.
                    for (role,port) in &bundle.bindings{
                        plan.links.push(json!({"fromNode":self.node_id(producer_index),"fromPath":port.path,"toNode":self.node_id(ix),"toPath":role.native_path,
                            "actualCompleteAcquiredRoleTransferDigest":proof["digest"],"actualCurrentAcquiredFieldRole":role.foreign}));
                    }
                    plan.decisions.push(json!({"targetNode":self.node_id(ix),"selectedProducer":producer.id,"basis":"separately independently qualified producer output and whole acquired alternate consumer interface; current meaning requires review",
                        "actualCompleteAcquiredRoleTransfer":proof}));
                    states.push((plan,json!({})));
                    if states.len()%32==0{self.trim_states(&mut states);}
                }
            }
        }
        self.trim_states(&mut states);
        for port in &ports{
            stop(self.c)?;let mut next_states=Vec::<(Plan,Value)>::new();
            // Source evidence and owner inputs remain first-class exact
            // bindings. Competing original values still require review.
            let supplied:Vec<_>=self.inputs.as_object().into_iter().flatten().filter(|(k,_)|
                *k==&port.path||canon(k)==canon(&leaf(&port.path))).map(|(k,v)|(k.clone(),v.clone())).collect();
            let (observed,source_scope_witness)=self.contextual_observed(port);
            let bad=supplied.iter().any(|(_,v)|!accepts_explicit(&cap,port,v));
            let conflict=supplied.len()>1||observed.len()>1||(!supplied.is_empty()&&!observed.is_empty()&&supplied[0].1!=observed[0].value);
            let mut candidates=Vec::new();
            if !bad&&!conflict&&supplied.is_empty()&&observed.is_empty(){for(j,producer)in self.caps.iter().enumerate(){if active.contains(&j){continue;}
                for output in &producer.outputs{if named_role(&output.path,&port.path)&&compatible(&output.shape,&port.shape,0){candidates.push((j,output.clone()));}}
            }}
            let prior=&self.prior_links;
            candidates.sort_by_cached_key(|(j,o)|(std::cmp::Reverse(prior.contains(&(self.caps[*j].digest.clone(),o.path.clone(),cap.digest.clone(),port.path.clone()))),std::cmp::Reverse(self.learned_edge_order(*j,o,ix,port)),std::cmp::Reverse(*self.experience_links.get(&(self.caps[*j].digest.clone(),o.path.clone(),cap.digest.clone(),port.path.clone())).unwrap_or(&0)),std::cmp::Reverse(*self.strategy_priority.get(&self.caps[*j].digest).unwrap_or(&0)),std::cmp::Reverse(*self.experience_priority.get(&self.caps[*j].digest).unwrap_or(&0))));
            for(mut plan,mut inputs)in states{
                // A source-qualified structural cut can bind the children
                // of a record that the ordinary exact-name branch binds as
                // one object. Keep these alternate complete closures
                // separate; never add a whole parent over acquired leaves.
                let covers=|path:&str|plan.bindings.iter().any(|b|b["node"]==self.node_id(ix)&&b["actualCompleteAcquiredRoleTransferDigest"].is_string()&&b["inputPath"].as_str().is_some_and(|p|p==path||parent_of(p,path)))||plan.links.iter().any(|b|b["toNode"]==self.node_id(ix)&&b["actualCompleteAcquiredRoleTransferDigest"].is_string()&&b["toPath"].as_str().is_some_and(|p|p==path||parent_of(p,path)));
                let descendants=cap.inputs.iter().filter(|r|parent_of(&port.path,&r.path)).collect::<Vec<_>>();
                if covers(&port.path)||!descendants.is_empty()&&descendants.iter().all(|r|covers(&r.path)){next_states.push((plan,inputs));continue;}
                if descendants.iter().any(|r|covers(&r.path)){plan.missing.push(self.missing(ix,port,"alternate source structural cut does not completely cover this original record; do not overwrite its independently bound child roles",vec![]));next_states.push((plan,inputs));continue;}
                if bad||conflict{
                    let reason=if bad{"explicit named owner input does not conform to the original typed role"}else{"ambiguous or conflicting exact named inputs"};
                    plan.missing.push(self.missing(ix,port,reason,observed.iter().map(|e|ev_ref(e)).collect()));next_states.push((plan,inputs));continue;
                }
                if let Some(e)=observed.first(){
                    set_path(&mut inputs,&port.path,e.value.clone())?;let mut binding=json!({"node":self.node_id(ix),"inputPath":port.path,"kind":"exact-observed-source-field","source":ev_ref(e)});
                    if let Some((key,_))=supplied.first(){binding["corroboratingExplicitInput"]=json!(key);}if let Some(w)=&source_scope_witness{binding["actualOriginalSourceRoleScopeSelection"]=w.clone();}plan.bindings.push(binding);next_states.push((plan,inputs));continue;
                }
                if let Some((key,value))=supplied.first(){
                    if let Some(scope)=&source_scope_witness{plan.missing.push(self.missing(ix,port,"explicit typed value is not evidence of the original specifically named source; acquire or independently revise that requirement",vec![scope.clone()]));next_states.push((plan,inputs));continue;}
                    set_path(&mut inputs,&port.path,(*value).clone())?;
                    plan.bindings.push(json!({"node":self.node_id(ix),"inputPath":port.path,"kind":"explicit-owner-input","inputKey":key,"valueSha256":sha(&value.to_string()),"actualExplicitUnobservedContainerOperandCandidate":explicit_container_candidate(&cap,port,value),"actualIndependentNativeInterfaceExpansionEstablished":false}));next_states.push((plan,inputs));continue;
                }
                let mut options=Vec::new();
                for(j,output)in &candidates{
                    for resolved in self.resolve(*j,plan.clone(),&mut active.clone())?{
                        let cost=(resolved.missing.len().saturating_sub(plan.missing.len()),resolved.nodes.len().saturating_sub(plan.nodes.len()));options.push((cost,*j,output.clone(),resolved));
                        if options.len()%32==0&&serde_json::to_vec(&options.iter().map(|(_,_,_,p)|p).collect::<Vec<_>>()).map_or(usize::MAX,|x|x.len())>self.memory/4{self.search_incomplete=true;self.memory_limited=true;break;}
                    }if self.memory_limited||self.budget==0{break;}
                }
                if options.is_empty(){plan.missing.push(self.missing(ix,port,if source_scope_witness.is_some(){"no established typed producer or original observation in the explicitly named current source scope"}else{"no established producer or original observation"},source_scope_witness.iter().cloned().collect()));next_states.push((plan,inputs));continue;}
                let alternatives=options.iter().map(|(cost,j,o,_)|json!({"capabilityId":self.caps[*j].id,"outputPath":o.path,"remainingEvidenceGaps":cost.0,"additionalNodes":cost.1,"priorActualExecutionRoleSeen":self.prior_links.contains(&(self.caps[*j].digest.clone(),o.path.clone(),cap.digest.clone(),port.path.clone())),"actualCurrentTypedProducerPathPriority":self.experience_links.get(&(self.caps[*j].digest.clone(),o.path.clone(),cap.digest.clone(),port.path.clone())).copied().unwrap_or(0)})).collect::<Vec<_>>();
                for(_,j,output,mut resolved)in options{
                    resolved.links.push(json!({"fromNode":self.node_id(j),"fromPath":output.path,"toNode":self.node_id(ix),"toPath":port.path}));
                    resolved.decisions.push(json!({"targetNode":self.node_id(ix),"inputPath":port.path,"selectedProducer":self.caps[j].id,"sourcePath":output.path,
                        "basis":"same exact named logical role and conforming guaranteed output shape; candidate whole dependency closure", "alternatives":alternatives}));
                    next_states.push((resolved,inputs.clone()));
                    if next_states.len()%32==0{self.trim_states(&mut next_states);}
                }
            }
            // Preserve a bounded frontier of distinct *whole* graphs;
            // truncation is surfaced instead of declaring uniqueness.
            self.trim_states(&mut next_states);states=next_states;
        }
        active.remove(&ix);
        let mut result=Vec::new();for(mut plan,inputs)in states{plan.nodes.insert(ix,json!({"id":self.node_id(ix),"capabilityId":cap.id,"capabilityDigest":cap.digest,"kind":"native","inputs":inputs}));plan.order.push(ix);result.push(plan);}Ok(result)
    }
}
fn target_scores(objective:&str,caps:&[Capability],analysis:&Value)->Vec<(usize,usize,Port,Value)>{
    let goal=terms(original_structured_literal_tail(objective).and_then(|(at,_)|objective.get(..at)).unwrap_or(objective));let mut out=Vec::new();
    for(i,cap)in caps.iter().enumerate(){
        let intent=terms(&format!("{} {}",cap.title,cap.purpose));
        let semantic=analysis["hypotheses"].as_array().into_iter().flatten().find(|h|h["capability"]==cap.id&&h["readyForReview"]==true&&h["executionAuthorized"]==false);
        let meaning_score=semantic.and_then(|h|h["clauseEvidence"].as_array()).into_iter().flatten().filter_map(|w|w["matchScore"].as_f64()).filter(|x|x.is_finite()&&*x>0.0).fold(0.0,f64::max);
        for (path,(shape,fields)) in &cap.joint_output_ports{
            let requested=fields.iter().map(|name|terms(name)).collect::<Vec<_>>();
            if requested.iter().all(|role|!role.is_empty()&&role.is_subset(&goal)){
                let all=requested.into_iter().flatten().collect::<BTreeSet<_>>();let support=overlap(&goal,&intent);let score=all.len().saturating_mul(12).saturating_add(32+support.min(8)*2)+(meaning_score.min(1.0)*8.0)as usize;
                out.push((score,i,Port{path:path.clone(),shape:shape.clone()},json!({"capabilityId":cap.id,"outputPath":path,"matchedOutputTerms":all,"matchedIntentTerms":goal.intersection(&intent).collect::<Vec<_>>(),"literalOutputRoleEstablished":true,"actualOriginalJointRequestedOutputRoles":fields,"actualSingleNativeExecutionProducesAllOriginalRequestedRoles":true,"sharedLanguageCapabilityWitness":semantic.map(|h|&h["clauseEvidence"]),"semanticEquivalenceEstablished":false})));}
        }
        for port in &cap.outputs{
            let output=terms(&leaf(&port.path));if output.is_empty(){continue;}
            let direct=overlap(&goal,&output);let support=overlap(&goal,&intent);
            let exact=output.is_subset(&goal);
            // Shared native language interpretation may identify a capability
            // under paraphrase, but cannot select one of several undocumented
            // output meanings without a literal role witness.
            if direct==0&&!(cap.outputs.len()==1&&meaning_score>0.3){continue;}
            let score=direct*12+support.min(8)*2+usize::from(exact)*20+(meaning_score.min(1.0)*8.0) as usize;
            out.push((score,i,port.clone(),json!({"capabilityId":cap.id,"outputPath":port.path,"matchedOutputTerms":goal.intersection(&output).collect::<Vec<_>>(),
                "matchedIntentTerms":goal.intersection(&intent).collect::<Vec<_>>(),"literalOutputRoleEstablished":exact,
                "sharedLanguageCapabilityWitness":semantic.map(|h|&h["clauseEvidence"]),"semanticEquivalenceEstablished":false})));
        }
    }
    out.sort_by(|a,b|b.0.cmp(&a.0).then_with(||caps[a.1].id.cmp(&caps[b.1].id)).then_with(||a.2.path.cmp(&b.2.path)));out
}
/// A separately acquired complete executable interface may name the
/// requested original output even when its native program uses a different
/// role vocabulary. This proposes a current target, not a standalone
/// synonym or any right to execute an unreviewed inferred interpretation.
fn target_scores_with_roles(objective:&str,caps:&[Capability],analysis:&Value,adapters:&BTreeMap<usize,Vec<acquired_role_transfer::Adapter>>)->Vec<(usize,usize,Port,Value)>{
 let mut out=target_scores(objective,caps,analysis);let goal=terms(original_structured_literal_tail(objective).and_then(|(at,_)|objective.get(..at)).unwrap_or(objective));
 for(i,cap)in caps.iter().enumerate(){let intent=terms(&format!("{} {}",cap.title,cap.purpose));
    let semantic=analysis["hypotheses"].as_array().into_iter().flatten().find(|h|h["capability"]==cap.id&&h["readyForReview"]==true&&h["executionAuthorized"]==false);
    for port in &cap.outputs{
      let mut matches=Vec::new();let mut names=BTreeSet::new();let mut role_terms=BTreeSet::new();
      for adapter in adapters.get(&i).into_iter().flatten(){let proof=&adapter.proof["body"];let mapped=acquired_role_transfer::role_map(proof);
        let Some(role)=mapped["actualIndependentOutputRole"].as_str()else{continue;};let label=terms(role);
        if proof["actualCurrentCapabilityDigest"]!=cap.digest||proof["actualCurrentNativeOutputRole"]!=leaf(&port.path)||label.is_empty()||!label.is_subset(&goal)||!compatible(&port.shape,&mapped["actualIndependentOutputShape"],0){continue;}
        names.insert(role.to_owned());role_terms.extend(label);matches.push(adapter.proof.clone());
      }
      if matches.is_empty(){continue;}let score=role_terms.len().saturating_mul(12).saturating_add(16+overlap(&goal,&intent).min(8)*2);
      if let Some((old,_,_,witness))=out.iter_mut().find(|(_,j,p,_)|*j==i&&p.path==port.path){
        if witness["literalOutputRoleEstablished"]==true{continue;}*old=(*old).max(score);witness["actualAcquiredOriginalOutputRoleTerms"]=json!(role_terms);witness["actualAcquiredOutputRoleAssociations"]=json!(matches);witness["actualCompetingAcquiredOutputRoleLabels"]=json!(names);witness["actualOriginalOutputMeaningReviewRequired"]=json!(true);
      }else{out.push((score,i,port.clone(),json!({"capabilityId":cap.id,"outputPath":port.path,"matchedOutputTerms":[],"matchedIntentTerms":goal.intersection(&intent).collect::<Vec<_>>(),"literalOutputRoleEstablished":false,"sharedLanguageCapabilityWitness":semantic.map(|h|&h["clauseEvidence"]),"actualAcquiredOriginalOutputRoleTerms":role_terms,"actualAcquiredOutputRoleAssociations":matches,"actualCompetingAcquiredOutputRoleLabels":names,"actualOriginalOutputMeaningReviewRequired":true,"semanticEquivalenceEstablished":false})));}
    }
 }out.sort_by(|a,b|b.0.cmp(&a.0).then_with(||caps[a.1].id.cmp(&caps[b.1].id)).then_with(||a.2.path.cmp(&b.2.path)));out
}
/// Literal relevance can rank retrieval, but it cannot permanently prune
/// a different implementation of the exact same current native source
/// output role. The shared clause witness and mutually compatible typed
/// role constrain this expansion; algorithm equivalence still requires an
/// independent comparison before choosing between complete alternatives.
fn qualified_target_clause(w:&Value)->BTreeSet<String>{
 w["sharedLanguageCapabilityWitness"].as_array().into_iter().flatten().filter_map(|r|{
    let clause=r.get("clause")?;if clause.is_null(){return None;}Some(clause.to_string())
 }).collect()
}
fn same_original_target_class(a:&Port,aw:&Value,b:&Port,bw:&Value)->bool{
 if aw["literalOutputRoleEstablished"]!=true||bw["literalOutputRoleEstablished"]!=true||!named_role(&a.path,&b.path)||!compatible(&a.shape,&b.shape,0)||!compatible(&b.shape,&a.shape,0){return false;}
 let left=qualified_target_clause(aw);let right=qualified_target_clause(bw);!left.is_empty()&&left==right
}
fn expand_exact_target_class(mut targets:Vec<(usize,usize,Port,Value)>)->Vec<(usize,usize,Port,Value)>{
 let Some(top)=targets.first().map(|t|t.0)else{return targets;};
 let original=targets.iter().take_while(|t|t.0==top).map(|t|(t.2.clone(),t.3.clone())).collect::<Vec<_>>();
 for(score,_,port,witness)in &mut targets{if *score==top{continue;}if original.iter().any(|(p,w)|same_original_target_class(p,w,port,witness)){
    witness["actualOriginalUnnormalizedIntentScore"]=json!(*score);witness["actualAlternativeRetainedByExactSourceRoleAndClause"]=json!(true);witness["actualAlgorithmEquivalenceNotYetEstablished"]=json!(true);*score=top;
 }}
 // This is an exact current typed meaning cohort, not a learned or cheap
 // mechanism substituting an unrelated lower semantic score.
 targets.sort_by_key(|t|std::cmp::Reverse(t.0));targets
}
/// Extract independently requested original primary clauses. Every
/// separately stated outcome must remain represented; a selected output
/// for the first clause cannot replace all later owner goals.
fn independent_goal_scopes(objective:&str,analysis:&Value,caps:&[Capability],adapters:&BTreeMap<usize,Vec<acquired_role_transfer::Adapter>>)->Option<(Vec<Value>,Vec<(usize,usize,Port,Value)>)>{
 let contract=&analysis["sourceObligationContract"];
 if contract["originalObjective"]!=objective||contract["originalSha256"]!=sha(objective){return None;}
 let rows=contract["candidateObligations"].as_array()?;
 let requested=control_language_structure::discourse::requested_content_clauses(contract);
 let primary=|r:&Value|{let mut current=r;let mut seen=BTreeSet::new();loop{
    if current["predictedParent"].as_u64()==Some(0)||current["parentRelation"]=="root"{return true;}
    if !matches!(current["parentRelation"].as_str(),Some("conj"|"parataxis")){return false;}
    let Some(parent)=current["predictedParent"].as_u64()else{return false;};if !seen.insert(parent){return false;}
    let Some(next)=rows.iter().find(|r|r["clauseId"].as_u64()==Some(parent)&&r["sentence"]==current["sentence"])else{return false;};current=next;
 }};
 let original=requested.iter().filter(|r|primary(r)&&r["negativeDirectiveSignal"]!=true).collect::<Vec<_>>();
 if original.len()<2{return None;}
 // A multi-field result produced by one native stage is one coherent
 // solution of several source demands, not separate invocations. Only
 // coalesce when every independently requested clause has its own
 // source capability predicate or exact requested result-role witness.
 // The ordinary source audit still checks all original modifiers.
 let joint=target_scores_with_roles(objective,caps,analysis,adapters).into_iter().filter(|r|r.3["actualOriginalJointRequestedOutputRoles"].is_array()).collect::<Vec<_>>();
 if let [(_,ix,_,w)]=joint.as_slice(){let output=w["matchedOutputTerms"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>();let intent=w["matchedIntentTerms"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>();let semantic=w["sharedLanguageCapabilityWitness"].as_array().into_iter().flatten().filter_map(|v|v["clause"].as_u64()).collect::<BTreeSet<_>>();let inputs=caps[*ix].inputs.iter().flat_map(|port|terms(&leaf(&port.path))).collect::<BTreeSet<_>>();
    if original.iter().all(|r|{let predicate=terms(r["originalPredicate"].as_str().unwrap_or(""));r["clauseId"].as_u64().is_some_and(|id|semantic.contains(&id))||!predicate.is_disjoint(&output)||(!predicate.is_empty()&&predicate.is_subset(&intent)&&r["originalArgumentRoles"].as_array().into_iter().flatten().any(|arg|!terms(arg["originalText"].as_str().unwrap_or("")).is_disjoint(&inputs)))} ){return None;}
 }
 let mut scopes=vec![];let mut targets=vec![];
 for row in original{
    let id=sha(&json!([objective,row["clauseId"],row["sentence"],row["predicateSpan"]]).to_string());
    let bounds=|v:&Value|->Option<[usize;2]>{let a=usize::try_from(v[0].as_u64()?).ok()?;let b=usize::try_from(v[1].as_u64()?).ok()?;(a<b&&objective.get(a..b).is_some()).then_some([a,b])};
    let mut spans=row["sourceSpans"].as_array().into_iter().flatten().filter_map(|v|bounds(v)).collect::<Vec<_>>();if let Some(span)=bounds(&row["predicateSpan"]){spans.push(span);}
    let exact=spans.iter().map(|p|p[0]).min().zip(spans.iter().map(|p|p[1]).max()).and_then(|(a,b)|objective.get(a..b).map(|text|([a,b],text)));
    let Some((span,raw))=exact else{scopes.push(json!({"scopeId":id,"originalClauseId":row["clauseId"],"actualExactOriginalScopeUnavailable":true}));continue;};
    let mut options=target_scores_with_roles(raw,caps,analysis,adapters);options.retain(|(_,_,p,w)|{
       let output=if w["actualOriginalJointRequestedOutputRoles"].is_array(){w["matchedOutputTerms"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect()}else if w["literalOutputRoleEstablished"]==true{terms(&leaf(&p.path))}else{w["actualAcquiredOriginalOutputRoleTerms"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect()};!output.is_empty()&&if w["actualOriginalJointRequestedOutputRoles"].is_array(){let scoped=row["originalArgumentRoles"].as_array().into_iter().flatten().filter(|r|r["role"].as_str().is_some_and(|v|matches!(v,"obj"|"iobj"|"object"|"nsubj:pass"|"obl"|"xcomp"|"ccomp"))).flat_map(|r|terms(r["originalText"].as_str().unwrap_or(""))).chain(terms(row["originalPredicate"].as_str().unwrap_or(""))).collect::<BTreeSet<_>>();output.is_subset(&scoped)}else{row["originalArgumentRoles"].as_array().into_iter().flatten().filter(|r|r["role"].as_str().is_some_and(|v|matches!(v,"obj"|"iobj"|"object"|"nsubj:pass"|"obl"|"xcomp"|"ccomp"))).any(|r|output.is_subset(&terms(r["originalText"].as_str().unwrap_or(""))))}
    });
    for(_,_,_,witness)in &mut options{
        let matching=witness["sharedLanguageCapabilityWitness"].as_array().into_iter().flatten().filter(|w|w["clause"]==row["clauseId"]).cloned().collect::<Vec<_>>();
        let qualified=!matching.is_empty()&&row["directiveMorphology"]==true&&witness["literalOutputRoleEstablished"]==true;witness["sharedLanguageCapabilityWitness"]=json!(matching);witness["actualOriginalScopePredicateAndOutputQualified"]=json!(qualified);
    }
    // If a primary clause has actual matched native predicate evidence,
    // do not let an unqualified lexical overlap suppress that meaning.
    if options.iter().any(|r|r.3["actualOriginalScopePredicateAndOutputQualified"]==true){options.retain(|r|r.3["actualOriginalScopePredicateAndOutputQualified"]==true);}
    let options=expand_exact_target_class(options);let best=options.first().map(|r|r.0);let count=options.iter().take_while(|r|Some(r.0)==best).count();
    let scope=json!({"scopeId":id,"originalClauseId":row["clauseId"],"originalSpan":span,"originalClause":raw,"originalClauseSha256":sha(raw),"actualExactOutputTargetAlternatives":count,"actualOriginalScopeRequested":true});
    for(score,ix,port,mut witness)in options.into_iter().take(count){
        witness["actualIndependentOriginalGoalScope"]=scope.clone();witness["actualOriginalScopeIntentScore"]=json!(score);
        // All top targets belong to independent required scopes; one
        // clause's higher score cannot suppress another clause's output.
        targets.push((1,ix,port,witness));
    }
    scopes.push(scope);
 }
 let spans=scopes.iter().filter_map(|r|Some([r["originalSpan"][0].as_u64()?,r["originalSpan"][1].as_u64()?])).collect::<Vec<_>>();
 if spans.len()!=scopes.len()||spans.iter().enumerate().any(|(i,a)|spans.iter().skip(i+1).any(|b|a[0]<b[1]&&b[0]<a[1])){
    for scope in &mut scopes{scope["actualOriginalScopeSeparationUnresolved"]=json!(true);}
    targets.clear();
 }
 Some((scopes,targets))
}
fn remap_workflow_row(mut row:Value,prefix:&str)->Value{
 if let Some(fields)=row.as_object_mut(){for key in ["id","node","targetNode","fromNode","toNode"]{if let Some(value)=fields.get_mut(key){if let Some(id)=value.as_str(){*value=json!(format!("{prefix}{id}"));}}}}row
}
/// The exact terminal structured owner data is a source operand, not another
/// speech act. Share one syntax boundary across ordinary language, native goal
/// selection, source binding and execution replay. No English-specific "with"
/// marker or external action authority is required for explicit local data.
pub fn original_structured_literal_tail(text:&str)->Option<(usize,Value)>{
 for(at,ch)in text.char_indices(){if at==0||!matches!(ch,'{'|'['){continue;}let prior=text.get(..at)?;if prior.chars().last().is_none_or(|v|!v.is_whitespace()&&v!=':')||prior.trim().is_empty(){continue;}let raw=text.get(at..)?.trim_end();let Ok(value)=serde_json::from_str::<Value>(raw)else{continue;};if value.is_object()||value.is_array(){return Some((at,value));}}
 None
}
pub(super) fn explicit_inputs(q:&Value,objective:&str)->R<Value>{
 if let Some(v)=q.get("publicInputs"){
  if q["publicInputsDeclared"]!=true||!v.is_object(){return Err("E_SCOPE: explicit owner input record required".into());}
  return Ok(v.clone());
 }
 Ok(original_structured_literal_tail(objective).map(|(_,value)|value).filter(Value::is_object).unwrap_or_else(||json!({})))
}
/// Preserve only literal original role/predicate spans actually represented
/// by the discovered graph's capability/port witnesses. The rest remain
/// inspectable obligations; the independent audit never certifies execution.
fn source_trace(contract:&Value,target:&Value,bindings:&[Value],links:&[Value])->Vec<Value>{
    let witness=&target["selectionWitness"];
    let mut matched=BTreeSet::<String>::new();
    for k in ["matchedOutputTerms","matchedIntentTerms","actualAcquiredOriginalOutputRoleTerms"]{
        matched.extend(witness[k].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));
    }
    for path in bindings.iter().filter_map(|b|b["inputPath"].as_str())
        .chain(links.iter().flat_map(|e|[e["fromPath"].as_str(),e["toPath"].as_str()]).flatten())
        .chain(target["outputPath"].as_str()){
        matched.extend(terms(&leaf(path)));
    }
    for b in bindings{if b["actualCompleteAcquiredRoleTransferDigest"].is_string(){if let Some(role)=b["actualCurrentAcquiredFieldRole"].as_str(){matched.extend(terms(role));}}}
    let semantic_clauses:BTreeSet<_>=witness["sharedLanguageCapabilityWitness"].as_array().into_iter().flatten()
        .filter_map(|w|w["clause"].as_u64()).collect();
    let mut spans=BTreeMap::new();
    for b in bindings{for r in b["actualOriginalSourceRoleScopeSelection"]["actualOriginalRoleWitnesses"].as_array().into_iter().flatten(){let span=&r["originalSpan"];if span.is_array()&&r["originalText"].is_string(){spans.insert(span.to_string(),json!({"originalSpan":span,"originalText":r["originalText"],"basis":"exact original source reference selected the current typed source field"}));}}}
    for clause in contract["candidateObligations"].as_array().into_iter().flatten(){
        if clause["clauseId"].as_u64().is_some_and(|id|semantic_clauses.contains(&id)){
            let p=&clause["predicateSpan"];let t=&clause["originalPredicate"];
            spans.insert(p.to_string(),json!({"originalSpan":p,"originalText":t,"basis":"actual shared language capability clause witness"}));
        }
        for r in clause["originalArgumentRoles"].as_array().into_iter().flatten(){
            let role=terms(r["originalText"].as_str().unwrap_or(""));
            if !role.is_empty()&&role.is_subset(&matched){
                spans.insert(r["originalSpan"].to_string(),json!({"originalSpan":r["originalSpan"],"originalText":r["originalText"],
                    "basis":"literal original argument role represented by selected capability or typed dataflow role"}));
            }
        }
    }
    // A matched lexical token is useful preservation evidence, but an
    // unrepresented negation/quantifier is never treated as an input value.
    for r in contract["sourceTokens"].as_array().into_iter().flatten(){
        let token=terms(r["originalText"].as_str().unwrap_or(""));
        if !token.is_empty()&&token.is_subset(&matched){
            spans.entry(r["originalSpan"].to_string()).or_insert_with(||json!({"originalSpan":r["originalSpan"],"originalText":r["originalText"],"basis":"literal selected role token"}));
        }
    }
    spans.into_values().collect()
}
/// A declarative original source description can state how many input
/// populations are present. Independently bind that contextual quantity to
/// exact current structured input roles and their source-attested concepts,
/// rather than mistaking it for a missing scalar or silently skipping it.
/// This proof does not qualify execution, the candidate output or world truth.
fn source_context_collection_cardinality(objective:&str,contract:&Value,target:&Value,bindings:&[Value],nodes:&[Value],memory:usize,c:&AtomicBool)->R<Vec<Value>>{
 if target["selectionWitness"]["actualSingleNativeExecutionProducesAllOriginalRequestedRoles"]!=true||contract["originalObjective"]!=objective||contract["originalSha256"]!=sha(objective)||contract["externalEffectsAuthorized"]!=false{return Ok(vec![]);}
 let Some((_,literal))=original_structured_literal_tail(objective)else{return Ok(vec![]);};
 let Some(segments)=contract["actualOriginalRequestSentenceSegments"].as_array()else{return Ok(vec![]);};
 let tokens=contract["sourceTokens"].as_array().map(Vec::as_slice).unwrap_or(&[]);
 let token_bounds=|v:&Value|v["originalSpan"][0].as_u64().zip(v["originalSpan"][1].as_u64());
 let segment_bounds=|v:&Value|v["byteSpan"][0].as_u64().zip(v["byteSpan"][1].as_u64());
 let inside=|token:&Value,segment:&Value|token_bounds(token).zip(segment_bounds(segment)).is_some_and(|((x,y),(a,b))|a<=x&&y<=b);
 let root=|segment:&Value|tokens.iter().find(|t|t["tokenId"]==segment["root"]);
 let mut record_groups=BTreeMap::<String,Vec<(&Value,BTreeSet<String>)>>::new();
 let mut names=BTreeSet::new();
 for binding in bindings{
  stop(c)?;
  if binding["kind"]!="explicit-owner-input"{continue;}
  let(Some(key),Some(path))=(binding["inputKey"].as_str(),binding["inputPath"].as_str())else{continue;};
  let Some(node)=nodes.iter().find(|n|n["id"]==binding["node"]&&n["kind"]=="native")else{continue;};
  let Some(value)=node["inputs"].pointer(path)else{continue;};
  if literal.get(key)!=Some(value)||binding["valueSha256"]!=sha(&value.to_string())||!names.insert(key){continue;}
  let Some(items)=value.as_array().filter(|v|!v.is_empty())else{continue;};
  let shape=|v:&Value|v.as_object().map(|r|r.iter().map(|(k,v)|(k.clone(),match v{Value::Bool(_)=>"boolean",Value::Number(n)if n.is_i64()||n.is_u64()=>"integer",Value::Number(_)=>"real",Value::String(_)=>"string",Value::Array(_)=>"array",Value::Object(_)=>"record",Value::Null=>"null"})).collect::<BTreeMap<_,_>>());
  let Some(fields)=shape(&items[0])else{continue;};if fields.is_empty()||items.iter().any(|r|shape(r).as_ref()!=Some(&fields)){continue;}
  record_groups.entry(json!(fields).to_string()).or_default().push((binding,terms(key)));
 }
 let mut group_choices=vec![];
 let intent=target["selectionWitness"]["matchedIntentTerms"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>();
 for group in record_groups.values(){
  if group.len()<2{continue;}
  let common=group.iter().skip(1).fold(group[0].1.clone(),|a,(_,b)|a.intersection(b).cloned().collect());
  if common.is_empty()||group.iter().any(|(_,v)|v.is_empty()||v==&common){continue;}
  for seg in segments{
   let Some(r)=root(seg)else{continue;};
   if !r["observedStructuralTag"].as_str().is_some_and(|v|v.contains("Mood=Imp"))||terms(r["originalText"].as_str().unwrap_or("")).is_disjoint(&intent){continue;}
   let local=tokens.iter().filter(|t|inside(t,seg)).collect::<Vec<_>>();
   let words=local.iter().flat_map(|t|terms(t["originalText"].as_str().unwrap_or(""))).collect::<BTreeSet<_>>();
   if !group.iter().all(|(_,role)|role.is_subset(&words))||!local.iter().any(|r|r["partOfSpeech"]=="CCONJ"){continue;}
   group_choices.push((seg,group,common.clone()));
  }
 }
 if group_choices.is_empty(){return Ok(vec![]);}
 let model=match control_language_structure::embedded::model(memory as u64/4){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>return Ok(vec![]),Err(e)=>return Err(e)};
 let mut bank=control_language_structure::lexical_knowledge::Bank::new(memory as u64/4);
 // Shared lexical category evidence: use the acquired morphology and exact
 // original noun records. The common category must be an actual original
 // synset or its direct ancestor, not a string similarity or invented alias.
 let mut categories=BTreeMap::<String,BTreeMap<String,Value>>::new();
 fn noun_categories(bank:&mut control_language_structure::lexical_knowledge::Bank,model:&control_language_structure::StructureModel,raw:&str,c:&AtomicBool)->R<BTreeMap<String,Value>>{
  let word=raw.to_lowercase();let mut forms=BTreeSet::from([word.clone()]);if let Some(semantic)=&model.semantic{forms.extend(semantic.lemmas(&word));}
  if let Some(base)=word.strip_suffix('s').filter(|v|v.len()>2){forms.insert(base.into());}
  let mut out=BTreeMap::new();
  for lemma in forms{
   for(concept,_)in bank.original_candidates(&lemma,"n",c)?{
    let Some(source)=bank.original_concept(&concept,c)?else{continue;};
    for parent in std::iter::once(concept.as_str()).chain(source["originalSynset"]["hypernym"].as_array().into_iter().flatten().filter_map(Value::as_str)){
     out.entry(parent.into()).or_insert_with(||json!({"actualOriginalNounLexeme":lemma,"actualOriginalNounSense":concept,"actualOriginalNounSource":source,"actualOriginalSharedCategory":parent}));
    }
   }
  }Ok(out)
 }
 let mut traced=vec![];
 for modifier in contract["sourceModifierSignals"].as_array().into_iter().flatten(){
  stop(c)?;
  if modifier["quantitySignal"]!=true||modifier["negativePolaritySignal"]==true{continue;}
  let number=&modifier["token"];let Some(raw)=number["originalText"].as_str()else{continue;};
  let Some(n)=control_language_structure::source_quantification::cardinal_value(raw,"en")else{continue;};
  let Some(parent)=tokens.iter().find(|t|t["tokenId"]==number["predictedParent"]&&t["partOfSpeech"]=="NOUN")else{continue;};
  let Some(context)=segments.iter().find(|seg|inside(number,seg)&&inside(parent,seg))else{continue;};
  let Some(context_root)=root(context)else{continue;};
  if context["questionPunctuation"]!=false||!context_root["observedStructuralTag"].as_str().is_some_and(|v|v.contains("Mood=Ind")){continue;}
  // Only a first-person declarative report of existing source material.
  // Never discharge a requested numerical predicate or an exclusion.
  let local=tokens.iter().filter(|t|inside(t,context)).collect::<Vec<_>>();
  if !local.iter().any(|t|t["predictedParent"]==context_root["tokenId"]&&t["dependentRole"]=="nsubj"&&t["partOfSpeech"]=="PRON"&&(t["observedStructuralTag"].as_str().is_some_and(|v|v.contains("Person=1"))||t["originalText"].as_str().is_some_and(|v|matches!(v.to_ascii_lowercase().as_str(),"i"|"we")))){continue;}
  if contract["sourceModifierSignals"].as_array().into_iter().flatten().any(|m|m["negativePolaritySignal"]==true&&inside(&m["token"],context)){continue;}
  let nominal=parent["originalText"].as_str().unwrap_or("");
  if !categories.contains_key(nominal){let x=match noun_categories(&mut bank,model,nominal,c){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>continue,Err(e)=>return Err(e)};categories.insert(nominal.into(),x);}
  let mut possible=vec![];
  for (seg,group,common) in &group_choices{
   if group.len() as u64!=n||!segment_bounds(context).zip(segment_bounds(seg)).is_some_and(|((_,b),(a,_))|b<=a){continue;}
   let mut concept_evidence=vec![];
   for role in common{
    if !categories.contains_key(role){let x=match noun_categories(&mut bank,model,role,c){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>continue,Err(e)=>return Err(e)};categories.insert(role.clone(),x);}
    for (id,a) in &categories[nominal]{if let Some(b)=categories[role].get(id){concept_evidence.push(json!({"actualOriginalSharedCategory":id,"originalDescribedNominalWitness":a,"originalBoundCollectionRoleWitness":b}));}}
   }
   if !concept_evidence.is_empty(){possible.push(json!({"actualOriginalRequestedCollectionScope":seg,"actualExactOriginalInputRoleBindings":group.iter().map(|(b,_)|*b).collect::<Vec<_>>(),"actualOriginalDescriptiveContext":context,"actualOriginalDescribedNominalToken":parent,"actualInferredContextualCollectionCardinality":n,"actualDistinctCurrentInputCollectionCount":group.len(),"actualSourceLexicalConceptEvidence":concept_evidence,"actualNoNumericalOutputConstraintWaived":true,"actualOriginalOutcomeNotYetVerified":true}));}
  }
  if possible.len()==1{traced.push(json!({"originalSpan":number["originalSpan"],"originalText":raw,"basis":"exact original reported cardinality matched current typed collection identities and independently attested source concepts","actualContextCollectionCardinalityWitness":possible.remove(0)}));}
 }
 Ok(traced)
}
pub fn synthesize(q:&Value,caps:&[Capability],c:&AtomicBool)->R<Value>{
    stop(c)?;let objective=st(q,"objective")?;
    let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(128<<20).min(usize::MAX as u64)as usize;
    if objective.len()>memory/16||q.to_string().len()>memory/3{return Err("E_RESOURCE: original objective or capability extent".into());}
    let prior=q.get("priorDraft");
    if let Some(old)=prior{
        if old["digest"]!=sha(&old["body"].to_string())||old["body"]["originalObjective"]!=objective||
            old["body"]["externalEffectsAuthorized"]!=false{return Err("E_SCOPE: prior goal draft changed".into());}
    }
    let observed=evidence(q,c)?;let inputs=explicit_inputs(q,objective)?;
    // Only the ordinary authenticated owner-context continuation may
    // submit actual prior failure exclusions. They identify a complete
    // current source recipe and exact desired output, not a global ban on
    // the mechanism or an inferred failure of other inputs.
    let excluded=q["actualUnchangedPureGoalFailureExclusions"].as_array().into_iter().flatten().filter_map(Value::as_str).filter(|v|hex(v)).map(str::to_owned).collect::<BTreeSet<_>>();
    let excluded=if q["actualOwnerContextSearchContinuationVerified"]==true{excluded}else{BTreeSet::new()};

    let role_knowledge=acquired_role_transfer::Knowledge::from(q);let mut role_adapters=BTreeMap::new();let mut adapter_bytes=0usize;
    // Materialize the exact current acquired interface alternatives once;
    // dependency search and output-target interpretation share this bank.
    for(i,cap)in caps.iter().enumerate(){stop(c)?;let adapters=role_knowledge.adapters(cap,q);for a in &adapters{adapter_bytes=adapter_bytes.saturating_add(a.proof.to_string().len().saturating_mul(2));if adapter_bytes>memory/4{return Err("E_RESOURCE: renewable original acquired interface bank memory".into());}}if !adapters.is_empty(){role_adapters.insert(i,adapters);}}
    let multi=independent_goal_scopes(objective,&q["nativeObjectiveAnalysis"],caps,&role_adapters);
    let mut targets=multi.as_ref().map(|(_,targets)|targets.clone()).unwrap_or_else(||expand_exact_target_class(target_scores_with_roles(objective,caps,&q["nativeObjectiveAnalysis"],&role_adapters)));
    let mut prior_links=BTreeSet::new();let mut prior_targets=BTreeSet::new();let mut prior_digests=Vec::new();
    for p in q["priorGoalExecutionProfiles"].as_array().into_iter().flatten(){
        let b=&p["body"];if p["digest"].as_str()!=Some(sha(&b.to_string()).as_str())||b["schema"]!="asterion.control.actual-native-goal-execution-role-profile/1"||
            b["actualExecutionEstablished"]!=true||b["historicalInputOrOutputValuesRetained"]!=false||b["externalEffectsAuthorized"]!=false{continue;}
        if let (Some(d),Some(role))=(b["selectedCapabilityDigest"].as_str(),b["selectedOutputRole"].as_str()){prior_targets.insert((d.to_owned(),role.to_owned()));}
        for e in b["typedGoalDependencyRoles"].as_array().into_iter().flatten(){
            if let (Some(a),Some(ap),Some(z),Some(zp))=(e["producerCapabilityDigest"].as_str(),e["producerOutputRole"].as_str(),e["consumerCapabilityDigest"].as_str(),e["consumerInputRole"].as_str()){
                prior_links.insert((a.to_owned(),ap.to_owned(),z.to_owned(),zp.to_owned()));
            }
        }
        prior_digests.push(p["digest"].clone());
    }
    // Previous goal executions in other original source scopes can inform
    // search order. Current semantic output scoring and typed input binding
    // still decide feasibility, and tied current options remain unresolved.
    let mut strategy_priority=BTreeMap::<String,i64>::new();let mut strategy_digests=Vec::new();
    for p in q["priorStrategyPlanningChecks"].as_array().into_iter().flatten(){
        let b=&p["body"];if p["digest"].as_str()!=Some(sha(&b.to_string()).as_str())||b["schema"]!="asterion.control.current-native-goal-strategy-proposal/1"||b["freshLogicalRoleBindingsEstablished"]!=false||b["freshOutcomeEstablished"]!=false||b["historicalValuesReused"]!=false||b["externalEffectsAuthorized"]!=false{continue;}
        for r in b["currentAbstractStageAlternatives"].as_array().into_iter().flatten(){for a in r["currentAnonymousMechanismAlternatives"].as_array().into_iter().flatten(){
            if a["requiresFreshSemanticRoleAndEvidenceBinding"]!=true||a["causalAttributionEstablished"]!=false{continue;}
            let Some(d)=a["capabilityDigest"].as_str().filter(|d|caps.iter().any(|c|c.digest==*d))else{continue;};
            let support=a["priorDisjointCompletedStageExperiences"].as_u64().unwrap_or(0).min(i64::MAX as u64/8)as i64;let blocked=a["priorDisjointBlockedStageExperiences"].as_u64().unwrap_or(0).min(i64::MAX as u64/8)as i64;
            let order=2*support-3*blocked;let entry=strategy_priority.entry(d.into()).or_insert(order);if order.abs()>entry.abs(){*entry=order;}
        }}
        strategy_digests.push(p["digest"].clone());
    }
    let experience_priority=super::experience_kernel::priorities(&q["priorUnifiedExperienceGraph"]);
    let experience_links=super::experience_kernel::typed_link_priorities(&q["priorUnifiedExperienceGraph"]);
    let procedural_priors=procedural_context_learning::Priors::from_profiles(&q["priorStrategyPlanningChecks"],&q["sourceObservations"]);
    let procedural_model_digests=procedural_priors.digests.clone();
    let procedural_learning_status=q["priorStrategyPlanningChecks"].as_array().into_iter().flatten().find(|r|{
        let b=&r["body"];b["schema"]=="asterion.control.procedural-context-learning-qualification-status/1"&&r["digest"].as_str()==Some(sha(&b.to_string()).as_str())&&b["externalEffectsAuthorized"]==false&&b["actualCurrentObjectiveFulfillmentEstablished"]==false
    }).map(|r|r["body"].clone()).unwrap_or(Value::Null);
    let procedure_signatures=if procedural_priors.is_empty(){BTreeMap::new()}else{
        q["skills"].as_object().into_iter().flatten().filter_map(|(_,cap)|{
            let digest=cap["digest"].as_str().filter(|d|caps.iter().any(|c|c.digest==*d))?;
            let signature=procedural_context_learning::signature(&cap["body"]["externalInputShape"],&cap["body"]["outputShape"])?;
            Some((digest.to_owned(),signature))
        }).collect::<BTreeMap<_,_>>()
    };
    targets.sort_by_key(|(score,i,p,_)|(std::cmp::Reverse(*score),std::cmp::Reverse(prior_targets.contains(&(caps[*i].digest.clone(),p.path.clone()))),std::cmp::Reverse(*strategy_priority.get(&caps[*i].digest).unwrap_or(&0)),std::cmp::Reverse(*experience_priority.get(&caps[*i].digest).unwrap_or(&0))));
    // Search identity uses actual inputs, live executable revisions and
    // exact current objective/role choices. Unrelated new conversational
    // facts and recency changes cannot invalidate a still-live subproblem.
    let target_identity=targets.iter().map(|(score,ix,p,w)|json!([score,ix,p.path,w])).collect::<Vec<_>>();
    let mut scope_body=json!({"objective":objective,"capabilities":caps.iter().map(|x|(&x.id,&x.digest)).collect::<Vec<_>>(),"originalObservedRoles":observed.iter().map(ev_ref).collect::<Vec<_>>(),"ownerInputDigest":sha(&inputs.to_string()),"originalScopes":q["sourceScopes"],"sourceContract":q["nativeObjectiveAnalysis"]["sourceObligationContract"],"targetOrdering":target_identity,"readMechanisms":q["readMechanisms"],"projectPins":q["actualCurrentRetainedProjectCapabilityPins"],"sourceRoleMappingWitnesses":role_knowledge.search_identity(),"priorLinks":prior_links,"strategyPriority":strategy_priority,"experiencePriority":experience_priority,"actualCurrentTypedProducerLinkOrdering":experience_links.iter().map(|(key,value)|json!([key,value])).collect::<Vec<_>>(),"proceduralPriorDigests":procedural_model_digests,"actualUnchangedPureGoalFailureExclusions":excluded});
    let structural_bank=role_adapters.values().flatten().filter(|a|acquired_role_transfer::structural_projection(&a.proof)).collect::<Vec<_>>();
    let structural_roots=structural_bank.iter().flat_map(|a|acquired_role_transfer::adapter_source_dependencies(a)).collect::<BTreeSet<_>>();if !structural_bank.is_empty(){scope_body["actualBehavioralProjectionAdapterPins"]=json!(structural_bank.iter().map(|a|&a.proof["digest"]).collect::<Vec<_>>());}
    let scope=sha(&scope_body.to_string());
    let old_cursor=&q["priorDraft"]["body"]["actualRenewableDependencySearchCursor"];let valid_cursor=q["actualOwnerContextSearchContinuationVerified"]==true&&old_cursor["scopeDigest"]==scope;
    let mut memo:BTreeMap<String,Vec<Plan>>=BTreeMap::new();if valid_cursor{let raw:BTreeMap<String,Vec<Plan>>=serde_json::from_value(old_cursor["completedSubproblems"].clone()).map_err(|_|"E_INTEGRITY: renewable completed subproblems")?;for(key,plans)in raw{let restored=plans.into_iter().map(|p|reopen_plan(p,caps,&observed,&inputs)).collect::<R<Vec<_>>>()?;memo.insert(key,restored);}}
    let search_memory=memory.saturating_sub(adapter_bytes);
    let mut memo_bytes=serde_json::to_vec(&memo).map_or(usize::MAX,|x|x.len()).saturating_mul(2);if memo_bytes>search_memory/3{memo.clear();memo_bytes=0;}
    let grant=q["grant"]["steps"].as_u64().unwrap_or(8000).min(q["grant"]["work"].as_u64().unwrap_or(u64::MAX)).min(usize::MAX as u64)as usize;
    let adapter_work=caps.len().saturating_add(adapter_bytes.div_ceil(256));
    let mut search=Search{caps,ev:&observed,inputs:&inputs,q,budget:grant.saturating_sub(adapter_work),c,search_incomplete:false,memory:search_memory,memory_limited:false,memo,memo_bytes,prior_links,strategy_priority:strategy_priority.clone(),experience_priority:experience_priority.clone(),experience_links:experience_links.clone(),procedural_priors,procedure_signatures,role_knowledge,role_adapters,target_clauses:BTreeSet::new(),target_source_links:vec![]};
    let top_score=targets.first().map(|t|t.0);
    let top_targets=targets.iter().take_while(|t|Some(t.0)==top_score).count();
    let mut next=if valid_cursor{old_cursor["nextTarget"].as_u64().unwrap_or(0)as usize}else{0};if next>top_targets{return Err("E_INTEGRITY: goal search target continuation changed".into());}
    let mut complete:Vec<(usize,Plan)>=if valid_cursor{let raw:Vec<(usize,Plan)>=serde_json::from_value(old_cursor["completeTargetClosures"].clone()).map_err(|_|"E_INTEGRITY: goal search continuation closures")?;raw.into_iter().map(|(i,p)|Ok((i,reopen_plan(p,caps,&observed,&inputs)?))).collect::<R<Vec<_>>>()?}else{vec![]};if complete.iter().any(|(i,_)|*i>=next){return Err("E_INTEGRITY: goal search continuation target extent".into());}
    let previous_reservation_block=valid_cursor&&old_cursor["actualNeedsRenewedReservation"]==true&&memory as u64<=old_cursor["actualLastReservation"]["memoryBytes"].as_u64().unwrap_or(0)&&grant as u64<=old_cursor["actualLastReservation"]["steps"].as_u64().unwrap_or(0);
    if previous_reservation_block{search.search_incomplete=true;search.memory_limited=old_cursor["actualLastReservationMemoryLimited"]==true;}
    while next<top_targets&&!previous_reservation_block{if search.budget==0{search.search_incomplete=true;break;}let(_,ix,_,w)=&targets[next];let mut clauses=w["sharedLanguageCapabilityWitness"].as_array().into_iter().flatten().filter_map(|r|r["clause"].as_u64()).collect::<BTreeSet<_>>();if let Some(id)=w["actualIndependentOriginalGoalScope"]["originalClauseId"].as_u64(){clauses.insert(id);}if clauses!=search.target_clauses{search.target_source_links=source_role_links(q,&clauses);search.target_clauses=clauses;}let rows=search.resolve(*ix,Plan::default(),&mut BTreeSet::new())?;if search.search_incomplete{break;}
        let bytes=serde_json::to_vec(&complete).map_or(usize::MAX,|x|x.len()).saturating_add(serde_json::to_vec(&rows).map_or(usize::MAX,|x|x.len()));if bytes>search.memory/6{search.memory_limited=true;search.search_incomplete=true;break;}complete.extend(rows.into_iter().map(|p|(next,p)));next+=1;
    }
    let progressed=!valid_cursor||next>old_cursor["nextTarget"].as_u64().unwrap_or(0)as usize||search.memo.len()>old_cursor["completedSubproblems"].as_object().map_or(0,|m|m.len());
    let needs_renewal=next<top_targets&&(search.memory_limited||!progressed||previous_reservation_block);
    let cursor=if next<top_targets{json!({"scopeDigest":scope,"nextTarget":next,"completeTargetClosures":complete.iter().map(|(i,p)|(*i,portable_plan(p))).collect::<Vec<_>>(),"completedSubproblems":search.memo.iter().map(|(k,rows)|(k.clone(),rows.iter().map(portable_plan).collect::<Vec<_>>())).collect::<BTreeMap<_,_>>(),"actualCurrentSourceDependencies":search.role_knowledge.source_dependencies().union(&structural_roots).cloned().collect::<BTreeSet<_>>(),"actualNeedsRenewedReservation":needs_renewal,"actualLastReservation":{"memoryBytes":memory,"steps":grant},"actualLastReservationMemoryLimited":search.memory_limited,"historicalValuesRetained":false,"exactOriginalInputsRehydratedBeforeSearchReuse":true,"actualPriorSubproblemsReused":valid_cursor,"actualGrantStepsConsumed":grant.saturating_sub(search.budget)})}else{Value::Null};
    let mut alternatives=complete.into_iter().map(|(i,p)|{let(score,ix,port,witness)=&targets[i];(*score,*ix,port.clone(),witness.clone(),p)}).collect::<Vec<_>>();
    let mut seen=BTreeSet::new();alternatives.retain(|(_,ix,port,w,p)|seen.insert((*ix,port.path.clone(),plan_identity(p,&Value::Null),w["actualIndependentOriginalGoalScope"]["scopeId"].as_str().unwrap_or("").to_owned())));
    let mut rejected_failures=BTreeSet::new();
    alternatives.retain(|(_,ix,port,_,p)|{let pin=exact_goal_closure(&caps[*ix],port,p);if excluded.contains(&pin){rejected_failures.insert(pin);false}else{true}});

    let mut executable_scope=if !search.search_incomplete&&alternatives.len()>1&&search.budget>0{executable_scope_selection::ScopeCatalog::from(q,&observed)}else{executable_scope_selection::ScopeCatalog::empty()};
    let scope_key=|ix:usize,port:&Port,plan:&Plan|sha(&json!([ix,port.path,plan_identity(plan,&Value::Null)]).to_string());
    let mut scope_work=search.budget as u64;let scope_memory=search.memory as u64/16;
    let bound_scope=alternatives.iter().map(|(_,ix,port,_,plan)|(scope_key(*ix,port,plan),executable_scope.evaluate(q,&caps[*ix],plan,*ix,port,&mut scope_work,scope_memory))).collect::<BTreeMap<_,_>>();
    search.budget=scope_work.min(usize::MAX as u64)as usize;
    let scope_rank=|v:&Value|match v["actualIndependentlyLearnedApplicableOnCurrentBoundSource"].as_bool(){Some(true)=>0usize,Some(false)=>2,None=>1};
    // A lower semantic score must not silently win because it is easier to
    // execute. Resolve the intended output first, then compare real closure.
    alternatives.sort_by_cached_key(|a|(std::cmp::Reverse(a.0),a.4.missing.len(),scope_rank(&bound_scope[&scope_key(a.1,&a.2,&a.4)]),a.4.nodes.len(),std::cmp::Reverse(search.ordinary_scope_preference(&a.4,a.1,&a.2.path)["actualScopedComparativePreference"].as_i64().unwrap_or(0)),std::cmp::Reverse(search.learned_closure_order(&a.4,a.1)),std::cmp::Reverse(prior_targets.contains(&(caps[a.1].digest.clone(),a.2.path.clone())))));
    let choices:Vec<_>=alternatives.iter().map(|(s,i,p,w,plan)|json!({"capabilityId":caps[*i].id,"outputPath":p.path,"intentScore":s,
        "selectionWitness":w,"missingEvidenceCount":plan.missing.len(),"nodeCount":plan.nodes.len(),"exactCandidateClosureDigest":exact_goal_closure(&caps[*i],p,plan),"candidateDependencyLinks":plan.links,"actualAcquiredRoleTransferAlternatives":plan.decisions.iter().filter_map(|r|r.get("actualCompleteAcquiredRoleTransfer")).collect::<Vec<_>>(),"actualSourceQualifiedProceduralContextSearchPreference":search.learned_closure_order(plan,*i),"actualScopedOrdinaryObjectiveOutcomeEvidence":search.ordinary_scope_preference(plan,*i,&p.path),"actualExactCurrentBoundExecutableScopeEvidence":bound_scope[&scope_key(*i,p,plan)],"candidateNodeIdentities":plan.nodes.values().map(|n|json!({"id":n["id"],"capabilityId":n["capabilityId"],"capabilityDigest":n["capabilityDigest"]})).collect::<Vec<_>>(),"priorActualExecutionRoleSeen":prior_targets.contains(&(caps[*i].digest.clone(),p.path.clone()))})).collect();
    let unique_by_original_roles=!search.search_incomplete&&alternatives.first().is_some_and(|a|alternatives.get(1).is_none_or(|b|(a.0,a.4.missing.len())!=(b.0,b.4.missing.len())));
    let uniquely_supported_equivalent_strategy=!search.search_incomplete&&!unique_by_original_roles&&alternatives.first().is_some_and(|a|{
        let tied=alternatives.iter().skip(1).take_while(|b|(a.0,a.4.missing.len())==(b.0,b.4.missing.len())).map(|b|&bound_scope[&scope_key(b.1,&b.2,&b.4)]).collect::<Vec<_>>();
        executable_scope_selection::distinct_equivalent_strategy(&bound_scope[&scope_key(a.1,&a.2,&a.4)],&tied)
    });
    let unique=unique_by_original_roles||uniquely_supported_equivalent_strategy;
    let mut target=Value::Null;let mut nodes=Vec::new();let mut links=Vec::new();let mut missing=Vec::new();let mut bindings=Vec::new();let mut decisions=Vec::new();let mut evaluation=Vec::new();
    let mut selected_scopes=Vec::new();let mut multi_qualified=false;
    let status=if let Some((scopes,_))=&multi{
        if search.search_incomplete{"workflow-architecture-search-incomplete"}else{
            // Resolve every required scope separately using its original
            // exact output role and complete candidate dependency closure.
            // Repeated mechanisms acquire separate invocation identities;
            // two source requests never share a mutable input by accident.
            let mut selected=Vec::new();
            for(i,scope)in scopes.iter().enumerate(){
                let id=&scope["scopeId"];
                let choices=alternatives.iter().filter(|a|a.3["actualIndependentOriginalGoalScope"]["scopeId"]==*id).collect::<Vec<_>>();
                let best=choices.first().copied();let tied=best.map(|a|choices.iter().skip(1).take_while(|b|a.4.missing.len()==b.4.missing.len()).map(|b|&bound_scope[&scope_key(b.1,&b.2,&b.4)]).collect::<Vec<_>>()).unwrap_or_default();
                if let Some(a)=best.filter(|a|a.4.missing.is_empty()&&(tied.is_empty()||executable_scope_selection::distinct_equivalent_strategy(&bound_scope[&scope_key(a.1,&a.2,&a.4)],&tied))){selected.push((i,scope,a));}
                else{missing.push(json!({"actualOriginalRequiredScope":scope,"reason":if best.is_none(){"no exact qualified output role for original scope"}else{"multiple viable closures or incomplete typed source dependencies"},"acquisitionObjective":format!("Resolve the original required outcome: {}",scope["originalClause"].as_str().unwrap_or("unresolved original scope"))}));}
            }
            if selected.len()==scopes.len()&&!scopes.is_empty(){
                let mut closure_pins=Vec::new();multi_qualified=true;
                for(i,scope,a)in selected{
                    let(_,ix,port,witness,plan)=a;let prefix=format!("scope-{}-",i+1);
                    let sub_pin=exact_goal_closure(&caps[*ix],port,plan);closure_pins.push(json!([scope["scopeId"],sub_pin]));
                    multi_qualified&=witness["actualOriginalScopePredicateAndOutputQualified"]==true;
                    let output=json!({"node":format!("{prefix}{}",search.node_id(*ix)),"capabilityId":caps[*ix].id,"outputPath":port.path,"shape":port.shape,"selectionWitness":witness,"actualOriginalScope":scope,"exactSubClosureDigest":sub_pin});
                    nodes.extend(plan.order.iter().map(|n|remap_workflow_row(plan.nodes[n].clone(),&prefix)));
                    links.extend(plan.links.iter().cloned().map(|v|remap_workflow_row(v,&prefix)));
                    bindings.extend(plan.bindings.iter().cloned().map(|v|remap_workflow_row(v,&prefix)));
                    decisions.extend(plan.decisions.iter().cloned().map(|v|remap_workflow_row(v,&prefix)));
                    evaluation.push(json!({"obligation":"actual-requested-output-produced","node":output["node"],"outputPath":output["outputPath"],"requiredShape":output["shape"],"actualOriginalScope":scope,"passEstablished":false}));
                    selected_scopes.push(output);
                }
                let identity=sha(&json!([objective,closure_pins]).to_string());
                if excluded.contains(&identity){rejected_failures.insert(identity);nodes.clear();links.clear();bindings.clear();decisions.clear();evaluation.clear();selected_scopes.clear();missing.push(json!({"reason":"the exact original combined workflow already failed with unchanged sources","acquisitionObjective":"Derive a different complete native closure or acquire the missing mechanism"}));"workflow-competence-unresolved"}
                else{target=selected_scopes[0].clone();target["exactCandidateClosureDigest"]=json!(identity);
                    for b in &bindings{evaluation.push(json!({"obligation":"revalidate-exact-input-origin","binding":b,"passEstablished":false}));}
                    for e in &links{evaluation.push(json!({"obligation":"execute-and-check-typed-dependency","link":e,"passEstablished":false}));}
                    evaluation.push(json!({"obligation":"independent-original-objective-evaluation","originalObjective":objective,"expectedAnswerInvented":false,"passEstablished":false}));
                    "review-source-derived-workflow"
                }
            }else{"workflow-evidence-unresolved"}
        }
    }else if unique{
        let(_,ix,port,witness,p)=alternatives.remove(0);
        target=json!({"node":search.node_id(ix),"capabilityId":caps[ix].id,"outputPath":port.path,"shape":port.shape,"selectionWitness":witness,"exactCandidateClosureDigest":exact_goal_closure(&caps[ix],&port,&p)});
        let learned=&bound_scope[&scope_key(ix,&port,&p)];
        nodes=p.order.iter().map(|n|p.nodes[n].clone()).collect();links=p.links;missing=p.missing;bindings=p.bindings;decisions=p.decisions;
        if uniquely_supported_equivalent_strategy{decisions.push(json!({"targetNode":target["node"],"basis":"independently learned source-conditioned applicability distinguishes otherwise identical pure algorithm declarations and complete current original role bindings","actualLocalAlgorithmSelectionFromIndependentScopedComparisons":learned,"currentObjectiveInterpretationChanged":false,"actualCurrentOutcomeEstablished":false,"externalEffectsAuthorized":false}));}
        evaluation.push(json!({"obligation":"actual-requested-output-produced","node":target["node"],"outputPath":target["outputPath"],"requiredShape":target["shape"],"passEstablished":false}));
        evaluation.push(json!({"obligation":"independent-original-objective-evaluation","originalObjective":objective,
            "question":"Obtain an independently observed expected outcome or owner-defined behavioral requirement, separate from the construction examples; compare it with the actual produced output.",
            "expectedAnswerInvented":false,"passEstablished":false}));
        for b in &bindings{evaluation.push(json!({"obligation":"revalidate-exact-input-origin","binding":b,"passEstablished":false}));}
        for e in &links{evaluation.push(json!({"obligation":"execute-and-check-typed-dependency","link":e,"passEstablished":false}));}
        if missing.is_empty(){"review-source-derived-workflow"}else{"workflow-evidence-unresolved"}
    }else if search.search_incomplete{"workflow-architecture-search-incomplete"}else if choices.is_empty(){"workflow-competence-unresolved"}else{"workflow-target-ambiguous"};
    let missing_roles=missing.iter().map(|v|json!([v["node"],v["inputPath"]])).collect::<Vec<_>>();
    let revision=if let Some(old)=prior{
        let previous=old["body"]["missingEvidence"].as_array().into_iter().flatten().map(|v|json!([v["node"],v["inputPath"]])).collect::<Vec<_>>();
        json!({"priorDraftDigest":old["digest"],"previouslyMissingRolesNoLongerMissing":previous.iter().filter(|v|!missing_roles.contains(v)).collect::<Vec<_>>(),
            "oldApprovalCarriedForward":false,"recomputedFromCurrentEvidenceAndContracts":true})
    }else{Value::Null};
    let contract=&q["nativeObjectiveAnalysis"]["sourceObligationContract"];
    let mut trace=if selected_scopes.is_empty(){source_trace(contract,&target,&bindings,&links)}else{
        let mut witnessed=BTreeMap::new();for scope in &selected_scopes{
            let a=scope["actualOriginalScope"]["originalSpan"][0].as_u64().unwrap_or(0);let b=scope["actualOriginalScope"]["originalSpan"][1].as_u64().unwrap_or(0);
            let prefix=scope["node"].as_str().and_then(|v|v.split_once("-discovered-").map(|(p,_)|format!("{p}-"))).unwrap_or_default();
            let local_bindings=bindings.iter().filter(|v|v["node"].as_str().is_some_and(|n|n.starts_with(prefix.as_str()))).cloned().collect::<Vec<_>>();
            let local_links=links.iter().filter(|v|v["toNode"].as_str().is_some_and(|n|n.starts_with(prefix.as_str()))).cloned().collect::<Vec<_>>();
            for row in source_trace(contract,scope,&local_bindings,&local_links){if row["originalSpan"][0].as_u64().zip(row["originalSpan"][1].as_u64()).is_some_and(|(x,y)|a<=x&&y<=b){witnessed.insert(row["originalSpan"].to_string(),row);}}
        }witnessed.into_values().collect()
    };
    if selected_scopes.is_empty()&&contract.is_object(){trace.extend(source_context_collection_cardinality(objective,contract,&target,&bindings,&nodes,memory,c)?);}
    let review=if contract.is_object(){
        super::objective_audit::review_contract(&json!({"originalObjective":objective,"originalSha256":sha(objective),
            "candidateOriginalObjective":objective,"candidateTrace":trace,"producerClaimsObjectiveComplete":false}),contract,c)?
    }else{json!({"state":"source-obligation-inventory-unavailable","actualObjectiveFulfillmentEstablished":false,"independentOutcomeEvidenceRequired":true})};
    if !selected_scopes.is_empty(){
        multi_qualified&=review["candidateKeptExactOriginalObjective"]==true&&review["invalidCandidateSourceTraceIndices"].as_array().is_some_and(Vec::is_empty)&&review["candidateUnrepresentedModifierSignals"].as_array().is_some_and(Vec::is_empty)&&selected_scopes.iter().all(|scope|{
            let clause=&scope["actualOriginalScope"]["originalClauseId"];review["obligationCoverage"].as_array().into_iter().flatten().filter(|r|r["clauseId"]==*clause).any(|r|r["candidateTracePreservesPredicate"]==true&&r["candidateUnrepresentedArgumentSpans"].as_array().is_some_and(Vec::is_empty))
        });
    }
    let learned_role_transfers=decisions.iter().filter_map(|r|r.get("actualCompleteAcquiredRoleTransfer")).cloned().collect::<Vec<_>>();
    let output_meaning_review=target["selectionWitness"]["actualOriginalOutputMeaningReviewRequired"]==true||selected_scopes.iter().any(|r|r["selectionWitness"]["actualOriginalOutputMeaningReviewRequired"]==true);
    let mut body=json!({"schema":"asterion.control.goal-backward-workflow-draft/1","originalObjective":objective,"status":status,
         "actualRejectedUnchangedFailedClosures":rejected_failures,"actualUnchangedFailedClosureExclusions":excluded, "selectedGoal":target,"selectedOriginalGoalScopes":selected_scopes,"actualOriginalRequiredIndependentGoalScopes":multi.as_ref().map(|(scopes,_)|scopes),"actualMultiGoalOriginalInterpretationEstablished":multi_qualified,"actualDistinctPureInvocationIdentitiesDerived":!selected_scopes.is_empty(),"alternativeGoals":choices,"nodes":nodes,"links":links,"actualRenewableDependencySearchCursor":cursor,"actualNativeDependencySearchWorkConsumed":grant.saturating_sub(search.budget),"actualSharedAcquiredInterfacePreparationWork":adapter_work.min(grant),"actualSharedAcquiredInterfaceResidentBytes":adapter_bytes,"actualSearchMemoryReservationLimited":search.memory_limited,"actualSearchProgressRequiresRenewedComputationalReservation":needs_renewal,"actualJointDependencyClosureSearchComplete":!search.search_incomplete,"actualJointDependencyClosureAlternativeCount":alternatives.len()+usize::from(unique),"lowerSemanticTargetCandidatesNotExecuted":targets.iter().skip(top_targets).map(|(score,ix,port,_)|json!({"capabilityId":caps[*ix].id,"outputPath":port.path,"intentScore":score})).collect::<Vec<_>>(),
        "inputBindings":bindings,"dependencySelectionWitnesses":decisions,"missingEvidence":missing,"actualCompleteAcquiredRoleTransfers":learned_role_transfers,"actualAcquiredRoleTransferMeaningReviewRequired":!learned_role_transfers.is_empty()||output_meaning_review,
        "missingCompetence":if status=="workflow-competence-unresolved"{json!({"desiredOutcome":objective,"reason":"no actual available skill establishes requested output role","requiresNewSourceDerivedCapability":true})}else{Value::Null},
        "evaluationPlan":evaluation,"revision":revision,"actualPriorExecutionStructureTransfer":{"profileDigests":prior_digests,
          "currentTypedRoleAndOriginalObjectiveStillRequired":true,"historicalValuesOrAuthorityTransferred":false,"ambiguityResolvedByPriorOnly":false},"actualSourceDisjointExecutableScopeStrategySelection":{"qualifiedScopeModelDigests":executable_scope.digests,"actualChosenEquivalentPureStrategyFromScopeEvidence":multi.is_none()&&uniquely_supported_equivalent_strategy,"actualUnqualifiedSemanticAlternativesRemainAmbiguous":true,"actualCurrentObjectiveFulfillmentEstablished":false,"externalEffectsAuthorized":false},"actualSourceDisjointProceduralContextSearchPrior":{"qualifiedModelDigests":procedural_model_digests,"currentLearningQualificationStatus":procedural_learning_status,"independentBehaviorAndExecutionReliabilitySeparated":true,"typedEdgeAndCompleteClosureOrderingOnly":true,"actualCurrentObjectiveFulfillmentEstablished":false,"actualAmbiguityResolvedByPriorOnly":false},"actualSourceDisjointStrategySearchPrior":{"profileDigests":strategy_digests,"boundedCapabilitySearchOrder":strategy_priority,"semanticAndTypedRoleStillRequired":true,"causalProofOrOutcomeEstablished":false,"ambiguousAlternativesRetained":true},
        "sourceObligationContract":contract,"originalSourceTrace":trace,"independentOriginalObjectiveCoverageReview":review,
        "sharedObjectiveAnalysis":{"primaryClauses":q["nativeObjectiveAnalysis"]["primaryClauses"],"constraintClauses":q["nativeObjectiveAnalysis"]["constraintClauses"],"modelRevision":q["nativeObjectiveAnalysis"]["modelRevision"]},
        "userSuppliedGraph":false,"noValuesInvented":true,
        "objectiveSemanticEquivalenceIndependentlyEstablished":false,"actualExecutionEstablished":false,"externalEffectsAuthorized":false,"ownerReviewRequired":true});
    if q["priorUnifiedExperienceGraph"].is_object(){body["actualUnifiedExperienceSearchPrior"]=json!({"experienceGraphDigest":q["priorUnifiedExperienceGraph"]["digest"],"boundedTypedClosureOrder":experience_priority,"actualCurrentTypedProducerLinkOrder":experience_links.iter().map(|(key,value)|json!([key,value])).collect::<Vec<_>>(),"currentSemanticBindingAndSourceEvidenceStillRequired":true,"alternativesPrunedByPrior":false});if q["priorUnifiedExperienceGraph"]["body"]["actualCausalGapAcquisitionObligations"].as_array().is_some_and(|a|!a.is_empty()){body["actualUnifiedExperienceAcquisitionObligations"]=q["priorUnifiedExperienceGraph"]["body"]["actualCausalGapAcquisitionObligations"].clone();}}
    if status!="review-source-derived-workflow"&&multi.is_none(){
        if let Some(recurrent)=recurrence::propose(q,caps,&observed,&inputs,&body,c)?{
            return Ok(json!({"state":"review-source-derived-workflow","body":recurrent,"digest":sha(&recurrent.to_string()),"externalEffectsAuthorized":false}));
        }
    }
    Ok(json!({"state":status,"body":body,"digest":sha(&body.to_string()),"externalEffectsAuthorized":false}))
}
