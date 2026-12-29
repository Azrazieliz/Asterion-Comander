//! Native source-role composition across multiple different intermediate
//! representations. Join actual source receipts on compatible named original
//! input roles, not on equal row indices or guessed semantic equivalence.
//! Discover a function of multiple existing producer results using the same
//! open native synthesis kernel and replay separate original local cases.
use super::*;

type Observation=(Value,Value,Value);
#[derive(Clone)]
pub(super) struct JointAdapter{
    pub(super) expression:Value,
    pub(super) dependencies:BTreeSet<usize>,
    pub(super) evidence:Value,
}
pub(super) type JointAdapters=BTreeMap<(usize,String),Vec<JointAdapter>>;

fn stop(c:&AtomicBool)->Result<(),String>{if c.load(Ordering::Acquire){Err("E_CANCELLED: native joint observed source roles".into())}else{Ok(())}}
fn row_key(input:&Value,names:&[String])->Option<String>{
    input.as_object()?;Some(json!(names.iter().map(|name|input.get(name)).collect::<Option<Vec<_>>>()?).to_string())
}
fn compatible(a:&Value,b:&Value)->bool{
    a["kind"]!="any"&&b["kind"]!="any"&&(control_source_compiler::value_projection::implies(a,b).unwrap_or(false)||control_source_compiler::value_projection::implies(b,a).unwrap_or(false))
}
fn stage_field(index:usize)->String{format!("stage_{index}")}

/// For each consumer observation, obtain the unique producer output under
/// the exact named shared input projection. Independent producer calls with
/// conflicting values under that projection are not joined.
fn joined_indices(producer:&Mechanism,consumer:&Mechanism,role:&str,p:&[Observation],r:&[Observation],b:&mut Budget,c:&AtomicBool)->Result<Option<(Vec<String>,Vec<Option<usize>>)>,String>{
    let Some(a)=root_input(&producer.input)else{return Ok(None);};
    let Some(z)=root_input(&consumer.input)else{return Ok(None);};
    let shared=a.iter().filter(|(k,t)|k.as_str()!=role&&!source_projection::record_field_optional(&producer.input,k)&&!source_projection::record_field_optional(&consumer.input,k)&&z.get(*k).is_some_and(|s|compatible(t,s))).map(|(k,_)|k.clone()).collect::<Vec<_>>();
    if shared.is_empty(){return Ok(None);}
    let mut keys=BTreeMap::<String,Option<usize>>::new();
    for (i,row) in p.iter().enumerate(){stop(c)?;b.spend(1,1)?;let Some(key)=row_key(&row.0,&shared)else{continue;};
        match keys.get_mut(&key){None=>{keys.insert(key,Some(i));},Some(slot)=>{if slot.is_some_and(|prior|p[prior].1!=row.1){*slot=None;}}}
    }
    let mut actual_keys=BTreeSet::new();
    let mut out=vec![];
    for row in r{stop(c)?;b.spend(1,1)?;let index=row_key(&row.0,&shared).and_then(|key|{let i=keys.get(&key).copied().flatten()?;actual_keys.insert(key);Some(i)});out.push(index);}
    // A constant shared attribute is not a usable observed matching key.
    if actual_keys.len()<2||out.iter().flatten().count()<5{return Ok(None);}
    Ok(Some((shared,out)))
}

struct JointCases{inputs:Vec<Value>,outputs:Vec<Value>,receipts:Vec<Value>,conflicting_ordinals:BTreeSet<usize>}
fn collect_cases(indices:&[usize],pairs:&BTreeMap<usize,(Vec<String>,Vec<Option<usize>>)>,rows:&[Vec<Observation>],consumer:usize,role:&str,b:&mut Budget,c:&AtomicBool)->Result<Option<JointCases>,String>{
    let mut joined=BTreeMap::<String,(Value,Value,Value)>::new();let mut conflicting_keys=BTreeSet::new();
    for (i,row) in rows[consumer].iter().enumerate(){
        stop(c)?; b.spend(1,indices.len()as u64)?;
        let Some(expected)=row.0.get(role)else{continue;};
        let mut inputs=BTreeMap::new();let mut witnesses=vec![];
        for j in indices{
            let Some((shared,match_rows))=pairs.get(j)else{continue;};
            let Some(k)=match_rows.get(i).copied().flatten()else{continue;};
            let p=&rows[*j][k];
            inputs.insert(stage_field(*j),p.1.clone());
            witnesses.push(json!({"actualOriginalProducerStage":j,"actualOriginalSharedNamedInputRoles":shared,
                "actualOriginalProducerInput":p.0,"actualOriginalProducerOutput":p.1,"actualOriginalProducerNativeReceipt":p.2}));
        }
        if inputs.len()!=indices.len(){continue;}
        let input=json!(inputs);let key=input.to_string();
        if let Some((_,prior,_))=joined.get(&key){if prior!=expected{conflicting_keys.insert(key);}continue;}
        joined.insert(key,(input,expected.clone(),json!({"actualOriginalConsumerInput":row.0,"actualOriginalConsumerOutput":row.1,
            "actualOriginalConsumerNativeReceipt":row.2,"actualOriginalConsumerInputRole":role,
            "actualOriginalConsumerInputRoleValue":expected,"actualOriginalProducerWitnesses":witnesses})));
    }
    if joined.len()<5{return Ok(None);}
    let mut cases=JointCases{inputs:vec![],outputs:vec![],receipts:vec![],conflicting_ordinals:BTreeSet::new()};
    for (key, (input,output,witness)) in joined{if conflicting_keys.contains(&key){cases.conflicting_ordinals.insert(cases.inputs.len());}cases.inputs.push(input);cases.outputs.push(output);cases.receipts.push(witness);}
    // Partition is determined solely by the exact input tuples. A conflict
    // in the reserved partition is not consulted during fit or role choice.
    if cases.conflicting_ordinals.iter().any(|i|*i<cases.inputs.len()-2){return Ok(None);}
    // Bound the actual observations retained, not a fictional row count.
    b.memory(&json!([cases.inputs,cases.outputs,cases.receipts]))?;
    Ok(Some(cases))
}

/// To distinguish a genuinely joint operator from accidental correlated
/// observations, each claimed producer has a witnessed change to the target
/// while the other producers' observed result tuple stays fixed. This is
/// local source-derived distinction, not a causal world claim.
fn variation(indices:&[usize],cases:&JointCases,b:&mut Budget,c:&AtomicBool)->Result<Option<Value>,String>{
    let mut proof=vec![];
    for j in indices{
        stop(c)?;
        let own=stage_field(*j);
        let mut groups=BTreeMap::<String,Vec<usize>>::new();
        let mut distinct=None;
        for (i,input) in cases.inputs.iter().take(cases.inputs.len()-2).enumerate(){
            stop(c)?;b.spend(1,1)?;
            let Some(fields)=input.as_object()else{return Ok(None);};
            let key=json!(fields.iter().filter(|(k,_)|*k!=&own).collect::<BTreeMap<_,_>>()).to_string();
            let peers=groups.entry(key).or_default();
            for before in peers.iter(){stop(c)?;b.spend(1,1)?;if cases.inputs[*before][&own]!=input[&own]&&cases.outputs[*before]!=cases.outputs[i]{distinct=Some((*before,i));break;}}
            if distinct.is_some(){break;}peers.push(i);
        }
        let Some((before,after))=distinct else{return Ok(None);};
        proof.push(json!({"actualProducerStage":j,"actualEarlierSourceCaseOrdinal":before,"actualLaterSourceCaseOrdinal":after,"allOtherObservedProducerResultsMatched":true,"actualOriginalRoleValuesDiffer":true}));
    }
    Ok(Some(json!(proof)))
}
fn projection(v:&Value,indices:&BTreeSet<usize>)->Result<Value,String>{
    if v["op"]=="const"{return Ok(v.clone());}
    if v["op"]=="input"{
        let path=v["path"].as_str().ok_or("E_INTEGRITY: inferred joint role input has no exact path")?;
        if path.is_empty(){return Ok(json!({"op":"record","fields":indices.iter().map(|j|(stage_field(*j),json!({"op":"var","name":format!("graph_stage_{j}")}))).collect::<BTreeMap<_,_>>()}));}
        let remainder=path.strip_prefix('/').ok_or("E_INTEGRITY: joint input is not a source projection")?;
        let (head,tail)=remainder.find('/').map_or((remainder,None),|i|(&remainder[..i],Some(&remainder[i..])));
        let j=head.strip_prefix("stage_").and_then(|x|x.parse::<usize>().ok()).filter(|j|indices.contains(j)).ok_or("E_INTEGRITY: inferred joint role requires unobserved producer")?;
        let prior=json!({"op":"var","name":format!("graph_stage_{j}")});
        return Ok(match tail{None=>prior,Some(path)=>json!({"op":"get","value":prior,"path":path})});
    }
    Ok(match v{Value::Object(o)=>Value::Object(o.iter().map(|(k,x)|Ok((k.clone(),projection(x,indices)?))).collect::<Result<serde_json::Map<String,Value>,String>>()?),
        Value::Array(a)=>Value::Array(a.iter().map(|x|projection(x,indices)).collect::<Result<Vec<_>,_>>()?),_=>v.clone()})
}
fn reserved_stage_names(v:&Value)->bool{
    if v["op"]=="const"{return false;}
    match v{Value::String(s)=>s.starts_with("graph_stage_"),Value::Object(o)=>o.values().any(reserved_stage_names),Value::Array(a)=>a.iter().any(reserved_stage_names),_=>false}
}
fn uses(v:&Value,indices:&mut BTreeSet<usize>){
    if v["op"]=="const"{return;}
    if v["op"]=="var"{if let Some(j)=v["name"].as_str().and_then(|n|n.strip_prefix("graph_stage_")).and_then(|n|n.parse::<usize>().ok()){indices.insert(j);}}
    match v{Value::Object(o)=>for x in o.values(){uses(x,indices)},Value::Array(a)=>for x in a{uses(x,indices)},_=>{}}
}
fn synthesize(q:&Value,objective:&str,root:&str,consumer:usize,role:&str,indices:&[usize],cases:&JointCases,variation:&Value,target:&Value,b:&mut Budget,c:&AtomicBool)->Result<Option<JointAdapter>,String>{
    use super::super::super::repository_system_invention::Example;
    let split=cases.inputs.len()-2;
    let fit=cases.inputs[..split].iter().zip(&cases.outputs[..split]).map(|(i,o)|Example{input:i.clone(),output:o.clone(),span:(0,0)}).collect::<Vec<_>>();
    let pin=digest("control.application.joint-role.original-fit",&json!([hash(objective),consumer,role,indices,&cases.receipts[..split]]))?;
    let task=json!({"sourceRoot":format!("{root}:joint-source-role:{pin}"),"objective":objective,
        "grant":{"steps":b.remaining_steps(),"primitiveWork":b.remaining_primitive(),"memoryBytes":q["grant"]["memoryBytes"].as_u64().unwrap_or(128<<20)}});
    let Some(candidate)=super::super::super::repository_system_invention::invent_source_role_adapter(&task,&fit,b,c)?else{return Ok(None);};
    let p=&candidate["program"];analysis::pure_closed(p)?;
    if p["functions"].as_object().is_some_and(|f|!f.is_empty())||reserved_stage_names(&p["body"]){return Ok(None);}
    let claimed=indices.iter().copied().collect::<BTreeSet<_>>();
    let expression=projection(&p["body"],&claimed)?;
    let mut actual=BTreeSet::new();uses(&expression,&mut actual);if actual!=claimed{return Ok(None);}
    let mut reviews=vec![];
    for k in 0..cases.inputs.len(){
        stop(c)?;if cases.conflicting_ordinals.contains(&k){return Ok(None);}
        let observation=match b.run(p,&cases.inputs[k],c){Ok(r)=>r,Err(e)if e.starts_with("E_CANCELLED")||e.starts_with("E_RESOURCE")=>return Err(e),Err(_)=>return Ok(None)};
        let output=&observation["output"];
        if output!=&cases.outputs[k]||!source_projection::matches_value_shape(target,output)?{return Ok(None);}
        reviews.push(json!({"actualSourceCaseOrdinal":k,"actualReservedFromAdapterConstruction":k>=split,
          "actualProducedValue":output,"actualNativeExecutionReceipt":observation["receipt"],"matched":true}));
    }
    Ok(Some(JointAdapter{expression:expression.clone(),dependencies:claimed.clone(),evidence:json!({
        "actualOriginalConsumerStage":consumer,"actualOriginalConsumerInputRole":role,"actualOriginalProducerStages":claimed,
        "actualOriginalSourceRoleFitDigest":pin,"actualSourceJoinedObservationReceipts":cases.receipts,
        "actualConditionalDistinctProducerVariationWitnesses":variation,"actualJointSourceRoleProgram":p,
        "actualInventedRepresentationExpression":expression,"actualNativeRepresentationConstruction":candidate["construction"],
        "actualOriginalLocalSourceCaseReplays":reviews,"actualLocalReservedRowCount":cases.inputs.len()-split,
        "actualJoinedSourceRoleProjectionMatched":true,"actualIndependentWholeOriginalObjectiveMeaningEstablished":false,
        "externalEffectsAuthorized":false})}))
}

/// A lazy original producer subset iterator: only the current combination
/// and exact inventory are resident, never the exponential candidate list.
struct CandidateSets{members:Vec<usize>,positions:Vec<usize>,full_pending:bool}
impl CandidateSets{
    fn new(members:Vec<usize>)->Self{Self{members,positions:vec![0,1],full_pending:true}}
}
impl Iterator for CandidateSets{
    type Item=Vec<usize>;
    fn next(&mut self)->Option<Self::Item>{
        if self.full_pending{self.full_pending=false;return Some(self.members.clone());}
        let n=self.members.len();let k=self.positions.len();if k>=n{return None;}
        let result=self.positions.iter().map(|p|self.members[*p]).collect::<Vec<_>>();
        let mut advanced=false;
        for i in (0..k).rev(){if self.positions[i]<n-k+i{self.positions[i]+=1;for j in i+1..k{self.positions[j]=self.positions[j-1]+1;}advanced=true;break;}}
        if !advanced{self.positions=(0..k+1).collect();}
        Some(result)
    }
}
/// Search available source combinations over actual local original cases.
/// Candidate sets can grow to all relevant producers; the native work and
/// memory budgets, not a fixed pair/tuple arity, admit their exploration.
pub(super) fn acquire(q:&Value,objective:&str,root:&str,nodes:&[Node],selected:&Selection,relations:&BTreeSet<(u64,u64)>,b:&mut Budget,c:&AtomicBool)->Result<(JointAdapters,Value),String>{
    let rows=selected.choices.iter().map(|m|m.as_ref().map(latent_representation_search::source_rows).unwrap_or_default()).collect::<Vec<_>>();
    if rows.iter().filter(|rows|rows.len()>=5).count()<3{return Ok((JointAdapters::new(),json!({"actualJointSourceObservationExtentInsufficient":true})));}
    let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(128<<20);
    let mut observation_bytes=0u64;
    for row in rows.iter().flatten(){for v in [&row.0,&row.1,&row.2]{observation_bytes=observation_bytes.saturating_add(super::super::super::resident_bytes(v)?.saturating_mul(2));}}
    if observation_bytes>memory/8{return Ok((JointAdapters::new(),json!({"actualJointSourceObservationMemoryRenewalRequired":true,"actualOriginalObservationResidentBytes":observation_bytes}))); }
    let mut out=JointAdapters::new();let mut reports=vec![]; let mut examined=0u64; let mut incomplete=false;let mut retained_bytes=0u64;
    'consumers: for (i,consumer) in selected.choices.iter().enumerate(){
        let Some(consumer)=consumer else{continue;};if rows[i].len()<5{continue;}
        let Some(args)=root_input(&consumer.input)else{continue;};
        for (role,target) in args{
            stop(c)?;
            if source_projection::record_field_optional(&consumer.input,role){continue;}
            if b.remaining_steps()<512||b.remaining_primitive()<4096{incomplete=true;break 'consumers;}
            let relevant=selected.choices.iter().enumerate().filter(|(j,m)|*j!=i&&m.is_some()&&nodes[*j].span.0<nodes[i].span.0&&relation_possible(nodes,*j,i,relations)&&rows[*j].len()>=5).map(|(j,_)|j).collect::<Vec<_>>();
            if relevant.len()<2{continue;}
            let shapes=relevant.iter().map(|j|(*j,&selected.choices[*j].as_ref().unwrap().output)).collect::<Vec<_>>();
            if matches!(structural_adapter::resolve(&shapes,role,target),structural_adapter::Resolution::Unique(_)){continue;}
            let mut pairs=BTreeMap::new();
            for j in relevant{
                match joined_indices(selected.choices[j].as_ref().unwrap(),consumer,role,&rows[j],&rows[i],b,c){
                    Ok(Some(pair))=>{pairs.insert(j,pair);},Ok(None)=>{},Err(e)if e.starts_with("E_RESOURCE")=>{incomplete=true;break 'consumers;},Err(e)=>return Err(e)
                }
            }
            if pairs.len()<2{continue;}
            let viable=pairs.keys().copied().collect::<Vec<_>>();
            // Try the complete admitted joint representation first, then
            // progressively enumerate smaller source combinations. A direct
            // source-conditioned proof constrains every included producer.
            for indices in CandidateSets::new(viable){
                stop(c)?;
                if b.remaining_steps()<512||b.remaining_primitive()<4096{incomplete=true;break 'consumers;}
                b.spend(1,1)?;examined+=1;
                let cases=match collect_cases(&indices,&pairs,&rows,i,role,b,c){Ok(Some(v))=>v,Ok(None)=>continue,Err(e)if e.starts_with("E_RESOURCE")=>{incomplete=true;break 'consumers;},Err(e)=>return Err(e)};
                let distinction=match variation(&indices,&cases,b,c){Ok(Some(v))=>v,Ok(None)=>continue,Err(e)if e.starts_with("E_RESOURCE")=>{incomplete=true;break 'consumers;},Err(e)=>return Err(e)};
                let mut child=match b.investigation_slice(2){Ok(v)=>v,Err(_)=>{incomplete=true;break 'consumers;}};
                let trial=synthesize(q,objective,root,i,role,&indices,&cases,&distinction,target,&mut child,c);
                b.settle_investigation(&child)?;
                match trial{
                    Ok(Some(mut adapter))=>{
                        adapter.evidence["actualOriginalProducerProgramDigests"]=json!(indices.iter().map(|j|(*j,&selected.choices[*j].as_ref().unwrap().identity)).collect::<BTreeMap<_,_>>());
                        adapter.evidence["actualOriginalConsumerProgramDigest"]=json!(consumer.identity);
                        let cost=super::super::super::resident_bytes(&adapter.evidence)?.saturating_add(super::super::super::resident_bytes(&adapter.expression)?).saturating_mul(2);
                        if retained_bytes.saturating_add(cost).saturating_add(observation_bytes)>memory/4{
                            incomplete=true;reports.push(json!({"actualProducerStages":indices,"actualConsumerStage":i,"actualConsumerRole":role,"actualJointSourceWitnessMemoryRenewalRequired":true}));break;
                        }
                        let alternatives=out.entry((i,role.clone())).or_insert_with(Vec::new);
                        if !alternatives.iter().any(|old|old.expression==adapter.expression){retained_bytes=retained_bytes.saturating_add(cost);alternatives.push(adapter);}
                    },Ok(None)=>{},Err(e)if e.starts_with("E_RESOURCE")=>{incomplete=true;reports.push(json!({"actualProducerStages":indices,"actualConsumerStage":i,"actualConsumerRole":role,"actualNativeJointSynthesisDeferred":e}));},Err(e)=>return Err(e)
                }
            }
        }
    }
    let summaries=out.iter().map(|((consumer,role),alternatives)|json!({"actualConsumerStage":consumer,"actualConsumerRole":role,
        "actualJointRoleAlternatives":alternatives.iter().map(|a|json!({"expression":a.expression,"dependencies":a.dependencies,
        "actualRoleEvidenceDigest":hash(&a.evidence.to_string())})).collect::<Vec<_>>() })).collect::<Vec<_>>();
    Ok((out,json!({"actualOriginalJointSourceCombinationsExamined":examined,"actualJointSourceAdapterAlternatives":summaries,
        "actualPendingSourceRoleSynthesis":reports,"actualJointSourceRoleSearchCompleteWithinGrant":!incomplete,
        "actualIndependentWholeApplicationLabelsConsulted":false,"externalEffectsAuthorized":false})))
}

/// Reconstruct feasible public input probes from the *same* original joined
/// local observations. Do not select unrelated producer and consumer rows
/// by common seed position. Preserve original joined public values wherever
/// a stage really uses a public input; unknown additional public ports may
/// use the established native boundary probe generator, not invented source
/// labels. Actual full stage replay still decides whether the probe works.
pub(super) fn source_probes(args:&[BTreeMap<String,Binding>],public_shape:&Value,b:&mut Budget,c:&AtomicBool)->Result<Vec<Value>,String>{
    let mut out=vec![];let mut seen=BTreeSet::new();let mut bytes=0u64;
    for bindings in args{
        for binding in bindings.values(){
            stop(c)?;
            let Binding::Invented{source,..}=binding else{continue;};
            if source["actualJoinedSourceRoleProjectionMatched"]!=true{continue;}
            let Some(consumer)=source["actualOriginalConsumerStage"].as_u64().and_then(|v|usize::try_from(v).ok())else{continue;};
            for witness in source["actualSourceJoinedObservationReceipts"].as_array().into_iter().flatten(){
                stop(c)?;
                if b.remaining_steps()<32||b.remaining_primitive()<256{return Ok(out);}
                b.spend(1,1)?;
                let stage_inputs=std::iter::once((consumer,&witness["actualOriginalConsumerInput"])).chain(witness["actualOriginalProducerWitnesses"].as_array().into_iter().flatten().filter_map(|row|Some((usize::try_from(row["actualOriginalProducerStage"].as_u64()?).ok()?,row.get("actualOriginalProducerInput")?))));
                let mut public_values=BTreeMap::<String,Value>::new();let mut consistent=true;
                for (i,input) in stage_inputs{
                    let Some(bindings)=args.get(i)else{consistent=false;break;};
                    for (field,role) in bindings{
                        let Binding::Public(key)=role else{continue;};
                        let Some(value)=input.get(field)else{consistent=false;break;};
                        if public_values.get(key).is_some_and(|old|old!=value){consistent=false;break;}
                        public_values.insert(key.clone(),value.clone());
                    }
                    if !consistent{break;}
                }
                if !consistent{continue;}
                let Some(mut value)=boundary_value(public_shape,out.len(),0)else{continue;};
                for(k,v)in public_values{value[k]=v;}
                if !source_projection::matches_value_shape(public_shape,&value)?{continue;}
                if seen.insert(value.to_string()){bytes=bytes.saturating_add(super::super::super::resident_bytes(&value)?.saturating_mul(4));if bytes>b.memory_limit()/8{return Ok(out);}out.push(value);}
            }
        }
    }
    Ok(out)
}
