//! Learn reusable *procedural* applicability from actual typed workflow
//! executions. A method's historical global success count is not evidence
//! that it works in a different dependency structure. Anonymous graph and
//! producer/consumer role relations are learned across disjoint source
//! lineages and previously unseen target mechanisms.
//!
//! Separate execution reliability from actual independently compared
//! behavior. Completion is never semantic correctness. The latter is
//! admitted only by an exact independently assessed native case matched to
//! actual program, stage input and output evidence. No historical values,
//! domain names or mechanism IDs occur in a learned condition.
use serde::{Deserialize,Serialize};
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet,VecDeque};
use std::sync::atomic::{AtomicBool,Ordering};

pub const SCHEMA:&str="asterion.control.source-disjoint-procedural-context-law-planning-profile/1";
type Features=BTreeMap<String,i64>;
/// Work is measured in structural processing quanta, including source case
/// admission and bitset comparisons. This is separate from target VM steps.
struct Meter<'a>{limit:u64,used:u64,minimum:u64,cancel:&'a AtomicBool}
impl Meter<'_>{
    fn take(&mut self,units:usize)->bool{
        if self.cancel.load(Ordering::Acquire){return false;}
        let units=u64::try_from(units.max(1)).unwrap_or(u64::MAX);
        let needed=self.used.saturating_add(units);
        if needed>self.limit{self.minimum=self.minimum.max(needed);return false;}
        self.used=needed;true
    }
}
pub struct LearnResult{
    pub models:Vec<Value>,pub next_mode:usize,pub complete:bool,pub work_used:u64,pub minimum_work:u64
}
fn hash(v:&Value)->String{asterion_store::persistence::hash(v.to_string().as_bytes())}
fn hex(s:&str)->bool{s.len()==64&&s.bytes().all(|b|b.is_ascii_hexdigit())}
fn pins(v:&Value)->BTreeSet<String>{v.as_array().into_iter().flatten().filter_map(Value::as_str).filter(|p|hex(p)).map(str::to_owned).collect()}
fn source_pins(v:&Value)->BTreeSet<String>{
    v.as_array().into_iter().flatten().flat_map(|r|r["sourceSha256"].as_str().into_iter().chain(r["originalIndependentWitnessSha256s"].as_array().into_iter().flatten().filter_map(Value::as_str))).filter(|p|hex(p)).map(str::to_owned).collect()
}
fn source_roots(v:&Value)->BTreeSet<String>{v.as_array().into_iter().flatten().filter_map(|r|r["sourceId"].as_str()).map(|r|hash(&json!(["original-procedure-source-root",r]))).collect()}
/// Value-free original source cohorts for execution reliability. The
/// separately labeled owner request supplies lineage only, never a source
/// observation, independent behavior verdict, or operational authority.
pub fn strategy_source_cohort(pins:&Value,owner:&Value)->Option<BTreeSet<String>>{
    let mut content=source_pins(pins);let mut roots=source_roots(pins);
    if owner["schema"]=="asterion.control.registered-owner-request-lineage/1"&&owner["actualOwnerRequestLineageOnly"]==true&&owner["independentOutcomeEvidenceEstablished"]==false&&owner["externalEffectsAuthorized"]==false{
        if let (Some(root),Some(pin))=(owner["sourceRoot"].as_str().filter(|r|r.strip_prefix("utterance:").is_some_and(hex)),owner["sourceSha256"].as_str().filter(|p|hex(p))){
            roots.insert(hash(&json!(["original-procedure-source-root",root])));content.insert(pin.to_owned());
        }
    }
    if content.is_empty()||roots.is_empty(){return None;}
    Some(content.into_iter().map(|p|format!("content:{p}")).chain(roots.into_iter().map(|r|format!("root:{r}"))).collect())
}
fn sealed(v:&Value)->bool{v["digest"].as_str()==Some(hash(&v["body"]).as_str())}
fn size(n:usize)->i64{i64::try_from(n).unwrap_or(i64::MAX)}

pub fn anonymous_shape(v:&Value,depth:usize)->Option<Value>{
    if depth>12{return None;}
    let kind=v["kind"].as_str().or_else(||v["type"].as_str())?;
    let shape=if let Some(fields)=v["fields"].as_object().or_else(||v["properties"].as_object()){
        let mut children=fields.values().map(|x|anonymous_shape(x,depth+1)).collect::<Option<Vec<_>>>()?;
        children.sort_by_key(Value::to_string);json!({"kind":"record","children":children})
    }else if kind=="array"{json!({"kind":"array","item":anonymous_shape(v.get("item").or_else(||v.get("items"))?,depth+1)?})}
    else{json!({"kind":kind})};
    let mut result=shape;result["optional"]=json!(v["optional"]==true);result["nullable"]=json!(v["nullable"]==true);Some(result)
}
pub fn signature(input:&Value,output:&Value)->Option<Value>{Some(json!({"input":anonymous_shape(input,0)?,"output":anonymous_shape(output,0)?}))}

#[derive(Default)]struct ShapeExtent{leaves:i64,required:i64,collections:i64,records:i64,nullable:i64,depth:i64}
fn shape_extent(v:&Value)->Option<ShapeExtent>{
    let mut e=ShapeExtent::default();let mut queue=vec![(v,0i64,true)];
    while let Some((x,d,parent_required))=queue.pop(){
        let kind=x["kind"].as_str()?;let required=parent_required&&x["optional"]!=true;
        e.depth=e.depth.max(d);e.nullable+=(x["nullable"]==true)as i64;
        match kind{
            "record"=>{e.records+=1;for child in x["children"].as_array()?{queue.push((child,d+1,required));}},
            "array"=>{e.collections+=1;queue.push((x.get("item")?,d+1,required));},
            _=>{e.leaves+=1;e.required+=required as i64;}
        }
    }
    Some(e)
}
fn add_shape(f:&mut Features,prefix:&str,v:&Value){
    let Some(e)=shape_extent(v)else{return;};
    for (name,n) in [("leaf-roles",e.leaves),("required-leaf-roles",e.required),("collection-roles",e.collections),("record-roles",e.records),("nullable-roles",e.nullable),("nesting-depth",e.depth)]{
        f.insert(format!("{prefix}/{name}"),n);
    }
}
/// Typed local producer-consumer relation can be evaluated during actual
/// backward discovery, before a whole current closure is available.
pub fn edge_features(producer:&Value,consumer:&Value,from_shape:&Value,to_shape:&Value,same_mechanism:bool)->Features{
    let mut f=Features::new();
    add_shape(&mut f,"producer-input",&producer["input"]);add_shape(&mut f,"producer-output",&producer["output"]);
    add_shape(&mut f,"consumer-input",&consumer["input"]);add_shape(&mut f,"consumer-output",&consumer["output"]);
    add_shape(&mut f,"linked-producer-role",from_shape);add_shape(&mut f,"linked-consumer-role",to_shape);
    f.insert("edge/exact-anonymous-role-shape".into(),(from_shape==to_shape)as i64);
    f.insert("edge/producer-and-consumer-same-typed-interface".into(),(producer==consumer)as i64);
    f.insert("edge/producer-and-consumer-same-mechanism".into(),same_mechanism as i64);
    if let(Some(a),Some(b))=(shape_extent(from_shape),shape_extent(to_shape)){
        f.insert("edge/linked-role-leaf-extent-difference".into(),a.leaves-b.leaves);
        f.insert("edge/linked-role-required-extent-difference".into(),a.required-b.required);
        f.insert("edge/linked-role-nesting-depth-difference".into(),a.depth-b.depth);
    }
    f
}
struct Edge{from:usize,to:usize,features:Features,from_shape:Value,to_shape:Value}
struct Graph<'a>{nodes:Vec<&'a Value>,edges:Vec<Edge>,features:Vec<Features>}
fn graph<'a>(nodes:&'a Value,topology:&Value)->Option<Graph<'a>>{
    let rows=nodes.as_array()?;if rows.is_empty(){return None;}
    let mut ord=BTreeMap::new();let mut stages=Vec::new();
    for row in rows{
        if !row["mechanismSignature"].is_object()||!row["terminalGoalRole"].is_boolean()||ord.insert(row["role"].as_u64()?,stages.len()).is_some(){return None;}
        if !row["observedMechanismDigest"].as_str().is_some_and(hex){return None;}
        stages.push(row);
    }
    let n=stages.len();let mut parents=vec![BTreeSet::<usize>::new();n];let mut children=parents.clone();let mut edges=Vec::new();
    for r in topology.as_array()?{
        let from=*ord.get(&r["producerRole"].as_u64()?)?;let to=*ord.get(&r["consumerRole"].as_u64()?)?;
        let a=&r["producerOutputShape"];let b=&r["consumerInputShape"];
        if from==to||!a.is_object()||!b.is_object(){return None;}
        parents[to].insert(from);children[from].insert(to);
        edges.push(Edge{from,to,features:edge_features(&stages[from]["mechanismSignature"],&stages[to]["mechanismSignature"],a,b,stages[from]["observedMechanismDigest"]==stages[to]["observedMechanismDigest"]),from_shape:a.clone(),to_shape:b.clone()});
    }
    let mut waiting=parents.iter().map(BTreeSet::len).collect::<Vec<_>>();let mut queue=waiting.iter().enumerate().filter(|(_,count)|**count==0).map(|(i,_)|i).collect::<VecDeque<_>>();let mut order=Vec::new();
    while let Some(i)=queue.pop_front(){order.push(i);for &j in &children[i]{waiting[j]-=1;if waiting[j]==0{queue.push_back(j);}}}
    if order.len()!=n{return None;}
    let mut ancestors=vec![BTreeSet::<usize>::new();n];let mut descendants=ancestors.clone();let mut depth=vec![0usize;n];let mut span=depth.clone();
    for &i in &order{for &p in &parents[i]{let prior=ancestors[p].clone();ancestors[i].extend(prior);ancestors[i].insert(p);depth[i]=depth[i].max(depth[p]+1);}}
    for &i in order.iter().rev(){for &p in &children[i]{let later=descendants[p].clone();descendants[i].extend(later);descendants[i].insert(p);span[i]=span[i].max(span[p]+1);}}
    let mut features=Vec::new();
    for i in 0..n{
        let mut f=Features::new();let inc=edges.iter().filter(|e|e.to==i).collect::<Vec<_>>();let out=edges.iter().filter(|e|e.from==i).collect::<Vec<_>>();
        let mut reconvergence=0usize;let mut ancestor_related=0usize;let p=parents[i].iter().copied().collect::<Vec<_>>();
        for (at,&a) in p.iter().enumerate(){for &b in &p[at+1..]{if !ancestors[a].is_disjoint(&ancestors[b]){reconvergence+=1;}if ancestors[a].contains(&b)||ancestors[b].contains(&a){ancestor_related+=1;}}}
        let input_extent=shape_extent(&stages[i]["mechanismSignature"]["input"]);
        add_shape(&mut f,"stage-input",&stages[i]["mechanismSignature"]["input"]);add_shape(&mut f,"stage-output",&stages[i]["mechanismSignature"]["output"]);
        let incoming_leaf_extent=inc.iter().map(|e|shape_extent(&e.to_shape).map(|s|s.required)).collect::<Option<Vec<_>>>().map(|roles|roles.into_iter().sum::<i64>());
        for(name,v)in [
            ("procedure-stage-count",size(n)),("prior-stage-dependency-count",size(parents[i].len())),("dependent-stage-count",size(children[i].len())),
            ("all-prerequisite-stage-count",size(ancestors[i].len())),("all-dependent-stage-count",size(descendants[i].len())),
            ("longest-prerequisite-chain",size(depth[i])),("longest-dependent-chain",size(span[i])),
            ("linked-input-role-count",size(inc.len())),("linked-output-role-count",size(out.len())),
            ("reconvergent-prerequisite-branch-pairs",size(reconvergence)),("ancestor-related-prerequisite-pairs",size(ancestor_related)),
            ("distinct-incoming-anonymous-role-shapes",size(inc.iter().map(|e|e.to_shape.to_string()).collect::<BTreeSet<_>>().len())),
            ("exactly-shaped-incoming-links",size(inc.iter().filter(|e|e.from_shape==e.to_shape).count())),
            ("same-mechanism-prerequisites",size(parents[i].iter().filter(|&&p|stages[p]["observedMechanismDigest"]==stages[i]["observedMechanismDigest"]).count())),
            ("terminal-objective-stage",(stages[i]["terminalGoalRole"]==true)as i64)
        ]{f.insert(format!("stage/{name}"),v);}
        if let Some(linked)=incoming_leaf_extent{f.insert("stage/incoming-required-role-leaf-extent".into(),linked);if let Some(extent)=input_extent{f.insert("stage/required-role-extent-minus-linked-extent".into(),extent.required-linked);}}
        features.push(f);
    }
    Some(Graph{nodes:stages,edges,features})
}
/// Compact identity of the actually executed native stage, no source values.
pub fn native_execution_identity(receipt:&Value,capability:&str)->Value{
    if receipt["schema"]!="asterion.control.native-computation-skill-execution/1"||receipt["state"]!="completed"||receipt["executionEstablished"]!=true||receipt["externalEffectsAuthorized"]!=false||receipt["skillDigest"]!=capability{return Value::Null;}
    let Some(stages)=receipt["stageReceipts"].as_array().filter(|a|!a.is_empty())else{return Value::Null;};
    if stages.iter().any(|r|!["programDigest","inputDigest","outputDigest"].iter().all(|k|r[*k].as_str().is_some_and(hex))||!r["actualNativeExecutionReceipt"].is_object()){return Value::Null;}
    let body=json!({"schema":"asterion.control.actual-native-procedure-stage-execution-identity/1","actualCapabilityDigest":capability,"actualNativeSkillExecutionReceiptDigest":hash(receipt),"actualNativeStageReceiptIdentities":stages.iter().map(|r|json!({"programDigest":r["programDigest"],"inputDigest":r["inputDigest"],"outputDigest":r["outputDigest"],"actualNativeStageReceiptDigest":hash(r)})).collect::<Vec<_>>(),"historicalValuesRetained":false,"externalEffectsAuthorized":false});
    json!({"body":body,"digest":hash(&body)})
}
#[derive(Clone)]struct Assessment{case:String,pins:BTreeSet<String>,independent:BTreeSet<String>,source_roots:BTreeSet<String>,expected:String,witness:String,passed:bool}
type AssessmentKey=(String,String,String);
/// An independently compared native source case is not recovered from a
/// provider claim or merely a successful local workflow receipt.
fn behavior_assessments(memory:&Value,meter:&mut Meter<'_>)->Option<BTreeMap<AssessmentKey,Vec<Assessment>>>{
    let mut out=BTreeMap::<AssessmentKey,Vec<Assessment>>::new();if !sealed(memory){return Some(out);}
    for w in memory["body"]["witnesses"].as_array().into_iter().flatten(){
        if !meter.take(1){return None;}
        if w["kind"]!="native-executable-outcome"||w["independentQualificationEstablished"]!=true||w["historicalValuesRetained"]!=false||w["externalEffectsAuthorized"]!=false{continue;}
        let Some(artifact)=w["artifactIdentity"].as_str().filter(|p|hex(p))else{continue;};
        let Some(witness)=w["witnessDigest"].as_str().filter(|p|hex(p))else{continue;};
        let mut body=w.clone();if body.as_object_mut().and_then(|o|o.remove("witnessDigest")).is_none()||hash(&body)!=witness{continue;}
        let e=&w["originalEvidenceReceipt"];let fit=pins(&e["constructionContentPins"]);let held=pins(&e["independentHeldContentPins"]);
        for row in e["actualCompactIndependentExecutableCaseComparisons"].as_array().into_iter().flatten(){
            if !meter.take(1){return None;}
            let Some((case,source,passed))=super::super::experience_kernel::executable_case_identity::verified_pin(row,&fit,&held)else{continue;};
            let Some(program)=row["actualEvaluatedProgramDigest"].as_str().filter(|p|hex(p))else{continue;};
            let Some(input)=row["actualOriginalPortableStageInputWitnessDigest"].as_str().filter(|p|hex(p))else{continue;};
            let Some(expected)=row["actualOriginalPortableStageExpectedOutputWitnessDigest"].as_str().filter(|p|hex(p))else{continue;};
            let mut lineage=source.clone();lineage.extend(fit.iter().cloned());
            let rows=out.entry((artifact.into(),program.into(),input.into())).or_default();
            let Some(root)=row["actualExactIndependentExecutableCase"]["body"]["originalIndependentSource"]["sourceRoot"].as_str()else{continue;};
            let source_roots=BTreeSet::from([hash(&json!(["original-procedure-source-root",root]))]);
            if !rows.iter().any(|r|r.case==case&&r.expected==expected&&r.passed==passed){rows.push(Assessment{case,pins:lineage,independent:source,source_roots,expected:expected.into(),witness:witness.into(),passed});}
        }
    }
    Some(out)
}
#[derive(Clone,Copy,Debug,PartialEq,Eq,PartialOrd,Ord,Serialize,Deserialize)]
enum Scope{Stage,Edge}
#[derive(Clone,Copy,Debug,PartialEq,Eq,PartialOrd,Ord,Serialize,Deserialize)]
enum EvidenceKind{ExecutionReliability,IndependentBehavior}
#[derive(Clone)]struct Episode{
    id:String,scope:Scope,kind:EvidenceKind,features:Features,pass:bool,content:BTreeSet<String>,source_roots:BTreeSet<String>,mechanism:String,procedure:String,witness:String
}
fn episodes(history:&[Value],memory:&Value,current:&Value,skills:&Value,meter:&mut Meter<'_>)->Option<Vec<Episode>>{
    let current_content=source_pins(current);let current_roots=source_roots(current);
    let current_cohort=strategy_source_cohort(current,&Value::Null);
    let assessments=behavior_assessments(memory,meter)?;let mut out=BTreeMap::<String,Episode>::new();
    for p in history{
        if !meter.take(1){return None;}
        let b=&p["body"];if !sealed(p)||!matches!(b["schema"].as_str(),Some("asterion.control.actual-native-strategy-outcome-witness/1"|"asterion.control.actual-native-strategy-experience/1"))||
            b["historicalValuesRetained"]!=false||b["externalEffectsAuthorized"]!=false||b["independentObjectiveFulfillmentEstablished"]!=false{continue;}
        let content=source_pins(&b["originalSourcePins"]);if content.is_empty()||!content.is_disjoint(&current_content){continue;}
        let source_roots=source_roots(&b["originalSourcePins"]);
        if source_roots.is_empty()||!source_roots.is_disjoint(&current_roots){continue;}
        if let (Some(prior),Some(now))=(strategy_source_cohort(&b["originalSourcePins"],&b["originalOwnerRequestLineage"]),current_cohort.as_ref()){if !prior.is_disjoint(now){continue;}}
        let topology=b.get("typedDependencyTopology").unwrap_or(&b["dependencyTopology"]);
        let n=b["stageRoles"].as_array().map_or(0,Vec::len);let edges=topology.as_array().map_or(0,Vec::len);
        if !meter.take(n.saturating_mul(n).saturating_add(edges)){return None;}
        let Some(g)=graph(&b["stageRoles"],topology)else{continue;};
        let experience=b["actualStrategyExperienceDigest"].as_str().or_else(||p["digest"].as_str()).unwrap_or("");
        let procedure=b["mechanismPathDigest"].as_str().map(str::to_owned).unwrap_or_else(||hash(&json!([g.nodes.iter().map(|r|&r["observedMechanismDigest"]).collect::<Vec<_>>(),topology])));
        let witness=p["digest"].as_str().unwrap_or("").to_owned();
        if !hex(experience)||!hex(&procedure)||!hex(&witness){continue;}
        for (i,node) in g.nodes.iter().enumerate(){
            let pass=match node["actualStageState"].as_str(){Some("completed")=>true,Some("blocked")=>false,_=>continue};
            let mechanism=node["observedMechanismDigest"].as_str().unwrap_or("").to_owned();
            let admit=|out:&mut BTreeMap<String,Episode>,kind:EvidenceKind,pass:bool,case:&str,content:&BTreeSet<String>,episode_roots:&BTreeSet<String>,evidence:&str|{
                let mut add=|scope:Scope,local:&Features,edge:Option<usize>|{
                    // Distinct repeated receipts on one source remain
                    // linked in one lineage cohort, never pseudo-independent.
                    let id=hash(&json!([experience,node["role"],kind,scope,edge,case,pass]));
                    out.entry(id.clone()).or_insert(Episode{id,scope,kind,features:local.clone(),pass,content:content.clone(),source_roots:episode_roots.clone(),mechanism:mechanism.clone(),procedure:procedure.clone(),witness:evidence.into()});
                };
                add(Scope::Stage,&g.features[i],None);
                for (j,e) in g.edges.iter().enumerate().filter(|(_,e)|e.to==i&&g.nodes[e.from]["actualStageState"]=="completed"){add(Scope::Edge,&e.features,Some(j));}
            };
            admit(&mut out,EvidenceKind::ExecutionReliability,pass,experience,&content,&source_roots,&witness);
            // Complete execution is not correctness. Only an exact source
            // case from a real independently assessed native capability
            // can label the behavior of this procedure-stage context.
            if !pass{continue;}
            let identity=&node["actualNativeStageExecutionIdentity"];let ib=&identity["body"];
            if !sealed(identity)||ib["schema"]!="asterion.control.actual-native-procedure-stage-execution-identity/1"||ib["actualCapabilityDigest"]!=mechanism||ib["historicalValuesRetained"]!=false||ib["externalEffectsAuthorized"]!=false{continue;}
            let Some(stages)=ib["actualNativeStageReceiptIdentities"].as_array().filter(|r|r.len()==1)else{continue;};
            let r=&stages[0];let (Some(program),Some(input),Some(actual))=(r["programDigest"].as_str().filter(|x|hex(x)),r["inputDigest"].as_str().filter(|x|hex(x)),r["outputDigest"].as_str().filter(|x|hex(x)))else{continue;};
            let Some(cases)=assessments.get(&(mechanism.clone(),program.into(),input.into()))else{continue;};
            for case in cases{
                if !meter.take(1){return None;}
                // Require the independent case's original source lineage
                // to overlap this actual procedure context; identical
                // input alone could be a different source objective.
                if case.independent.is_disjoint(&content){continue;}
                let mut lineage=content.clone();lineage.extend(case.pins.iter().cloned());if !lineage.is_disjoint(&current_content)||!case.source_roots.is_disjoint(&current_roots){continue;}
                let combined_roots=source_roots.union(&case.source_roots).cloned().collect::<BTreeSet<_>>();
                admit(&mut out,EvidenceKind::IndependentBehavior,actual==case.expected.as_str(),&case.case,&lineage,&combined_roots,&case.witness);
            }
        }
    }
    // Independently assessed single-stage programs are themselves real
    // execution experiences, even before an ordinary multi-capability
    // workflow replays them. Their actual live capability identity and
    // exact native program are required, not a guessed interface family.
    // This lets source-acquired code, analysis, document or research
    // procedures contribute behavioral evidence immediately.
    let mut live_stages=BTreeMap::<(String,String),Value>::new();
    for(_,cap)in skills.as_object().into_iter().flatten(){
        if !meter.take(1){return None;}
        let Some(id)=cap["digest"].as_str().filter(|x|hex(x))else{continue;};
        if asterion_store::operative::digest("control.native-skill.capsule",&cap["body"]).ok().as_deref()!=Some(id){continue;}
        let Some(stages)=cap["body"]["stages"].as_array().filter(|r|r.len()==1)else{continue;};
        let Some(program)=stages[0]["programDigest"].as_str().filter(|x|hex(x))else{continue;};
        let Some(sig)=signature(&cap["body"]["externalInputShape"],&cap["body"]["outputShape"])else{continue;};
        live_stages.insert((id.into(),program.into()),sig);
    }
    for((mechanism,program,_),cases)in &assessments{
        if !meter.take(1){return None;}
        let Some(signature)=live_stages.get(&(mechanism.clone(),program.clone()))else{continue;};
        let nodes=json!([{"role":0,"mechanismSignature":signature,"observedMechanismDigest":mechanism,"terminalGoalRole":true}]);
        let topology=json!([]);let Some(g)=graph(&nodes,&topology)else{continue;};
        let procedure=hash(&json!(["native-independent-single-stage-procedure",mechanism,program]));
        for case in cases{
            if !meter.take(1){return None;}
            if case.pins.is_empty()||!case.pins.is_disjoint(&current_content)||!case.source_roots.is_disjoint(&current_roots){continue;}
            let id=hash(&json!([procedure,case.case,case.passed]));
            out.entry(id.clone()).or_insert(Episode{id,scope:Scope::Stage,kind:EvidenceKind::IndependentBehavior,features:g.features[0].clone(),pass:case.passed,content:case.pins.clone(),source_roots:case.source_roots.clone(),mechanism:mechanism.clone(),procedure:procedure.clone(),witness:case.witness.clone()});
        }
    }
    Some(out.into_values().collect())
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
struct Literal{metric:String,at_least:bool,threshold:i64}
type Clause=BTreeSet<Literal>;
fn literal_matches(f:&Features,l:&Literal)->Option<bool>{f.get(&l.metric).map(|&v|if l.at_least{v>=l.threshold}else{v<=l.threshold})}
fn fires(f:&Features,c:&Clause)->bool{!c.is_empty()&&c.iter().all(|l|literal_matches(f,l)==Some(true))}
/// The narrower legal condition implies the broader one mathematically,
/// not just because two examples happen to agree.
fn entails(narrow:&Clause,broad:&Clause)->bool{
    broad.iter().all(|b|narrow.iter().any(|a|a.metric==b.metric&&a.at_least==b.at_least&&if b.at_least{a.threshold>=b.threshold}else{a.threshold<=b.threshold}))
}
#[derive(Clone)]struct Mask(Vec<u64>);
impl Mask{
    fn empty(n:usize)->Self{Self(vec![0;(n+63)/64])}
    fn insert(&mut self,i:usize){self.0[i/64]|=1u64<<(i%64);}
    fn count(&self)->usize{self.0.iter().map(|v|v.count_ones()as usize).sum()}
    fn overlap(&self,o:&Self)->usize{self.0.iter().zip(&o.0).map(|(a,b)|(a&b).count_ones()as usize).sum()}
    fn and(&mut self,o:&Self){for(a,b)in self.0.iter_mut().zip(&o.0){*a&=*b;}}
    fn subtract(&mut self,o:&Self){for(a,b)in self.0.iter_mut().zip(&o.0){*a&=!*b;}}
}
struct Condition{literal:Literal,held_true:Mask,held_false:Mask}
/// Build threshold hypotheses from actual fit metric variation. Conditions
/// are mathematical inequalities over anonymous topology, rather than a
/// predefined table of domain procedures or copied example identities.
fn learn_clauses(fit:&[&Episode],meter:&mut Meter<'_>)->Option<BTreeSet<(bool,Clause)>>{
    let mut values=BTreeMap::<String,BTreeSet<i64>>::new();
    for e in fit{if !meter.take(e.features.len().div_ceil(16)){return None;}for(k,v)in &e.features{values.entry(k.clone()).or_default().insert(*v);}}
    let n=fit.len();let mut conditions=Vec::new();for(metric,values)in values{
        if values.len()<2{continue;}
        for threshold in values{
            for at_least in [false,true]{
                if !meter.take(n.div_ceil(16)){return None;}
                let literal=Literal{metric:metric.clone(),at_least,threshold};
                let mut yes=Mask::empty(n);let mut no=Mask::empty(n);
                for(i,e)in fit.iter().enumerate(){match literal_matches(&e.features,&literal){Some(true)=>yes.insert(i),Some(false)=>no.insert(i),None=>{}}}
                if yes.count()>0&&no.count()>0{conditions.push(Condition{literal,held_true:yes,held_false:no});}
            }
        }
    }
    let mut result=BTreeSet::new();
    for polarity in [true,false]{
        let mut positives=Mask::empty(n);let mut negatives=Mask::empty(n);for(i,e)in fit.iter().enumerate(){if e.pass==polarity{positives.insert(i)}else{negatives.insert(i)}}
        if positives.count()==0||negatives.count()==0{continue;}
        // Every one-metric sufficient condition is retained for independent
        // comparison. A multi-metric law is grown only to discriminate actual
        // contrary fit contexts, and minimized before the freeze.
        for c in &conditions{if !meter.take(n.div_ceil(64)){return None;}if c.held_true.overlap(&positives)>0&&c.held_false.overlap(&negatives)==negatives.count(){result.insert((polarity,Clause::from([c.literal.clone()])));}}
        let mut anchors=BTreeSet::new();
        for anchor in fit.iter().filter(|e|e.pass==polarity){
            if !meter.take(1){return None;}
            if !anchors.insert(anchor.features.clone()){continue;}
            if !meter.take(conditions.len().div_ceil(16)){return None;}
            let candidates=conditions.iter().filter(|c|literal_matches(&anchor.features,&c.literal)==Some(true)).collect::<Vec<_>>();
            let mut remaining=negatives.clone();let mut support=positives.clone();let mut clause=Clause::new();
            while remaining.count()>0{
                if !meter.take(candidates.len().saturating_mul(n.div_ceil(64))){return None;}
                let Some(best)=candidates.iter().filter(|c|c.held_false.overlap(&remaining)>0).max_by(|a,b|a.held_false.overlap(&remaining).cmp(&b.held_false.overlap(&remaining)).then_with(||a.held_true.overlap(&support).cmp(&b.held_true.overlap(&support))).then_with(||b.literal.cmp(&a.literal)))else{break;};
                clause.insert(best.literal.clone());remaining.subtract(&best.held_false);support.and(&best.held_true);
            }
            if remaining.count()!=0||clause.is_empty(){continue;}
            for l in clause.clone(){if !meter.take(fit.len().div_ceil(16)){return None;}let mut shorter=clause.clone();shorter.remove(&l);if !shorter.is_empty()&&fit.iter().filter(|r|r.pass!=polarity).all(|r|shorter.iter().any(|p|literal_matches(&r.features,p)==Some(false))){clause=shorter;}}
            result.insert((polarity,clause));
        }
    }
    Some(result)
}
fn root(parent:&mut[usize],i:usize)->usize{
    let mut at=i;while parent[at]!=at{at=parent[at];}
    let mut p=i;while parent[p]!=at{let next=parent[p];parent[p]=at;p=next;}at
}
/// Split by connected original source lineage, not by random rows or labels.
/// The assessment target mechanism AND procedure path must be unseen in
/// fit. Distinct outcomes from one source can never inflate independence.
fn split(cases:&[&Episode])->(Vec<usize>,Vec<usize>){
    let mut parent=(0..cases.len()).collect::<Vec<_>>();let mut origins=BTreeMap::<&str,usize>::new();
    for(i,row)in cases.iter().enumerate(){for pin in row.content.iter().chain(&row.source_roots){if let Some(&j)=origins.get(pin.as_str()){let a=root(&mut parent,i);let b=root(&mut parent,j);if a!=b{parent[a]=b;}}else{origins.insert(pin.as_str(),i);}}}
    let mut cohorts=BTreeMap::<usize,Vec<usize>>::new();for i in 0..cases.len(){let r=root(&mut parent,i);cohorts.entry(r).or_default().push(i);}
    let mut ordered=cohorts.into_values().collect::<Vec<_>>();ordered.sort_by_key(|rows|hash(&json!(rows.iter().flat_map(|i|cases[*i].content.iter()).collect::<BTreeSet<_>>())));
    let fit=ordered.iter().enumerate().filter(|(i,_)|i%2==0).flat_map(|(_,a)|a.iter().copied()).collect::<Vec<_>>();
    let fit_mechanisms=fit.iter().map(|i|cases[*i].mechanism.as_str()).collect::<BTreeSet<_>>();
    let fit_paths=fit.iter().map(|i|cases[*i].procedure.as_str()).collect::<BTreeSet<_>>();
    let held=ordered.iter().enumerate().filter(|(i,_)|i%2!=0).flat_map(|(_,a)|a.iter().copied()).filter(|i|!fit_mechanisms.contains(cases[*i].mechanism.as_str())&&!fit_paths.contains(cases[*i].procedure.as_str())).collect();
    (fit,held)
}
pub fn learn(history:&[Value],memory:&Value,current:&Value,skills:&Value,grant:u64,start_mode:usize,cancel:&AtomicBool)->LearnResult{
    let mut meter=Meter{limit:grant,used:0,minimum:0,cancel};let mut models=Vec::new();let mut next_mode=start_mode.min(4);
    let Some(all)=episodes(history,memory,current,skills,&mut meter)else{return LearnResult{models,next_mode,complete:false,work_used:meter.used,minimum_work:meter.minimum};};
    let modes=[(Scope::Stage,EvidenceKind::ExecutionReliability),(Scope::Stage,EvidenceKind::IndependentBehavior),(Scope::Edge,EvidenceKind::ExecutionReliability),(Scope::Edge,EvidenceKind::IndependentBehavior)];
    'modes:for(mode,(scope,kind))in modes.into_iter().enumerate().skip(next_mode){
        next_mode=mode;
        if !meter.take(all.len()){break;}

        let cases=all.iter().filter(|r|r.scope==scope&&r.kind==kind).collect::<Vec<_>>();
        let(fit_ids,held_ids)=split(&cases);let fit=fit_ids.iter().map(|&i|cases[i]).collect::<Vec<_>>();let held=held_ids.iter().map(|&i|cases[i]).collect::<Vec<_>>();
        if ![true,false].iter().all(|p|fit.iter().any(|r|r.pass==*p)&&held.iter().any(|r|r.pass==*p)){next_mode=mode+1;continue;}
        let mut unique_patterns=BTreeSet::new();
        let construction_patterns=fit.iter().copied().filter(|r|unique_patterns.insert((r.features.clone(),r.pass))).collect::<Vec<_>>();
        let Some(frozen)=learn_clauses(&construction_patterns,&mut meter)else{break;};if frozen.is_empty(){next_mode=mode+1;continue;}
        let mut accepted=Vec::new();let mut rejected=Vec::new();
        for(pass,clause)in &frozen{
            if !meter.take(fit.len().saturating_add(held.len()).div_ceil(16).saturating_mul(clause.len().max(1))){break 'modes;}
            let support=held.iter().filter(|r|fires(&r.features,clause)&&r.pass==*pass).collect::<Vec<_>>();
            let contrary=held.iter().filter(|r|fires(&r.features,clause)&&r.pass!=*pass).collect::<Vec<_>>();
            let fit_support=fit.iter().filter(|r|fires(&r.features,clause)&&r.pass==*pass).collect::<Vec<_>>();
            let receipt=json!({"condition":clause,"direction":pass,"actualConstructionCasePins":fit_support.iter().map(|r|&r.id).collect::<Vec<_>>(),"actualIndependentSupportCasePins":support.iter().map(|r|&r.id).collect::<Vec<_>>(),"actualIndependentContraryCasePins":contrary.iter().map(|r|&r.id).collect::<Vec<_>>(),"uncoveredContextsAreUnknown":true,"actualIndependentCoveredOutcomesAgree":!support.is_empty()&&contrary.is_empty()});
            if !support.is_empty()&&contrary.is_empty(){accepted.push((*pass,clause.clone(),receipt));}else if !contrary.is_empty(){rejected.push(json!({"actualRejectedLawDigest":hash(&receipt),"condition":clause,"direction":pass,"actualIndependentContraryCasePins":contrary.iter().map(|r|&r.id).collect::<Vec<_>>() }));}
        }
        if accepted.is_empty(){next_mode=mode+1;continue;}
        let mut consolidated=Vec::new();for(i,(direction,clause,receipt))in accepted.iter().enumerate(){
            if !meter.take(accepted.len().div_ceil(8)){break 'modes;}
            // Independently qualified broader laws subsume redundant
            // narrower conditions; disjoint and contradictory laws remain.
            if accepted.iter().enumerate().any(|(j,(other_direction,other,_))|i!=j&&other_direction==direction&&entails(clause,other)&&(!entails(other,clause)||j<i)){continue;}
            consolidated.push(receipt.clone());
        }
        let accepted=consolidated;
        let body=json!({"schema":SCHEMA,"scope":scope,"evidenceKind":kind,"actualFrozenFitHypothesisSetDigest":hash(&json!(frozen)),"actualQualifiedDirectionalLaws":accepted,"actualRejectedDirectionalEvidence":rejected,"actualConstructionSourceContentPins":fit.iter().flat_map(|r|r.content.iter()).collect::<BTreeSet<_>>(),"actualIndependentSourceContentPins":held.iter().flat_map(|r|r.content.iter()).collect::<BTreeSet<_>>(),"actualConstructionSourceRootIdentityPins":fit.iter().flat_map(|r|r.source_roots.iter()).collect::<BTreeSet<_>>(),"actualIndependentSourceRootIdentityPins":held.iter().flat_map(|r|r.source_roots.iter()).collect::<BTreeSet<_>>(),"actualConstructionTargetMechanismDigests":fit.iter().map(|r|&r.mechanism).collect::<BTreeSet<_>>(),"actualIndependentTargetMechanismDigests":held.iter().map(|r|&r.mechanism).collect::<BTreeSet<_>>(),"actualConstructionProcedurePathDigests":fit.iter().map(|r|&r.procedure).collect::<BTreeSet<_>>(),"actualIndependentProcedurePathDigests":held.iter().map(|r|&r.procedure).collect::<BTreeSet<_>>(),"actualOriginalExecutionAndIndependentAssessmentWitnessDigests":fit.iter().chain(&held).map(|r|&r.witness).collect::<BTreeSet<_>>(),"actualNoHistoricalValuesRetained":true,"actualSourceAndMechanismDisjointQualificationEstablished":true,"actualIndependentlyComparedNativeBehaviorOnly":kind==EvidenceKind::IndependentBehavior,"actualObjectiveFulfillmentEstablished":false,"externalEffectsAuthorized":false});
        models.push(json!({"body":body,"digest":hash(&body)}));next_mode=mode+1;
    }
    LearnResult{models,next_mode,complete:next_mode==4,work_used:meter.used,minimum_work:meter.minimum}
}
#[derive(Clone)]struct Rule{condition:Clause,pass:bool}
#[derive(Clone)]struct Model{scope:Scope,kind:EvidenceKind,rules:Vec<Rule>}
#[derive(Clone,Default)]pub struct Priors{models:Vec<Model>,pub digests:Vec<String>}
impl Priors{
    pub fn from_profiles(profiles:&Value,current:&Value)->Self{
        let roots=source_roots(current);let current=source_pins(current);
        let mut priors=Self::default();for p in profiles.as_array().into_iter().flatten(){
            let b=&p["body"];if !sealed(p)||b["schema"]!=SCHEMA||b["actualNoHistoricalValuesRetained"]!=true||b["actualSourceAndMechanismDisjointQualificationEstablished"]!=true||b["actualObjectiveFulfillmentEstablished"]!=false||b["externalEffectsAuthorized"]!=false{continue;}
            let independent=[("actualConstructionSourceContentPins","actualIndependentSourceContentPins"),("actualConstructionSourceRootIdentityPins","actualIndependentSourceRootIdentityPins"),("actualConstructionTargetMechanismDigests","actualIndependentTargetMechanismDigests"),("actualConstructionProcedurePathDigests","actualIndependentProcedurePathDigests")].iter().all(|(a,z)|{
                let left=pins(&b[*a]);let right=pins(&b[*z]);!left.is_empty()&&!right.is_empty()&&left.is_disjoint(&right)
            });
            if !independent||!pins(&b["actualConstructionSourceContentPins"]).is_disjoint(&current)||!pins(&b["actualIndependentSourceContentPins"]).is_disjoint(&current)||!pins(&b["actualConstructionSourceRootIdentityPins"]).is_disjoint(&roots)||!pins(&b["actualIndependentSourceRootIdentityPins"]).is_disjoint(&roots){continue;}
            let (Ok(scope),Ok(kind))=(serde_json::from_value::<Scope>(b["scope"].clone()),serde_json::from_value::<EvidenceKind>(b["evidenceKind"].clone()))else{continue;};
            if b["actualIndependentlyComparedNativeBehaviorOnly"]!=json!(kind==EvidenceKind::IndependentBehavior){continue;}
            let rules=b["actualQualifiedDirectionalLaws"].as_array().into_iter().flatten().filter_map(|r|{
                if r["actualIndependentCoveredOutcomesAgree"]!=true||r["uncoveredContextsAreUnknown"]!=true||r["actualIndependentSupportCasePins"].as_array().is_none_or(Vec::is_empty)||r["actualIndependentContraryCasePins"].as_array().is_none_or(|a|!a.is_empty()){return None;}
                let condition=serde_json::from_value::<Clause>(r["condition"].clone()).ok()?;(!condition.is_empty()).then_some(Rule{condition,pass:r["direction"].as_bool()?})
            }).collect::<Vec<_>>();
            if rules.is_empty(){continue;}
            priors.models.push(Model{scope,kind,rules});priors.digests.push(p["digest"].as_str().unwrap_or("").into());
        }priors
    }
    pub fn is_empty(&self)->bool{self.models.is_empty()}
    pub fn has_edge_laws(&self)->bool{self.models.iter().any(|m|m.scope==Scope::Edge)}
    fn score(&self,scope:Scope,f:&Features)->i64{
        let mut total=0;for kind in [EvidenceKind::ExecutionReliability,EvidenceKind::IndependentBehavior]{
            let directions=self.models.iter().filter(|m|m.scope==scope&&m.kind==kind).flat_map(|m|m.rules.iter()).filter(|r|fires(f,&r.condition)).map(|r|r.pass).collect::<BTreeSet<_>>();
            if directions.len()==1{let weight=if kind==EvidenceKind::IndependentBehavior{3}else{1};total+=if directions.contains(&true){weight}else{-weight};}
        }total
    }
    pub fn edge_score(&self,features:&Features)->i64{self.score(Scope::Edge,features)}
    pub fn graph_score(&self,nodes:&Value,topology:&Value)->i64{
        if self.models.is_empty(){return 0;}
        let Some(g)=graph(nodes,topology)else{return 0;};let stage=g.features.iter().map(|f|self.score(Scope::Stage,f)).sum::<i64>();let edges=g.edges.iter().map(|e|self.score(Scope::Edge,&e.features)).sum::<i64>();stage+edges
    }
}

/// Replace duplicate execution observations, then preserve the most
/// informative mix of observed blocked/completed stage contexts and source
/// cohorts under the existing memory budget. A repeated easy recent task
/// must not evict the only counterexample to an otherwise useful procedure.
/// Distinct actual program/input/output digests remain separate observations;
/// neither historical values nor semantic success are manufactured.
pub fn consolidate_witnesses(history:Vec<Value>,capacity:usize)->Vec<Value>{
    struct Candidate{index:usize,witness:Value,coverage:BTreeMap<String,u64>}
    let mut distinct=BTreeMap::<String,Candidate>::new();
    for(index,witness)in history.into_iter().enumerate(){
        let b=&witness["body"];
        if !sealed(&witness)||b["schema"]!="asterion.control.actual-native-strategy-outcome-witness/1"||b["historicalValuesRetained"]!=false||b["externalEffectsAuthorized"]!=false{continue;}
        let Some(path)=b["mechanismPathDigest"].as_str().filter(|s|hex(s))else{continue;};
        let Some(cohort)=strategy_source_cohort(&b["originalSourcePins"],&b["originalOwnerRequestLineage"])else{continue;};
        let mut coverage=BTreeMap::<String,u64>::new();let mut states=Vec::new();let source_identity=hash(&json!(cohort));
        coverage.insert(hash(&json!(["original-independent-procedure-source",source_identity])),3);
        for stage in b["stageRoles"].as_array().into_iter().flatten(){
            let Some(state)=stage["actualStageState"].as_str().filter(|s|matches!(*s,"completed"|"blocked"))else{continue;};
            let mechanism=&stage["observedMechanismDigest"];let shape=&stage["mechanismSignature"];
            let behavior=if sealed(&stage["actualNativeStageExecutionIdentity"]){
                stage["actualNativeStageExecutionIdentity"]["body"]["actualNativeStageReceiptIdentities"].as_array().into_iter().flatten().map(|r|json!([r["programDigest"],r["inputDigest"],r["outputDigest"]])).collect::<Vec<_>>()
            }else{Vec::new()};
            let role=json!([mechanism,shape,stage["terminalGoalRole"],state]);
            states.push(json!([role,behavior]));
            let weight=if state=="blocked"{9}else{3};
            coverage.insert(hash(&json!(["procedure-role-outcome",path,role])),weight);
            coverage.insert(hash(&json!(["procedure-role-outcome-source",path,role,source_identity])),weight);
            if !behavior.is_empty(){coverage.insert(hash(&json!(["exact-procedure-stage-execution-comparison-identity",path,role,behavior])),5);}
        }
        if states.is_empty(){continue;}states.sort_by_key(Value::to_string);
        // Same procedure, same original lineage, same observed behavior
        // does not become new independent experience by being run again.
        let key=hash(&json!([path,source_identity,states]));
        distinct.insert(key,Candidate{index,witness,coverage});
    }
    let mut candidates=distinct.into_values().collect::<Vec<_>>();
    if candidates.len()>capacity{
        let mut seen=BTreeSet::<String>::new();let mut retained=Vec::new();
        while retained.len()<capacity&&!candidates.is_empty(){
            let Some((at,_))=candidates.iter().enumerate().map(|(i,r)|{
                let novelty=r.coverage.iter().filter(|(k,_)|!seen.contains(*k)).map(|(_,n)|*n).sum::<u64>();
                (i,(novelty,r.index))
            }).max_by_key(|(_,rank)|*rank)else{break;};
            let candidate=candidates.swap_remove(at);seen.extend(candidate.coverage.keys().cloned());retained.push(candidate);
        }
        candidates=retained;
    }
    candidates.sort_by_key(|r|r.index);candidates.into_iter().map(|r|r.witness).collect()
}
