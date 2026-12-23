//! Goal-directed discovery of actual compositions of independently grounded
//! pure concepts. The frontier contains executed values and exact projections,
//! not guessed meanings. Search invents no program or external capability;
//! a successful derivation is independently replayed by the existing composer.
use super::*;
use std::collections::BTreeSet;
use crate::cognition::{engineering,semantic};

// An executable concept's observed input topology is separate from its
// example values. The native search can bind arbitrary newly observed
// values at every leaf, including nested records and ordered arrays.
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
enum InputShape{Slot,Object(BTreeMap<String,InputShape>),Array(Vec<InputShape>)}
impl InputShape{
    fn arity(&self)->usize{match self{Self::Slot=>1,Self::Object(fields)=>fields.values().map(Self::arity).sum(),Self::Array(values)=>values.iter().map(Self::arity).sum()}}
    fn nested(&self)->bool{match self{Self::Slot=>false,Self::Array(_)=>true,Self::Object(fields)=>fields.values().any(|s|!matches!(s,Self::Slot))}}
    fn build(&self,lookup:&mut impl FnMut()->Result<Value,String>)->Result<Value,String>{
        Ok(match self{Self::Slot=>lookup()?,Self::Object(fields)=>Value::Object(fields.iter().map(|(key,shape)|Ok((key.clone(),shape.build(lookup)?))).collect::<Result<_,String>>()?),
            Self::Array(values)=>Value::Array(values.iter().map(|shape|shape.build(lookup)).collect::<Result<_,_>>()?)})
    }
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
enum Mode{Whole,Fields(Vec<String>),Constant,Structure(InputShape)}
impl Mode{
    fn arity(&self)->usize{match self{Self::Whole=>1,Self::Fields(v)=>v.len(),Self::Constant=>0,Self::Structure(shape)=>shape.arity()}}
    fn build(&self,refs:&[usize],mut lookup:impl FnMut(usize)->Result<Value,String>)->Result<Value,String>{
        if refs.len()!=self.arity(){return Err("E_CHECKPOINT: goal input shape".into());}
        Ok(match self{
            Self::Whole=>lookup(refs[0])?,Self::Constant=>Value::Null,
            Self::Fields(fields)=>Value::Object(fields.iter().zip(refs).map(|(key,index)|Ok((key.clone(),lookup(*index)?))).collect::<Result<_,String>>()?),
            Self::Structure(shape)=>{let mut refs=refs.iter();shape.build(&mut ||lookup(*refs.next().ok_or("E_CHECKPOINT: nested goal input leaf")?))?}
        })
    }
}
fn shape_at(shape:&Value,path:&[String])->Option<Value>{
    if path.is_empty(){return Some(shape.clone());}
    match shape["kind"].as_str()?{
        "record"=>shape_at(shape["fields"].get(&path[0])?,&path[1..]),
        "array"=>shape_at(&shape["items"],&path[1..]),
        "union"=>{let options=shape["options"].as_array()?.iter().map(|op|shape_at(op,path)).collect::<Option<Vec<_>>>()?;Some(json!({"kind":"union","options":options}))},_=>None,
    }
}
fn projected_shape(shape:&Value)->InputShape{
    if shape["kind"]=="record"{if let Some(fields)=shape["fields"].as_object(){return InputShape::Object(fields.iter().map(|(key,value)|(key.clone(),projected_shape(value))).collect());}}
    InputShape::Slot
}
fn projected_modes(shape:&Value)->Vec<Mode>{
    if shape["kind"]=="union"{return shape["options"].as_array().into_iter().flatten().flat_map(projected_modes).collect();}
    match projected_shape(shape){InputShape::Object(fields) if fields.values().all(|v|matches!(v,InputShape::Slot))=>vec![Mode::Fields(fields.into_keys().collect())],InputShape::Object(fields)=>vec![Mode::Structure(InputShape::Object(fields))],_=>vec![Mode::Whole]}
}
fn slot_names(mode:&Mode)->Vec<String>{
    fn walk(s:&InputShape,path:&mut Vec<String>,out:&mut Vec<String>){match s{InputShape::Slot=>out.push(if path.is_empty(){"input".into()}else{path.join(".")}),
        InputShape::Object(fields)=>for(k,v)in fields{path.push(k.clone());walk(v,path,out);path.pop();},InputShape::Array(items)=>for(i,v)in items.iter().enumerate(){path.push(i.to_string());walk(v,path,out);path.pop();}}}
    match mode{Mode::Whole=>vec!["input".into()],Mode::Fields(fields)=>fields.clone(),Mode::Constant=>vec![],Mode::Structure(shape)=>{let mut out=vec![];walk(shape,&mut vec![],&mut out);out}}
}
fn slot_shapes(mode:&Mode,shape:&Value)->Vec<Option<Value>>{
    fn walk(s:&InputShape,root:&Value,path:&mut Vec<String>,out:&mut Vec<Option<Value>>){match s{
        InputShape::Slot=>out.push(shape_at(root,path)),InputShape::Object(fields)=>for(key,child)in fields{path.push(key.clone());walk(child,root,path,out);path.pop();},
        InputShape::Array(items)=>for(i,child)in items.iter().enumerate(){path.push(i.to_string());walk(child,root,path,out);path.pop();}}}
    match mode{Mode::Whole=>vec![Some(shape.clone())],Mode::Fields(fields)=>fields.iter().map(|v|shape_at(shape,&[v.clone()])).collect(),Mode::Constant=>vec![],Mode::Structure(s)=>{let mut out=vec![];walk(s,shape,&mut vec![],&mut out);out}}
}
fn pointer_parts(path:&str)->Option<Vec<String>>{
    if path.is_empty(){return Some(vec![]);}
    path.strip_prefix('/')?.split('/').map(|part|{
        let mut result=String::new();let mut chars=part.chars();
        while let Some(c)=chars.next(){if c=='~'{match chars.next(){Some('0')=>result.push('~'),Some('1')=>result.push('/'),_=>return None}}else{result.push(c);}}
        Some(result)
    }).collect()
}
fn observed_shape(value:&Value,paths:&[&[String]])->Option<InputShape>{
    if paths.iter().any(|path|path.is_empty()){return Some(InputShape::Slot);}
    let mut groups=BTreeMap::<&str,Vec<&[String]>>::new();
    for path in paths{let (part,tail)=path.split_first()?;groups.entry(part).or_default().push(tail);}
    match value{
        Value::Object(object)=>{
            let fields=groups.into_iter().map(|(key,sub)|Some((key.to_owned(),observed_shape(object.get(key)?,&sub)?))).collect::<Option<BTreeMap<_,_>>>()?;
            Some(InputShape::Object(fields))
        },
        Value::Array(array)=>{
            // Preserve observed ordered extent; unreferenced elements are
            // also bindable slots, never fabricated null/default values.
            let mut slots=vec![InputShape::Slot;array.len()];
            for(key,sub) in groups{let index=key.parse::<usize>().ok()?;if index.to_string()!=key{return None;}
                *slots.get_mut(index)?=observed_shape(array.get(index)?,&sub)?;}
            Some(InputShape::Array(slots))
        },
        _=>None,
    }
}
pub(super) fn observed_input_shapes(program:&Value,fit:&[engineering::Observation])->Result<Value,String>{
    let analysis=engineering::analyze_program(program,None)?;
    let Some(paths)=analysis["inputPaths"].as_array().into_iter().flatten().map(|p|p.as_str().and_then(pointer_parts)).collect::<Option<Vec<_>>>()else{return Ok(json!([]));};
    if paths.is_empty()||paths.iter().any(Vec::is_empty){return Ok(json!([]));}
    let paths=paths.iter().map(Vec::as_slice).collect::<Vec<_>>();
    let shapes=fit.iter().filter_map(|row|observed_shape(&row.input,&paths)).filter(|shape|shape.nested()&&shape.arity()>0).collect::<BTreeSet<_>>();
    serde_json::to_value(shapes).map_err(|error|error.to_string())
}
#[derive(Clone,Debug,Serialize,Deserialize)]
struct Concept{lexeme:String,program_digest:String,evidence_digest:String,modes:Vec<Mode>,#[serde(default,skip_serializing_if="Option::is_none")] projection:Option<Value>}
#[derive(Clone,Debug,Serialize,Deserialize)]
struct Domains{concept:usize,mode:usize,extent:usize,slot:usize,cursor:usize,shapes:Vec<Option<Value>>,values:Vec<Vec<usize>>}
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
#[derive(Clone,Debug)]
struct Criterion{lexeme:String,program:String,evidence:String,expected:bool}
impl Criterion{
    fn read(value:&Value,model:&LanguageModel)->Result<Self,String>{
        let lexeme=text(value,"lexeme")?.to_owned();let program=text(value,"programDigest")?.to_owned();let evidence=text(value,"evidenceDigest")?.to_owned();
        let expected=value["expected"].as_bool().ok_or("E_INPUT: acquired goal criterion must have an explicit Boolean result")?;
        let rows=model.lexical_meanings.get(&lexeme).into_iter().flatten().filter(|row|row.value["kind"]=="executable-concept"&&row.value["qualification"]=="source-disjoint finite observation agreement; unrestricted meaning unqualified"&&row.value["programDigest"]==program&&row.value["evidenceDigest"]==evidence&&!row.sources.is_empty()).collect::<Vec<_>>();
        if rows.len()!=1||engineering::digest("control.engineering.source",&rows[0].value["program"])?!=program{return Err("E_EVIDENCE: exact independently grounded goal criterion unavailable or ambiguous".into());}
        Ok(Self{lexeme,program,evidence,expected})
    }
    fn request(&self,model:&LanguageModel,input:&Value,grant:Value,pending:Option<&Value>)->Value{
        let mut q=json!({"model":model,"lexeme":self.lexeme,"programDigest":self.program,"evidenceDigest":self.evidence,"input":input,"grant":grant});
        if let Some(cp)=pending{q["checkpoint"]=cp.clone();}q
    }
    fn satisfied(&self,result:&Value)->bool{result["state"]=="completed"&&result["result"]==json!(self.expected)&&result["externalEffectsAuthorized"]==false}
}
#[derive(Clone,Debug)]
enum Goal{Exact(Value),Outputs(Vec<Value>),Criteria(Vec<Criterion>)}
impl Goal{
    fn read(q:&Value,model:&LanguageModel)->Result<Self,String>{
        if let Some(targets)=q.get("targets"){
            if ["target","criterion","criteria"].iter().any(|k|q.get(*k).is_some()){return Err("E_INPUT: select one grounded goal specification".into());}
            let values=targets.as_array().filter(|v|!v.is_empty()&&v.iter().all(safe_value)).ok_or("E_INPUT: ordered grounded target outputs required")?;
            return Ok(Self::Outputs(values.clone()));
        }
        match(q.get("target"),q.get("criterion"),q.get("criteria")){
            (Some(value),None,None) if safe_value(value)=>Ok(Self::Exact(value.clone())),
            (None,Some(criterion),None)=>Ok(Self::Criteria(vec![Criterion::read(criterion,model)?])),
            (None,None,Some(criteria))=>{
                let rows=criteria.as_array().filter(|v|!v.is_empty()).ok_or("E_INPUT: nonempty acquired goal criteria required")?;
                let mut seen=BTreeSet::new();let mut result=Vec::new();
                for row in rows{let criterion=Criterion::read(row,model)?;
                    if !seen.insert((criterion.program.clone(),criterion.evidence.clone())){return Err("E_INPUT: duplicate or contradictory acquired goal criterion reference".into());}
                    result.push(criterion);}
                Ok(Self::Criteria(result))
            },
            _=>Err("E_INPUT: select an exact grounded goal or pinned acquired Boolean criteria".into()),
        }
    }
    fn criteria(&self)->&[Criterion]{match self{Self::Exact(_)|Self::Outputs(_)=>&[],Self::Criteria(values)=>values}}
    fn outputs(&self)->&[Value]{match self{Self::Outputs(values)=>values,_=>&[]}}
    fn excluded(&self,program:&str,_evidence:&str)->bool{self.criteria().iter().any(|c|c.program==program)}
    fn matches_exact(&self,value:&Value)->bool{matches!(self,Self::Exact(target) if target==value)}
    fn criterion(&self,index:usize)->Result<&Criterion,String>{self.criteria().get(index).ok_or("E_CHECKPOINT: acquired goal criterion index".into())}
}
#[derive(Clone,Debug,Serialize,Deserialize)]
struct PartialGoal{reference:usize,satisfied:Vec<Value>,unmet:usize,observation:Value}
fn zero_index(value:&usize)->bool{*value==0}
#[derive(Clone,Debug,Serialize,Deserialize)]
struct GoalCheck{reference:usize,pending:Option<Value>,
    #[serde(default,skip_serializing_if="zero_index")] criterion:usize,
    #[serde(default,skip_serializing_if="Vec::is_empty")] receipts:Vec<Value>}
fn zero(value:&u64)->bool{*value==0}
#[derive(Clone,Debug,Serialize,Deserialize)]
struct Search{
    schema:String,binding:String,catalog:Vec<Concept>,nodes:Vec<Node>,refs:Vec<Reference>,value_keys:BTreeMap<String,usize>,projections:Vec<Projection>,
    old_extent:usize,extent:usize,concept:usize,mode:usize,tuple:Option<Vec<usize>>,tested:BTreeSet<String>,trial:Option<Trial>,
    found:Option<usize>,replay:Option<Value>,verified:Value,work:u64,native_steps:u64,trials:u64,rejected:u64,epochs:u64,digest:String,
    #[serde(default,skip_serializing_if="Vec::is_empty")] found_outputs:Vec<Option<usize>>,
    #[serde(default,skip_serializing_if="Option::is_none")] domains:Option<Domains>,
    #[serde(default,skip_serializing_if="zero")] typed_examined:u64,
    #[serde(default,skip_serializing_if="zero")] typed_rejected:u64,
    #[serde(default,skip_serializing_if="zero")] typed_combinations_rejected:u64,
    #[serde(default,skip_serializing_if="BTreeMap::is_empty")] typed_needs:BTreeMap<String,Value>,
    #[serde(default,skip_serializing_if="BTreeSet::is_empty")] typed_possible:BTreeSet<usize>,
    #[serde(default,skip_serializing_if="Option::is_none")] check:Option<GoalCheck>,
    #[serde(default,skip_serializing_if="Option::is_none")] criterion_replay:Option<Value>,
    #[serde(default,skip_serializing_if="Value::is_null")] criterion_first:Value,
    #[serde(default,skip_serializing_if="Value::is_null")] replayed:Value,
    #[serde(default,skip_serializing_if="zero")] criterion_rejected:u64,
    #[serde(default,skip_serializing_if="zero")] replay_native_steps:u64,
    #[serde(default,skip_serializing_if="zero_index")] criterion_replay_index:usize,
    #[serde(default,skip_serializing_if="Vec::is_empty")] criterion_replay_receipts:Vec<Value>,
    #[serde(default,skip_serializing_if="Option::is_none")] best_partial:Option<PartialGoal>,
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
fn discover(model:&LanguageModel,goal:&Goal,cancel:&AtomicBool)->Result<Vec<Concept>,String>{
    let mut catalog=Vec::new();let mut seen=BTreeSet::new();
    for (lexeme,rows) in &model.lexical_meanings{for row in rows{
        cancelled(cancel)?;let value=&row.value;
        if value["kind"]!="executable-concept"||value["qualification"]!="source-disjoint finite observation agreement; unrestricted meaning unqualified"||row.sources.is_empty(){continue;}
        let program=text(value,"programDigest")?.to_owned();let evidence=text(value,"evidenceDigest")?.to_owned();
        if program!=engineering::digest("control.engineering.source",&value["program"])?{return Err("E_REVISION: acquired concept program changed".into());}
        if goal.excluded(&program,&evidence){continue;}
        let analysis=engineering::analyze_program(&value["program"],None)?;
        if analysis["pure"]!=true||analysis["lexicallyClosed"]!=true||analysis["callsWellBound"]!=true{continue;}
        if !seen.insert((lexeme.clone(),program.clone(),evidence.clone())){continue;}
        let paths=analysis["inputPaths"].as_array().ok_or("E_INVARIANT: pure concept input paths")?;
        let mut modes=Vec::new();if paths.is_empty(){modes.push(Mode::Constant);}else{
            modes.push(Mode::Whole);
            let fields=paths.iter().map(|p|p.as_str().and_then(field_pointer)).collect::<Option<BTreeSet<_>>>();
            if let Some(fields)=fields.filter(|v|!v.is_empty()){modes.push(Mode::Fields(fields.into_iter().collect()));}
            if let Some(shapes)=value.get("observedFitInputShapes"){
                let shapes:Vec<InputShape>=serde_json::from_value(shapes.clone()).map_err(|error|format!("E_LANGUAGE_GROUNDING: observed concept input topology: {error}"))?;
                for shape in shapes{let mode=Mode::Structure(shape);
                    if mode.arity()>0&&!modes.contains(&mode){modes.push(mode);}}
            }
        }
        let projection=value.get("inputProjection").cloned();if let Some(p)=&projection{
            engineering::source_projection::validate(p)?;
            let mut typed=vec![];for mode in projected_modes(&p["shape"]).into_iter().chain(modes){if !typed.contains(&mode){typed.push(mode);}}modes=typed;
        }
        catalog.push(Concept{lexeme:lexeme.clone(),program_digest:program,evidence_digest:evidence,modes,projection});
    }}Ok(catalog)
}
impl Search{
    fn seal(&mut self)->Result<(),String>{self.digest.clear();self.digest=raw_key(&serde_json::to_value(&*self).map_err(|e|e.to_string())?)?;Ok(())}
    fn hydrate_projections(&mut self,model:&LanguageModel)->Result<(),String>{
        let mut changed=false;
        for c in &mut self.catalog{
            let rows=model.lexical_meanings.get(&c.lexeme).into_iter().flatten().filter(|row|row.value["kind"]=="executable-concept"&&row.value["programDigest"]==c.program_digest&&row.value["evidenceDigest"]==c.evidence_digest).collect::<Vec<_>>();
            if rows.len()!=1{
                if rows.is_empty()||c.projection.is_some()||rows.iter().any(|row|row.value.get("inputProjection").is_some()){return Err("E_REVISION: acquired typed goal concept identity changed".into());}
                continue; // Preserve legacy untyped ambiguity for the existing apply gate.
            }
            let projection=rows[0].value.get("inputProjection").cloned();
            if let Some(old)=&c.projection{if projection.as_ref()!=Some(old){return Err("E_REVISION: acquired goal source projection changed".into());}}
            else if let Some(p)=projection{engineering::source_projection::validate(&p)?;
                for mode in projected_modes(&p["shape"]){if !c.modes.contains(&mode){c.modes.push(mode);}}
                c.projection=Some(p);changed=true;}
        }
        // Previous actual native executions remain in the tested set. A
        // compatible cursor rebuilds only its typed argument admission index.
        if changed{self.domains=None;}Ok(())
    }
    fn validate(&self)->Result<(),String>{
        for r in &self.refs{self.at(r)?;}
        for p in &self.projections{self.at(&p.reference)?;}
        if self.value_keys.values().any(|i|*i>=self.refs.len())||self.found.is_some_and(|i|i>=self.refs.len())||self.check.as_ref().is_some_and(|c|c.reference>=self.refs.len()){
            return Err("E_CHECKPOINT: native goal value cursor".into());
        }
        for (index,node) in self.nodes.iter().enumerate(){if let Some(d)=&node.derived{
            if self.catalog.get(d.concept).is_none_or(|c|!c.modes.contains(&d.mode))||d.refs.len()!=d.mode.arity()||d.refs.iter().any(|id|self.refs.get(*id).is_none_or(|r|r.node>=index)){
                return Err("E_CHECKPOINT: native goal derivation graph".into());}
        }}
        if let Some(t)=&self.trial{if self.catalog.get(t.concept).is_none_or(|c|!c.modes.contains(&t.mode))||t.refs.len()!=t.mode.arity()||t.refs.iter().any(|i|*i>=self.refs.len()){return Err("E_CHECKPOINT: native goal trial cursor".into());}}
        if let Some(tuple)=&self.tuple{if self.catalog.get(self.concept).and_then(|c|c.modes.get(self.mode)).is_none_or(|m|tuple.len()!=m.arity())||tuple.iter().any(|i|*i>=self.extent){return Err("E_CHECKPOINT: native goal enumeration cursor".into());}}
        if let Some(d)=&self.domains{
            if d.concept!=self.concept||d.mode!=self.mode||d.extent!=self.extent||d.slot>d.shapes.len()||d.cursor>d.extent||d.shapes.len()!=d.values.len()||
                self.catalog.get(d.concept).and_then(|c|c.modes.get(d.mode)).is_none_or(|m|m.arity()!=d.shapes.len())||d.values.iter().any(|rows|rows.windows(2).any(|p|p[0]>=p[1])||rows.iter().any(|&i|i>=d.extent)){
                return Err("E_CHECKPOINT: typed goal argument domain cursor".into());
            }
        }
        Ok(())
    }
    fn reference(&self,index:usize)->Result<&Value,String>{let r=self.refs.get(index).ok_or("E_CHECKPOINT: goal value reference")?;self.at(r)}
    fn at(&self,r:&Reference)->Result<&Value,String>{self.nodes.get(r.node).and_then(|n|n.value.pointer(&r.path)).ok_or("E_CHECKPOINT: goal value projection".into())}
    fn input(&self,mode:&Mode,refs:&[usize])->Result<Value,String>{
        mode.build(refs,|index|Ok(self.reference(index)?.clone()))
    }
    fn add_node(&mut self,value:Value,derived:Option<Derivation>){let node=self.nodes.len();self.nodes.push(Node{value,derived});self.projections.push(Projection{reference:Reference{node,path:String::new()},registered:false,next_child:0});}
    fn project(&mut self,goal:&Goal)->Result<(),String>{
        let Some(mut item)=self.projections.pop()else{return Ok(());};
        if !item.registered{
            let value=self.at(&item.reference)?;let key=raw_key(value)?;
            if let Some(index)=self.value_keys.get(&key){if self.reference(*index)?!=value{return Err("E_INTEGRITY: grounded value digest collision".into());}return Ok(());}
            let found=goal.matches_exact(value);let output_matches=goal.outputs().iter().enumerate().filter(|(_,target)|*target==value).map(|(i,_)|i).collect::<Vec<_>>();
            let index=self.refs.len();self.refs.push(item.reference.clone());self.value_keys.insert(key,index);item.registered=true;
            for i in output_matches{if self.found_outputs[i].is_none(){self.found_outputs[i]=Some(index);}}
            if found||!self.found_outputs.is_empty()&&self.found_outputs.iter().all(Option::is_some){self.found=Some(index);}else{self.projections.push(item);if !goal.criteria().is_empty(){self.check=Some(GoalCheck{reference:index,pending:None,criterion:0,receipts:vec![]});}}return Ok(());
        }
        let child=match self.at(&item.reference)?{Value::Array(a) if item.next_child<a.len()=>Some(item.next_child.to_string()),
            Value::Object(o)=>o.keys().nth(item.next_child).map(|k|k.replace('~',"~0").replace('/',"~1")),_=>None};
        if let Some(child)=child{let reference=Reference{node:item.reference.node,path:format!("{}/{}",item.reference.path,child)};item.next_child+=1;
            self.projections.push(item);self.projections.push(Projection{reference,registered:false,next_child:0});}
        Ok(())
    }
    fn next_trial(&mut self)->Result<bool,String>{
        if self.extent==0&&self.old_extent==0&&self.concept==0&&self.mode==0&&!self.refs.is_empty(){self.extent=self.refs.len();self.domains=None;self.epochs=self.epochs.saturating_add(1);}
        if self.concept>=self.catalog.len(){
            if self.refs.len()<=self.extent{return Ok(false);}
            self.old_extent=self.extent;self.extent=self.refs.len();self.concept=0;self.mode=0;self.tuple=None;self.domains=None;self.epochs=self.epochs.saturating_add(1);self.typed_needs.clear();
        }
        if self.catalog.is_empty(){return Ok(false);}
        if self.mode>=self.catalog[self.concept].modes.len(){self.concept+=1;self.mode=0;self.tuple=None;self.domains=None;return Ok(true);}
        let mode=self.catalog[self.concept].modes[self.mode].clone();let arity=mode.arity();
        if arity>0&&self.extent==0{self.mode+=1;self.tuple=None;self.domains=None;return Ok(true);}
        let projection=self.catalog[self.concept].projection.clone();
        let tuple=if let Some(projection)=&projection{
            if self.domains.is_none(){self.domains=Some(Domains{concept:self.concept,mode:self.mode,extent:self.extent,slot:0,cursor:0,shapes:slot_shapes(&mode,&projection["shape"]),values:vec![vec![];arity]});}
            let d=self.domains.as_ref().unwrap();
            if d.slot<arity{
                let slot=d.slot;let cursor=d.cursor;
                if cursor<d.extent{
                    let admitted=if let Some(shape)=&d.shapes[slot]{engineering::source_projection::matches_value_shape(shape,self.reference(cursor)?)?}else{true};
                    let d=self.domains.as_mut().unwrap();d.cursor+=1;self.typed_examined=self.typed_examined.saturating_add(1);
                    if admitted{d.values[slot].push(cursor);}else{self.typed_rejected=self.typed_rejected.saturating_add(1);}return Ok(true);
                }
                if d.values[slot].is_empty(){
                    if let Some(shape)=&d.shapes[slot]{let c=&self.catalog[self.concept];let key=raw_key(&json!({"concept":self.concept,"mode":mode,"slot":slot}))?;
                        self.typed_needs.insert(key,json!({"conceptIndex":self.concept,"lexeme":c.lexeme,"programDigest":c.program_digest,"evidenceDigest":c.evidence_digest,
                            "parameterPath":slot_names(&mode)[slot],"sourceInputShape":shape,"observedReferencesChecked":self.extent,"observationEstablished":false,"externalEffectsAuthorized":false}));}
                }
                let d=self.domains.as_mut().unwrap();d.slot+=1;d.cursor=0;return Ok(true);
            }
            if d.values.iter().any(Vec::is_empty){self.mode+=1;self.tuple=None;self.domains=None;return Ok(true);}
            self.tuple.clone().filter(|tuple|tuple.iter().enumerate().all(|(i,r)|d.values[i].binary_search(r).is_ok())).unwrap_or_else(||d.values.iter().map(|v|v[0]).collect())
        }else{self.tuple.clone().unwrap_or_else(||vec![0;arity])};
        let mut next=tuple.clone();let mut overflow=true;
        if let Some(d)=&self.domains{for p in (0..next.len()).rev(){let at=d.values[p].binary_search(&next[p]).map_err(|_|"E_CHECKPOINT: typed goal value cursor")?+1;
            if at<d.values[p].len(){next[p]=d.values[p][at];overflow=false;break;}next[p]=d.values[p][0];}}
        else{for p in (0..next.len()).rev(){next[p]+=1;if next[p]<self.extent{overflow=false;break;}next[p]=0;}}
        let concept=self.concept;if overflow{self.mode+=1;self.tuple=None;self.domains=None;}else{self.tuple=Some(next);}
        if self.old_extent>0&&(tuple.is_empty()||tuple.iter().all(|i|*i<self.old_extent)){return Ok(true);}
        let input=self.input(&mode,&tuple)?;if let Some(p)=projection{if !engineering::source_projection::matches(&p,&input)?{self.typed_combinations_rejected=self.typed_combinations_rejected.saturating_add(1);return Ok(true);}self.typed_possible.insert(concept);}
        let descriptor=&self.catalog[concept];let key=raw_key(&json!({"program":descriptor.program_digest,"evidence":descriptor.evidence_digest,"input":input}))?;
        if self.tested.insert(key){self.trial=Some(Trial{concept,mode,refs:tuple,pending:None});}Ok(true)
    }
    fn replay_steps(&self,found:usize)->Result<Vec<Value>,String>{
        let outputs=if self.found_outputs.is_empty(){vec![found]}else{self.found_outputs.iter().copied().collect::<Option<Vec<_>>>().ok_or("E_INVARIANT: incomplete grounded output set")?};self.template_steps_for(&outputs,false)
    }
    fn template_steps(&self,found:usize,portable:bool)->Result<Vec<Value>,String>{self.template_steps_for(&[found],portable)}
    fn template_steps_for(&self,found:&[usize],portable:bool)->Result<Vec<Value>,String>{
        let mut needed=BTreeSet::new();let mut pending=found.iter().map(|&i|self.refs[i].node).collect::<Vec<_>>();
        while let Some(node)=pending.pop(){if !needed.insert(node){continue;}if let Some(d)=&self.nodes[node].derived{for id in &d.refs{pending.push(self.refs[*id].node);}}}
        let reference=|id:usize|->Result<Value,String>{let r=self.refs.get(id).ok_or("E_CHECKPOINT: goal replay reference")?;
            if self.nodes[r.node].derived.is_some(){Ok(json!({"kind":"prior-concept-result","step":format!("goal-node-{}",r.node),"path":r.path}))}
            else if portable{Ok(json!({"kind":"goal-input","index":r.node,"path":r.path}))}else{Ok(self.at(r)?.clone())}};
        let mut steps=Vec::new();for node in needed{if let Some(d)=&self.nodes[node].derived{
            let c=&self.catalog[d.concept];let input=d.mode.build(&d.refs,reference)?;
            steps.push(json!({"id":format!("goal-node-{node}"),"lexeme":c.lexeme,"programDigest":c.program_digest,"evidenceDigest":c.evidence_digest,"input":input}));
        }}Ok(steps)
    }
}
fn criterion_receipt(result:&Value)->Value{json!({"result":result["result"],"receipt":result["receipt"],"programDigest":result["programDigest"],"evidenceDigest":result["evidenceDigest"],"sourceEvidence":result["sourceEvidence"]})}
fn binding(request:&Value,model:&LanguageModel)->Result<String,String>{let mut identity=json!({"model":model.revision,"inputs":request["inputs"],"target":request["target"],"sourceRoot":request["sourceRoot"]});for field in ["criterion","criteria","targets"]{if let Some(value)=request.get(field){identity[field]=value.clone();}}raw_key(&identity)}
pub(super) fn solve(request:&Value,cancel:&AtomicBool)->Result<Value,String>{
    let model=read_model(request)?;let inputs=array(request,"inputs")?;let goal=Goal::read(request,&model)?;text(request,"sourceRoot")?;
    if inputs.is_empty()||inputs.iter().any(|v|!safe_value(v)){return Err("E_INPUT: original grounded input values required".into());}
    let input_pin=binding(request,&model)?;
    let mut state=if let Some(cursor)=request.get("checkpoint"){
        let mut state:Search=serde_json::from_value(cursor.clone()).map_err(|e|format!("E_CHECKPOINT: native grounded goal {e}"))?;let pin=state.digest.clone();state.seal()?;
        if !matches!(state.schema.as_str(),"asterion.control.grounded-goal/1"|"asterion.control.grounded-goal/2")||pin!=state.digest||state.binding!=input_pin||state.extent>state.refs.len()||state.old_extent>state.extent||state.concept>state.catalog.len(){return Err("E_REVISION: grounded goal or cursor changed".into());}state.validate()?;
        if state.criterion_replay_index>=goal.criteria().len().max(1)||state.criterion_replay_receipts.len()!=state.criterion_replay_index||
            state.check.as_ref().is_some_and(|c|c.criterion>=goal.criteria().len()||c.receipts.len()!=c.criterion)||
            state.best_partial.as_ref().is_some_and(|p|p.reference>=state.refs.len()||p.unmet>=goal.criteria().len()||p.satisfied.len()!=p.unmet){
            return Err("E_CHECKPOINT: native goal criterion progress".into());}
        if state.found_outputs.len()!=goal.outputs().len(){return Err("E_REVISION: grounded output set changed".into());}
        for (target,found) in goal.outputs().iter().zip(&state.found_outputs){if let Some(i)=found{if state.reference(*i)?!=target{return Err("E_CHECKPOINT: grounded output reference changed".into());}}}
        if !state.found_outputs.is_empty()&&state.found.is_some()!=state.found_outputs.iter().all(Option::is_some){return Err("E_CHECKPOINT: grounded output completion cursor".into());}
        state.hydrate_projections(&model)?;state
    }else{
        let mut state=Search{schema:"asterion.control.grounded-goal/2".into(),binding:input_pin,catalog:discover(&model,&goal,cancel)?,nodes:vec![],refs:vec![],value_keys:BTreeMap::new(),projections:vec![],old_extent:0,extent:0,concept:0,mode:0,tuple:None,tested:BTreeSet::new(),trial:None,found:None,replay:None,verified:Value::Null,work:0,native_steps:0,trials:0,rejected:0,epochs:0,digest:String::new(),found_outputs:vec![None;goal.outputs().len()],domains:None,typed_examined:0,typed_rejected:0,typed_combinations_rejected:0,typed_needs:BTreeMap::new(),typed_possible:BTreeSet::new(),check:None,criterion_replay:None,criterion_first:Value::Null,replayed:Value::Null,criterion_rejected:0,replay_native_steps:0,criterion_replay_index:0,criterion_replay_receipts:vec![],best_partial:None};
        for value in inputs{state.add_node(value.clone(),None);}state
    };
    let steps=request["grant"]["steps"].as_u64().unwrap_or(4096);let execution=request["grant"]["executionSteps"].as_u64().unwrap_or(512);let memory=request["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20);
    if steps==0||execution==0||memory==0{return Err("E_RESOURCE: positive native goal grants required".into());}
    let start=state.work;let mut blocker=Value::Null;let mut child_blocked=false;let mut exhausted=false;
    while state.work-start<steps&&state.verified.is_null(){
        if cancel.load(Ordering::Acquire){blocker=json!({"kind":"interrupted"});break;}
        let resident=(serde_json::to_vec(&state).map_err(|e|e.to_string())?.len()as u64).saturating_mul(8);
        if resident>=memory{blocker=json!({"kind":"memory","minimumMemoryBytes":resident.saturating_add(1)});break;}
        state.work=state.work.checked_add(1).ok_or("E_RESOURCE: native grounded goal work counter")?;
        if let Some(found)=state.found{
            if state.replayed.is_null(){
                let plan=state.replay_steps(found)?;
                if plan.is_empty(){let node=state.refs[found].node;state.replayed=json!({"state":"already-present","result":state.nodes[node].value,"sourceEvidence":[],"receipts":[],"externalEffectsAuthorized":false});}
                else{
                    let mut q=json!({"model":model,"steps":plan,"grant":{"steps":1,"executionSteps":execution,"memoryBytes":memory-resident}});
                    if let Some(cp)=&state.replay{q["checkpoint"]=cp.clone();}
                    let mut result=super::grounding::compose(&q,cancel)?;
                    let native=result["progress"]["nativeStepsTotal"].as_u64().unwrap_or(state.replay_native_steps);
                    state.native_steps=state.native_steps.saturating_add(native.checked_sub(state.replay_native_steps).ok_or("E_INVARIANT: goal replay work counter regressed")?);state.replay_native_steps=native;
                    if result["complete"]==true{result.as_object_mut().unwrap().remove("checkpoint");state.replayed=result;}
                    else if result["state"]=="suspended"{state.replay=Some(result["checkpoint"].clone());blocker=result["blocker"].clone();child_blocked=true;break;}
                    else{return Err("E_EVIDENCE: independently replayed composition did not complete".into());}
                }
            }
            if !goal.outputs().is_empty(){
                let mut values=vec![];let mut receipts=vec![];
                for (i,target) in goal.outputs().iter().enumerate(){
                    let reference=state.found_outputs[i].ok_or("E_INVARIANT: incomplete output goal")?;let r=&state.refs[reference];
                    let derived=state.nodes[r.node].derived.is_some();
                    let actual=if derived{state.replayed["stepResults"][format!("goal-node-{}",r.node)].pointer(&r.path).ok_or("E_INVARIANT: independently replayed output missing")?}else{state.at(r)?};
                    if actual!=target||actual!=state.reference(reference)?{return Err("E_INTEGRITY: independently replayed output differs from discovery".into());}
                    values.push(actual.clone());receipts.push(json!({"index":i,"result":actual,"sourceNode":r.node,"sourcePath":r.path,"derived":derived,"verified":true}));
                }
                let mut proof=std::mem::take(&mut state.replayed);proof["result"]=json!(values);proof["outputReceipts"]=json!(receipts);proof["allOutputsIndependentlyVerified"]=json!(true);
                state.verified=proof;state.replay=None;break;
            }
            let path=&state.refs[found].path;let actual=state.replayed["result"].pointer(path).ok_or("E_INVARIANT: independently replayed goal projection missing")?;
            if actual!=state.reference(found)?{return Err("E_INTEGRITY: independently replayed goal value differs from discovery".into());}
            if matches!(goal,Goal::Exact(_)){
                if !goal.matches_exact(actual){return Err("E_INTEGRITY: independently replayed exact goal not satisfied".into());}
                state.verified=std::mem::take(&mut state.replayed);state.replay=None;break;
            }
            let criterion=goal.criterion(state.criterion_replay_index)?;
            let q=criterion.request(&model,actual,json!({"steps":execution,"memoryBytes":memory-resident}),state.criterion_replay.as_ref());
            let result=super::grounding::apply(&q,cancel)?;
            state.native_steps=state.native_steps.saturating_add(result["receipt"]["stepsThisGrant"].as_u64().unwrap_or(0));
            if result["state"]=="suspended"{state.criterion_replay=Some(result["checkpoint"].clone());blocker=result["blocker"].clone();child_blocked=true;break;}
            if !criterion.satisfied(&result){return Err("E_EVIDENCE: independently replayed value fails acquired goal criterion".into());}
            state.criterion_replay_receipts.push(criterion_receipt(&result));state.criterion_replay=None;state.criterion_replay_index+=1;
            if state.criterion_replay_index<goal.criteria().len(){continue;}
            let mut proof=state.replayed.clone();let mut roots=proof["sourceEvidence"].as_array().cloned().unwrap_or_default();
            for receipt in &state.criterion_replay_receipts{for root in receipt["sourceEvidence"].as_array().into_iter().flatten(){if !roots.contains(root){roots.push(root.clone());}}}
            if goal.criteria().len()==1{proof["criterionFirstAssessment"]=state.criterion_first.clone();proof["criterionIndependentReplay"]=state.criterion_replay_receipts[0].clone();}
            else{proof["criteriaFirstAssessment"]=state.criterion_first.clone();proof["criteriaIndependentReplay"]=json!(state.criterion_replay_receipts);}
            proof["sourceEvidence"]=json!(roots);state.verified=proof;state.replayed=Value::Null;state.criterion_first=Value::Null;state.replay=None;
            state.criterion_replay_index=0;state.criterion_replay_receipts.clear();break;
        }
        if let Some(mut check)=state.check.take(){
            let criterion=goal.criterion(check.criterion)?;
            let q=criterion.request(&model,state.reference(check.reference)?,json!({"steps":execution,"memoryBytes":memory-resident}),check.pending.as_ref());
            let result=super::grounding::apply(&q,cancel)?;state.native_steps=state.native_steps.saturating_add(result["receipt"]["stepsThisGrant"].as_u64().unwrap_or(0));
            if result["state"]=="suspended"{check.pending=Some(result["checkpoint"].clone());state.check=Some(check);blocker=result["blocker"].clone();child_blocked=true;break;}
            if criterion.satisfied(&result){
                check.receipts.push(criterion_receipt(&result));check.criterion+=1;check.pending=None;
                if check.criterion==goal.criteria().len(){state.found=Some(check.reference);state.criterion_first=if check.receipts.len()==1{check.receipts.remove(0)}else{json!(check.receipts)};}
                else{state.check=Some(check);}
            }else{
                state.criterion_rejected=state.criterion_rejected.saturating_add(1);
                // Keep one actual discriminating partial result. The failed
                // criterion stops this trial; later criteria are not presumed
                // true or false. Prefix support is not objective completion.
                let computed=result["state"]=="completed"&&result["externalEffectsAuthorized"]==false;
                let replace=state.best_partial.as_ref().is_none_or(|old|check.criterion>old.unmet||
                    check.criterion==old.unmet&&computed&&old.observation["computed"]!=true);
                if replace{
                    state.best_partial=Some(PartialGoal{reference:check.reference,satisfied:check.receipts,unmet:check.criterion,
                        observation:json!({"computed":computed,"expected":criterion.expected,"actual":if computed{result["result"].clone()}else{Value::Null},
                            "state":result["state"],"programDigest":criterion.program,"evidenceDigest":criterion.evidence,
                            "receipt":result["receipt"],"sourceEvidence":result["sourceEvidence"]})});
                }
            }
            continue;
        }
        if !state.projections.is_empty(){state.project(&goal)?;continue;}
        if let Some(mut trial)=state.trial.take(){
            let concept=state.catalog.get(trial.concept).ok_or("E_CHECKPOINT: grounded goal concept cursor")?;
            let mut q=json!({"model":model,"lexeme":concept.lexeme,"programDigest":concept.program_digest,"evidenceDigest":concept.evidence_digest,
                "input":state.input(&trial.mode,&trial.refs)?,"grant":{"steps":execution,"memoryBytes":memory-resident}});
            if let Some(cp)=&trial.pending{q["checkpoint"]=cp.clone();}
            let result=super::grounding::apply(&q,cancel)?;
            state.native_steps=state.native_steps.saturating_add(result["receipt"]["stepsThisGrant"].as_u64().unwrap_or(0));
            if result["state"]=="suspended"{trial.pending=Some(result["checkpoint"].clone());state.trial=Some(trial);blocker=result["blocker"].clone();child_blocked=true;break;}
            state.trials=state.trials.saturating_add(1);
            if result["state"]=="completed"&&result["externalEffectsAuthorized"]==false{
                let value=result["result"].clone();let key=raw_key(&value)?;
                if !state.value_keys.contains_key(&key){state.add_node(value,Some(Derivation{concept:trial.concept,mode:trial.mode,refs:trial.refs,receipt:result["receipt"].clone()}));}
            }else{state.rejected=state.rejected.saturating_add(1);}continue;
        }
        if !state.next_trial()?{exhausted=true;break;}
    }
    let complete=!state.verified.is_null();let plan=state.found.map(|found|state.replay_steps(found)).transpose()?.unwrap_or_default();
    if child_blocked{engineering::include_parent_memory(&mut blocker,(serde_json::to_vec(&state).map_err(|e|e.to_string())?.len()as u64).saturating_mul(8));}
    let value=if complete&&!goal.outputs().is_empty(){state.verified["result"].clone()}else if complete{state.reference(state.found.ok_or("E_INVARIANT: achieved goal reference")?)?.clone()}else{Value::Null};
    let mut sources=state.verified["sourceEvidence"].as_array().cloned().unwrap_or_default();let root=request["sourceRoot"].clone();if !sources.contains(&root){sources.push(root);}
    if exhausted{if let Some(partial)=&state.best_partial{
        for receipt in partial.satisfied.iter().chain(std::iter::once(&partial.observation)){
            for source in receipt["sourceEvidence"].as_array().into_iter().flatten(){if !sources.contains(source){sources.push(source.clone());}}
        }
    }}
    let acquisition=if exhausted&&!complete{
        let partial=if let Some(partial)=&state.best_partial{
            let criterion=goal.criterion(partial.unmet)?;
            json!({"candidate":state.reference(partial.reference)?,"satisfiedPrefixCount":partial.satisfied.len(),
                "satisfiedCriteria":partial.satisfied,"firstUnmetCriterion":{"index":partial.unmet,"lexeme":criterion.lexeme,
                    "programDigest":criterion.program,"evidenceDigest":criterion.evidence,"expected":criterion.expected},
                "actualCriterionObservation":partial.observation,"remainingCriteriaNotEvaluated":goal.criteria().len().saturating_sub(partial.unmet+1),
                "candidateSatisfiesGoal":false})
        }else{Value::Null};
        json!({"schema":"asterion.control.grounded-goal-acquisition/1","state":"more-mechanisms-or-evidence-required",
            "goalMode":if !goal.outputs().is_empty(){"ordered-output-set"}else if matches!(goal,Goal::Exact(_)){"exact-value"}else{"conjunctive-criteria"},
            "observedOutputIndices":state.found_outputs.iter().enumerate().filter_map(|(i,v)|v.map(|_|i)).collect::<Vec<_>>(),"unresolvedOutputIndices":state.found_outputs.iter().enumerate().filter_map(|(i,v)|if v.is_none(){Some(i)}else{None}).collect::<Vec<_>>(),
            "typedArgumentNeeds":state.typed_needs.values().filter(|n|n["conceptIndex"].as_u64().is_some_and(|i|!state.typed_possible.contains(&(i as usize)))).collect::<Vec<_>>(),
            "bestObservedPrefix":partial,"criterionCount":goal.criteria().len(),"catalogMechanismsConsidered":state.catalog.len(),
            "observedValueReferences":state.refs.len(),"conceptTrials":state.trials,"rejectedCriterionValues":state.criterion_rejected,
            "exhaustedCurrentAcquiredMechanisms":true,"unrestrictedImpossibilityEstablished":false,"observationEstablished":false,
            "externalEffectsAuthorized":false,"sourceRoot":request["sourceRoot"]})
    }else{Value::Null};
    let template=if complete&&!plan.is_empty()&&!goal.outputs().is_empty(){
        let outputs=state.found_outputs.iter().copied().collect::<Option<Vec<_>>>().ok_or("E_INVARIANT: achieved output template")?;
        let written=outputs.iter().map(|&i|{let r=&state.refs[i];if state.nodes[r.node].derived.is_some(){json!({"kind":"prior-concept-result","step":format!("goal-node-{}",r.node),"path":r.path})}else{json!({"kind":"goal-input","index":r.node,"path":r.path})}}).collect::<Vec<_>>();
        let mut template=json!({"schema":"asterion.control.grounded-goal-template/2","modelRevision":model.revision,"inputCount":inputs.len(),
            "steps":state.template_steps_for(&outputs,true)?,"outputs":written,"sourceEvidence":sources,"activationAuthorized":false});
        template["digest"]=json!(raw_key(&template)?);template
    }else if complete&&!plan.is_empty(){
        let found=state.found.ok_or("E_INVARIANT: achieved goal template")?;
        let mut template=json!({"schema":"asterion.control.grounded-goal-template/1","modelRevision":model.revision,
            "inputCount":inputs.len(),"steps":state.template_steps(found,true)?,"resultPath":state.refs[found].path,"sourceEvidence":sources,
            "activationAuthorized":false});
        template["digest"]=json!(raw_key(&template)?);template
    }else{Value::Null};
    state.seal()?;
    Ok(json!({"state":if complete{"goal-achieved"}else if exhausted{"unresolved"}else{"suspended"},"complete":complete,"objectiveComplete":complete,
        "result":value,"discoveredComposition":plan,"independentReplayVerified":complete,"replayEvidence":state.verified,
        "reusableTemplate":template,"reusedTemplate":false,"acquisitionObjective":acquisition,
        "sourceRoot":request["sourceRoot"],"sourceEvidence":sources,"externalEffectsAuthorized":false,"generalConceptualUnderstandingQualified":false,
        "goalCriteriaIndependentlyReplayed":if complete{goal.criteria().len()}else{0},
        "scope":"exact value, ordered output set or conjunction of independently grounded Boolean criteria over observed pure concept computations; no unrestricted problem-solving claim",
        "goalCriterionIndependentlyReplayed":complete&&!goal.criteria().is_empty(),
        "blocker":blocker,"checkpoint":state,"progress":{"workThisGrant":state.work-start,"workTotal":state.work,"nativeStepsTotal":state.native_steps,
            "conceptTrials":state.trials,"criterionRejectedValues":state.criterion_rejected,"inapplicableTrials":state.rejected,"typedDomainReferencesExamined":state.typed_examined,"typedDomainReferencesRejected":state.typed_rejected,"typedArgumentCombinationsRejected":state.typed_combinations_rejected,"distinctValueReferences":state.refs.len(),"epochs":state.epochs}}))
}

/// A prior successful derivation is a reusable hypothesis. Replace only
/// original input locations, execute with the new inputs, and independently
/// replay the result and all current goal criteria. A mismatch falls back to
/// fresh discovery; a prior successful result is never a new proof.
#[derive(Clone,Debug,Serialize,Deserialize)]
struct Reuse{
    schema:String,binding:String,phase:String,first:Value,replay:Value,pending:Option<Value>,
    first_criteria:Vec<Value>,replay_criteria:Vec<Value>,criterion:usize,work:u64,native_steps:u64,compose_progress:u64,digest:String,
}
impl Reuse{
    fn seal(&mut self)->Result<(),String>{self.digest.clear();self.digest=raw_key(&serde_json::to_value(&*self).map_err(|e|e.to_string())?)?;Ok(())}
}
fn bind_template(value:&Value,inputs:&[Value])->Option<Value>{
    if value["kind"]=="goal-input"{
        let object=value.as_object()?;if object.len()!=3{return None;}
        let index=value["index"].as_u64()? as usize;let path=value["path"].as_str()?;
        return inputs.get(index)?.pointer(path).filter(|v|safe_value(v)).cloned();
    }
    if value["kind"]=="prior-concept-result"{return Some(value.clone());}
    match value{
        Value::Array(values)=>Some(Value::Array(values.iter().map(|v|bind_template(v,inputs)).collect::<Option<Vec<_>>>()?)),
        Value::Object(object)=>Some(Value::Object(object.iter().map(|(key,value)|Some((key.clone(),bind_template(value,inputs)?))).collect::<Option<serde_json::Map<_,_>>>()?)),
        _=>Some(value.clone()),
    }
}
fn rebound_outputs(template:&Value,inputs:&[Value],composition:&Value)->Option<Value>{
    let mut values=vec![];for row in template["outputs"].as_array()?{
        let object=row.as_object()?;if object.len()!=3{return None;}
        let path=row["path"].as_str()?;let value=match row["kind"].as_str()?{
            "goal-input"=>inputs.get(usize::try_from(row["index"].as_u64()?).ok()?)?.pointer(path)?,
            "prior-concept-result"=>composition["stepResults"].get(row["step"].as_str()?)?.pointer(path)?,_=>return None};
        values.push(value.clone());
    }Some(json!(values))
}
fn reuse_unresolved(reason:&str,work:u64,native:u64)->Value{
    json!({"state":"reuse-not-applicable","complete":false,"objectiveComplete":false,"reason":reason,
        "independentReplayVerified":false,"externalEffectsAuthorized":false,
        "progress":{"workThisGrant":work,"nativeStepsTotal":native}})
}
pub(super) fn reuse(request:&Value,cancel:&AtomicBool)->Result<Value,String>{
    let model=read_model(request)?;let inputs=array(request,"inputs")?;let goal=Goal::read(request,&model)?;let multi=!goal.outputs().is_empty();text(request,"sourceRoot")?;
    let template=&request["template"];let mut unsigned=template.clone();
    if let Some(fields)=unsigned.as_object_mut(){fields.remove("digest");}
    if template["schema"]!=(if multi{"asterion.control.grounded-goal-template/2"}else{"asterion.control.grounded-goal-template/1"})||template["modelRevision"].as_str().is_none_or(|v|v.is_empty())||
        template["activationAuthorized"]!=false||template["digest"]!=json!(raw_key(&unsigned)?)||
        template["inputCount"].as_u64()!=Some(inputs.len() as u64)||inputs.iter().any(|v|!safe_value(v)){
        return Ok(reuse_unresolved("template or input identity not applicable",0,0));
    }
    let Some(rows)=template["steps"].as_array().filter(|v|!v.is_empty())else{return Ok(reuse_unresolved("no reusable derivation",0,0));};
    let path=if multi{if template["outputs"].as_array().is_none_or(|rows|rows.len()!=goal.outputs().len()){return Ok(reuse_unresolved("ordered output template differs from new goal extent",0,0));}""}
        else{let Some(path)=template["resultPath"].as_str()else{return Ok(reuse_unresolved("missing output projection",0,0));};path};
    let mut steps=Vec::new();
    for row in rows{
        // Model revision is historical provenance, not a lifetime ceiling.
        // Every reused mechanism must still be a unique, qualified, exact
        // program and evidence identity in the currently admitted model.
        let lexeme=text(row,"lexeme")?;let program=text(row,"programDigest")?;let evidence=text(row,"evidenceDigest")?;
        let current=model.lexical_meanings.get(lexeme).into_iter().flatten().filter(|candidate|
            candidate.value["kind"]=="executable-concept"&&candidate.value["qualification"]=="source-disjoint finite observation agreement; unrestricted meaning unqualified"&&
            candidate.value["programDigest"]==program&&candidate.value["evidenceDigest"]==evidence&&!candidate.sources.is_empty()).collect::<Vec<_>>();
        if current.len()!=1{return Ok(reuse_unresolved("exact grounded mechanism or evidence is no longer uniquely available",0,0));}
        if engineering::digest("control.engineering.source",&current[0].value["program"])?!=program{
            return Err("E_REVISION: retained grounded mechanism program changed".into());
        }
        if request.get("checkpoint").is_none(){
            let semantics=engineering::analyze_program(&current[0].value["program"],None)?;
            if semantics["pure"]!=true||semantics["lexicallyClosed"]!=true||semantics["callsWellBound"]!=true{
                return Ok(reuse_unresolved("retained mechanism is no longer an admitted pure computation",0,0));
            }
        }
        if goal.excluded(program,evidence){
            return Ok(reuse_unresolved("current independent criterion cannot generate a candidate",0,0));
        }
        let Some(input)=bind_template(&row["input"],inputs)else{return Ok(reuse_unresolved("new inputs do not supply a prior reference",0,0));};
        let mut step=row.clone();step["input"]=input;steps.push(step);
    }
    let binding=raw_key(&json!({"goal":binding(request,&model)?,"template":template["digest"],"steps":steps}))?;
    let mut state=if let Some(cursor)=request.get("checkpoint"){
        let mut state:Reuse=serde_json::from_value(cursor.clone()).map_err(|e|e.to_string())?;let pin=state.digest.clone();state.seal()?;
        if state.schema!="asterion.control.grounded-goal-reuse/1"||state.binding!=binding||state.digest!=pin||
            !matches!(state.phase.as_str(),"first-compose"|"first-criteria"|"replay-compose"|"replay-criteria")||state.criterion>goal.criteria().len(){
            return Err("E_REVISION: changed grounded goal reuse continuation".into());
        }state
    }else{Reuse{schema:"asterion.control.grounded-goal-reuse/1".into(),binding,phase:"first-compose".into(),first:Value::Null,replay:Value::Null,
        pending:None,first_criteria:vec![],replay_criteria:vec![],criterion:0,work:0,native_steps:0,compose_progress:0,digest:String::new()}};
    let limit=request["grant"]["steps"].as_u64().unwrap_or(4096);
    let execution=request["grant"]["executionSteps"].as_u64().unwrap_or(512);
    let memory=request["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20);
    if limit==0||execution==0||memory==0{return Err("E_RESOURCE: positive renewable template replay grant required".into());}
    let start=state.work;let mut blocker=Value::Null;let mut child_blocked=false;let mut verified=false;
    while state.work-start<limit{
        if cancel.load(Ordering::Acquire){blocker=json!({"kind":"interrupted"});break;}
        let resident=(serde_json::to_vec(&state).map_err(|e|e.to_string())?.len()as u64).saturating_mul(8);
        if resident>=memory{blocker=json!({"kind":"memory","minimumMemoryBytes":resident.saturating_add(1)});break;}
        state.work=state.work.checked_add(1).ok_or("E_RESOURCE: template replay work counter")?;
        if state.phase.ends_with("-compose"){
            let first=state.phase=="first-compose";
            let mut q=json!({"model":model,"steps":steps,"grant":{"steps":1,"executionSteps":execution,"memoryBytes":memory-resident}});
            if let Some(cp)=&state.pending{q["checkpoint"]=cp.clone();}
            let mut result=super::grounding::compose(&q,cancel)?;
            let native=result["progress"]["nativeStepsTotal"].as_u64().unwrap_or(state.compose_progress);
            state.native_steps=state.native_steps.saturating_add(native.checked_sub(state.compose_progress).ok_or("E_INVARIANT: reuse native work regression")?);state.compose_progress=native;
            if result["state"]=="suspended"{state.pending=Some(result["checkpoint"].clone());blocker=result["blocker"].clone();child_blocked=true;break;}
            if result["complete"]!=true||result["externalEffectsAuthorized"]!=false{return Ok(reuse_unresolved("rebound source composition did not complete",state.work-start,state.native_steps));}
            result.as_object_mut().unwrap().remove("checkpoint");
            if multi{
                let Some(values)=rebound_outputs(template,inputs,&result)else{return Ok(reuse_unresolved("rebound ordered output projection absent",state.work-start,state.native_steps));};
                if values!=json!(goal.outputs()){return Ok(reuse_unresolved("rebound composition does not satisfy every new output",state.work-start,state.native_steps));}
                if !first&&state.first["result"]!=values{return Err("E_INTEGRITY: independently replayed output set differs".into());}
                result["result"]=values;result["allOutputsIndependentlyVerified"]=json!(!first);
                state.pending=None;state.compose_progress=0;state.criterion=0;
                if first{state.first=result;state.phase="replay-compose".into();continue;}else{state.replay=result;verified=true;break;}
            }
            let Some(actual)=result["result"].pointer(path)else{return Ok(reuse_unresolved("rebound output projection absent",state.work-start,state.native_steps));};
            if !first&&state.first["result"].pointer(path)!=Some(actual){return Err("E_INTEGRITY: independently replayed template result differs".into());}
            if matches!(goal,Goal::Exact(_))&&!goal.matches_exact(actual){return Ok(reuse_unresolved("rebound composition does not satisfy the new exact goal",state.work-start,state.native_steps));}
            state.pending=None;state.compose_progress=0;state.criterion=0;
            if first{state.first=result;state.phase=if goal.criteria().is_empty(){"replay-compose"}else{"first-criteria"}.into();}
            else{state.replay=result;state.phase="replay-criteria".into();if goal.criteria().is_empty(){verified=true;break;}}
        }else{
            let first=state.phase=="first-criteria";let value=if first{&state.first}else{&state.replay};
            let actual=value["result"].pointer(path).ok_or("E_INVARIANT: reuse criterion output")?;
            let criterion=goal.criterion(state.criterion)?;
            let q=criterion.request(&model,actual,json!({"steps":execution,"memoryBytes":memory-resident}),state.pending.as_ref());
            let result=super::grounding::apply(&q,cancel)?;
            state.native_steps=state.native_steps.saturating_add(result["receipt"]["stepsThisGrant"].as_u64().unwrap_or(0));
            if result["state"]=="suspended"{state.pending=Some(result["checkpoint"].clone());blocker=result["blocker"].clone();child_blocked=true;break;}
            if !criterion.satisfied(&result){return Ok(reuse_unresolved("rebound composition does not satisfy the new acquired criterion",state.work-start,state.native_steps));}
            let receipt=criterion_receipt(&result);
            if first{state.first_criteria.push(receipt);}else{state.replay_criteria.push(receipt);}
            state.pending=None;state.criterion+=1;
            if state.criterion==goal.criteria().len(){
                if first{state.phase="replay-compose".into();state.criterion=0;}
                else{verified=true;break;}
            }
        }
    }
    if verified{
        let value=state.replay["result"].pointer(path).ok_or("E_INVARIANT: replayed output projection")?.clone();
        let mut roots=state.replay["sourceEvidence"].as_array().cloned().unwrap_or_default();
        for row in &state.replay_criteria{for root in row["sourceEvidence"].as_array().into_iter().flatten(){if !roots.contains(root){roots.push(root.clone());}}}
        if !roots.contains(&request["sourceRoot"]){roots.push(request["sourceRoot"].clone());}
        let mut proof=state.replay;proof["criteriaFirstAssessment"]=json!(state.first_criteria);proof["criteriaIndependentReplay"]=json!(state.replay_criteria);proof["sourceEvidence"]=json!(roots);
        // Renew the hypothesis only after both exact replays. Old utterance
        // sources no longer need to sustain a newly verified computation.
        let mut renewed=unsigned;renewed["modelRevision"]=json!(model.revision);renewed["sourceEvidence"]=json!(roots);
        renewed["digest"]=json!(raw_key(&renewed)?);
        return Ok(json!({"state":"goal-achieved","complete":true,"objectiveComplete":true,"result":value,"discoveredComposition":steps,
            "reusedTemplate":true,"reusableTemplate":renewed,"independentReplayVerified":true,"replayEvidence":proof,"sourceEvidence":roots,
            "templateOriginEvidence":template["sourceEvidence"],"templateOriginRevision":template["modelRevision"],"originEvidenceIsNewProof":false,
            "goalCriteriaIndependentlyReplayed":goal.criteria().len(),"externalEffectsAuthorized":false,
            "generalConceptualUnderstandingQualified":false,"progress":{"workThisGrant":state.work-start,"workTotal":state.work,"nativeStepsTotal":state.native_steps}}));
    }
    if child_blocked{engineering::include_parent_memory(&mut blocker,(serde_json::to_vec(&state).map_err(|e|e.to_string())?.len()as u64).saturating_mul(8));}
    state.seal()?;
    Ok(json!({"state":"suspended","complete":false,"objectiveComplete":false,"checkpoint":state,"blocker":blocker,
        "externalEffectsAuthorized":false,"progress":{"workThisGrant":state.work-start,"workTotal":state.work,"nativeStepsTotal":state.native_steps}}))
}
