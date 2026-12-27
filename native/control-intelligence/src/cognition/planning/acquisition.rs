//! Acquire relational transition hypotheses from actual changes, aligning
//! action-linked roles independently of irrelevant context and lexical order.
//! All matching bindings must agree on each observed result; held-out evidence
//! is separated from fit and never grants execution authority.
use super::*;

fn roles(value:&Value,path:&str,out:&mut Vec<(String,Value)>){
    out.push((path.to_owned(),value.clone()));
    match value{
        Value::Array(values)=>for(i,v)in values.iter().enumerate(){roles(v,&format!("{path}/{i}"),out);},
        Value::Object(fields)=>for(k,v)in fields{roles(v,&format!("{path}/{}",k.replace('~',"~0").replace('/',"~1")),out);},
        _=>{}
    }
}
fn relational_role(atom:&Atom,action:&[(String,Value)])->String{
    let arguments=atom.arguments.iter().map(|term|{
        let matched=action.iter().filter(|(_,value)|value==term).map(|(path,_)|path.as_str()).collect::<Vec<_>>();
        if !matched.is_empty(){json!({"actionRoles":matched})}else{json!({"unbound":match term{Value::Null=>"null",Value::Bool(_)=>"boolean",Value::Number(_)=>"number",Value::String(_)=>"string",Value::Array(_)=>"array",Value::Object(_)=>"object"}})}
    }).collect::<Vec<_>>();
    json!({"predicate":atom.predicate,"negative":atom.negative,"arguments":arguments}).to_string()
}
fn align(shapes:&[Value])->Result<(Vec<Value>,Value),String>{
    let mut aligned=shapes.iter().map(|s|json!({"action":s["action"],"preconditions":[],"add":[],"delete":[]})).collect::<Vec<_>>();
    let anchors=shapes.iter().map(|s|{let mut result=Vec::new();roles(&s["action"],"",&mut result);result}).collect::<Vec<_>>();
    let mut omitted=0usize;let mut ambiguous=0usize;let mut retained=0usize;
    for field in ["preconditions","add","delete"]{
        let mut groups=Vec::new();let mut keys=BTreeSet::new();
        for (i,s) in shapes.iter().enumerate(){
            let atoms:Vec<Atom>=decode(&s[field],"observed relational change")?;
            let mut rows:BTreeMap<String,Vec<Atom>>=BTreeMap::new();
            for atom in atoms{let key=relational_role(&atom,&anchors[i]);keys.insert(key.clone());rows.entry(key).or_default().push(atom);}
            groups.push(rows);
        }
        for key in keys{
            let mut rows=groups.iter().map(|g|g.get(&key).cloned().unwrap_or_default()).collect::<Vec<_>>();
            // Exactly shared ground tuples have an unambiguous alignment even
            // when several instances share a role signature.
            let common=rows[0].iter().filter(|atom|rows.iter().all(|other|other.contains(atom))).cloned().collect::<Vec<_>>();
            for atom in common{
                for(i,row)in rows.iter_mut().enumerate(){
                    aligned[i][field].as_array_mut().unwrap().push(json!(atom));row.retain(|a|a!=&atom);
                }
                if field=="preconditions"{retained+=1;}
            }
            if rows.iter().all(Vec::is_empty){continue;}
            if rows.iter().all(|r|r.len()==1){
                for(i,row)in rows.iter().enumerate(){aligned[i][field].as_array_mut().unwrap().push(json!(row[0]));}
                if field=="preconditions"{retained+=1;}
            }else if field=="preconditions"{
                // Absence from the repeated observations does not prove a
                // condition unnecessary. Disclose the unresolved context and
                // qualify only by actual fit/held-out transition replay.
                omitted+=rows.iter().map(Vec::len).sum::<usize>();
                if rows.iter().any(|r|r.len()>1){ambiguous+=1;}
            }else{return Err("E_ACQUISITION: changed effects have different or ambiguous action-role alignment; additional evidence required".into());}
        }
    }
    Ok((aligned,json!({"method":"action-role and exact-common relational alignment","sharedPreconditions":retained,
        "unsharedPreconditionOccurrences":omitted,"ambiguousPreconditionGroups":ambiguous,"omittedContextProvenIrrelevant":false})))
}
#[derive(Clone,Debug,Serialize,Deserialize)]
struct LearningState {
    schema:String,operator:Operator,validation:Vec<Transition>,index:usize,
    stack:Vec<MatchFrame>,started:bool,outcomes:Vec<Value>,work:u64,
    observations_used:usize,generalized_variables:BTreeSet<String>,
    #[serde(default)]fit_count:usize,
    #[serde(default)]fit_outcomes:Vec<Value>,
    #[serde(default)]any_match:bool,
    #[serde(default)]alignment:Value,
    #[serde(default)]assessment_policy:u8,
}
fn start(q:&Value)->Result<LearningState,String>{
    let fit:Vec<Transition>=decode(&q["observations"],"transition observations")?;
    let mut validation:Vec<Transition>=decode(q.get("validation").unwrap_or(&json!([])),"independent transition validation")?;
    if fit.len()<2{return Err("E_ACQUISITION: at least two source-grounded transitions required for generalization".into());}
    let fit_sources=fit.iter().map(|t|t.source.clone()).collect::<BTreeSet<_>>();
    let mut identities=BTreeSet::new();for t in fit.iter().chain(&validation){if !identities.insert(&t.id){return Err("E_ID: independent transition identities".into());}}
    if validation.iter().any(|v|fit_sources.contains(&v.source)){return Err("E_EVALUATION: acquisition and validation sources overlap".into());}
    let shapes=fit.iter().map(transition_shape).collect::<Result<Vec<_>,_>>()?;
    let (aligned,alignment)=align(&shapes)?;
    let generalized=anti_unify(&aligned)?;
    let operator=Operator{id:digest("control.acquired.transition",&generalized)?,action:generalized["action"].clone(),
        preconditions:decode(&generalized["preconditions"],"aligned precondition structure")?,add:decode(&generalized["add"],"aligned add effects")?,delete:decode(&generalized["delete"],"aligned delete effects")?,
        sources:fit_sources.into_iter().collect(),constraints:vec![],independently_qualified:false};
    validate_operator(&operator)?;
    let fit_count=fit.len();let mut cases=fit;cases.append(&mut validation);
    for t in &mut cases{transition_shape(t)?;t.before=canonical(std::mem::take(&mut t.before));t.after=canonical(std::mem::take(&mut t.after));}
    Ok(LearningState{schema:"asterion.control.transition-acquisition/1".into(),operator,validation:cases,index:0,stack:vec![],started:false,outcomes:vec![],work:0,observations_used:fit_count,generalized_variables:variables(&generalized),
        fit_count,fit_outcomes:vec![],any_match:false,alignment,assessment_policy:1})
}
pub(super) fn execute(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
    let mut s=if let Some(v)=q.get("checkpoint"){
        let s:LearningState=decode(v,"transition learning checkpoint")?;
        if s.schema!="asterion.control.transition-acquisition/1"||s.index>s.validation.len()||s.fit_count>s.validation.len()||s.assessment_policy>1||
            s.fit_outcomes.len()!=s.index.min(s.fit_count)||s.outcomes.len()!=s.index.saturating_sub(s.fit_count){return Err("E_VERSION: transition learning continuation".into());}
        validate_operator(&s.operator)?;s
    }else{start(q)?};
    let grant=q.get("workGrant").map_or(Ok(10000),|v|v.as_u64().ok_or("E_TYPE: workGrant"))?;
    let memory=q.get("memoryBytes").map_or(Ok(64u64<<20),|v|v.as_u64().filter(|&n|n>0).ok_or("E_TYPE: memoryBytes"))?;
    let start=s.work;let admitted=serde_json::to_vec(&s).map_err(|e|e.to_string())?.len()as u64*8;
    let mut reason="work-grant";
    while s.index<s.validation.len()&&s.work-start<grant{
        if cancel.load(Ordering::Acquire){reason="cancelled";break;}if admitted>memory{reason="memory-grant";break;}
        let t=&s.validation[s.index];let world=&t.before;let mut outcome=None;
        if !s.started{let mut b=Bindings::new();if unify(&s.operator.action,&t.action,&mut b)?{s.stack.push(MatchFrame{premise:0,candidate:0,bindings:b,remaining:None,selected:None});}s.started=true;}
        else if let Some(mut f)=s.stack.pop(){
            if f.premise==s.operator.preconditions.len(){if let Some((after,_))=apply_operator(world,&s.operator,&f.bindings)?{
                if after==t.after{s.any_match=true;}else{outcome=Some(false);}
            }}
            else if let Some(candidate)=world.get(f.candidate){f.candidate+=1;s.stack.push(f.clone());let mut b=f.bindings;
                if unify_atom(&s.operator.preconditions[f.premise],candidate,&mut b)?{s.stack.push(MatchFrame{premise:f.premise+1,candidate:0,bindings:b,remaining:None,selected:None});}
            }
        }else{outcome=Some(s.any_match);}
        if let Some(passed)=outcome{
            let row=json!({"id":t.id,"source":t.source,"predictedTransitionMatches":passed});
            if s.index<s.fit_count{s.fit_outcomes.push(row);}else{s.outcomes.push(row);}
            s.index+=1;s.started=false;s.any_match=false;s.stack.clear();
        }
        s.work=s.work.checked_add(1).ok_or("E_RESOURCE: transition learning work counter")?;
    }
    let complete=s.index==s.validation.len();
    let fit_pass=s.fit_outcomes.iter().all(|v|v["predictedTransitionMatches"]==true);
    let selected=complete&&fit_pass&&!s.outcomes.is_empty()&&s.outcomes.iter().all(|v|v["predictedTransitionMatches"]==true);
    Ok(json!({"state":if !complete{"suspended"}else if !fit_pass{"hypothesis-refuted"}else if selected{"generalized-and-validated-on-supplied-evidence"}else if s.outcomes.is_empty(){"generalized-awaiting-independent-evidence"}else{"hypothesis-refuted"},
        "complete":complete,"operator":s.operator,"validation":s.outcomes,"fitReplay":s.fit_outcomes,"observationsUsed":s.observations_used,"generalizedVariables":s.generalized_variables,
        "alignment":s.alignment,"allMatchingBindingsChecked":selected&&s.assessment_policy==1,"assessmentCriterion":"every applicable binding must predict the observed result; a mismatching binding refutes the hypothesis","progress":{"workThisGrant":s.work-start,"workTotal":s.work,"previousWorkReplayed":0},"reason":if complete{Value::Null}else{json!(reason)},"checkpoint":s,
        "acquiredScope":"parameterized relational transition hypothesis","causalNecessityEstablished":false,"nativeConstructed":true,"canonicalWrite":false,"hostAuthorityGranted":false}))
}
