//! Goal-directed discovery of actual compositions of independently grounded
//! pure concepts. The frontier contains executed values and exact projections,
//! not guessed meanings. Search invents no program or external capability;
//! a successful derivation is independently replayed by the existing composer.
use super::*;
use std::collections::BTreeSet;
use crate::cognition::{engineering,semantic};

#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
enum Mode{Whole,Fields(Vec<String>),Constant}
impl Mode{fn arity(&self)->usize{match self{Self::Whole=>1,Self::Fields(v)=>v.len(),Self::Constant=>0}}}
#[derive(Clone,Debug,Serialize,Deserialize)]
struct Concept{lexeme:String,program_digest:String,evidence_digest:String,modes:Vec<Mode>}
#[derive(Clone,Debug,Serialize,Deserialize)]
struct Reference{node:usize,path:String}
#[derive(Clone,Debug,Serialize,Deserialize)]
struct Derivation{concept:usize,mode:Mode,refs:Vec<usize>,receipt:Value}
#[derive(Clone,Debug,Serialize,Deserialize)]
struct Node{value:Value,derived:Option<Derivation>}
#[derive(Clone,Debug,Serialize,Deserialize)]
struct Projection{reference:Reference,registered:bool,next_child:usize}
#[derive(Clone,Debug,Serialize,Deserialize)]
struct Trial{concept:usize,mode:Mode,refs:Vec<usize>,pending:Option<Value>}
#[derive(Clone,Debug,Serialize,Deserialize)]
struct Search{
    schema:String,binding:String,catalog:Vec<Concept>,nodes:Vec<Node>,refs:Vec<Reference>,value_keys:BTreeMap<String,usize>,projections:Vec<Projection>,
    old_extent:usize,extent:usize,concept:usize,mode:usize,tuple:Option<Vec<usize>>,tested:BTreeSet<String>,trial:Option<Trial>,
    found:Option<usize>,replay:Option<Value>,verified:Value,work:u64,native_steps:u64,trials:u64,rejected:u64,epochs:u64,digest:String,
}
fn raw_key(v:&Value)->Result<String,String>{Ok(asterion_store::persistence::hash(&serde_json::to_vec(v).map_err(|e|e.to_string())?))}
fn field_pointer(path:&str)->Option<String>{
    let part=path.strip_prefix('/')?.split('/').next()?;let mut result=String::new();let mut chars=part.chars();
    while let Some(c)=chars.next(){if c=='~'{match chars.next(){Some('0')=>result.push('~'),Some('1')=>result.push('/'),_=>return None}}else{result.push(c);}}Some(result)
}
fn safe_value(v:&Value)->bool{
    if !semantic::variables(v).is_empty(){return false;}
    let mut pending=vec![v];while let Some(v)=pending.pop(){if matches!(v["kind"].as_str(),Some("unresolved-lexical-reference"|"prior-concept-result")){return false;}
        match v{Value::Array(a)=>pending.extend(a),Value::Object(o)=>pending.extend(o.values()),_=>{}}}true
}
fn discover(model:&LanguageModel,cancel:&AtomicBool)->Result<Vec<Concept>,String>{
    let mut catalog=Vec::new();let mut seen=BTreeSet::new();
    for (lexeme,rows) in &model.lexical_meanings{for row in rows{
        cancelled(cancel)?;let value=&row.value;
        if value["kind"]!="executable-concept"||value["qualification"]!="source-disjoint finite observation agreement; unrestricted meaning unqualified"||row.sources.is_empty(){continue;}
        let program=text(value,"programDigest")?.to_owned();let evidence=text(value,"evidenceDigest")?.to_owned();
        if program!=engineering::digest("control.engineering.source",&value["program"])?{return Err("E_REVISION: acquired concept program changed".into());}
        let analysis=engineering::analyze_program(&value["program"],None)?;
        if analysis["pure"]!=true||analysis["lexicallyClosed"]!=true||analysis["callsWellBound"]!=true{continue;}
        if !seen.insert((lexeme.clone(),program.clone(),evidence.clone())){continue;}
        let paths=analysis["inputPaths"].as_array().ok_or("E_INVARIANT: pure concept input paths")?;
        let mut modes=Vec::new();if paths.is_empty(){modes.push(Mode::Constant);}else{
            modes.push(Mode::Whole);
            let fields=paths.iter().map(|p|p.as_str().and_then(field_pointer)).collect::<Option<BTreeSet<_>>>();
            if let Some(fields)=fields.filter(|v|!v.is_empty()){modes.push(Mode::Fields(fields.into_iter().collect()));}
        }
        catalog.push(Concept{lexeme:lexeme.clone(),program_digest:program,evidence_digest:evidence,modes});
    }}Ok(catalog)
}
impl Search{
    fn seal(&mut self)->Result<(),String>{self.digest.clear();self.digest=raw_key(&serde_json::to_value(&*self).map_err(|e|e.to_string())?)?;Ok(())}
    fn validate(&self)->Result<(),String>{
        for r in &self.refs{self.at(r)?;}
        for p in &self.projections{self.at(&p.reference)?;}
        if self.value_keys.values().any(|i|*i>=self.refs.len())||self.found.is_some_and(|i|i>=self.refs.len()){
            return Err("E_CHECKPOINT: native goal value cursor".into());
        }
        for (index,node) in self.nodes.iter().enumerate(){if let Some(d)=&node.derived{
            if self.catalog.get(d.concept).is_none_or(|c|!c.modes.contains(&d.mode))||d.refs.len()!=d.mode.arity()||d.refs.iter().any(|id|self.refs.get(*id).is_none_or(|r|r.node>=index)){
                return Err("E_CHECKPOINT: native goal derivation graph".into());}
        }}
        if let Some(t)=&self.trial{if self.catalog.get(t.concept).is_none_or(|c|!c.modes.contains(&t.mode))||t.refs.len()!=t.mode.arity()||t.refs.iter().any(|i|*i>=self.refs.len()){return Err("E_CHECKPOINT: native goal trial cursor".into());}}
        if let Some(tuple)=&self.tuple{if self.catalog.get(self.concept).and_then(|c|c.modes.get(self.mode)).is_none_or(|m|tuple.len()!=m.arity())||tuple.iter().any(|i|*i>=self.extent){return Err("E_CHECKPOINT: native goal enumeration cursor".into());}}
        Ok(())
    }
    fn reference(&self,index:usize)->Result<&Value,String>{let r=self.refs.get(index).ok_or("E_CHECKPOINT: goal value reference")?;self.at(r)}
    fn at(&self,r:&Reference)->Result<&Value,String>{self.nodes.get(r.node).and_then(|n|n.value.pointer(&r.path)).ok_or("E_CHECKPOINT: goal value projection".into())}
    fn input(&self,mode:&Mode,refs:&[usize])->Result<Value,String>{
        if refs.len()!=mode.arity(){return Err("E_CHECKPOINT: goal input shape".into());}
        Ok(match mode{Mode::Whole=>self.reference(refs[0])?.clone(),Mode::Constant=>Value::Null,
            Mode::Fields(fields)=>Value::Object(fields.iter().zip(refs).map(|(key,index)|Ok((key.clone(),self.reference(*index)?.clone()))).collect::<Result<serde_json::Map<_,_>,String>>()?)})
    }
    fn add_node(&mut self,value:Value,derived:Option<Derivation>){let node=self.nodes.len();self.nodes.push(Node{value,derived});self.projections.push(Projection{reference:Reference{node,path:String::new()},registered:false,next_child:0});}
    fn project(&mut self,target:&Value)->Result<(),String>{
        let Some(mut item)=self.projections.pop()else{return Ok(());};
        if !item.registered{
            let value=self.at(&item.reference)?;let key=raw_key(value)?;
            if let Some(index)=self.value_keys.get(&key){if self.reference(*index)?!=value{return Err("E_INTEGRITY: grounded value digest collision".into());}return Ok(());}
            let found=value==target;let index=self.refs.len();self.refs.push(item.reference.clone());self.value_keys.insert(key,index);item.registered=true;
            if found{self.found=Some(index);}else{self.projections.push(item);}return Ok(());
        }
        let child=match self.at(&item.reference)?{Value::Array(a) if item.next_child<a.len()=>Some(item.next_child.to_string()),
            Value::Object(o)=>o.keys().nth(item.next_child).map(|k|k.replace('~',"~0").replace('/',"~1")),_=>None};
        if let Some(child)=child{let reference=Reference{node:item.reference.node,path:format!("{}/{}",item.reference.path,child)};item.next_child+=1;
            self.projections.push(item);self.projections.push(Projection{reference,registered:false,next_child:0});}
        Ok(())
    }
    fn next_trial(&mut self)->Result<bool,String>{
        if self.extent==0&&self.old_extent==0&&self.concept==0&&self.mode==0&&!self.refs.is_empty(){self.extent=self.refs.len();self.epochs=self.epochs.saturating_add(1);}
        if self.concept>=self.catalog.len(){
            if self.refs.len()<=self.extent{return Ok(false);}
            self.old_extent=self.extent;self.extent=self.refs.len();self.concept=0;self.mode=0;self.tuple=None;self.epochs=self.epochs.saturating_add(1);
        }
        if self.catalog.is_empty(){return Ok(false);}
        if self.mode>=self.catalog[self.concept].modes.len(){self.concept+=1;self.mode=0;self.tuple=None;return Ok(true);}
        let mode=self.catalog[self.concept].modes[self.mode].clone();let arity=mode.arity();
        if arity>0&&self.extent==0{self.mode+=1;self.tuple=None;return Ok(true);}
        let tuple=self.tuple.clone().unwrap_or_else(||vec![0;arity]);let mut next=tuple.clone();let mut overflow=true;
        for p in (0..next.len()).rev(){next[p]+=1;if next[p]<self.extent{overflow=false;break;}next[p]=0;}
        let concept=self.concept;if overflow{self.mode+=1;self.tuple=None;}else{self.tuple=Some(next);}
        if self.old_extent>0&&(tuple.is_empty()||tuple.iter().all(|i|*i<self.old_extent)){return Ok(true);}
        let input=self.input(&mode,&tuple)?;let descriptor=&self.catalog[concept];let key=raw_key(&json!({"program":descriptor.program_digest,"evidence":descriptor.evidence_digest,"input":input}))?;
        if self.tested.insert(key){self.trial=Some(Trial{concept,mode,refs:tuple,pending:None});}Ok(true)
    }
    fn replay_steps(&self,found:usize)->Result<Vec<Value>,String>{
        let mut needed=BTreeSet::new();let mut pending=vec![self.refs[found].node];
        while let Some(node)=pending.pop(){if !needed.insert(node){continue;}if let Some(d)=&self.nodes[node].derived{for id in &d.refs{pending.push(self.refs[*id].node);}}}
        let reference=|id:usize|->Result<Value,String>{let r=self.refs.get(id).ok_or("E_CHECKPOINT: goal replay reference")?;
            if self.nodes[r.node].derived.is_some(){Ok(json!({"kind":"prior-concept-result","step":format!("goal-node-{}",r.node),"path":r.path}))}else{Ok(self.at(r)?.clone())}};
        let mut steps=Vec::new();for node in needed{if let Some(d)=&self.nodes[node].derived{
            let c=&self.catalog[d.concept];let input=match &d.mode{Mode::Whole=>reference(d.refs[0])?,Mode::Constant=>Value::Null,
                Mode::Fields(fields)=>Value::Object(fields.iter().zip(&d.refs).map(|(k,id)|Ok((k.clone(),reference(*id)?))).collect::<Result<serde_json::Map<_,_>,String>>()?)};
            steps.push(json!({"id":format!("goal-node-{node}"),"lexeme":c.lexeme,"programDigest":c.program_digest,"evidenceDigest":c.evidence_digest,"input":input}));
        }}Ok(steps)
    }
}
fn binding(request:&Value,model:&LanguageModel)->Result<String,String>{raw_key(&json!({"model":model.revision,"inputs":request["inputs"],"target":request["target"],"sourceRoot":request["sourceRoot"]}))}
pub(super) fn solve(request:&Value,cancel:&AtomicBool)->Result<Value,String>{
    let model=read_model(request)?;let inputs=array(request,"inputs")?;let target=request.get("target").ok_or("E_INPUT: exact grounded target value")?;text(request,"sourceRoot")?;
    if inputs.is_empty()||!safe_value(target)||inputs.iter().any(|v|!safe_value(v)){return Err("E_INPUT: exact grounded goal and original input values required".into());}
    let input_pin=binding(request,&model)?;
    let mut state=if let Some(cursor)=request.get("checkpoint"){
        let mut state:Search=serde_json::from_value(cursor.clone()).map_err(|e|format!("E_CHECKPOINT: native grounded goal {e}"))?;let pin=state.digest.clone();state.seal()?;
        if state.schema!="asterion.control.grounded-goal/1"||pin!=state.digest||state.binding!=input_pin||state.extent>state.refs.len()||state.old_extent>state.extent||state.concept>state.catalog.len(){return Err("E_REVISION: grounded goal or cursor changed".into());}state.validate()?;state
    }else{
        let mut state=Search{schema:"asterion.control.grounded-goal/1".into(),binding:input_pin,catalog:discover(&model,cancel)?,nodes:vec![],refs:vec![],value_keys:BTreeMap::new(),projections:vec![],old_extent:0,extent:0,concept:0,mode:0,tuple:None,tested:BTreeSet::new(),trial:None,found:None,replay:None,verified:Value::Null,work:0,native_steps:0,trials:0,rejected:0,epochs:0,digest:String::new()};
        for value in inputs{state.add_node(value.clone(),None);}state
    };
    let steps=request["grant"]["steps"].as_u64().unwrap_or(4096);let execution=request["grant"]["executionSteps"].as_u64().unwrap_or(512);let memory=request["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20);
    if steps==0||execution==0||memory==0{return Err("E_RESOURCE: positive native goal grants required".into());}
    let start=state.work;let mut blocker=Value::Null;let mut exhausted=false;
    while state.work-start<steps&&state.verified.is_null(){
        if cancel.load(Ordering::Acquire){blocker=json!({"kind":"interrupted"});break;}
        let resident=(serde_json::to_vec(&state).map_err(|e|e.to_string())?.len()as u64).saturating_mul(8);
        if resident>=memory{blocker=json!({"kind":"memory","minimumMemoryBytes":resident.saturating_add(1)});break;}
        state.work=state.work.checked_add(1).ok_or("E_RESOURCE: native grounded goal work counter")?;
        if let Some(found)=state.found{
            let plan=state.replay_steps(found)?;
            if plan.is_empty(){state.verified=json!({"state":"already-present","result":state.reference(found)?,"sourceEvidence":[],"receipts":[],"externalEffectsAuthorized":false});break;}
            let mut q=json!({"model":model,"steps":plan,"grant":{"steps":1,"executionSteps":execution,"memoryBytes":memory-resident}});
            if let Some(cp)=&state.replay{q["checkpoint"]=cp.clone();}
            let mut result=super::grounding::compose(&q,cancel)?;
            if result["complete"]==true{
                let path=&state.refs[found].path;let actual=result["result"].pointer(path).ok_or("E_INVARIANT: independently replayed goal projection missing")?;
                if actual!=target{return Err("E_INTEGRITY: independently replayed goal differs from discovered value".into());}
                result.as_object_mut().unwrap().remove("checkpoint");state.verified=result;break;
            }else if result["state"]=="suspended"{state.replay=Some(result["checkpoint"].clone());blocker=result["blocker"].clone();break;}
            else{return Err("E_EVIDENCE: independently replayed composition did not complete".into());}
        }
        if !state.projections.is_empty(){state.project(target)?;continue;}
        if let Some(mut trial)=state.trial.take(){
            let concept=state.catalog.get(trial.concept).ok_or("E_CHECKPOINT: grounded goal concept cursor")?;
            let mut q=json!({"model":model,"lexeme":concept.lexeme,"programDigest":concept.program_digest,"evidenceDigest":concept.evidence_digest,
                "input":state.input(&trial.mode,&trial.refs)?,"grant":{"steps":execution,"memoryBytes":memory-resident}});
            if let Some(cp)=&trial.pending{q["checkpoint"]=cp.clone();}
            let result=super::grounding::apply(&q,cancel)?;
            state.native_steps=state.native_steps.saturating_add(result["receipt"]["stepsThisGrant"].as_u64().unwrap_or(0));
            if result["state"]=="suspended"{trial.pending=Some(result["checkpoint"].clone());state.trial=Some(trial);blocker=result["blocker"].clone();break;}
            state.trials=state.trials.saturating_add(1);
            if result["state"]=="completed"&&result["externalEffectsAuthorized"]==false{
                let value=result["result"].clone();let key=raw_key(&value)?;
                if !state.value_keys.contains_key(&key){state.add_node(value,Some(Derivation{concept:trial.concept,mode:trial.mode,refs:trial.refs,receipt:result["receipt"].clone()}));}
            }else{state.rejected=state.rejected.saturating_add(1);}continue;
        }
        if !state.next_trial()?{exhausted=true;break;}
    }
    let complete=!state.verified.is_null();let plan=state.found.map(|found|state.replay_steps(found)).transpose()?.unwrap_or_default();
    if let Some(needed)=blocker["minimumMemoryBytes"].as_u64(){blocker["minimumMemoryBytes"]=json!(needed.saturating_add((serde_json::to_vec(&state).map_err(|e|e.to_string())?.len()as u64).saturating_mul(8)));}
    let value=if complete{state.reference(state.found.ok_or("E_INVARIANT: achieved goal reference")?)?.clone()}else{Value::Null};
    let mut sources=state.verified["sourceEvidence"].as_array().cloned().unwrap_or_default();let root=request["sourceRoot"].clone();if !sources.contains(&root){sources.push(root);}
    state.seal()?;
    Ok(json!({"state":if complete{"goal-achieved"}else if exhausted{"unresolved"}else{"suspended"},"complete":complete,"objectiveComplete":complete,
        "result":value,"discoveredComposition":plan,"independentReplayVerified":complete,"replayEvidence":state.verified,
        "sourceRoot":request["sourceRoot"],"sourceEvidence":sources,"externalEffectsAuthorized":false,"generalConceptualUnderstandingQualified":false,
        "scope":"exact value goal over actual observed computations from supplied grounded concepts; no unrestricted problem-solving claim",
        "blocker":blocker,"checkpoint":state,"progress":{"workThisGrant":state.work-start,"workTotal":state.work,"nativeStepsTotal":state.native_steps,
            "conceptTrials":state.trials,"inapplicableTrials":state.rejected,"distinctValueReferences":state.refs.len(),"epochs":state.epochs}}))
}
