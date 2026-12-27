//! Derive *new* carried-state representations, not merely choose an existing
//! input/output record. Anonymous registers are typed from actual observed
//! interfaces, including repeated independent registers of the same type.
//! Their initializers, transitions, termination and output projections are
//! invented by the common typed grammar and independently assessed later.
use super::*;
#[derive(Default)]struct Role{shape:Value,actual_sources:BTreeSet<String>,output:bool,input:bool}
fn atom(s:&Value)->Option<Value>{Some(match s["kind"].as_str()?{
 "integer"=>json!({"kind":"integer"}),"unsignedInteger"=>json!({"kind":"unsignedInteger"}),"number"=>json!({"kind":"number"}),"boolean"=>json!({"kind":"boolean"}),"string"=>json!({"kind":"string"}),"null"=>json!({"kind":"null"}),
 "array"=>json!({"kind":"array","items":s["items"]}),"record"=>s.clone(),_=>return None})}
fn collect(s:&Value,root:&str,role:&str,is_output:bool,is_input:bool,rows:&mut BTreeMap<String,Role>){if let Some(shape)=atom(s){let key=shape.to_string();let found=rows.entry(key).or_insert_with(||Role{shape,..Default::default()});found.actual_sources.insert(format!("{root}:{role}"));found.output|=is_output;found.input|=is_input;}
 if let Some(fields)=s["fields"].as_object(){for(k,v)in fields{if !source_projection::record_field_optional(s,k){collect(v,root,&format!("{role}/{}",escape(k)),is_output,is_input,rows);}}}if s["kind"]=="array"{collect(&s["items"],root,&format!("{role}/item"),is_output,is_input,rows);}}
fn candidate(roles:&[&Role],indices:&[usize])->Value{json!({"kind":"record","fields":indices.iter().enumerate().map(|(i,j)|(format!("carry_{i}"),roles[*j].shape.clone())).collect::<BTreeMap<_,_>>(),"additional":false})}
pub(super) fn derive(input:&Value,output:&Value,donors:&[Donor],existing:&BTreeMap<String,Value>,steps:u64,memory:u64,c:&AtomicBool)->Result<(Vec<Value>,Value),String>{
 let mut atoms=BTreeMap::new();collect(input,"original-fit","input",false,true,&mut atoms);collect(output,"original-fit","output",true,false,&mut atoms);for d in donors{collect(&d.return_shape,&d.root,"return",false,false,&mut atoms);for(k,v)in &d.names{collect(v,&d.root,&format!("input/{k}"),false,false,&mut atoms);}}
 let mut roles=atoms.values().filter(|r|r.shape["kind"]!="record"&&r.shape["kind"]!="null").collect::<Vec<_>>();roles.sort_by_key(|r|(std::cmp::Reverse(r.output),std::cmp::Reverse(r.input),std::cmp::Reverse(r.actual_sources.len()),r.shape.to_string()));
 if roles.is_empty(){return Ok((vec![],json!({"actualLatentRegisterShapes":0,"actualLatentRepresentationSearchUnresolved":true})));}let role_rows=roles.iter().map(|r|json!({"shape":r.shape,"actualOriginalSourceRoleIdentities":r.actual_sources,"actualOutputRoleEvidence":r.output,"actualInputRoleEvidence":r.input})).collect::<Vec<_>>();
 // Incremental lexicographic multisets. Width and extent are consequences
 // of admitted work and representation memory, not fixed algorithm sizes.
 // At every width prefer a register that can potentially represent an
 // observed output, then search heterogeneous and repeated input roles.
 let mut width=2usize;let mut indices=vec![0usize;width];let mut result=vec![];let mut attempted=0u64;let mut bytes=0u64;let limit=steps.max(1);let mut pending=false;let mut representation_rows=vec![];
 loop{if c.load(Ordering::Acquire){return Err("E_CANCELLED: native latent state representation invention".into());}if attempted>=limit{pending=true;break;}attempted+=1;
 if indices.iter().any(|i|roles[*i].output)||!roles.iter().any(|r|r.output){let shape=candidate(&roles,&indices);let key=shape.to_string();let cost=(key.len()as u64).saturating_mul(5);
 if bytes.saturating_add(cost)>memory/12{pending=true;break;}if !existing.contains_key(&key){bytes+=cost;representation_rows.push(json!({"actualNewStateShapeDigest":digest("control.repository.latent-state-shape",&shape)?,"actualAnonymousRegisterSourceRoleIndices":indices,"actualRegisterSemanticsEstablished":false}));result.push(shape);}}
 if let Some(pos)=(0..width).rev().find(|i|indices[*i]+1<roles.len()){let next=indices[pos]+1;for x in &mut indices[pos..]{*x=next;}}else{width=width.saturating_add(1);if (width as u64).saturating_mul(32)>memory/12{pending=true;break;}indices=vec![0;width];}
 }
 Ok((result,json!({"actualOriginalStateRoleShapes":role_rows,"actualNewLatentRegisterStateRepresentations":representation_rows,"actualExaminedRegisterProducts":attempted,"actualRepresentationBytesCharged":bytes,"actualDeferredExactRegisterProductFrontier":if pending{json!({"width":width,"nextRoleIndices":indices})}else{Value::Null},"actualLatentRepresentationSearchIncomplete":pending,"actualNovelStateLayoutIsNotBehavioralEvidence":true,"actualOriginalIndependentEvaluationOpened":false})))
}
